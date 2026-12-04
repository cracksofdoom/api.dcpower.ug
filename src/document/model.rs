use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Invoice,
    Receipt,
}
impl Kind {
    pub fn table(self) -> &'static str {
        match self {
            Self::Invoice => "invoices",
            Self::Receipt => "receipts",
        }
    }
    pub fn path(self) -> &'static str {
        match self {
            Self::Invoice => "invoice",
            Self::Receipt => "receipt",
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Invoice => "Invoice",
            Self::Receipt => "Receipt",
        }
    }
    pub fn prefix(self) -> &'static str {
        match self {
            Self::Invoice => "INV",
            Self::Receipt => "RCT",
        }
    }
    pub fn sequence(self) -> &'static str {
        match self {
            Self::Invoice => "invoice_number_seq",
            Self::Receipt => "receipt_number_seq",
        }
    }
}
impl std::str::FromStr for Kind {
    type Err = ();
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "invoice" => Ok(Self::Invoice),
            "receipt" => Ok(Self::Receipt),
            _ => Err(()),
        }
    }
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct Document {
    pub id: Uuid,
    pub order_id: Uuid,
    pub order_no: String,
    pub number: String,
    pub status: String,
    pub notes: String,
    pub customer_name: String,
    pub customer_email: Option<String>,
    pub customer_phone: String,
    pub delivery_address: String,
    pub payment_method: String,
    pub payment_status: String,
    pub total_ugx: i64,
    pub issued_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct LineItem {
    pub sku: String,
    pub product_name: String,
    pub quantity: i64,
    pub unit_price_ugx: i64,
}

#[derive(Serialize)]
pub struct DocumentDetail {
    #[serde(flatten)]
    pub document: Document,
    pub items: Vec<LineItem>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UpdateInput {
    pub notes: String,
    pub status: String,
}

#[derive(Deserialize)]
pub struct ListQuery {
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

#[derive(Deserialize)]
pub struct AccessQuery {
    pub token: String,
}
