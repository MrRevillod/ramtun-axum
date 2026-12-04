use std::sync::Arc;

use socketioxide::SocketIo;

use crate::{
	attempts::{AttemptsService, WarningService},
	auth::AuthService,
	authz::AuthzService,
	banks::QuestionBankService,
	config::{AuthConfig, WebConfig},
	courses::CoursesService,
	quizzes::QuizService,
	shared::{CookieManager, JsonWebTokenService},
	users::{UserRepository, UsersService},
};

#[derive(Clone)]
pub struct AppState {
	pub web: Arc<WebConfig>,
	pub auth_config: Arc<AuthConfig>,
	pub cookies: Arc<CookieManager>,
	pub jwt: Arc<JsonWebTokenService>,
	pub sessions: Arc<crate::auth::SessionRepository>,
	pub user_repository: Arc<UserRepository>,
	pub users: Arc<UsersService>,
	pub auth: Arc<AuthService>,
	pub authz: Arc<AuthzService>,
	pub courses: Arc<CoursesService>,
	pub banks: Arc<QuestionBankService>,
	pub quizzes: Arc<QuizService>,
	pub attempts: Arc<AttemptsService>,
	pub warnings: Arc<WarningService>,
	pub io: SocketIo,
}

#[derive(Clone)]
pub struct SocketState {
	pub auth_config: Arc<AuthConfig>,
	pub jwt: Arc<JsonWebTokenService>,
	pub sessions: Arc<crate::auth::SessionRepository>,
}
