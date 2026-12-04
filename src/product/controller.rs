use crate::{
    AppState,
    http::{Admin, ApiError, Page, page_args},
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
) -> Result<Json<Page<Product>>, ApiError> {
    let (limit, offset) = page_args(query.limit, query.offset)?;
    let total = count_list(&state, &query, false).await?;
    let data = fetch_list(&state, query, false).await?;
    Ok(Json(Page::new(data, limit, offset, total)))
}

pub(super) async fn list_all(
    State(state): State<AppState>,
    _admin: Admin,
    Query(query): Query<ProductQuery>,
) -> Result<Json<Page<Product>>, ApiError> {
    let (limit, offset) = page_args(query.limit, query.offset)?;
    let total = count_list(&state, &query, true).await?;
    let data = fetch_list(&state, query, true).await?;
    Ok(Json(Page::new(data, limit, offset, total)))
}

pub(super) async fn get_one(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Product>, ApiError> {
    find_active(&state, id)
        .await?
        .map(Json)
        .ok_or(ApiError::NotFound)
}

pub(super) async fn get_by_slug(
    State(state): State<AppState>,
    Path(slug): Path<String>,
) -> Result<Json<Product>, ApiError> {
    find_active_by_slug(&state, &slug)
        .await?
        .map(Json)
        .ok_or(ApiError::NotFound)
}

pub(super) async fn create(
    State(state): State<AppState>,
    _admin: Admin,
    Json(input): Json<ProductInput>,
) -> Result<(StatusCode, Json<Product>), ApiError> {
    input.validate()?;
    let product = insert(&state, input).await?;
    Ok((StatusCode::CREATED, Json(product)))
}

pub(super) async fn update(
    State(state): State<AppState>,
    _admin: Admin,
    Path(id): Path<Uuid>,
    Json(input): Json<ProductInput>,
) -> Result<Json<Product>, ApiError> {
    input.validate()?;
    replace(&state, id, input)
        .await?
        .map(Json)
        .ok_or(ApiError::NotFound)
}

pub(super) async fn deactivate(
    State(state): State<AppState>,
    _admin: Admin,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, ApiError> {
    if !deactivate_product(&state, id).await? {
        Err(ApiError::NotFound)
    } else {
        Ok(StatusCode::NO_CONTENT)
    }
}
