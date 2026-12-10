use crate::{
    AppState,
    http::{Admin, ApiError, Page, page_args},
    order::{Order, OrderDetail},
};
use axum::{
    Json,
    body::Bytes,
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
};
use hmac::{Hmac, Mac};
use serde_json::Value;
use sha2::Sha256;
use uuid::Uuid;

use super::{
    model::{ListQuery, PayInput, PaymentSummary, WebhookTransaction},
    repository,
    service::*,
};

pub(super) async fn list(
    State(state): State<AppState>,
    _admin: Admin,
    Query(query): Query<ListQuery>,
) -> Result<Json<Page<PaymentSummary>>, ApiError> {
    let (limit, offset) = page_args(query.limit, query.offset)?;
    let total: i64 = sqlx::query_scalar("SELECT count(*) FROM orders")
        .fetch_one(&state.db)
        .await
        .map_err(ApiError::db)?;
    let data = repository::list(&state, limit, offset).await?;
    Ok(Json(Page::new(data, limit, offset, total)))
}

pub(super) async fn get_one(
    State(state): State<AppState>,
    _admin: Admin,
    Path(id): Path<Uuid>,
) -> Result<Json<Order>, ApiError> {
    repository::order_by_id(&state, id)
        .await?
        .map(Json)
        .ok_or(ApiError::NotFound)
}
pub(super) async fn webhook(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<StatusCode, ApiError> {
    let secret = webhook_secret(&state)?;
    let timestamp = headers
        .get("x-marzpay-timestamp")
        .and_then(|v| v.to_str().ok())
        .ok_or(ApiError::Unauthorized)?;
    let epoch = timestamp
        .parse::<i64>()
        .map_err(|_| ApiError::Unauthorized)?;
    if chrono::Utc::now().timestamp().abs_diff(epoch) > 300 {
        return Err(ApiError::Unauthorized);
    }
    let signature = headers
        .get("x-marzpay-signature")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    let hex = signature
        .split(',')
        .find_map(|part| part.trim().strip_prefix("v1="))
        .ok_or(ApiError::Unauthorized)?;
    if hex.len() != 64 || !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(ApiError::Unauthorized);
    }
    let signature_bytes = (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).map_err(|_| ApiError::Unauthorized))
        .collect::<Result<Vec<_>, _>>()?;
    let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).map_err(ApiError::internal)?;
    mac.update(timestamp.as_bytes());
    mac.update(b".");
    mac.update(&body);
    mac.verify_slice(&signature_bytes)
        .map_err(|_| ApiError::Unauthorized)?;
    let payload: Value = serde_json::from_slice(&body)
        .map_err(|_| ApiError::BadRequest("invalid callback".into()))?;
    let data = payload.get("data").unwrap_or(&payload);
    let transaction = data.get("transaction").unwrap_or(data);
    let callback: WebhookTransaction = serde_json::from_value(transaction.clone())
        .map_err(|_| ApiError::BadRequest("invalid callback transaction".into()))?;
    let id = repository::order_id_by_reference(&state, &callback.reference)
        .await?
        .ok_or(ApiError::NotFound)?;
    let order = repository::order_by_id(&state, id)
        .await?
        .ok_or(ApiError::NotFound)?;
    Uuid::parse_str(&callback.uuid)
        .map_err(|_| ApiError::BadRequest("invalid transaction ID".into()))?;
    if order
        .provider_transaction_id
        .as_deref()
        .is_some_and(|stored| stored != callback.uuid)
    {
        return Err(ApiError::BadRequest("transaction mismatch".into()));
    }
    if order.provider_transaction_id.is_none() {
        sqlx::query("UPDATE orders SET provider_transaction_id=$2 WHERE id=$1 AND provider_transaction_id IS NULL")
            .bind(id).bind(&callback.uuid).execute(&state.db).await.map_err(ApiError::db)?;
    }
    reconcile(&state, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub(super) async fn refresh(
    State(state): State<AppState>,
    _admin: Admin,
    Path(id): Path<Uuid>,
) -> Result<Json<Order>, ApiError> {
    reconcile(&state, id).await?;
    let order = repository::order_by_id(&state, id)
        .await?
        .ok_or(ApiError::NotFound)?;
    Ok(Json(order))
}

pub(super) async fn initiate_payment(
    State(state): State<AppState>,
    _admin: Admin,
    Path(id): Path<Uuid>,
) -> Result<Json<Order>, ApiError> {
    initiate(&state, id).await?;
    Ok(Json(
        repository::order_by_id(&state, id)
            .await?
            .ok_or(ApiError::NotFound)?,
    ))
}

pub(super) async fn record_cash(
    State(state): State<AppState>,
    _admin: Admin,
    Path(id): Path<Uuid>,
) -> Result<Json<Order>, ApiError> {
    super::service::record_cash(&state, id).await?;
    Ok(Json(
        repository::order_by_id(&state, id)
            .await?
            .ok_or(ApiError::NotFound)?,
    ))
}

/// Public: a customer pays for their own mobile money order by entering the
/// MTN or Airtel number to charge. Access is proven with the checkout
/// `X-Order-Key`, or with the customer's bearer token for an order on their account.
pub(super) async fn pay(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    headers: HeaderMap,
    Json(body): Json<PayInput>,
) -> Result<(StatusCode, Json<OrderDetail>), ApiError> {
    authorize_order(&state, id, &headers).await?;
    let started = super::service::pay(&state, id, &body.phone_number).await?;
    let status = if started {
        StatusCode::ACCEPTED
    } else {
        StatusCode::OK
    };
    Ok((
        status,
        Json(crate::order::repository::detail(&state, id).await?),
    ))
}

async fn authorize_order(state: &AppState, id: Uuid, headers: &HeaderMap) -> Result<(), ApiError> {
    let allowed = if let Some(value) = headers.get(axum::http::header::AUTHORIZATION) {
        let token = value
            .to_str()
            .ok()
            .and_then(|value| value.strip_prefix("Bearer "))
            .ok_or(ApiError::Unauthorized)?;
        let customer = crate::customer::authenticate(state, token).await?;
        sqlx::query_scalar::<_, bool>(
            "SELECT EXISTS(SELECT 1 FROM orders WHERE id=$1 AND customer_id=$2)",
        )
        .bind(id)
        .bind(customer.id)
        .fetch_one(&state.db)
        .await
        .map_err(ApiError::db)?
    } else {
        let key = headers
            .get("x-order-key")
            .and_then(|value| value.to_str().ok())
            .filter(|value| Uuid::parse_str(value).is_ok())
            .ok_or(ApiError::NotFound)?;
        sqlx::query_scalar::<_, bool>(
            "SELECT EXISTS(SELECT 1 FROM orders WHERE id=$1 AND idempotency_key=$2)",
        )
        .bind(id)
        .bind(key)
        .fetch_one(&state.db)
        .await
        .map_err(ApiError::db)?
    };
    if allowed {
        Ok(())
    } else {
        Err(ApiError::NotFound)
    }
}
