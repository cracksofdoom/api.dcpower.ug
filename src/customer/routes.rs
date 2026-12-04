use super::controller;
use crate::AppState;
use axum::{
    Router,
    routing::{get, post},
};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/auth/register", post(controller::register))
        .route("/auth/login", post(controller::login))
        .route("/auth/me", get(controller::me))
        .route("/auth/logout", post(controller::logout))
        .route("/me/orders", get(controller::orders))
        .route("/me/orders/{id}", get(controller::order))
}
