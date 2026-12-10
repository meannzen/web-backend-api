use std::sync::Arc;

use axum::{
    Json,
    extract::{FromRef, FromRequest, FromRequestParts, Request},
    http::{header, request::Parts},
};
use domain::ports::token::TokenService;
use domain::users::model::Role;
use serde::de::DeserializeOwned;
use validator::Validate;

use crate::dtos::common::{ApiSortDirection, ApiSortField};
use crate::error::AppError;
use crate::middleware::auth::{AuthUser, authenticate};

pub struct ValidatedJson<T>(pub T);

impl<T, S> FromRequest<S> for ValidatedJson<T>
where
    T: DeserializeOwned + Validate,
    S: Send + Sync,
{
    type Rejection = AppError;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        let Json(value) = Json::<T>::from_request(req, state)
            .await
            .map_err(|e| AppError::Validation(e.body_text()))?;

        value.validate().map_err(|e| {
            let fields = e
                .field_errors()
                .iter()
                .map(|(field, errors)| {
                    let messages = errors
                        .iter()
                        .map(|e| {
                            e.message
                                .as_ref()
                                .map(|m| m.to_string())
                                .unwrap_or_else(|| e.code.to_string())
                        })
                        .collect();
                    (field.to_string(), messages)
                })
                .collect();
            AppError::ValidationFields(fields)
        })?;

        Ok(ValidatedJson(value))
    }
}

impl<S> FromRequestParts<S> for AuthUser
where
    S: Send + Sync,
    Arc<dyn TokenService>: FromRef<S>,
{
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        // Fast path: if middleware already decoded and inserted AuthUser into extensions
        if let Some(user) = parts.extensions.get::<AuthUser>() {
            return Ok(user.clone());
        }

        // Fall back: verify the Authorization header directly
        let tokens = Arc::<dyn TokenService>::from_ref(state);
        authenticate(&parts.headers, tokens.as_ref())
    }
}

#[derive(Debug, Clone)]
pub struct MaybeAuthUser(pub Option<AuthUser>);

impl<S> FromRequestParts<S> for MaybeAuthUser
where
    S: Send + Sync,
    Arc<dyn TokenService>: FromRef<S>,
{
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        if !parts.headers.contains_key(header::AUTHORIZATION) {
            return Ok(MaybeAuthUser(None));
        }
        let user = AuthUser::from_request_parts(parts, state).await?;
        Ok(MaybeAuthUser(Some(user)))
    }
}

#[derive(Debug, Clone)]
pub struct RequireAdmin(pub AuthUser);

impl<S> FromRequestParts<S> for RequireAdmin
where
    S: Send + Sync,
    Arc<dyn TokenService>: FromRef<S>,
{
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let user = AuthUser::from_request_parts(parts, state).await?;
        if user.role != Role::Admin {
            return Err(AppError::Forbidden);
        }
        Ok(RequireAdmin(user))
    }
}

pub struct Pagination<F = crate::dtos::common::EmptyFilter, S = ApiSortField, D = ApiSortDirection>
{
    pub limit: u32,
    pub after: Option<String>,
    pub filter: F,
    pub sort_by: S,
    pub sort_direction: D,
}

impl<F, S, T, D> FromRequestParts<T> for Pagination<F, S, D>
where
    T: Send + Sync,
    F: DeserializeOwned,
    S: DeserializeOwned + Default,
    D: DeserializeOwned + Default,
{
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &T) -> Result<Self, Self::Rejection> {
        let axum::extract::Query(params) = axum::extract::Query::<
            crate::dtos::common::CursorPaginationParams<F, S, D>,
        >::from_request_parts(parts, state)
        .await
        .map_err(|e| AppError::Validation(e.to_string()))?;

        Ok(Pagination {
            limit: params.limit.clamp(1, 100),
            after: params.after,
            filter: params.filter,
            sort_by: params.sort_by,
            sort_direction: params.sort_direction,
        })
    }
}
