mod auth;
mod config;
mod file;
mod health;
mod http;
mod inventory;
mod notification;
mod openapi;
mod order;
mod payment;
mod product;

use anyhow::Context;
use axum::Router;
use sqlx::PgPool;
use std::{
    io::{self, Write},
    sync::Arc,
};
use tower_http::{limit::RequestBodyLimitLayer, trace::TraceLayer};

#[derive(Clone)]
pub struct AppState {
    db: PgPool,
    config: Arc<config::Config>,
    client: reqwest::Client,
    redis: redis::Client,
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
    if std::env::args().nth(1).as_deref() == Some("migrate") {
        return Ok(());
    }
    if std::env::args().nth(1).as_deref() == Some("admin-create") {
        let email = match std::env::args()
            .nth(2)
            .filter(|value| !value.trim().is_empty())
        {
            Some(email) => email,
            None => {
                print!("Admin email: ");
                io::stdout().flush()?;
                let mut email = String::new();
                if io::stdin().read_line(&mut email)? == 0 {
                    anyhow::bail!(
                        "admin email is required; use make admin-create EMAIL=you@example.com"
                    );
                }
                email
            }
        };
        let email = auth::normalize_admin_email(&email)?;
        let password = rpassword::prompt_password("Admin password: ")?;
        auth::create_admin(&db, &email, &password).await?;
        println!("Admin user created: {email}");
        return Ok(());
    }
    let redis = redis::Client::open(config.redis_url.as_str()).context("configure Redis")?;
    let mut redis_connection = redis
        .get_multiplexed_async_connection()
        .await
        .context("connect to Redis")?;
    let pong: String = redis::cmd("PING")
        .query_async(&mut redis_connection)
        .await
        .context("ping Redis")?;
    anyhow::ensure!(pong == "PONG", "unexpected Redis PING response");
    tokio::fs::create_dir_all(&config.upload_dir).await?;
    let state = AppState {
        db,
        config: Arc::new(config),
        client: reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(15))
            .build()?,
        redis,
    };
    let worker_state = state.clone();
    tokio::spawn(async move { notification::run_worker(worker_state).await });
    let app = Router::new()
        .merge(health::routes())
        .merge(openapi::routes())
        .nest(
            "/api/v1",
            Router::new()
                .merge(auth::routes())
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
