use socketioxide::{
	ParserConfig, SocketIo, TransportType,
	extract::{SocketRef, State},
	handler::ConnectHandler,
	layer::SocketIoLayer,
	socket::DisconnectReason,
};

use crate::{
	auth::socket_authenticate,
	config::{SocketIoConfig, SocketIoParser, WebConfig},
	state::SocketState,
};

pub fn build(
	web: &WebConfig,
	config: &SocketIoConfig,
	state: SocketState,
) -> (SocketIoLayer, SocketIo) {
	let mut builder = SocketIo::builder().with_state(state);

	if let Some(ack_timeout) = &config.ack_timeout {
		builder = builder.ack_timeout(ack_timeout.parsed);
	}

	if let Some(connect_timeout) = &config.connect_timeout {
		builder = builder.connect_timeout(connect_timeout.parsed);
	}

	if let Some(max_buffer_size) = config.max_buffer_size {
		builder = builder.max_buffer_size(max_buffer_size);
	}

	if let Some(max_payload) = &config.max_payload {
		builder = builder.max_payload(max_payload.parsed as u64);
	}

	if let Some(ping_interval) = &config.ping_interval {
		builder = builder.ping_interval(ping_interval.parsed);
	}

	if let Some(ping_timeout) = &config.ping_timeout {
		builder = builder.ping_timeout(ping_timeout.parsed);
	}

	let req_path = config.req_path.clone().unwrap_or_else(|| {
		let prefix = web.router_prefix.as_deref().unwrap_or_default();

		format!("{prefix}/socket.io")
	});

	builder = builder.req_path(req_path);

	if let Some(transports) = &config.transports {
		let parsed = transports
			.iter()
			.filter_map(|transport| match transport.as_str() {
				"polling" => Some(TransportType::Polling),
				"websocket" => Some(TransportType::Websocket),
				_ => None,
			})
			.collect::<Vec<_>>();

		match parsed.len() {
			1 => builder = builder.transports([parsed[0]]),
			2 => builder = builder.transports([parsed[0], parsed[1]]),
			_ => {}
		}
	}

	builder = match config.parser {
		SocketIoParser::Common => builder.with_parser(ParserConfig::common()),
		SocketIoParser::MsgPack => builder.with_parser(ParserConfig::msgpack()),
	};

	if let Some(ws_read_buffer_size) = config.ws_read_buffer_size {
		builder = builder.ws_read_buffer_size(ws_read_buffer_size);
	}

	let (layer, io) = builder.build_layer();

	io.ns("/attempts", on_connect.with(session_middleware));

	(layer, io)
}

async fn session_middleware(
	socket: SocketRef,
	State(state): State<SocketState>,
) -> Result<(), String> {
	socket_authenticate(&socket, &state).await
}

async fn on_connect(socket: SocketRef) {
	tracing::info!("New socket /attempts connection: {}", socket.id);

	socket.emit("attempts:connected", "OK").ok();

	socket.on_disconnect(async |socket: SocketRef, reason: DisconnectReason| {
		tracing::info!(
			"Socket /attempts disconnected: {} ({:?})",
			socket.id,
			reason
		);
	});
}
