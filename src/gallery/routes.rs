use crate::AppState;
use axum::{
    Router,
    routing::{get, put},
};

use super::controller::*;
pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/gallery", get(list))
        .route("/gallery/{slug}", get(get_by_slug))
        .route("/admin/gallery", get(list_all).post(create))
        .route("/admin/gallery/{id}", put(update).delete(remove))
}
