use super::model::Notification;
use crate::{AppState, http::ApiError};
use uuid::Uuid;

pub(super) async fn recent(
    state: &AppState,
    limit: i64,
    offset: i64,
) -> Result<Vec<Notification>, ApiError> {
    sqlx::query_as("SELECT id,order_id,channel,recipient,subject,attempts,next_attempt_at,sent_at,cancelled_at,last_error FROM notification_outbox ORDER BY created_at DESC,id DESC LIMIT $1 OFFSET $2")
        .bind(limit).bind(offset).fetch_all(&state.db).await.map_err(ApiError::db)
}

pub(super) async fn count(state: &AppState) -> Result<i64, ApiError> {
    sqlx::query_scalar("SELECT count(*) FROM notification_outbox")
        .fetch_one(&state.db)
        .await
        .map_err(ApiError::db)
}

pub(super) async fn retry(state: &AppState, id: Uuid) -> Result<bool, ApiError> {
    let result = sqlx::query("UPDATE notification_outbox SET next_attempt_at=now(),last_error=NULL WHERE id=$1 AND sent_at IS NULL AND cancelled_at IS NULL")
        .bind(id).execute(&state.db).await.map_err(ApiError::db)?;
    Ok(result.rows_affected() == 1)
}
