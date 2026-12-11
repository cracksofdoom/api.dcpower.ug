use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, types::Json};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GalleryKind {
    Installation,
    Product,
    Other,
}

impl GalleryKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Installation => "installation",
            Self::Product => "product",
            Self::Other => "other",
        }
    }

    fn parse(value: &str) -> Self {
        match value {
            "installation" => Self::Installation,
            "product" => Self::Product,
            _ => Self::Other,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MediaType {
    Image,
    Video,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MediaStage {
    Before,
    Installed,
    Night,
    Other,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GalleryProduct {
    pub product_id: Uuid,
    pub quantity: i64,
}

/// Stored in the `media` JSONB column and returned as is.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GalleryMedia {
    pub id: Uuid,
    #[serde(rename = "type")]
    pub media_type: MediaType,
    pub stage: MediaStage,
    pub image_id: Option<Uuid>,
    pub video_url: Option<String>,
    pub caption: Option<String>,
    pub alt: Option<String>,
}

#[derive(Debug, Clone, FromRow)]
pub(super) struct GalleryRow {
    pub id: Uuid,
    pub slug: String,
    pub kind: String,
    pub title: String,
    pub summary: Option<String>,
    pub story: Option<String>,
    pub location: Option<String>,
    pub system_size: Option<String>,
    pub completed_on: Option<NaiveDate>,
    pub runs: Json<Vec<String>>,
    pub products: Json<Vec<GalleryProduct>>,
    pub media: Json<Vec<GalleryMedia>>,
    pub featured: bool,
    pub published: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
pub struct GalleryEntry {
    pub id: Uuid,
    pub slug: String,
    pub kind: GalleryKind,
    pub title: String,
    pub summary: Option<String>,
    pub story: Option<String>,
    pub location: Option<String>,
    pub system_size: Option<String>,
    pub completed_on: Option<NaiveDate>,
    pub runs: Vec<String>,
    pub products: Vec<GalleryProduct>,
    pub media: Vec<GalleryMedia>,
    pub featured: bool,
    pub published: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<GalleryRow> for GalleryEntry {
    fn from(row: GalleryRow) -> Self {
        Self {
            id: row.id,
            slug: row.slug,
            kind: GalleryKind::parse(&row.kind),
            title: row.title,
            summary: row.summary,
            story: row.story,
            location: row.location,
            system_size: row.system_size,
            completed_on: row.completed_on,
            runs: row.runs.0,
            products: row.products.0,
            media: row.media.0,
            featured: row.featured,
            published: row.published,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

/// Media as the editor sends it. Any `id` it carries is ignored: the server
/// assigns fresh ids on every write.
#[derive(Debug, Clone, Deserialize)]
pub(super) struct GalleryMediaInput {
    #[serde(rename = "type")]
    pub media_type: MediaType,
    pub stage: MediaStage,
    #[serde(default)]
    pub image_id: Option<Uuid>,
    #[serde(default)]
    pub video_url: Option<String>,
    #[serde(default)]
    pub caption: Option<String>,
    #[serde(default)]
    pub alt: Option<String>,
}

/// `GalleryEntry` without `id`, `created_at` and `updated_at`. Unknown fields
/// are ignored so the editor can send back an entry it loaded.
#[derive(Debug, Clone, Deserialize)]
pub(super) struct GalleryEntryInput {
    pub slug: String,
    pub kind: GalleryKind,
    pub title: String,
    #[serde(default)]
    pub summary: Option<String>,
    #[serde(default)]
    pub story: Option<String>,
    #[serde(default)]
    pub location: Option<String>,
    #[serde(default)]
    pub system_size: Option<String>,
    #[serde(default)]
    pub completed_on: Option<NaiveDate>,
    #[serde(default)]
    pub runs: Vec<String>,
    #[serde(default)]
    pub products: Vec<GalleryProduct>,
    #[serde(default)]
    pub media: Vec<GalleryMediaInput>,
    #[serde(default)]
    pub featured: bool,
    #[serde(default)]
    pub published: bool,
}

/// Input after validation: text trimmed, blanks turned into null, media ids
/// assigned and video links normalised.
pub(super) struct ValidEntry {
    pub slug: String,
    pub kind: GalleryKind,
    pub title: String,
    pub summary: Option<String>,
    pub story: Option<String>,
    pub location: Option<String>,
    pub system_size: Option<String>,
    pub completed_on: Option<NaiveDate>,
    pub runs: Vec<String>,
    pub products: Vec<GalleryProduct>,
    pub media: Vec<GalleryMedia>,
    pub featured: bool,
    pub published: bool,
}

#[derive(Clone, Deserialize)]
pub(super) struct GalleryQuery {
    pub(super) kind: Option<GalleryKind>,
    pub(super) limit: Option<i64>,
    pub(super) offset: Option<i64>,
}
