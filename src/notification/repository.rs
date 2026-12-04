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
    let result = sqlx::query(
        "UPDATE notification_outbox n \
         SET sent_at=NULL,next_attempt_at=now(),last_error=NULL \
         WHERE n.id=$1 AND n.cancelled_at IS NULL \
           AND EXISTS (SELECT 1 FROM orders o WHERE o.id=n.order_id AND o.status <> 'cancelled') \
           AND (n.invoice_id IS NULL OR EXISTS (SELECT 1 FROM invoices i WHERE i.id=n.invoice_id AND i.status='issued')) \
           AND (n.receipt_id IS NULL OR EXISTS (SELECT 1 FROM receipts r WHERE r.id=n.receipt_id AND r.status='issued'))",
    )
    .bind(id)
    .execute(&state.db)
    .await
    .map_err(ApiError::db)?;
    if result.rows_affected() == 1 {
        return Ok(true);
    }
    let exists: bool =
        sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM notification_outbox WHERE id=$1)")
            .bind(id)
            .fetch_one(&state.db)
            .await
            .map_err(ApiError::db)?;
    if exists {
        return Err(ApiError::Conflict(
            "This notification cannot be resent because its order or document is cancelled".into(),
        ));
    }
    Ok(false)
}
