use super::model::Movement;
use crate::{AppState, http::ApiError};
use uuid::Uuid;

pub(super) async fn history(
    state: &AppState,
    id: Uuid,
    limit: i64,
    offset: i64,
) -> Result<Vec<Movement>, ApiError> {
    sqlx::query_as::<_, Movement>(
        "SELECT * FROM inventory_movements WHERE product_id=$1 ORDER BY created_at DESC,id DESC LIMIT $2 OFFSET $3",
    )
    .bind(id)
    .bind(limit)
    .bind(offset)
    .fetch_all(&state.db)
    .await
    .map_err(ApiError::db)
}

pub(super) async fn count(state: &AppState, id: Uuid) -> Result<i64, ApiError> {
    sqlx::query_scalar("SELECT count(*) FROM inventory_movements WHERE product_id=$1")
        .bind(id)
        .fetch_one(&state.db)
        .await
        .map_err(ApiError::db)
}
