use super::model::Movement;
use crate::{AppState, http::ApiError};
use uuid::Uuid;

pub(super) async fn history(state: &AppState, id: Uuid) -> Result<Vec<Movement>, ApiError> {
    sqlx::query_as::<_, Movement>(
        "SELECT * FROM inventory_movements WHERE product_id=$1 ORDER BY created_at DESC LIMIT 100",
    )
    .bind(id)
    .fetch_all(&state.db)
    .await
    .map_err(ApiError::db)
}
