use super::{
    model::{Adjustment, ListQuery, Movement},
    repository, service,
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

pub(super) async fn adjust(
    State(state): State<AppState>,
    _admin: Admin,
    Path(id): Path<Uuid>,
    Json(body): Json<Adjustment>,
) -> Result<(StatusCode, Json<Movement>), ApiError> {
    let movement = service::adjust_stock(&state, id, body).await?;
    Ok((StatusCode::CREATED, Json(movement)))
}

pub(super) async fn history(
    State(state): State<AppState>,
    _admin: Admin,
    Path(id): Path<Uuid>,
    Query(query): Query<ListQuery>,
) -> Result<Json<Page<Movement>>, ApiError> {
    let (limit, offset) = page_args(query.limit, query.offset)?;
    let total = repository::count(&state, id).await?;
    let data = repository::history(&state, id, limit, offset).await?;
    Ok(Json(Page::new(data, limit, offset, total)))
}
