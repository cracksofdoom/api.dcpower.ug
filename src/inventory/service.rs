use super::model::{Adjustment, Movement};
use crate::{
    AppState,
    http::{ApiError, valid_text},
};
use sqlx::Row;
use uuid::Uuid;

pub(super) async fn adjust_stock(
    state: &AppState,
    id: Uuid,
    body: Adjustment,
) -> Result<Movement, ApiError> {
    if body.delta == 0 || !valid_text(&body.reason, 250) {
        return Err(ApiError::BadRequest("delta and reason are required".into()));
    }
    let mut tx = state.db.begin().await.map_err(ApiError::db)?;
    let row = sqlx::query("SELECT stock_quantity FROM products WHERE id=$1 FOR UPDATE")
        .bind(id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(ApiError::db)?
        .ok_or(ApiError::NotFound)?;
    let current: i64 = row.get("stock_quantity");
    let next = current
        .checked_add(body.delta)
        .filter(|value| *value >= 0)
        .ok_or_else(|| ApiError::Conflict("insufficient stock or quantity overflow".into()))?;
    sqlx::query("UPDATE products SET stock_quantity=$2,stock_status=CASE WHEN $2=0 THEN 'out_of_stock' ELSE 'in_stock' END,updated_at=now() WHERE id=$1")
        .bind(id)
        .bind(next)
        .execute(&mut *tx)
        .await
        .map_err(ApiError::db)?;
    let movement = sqlx::query_as::<_, Movement>("INSERT INTO inventory_movements(id,product_id,delta,reason) VALUES($1,$2,$3,$4) RETURNING *")
        .bind(Uuid::new_v4()).bind(id).bind(body.delta).bind(body.reason).fetch_one(&mut *tx).await.map_err(ApiError::db)?;
    tx.commit().await.map_err(ApiError::db)?;
    Ok(movement)
}
