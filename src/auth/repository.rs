use super::model::{AdminCredential, AdminUser};
use sqlx::PgPool;
use uuid::Uuid;

pub(super) async fn find_credentials(
    db: &PgPool,
    email: &str,
) -> Result<Option<AdminCredential>, sqlx::Error> {
    sqlx::query_as("SELECT id,email,password_hash FROM admin_users WHERE email=$1 AND active")
        .bind(email)
        .fetch_optional(db)
        .await
}

pub(super) async fn find_active(db: &PgPool, id: Uuid) -> Result<Option<AdminUser>, sqlx::Error> {
    sqlx::query_as("SELECT id,email FROM admin_users WHERE id=$1 AND active")
        .bind(id)
        .fetch_optional(db)
        .await
}

pub(super) async fn insert(db: &PgPool, email: &str, hash: &str) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO admin_users(id,email,password_hash) VALUES($1,$2,$3)")
        .bind(Uuid::new_v4())
        .bind(email)
        .bind(hash)
        .execute(db)
        .await?;
    Ok(())
}
