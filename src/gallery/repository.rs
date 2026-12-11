use super::model::*;
use crate::{AppState, http::ApiError};
use sqlx::types::Json;
use uuid::Uuid;

const ORDER_BY: &str = "ORDER BY featured DESC, completed_on DESC NULLS LAST, created_at DESC, id";

pub(super) async fn fetch_list(
    state: &AppState,
    kind: Option<GalleryKind>,
    all: bool,
    limit: i64,
    offset: i64,
) -> Result<Vec<GalleryEntry>, ApiError> {
    sqlx::query_as::<_, GalleryRow>(&format!(
        "SELECT * FROM gallery_entries WHERE ($1 OR published) AND ($2::text IS NULL OR kind=$2) {ORDER_BY} LIMIT $3 OFFSET $4"
    ))
    .bind(all)
    .bind(kind.map(GalleryKind::as_str))
    .bind(limit)
    .bind(offset)
    .fetch_all(&state.db)
    .await
    .map(|rows| rows.into_iter().map(Into::into).collect())
    .map_err(ApiError::db)
}

pub(super) async fn count_list(
    state: &AppState,
    kind: Option<GalleryKind>,
    all: bool,
) -> Result<i64, ApiError> {
    sqlx::query_scalar(
        "SELECT count(*) FROM gallery_entries WHERE ($1 OR published) AND ($2::text IS NULL OR kind=$2)",
    )
    .bind(all)
    .bind(kind.map(GalleryKind::as_str))
    .fetch_one(&state.db)
    .await
    .map_err(ApiError::db)
}

pub(super) async fn find_published_by_slug(
    state: &AppState,
    slug: &str,
) -> Result<Option<GalleryEntry>, ApiError> {
    sqlx::query_as::<_, GalleryRow>("SELECT * FROM gallery_entries WHERE slug=$1 AND published")
        .bind(slug)
        .fetch_optional(&state.db)
        .await
        .map(|row| row.map(Into::into))
        .map_err(ApiError::db)
}

/// Checks that every product and uploaded image the entry points at exists.
pub(super) async fn check_references(state: &AppState, entry: &ValidEntry) -> Result<(), ApiError> {
    let product_ids: Vec<Uuid> = entry.products.iter().map(|p| p.product_id).collect();
    if !product_ids.is_empty() {
        let found: i64 = sqlx::query_scalar("SELECT count(*) FROM products WHERE id = ANY($1)")
            .bind(&product_ids)
            .fetch_one(&state.db)
            .await
            .map_err(ApiError::db)?;
        if found != product_ids.len() as i64 {
            return Err(ApiError::Unprocessable(
                "One of the products in this entry no longer exists. Remove it and save again."
                    .into(),
            ));
        }
    }
    let mut image_ids: Vec<Uuid> = entry.media.iter().filter_map(|m| m.image_id).collect();
    image_ids.sort_unstable();
    image_ids.dedup();
    if !image_ids.is_empty() {
        let found: i64 = sqlx::query_scalar("SELECT count(*) FROM images WHERE id = ANY($1)")
            .bind(&image_ids)
            .fetch_one(&state.db)
            .await
            .map_err(ApiError::db)?;
        if found != image_ids.len() as i64 {
            return Err(ApiError::Unprocessable(
                "One of the photos did not finish uploading. Remove it, add it again and save."
                    .into(),
            ));
        }
    }
    Ok(())
}

pub(super) async fn insert(state: &AppState, entry: ValidEntry) -> Result<GalleryEntry, ApiError> {
    sqlx::query_as::<_, GalleryRow>("INSERT INTO gallery_entries(id,slug,kind,title,summary,story,location,system_size,completed_on,runs,products,media,featured,published) VALUES($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14) RETURNING *")
        .bind(Uuid::new_v4()).bind(entry.slug).bind(entry.kind.as_str()).bind(entry.title)
        .bind(entry.summary).bind(entry.story).bind(entry.location).bind(entry.system_size)
        .bind(entry.completed_on).bind(Json(entry.runs)).bind(Json(entry.products)).bind(Json(entry.media))
        .bind(entry.featured).bind(entry.published)
        .fetch_one(&state.db).await.map(Into::into).map_err(map_error)
}

pub(super) async fn replace(
    state: &AppState,
    id: Uuid,
    entry: ValidEntry,
) -> Result<Option<GalleryEntry>, ApiError> {
    sqlx::query_as::<_, GalleryRow>("UPDATE gallery_entries SET slug=$2,kind=$3,title=$4,summary=$5,story=$6,location=$7,system_size=$8,completed_on=$9,runs=$10,products=$11,media=$12,featured=$13,published=$14,updated_at=now() WHERE id=$1 RETURNING *")
        .bind(id).bind(entry.slug).bind(entry.kind.as_str()).bind(entry.title)
        .bind(entry.summary).bind(entry.story).bind(entry.location).bind(entry.system_size)
        .bind(entry.completed_on).bind(Json(entry.runs)).bind(Json(entry.products)).bind(Json(entry.media))
        .bind(entry.featured).bind(entry.published)
        .fetch_optional(&state.db).await.map(|row| row.map(Into::into)).map_err(map_error)
}

pub(super) async fn delete(state: &AppState, id: Uuid) -> Result<bool, ApiError> {
    let result = sqlx::query("DELETE FROM gallery_entries WHERE id=$1")
        .bind(id)
        .execute(&state.db)
        .await
        .map_err(ApiError::db)?;
    Ok(result.rows_affected() == 1)
}

fn map_error(error: sqlx::Error) -> ApiError {
    if let sqlx::Error::Database(db) = &error
        && db.constraint() == Some("gallery_entries_slug_unique")
    {
        return ApiError::Conflict("That web address is already used by another entry.".into());
    }
    ApiError::db(error)
}
