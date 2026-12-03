use crate::{
    AppState,
    http::{Admin, ApiError},
};
use axum::{
    Json,
    body::Bytes,
    extract::{Path, State},
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
};
use uuid::Uuid;

use super::{model::*, repository, service::*};
const MAX_IMAGE_BYTES: usize = 5 * 1024 * 1024;
pub(super) async fn upload(
    State(state): State<AppState>,
    _admin: Admin,
    headers: HeaderMap,
    body: Bytes,
) -> Result<(StatusCode, Json<Image>), ApiError> {
    let content_type = headers
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    let extension = match content_type {
        "image/jpeg" => "jpg",
        "image/png" => "png",
        "image/webp" => "webp",
        _ => return Err(ApiError::BadRequest("JPEG, PNG, or WebP required".into())),
    };
    if body.is_empty() || body.len() > MAX_IMAGE_BYTES || !matches_magic(content_type, &body) {
        return Err(ApiError::BadRequest(
            "invalid image or image exceeds 5 MiB".into(),
        ));
    }
    let id = Uuid::new_v4();
    let path = state.config.upload_dir.join(format!("{id}.{extension}"));
    tokio::fs::write(&path, &body)
        .await
        .map_err(ApiError::internal)?;
    let size = i64::try_from(body.len()).map_err(ApiError::internal)?;
    if let Err(error) = repository::insert(&state, id, content_type, size).await {
        let _ = tokio::fs::remove_file(path).await;
        return Err(error);
    }
    Ok((
        StatusCode::CREATED,
        Json(Image {
            id,
            content_type: content_type.into(),
            size_bytes: size,
            url: format!("/api/v1/images/{id}"),
        }),
    ))
}

pub(super) async fn download(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Response, ApiError> {
    let content_type = repository::content_type(&state, id)
        .await?
        .ok_or(ApiError::NotFound)?;
    let extension = match content_type.as_str() {
        "image/jpeg" => "jpg",
        "image/png" => "png",
        "image/webp" => "webp",
        _ => return Err(ApiError::Internal),
    };
    let path = state.config.upload_dir.join(format!("{id}.{extension}"));
    let data = tokio::fs::read(path).await.map_err(ApiError::internal)?;
    Ok((
        [
            (header::CONTENT_TYPE, content_type),
            (
                header::CACHE_CONTROL,
                "public, max-age=31536000, immutable".into(),
            ),
        ],
        data,
    )
        .into_response())
}
