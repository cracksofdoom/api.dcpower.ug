use crate::AppState;
use axum::{
    Router,
    routing::{get, post},
};

use super::controller::*;
pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/admin/payments", get(list))
        .route("/admin/payments/{id}", get(get_one))
        .route("/payments/webhooks/marzpay", post(webhook))
        .route("/orders/{id}/payment", post(pay))
        .route("/admin/orders/{id}/payment/refresh", post(refresh))
        .route(
            "/admin/orders/{id}/payment/initiate",
            post(initiate_payment),
        )
        .route("/admin/orders/{id}/payment/cash", post(record_cash))
}
