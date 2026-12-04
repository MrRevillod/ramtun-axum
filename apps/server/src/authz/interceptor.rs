use crate::{
	auth::SessionClaims,
	authz::{AuthzAction, AuthzError},
	http::AppError,
	state::AppState,
	users::User,
};

use axum::{
	extract::{Request, State},
	middleware::Next,
	response::Response,
};

pub async fn guard(
	State((state, action)): State<(AppState, AuthzAction)>,
	mut req: Request,
	next: Next,
) -> Result<Response, AppError> {
	let method = req.method().to_string();
	let path = req.uri().to_string();

	let claims = req
		.extensions()
		.get::<SessionClaims>()
		.cloned()
		.ok_or_else(|| {
			tracing::warn!(
				method = %method,
				path = %path,
				action = ?action,
				"AuthzGuard rejected: session claims missing"
			);
			AppError::Authz(AuthzError::ActorNotFound("missing claims".to_string()))
		})?;

	let Some(user) = state.user_repository.find_by_id(&claims.user_id).await? else {
		tracing::warn!(
			method = %method,
			path = %path,
			action = ?action,
			user_id = %claims.user_id,
			session_id = %claims.session_id,
			"AuthzGuard rejected: actor not found"
		);

		return Err(AppError::Authz(AuthzError::ActorNotFound(
			claims.user_id.to_string(),
		)));
	};

	state.authz.authorize_role(&user.role, action)?;

	tracing::debug!(
		method = %method,
		path = %path,
		action = ?action,
		user_id = %user.id,
		username = %user.username,
		role = ?user.role,
		"AuthzGuard accepted"
	);

	req.extensions_mut().insert::<User>(user);

	Ok(next.run(req).await)
}
