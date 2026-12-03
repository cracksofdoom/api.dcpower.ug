use super::{
    model::{AdminUser, LoginInput, LoginOutput},
    repository,
};
use crate::{AppState, http::ApiError};
use anyhow::{Context, bail};
use argon2::{
    Argon2, PasswordHash, PasswordHasher, PasswordVerifier,
    password_hash::{SaltString, rand_core::OsRng},
};
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use uuid::Uuid;

const SESSION_SECONDS: u64 = 24 * 60 * 60;

fn token_digest(token: &str) -> String {
    format!("{:x}", Sha256::digest(token.as_bytes()))
}
fn session_key(token: &str) -> String {
    format!("admin:session:{}", token_digest(token))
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
    let password = password.to_owned();
    let hash = tokio::task::spawn_blocking(move || {
        let salt = SaltString::generate(&mut OsRng);
        Argon2::default()
            .hash_password(password.as_bytes(), &salt)
            .map(|hash| hash.to_string())
            .map_err(|error| error.to_string())
    })
    .await
    .context("hash admin password")?
    .map_err(anyhow::Error::msg)?;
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
    let password = input.password;
    let valid = tokio::task::spawn_blocking(move || {
        hash.as_ref()
            .and_then(|hash| PasswordHash::new(hash).ok())
            .is_some_and(|hash| {
                Argon2::default()
                    .verify_password(password.as_bytes(), &hash)
                    .is_ok()
            })
    })
    .await
    .map_err(ApiError::internal)?;
    if !valid {
        return Err(ApiError::Unauthorized);
    }
    let user = credential.ok_or(ApiError::Unauthorized)?;
    let token = format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple());
    let _: () = redis::cmd("SET")
        .arg(session_key(&token))
        .arg(user.id.to_string())
        .arg("EX")
        .arg(SESSION_SECONDS)
        .query_async(&mut redis)
        .await
        .map_err(redis_error)?;
    let _: i64 = redis::cmd("DEL")
        .arg(&key)
        .query_async(&mut redis)
        .await
        .map_err(redis_error)?;
    Ok(LoginOutput {
        access_token: token,
        expires_in: SESSION_SECONDS,
        user: AdminUser {
            id: user.id,
            email: user.email,
        },
    })
}

pub async fn authenticate(state: &AppState, token: &str) -> Result<AdminUser, ApiError> {
    if token.len() != 64 || !token.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(ApiError::Unauthorized);
    }
    let mut redis = state
        .redis
        .get_multiplexed_async_connection()
        .await
        .map_err(redis_error)?;
    let id: Option<String> = redis::cmd("GET")
        .arg(session_key(token))
        .query_async(&mut redis)
        .await
        .map_err(redis_error)?;
    let id = id
        .and_then(|value| Uuid::parse_str(&value).ok())
        .ok_or(ApiError::Unauthorized)?;
    repository::find_active(&state.db, id)
        .await
        .map_err(ApiError::db)?
        .ok_or(ApiError::Unauthorized)
}

pub(super) async fn logout(state: &AppState, token: &str) -> Result<(), ApiError> {
    let mut redis = state
        .redis
        .get_multiplexed_async_connection()
        .await
        .map_err(redis_error)?;
    let _: i64 = redis::cmd("DEL")
        .arg(session_key(token))
        .query_async(&mut redis)
        .await
        .map_err(redis_error)?;
    Ok(())
}

fn redis_error(error: redis::RedisError) -> ApiError {
    tracing::error!(%error, "admin Redis error");
    ApiError::Unavailable("authentication store unavailable".into())
}
