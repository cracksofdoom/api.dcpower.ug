use super::model::Notification;
use crate::{AppState, http::ApiError};
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

pub(super) async fn insert(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    channel: &str,
    recipient: &str,
    subject: &str,
    body: &str,
) -> Result<(), ApiError> {
    sqlx::query("INSERT INTO notification_outbox(id,order_id,channel,recipient,subject,body) VALUES($1,$2,$3,$4,$5,$6) ON CONFLICT (order_id,channel,subject) DO NOTHING")
        .bind(Uuid::new_v4()).bind(id).bind(channel).bind(recipient).bind(subject).bind(body)
        .execute(&mut **tx).await.map_err(ApiError::db)?;
    Ok(())
}

pub(super) async fn recent(state: &AppState) -> Result<Vec<Notification>, ApiError> {
    sqlx::query_as("SELECT id,order_id,channel,recipient,subject,attempts,next_attempt_at,sent_at,last_error FROM notification_outbox ORDER BY created_at DESC LIMIT 100")
        .fetch_all(&state.db).await.map_err(ApiError::db)
}

pub(super) async fn retry(state: &AppState, id: Uuid) -> Result<bool, ApiError> {
    let result = sqlx::query("UPDATE notification_outbox SET next_attempt_at=now(),last_error=NULL WHERE id=$1 AND sent_at IS NULL")
        .bind(id).execute(&state.db).await.map_err(ApiError::db)?;
    Ok(result.rows_affected() == 1)
}
