//! StrudelOffice core library.
//!
//! Pure Rust, no UI or browser dependencies. All document models, formatting,
//! save/load and the spreadsheet calculation engine live here so they can be
//! tested natively and reused by the WebAssembly front end.

pub mod calc;
pub mod collab;
pub mod csv;
pub mod docx;
pub mod i18n;
pub mod ods;
mod ods_names;
pub mod ooxml;
pub mod pptx;
pub mod roundtrip;
pub mod safety;
pub mod slides;
pub mod spell;
pub mod writer;
pub mod xlsx;

/// Returns the StrudelOffice version string used in "About" and status output.
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

/// The program a saved file belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileKind {
    Writer,
    Calc,
    Slides,
}

impl FileKind {
    /// German label used in messages ("Writer-Dokument", "Calc-Arbeitsmappe", ...).
    pub fn label(self) -> &'static str {
        match self {
            FileKind::Writer => "Writer-Dokument",
            FileKind::Calc => "Calc-Arbeitsmappe",
            FileKind::Slides => "Slides-Präsentation",
        }
    }
}

/// File name suffix for files saved by StrudelOffice.
pub const FILE_EXTENSION: &str = ".strudel.json";

/// Largest accepted file size for an opened document (in bytes). Bigger files
/// are almost certainly not a StrudelOffice document.
pub const MAX_FILE_BYTES: usize = 32 * 1024 * 1024;

/// Look at the first bytes of a save file and report which program it belongs
/// to. This lets "Öffnen" work from the start screen and from the "wrong"
/// program without relying on the file name.
///
/// The error messages are meant for end users: short, German, no internals.
pub fn detect_kind(json: &str) -> Result<FileKind, String> {
    if json.len() > MAX_FILE_BYTES {
        return Err("Die Datei ist zu groß für StrudelOffice.".to_string());
    }
    let trimmed = json.trim_start_matches('\u{feff}').trim_start();
    if trimmed.is_empty() {
        return Err("Die Datei ist leer.".to_string());
    }
    // Only the "format" field is needed. Parse into a tiny struct so unknown
    // fields are skipped without building a full JSON value tree (large save
    // files are parsed again by the typed loader).
    #[derive(serde::Deserialize)]
    struct FormatProbe {
        #[serde(default)]
        format: Option<serde_json::Value>,
    }
    let probe: FormatProbe = match serde_json::from_str(trimmed) {
        Ok(p) => p,
        Err(_) => {
            // Valid JSON that is not an object has no format field.
            if serde_json::from_str::<serde::de::IgnoredAny>(trimmed).is_ok() {
                return Err("Die Datei ist keine StrudelOffice-Datei (Kennung fehlt).".to_string());
            }
            return Err("Die Datei ist beschädigt oder keine StrudelOffice-Datei.".to_string());
        }
    };
    let format = probe.format.as_ref().and_then(|v| v.as_str()).unwrap_or("");
    match format {
        writer::WRITER_FORMAT => Ok(FileKind::Writer),
        calc::CALC_FORMAT => Ok(FileKind::Calc),
        slides::SLIDES_FORMAT => Ok(FileKind::Slides),
        "" => Err("Die Datei ist keine StrudelOffice-Datei (Kennung fehlt).".to_string()),
        other => Err(format!("Die Datei hat ein unbekanntes Format („{other}“).")),
    }
}

/// MIME-Typen der Office-Formate, die StrudelOffice schreibt.
pub const MIME_DOCX: &str = "application/vnd.openxmlformats-officedocument.wordprocessingml.document";
pub const MIME_XLSX: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet";
pub const MIME_PPTX: &str = "application/vnd.openxmlformats-officedocument.presentationml.presentation";
pub use ods::MIME_ODS;

/// Ergebnis eines Imports aus einer Office-Datei (.docx, .xlsx, .pptx).
#[derive(Debug)]
pub enum Imported {
    Writer(writer::Document),
    Calc(calc::Workbook),
    Slides(slides::Presentation),
}

impl Imported {
    pub fn kind(&self) -> FileKind {
        match self {
            Imported::Writer(_) => FileKind::Writer,
            Imported::Calc(_) => FileKind::Calc,
            Imported::Slides(_) => FileKind::Slides,
        }
    }
    /// Kurzer Hinweis, was beim Import vereinfacht oder weggelassen wurde.
    pub fn note(&self) -> &'static str {
        match self {
            Imported::Writer(_) => "Übernommen: Überschriften, Absätze, Schrift und Farben (auch Designfarben), Ausrichtung, Listen, Tabellen, Bilder, Seitenumbrüche, Kopf- und Fußzeile, Spalten, Absatzrahmen, Textfelder und einfache Formen an fester Stelle.",
            Imported::Calc(_) => "Übernommen: Blätter, Werte, Zahlen-, Datums- und Uhrzeitformate, Formeln (auch Blattbezüge und gängige Funktionen), Rahmen, Farben (auch Designfarben), Schrift, Spaltenbreiten, Zeilenhöhen, verbundene Zellen, Diagramme (Säulen, Linien, Kreis), bedingte Formatierungen (Zellwert-, Text-, Formel-, Datenbalken-, Farbskala- und Symbolregeln), Datenüberprüfungen, Formen und Zeichnungen, Pivot-Auswertungen. Zirkelbezüge zeigen #ZKREIS! mit Hinweis.",
            Imported::Slides(_) => "Übernommen: Folien, Textrahmen, Bilder, einfache Formen, Notizen, Farben (auch Designfarben), Übergänge (Überblenden, Schieben, Aufdecken, Auflösen) und Animationen mit Auslöser je Objekt.",
        }
    }
}

fn office_ext(name: &str) -> Option<String> {
    let base = name.rsplit(['/', '\\']).next().unwrap_or(name);
    let ext = base.rsplit_once('.')?.1.to_ascii_lowercase();
    match ext.as_str() {
        "doc" | "docx" | "xls" | "xlsx" | "ppt" | "pptx" | "ods" => Some(ext),
        _ => None,
    }
}

/// Öffnet eine Office-Datei (.docx, .xlsx, .ods, .pptx). Das Format wird am Inhalt
/// erkannt, nicht an der Endung. Fehler sind kurze deutsche Meldungen für
/// Endbenutzer; kaputte oder fremde Dateien führen nie zu einem Absturz.
pub fn import_office(data: &[u8], name: &str) -> Result<Imported, String> {
    if data.len() > MAX_FILE_BYTES {
        return Err(format!("Die Datei ist zu groß. StrudelOffice öffnet Dateien bis {} MB.", MAX_FILE_BYTES / (1024 * 1024)));
    }
    if data.is_empty() {
        return Err("Die Datei ist leer.".to_string());
    }
    let ext = office_ext(name);
    // Altes Binärformat (OLE): .doc, .xls, .ppt
    if data.starts_with(&[0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1]) {
        let old = match ext.as_deref() {
            Some("doc") => ".doc",
            Some("xls") => ".xls",
            Some("ppt") => ".ppt",
            _ => "doc, .xls oder .ppt",
        };
        return Err(format!(
            "Die Datei ist im älteren Office-Format ({old}) gespeichert. StrudelOffice öffnet nur die neuen Formate .docx, .xlsx, .ods und .pptx. Bitte öffnen Sie die Datei in einem Büroprogramm, speichern Sie sie im neuen Format und versuchen Sie es dann erneut."
        ));
    }
    // Kein ZIP: entweder beschädigt (falsche Endung) oder ein fremder Dateityp.
    if !(data.starts_with(b"PK\x03\x04") || data.starts_with(b"PK\x05\x06")) {
        let looks_text = data.iter().take(512).all(|b| *b >= 0x20 || matches!(b, b'\n' | b'\r' | b'\t' | 0x0b | 0x0c));
        if let Some(e) = &ext {
            if matches!(e.as_str(), "docx" | "xlsx" | "pptx" | "ods") {
                return Err(format!(
                    "Die Datei ist beschädigt oder keine echte .{e}-Datei (ihr Inhalt passt nicht zur Endung). Bitte prüfen Sie, ob sie vollständig heruntergeladen wurde.\n\nErwartet werden die neuen Office-Formate .docx, .xlsx, .ods und .pptx."
                ));
            }
        }
        if looks_text {
            return Err("Die Datei ist kein unterstütztes Office-Dokument. StrudelOffice öffnet .docx, .xlsx, .ods, .pptx und eigene .strudel.json-Dateien.".to_string());
        }
        return Err("Die Datei ist kein unterstütztes Office-Dokument (z. B. ein Bild, PDF oder Archiv). StrudelOffice öffnet .docx, .xlsx, .ods, .pptx und eigene .strudel.json-Dateien.".to_string());
    }
    let zip = ooxml::Zip::open(data)?;
    let has_doc = zip.has("word/document.xml");
    let has_xls = zip.has("xl/workbook.xml");
    let has_ppt = zip.has("ppt/presentation.xml");
    let odf_mime = zip.read_text("mimetype").ok().flatten().unwrap_or_default();
    let has_odf = zip.has("content.xml")
        && (odf_mime.trim().starts_with("application/vnd.oasis.opendocument.") || odf_mime.trim().is_empty() || zip.has("META-INF/manifest.xml"));
    let result = if has_doc {
        docx::import_docx(data, name).map(Imported::Writer)
    } else if has_xls {
        xlsx::import_xlsx(data, name).map(Imported::Calc)
    } else if has_ppt {
        pptx::import_pptx(data, name).map(Imported::Slides)
    } else if has_odf {
        ods::import_ods(data, name).map(Imported::Calc)
    } else {
        return Err("Das Archiv enthält kein Writer-, Calc- oder Slides-Dokument. StrudelOffice öffnet .docx, .xlsx, .ods und .pptx.".to_string());
    };
    result.map_err(|e| {
        if e.contains("beschädigt") || e.contains("zu groß") || e.contains("Kennwort") {
            e
        } else {
            format!("{e}")
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_all_three_file_kinds() {
        let w = writer::Document::default().to_json();
        let c = calc::Workbook::default().to_json();
        let s = slides::Presentation::default().to_json();
        assert_eq!(detect_kind(&w), Ok(FileKind::Writer));
        assert_eq!(detect_kind(&c), Ok(FileKind::Calc));
        assert_eq!(detect_kind(&s), Ok(FileKind::Slides));
        // A byte order mark in front of the JSON must not confuse the reader.
        assert_eq!(detect_kind(&format!("\u{feff}{w}")), Ok(FileKind::Writer));
    }

    #[test]
    fn rejects_broken_empty_and_foreign_files() {
        assert!(detect_kind("").unwrap_err().contains("leer"));
        assert!(detect_kind("   \n\t").unwrap_err().contains("leer"));
        assert!(detect_kind("{ not json").unwrap_err().contains("beschädigt"));
        assert!(detect_kind("[1,2,3]").unwrap_err().contains("Kennung"));
        assert!(detect_kind("{\"hello\":\"world\"}").unwrap_err().contains("Kennung"));
        let other = "{\"format\":\"some-other-app\"}";
        assert!(detect_kind(other).unwrap_err().contains("unbekanntes Format"));
        // Truncated save file (simulated crash while writing).
        let w = writer::Document::default().to_json();
        let cut = &w[..w.len() / 2];
        assert!(detect_kind(cut).unwrap_err().contains("beschädigt"));
    }

    #[test]
    fn every_kind_round_trips_through_its_own_parser_only() {
        let w = writer::Document::default().to_json();
        let c = calc::Workbook::default().to_json();
        let s = slides::Presentation::default().to_json();
        // Each file opens in its own program ...
        assert!(writer::Document::from_json(&w).is_ok());
        assert!(calc::Workbook::from_json(&c).is_ok());
        assert!(slides::Presentation::from_json(&s).is_ok());
        // ... and is rejected with a readable message in the other two.
        for (json, doc) in [(&c, "Writer"), (&s, "Writer"), (&w, "Calc"), (&s, "Calc"), (&w, "Slides"), (&c, "Slides")] {
            let parsed = match doc {
                "Writer" => writer::Document::from_json(json).map(|_| ()),
                "Calc" => calc::Workbook::from_json(json).map(|_| ()),
                _ => slides::Presentation::from_json(json).map(|_| ()),
            };
            let msg = parsed.unwrap_err();
            // Either the format check catches the foreign file, or parsing
            // already fails because the structure differs. Both messages are
            // short and readable for end users.
            assert!(
                msg.starts_with("Die Datei") && (msg.contains("beschädigt") || msg.contains("anderen Programm")),
                "unerwartete Meldung: {msg}"
            );
        }
    }

    #[test]
    fn import_office_recognises_content_and_reports_errors_clearly() {
        let base = concat!(env!("CARGO_MANIFEST_DIR"), "/../../testdata/");
        // Inhalt zählt, nicht die Endung: eine .xlsx-Datei mit falschem Namen wird trotzdem als Calc geöffnet.
        let xlsx = std::fs::read(format!("{base}import-basis.xlsx")).unwrap();
        let imp = import_office(&xlsx, "tabelle.docx").unwrap();
        assert_eq!(imp.kind(), FileKind::Calc);
        let docx = std::fs::read(format!("{base}import-basis.docx")).unwrap();
        assert_eq!(import_office(&docx, "brief.xlsx").unwrap().kind(), FileKind::Writer);
        let pptx = std::fs::read(format!("{base}import-basis.pptx")).unwrap();
        assert_eq!(import_office(&pptx, "folien.bin").unwrap().kind(), FileKind::Slides);
        // Altes Format
        for (file, ext) in [("alt.doc", ".doc"), ("alt.xls", ".xls"), ("alt.ppt", ".ppt")] {
            let data = std::fs::read(format!("{base}{file}")).unwrap();
            let err = import_office(&data, file).err().unwrap();
            assert!(err.contains("älteren Office-Format") && err.contains(ext) && err.contains(".docx"), "{err}");
        }
        // Beschädigte ZIP-Dateien
        for file in ["kaputt.docx", "kaputt.xlsx", "kaputt.pptx"] {
            let data = std::fs::read(format!("{base}{file}")).unwrap();
            let err = import_office(&data, file).err().unwrap();
            assert!(err.contains("beschädigt"), "{file}: {err}");
        }
        // Falscher Dateityp unter Office-Endung
        let png = std::fs::read(format!("{base}falsch.docx")).unwrap();
        let err = import_office(&png, "falsch.docx").err().unwrap();
        assert!(err.contains("beschädigt") && err.contains(".docx-"), "{err}");
        let txt = std::fs::read(format!("{base}falsch.xlsx")).unwrap();
        let err = import_office(&txt, "falsch.xlsx").err().unwrap();
        assert!(err.contains("beschädigt"), "{err}");
        let json = std::fs::read(format!("{base}falsch.pptx")).unwrap();
        let err = import_office(&json, "falsch.pptx").err().unwrap();
        assert!(err.contains("beschädigt"), "{err}");
        // Fremde Binärdatei ohne Office-Endung (z. B. ein PDF)
        let pdf = b"%PDF-1.7\n%\xe2\xe3\xcf\xd3\n1 0 obj\n<<>>\nendobj\n";
        let err = import_office(pdf, "bericht.pdf").err().unwrap();
        assert!(err.contains("kein unterstütztes Office-Dokument"), "{err}");
        // Leere Datei
        assert!(import_office(b"", "leer.docx").unwrap_err().contains("leer"));
        // Zu große Datei: Grenze wird geprüft, ohne die Datei zu lesen
        let big = vec![0u8; MAX_FILE_BYTES + 1];
        let err = import_office(&big, "zu-gross.docx").err().unwrap();
        assert!(err.contains("zu groß") && err.contains("32 MB"), "{err}");
        // ZIP ohne Office-Inhalt
        let mut plain = Vec::new();
        {
            // kleines ZIP mit einer Textdatei bauen
            let name = b"hallo.txt";
            let body = b"hallo";
            // CRC32 (IEEE) von "hallo"
            let mut crc: u32 = 0xFFFF_FFFF;
            for b in body {
                crc ^= *b as u32;
                for _ in 0..8 {
                    crc = if crc & 1 != 0 { (crc >> 1) ^ 0xEDB8_8320 } else { crc >> 1 };
                }
            }
            crc ^= 0xFFFF_FFFF;
            let csize = body.len() as u32;
            plain.extend_from_slice(&[0x50, 0x4b, 0x03, 0x04, 20, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
            plain.extend_from_slice(&crc.to_le_bytes());
            plain.extend_from_slice(&csize.to_le_bytes());
            plain.extend_from_slice(&csize.to_le_bytes());
            plain.extend_from_slice(&(name.len() as u16).to_le_bytes());
            plain.extend_from_slice(&0u16.to_le_bytes());
            plain.extend_from_slice(name);
            plain.extend_from_slice(body);
            let cd_off = plain.len() as u32;
            plain.extend_from_slice(&[0x50, 0x4b, 0x01, 0x02, 20, 0, 20, 0, 0, 0, 0, 0, 0, 0]);
            plain.extend_from_slice(&crc.to_le_bytes());
            plain.extend_from_slice(&csize.to_le_bytes());
            plain.extend_from_slice(&csize.to_le_bytes());
            plain.extend_from_slice(&(name.len() as u16).to_le_bytes());
            plain.extend_from_slice(&[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
            plain.extend_from_slice(&0u32.to_le_bytes());
            plain.extend_from_slice(name);
            let cd_size = plain.len() as u32 - cd_off;
            plain.extend_from_slice(&[0x50, 0x4b, 0x05, 0x06, 0, 0, 0, 0, 1, 0, 1, 0]);
            plain.extend_from_slice(&cd_size.to_le_bytes());
            plain.extend_from_slice(&cd_off.to_le_bytes());
            plain.extend_from_slice(&0u16.to_le_bytes());
        }
        let err = import_office(&plain, "archiv.zip").err().unwrap();
        assert!(err.contains("kein Writer-, Calc- oder Slides-Dokument"), "{err}");
    }

    #[test]
    fn xml_parser_and_zip_limits_do_not_panic_on_hostile_input() {
        // Abgeschnittene und unsinnige XML-Daten dürfen nur einen Fehler liefern.
        for bad in ["<a><b></a>", "<a attr=\"1>", "<<<>>>", "<?xml version=\"1.0\"?>", "<a>&unbekannt;</a>"] {
            let _ = ooxml::parse_xml(bad);
        }
        // Kaputte ZIP-Dateien an verschiedenen Stellen
        let base = concat!(env!("CARGO_MANIFEST_DIR"), "/../../testdata/");
        let docx = std::fs::read(format!("{base}import-basis.docx")).unwrap();
        for cut in [4usize, 30, 100, 1000, docx.len() / 2, docx.len() - 10] {
            let err = import_office(&docx[..cut], "kaputt.docx");
            assert!(err.is_err(), "Schnitt bei {cut} muss fehlschlagen");
        }
        // Einzelne Bytes verändern: entweder Fehler oder gültiges Ergebnis, nie Absturz.
        let mut flipped = 0;
        for i in (0..docx.len()).step_by(97) {
            let mut copy = docx.clone();
            copy[i] ^= 0xFF;
            let _ = import_office(&copy, "flip.docx");
            flipped += 1;
        }
        assert!(flipped > 10);
    }
}
