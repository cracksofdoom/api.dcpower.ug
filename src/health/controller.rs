use crate::{AppState, http::ApiError};
use axum::extract::State;

pub(super) async fn health(State(state): State<AppState>) -> Result<&'static str, ApiError> {
    sqlx::query("SELECT 1")
        .execute(&state.db)
        .await
        .map_err(|_| ApiError::Unavailable("PostgreSQL is unavailable".into()))?;
    let mut connection = state
        .redis
        .get_multiplexed_async_connection()
        .await
        .map_err(|_| ApiError::Unavailable("Redis is unavailable".into()))?;
    let pong: String = redis::cmd("PING")
        .query_async(&mut connection)
        .await
        .map_err(|_| ApiError::Unavailable("Redis is unavailable".into()))?;
    if pong != "PONG" {
        return Err(ApiError::Unavailable("Redis is unavailable".into()));
    }
    Ok("ok")
}
