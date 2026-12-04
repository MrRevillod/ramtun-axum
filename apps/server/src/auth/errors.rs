use axum::http::StatusCode;
use jsonwebtoken::errors::Error as JwtError;
use ldap3::LdapError;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AuthError {
	#[error("The requested token was not found")]
	TokenNotFound,

	#[error("The provided token is invalid")]
	InvalidToken,

	#[error("Invalid credentials")]
	InvalidCredentials,

	#[error("LDAP authentication failed: {0}")]
	Ldap(#[from] LdapError),

	#[error("LDAP email not found")]
	LdapEmailNotFound,

	#[error("LDAP username not found: {0}")]
	LdapUsernameNotFound(String),

	#[error("JWT Error: {0}")]
	Jwt(#[from] JwtError),

	#[error("Internal server error - Hashing: {0}")]
	Hashing(#[from] Box<dyn std::error::Error + Send + Sync>),
}

impl AuthError {
	pub fn status(&self) -> StatusCode {
		match self {
			Self::Jwt(_) => StatusCode::FORBIDDEN,
			Self::Hashing(_) => StatusCode::INTERNAL_SERVER_ERROR,
			_ => StatusCode::UNAUTHORIZED,
		}
	}

	pub fn public_message(&self) -> &'static str {
		match self {
			Self::InvalidCredentials | Self::LdapUsernameNotFound(_) => {
				"Credenciales inválidas. Verifica tu usuario y contraseña."
			}
			Self::LdapEmailNotFound => "No hay un correo asociado a tu cuenta. Contacta a soporte.",
			Self::Jwt(_) => "Forbidden",
			Self::Hashing(_) => "Internal server error",
			_ => "Unauthorized",
		}
	}
}
