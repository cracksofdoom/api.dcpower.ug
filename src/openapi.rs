use crate::AppState;
use axum::{Router, http::header, routing::get};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/openapi.json", get(openapi))
        .route("/postman/collection.json", get(collection))
        .route("/postman/environment.json", get(environment))
}

async fn openapi() -> ([(header::HeaderName, &'static str); 1], &'static str) {
    (
        [(header::CONTENT_TYPE, "application/json; charset=utf-8")],
        include_str!("../openapi.json"),
    )
}

async fn collection() -> ([(header::HeaderName, &'static str); 1], &'static str) {
    (
        [(header::CONTENT_TYPE, "application/json; charset=utf-8")],
        include_str!("../api-client/dc-power.postman_collection.json"),
    )
}

async fn environment() -> ([(header::HeaderName, &'static str); 1], &'static str) {
    (
        [(header::CONTENT_TYPE, "application/json; charset=utf-8")],
        include_str!("../api-client/dc-power.local.postman_environment.json"),
    )
}
