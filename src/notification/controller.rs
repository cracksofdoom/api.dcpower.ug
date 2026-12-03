use super::{model::Notification, repository};
use crate::{
    AppState,
    http::{Admin, ApiError},
};
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use uuid::Uuid;

pub(super) async fn list(
    State(state): State<AppState>,
    _admin: Admin,
) -> Result<Json<Vec<Notification>>, ApiError> {
    Ok(Json(repository::recent(&state).await?))
}

pub(super) async fn retry(
    State(state): State<AppState>,
    _admin: Admin,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, ApiError> {
    if repository::retry(&state, id).await? {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(ApiError::NotFound)
    }
}
