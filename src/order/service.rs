use super::model::{OrderInput, PaymentMethod};
use crate::{
    http::{ApiError, valid_text},
    payment,
};
use sha2::{Digest, Sha256};

pub(super) fn prepare_order(body: &mut OrderInput) -> Result<String, ApiError> {
    if !valid_text(&body.customer_name, 200)
        || payment::normalize_ugandan_phone(&body.customer_phone).is_none()
        || !valid_text(&body.delivery_address, 1000)
        || body
            .customer_email
            .as_ref()
            .is_some_and(|e| e.len() > 254 || !e.contains('@'))
        || body.items.is_empty()
        || body.items.len() > 50
        || body
            .items
            .iter()
            .any(|i| i.quantity <= 0 || i.quantity > 1000)
    {
        return Err(ApiError::BadRequest(
            "Check the customer details and items in your order".into(),
        ));
    }
    if body.payment_method != PaymentMethod::CashOnDelivery {
        let provider = payment::phone_provider(&body.customer_phone).ok_or_else(|| {
            ApiError::BadRequest("valid Ugandan MTN or Airtel number required".into())
        })?;
        if provider != body.payment_method.as_str() {
            return Err(ApiError::BadRequest(
                "phone network does not match payment method".into(),
            ));
        }
    }
    body.items.sort_by_key(|item| item.product_id);
    if body
        .items
        .windows(2)
        .any(|pair| pair[0].product_id == pair[1].product_id)
    {
        return Err(ApiError::BadRequest("duplicate product in order".into()));
    }
    let request_hash = format!(
        "{:x}",
        Sha256::digest(serde_json::to_vec(&body).map_err(ApiError::internal)?)
    );
    Ok(request_hash)
}
