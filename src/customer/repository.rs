use super::model::{CustomerCredential, CustomerUser};
use sqlx::PgPool;
use uuid::Uuid;

pub(super) async fn insert(
    db: &PgPool,
    email: &str,
    phone: Option<&str>,
    hash: &str,
) -> Result<CustomerUser, sqlx::Error> {
    sqlx::query_as("INSERT INTO customers(id,email,phone,password_hash) VALUES($1,$2,$3,$4) RETURNING id,email,phone")
        .bind(Uuid::new_v4()).bind(email).bind(phone).bind(hash).fetch_one(db).await
}

pub(super) async fn credentials(
    db: &PgPool,
    email: &str,
) -> Result<Option<CustomerCredential>, sqlx::Error> {
    sqlx::query_as("SELECT id,email,phone,password_hash FROM customers WHERE email=$1 AND active")
        .bind(email)
        .fetch_optional(db)
        .await
}

pub(super) async fn find_active(
    db: &PgPool,
    id: Uuid,
) -> Result<Option<CustomerUser>, sqlx::Error> {
    sqlx::query_as("SELECT id,email,phone FROM customers WHERE id=$1 AND active")
        .bind(id)
        .fetch_optional(db)
        .await
}
