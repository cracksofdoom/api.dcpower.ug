use crate::AppState;
use axum::{Router, routing::get};

use super::controller::*;
pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/orders", axum::routing::post(create))
        .route("/orders/{id}", get(get_customer))
        .route("/admin/orders", get(list))
        .route("/admin/orders/{id}", get(get_one))
        .route("/admin/orders/{id}/fulfill", axum::routing::post(fulfill))
        .route("/admin/orders/{id}/cancel", axum::routing::post(cancel))
}
