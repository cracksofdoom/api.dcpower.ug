use std::{
    env,
    sync::{Arc, Mutex},
};

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Redirect, Response},
    routing::{get, post},
    Json, Router,
};
use rand::{distributions::Alphanumeric, Rng};
use rusqlite::{params, Connection, ErrorCode, OptionalExtension};
use serde::{Deserialize, Serialize};
use url::Url;

const CODE_LEN: usize = 7;
const MAX_RETRIES: usize = 5;

#[derive(Clone)]
struct AppState {
    db: Arc<Mutex<Connection>>,
    base_url: String,
}

#[derive(Deserialize)]
struct ShortenRequest {
    url: String,
    alias: Option<String>,
}

#[derive(Serialize)]
struct ShortenResponse {
    code: String,
    short_url: String,
    original_url: String,
}

#[derive(Serialize)]
struct StatsResponse {
    code: String,
    original_url: String,
    clicks: i64,
    created_at: String,
}

enum AppError {
    BadRequest(String),
    Conflict(String),
    NotFound,
    Internal,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, msg) = match self {
            AppError::BadRequest(m) => (StatusCode::BAD_REQUEST, m),
            AppError::Conflict(m) => (StatusCode::CONFLICT, m),
            AppError::NotFound => (StatusCode::NOT_FOUND, "link not found".to_string()),
            AppError::Internal => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "internal error".to_string(),
            ),
        };
        (status, Json(serde_json::json!({ "error": msg }))).into_response()
    }
}

fn init_db(path: &str) -> rusqlite::Result<Connection> {
    let conn = Connection::open(path)?;
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS links (
            code       TEXT PRIMARY KEY,
            url        TEXT NOT NULL,
            clicks     INTEGER NOT NULL DEFAULT 0,
            created_at TEXT NOT NULL DEFAULT (datetime('now'))
        );",
    )?;
    Ok(conn)
}

fn random_code() -> String {
    rand::thread_rng()
        .sample_iter(&Alphanumeric)
        .take(CODE_LEN)
        .map(char::from)
        .collect()
}

fn validate_alias(alias: &str) -> Result<(), AppError> {
    let ok_len = (3..=32).contains(&alias.len());
    let ok_chars = alias
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    if !ok_len || !ok_chars {
        return Err(AppError::BadRequest(
            "alias must be 3-32 chars: letters, digits, - or _".into(),
        ));
    }
    if alias.eq_ignore_ascii_case("api") {
        return Err(AppError::BadRequest("alias is reserved".into()));
    }
    Ok(())
}

/// Returns Ok(true) if inserted, Ok(false) if the code already exists.
fn try_insert(db: &Connection, code: &str, url: &str) -> Result<bool, AppError> {
    match db.execute(
        "INSERT INTO links (code, url) VALUES (?1, ?2)",
        params![code, url],
    ) {
        Ok(_) => Ok(true),
        Err(rusqlite::Error::SqliteFailure(e, _)) if e.code == ErrorCode::ConstraintViolation => {
            Ok(false)
        }
        Err(_) => Err(AppError::Internal),
    }
}

async fn shorten(
    State(state): State<AppState>,
    Json(req): Json<ShortenRequest>,
) -> Result<(StatusCode, Json<ShortenResponse>), AppError> {
    let parsed = Url::parse(req.url.trim())
        .map_err(|_| AppError::BadRequest("invalid url".into()))?;
    if !matches!(parsed.scheme(), "http" | "https") || parsed.host_str().is_none() {
        return Err(AppError::BadRequest("only http and https urls are allowed".into()));
    }
    let original = parsed.to_string();

    let db = state.db.lock().map_err(|_| AppError::Internal)?;

    let code = match req.alias.as_deref() {
        Some(alias) => {
            validate_alias(alias)?;
            if !try_insert(&db, alias, &original)? {
                return Err(AppError::Conflict("alias already taken".into()));
            }
            alias.to_string()
        }
        None => {
            let mut found = None;
            for _ in 0..MAX_RETRIES {
                let candidate = random_code();
                if try_insert(&db, &candidate, &original)? {
                    found = Some(candidate);
                    break;
                }
            }
            found.ok_or(AppError::Internal)?
        }
    };

    Ok((
        StatusCode::CREATED,
        Json(ShortenResponse {
            short_url: format!("{}/{}", state.base_url, code),
            code,
            original_url: original,
        }),
    ))
}

async fn redirect(
    State(state): State<AppState>,
    Path(code): Path<String>,
) -> Result<Redirect, AppError> {
    let db = state.db.lock().map_err(|_| AppError::Internal)?;
    let url: Option<String> = db
        .query_row(
            "UPDATE links SET clicks = clicks + 1 WHERE code = ?1 RETURNING url",
            params![code],
            |row| row.get(0),
        )
        .optional()
        .map_err(|_| AppError::Internal)?;
    let url = url.ok_or(AppError::NotFound)?;
    Ok(Redirect::temporary(&url))
}

async fn stats(
    State(state): State<AppState>,
    Path(code): Path<String>,
) -> Result<Json<StatsResponse>, AppError> {
    let db = state.db.lock().map_err(|_| AppError::Internal)?;
    let row = db
        .query_row(
            "SELECT url, clicks, created_at FROM links WHERE code = ?1",
            params![code],
            |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?, r.get::<_, String>(2)?)),
        )
        .optional()
        .map_err(|_| AppError::Internal)?;
    let (original_url, clicks, created_at) = row.ok_or(AppError::NotFound)?;
    Ok(Json(StatsResponse {
        code,
        original_url,
        clicks,
        created_at,
    }))
}

#[tokio::main]
async fn main() {
    let port = env::var("PORT").unwrap_or_else(|_| "3000".into());
    let db_path = env::var("DATABASE_PATH").unwrap_or_else(|_| "links.db".into());
    let base_url = env::var("BASE_URL")
        .unwrap_or_else(|_| format!("http://localhost:{port}"))
        .trim_end_matches('/')
        .to_string();

    let conn = init_db(&db_path).expect("failed to open database");
    let state = AppState {
        db: Arc::new(Mutex::new(conn)),
        base_url,
    };

    let app = Router::new()
        .route("/api/shorten", post(shorten))
        .route("/api/stats/:code", get(stats))
        .route("/:code", get(redirect))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{port}"))
        .await
        .expect("failed to bind port");
    println!("listening on port {port}");
    axum::serve(listener, app).await.expect("server error");
}
