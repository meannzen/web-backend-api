use crate::users::model::{Email, Role, UserId};

/// Identity carried by an access token.
#[derive(Debug, Clone)]
pub struct AuthClaims {
    pub user_id: UserId,
    pub email: Email,
    pub role: Role,
}

#[derive(Debug, thiserror::Error)]
pub enum TokenError {
    #[error("invalid token")]
    Invalid,
    #[error("token expired")]
    Expired,
    #[error(transparent)]
    Internal(#[from] anyhow::Error),
}

/// Issues and verifies access tokens.
pub trait TokenService: Send + Sync + 'static {
    fn issue(&self, claims: &AuthClaims) -> Result<String, TokenError>;
    fn verify(&self, token: &str) -> Result<AuthClaims, TokenError>;
}
