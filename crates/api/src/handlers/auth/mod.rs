use std::sync::Arc;

use axum::{Json, extract::State, http::StatusCode};
use domain::ports::token::AuthClaims;
use domain::users::service::UserService;

use crate::AppResult;
use crate::dtos::auth::{LoginRequest, RegisterRequest, TokenResponse};
use crate::dtos::user::UserResponse;
use crate::error::AppError;
use crate::extractors::ValidatedJson;
use crate::state::AppState;

#[utoipa::path(
    post,
    path = "/api/v1/auth/register",
    tag = "Auth",
    request_body = RegisterRequest,
    responses(
        (status = 201, description = "User registered", body = UserResponse),
        (status = 400, description = "Invalid input", body = crate::dtos::common::ErrorResponse),
        (status = 409, description = "Email already taken", body = crate::dtos::common::ErrorResponse),
    )
)]
#[axum::debug_handler(state = crate::state::AppState)]
pub async fn register(
    State(user_service): State<Arc<UserService>>,
    ValidatedJson(req): ValidatedJson<RegisterRequest>,
) -> AppResult<(StatusCode, Json<UserResponse>)> {
    let user = user_service
        .register(&req.email, req.password, req.first_name, req.last_name)
        .await?;
    Ok((StatusCode::CREATED, Json(UserResponse::from(user))))
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/login",
    tag = "Auth",
    request_body = LoginRequest,
    responses(
        (status = 200, description = "Login successful", body = TokenResponse),
        (status = 401, description = "Invalid credentials", body = crate::dtos::common::ErrorResponse),
    )
)]
#[axum::debug_handler(state = crate::state::AppState)]
pub async fn login(
    State(state): State<AppState>,
    ValidatedJson(req): ValidatedJson<LoginRequest>,
) -> AppResult<Json<TokenResponse>> {
    let user = state
        .user_service
        .authenticate(&req.email, req.password)
        .await?;

    let token = state
        .tokens
        .issue(&AuthClaims {
            user_id: user.id().clone(),
            email: user.email().clone(),
            role: user.role().clone(),
        })
        .map_err(|e| AppError::Internal(anyhow::Error::new(e).context("failed to issue token")))?;

    Ok(Json(TokenResponse { token }))
}
