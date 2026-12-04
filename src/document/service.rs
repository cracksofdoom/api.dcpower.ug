use super::{
    model::{Document, Kind, LineItem},
    repository,
};
use crate::{AppState, http::ApiError};
use hmac::{Hmac, Mac};
use sha2::Sha256;
use sqlx::{Postgres, Row, Transaction};
use std::io::BufWriter;
use uuid::Uuid;

pub async fn issue_invoice(
    state: &AppState,
    tx: &mut Transaction<'_, Postgres>,
    order_id: Uuid,
) -> Result<Uuid, ApiError> {
    issue(state, tx, Kind::Invoice, order_id).await
}

pub async fn issue_receipt(
    state: &AppState,
    tx: &mut Transaction<'_, Postgres>,
    order_id: Uuid,
) -> Result<Uuid, ApiError> {
    issue(state, tx, Kind::Receipt, order_id).await
}

async fn issue(
    state: &AppState,
    tx: &mut Transaction<'_, Postgres>,
    kind: Kind,
    order_id: Uuid,
) -> Result<Uuid, ApiError> {
    let order = sqlx::query("SELECT order_no,customer_phone,customer_email,total_ugx,payment_status,status FROM orders WHERE id=$1")
        .bind(order_id).fetch_optional(&mut **tx).await.map_err(ApiError::db)?.ok_or(ApiError::NotFound)?;
    if kind == Kind::Receipt && order.get::<String, _>("payment_status") != "paid" {
        return Err(ApiError::Conflict(
            "A receipt can be issued only after payment is confirmed".into(),
        ));
    }
    if order.get::<String, _>("status") == "cancelled" {
        return Err(ApiError::Conflict(
            "Documents cannot be issued for a cancelled order".into(),
        ));
    }
    let inserted = repository::insert(tx, kind, order_id).await?;
    let id = match inserted {
        Some(id) => id,
        None => {
            let sql = format!("SELECT id FROM {} WHERE order_id=$1", kind.table());
            return sqlx::query_scalar(&sql)
                .bind(order_id)
                .fetch_one(&mut **tx)
                .await
                .map_err(ApiError::db);
        }
    };
    let sql = format!("SELECT number FROM {} WHERE id=$1", kind.table());
    let number: String = sqlx::query_scalar(&sql)
        .bind(id)
        .fetch_one(&mut **tx)
        .await
        .map_err(ApiError::db)?;
    let order_no: String = order.get("order_no");
    let total: i64 = order.get("total_ugx");
    let link = link(state, kind, id)?;
    let subject = format!("DC Power {} {number}", kind.label());
    let body = format!(
        "DC Power {} {number} for order {order_no}. Total UGX {}. Download your PDF: {link}",
        kind.label(),
        money(total)
    );
    for (channel, recipient) in [
        ("sms", Some(order.get::<String, _>("customer_phone"))),
        ("email", order.get::<Option<String>, _>("customer_email")),
    ] {
        if let Some(recipient) = recipient {
            let (invoice_id, receipt_id) = match kind {
                Kind::Invoice => (Some(id), None),
                Kind::Receipt => (None, Some(id)),
            };
            sqlx::query("INSERT INTO notification_outbox(id,order_id,channel,recipient,subject,body,invoice_id,receipt_id) VALUES($1,$2,$3,$4,$5,$6,$7,$8) ON CONFLICT(order_id,channel,subject) DO NOTHING")
                .bind(Uuid::new_v4()).bind(order_id).bind(channel).bind(recipient).bind(&subject).bind(&body)
                .bind(invoice_id).bind(receipt_id).execute(&mut **tx).await.map_err(ApiError::db)?;
        }
    }
    Ok(id)
}

fn signature(state: &AppState, kind: Kind, id: Uuid) -> Result<Vec<u8>, ApiError> {
    let secret = state
        .config
        .jwt_secret
        .as_deref()
        .ok_or(ApiError::Internal)?;
    let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).map_err(ApiError::internal)?;
    mac.update(format!("document:{}:{id}", kind.path()).as_bytes());
    Ok(mac.finalize().into_bytes().to_vec())
}

pub fn link(state: &AppState, kind: Kind, id: Uuid) -> Result<String, ApiError> {
    let token: String = signature(state, kind, id)?
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    Ok(format!(
        "{}/api/v1/documents/{}/{id}/pdf?token={token}",
        state.config.public_base_url.trim_end_matches('/'),
        kind.path()
    ))
}

pub fn verify_link(state: &AppState, kind: Kind, id: Uuid, token: &str) -> Result<(), ApiError> {
    if token.len() != 64 {
        return Err(ApiError::NotFound);
    }
    let bytes = (0..64)
        .step_by(2)
        .map(|index| {
            u8::from_str_radix(&token[index..index + 2], 16).map_err(|_| ApiError::NotFound)
        })
        .collect::<Result<Vec<_>, _>>()?;
    let mut mac = Hmac::<Sha256>::new_from_slice(
        state
            .config
            .jwt_secret
            .as_deref()
            .ok_or(ApiError::Internal)?
            .as_bytes(),
    )
    .map_err(ApiError::internal)?;
    mac.update(format!("document:{}:{id}", kind.path()).as_bytes());
    mac.verify_slice(&bytes).map_err(|_| ApiError::NotFound)?;
    Ok(())
}

pub async fn pdf(state: &AppState, kind: Kind, id: Uuid) -> Result<(String, Vec<u8>), ApiError> {
    let document = repository::find(state, kind, id).await?;
    if document.status != "issued" {
        return Err(ApiError::NotFound);
    }
    let items = repository::items(state, document.order_id).await?;
    let business = Business {
        name: state.config.business_name.clone(),
        address: state.config.business_address.clone(),
        phone: state.config.business_phone.clone(),
        email: state.config.business_email.clone(),
        tin: state.config.business_tin.clone(),
    };
    let filename = format!("{}.pdf", document.number);
    let bytes = tokio::task::spawn_blocking(move || render(kind, &document, &items, &business))
        .await
        .map_err(ApiError::internal)?
        .map_err(ApiError::internal)?;
    Ok((filename, bytes))
}

struct Business {
    name: String,
    address: String,
    phone: String,
    email: String,
    tin: Option<String>,
}

fn money(amount: i64) -> String {
    let digits = amount.to_string();
    let mut result = String::new();
    for (index, c) in digits.chars().rev().enumerate() {
        if index > 0 && index % 3 == 0 {
            result.push(',');
        }
        result.push(c);
    }
    result.chars().rev().collect()
}

fn render(
    kind: Kind,
    document: &Document,
    items: &[LineItem],
    business: &Business,
) -> Result<Vec<u8>, String> {
    use printpdf::{BuiltinFont, Mm, PdfDocument};
    let (pdf, page, layer) = PdfDocument::new(
        format!("{} {}", kind.label(), document.number),
        Mm(210.0),
        Mm(297.0),
        "Document",
    );
    let font = pdf
        .add_builtin_font(BuiltinFont::Helvetica)
        .map_err(|error| error.to_string())?;
    let bold = pdf
        .add_builtin_font(BuiltinFont::HelveticaBold)
        .map_err(|error| error.to_string())?;
    let mut canvas = pdf.get_page(page).get_layer(layer);
    let mut y = 278.0;
    canvas.use_text(&business.name, 20.0, Mm(18.0), Mm(y), &bold);
    y -= 9.0;
    canvas.use_text(&business.address, 9.0, Mm(18.0), Mm(y), &font);
    y -= 6.0;
    if !business.phone.is_empty() {
        canvas.use_text(&business.phone, 9.0, Mm(18.0), Mm(y), &font);
        y -= 6.0;
    }
    if !business.email.is_empty() {
        canvas.use_text(&business.email, 9.0, Mm(18.0), Mm(y), &font);
        y -= 6.0;
    }
    if let Some(tin) = &business.tin {
        canvas.use_text(format!("TIN: {tin}"), 9.0, Mm(18.0), Mm(y), &font);
        y -= 6.0;
    }
    y -= 8.0;
    canvas.use_text(kind.label().to_uppercase(), 18.0, Mm(18.0), Mm(y), &bold);
    y -= 10.0;
    canvas.use_text(
        format!("Document no: {}", document.number),
        10.0,
        Mm(18.0),
        Mm(y),
        &font,
    );
    y -= 6.0;
    canvas.use_text(
        format!("Order no: {}", document.order_no),
        10.0,
        Mm(18.0),
        Mm(y),
        &font,
    );
    y -= 6.0;
    canvas.use_text(
        format!(
            "Issued: {} EAT",
            (document.issued_at + chrono::Duration::hours(3)).format("%d %b %Y %H:%M")
        ),
        10.0,
        Mm(18.0),
        Mm(y),
        &font,
    );
    y -= 9.0;
    canvas.use_text(
        format!("Bill to: {}", document.customer_name),
        10.0,
        Mm(18.0),
        Mm(y),
        &bold,
    );
    y -= 6.0;
    canvas.use_text(&document.customer_phone, 9.0, Mm(18.0), Mm(y), &font);
    y -= 6.0;
    if let Some(email) = &document.customer_email {
        canvas.use_text(email, 9.0, Mm(18.0), Mm(y), &font);
        y -= 6.0;
    }
    canvas.use_text(
        format!("Delivery: {}", document.delivery_address),
        9.0,
        Mm(18.0),
        Mm(y),
        &font,
    );
    y -= 13.0;
    canvas.use_text("ITEM", 9.0, Mm(18.0), Mm(y), &bold);
    canvas.use_text("QTY", 9.0, Mm(115.0), Mm(y), &bold);
    canvas.use_text("UNIT UGX", 9.0, Mm(137.0), Mm(y), &bold);
    canvas.use_text("TOTAL UGX", 9.0, Mm(169.0), Mm(y), &bold);
    y -= 7.0;
    for item in items {
        if y < 35.0 {
            let (page, layer) = pdf.add_page(Mm(210.0), Mm(297.0), "Items");
            canvas = pdf.get_page(page).get_layer(layer);
            y = 278.0;
        }
        let name: String = item.product_name.chars().take(45).collect();
        canvas.use_text(&name, 8.0, Mm(18.0), Mm(y), &font);
        canvas.use_text(item.quantity.to_string(), 8.0, Mm(115.0), Mm(y), &font);
        canvas.use_text(money(item.unit_price_ugx), 8.0, Mm(137.0), Mm(y), &font);
        canvas.use_text(
            money(item.unit_price_ugx * item.quantity),
            8.0,
            Mm(169.0),
            Mm(y),
            &font,
        );
        y -= 7.0;
    }
    if y < 45.0 {
        let (page, layer) = pdf.add_page(Mm(210.0), Mm(297.0), "Total");
        canvas = pdf.get_page(page).get_layer(layer);
        y = 278.0;
    }
    y -= 5.0;
    canvas.use_text(
        format!("TOTAL: UGX {}", money(document.total_ugx)),
        13.0,
        Mm(110.0),
        Mm(y),
        &bold,
    );
    y -= 10.0;
    canvas.use_text(
        format!(
            "Payment: {} ({})",
            document.payment_method.replace('_', " "),
            document.payment_status.replace('_', " ")
        ),
        9.0,
        Mm(18.0),
        Mm(y),
        &font,
    );
    y -= 7.0;
    if !document.notes.is_empty() {
        canvas.use_text(
            format!("Notes: {}", document.notes),
            9.0,
            Mm(18.0),
            Mm(y),
            &font,
        );
        y -= 7.0;
    }
    canvas.use_text(
        "Thank you for choosing DC Power.",
        9.0,
        Mm(18.0),
        Mm(y),
        &font,
    );
    let mut bytes = Vec::new();
    pdf.save(&mut BufWriter::new(&mut bytes))
        .map_err(|error| error.to_string())?;
    Ok(bytes)
}
