use serde::{Deserialize, Serialize};
use std::io::Write;
use std::path::Path;

pub const DOCUMENT_FORMAT_VERSION: u32 = 1;
pub const MAX_DOCUMENT_BYTES: u64 = 25 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum BodyFont {
    #[default]
    Proportional,
    Monospace,
}

fn default_font_size_pt() -> f32 { 12.0 }

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Document {
    pub format_version: u32,
    pub title: String,
    pub body: String,
    #[serde(default)]
    pub body_font: BodyFont,
    #[serde(default = "default_font_size_pt")]
    pub font_size_pt: f32,
    pub page: PageSettings,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PageSettings {
    pub width_mm: f32,
    pub height_mm: f32,
    pub margin_top_mm: f32,
    pub margin_right_mm: f32,
    pub margin_bottom_mm: f32,
    pub margin_left_mm: f32,
}

impl Default for PageSettings {
    fn default() -> Self {
        Self {
            width_mm: 210.0,
            height_mm: 297.0,
            margin_top_mm: 25.4,
            margin_right_mm: 25.4,
            margin_bottom_mm: 25.4,
            margin_left_mm: 25.4,
        }
    }
}

impl Default for Document {
    fn default() -> Self {
        Self {
            format_version: DOCUMENT_FORMAT_VERSION,
            title: "Untitled document".to_owned(),
            body: String::new(),
            body_font: BodyFont::Proportional,
            font_size_pt: 12.0,
            page: PageSettings::default(),
        }
    }
}

impl Document {
    /// Estimates heap memory retained by the semantic document model.
    /// This excludes allocator metadata, UI state, undo history and renderer caches.
    pub fn estimated_heap_bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            .saturating_add(self.title.capacity())
            .saturating_add(self.body.capacity())
    }

    pub fn encode(&self) -> Result<Vec<u8>, serde_json::Error> {
        serde_json::to_vec_pretty(self)
    }

    pub fn validate(&self) -> Result<(), DocumentError> {
        if self.format_version != DOCUMENT_FORMAT_VERSION {
            return Err(DocumentError::UnsupportedVersion(self.format_version));
        }
        if self.title.len() > 4_096 {
            return Err(DocumentError::InvalidData(
                "Document title is too long".to_owned(),
            ));
        }
        if self.title.chars().any(char::is_control) {
            return Err(DocumentError::InvalidData(
                "Document title contains unsupported control characters".to_owned(),
            ));
        }
        if self.body.len() as u64 > MAX_DOCUMENT_BYTES {
            return Err(DocumentError::TooLarge);
        }
        if !self.font_size_pt.is_finite() || !(6.0..=96.0).contains(&self.font_size_pt) {
            return Err(DocumentError::InvalidData(
                "Default font size must be between 6 and 96 points".to_owned(),
            ));
        }

        let page = &self.page;
        let dimensions_are_valid = page.width_mm.is_finite()
            && page.height_mm.is_finite()
            && (50.0..=2_000.0).contains(&page.width_mm)
            && (50.0..=2_000.0).contains(&page.height_mm);
        let margins_are_valid = [
            page.margin_top_mm,
            page.margin_right_mm,
            page.margin_bottom_mm,
            page.margin_left_mm,
        ]
        .into_iter()
        .all(|margin| margin.is_finite() && (0.0..=500.0).contains(&margin))
            && page.margin_left_mm + page.margin_right_mm < page.width_mm
            && page.margin_top_mm + page.margin_bottom_mm < page.height_mm;
        if !dimensions_are_valid || !margins_are_valid {
            return Err(DocumentError::InvalidData(
                "Page dimensions or margins are outside supported limits".to_owned(),
            ));
        }
        Ok(())
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, DocumentError> {
        if bytes.len() as u64 > MAX_DOCUMENT_BYTES { return Err(DocumentError::TooLarge); }
        let document: Self = serde_json::from_slice(bytes)
            .map_err(|error| DocumentError::InvalidData(error.to_string()))?;
        if document.format_version != DOCUMENT_FORMAT_VERSION {
            return Err(DocumentError::UnsupportedVersion(document.format_version));
        }
        document.validate()?;
        Ok(document)
    }

    pub fn import_text(path: &Path) -> Result<Self, DocumentError> {
        let metadata = std::fs::metadata(path).map_err(DocumentError::Io)?;
        if metadata.len() > MAX_DOCUMENT_BYTES {
            return Err(DocumentError::TooLarge);
        }
        let body = std::fs::read_to_string(path).map_err(DocumentError::Io)?;
        if body.len() as u64 > MAX_DOCUMENT_BYTES {
            return Err(DocumentError::TooLarge);
        }
        let title = path.file_stem().and_then(|value| value.to_str())
            .unwrap_or("Document").to_owned();
        let document = Self { title, body, ..Self::default() };
        document.validate()?;
        Ok(document)
    }

    pub fn load(path: &Path) -> Result<Self, DocumentError> {
        let metadata = std::fs::metadata(path).map_err(DocumentError::Io)?;
        if metadata.len() > MAX_DOCUMENT_BYTES {
            return Err(DocumentError::TooLarge);
        }
        let bytes = std::fs::read(path).map_err(DocumentError::Io)?;
        Self::decode(&bytes)
    }

    pub fn save_atomic(&self, path: &Path) -> Result<(), DocumentError> {
        self.validate()?;
        let bytes = self
            .encode()
            .map_err(|error| DocumentError::InvalidData(error.to_string()))?;
        if bytes.len() as u64 > MAX_DOCUMENT_BYTES {
            return Err(DocumentError::TooLarge);
        }

        let parent = path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        let mut temporary = tempfile::Builder::new()
            .prefix(".strudeltext-save-")
            .tempfile_in(parent)
            .map_err(DocumentError::Io)?;
        temporary.write_all(&bytes).map_err(DocumentError::Io)?;
        temporary.as_file().sync_all().map_err(DocumentError::Io)?;
        temporary
            .persist(path)
            .map_err(|error| DocumentError::Io(error.error))?;
        Ok(())
    }

    pub fn export_html(&self, path: &Path) -> Result<(), DocumentError> {
        fn write_escaped<W: Write>(writer: &mut W, value: &str) -> std::io::Result<()> {
            let mut chunk = String::with_capacity(8_192);
            for character in value.chars() {
                let escaped = match character {
                    '&' => "&amp;",
                    '<' => "&lt;",
                    '>' => "&gt;",
                    '"' => "&quot;",
                    '\'' => "&#39;",
                    _ => {
                        chunk.push(character);
                        if chunk.len() >= 8_192 {
                            writer.write_all(chunk.as_bytes())?;
                            chunk.clear();
                        }
                        continue;
                    }
                };
                chunk.push_str(escaped);
                if chunk.len() >= 8_192 {
                    writer.write_all(chunk.as_bytes())?;
                    chunk.clear();
                }
            }
            writer.write_all(chunk.as_bytes())
        }

        self.validate()?;
        let family = match self.body_font {
            BodyFont::Proportional => "Arial, Helvetica, sans-serif",
            BodyFont::Monospace => "Consolas, monospace",
        };
        let parent = path.parent().filter(|parent| !parent.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        let mut temporary = tempfile::Builder::new()
            .prefix(".strudeltext-html-")
            .tempfile_in(parent)
            .map_err(DocumentError::Io)?;
        let writer = temporary.as_file_mut();
        writer.write_all(b"<!doctype html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n<title>")
            .map_err(DocumentError::Io)?;
        write_escaped(writer, &self.title).map_err(DocumentError::Io)?;
        write!(writer, "</title>\n<style>body{{max-width:800px;margin:48px auto;padding:0 24px;color:#202124;font-family:{family};font-size:{}pt;line-height:1.55}}h1{{font-size:1.8em}}main{{white-space:pre-wrap;overflow-wrap:anywhere}}</style>\n</head>\n<body>\n<h1>", self.font_size_pt)
            .map_err(DocumentError::Io)?;
        write_escaped(writer, &self.title).map_err(DocumentError::Io)?;
        writer.write_all(b"</h1>\n<main>").map_err(DocumentError::Io)?;
        write_escaped(writer, &self.body).map_err(DocumentError::Io)?;
        writer.write_all(b"</main>\n</body>\n</html>\n").map_err(DocumentError::Io)?;
        writer.sync_all().map_err(DocumentError::Io)?;
        temporary.persist(path).map_err(|error| DocumentError::Io(error.error))?;
        Ok(())
    }

    pub fn export_text(&self, path: &Path) -> Result<(), DocumentError> {
        self.validate()?;
        office_ui::files::DocumentFileService::write_atomic(path, self.body.as_bytes())
            .map_err(|error| DocumentError::Storage(error.to_string()))
    }

    pub fn word_count(&self) -> usize {
        self.body.split_whitespace().count()
    }

    pub fn character_count(&self) -> usize {
        self.body.chars().count()
    }

    pub fn line_count(&self) -> usize {
        if self.body.is_empty() {
            0
        } else {
            self.body.lines().count()
        }
    }
}

#[derive(Debug)]
pub enum DocumentError {
    Io(std::io::Error),
    InvalidData(String),
    UnsupportedVersion(u32),
    TooLarge,
    Storage(String),
}

impl std::fmt::Display for DocumentError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(error) => write!(formatter, "{error}"),
            Self::InvalidData(message) => write!(formatter, "Invalid document: {message}"),
            Self::UnsupportedVersion(version) => {
                write!(
                    formatter,
                    "This document uses unsupported format version {version}"
                )
            }
            Self::TooLarge => write!(formatter, "The document exceeds the 25 MB safety limit"),
            Self::Storage(message) => write!(formatter, "File operation failed: {message}"),
        }
    }
}

impl std::error::Error for DocumentError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_document_round_trips() {
        let original = Document::default();
        let encoded = original.encode().expect("default document should encode");
        let decoded = Document::decode(&encoded).expect("document should decode");
        assert_eq!(decoded, original);
    }

    #[test]
    fn memory_estimate_tracks_owned_text_capacity() {
        let empty = Document::default().estimated_heap_bytes();
        let populated = Document { body: String::with_capacity(4096), ..Document::default() }.estimated_heap_bytes();
        assert!(populated >= empty + 4096);
    }

    #[test]
    fn counts_words_characters_and_lines() {
        let document = Document {
            body: "Hallo Welt\nStrudelText".to_owned(),
            ..Document::default()
        };
        assert_eq!(document.word_count(), 3);
        assert_eq!(document.character_count(), 22);
        assert_eq!(document.line_count(), 2);
    }

    #[test]
    fn legacy_documents_receive_default_typography() {
        let json = br#"{"format_version":1,"title":"Legacy","body":"Old content","page":{"width_mm":210.0,"height_mm":297.0,"margin_top_mm":25.4,"margin_right_mm":25.4,"margin_bottom_mm":25.4,"margin_left_mm":25.4}}"#;
        let document = Document::decode(json).expect("legacy documents should remain readable");
        assert_eq!(document.body_font, BodyFont::Proportional);
        assert_eq!(document.font_size_pt, 12.0);
    }

    #[test]
    fn document_typography_survives_save_and_reload() {
        let directory = tempfile::tempdir().expect("temporary directory");
        let path = directory.path().join("typography.stext");
        let document = Document {
            body_font: BodyFont::Monospace,
            font_size_pt: 18.0,
            ..Document::default()
        };
        document.save_atomic(&path).expect("document should save");
        let loaded = Document::load(&path).expect("document should reload");
        assert_eq!(loaded.body_font, BodyFont::Monospace);
        assert_eq!(loaded.font_size_pt, 18.0);
    }

    #[test]
    fn rejects_invalid_default_font_sizes() {
        let mut document = Document::default();
        document.font_size_pt = f32::NAN;
        assert!(matches!(document.validate(), Err(DocumentError::InvalidData(_))));
        document.font_size_pt = 120.0;
        assert!(matches!(document.validate(), Err(DocumentError::InvalidData(_))));
    }

    #[test]
    fn rejects_invalid_page_geometry() {
        let mut document = Document::default();
        document.page.width_mm = f32::NAN;
        assert!(matches!(
            document.validate(),
            Err(DocumentError::InvalidData(_))
        ));

        let mut document = Document::default();
        document.page.margin_left_mm = 200.0;
        assert!(matches!(
            document.validate(),
            Err(DocumentError::InvalidData(_))
        ));
    }

    #[test]
    fn rejects_control_characters_in_titles() {
        let document = Document {
            title: "Bad\u{0000}Title".to_owned(),
            ..Document::default()
        };
        assert!(matches!(
            document.validate(),
            Err(DocumentError::InvalidData(_))
        ));
    }

    #[test]
    fn accepts_supported_a4_and_letter_geometry() {
        let mut document = Document::default();
        assert!(document.validate().is_ok());
        document.page.width_mm = 215.9;
        document.page.height_mm = 279.4;
        assert!(document.validate().is_ok());
    }

    #[test]
    fn atomic_save_replaces_an_existing_document_on_all_platforms() {
        let directory = tempfile::tempdir().expect("temporary directory should be created");
        let path = directory.path().join("document.stext");

        let first = Document {
            title: "First".to_owned(),
            body: "Original contents".to_owned(),
            ..Document::default()
        };
        first
            .save_atomic(&path)
            .expect("initial document should save");

        let second = Document {
            title: "Updated".to_owned(),
            body: "Replacement contents".to_owned(),
            ..Document::default()
        };
        second
            .save_atomic(&path)
            .expect("saving over an existing document should work");

        let loaded = Document::load(&path).expect("replacement should be readable");
        assert_eq!(loaded, second);
    }

    #[test]
    fn invalid_document_does_not_replace_existing_file() {
        let directory = tempfile::tempdir().expect("temporary directory should be created");
        let path = directory.path().join("document.stext");
        let original = Document {
            title: "Keep me".to_owned(),
            body: "Existing contents".to_owned(),
            ..Document::default()
        };
        original
            .save_atomic(&path)
            .expect("initial document should save");

        let invalid = Document {
            page: PageSettings {
                width_mm: f32::NAN,
                ..PageSettings::default()
            },
            ..Document::default()
        };
        assert!(invalid.save_atomic(&path).is_err());

        let loaded = Document::load(&path).expect("original file should remain readable");
        assert_eq!(loaded, original);
    }

    #[test]
    fn plain_text_import_enforces_size_limit_and_uses_file_name() {
        let directory = tempfile::tempdir().expect("temporary directory");
        let path = directory.path().join("meeting-notes.md");
        std::fs::write(&path, "# Agenda").expect("fixture should be written");
        let imported = Document::import_text(&path).expect("Markdown should import as text");
        assert_eq!(imported.title, "meeting-notes");
        assert_eq!(imported.body, "# Agenda");

        let large_path = directory.path().join("large.txt");
        let file = std::fs::File::create(&large_path).expect("large fixture should be created");
        file.set_len(MAX_DOCUMENT_BYTES + 1).expect("large fixture should be sized");
        assert!(matches!(Document::import_text(&large_path), Err(DocumentError::TooLarge)));
    }

    #[test]
    fn text_export_atomically_replaces_an_existing_file() {
        let directory = tempfile::tempdir().expect("temporary directory");
        let path = directory.path().join("export.txt");
        std::fs::write(&path, "old contents").expect("old file should be created");
        let document = Document { body: "new contents".into(), ..Document::default() };
        document.export_text(&path).expect("text export should succeed");
        assert_eq!(std::fs::read_to_string(path).unwrap(), "new contents");
    }

    #[test]
    fn html_export_escapes_markup_and_preserves_line_breaks() {
        let directory = tempfile::tempdir().expect("temporary directory");
        let path = directory.path().join("export.html");
        let document = Document {
            title: "A <safe> & title".to_owned(),
            body: "<script>alert('x')</script>\nSecond line".to_owned(),
            ..Document::default()
        };
        document.export_html(&path).expect("HTML should export");
        let html = std::fs::read_to_string(path).expect("HTML should be readable");
        assert!(html.contains("A &lt;safe&gt; &amp; title"));
        assert!(html.contains("&lt;script&gt;alert(&#39;x&#39;)&lt;/script&gt;"));
        assert!(html.contains("Second line"));
        assert!(!html.contains("<script>"));
    }

    #[test]
    fn rejects_unknown_format_versions() {
        let json = br#"{"format_version":99,"title":"Test","body":"","page":{"width_mm":210.0,"height_mm":297.0,"margin_top_mm":25.4,"margin_right_mm":25.4,"margin_bottom_mm":25.4,"margin_left_mm":25.4}}"#;
        assert!(matches!(
            Document::decode(json),
            Err(DocumentError::UnsupportedVersion(99))
        ));
    }

    #[test]
    fn direct_decode_rejects_oversized_input_before_json_parsing() {
        let bytes = vec![b' '; MAX_DOCUMENT_BYTES as usize + 1];
        assert!(matches!(Document::decode(&bytes), Err(DocumentError::TooLarge)));
    }
}
