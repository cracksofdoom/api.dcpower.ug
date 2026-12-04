use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, types::Json};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PaymentOption {
    pub name: String,
    pub description: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payments: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount_per_payment: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StockStatus {
    InStock,
    OutOfStock,
    PreOrder,
}

impl StockStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::InStock => "in_stock",
            Self::OutOfStock => "out_of_stock",
            Self::PreOrder => "pre_order",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stock {
    pub status: StockStatus,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantity: Option<i64>,
}

#[derive(Debug, Clone, FromRow)]
pub(super) struct ProductRow {
    pub id: Uuid,
    pub slug: String,
    pub sku: String,
    pub name: String,
    pub brand: String,
    pub category: String,
    pub price_ugx: Option<i64>,
    pub old_price_ugx: Option<i64>,
    pub stock_quantity: i64,
    pub stock_status: String,
    pub summary: String,
    pub description: String,
    pub features: Json<Vec<String>>,
    pub specs: Json<Vec<[String; 2]>>,
    pub images: Json<Vec<String>>,
    pub warranty: Option<String>,
    pub support: Option<String>,
    pub installation: Json<Vec<String>>,
    pub applications: Json<Vec<String>>,
    pub payment_options: Json<Vec<PaymentOption>>,
    pub featured: bool,
    pub active: bool,
    pub image_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Product {
    pub id: Uuid,
    pub slug: String,
    pub name: String,
    pub brand: String,
    pub category: String,
    pub price: Option<i64>,
    pub old_price: Option<i64>,
    pub stock: Stock,
    pub sku: String,
    pub summary: String,
    pub description: String,
    pub features: Vec<String>,
    pub specs: Vec<[String; 2]>,
    pub images: Vec<String>,
    pub warranty: Option<String>,
    pub support: Option<String>,
    pub installation: Vec<String>,
    pub applications: Vec<String>,
    pub payment_options: Vec<PaymentOption>,
    pub featured: bool,
    pub active: bool,
    pub image_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<ProductRow> for Product {
    fn from(row: ProductRow) -> Self {
        let status = match row.stock_status.as_str() {
            "in_stock" => StockStatus::InStock,
            "pre_order" => StockStatus::PreOrder,
            _ => StockStatus::OutOfStock,
        };
        Self {
            id: row.id,
            slug: row.slug,
            name: row.name,
            brand: row.brand,
            category: row.category,
            price: row.price_ugx,
            old_price: row.old_price_ugx,
            stock: Stock {
                status,
                quantity: Some(row.stock_quantity),
            },
            sku: row.sku,
            summary: row.summary,
            description: row.description,
            features: row.features.0,
            specs: row.specs.0,
            images: row.images.0,
            warranty: row.warranty,
            support: row.support,
            installation: row.installation.0,
            applications: row.applications.0,
            payment_options: row.payment_options.0,
            featured: row.featured,
            active: row.active,
            image_id: row.image_id,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct ProductInput {
    pub(super) slug: String,
    pub(super) sku: Option<String>,
    pub(super) name: String,
    pub(super) brand: String,
    pub(super) category: String,
    pub(super) price: Option<i64>,
    pub(super) old_price: Option<i64>,
    pub(super) stock: Option<Stock>,
    pub(super) summary: String,
    pub(super) description: String,
    #[serde(default)]
    pub(super) features: Vec<String>,
    #[serde(default)]
    pub(super) specs: Vec<[String; 2]>,
    #[serde(default)]
    pub(super) images: Vec<String>,
    pub(super) warranty: Option<String>,
    pub(super) support: Option<String>,
    #[serde(default)]
    pub(super) installation: Vec<String>,
    #[serde(default)]
    pub(super) applications: Vec<String>,
    #[serde(default)]
    pub(super) payment_options: Vec<PaymentOption>,
    #[serde(default)]
    pub(super) featured: bool,
    #[serde(default = "default_active")]
    pub(super) active: bool,
    pub(super) image_id: Option<Uuid>,
}

pub(super) fn default_active() -> bool {
    true
}

#[derive(Clone, Deserialize)]
pub(super) struct ProductQuery {
    pub(super) category: Option<String>,
    pub(super) q: Option<String>,
    pub(super) limit: Option<i64>,
    pub(super) offset: Option<i64>,
}
