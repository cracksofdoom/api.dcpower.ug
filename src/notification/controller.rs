use super::{
    model::{ListQuery, Notification},
    repository,
};
use crate::{
    AppState,
    http::{Admin, ApiError, Page, page_args},
};
use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use uuid::Uuid;

pub(super) async fn list(
    State(state): State<AppState>,
    _admin: Admin,
    Query(query): Query<ListQuery>,
) -> Result<Json<Page<Notification>>, ApiError> {
    let (limit, offset) = page_args(query.limit, query.offset)?;
    let total = repository::count(&state).await?;
    let data = repository::recent(&state, limit, offset).await?;
    Ok(Json(Page::new(data, limit, offset, total)))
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
