use super::{
    model::{CustomerUser, LoginInput, LoginOutput, RegisterInput},
    service,
};
use crate::{
    AppState,
    http::{ApiError, Customer, Page, page_args},
    order::{Order, OrderDetail},
};
use axum::{
    Json,
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode, header},
};
use serde::Deserialize;
use uuid::Uuid;

pub(super) async fn register(
    State(state): State<AppState>,
    Json(input): Json<RegisterInput>,
) -> Result<(StatusCode, Json<LoginOutput>), ApiError> {
    Ok((
        StatusCode::CREATED,
        Json(service::register(&state, input).await?),
    ))
}

pub(super) async fn login(
    State(state): State<AppState>,
    Json(input): Json<LoginInput>,
) -> Result<Json<LoginOutput>, ApiError> {
    Ok(Json(service::login(&state, input).await?))
}

pub(super) async fn me(user: Customer) -> Json<CustomerUser> {
    Json(user.0)
}

pub(super) async fn logout(
    State(state): State<AppState>,
    _user: Customer,
    headers: HeaderMap,
) -> Result<StatusCode, ApiError> {
    let token = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .ok_or(ApiError::Unauthorized)?;
    crate::token::revoke(&state, token, crate::token::Role::Customer).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
pub(super) struct ListQuery {
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

pub(super) async fn orders(
    State(state): State<AppState>,
    user: Customer,
    Query(query): Query<ListQuery>,
) -> Result<Json<Page<Order>>, ApiError> {
    let (limit, offset) = page_args(query.limit, query.offset)?;
    let total: i64 = sqlx::query_scalar("SELECT count(*) FROM orders WHERE customer_id=$1")
        .bind(user.0.id)
        .fetch_one(&state.db)
        .await
        .map_err(ApiError::db)?;
    let rows = sqlx::query_as::<_, Order>("SELECT * FROM orders WHERE customer_id=$1 ORDER BY created_at DESC,id DESC LIMIT $2 OFFSET $3")
        .bind(user.0.id).bind(limit).bind(offset).fetch_all(&state.db).await.map_err(ApiError::db)?;
    Ok(Json(Page::new(rows, limit, offset, total)))
}

pub(super) async fn order(
    State(state): State<AppState>,
    user: Customer,
    Path(id): Path<Uuid>,
) -> Result<Json<OrderDetail>, ApiError> {
    let exists: bool =
        sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM orders WHERE id=$1 AND customer_id=$2)")
            .bind(id)
            .bind(user.0.id)
            .fetch_one(&state.db)
            .await
            .map_err(ApiError::db)?;
    if !exists {
        return Err(ApiError::NotFound);
    }
    crate::order::repository::detail(&state, id).await.map(Json)
}
