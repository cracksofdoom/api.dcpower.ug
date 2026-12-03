use serde::Deserialize;

#[derive(Deserialize)]
pub(super) struct WebhookTransaction {
    pub(super) reference: String,
    pub(super) uuid: String,
}
