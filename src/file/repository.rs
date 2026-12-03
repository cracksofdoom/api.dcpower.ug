use crate::{AppState, http::ApiError};
use sqlx::Row;
use uuid::Uuid;

pub(super) async fn insert(
    state: &AppState,
    id: Uuid,
    content_type: &str,
    size: i64,
) -> Result<(), ApiError> {
    sqlx::query("INSERT INTO images(id,content_type,size_bytes) VALUES($1,$2,$3)")
        .bind(id)
        .bind(content_type)
        .bind(size)
        .execute(&state.db)
        .await
        .map_err(ApiError::db)?;
    Ok(())
}

pub(super) async fn content_type(state: &AppState, id: Uuid) -> Result<Option<String>, ApiError> {
    let row = sqlx::query("SELECT content_type FROM images WHERE id=$1")
        .bind(id)
        .fetch_optional(&state.db)
        .await
        .map_err(ApiError::db)?;
    Ok(row.map(|record| record.get("content_type")))
}
