use super::{
    model::{AdminUser, LoginInput, LoginOutput},
    service,
};
use crate::{
    AppState,
    http::{Admin, ApiError},
};
use axum::{
    Json,
    extract::State,
    http::{HeaderMap, StatusCode, header},
};

pub(super) async fn login(
    State(state): State<AppState>,
    Json(input): Json<LoginInput>,
) -> Result<([(header::HeaderName, &'static str); 1], Json<LoginOutput>), ApiError> {
    let result = service::login(&state, input).await?;
    Ok(([(header::CACHE_CONTROL, "no-store")], Json(result)))
}

pub(super) async fn me(admin: Admin) -> Json<AdminUser> {
    Json(admin.0)
}

pub(super) async fn logout(
    State(state): State<AppState>,
    _admin: Admin,
    headers: HeaderMap,
) -> Result<StatusCode, ApiError> {
    let token = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .ok_or(ApiError::Unauthorized)?;
    service::logout(&state, token).await?;
    Ok(StatusCode::NO_CONTENT)
}
