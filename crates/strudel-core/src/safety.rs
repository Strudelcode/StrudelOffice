//! Input validation helpers for user-supplied document fields.
//!
//! The apps embed colors and image data URLs in CSS and HTML. Office files and
//! `.strudel.json` documents can contain arbitrary strings, so these helpers
//! accept only strict `#rgb`/`#rrggbb` colors and embedded raster data URLs.

/// Accept a hex color (`#rgb` or `#rrggbb`) and normalize it to lowercase
/// `#rrggbb`. Returns `None` for anything else.
pub fn hex_color(value: &str) -> Option<String> {
    let v = value.trim();
    let hex = v.strip_prefix('#')?;
    if !hex.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    match hex.len() {
        3 => {
            let mut out = String::with_capacity(7);
            out.push('#');
            for c in hex.chars() {
                let l = c.to_ascii_lowercase();
                out.push(l);
                out.push(l);
            }
            Some(out)
        }
        6 => Some(format!("#{}", hex.to_ascii_lowercase())),
        _ => None,
    }
}

/// Replace an optional color with its validated form, or `None`.
pub fn clean_color(value: &mut Option<String>) {
    *value = value.as_deref().and_then(hex_color);
}

/// Validate a required color string; invalid values become the fallback.
pub fn clean_color_or(value: &mut String, fallback: &str) {
    match hex_color(value) {
        Some(c) => *value = c,
        None => *value = fallback.to_string(),
    }
}

/// Accept only embedded raster image data URLs produced by the app or imported
/// from Office files. Rejects external URLs and CSS/HTML payloads.
pub fn data_image(value: &str) -> Option<String> {
    let v = value.trim();
    if v.len() > 64 * 1024 * 1024 {
        return None;
    }
    let (head, data) = v.split_once(',')?;
    let head = head.to_ascii_lowercase();
    let ok_mime = [
        "data:image/png;base64",
        "data:image/jpeg;base64",
        "data:image/jpg;base64",
        "data:image/gif;base64",
        "data:image/bmp;base64",
        "data:image/webp;base64",
    ]
    .iter()
    .any(|m| *m == head);
    if !ok_mime || data.is_empty() {
        return None;
    }
    if !data.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '/' | '=')) {
        return None;
    }
    Some(v.to_string())
}

/// Replace an optional image with its validated form, or `None`.
pub fn clean_image(value: &mut Option<String>) {
    *value = value.as_deref().and_then(data_image);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colors_are_strict_hex_only() {
        assert_eq!(hex_color("#AbC"), Some("#aabbcc".to_string()));
        assert_eq!(hex_color(" #112233 "), Some("#112233".to_string()));
        assert_eq!(hex_color("red;background-image:url(http://x)"), None);
        assert_eq!(hex_color("#12345"), None);
        assert_eq!(hex_color("url(x)"), None);
    }

    #[test]
    fn images_must_be_embedded_raster_data_urls() {
        assert!(data_image("data:image/png;base64,AAAA").is_some());
        assert!(data_image("data:image/jpeg;base64,AAAA").is_some());
        assert!(data_image("http://127.0.0.1/leak.png").is_none());
        assert!(data_image("url(http://127.0.0.1/leak.png)").is_none());
        assert!(data_image("data:image/png;base64,AAAA\"><img src=x onerror=1>").is_none());
        assert!(data_image("data:image/svg+xml;base64,AAAA").is_none());
    }
}
