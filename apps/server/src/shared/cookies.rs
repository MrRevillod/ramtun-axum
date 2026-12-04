use crate::{
	config::CookieConfig,
	http::{AppError, AppResult},
};

use chrono::{DateTime, Utc};
use time::OffsetDateTime;
use tower_cookies::cookie::{Cookie, CookieBuilder, Expiration as CookiesExpiration, SameSite};

pub const ACTIVE_ATTEMPT_COOKIE: &str = "RAMTUN_ACTIVE_ATTEMPT";

pub struct CookieManager {
	config: CookieConfig,
}

impl CookieManager {
	pub fn new(config: CookieConfig) -> Self {
		Self { config }
	}

	pub fn build_access_cookie(
		&self,
		value: String,
		exp: DateTime<Utc>,
	) -> AppResult<Cookie<'static>> {
		let expiration = self.format_expiration(exp)?;

		let cookie = CookieBuilder::new(self.config.access_cookie_name.clone(), value)
			.http_only(self.config.http_only)
			.secure(self.config.secure)
			.same_site(SameSite::Strict)
			.path(self.config.path.clone())
			.expires(expiration)
			.build();

		Ok(cookie)
	}

	pub fn build_refresh_cookie(
		&self,
		value: String,
		exp: DateTime<Utc>,
	) -> AppResult<Cookie<'static>> {
		let expiration = self.format_expiration(exp)?;

		let cookie = CookieBuilder::new(self.config.refresh_cookie_name.clone(), value)
			.http_only(self.config.http_only)
			.secure(self.config.secure)
			.same_site(SameSite::Strict)
			.path(self.config.path.clone())
			.expires(expiration)
			.build();

		Ok(cookie)
	}

	pub fn build_active_attempt_cookie(
		&self,
		attempt_id: &str,
		exp: DateTime<Utc>,
	) -> AppResult<Cookie<'static>> {
		let expiration = self.format_expiration(exp)?;

		let cookie = CookieBuilder::new(ACTIVE_ATTEMPT_COOKIE.to_string(), attempt_id.to_string())
			.http_only(self.config.http_only)
			.secure(self.config.secure)
			.same_site(SameSite::Strict)
			.path(self.config.path.clone())
			.expires(expiration)
			.build();

		Ok(cookie)
	}

	pub fn clear_active_attempt_cookie(&self) -> AppResult<Cookie<'static>> {
		let expiration = CookiesExpiration::DateTime(
			OffsetDateTime::from_unix_timestamp(0).unwrap_or_else(|_| OffsetDateTime::now_utc()),
		);

		let cookie = CookieBuilder::new(ACTIVE_ATTEMPT_COOKIE.to_string(), String::new())
			.http_only(self.config.http_only)
			.secure(self.config.secure)
			.same_site(SameSite::Strict)
			.path(self.config.path.clone())
			.expires(expiration)
			.build();

		Ok(cookie)
	}

	pub fn format_expiration(&self, expires: DateTime<Utc>) -> AppResult<CookiesExpiration> {
		let Ok(expiration) = OffsetDateTime::from_unix_timestamp(expires.timestamp()) else {
			tracing::error!("Cookie expiration Datetime convertion error on CookieBuilding");
			return Err(AppError::Internal);
		};

		Ok(CookiesExpiration::DateTime(expiration))
	}
}
