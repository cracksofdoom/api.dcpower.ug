use crate::http::ApiError;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

pub async fn shorten(
    tx: &mut Transaction<'_, Postgres>,
    url: &str,
    public_base_url: &str,
) -> Result<String, ApiError> {
    for _ in 0..5 {
        let code = Uuid::new_v4().simple().to_string()[..10].to_owned();
        let inserted: Option<String> = sqlx::query_scalar(
            "INSERT INTO short_links(code,url) VALUES($1,$2) ON CONFLICT DO NOTHING RETURNING code",
        )
        .bind(&code)
        .bind(url)
        .fetch_optional(&mut **tx)
        .await
        .map_err(ApiError::db)?;
        let code = match inserted {
            Some(code) => code,
            None => sqlx::query_scalar("SELECT code FROM short_links WHERE url=$1")
                .bind(url)
                .fetch_optional(&mut **tx)
                .await
                .map_err(ApiError::db)?
                .unwrap_or_default(),
        };
        if !code.is_empty() {
            return Ok(format!(
                "{}/s/{code}",
                public_base_url.trim_end_matches('/')
            ));
        }
    }
    Err(ApiError::Unavailable(
        "Could not create a short link".into(),
    ))
}
