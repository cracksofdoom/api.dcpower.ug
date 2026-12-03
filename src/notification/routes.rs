use super::controller;
use crate::AppState;
use axum::{
    Router,
    routing::{get, post},
};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/admin/notifications", get(controller::list))
        .route("/admin/notifications/{id}/retry", post(controller::retry))
}
