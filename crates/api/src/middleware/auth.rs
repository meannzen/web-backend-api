use axum::http::{HeaderMap, header};
use axum::{
    extract::{Request, State},
    middleware::Next,
    response::Response,
};
use domain::ports::token::{AuthClaims, TokenService};
use domain::users::model::Role;
use uuid::Uuid;

use crate::{error::AppError, state::AppState};

#[derive(Debug, Clone)]
pub struct AuthUser {
    pub user_id: Uuid,
    pub email: String,
    pub role: Role,
}

impl From<AuthClaims> for AuthUser {
    fn from(c: AuthClaims) -> Self {
        AuthUser {
            user_id: *c.user_id.as_uuid(),
            email: c.email.as_ref().to_string(),
            role: c.role,
        }
    }
}

/// Extracts the bearer token from the `Authorization` header and verifies it.
/// Any failure (missing header, bad token, expired token) is `Unauthorized`.
pub(crate) fn authenticate(
    headers: &HeaderMap,
    tokens: &dyn TokenService,
) -> Result<AuthUser, AppError> {
    let token = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .ok_or(AppError::Unauthorized)?;

    tokens
        .verify(token)
        .map(AuthUser::from)
        .map_err(|_| AppError::Unauthorized)
}

pub async fn auth_middleware(
    State(state): State<AppState>,
    mut req: Request,
    next: Next,
) -> Result<Response, AppError> {
    let user = authenticate(req.headers(), state.tokens.as_ref())?;
    req.extensions_mut().insert(user);
    Ok(next.run(req).await)
}
