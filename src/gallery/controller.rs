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

use super::{model::*, repository};

async fn list_entries(
    state: &AppState,
    query: GalleryQuery,
    all: bool,
) -> Result<Json<Page<GalleryEntry>>, ApiError> {
    let (limit, offset) = page_args(query.limit, query.offset)?;
    let total = repository::count_list(state, query.kind, all).await?;
    let data = repository::fetch_list(state, query.kind, all, limit, offset).await?;
    Ok(Json(Page::new(data, limit, offset, total)))
}

pub(super) async fn list(
    State(state): State<AppState>,
    Query(query): Query<GalleryQuery>,
) -> Result<Json<Page<GalleryEntry>>, ApiError> {
    list_entries(&state, query, false).await
}

pub(super) async fn list_all(
    State(state): State<AppState>,
    _admin: Admin,
    Query(query): Query<GalleryQuery>,
) -> Result<Json<Page<GalleryEntry>>, ApiError> {
    list_entries(&state, query, true).await
}

pub(super) async fn get_by_slug(
    State(state): State<AppState>,
    Path(slug): Path<String>,
) -> Result<Json<GalleryEntry>, ApiError> {
    repository::find_published_by_slug(&state, &slug)
        .await?
        .map(Json)
        .ok_or(ApiError::NotFound)
}

pub(super) async fn create(
    State(state): State<AppState>,
    _admin: Admin,
    Json(input): Json<GalleryEntryInput>,
) -> Result<(StatusCode, Json<GalleryEntry>), ApiError> {
    let entry = input.validate()?;
    repository::check_references(&state, &entry).await?;
    let entry = repository::insert(&state, entry).await?;
    Ok((StatusCode::CREATED, Json(entry)))
}

pub(super) async fn update(
    State(state): State<AppState>,
    _admin: Admin,
    Path(id): Path<Uuid>,
    Json(input): Json<GalleryEntryInput>,
) -> Result<Json<GalleryEntry>, ApiError> {
    let entry = input.validate()?;
    repository::check_references(&state, &entry).await?;
    repository::replace(&state, id, entry)
        .await?
        .map(Json)
        .ok_or(ApiError::NotFound)
}

pub(super) async fn remove(
    State(state): State<AppState>,
    _admin: Admin,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, ApiError> {
    if repository::delete(&state, id).await? {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(ApiError::NotFound)
    }
}
