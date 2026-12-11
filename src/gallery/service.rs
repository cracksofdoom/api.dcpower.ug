use std::collections::HashSet;

use super::model::*;
use crate::http::ApiError;
use uuid::Uuid;

const MAX_RUNS: usize = 12;
const MAX_PRODUCTS: usize = 20;
const MAX_MEDIA: usize = 24;

fn bad(message: impl Into<String>) -> ApiError {
    ApiError::BadRequest(message.into())
}

/// Trims an optional text field, turns a blank value into `None` and checks
/// its length in characters. `multiline` allows line breaks and tabs.
fn optional_text(
    value: Option<String>,
    label: &str,
    max: usize,
    multiline: bool,
) -> Result<Option<String>, ApiError> {
    let Some(value) = value else { return Ok(None) };
    let value = value.trim();
    if value.is_empty() {
        return Ok(None);
    }
    if value.chars().count() > max {
        return Err(bad(format!("{label} must be at most {max} characters.")));
    }
    let allowed = |c: char| multiline && matches!(c, '\n' | '\r' | '\t');
    if value.chars().any(|c| c.is_control() && !allowed(c)) {
        return Err(bad(format!(
            "{label} contains characters that are not allowed."
        )));
    }
    Ok(Some(value.to_owned()))
}

pub(super) fn valid_slug(slug: &str) -> bool {
    !slug.is_empty()
        && slug.len() <= 80
        && slug.split('-').all(|part| {
            !part.is_empty()
                && part
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        })
}

/// Returns the 11-character video id of a YouTube link in one of the forms
/// `youtube.com/watch?v=`, `youtu.be/`, `youtube.com/shorts/` or
/// `youtube.com/embed/`, with or without scheme and `www.`/`m.`.
pub(super) fn youtube_id(url: &str) -> Option<String> {
    let url = url.trim();
    let rest = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))
        .unwrap_or(url);
    let (host, path) = rest.split_once('/').unwrap_or((rest, ""));
    let host = host.to_ascii_lowercase();
    let host = host
        .strip_prefix("www.")
        .or_else(|| host.strip_prefix("m."))
        .unwrap_or(&host);
    let path = path.split('#').next().unwrap_or("");
    let (path, query) = path.split_once('?').unwrap_or((path, ""));
    let candidate = match host {
        "youtu.be" => path.split('/').next(),
        "youtube.com" => {
            if path == "watch" || path == "watch/" {
                query.split('&').find_map(|pair| pair.strip_prefix("v="))
            } else {
                path.strip_prefix("shorts/")
                    .or_else(|| path.strip_prefix("embed/"))
                    .and_then(|id| id.split('/').next())
            }
        }
        _ => None,
    }?;
    (candidate.len() == 11
        && candidate
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_'))
    .then(|| candidate.to_owned())
}

impl GalleryEntryInput {
    pub(super) fn validate(self) -> Result<ValidEntry, ApiError> {
        if !valid_slug(&self.slug) {
            return Err(bad(
                "The web address may use only lowercase letters, numbers and single hyphens, and must be at most 80 characters.",
            ));
        }
        let title = self.title.trim();
        let title_len = title.chars().count();
        if !(3..=120).contains(&title_len) || title.chars().any(char::is_control) {
            return Err(bad("The title must be 3 to 120 characters."));
        }
        let summary = optional_text(self.summary, "The summary", 300, false)?;
        let story = optional_text(self.story, "The story", 4000, true)?;
        let location = optional_text(self.location, "The location", 80, false)?;
        let system_size = optional_text(self.system_size, "The system size", 60, false)?;

        if self.runs.len() > MAX_RUNS {
            return Err(bad(format!(
                "List at most {MAX_RUNS} things the system runs."
            )));
        }
        let mut runs = Vec::with_capacity(self.runs.len());
        for run in self.runs {
            match optional_text(Some(run), "Each item in \"what it runs\"", 60, false)? {
                Some(run) => runs.push(run),
                None => return Err(bad("Remove the empty item from \"what it runs\".")),
            }
        }

        if self.products.len() > MAX_PRODUCTS {
            return Err(bad(format!("List at most {MAX_PRODUCTS} products.")));
        }
        let mut seen_products = HashSet::new();
        for product in &self.products {
            if !(1..=999).contains(&product.quantity) {
                return Err(bad("Each product quantity must be from 1 to 999."));
            }
            if !seen_products.insert(product.product_id) {
                return Err(bad(
                    "A product is listed twice. List it once and set the quantity instead.",
                ));
            }
        }

        if self.media.len() > MAX_MEDIA {
            return Err(bad(format!(
                "An entry can have at most {MAX_MEDIA} photos and videos."
            )));
        }
        let mut story_stages = HashSet::new();
        let mut media = Vec::with_capacity(self.media.len());
        for item in self.media {
            let caption = optional_text(item.caption, "A caption", 120, false)?;
            let alt = optional_text(item.alt, "A photo description", 200, false)?;
            let (image_id, video_url) = match item.media_type {
                MediaType::Image => {
                    let Some(image_id) = item.image_id else {
                        return Err(bad("A photo is missing its uploaded image."));
                    };
                    if item.stage != MediaStage::Other && !story_stages.insert(item.stage) {
                        return Err(bad(
                            "Only one photo can be tagged \"before\", \"installed\" or \"night\". Tag the extra photos \"other\".",
                        ));
                    }
                    (Some(image_id), None)
                }
                MediaType::Video => {
                    let url = item
                        .video_url
                        .as_deref()
                        .map(str::trim)
                        .filter(|url| !url.is_empty())
                        .ok_or_else(|| bad("A video is missing its YouTube link."))?;
                    let id = youtube_id(url).ok_or_else(|| {
                        ApiError::Unprocessable(
                            "Videos must be YouTube links, for example https://www.youtube.com/watch?v=… or https://youtu.be/…".into(),
                        )
                    })?;
                    (None, Some(format!("https://www.youtube.com/watch?v={id}")))
                }
            };
            media.push(GalleryMedia {
                id: Uuid::new_v4(),
                media_type: item.media_type,
                stage: item.stage,
                image_id,
                video_url,
                caption,
                alt,
            });
        }

        Ok(ValidEntry {
            slug: self.slug,
            kind: self.kind,
            title: title.to_owned(),
            summary,
            story,
            location,
            system_size,
            completed_on: self.completed_on,
            runs,
            products: self.products,
            media,
            featured: self.featured,
            published: self.published,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input() -> GalleryEntryInput {
        serde_json::from_value(serde_json::json!({
            "slug": "home-system-mukono",
            "kind": "installation",
            "title": "  Home system  ",
            "summary": "   ",
            "story": "First paragraph.\n\nSecond paragraph.",
        }))
        .unwrap()
    }

    fn media(value: serde_json::Value) -> GalleryMediaInput {
        serde_json::from_value(value).unwrap()
    }

    #[test]
    fn slugs() {
        assert!(valid_slug("home-system-mukono"));
        assert!(valid_slug("a1"));
        for slug in ["", "-a", "a-", "a--b", "A-b", "a_b", &"a".repeat(81)] {
            assert!(!valid_slug(slug), "{slug}");
        }
    }

    #[test]
    fn youtube_links() {
        let id = Some("dQw4w9WgXcQ".to_owned());
        for url in [
            "https://www.youtube.com/watch?v=dQw4w9WgXcQ",
            "https://youtube.com/watch?feature=share&v=dQw4w9WgXcQ&t=10",
            "http://m.youtube.com/watch?v=dQw4w9WgXcQ",
            "youtube.com/watch?v=dQw4w9WgXcQ",
            "https://youtu.be/dQw4w9WgXcQ?si=abc",
            "https://www.youtube.com/shorts/dQw4w9WgXcQ",
            "https://www.youtube.com/embed/dQw4w9WgXcQ",
        ] {
            assert_eq!(youtube_id(url), id, "{url}");
        }
        for url in [
            "https://vimeo.com/123",
            "https://www.youtube.com/watch?v=short",
            "https://evil.com/youtube.com/watch?v=dQw4w9WgXcQ",
            "https://youtube.com.evil.com/watch?v=dQw4w9WgXcQ",
            "https://www.youtube.com/channel/dQw4w9WgXcQ",
        ] {
            assert_eq!(youtube_id(url), None, "{url}");
        }
    }

    #[test]
    fn trims_and_nulls_blank_text() {
        let entry = input().validate().ok().unwrap();
        assert_eq!(entry.title, "Home system");
        assert_eq!(entry.summary, None);
        assert_eq!(
            entry.story.as_deref(),
            Some("First paragraph.\n\nSecond paragraph.")
        );
        assert!(!entry.published);
    }

    #[test]
    fn normalises_video_and_assigns_ids() {
        let mut entry = input();
        entry.media = vec![media(serde_json::json!({
            "id": "00000000-0000-4000-8000-000000000001",
            "type": "video", "stage": "other", "video_url": "https://youtu.be/dQw4w9WgXcQ"
        }))];
        let entry = entry.validate().ok().unwrap();
        assert_eq!(
            entry.media[0].video_url.as_deref(),
            Some("https://www.youtube.com/watch?v=dQw4w9WgXcQ")
        );
        assert_ne!(
            entry.media[0].id.to_string(),
            "00000000-0000-4000-8000-000000000001"
        );
        assert_eq!(entry.media[0].image_id, None);
    }

    #[test]
    fn rejects_non_youtube_with_422() {
        let mut entry = input();
        entry.media = vec![media(serde_json::json!({
            "type": "video", "stage": "other", "video_url": "https://vimeo.com/1"
        }))];
        assert!(matches!(entry.validate(), Err(ApiError::Unprocessable(_))));
    }

    #[test]
    fn one_image_per_story_stage() {
        let image = |stage: &str| {
            media(serde_json::json!({
                "type": "image", "stage": stage, "image_id": Uuid::new_v4()
            }))
        };
        let mut entry = input();
        entry.media = vec![
            image("before"),
            image("other"),
            image("other"),
            image("night"),
        ];
        assert!(entry.validate().is_ok());
        let mut entry = input();
        entry.media = vec![image("before"), image("before")];
        assert!(matches!(entry.validate(), Err(ApiError::BadRequest(_))));
    }

    #[test]
    fn rejects_bad_fields() {
        let mut entry = input();
        entry.title = "ab".into();
        assert!(entry.validate().is_err());
        let mut entry = input();
        entry.location = Some("x".repeat(81));
        assert!(entry.validate().is_err());
        let mut entry = input();
        entry.products = vec![GalleryProduct {
            product_id: Uuid::new_v4(),
            quantity: 1000,
        }];
        assert!(entry.validate().is_err());
        let mut entry = input();
        let id = Uuid::new_v4();
        entry.products = vec![
            GalleryProduct {
                product_id: id,
                quantity: 1,
            },
            GalleryProduct {
                product_id: id,
                quantity: 2,
            },
        ];
        assert!(entry.validate().is_err());
        let mut entry = input();
        entry.runs = vec!["lights".into(); 13];
        assert!(entry.validate().is_err());
        let mut entry = input();
        entry.media = vec![media(
            serde_json::json!({"type": "image", "stage": "before"}),
        )];
        assert!(entry.validate().is_err());
    }
}
