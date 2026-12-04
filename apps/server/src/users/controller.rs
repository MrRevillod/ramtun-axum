use axum::extract::State;

use crate::{
	auth::AuthError,
	http::{ApiJson, ApiPath, ApiQuery, ApiResponse, AppResult, Claims},
	state::AppState,
	users::*,
};

pub async fn get_me(
	State(state): State<AppState>,
	Claims(claims): Claims,
) -> AppResult<ApiResponse> {
	let user = state.users.find_by_id(&claims.user_id).await?;

	Ok(ApiResponse::Ok().data(user))
}

pub async fn list_users(
	State(state): State<AppState>,
	ApiQuery(query): ApiQuery<SearchUsersQuery>,
) -> AppResult<ApiResponse> {
	let users = state.users.list_users(query).await?;

	Ok(ApiResponse::Ok().data(users))
}

pub async fn list_collaborator_candidates(
	State(state): State<AppState>,
	ApiQuery(query): ApiQuery<SearchUsersQuery>,
) -> AppResult<ApiResponse> {
	let users = state.users.list_collaborator_candidates(query).await?;

	Ok(ApiResponse::Ok().data(users))
}

pub async fn set_user_role(
	State(state): State<AppState>,
	ApiPath(user_id): ApiPath<UserId>,
	ApiJson(input): ApiJson<UpdateUserRoleDto>,
) -> AppResult<ApiResponse> {
	state.users.update_role(&user_id, input).await?;

	Ok(ApiResponse::Ok())
}

pub async fn patch_user_password(
	State(state): State<AppState>,
	headers: axum::http::HeaderMap,
	ApiJson(input): ApiJson<UpdatePasswordDto>,
) -> AppResult<ApiResponse> {
	let provided_api_key = headers
		.get("Authorization")
		.and_then(|value| value.to_str().ok())
		.and_then(|value| value.split(' ').nth(1))
		.ok_or_else(|| crate::http::AppError::Auth(AuthError::InvalidToken))?;

	if provided_api_key != state.auth_config.password_sync_api_key {
		return Err(crate::http::AppError::Auth(AuthError::InvalidToken));
	}

	state.users.update_password(input).await?;

	Ok(ApiResponse::Ok())
}
