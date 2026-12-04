use super::{
    model::{AdminUser, LoginInput, LoginOutput},
    repository,
};
use crate::{
    AppState,
    http::ApiError,
    password,
    token::{self, Role},
};
use anyhow::{Context, bail};
use sha2::{Digest, Sha256};
use sqlx::PgPool;

fn token_digest(token: &str) -> String {
    format!("{:x}", Sha256::digest(token.as_bytes()))
}

fn valid_email(email: &str) -> bool {
    email.len() <= 254 && email.contains('@') && !email.chars().any(char::is_whitespace)
}

pub fn normalize_admin_email(email: &str) -> anyhow::Result<String> {
    let email = email.trim().to_lowercase();
    if !valid_email(&email) {
        bail!("admin email is required and must be valid");
    }
    Ok(email)
}

pub async fn create_admin(db: &PgPool, email: &str, password: &str) -> anyhow::Result<()> {
    let email = normalize_admin_email(email)?;
    if password.len() < 12 || password.len() > 1024 {
        bail!("admin password must be 12 to 1024 characters");
    }
    let hash = password::hash(password.to_owned())
        .await
        .map_err(anyhow::Error::msg)
        .context("hash admin password")?;
    repository::insert(db, &email, &hash)
        .await
        .context("create admin user")?;
    Ok(())
}

pub(super) async fn login(state: &AppState, input: LoginInput) -> Result<LoginOutput, ApiError> {
    let email = input.email.trim().to_lowercase();
    if !valid_email(&email) || input.password.is_empty() || input.password.len() > 1024 {
        return Err(ApiError::Unauthorized);
    }
    let mut redis = state
        .redis
        .get_multiplexed_async_connection()
        .await
        .map_err(redis_error)?;
    let key = format!("admin:login:{}", token_digest(&email));
    let attempts: i64 = redis::cmd("INCR")
        .arg(&key)
        .query_async(&mut redis)
        .await
        .map_err(redis_error)?;
    if attempts == 1 {
        let _: bool = redis::cmd("EXPIRE")
            .arg(&key)
            .arg(900)
            .query_async(&mut redis)
            .await
            .map_err(redis_error)?;
    }
    if attempts > 5 {
        return Err(ApiError::TooManyRequests);
    }
    let credential = repository::find_credentials(&state.db, &email)
        .await
        .map_err(ApiError::db)?;
    let hash = credential.as_ref().map(|user| user.password_hash.clone());
    let valid = password::verify(hash, input.password)
        .await
        .map_err(ApiError::internal)?;
    if !valid {
        return Err(ApiError::Unauthorized);
    }
    let user = credential.ok_or(ApiError::Unauthorized)?;
    let token = token::issue(state, user.id, Role::Admin)?;
    let _: i64 = redis::cmd("DEL")
        .arg(&key)
        .query_async(&mut redis)
        .await
        .map_err(redis_error)?;
    Ok(LoginOutput {
        access_token: token,
        expires_in: token::TOKEN_SECONDS as u64,
        user: AdminUser {
            id: user.id,
            email: user.email,
        },
    })
}

pub async fn authenticate(state: &AppState, token: &str) -> Result<AdminUser, ApiError> {
    let claims = token::verify(state, token, Role::Admin).await?;
    repository::find_active(&state.db, claims.sub)
        .await
        .map_err(ApiError::db)?
        .ok_or(ApiError::Unauthorized)
}

pub(super) async fn logout(state: &AppState, token: &str) -> Result<(), ApiError> {
    token::revoke(state, token, Role::Admin).await
}

fn redis_error(error: redis::RedisError) -> ApiError {
    tracing::error!(%error, "admin Redis error");
    ApiError::Unavailable("authentication store unavailable".into())
}
