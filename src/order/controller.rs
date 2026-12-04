use crate::{
    AppState, document,
    http::{Admin, ApiError, Page, page_args},
    payment,
};
use axum::{
    Json,
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
};
use sqlx::Row;
use uuid::Uuid;

use super::{model::*, repository::*};
pub(super) async fn create(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(mut body): Json<OrderInput>,
) -> Result<(StatusCode, Json<OrderDetail>), ApiError> {
    let customer = match headers.get(axum::http::header::AUTHORIZATION) {
        Some(value) => {
            let token = value
                .to_str()
                .ok()
                .and_then(|value| value.strip_prefix("Bearer "))
                .ok_or(ApiError::Unauthorized)?;
            Some(crate::customer::authenticate(&state, token).await?)
        }
        None => None,
    };
    if let Some(customer) = &customer {
        if body
            .customer_email
            .as_ref()
            .is_some_and(|email| !email.eq_ignore_ascii_case(&customer.email))
        {
            return Err(ApiError::BadRequest(
                "Use the email address on your account".into(),
            ));
        }
        body.customer_email = Some(customer.email.clone());
    }
    let key = headers
        .get("idempotency-key")
        .and_then(|v| v.to_str().ok())
        .filter(|v| Uuid::parse_str(v).is_ok())
        .ok_or_else(|| ApiError::BadRequest("Idempotency-Key must be a UUID".into()))?;
    let body_hash = super::service::prepare_order(&mut body)?;
    let request_hash = if let Some(customer) = &customer {
        use sha2::{Digest, Sha256};
        format!(
            "{:x}",
            Sha256::digest(format!("{}:{body_hash}", customer.id).as_bytes())
        )
    } else {
        body_hash
    };
    if let Some(existing) = find_by_key(&state, key).await? {
        if existing.request_hash != request_hash {
            return Err(ApiError::Conflict(
                "idempotency key used for different order".into(),
            ));
        }
        return Ok((StatusCode::OK, Json(detail(&state, existing.id).await?)));
    }
    if body.payment_method != PaymentMethod::CashOnDelivery
        && (state.config.marzpay_base_url.is_empty()
            || state.config.marzpay_api_key.is_none()
            || state.config.marzpay_api_secret.is_none()
            || state.config.marzpay_webhook_secret.is_none())
    {
        return Err(ApiError::Unavailable(
            "mobile money is not configured".into(),
        ));
    }
    let mut tx = state.db.begin().await.map_err(ApiError::db)?;
    let mut priced = Vec::with_capacity(body.items.len());
    let mut total = 0_i64;
    for item in &body.items {
        let row = sqlx::query("SELECT sku,name,price_ugx,stock_quantity,stock_status FROM products WHERE id=$1 AND active FOR UPDATE")
            .bind(item.product_id).fetch_optional(&mut *tx).await.map_err(ApiError::db)?
            .ok_or_else(|| ApiError::Conflict("product unavailable".into()))?;
        let stock: i64 = row.get("stock_quantity");
        if stock < item.quantity || row.get::<String, _>("stock_status") != "in_stock" {
            return Err(ApiError::Conflict("insufficient stock".into()));
        }
        let price: i64 = row
            .get::<Option<i64>, _>("price_ugx")
            .ok_or_else(|| ApiError::Conflict("product price is unavailable".into()))?;
        total = total
            .checked_add(
                price
                    .checked_mul(item.quantity)
                    .ok_or_else(|| ApiError::BadRequest("The order total is too large".into()))?,
            )
            .ok_or_else(|| ApiError::BadRequest("The order total is too large".into()))?;
        priced.push((
            item.product_id,
            item.quantity,
            row.get::<String, _>("sku"),
            row.get::<String, _>("name"),
            price,
        ));
    }
    let id = Uuid::new_v4();
    let order_no: String = sqlx::query_scalar("SELECT 'ORD-' || to_char(now() AT TIME ZONE 'Africa/Kampala', 'YYYY') || '-' || lpad(nextval('order_number_seq')::text, 8, '0')")
        .fetch_one(&mut *tx).await.map_err(ApiError::db)?;
    let payment_status = if body.payment_method == PaymentMethod::CashOnDelivery {
        "not_required"
    } else {
        "pending"
    };
    let status = if body.payment_method == PaymentMethod::CashOnDelivery {
        "confirmed"
    } else {
        "pending_payment"
    };
    let result = sqlx::query("INSERT INTO orders(id,order_no,customer_id,idempotency_key,request_hash,customer_name,customer_email,customer_phone,delivery_address,payment_method,status,payment_status,total_ugx) VALUES($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13)")
        .bind(id).bind(&order_no).bind(customer.as_ref().map(|user| user.id)).bind(key).bind(&request_hash).bind(&body.customer_name).bind(&body.customer_email).bind(&body.customer_phone)
        .bind(&body.delivery_address).bind(body.payment_method.as_str()).bind(status).bind(payment_status).bind(total)
        .execute(&mut *tx).await;
    if let Err(error) = result {
        if error
            .as_database_error()
            .and_then(|db| db.code())
            .as_deref()
            == Some("23505")
        {
            tx.rollback().await.map_err(ApiError::db)?;
            let existing = find_by_key(&state, key).await?.ok_or(ApiError::Internal)?;
            if existing.request_hash != request_hash {
                return Err(ApiError::Conflict(
                    "idempotency key used for different order".into(),
                ));
            }
            return Ok((StatusCode::OK, Json(detail(&state, existing.id).await?)));
        }
        return Err(ApiError::db(error));
    }
    for (product_id, quantity, sku, name, price) in priced {
        sqlx::query(
            "UPDATE products SET stock_quantity=stock_quantity-$2,stock_status=CASE WHEN stock_quantity-$2=0 THEN 'out_of_stock' ELSE stock_status END,updated_at=now() WHERE id=$1",
        )
        .bind(product_id)
        .bind(quantity)
        .execute(&mut *tx)
        .await
        .map_err(ApiError::db)?;
        sqlx::query("INSERT INTO order_items(order_id,product_id,sku,product_name,quantity,unit_price_ugx) VALUES($1,$2,$3,$4,$5,$6)")
            .bind(id).bind(product_id).bind(&sku).bind(&name).bind(quantity).bind(price).execute(&mut *tx).await.map_err(ApiError::db)?;
        sqlx::query(
            "INSERT INTO inventory_movements(id,product_id,delta,reason) VALUES($1,$2,$3,$4)",
        )
        .bind(Uuid::new_v4())
        .bind(product_id)
        .bind(-quantity)
        .bind(format!("order {id}"))
        .execute(&mut *tx)
        .await
        .map_err(ApiError::db)?;
    }
    document::issue_invoice(&state, &mut tx, id).await?;
    tx.commit().await.map_err(ApiError::db)?;
    if body.payment_method != PaymentMethod::CashOnDelivery
        && let Err(error) = payment::initiate(&state, id).await
    {
        tracing::warn!(%id, %error, "mobile payment initiation failed");
    }
    Ok((StatusCode::CREATED, Json(detail(&state, id).await?)))
}

pub(super) async fn get_one(
    State(state): State<AppState>,
    _admin: Admin,
    Path(id): Path<Uuid>,
) -> Result<Json<OrderDetail>, ApiError> {
    detail(&state, id).await.map(Json)
}

pub(super) async fn get_customer(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    headers: HeaderMap,
) -> Result<Json<OrderDetail>, ApiError> {
    let key = headers
        .get("x-order-key")
        .and_then(|value| value.to_str().ok())
        .filter(|value| Uuid::parse_str(value).is_ok())
        .ok_or(ApiError::NotFound)?;
    let matches =
        sqlx::query_scalar::<_, i32>("SELECT 1 FROM orders WHERE id=$1 AND idempotency_key=$2")
            .bind(id)
            .bind(key)
            .fetch_optional(&state.db)
            .await
            .map_err(ApiError::db)?;
    if matches.is_none() {
        return Err(ApiError::NotFound);
    }
    detail(&state, id).await.map(Json)
}

pub(super) async fn list(
    State(state): State<AppState>,
    _admin: Admin,
    Query(query): Query<ListQuery>,
) -> Result<Json<Page<Order>>, ApiError> {
    let (limit, offset) = page_args(query.limit, query.offset)?;
    let total: i64 = sqlx::query_scalar("SELECT count(*) FROM orders")
        .fetch_one(&state.db)
        .await
        .map_err(ApiError::db)?;
    let rows = sqlx::query_as::<_, Order>(
        "SELECT * FROM orders ORDER BY created_at DESC LIMIT $1 OFFSET $2",
    )
    .bind(limit)
    .bind(offset)
    .fetch_all(&state.db)
    .await
    .map_err(ApiError::db)?;
    Ok(Json(Page::new(rows, limit, offset, total)))
}

pub(super) async fn fulfill(
    State(state): State<AppState>,
    _admin: Admin,
    Path(id): Path<Uuid>,
) -> Result<Json<OrderDetail>, ApiError> {
    let updated = sqlx::query(
        "UPDATE orders SET status='fulfilled',updated_at=now() WHERE id=$1 AND status='confirmed'",
    )
    .bind(id)
    .execute(&state.db)
    .await
    .map_err(ApiError::db)?;
    if updated.rows_affected() == 0 {
        return Err(ApiError::Conflict("order is not confirmed".into()));
    }
    detail(&state, id).await.map(Json)
}

pub(super) async fn cancel(
    State(state): State<AppState>,
    _admin: Admin,
    Path(id): Path<Uuid>,
) -> Result<Json<OrderDetail>, ApiError> {
    let mut tx = state.db.begin().await.map_err(ApiError::db)?;
    let row = sqlx::query("SELECT status,payment_status FROM orders WHERE id=$1 FOR UPDATE")
        .bind(id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(ApiError::db)?
        .ok_or(ApiError::NotFound)?;
    let status: String = row.get("status");
    let payment_status: String = row.get("payment_status");
    if status == "cancelled" {
        return Ok(Json(detail(&state, id).await?));
    }
    if status == "fulfilled"
        || matches!(
            payment_status.as_str(),
            "paid" | "processing" | "initiating"
        )
    {
        return Err(ApiError::Conflict(
            "payment or fulfillment must be resolved before cancellation".into(),
        ));
    }
    let items = sqlx::query("SELECT product_id,quantity FROM order_items WHERE order_id=$1")
        .bind(id)
        .fetch_all(&mut *tx)
        .await
        .map_err(ApiError::db)?;
    for item in items {
        let product_id: Uuid = item.get("product_id");
        let quantity: i64 = item.get("quantity");
        sqlx::query(
            "UPDATE products SET stock_quantity=stock_quantity+$2,stock_status='in_stock',updated_at=now() WHERE id=$1",
        )
        .bind(product_id)
        .bind(quantity)
        .execute(&mut *tx)
        .await
        .map_err(ApiError::db)?;
        sqlx::query(
            "INSERT INTO inventory_movements(id,product_id,delta,reason) VALUES($1,$2,$3,$4)",
        )
        .bind(Uuid::new_v4())
        .bind(product_id)
        .bind(quantity)
        .bind(format!("cancelled order {id}"))
        .execute(&mut *tx)
        .await
        .map_err(ApiError::db)?;
    }
    sqlx::query("UPDATE orders SET status='cancelled',updated_at=now() WHERE id=$1")
        .bind(id)
        .execute(&mut *tx)
        .await
        .map_err(ApiError::db)?;
    sqlx::query("UPDATE invoices SET status='void',updated_at=now() WHERE order_id=$1")
        .bind(id)
        .execute(&mut *tx)
        .await
        .map_err(ApiError::db)?;
    sqlx::query("UPDATE notification_outbox SET cancelled_at=now() WHERE order_id=$1 AND invoice_id IS NOT NULL AND sent_at IS NULL")
        .bind(id).execute(&mut *tx).await.map_err(ApiError::db)?;
    tx.commit().await.map_err(ApiError::db)?;
    detail(&state, id).await.map(Json)
}
