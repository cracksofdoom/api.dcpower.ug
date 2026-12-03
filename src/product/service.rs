use super::model::ProductInput;
use crate::http::{ApiError, valid_text};

impl ProductInput {
    pub(super) fn validate(&self) -> Result<(), ApiError> {
        if !valid_text(&self.sku, 80)
            || !valid_text(&self.name, 200)
            || !valid_text(&self.category, 80)
            || self.description.len() > 5000
            || self.price_ugx <= 0
        {
            return Err(ApiError::BadRequest("invalid product fields".into()));
        }
        Ok(())
    }
}
