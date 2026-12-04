use super::{
    model::{AccessQuery, Document, DocumentDetail, Kind, ListQuery, UpdateInput},
    repository, service,
};
use crate::{
    AppState,
    http::{Admin, ApiError, Customer, Page, page_args},
};
use axum::{
    Json,
    extract::{Path, Query, State},
    http::{StatusCode, header},
    response::{IntoResponse, Response},
};
use uuid::Uuid;

async fn list(
    state: AppState,
    kind: Kind,
    query: ListQuery,
) -> Result<Json<Page<Document>>, ApiError> {
    let (limit, offset) = page_args(query.limit, query.offset)?;
    let total = repository::count(&state, kind).await?;
    let data = repository::list(&state, kind, limit, offset).await?;
    Ok(Json(Page::new(data, limit, offset, total)))
}

async fn get(state: AppState, kind: Kind, id: Uuid) -> Result<Json<DocumentDetail>, ApiError> {
    let document = repository::find(&state, kind, id).await?;
    let items = repository::items(&state, document.order_id).await?;
    Ok(Json(DocumentDetail { document, items }))
}

async fn create(
    state: AppState,
    kind: Kind,
    order_id: Uuid,
) -> Result<(StatusCode, Json<DocumentDetail>), ApiError> {
    if let Some(existing) = repository::find_by_order(&state, kind, order_id).await? {
        return Ok((StatusCode::OK, get(state, kind, existing.id).await?));
    }
    let mut tx = state.db.begin().await.map_err(ApiError::db)?;
    let id = match kind {
        Kind::Invoice => service::issue_invoice(&state, &mut tx, order_id).await?,
        Kind::Receipt => service::issue_receipt(&state, &mut tx, order_id).await?,
    };
    tx.commit().await.map_err(ApiError::db)?;
    Ok((StatusCode::CREATED, get(state, kind, id).await?))
}

async fn update(
    state: AppState,
    kind: Kind,
    id: Uuid,
    input: UpdateInput,
) -> Result<Json<DocumentDetail>, ApiError> {
    if input.notes.len() > 1000 || !matches!(input.status.as_str(), "issued" | "void") {
        return Err(ApiError::BadRequest(
            "Use a valid document status and notes under 1000 characters".into(),
        ));
    }
    if !repository::update(&state, kind, id, &input.notes, &input.status).await? {
        return Err(ApiError::NotFound);
    }
    get(state, kind, id).await
}

async fn void(state: AppState, kind: Kind, id: Uuid) -> Result<StatusCode, ApiError> {
    if !repository::void(&state, kind, id).await? {
        return Err(ApiError::NotFound);
    }
    Ok(StatusCode::NO_CONTENT)
}

fn pdf_response(filename: String, bytes: Vec<u8>) -> Response {
    (
        [
            (header::CONTENT_TYPE, "application/pdf".to_string()),
            (
                header::CONTENT_DISPOSITION,
                format!("inline; filename=\"{filename}\""),
            ),
            (header::CACHE_CONTROL, "private, no-store".to_string()),
        ],
        bytes,
    )
        .into_response()
}

async fn pdf(state: AppState, kind: Kind, id: Uuid) -> Result<Response, ApiError> {
    let (filename, bytes) = service::pdf(&state, kind, id).await?;
    Ok(pdf_response(filename, bytes))
}

pub(super) async fn list_invoices(
    State(state): State<AppState>,
    _admin: Admin,
    Query(query): Query<ListQuery>,
) -> Result<Json<Page<Document>>, ApiError> {
    list(state, Kind::Invoice, query).await
}
pub(super) async fn list_receipts(
    State(state): State<AppState>,
    _admin: Admin,
    Query(query): Query<ListQuery>,
) -> Result<Json<Page<Document>>, ApiError> {
    list(state, Kind::Receipt, query).await
}
pub(super) async fn get_invoice(
    State(state): State<AppState>,
    _admin: Admin,
    Path(id): Path<Uuid>,
) -> Result<Json<DocumentDetail>, ApiError> {
    get(state, Kind::Invoice, id).await
}
pub(super) async fn get_receipt(
    State(state): State<AppState>,
    _admin: Admin,
    Path(id): Path<Uuid>,
) -> Result<Json<DocumentDetail>, ApiError> {
    get(state, Kind::Receipt, id).await
}
pub(super) async fn create_invoice(
    State(state): State<AppState>,
    _admin: Admin,
    Path(order_id): Path<Uuid>,
) -> Result<(StatusCode, Json<DocumentDetail>), ApiError> {
    create(state, Kind::Invoice, order_id).await
}
pub(super) async fn create_receipt(
    State(state): State<AppState>,
    _admin: Admin,
    Path(order_id): Path<Uuid>,
) -> Result<(StatusCode, Json<DocumentDetail>), ApiError> {
    create(state, Kind::Receipt, order_id).await
}
pub(super) async fn update_invoice(
    State(state): State<AppState>,
    _admin: Admin,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateInput>,
) -> Result<Json<DocumentDetail>, ApiError> {
    update(state, Kind::Invoice, id, input).await
}
pub(super) async fn update_receipt(
    State(state): State<AppState>,
    _admin: Admin,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateInput>,
) -> Result<Json<DocumentDetail>, ApiError> {
    update(state, Kind::Receipt, id, input).await
}
pub(super) async fn void_invoice(
    State(state): State<AppState>,
    _admin: Admin,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, ApiError> {
    void(state, Kind::Invoice, id).await
}
pub(super) async fn void_receipt(
    State(state): State<AppState>,
    _admin: Admin,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, ApiError> {
    void(state, Kind::Receipt, id).await
}
pub(super) async fn invoice_pdf(
    State(state): State<AppState>,
    _admin: Admin,
    Path(id): Path<Uuid>,
) -> Result<Response, ApiError> {
    pdf(state, Kind::Invoice, id).await
}
pub(super) async fn receipt_pdf(
    State(state): State<AppState>,
    _admin: Admin,
    Path(id): Path<Uuid>,
) -> Result<Response, ApiError> {
    pdf(state, Kind::Receipt, id).await
}

pub(super) async fn public_pdf(
    State(state): State<AppState>,
    Path((kind, id)): Path<(String, Uuid)>,
    Query(query): Query<AccessQuery>,
) -> Result<Response, ApiError> {
    let kind: Kind = kind.parse().map_err(|_| ApiError::NotFound)?;
    service::verify_link(&state, kind, id, &query.token)?;
    pdf(state, kind, id).await
}

async fn customer_list(
    state: AppState,
    kind: Kind,
    user: Customer,
    query: ListQuery,
) -> Result<Json<Page<Document>>, ApiError> {
    let (limit, offset) = page_args(query.limit, query.offset)?;
    let total = repository::count_customer(&state, kind, user.0.id).await?;
    let data = repository::list_customer(&state, kind, user.0.id, limit, offset).await?;
    Ok(Json(Page::new(data, limit, offset, total)))
}

async fn customer_get(
    state: AppState,
    kind: Kind,
    user: Customer,
    id: Uuid,
) -> Result<Json<DocumentDetail>, ApiError> {
    let document = repository::find(&state, kind, id).await?;
    let owner: bool =
        sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM orders WHERE id=$1 AND customer_id=$2)")
            .bind(document.order_id)
            .bind(user.0.id)
            .fetch_one(&state.db)
            .await
            .map_err(ApiError::db)?;
    if !owner || document.status != "issued" {
        return Err(ApiError::NotFound);
    }
    get(state, kind, id).await
}

async fn customer_pdf(
    state: AppState,
    kind: Kind,
    user: Customer,
    id: Uuid,
) -> Result<Response, ApiError> {
    let _ = customer_get(state.clone(), kind, user, id).await?;
    pdf(state, kind, id).await
}

pub(super) async fn my_invoices(
    State(state): State<AppState>,
    user: Customer,
    Query(query): Query<ListQuery>,
) -> Result<Json<Page<Document>>, ApiError> {
    customer_list(state, Kind::Invoice, user, query).await
}
pub(super) async fn my_receipts(
    State(state): State<AppState>,
    user: Customer,
    Query(query): Query<ListQuery>,
) -> Result<Json<Page<Document>>, ApiError> {
    customer_list(state, Kind::Receipt, user, query).await
}
pub(super) async fn my_invoice(
    State(state): State<AppState>,
    user: Customer,
    Path(id): Path<Uuid>,
) -> Result<Json<DocumentDetail>, ApiError> {
    customer_get(state, Kind::Invoice, user, id).await
}
pub(super) async fn my_receipt(
    State(state): State<AppState>,
    user: Customer,
    Path(id): Path<Uuid>,
) -> Result<Json<DocumentDetail>, ApiError> {
    customer_get(state, Kind::Receipt, user, id).await
}
pub(super) async fn my_invoice_pdf(
    State(state): State<AppState>,
    user: Customer,
    Path(id): Path<Uuid>,
) -> Result<Response, ApiError> {
    customer_pdf(state, Kind::Invoice, user, id).await
}
pub(super) async fn my_receipt_pdf(
    State(state): State<AppState>,
    user: Customer,
    Path(id): Path<Uuid>,
) -> Result<Response, ApiError> {
    customer_pdf(state, Kind::Receipt, user, id).await
}
