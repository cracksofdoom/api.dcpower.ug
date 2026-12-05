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
    let qr_url = link(state, kind, id)?;
    let bytes =
        tokio::task::spawn_blocking(move || render(kind, &document, &items, &business, &qr_url))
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

// ---------------------------------------------------------------------------
// PDF design
// ---------------------------------------------------------------------------

use printpdf::path::{PaintMode, WindingOrder};
use printpdf::{
    BuiltinFont, Color, IndirectFontRef, Mm, PdfDocument, PdfLayerReference, Point, Polygon, Pt,
    Rgb, TextMatrix,
};
use qrcode::{EcLevel, QrCode};

// Put the file at <crate root>/assets/logo.png
const LOGO_PNG: &[u8] = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/logo.png"));

const BLUE: u32 = 0x0B6FB8;
const ORANGE: u32 = 0xF7941D;
const GREEN: u32 = 0x2E9E5B;
const DARK: u32 = 0x1F2933;
const GRAY: u32 = 0x6B7280;
const LINE: u32 = 0xD9E2EC;
const ZEBRA: u32 = 0xF2F7FC;
const WHITE: u32 = 0xFFFFFF;
const BLACK: u32 = 0x000000;
const WATERMARK: u32 = 0xE6EEF7;

const LEFT: f32 = 18.0;
const RIGHT: f32 = 192.0;
const PAGE_W: f32 = 210.0;
const PAGE_H: f32 = 297.0;
const TOP_Y: f32 = 278.0;
const QR_SIZE: f32 = 28.0;

fn mm(v: f32) -> Mm {
    Mm(v as _)
}

fn color(hex: u32) -> Color {
    let r = ((hex >> 16) & 0xFF) as f32 / 255.0;
    let g = ((hex >> 8) & 0xFF) as f32 / 255.0;
    let b = (hex & 0xFF) as f32 / 255.0;
    Color::Rgb(Rgb::new(r as _, g as _, b as _, None))
}

/// "cash_on_delivery" becomes "Cash on delivery".
fn sentence(s: &str) -> String {
    let s = s.replace('_', " ");
    let mut chars = s.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

/// Approximate Helvetica width in mm. Built-in PDF fonts carry no metrics here.
fn text_width(s: &str, size: f32, bold: bool) -> f32 {
    let units: f32 =
        s.chars()
            .map(|c| match c {
                '0'..='9' => 556.0,
                ' ' | ',' | '.' | ':' | ';' | '(' | ')' | '-' | '/' | '\'' | 'i' | 'l' | 'j'
                | 'I' => 278.0,
                'm' | 'M' | 'W' | 'w' => 780.0,
                'A'..='Z' => 667.0,
                _ => 520.0,
            })
            .sum();
    let factor = if bold { 1.06 } else { 1.0 };
    units / 1000.0 * size * 0.3528 * factor
}

fn text(
    c: &PdfLayerReference,
    s: &str,
    size: f32,
    x: f32,
    y: f32,
    font: &IndirectFontRef,
    col: u32,
) {
    c.set_fill_color(color(col));
    c.use_text(s, size as _, mm(x), mm(y), font);
}

fn text_right(
    c: &PdfLayerReference,
    s: &str,
    size: f32,
    right: f32,
    y: f32,
    font: &IndirectFontRef,
    bold: bool,
    col: u32,
) {
    let x = right - text_width(s, size, bold);
    text(c, s, size, x, y, font, col);
}

fn text_center(
    c: &PdfLayerReference,
    s: &str,
    size: f32,
    center: f32,
    y: f32,
    font: &IndirectFontRef,
    bold: bool,
    col: u32,
) {
    let x = center - text_width(s, size, bold) / 2.0;
    text(c, s, size, x, y, font, col);
}

fn rect(c: &PdfLayerReference, x: f32, y: f32, w: f32, h: f32, col: u32) {
    c.set_fill_color(color(col));
    let ring = vec![
        (Point::new(mm(x), mm(y)), false),
        (Point::new(mm(x + w), mm(y)), false),
        (Point::new(mm(x + w), mm(y + h)), false),
        (Point::new(mm(x), mm(y + h)), false),
    ];
    c.add_polygon(Polygon {
        rings: vec![ring],
        mode: PaintMode::Fill,
        winding_order: WindingOrder::NonZero,
    });
}

/// Draws a QR code as vector squares. Dark modules in a row merge into one bar.
/// `top` is the y of the top edge. Returns false if the data cannot be encoded.
fn draw_qr(c: &PdfLayerReference, data: &str, x: f32, top: f32, size: f32) -> bool {
    let Ok(code) = QrCode::with_error_correction_level(data.as_bytes(), EcLevel::M) else {
        return false;
    };
    let n = code.width();
    let colors = code.to_colors();
    let m = size / n as f32;
    let quiet = 2.5;
    rect(
        c,
        x - quiet,
        top - size - quiet,
        size + quiet * 2.0,
        size + quiet * 2.0,
        WHITE,
    );
    for row in 0..n {
        let mut col = 0;
        while col < n {
            if colors[row * n + col] == qrcode::Color::Dark {
                let start = col;
                while col < n && colors[row * n + col] == qrcode::Color::Dark {
                    col += 1;
                }
                rect(
                    c,
                    x + start as f32 * m,
                    top - (row as f32 + 1.0) * m - 0.01,
                    (col - start) as f32 * m,
                    m + 0.02,
                    BLACK,
                );
            } else {
                col += 1;
            }
        }
    }
    true
}

fn wrap(s: &str, max_chars: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut current = String::new();
    for word in s.split_whitespace() {
        if !current.is_empty() && current.chars().count() + 1 + word.chars().count() > max_chars {
            lines.push(std::mem::take(&mut current));
        }
        if !current.is_empty() {
            current.push(' ');
        }
        current.push_str(word);
    }
    if !current.is_empty() {
        lines.push(current);
    }
    lines
}

/// Watermark, top bands and footer. Called first on every page so content draws on top.
fn decorate(c: &PdfLayerReference, kind: Kind, bold: &IndirectFontRef, business: &Business) {
    let (label, size) = match kind {
        Kind::Receipt => ("PAID", 150.0_f32),
        Kind::Invoice => ("INVOICE", 100.0_f32),
    };
    let w = text_width(label, size, true);
    let k = 0.7071_f32;
    let x = PAGE_W / 2.0 - w / 2.0 * k;
    let y = PAGE_H / 2.0 - w / 2.0 * k;
    c.set_fill_color(color(WATERMARK));
    c.begin_text_section();
    c.set_font(bold, size as _);
    // 315 slants the text upward to the right. If yours slants down, use 45.0.
    c.set_text_matrix(TextMatrix::TranslateRotate(
        Pt((x * 2.8346) as _),
        Pt((y * 2.8346) as _),
        315.0 as _,
    ));
    c.write_text(label, bold);
    c.end_text_section();

    rect(c, 0.0, 291.0, PAGE_W, 6.0, BLUE);
    rect(c, 0.0, 289.5, PAGE_W, 1.5, ORANGE);

    rect(c, LEFT, 21.0, RIGHT - LEFT, 0.4, LINE);
    let mut parts: Vec<&str> = vec![business.name.as_str()];
    for p in [&business.address, &business.phone, &business.email] {
        if !p.is_empty() {
            parts.push(p.as_str());
        }
    }
    let info = parts.join("  |  ");
    text_center(c, &info, 7.5, PAGE_W / 2.0, 16.0, bold, true, GRAY);
    text_center(
        c,
        "Thank you for choosing DC Power.",
        8.5,
        PAGE_W / 2.0,
        11.0,
        bold,
        true,
        BLUE,
    );
}

fn table_header(c: &PdfLayerReference, y: f32, bold: &IndirectFontRef) {
    rect(c, LEFT, y - 2.8, RIGHT - LEFT, 8.5, BLUE);
    text(c, "ITEM", 8.5, LEFT + 3.0, y, bold, WHITE);
    text_right(c, "QTY", 8.5, 124.0, y, bold, true, WHITE);
    text_right(c, "UNIT (UGX)", 8.5, 158.0, y, bold, true, WHITE);
    text_right(c, "TOTAL (UGX)", 8.5, RIGHT - 3.0, y, bold, true, WHITE);
}

struct Logo {
    image: printpdf::Image,
    width_px: f32,
    height_px: f32,
}

fn load_logo() -> Option<Logo> {
    use printpdf::image_crate::{ImageDecoder, codecs::png::PngDecoder};
    let decoder = PngDecoder::new(std::io::Cursor::new(LOGO_PNG)).ok()?;
    let (w, h) = decoder.dimensions();
    let image = printpdf::Image::try_from(decoder).ok()?;
    Some(Logo {
        image,
        width_px: w as f32,
        height_px: h as f32,
    })
}

fn render(
    kind: Kind,
    document: &Document,
    items: &[LineItem],
    business: &Business,
    qr_url: &str,
) -> Result<Vec<u8>, String> {
    let (pdf, page, layer) = PdfDocument::new(
        format!("{} {}", kind.label(), document.number),
        mm(PAGE_W),
        mm(PAGE_H),
        "Document",
    );
    let font = pdf
        .add_builtin_font(BuiltinFont::Helvetica)
        .map_err(|error| error.to_string())?;
    let bold = pdf
        .add_builtin_font(BuiltinFont::HelveticaBold)
        .map_err(|error| error.to_string())?;
    let mut canvas = pdf.get_page(page).get_layer(layer);
    decorate(&canvas, kind, &bold, business);

    // Logo, top left. Falls back to the business name if the image cannot load.
    let logo_width_mm = 48.0_f32;
    let header_bottom;
    match load_logo() {
        Some(logo) => {
            let natural_mm = logo.width_px / 300.0 * 25.4;
            let scale = logo_width_mm / natural_mm;
            let height_mm = logo_width_mm * logo.height_px / logo.width_px;
            let top = 283.0_f32;
            logo.image.add_to_layer(
                canvas.clone(),
                printpdf::ImageTransform {
                    translate_x: Some(mm(LEFT)),
                    translate_y: Some(mm(top - height_mm)),
                    scale_x: Some(scale as _),
                    scale_y: Some(scale as _),
                    dpi: Some(300.0 as _),
                    ..Default::default()
                },
            );
            header_bottom = top - height_mm - 6.0;
        }
        None => {
            text(&canvas, &business.name, 20.0, LEFT, 272.0, &bold, BLUE);
            header_bottom = 262.0;
        }
    }

    // Document title block, top right.
    text_right(
        &canvas,
        &kind.label().to_uppercase(),
        28.0,
        RIGHT,
        273.0,
        &bold,
        true,
        BLUE,
    );
    text_right(
        &canvas,
        &format!("No. {}", document.number),
        10.5,
        RIGHT,
        265.0,
        &bold,
        true,
        DARK,
    );

    // Business details, left.
    let mut y = header_bottom;
    text(&canvas, &business.name, 10.0, LEFT, y, &bold, DARK);
    y -= 5.0;
    for line in wrap(&business.address, 55) {
        text(&canvas, &line, 8.5, LEFT, y, &font, GRAY);
        y -= 4.5;
    }
    for value in [&business.phone, &business.email] {
        if !value.is_empty() {
            text(&canvas, value, 8.5, LEFT, y, &font, GRAY);
            y -= 4.5;
        }
    }
    if let Some(tin) = &business.tin {
        text(&canvas, &format!("TIN: {tin}"), 8.5, LEFT, y, &font, GRAY);
        y -= 4.5;
    }
    let business_bottom = y;

    // Document details, right.
    let mut dy = header_bottom;
    let issued = (document.issued_at + chrono::Duration::hours(3))
        .format("%d %b %Y, %H:%M")
        .to_string()
        + " EAT";
    let payment_method = sentence(&document.payment_method);
    for (label, value) in [
        ("Order no", document.order_no.as_str()),
        ("Issued", issued.as_str()),
        ("Payment method", payment_method.as_str()),
    ] {
        text(&canvas, label, 8.5, 128.0, dy, &font, GRAY);
        text_right(&canvas, value, 8.5, RIGHT, dy, &bold, true, DARK);
        dy -= 6.0;
    }

    // Bill to.
    y = business_bottom.min(dy) - 6.0;
    rect(&canvas, LEFT, y - 1.5, RIGHT - LEFT, 0.3, LINE);
    y -= 7.0;
    text(&canvas, "BILL TO", 8.0, LEFT, y, &bold, BLUE);
    y -= 6.0;
    text(&canvas, &document.customer_name, 11.0, LEFT, y, &bold, DARK);
    y -= 5.5;
    text(&canvas, &document.customer_phone, 9.0, LEFT, y, &font, GRAY);
    y -= 5.0;
    if let Some(email) = &document.customer_email {
        text(&canvas, email, 9.0, LEFT, y, &font, GRAY);
        y -= 5.0;
    }
    for line in wrap(&format!("Delivery: {}", document.delivery_address), 90) {
        text(&canvas, &line, 9.0, LEFT, y, &font, GRAY);
        y -= 5.0;
    }

    // Items table.
    y -= 8.0;
    table_header(&canvas, y, &bold);
    y -= 9.0;
    for (index, item) in items.iter().enumerate() {
        if y < 38.0 {
            let (page, layer) = pdf.add_page(mm(PAGE_W), mm(PAGE_H), "Items");
            canvas = pdf.get_page(page).get_layer(layer);
            decorate(&canvas, kind, &bold, business);
            y = TOP_Y;
            table_header(&canvas, y, &bold);
            y -= 9.0;
        }
        if index % 2 == 0 {
            rect(&canvas, LEFT, y - 2.8, RIGHT - LEFT, 8.0, ZEBRA);
        }
        let name: String = item.product_name.chars().take(58).collect();
        text(&canvas, &name, 8.5, LEFT + 3.0, y, &font, DARK);
        text_right(
            &canvas,
            &item.quantity.to_string(),
            8.5,
            124.0,
            y,
            &font,
            false,
            DARK,
        );
        text_right(
            &canvas,
            &money(item.unit_price_ugx),
            8.5,
            158.0,
            y,
            &font,
            false,
            DARK,
        );
        text_right(
            &canvas,
            &money(item.unit_price_ugx * item.quantity),
            8.5,
            RIGHT - 3.0,
            y,
            &font,
            false,
            DARK,
        );
        y -= 8.0;
    }
    rect(&canvas, LEFT, y + 4.2, RIGHT - LEFT, 0.3, LINE);

    // Totals, payment and QR need about 65 mm.
    if y < 85.0 {
        let (page, layer) = pdf.add_page(mm(PAGE_W), mm(PAGE_H), "Total");
        canvas = pdf.get_page(page).get_layer(layer);
        decorate(&canvas, kind, &bold, business);
        y = TOP_Y;
    }
    y -= 8.0;

    // Total box, right.
    let paid = document.payment_status == "paid";
    let total_label = if paid { "TOTAL PAID" } else { "TOTAL DUE" };
    rect(&canvas, 118.0, y - 4.0, RIGHT - 118.0, 12.0, BLUE);
    text(&canvas, total_label, 10.0, 122.0, y, &bold, WHITE);
    text_right(
        &canvas,
        &format!("UGX {}", money(document.total_ugx)),
        12.0,
        RIGHT - 4.0,
        y,
        &bold,
        true,
        WHITE,
    );
    let total_bottom = y - 4.0;

    // QR code under the total box.
    let qr_x = RIGHT - 2.5 - QR_SIZE;
    let qr_top = total_bottom - 8.0;
    if draw_qr(&canvas, qr_url, qr_x, qr_top, QR_SIZE) {
        text_center(
            &canvas,
            "Scan to download this PDF",
            7.5,
            qr_x + QR_SIZE / 2.0,
            qr_top - QR_SIZE - 6.5,
            &bold,
            true,
            GRAY,
        );
    }

    // Payment block, left.
    let mut py = y;
    text(&canvas, "PAYMENT", 8.0, LEFT, py, &bold, BLUE);
    py -= 6.0;
    text(&canvas, &payment_method, 9.0, LEFT, py, &font, DARK);
    py -= 5.0;
    let cash_on_delivery = document.payment_method == "cash_on_delivery";
    if cash_on_delivery && !paid {
        text(
            &canvas,
            "Pay in cash when your order is delivered.",
            8.5,
            LEFT,
            py,
            &font,
            GRAY,
        );
        py -= 5.0;
    }
    py -= 3.0;
    let (status, chip_color) = match document.payment_status.as_str() {
        "paid" => ("PAID".to_string(), GREEN),
        "not_required" if cash_on_delivery => ("PAY ON DELIVERY".to_string(), ORANGE),
        other => (other.replace('_', " ").to_uppercase(), ORANGE),
    };
    let chip_w = text_width(&status, 8.0, true) + 8.0;
    rect(&canvas, LEFT, py - 2.2, chip_w, 7.0, chip_color);
    text_center(
        &canvas,
        &status,
        8.0,
        LEFT + chip_w / 2.0,
        py,
        &bold,
        true,
        WHITE,
    );
    py -= 6.0;

    // Notes, left column only so they never run under the QR code.
    y = py - 8.0;
    if !document.notes.is_empty() {
        text(&canvas, "NOTES", 8.0, LEFT, y, &bold, BLUE);
        y -= 5.5;
        for line in wrap(&document.notes, 75) {
            if y < 30.0 {
                break;
            }
            text(&canvas, &line, 9.0, LEFT, y, &font, GRAY);
            y -= 5.0;
        }
    }

    let mut bytes = Vec::new();
    pdf.save(&mut BufWriter::new(&mut bytes))
        .map_err(|error| error.to_string())?;
    Ok(bytes)
}
