use super::model::{Document, Kind, LineItem};
use crate::{AppState, http::ApiError};
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

pub async fn insert(
    tx: &mut Transaction<'_, Postgres>,
    kind: Kind,
    order_id: Uuid,
) -> Result<Option<Uuid>, ApiError> {
    let sequence = kind.sequence();
    let number: String = sqlx::query_scalar(format!("SELECT '{}' || '-' || to_char(now() AT TIME ZONE 'Africa/Kampala','YYYY') || '-' || lpad(nextval('{}')::text,8,'0')", kind.prefix(), sequence).as_str())
        .fetch_one(&mut **tx).await.map_err(ApiError::db)?;
    let sql = format!(
        "INSERT INTO {}(id,order_id,number) VALUES($1,$2,$3) ON CONFLICT(order_id) DO NOTHING RETURNING id",
        kind.table()
    );
    sqlx::query_scalar(&sql)
        .bind(Uuid::new_v4())
        .bind(order_id)
        .bind(number)
        .fetch_optional(&mut **tx)
        .await
        .map_err(ApiError::db)
}

pub async fn find(state: &AppState, kind: Kind, id: Uuid) -> Result<Document, ApiError> {
    let sql = format!(
        "SELECT d.id,d.order_id,o.order_no,d.number,d.status,d.notes,o.customer_name,o.customer_email,o.customer_phone,o.delivery_address,o.payment_method,o.payment_status,o.total_ugx,d.issued_at,d.updated_at FROM {} d JOIN orders o ON o.id=d.order_id WHERE d.id=$1",
        kind.table()
    );
    sqlx::query_as(&sql)
        .bind(id)
        .fetch_optional(&state.db)
        .await
        .map_err(ApiError::db)?
        .ok_or(ApiError::NotFound)
}

pub async fn find_by_order(
    state: &AppState,
    kind: Kind,
    order_id: Uuid,
) -> Result<Option<Document>, ApiError> {
    let sql = format!(
        "SELECT d.id,d.order_id,o.order_no,d.number,d.status,d.notes,o.customer_name,o.customer_email,o.customer_phone,o.delivery_address,o.payment_method,o.payment_status,o.total_ugx,d.issued_at,d.updated_at FROM {} d JOIN orders o ON o.id=d.order_id WHERE d.order_id=$1",
        kind.table()
    );
    sqlx::query_as(&sql)
        .bind(order_id)
        .fetch_optional(&state.db)
        .await
        .map_err(ApiError::db)
}

pub async fn list(
    state: &AppState,
    kind: Kind,
    limit: i64,
    offset: i64,
) -> Result<Vec<Document>, ApiError> {
    let sql = format!(
        "SELECT d.id,d.order_id,o.order_no,d.number,d.status,d.notes,o.customer_name,o.customer_email,o.customer_phone,o.delivery_address,o.payment_method,o.payment_status,o.total_ugx,d.issued_at,d.updated_at FROM {} d JOIN orders o ON o.id=d.order_id ORDER BY d.issued_at DESC,d.id DESC LIMIT $1 OFFSET $2",
        kind.table()
    );
    sqlx::query_as(&sql)
        .bind(limit)
        .bind(offset)
        .fetch_all(&state.db)
        .await
        .map_err(ApiError::db)
}

pub async fn count(state: &AppState, kind: Kind) -> Result<i64, ApiError> {
    sqlx::query_scalar(format!("SELECT count(*) FROM {}", kind.table()).as_str())
        .fetch_one(&state.db)
        .await
        .map_err(ApiError::db)
}

pub async fn list_customer(
    state: &AppState,
    kind: Kind,
    customer_id: Uuid,
    limit: i64,
    offset: i64,
) -> Result<Vec<Document>, ApiError> {
    let sql = format!(
        "SELECT d.id,d.order_id,o.order_no,d.number,d.status,d.notes,o.customer_name,o.customer_email,o.customer_phone,o.delivery_address,o.payment_method,o.payment_status,o.total_ugx,d.issued_at,d.updated_at FROM {} d JOIN orders o ON o.id=d.order_id WHERE o.customer_id=$1 AND d.status='issued' ORDER BY d.issued_at DESC,d.id DESC LIMIT $2 OFFSET $3",
        kind.table()
    );
    sqlx::query_as(&sql)
        .bind(customer_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(&state.db)
        .await
        .map_err(ApiError::db)
}

pub async fn count_customer(
    state: &AppState,
    kind: Kind,
    customer_id: Uuid,
) -> Result<i64, ApiError> {
    let sql = format!(
        "SELECT count(*) FROM {} d JOIN orders o ON o.id=d.order_id WHERE o.customer_id=$1 AND d.status='issued'",
        kind.table()
    );
    sqlx::query_scalar(&sql)
        .bind(customer_id)
        .fetch_one(&state.db)
        .await
        .map_err(ApiError::db)
}

pub async fn items(state: &AppState, order_id: Uuid) -> Result<Vec<LineItem>, ApiError> {
    sqlx::query_as("SELECT sku,product_name,quantity,unit_price_ugx FROM order_items WHERE order_id=$1 ORDER BY product_name")
        .bind(order_id).fetch_all(&state.db).await.map_err(ApiError::db)
}

pub async fn update(
    state: &AppState,
    kind: Kind,
    id: Uuid,
    notes: &str,
    status: &str,
) -> Result<bool, ApiError> {
    let current = find(state, kind, id).await?;
    if status == "issued" {
        let valid = match kind {
            Kind::Invoice => true,
            Kind::Receipt => current.payment_status == "paid",
        };
        let cancelled: bool =
            sqlx::query_scalar("SELECT status='cancelled' FROM orders WHERE id=$1")
                .bind(current.order_id)
                .fetch_one(&state.db)
                .await
                .map_err(ApiError::db)?;
        if !valid || cancelled {
            return Err(ApiError::Conflict(
                "This document cannot be issued for the order in its current state".into(),
            ));
        }
    }
    let sql = format!(
        "UPDATE {} SET notes=$2,status=$3,updated_at=now() WHERE id=$1",
        kind.table()
    );
    let mut tx = state.db.begin().await.map_err(ApiError::db)?;
    let result = sqlx::query(&sql)
        .bind(id)
        .bind(notes)
        .bind(status)
        .execute(&mut *tx)
        .await
        .map_err(ApiError::db)?;
    if status == "void" && result.rows_affected() == 1 {
        cancel_pending(&mut tx, kind, id).await?;
    }
    tx.commit().await.map_err(ApiError::db)?;
    Ok(result.rows_affected() == 1)
}

pub async fn void(state: &AppState, kind: Kind, id: Uuid) -> Result<bool, ApiError> {
    let sql = format!(
        "UPDATE {} SET status='void',updated_at=now() WHERE id=$1",
        kind.table()
    );
    let mut tx = state.db.begin().await.map_err(ApiError::db)?;
    let result = sqlx::query(&sql)
        .bind(id)
        .execute(&mut *tx)
        .await
        .map_err(ApiError::db)?;
    if result.rows_affected() == 1 {
        cancel_pending(&mut tx, kind, id).await?;
    }
    tx.commit().await.map_err(ApiError::db)?;
    Ok(result.rows_affected() == 1)
}

async fn cancel_pending(
    tx: &mut Transaction<'_, Postgres>,
    kind: Kind,
    id: Uuid,
) -> Result<(), ApiError> {
    let column = match kind {
        Kind::Invoice => "invoice_id",
        Kind::Receipt => "receipt_id",
    };
    let sql = format!(
        "UPDATE notification_outbox SET cancelled_at=now() WHERE {column}=$1 AND sent_at IS NULL"
    );
    sqlx::query(&sql)
        .bind(id)
        .execute(&mut **tx)
        .await
        .map_err(ApiError::db)?;
    Ok(())
}
