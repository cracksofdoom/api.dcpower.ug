use crate::{AppState, http::ApiError};
use uuid::Uuid;

use super::model::*;
pub(super) async fn detail(state: &AppState, id: Uuid) -> Result<OrderDetail, ApiError> {
    let order = sqlx::query_as::<_, Order>("SELECT * FROM orders WHERE id=$1")
        .bind(id)
        .fetch_optional(&state.db)
        .await
        .map_err(ApiError::db)?
        .ok_or(ApiError::NotFound)?;
    let items = sqlx::query_as::<_, OrderItem>("SELECT product_id,sku,product_name,quantity,unit_price_ugx FROM order_items WHERE order_id=$1 ORDER BY product_id")
        .bind(id).fetch_all(&state.db).await.map_err(ApiError::db)?;
    Ok(OrderDetail { order, items })
}

pub(super) async fn find_by_key(state: &AppState, key: &str) -> Result<Option<Order>, ApiError> {
    sqlx::query_as::<_, Order>("SELECT * FROM orders WHERE idempotency_key=$1")
        .bind(key)
        .fetch_optional(&state.db)
        .await
        .map_err(ApiError::db)
}
