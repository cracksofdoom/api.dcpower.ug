pub(super) fn matches_magic(content_type: &str, bytes: &[u8]) -> bool {
    match content_type {
        "image/jpeg" => bytes.starts_with(&[0xff, 0xd8, 0xff]),
        "image/png" => bytes.starts_with(b"\x89PNG\r\n\x1a\n"),
        "image/webp" => bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP"),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn image_magic_matches_type() {
        assert!(matches_magic("image/png", b"\x89PNG\r\n\x1a\nrest"));
        assert!(!matches_magic("image/jpeg", b"\x89PNG\r\n\x1a\nrest"));
    }
}
