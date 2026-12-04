use super::model::*;
use crate::{AppState, http::ApiError};
use sqlx::types::Json;
use uuid::Uuid;

pub(super) async fn find_active(state: &AppState, id: Uuid) -> Result<Option<Product>, ApiError> {
    sqlx::query_as::<_, ProductRow>("SELECT * FROM products WHERE id=$1 AND active")
        .bind(id)
        .fetch_optional(&state.db)
        .await
        .map(|row| row.map(Into::into))
        .map_err(ApiError::db)
}

pub(super) async fn find_active_by_slug(
    state: &AppState,
    slug: &str,
) -> Result<Option<Product>, ApiError> {
    sqlx::query_as::<_, ProductRow>("SELECT * FROM products WHERE slug=$1 AND active")
        .bind(slug)
        .fetch_optional(&state.db)
        .await
        .map(|row| row.map(Into::into))
        .map_err(ApiError::db)
}

pub(super) async fn insert(state: &AppState, input: ProductInput) -> Result<Product, ApiError> {
    let sku = input.sku.clone().unwrap_or_else(|| input.slug.clone());
    sqlx::query_as::<_, ProductRow>("INSERT INTO products(id,slug,sku,name,brand,category,price_ugx,old_price_ugx,stock_quantity,stock_status,summary,description,features,specs,images,warranty,support,installation,applications,payment_options,featured,active,image_id) VALUES($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15,$16,$17,$18,$19,$20,$21,$22,$23) RETURNING *")
        .bind(Uuid::new_v4()).bind(input.slug).bind(sku).bind(input.name).bind(input.brand).bind(input.category)
        .bind(input.price).bind(input.old_price).bind(input.stock.as_ref().and_then(|s| s.quantity).unwrap_or(0))
        .bind(input.stock.as_ref().map(|s| s.status.as_str()).unwrap_or("out_of_stock"))
        .bind(input.summary).bind(input.description).bind(Json(input.features)).bind(Json(input.specs)).bind(Json(input.images))
        .bind(input.warranty).bind(input.support).bind(Json(input.installation)).bind(Json(input.applications))
        .bind(Json(input.payment_options)).bind(input.featured).bind(input.active).bind(input.image_id)
        .fetch_one(&state.db).await.map(Into::into).map_err(map_product_error)
}

pub(super) async fn replace(
    state: &AppState,
    id: Uuid,
    input: ProductInput,
) -> Result<Option<Product>, ApiError> {
    let sku = input.sku.clone().unwrap_or_else(|| input.slug.clone());
    sqlx::query_as::<_, ProductRow>("UPDATE products SET slug=$2,sku=$3,name=$4,brand=$5,category=$6,price_ugx=$7,old_price_ugx=$8,stock_quantity=COALESCE($9,stock_quantity),stock_status=COALESCE($10,stock_status),summary=$11,description=$12,features=$13,specs=$14,images=$15,warranty=$16,support=$17,installation=$18,applications=$19,payment_options=$20,featured=$21,active=$22,image_id=$23,updated_at=now() WHERE id=$1 RETURNING *")
        .bind(id).bind(input.slug).bind(sku).bind(input.name).bind(input.brand).bind(input.category)
        .bind(input.price).bind(input.old_price).bind(input.stock.as_ref().and_then(|s| s.quantity))
        .bind(input.stock.as_ref().map(|s| s.status.as_str()))
        .bind(input.summary).bind(input.description).bind(Json(input.features)).bind(Json(input.specs)).bind(Json(input.images))
        .bind(input.warranty).bind(input.support).bind(Json(input.installation)).bind(Json(input.applications))
        .bind(Json(input.payment_options)).bind(input.featured).bind(input.active).bind(input.image_id)
        .fetch_optional(&state.db).await.map(|row| row.map(Into::into)).map_err(map_product_error)
}

pub(super) async fn deactivate_product(state: &AppState, id: Uuid) -> Result<bool, ApiError> {
    let result = sqlx::query("UPDATE products SET active=false,updated_at=now() WHERE id=$1")
        .bind(id)
        .execute(&state.db)
        .await
        .map_err(ApiError::db)?;
    Ok(result.rows_affected() == 1)
}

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
    sqlx::query_as::<_, ProductRow>("SELECT * FROM products WHERE ($1 OR active) AND ($2::text IS NULL OR category=$2) AND ($3::text IS NULL OR name ILIKE '%' || $3 || '%' OR sku ILIKE '%' || $3 || '%' OR slug ILIKE '%' || $3 || '%') ORDER BY created_at DESC LIMIT $4 OFFSET $5")
        .bind(all).bind(query.category).bind(query.q).bind(limit).bind(offset)
        .fetch_all(&state.db).await.map(|rows| rows.into_iter().map(Into::into).collect()).map_err(ApiError::db)
}

pub(super) async fn count_list(
    state: &AppState,
    query: &ProductQuery,
    all: bool,
) -> Result<i64, ApiError> {
    sqlx::query_scalar("SELECT count(*) FROM products WHERE ($1 OR active) AND ($2::text IS NULL OR category=$2) AND ($3::text IS NULL OR name ILIKE '%' || $3 || '%' OR sku ILIKE '%' || $3 || '%' OR slug ILIKE '%' || $3 || '%')")
        .bind(all).bind(&query.category).bind(&query.q).fetch_one(&state.db).await.map_err(ApiError::db)
}

pub(super) fn map_product_error(error: sqlx::Error) -> ApiError {
    if let sqlx::Error::Database(db) = &error {
        if db.code().as_deref() == Some("23505") {
            return ApiError::Conflict("SKU or slug already exists".into());
        }
        if db.code().as_deref() == Some("23503") {
            return ApiError::BadRequest("image does not exist".into());
        }
    }
    ApiError::db(error)
}
