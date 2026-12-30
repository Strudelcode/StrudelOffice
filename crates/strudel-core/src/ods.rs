//! OpenDocument Spreadsheet (.ods) import and export for Calc.
//!
//! Export writes an ODF 1.2 package with `mimetype`, `content.xml`,
//! `styles.xml`, `meta.xml`, `settings.xml` and `META-INF/manifest.xml`.
//! Cells, formulas (OpenFormula), number formats, styles, column widths, row
//! heights, merged cells, hidden sheets and the active sheet are preserved.
//! Charts, shapes, conditional formatting, data validation, pivot links and
//! print areas are not part of the ODS export; `export_notes` reports them.
//!
//! Import reads ODF packages produced by other programs as well as by
//! StrudelOffice, maps formulas back to the internal notation and records
//! features that were not imported in `Sheet::unsupported`.

use crate::calc::{
    self, Cell, CellFormat, Engine, HAlign, NumberFormat, Sheet, Value, Workbook, DEFAULT_COL_WIDTH,
    DEFAULT_ROW_HEIGHT, MAX_CELLS_PER_SHEET, MAX_CELLS_PER_WORKBOOK, MAX_COLS, MAX_MERGES_PER_SHEET, MAX_ROWS,
    MAX_SHEETS,
};
use crate::ooxml::{self, XEl, XNode, Zip, ZipWriter};
use crate::safety;
use std::collections::{BTreeSet, HashMap, HashSet};

pub const MIME_ODS: &str = "application/vnd.oasis.opendocument.spreadsheet";

const MSG_NO_SPREADSHEET: &str = "Die Datei enthält keine Calc-Tabelle (content.xml fehlt).";
const MSG_NO_SHEETS: &str = "Die Arbeitsmappe enthält keine lesbaren Blätter.";

const XML_HEAD: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n";

const NS_DECLS: &str = concat!(
    "xmlns:office=\"urn:oasis:names:tc:opendocument:xmlns:office:1.0\" ",
    "xmlns:style=\"urn:oasis:names:tc:opendocument:xmlns:style:1.0\" ",
    "xmlns:text=\"urn:oasis:names:tc:opendocument:xmlns:text:1.0\" ",
    "xmlns:table=\"urn:oasis:names:tc:opendocument:xmlns:table:1.0\" ",
    "xmlns:draw=\"urn:oasis:names:tc:opendocument:xmlns:drawing:1.0\" ",
    "xmlns:fo=\"urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0\" ",
    "xmlns:xlink=\"http://www.w3.org/1999/xlink\" ",
    "xmlns:number=\"urn:oasis:names:tc:opendocument:xmlns:datastyle:1.0\" ",
    "xmlns:svg=\"urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0\" ",
    "xmlns:of=\"urn:oasis:names:tc:opendocument:xmlns:of:1.2\""
);

const NUMBER_STYLES: &str = concat!(
    "<number:number-style style:name=\"N1\"><number:number number:decimal-places=\"0\" number:min-integer-digits=\"1\" number:grouping=\"true\"/></number:number-style>",
    "<number:number-style style:name=\"N2\"><number:number number:decimal-places=\"2\" number:min-integer-digits=\"1\" number:grouping=\"true\"/></number:number-style>",
    "<number:percentage-style style:name=\"N3\"><number:number number:decimal-places=\"0\" number:min-integer-digits=\"1\" number:grouping=\"true\"/><text>%</text></number:percentage-style>",
    "<number:currency-style style:name=\"N4\"><number:number number:decimal-places=\"2\" number:min-integer-digits=\"1\" number:grouping=\"true\"/><text> </text><number:currency-symbol number:language=\"de\" number:country=\"DE\">€</number:currency-symbol></number:currency-style>",
    "<number:date-style style:name=\"N5\"><number:day number:style=\"long\"/><text>.</text><number:month number:style=\"long\"/><text>.</text><number:year number:style=\"long\"/></number:date-style>",
    "<number:date-style style:name=\"N6\"><number:day number:style=\"long\"/><text>.</text><number:month number:style=\"long\"/><text>.</text><number:year number:style=\"long\"/><text> </text><number:hours number:style=\"long\"/><text>:</text><number:minutes number:style=\"long\"/></number:date-style>",
    "<number:time-style style:name=\"N7\"><number:hours number:style=\"long\"/><text>:</text><number:minutes number:style=\"long\"/></number:time-style>"
);

// ---------------------------------------------------------------------------
// Small helpers
// ---------------------------------------------------------------------------

fn num_plain(v: f64) -> String {
    if !v.is_finite() || v == 0.0 {
        return "0".to_string();
    }
    if v.fract() == 0.0 && v.abs() < 1e15 {
        return format!("{:.0}", v);
    }
    let s = format!("{}", v);
    if s.contains('e') || s.contains('E') {
        let up = s.to_uppercase();
        if let Some(pos) = up.find('E') {
            let exp = up[pos + 1..].trim_start_matches('+');
            return format!("{}E{}", &up[..pos], exp);
        }
        return up;
    }
    s
}

fn trim_num(v: f32) -> String {
    let s = format!("{:.2}", v);
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s.is_empty() || s == "-" {
        "0".to_string()
    } else {
        s.to_string()
    }
}

fn cm(px: f32) -> String {
    let v = px as f64 * 2.54 / 96.0;
    let s = format!("{:.4}", v);
    format!("{}cm", s.trim_end_matches('0').trim_end_matches('.'))
}

fn parse_length(s: &str) -> Option<f64> {
    let t = s.trim();
    if t.is_empty() {
        return None;
    }
    let split = t
        .char_indices()
        .find(|(_, c)| !(c.is_ascii_digit() || *c == '.' || *c == '-' || *c == '+' || *c == ','))
        .map(|(i, _)| i)
        .unwrap_or(t.len());
    let (num, unit) = t.split_at(split);
    let num: f64 = num.trim().replace(',', ".").parse().ok()?;
    if !num.is_finite() {
        return None;
    }
    let factor = match unit.trim().to_ascii_lowercase().as_str() {
        "cm" => 96.0 / 2.54,
        "mm" => 96.0 / 25.4,
        "in" => 96.0,
        "pt" => 96.0 / 72.0,
        "pc" => 16.0,
        "px" | "" => 1.0,
        _ => return None,
    };
    Some(num * factor)
}

fn length_px(s: &str) -> Option<f32> {
    parse_length(s).map(|v| v as f32).filter(|v| v.is_finite())
}

fn font_size_pt(s: &str) -> Option<f32> {
    let px = parse_length(s)?;
    let pt = px * 72.0 / 96.0;
    if pt.is_finite() && pt > 0.0 {
        Some(pt as f32)
    } else {
        None
    }
}

fn attr_repeat(el: &XEl, name: &str) -> u64 {
    el.attr(name)
        .and_then(|v| v.trim().parse::<u64>().ok())
        .unwrap_or(1)
        .clamp(1, 1_048_576)
}

/// ODF text content: consecutive spaces, leading/trailing spaces, tabs and
/// line breaks must be encoded as elements to survive XML whitespace handling.
fn ods_inline(line: &str) -> String {
    let chars: Vec<char> = line.chars().collect();
    let mut out = String::new();
    let mut i = 0usize;
    while i < chars.len() {
        let c = chars[i];
        if c == ' ' {
            let start = i;
            while i < chars.len() && chars[i] == ' ' {
                i += 1;
            }
            let count = i - start;
            if start == 0 || i == chars.len() || count > 1 {
                if count == 1 {
                    out.push_str("<text:s/>");
                } else {
                    out.push_str(&format!("<text:s text:c=\"{}\"/>", count));
                }
            } else {
                out.push(' ');
            }
        } else if c == '\t' {
            out.push_str("<text:tab/>");
            i += 1;
        } else {
            let mut buf = [0u8; 4];
            out.push_str(&ooxml::xesc(c.encode_utf8(&mut buf)));
            i += 1;
        }
    }
    out
}

fn ods_paragraphs(s: &str) -> String {
    if s.is_empty() {
        return String::new();
    }
    let mut out = String::new();
    for line in s.split('\n') {
        out.push_str("<text:p>");
        out.push_str(&ods_inline(line));
        out.push_str("</text:p>");
    }
    out
}

fn extract_inline(el: &XEl, out: &mut String, depth: u8) {
    if depth > 32 {
        return;
    }
    for k in &el.kids {
        match k {
            XNode::Text(t) => out.push_str(t),
            XNode::El(e) => match e.name.as_str() {
                "s" => {
                    let n = e.attr("c").and_then(|v| v.trim().parse::<usize>().ok()).unwrap_or(1).clamp(1, 1024);
                    for _ in 0..n {
                        out.push(' ');
                    }
                }
                "tab" => out.push('\t'),
                "line-break" => out.push('\n'),
                "annotation" => {}
                _ => extract_inline(e, out, depth + 1),
            },
        }
    }
}

fn cell_text(el: &XEl) -> String {
    let mut paras = Vec::new();
    for p in el.kids_named("p") {
        let mut s = String::new();
        extract_inline(p, &mut s, 0);
        paras.push(s);
    }
    paras.join("\n")
}

fn clean_sheet_name(name: &str, fallback: usize) -> String {
    let filtered: String = name
        .chars()
        .filter(|c| !matches!(c, '[' | ']' | ':' | '*' | '?' | '/' | '\\') && !c.is_control())
        .collect();
    let trimmed = filtered.trim().trim_matches('\'').trim();
    let base = if trimmed.is_empty() { format!("Tabelle{fallback}") } else { trimmed.to_string() };
    base.chars().take(31).collect::<String>().trim().to_string()
}

fn unique_name(existing: &[String], wanted: String) -> String {
    if !existing.iter().any(|n| n.eq_ignore_ascii_case(&wanted)) {
        return wanted;
    }
    for n in 2..=9999 {
        let suffix = format!(" ({})", n);
        let keep = 31usize.saturating_sub(suffix.chars().count());
        let base: String = wanted.chars().take(keep).collect();
        let cand = format!("{}{}", base.trim_end(), suffix);
        if !existing.iter().any(|x| x.eq_ignore_ascii_case(&cand)) {
            return cand;
        }
    }
    wanted
}

// ---------------------------------------------------------------------------
// Export
// ---------------------------------------------------------------------------

fn number_style_name(fmt: NumberFormat) -> Option<&'static str> {
    match fmt {
        NumberFormat::General => None,
        NumberFormat::Integer => Some("N1"),
        NumberFormat::Decimal2 => Some("N2"),
        NumberFormat::Percent => Some("N3"),
        NumberFormat::Currency => Some("N4"),
        NumberFormat::Date => Some("N5"),
        NumberFormat::DateTime => Some("N6"),
        NumberFormat::Time => Some("N7"),
    }
}

#[derive(Default)]
struct OdsStyles {
    cell_map: HashMap<String, String>,
    cell_defs: Vec<String>,
    col_map: HashMap<u32, String>,
    col_defs: Vec<String>,
    row_map: HashMap<u32, String>,
    row_defs: Vec<String>,
    fonts: BTreeSet<String>,
    hidden_table_style: bool,
}

impl OdsStyles {
    fn new() -> Self {
        let mut s = Self::default();
        let default_key = (DEFAULT_COL_WIDTH * 10.0).round() as u32;
        s.col_map.insert(default_key, "co1".to_string());
        s.col_defs.push(format!(
            "<style:style style:name=\"co1\" style:family=\"table-column\"><style:table-column-properties style:column-width=\"{}\"/></style:style>",
            cm(DEFAULT_COL_WIDTH)
        ));
        s
    }

    fn cell_style(&mut self, f: &CellFormat) -> Option<String> {
        if f.is_default() {
            return None;
        }
        let key = format!("{:?}", f);
        if let Some(name) = self.cell_map.get(&key) {
            return Some(name.clone());
        }
        let name = format!("ce{}", self.cell_map.len() + 1);
        let mut attrs = String::new();
        if let Some(ds) = number_style_name(f.number) {
            attrs.push_str(&format!(" style:data-style-name=\"{}\"", ds));
        }
        let mut def = format!("<style:style style:name=\"{}\" style:family=\"table-cell\"{}>", name, attrs);
        let mut cp = String::new();
        if let Some(fill) = f.fill.as_deref().and_then(safety::hex_color) {
            cp.push_str(&format!(" fo:background-color=\"{}\"", fill));
        }
        if f.border {
            cp.push_str(" fo:border=\"0.5pt solid #000000\"");
        }
        if f.wrap {
            cp.push_str(" fo:wrap-option=\"wrap\"");
        }
        if !cp.is_empty() {
            def.push_str(&format!("<style:table-cell-properties{}/>", cp));
        }
        if f.align != HAlign::General {
            let a = match f.align {
                HAlign::Left => "start",
                HAlign::Center => "center",
                HAlign::Right => "end",
                HAlign::General => "start",
            };
            def.push_str(&format!("<style:paragraph-properties fo:text-align=\"{}\"/>", a));
        }
        let mut tp = String::new();
        if let Some(font) = &f.font {
            let font = font.trim();
            if !font.is_empty() {
                self.fonts.insert(font.to_string());
                tp.push_str(&format!(" style:font-name=\"{}\"", ooxml::xesc(font)));
            }
        }
        if let Some(sz) = f.font_size {
            if sz.is_finite() && sz > 0.0 {
                tp.push_str(&format!(" fo:font-size=\"{}pt\"", trim_num(sz)));
            }
        }
        if f.bold {
            tp.push_str(" fo:font-weight=\"bold\"");
        }
        if f.italic {
            tp.push_str(" fo:font-style=\"italic\"");
        }
        if f.underline {
            tp.push_str(" style:text-underline-style=\"solid\"");
        }
        if let Some(color) = f.color.as_deref().and_then(safety::hex_color) {
            tp.push_str(&format!(" fo:color=\"{}\"", color));
        }
        if !tp.is_empty() {
            def.push_str(&format!("<style:text-properties{}/>", tp));
        }
        def.push_str("</style:style>");
        self.cell_defs.push(def);
        self.cell_map.insert(key, name.clone());
        Some(name)
    }

    fn col_style(&mut self, width_px: f32) -> String {
        let w = width_px.clamp(24.0, 600.0);
        let key = (w * 10.0).round() as u32;
        if key == (DEFAULT_COL_WIDTH * 10.0).round() as u32 {
            return "co1".to_string();
        }
        if let Some(name) = self.col_map.get(&key) {
            return name.clone();
        }
        let name = format!("co{}", self.col_map.len() + 1);
        self.col_defs.push(format!(
            "<style:style style:name=\"{}\" style:family=\"table-column\"><style:table-column-properties style:column-width=\"{}\"/></style:style>",
            name,
            cm(w)
        ));
        self.col_map.insert(key, name.clone());
        name
    }

    fn row_style(&mut self, height_px: f32) -> String {
        let h = height_px.clamp(12.0, 400.0);
        let key = (h * 10.0).round() as u32;
        if let Some(name) = self.row_map.get(&key) {
            return name.clone();
        }
        let name = format!("ro{}", self.row_defs.len() + 1);
        self.row_defs.push(format!(
            "<style:style style:name=\"{}\" style:family=\"table-row\"><style:table-row-properties style:row-height=\"{}\" style:use-optimal-row-height=\"false\"/></style:style>",
            name,
            cm(h)
        ));
        self.row_map.insert(key, name.clone());
        name
    }
}

fn date_iso(v: f64) -> Option<String> {
    let (y, m, d) = calc::date_parts(v)?;
    if !(1..=9999).contains(&y) {
        return None;
    }
    Some(format!("{:04}-{:02}-{:02}", y, m, d))
}

fn datetime_iso(v: f64) -> Option<String> {
    let date = date_iso(v)?;
    let (h, mi, s) = calc::time_parts(v);
    Some(format!("{}T{:02}:{:02}:{:02}", date, h, mi, s))
}

fn time_duration(frac: f64) -> String {
    let (h, m, s) = calc::time_parts(frac.rem_euclid(1.0));
    format!("PT{:02}H{:02}M{:02}S", h, m, s)
}

fn float_attrs(v: f64, attrs: &mut String) {
    attrs.push_str(&format!(" office:value-type=\"float\" office:value=\"{}\"", num_plain(v)));
}

fn numeric_text(input: &str, value: f64) -> String {
    let t = input.trim();
    if let Ok(parsed) = t.parse::<f64>() {
        if parsed == value && parsed.is_finite() && t == num_plain(parsed) {
            return t.to_string();
        }
    }
    num_plain(value)
}

fn value_attrs_for_number(
    n: f64,
    format: NumberFormat,
    input: Option<&str>,
    attrs: &mut String,
) {
    let plain = |v: f64| match input {
        Some(i) => numeric_text(i, v),
        None => num_plain(v),
    };
    match format {
        NumberFormat::Date => {
            if let Some(d) = date_iso(n) {
                attrs.push_str(&format!(" office:value-type=\"date\" office:date-value=\"{}\"", d));
            } else {
                float_attrs(n, attrs);
            }
        }
        NumberFormat::DateTime => {
            if let Some(d) = datetime_iso(n) {
                attrs.push_str(&format!(" office:value-type=\"date\" office:date-value=\"{}\"", d));
            } else {
                float_attrs(n, attrs);
            }
        }
        NumberFormat::Time => {
            attrs.push_str(&format!(
                " office:value-type=\"time\" office:time-value=\"{}\"",
                time_duration(n)
            ));
        }
        NumberFormat::Percent => {
            attrs.push_str(&format!(" office:value-type=\"percentage\" office:value=\"{}\"", plain(n)));
        }
        NumberFormat::Currency => {
            attrs.push_str(&format!(
                " office:value-type=\"currency\" office:value=\"{}\" office:currency=\"EUR\"",
                plain(n)
            ));
        }
        _ => float_attrs(n, attrs),
    }
}

fn cell_export_xml(
    cell: &Cell,
    wb: &Workbook,
    si: usize,
    r: u32,
    c: u32,
    engine: &mut Engine,
    styles: &mut OdsStyles,
    spans: Option<(u32, u32)>,
) -> String {
    let mut open = String::from("<table:table-cell");
    if let Some(st) = styles.cell_style(&cell.format) {
        open.push_str(&format!(" table:style-name=\"{}\"", st));
    }
    if let Some((cs, rs)) = spans {
        if cs > 1 {
            open.push_str(&format!(" table:number-columns-spanned=\"{}\"", cs));
        }
        if rs > 1 {
            open.push_str(&format!(" table:number-rows-spanned=\"{}\"", rs));
        }
    }
    let is_formula = cell
        .input
        .trim()
        .strip_prefix('=')
        .map(str::trim)
        .map(|s| !s.is_empty())
        .unwrap_or(false);
    if is_formula {
        open.push_str(&format!(
            " table:formula=\"{}\"",
            ooxml::xesc(&to_openformula(&cell.input))
        ));
    }
    let value = engine.cell_value(wb, si, r, c);
    let mut attrs = String::new();
    let mut text = String::new();
    let mut text_override: Option<String> = None;
    match &value {
        Ok(Value::Empty) => {
            if is_formula {
                attrs.push_str(" office:value-type=\"string\"");
            }
        }
        Ok(Value::Number(n)) => {
            let input = if is_formula { None } else { Some(cell.input.as_str()) };
            value_attrs_for_number(*n, cell.format.number, input, &mut attrs);
        }
        Ok(Value::Bool(b)) => {
            attrs.push_str(&format!(
                " office:value-type=\"boolean\" office:boolean-value=\"{}\"",
                if *b { "true" } else { "false" }
            ));
        }
        Ok(Value::Text(t)) => {
            attrs.push_str(" office:value-type=\"string\"");
            if is_formula {
                text = t.clone();
            } else {
                text_override = Some(cell.input.clone());
            }
        }
        Err(_) => {
            attrs.push_str(" office:value-type=\"string\"");
            text = engine.display(wb, si, r, c);
        }
    }
    if let Some(t) = text_override {
        text = t;
    } else if !matches!(value, Ok(Value::Empty)) && text.is_empty() {
        text = engine.display(wb, si, r, c);
    }
    if attrs.is_empty() && text.is_empty() {
        open.push_str("/>");
        return open;
    }
    open.push_str(&attrs);
    open.push('>');
    open.push_str(&ods_paragraphs(&text));
    open.push_str("</table:table-cell>");
    open
}

fn gap_cells(count: u32) -> String {
    if count == 0 {
        return String::new();
    }
    if count == 1 {
        "<table:table-cell/>".to_string()
    } else {
        format!("<table:table-cell table:number-columns-repeated=\"{}\"/>", count)
    }
}

fn table_xml(
    sheet: &Sheet,
    si: usize,
    name: &str,
    wb: &Workbook,
    styles: &mut OdsStyles,
    engine: &mut Engine,
) -> String {
    let mut xml = format!("<table:table table:name=\"{}\"", ooxml::xesc(name));
    if sheet.hidden {
        styles.hidden_table_style = true;
        xml.push_str(" table:style-name=\"ta1\"");
    }
    xml.push('>');

    // Limits for export.
    let mut max_col = 0u32;
    let mut max_row = 0u32;
    for &(r, c) in sheet.cells.keys() {
        if r >= 1 && r <= MAX_ROWS && c >= 1 && c <= MAX_COLS {
            max_col = max_col.max(c);
            max_row = max_row.max(r);
        }
    }
    let mut valid_merges: Vec<[u32; 4]> = Vec::new();
    for m in &sheet.merges {
        let (r1, c1) = (m[0], m[1]);
        let r2 = m[2].min(MAX_ROWS);
        let c2 = m[3].min(MAX_COLS);
        if r1 >= 1 && c1 >= 1 && r1 <= r2 && c1 <= c2 && valid_merges.len() < MAX_MERGES_PER_SHEET {
            valid_merges.push([r1, c1, r2, c2]);
            max_col = max_col.max(c2);
            max_row = max_row.max(r2);
        }
    }
    let max_col = max_col.max(1);
    let _ = max_row;

    // Columns with run-length encoded styles.
    let mut runs: Vec<(String, u32)> = Vec::new();
    for c in 1..=max_col {
        let w = sheet.col_widths.get(&c).copied().unwrap_or(DEFAULT_COL_WIDTH);
        let st = if (w - DEFAULT_COL_WIDTH).abs() > 0.5 {
            styles.col_style(w)
        } else {
            "co1".to_string()
        };
        if let Some(last) = runs.last_mut() {
            if last.0 == st {
                last.1 += 1;
                continue;
            }
        }
        runs.push((st, 1));
    }
    for (st, count) in runs {
        xml.push_str(&format!("<table:table-column table:style-name=\"{}\"", st));
        if count > 1 {
            xml.push_str(&format!(" table:number-columns-repeated=\"{}\"", count));
        }
        xml.push_str("/>");
    }

    // Merge lookup: row -> (column -> Some((colspan, rowspan)) for top-left,
    // None for covered cells). Bounded so a pathological merge cannot create
    // millions of elements.
    let mut merge_cells: HashMap<u32, Vec<(u32, Option<(u32, u32)>)>> = HashMap::new();
    let mut cover_budget: u64 = 500_000;
    for m in &valid_merges {
        let (r1, c1, r2, c2) = (m[0], m[1], m[2], m[3]);
        let area = (r2 - r1 + 1) as u64 * (c2 - c1 + 1) as u64;
        if area > 100_000 || area > cover_budget {
            continue;
        }
        cover_budget -= area;
        for r in r1..=r2 {
            let entry = merge_cells.entry(r).or_default();
            for c in c1..=c2 {
                if r == r1 && c == c1 {
                    entry.push((c, Some((c2 - c1 + 1, r2 - r1 + 1))));
                } else {
                    entry.push((c, None));
                }
            }
        }
    }
    for entry in merge_cells.values_mut() {
        entry.sort_by_key(|(c, _)| *c);
    }

    let mut rows: BTreeSet<u32> = BTreeSet::new();
    for &(r, c) in sheet.cells.keys() {
        if r >= 1 && r <= MAX_ROWS && c >= 1 && c <= MAX_COLS {
            rows.insert(r);
        }
    }
    for &r in sheet.row_heights.keys() {
        if r >= 1 && r <= MAX_ROWS {
            let h = sheet.row_heights.get(&r).copied().unwrap_or(DEFAULT_ROW_HEIGHT);
            if (h - DEFAULT_ROW_HEIGHT).abs() > 0.5 {
                rows.insert(r);
            }
        }
    }
    rows.extend(merge_cells.keys().copied().filter(|r| *r >= 1 && *r <= MAX_ROWS));
    if rows.is_empty() {
        rows.insert(1);
    }

    let mut prev_row = 0u32;
    for r in rows {
        if r > MAX_ROWS {
            break;
        }
        if r > prev_row + 1 {
            let gap = r - prev_row - 1;
            if gap == 1 {
                xml.push_str("<table:table-row><table:table-cell/></table:table-row>");
            } else {
                xml.push_str(&format!(
                    "<table:table-row table:number-rows-repeated=\"{}\"><table:table-cell/></table:table-row>",
                    gap
                ));
            }
        }
        prev_row = r;
        xml.push_str("<table:table-row");
        if let Some(&h) = sheet.row_heights.get(&r) {
            if (h - DEFAULT_ROW_HEIGHT).abs() > 0.5 {
                let st = styles.row_style(h);
                xml.push_str(&format!(" table:style-name=\"{}\"", st));
            }
        }
        xml.push('>');

        let mut positions: BTreeSet<u32> = BTreeSet::new();
        for &(rr, c) in sheet.cells.keys() {
            if rr == r && c >= 1 && c <= MAX_COLS {
                positions.insert(c);
            }
        }
        let mut merge_col: HashMap<u32, Option<(u32, u32)>> = HashMap::new();
        if let Some(list) = merge_cells.get(&r) {
            for (c, span) in list {
                positions.insert(*c);
                merge_col.insert(*c, *span);
            }
        }
        if positions.is_empty() {
            xml.push_str("<table:table-cell/>");
        } else {
            let mut cursor = 1u32;
            for c in positions {
                if c > max_col {
                    continue;
                }
                if c > cursor {
                    xml.push_str(&gap_cells(c - cursor));
                    cursor = c;
                }
                if let Some(span) = merge_col.get(&c) {
                    if let Some((cs, rs)) = span {
                        let cell = sheet.cells.get(&(r, c));
                        if let Some(cell) = cell {
                            xml.push_str(&cell_export_xml(cell, wb, si, r, c, engine, styles, Some((*cs, *rs))));
                        } else {
                            let mut open = String::from("<table:table-cell");
                            if *cs > 1 {
                                open.push_str(&format!(" table:number-columns-spanned=\"{}\"", cs));
                            }
                            if *rs > 1 {
                                open.push_str(&format!(" table:number-rows-spanned=\"{}\"", rs));
                            }
                            open.push_str("/>");
                            xml.push_str(&open);
                        }
                    } else {
                        xml.push_str("<table:covered-table-cell/>");
                    }
                } else if let Some(cell) = sheet.cells.get(&(r, c)) {
                    xml.push_str(&cell_export_xml(cell, wb, si, r, c, engine, styles, None));
                } else {
                    xml.push_str("<table:table-cell/>");
                }
                cursor = c + 1;
            }
        }
        xml.push_str("</table:table-row>");
    }
    xml.push_str("</table:table>");
    xml
}

/// Build an ODF 1.2 spreadsheet package from a Calc workbook.
pub fn export_ods(wb: &Workbook) -> Vec<u8> {
    let fallback = vec![Sheet::new("Tabelle1")];
    let sheets: &[Sheet] = if wb.sheets.is_empty() { &fallback } else { &wb.sheets };
    let mut names: Vec<String> = Vec::new();
    for (i, sh) in sheets.iter().enumerate() {
        let cleaned = clean_sheet_name(&sh.name, i + 1);
        let unique = unique_name(&names, cleaned);
        names.push(unique);
    }
    let mut engine = Engine::new();
    let mut styles = OdsStyles::new();
    let mut tables_xml = String::new();
    for (si, sh) in sheets.iter().enumerate() {
        tables_xml.push_str(&table_xml(sh, si, &names[si], wb, &mut styles, &mut engine));
    }
    let active_idx = wb.active.min(names.len().saturating_sub(1));
    let active = names.get(active_idx).cloned().unwrap_or_else(|| "Tabelle1".to_string());

    let mut font_decls = String::new();
    if !styles.fonts.is_empty() {
        font_decls.push_str("<office:font-face-decls>");
        for font in &styles.fonts {
            font_decls.push_str(&format!(
                "<style:font-face style:name=\"{}\" svg:font-family=\"{}\"/>",
                ooxml::xesc(font),
                ooxml::xesc(font)
            ));
        }
        font_decls.push_str("</office:font-face-decls>");
    }
    let mut auto = String::from("<office:automatic-styles>");
    auto.push_str(NUMBER_STYLES);
    for d in &styles.col_defs {
        auto.push_str(d);
    }
    for d in &styles.row_defs {
        auto.push_str(d);
    }
    for d in &styles.cell_defs {
        auto.push_str(d);
    }
    if styles.hidden_table_style {
        auto.push_str("<style:style style:name=\"ta1\" style:family=\"table\"><style:table-properties table:display=\"false\"/></style:style>");
    }
    auto.push_str("</office:automatic-styles>");

    let content = format!(
        "{XML_HEAD}<office:document-content {NS_DECLS} office:version=\"1.2\">{font_decls}{auto}<office:body><office:spreadsheet>{tables_xml}</office:spreadsheet></office:body></office:document-content>"
    );
    let styles_xml = format!(
        "{XML_HEAD}<office:document-styles {NS_DECLS} office:version=\"1.2\"><office:styles><style:default-style style:family=\"table-cell\"/><style:style style:name=\"Default\" style:family=\"table-cell\"/></office:styles><office:automatic-styles><style:page-layout style:name=\"pm1\"><style:page-layout-properties fo:page-width=\"21cm\" fo:page-height=\"29.7cm\" style:print-orientation=\"portrait\" fo:margin-top=\"2cm\" fo:margin-bottom=\"2cm\" fo:margin-left=\"2cm\" fo:margin-right=\"2cm\"/></style:page-layout></office:automatic-styles><office:master-styles><style:master-page style:name=\"Default\" style:page-layout-name=\"pm1\"/></office:master-styles></office:document-styles>"
    );
    let meta = format!(
        "{XML_HEAD}<office:document-meta xmlns:office=\"urn:oasis:names:tc:opendocument:xmlns:office:1.0\" xmlns:meta=\"urn:oasis:names:tc:opendocument:xmlns:meta:1.0\" xmlns:dc=\"http://purl.org/dc/elements/1.1/\" office:version=\"1.2\"><office:meta><meta:generator>StrudelOffice</meta:generator><dc:title>{}</dc:title></office:meta></office:document-meta>",
        ooxml::xesc(&wb.name)
    );
    let settings = format!(
        "{XML_HEAD}<office:document-settings xmlns:office=\"urn:oasis:names:tc:opendocument:xmlns:office:1.0\" xmlns:config=\"urn:oasis:names:tc:opendocument:xmlns:config:1.0\" office:version=\"1.2\"><office:settings><config:config-item-set config:name=\"ooo:configuration-settings\"><config:config-item config:name=\"ActiveTable\" config:type=\"string\">{}</config:config-item></config:config-item-set></office:settings></office:document-settings>",
        ooxml::xesc(&active)
    );
    let manifest = format!(
        "{XML_HEAD}<manifest:manifest xmlns:manifest=\"urn:oasis:names:tc:opendocument:xmlns:manifest:1.0\" manifest:version=\"1.2\"><manifest:file-entry manifest:full-path=\"/\" manifest:media-type=\"{}\"/><manifest:file-entry manifest:full-path=\"content.xml\" manifest:media-type=\"text/xml\"/><manifest:file-entry manifest:full-path=\"styles.xml\" manifest:media-type=\"text/xml\"/><manifest:file-entry manifest:full-path=\"meta.xml\" manifest:media-type=\"text/xml\"/><manifest:file-entry manifest:full-path=\"settings.xml\" manifest:media-type=\"text/xml\"/></manifest:manifest>",
        MIME_ODS
    );

    let mut zip = ZipWriter::new();
    zip.add("mimetype", MIME_ODS.as_bytes());
    zip.add_text("META-INF/manifest.xml", &manifest);
    zip.add_text("content.xml", &content);
    zip.add_text("styles.xml", &styles_xml);
    zip.add_text("meta.xml", &meta);
    zip.add_text("settings.xml", &settings);
    zip.finish()
}

/// Features of `wb` that the ODS export does not contain.
pub fn export_notes(wb: &Workbook) -> Vec<String> {
    let mut notes = Vec::new();
    for sh in &wb.sheets {
        let mut missing: Vec<&str> = Vec::new();
        if !sh.charts.is_empty() {
            missing.push("Diagramme");
        }
        if !sh.shapes.is_empty() {
            missing.push("Formen und Zeichnungen");
        }
        if !sh.conditionals.is_empty() {
            missing.push("bedingte Formatierungen");
        }
        if !sh.validations.is_empty() {
            missing.push("Datenüberprüfungen");
        }
        if sh.print_area.is_some() {
            missing.push("Druckbereich");
        }
        if sh.pivot.is_some() {
            missing.push("Pivot-Verknüpfung (nur Werte)");
        }
        if !missing.is_empty() {
            notes.push(format!(
                "Blatt „{}“: {} (werden in .ods nicht exportiert)",
                sh.name,
                missing.join(", ")
            ));
        }
        for u in &sh.unsupported {
            notes.push(format!("Blatt „{}“: {} (nicht exportiert)", sh.name, u));
        }
    }
    notes
}

// ---------------------------------------------------------------------------
// Formula conversion: internal notation <-> OpenFormula
// ---------------------------------------------------------------------------

fn is_cell_token(s: &str) -> bool {
    calc::parse_address(s).is_some()
}

fn push_sheet_ref(out: &mut String, sheet: &str, cell: &str) {
    out.push_str("[$");
    let needs_quote = sheet.is_empty()
        || sheet.chars().next().map(|c| c.is_ascii_digit()).unwrap_or(true)
        || !sheet.chars().all(|c| c.is_alphanumeric() || c == '_');
    if needs_quote {
        out.push('\'');
        for ch in sheet.chars() {
            if ch == '\'' {
                out.push_str("''");
            } else {
                out.push(ch);
            }
        }
        out.push('\'');
    } else {
        out.push_str(sheet);
    }
    out.push('.');
    out.push_str(cell);
}

/// Convert an internal formula (`=SUMME(A1:B2)`, English or localized names,
/// `Sheet!A1` references) into an OpenFormula expression `of:=SUM([.A1:.B2])`.
pub fn to_openformula(formula: &str) -> String {
    let src = formula.trim_start_matches('=');
    let Ok(toks) = calc::tokenize(src) else {
        return format!("of:={}", fallback_openformula(src));
    };
    let mut out = String::from("of:=");
    let mut i = 0usize;
    while i < toks.len() {
        match &toks[i] {
            calc::Tok::Num(n) => out.push_str(&num_plain(*n)),
            calc::Tok::Str(s) => {
                out.push('"');
                for ch in s.chars() {
                    if ch == '"' {
                        out.push_str("\"\"");
                    } else {
                        out.push(ch);
                    }
                }
                out.push('"');
            }
            calc::Tok::Ident(name) => {
                if matches!(toks.get(i + 1), Some(calc::Tok::Bang)) {
                    if let Some(calc::Tok::Ident(cell)) = toks.get(i + 2) {
                        if is_cell_token(cell) {
                            // Sheet!A1 or Sheet!A1:B2
                            let mut second: Option<&str> = None;
                            let mut end = i + 3;
                            if matches!(toks.get(end), Some(calc::Tok::Colon)) {
                                if let Some(calc::Tok::Ident(c2)) = toks.get(end + 1) {
                                    if is_cell_token(c2) {
                                        second = Some(c2);
                                        end += 2;
                                    }
                                }
                            }
                            push_sheet_ref(&mut out, name, cell);
                            if let Some(c2) = second {
                                out.push_str(":.");
                                out.push_str(c2);
                            }
                            out.push(']');
                            i = end;
                            continue;
                        }
                    }
                }
                if matches!(toks.get(i + 1), Some(calc::Tok::LParen)) {
                    out.push_str(crate::ods_names::english_name(&name.to_uppercase()));
                } else if is_cell_token(name) {
                    let mut end = None;
                    if matches!(toks.get(i + 1), Some(calc::Tok::Colon)) {
                        if let Some(calc::Tok::Ident(second)) = toks.get(i + 2) {
                            if is_cell_token(second) {
                                out.push('[');
                                out.push('.');
                                out.push_str(name);
                                out.push_str(":.");
                                out.push_str(second);
                                out.push(']');
                                end = Some(i + 3);
                            }
                        }
                    }
                    if let Some(j) = end {
                        i = j;
                        continue;
                    }
                    out.push_str(&format!("[.{}]", name));
                } else {
                    match name.to_uppercase().as_str() {
                        "WAHR" | "TRUE" | "ИСТИНА" => out.push_str("TRUE()"),
                        "FALSCH" | "FALSE" | "ЛОЖЬ" => out.push_str("FALSE()"),
                        _ => out.push_str(name),
                    }
                }
            }
            calc::Tok::QIdent(name) => {
                if matches!(toks.get(i + 1), Some(calc::Tok::Bang)) {
                    if let Some(calc::Tok::Ident(cell)) = toks.get(i + 2) {
                        if is_cell_token(cell) {
                            let mut second: Option<&str> = None;
                            let mut end = i + 3;
                            if matches!(toks.get(end), Some(calc::Tok::Colon)) {
                                if let Some(calc::Tok::Ident(c2)) = toks.get(end + 1) {
                                    if is_cell_token(c2) {
                                        second = Some(c2);
                                        end += 2;
                                    }
                                }
                            }
                            push_sheet_ref(&mut out, name, cell);
                            if let Some(c2) = second {
                                out.push_str(":.");
                                out.push_str(c2);
                            }
                            out.push(']');
                            i = end;
                            continue;
                        }
                    }
                }
                out.push('"');
                for ch in name.chars() {
                    if ch == '"' {
                        out.push_str("\"\"");
                    } else {
                        out.push(ch);
                    }
                }
                out.push('"');
            }
            calc::Tok::LParen => out.push('('),
            calc::Tok::RParen => out.push(')'),
            calc::Tok::Comma => out.push(';'),
            calc::Tok::Plus => out.push('+'),
            calc::Tok::Minus => out.push('-'),
            calc::Tok::Star => out.push('*'),
            calc::Tok::Slash => out.push('/'),
            calc::Tok::Caret => out.push('^'),
            calc::Tok::Amp => out.push('&'),
            calc::Tok::Eq => out.push('='),
            calc::Tok::Ne => out.push_str("<>"),
            calc::Tok::Lt => out.push('<'),
            calc::Tok::Gt => out.push('>'),
            calc::Tok::Le => out.push_str("<="),
            calc::Tok::Ge => out.push_str(">="),
            calc::Tok::Colon => out.push(':'),
            calc::Tok::Percent => out.push('%'),
            calc::Tok::Bang => out.push('!'),
            calc::Tok::ErrLit(e) => out.push_str(openformula_error(e)),
        }
        i += 1;
    }
    out
}

fn fallback_openformula(src: &str) -> String {
    // Tokenizer failed (e.g. oversized or malformed input): replace argument
    // separators conservatively, keep the rest as typed.
    let mut out = String::with_capacity(src.len() + 8);
    let mut in_str = false;
    for ch in src.chars() {
        match ch {
            '"' => {
                in_str = !in_str;
                out.push(ch);
            }
            ';' if !in_str => out.push(';'),
            ',' if !in_str => out.push(';'),
            _ => out.push(ch),
        }
    }
    out
}

fn openformula_error(e: &calc::CalcError) -> &'static str {
    match e {
        calc::CalcError::Ref | calc::CalcError::Cycle => "#REF!",
        calc::CalcError::DivZero => "#DIV/0!",
        calc::CalcError::Num => "#NUM!",
        calc::CalcError::Na => "#N/A",
        calc::CalcError::Name(_) => "#NAME?",
        calc::CalcError::Value | calc::CalcError::ArgCount => "#VALUE!",
        calc::CalcError::Syntax(_) => "#VALUE!",
    }
}

fn openformula_error_to_internal(code: &str) -> String {
    match code.to_ascii_uppercase().as_str() {
        "#REF!" | "#REF" => "#BEZUG!".to_string(),
        "#VALUE!" => "#WERT!".to_string(),
        "#NUM!" => "#ZAHL!".to_string(),
        "#N/A" | "#NA" => "#NV!".to_string(),
        "#DIV/0!" => "#DIV/0!".to_string(),
        other => other.to_string(),
    }
}

fn unquote_sheet(part: &str) -> String {
    let p = part.trim().trim_start_matches('$');
    if p.len() >= 2 && p.starts_with('\'') && p.ends_with('\'') {
        let inner = &p[1..p.len() - 1];
        inner.replace("''", "'")
    } else {
        p.to_string()
    }
}

fn format_internal_sheet(name: &str) -> String {
    if name.is_empty() {
        return String::new();
    }
    let plain = name.chars().all(|c| c.is_alphanumeric() || c == '_')
        && !name.chars().next().map(|c| c.is_ascii_digit()).unwrap_or(true);
    if plain {
        name.to_string()
    } else {
        format!("'{}'", name.replace('\'', "''"))
    }
}

/// Split an ODF reference like `.A1:.B2`, `$Sheet.A1` or `$'My Sheet'.$A$1:.B2`
/// at the range colon outside single-quoted sheet names.
fn split_odf_range(inner: &str) -> Vec<String> {
    let chars: Vec<char> = inner.chars().collect();
    let mut parts = Vec::new();
    let mut cur = String::new();
    let mut in_q = false;
    let mut i = 0usize;
    while i < chars.len() {
        let c = chars[i];
        if c == '\'' {
            if in_q && i + 1 < chars.len() && chars[i + 1] == '\'' {
                cur.push('\'');
                cur.push('\'');
                i += 2;
                continue;
            }
            in_q = !in_q;
            cur.push(c);
        } else if c == ':' && !in_q {
            parts.push(std::mem::take(&mut cur));
        } else {
            cur.push(c);
        }
        i += 1;
    }
    parts.push(cur);
    parts
}

/// Parse one ODF reference segment into `(sheet, column, row)` where column or
/// row may be empty for whole-column/whole-row ranges.
fn parse_odf_part(part: &str) -> Option<(String, String, String)> {
    let t = part.trim();
    if t.is_empty() {
        return None;
    }
    // Find the last '.' outside quotes.
    let chars: Vec<char> = t.chars().collect();
    let mut in_q = false;
    let mut dot: Option<usize> = None;
    let mut i = 0usize;
    while i < chars.len() {
        let c = chars[i];
        if c == '\'' {
            if in_q && i + 1 < chars.len() && chars[i + 1] == '\'' {
                i += 2;
                continue;
            }
            in_q = !in_q;
        } else if c == '.' && !in_q {
            dot = Some(i);
        }
        i += 1;
    }
    let (sheet_part, addr) = match dot {
        Some(pos) => {
            let sheet: String = chars[..pos].iter().collect();
            let addr: String = chars[pos + 1..].iter().collect();
            (sheet, addr)
        }
        None => (String::new(), t.to_string()),
    };
    let addr = addr.trim();
    if addr.is_empty() {
        return None;
    }
    // Cell (`$A$1`), whole column (`$A`) or whole row (`$1`).
    let abs_col = addr.starts_with('$');
    let s = addr.strip_prefix('$').unwrap_or(addr);
    let letters: String = s.chars().take_while(|c| c.is_ascii_alphabetic()).collect();
    let rest = &s[letters.len()..];
    let abs_row = rest.starts_with('$');
    let digits = rest.strip_prefix('$').unwrap_or(rest);
    if letters.chars().all(|c| c.is_ascii_alphabetic())
        && digits.chars().all(|c| c.is_ascii_digit())
        && !(letters.is_empty() && digits.is_empty())
    {
        let sheet_name = if sheet_part.is_empty() {
            String::new()
        } else {
            let s = unquote_sheet(&sheet_part);
            if s.is_empty() {
                return None;
            }
            s
        };
        let col_part = if abs_col { format!("${}", letters) } else { letters };
        let row_part = if abs_row { format!("${}", digits) } else { digits.to_string() };
        Some((sheet_name, col_part, row_part))
    } else {
        None
    }
}

fn colspan_name() -> String {
    calc::column_name(MAX_COLS)
}

/// Convert one bracketed OpenFormula reference into internal notation.
fn convert_odf_ref(inner: &str) -> String {
    let inner = inner.trim();
    if inner.starts_with("#REF") {
        return "#BEZUG!".to_string();
    }
    let parts = split_odf_range(inner);
    if parts.is_empty() {
        return "#BEZUG!".to_string();
    }
    let mut parsed: Vec<(String, String, String)> = Vec::new();
    for p in &parts {
        match parse_odf_part(p) {
            Some(v) => parsed.push(v),
            None => return "#BEZUG!".to_string(),
        }
    }
    let first = &parsed[0];
    let sheet = &first.0;
    if sheet.contains('!') && sheet.starts_with('$') {
        // Not a sheet name; avoid producing a broken reference.
        return "#BEZUG!".to_string();
    }
    let mut addr = String::new();
    if parsed.len() == 1 {
        let (_, col, row) = first;
        match (col.is_empty(), row.is_empty()) {
            (false, false) => addr.push_str(&format!("{}{}", col, row)),
            (false, true) => addr.push_str(&format!("{}1:{}{}", col, colspan_name(), MAX_ROWS)),
            (true, false) => addr.push_str(&format!("A{}:{}{}", row, colspan_name(), row)),
            (true, true) => return "#BEZUG!".to_string(),
        }
    } else {
        let last = &parsed[parsed.len() - 1];
        let (_, col1, row1) = first;
        let (_, col2, row2) = last;
        let plain = |c: &str, r: &str| (c.trim_start_matches('$').to_string(), r.trim_start_matches('$').to_string());
        let (c1, r1) = plain(col1, row1);
        let (c2, r2) = plain(col2, row2);
        let left = match (c1.is_empty(), r1.is_empty()) {
            (false, false) => format!("{}{}", col1, row1),
            (false, true) => format!("{}1", c1),
            (true, false) => format!("A{}", r1),
            (true, true) => return "#BEZUG!".to_string(),
        };
        let right = match (c2.is_empty(), r2.is_empty()) {
            (false, false) => format!("{}{}", col2, row2),
            (false, true) => format!("{}{}", c2, MAX_ROWS),
            (true, false) => format!("{}{}", colspan_name(), r2),
            (true, true) => return "#BEZUG!".to_string(),
        };
        addr = format!("{}:{}", left, right);
    }
    if sheet.is_empty() {
        addr
    } else {
        format!("{}!{}", format_internal_sheet(sheet), addr)
    }
}

/// Convert an OpenFormula expression (`of:=SUM([.A1:.B2])`) into an internal
/// formula (`=SUM(A1:B2)`).
pub fn from_openformula(formula: &str) -> String {
    let mut expr = formula.trim();
    if let Some(pos) = expr.find(":=") {
        let prefix = &expr[..pos];
        if pos <= 12 && prefix.chars().all(|c| c.is_ascii_alphanumeric()) {
            expr = &expr[pos + 2..];
        }
    }
    let expr = expr.trim().trim_start_matches('=');
    let chars: Vec<char> = expr.chars().collect();
    let len = chars.len();
    let mut out = String::new();
    let mut i = 0usize;
    while i < len {
        let c = chars[i];
        if c == '"' {
            out.push('"');
            i += 1;
            while i < len {
                let ch = chars[i];
                if ch == '"' {
                    if i + 1 < len && chars[i + 1] == '"' {
                        out.push('"');
                        i += 2;
                        continue;
                    }
                    out.push('"');
                    i += 1;
                    break;
                }
                out.push(ch);
                i += 1;
            }
            continue;
        }
        if c == '\'' {
            // Single-quoted string literal (not used by OpenFormula, but some
            // producers write it); copy through with doubled quotes.
            out.push('\'');
            i += 1;
            while i < len {
                let ch = chars[i];
                if ch == '\'' {
                    if i + 1 < len && chars[i + 1] == '\'' {
                        out.push('\'');
                        i += 2;
                        continue;
                    }
                    out.push('\'');
                    i += 1;
                    break;
                }
                out.push(ch);
                i += 1;
            }
            continue;
        }
        if c == '[' {
            let start = i + 1;
            let mut j = start;
            let mut in_q = false;
            while j < len {
                let ch = chars[j];
                if ch == '\'' {
                    if in_q && j + 1 < len && chars[j + 1] == '\'' {
                        j += 2;
                        continue;
                    }
                    in_q = !in_q;
                } else if ch == ']' && !in_q {
                    break;
                }
                j += 1;
            }
            let inner: String = chars[start..j.min(len)].iter().collect();
            out.push_str(&convert_odf_ref(&inner));
            i = if j < len { j + 1 } else { j };
            continue;
        }
        if c == '#' {
            let start = i;
            let mut j = i + 1;
            while j < len
                && (chars[j].is_ascii_alphanumeric() || matches!(chars[j], '_' | '.' | '/' | '!' | '?'))
            {
                j += 1;
            }
            let code: String = chars[start..j].iter().collect();
            out.push_str(&openformula_error_to_internal(&code));
            i = j;
            continue;
        }
        if c.is_ascii_alphabetic() || c == '_' {
            let start = i;
            while i < len && (chars[i].is_ascii_alphanumeric() || chars[i] == '_' || chars[i] == '.') {
                i += 1;
            }
            let ident: String = chars[start..i].iter().collect();
            let upper = ident.to_ascii_uppercase();
            if upper == "TRUE" || upper == "FALSE" {
                // TRUE() / FALSE() without arguments become boolean literals.
                let mut j = i;
                while j < len && chars[j].is_whitespace() {
                    j += 1;
                }
                if j < len && chars[j] == '(' {
                    let mut k = j + 1;
                    while k < len && chars[k].is_whitespace() {
                        k += 1;
                    }
                    if k < len && chars[k] == ')' {
                        out.push_str(if upper == "TRUE" { "WAHR" } else { "FALSCH" });
                        i = k + 1;
                        continue;
                    }
                }
            }
            out.push_str(&ident);
            continue;
        }
        out.push(c);
        i += 1;
    }
    format!("={}", out)
}

// ---------------------------------------------------------------------------
// Import
// ---------------------------------------------------------------------------

#[derive(Default, Clone)]
struct RawCell {
    parent: Option<String>,
    data_style: Option<String>,
    bold: Option<bool>,
    italic: Option<bool>,
    underline: Option<bool>,
    color: Option<String>,
    fill: Option<String>,
    font_name: Option<String>,
    font_size: Option<f32>,
    align: Option<HAlign>,
    wrap: Option<bool>,
    border: Option<bool>,
    has_map: bool,
}

#[derive(Default)]
struct OdsReader {
    number_formats: HashMap<String, NumberFormat>,
    cells: HashMap<String, RawCell>,
    default_cell: RawCell,
    col_widths: HashMap<String, f32>,
    row_heights: HashMap<String, f32>,
    hidden_tables: HashSet<String>,
    fonts: HashMap<String, String>,
    cache: HashMap<String, (CellFormat, bool)>,
}

fn clean_font_family(raw: &str, fallback: &str) -> String {
    let first = raw.split(',').next().unwrap_or(raw).trim();
    let unquoted = first.trim_matches('\'').trim_matches('"').trim();
    if unquoted.is_empty() {
        fallback.to_string()
    } else {
        unquoted.to_string()
    }
}

fn apply_raw(out: &mut CellFormat, raw: &RawCell, data_style: &mut Option<String>, font_ref: &mut Option<String>) {
    if let Some(v) = raw.bold {
        out.bold = v;
    }
    if let Some(v) = raw.italic {
        out.italic = v;
    }
    if let Some(v) = raw.underline {
        out.underline = v;
    }
    if let Some(v) = &raw.color {
        out.color = Some(v.clone());
    }
    if let Some(v) = &raw.fill {
        out.fill = Some(v.clone());
    }
    if let Some(v) = raw.align {
        out.align = v;
    }
    if let Some(v) = raw.wrap {
        out.wrap = v;
    }
    if let Some(v) = raw.border {
        out.border = v;
    }
    if let Some(v) = raw.font_size {
        out.font_size = Some(v);
    }
    if let Some(v) = &raw.font_name {
        *font_ref = Some(v.clone());
    }
    if let Some(v) = &raw.data_style {
        *data_style = Some(v.clone());
    }
}

fn parse_raw_children(style_el: &XEl, raw: &mut RawCell) {
    for c in style_el.elems() {
        match c.name.as_str() {
            "table-cell-properties" => {
                if let Some(fill) = c.attr("background-color").and_then(safety::hex_color) {
                    raw.fill = Some(fill);
                }
                if let Some(b) = c.attr("border") {
                    let t = b.trim();
                    raw.border = Some(!t.is_empty() && !t.eq_ignore_ascii_case("none"));
                } else {
                    for k in ["border-top", "border-bottom", "border-left", "border-right"] {
                        if let Some(b) = c.attr(k) {
                            let t = b.trim();
                            if !t.is_empty() && !t.eq_ignore_ascii_case("none") {
                                raw.border = Some(true);
                            }
                        }
                    }
                }
                if let Some(w) = c.attr("wrap-option") {
                    raw.wrap = Some(w.trim().eq_ignore_ascii_case("wrap"));
                }
            }
            "paragraph-properties" => {
                if let Some(a) = c.attr("text-align") {
                    raw.align = match a.trim().to_ascii_lowercase().as_str() {
                        "start" | "left" => Some(HAlign::Left),
                        "center" => Some(HAlign::Center),
                        "end" | "right" => Some(HAlign::Right),
                        _ => None,
                    };
                }
            }
            "text-properties" => {
                if let Some(color) = c.attr("color").and_then(safety::hex_color) {
                    raw.color = Some(color);
                }
                if let Some(fw) = c.attr("font-weight") {
                    let t = fw.trim();
                    raw.bold = Some(t.eq_ignore_ascii_case("bold") || t.parse::<u32>().map(|v| v >= 600).unwrap_or(false));
                }
                if let Some(fs) = c.attr("font-style") {
                    raw.italic = Some(matches!(fs.trim().to_ascii_lowercase().as_str(), "italic" | "oblique"));
                }
                if let Some(u) = c.attr("text-underline-style") {
                    let t = u.trim();
                    raw.underline = Some(!t.is_empty() && !t.eq_ignore_ascii_case("none"));
                }
                if let Some(sz) = c.attr("font-size").and_then(font_size_pt) {
                    raw.font_size = Some(sz);
                }
                if let Some(fname) = c.attr("font-name") {
                    let t = fname.trim();
                    if !t.is_empty() {
                        raw.font_name = Some(t.to_string());
                    }
                }
            }
            "map" => {
                raw.has_map = true;
            }
            _ => {}
        }
    }
}

fn number_kind(tag: &str, el: &XEl) -> Option<NumberFormat> {
    match tag {
        "percentage-style" => Some(NumberFormat::Percent),
        "currency-style" => Some(NumberFormat::Currency),
        "time-style" => Some(NumberFormat::Time),
        "date-style" => {
            let mut nums = Vec::new();
            el.find_all("hours", &mut nums);
            if nums.is_empty() {
                el.find_all("minutes", &mut nums);
            }
            if nums.is_empty() {
                el.find_all("seconds", &mut nums);
            }
            if nums.is_empty() {
                el.find_all("am-pm", &mut nums);
            }
            Some(if nums.is_empty() { NumberFormat::Date } else { NumberFormat::DateTime })
        }
        "number-style" => {
            let mut nums = Vec::new();
            el.find_all("number", &mut nums);
            let dp = nums
                .first()
                .and_then(|n| n.attr("decimal-places").or_else(|| n.attr("num-decimal-places")))
                .and_then(|v| v.trim().parse::<u32>().ok())
                .unwrap_or(0);
            Some(if dp > 0 { NumberFormat::Decimal2 } else { NumberFormat::Integer })
        }
        _ => None,
    }
}

impl OdsReader {
    fn collect(&mut self, root: &XEl) {
        let mut font_els = Vec::new();
        root.find_all("font-face", &mut font_els);
        for f in font_els {
            if let Some(name) = f.attr("name") {
                let fam = f
                    .attr("font-family")
                    .or_else(|| f.attr("svg:font-family"))
                    .unwrap_or(name);
                let name_t = name.trim();
                if !name_t.is_empty() {
                    self.fonts
                        .insert(name.to_string(), clean_font_family(fam, name_t));
                }
            }
        }
        let mut defaults = Vec::new();
        root.find_all("default-style", &mut defaults);
        for d in defaults {
            if d.attr("family") == Some("table-cell") {
                parse_raw_children(d, &mut self.default_cell);
            }
        }
        let mut styles = Vec::new();
        root.find_all("style", &mut styles);
        for s in styles {
            let family = s.attr("family").unwrap_or("");
            let Some(name) = s.attr("name") else { continue };
            match family {
                "table-cell" => {
                    let mut raw = RawCell::default();
                    raw.parent = s.attr("parent-style-name").map(|v| v.to_string());
                    raw.data_style = s.attr("data-style-name").map(|v| v.to_string());
                    parse_raw_children(s, &mut raw);
                    self.cells.insert(name.to_string(), raw);
                }
                "table-column" => {
                    if let Some(w) = s
                        .child("table-column-properties")
                        .and_then(|p| p.attr("column-width"))
                        .and_then(length_px)
                    {
                        self.col_widths.insert(name.to_string(), w);
                    }
                }
                "table-row" => {
                    if let Some(h) = s
                        .child("table-row-properties")
                        .and_then(|p| p.attr("row-height"))
                        .and_then(length_px)
                    {
                        self.row_heights.insert(name.to_string(), h);
                    }
                }
                "table" => {
                    if s.child("table-properties")
                        .and_then(|p| p.attr("display"))
                        .map(|v| v.trim().eq_ignore_ascii_case("false"))
                        .unwrap_or(false)
                    {
                        self.hidden_tables.insert(name.to_string());
                    }
                }
                _ => {}
            }
        }
        for tag in ["number-style", "percentage-style", "currency-style", "date-style", "time-style"] {
            let mut els = Vec::new();
            root.find_all(tag, &mut els);
            for e in els {
                if let Some(name) = e.attr("name") {
                    if let Some(kind) = number_kind(tag, e) {
                        self.number_formats.insert(name.to_string(), kind);
                    }
                }
            }
        }
    }

    fn cell_format(&mut self, name: Option<&str>) -> (CellFormat, bool) {
        let key = name.unwrap_or("");
        if let Some(v) = self.cache.get(key) {
            return v.clone();
        }
        let mut chain: Vec<&RawCell> = Vec::new();
        let mut visited: HashSet<String> = HashSet::new();
        let mut cur = name.map(|s| s.to_string());
        while let Some(n) = cur {
            if visited.len() >= 32 || !visited.insert(n.clone()) {
                break;
            }
            let Some(raw) = self.cells.get(&n) else { break };
            chain.push(raw);
            cur = raw.parent.clone();
        }
        let mut out = CellFormat::default();
        let mut data_style: Option<String> = None;
        let mut font_ref: Option<String> = None;
        let mut has_map = self.default_cell.has_map;
        apply_raw(&mut out, &self.default_cell, &mut data_style, &mut font_ref);
        for raw in chain.iter().rev() {
            if raw.has_map {
                has_map = true;
            }
            apply_raw(&mut out, raw, &mut data_style, &mut font_ref);
        }
        if let Some(ds) = data_style {
            if let Some(kind) = self.number_formats.get(&ds) {
                out.number = *kind;
            }
        }
        if let Some(f) = font_ref {
            out.font = Some(self.fonts.get(&f).cloned().unwrap_or(f));
        }
        let res = (out, has_map);
        self.cache.insert(key.to_string(), res.clone());
        res
    }
}

fn clean_datetime_attr(raw: &str) -> String {
    let t = raw.trim().trim_end_matches('Z');
    if let Some((date, time)) = t.split_once('T') {
        let mut pieces = Vec::new();
        for part in time.split(':').take(3) {
            let digits: String = part.chars().take_while(|c| c.is_ascii_digit()).collect();
            if digits.is_empty() {
                return t.replace('T', " ");
            }
            pieces.push(digits);
        }
        while pieces.len() < 2 {
            pieces.push("0".to_string());
        }
        let mut time_s = format!("{:0>2}:{:0>2}", pieces[0], pieces[1]);
        if let Some(sec) = pieces.get(2) {
            let s: u32 = sec.parse().unwrap_or(0).min(59);
            time_s.push_str(&format!(":{:02}", s));
        }
        format!("{} {}", date.trim(), time_s)
    } else {
        t.to_string()
    }
}

fn parse_odf_duration(raw: &str) -> Option<f64> {
    let t = raw.trim();
    if t.is_empty() {
        return None;
    }
    if let Some(rest) = t.strip_prefix('P').or_else(|| t.strip_prefix('p')) {
        let (day_part, time_part) = match rest.split_once('T').or_else(|| rest.split_once('t')) {
            Some((d, tm)) => (d, Some(tm)),
            None => (rest, None),
        };
        let mut total = 0.0f64;
        let days_str = day_part.trim_end_matches(|c| c == 'D' || c == 'd').trim();
        if !days_str.is_empty() {
            total += days_str.replace(',', ".").parse::<f64>().ok()? * 86400.0;
        }
        if let Some(tm) = time_part {
            let mut num = String::new();
            for ch in tm.chars() {
                if ch.is_ascii_digit() || ch == '.' || ch == ',' {
                    num.push(if ch == ',' { '.' } else { ch });
                } else {
                    let v: f64 = num.parse().unwrap_or(0.0);
                    num.clear();
                    match ch.to_ascii_uppercase() {
                        'H' => total += v * 3600.0,
                        'M' => total += v * 60.0,
                        'S' => total += v,
                        _ => {}
                    }
                }
            }
        }
        if total.is_finite() && total >= 0.0 {
            return Some((total % 86400.0) / 86400.0);
        }
        return None;
    }
    if t.contains(':') {
        let mut it = t.split(':');
        let h: f64 = it.next()?.trim().replace(',', ".").parse().ok()?;
        let m: f64 = it.next()?.trim().replace(',', ".").parse().ok()?;
        let s: f64 = it.next().and_then(|v| v.trim().replace(',', ".").parse().ok()).unwrap_or(0.0);
        let total = h * 3600.0 + m * 60.0 + s;
        if total.is_finite() && total >= 0.0 {
            return Some((total % 86400.0) / 86400.0);
        }
        return None;
    }
    let v: f64 = t.replace(',', ".").parse().ok()?;
    if v.is_finite() {
        Some(v.rem_euclid(1.0))
    } else {
        None
    }
}

fn value_kind_fallback(el: &XEl, fmt: &mut CellFormat) {
    if fmt.number != NumberFormat::General {
        return;
    }
    match el.attr("value-type").unwrap_or("") {
        "percentage" => fmt.number = NumberFormat::Percent,
        "currency" => fmt.number = NumberFormat::Currency,
        "time" => fmt.number = NumberFormat::Time,
        "date" => {
            let raw = el.attr("date-value").unwrap_or("");
            fmt.number = if raw.contains('T') || raw.contains(' ') || raw.contains(':') {
                NumberFormat::DateTime
            } else {
                NumberFormat::Date
            };
        }
        _ => {}
    }
}

fn parse_cell_value(el: &XEl, base_fmt: &CellFormat) -> Option<(String, CellFormat)> {
    if let Some(formula) = el.attr("formula").map(str::trim).filter(|f| !f.is_empty()) {
        let input = from_openformula(formula);
        let mut fmt = base_fmt.clone();
        value_kind_fallback(el, &mut fmt);
        if input.trim() == "=" {
            return None;
        }
        return Some((input, fmt));
    }
    let vtype = el.attr("value-type").unwrap_or("").trim().to_ascii_lowercase();
    let text = cell_text(el);
    match vtype.as_str() {
        "float" | "percentage" | "currency" => {
            let parsed = el.attr("value").and_then(|v| v.trim().parse::<f64>().ok());
            let input = match parsed {
                Some(v) if v.is_finite() => num_plain(v),
                _ if !text.is_empty() => text,
                _ => return None,
            };
            let mut fmt = base_fmt.clone();
            if fmt.number == NumberFormat::General {
                fmt.number = match vtype.as_str() {
                    "percentage" => NumberFormat::Percent,
                    "currency" => NumberFormat::Currency,
                    _ => NumberFormat::General,
                };
            }
            Some((input, fmt))
        }
        "date" => {
            if let Some(raw) = el.attr("date-value") {
                let cleaned = clean_datetime_attr(raw);
                if let Some((serial, _kind)) = calc::parse_datetime_literal(&cleaned) {
                    let mut fmt = base_fmt.clone();
                    let is_dt = cleaned.contains(' ') || cleaned.contains('T');
                    if fmt.number == NumberFormat::General {
                        fmt.number = if is_dt { NumberFormat::DateTime } else { NumberFormat::Date };
                    }
                    return Some((num_plain(serial), fmt));
                }
            }
            if !text.is_empty() {
                Some((text, base_fmt.clone()))
            } else {
                None
            }
        }
        "time" => {
            if let Some(raw) = el.attr("time-value") {
                if let Some(frac) = parse_odf_duration(raw) {
                    let mut fmt = base_fmt.clone();
                    if fmt.number == NumberFormat::General {
                        fmt.number = NumberFormat::Time;
                    }
                    return Some((num_plain(frac), fmt));
                }
            }
            if !text.is_empty() {
                Some((text, base_fmt.clone()))
            } else {
                None
            }
        }
        "boolean" => {
            let b = matches!(
                el.attr("boolean-value").map(|v| v.trim().to_ascii_lowercase()).as_deref(),
                Some("true") | Some("1")
            );
            Some((if b { "WAHR".to_string() } else { "FALSCH".to_string() }, base_fmt.clone()))
        }
        "string" | "" => {
            let s = if !text.is_empty() {
                text
            } else {
                el.attr("string-value").unwrap_or("").to_string()
            };
            if s.is_empty() && base_fmt.is_default() {
                None
            } else {
                Some((s, base_fmt.clone()))
            }
        }
        _ => {
            if text.is_empty() && base_fmt.is_default() {
                None
            } else {
                Some((text, base_fmt.clone()))
            }
        }
    }
}

fn flatten_table<'a>(el: &'a XEl, out: &mut Vec<&'a XEl>, depth: u8) {
    if depth > 8 {
        return;
    }
    for c in el.elems() {
        match c.name.as_str() {
            "table-row-group" | "table-header-rows" | "table-rows" | "table-columns" | "table-column-group" => {
                flatten_table(c, out, depth + 1)
            }
            _ => out.push(c),
        }
    }
}

fn meta_title(zip: &Zip) -> Option<String> {
    let xml = zip.read_text("meta.xml").ok().flatten()?;
    let root = ooxml::parse_xml(&xml).ok()?;
    let title = root.find("title")?.all_text().trim().to_string();
    if title.is_empty() {
        None
    } else {
        Some(title)
    }
}

fn active_table(zip: &Zip) -> Option<String> {
    let xml = zip.read_text("settings.xml").ok().flatten()?;
    let root = ooxml::parse_xml(&xml).ok()?;
    let mut items = Vec::new();
    root.find_all("config-item", &mut items);
    let item = items
        .into_iter()
        .find(|e| e.attr("name") == Some("ActiveTable"))?;
    let name = item.all_text().trim().to_string();
    if name.is_empty() {
        None
    } else {
        Some(name)
    }
}

fn push_note(notes: &mut Vec<String>, note: &str) {
    if !notes.iter().any(|n| n == note) {
        notes.push(note.to_string());
    }
}

fn attr_u32(el: &XEl, name: &str) -> u32 {
    el.attr(name).and_then(|v| v.trim().parse::<u32>().ok()).unwrap_or(0)
}

fn advance_cursor(cursor: &mut u32, repeat: u64, max: u32) {
    let remaining = if *cursor <= max { (max - *cursor + 1) as u64 } else { 0 };
    if repeat >= remaining {
        *cursor = max + 1;
    } else {
        *cursor += repeat as u32;
    }
}

/// Import an OpenDocument Spreadsheet package into a Calc workbook.
pub fn import_ods(data: &[u8], name: &str) -> Result<Workbook, String> {
    let zip = Zip::open(data)?;
    let Some(content_xml) = zip.read_text("content.xml")? else {
        return Err(MSG_NO_SPREADSHEET.to_string());
    };
    let root = ooxml::parse_xml(&content_xml)?;
    let Some(body) = root.find("body") else {
        return Err(MSG_NO_SPREADSHEET.to_string());
    };
    let Some(spreadsheet) = body.child("spreadsheet") else {
        if body.child("text").is_some() {
            return Err("Die Datei ist ein OpenDocument-Textdokument (.odt). StrudelOffice öffnet .odt noch nicht; unterstützt wird .ods (Calc).".to_string());
        }
        if body.child("presentation").is_some() {
            return Err("Die Datei ist eine OpenDocument-Präsentation (.odp). StrudelOffice öffnet .odp noch nicht; unterstützt wird .ods (Calc).".to_string());
        }
        return Err(MSG_NO_SPREADSHEET.to_string());
    };

    let mut reader = OdsReader::default();
    reader.collect(&root);
    if let Ok(Some(styles_xml)) = zip.read_text("styles.xml") {
        if let Ok(sroot) = ooxml::parse_xml(&styles_xml) {
            reader.collect(&sroot);
        }
    }

    let mut wb = Workbook::default();
    wb.sheets.clear();
    wb.name = meta_title(&zip).unwrap_or_else(|| crate::docx::title_from_name(name));

    let mut total_cells = 0usize;
    let mut truncated_sheets = false;
    let mut truncated_workbook = false;
    let mut names: Vec<String> = Vec::new();

    for tbl in spreadsheet.kids_named("table") {
        if wb.sheets.len() >= MAX_SHEETS {
            truncated_sheets = true;
            break;
        }
        let raw_name = tbl.attr("name").unwrap_or("").trim();
        let wanted = if raw_name.is_empty() {
            format!("Tabelle{}", wb.sheets.len() + 1)
        } else {
            clean_sheet_name(raw_name, wb.sheets.len() + 1)
        };
        let sheet_name = unique_name(&names, wanted);
        names.push(sheet_name.clone());
        let mut sheet = Sheet::new(&sheet_name);
        if let Some(style) = tbl.attr("style-name") {
            sheet.hidden = reader.hidden_tables.contains(style);
        }
        let mut sheet_cells = 0usize;
        let mut sheet_truncated = false;
        let mut truncated_rows = false;
        let mut used_style_map = false;
        let mut row_cursor = 1u32;
        let mut col_cursor = 1u32;
        let mut children: Vec<&XEl> = Vec::new();
        flatten_table(tbl, &mut children, 0);
        for child in children {
            match child.name.as_str() {
                "table-column" => {
                    let repeat = attr_repeat(child, "number-columns-repeated");
                    let width = child
                        .attr("style-name")
                        .and_then(|s| reader.col_widths.get(s).copied());
                    if let Some(w) = width {
                        if w.is_finite() && (w - DEFAULT_COL_WIDTH).abs() > 0.5 && col_cursor <= MAX_COLS {
                            let remaining = (MAX_COLS - col_cursor + 1) as u64;
                            let count = repeat.min(remaining) as u32;
                            for c in col_cursor..col_cursor.saturating_add(count) {
                                sheet.col_widths.insert(c, w.clamp(24.0, 600.0));
                            }
                        }
                    }
                    advance_cursor(&mut col_cursor, repeat, MAX_COLS);
                }
                "table-row" => {
                    let row_repeat = attr_repeat(child, "number-rows-repeated");
                    let row_height = child
                        .attr("style-name")
                        .and_then(|s| reader.row_heights.get(s).copied())
                        .filter(|h| h.is_finite() && (*h - DEFAULT_ROW_HEIGHT).abs() > 0.5);
                    let has_cells = child.elems().any(|c| c.name == "table-cell" || c.name == "covered-table-cell");
                    let mut copies_done = 0u64;
                    while copies_done < row_repeat && row_cursor <= MAX_ROWS {
                        let r = row_cursor;
                        if let Some(h) = row_height {
                            sheet.row_heights.insert(r, h.clamp(12.0, 400.0));
                        }
                        if has_cells {
                            let mut col = 1u32;
                            for cell_el in child.elems() {
                                let is_covered = cell_el.name == "covered-table-cell";
                                if !is_covered && cell_el.name != "table-cell" {
                                    continue;
                                }
                                if col > MAX_COLS {
                                    break;
                                }
                                let repeat = attr_repeat(cell_el, "number-columns-repeated");
                                let remaining = (MAX_COLS - col + 1) as u64;
                                let copies = repeat.min(remaining);
                                if is_covered {
                                    advance_cursor(&mut col, repeat, MAX_COLS);
                                    continue;
                                }
                                let style_name = cell_el.attr("style-name");
                                let (fmt, has_map) = reader.cell_format(style_name);
                                if has_map {
                                    used_style_map = true;
                                }
                                let cspan = attr_u32(cell_el, "number-columns-spanned").clamp(1, MAX_COLS);
                                let rspan = attr_u32(cell_el, "number-rows-spanned").clamp(1, MAX_ROWS);
                                let parsed = parse_cell_value(cell_el, &fmt);
                                for copy in 0..copies {
                                    let c = col + copy as u32;
                                    if (cspan > 1 || rspan > 1) && copy == 0 {
                                        let r2 = r.saturating_add(rspan - 1).min(MAX_ROWS);
                                        let c2 = c.saturating_add(cspan - 1).min(MAX_COLS);
                                        if (r2 > r || c2 > c)
                                            && sheet.merges.len() < MAX_MERGES_PER_SHEET
                                            && !sheet.merges.contains(&[r, c, r2, c2])
                                        {
                                            sheet.merges.push([r, c, r2, c2]);
                                        }
                                    }
                                    let Some((input, cell_fmt)) = parsed.clone() else { continue };
                                    if input.is_empty() && cell_fmt.is_default() {
                                        continue;
                                    }
                                    let wb_left = MAX_CELLS_PER_WORKBOOK.saturating_sub(total_cells);
                                    if sheet_cells >= MAX_CELLS_PER_SHEET || wb_left == 0 {
                                        sheet_truncated = true;
                                        if wb_left == 0 {
                                            truncated_workbook = true;
                                        }
                                        continue;
                                    }
                                    sheet.cells.insert(
                                        (r, c),
                                        Cell {
                                            input,
                                            format: cell_fmt,
                                        },
                                    );
                                    sheet_cells += 1;
                                    total_cells += 1;
                                }
                                advance_cursor(&mut col, repeat, MAX_COLS);
                            }
                        }
                        row_cursor += 1;
                        copies_done += 1;
                        if used_style_map {
                            push_note(&mut sheet.unsupported, "Bedingte Formatierungen");
                        }
                    }
                    if copies_done < row_repeat {
                        if row_cursor <= MAX_ROWS {
                            advance_cursor(&mut row_cursor, row_repeat - copies_done, MAX_ROWS);
                        }
                        if has_cells {
                            truncated_rows = true;
                        }
                    }
                }
                "shapes" => {
                    push_note(&mut sheet.unsupported, "Diagramme und Zeichnungen");
                }
                _ => {}
            }
        }

        if truncated_rows {
            push_note(
                &mut sheet.unsupported,
                "Weitere Zeilen (Grenze 50.000 je Blatt) wurden nicht übernommen",
            );
        }
        if sheet_truncated {
            push_note(
                &mut sheet.unsupported,
                "Weitere Zellen (Grenze 50.000 je Blatt bzw. 100.000 gesamt) wurden nicht übernommen",
            );
        }
        wb.sheets.push(sheet);
    }

    if wb.sheets.is_empty() {
        return Err(MSG_NO_SHEETS.to_string());
    }

    // Content-level features that this import does not map.
    if let Some(first) = wb.sheets.first_mut() {
        if content_xml.contains("<table:content-validation") {
            push_note(&mut first.unsupported, "Datenüberprüfungen");
        }
        if content_xml.contains("<table:data-pilot") {
            push_note(&mut first.unsupported, "Pivot-Tabellen");
        }
        if content_xml.contains("<draw:frame")
            || content_xml.contains("<draw:object")
            || content_xml.contains("<draw:custom-shape")
            || content_xml.contains("<draw:g")
            || content_xml.contains("<draw:page")
        {
            push_note(&mut first.unsupported, "Diagramme und Zeichnungen");
        }
        if content_xml.contains("<office:annotation") {
            push_note(&mut first.unsupported, "Kommentare");
        }
        if content_xml.contains("Print_Area") {
            push_note(&mut first.unsupported, "Druckbereich");
        }
        if truncated_sheets {
            push_note(&mut first.unsupported, "Weitere Blätter (nur die ersten 100 werden übernommen)");
        }
        if truncated_workbook {
            push_note(
                &mut first.unsupported,
                "Weitere Zellen (Grenze 50.000 je Blatt bzw. 100.000 gesamt) wurden nicht übernommen",
            );
        }
    }

    // Active sheet from settings.xml; a hidden sheet cannot stay active.
    let mut active = 0usize;
    if let Some(active_name) = active_table(&zip) {
        if let Some(idx) = wb
            .sheets
            .iter()
            .position(|s| s.name.eq_ignore_ascii_case(active_name.trim()))
        {
            active = idx;
        }
    }
    if wb.sheets.get(active).map(|s| s.hidden).unwrap_or(true) {
        active = wb
            .sheets
            .iter()
            .position(|s| !s.hidden)
            .unwrap_or(0);
    }
    wb.active = active;

    // Remove style-only leftovers and enforce the same limits as other loaders.
    for sh in &mut wb.sheets {
        sh.cells.retain(|_, c| !c.input.is_empty() || !c.format.is_default());
    }
    wb.sanitize_loaded();
    Ok(wb)
}
