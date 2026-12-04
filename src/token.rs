use crate::{AppState, http::ApiError};
use chrono::Utc;
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, encode};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub const TOKEN_SECONDS: i64 = 24 * 60 * 60;
const ISSUER: &str = "dcpower-shop-api";
const AUDIENCE: &str = "dcpower-shop";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Admin,
    Customer,
}

impl Role {
    fn as_str(self) -> &'static str {
        match self {
            Self::Admin => "admin",
            Self::Customer => "customer",
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: Uuid,
    pub role: String,
    pub exp: usize,
    pub iat: usize,
    pub jti: Uuid,
    pub iss: String,
    pub aud: String,
}

fn secret(state: &AppState) -> Result<&str, ApiError> {
    state.config.jwt_secret.as_deref().ok_or(ApiError::Internal)
}

pub fn issue(state: &AppState, id: Uuid, role: Role) -> Result<String, ApiError> {
    let now = Utc::now().timestamp();
    let claims = Claims {
        sub: id,
        role: role.as_str().into(),
        iat: now as usize,
        exp: (now + TOKEN_SECONDS) as usize,
        jti: Uuid::new_v4(),
        iss: ISSUER.into(),
        aud: AUDIENCE.into(),
    };
    encode(
        &Header::new(Algorithm::HS256),
        &claims,
        &EncodingKey::from_secret(secret(state)?.as_bytes()),
    )
    .map_err(ApiError::internal)
}

pub async fn verify(state: &AppState, token: &str, role: Role) -> Result<Claims, ApiError> {
    let mut validation = Validation::new(Algorithm::HS256);
    validation.set_issuer(&[ISSUER]);
    validation.set_audience(&[AUDIENCE]);
    let claims = decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret(state)?.as_bytes()),
        &validation,
    )
    .map_err(|_| ApiError::Unauthorized)?
    .claims;
    if claims.role != role.as_str() {
        return Err(ApiError::Unauthorized);
    }
    let mut connection = state
        .redis
        .get_multiplexed_async_connection()
        .await
        .map_err(ApiError::internal)?;
    let revoked: bool = redis::cmd("EXISTS")
        .arg(format!("jwt:revoked:{}", claims.jti))
        .query_async(&mut connection)
        .await
        .map_err(ApiError::internal)?;
    if revoked {
        return Err(ApiError::Unauthorized);
    }
    Ok(claims)
}

pub async fn revoke(state: &AppState, token: &str, role: Role) -> Result<(), ApiError> {
    let claims = verify(state, token, role).await?;
    let ttl = (claims.exp as i64 - Utc::now().timestamp()).max(1);
    let mut connection = state
        .redis
        .get_multiplexed_async_connection()
        .await
        .map_err(ApiError::internal)?;
    let _: () = redis::cmd("SET")
        .arg(format!("jwt:revoked:{}", claims.jti))
        .arg("1")
        .arg("EX")
        .arg(ttl)
        .query_async(&mut connection)
        .await
        .map_err(ApiError::internal)?;
    Ok(())
}
