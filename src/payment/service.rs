use super::repository;
use crate::{AppState, document, http::ApiError, order::Order};
use serde_json::{Value, json};
use sqlx::Row;
use uuid::Uuid;

pub fn normalize_phone(raw: &str) -> Option<(String, &'static str)> {
    let phone = normalize_ugandan_phone(raw)?;
    let digits = phone.trim_start_matches('+');
    let prefix = digits[3..6].parse::<u16>().ok()?;
    let network = if (760..=789).contains(&prefix)
        || (310..=319).contains(&prefix)
        || (390..=399).contains(&prefix)
    {
        "mtn"
    } else if (700..=705).contains(&prefix) || (750..=759).contains(&prefix) {
        "airtel"
    } else {
        return None;
    };
    Some((phone, network))
}

pub fn normalize_ugandan_phone(raw: &str) -> Option<String> {
    if raw.len() > 24
        || raw
            .chars()
            .any(|c| !c.is_ascii_digit() && !matches!(c, '+' | ' ' | '-'))
    {
        return None;
    }
    let mut digits: String = raw.chars().filter(char::is_ascii_digit).collect();
    if digits.starts_with("00") {
        digits.drain(..2);
    }
    if digits.starts_with("2560") {
        digits.replace_range(3..4, "");
    } else if let Some(local) = digits.strip_prefix('0') {
        digits = format!("256{local}");
    } else if digits.starts_with('7') || digits.starts_with("31") || digits.starts_with("39") {
        digits.insert_str(0, "256");
    }
    if digits.len() != 12 || !digits.starts_with("256") {
        return None;
    }
    Some(format!("+{digits}"))
}

pub(super) fn credentials(state: &AppState) -> Result<(&str, &str), ApiError> {
    match (
        state.config.marzpay_base_url.is_empty(),
        &state.config.marzpay_api_key,
        &state.config.marzpay_api_secret,
    ) {
        (false, Some(key), Some(secret)) => Ok((key, secret)),
        _ => Err(ApiError::Unavailable(
            "mobile money is not configured".into(),
        )),
    }
}

/// Only callback verification needs this; collections and status lookups
/// work without it.
pub(super) fn webhook_secret(state: &AppState) -> Result<&str, ApiError> {
    state
        .config
        .marzpay_webhook_secret
        .as_deref()
        .ok_or_else(|| ApiError::Unavailable("payment callbacks are not configured".into()))
}

/// The number the collection is charged to: the one the customer entered
/// when paying, or the order's contact number for admin-initiated payments.
fn payer_phone(order: &Order) -> &str {
    order
        .payment_phone
        .as_deref()
        .unwrap_or(&order.customer_phone)
}

/// Admin-initiated collection, charged to the order's stored payer number.
pub(super) async fn initiate(state: &AppState, id: Uuid) -> Result<(), ApiError> {
    start(state, id, None).await
}

/// Customer-initiated collection: sends a mobile money prompt to the number
/// they entered. Returns `false` when the order was already paid.
pub(super) async fn pay(state: &AppState, id: Uuid, raw_phone: &str) -> Result<bool, ApiError> {
    let payer = normalize_phone(raw_phone).ok_or_else(|| {
        ApiError::BadRequest("Enter a valid MTN or Airtel Uganda mobile number".into())
    })?;
    credentials(state)?;
    let mut order = repository::order_by_id(state, id)
        .await?
        .ok_or(ApiError::NotFound)?;
    if order.payment_status == "processing" {
        // The last prompt may have been approved, declined or expired since
        // the last callback; ask the provider before sending another one.
        reconcile(state, id).await?;
        order = repository::order_by_id(state, id)
            .await?
            .ok_or(ApiError::NotFound)?;
    }
    match order.payment_status.as_str() {
        "paid" => return Ok(false),
        "not_required" => {
            return Err(ApiError::Conflict(
                "This order is paid in cash on delivery".into(),
            ));
        }
        "processing" => {
            return Err(ApiError::Conflict(
                "A payment prompt was already sent. Approve it on your phone or wait for it to expire, then try again".into(),
            ));
        }
        "initiating" => {
            return Err(ApiError::Conflict(
                "Your payment request is being confirmed. Please check the order status shortly"
                    .into(),
            ));
        }
        _ => {}
    }
    if order.status != "pending_payment" {
        return Err(ApiError::Conflict(
            "This order can no longer be paid".into(),
        ));
    }
    limit_attempts(state, id).await?;
    start(state, id, Some(payer)).await?;
    Ok(true)
}

/// Caps how many prompts one order can trigger, so a leaked order key cannot
/// be used to flood a phone with payment requests.
async fn limit_attempts(state: &AppState, id: Uuid) -> Result<(), ApiError> {
    let mut redis = state
        .redis
        .get_multiplexed_async_connection()
        .await
        .map_err(ApiError::internal)?;
    let key = format!("payment:initiate:{id}");
    let attempts: i64 = redis::cmd("INCR")
        .arg(&key)
        .query_async(&mut redis)
        .await
        .map_err(ApiError::internal)?;
    if attempts == 1 {
        let _: bool = redis::cmd("EXPIRE")
            .arg(&key)
            .arg(900)
            .query_async(&mut redis)
            .await
            .map_err(ApiError::internal)?;
    }
    if attempts > 5 {
        return Err(ApiError::TooManyRequests);
    }
    Ok(())
}

async fn start(
    state: &AppState,
    id: Uuid,
    payer: Option<(String, &'static str)>,
) -> Result<(), ApiError> {
    let (key, secret) = credentials(state)?;
    let mut tx = state.db.begin().await.map_err(ApiError::db)?;
    let order = sqlx::query_as::<_, Order>("SELECT * FROM orders WHERE id=$1 FOR UPDATE")
        .bind(id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(ApiError::db)?
        .ok_or(ApiError::NotFound)?;
    if !matches!(order.payment_status.as_str(), "pending" | "failed")
        || order.status != "pending_payment"
        || order.payment_method == "cash_on_delivery"
    {
        if payer.is_some() {
            return Err(ApiError::Conflict(
                "This order can no longer be paid".into(),
            ));
        }
        return Ok(());
    }
    let (phone, provider) = match payer {
        Some(payer) => payer,
        None => {
            let payer = normalize_phone(payer_phone(&order))
                .ok_or_else(|| ApiError::BadRequest("invalid mobile number".into()))?;
            if payer.1 != order.payment_method {
                return Err(ApiError::BadRequest("payment network mismatch".into()));
            }
            payer
        }
    };
    let reference = Uuid::new_v4().to_string();
    sqlx::query("UPDATE orders SET payment_status='initiating',payment_method=$3,payment_phone=$4,provider_reference=$2,provider_transaction_id=NULL,updated_at=now() WHERE id=$1")
        .bind(id).bind(&reference).bind(provider).bind(&phone).execute(&mut *tx).await.map_err(ApiError::db)?;
    tx.commit().await.map_err(ApiError::db)?;
    let callback = format!(
        "{}/api/v1/payments/webhooks/marzpay",
        state.config.public_base_url.trim_end_matches('/')
    );
    let payload = json!({"amount":order.total_ugx,"phone_number":phone,"country":"UG","method":"mobile_money","reference":reference,"callback_url":callback,"description":format!("DC Power order {}", order.order_no)});
    let response = state
        .client
        .post(format!(
            "{}/collect-money",
            state.config.marzpay_base_url.trim_end_matches('/')
        ))
        .basic_auth(key, Some(secret))
        .json(&payload)
        .send()
        .await
        .map_err(ApiError::internal)?;
    if !response.status().is_success() {
        let status = response.status();
        let body = response.text().await.unwrap_or_default();
        tracing::warn!(%id, %status, provider_response = %body.chars().take(1000).collect::<String>(), "MarzPay rejected collection request");
        sqlx::query("UPDATE orders SET payment_status='pending',provider_reference=NULL,updated_at=now() WHERE id=$1 AND payment_status='initiating'")
            .bind(id).execute(&state.db).await.map_err(ApiError::db)?;
        return Err(ApiError::Unavailable(
            "payment provider rejected request".into(),
        ));
    }
    let result: Value = response.json().await.map_err(ApiError::internal)?;
    let transaction = &result["data"]["transaction"];
    let collection = &result["data"]["collection"];
    let transaction_id = transaction["uuid"]
        .as_str()
        .and_then(|value| Uuid::parse_str(value).ok())
        .ok_or_else(|| ApiError::Unavailable("invalid provider response".into()))?;
    if result["status"].as_str() != Some("success")
        || transaction["reference"].as_str() != Some(&reference)
        || collection["amount"]["raw"].as_i64() != Some(order.total_ugx)
        || collection["amount"]["currency"].as_str() != Some("UGX")
        || collection["phone_number"]
            .as_str()
            .and_then(normalize_phone)
            .map(|(p, _)| p)
            != Some(phone)
        || collection["provider"]
            .as_str()
            .is_none_or(|p| !p.eq_ignore_ascii_case(provider))
    {
        // The provider may have accepted the request, so the order stays
        // `initiating` for manual reconciliation rather than risk a double charge.
        return Err(ApiError::Unavailable("invalid provider response".into()));
    }
    sqlx::query("UPDATE orders SET provider_transaction_id=$2,payment_status='processing',updated_at=now() WHERE id=$1 AND payment_status='initiating'")
        .bind(id).bind(transaction_id.to_string()).execute(&state.db).await.map_err(ApiError::db)?;
    Ok(())
}

pub(super) async fn reconcile(state: &AppState, id: Uuid) -> Result<(), ApiError> {
    let (key, secret) = credentials(state)?;
    let order = repository::order_by_id(state, id)
        .await?
        .ok_or(ApiError::NotFound)?;
    if matches!(order.payment_status.as_str(), "paid" | "not_required") {
        return Ok(());
    }
    let transaction_id = order.provider_transaction_id.as_deref().ok_or_else(|| {
        ApiError::Conflict(
            "provider transaction ID unavailable; manual reconciliation required".into(),
        )
    })?;
    let response = state
        .client
        .get(format!(
            "{}/collect-money/{}",
            state.config.marzpay_base_url.trim_end_matches('/'),
            transaction_id
        ))
        .basic_auth(key, Some(secret))
        .send()
        .await
        .map_err(ApiError::internal)?;
    if !response.status().is_success() {
        let status = response.status();
        let body = response.text().await.unwrap_or_default();
        tracing::warn!(%id, %status, provider_response = %body.chars().take(1000).collect::<String>(), "MarzPay collection lookup failed");
        return Err(ApiError::Unavailable(
            "payment provider lookup failed".into(),
        ));
    }
    let data: Value = response.json().await.map_err(ApiError::internal)?;
    let transaction = &data["data"]["transaction"];
    let collection = &data["data"]["collection"];
    if transaction["uuid"].as_str() != Some(transaction_id)
        || transaction["reference"].as_str() != order.provider_reference.as_deref()
        || collection["amount"]["raw"].as_i64() != Some(order.total_ugx)
        || collection["amount"]["currency"].as_str() != Some("UGX")
        || collection["phone_number"].as_str().is_some_and(|phone| {
            normalize_phone(phone).map(|(value, _)| value)
                != normalize_phone(payer_phone(&order)).map(|(value, _)| value)
        })
        || collection["provider"]
            .as_str()
            .is_some_and(|provider| !provider.eq_ignore_ascii_case(&order.payment_method))
    {
        return Err(ApiError::Unavailable(
            "provider details do not match order".into(),
        ));
    }
    let provider_status = transaction["status"].as_str().unwrap_or("pending");
    let new_status = match provider_status.to_ascii_lowercase().as_str() {
        "successful" | "success" | "completed" => "paid",
        "failed" | "failure" | "cancelled" | "canceled" => "failed",
        _ => "processing",
    };
    let mut tx = state.db.begin().await.map_err(ApiError::db)?;
    let locked = sqlx::query("SELECT status,payment_status,customer_phone,customer_email,total_ugx FROM orders WHERE id=$1 FOR UPDATE")
        .bind(id).fetch_one(&mut *tx).await.map_err(ApiError::db)?;
    let old: String = locked.get("payment_status");
    let order_status: String = locked.get("status");
    if old != "paid" && old != "not_required" {
        sqlx::query("UPDATE orders SET payment_status=$2,status=CASE WHEN $2='paid' AND status='pending_payment' THEN 'confirmed' ELSE status END,updated_at=now() WHERE id=$1")
            .bind(id).bind(new_status).execute(&mut *tx).await.map_err(ApiError::db)?;
        if new_status == "paid" && order_status != "cancelled" {
            document::issue_receipt(state, &mut tx, id).await?;
        } else if new_status == "paid" && order_status == "cancelled" {
            tracing::error!(%id, "provider reported payment after order cancellation; refund or stock review required");
        }
    }
    tx.commit().await.map_err(ApiError::db)?;
    Ok(())
}

pub(super) async fn record_cash(state: &AppState, id: Uuid) -> Result<(), ApiError> {
    let mut tx = state.db.begin().await.map_err(ApiError::db)?;
    let row = sqlx::query("SELECT payment_method,payment_status,status,customer_phone,customer_email,total_ugx FROM orders WHERE id=$1 FOR UPDATE")
        .bind(id).fetch_optional(&mut *tx).await.map_err(ApiError::db)?.ok_or(ApiError::NotFound)?;
    let method: String = row.get("payment_method");
    let status: String = row.get("status");
    let payment_status: String = row.get("payment_status");
    if method != "cash_on_delivery" || !matches!(status.as_str(), "confirmed" | "fulfilled") {
        return Err(ApiError::Conflict(
            "cash can only be recorded for an active cash on delivery order".into(),
        ));
    }
    if payment_status != "paid" {
        sqlx::query("UPDATE orders SET payment_status='paid',updated_at=now() WHERE id=$1")
            .bind(id)
            .execute(&mut *tx)
            .await
            .map_err(ApiError::db)?;
        document::issue_receipt(state, &mut tx, id).await?;
    }
    tx.commit().await.map_err(ApiError::db)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn phone_networks_are_normalized() {
        assert_eq!(
            normalize_phone("0772 123456"),
            Some(("+256772123456".into(), "mtn"))
        );
        assert_eq!(
            normalize_phone("0700 123456"),
            Some(("+256700123456".into(), "airtel"))
        );
        assert!(normalize_phone("123").is_none());
    }
}
