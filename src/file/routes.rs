use crate::AppState;
use axum::{
    Router,
    routing::{get, post},
};

use super::controller::*;
pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/images", post(upload))
        .route("/images/{id}", get(download))
}
