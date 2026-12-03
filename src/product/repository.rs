use crate::{AppState, http::ApiError};

use super::model::*;
pub(super) async fn fetch_list(
    state: &AppState,
    query: ProductQuery,
    all: bool,
) -> Result<Vec<Product>, ApiError> {
    let limit = query.limit.unwrap_or(50);
    let offset = query.offset.unwrap_or(0);
    if !(1..=100).contains(&limit) || offset < 0 || query.q.as_ref().is_some_and(|q| q.len() > 100)
    {
        return Err(ApiError::BadRequest("invalid pagination or search".into()));
    }
    sqlx::query_as::<_, Product>("SELECT * FROM products WHERE ($1 OR active) AND ($2::text IS NULL OR category=$2) AND ($3::text IS NULL OR name ILIKE '%' || $3 || '%' OR sku ILIKE '%' || $3 || '%') ORDER BY created_at DESC LIMIT $4 OFFSET $5")
        .bind(all).bind(query.category).bind(query.q).bind(limit).bind(offset)
        .fetch_all(&state.db).await.map_err(ApiError::db)
}

pub(super) fn map_product_error(error: sqlx::Error) -> ApiError {
    if let sqlx::Error::Database(db) = &error {
        if db.code().as_deref() == Some("23505") {
            return ApiError::Conflict("SKU already exists".into());
        }
        if db.code().as_deref() == Some("23503") {
            return ApiError::BadRequest("image does not exist".into());
        }
    }
    ApiError::db(error)
}
