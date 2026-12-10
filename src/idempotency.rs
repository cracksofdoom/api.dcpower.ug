use crate::{AppState, http::ApiError};
use axum::{
    body::{Body, to_bytes},
    extract::State,
    http::{Method, Request, Response, StatusCode, header},
    middleware::Next,
    response::IntoResponse,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use uuid::Uuid;

#[derive(Serialize, Deserialize)]
struct Record {
    hash: String,
    status: Option<u16>,
    content_type: Option<String>,
    body: Vec<u8>,
}

pub async fn middleware(
    State(state): State<AppState>,
    request: Request<Body>,
    next: Next,
) -> Response<Body> {
    let method = request.method().clone();
    let path = request.uri().path().to_owned();
    let should_apply = matches!(
        method,
        Method::POST | Method::PUT | Method::PATCH | Method::DELETE
    ) && !path.starts_with("/api/v1/auth/")
        && !path.starts_with("/api/v1/admin/auth/")
        && path != "/api/v1/orders"
        && !path.starts_with("/api/v1/orders/")
        && path != "/api/v1/payments/webhooks/marzpay";
    if !should_apply {
        return next.run(request).await;
    }
    let Some(key) = request.headers().get("idempotency-key") else {
        return next.run(request).await;
    };
    let key = match key
        .to_str()
        .ok()
        .and_then(|value| Uuid::parse_str(value).ok())
    {
        Some(key) => key,
        None => {
            return ApiError::BadRequest("Idempotency-Key must be a UUID".into()).into_response();
        }
    };
    let bearer = match request
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
    {
        Some(bearer) => bearer,
        None => return ApiError::Unauthorized.into_response(),
    };
    let admin = match crate::auth::authenticate(&state, bearer).await {
        Ok(admin) => admin,
        Err(error) => return error.into_response(),
    };
    let content_type = request
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .unwrap_or("")
        .to_owned();
    let uri = request.uri().to_string();
    let (parts, body) = request.into_parts();
    let body = match to_bytes(body, 6 * 1024 * 1024).await {
        Ok(body) => body,
        Err(_) => return ApiError::BadRequest("Request body is too large".into()).into_response(),
    };
    let hash = format!(
        "{:x}",
        Sha256::digest(
            [
                method.as_str().as_bytes(),
                uri.as_bytes(),
                content_type.as_bytes(),
                body.as_ref()
            ]
            .concat()
        )
    );
    let scope = format!("{}:{}:{}", admin.id, method, path);
    let cache_key = format!(
        "api:idempotency:{:x}:{key}",
        Sha256::digest(scope.as_bytes())
    );
    let mut redis = match state.redis.get_multiplexed_async_connection().await {
        Ok(redis) => redis,
        Err(error) => return ApiError::internal(error).into_response(),
    };
    let pending = Record {
        hash: hash.clone(),
        status: None,
        content_type: None,
        body: Vec::new(),
    };
    let pending = match serde_json::to_string(&pending) {
        Ok(value) => value,
        Err(error) => return ApiError::internal(error).into_response(),
    };
    let reserved: Option<String> = match redis::cmd("SET")
        .arg(&cache_key)
        .arg(pending)
        .arg("NX")
        .arg("EX")
        .arg(60)
        .query_async(&mut redis)
        .await
    {
        Ok(value) => value,
        Err(error) => return ApiError::internal(error).into_response(),
    };
    if reserved.is_none() {
        let existing: Option<String> = match redis::cmd("GET")
            .arg(&cache_key)
            .query_async(&mut redis)
            .await
        {
            Ok(value) => value,
            Err(error) => return ApiError::internal(error).into_response(),
        };
        let Some(existing) = existing.and_then(|value| serde_json::from_str::<Record>(&value).ok())
        else {
            return ApiError::Conflict("Please retry this request".into()).into_response();
        };
        if existing.hash != hash {
            return ApiError::Conflict(
                "This idempotency key was used for a different request".into(),
            )
            .into_response();
        }
        let Some(status) = existing.status else {
            return ApiError::Conflict(
                "This request is still being processed. Please retry shortly".into(),
            )
            .into_response();
        };
        let mut response =
            Response::builder().status(StatusCode::from_u16(status).unwrap_or(StatusCode::OK));
        if let Some(content_type) = existing.content_type {
            response = response.header(header::CONTENT_TYPE, content_type);
        }
        return response
            .header("Idempotent-Replayed", "true")
            .body(Body::from(existing.body))
            .unwrap_or_else(|_| ApiError::Internal.into_response());
    }
    let request = Request::from_parts(parts, Body::from(body));
    let response = next.run(request).await;
    if !response.status().is_success() {
        let _: Result<i64, _> = redis::cmd("DEL")
            .arg(cache_key)
            .query_async(&mut redis)
            .await;
        return response;
    }
    let (parts, body) = response.into_parts();
    let bytes = match to_bytes(body, 16 * 1024 * 1024).await {
        Ok(bytes) => bytes,
        Err(error) => return ApiError::internal(error).into_response(),
    };
    let record = Record {
        hash,
        status: Some(parts.status.as_u16()),
        content_type: parts
            .headers
            .get(header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .map(ToOwned::to_owned),
        body: bytes.to_vec(),
    };
    if let Ok(value) = serde_json::to_string(&record) {
        let stored: Result<(), _> = redis::cmd("SET")
            .arg(&cache_key)
            .arg(value)
            .arg("EX")
            .arg(24 * 60 * 60)
            .query_async(&mut redis)
            .await;
        if let Err(error) = stored {
            tracing::warn!(%error, "could not save idempotency response");
        }
    }
    Response::from_parts(parts, Body::from(bytes))
}
