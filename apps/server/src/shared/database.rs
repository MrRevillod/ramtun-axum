use sqlx::{PgPool, migrate::Migrator, postgres::PgPoolOptions};
use std::{path::Path, sync::Arc, time::Duration};

use crate::config::DatabaseConfig;
use crate::http::AppResult;

pub type Tx<'a> = sqlx::Transaction<'a, sqlx::Postgres>;

pub struct Database {
	pool: Arc<PgPool>,
}

impl Database {
	pub async fn new(config: &DatabaseConfig) -> Self {
		let pool = PgPoolOptions::new()
			.min_connections(config.min_connections.into())
			.max_connections(config.max_connections.into())
			.acquire_timeout(Duration::from_millis(config.acquire_timeout_ms))
			.connect(&Self::create_uri(config))
			.await
			.inspect_err(|error| {
				tracing::error!("Failed to connect to PostgreSQL database: {}", error);
			})
			.expect("Failed to create database connection pool");

		let migrator = Migrator::new(Path::new(&config.migrations_path))
			.await
			.expect("Failed to initialize migrator");

		migrator
			.run(&pool)
			.await
			.expect("Failed to run database migrations");

		Self {
			pool: Arc::new(pool),
		}
	}

	fn create_uri(config: &DatabaseConfig) -> String {
		format!(
			"postgres://{}:{}@{}:{}/{}",
			config.user, config.password, config.host, config.port, config.database
		)
	}

	pub fn get_pool(&self) -> &PgPool {
		&self.pool
	}

	pub async fn tx(&self) -> AppResult<Tx<'_>> {
		Ok(self.pool.begin().await?)
	}
}

pub struct TransactionManager {
	db: Arc<Database>,
}

impl TransactionManager {
	pub fn new(db: Arc<Database>) -> Self {
		Self { db }
	}

	pub async fn begin(&self) -> AppResult<Tx<'_>> {
		self.db.tx().await
	}
}
