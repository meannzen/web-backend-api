use std::time::Duration;

use anyhow::Context;
use async_trait::async_trait;
use domain::ports::health_indicator::HealthIndicator;
use secrecy::ExposeSecret;
use shared::config::DatabaseSettings;
use sqlx::{PgPool, postgres::PgPoolOptions};

#[derive(Clone)]
pub struct Database {
    pool: PgPool,
}

impl Database {
    pub async fn connect(settings: &DatabaseSettings) -> anyhow::Result<Database> {
        let pool = PgPoolOptions::new()
            .max_connections(settings.max_connections)
            .min_connections(2)
            .acquire_timeout(Duration::from_secs(3))
            .idle_timeout(Duration::from_secs(600))
            .connect(settings.connection_string().expose_secret())
            .await
            .context("failed to connect to the database")?;

        Ok(Database { pool })
    }

    pub fn from_pool(pool: PgPool) -> Self {
        Database { pool }
    }

    pub fn pool(&self) -> &PgPool {
        &self.pool
    }

    pub async fn migrate(&self) -> anyhow::Result<()> {
        sqlx::migrate!("../../migrations")
            .run(&self.pool)
            .await
            .context("failed to run migrations")
    }

    pub async fn close(&self) {
        self.pool.close().await;
    }

    pub async fn ping(&self) -> bool {
        sqlx::query("SELECT 1").execute(&self.pool).await.is_ok()
    }
}

#[async_trait]
impl HealthIndicator for Database {
    async fn ping(&self) -> bool {
        self.ping().await
    }
}
