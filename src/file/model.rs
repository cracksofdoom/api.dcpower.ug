use serde::Serialize;
use uuid::Uuid;

#[derive(Serialize)]
pub(super) struct Image {
    pub(super) id: Uuid,
    pub(super) content_type: String,
    pub(super) size_bytes: i64,
    pub(super) url: String,
}
