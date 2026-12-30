//! CSV import and export for Calc.
//!
//! Import reads UTF-8 (with or without BOM), UTF-16 (with BOM) and falls back
//! to Windows-1252 for 8-bit files, detects the delimiter (`;`, `,`, tab, `|`),
//! and supports RFC 4180 quoting (quoted fields, `""` escapes, line breaks in
//! fields). Export writes the active sheet with the delimiter and decimal mark
//! of the current interface language (German/Russian: `;`, English: `,`),
//! UTF-8 with BOM, and values instead of formulas.
//!
//! CSV stores no formatting, formulas or multiple sheets. Cells starting with
//! `=` stay formulas on import; dates, times and numbers are recognized and
//! dates/times get the matching number format. Limits keep crafted files from
//! freezing the app: at most `MAX_ROWS` rows, `MAX_COLS` columns,
//! `MAX_CELLS_PER_SHEET` filled cells and `CSV_MAX_FIELD_CHARS` characters per
//! cell. The import note names every truncation.

use crate::calc::{
    parse_datetime_literal, CellFormat, Engine, Sheet, Workbook, MAX_CELLS_PER_SHEET, MAX_COLS,
    MAX_ROWS,
};
use crate::i18n::Lang;

/// Maximum characters kept per cell (same limit as common spreadsheet apps).
pub const CSV_MAX_FIELD_CHARS: usize = 32_767;

pub const NOTE_IMPORTED: &str = "Übernommen: Werte und Texte aus der CSV-Datei.";
pub const NOTE_TOO_MANY_COLUMNS: &str = "Die CSV-Datei hat mehr als 256 Spalten; der Rest wurde nicht übernommen.";
pub const NOTE_TOO_MANY_ROWS: &str = "Die CSV-Datei hat mehr als 50.000 Zeilen; der Rest wurde nicht übernommen.";
pub const NOTE_TOO_MANY_CELLS: &str = "Die CSV-Datei hat mehr als 50.000 gefüllte Zellen; der Rest wurde nicht übernommen.";
pub const NOTE_FIELDS_TRIMMED: &str = "Sehr lange Zelltexte wurden nach 32.767 Zeichen gekürzt.";

/// True for file names with a `.csv` or `.tsv` suffix (case does not matter).
pub fn is_csv_name(name: &str) -> bool {
    let base = name.rsplit(['/', '\\']).next().unwrap_or(name);
    match base.rsplit_once('.') {
        Some((_, ext)) => {
            let ext = ext.to_ascii_lowercase();
            ext == "csv" || ext == "tsv"
        }
        None => false,
    }
}

/// Decode file bytes to text. UTF-16 BOMs and the UTF-8 BOM are removed; bytes
/// that are not valid UTF-8 are read as Windows-1252 (common for CSV files
/// exported by Excel on Windows).
fn decode_csv(data: &[u8]) -> String {
    if let Some(rest) = data.strip_prefix(&[0xFF, 0xFE]) {
        let units: Vec<u16> = rest.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
        return String::from_utf16_lossy(&units);
    }
    if let Some(rest) = data.strip_prefix(&[0xFE, 0xFF]) {
        let units: Vec<u16> = rest.chunks_exact(2).map(|c| u16::from_be_bytes([c[0], c[1]])).collect();
        return String::from_utf16_lossy(&units);
    }
    if let Some(rest) = data.strip_prefix(&[0xEF, 0xBB, 0xBF]) {
        return String::from_utf8_lossy(rest).into_owned();
    }
    match std::str::from_utf8(data) {
        Ok(s) => s.to_string(),
        Err(_) => data.iter().map(|&b| cp1252_char(b)).collect(),
    }
}

/// Windows-1252 byte to character for bytes above ASCII.
fn cp1252_char(b: u8) -> char {
    const HIGH: [char; 32] = [
        '\u{20AC}', '\u{0081}', '\u{201A}', '\u{0192}', '\u{201E}', '\u{2026}', '\u{2020}', '\u{2021}',
        '\u{02C6}', '\u{2030}', '\u{0160}', '\u{2039}', '\u{0152}', '\u{008D}', '\u{017D}', '\u{008F}',
        '\u{0090}', '\u{2018}', '\u{2019}', '\u{201C}', '\u{201D}', '\u{2022}', '\u{2013}', '\u{2014}',
        '\u{02DC}', '\u{2122}', '\u{0161}', '\u{203A}', '\u{0153}', '\u{009D}', '\u{017E}', '\u{0178}',
    ];
    if (0x80..=0x9F).contains(&b) {
        HIGH[(b - 0x80) as usize]
    } else {
        b as char
    }
}

/// Delimiters considered by the auto-detection, in tie-break order.
const DELIMITERS: [char; 4] = [';', ',', '\t', '|'];

/// Pick the delimiter that splits the first records most consistently.
/// Quoted fields may contain line breaks and delimiters; quotes are tracked
/// across the whole scan, so a quoted header with a line break works.
fn detect_delimiter(text: &str) -> char {
    let mut records: Vec<[usize; 4]> = Vec::new();
    let mut cur = [0usize; 4];
    let mut in_quotes = false;
    let mut has_content = false;
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '"' {
            if in_quotes && chars.peek() == Some(&'"') {
                chars.next();
            } else {
                in_quotes = !in_quotes;
            }
            has_content = true;
            continue;
        }
        if !in_quotes {
            if ch == '\r' || ch == '\n' {
                if ch == '\r' && chars.peek() == Some(&'\n') {
                    chars.next();
                }
                if has_content || cur.iter().any(|&n| n > 0) {
                    records.push(cur);
                    cur = [0; 4];
                    has_content = false;
                }
                if records.len() >= 20 {
                    break;
                }
                continue;
            }
            if let Some(i) = DELIMITERS.iter().position(|&d| d == ch) {
                cur[i] += 1;
                has_content = true;
                continue;
            }
        }
        if !ch.is_whitespace() {
            has_content = true;
        }
    }
    if records.len() < 20 && (has_content || cur.iter().any(|&n| n > 0)) {
        records.push(cur);
    }
    if records.is_empty() {
        return ',';
    }
    let mut best = (',', 0usize, 0usize);
    for (i, cand) in DELIMITERS.iter().enumerate() {
        let counts: Vec<usize> = records.iter().map(|r| r[i]).filter(|&n| n > 0).collect();
        if counts.is_empty() {
            continue;
        }
        // Most common count per record (mode) and how many records share it.
        let mut mode = 0usize;
        let mut mode_freq = 0usize;
        for &n in &counts {
            let freq = counts.iter().filter(|&&x| x == n).count();
            if freq > mode_freq || (freq == mode_freq && n > mode) {
                mode_freq = freq;
                mode = n;
            }
        }
        if (mode_freq, mode) > (best.1, best.2) {
            best = (*cand, mode_freq, mode);
        }
    }
    best.0
}

struct ParsedCsv {
    rows: Vec<Vec<String>>,
    truncated_rows: bool,
    truncated_cols: bool,
    truncated_fields: bool,
}

fn push_field(row: &mut Vec<String>, field: String, truncated_cols: &mut bool) {
    if row.len() < MAX_COLS as usize {
        row.push(field);
    } else if !field.is_empty() {
        *truncated_cols = true;
    }
}

fn finish_row(rows: &mut Vec<Vec<String>>, row: &mut Vec<String>, truncated_rows: &mut bool) {
    if row.iter().any(|f| !f.is_empty()) {
        if rows.len() >= MAX_ROWS as usize {
            *truncated_rows = true;
        } else {
            rows.push(std::mem::take(row));
        }
    }
    row.clear();
}

/// Parse CSV text with RFC 4180 quoting. Oversized records, columns and
/// fields are cut and reported through the `truncated_*` flags.
fn parse_csv(text: &str, delimiter: char) -> ParsedCsv {
    let mut rows: Vec<Vec<String>> = Vec::new();
    let mut row: Vec<String> = Vec::new();
    let mut field = String::new();
    let mut field_len = 0usize;
    let mut in_quotes = false;
    let mut at_field_start = true;
    let mut truncated_rows = false;
    let mut truncated_cols = false;
    let mut truncated_fields = false;

    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        if in_quotes {
            if ch == '"' {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    if field_len < CSV_MAX_FIELD_CHARS {
                        field.push('"');
                        field_len += 1;
                    } else {
                        truncated_fields = true;
                    }
                } else {
                    in_quotes = false;
                }
            } else if field_len < CSV_MAX_FIELD_CHARS {
                field.push(ch);
                field_len += 1;
            } else {
                truncated_fields = true;
            }
            continue;
        }
        if at_field_start && ch == '"' {
            in_quotes = true;
            at_field_start = false;
            continue;
        }
        at_field_start = false;
        if ch == delimiter {
            push_field(&mut row, std::mem::take(&mut field), &mut truncated_cols);
            field_len = 0;
            at_field_start = true;
            continue;
        }
        if ch == '\r' || ch == '\n' {
            if ch == '\r' && chars.peek() == Some(&'\n') {
                chars.next();
            }
            push_field(&mut row, std::mem::take(&mut field), &mut truncated_cols);
            field_len = 0;
            finish_row(&mut rows, &mut row, &mut truncated_rows);
            at_field_start = true;
            continue;
        }
        if field_len < CSV_MAX_FIELD_CHARS {
            field.push(ch);
            field_len += 1;
        } else {
            truncated_fields = true;
        }
    }
    if !row.is_empty() || !field.is_empty() || !at_field_start {
        push_field(&mut row, std::mem::take(&mut field), &mut truncated_cols);
        finish_row(&mut rows, &mut row, &mut truncated_rows);
    }
    ParsedCsv { rows, truncated_rows, truncated_cols, truncated_fields }
}

fn csv_base_name(name: &str) -> String {
    let base = name.rsplit(['/', '\\']).next().unwrap_or(name);
    let stem = match base.rsplit_once('.') {
        Some((s, _)) => s,
        None => base,
    }
    .trim();
    if stem.is_empty() {
        crate::i18n::t("Arbeitsmappe1")
    } else {
        stem.chars().take(80).collect()
    }
}

/// Import a CSV/TSV file into a one-sheet workbook. Returns the workbook and
/// a short German note for the toast (what was imported, what was cut).
pub fn import_csv(data: &[u8], name: &str) -> Result<(Workbook, String), String> {
    if data.len() > crate::MAX_FILE_BYTES {
        return Err(format!(
            "Die Datei ist zu groß. StrudelOffice öffnet Dateien bis {} MB.",
            crate::MAX_FILE_BYTES / (1024 * 1024)
        ));
    }
    if data.is_empty() {
        return Err("Die Datei ist leer.".to_string());
    }
    let text = decode_csv(data);
    if text.contains('\0') {
        return Err("Die Datei ist beschädigt oder keine gültige CSV-Tabelle.".to_string());
    }
    if text.trim().is_empty() {
        return Err("Die Datei ist leer.".to_string());
    }
    let delimiter = detect_delimiter(&text);
    let parsed = parse_csv(&text, delimiter);
    if parsed.rows.is_empty() {
        return Err("Die Datei enthält keine Daten.".to_string());
    }
    let mut wb = Workbook::default();
    wb.name = csv_base_name(name);
    wb.i18n_sample = None;
    wb.sheets = vec![Sheet::new(&crate::i18n::t("Tabelle1"))];
    wb.active = 0;
    let mut filled = 0usize;
    let mut truncated_cells = false;
    'rows: for (ri, row) in parsed.rows.iter().enumerate() {
        let r = ri as u32 + 1;
        for (ci, field) in row.iter().enumerate() {
            if field.is_empty() {
                continue;
            }
            if filled >= MAX_CELLS_PER_SHEET {
                truncated_cells = true;
                break 'rows;
            }
            let c = ci as u32 + 1;
            wb.set_input(0, r, c, field);
            filled += 1;
            if !field.starts_with('=') && !field.starts_with('\'') {
                if let Some((_, nf)) = parse_datetime_literal(field.trim()) {
                    wb.set_format(0, r, c, CellFormat { number: nf, ..Default::default() });
                }
            }
        }
    }
    let mut note = String::from(NOTE_IMPORTED);
    if parsed.truncated_cols {
        note.push(' ');
        note.push_str(NOTE_TOO_MANY_COLUMNS);
    }
    if parsed.truncated_rows {
        note.push(' ');
        note.push_str(NOTE_TOO_MANY_ROWS);
    }
    if truncated_cells {
        note.push(' ');
        note.push_str(NOTE_TOO_MANY_CELLS);
    }
    if parsed.truncated_fields {
        note.push(' ');
        note.push_str(NOTE_FIELDS_TRIMMED);
    }
    Ok((wb, note))
}

/// Delimiter used for export in the given interface language.
fn export_delimiter(lang: Lang) -> char {
    match lang {
        Lang::En => ',',
        _ => ';',
    }
}

fn push_escaped(out: &mut String, text: &str, delimiter: char) {
    let needs_quotes = text.contains(delimiter)
        || text.contains('"')
        || text.contains('\n')
        || text.contains('\r')
        || text.starts_with(char::is_whitespace)
        || text.ends_with(char::is_whitespace);
    if !needs_quotes {
        out.push_str(text);
        return;
    }
    out.push('"');
    for ch in text.chars() {
        if ch == '"' {
            out.push('"');
        }
        out.push(ch);
    }
    out.push('"');
}

/// Export the active sheet as CSV. Values are the displayed results (formulas
/// become values); the text starts with a UTF-8 BOM and uses CRLF line ends.
/// An empty sheet gives an empty string.
pub fn export_csv(wb: &Workbook) -> String {
    let sheet_idx = wb.sheet_index();
    let Some(sheet) = wb.sheets.get(sheet_idx) else {
        return String::new();
    };
    let (max_r, _) = wb.used_bounds(sheet_idx);
    if max_r == 0 {
        return String::new();
    }
    // Highest used column per row so sparse sheets do not scan all 256 columns.
    let mut row_max: std::collections::BTreeMap<u32, u32> = std::collections::BTreeMap::new();
    for (&(r, c), cell) in &sheet.cells {
        if !cell.input.trim().is_empty() && r >= 1 && r <= max_r && c >= 1 && c <= MAX_COLS {
            let e = row_max.entry(r).or_insert(0);
            if c > *e {
                *e = c;
            }
        }
    }
    let delimiter = export_delimiter(crate::i18n::current());
    let mut engine = Engine::new();
    let mut out = String::from('\u{feff}');
    for r in 1..=max_r {
        if let Some(&cols) = row_max.get(&r) {
            for c in 1..=cols {
                if c > 1 {
                    out.push(delimiter);
                }
                let has_cell = sheet.cells.contains_key(&(r, c));
                if has_cell {
                    let text = engine.display(wb, sheet_idx, r, c);
                    push_escaped(&mut out, &text, delimiter);
                }
            }
        }
        out.push_str("\r\n");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calc::{NumberFormat, Value};
    use crate::i18n::{set_current, Lang};

    fn with_lang<T>(lang: Lang, f: impl FnOnce() -> T) -> T {
        let prev = crate::i18n::current();
        set_current(lang);
        let result = f();
        set_current(prev);
        result
    }

    #[test]
    fn parses_quotes_newlines_and_detects_delimiter() {
        let text = "a;b;c\r\n1;\"x;y\";\"mit \"\"Zitat\"\"\"\r\n2;\"Zeile 1\nZeile 2\";\r\n";
        assert_eq!(detect_delimiter(text), ';');
        let parsed = parse_csv(text, ';');
        assert!(!parsed.truncated_rows && !parsed.truncated_cols && !parsed.truncated_fields);
        assert_eq!(parsed.rows.len(), 3);
        assert_eq!(parsed.rows[0], vec!["a", "b", "c"]);
        assert_eq!(parsed.rows[1], vec!["1", "x;y", "mit \"Zitat\""]);
        assert_eq!(parsed.rows[2], vec!["2", "Zeile 1\nZeile 2", ""]);

        assert_eq!(detect_delimiter("a,b,c\n1,2,3\n"), ',');
        assert_eq!(detect_delimiter("a\tb\tc\n1\t2\t3\n"), '\t');
        assert_eq!(detect_delimiter("a|b\n1|2\n"), '|');
        // Single column: no separator anywhere, comma is the fallback.
        assert_eq!(detect_delimiter("nur\nwerte\n"), ',');
        // Quoted commas do not win over the real semicolon separator.
        let mixed = "a;b\n\"1,2,3,4\";5\n";
        assert_eq!(detect_delimiter(mixed), ';');
    }

    #[test]
    fn imports_values_formulas_dates_and_latin1() {
        with_lang(Lang::De, || {
            let bytes = "Name;Betrag;Datum;Formel\nMüller;1.234,50;23.12.2026;=B2*2\n".as_bytes();
            let (mut wb, note) = import_csv(bytes, "umsatz.csv").unwrap();
            assert_eq!(wb.name, "umsatz");
            assert!(note.starts_with(NOTE_IMPORTED), "{note}");
            let sh = &wb.sheets[0];
            assert_eq!(sh.input(2, 1), "Müller");
            assert_eq!(sh.input(2, 2), "1.234,50");
            assert_eq!(sh.input(2, 4), "=B2*2");
            assert_eq!(sh.format(2, 3).number, NumberFormat::Date);
            let mut engine = Engine::new();
            assert_eq!(engine.cell_value(&wb, 0, 2, 2).unwrap(), Value::Number(1234.5));
            assert_eq!(engine.display(&wb, 0, 2, 4), "2469");
            assert_eq!(engine.display(&wb, 0, 2, 3), "23.12.2026");

            // Windows-1252 fallback (not valid UTF-8).
            let latin1 = b"Gr\xfc\xdfe;Preis\n";
            let (wb2, _) = import_csv(latin1, "gruesse.csv").unwrap();
            assert_eq!(wb2.sheets[0].input(1, 1), "Grüße");

            // UTF-8 BOM and UTF-16 BOM are removed.
            let mut bom = vec![0xEF, 0xBB, 0xBF];
            bom.extend_from_slice(b"a;b\n1;2\n");
            let (wb3, _) = import_csv(&bom, "bom.csv").unwrap();
            assert_eq!(wb3.sheets[0].input(1, 1), "a");
            let mut utf16 = vec![0xFF, 0xFE];
            for u in "x;y\n1;2\n".encode_utf16() {
                utf16.extend_from_slice(&u.to_le_bytes());
            }
            let (wb4, _) = import_csv(&utf16, "utf16.csv").unwrap();
            assert_eq!(wb4.sheets[0].input(2, 2), "2");
        });
    }

    #[test]
    fn exports_with_quotes_and_round_trips() {
        with_lang(Lang::De, || {
            let mut wb = Workbook::default();
            wb.set_input(0, 1, 1, "Text; mit \"Zitat\"\nund Zeile");
            wb.set_input(0, 1, 2, "1234,5");
            wb.set_input(0, 1, 3, "=B1*3");
            wb.set_input(0, 1, 4, "23.12.2026");
            wb.set_format(0, 1, 4, CellFormat { number: NumberFormat::Date, ..Default::default() });
            let csv = export_csv(&wb);
            assert!(csv.starts_with('\u{feff}'));
            assert!(csv.contains("\"Text; mit \"\"Zitat\"\"\nund Zeile\";"));
            assert!(csv.contains(";3703,5;23.12.2026\r\n"), "{csv:?}");

            let (back, _) = import_csv(csv.as_bytes(), "roundtrip.csv").unwrap();
            let mut e1 = Engine::new();
            let mut e2 = Engine::new();
            for c in 1..=4 {
                assert_eq!(e1.display(&wb, 0, 1, c), e2.display(&back, 0, 1, c), "column {c}");
            }
            assert_eq!(back.sheets[0].format(1, 4).number, NumberFormat::Date);
        });
    }

    #[test]
    fn export_uses_english_conventions_and_handles_empty_sheets() {
        with_lang(Lang::En, || {
            let mut wb = Workbook::default();
            wb.set_input(0, 1, 1, "Hello");
            wb.set_input(0, 1, 2, "1234.5");
            let csv = export_csv(&wb);
            assert!(csv.contains("Hello,1234.5\r\n"), "{csv:?}");
            let empty = Workbook::default();
            assert_eq!(export_csv(&empty), "");
        });
    }

    #[test]
    fn import_enforces_limits_and_reports_truncation() {
        with_lang(Lang::De, || {
            // More than 256 columns.
            let mut wide = String::new();
            for i in 0..260 {
                if i > 0 {
                    wide.push(';');
                }
                wide.push('x');
            }
            wide.push('\n');
            let (_, note) = import_csv(wide.as_bytes(), "breit.csv").unwrap();
            assert!(note.contains(NOTE_TOO_MANY_COLUMNS), "{note}");

            // Too many filled cells (two columns, 25,001 rows).
            let mut many = String::new();
            for _ in 0..25_001 {
                many.push_str("a;b\n");
            }
            let (wb, note) = import_csv(many.as_bytes(), "viele.csv").unwrap();
            let filled: usize = wb.sheets[0].cells.values().filter(|c| !c.input.is_empty()).count();
            assert_eq!(filled, MAX_CELLS_PER_SHEET);
            assert!(note.contains(NOTE_TOO_MANY_CELLS), "{note}");
            assert!(!note.contains(NOTE_TOO_MANY_ROWS), "{note}");

            // More than 50,000 rows.
            let many_rows = "x\n".repeat(MAX_ROWS as usize + 5);
            let (wb2, note2) = import_csv(many_rows.as_bytes(), "zeilen.csv").unwrap();
            assert_eq!(wb2.sheets[0].cells.len(), MAX_ROWS as usize);
            assert!(note2.contains(NOTE_TOO_MANY_ROWS), "{note2}");

            // Very long cell text is cut at the limit.
            let long = format!("{}\n", "a".repeat(CSV_MAX_FIELD_CHARS + 100));
            let (wb3, note3) = import_csv(long.as_bytes(), "lang.csv").unwrap();
            assert_eq!(wb3.sheets[0].input(1, 1).chars().count(), CSV_MAX_FIELD_CHARS);
            assert!(note3.contains(NOTE_FIELDS_TRIMMED), "{note3}");
        });
    }

    #[test]
    fn rejects_empty_binary_and_detects_names() {
        assert!(import_csv(b"", "leer.csv").unwrap_err().contains("leer"));
        assert!(import_csv(b"  \n\t", "leer.csv").unwrap_err().contains("leer"));
        assert!(import_csv(b"a\0b\n", "bin.csv").unwrap_err().contains("beschädigt"));
        assert!(import_csv(b",\n,\n", "leer.csv").unwrap_err().contains("keine Daten"));
        assert!(is_csv_name("Tabelle.CSV"));
        assert!(is_csv_name("C:\\temp\\daten.tsv"));
        assert!(!is_csv_name("daten.xlsx"));
        assert!(!is_csv_name("csv"));
    }
}
