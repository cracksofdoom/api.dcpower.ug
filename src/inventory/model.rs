use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Adjustment {
    pub(super) delta: i64,
    pub(super) reason: String,
}

#[derive(Deserialize)]
pub(super) struct ListQuery {
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

#[derive(Serialize, FromRow)]
pub(super) struct Movement {
    pub(super) id: Uuid,
    pub(super) product_id: Uuid,
    pub(super) delta: i64,
    pub(super) reason: String,
    pub(super) created_at: DateTime<Utc>,
}
