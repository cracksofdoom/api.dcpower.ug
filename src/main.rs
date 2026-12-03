mod config;
mod file;
mod http;
mod inventory;
mod notification;
mod order;
mod payment;
mod product;

use anyhow::Context;
use axum::{Router, routing::get};
use sqlx::PgPool;
use std::sync::Arc;
use tower_http::{limit::RequestBodyLimitLayer, trace::TraceLayer};

#[derive(Clone)]
pub struct AppState {
    db: PgPool,
    config: Arc<config::Config>,
    client: reqwest::Client,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .init();
    let config = config::Config::from_env()?;
    let db = PgPool::connect(&config.database_url)
        .await
        .context("connect to PostgreSQL")?;
    sqlx::migrate!().run(&db).await.context("run migrations")?;
    tokio::fs::create_dir_all(&config.upload_dir).await?;
    let state = AppState {
        db,
        config: Arc::new(config),
        client: reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(15))
            .build()?,
    };
    let worker_state = state.clone();
    tokio::spawn(async move { notification::run_worker(worker_state).await });
    let app = Router::new()
        .route("/health", get(|| async { "ok" }))
        .nest(
            "/api/v1",
            Router::new()
                .merge(product::routes())
                .merge(inventory::routes())
                .merge(order::routes())
                .merge(payment::routes())
                .merge(file::routes())
                .merge(notification::routes()),
        )
        .layer(RequestBodyLimitLayer::new(6 * 1024 * 1024))
        .layer(TraceLayer::new_for_http())
        .with_state(state.clone());
    let listener = tokio::net::TcpListener::bind(state.config.listen_addr).await?;
    tracing::info!(address = %state.config.listen_addr, "shop API listening");
    axum::serve(listener, app).await?;
    Ok(())
}
