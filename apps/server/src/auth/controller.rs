use axum::extract::State;
use chrono::Utc;
use tower_cookies::Cookies;

use crate::{
	auth::*,
	http::{ApiJson, ApiResponse, AppError, AppResult, Claims},
	state::AppState,
};

pub const REFRESH_COOKIE: &str = "RAMTUN_REFRESH_TOKEN";

pub async fn login(
	State(state): State<AppState>,
	cookies: Cookies,
	ApiJson(dto): ApiJson<LoginDto>,
) -> AppResult<ApiResponse> {
	let LoginResponse {
		user,
		access_token,
		access_token_exp,
		refresh_token,
		refresh_token_exp,
	} = state.auth.login(&dto).await?;

	tracing::info!("User login attempt for username: {}", dto.username);

	let access_cookie = state
		.cookies
		.build_access_cookie(access_token, access_token_exp)?;

	let refresh_cookie = state
		.cookies
		.build_refresh_cookie(refresh_token, refresh_token_exp)?;

	cookies.add(access_cookie);
	cookies.add(refresh_cookie);

	Ok(ApiResponse::Ok().data(user))
}

pub async fn refresh(State(state): State<AppState>, cookies: Cookies) -> AppResult<ApiResponse> {
	let Some(refresh_cookie) = cookies.get(REFRESH_COOKIE) else {
		return Err(AppError::Auth(AuthError::InvalidToken));
	};

	let token = refresh_cookie.value().to_string();

	let RefreshResponse {
		access_token,
		access_token_exp,
	} = state.auth.refresh(&token).await?;

	let access_cookie = state
		.cookies
		.build_access_cookie(access_token, access_token_exp)?;

	cookies.add(access_cookie);

	Ok(ApiResponse::Ok())
}

pub async fn logout(
	State(state): State<AppState>,
	cookies: Cookies,
	Claims(claims): Claims,
) -> AppResult<ApiResponse> {
	state.auth.logout(&claims.session_id).await?;

	let access_cookie = state.cookies.build_access_cookie("".into(), Utc::now())?;

	let refresh_cookie = state.cookies.build_refresh_cookie("".into(), Utc::now())?;

	cookies.remove(access_cookie);
	cookies.remove(refresh_cookie);

	Ok(ApiResponse::Ok().message("Sesión cerrada correctamente"))
}
