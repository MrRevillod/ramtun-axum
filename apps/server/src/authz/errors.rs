use axum::http::StatusCode;
use thiserror::Error;

use crate::authz::AuthzAction;

#[derive(Debug, Error)]
pub enum AuthzError {
	#[error("Forbidden action: {0:?}")]
	Forbidden(AuthzAction),

	#[error("Authenticated actor not found: {0}")]
	ActorNotFound(String),
}

impl AuthzError {
	pub fn status(&self) -> StatusCode {
		match self {
			Self::Forbidden(_) => StatusCode::FORBIDDEN,
			Self::ActorNotFound(_) => StatusCode::UNAUTHORIZED,
		}
	}

	pub fn public_message(&self) -> &'static str {
		match self {
			Self::Forbidden(_) => "You do not have permission for this action.",
			Self::ActorNotFound(_) => "Authenticated user could not be resolved.",
		}
	}
}
