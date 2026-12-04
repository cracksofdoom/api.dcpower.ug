use crate::{
    AppState,
    document::{self, model::Kind},
    http::ApiError,
};
use lettre::{
    AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor,
    message::{Attachment, Mailbox, MultiPart, SinglePart, header::ContentType},
    transport::smtp::authentication::Credentials,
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
    let username = state
        .config
        .smtp_username
        .as_deref()
        .ok_or_else(|| ApiError::Unavailable("email not configured".into()))?;
    let password = state
        .config
        .smtp_password
        .as_deref()
        .ok_or_else(|| ApiError::Unavailable("email not configured".into()))?;
    let from = state
        .config
        .smtp_from
        .as_deref()
        .ok_or_else(|| ApiError::Unavailable("email not configured".into()))?;
    let message = email_message(
        from,
        &state.config.business_name,
        recipient,
        subject,
        body,
        attachment,
    )?;
    let transport = AsyncSmtpTransport::<Tokio1Executor>::starttls_relay(&state.config.smtp_host)
        .map_err(ApiError::internal)?
        .port(state.config.smtp_port)
        .credentials(Credentials::new(
            username.to_owned(),
            password
                .chars()
                .filter(|character| !character.is_whitespace())
                .collect(),
        ))
        .build();
    transport
        .send(message)
        .await
        .map_err(|error| ApiError::Unavailable(format!("Gmail SMTP delivery failed: {error}")))?;
    Ok(())
}

fn email_message(
    from: &str,
    sender_name: &str,
    recipient: &str,
    subject: &str,
    body: &str,
    attachment: Option<(String, Vec<u8>)>,
) -> Result<Message, ApiError> {
    let sender = Mailbox::new(
        Some(sender_name.to_owned()),
        from.parse()
            .map_err(|_| ApiError::Unavailable("invalid SMTP_FROM".into()))?,
    );
    let recipient: Mailbox = recipient
        .parse()
        .map_err(|_| ApiError::BadRequest("invalid email recipient".into()))?;
    let message = Message::builder()
        .from(sender)
        .to(recipient)
        .subject(subject);
    match attachment {
        Some((filename, bytes)) => {
            let pdf_type = ContentType::parse("application/pdf").map_err(ApiError::internal)?;
            message
                .multipart(
                    MultiPart::mixed()
                        .singlepart(SinglePart::plain(body.to_owned()))
                        .singlepart(Attachment::new(filename).body(bytes, pdf_type)),
                )
                .map_err(ApiError::internal)
        }
        None => message.body(body.to_owned()).map_err(ApiError::internal),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn email_message_includes_pdf_attachment() {
        let message = email_message(
            "shop@gmail.com",
            "DC Power UG",
            "customer@example.com",
            "Your invoice",
            "Order ORD-2026-00000001",
            Some(("invoice.pdf".into(), b"%PDF-1.4".to_vec())),
        )
        .expect("valid email message");
        let formatted = String::from_utf8(message.formatted()).expect("MIME message is UTF-8");

        assert!(formatted.contains("multipart/mixed"));
        assert!(formatted.contains("application/pdf"));
        assert!(formatted.contains("invoice.pdf"));
        assert!(formatted.contains("Order ORD-2026-00000001"));
    }
}
