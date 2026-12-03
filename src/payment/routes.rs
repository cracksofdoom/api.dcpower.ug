use crate::AppState;
use axum::{Router, routing::post};

use super::controller::*;
pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/payments/webhooks/marzpay", post(webhook))
        .route("/admin/orders/{id}/payment/refresh", post(refresh))
        .route(
            "/admin/orders/{id}/payment/initiate",
            post(initiate_payment),
        )
        .route("/admin/orders/{id}/payment/cash", post(record_cash))
}
