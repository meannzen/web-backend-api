use std::time::{Duration, SystemTime, UNIX_EPOCH};

use domain::ports::token::{AuthClaims, TokenError, TokenService};
use domain::users::model::{Email, Role, UserId};
use jsonwebtoken::errors::ErrorKind;
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, encode};
use secrecy::{ExposeSecret, SecretString};
use serde::{Deserialize, Deserializer, Serialize};
use uuid::Uuid;

pub const JWT_ISSUER: &str = "web-backend";
pub const JWT_AUDIENCE: &str = "web-backend-api";
const ACCESS_TOKEN_TTL: Duration = Duration::from_secs(15 * 60);

fn deserialize_aud<'de, D>(deserializer: D) -> Result<Vec<String>, D::Error>
where
    D: Deserializer<'de>,
{
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum OneOrMany {
        One(String),
        Many(Vec<String>),
    }
    Ok(match OneOrMany::deserialize(deserializer)? {
        OneOrMany::One(s) => vec![s],
        OneOrMany::Many(v) => v,
    })
}

/// JWT payload. Field names and order are the token wire format; keep them stable.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Claims {
    sub: Uuid,
    email: String,
    /// Lowercase role name (`Role::as_str`), e.g. "user".
    role: String,
    iss: String,
    #[serde(deserialize_with = "deserialize_aud")]
    aud: Vec<String>,
    exp: usize,
    iat: usize,
}

fn make_validation() -> Validation {
    let mut v = Validation::new(Algorithm::HS256);
    v.set_issuer(&[JWT_ISSUER]);
    v.set_audience(&[JWT_AUDIENCE]);
    v.leeway = 30;
    v
}

/// HS256 JWT implementation of [`TokenService`].
///
/// The secret is optional to match the configuration: without one, issuing
/// fails with [`TokenError::Internal`] and every token is rejected as invalid.
pub struct JwtTokenService {
    secret: Option<SecretString>,
    ttl: Duration,
}

impl JwtTokenService {
    pub fn new(secret: Option<SecretString>) -> Self {
        Self {
            secret,
            ttl: ACCESS_TOKEN_TTL,
        }
    }
}

fn now_secs() -> usize {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as usize
}

impl TokenService for JwtTokenService {
    fn issue(&self, claims: &AuthClaims) -> Result<String, TokenError> {
        let secret = self
            .secret
            .as_ref()
            .ok_or_else(|| TokenError::Internal(anyhow::anyhow!("jwt_secret not configured")))?;

        let now = now_secs();
        let claims = Claims {
            sub: *claims.user_id.as_uuid(),
            email: claims.email.as_ref().to_string(),
            role: claims.role.as_str().to_string(),
            iss: JWT_ISSUER.to_string(),
            aud: vec![JWT_AUDIENCE.to_string()],
            iat: now,
            exp: now + self.ttl.as_secs() as usize,
        };

        encode(
            &Header::new(Algorithm::HS256),
            &claims,
            &EncodingKey::from_secret(secret.expose_secret().as_bytes()),
        )
        .map_err(|e| TokenError::Internal(anyhow::anyhow!(e).context("failed to encode jwt")))
    }

    fn verify(&self, token: &str) -> Result<AuthClaims, TokenError> {
        let secret = self.secret.as_ref().ok_or(TokenError::Invalid)?;

        let data = decode::<Claims>(
            token,
            &DecodingKey::from_secret(secret.expose_secret().as_bytes()),
            &make_validation(),
        )
        .map_err(|e| match e.kind() {
            ErrorKind::ExpiredSignature => TokenError::Expired,
            _ => TokenError::Invalid,
        })?;

        let claims = data.claims;
        Ok(AuthClaims {
            user_id: UserId::from(claims.sub),
            email: Email::parse(&claims.email).map_err(|_| TokenError::Invalid)?,
            role: claims
                .role
                .parse::<Role>()
                .map_err(|_| TokenError::Invalid)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SECRET: &str = "unit-test-secret-key-at-least-32-chars!!";

    fn service(secret: &str) -> JwtTokenService {
        JwtTokenService::new(Some(SecretString::from(secret)))
    }

    fn claims() -> AuthClaims {
        AuthClaims {
            user_id: UserId::from(Uuid::from_u128(42)),
            email: Email::parse("alice@example.com").unwrap(),
            role: Role::Admin,
        }
    }

    fn raw_token(secret: &str, exp: usize, role: &str) -> String {
        let payload = serde_json::json!({
            "sub": Uuid::from_u128(42),
            "email": "alice@example.com",
            "role": role,
            "iss": JWT_ISSUER,
            "aud": JWT_AUDIENCE,
            "exp": exp,
            "iat": 0,
        });
        encode(
            &Header::new(Algorithm::HS256),
            &payload,
            &EncodingKey::from_secret(secret.as_bytes()),
        )
        .unwrap()
    }

    #[test]
    fn issue_then_verify_round_trips() {
        let svc = service(SECRET);
        let token = svc.issue(&claims()).unwrap();
        let back = svc.verify(&token).unwrap();
        assert_eq!(back.user_id.as_uuid(), claims().user_id.as_uuid());
        assert_eq!(back.email.as_ref(), "alice@example.com");
        assert_eq!(back.role, Role::Admin);
    }

    #[test]
    fn issued_token_has_expected_header_and_claims() {
        use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};

        let token = service(SECRET).issue(&claims()).unwrap();
        let parts: Vec<&str> = token.split('.').collect();
        let header: serde_json::Value =
            serde_json::from_slice(&URL_SAFE_NO_PAD.decode(parts[0]).unwrap()).unwrap();
        let payload: serde_json::Value =
            serde_json::from_slice(&URL_SAFE_NO_PAD.decode(parts[1]).unwrap()).unwrap();

        assert_eq!(header["alg"], "HS256");
        assert_eq!(payload["sub"], Uuid::from_u128(42).to_string());
        assert_eq!(payload["email"], "alice@example.com");
        assert_eq!(payload["role"], "admin");
        assert_eq!(payload["iss"], "web-backend");
        assert_eq!(payload["aud"], serde_json::json!(["web-backend-api"]));
        let ttl = payload["exp"].as_u64().unwrap() - payload["iat"].as_u64().unwrap();
        assert_eq!(ttl, 15 * 60);
    }

    #[test]
    fn hand_built_token_with_string_audience_verifies() {
        let token = raw_token(SECRET, 9_999_999_999, "user");
        let back = service(SECRET).verify(&token).unwrap();
        assert_eq!(back.role, Role::User);
    }

    #[test]
    fn wrong_secret_is_invalid() {
        let token = service("another-secret-key-that-is-long-enough")
            .issue(&claims())
            .unwrap();
        assert!(matches!(
            service(SECRET).verify(&token),
            Err(TokenError::Invalid)
        ));
    }

    #[test]
    fn expired_token_is_expired() {
        // Past the 30s validation leeway.
        let token = raw_token(SECRET, now_secs() - 120, "user");
        assert!(matches!(
            service(SECRET).verify(&token),
            Err(TokenError::Expired)
        ));
    }

    #[test]
    fn unknown_role_is_invalid() {
        let token = raw_token(SECRET, 9_999_999_999, "superuser");
        assert!(matches!(
            service(SECRET).verify(&token),
            Err(TokenError::Invalid)
        ));
    }

    #[test]
    fn garbage_is_invalid() {
        assert!(matches!(
            service(SECRET).verify("not-a-jwt"),
            Err(TokenError::Invalid)
        ));
    }

    #[test]
    fn missing_secret() {
        let svc = JwtTokenService::new(None);
        assert!(matches!(svc.issue(&claims()), Err(TokenError::Internal(_))));
        let token = service(SECRET).issue(&claims()).unwrap();
        assert!(matches!(svc.verify(&token), Err(TokenError::Invalid)));
    }
}
