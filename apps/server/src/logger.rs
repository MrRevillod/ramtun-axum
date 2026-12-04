use std::time::Duration;

use axum::{body::Body, extract::Request, response::Response};
use tower_http::classify::{ServerErrorsAsFailures, SharedClassifier};
use tower_http::trace::{MakeSpan, OnRequest, OnResponse, TraceLayer};
use tracing::Span;

#[allow(non_snake_case)]
pub fn LoggerLayer() -> TraceLayer<
	SharedClassifier<ServerErrorsAsFailures>,
	impl MakeSpan<Body> + Clone,
	impl OnRequest<Body> + Clone,
	impl OnResponse<Body> + Clone,
> {
	TraceLayer::new_for_http()
		.on_request(|req: &Request, _: &Span| {
			tracing::info!(
				"HTTP - METHOD: [{}] - PATH: [{}]",
				req.method(),
				req.uri().path()
			);
		})
		.on_response(|res: &Response, latency: Duration, _: &Span| {
			tracing::info!(
				"HTTP - STATUS: [{}] - LATENCY: [{}ms]",
				res.status().as_u16(),
				latency.as_millis()
			);
		})
}
