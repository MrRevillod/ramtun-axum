use axum::http::StatusCode;
use thiserror::Error;

use crate::users::UserId;

#[derive(Debug, Error)]
pub enum UsersError {
	#[error("User not found: {0}")]
	NotFound(UserId),

	#[error("User not found")]
	UserNotFound,

	#[error("Invalid user role provided")]
	InvalidUserRole,
}

impl UsersError {
	pub fn status(&self) -> StatusCode {
		match self {
			Self::NotFound(_) | Self::UserNotFound => StatusCode::NOT_FOUND,
			Self::InvalidUserRole => StatusCode::BAD_REQUEST,
		}
	}

	pub fn public_message(&self) -> &'static str {
		match self {
			Self::NotFound(_) => "No se encontró el usuario solicitado.",
			Self::UserNotFound => "Usuario no encontrado.",
			Self::InvalidUserRole => "El rol de usuario proporcionado no es válido.",
		}
	}
}
