use crate::{
    AppState,
    document::{self, model::Kind},
    http::ApiError,
};
use serde_json::{Value, json};
use sqlx::Row;
use std::time::Duration;
use uuid::Uuid;

pub async fn run_worker(state: AppState) {
    loop {
        if let Err(error) = process_one(&state).await {
            tracing::warn!(%error, "notification worker failed");
        }
        tokio::time::sleep(Duration::from_secs(5)).await;
    }
}

async fn process_one(state: &AppState) -> Result<(), ApiError> {
    let mut tx = state.db.begin().await.map_err(ApiError::db)?;
    let row = sqlx::query("SELECT id,channel,recipient,subject,body,attempts,invoice_id,receipt_id FROM notification_outbox WHERE sent_at IS NULL AND cancelled_at IS NULL AND next_attempt_at <= now() ORDER BY created_at FOR UPDATE SKIP LOCKED LIMIT 1")
        .fetch_optional(&mut *tx).await.map_err(ApiError::db)?;
    let Some(row) = row else {
        return Ok(());
    };
    let id: Uuid = row.get("id");
    let channel: String = row.get("channel");
    let recipient: String = row.get("recipient");
    let subject: String = row.get("subject");
    let body: String = row.get("body");
    let attempts: i32 = row.get("attempts");
    let result = match channel.as_str() {
        "sms" => send_sms(state, &recipient, &body).await,
        "email" => {
            async {
                let attachment = if let Some(document_id) = row.get::<Option<Uuid>, _>("invoice_id")
                {
                    Some(document::service::pdf(state, Kind::Invoice, document_id).await?)
                } else if let Some(document_id) = row.get::<Option<Uuid>, _>("receipt_id") {
                    Some(document::service::pdf(state, Kind::Receipt, document_id).await?)
                } else {
                    None
                };
                send_email(state, &recipient, &subject, &body, attachment).await
            }
            .await
        }
        _ => Err(ApiError::BadRequest("unknown notification channel".into())),
    };
    match result {
        Ok(()) => {
            sqlx::query("UPDATE notification_outbox SET sent_at=now(),attempts=attempts+1,last_error=NULL WHERE id=$1")
                .bind(id).execute(&mut *tx).await.map_err(ApiError::db)?;
        }
        Err(error) => {
            let delay = 2_i32
                .saturating_pow(u32::try_from(attempts.min(10)).unwrap_or(10))
                .min(3600);
            sqlx::query("UPDATE notification_outbox SET attempts=attempts+1,next_attempt_at=now()+($2 * interval '1 second'),last_error=$3 WHERE id=$1")
                .bind(id).bind(delay).bind(error.to_string()).execute(&mut *tx).await.map_err(ApiError::db)?;
            tracing::warn!(%id, %error, "notification delivery failed");
        }
    }
    tx.commit().await.map_err(ApiError::db)?;
    Ok(())
}

async fn send_sms(state: &AppState, recipient: &str, body: &str) -> Result<(), ApiError> {
    let username = state
        .config
        .sms_username
        .as_deref()
        .ok_or_else(|| ApiError::Unavailable("SMS not configured".into()))?;
    let password = state
        .config
        .sms_password
        .as_deref()
        .ok_or_else(|| ApiError::Unavailable("SMS not configured".into()))?;
    let phone = crate::payment::normalize_ugandan_phone(recipient)
        .ok_or_else(|| ApiError::BadRequest("invalid SMS recipient".into()))?;
    let payload = json!({"method":"SendSms","userdata":{"username":username,"password":password},"msgdata":[{"number":phone,"message":body,"senderid":state.config.sms_sender_id,"priority":"1"}]});
    let response = state
        .client
        .post(&state.config.egosms_url)
        .json(&payload)
        .send()
        .await
        .map_err(ApiError::internal)?;
    if !response.status().is_success() {
        return Err(ApiError::Unavailable(
            "SMS gateway returned an error".into(),
        ));
    }
    let result: Value = response.json().await.map_err(ApiError::internal)?;
    if result["Status"].as_str() != Some("OK") {
        return Err(ApiError::Unavailable("SMS gateway rejected message".into()));
    }
    Ok(())
}

async fn send_email(
    state: &AppState,
    recipient: &str,
    subject: &str,
    body: &str,
    attachment: Option<(String, Vec<u8>)>,
) -> Result<(), ApiError> {
    let domain = state
        .config
        .mailgun_domain
        .as_deref()
        .ok_or_else(|| ApiError::Unavailable("email not configured".into()))?;
    let key = state
        .config
        .mailgun_api_key
        .as_deref()
        .ok_or_else(|| ApiError::Unavailable("email not configured".into()))?;
    let mut form = reqwest::multipart::Form::new()
        .text("from", state.config.mail_from.clone())
        .text("to", recipient.to_owned())
        .text("subject", subject.to_owned())
        .text("text", body.to_owned());
    if let Some((filename, bytes)) = attachment {
        let part = reqwest::multipart::Part::bytes(bytes)
            .file_name(filename)
            .mime_str("application/pdf")
            .map_err(ApiError::internal)?;
        form = form.part("attachment", part);
    }
    let response = state
        .client
        .post(format!(
            "{}/v3/{domain}/messages",
            state.config.mailgun_base_url.trim_end_matches('/')
        ))
        .basic_auth("api", Some(key))
        .multipart(form)
        .send()
        .await
        .map_err(ApiError::internal)?;
    if !response.status().is_success() {
        return Err(ApiError::Unavailable(
            "email gateway returned an error".into(),
        ));
    }
    Ok(())
}
