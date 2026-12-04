use axum::{
	Router, middleware,
	routing::{delete, get, patch, post, put},
};
use socketioxide::layer::SocketIoLayer;
use tower::ServiceBuilder;
use tower_http::{
	limit::RequestBodyLimitLayer,
	request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer},
	timeout::TimeoutLayer,
};

use crate::{
	attempts, auth,
	authz::{AuthzAction, guard},
	banks, courses,
	http::{self, ApiResponse},
	logger::LoggerLayer,
	quizzes,
	state::AppState,
	users,
};

pub fn build(state: AppState, socket_layer: SocketIoLayer) -> Router {
	let protected = Router::new()
		.route("/auth/logout", post(auth::logout))
		.route("/users/me", get(users::get_me))
		.route(
			"/users",
			guarded(&state, AuthzAction::UserListAdmin, get(users::list_users)),
		)
		.route(
			"/users/collaborator-candidates",
			guarded(
				&state,
				AuthzAction::UserListCollaboratorCandidates,
				get(users::list_collaborator_candidates),
			),
		)
		.route(
			"/users/{userId}/role",
			guarded(
				&state,
				AuthzAction::UserManageRole,
				patch(users::set_user_role),
			),
		)
		.route(
			"/courses",
			guarded(&state, AuthzAction::CourseList, get(courses::get_courses)),
		)
		.route(
			"/courses",
			guarded(
				&state,
				AuthzAction::CourseCreate,
				post(courses::create_course),
			),
		)
		.route(
			"/courses/{courseId}",
			guarded(&state, AuthzAction::CourseRead, get(courses::get_course)),
		)
		.route(
			"/courses/{courseId}",
			guarded(
				&state,
				AuthzAction::CourseDelete,
				delete(courses::delete_course),
			),
		)
		.route(
			"/courses/{courseId}/members",
			guarded(&state, AuthzAction::CourseRead, get(courses::list_members)),
		)
		.route(
			"/courses/{courseId}/members",
			guarded(
				&state,
				AuthzAction::CourseManageMembers,
				post(courses::add_member),
			),
		)
		.route(
			"/courses/{courseId}/members/{userId}",
			guarded(
				&state,
				AuthzAction::CourseManageMembers,
				delete(courses::remove_member),
			),
		)
		.route(
			"/banks/course/{courseId}",
			guarded(&state, AuthzAction::BankList, get(banks::list_banks)),
		)
		.route(
			"/banks",
			guarded(&state, AuthzAction::BankCreate, post(banks::create_bank)),
		)
		.route(
			"/banks/{bankId}",
			guarded(&state, AuthzAction::BankRead, get(banks::get_bank)),
		)
		.route(
			"/banks/{bankId}",
			guarded(&state, AuthzAction::BankUpdate, patch(banks::update_bank)),
		)
		.route(
			"/banks/{bankId}",
			guarded(&state, AuthzAction::BankDelete, delete(banks::delete_bank)),
		)
		.route(
			"/quizzes/{quizId}",
			guarded(&state, AuthzAction::QuizReadManaged, get(quizzes::get_one)),
		)
		.route(
			"/quizzes/course/{courseId}",
			guarded(
				&state,
				AuthzAction::QuizListManaged,
				get(quizzes::list_by_course),
			),
		)
		.route(
			"/quizzes",
			guarded(&state, AuthzAction::QuizCreate, post(quizzes::create)),
		)
		.route(
			"/quizzes/{quizId}",
			guarded(
				&state,
				AuthzAction::QuizUpdateManaged,
				patch(quizzes::update),
			),
		)
		.route(
			"/quizzes/{quizId}",
			guarded(
				&state,
				AuthzAction::QuizDeleteManaged,
				delete(quizzes::delete),
			),
		)
		.route(
			"/quizzes/{quizId}/close-and-publish",
			guarded(
				&state,
				AuthzAction::QuizCloseAndPublishManaged,
				post(quizzes::close_and_publish),
			),
		)
		.route(
			"/quizzes/join/{joinCode}",
			guarded(
				&state,
				AuthzAction::QuizJoinByCode,
				post(quizzes::join_by_code),
			),
		)
		.route(
			"/attempts/course/{courseId}/quiz/{quizId}",
			guarded(
				&state,
				AuthzAction::AttemptList,
				get(attempts::list_quiz_attempts),
			),
		)
		.route(
			"/attempts/quiz/{quizId}",
			guarded(
				&state,
				AuthzAction::AttemptInitialize,
				post(attempts::initialize_attempt),
			),
		)
		.route(
			"/attempts/me/active-attempt",
			get(attempts::get_active_attempt),
		)
		.route("/attempts/{attemptId}", get(attempts::get_attempt))
		.route(
			"/attempts/{attemptId}/answers/{questionId}",
			guarded(
				&state,
				AuthzAction::AttemptSubmit,
				put(attempts::save_answer),
			),
		)
		.route(
			"/attempts/{attemptId}/submit",
			guarded(
				&state,
				AuthzAction::AttemptSubmit,
				post(attempts::submit_attempt),
			),
		)
		.route(
			"/attempts/join/{joinCode}/results/me",
			guarded(
				&state,
				AuthzAction::QuizViewAttemptResultByCode,
				get(attempts::view_results_by_join_code),
			),
		)
		.route(
			"/attempts/{attemptId}/results/managed",
			guarded(
				&state,
				AuthzAction::AttemptViewResultsManaged,
				get(attempts::view_attempt_results_managed),
			),
		)
		.route(
			"/attempts/{attemptId}/warnings",
			guarded(
				&state,
				AuthzAction::AttemptRecordWarning,
				post(attempts::record_warning),
			),
		)
		.route(
			"/attempts/{attemptId}/warnings",
			guarded(
				&state,
				AuthzAction::AttemptViewWarnings,
				get(attempts::get_attempt_warnings),
			),
		)
		.route(
			"/attempts/quiz/{quizId}/warnings",
			guarded(
				&state,
				AuthzAction::AttemptViewWarnings,
				get(attempts::get_quiz_warnings),
			),
		)
		.route_layer(middleware::from_fn_with_state(state.clone(), auth::session));

	let public = Router::new()
		.route("/auth/login", post(auth::login))
		.route("/auth/refresh", post(auth::refresh))
		.route(
			"/users/ldap-password-sync",
			patch(users::patch_user_password),
		);

	let mut api = public.merge(protected);

	api = api.layer(RequestBodyLimitLayer::new(state.web.body_limit.parsed));
	api = api.layer(tower::util::MapResponseLayer::new(
		http::map_payload_too_large as fn(axum::response::Response) -> axum::response::Response,
	));

	if state.web.request_timeout.enabled {
		api = api.layer(TimeoutLayer::with_status_code(
			axum::http::StatusCode::REQUEST_TIMEOUT,
			state.web.request_timeout.timeout.parsed,
		));

		api = api.layer(tower::util::MapResponseLayer::new(
			http::map_request_timeout as fn(axum::response::Response) -> axum::response::Response,
		));
	}

	api = api.layer(
		ServiceBuilder::new()
			.layer(SetRequestIdLayer::x_request_id(MakeRequestUuid))
			.layer(PropagateRequestIdLayer::x_request_id()),
	);

	api = api.route("/health", get(health));

	let mut app = match &state.web.router_prefix {
		Some(prefix) => Router::new().nest(prefix, api),
		None => api,
	};

	app = app.layer(socket_layer);
	app = app.layer(tower_cookies::CookieManagerLayer::new());
	app = app.layer(LoggerLayer());
	app = app.layer(middleware::from_fn(http::not_found));

	app.with_state(state)
}

fn guarded(
	state: &AppState,
	action: AuthzAction,
	route: axum::routing::MethodRouter<AppState>,
) -> axum::routing::MethodRouter<AppState> {
	route.route_layer(middleware::from_fn_with_state(
		(state.clone(), action),
		guard,
	))
}

async fn health() -> ApiResponse {
	ApiResponse::Ok().message("healthy")
}
