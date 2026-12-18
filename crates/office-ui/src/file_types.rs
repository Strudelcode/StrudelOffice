//! Safe file-kind detection shared by all StrudelOffice applications.
//!
//! Detection is intentionally conservative: extensions are hints, signatures are
//! authoritative when present, and unknown input is never silently reinterpreted.
use std::path::Path;

pub const MAX_SNIFF_BYTES: usize = 8 * 1024;
pub const MAX_EXTENSION_BYTES: usize = 16;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OfficeDocumentKind {
    StrudelText,
    StrudelSheets,
    StrudelSlides,
    PlainText,
    Csv,
    Tsv,
    Html,
    Rtf,
    Pdf,
    ZipContainer,
    Unknown,
}

impl OfficeDocumentKind {
    pub fn canonical_extension(self) -> Option<&'static str> {
        match self {
            Self::StrudelText => Some("stext"),
            Self::StrudelSheets => Some("ssheet"),
            Self::StrudelSlides => Some("slides"),
            Self::PlainText => Some("txt"),
            Self::Csv => Some("csv"),
            Self::Tsv => Some("tsv"),
            Self::Html => Some("html"),
            Self::Rtf => Some("rtf"),
            Self::Pdf => Some("pdf"),
            Self::ZipContainer | Self::Unknown => None,
        }
    }

    pub fn is_native(self) -> bool {
        matches!(self, Self::StrudelText | Self::StrudelSheets | Self::StrudelSlides)
    }

    pub fn is_importable_text(self) -> bool {
        matches!(self, Self::PlainText | Self::Csv | Self::Tsv | Self::Html | Self::Rtf)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DetectionConfidence {
    Signature,
    Extension,
    Content,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Detection {
    pub kind: OfficeDocumentKind,
    pub confidence: DetectionConfidence,
    pub extension_mismatch: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileTypeError {
    ExtensionTooLong,
    UnsupportedExtension,
    MismatchedNativeFormat,
    EmptyInput,
}

impl std::fmt::Display for FileTypeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::ExtensionTooLong => "file extension exceeds the supported length",
            Self::UnsupportedExtension => "file extension is not supported",
            Self::MismatchedNativeFormat => "file signature does not match the requested native format",
            Self::EmptyInput => "file is empty",
        })
    }
}
impl std::error::Error for FileTypeError {}

fn extension_kind(extension: &str) -> Option<OfficeDocumentKind> {
    match extension.to_ascii_lowercase().as_str() {
        "stext" | "strudeltext" => Some(OfficeDocumentKind::StrudelText),
        "ssheet" | "strudelsheets" => Some(OfficeDocumentKind::StrudelSheets),
        "slides" | "strudelslides" => Some(OfficeDocumentKind::StrudelSlides),
        "txt" | "md" | "markdown" | "log" => Some(OfficeDocumentKind::PlainText),
        "csv" => Some(OfficeDocumentKind::Csv),
        "tsv" => Some(OfficeDocumentKind::Tsv),
        "html" | "htm" => Some(OfficeDocumentKind::Html),
        "rtf" => Some(OfficeDocumentKind::Rtf),
        "pdf" => Some(OfficeDocumentKind::Pdf),
        "docx" | "xlsx" | "pptx" | "odt" | "ods" | "odp" => Some(OfficeDocumentKind::ZipContainer),
        _ => None,
    }
}

fn signature_kind(bytes: &[u8]) -> Option<OfficeDocumentKind> {
    if bytes.starts_with(b"%PDF-") {
        return Some(OfficeDocumentKind::Pdf);
    }
    if bytes.starts_with(b"{\\rtf") {
        return Some(OfficeDocumentKind::Rtf);
    }
    if bytes.starts_with(b"PK\\x03\\x04") || bytes.starts_with(b"PK\\x05\\x06") {
        return Some(OfficeDocumentKind::ZipContainer);
    }
    let trimmed = bytes.iter().copied().skip_while(u8::is_ascii_whitespace).collect::<Vec<_>>();
    if trimmed.starts_with(b"<!DOCTYPE html") || trimmed.starts_with(b"<html")
        || trimmed.starts_with(b"<HTML") || trimmed.starts_with(b"<?xml")
    {
        return Some(OfficeDocumentKind::Html);
    }
    None
}

/// Detects a file using both its extension and a bounded prefix of its content.
/// Native JSON formats are not guessed from JSON alone: the native decoder must
/// validate the application-specific schema before opening them.
pub fn detect(path: &Path, prefix: &[u8]) -> Detection {
    let prefix = &prefix[..prefix.len().min(MAX_SNIFF_BYTES)];
    let extension = path.extension().and_then(|value| value.to_str()).unwrap_or("");
    let by_extension = extension_kind(extension);
    let by_signature = signature_kind(prefix);

    if let Some(signature) = by_signature {
        return Detection {
            kind: signature,
            confidence: DetectionConfidence::Signature,
            extension_mismatch: by_extension.is_some_and(|hint| {
                hint != signature && !(hint == OfficeDocumentKind::ZipContainer
                    && signature == OfficeDocumentKind::ZipContainer)
            }),
        };
    }

    if let Some(kind) = by_extension {
        return Detection {
            kind,
            confidence: DetectionConfidence::Extension,
            extension_mismatch: false,
        };
    }

    if !prefix.is_empty() && std::str::from_utf8(prefix).is_ok() {
        return Detection {
            kind: OfficeDocumentKind::PlainText,
            confidence: DetectionConfidence::Content,
            extension_mismatch: false,
        };
    }

    Detection {
        kind: OfficeDocumentKind::Unknown,
        confidence: DetectionConfidence::Unknown,
        extension_mismatch: false,
    }
}

pub fn validate_native_file(
    requested: OfficeDocumentKind,
    path: &Path,
    prefix: &[u8],
) -> Result<(), FileTypeError> {
    if !requested.is_native() {
        return Err(FileTypeError::UnsupportedExtension);
    }
    if prefix.is_empty() {
        return Err(FileTypeError::EmptyInput);
    }
    let extension = path.extension().and_then(|value| value.to_str()).unwrap_or("");
    if extension.len() > MAX_EXTENSION_BYTES {
        return Err(FileTypeError::ExtensionTooLong);
    }
    let detected = detect(path, prefix);
    if extension_kind(extension).is_some_and(|kind| kind != requested) {
        return Err(FileTypeError::MismatchedNativeFormat);
    }
    if detected.extension_mismatch {
        return Err(FileTypeError::MismatchedNativeFormat);
    }
    // A native document is JSON today. Reject obvious foreign binary containers,
    // but leave schema validation to the owning application decoder.
    if detected.kind == OfficeDocumentKind::ZipContainer
        || detected.kind == OfficeDocumentKind::Pdf
        || detected.kind == OfficeDocumentKind::Rtf
    {
        return Err(FileTypeError::MismatchedNativeFormat);
    }
    Ok(())
}

pub fn supported_extensions() -> &'static [&'static str] {
    &[
        "stext", "ssheet", "slides", "txt", "md", "csv", "tsv", "html", "rtf",
        "pdf", "docx", "xlsx", "pptx", "odt", "ods", "odp",
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn native_extensions_are_detected_without_reading_the_whole_file() {
        for (name, expected) in [
            ("report.stext", OfficeDocumentKind::StrudelText),
            ("budget.ssheet", OfficeDocumentKind::StrudelSheets),
            ("deck.slides", OfficeDocumentKind::StrudelSlides),
        ] {
            let result = detect(Path::new(name), b"{");
            assert_eq!(result.kind, expected);
            assert_eq!(result.confidence, DetectionConfidence::Extension);
        }
    }

    #[test]
    fn signatures_override_misleading_extensions() {
        let result = detect(Path::new("notes.txt"), b"%PDF-1.7");
        assert_eq!(result.kind, OfficeDocumentKind::Pdf);
        assert!(result.extension_mismatch);
        assert_eq!(result.confidence, DetectionConfidence::Signature);
    }

    #[test]
    fn zip_based_office_formats_are_not_mistaken_for_native_json() {
        let result = detect(Path::new("book.ssheet"), b"PK\x03\x04");
        assert_eq!(result.kind, OfficeDocumentKind::ZipContainer);
        assert!(result.extension_mismatch);
        assert_eq!(
            validate_native_file(OfficeDocumentKind::StrudelSheets, Path::new("book.ssheet"), b"PK\x03\x04"),
            Err(FileTypeError::MismatchedNativeFormat)
        );
    }

    #[test]
    fn utf8_unknown_extension_can_be_imported_as_plain_text() {
        let result = detect(Path::new("notes.data"), "Grüße".as_bytes());
        assert_eq!(result.kind, OfficeDocumentKind::PlainText);
        assert_eq!(result.confidence, DetectionConfidence::Content);
    }

    #[test]
    fn binary_unknown_input_is_not_guessed_as_text() {
        let result = detect(Path::new("payload.bin"), &[0xff, 0x00, 0xfe]);
        assert_eq!(result.kind, OfficeDocumentKind::Unknown);
    }

    #[test]
    fn sniffing_is_bounded_even_for_large_prefixes() {
        let mut bytes = vec![b'x'; MAX_SNIFF_BYTES + 32];
        bytes[MAX_SNIFF_BYTES + 1..MAX_SNIFF_BYTES + 6].copy_from_slice(b"%PDF-");
        let result = detect(Path::new("large.bin"), &bytes);
        assert_eq!(result.kind, OfficeDocumentKind::PlainText);
    }

    #[test]
    fn html_detection_accepts_common_case_variants() {
        for html in [b"<html>".as_slice(), b"<HTML>", b"<!DOCTYPE html>", b"  <html>"] {
            assert_eq!(detect(Path::new("data"), html).kind, OfficeDocumentKind::Html);
        }
    }

    #[test]
    fn extension_list_is_stable_and_includes_native_formats() {
        let extensions = supported_extensions();
        assert!(extensions.contains(&"stext"));
        assert!(extensions.contains(&"ssheet"));
        assert!(extensions.contains(&"slides"));
    }
}
