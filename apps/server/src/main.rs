#![allow(clippy::wrong_self_convention)]

mod attempts;
mod auth;
mod authz;
mod banks;
mod config;
mod courses;
mod http;
mod logger;
mod logging;
mod quizzes;
mod router;
mod shared;
mod socket;
mod state;
mod users;

use std::net::SocketAddr;
use std::sync::Arc;

use crate::attempts::{
	AnswerService, AttemptRepository, AttemptsService, GradingService, QuestionService,
	WarningService,
};
use crate::auth::{AuthService, LdapClient, SessionRepository};
use crate::authz::AuthzService;
use crate::banks::{QuestionBankPolicy, QuestionBankRepository, QuestionRepository};
use crate::config::{
	ApplicationConfig, AuthConfig, CookieConfig, DatabaseConfig, HasherConfig, SocketIoConfig,
	TracingConfig, WebConfig,
};
use crate::courses::{CoursePolicy, CourseRepository, CoursesService};
use crate::quizzes::{QuizCodeGenerator, QuizPolicy, QuizRepository, QuizService};
use crate::shared::{CookieManager, Database, Hasher, JsonWebTokenService, TransactionManager};
use crate::state::{AppState, SocketState};
use crate::users::{UserRepository, UsersService};

#[tokio::main]
async fn main() {
	let config = config::load();

	logging::init(config.get_or_default::<TracingConfig>());

	let application = config.get_or_default::<ApplicationConfig>();
	let web = Arc::new(config.get_or_default::<WebConfig>());
	let socket_config = config.get_or_default::<SocketIoConfig>();
	let database_config = config.expect::<DatabaseConfig>();
	let auth_config = Arc::new(config.expect::<AuthConfig>());
	let cookie_config = Arc::new(config.expect::<CookieConfig>());
	let hasher_config = config.get_or_default::<HasherConfig>();

	tracing::info!(
		target: "sword.startup.app",
		name = application.name.as_deref().unwrap_or("none"),
		environment = application.environment.as_deref().unwrap_or("none"),
		graceful_shutdown = application.graceful_shutdown,
		"Starting Sword application"
	);

	let database = Arc::new(Database::new(&database_config).await);
	let tx = Arc::new(TransactionManager::new(database.clone()));
	let hasher = Arc::new(Hasher::new(&hasher_config));
	let jwt = Arc::new(JsonWebTokenService::new());
	let cookie_manager = Arc::new(CookieManager::new((*cookie_config).clone()));
	let ldap = Arc::new(
		LdapClient::new((*auth_config).clone())
			.await
			.expect("Failed to create LDAP client"),
	);

	let users_repository = Arc::new(UserRepository::new(database.clone()));
	let sessions = Arc::new(SessionRepository::new(database.clone()));
	let courses_repository = Arc::new(CourseRepository::new(database.clone()));
	let banks_repository = Arc::new(QuestionBankRepository::new(database.clone()));
	let questions_repository = Arc::new(QuestionRepository::new(database.clone()));
	let quizzes_repository = Arc::new(QuizRepository::new(database.clone()));
	let attempts_repository = Arc::new(AttemptRepository::new(database.clone()));

	let course_policy = Arc::new(CoursePolicy::new(courses_repository.clone()));
	let bank_policy = Arc::new(QuestionBankPolicy::new(
		banks_repository.clone(),
		courses_repository.clone(),
	));
	let quiz_policy = Arc::new(QuizPolicy::new(
		quizzes_repository.clone(),
		courses_repository.clone(),
	));
	let codegen = Arc::new(QuizCodeGenerator::new(quizzes_repository.clone()));

	let authz = Arc::new(AuthzService::new());
	let grading = Arc::new(GradingService::new());
	let answers = Arc::new(AnswerService::new(attempts_repository.clone()));
	let questions = Arc::new(QuestionService::new(questions_repository.clone()));

	let users_service = Arc::new(UsersService::new(users_repository.clone(), hasher.clone()));
	let auth_service = Arc::new(AuthService::new(
		(*auth_config).clone(),
		ldap,
		users_repository.clone(),
		jwt.clone(),
		sessions.clone(),
		hasher.clone(),
	));
	let courses_service = Arc::new(CoursesService::new(
		course_policy.clone(),
		courses_repository.clone(),
		users_repository.clone(),
		tx.clone(),
	));
	let banks_service = Arc::new(crate::banks::QuestionBankService::new(
		bank_policy,
		banks_repository.clone(),
		questions_repository.clone(),
		quizzes_repository.clone(),
		tx.clone(),
	));
	let attempts_service = Arc::new(AttemptsService::new(
		attempts_repository.clone(),
		quizzes_repository.clone(),
		course_policy,
		questions,
		grading,
		users_repository.clone(),
		answers,
	));
	let quiz_service = Arc::new(QuizService::new(
		codegen,
		quiz_policy,
		quizzes_repository.clone(),
		courses_repository,
		tx,
		banks_repository,
		questions_repository,
		attempts_repository.clone(),
	));
	let warnings = Arc::new(WarningService::new(attempts_repository));

	let socket_state = SocketState {
		auth_config: auth_config.clone(),
		jwt: jwt.clone(),
		sessions: sessions.clone(),
	};

	let (socket_layer, io) = socket::build(&web, &socket_config, socket_state);

	let state = AppState {
		web: web.clone(),
		auth_config,
		cookies: cookie_manager,
		jwt,
		sessions,
		user_repository: users_repository,
		users: users_service,
		auth: auth_service,
		authz,
		courses: courses_service,
		banks: banks_service,
		quizzes: quiz_service,
		attempts: attempts_service,
		warnings,
		io,
	};

	let app = router::build(state, socket_layer);
	let bind = format!("{}:{}", web.host, web.port);
	let router_prefix = web.router_prefix.as_deref().unwrap_or("none");

	tracing::info!(
		target: "sword.startup.web",
		bind,
		router_prefix,
		"Starting application listener"
	);

	let bind_addr: SocketAddr = bind
		.parse()
		.unwrap_or_else(|error| panic!("Invalid web bind address '{bind}': {error}"));

	let listener = tokio::net::TcpListener::bind(bind_addr)
		.await
		.unwrap_or_else(|error| panic!("Failed to bind HTTP listener on {bind_addr}: {error}"));

	if application.graceful_shutdown {
		axum::serve(listener, app)
			.with_graceful_shutdown(shutdown_signal())
			.await
			.expect("HTTP server stopped with an internal error");
	} else {
		axum::serve(listener, app)
			.await
			.expect("HTTP server stopped with an internal error");
	}
}

async fn shutdown_signal() {
	let ctrl_c = async {
		tokio::signal::ctrl_c().await.unwrap_or_else(
			|error| tracing::error!(error = %error, "Failed to install Ctrl+C handler"),
		);
	};

	#[cfg(unix)]
	let terminate = async {
		match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
			Ok(mut signal) => {
				signal.recv().await;
			}
			Err(error) => {
				tracing::error!(error = %error, "Failed to install SIGTERM handler");
			}
		}
	};

	#[cfg(not(unix))]
	let terminate = std::future::pending::<()>();

	tokio::select! {
		_ = ctrl_c => {
			tracing::info!(signal = "SIGINT", "Shutdown signal received, starting graceful shutdown");
		},
		_ = terminate => {
			tracing::info!(signal = "SIGTERM", "Shutdown signal received, starting graceful shutdown");
		},
	}
}
