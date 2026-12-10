use chrono::{DateTime, Utc};
use serde::Deserialize;
use serde::Serialize;
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Serialize, FromRow)]
pub(super) struct PaymentSummary {
    pub order_id: Uuid,
    pub order_no: String,
    pub payment_method: String,
    pub payment_status: String,
    pub total_ugx: i64,
    pub provider_reference: Option<String>,
    pub provider_transaction_id: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Deserialize)]
pub(super) struct ListQuery {
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

#[derive(Deserialize)]
pub(super) struct WebhookTransaction {
    pub(super) reference: String,
    pub(super) uuid: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct PayInput {
    pub(super) phone_number: String,
}
