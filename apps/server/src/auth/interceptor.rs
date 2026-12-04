use axum::{
	extract::{Request, State},
	middleware::Next,
	response::Response,
};
use socketioxide::extract::SocketRef;

use crate::{
	auth::SessionClaims,
	http::{AppError, cookie_value},
	state::{AppState, SocketState},
};

pub const ACCESS_COOKIE: &str = "RAMTUN_ACCESS_TOKEN";

pub async fn session(
	State(state): State<AppState>,
	mut req: Request,
	next: Next,
) -> Result<Response, AppError> {
	let method = req.method().to_string();
	let path = req.uri().to_string();

	let token = cookie_value(req.headers(), ACCESS_COOKIE).ok_or_else(|| {
		tracing::warn!(method = %method, path = %path, "SessionCheck rejected: missing Access token cookie");
		AppError::Auth(crate::auth::AuthError::InvalidToken)
	})?;

	let claims: SessionClaims = state
		.jwt
		.decode(&token, state.auth_config.jwt_secret.as_ref())
		.inspect_err(|error| {
			tracing::warn!(method = %method, path = %path, error = %error, "SessionCheck rejected: token decode failed");
		})?;

	if claims.typ != "access" {
		tracing::warn!(
			method = %method,
			path = %path,
			session_id = %claims.session_id,
			user_id = %claims.user_id,
			token_type = %claims.typ,
			"SessionCheck rejected: token type is not access"
		);

		return Err(AppError::Auth(crate::auth::AuthError::InvalidToken));
	}

	if !state.sessions.is_active(&claims.session_id).await? {
		tracing::warn!(
			method = %method,
			path = %path,
			session_id = %claims.session_id,
			user_id = %claims.user_id,
			"SessionCheck rejected: session is not active"
		);

		return Err(AppError::Auth(crate::auth::AuthError::InvalidToken));
	}

	tracing::debug!(
		method = %method,
		path = %path,
		session_id = %claims.session_id,
		user_id = %claims.user_id,
		"SessionCheck accepted"
	);

	req.extensions_mut().insert(claims);

	Ok(next.run(req).await)
}

pub async fn socket_authenticate(socket: &SocketRef, state: &SocketState) -> Result<(), String> {
	let Some(token) = cookie_value(&socket.req_parts().headers, ACCESS_COOKIE) else {
		tracing::warn!(socket_id = %socket.id, "SessionCheck rejected: missing Access token cookie");
		return Err("Missing Access token cookie".to_string());
	};

	let claims: SessionClaims = state
		.jwt
		.decode(&token, state.auth_config.jwt_secret.as_ref())
		.inspect_err(|error| {
			tracing::warn!(socket_id = %socket.id, error = %error, "SessionCheck rejected: token decode failed");
		})
		.map_err(|_| "Token decode failed".to_string())?;

	if claims.typ != "access" {
		tracing::warn!(
			socket_id = %socket.id,
			session_id = %claims.session_id,
			user_id = %claims.user_id,
			token_type = %claims.typ,
			"SessionCheck rejected: token type is not access"
		);

		return Err("Token type is not access".to_string());
	}

	let Ok(is_session_active) = state.sessions.is_active(&claims.session_id).await else {
		tracing::warn!(
			socket_id = %socket.id,
			session_id = %claims.session_id,
			user_id = %claims.user_id,
			"SessionCheck rejected: failed to check session activity"
		);

		return Err("Failed to check session activity".to_string());
	};

	if !is_session_active {
		tracing::warn!(
			socket_id = %socket.id,
			session_id = %claims.session_id,
			user_id = %claims.user_id,
			"SessionCheck rejected: session is not active"
		);

		return Err("Session is not active".to_string());
	}

	tracing::debug!(
		socket_id = %socket.id,
		session_id = %claims.session_id,
		user_id = %claims.user_id,
		"SessionCheck accepted"
	);

	Ok(())
}
