use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PaymentMethod {
    Mtn,
    Airtel,
    CashOnDelivery,
}

impl PaymentMethod {
    pub(super) fn as_str(self) -> &'static str {
        match self {
            Self::Mtn => "mtn",
            Self::Airtel => "airtel",
            Self::CashOnDelivery => "cash_on_delivery",
        }
    }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct OrderInput {
    pub(super) customer_name: String,
    pub(super) customer_email: Option<String>,
    pub(super) customer_phone: String,
    pub(super) delivery_address: String,
    pub(super) payment_method: PaymentMethod,
    pub(super) items: Vec<OrderItemInput>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct OrderItemInput {
    pub(super) product_id: Uuid,
    pub(super) quantity: i64,
}

#[derive(Serialize, FromRow)]
pub struct Order {
    pub id: Uuid,
    pub order_no: String,
    #[serde(skip_serializing)]
    pub request_hash: String,
    pub customer_name: String,
    pub customer_email: Option<String>,
    pub customer_phone: String,
    pub delivery_address: String,
    pub payment_method: String,
    pub status: String,
    pub payment_status: String,
    pub total_ugx: i64,
    pub provider_reference: Option<String>,
    pub provider_transaction_id: Option<String>,
    pub payment_phone: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Serialize, FromRow)]
pub(super) struct OrderItem {
    pub(super) product_id: Uuid,
    pub(super) sku: String,
    pub(super) product_name: String,
    pub(super) quantity: i64,
    pub(super) unit_price_ugx: i64,
}

#[derive(Serialize)]
pub struct OrderDetail {
    #[serde(flatten)]
    pub(super) order: Order,
    pub(super) items: Vec<OrderItem>,
}

#[derive(Deserialize)]
pub(super) struct ListQuery {
    pub(super) limit: Option<i64>,
    pub(super) offset: Option<i64>,
}
