use crate::AppState;
use axum::{Router, routing::post};

use super::controller::*;
pub fn routes() -> Router<AppState> {
    Router::new().route("/admin/products/{id}/inventory", post(adjust).get(history))
}
