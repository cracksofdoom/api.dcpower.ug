use super::controller;
use crate::AppState;
use axum::{
    Router,
    routing::{get, post},
};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/admin/invoices", get(controller::list_invoices))
        .route(
            "/admin/invoices/{id}",
            get(controller::get_invoice)
                .put(controller::update_invoice)
                .delete(controller::void_invoice),
        )
        .route("/admin/invoices/{id}/pdf", get(controller::invoice_pdf))
        .route(
            "/admin/orders/{order_id}/invoice",
            post(controller::create_invoice),
        )
        .route("/admin/receipts", get(controller::list_receipts))
        .route(
            "/admin/receipts/{id}",
            get(controller::get_receipt)
                .put(controller::update_receipt)
                .delete(controller::void_receipt),
        )
        .route("/admin/receipts/{id}/pdf", get(controller::receipt_pdf))
        .route(
            "/admin/orders/{order_id}/receipt",
            post(controller::create_receipt),
        )
        .route("/documents/{kind}/{id}/pdf", get(controller::public_pdf))
        .route("/me/invoices", get(controller::my_invoices))
        .route("/me/invoices/{id}", get(controller::my_invoice))
        .route("/me/invoices/{id}/pdf", get(controller::my_invoice_pdf))
        .route("/me/receipts", get(controller::my_receipts))
        .route("/me/receipts/{id}", get(controller::my_receipt))
        .route("/me/receipts/{id}/pdf", get(controller::my_receipt_pdf))
}
