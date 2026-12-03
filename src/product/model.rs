use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct Product {
    pub id: Uuid,
    pub sku: String,
    pub name: String,
    pub description: String,
    pub category: String,
    pub price_ugx: i64,
    pub stock_quantity: i64,
    pub active: bool,
    pub image_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ProductInput {
    pub(super) sku: String,
    pub(super) name: String,
    #[serde(default)]
    pub(super) description: String,
    #[serde(default = "default_category")]
    pub(super) category: String,
    pub(super) price_ugx: i64,
    #[serde(default = "default_active")]
    pub(super) active: bool,
    pub(super) image_id: Option<Uuid>,
}

pub(super) fn default_category() -> String {
    "solar".into()
}
pub(super) fn default_active() -> bool {
    true
}

#[derive(Deserialize)]
pub(super) struct ProductQuery {
    pub(super) category: Option<String>,
    pub(super) q: Option<String>,
    pub(super) limit: Option<i64>,
    pub(super) offset: Option<i64>,
}
