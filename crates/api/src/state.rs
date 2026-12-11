use std::sync::Arc;

use axum::extract::FromRef;
use domain::ports::health_indicator::HealthIndicator;
use domain::ports::token::TokenService;
use domain::users::service::UserService;
use infra::database::Postgres;
use infra::repositories::user_repository::PgUserRepository;
use infra::security::jwt::JwtTokenService;
use infra::security::password_hasher::Argon2PasswordHasher;
use shared::config::Config;

#[derive(Clone, FromRef)]
pub struct AppState {
    pub config: Arc<Config>,
    pub db: Arc<dyn HealthIndicator>,
    pub user_service: Arc<UserService>,
    pub tokens: Arc<dyn TokenService>,
}

impl AppState {
    pub fn new(config: Config, db: Postgres) -> Self {
        let user_repo = Arc::new(PgUserRepository::new(db.pool().clone()));
        let hasher = Arc::new(Argon2PasswordHasher::new());
        let tokens = Arc::new(JwtTokenService::new(config.application.jwt_secret.clone()));
        AppState {
            config: Arc::new(config),
            db: Arc::new(db),
            user_service: Arc::new(UserService::new(user_repo, hasher)),
            tokens,
        }
    }

    pub fn new_test(
        config: Config,
        db: impl HealthIndicator + 'static,
        user_service: Arc<UserService>,
        tokens: Arc<dyn TokenService>,
    ) -> Self {
        AppState {
            config: Arc::new(config),
            db: Arc::new(db),
            user_service,
            tokens,
        }
    }
}
