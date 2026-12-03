use crate::AppState;
use axum::{Router, routing::get};

use super::controller::*;
pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/products", get(list).post(create))
        .route("/products/slug/{slug}", get(get_by_slug))
        .route(
            "/products/{id}",
            get(get_one).put(update).delete(deactivate),
        )
        .route("/admin/products", get(list_all))
}
