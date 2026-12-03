use super::controller;
use crate::AppState;
use axum::{
    Router,
    routing::{get, post},
};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/admin/auth/login", post(controller::login))
        .route("/admin/auth/me", get(controller::me))
        .route("/admin/auth/logout", post(controller::logout))
}
