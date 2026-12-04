use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Clone, Debug, Serialize, FromRow)]
pub struct CustomerUser {
    pub id: Uuid,
    pub email: String,
    pub phone: Option<String>,
}

#[derive(FromRow)]
pub(super) struct CustomerCredential {
    pub id: Uuid,
    pub email: String,
    pub phone: Option<String>,
    pub password_hash: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct RegisterInput {
    pub email: String,
    pub phone: Option<String>,
    pub password: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct LoginInput {
    pub email: String,
    pub password: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct LoginOutput {
    pub access_token: String,
    pub expires_in: u64,
    pub user: CustomerUser,
}
