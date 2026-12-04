use axum::{
	Json,
	body::Bytes,
	extract::{FromRequest, FromRequestParts, Path, Query, Request},
	http::{
		StatusCode,
		header::{CONTENT_TYPE, COOKIE},
		request::Parts,
	},
	response::{IntoResponse, Response},
};
use chrono::{SecondsFormat, Utc};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, value::RawValue};
use thiserror::Error;
use validator::Validate;

use crate::{
	attempts::AttemptError,
	auth::{AuthError, SessionClaims},
	authz::AuthzError,
	banks::QuestionBankError,
	courses::CoursesError,
	quizzes::QuizError,
	users::{User, UsersError},
};

pub type AppResult<T = ApiResponse> = Result<T, AppError>;

#[derive(Debug, Error)]
pub enum AppError {
	#[error(transparent)]
	Quiz(#[from] QuizError),

	#[error(transparent)]
	Users(#[from] UsersError),

	#[error(transparent)]
	Courses(#[from] CoursesError),

	#[error(transparent)]
	QuestionBank(#[from] QuestionBankError),

	#[error(transparent)]
	Auth(#[from] AuthError),

	#[error(transparent)]
	Authz(#[from] AuthzError),

	#[error(transparent)]
	Attempts(#[from] AttemptError),

	#[error("Database error: {0}")]
	Database(#[from] sqlx::Error),

	#[error("IO error: {0}")]
	Io(#[from] std::io::Error),

	#[error("Bad request: {0}")]
	BadRequest(String),

	#[error("{message}")]
	Parse { message: String, details: String },

	#[error("{message}")]
	Validation { message: String, details: Value },

	#[error("Unsupported media type: {0}")]
	UnsupportedMediaType(String),

	#[error("Request body is empty")]
	EmptyBody,

	#[error("Internal Server error")]
	Internal,

	#[error("Not Found")]
	NotFound,
}

impl AppError {
	fn status(&self) -> StatusCode {
		match self {
			Self::Quiz(error) => error.status(),
			Self::Users(error) => error.status(),
			Self::Courses(error) => error.status(),
			Self::QuestionBank(error) => error.status(),
			Self::Auth(error) => error.status(),
			Self::Authz(error) => error.status(),
			Self::Attempts(error) => error.status(),
			Self::Database(_) | Self::Io(_) | Self::Internal => StatusCode::INTERNAL_SERVER_ERROR,
			Self::BadRequest(_)
			| Self::Parse { .. }
			| Self::Validation { .. }
			| Self::EmptyBody => StatusCode::BAD_REQUEST,
			Self::UnsupportedMediaType(_) => StatusCode::UNSUPPORTED_MEDIA_TYPE,
			Self::NotFound => StatusCode::NOT_FOUND,
		}
	}

	fn public_message(&self) -> &str {
		match self {
			Self::Quiz(error) => error.public_message(),
			Self::Users(error) => error.public_message(),
			Self::Courses(error) => error.public_message(),
			Self::QuestionBank(error) => error.public_message(),
			Self::Auth(error) => error.public_message(),
			Self::Authz(error) => error.public_message(),
			Self::Attempts(error) => error.public_message(),
			Self::Database(_) | Self::Io(_) | Self::Internal => "Internal Server Error",
			Self::BadRequest(_) => "Bad Request",
			Self::Parse { message, .. } => message,
			Self::Validation { message, .. } => message,
			Self::EmptyBody => "Request body is empty",
			Self::UnsupportedMediaType(message) => message,
			Self::NotFound => "Not Found",
		}
	}
}

impl IntoResponse for AppError {
	fn into_response(self) -> Response {
		let status = self.status();

		if status.is_server_error() {
			tracing::error!(status = status.as_u16(), error = %self, "HTTP error response");
		} else {
			tracing::warn!(status = status.as_u16(), error = %self, "HTTP error response");
		}

		let response = ApiResponse::status(status).message(self.public_message());

		match &self {
			Self::Parse { details, .. } => response.error(details),
			Self::Validation { details, .. } => response.errors(details),
			_ => response,
		}
		.into_response()
	}
}

#[derive(Debug, Clone)]
pub struct ApiResponse {
	code: StatusCode,
	message: Option<Box<str>>,
	payload: Option<Box<Payload>>,
}

#[derive(Debug, Clone, Default)]
struct Payload {
	data: Option<Box<RawValue>>,
	error: Option<Box<RawValue>>,
	errors: Option<Box<RawValue>>,
}

#[derive(Serialize)]
struct Body<'a> {
	code: u16,
	success: bool,
	message: &'a str,
	timestamp: &'a str,

	#[serde(skip_serializing_if = "Option::is_none")]
	data: Option<&'a RawValue>,

	#[serde(skip_serializing_if = "Option::is_none")]
	error: Option<&'a RawValue>,

	#[serde(skip_serializing_if = "Option::is_none")]
	errors: Option<&'a RawValue>,
}

impl IntoResponse for ApiResponse {
	fn into_response(self) -> Response {
		let timestamp = Utc::now().to_rfc3339_opts(SecondsFormat::Secs, true);
		let message = self
			.message
			.as_deref()
			.unwrap_or_else(|| self.code.canonical_reason().unwrap_or("Unknown"));

		let body = Body {
			code: self.code.as_u16(),
			success: self.code.is_success(),
			message,
			timestamp: &timestamp,
			data: self
				.payload
				.as_ref()
				.and_then(|payload| payload.data.as_deref()),
			error: self
				.payload
				.as_ref()
				.and_then(|payload| payload.error.as_deref()),
			errors: self
				.payload
				.as_ref()
				.and_then(|payload| payload.errors.as_deref()),
		};

		(self.code, Json(body)).into_response()
	}
}

#[allow(non_snake_case)]
impl ApiResponse {
	pub fn status(code: impl TryInto<StatusCode>) -> Self {
		Self {
			code: code.try_into().unwrap_or(StatusCode::INTERNAL_SERVER_ERROR),
			message: None,
			payload: None,
		}
	}

	pub fn Ok() -> Self {
		Self::status(StatusCode::OK)
	}

	pub fn Created() -> Self {
		Self::status(StatusCode::CREATED)
	}

	pub fn message(mut self, message: impl Into<String>) -> Self {
		self.message = Some(message.into().into_boxed_str());
		self
	}

	pub fn data<T: Serialize>(mut self, data: T) -> Self {
		let data = serde_json::value::to_raw_value(&data).unwrap_or_else(|error| {
			eprintln!("Warning: Failed to serialize response 'data' field: {error}");
			RawValue::from_string("\"Serialization failed\"".into()).unwrap_or_default()
		});

		let payload = self.payload.get_or_insert_with(Box::default);
		payload.data = Some(data);

		self
	}

	pub fn error<T: Serialize>(mut self, error: T) -> Self {
		let error = serde_json::value::to_raw_value(&error).unwrap_or_else(|error| {
			eprintln!("Warning: Failed to serialize response 'error' field: {error}");
			RawValue::from_string("\"Serialization failed\"".into()).unwrap_or_default()
		});

		let payload = self.payload.get_or_insert_with(Box::default);
		payload.error = Some(error);

		self
	}

	pub fn errors<T: Serialize>(mut self, errors: T) -> Self {
		let errors = serde_json::value::to_raw_value(&errors).unwrap_or_else(|error| {
			eprintln!("Warning: Failed to serialize response 'errors' field: {error}");
			RawValue::from_string("\"Serialization failed\"".into()).unwrap_or_default()
		});

		let payload = self.payload.get_or_insert_with(Box::default);
		payload.errors = Some(errors);

		self
	}
}

pub struct ApiJson<T>(pub T);

impl<S, T> FromRequest<S> for ApiJson<T>
where
	T: DeserializeOwned + Validate,
	S: Send + Sync,
{
	type Rejection = AppError;

	async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
		let content_type = req
			.headers()
			.get(CONTENT_TYPE)
			.and_then(|value| value.to_str().ok())
			.map(str::to_string);

		let bytes = Bytes::from_request(req, state)
			.await
			.map_err(|rejection| AppError::BadRequest(rejection.body_text()))?;

		if bytes.is_empty() {
			return Err(AppError::EmptyBody);
		}

		let Some(content_type) = content_type else {
			return Err(AppError::UnsupportedMediaType(
				"Expected Content-Type to be application/json".to_string(),
			));
		};

		if !is_json_content_type(&content_type) {
			return Err(AppError::UnsupportedMediaType(
				"Expected Content-Type to be application/json".to_string(),
			));
		}

		let value = serde_json::from_slice::<T>(&bytes).map_err(|_| AppError::Parse {
			message: "Invalid request body".to_string(),
			details: "Failed to deserialize request body to the required type.".to_string(),
		})?;

		value.validate().map_err(|errors| AppError::Validation {
			message: "Invalid request body".to_string(),
			details: format_validator_errors(errors),
		})?;

		Ok(ApiJson(value))
	}
}

fn is_json_content_type(content_type: &str) -> bool {
	let essence = content_type
		.split(';')
		.next()
		.unwrap_or_default()
		.trim()
		.to_ascii_lowercase();

	let Some((type_, subtype)) = essence.split_once('/') else {
		return false;
	};

	type_ == "application" && (subtype == "json" || subtype.ends_with("+json"))
}

pub fn format_validator_errors(errors: validator::ValidationErrors) -> Value {
	let mut formatted_errors = serde_json::Map::new();

	for (field, field_errors) in errors.field_errors() {
		let mut formatted_field_errors = Vec::new();

		for error in field_errors {
			formatted_field_errors.push(serde_json::json!({
				"code": error.code,
				"message": error.message,
			}));
		}

		formatted_errors.insert(field.to_string(), Value::Array(formatted_field_errors));
	}

	Value::Object(formatted_errors)
}

pub struct ApiPath<T>(pub T);

impl<S, T> FromRequestParts<S> for ApiPath<T>
where
	T: DeserializeOwned + Send,
	S: Send + Sync,
{
	type Rejection = AppError;

	async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
		let Path(value) =
			Path::<T>::from_request_parts(parts, state)
				.await
				.map_err(|rejection| {
					let details = rejection.body_text();
					let message = rejected_param_name(&details)
						.map(|name| format!("Invalid parameter format for '{name}'"))
						.unwrap_or_else(|| "Invalid parameter format".to_string());

					AppError::Parse { message, details }
				})?;

		Ok(ApiPath(value))
	}
}

fn rejected_param_name(details: &str) -> Option<&str> {
	let start = details.find('`')? + 1;
	let end = details[start..].find('`')? + start;

	Some(&details[start..end])
}

pub struct ApiQuery<T>(pub T);

impl<S, T> FromRequestParts<S> for ApiQuery<T>
where
	T: DeserializeOwned + Send,
	S: Send + Sync,
{
	type Rejection = AppError;

	async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
		let Query(value) =
			Query::<T>::from_request_parts(parts, state)
				.await
				.map_err(|rejection| AppError::Parse {
					message: "Invalid query parameters".to_string(),
					details: rejection.body_text(),
				})?;

		Ok(ApiQuery(value))
	}
}

pub struct CurrentUser(pub User);

impl<S> FromRequestParts<S> for CurrentUser
where
	S: Send + Sync,
{
	type Rejection = AppError;

	async fn from_request_parts(parts: &mut Parts, _: &S) -> Result<Self, Self::Rejection> {
		parts
			.extensions
			.get::<User>()
			.cloned()
			.map(CurrentUser)
			.ok_or(AppError::Auth(AuthError::InvalidToken))
	}
}

pub struct Claims(pub SessionClaims);

impl<S> FromRequestParts<S> for Claims
where
	S: Send + Sync,
{
	type Rejection = AppError;

	async fn from_request_parts(parts: &mut Parts, _: &S) -> Result<Self, Self::Rejection> {
		parts
			.extensions
			.get::<SessionClaims>()
			.cloned()
			.map(Claims)
			.ok_or(AppError::Auth(AuthError::InvalidToken))
	}
}

pub fn map_payload_too_large(response: Response) -> Response {
	if response.status() != StatusCode::PAYLOAD_TOO_LARGE {
		return response;
	}

	ApiResponse::status(StatusCode::PAYLOAD_TOO_LARGE)
		.message("The request body exceeds the maximum allowed size by the server")
		.into_response()
}

pub fn map_request_timeout(response: Response) -> Response {
	if response.status() != StatusCode::REQUEST_TIMEOUT {
		return response;
	}

	ApiResponse::status(StatusCode::REQUEST_TIMEOUT).into_response()
}

pub async fn not_found(request: Request, next: axum::middleware::Next) -> Response {
	let response = next.run(request).await;

	if response.status() != StatusCode::NOT_FOUND {
		return response;
	}

	let (parts, body) = response.into_parts();
	let bytes = axum::body::to_bytes(body, usize::MAX)
		.await
		.unwrap_or_default();

	if let Ok(json) = serde_json::from_slice::<Value>(&bytes)
		&& json.get("message").is_some()
	{
		return Response::from_parts(parts, axum::body::Body::from(bytes));
	}

	ApiResponse::status(StatusCode::NOT_FOUND)
		.message("The requested resource was not found.")
		.into_response()
}

pub fn cookie_value(headers: &axum::http::HeaderMap, name: &str) -> Option<String> {
	let header = headers.get(COOKIE)?.to_str().ok()?;

	tower_cookies::Cookie::split_parse(header)
		.filter_map(Result::ok)
		.find(|cookie| cookie.name() == name)
		.map(|cookie| cookie.value().to_string())
}
