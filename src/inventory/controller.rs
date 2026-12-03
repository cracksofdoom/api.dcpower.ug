use super::{
    model::{Adjustment, Movement},
    repository, service,
};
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
) -> Result<Json<Vec<Movement>>, ApiError> {
    Ok(Json(repository::history(&state, id).await?))
}
