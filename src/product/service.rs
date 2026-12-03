use super::model::ProductInput;
use crate::http::{ApiError, valid_text};

const CATEGORIES: [&str; 9] = [
    "Solar Panels & Lighting",
    "Solar Lights",
    "Solar Street Lights",
    "Solar Flood Lights",
    "Batteries & Energy Storage",
    "Commercial & Industrial Solar",
    "Complete Solar Systems & Kits",
    "Inverters, Chargers & MPPTs",
    "Monitoring & Communication Accessories",
];

impl ProductInput {
    pub(super) fn validate(&self) -> Result<(), ApiError> {
        if self.slug.is_empty()
            || self.slug.len() > 200
            || !self
                .slug
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
            || self.sku.as_ref().is_some_and(|sku| !valid_text(sku, 80))
            || !valid_text(&self.name, 200)
            || !valid_text(&self.brand, 100)
            || !CATEGORIES.contains(&self.category.as_str())
            || !valid_text(&self.summary, 1000)
            || self.description.len() > 5000
            || self.price.is_some_and(|price| price <= 0)
            || self.old_price.is_some_and(|price| price <= 0)
            || self
                .stock
                .as_ref()
                .and_then(|stock| stock.quantity)
                .is_some_and(|quantity| quantity < 0)
            || self.features.iter().any(|v| !valid_text(v, 500))
            || self
                .specs
                .iter()
                .any(|v| !valid_text(&v[0], 100) || !valid_text(&v[1], 500))
            || self.images.iter().any(|v| !valid_text(v, 1000))
            || self.installation.iter().any(|v| !valid_text(v, 500))
            || self.applications.iter().any(|v| !valid_text(v, 500))
            || self.payment_options.iter().any(|v| {
                !valid_text(&v.name, 200)
                    || !valid_text(&v.description, 1000)
                    || v.payments.is_some_and(|n| n <= 0)
                    || v.amount_per_payment.is_some_and(|n| n <= 0)
            })
        {
            return Err(ApiError::BadRequest("invalid product fields".into()));
        }
        Ok(())
    }
}
