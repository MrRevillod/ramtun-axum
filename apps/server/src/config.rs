use std::time::Duration;

use serde::{Deserialize, Serialize};
use thisconfig::{ByteConfig, ConfigItem, TimeConfig};

pub type Config = thisconfig::Config;

pub const DEFAULT_CONFIG_PATH: &str = "config/config.toml";

pub fn load() -> Config {
	Config::builder()
		.add_required_file(DEFAULT_CONFIG_PATH)
		.build()
		.unwrap_or_else(|error| {
			panic!("Failed to load configuration from {DEFAULT_CONFIG_PATH}: {error}")
		})
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ApplicationConfig {
	pub name: Option<String>,
	pub environment: Option<String>,
	#[serde(rename = "graceful-shutdown")]
	pub graceful_shutdown: bool,
}

impl ConfigItem for ApplicationConfig {
	fn key() -> &'static str {
		"application"
	}
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct WebConfig {
	pub host: String,
	pub port: u16,
	#[serde(rename = "router-prefix")]
	pub router_prefix: Option<String>,
	#[serde(rename = "body-limit")]
	pub body_limit: ByteConfig,
	#[serde(rename = "request-timeout")]
	pub request_timeout: RequestTimeoutConfig,
}

impl ConfigItem for WebConfig {
	fn key() -> &'static str {
		"web"
	}
}

impl Default for WebConfig {
	fn default() -> Self {
		Self {
			host: "0.0.0.0".to_string(),
			port: 8000,
			router_prefix: None,
			body_limit: ByteConfig {
				parsed: 10 * 1024 * 1024,
				raw: "10MB".to_string(),
			},
			request_timeout: RequestTimeoutConfig::default(),
		}
	}
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct RequestTimeoutConfig {
	pub enabled: bool,
	pub timeout: TimeConfig,
}

impl Default for RequestTimeoutConfig {
	fn default() -> Self {
		Self {
			enabled: false,
			timeout: TimeConfig {
				parsed: Duration::from_secs(15),
				raw: "15s".to_string(),
			},
		}
	}
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct SocketIoConfig {
	pub ack_timeout: Option<TimeConfig>,
	pub connect_timeout: Option<TimeConfig>,
	pub max_buffer_size: Option<usize>,
	pub max_payload: Option<ByteConfig>,
	pub ping_interval: Option<TimeConfig>,
	pub ping_timeout: Option<TimeConfig>,
	#[serde(rename = "req-path")]
	pub req_path: Option<String>,
	pub transports: Option<Vec<String>>,
	pub parser: SocketIoParser,
	pub ws_read_buffer_size: Option<usize>,
}

impl ConfigItem for SocketIoConfig {
	fn key() -> &'static str {
		"socketio"
	}
}

impl Default for SocketIoConfig {
	fn default() -> Self {
		Self {
			ack_timeout: None,
			connect_timeout: None,
			max_buffer_size: None,
			max_payload: None,
			ping_interval: None,
			ping_timeout: None,
			req_path: None,
			transports: None,
			parser: SocketIoParser::Common,
			ws_read_buffer_size: None,
		}
	}
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SocketIoParser {
	#[default]
	Common,
	MsgPack,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseConfig {
	pub user: String,
	pub password: String,
	pub database: String,
	pub port: String,
	pub host: String,
	pub migrations_path: String,
	pub min_connections: u8,
	pub max_connections: u8,
	pub acquire_timeout_ms: u64,
}

impl ConfigItem for DatabaseConfig {
	fn key() -> &'static str {
		"postgres-db"
	}
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthConfig {
	pub ldap_url: String,
	pub ldap_admin_user: String,
	pub ldap_admin_password: String,
	pub ldap_base_dn: String,
	pub access_exp_minutes: i64,
	pub refresh_exp_days: i64,
	pub jwt_secret: String,
	pub password_sync_api_key: String,
}

impl ConfigItem for AuthConfig {
	fn key() -> &'static str {
		"auth"
	}
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CookieConfig {
	pub http_only: bool,
	pub secure: bool,
	pub path: String,
	pub access_cookie_name: String,
	pub refresh_cookie_name: String,
}

impl ConfigItem for CookieConfig {
	fn key() -> &'static str {
		"cookies"
	}
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct HasherConfig {
	pub cost: u32,
}

impl ConfigItem for HasherConfig {
	fn key() -> &'static str {
		"hasher"
	}
}

impl Default for HasherConfig {
	fn default() -> Self {
		Self { cost: 12 }
	}
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct TracingConfig {
	pub enabled: bool,
	#[serde(rename = "use-env-filter")]
	pub use_env_filter: bool,
	pub filter: String,
	pub format: LogFormat,
	#[serde(rename = "with-fields")]
	pub with_fields: Vec<TracingField>,
	#[serde(rename = "time-style")]
	pub time_style: TimeStyle,
	#[serde(rename = "time-pattern")]
	pub time_pattern: Option<String>,
}

impl ConfigItem for TracingConfig {
	fn key() -> &'static str {
		"tracing"
	}
}

impl Default for TracingConfig {
	fn default() -> Self {
		Self {
			enabled: true,
			use_env_filter: true,
			filter: "info".to_string(),
			format: LogFormat::Full,
			with_fields: vec![TracingField::Target],
			time_style: TimeStyle::System,
			time_pattern: None,
		}
	}
}

impl TracingConfig {
	pub fn has_field(&self, field: TracingField) -> bool {
		self.with_fields.contains(&field)
	}
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LogFormat {
	#[default]
	Full,
	Pretty,
	Compact,
	Dev,
	Json,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum TracingField {
	Target,
	File,
	LineNumber,
	ThreadId,
	ThreadName,
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TimeStyle {
	#[default]
	System,
	Uptime,
	Local,
	Utc,
	None,
}
