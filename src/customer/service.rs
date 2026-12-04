use super::{
    model::{CustomerCredential, CustomerUser, LoginInput, LoginOutput, RegisterInput},
    repository,
};
use crate::{
    AppState,
    http::ApiError,
    password,
    token::{self, Role},
};
use sha2::{Digest, Sha256};

fn email(raw: &str) -> Result<String, ApiError> {
    let value = raw.trim().to_lowercase();
    if value.len() > 254
        || value
            .split_once('@')
            .is_none_or(|(local, domain)| local.is_empty() || domain.is_empty())
        || value.chars().any(char::is_whitespace)
    {
        return Err(ApiError::BadRequest("Enter a valid email address".into()));
    }
    Ok(value)
}

fn output(state: &AppState, user: CustomerUser) -> Result<LoginOutput, ApiError> {
    Ok(LoginOutput {
        access_token: token::issue(state, user.id, Role::Customer)?,
        expires_in: token::TOKEN_SECONDS as u64,
        user,
    })
}

pub(super) async fn register(
    state: &AppState,
    input: RegisterInput,
) -> Result<LoginOutput, ApiError> {
    let email = email(&input.email)?;
    if !(12..=1024).contains(&input.password.len()) {
        return Err(ApiError::BadRequest(
            "Password must be at least 12 characters".into(),
        ));
    }
    let phone = input
        .phone
        .as_deref()
        .map(|phone| {
            crate::payment::normalize_ugandan_phone(phone)
                .ok_or_else(|| ApiError::BadRequest("Enter a valid Ugandan phone number".into()))
        })
        .transpose()?;
    let hash = password::hash(input.password)
        .await
        .map_err(ApiError::internal)?;
    let user = repository::insert(&state.db, &email, phone.as_deref(), &hash)
        .await
        .map_err(|error| {
            if error
                .as_database_error()
                .and_then(|db| db.code())
                .as_deref()
                == Some("23505")
            {
                ApiError::Conflict("An account with this email already exists".into())
            } else {
                ApiError::db(error)
            }
        })?;
    output(state, user)
}

pub(super) async fn login(state: &AppState, input: LoginInput) -> Result<LoginOutput, ApiError> {
    let email = email(&input.email).map_err(|_| ApiError::Unauthorized)?;
    let mut redis = state
        .redis
        .get_multiplexed_async_connection()
        .await
        .map_err(ApiError::internal)?;
    let key = format!("customer:login:{:x}", Sha256::digest(email.as_bytes()));
    let attempts: i64 = redis::cmd("INCR")
        .arg(&key)
        .query_async(&mut redis)
        .await
        .map_err(ApiError::internal)?;
    if attempts == 1 {
        let _: bool = redis::cmd("EXPIRE")
            .arg(&key)
            .arg(900)
            .query_async(&mut redis)
            .await
            .map_err(ApiError::internal)?;
    }
    if attempts > 5 {
        return Err(ApiError::TooManyRequests);
    }
    let credentials = repository::credentials(&state.db, &email)
        .await
        .map_err(ApiError::db)?;
    let hash = credentials.as_ref().map(|item| item.password_hash.clone());
    if !password::verify(hash, input.password)
        .await
        .map_err(ApiError::internal)?
    {
        return Err(ApiError::Unauthorized);
    }
    let CustomerCredential {
        id, email, phone, ..
    } = credentials.ok_or(ApiError::Unauthorized)?;
    let _: i64 = redis::cmd("DEL")
        .arg(&key)
        .query_async(&mut redis)
        .await
        .map_err(ApiError::internal)?;
    output(state, CustomerUser { id, email, phone })
}

pub async fn authenticate(state: &AppState, bearer: &str) -> Result<CustomerUser, ApiError> {
    let claims = token::verify(state, bearer, Role::Customer).await?;
    repository::find_active(&state.db, claims.sub)
        .await
        .map_err(ApiError::db)?
        .ok_or(ApiError::Unauthorized)
}
