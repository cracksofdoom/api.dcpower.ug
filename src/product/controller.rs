use crate::{
    AppState,
    http::{Admin, ApiError},
};
use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use uuid::Uuid;

use super::{model::*, repository::*};
pub(super) async fn list(
    State(state): State<AppState>,
    Query(query): Query<ProductQuery>,
) -> Result<Json<Vec<Product>>, ApiError> {
    fetch_list(&state, query, false).await.map(Json)
}

pub(super) async fn list_all(
    State(state): State<AppState>,
    _admin: Admin,
    Query(query): Query<ProductQuery>,
) -> Result<Json<Vec<Product>>, ApiError> {
    fetch_list(&state, query, true).await.map(Json)
}

pub(super) async fn get_one(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Product>, ApiError> {
    sqlx::query_as::<_, Product>("SELECT * FROM products WHERE id=$1 AND active")
        .bind(id)
        .fetch_optional(&state.db)
        .await
        .map_err(ApiError::db)?
        .map(Json)
        .ok_or(ApiError::NotFound)
}

pub(super) async fn create(
    State(state): State<AppState>,
    _admin: Admin,
    Json(input): Json<ProductInput>,
) -> Result<(StatusCode, Json<Product>), ApiError> {
    input.validate()?;
    let id = Uuid::new_v4();
    let product = sqlx::query_as::<_, Product>("INSERT INTO products(id,sku,name,description,category,price_ugx,active,image_id) VALUES($1,$2,$3,$4,$5,$6,$7,$8) RETURNING *")
        .bind(id).bind(input.sku).bind(input.name).bind(input.description).bind(input.category).bind(input.price_ugx).bind(input.active).bind(input.image_id)
        .fetch_one(&state.db).await.map_err(map_product_error)?;
    Ok((StatusCode::CREATED, Json(product)))
}

pub(super) async fn update(
    State(state): State<AppState>,
    _admin: Admin,
    Path(id): Path<Uuid>,
    Json(input): Json<ProductInput>,
) -> Result<Json<Product>, ApiError> {
    input.validate()?;
    sqlx::query_as::<_, Product>("UPDATE products SET sku=$2,name=$3,description=$4,category=$5,price_ugx=$6,active=$7,image_id=$8,updated_at=now() WHERE id=$1 RETURNING *")
        .bind(id).bind(input.sku).bind(input.name).bind(input.description).bind(input.category).bind(input.price_ugx).bind(input.active).bind(input.image_id)
        .fetch_optional(&state.db).await.map_err(map_product_error)?
        .map(Json).ok_or(ApiError::NotFound)
}

pub(super) async fn deactivate(
    State(state): State<AppState>,
    _admin: Admin,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, ApiError> {
    let result = sqlx::query("UPDATE products SET active=false,updated_at=now() WHERE id=$1")
        .bind(id)
        .execute(&state.db)
        .await
        .map_err(ApiError::db)?;
    if result.rows_affected() == 0 {
        Err(ApiError::NotFound)
    } else {
        Ok(StatusCode::NO_CONTENT)
    }
}
