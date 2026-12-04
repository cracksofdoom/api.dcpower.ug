use super::model::PaymentSummary;
use crate::{AppState, http::ApiError, order::Order};
use uuid::Uuid;

pub(super) async fn list(
    state: &AppState,
    limit: i64,
    offset: i64,
) -> Result<Vec<PaymentSummary>, ApiError> {
    sqlx::query_as("SELECT id AS order_id,order_no,payment_method,payment_status,total_ugx,provider_reference,provider_transaction_id,created_at,updated_at FROM orders ORDER BY created_at DESC LIMIT $1 OFFSET $2")
        .bind(limit).bind(offset).fetch_all(&state.db).await.map_err(ApiError::db)
}

pub(super) async fn order_id_by_reference(
    state: &AppState,
    reference: &str,
) -> Result<Option<Uuid>, ApiError> {
    sqlx::query_scalar("SELECT id FROM orders WHERE provider_reference=$1")
        .bind(reference)
        .fetch_optional(&state.db)
        .await
        .map_err(ApiError::db)
}

pub(super) async fn order_by_id(state: &AppState, id: Uuid) -> Result<Option<Order>, ApiError> {
    sqlx::query_as("SELECT * FROM orders WHERE id=$1")
        .bind(id)
        .fetch_optional(&state.db)
        .await
        .map_err(ApiError::db)
}
