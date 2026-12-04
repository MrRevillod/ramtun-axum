use axum::extract::State;
use tower_cookies::Cookies;

use crate::{
	attempts::*,
	courses::CourseId,
	http::{ApiJson, ApiPath, ApiResponse, AppError, AppResult, Claims, CurrentUser},
	quizzes::QuizId,
	state::AppState,
};

pub async fn list_quiz_attempts(
	State(state): State<AppState>,
	CurrentUser(current_user): CurrentUser,
	ApiPath((course_id, quiz_id)): ApiPath<(CourseId, QuizId)>,
) -> AppResult<ApiResponse> {
	let filter = AttemptFilter {
		course_id,
		quiz_id,
		student_id: None,
	};

	let attempts = state.attempts.list_attempts(&current_user, filter).await?;

	Ok(ApiResponse::Ok().data(attempts))
}

pub async fn initialize_attempt(
	State(state): State<AppState>,
	CurrentUser(current_user): CurrentUser,
	ApiPath(quiz_id): ApiPath<QuizId>,
	cookies: Cookies,
) -> AppResult<ApiResponse> {
	let attempt = state
		.attempts
		.initialize_attempt(quiz_id, current_user.id)
		.await?;

	let cookie = state
		.cookies
		.build_active_attempt_cookie(&attempt.attempt_id.to_string(), attempt.expires_at)?;

	cookies.add(cookie);

	if let Some(namespace) = state.io.of("/attempts") {
		namespace
			.broadcast()
			.emit("attempts:new-attempt", "")
			.await
			.ok();
	}

	Ok(ApiResponse::Created().data(attempt))
}

pub async fn get_active_attempt(
	State(state): State<AppState>,
	Claims(claims): Claims,
	cookies: Cookies,
) -> AppResult<ApiResponse> {
	let Some(attempt) = state.attempts.get_active_attempt(&claims.user_id).await? else {
		return Err(AppError::NotFound);
	};

	let cookie = state
		.cookies
		.build_active_attempt_cookie(&attempt.attempt_id.to_string(), attempt.expires_at)?;

	cookies.add(cookie);

	Ok(ApiResponse::Ok().data(attempt))
}

pub async fn get_attempt(
	State(state): State<AppState>,
	Claims(claims): Claims,
	ApiPath(attempt_id): ApiPath<AttemptId>,
) -> AppResult<ApiResponse> {
	let view = state
		.attempts
		.get_attempt_view(attempt_id, claims.user_id)
		.await?;

	Ok(ApiResponse::Ok().data(view))
}

pub async fn save_answer(
	State(state): State<AppState>,
	CurrentUser(current_user): CurrentUser,
	ApiPath((_attempt_id, _question_id)): ApiPath<(AttemptId, crate::banks::QuestionId)>,
	ApiJson(input): ApiJson<SaveAttemptAnswerDto>,
) -> AppResult<ApiResponse> {
	tracing::info!(
		"Saving answer for attempt {}, question {}, user {}",
		input.attempt_id,
		input.question_id,
		current_user.id
	);

	state
		.attempts
		.save_answer(current_user.id, input)
		.await
		.inspect_err(|error| tracing::error!("Failed to save attempt answer: {:?}", error))?;

	Ok(ApiResponse::Ok())
}

pub async fn submit_attempt(
	State(state): State<AppState>,
	CurrentUser(current_user): CurrentUser,
	ApiPath(attempt_id): ApiPath<AttemptId>,
	cookies: Cookies,
) -> AppResult<ApiResponse> {
	let attempt = state
		.attempts
		.submit_attempt(attempt_id, current_user.id)
		.await?;

	let clear = state.cookies.clear_active_attempt_cookie()?;
	cookies.add(clear);

	if let Some(namespace) = state.io.of("/attempts") {
		namespace
			.broadcast()
			.emit("attempts:new-submit", &attempt)
			.await
			.ok();
	}

	Ok(ApiResponse::Ok().data(attempt))
}

pub async fn view_results_by_join_code(
	State(state): State<AppState>,
	CurrentUser(current_user): CurrentUser,
	ApiPath(join_code): ApiPath<String>,
) -> AppResult<ApiResponse> {
	let results = state
		.attempts
		.view_results_by_join_code(&join_code, &current_user)
		.await?;

	Ok(ApiResponse::Ok().data(results))
}

pub async fn view_attempt_results_managed(
	State(state): State<AppState>,
	CurrentUser(current_user): CurrentUser,
	ApiPath(attempt_id): ApiPath<AttemptId>,
) -> AppResult<ApiResponse> {
	let results = state
		.attempts
		.view_attempt_results_managed(&current_user, attempt_id)
		.await?;

	Ok(ApiResponse::Ok().data(results))
}

pub async fn record_warning(
	State(state): State<AppState>,
	ApiPath(attempt_id): ApiPath<AttemptId>,
	ApiJson(input): ApiJson<CreateWarningDto>,
) -> AppResult<ApiResponse> {
	let warning = state
		.warnings
		.record_warning(attempt_id, input.warning_type, &input.details)
		.await?;

	if let Some(namespace) = state.io.of("/attempts") {
		namespace
			.broadcast()
			.emit("attempts:warning", &warning)
			.await
			.ok();
	}

	Ok(ApiResponse::Created().data(warning))
}

pub async fn get_attempt_warnings(
	State(state): State<AppState>,
	ApiPath(attempt_id): ApiPath<AttemptId>,
) -> AppResult<ApiResponse> {
	let warnings = state.warnings.get_warnings_for_attempt(attempt_id).await?;

	Ok(ApiResponse::Ok().data(warnings))
}

pub async fn get_quiz_warnings(
	State(state): State<AppState>,
	ApiPath(quiz_id): ApiPath<QuizId>,
) -> AppResult<ApiResponse> {
	let warnings = state.warnings.get_warnings_for_quiz(quiz_id).await?;

	Ok(ApiResponse::Ok().data(warnings))
}
