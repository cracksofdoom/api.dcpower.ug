use crate::{AppState, http::ApiError};
use axum::{
    Router,
    extract::{Path, State},
    response::Redirect,
    routing::get,
};

pub fn routes() -> Router<AppState> {
    Router::new().route("/s/{code}", get(redirect))
}

async fn redirect(
    State(state): State<AppState>,
    Path(code): Path<String>,
) -> Result<Redirect, ApiError> {
    let url: Option<String> =
        sqlx::query_scalar("UPDATE short_links SET clicks=clicks+1 WHERE code=$1 RETURNING url")
            .bind(code)
            .fetch_optional(&state.db)
            .await
            .map_err(ApiError::db)?;
    Ok(Redirect::temporary(&url.ok_or(ApiError::NotFound)?))
}
