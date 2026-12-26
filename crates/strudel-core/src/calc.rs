//! Calc: sparse workbook model, formula parser, calculation engine and
//! number formatting. Cells are stored sparsely (only non-empty cells exist),
//! so a sheet of 50,000 x 256 cells costs almost no memory while empty.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap};

pub const MAX_ROWS: u32 = 50_000;
pub const MAX_COLS: u32 = 256;
/// Limits for untrusted workbooks so a small crafted file cannot freeze the app.
pub const MAX_CHARTS_PER_SHEET: usize = 20;
pub const MAX_CHART_CELLS: u64 = 1_000;
pub const MAX_SHEETS: usize = 100;
pub const MAX_CELLS_PER_SHEET: usize = 50_000;
pub const MAX_CELLS_PER_WORKBOOK: usize = 100_000;
pub const MAX_CONDITIONALS_PER_SHEET: usize = 128;
pub const MAX_EXPRESSION_CONDITIONALS_PER_SHEET: usize = 16;
/// Conditional-formatting formulas are shifted and parsed for many visible
/// cells, so they get a tighter cap than normal cell formulas.
pub const MAX_CONDITIONAL_FORMULA_BYTES: usize = 1_024;
pub const MAX_CONDITIONAL_FORMULA_TOTAL_BYTES: usize = 2_048;
pub const MAX_CONDITIONAL_CRITERIA_BYTES: usize = 256;
pub const MAX_MERGES_PER_SHEET: usize = 5_000;
pub const MAX_SHAPES_PER_SHEET: usize = 1_000;
pub const MAX_ROW_HEIGHTS: usize = 4_096;
pub const MAX_FORMULA_BYTES: usize = 16_384;
pub const MAX_FORMULA_TOKENS: usize = 4_096;
pub const MAX_PARSE_NODES: usize = 4_096;
pub const DEFAULT_COL_WIDTH: f32 = 96.0;
pub const DEFAULT_ROW_HEIGHT: f32 = 24.0;
pub const CALC_FORMAT: &str = "strudel-calc";
pub const CALC_VERSION: u32 = 1;

/// Sparse maps are serialized as `[key, value]` lists because JSON objects
/// only allow string keys.
mod map_as_vec {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};
    use std::collections::BTreeMap;

    pub fn serialize<S, K, V>(map: &BTreeMap<K, V>, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
        K: Serialize + Ord,
        V: Serialize,
    {
        let items: Vec<(&K, &V)> = map.iter().collect();
        items.serialize(serializer)
    }

    pub fn deserialize<'de, D, K, V>(deserializer: D) -> Result<BTreeMap<K, V>, D::Error>
    where
        D: Deserializer<'de>,
        K: Deserialize<'de> + Ord,
        V: Deserialize<'de>,
    {
        let items: Vec<(K, V)> = Vec::deserialize(deserializer)?;
        Ok(items.into_iter().collect())
    }
}

fn is_false(value: &bool) -> bool {
    !*value
}
fn is_default_align(a: &HAlign) -> bool {
    *a == HAlign::General
}
fn is_default_number(n: &NumberFormat) -> bool {
    *n == NumberFormat::General
}

// ---------------------------------------------------------------------------
// Addresses
// ---------------------------------------------------------------------------

/// 1-based column number to letters: 1 -> "A", 27 -> "AA".
pub fn column_name(mut col: u32) -> String {
    let mut out = Vec::new();
    while col > 0 {
        let rem = (col - 1) % 26;
        out.push((b'A' + rem as u8) as char);
        col = (col - 1) / 26;
    }
    out.iter().rev().collect()
}

/// Letters to 1-based column number: "A" -> Some(1), "AA" -> Some(27).
pub fn column_index(name: &str) -> Option<u32> {
    if name.is_empty() || name.len() > 3 {
        return None;
    }
    let mut col: u32 = 0;
    for ch in name.chars() {
        if !ch.is_ascii_alphabetic() {
            return None;
        }
        col = col * 26 + (ch.to_ascii_uppercase() as u32 - 'A' as u32 + 1);
    }
    Some(col)
}

/// Verschiebt relative Bezüge (z. B. `B4`) in einer Formel um `dr` Zeilen und
/// `dc` Spalten. Absolute Bezüge mit `$` bleiben stehen, Texte in
/// Anführungszeichen und Funktionsnamen bleiben unverändert. Bezüge außerhalb
/// des Blatts werden zu `#BEZUG!`.
pub fn shift_refs(formula: &str, dr: i32, dc: i32) -> String {
    let b: Vec<char> = formula.chars().collect();
    let mut out = String::with_capacity(formula.len() + 8);
    let mut i = 0;
    let mut in_quote = false;
    while i < b.len() {
        let ch = b[i];
        if ch == '"' {
            in_quote = !in_quote;
            out.push(ch);
            i += 1;
            continue;
        }
        let prev_ident = i > 0 && (b[i - 1].is_ascii_alphanumeric() || b[i - 1] == '_' || b[i - 1] == '.');
        if !in_quote && !prev_ident && (ch == '$' || ch.is_ascii_alphabetic()) {
            let mut j = i;
            let col_abs = b[j] == '$';
            if col_abs {
                j += 1;
            }
            let ls = j;
            while j < b.len() && b[j].is_ascii_alphabetic() && j - ls < 3 {
                j += 1;
            }
            let letters: String = b[ls..j].iter().collect();
            let row_abs = j < b.len() && b[j] == '$';
            if row_abs {
                j += 1;
            }
            let ds = j;
            let mut row_val: i64 = 0;
            while j < b.len() && b[j].is_ascii_digit() && j - ds < 7 {
                row_val = row_val * 10 + (b[j] as i64 - '0' as i64);
                j += 1;
            }
            let digits = j - ds;
            let after_ok = j >= b.len() || !(b[j].is_ascii_alphanumeric() || matches!(b[j], '_' | '(' | '!' | '$' | '.'));
            let col = if letters.is_empty() { None } else { column_index(&letters) };
            let row_ok = digits > 0 && row_val >= 1 && row_val <= MAX_ROWS as i64;
            if let (Some(c0), true, true) = (col, row_ok, after_ok) {
                let c_new = c0 as i64 + if col_abs { 0 } else { dc as i64 };
                let r_new = row_val + if row_abs { 0 } else { dr as i64 };
                if r_new >= 1 && r_new <= MAX_ROWS as i64 && c_new >= 1 && c_new <= MAX_COLS as i64 {
                    out.push_str(&format!(
                        "{}{}{}{}",
                        if col_abs { "$" } else { "" },
                        column_name(c_new as u32),
                        if row_abs { "$" } else { "" },
                        r_new
                    ));
                } else {
                    out.push_str("#BEZUG!");
                }
                i = j;
                continue;
            }
        }
        out.push(ch);
        i += 1;
    }
    out
}

/// Parse "B12" or "$B$12" into `(row, col)`, both 1-based.
pub fn parse_address(text: &str) -> Option<(u32, u32)> {
    let s = text.trim().replace('$', "");
    if s.is_empty() {
        return None;
    }
    let letters: String = s.chars().take_while(|c| c.is_ascii_alphabetic()).collect();
    let digits: String = s.chars().skip(letters.len()).collect();
    if letters.is_empty() || digits.is_empty() || !digits.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let col = column_index(&letters)?;
    let row: u32 = digits.parse().ok()?;
    if row == 0 || row > MAX_ROWS || col == 0 || col > MAX_COLS {
        return None;
    }
    Some((row, col))
}

/// `(row, col)` to "B12".
pub fn address(row: u32, col: u32) -> String {
    format!("{}{}", column_name(col), row)
}

// ---------------------------------------------------------------------------
// Cells, formats, sheets
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Debug, Default)]
#[serde(rename_all = "lowercase")]
pub enum HAlign {
    #[default]
    General,
    Left,
    Center,
    Right,
}

#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Debug, Default)]
#[serde(rename_all = "lowercase")]
pub enum NumberFormat {
    #[default]
    General,
    Integer,
    Decimal2,
    Percent,
    Currency,
    /// Datum als Seriennummer (wie im 1900-System), Anzeige TT.MM.JJJJ.
    Date,
    /// Datum mit Uhrzeit als Seriennummer, Anzeige TT.MM.JJJJ HH:MM.
    DateTime,
    /// Nur Uhrzeit (Bruchteil eines Tages), Anzeige HH:MM.
    Time,
}

impl NumberFormat {
    pub fn label(self) -> &'static str {
        match self {
            NumberFormat::General => "Allgemein",
            NumberFormat::Integer => "Zahl (ganzzahlig)",
            NumberFormat::Decimal2 => "Zahl (2 Dezimalstellen)",
            NumberFormat::Percent => "Prozent",
            NumberFormat::Currency => "Währung (€)",
            NumberFormat::Date => "Datum",
            NumberFormat::DateTime => "Datum mit Uhrzeit",
            NumberFormat::Time => "Uhrzeit",
        }
    }
}

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug, Default)]
pub struct CellFormat {
    #[serde(default, skip_serializing_if = "is_false")]
    pub bold: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub italic: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub underline: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub font: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub font_size: Option<f32>,
    /// Text color `#rrggbb`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// Fill color `#rrggbb`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fill: Option<String>,
    #[serde(default, skip_serializing_if = "is_default_align")]
    pub align: HAlign,
    #[serde(default, skip_serializing_if = "is_default_number")]
    pub number: NumberFormat,
    #[serde(default, skip_serializing_if = "is_false")]
    pub wrap: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub border: bool,
}

impl CellFormat {
    pub fn is_default(&self) -> bool {
        *self == CellFormat::default()
    }
}

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug, Default)]
pub struct Cell {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub input: String,
    #[serde(default, skip_serializing_if = "CellFormat::is_default")]
    pub format: CellFormat,
}

/// A drawing shape on a sheet. Coordinates are sheet pixels (100 % zoom),
/// measured from the top-left corner of the sheet (cell A1 starts at 0, 0).
#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
pub struct Shape {
    pub id: u32,
    /// "rect", "ellipse", "line" or "arrow".
    #[serde(default)]
    pub kind: String,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub fill: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub line: String,
}

/// Shape kinds that can be drawn on a sheet.
pub const SHAPE_KINDS: &[&str] = &["rect", "ellipse", "line", "arrow"];

/// Diagrammarten: (id, label)
pub const CHART_KINDS: &[(&str, &str)] = &[("bar", "Säulen"), ("line", "Linien"), ("pie", "Kreis")];

/// Ein Diagramm auf einem Blatt (Säulen, Linien oder Kreis) über den Bereich
/// `r0..=r1` / `c0..=c1`. Position und Größe in Blatt-Pixeln wie bei [`Shape`].
#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
pub struct Chart {
    pub id: u32,
    #[serde(default = "chart_kind_default")]
    pub kind: String,
    pub r0: u32,
    pub c0: u32,
    pub r1: u32,
    pub c1: u32,
    #[serde(default)]
    pub x: f32,
    #[serde(default)]
    pub y: f32,
    #[serde(default)]
    pub w: f32,
    #[serde(default)]
    pub h: f32,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub title: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub x_title: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub y_title: String,
    #[serde(default = "chart_legend_default")]
    pub show_legend: bool,
    #[serde(default)]
    pub show_labels: bool,
}

fn chart_kind_default() -> String {
    "bar".to_string()
}

fn chart_legend_default() -> bool {
    true
}

/// Bedingte Formatierung für einen Bereich `[r1, c1, r2, c2]` (1-basiert,
/// Eckpunkte enthalten). Arten von Regeln:
/// - Zellwert-Regel (`op` = `greaterThan`, `lessThanOrEqual`, `between`, `equal` …)
/// - Text-Regel (`op` = `containsText`, `formulas[0]` = gesuchter Text)
/// - Farbskala (`op` = `colorScale`, `colors` = 2 oder 3 Farben von klein nach groß)
/// - Formel-Regel (`op` = `expression`, `formulas[0]` = Formel für die linke obere Zelle)
/// - Datenbalken (`op` = `dataBar`, `colors[0]` = Balkenfarbe)
/// - Symbolsatz (`op` = `iconSet`, `formulas` = Schwellen in Prozent, leer = 0/33/67)
#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
pub struct Conditional {
    pub range: [u32; 4],
    /// Operator: `greaterThan`, `lessThanOrEqual`, `between`, `equal`, `containsText`, `colorScale` usw.
    pub op: String,
    /// Vergleichswerte als Text (Zahlen oder Zeichenketten) bzw. der gesuchte Text.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub formulas: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fill: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub bold: bool,
    /// Farbskala: 2 oder 3 Farben `#rrggbb` von klein nach groß.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub colors: Vec<String>,
}

/// Operatoren, die bedingte Formatierungen auswerten und schreiben können.
pub const COND_OPS: &[&str] = &[
    "greaterThan",
    "greaterThanOrEqual",
    "lessThan",
    "lessThanOrEqual",
    "equal",
    "notEqual",
    "between",
    "notBetween",
];
/// Text-Regel: Der Zelltext enthält `formulas[0]` (Groß-/Kleinschreibung egal).
pub const COND_TEXT: &str = "containsText";
/// Farbskala-Regel: Farbverlauf aus `colors` über den Wertebereich.
pub const COND_SCALE: &str = "colorScale";
/// Formel-Regel: `formulas[0]` ist eine Bedingung (z. B. `B4>15000`), die für
/// die linke obere Zelle des Bereichs gilt und für jede weitere Zelle verschoben wird.
pub const COND_EXPR: &str = "expression";
/// Datenbalken-Regel: `colors[0]` ist die Balkenfarbe.
pub const COND_DATABAR: &str = "dataBar";
/// Symbolsatz-Regel: drei Zeichen (▲ grün, ● gelb, ▼ rot) nach Prozent-Schwellen.
pub const COND_ICONSET: &str = "iconSet";

/// Datenüberprüfung: Regel für einen Zellbereich (wie Excel „Datenüberprüfung“).
/// `kind`: `list`, `whole`, `decimal`, `textLength`, `date`, `custom`.
#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
pub struct DataValidation {
    pub range: [u32; 4],
    #[serde(default)]
    pub kind: String,
    /// Vergleich: `between`, `greaterThan`, `lessThan`, `equal`, `notEqual` …
    #[serde(default)]
    pub operator: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub formula1: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub formula2: String,
    #[serde(default = "dv_true", skip_serializing_if = "dv_is_true")]
    pub show_dropdown: bool,
    #[serde(default = "dv_true", skip_serializing_if = "dv_is_true")]
    pub show_error: bool,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub prompt_title: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub prompt: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub error_title: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub error: String,
    /// `stop`, `warning` oder `information`.
    #[serde(default = "dv_style_default")]
    pub error_style: String,
}

fn dv_true() -> bool {
    true
}
fn dv_is_true(v: &bool) -> bool {
    *v
}
fn dv_style_default() -> String {
    "stop".to_string()
}

impl Default for DataValidation {
    fn default() -> Self {
        Self {
            range: [1, 1, 1, 1],
            kind: "list".to_string(),
            operator: "between".to_string(),
            formula1: String::new(),
            formula2: String::new(),
            show_dropdown: true,
            show_error: true,
            prompt_title: String::new(),
            prompt: String::new(),
            error_title: String::new(),
            error: String::new(),
            error_style: "stop".to_string(),
        }
    }
}

impl DataValidation {
    pub fn contains(&self, row: u32, col: u32) -> bool {
        row >= self.range[0] && row <= self.range[2] && col >= self.range[1] && col <= self.range[3]
    }
    pub fn is_list(&self) -> bool {
        self.kind == "list"
    }
}

/// Zerlegt einen Text wie `A1:B5` (oder `A1`) in `[r1, c1, r2, c2]`; `$` und Blattnamen sind erlaubt.
pub fn parse_range_text(text: &str) -> Option<[u32; 4]> {
    let part = text.trim().rsplit('!').next().unwrap_or(text).trim().trim_matches('\'');
    let clean = part.replace('$', "");
    let clean = clean.trim();
    let mut it = clean.split(':');
    let a = parse_address(it.next()?)?;
    let b = match it.next() {
        Some(second) => parse_address(second)?,
        None => a,
    };
    if it.next().is_some() {
        return None;
    }
    Some([a.0.min(b.0), a.1.min(b.1), a.0.max(b.0), a.1.max(b.1)])
}

// ---------------------------------------------------------------------------
// Zeilen/Spalten einfügen und löschen (Formeln und Bereiche mitführen)
// ---------------------------------------------------------------------------

/// Strukturänderung auf einem Blatt: ganze Zeilen oder Spalten einfügen bzw. löschen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SheetOp {
    InsertRows { pos: u32, count: u32 },
    DeleteRows { pos: u32, count: u32 },
    InsertCols { pos: u32, count: u32 },
    DeleteCols { pos: u32, count: u32 },
}

impl SheetOp {
    pub fn is_row(self) -> bool {
        matches!(self, SheetOp::InsertRows { .. } | SheetOp::DeleteRows { .. })
    }
    pub fn is_insert(self) -> bool {
        matches!(self, SheetOp::InsertRows { .. } | SheetOp::InsertCols { .. })
    }
    pub fn pos_count(self) -> (u32, u32) {
        match self {
            SheetOp::InsertRows { pos, count }
            | SheetOp::DeleteRows { pos, count }
            | SheetOp::InsertCols { pos, count }
            | SheetOp::DeleteCols { pos, count } => (pos, count),
        }
    }
}

fn op_insert_1d(v: u32, pos: u32, count: u32) -> Option<u32> {
    if v >= pos {
        let n = v.checked_add(count)?;
        if n > MAX_ROWS { None } else { Some(n) }
    } else {
        Some(v)
    }
}

fn op_insert_1d_col(v: u32, pos: u32, count: u32) -> Option<u32> {
    if v >= pos {
        let n = v.checked_add(count)?;
        if n > MAX_COLS { None } else { Some(n) }
    } else {
        Some(v)
    }
}

fn op_delete_1d(v: u32, pos: u32, count: u32) -> Option<u32> {
    let end = pos.saturating_add(count).saturating_sub(1);
    if v < pos {
        Some(v)
    } else if v <= end {
        None
    } else {
        Some(v - count)
    }
}

fn op_map_point(v: u32, op: SheetOp) -> Option<u32> {
    let (pos, count) = op.pos_count();
    match op {
        SheetOp::InsertRows { .. } => op_insert_1d(v, pos, count),
        SheetOp::DeleteRows { .. } => op_delete_1d(v, pos, count),
        SheetOp::InsertCols { .. } => op_insert_1d_col(v, pos, count),
        SheetOp::DeleteCols { .. } => op_delete_1d(v, pos, count),
    }
}

fn op_interval(a: u32, b: u32, op: SheetOp) -> Option<Option<(u32, u32)>> {
    // Some(Some) = Bereich, Some(None) = leer, None = Grenze überschritten
    let (pos, count) = op.pos_count();
    let end = pos.saturating_add(count).saturating_sub(1);
    match op {
        SheetOp::InsertRows { .. } | SheetOp::InsertCols { .. } => {
            let max = if op.is_row() { MAX_ROWS } else { MAX_COLS };
            let (na, nb) = if pos <= a {
                (a.checked_add(count)?, b.checked_add(count)?)
            } else if pos <= b {
                (a, b.checked_add(count)?)
            } else {
                (a, b)
            };
            if na > max || nb > max {
                return None;
            }
            Some(Some((na, nb)))
        }
        SheetOp::DeleteRows { .. } | SheetOp::DeleteCols { .. } => {
            let na = if a < pos { Some(a) } else if a <= end { None } else { Some(a - count) };
            let nb = if b < pos { Some(b) } else if b <= end { None } else { Some(b - count) };
            match (na, nb) {
                (None, None) => Some(None),
                (Some(x), None) => Some(Some((x, pos.saturating_sub(1).max(x)))),
                (None, Some(y)) => Some(Some((pos.max(1).min(y), y))),
                (Some(x), Some(y)) => Some(Some((x, y))),
            }
        }
    }
}

/// Passt einen Bereich `[r1, c1, r2, c2]` an Einfügen/Löschen an.
/// `None` heißt: der Bereich ist vollständig gelöscht.
pub fn adjust_range_op(range: [u32; 4], op: SheetOp) -> Option<[u32; 4]> {
    let (r1, c1, r2, c2) = (range[0], range[1], range[2], range[3]);
    let (nr, nc) = match op {
        SheetOp::InsertRows { .. } | SheetOp::DeleteRows { .. } => {
            let r = op_interval(r1, r2, op)?;
            let Some((a, b)) = r else { return None };
            (Some((a, b)), Some((c1, c2)))
        }
        _ => {
            let c = op_interval(c1, c2, op)?;
            let Some((a, b)) = c else { return None };
            (Some((r1, r2)), Some((a, b)))
        }
    };
    let (ra, rb) = nr?;
    let (ca, cb) = nc?;
    Some([ra.min(rb), ca.min(cb), ra.max(rb), ca.max(cb)])
}

#[derive(Clone, Copy)]
struct RefPart {
    col_abs: bool,
    col: u32,
    row_abs: bool,
    row: u32,
}

fn parse_ref_part(chars: &[char], i: usize) -> Option<(RefPart, usize)> {
    let mut j = i;
    let col_abs = j < chars.len() && chars[j] == '$';
    if col_abs { j += 1; }
    let ls = j;
    while j < chars.len() && chars[j].is_ascii_alphabetic() && j - ls < 3 {
        j += 1;
    }
    if j == ls {
        return None;
    }
    let letters: String = chars[ls..j].iter().collect();
    let col = column_index(&letters)?;
    let row_abs = j < chars.len() && chars[j] == '$';
    if row_abs { j += 1; }
    let ds = j;
    let mut row: u64 = 0;
    while j < chars.len() && chars[j].is_ascii_digit() && j - ds < 8 {
        row = row * 10 + (chars[j] as u64 - '0' as u64);
        j += 1;
    }
    if j == ds || row == 0 || row > MAX_ROWS as u64 {
        return None;
    }
    let row = row as u32;
    if j < chars.len() {
        let cj = chars[j];
        if cj.is_alphanumeric() || matches!(cj, '_' | '(' | '!' | '$' | '.') {
            return None;
        }
    }
    Some((RefPart { col_abs, col, row_abs, row }, j))
}

fn transform_ref_part(part: RefPart, op: SheetOp) -> Option<RefPart> {
    let row = if op.is_row() { op_map_point(part.row, op) } else { Some(part.row) }?;
    let col = if op.is_row() { Some(part.col) } else { op_map_point(part.col, op) }?;
    Some(RefPart { row, col, ..part })
}

fn format_ref_part(p: RefPart) -> String {
    format!(
        "{}{}{}{}",
        if p.col_abs { "$" } else { "" },
        column_name(p.col),
        if p.row_abs { "$" } else { "" },
        p.row
    )
}

fn transform_ref_token(chars: &[char], i: usize, op: SheetOp) -> Option<(String, usize)> {
    let (p1, j) = parse_ref_part(chars, i)?;
    if j < chars.len() && chars[j] == ':' {
        if let Some((p2, k)) = parse_ref_part(chars, j + 1) {
            let rect = [
                p1.row.min(p2.row),
                p1.col.min(p2.col),
                p1.row.max(p2.row),
                p1.col.max(p2.col),
            ];
            return Some(match adjust_range_op(rect, op) {
                Some(nr) => {
                    let a = RefPart {
                        col_abs: p1.col_abs,
                        col: if p1.col <= p2.col { nr[1] } else { nr[3] },
                        row_abs: p1.row_abs,
                        row: if p1.row <= p2.row { nr[0] } else { nr[2] },
                    };
                    let b = RefPart {
                        col_abs: p2.col_abs,
                        col: if p2.col >= p1.col { nr[3] } else { nr[1] },
                        row_abs: p2.row_abs,
                        row: if p2.row >= p1.row { nr[2] } else { nr[0] },
                    };
                    (format!("{}:{}", format_ref_part(a), format_ref_part(b)), k)
                }
                None => ("#BEZUG!".to_string(), k),
            });
        }
    }
    Some(match transform_ref_part(p1, op) {
        Some(a) => (format_ref_part(a), j),
        None => ("#BEZUG!".to_string(), j),
    })
}

fn parse_sheet_qualifier(chars: &[char], i: usize) -> Option<(String, usize, String)> {
    if chars.get(i) == Some(&'\'') {
        let mut j = i + 1;
        let mut name = String::new();
        while j < chars.len() {
            if chars[j] == '\'' {
                if j + 1 < chars.len() && chars[j + 1] == '\'' {
                    name.push('\'');
                    j += 2;
                    continue;
                }
                j += 1;
                break;
            }
            name.push(chars[j]);
            j += 1;
        }
        if j < chars.len() && chars[j] == '!' {
            let raw: String = chars[i..=j].iter().collect();
            return Some((name, j + 1, raw));
        }
        return None;
    }
    let mut j = i;
    if !(chars.get(j).map(|c| c.is_ascii_alphabetic() || *c == '_').unwrap_or(false)) {
        return None;
    }
    while j < chars.len() && (chars[j].is_alphanumeric() || matches!(chars[j], '_' | '.')) {
        j += 1;
    }
    if j < chars.len() && chars[j] == '!' && j > i {
        let name: String = chars[i..j].iter().collect();
        let raw: String = chars[i..=j].iter().collect();
        return Some((name, j + 1, raw));
    }
    None
}

/// Passt Zellbezüge und Bereiche in einem Formeltext an eine Strukturänderung an.
/// `target` ist der Blattname, auf dem eingefügt/gelöscht wird; `current` das Blatt,
/// auf dem die Formel steht. Unqualifizierte Bezüge werden nur angepasst, wenn
/// `current` das Zielblatt ist; qualifizierte nur, wenn der Blattname `target` ist.
/// `$`-Markierungen bleiben erhalten; gelöschte Ziele werden zu `#BEZUG!`.
pub fn transform_refs(formula: &str, op: SheetOp, target: &str, current: &str) -> String {
    let chars: Vec<char> = formula.chars().collect();
    let n = chars.len();
    let apply_unqualified = current.trim_matches('\'').eq_ignore_ascii_case(target.trim_matches('\''));
    let mut out = String::new();
    let mut i = 0usize;
    while i < n {
        let ch = chars[i];
        if ch == '"' {
            out.push(ch);
            i += 1;
            while i < n {
                let c = chars[i];
                out.push(c);
                i += 1;
                if c == '"' {
                    if i < n && chars[i] == '"' {
                        out.push('"');
                        i += 1;
                    } else {
                        break;
                    }
                }
            }
            continue;
        }
        if ch == '\'' || ch.is_ascii_alphabetic() || ch == '_' {
            if let Some((name, after, raw)) = parse_sheet_qualifier(&chars, i) {
                let matches = name.eq_ignore_ascii_case(target.trim_matches('\''));
                if matches {
                    if let Some((tok, end)) = transform_ref_token(&chars, after, op) {
                        out.push_str(&raw);
                        out.push_str(&tok);
                        i = end;
                        continue;
                    }
                } else if let Some((_, j)) = parse_ref_part(&chars, after) {
                    out.push_str(&raw);
                    out.push_str(&chars[after..j].iter().collect::<String>());
                    if j < n && chars[j] == ':' {
                        if let Some((_, k)) = parse_ref_part(&chars, j + 1) {
                            out.push_str(&chars[j..k].iter().collect::<String>());
                            i = k;
                            continue;
                        }
                    }
                    i = j;
                    continue;
                } else {
                    out.push_str(&raw);
                    i = after;
                    continue;
                }
            }
        }
        let prev_ident = i > 0 && (chars[i - 1].is_alphanumeric() || matches!(chars[i - 1], '_' | '.' | '$'));
        if apply_unqualified && !prev_ident && (ch == '$' || ch.is_ascii_alphabetic()) {
            if let Some((tok, end)) = transform_ref_token(&chars, i, op) {
                out.push_str(&tok);
                i = end;
                continue;
            }
        }
        out.push(ch);
        i += 1;
    }
    out
}

fn move_keys(map: &BTreeMap<u32, f32>, op: SheetOp, is_row_map: bool) -> BTreeMap<u32, f32> {
    let mut out = BTreeMap::new();
    for (k, v) in map {
        let mapped = if is_row_map == op.is_row() { op_map_point(*k, op) } else { Some(*k) };
        if let Some(nk) = mapped {
            out.insert(nk, *v);
        }
    }
    out
}

/// Spalte/Zeile, in deren Zelle der Pixelpunkt `pos` auf der Achse liegt (1-basiert).
/// Berücksichtigt die Standardgröße und die sparsamen Breiten-/Höhen-Overrides.
fn axis_anchor(map: &BTreeMap<u32, f32>, default: f32, max: u32, pos: f32) -> u32 {
    let mut cur = 0.0f32;
    let mut cell = 1u32;
    for (&k, &size) in map {
        if k < cell || k > max {
            continue;
        }
        let gap = (k - cell) as f32 * default;
        if pos < cur + gap {
            let extra = ((pos - cur) / default).floor().max(0.0) as u32;
            return (cell + extra).min(max);
        }
        cur += gap;
        if pos < cur + size {
            return k;
        }
        cur += size;
        cell = k + 1;
    }
    let extra = ((pos - cur) / default).floor().max(0.0) as u32;
    (cell + extra).min(max)
}

/// Gesamte Pixelgröße der Zellen `pos ..= pos+count-1` auf einer Achse.
fn axis_span_size(map: &BTreeMap<u32, f32>, default: f32, pos: u32, count: u32) -> f32 {
    if count == 0 {
        return 0.0;
    }
    let end = pos.saturating_add(count - 1);
    let mut total = count as f32 * default;
    for (_, &size) in map.range(pos..=end) {
        total += size - default;
    }
    total
}

/// Verschiebt eine Objektkoordinate (x oder y) mit ihrer Ankerzelle.
/// `None` heißt: die Ankerzeile/-spalte wurde gelöscht, das Objekt verschwindet.
fn move_object_axis(map: &BTreeMap<u32, f32>, default: f32, max: u32, coord: f32, insert: bool, pos: u32, count: u32) -> Option<f32> {
    let anchor = axis_anchor(map, default, max, coord);
    if insert {
        if anchor >= pos {
            Some(coord + count as f32 * default)
        } else {
            Some(coord)
        }
    } else {
        let end = pos.saturating_add(count - 1);
        if anchor >= pos && anchor <= end {
            None
        } else if anchor > end {
            Some(coord - axis_span_size(map, default, pos, count))
        } else {
            Some(coord)
        }
    }
}

/// Verschiebt Formen und Diagramme mit den Zellen; Diagrammdatenbereiche werden
/// zusätzlich angepasst. Objekte, deren Ankerzeile/-spalte gelöscht wird, fallen weg.
fn apply_objects_op(sh: &mut Sheet, op: SheetOp) {
    let (pos, count) = op.pos_count();
    let cw = sh.col_widths.clone();
    let rh = sh.row_heights.clone();
    let insert = op.is_insert();
    let is_row = op.is_row();
    let shapes = std::mem::take(&mut sh.shapes);
    sh.shapes = shapes
        .into_iter()
        .filter_map(|mut s| {
            let nx = if is_row { Some(s.x) } else { move_object_axis(&cw, DEFAULT_COL_WIDTH, MAX_COLS, s.x, insert, pos, count) }?;
            let ny = if is_row { move_object_axis(&rh, DEFAULT_ROW_HEIGHT, MAX_ROWS, s.y, insert, pos, count) } else { Some(s.y) }?;
            s.x = nx;
            s.y = ny;
            Some(s)
        })
        .collect();
    let charts = std::mem::take(&mut sh.charts);
    sh.charts = charts
        .into_iter()
        .filter_map(|mut ch| {
            let nx = if is_row { Some(ch.x) } else { move_object_axis(&cw, DEFAULT_COL_WIDTH, MAX_COLS, ch.x, insert, pos, count) }?;
            let ny = if is_row { move_object_axis(&rh, DEFAULT_ROW_HEIGHT, MAX_ROWS, ch.y, insert, pos, count) } else { Some(ch.y) }?;
            // Diagrammbereiche sind 0-basiert gespeichert; adjust_range_op arbeitet 1-basiert.
            let nr = adjust_range_op([ch.r0 + 1, ch.c0 + 1, ch.r1 + 1, ch.c1 + 1], op)?;
            ch.r0 = nr[0].saturating_sub(1);
            ch.c0 = nr[1].saturating_sub(1);
            ch.r1 = nr[2].saturating_sub(1);
            ch.c1 = nr[3].saturating_sub(1);
            ch.x = nx;
            ch.y = ny;
            Some(ch)
        })
        .collect();
}

impl Workbook {
    /// Führt eine Strukturänderung auf `sheet` aus: Zellen, Formate, Breiten/Höhen,
    /// Verbünde, Druckbereich, Formen, Diagramme, bedingte Formatierungen (inkl. Datenbalken),
    /// Datenüberprüfungen und Pivot-Quellen wandern mit; Formeln auf allen Blättern
    /// werden angepasst. Pivot-Blätter werden danach automatisch neu gerechnet, sofern
    /// die Quelle nicht zu groß ist. Rückgängig/Wiederholen erledigt die Oberfläche per Snapshot.
    pub fn apply_sheet_op(&mut self, sheet: usize, op: SheetOp) {
        if sheet >= self.sheets.len() {
            return;
        }
        let (pos, count) = op.pos_count();
        if count == 0 || pos == 0 {
            return;
        }
        if op.is_row() && (pos > MAX_ROWS || pos + count - 1 > MAX_ROWS) {
            return;
        }
        if !op.is_row() && (pos > MAX_COLS || pos + count - 1 > MAX_COLS) {
            return;
        }
        let target = self.sheets[sheet].name.clone();
        {
            let sh = &mut self.sheets[sheet];
            let old_cells = std::mem::take(&mut sh.cells);
            let mut new_cells = BTreeMap::new();
            for ((r, c), cell) in old_cells {
                let nr = if op.is_row() { op_map_point(r, op) } else { Some(r) };
                let nc = if !op.is_row() { op_map_point(c, op) } else { Some(c) };
                if let (Some(nr), Some(nc)) = (nr, nc) {
                    new_cells.insert((nr, nc), cell);
                }
            }
            sh.cells = new_cells;
            apply_objects_op(sh, op);
            sh.col_widths = move_keys(&sh.col_widths, op, false);
            sh.row_heights = move_keys(&sh.row_heights, op, true);
            sh.hidden_rows.clear();
            sh.merges = sh.merges.iter().filter_map(|r| adjust_range_op(*r, op)).collect();
            if let Some(pa) = sh.print_area {
                sh.print_area = adjust_range_op(pa, op);
            }
            let mut conds = Vec::new();
            for mut c in sh.conditionals.drain(..) {
                let Some(nr) = adjust_range_op(c.range, op) else { continue };
                c.range = nr;
                for f in c.formulas.iter_mut() {
                    *f = transform_refs(f, op, &target, &target);
                }
                conds.push(c);
            }
            sh.conditionals = conds;
            let mut vals = Vec::new();
            for mut v in sh.validations.drain(..) {
                let Some(nr) = adjust_range_op(v.range, op) else { continue };
                v.range = nr;
                v.formula1 = transform_refs(&v.formula1, op, &target, &target);
                v.formula2 = transform_refs(&v.formula2, op, &target, &target);
                vals.push(v);
            }
            sh.validations = vals;
        }
        let len = self.sheets.len();
        let mut recalc_pivots: Vec<usize> = Vec::new();
        for si in 0..len {
            let current = self.sheets[si].name.clone();
            {
                let sh = &mut self.sheets[si];
                for cell in sh.cells.values_mut() {
                    if cell.input.starts_with('=') {
                        cell.input = transform_refs(&cell.input, op, &target, &current);
                    }
                }
                if si != sheet {
                    for c in sh.conditionals.iter_mut() {
                        for f in c.formulas.iter_mut() {
                            *f = transform_refs(f, op, &target, &current);
                        }
                    }
                }
            }
            let mut drop_pivot = false;
            if let Some(p) = self.sheets[si].pivot.as_mut() {
                if p.source_sheet.eq_ignore_ascii_case(&target) {
                    let range = [p.r0, p.c0, p.r1, p.c1];
                    match adjust_range_op(range, op) {
                        Some(nr) => {
                            p.r0 = nr[0];
                            p.c0 = nr[1];
                            p.r1 = nr[2];
                            p.c1 = nr[3];
                            recalc_pivots.push(si);
                        }
                        None => drop_pivot = true,
                    }
                }
            }
            if drop_pivot {
                self.sheets[si].pivot = None;
                self.sheets[si].pivot_stale = false;
            }
        }
        for si in recalc_pivots {
            let Some(spec) = self.sheets[si].pivot.clone() else { continue };
            if pivot_auto_too_large(&spec) {
                self.sheets[si].pivot_stale = true;
                continue;
            }
            let mut engine = Engine::new();
            match pivot_compute(&mut engine, self, &spec.source_sheet, &spec) {
                Ok(res) => {
                    pivot_write_sheet(&mut self.sheets[si], &res);
                }
                Err(_) => {
                    self.sheets[si].pivot_stale = true;
                }
            }
        }
    }

    pub fn insert_rows(&mut self, sheet: usize, pos: u32, count: u32) {
        self.apply_sheet_op(sheet, SheetOp::InsertRows { pos, count });
    }
    pub fn delete_rows(&mut self, sheet: usize, pos: u32, count: u32) {
        self.apply_sheet_op(sheet, SheetOp::DeleteRows { pos, count });
    }
    pub fn insert_cols(&mut self, sheet: usize, pos: u32, count: u32) {
        self.apply_sheet_op(sheet, SheetOp::InsertCols { pos, count });
    }
    pub fn delete_cols(&mut self, sheet: usize, pos: u32, count: u32) {
        self.apply_sheet_op(sheet, SheetOp::DeleteCols { pos, count });
    }
}

/// Text einer Auswahlliste, wie er in der Datei steht (`"A,B,C"` oder `$A$1:$A$3`),
/// in die Form für das Eingabefeld: `A;B;C` bzw. der Bereich.
pub fn dv_list_input_text(formula1: &str) -> String {
    let f = formula1.trim();
    if f.starts_with('"') && f.ends_with('"') && f.len() >= 2 {
        let inner = &f[1..f.len() - 1];
        inner.split(|c| c == ',' || c == ';').map(|s| s.trim()).filter(|s| !s.is_empty()).collect::<Vec<_>>().join(";")
    } else {
        f.to_string()
    }
}

/// Werte einer Auswahlliste (feste Werte oder Zellbereich).
pub fn dv_list_values(wb: &Workbook, engine: &mut Engine, sheet: usize, rule: &DataValidation) -> Vec<String> {
    let f = rule.formula1.trim();
    if f.starts_with('"') && f.ends_with('"') && f.len() >= 2 {
        let inner = &f[1..f.len() - 1];
        return inner.split(|c| c == ',' || c == ';').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
    }
    if let Some(range) = parse_range_text(f) {
        let mut out = Vec::new();
        let max = 500usize;
        for r in range[0]..=range[2] {
            for c in range[1]..=range[3] {
                if out.len() >= max {
                    return out;
                }
                let raw = wb.sheets.get(sheet).map(|s| s.input(r, c)).unwrap_or("");
                let txt = if raw.trim().is_empty() {
                    String::new()
                } else {
                    engine.display(wb, sheet, r, c)
                };
                if !txt.trim().is_empty() {
                    out.push(txt);
                }
            }
        }
        return out;
    }
    // Fällt auf feste Werte mit Komma/Semikolon zurück (z. B. ohne Anführungszeichen importiert).
    f.split(|c| c == ',' || c == ';').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect()
}

fn dv_number(text: &str) -> Option<f64> {
    let t = text.trim();
    if t.is_empty() {
        return None;
    }
    if let Ok(v) = t.replace(',', ".").parse::<f64>() {
        return Some(v);
    }
    parse_datetime_literal(t).map(|(v, _)| v)
}

fn dv_compare(v: f64, op: &str, a: f64, b: Option<f64>) -> bool {
    match op {
        "between" | "notBetween" => {
            let (lo, hi) = (a.min(b.unwrap_or(a)), a.max(b.unwrap_or(a)));
            let inside = v >= lo - 1e-9 && v <= hi + 1e-9;
            if op == "notBetween" { !inside } else { inside }
        }
        "greaterThan" => v > a,
        "greaterThanOrEqual" => v >= a,
        "lessThan" => v < a,
        "lessThanOrEqual" => v <= a,
        "equal" => (v - a).abs() < 1e-9,
        "notEqual" => (v - a).abs() >= 1e-9,
        _ => true,
    }
}

fn hex_rgb8(c: &str) -> Option<(f32, f32, f32)> {
    let v = c.trim().trim_start_matches('#');
    if v.len() != 6 || !v.chars().all(|ch| ch.is_ascii_hexdigit()) {
        return None;
    }
    let p = |i: usize| u8::from_str_radix(&v[i..i + 2], 16).ok().map(|b| b as f32);
    Some((p(0)?, p(2)?, p(4)?))
}

/// Mischt zwei Farben `#rrggbb`: `t` = 0 ergibt `a`, `t` = 1 ergibt `b`.
pub fn mix_hex(a: &str, b: &str, t: f32) -> String {
    let (Some((r1, g1, b1)), Some((r2, g2, b2))) = (hex_rgb8(a), hex_rgb8(b)) else {
        return a.to_string();
    };
    let t = t.clamp(0.0, 1.0);
    let m = |x: f32, y: f32| (x + (y - x) * t).round().clamp(0.0, 255.0) as u8;
    format!("#{:02x}{:02x}{:02x}", m(r1, r2), m(g1, g2), m(b1, b2))
}

impl Conditional {
    pub fn operator(&self) -> &'static str {
        COND_OPS.iter().find(|o| **o == self.op).copied().unwrap_or("greaterThan")
    }

    pub fn is_color_scale(&self) -> bool {
        self.op == COND_SCALE
    }

    pub fn is_text_rule(&self) -> bool {
        self.op == COND_TEXT
    }

    pub fn is_expression(&self) -> bool {
        self.op == COND_EXPR
    }

    pub fn is_data_bar(&self) -> bool {
        self.op == COND_DATABAR
    }

    pub fn is_icon_set(&self) -> bool {
        self.op == COND_ICONSET
    }

    /// Balkenfarbe der Datenbalken-Regel (Vorgabe: Blau).
    pub fn bar_color(&self) -> String {
        self.colors.first().cloned().unwrap_or_else(|| "#638ec6".to_string())
    }

    /// Mindest- und Höchstwert einer Datenbalken-Regel (`None` = automatisch
    /// aus dem kleinsten bzw. größten Wert des Bereichs). Gespeichert in
    /// `formulas[0]` und `formulas[1]` (leer = automatisch).
    pub fn bar_bounds(&self) -> (Option<f64>, Option<f64>) {
        let get = |i: usize| {
            self.formulas
                .get(i)
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .and_then(|s| parse_number(&s))
        };
        (get(0), get(1))
    }

    /// Schwellen eines Symbolsatz in Prozent `[von, gelb ab, grün ab]`; Vorgabe 0/33/67.
    pub fn icon_thresholds(&self) -> [f64; 3] {
        let get = |i: usize, def: f64| self.formulas.get(i).and_then(|s| parse_number(s)).unwrap_or(def);
        [get(0, 0.0), get(1, 33.0), get(2, 67.0)]
    }

    /// True, wenn die Regel auf den Wert zutrifft (Zellwert- und Text-Regeln).
    pub fn matches(&self, v: &Value) -> bool {
        if self.op == COND_TEXT {
            let needle = self.formulas.first().map(|s| s.trim().trim_matches('"')).unwrap_or("");
            if needle.is_empty() {
                return false;
            }
            let hay = match v {
                Value::Text(t) => t.clone(),
                Value::Number(n) => {
                    if n.fract().abs() < 1e-12 {
                        format!("{}", *n as i64)
                    } else {
                        format!("{n}")
                    }
                }
                Value::Bool(b) => bool_text(*b),
                Value::Empty => return false,
            };
            return hay.to_lowercase().contains(&needle.to_lowercase());
        }
        if self.op == COND_SCALE || self.op == COND_EXPR || self.op == COND_DATABAR || self.op == COND_ICONSET {
            return false;
        }
        let operand = |i: usize| self.formulas.get(i).and_then(|s| parse_number(s));
        let n = match v {
            Value::Number(n) => *n,
            Value::Bool(b) => {
                if *b {
                    1.0
                } else {
                    0.0
                }
            }
            Value::Empty => {
                return matches!(self.op.as_str(), "equal") && self.formulas.first().map(|s| s.trim().is_empty()).unwrap_or(false);
            }
            Value::Text(t) => {
                if matches!(self.op.as_str(), "equal" | "notEqual") {
                    let eq = self.formulas.first().map(|f| f.trim().trim_matches('"').eq_ignore_ascii_case(t.trim())).unwrap_or(false);
                    return if self.op == "equal" { eq } else { !eq };
                }
                match parse_number(t) {
                    Some(x) => x,
                    None => return false,
                }
            }
        };
        let a = operand(0).unwrap_or(0.0);
        match self.op.as_str() {
            "greaterThan" => n > a,
            "greaterThanOrEqual" => n >= a,
            "lessThan" => n < a,
            "lessThanOrEqual" => n <= a,
            "equal" => (n - a).abs() < 1e-9,
            "notEqual" => (n - a).abs() >= 1e-9,
            "between" | "notBetween" => {
                let b = operand(1).unwrap_or(a);
                let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
                if self.op == "between" {
                    n >= lo && n <= hi
                } else {
                    n < lo || n > hi
                }
            }
            _ => false,
        }
    }

    /// Farbe einer Farbskala-Regel für den Wert `n` im Wertebereich `lo..=hi`.
    pub fn scale_color(&self, n: f64, lo: f64, hi: f64) -> Option<String> {
        if !self.is_color_scale() || self.colors.is_empty() {
            return None;
        }
        let t = if hi - lo <= 1e-12 { 0.5 } else { ((n - lo) / (hi - lo)).clamp(0.0, 1.0) as f32 };
        match self.colors.len() {
            1 => Some(self.colors[0].clone()),
            2 => Some(mix_hex(&self.colors[0], &self.colors[1], t)),
            _ => {
                if t <= 0.5 {
                    Some(mix_hex(&self.colors[0], &self.colors[1], t * 2.0))
                } else {
                    Some(mix_hex(&self.colors[1], &self.colors[2], (t - 0.5) * 2.0))
                }
            }
        }
    }
}

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
pub struct Sheet {
    pub name: String,
    #[serde(default, with = "map_as_vec")]
    pub cells: BTreeMap<(u32, u32), Cell>,
    #[serde(default, with = "map_as_vec", skip_serializing_if = "BTreeMap::is_empty")]
    pub col_widths: BTreeMap<u32, f32>,
    #[serde(default, with = "map_as_vec", skip_serializing_if = "BTreeMap::is_empty")]
    pub row_heights: BTreeMap<u32, f32>,
    /// Drawn shapes, in z-order (last = on top).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub shapes: Vec<Shape>,
    /// Verbundene Zellen als `[r1, c1, r2, c2]` (1-basiert, Eckpunkte enthalten).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub merges: Vec<[u32; 4]>,
    /// Druckbereich als `[r1, c1, r2, c2]` (1-basiert, Eckpunkte enthalten);
    /// `None` heißt: ganzes Blatt drucken.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub print_area: Option<[u32; 4]>,
    /// Diagramme auf dem Blatt.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub charts: Vec<Chart>,
    /// Bedingte Formatierungen.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub conditionals: Vec<Conditional>,
    /// Datenüberprüfungen (Regeln je Zellbereich).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub validations: Vec<DataValidation>,
    /// Inhalte, die beim Import nicht übernommen wurden und deshalb auch
    /// nicht exportiert werden können (z. B. "Datenüberprüfungen").
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unsupported: Vec<String>,
    /// Blatt ist ausgeblendet (`state="hidden"` in Excel): nicht in der
    /// Blattleiste und nicht im Druck, bleibt aber in der Datei erhalten.
    #[serde(default, skip_serializing_if = "is_false")]
    pub hidden: bool,
    /// Zeilen, die ein Autofilter gerade ausblendet. Nur für die Anzeige:
    /// wird nicht gespeichert, nicht exportiert und nicht gedruckt.
    #[serde(skip)]
    pub hidden_rows: BTreeSet<u32>,
    /// Verknüpfung dieses Blatts mit einer Pivot-Auswertung (Quelle, Felder, Rechenart).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pivot: Option<PivotSpec>,
    /// Die Pivot-Auswertung konnte nach einer Quelländerung nicht automatisch
    /// neu gerechnet werden; die angezeigten Zahlen sind möglicherweise alt.
    #[serde(default, skip_serializing_if = "is_false")]
    pub pivot_stale: bool,
}

impl Sheet {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            cells: BTreeMap::new(),
            col_widths: BTreeMap::new(),
            row_heights: BTreeMap::new(),
            shapes: Vec::new(),
            merges: Vec::new(),
            print_area: None,
            charts: Vec::new(),
            conditionals: Vec::new(),
            validations: Vec::new(),
            unsupported: Vec::new(),
            hidden: false,
            hidden_rows: BTreeSet::new(),
            pivot: None,
            pivot_stale: false,
        }
    }

    /// Adds a shape of `kind` with its top-left corner at sheet position (x, y).
    /// Returns the new shape id, or 0 for an unknown kind.
    pub fn add_shape(&mut self, kind: &str, x: f32, y: f32) -> u32 {
        if !SHAPE_KINDS.contains(&kind) {
            return 0;
        }
        let (w, h) = match kind {
            "ellipse" => (140.0, 100.0),
            "line" | "arrow" => (170.0, 44.0),
            _ => (180.0, 100.0),
        };
        let id = self.shapes.iter().map(|s| s.id).max().unwrap_or(0) + 1;
        let fill = if kind == "rect" || kind == "ellipse" { "#dbe5f4" } else { "" };
        self.shapes.push(Shape { id, kind: kind.to_string(), x, y, w, h, fill: fill.to_string(), line: "#2b579a".to_string() });
        id
    }

    pub fn shape(&self, id: u32) -> Option<&Shape> {
        self.shapes.iter().find(|s| s.id == id)
    }

    pub fn shape_mut(&mut self, id: u32) -> Option<&mut Shape> {
        self.shapes.iter_mut().find(|s| s.id == id)
    }

    pub fn remove_shape(&mut self, id: u32) -> bool {
        let before = self.shapes.len();
        self.shapes.retain(|s| s.id != id);
        self.shapes.len() != before
    }

    /// Moves a shape to the front (on top) or to the back.
    pub fn reorder_shape(&mut self, id: u32, front: bool) -> bool {
        let Some(pos) = self.shapes.iter().position(|s| s.id == id) else {
            return false;
        };
        let shape = self.shapes.remove(pos);
        if front {
            self.shapes.push(shape);
        } else {
            self.shapes.insert(0, shape);
        }
        true
    }
    /// Erste Datenüberprüfung, die die Zelle enthält.
    pub fn validation_at(&self, row: u32, col: u32) -> Option<(usize, &DataValidation)> {
        self.validations.iter().enumerate().find(|(_, v)| v.contains(row, col))
    }
    pub fn input(&self, row: u32, col: u32) -> &str {
        self.cells.get(&(row, col)).map(|c| c.input.as_str()).unwrap_or("")
    }
    pub fn format(&self, row: u32, col: u32) -> CellFormat {
        self.cells.get(&(row, col)).map(|c| c.format.clone()).unwrap_or_default()
    }
    pub fn column_width(&self, col: u32) -> f32 {
        self.col_widths.get(&col).copied().unwrap_or(DEFAULT_COL_WIDTH)
    }
    pub fn row_height(&self, row: u32) -> f32 {
        if self.hidden_rows.contains(&row) {
            return 0.0;
        }
        self.row_heights.get(&row).copied().unwrap_or(DEFAULT_ROW_HEIGHT)
    }
    /// Blendet Zeilen aus oder wieder ein (Autofilter); die Inhalte bleiben erhalten.
    pub fn set_hidden_rows(&mut self, rows: &[u32]) {
        self.hidden_rows = rows.iter().copied().collect();
    }
    /// Verbundener Bereich, dessen linke obere Zelle (r, c) ist.
    pub fn merge_at(&self, r: u32, c: u32) -> Option<[u32; 4]> {
        self.merges.iter().copied().find(|m| m[0] == r && m[1] == c)
    }
    /// Verbundener Bereich, der (r, c) enthält (auch als Eckzelle).
    pub fn merge_containing(&self, r: u32, c: u32) -> Option<[u32; 4]> {
        self.merges.iter().copied().find(|m| r >= m[0] && r <= m[2] && c >= m[1] && c <= m[3])
    }
    /// Liegt (r, c) in einem verbundenen Bereich (auch als Eckzelle)?
    pub fn merge_covers(&self, r: u32, c: u32) -> bool {
        self.merges.iter().any(|m| r >= m[0] && r <= m[2] && c >= m[1] && c <= m[3])
    }
}

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
pub struct Workbook {
    #[serde(default = "calc_format_id")]
    pub format: String,
    #[serde(default = "calc_version_id")]
    pub version: u32,
    #[serde(default)]
    pub name: String,
    pub sheets: Vec<Sheet>,
    #[serde(default)]
    pub active: usize,
    /// Marks generated sample content (for example `calc-sample@1`) so the
    /// app can re-localize it when the interface language changes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub i18n_sample: Option<String>,
}

fn calc_format_id() -> String {
    CALC_FORMAT.to_string()
}
fn calc_version_id() -> u32 {
    CALC_VERSION
}

impl Default for Workbook {
    fn default() -> Self {
        Self { format: calc_format_id(), version: calc_version_id(), name: crate::i18n::t("Arbeitsmappe1"), sheets: vec![Sheet::new(&crate::i18n::t("Tabelle1"))], active: 0, i18n_sample: None }
    }
}

pub fn valid_sheet_name(name: &str) -> Result<(), String> {
    let n = name.trim();
    if n.is_empty() {
        return Err("Der Blattname darf nicht leer sein.".into());
    }
    if n.chars().count() > 31 {
        return Err("Der Blattname darf höchstens 31 Zeichen lang sein.".into());
    }
    if n.chars().any(|c| matches!(c, '[' | ']' | ':' | '*' | '?' | '/' | '\\')) {
        return Err("Der Blattname enthält ein unzulässiges Zeichen ([ ] : * ? / \\).".into());
    }
    Ok(())
}

impl Workbook {
    pub fn sheet(&self) -> &Sheet {
        &self.sheets[self.active.min(self.sheets.len() - 1)]
    }
    pub fn sheet_mut(&mut self) -> &mut Sheet {
        let i = self.active.min(self.sheets.len() - 1);
        &mut self.sheets[i]
    }
    pub fn sheet_index(&self) -> usize {
        self.active.min(self.sheets.len() - 1)
    }

    fn entry_mut(&mut self, sheet: usize, row: u32, col: u32) -> &mut Cell {
        self.sheets[sheet].cells.entry((row, col)).or_default()
    }

    /// Set raw input of a cell. Empty input with default format removes the cell.
    pub fn set_input(&mut self, sheet: usize, row: u32, col: u32, input: &str) {
        if row == 0 || col == 0 || row > MAX_ROWS || col > MAX_COLS || sheet >= self.sheets.len() {
            return;
        }
        let has_format = self.sheets[sheet].cells.get(&(row, col)).map(|c| !c.format.is_default()).unwrap_or(false);
        if input.is_empty() && !has_format {
            self.sheets[sheet].cells.remove(&(row, col));
        } else {
            self.entry_mut(sheet, row, col).input = input.to_string();
        }
    }

    pub fn set_format(&mut self, sheet: usize, row: u32, col: u32, format: CellFormat) {
        if row == 0 || col == 0 || row > MAX_ROWS || col > MAX_COLS || sheet >= self.sheets.len() {
            return;
        }
        if format.is_default() {
            if let Some(cell) = self.sheets[sheet].cells.get_mut(&(row, col)) {
                cell.format = CellFormat::default();
                if cell.input.is_empty() {
                    self.sheets[sheet].cells.remove(&(row, col));
                }
            }
        } else {
            self.sheets[sheet].cells.entry((row, col)).or_default().format = format;
        }
    }

    /// Apply a modification to a cell format.
    pub fn update_format<F: FnOnce(&mut CellFormat)>(&mut self, sheet: usize, row: u32, col: u32, f: F) {
        if row == 0 || col == 0 || row > MAX_ROWS || col > MAX_COLS || sheet >= self.sheets.len() {
            return;
        }
        let mut fmt = self.sheets[sheet].cells.get(&(row, col)).map(|c| c.format.clone()).unwrap_or_default();
        f(&mut fmt);
        if fmt.is_default() {
            if let Some(cell) = self.sheets[sheet].cells.get_mut(&(row, col)) {
                cell.format = CellFormat::default();
                if cell.input.is_empty() {
                    self.sheets[sheet].cells.remove(&(row, col));
                }
            }
        } else {
            self.sheets[sheet].cells.entry((row, col)).or_default().format = fmt;
        }
    }

    pub fn set_column_width(&mut self, sheet: usize, col: u32, width: f32) {
        if sheet >= self.sheets.len() || col == 0 || col > MAX_COLS {
            return;
        }
        let w = width.clamp(24.0, 600.0);
        if (w - DEFAULT_COL_WIDTH).abs() < 0.5 {
            self.sheets[sheet].col_widths.remove(&col);
        } else {
            self.sheets[sheet].col_widths.insert(col, w);
        }
    }

    pub fn set_row_height(&mut self, sheet: usize, row: u32, height: f32) {
        if sheet >= self.sheets.len() || row == 0 || row > MAX_ROWS {
            return;
        }
        let h = height.clamp(12.0, 400.0);
        if (h - DEFAULT_ROW_HEIGHT).abs() < 0.5 {
            self.sheets[sheet].row_heights.remove(&row);
        } else {
            self.sheets[sheet].row_heights.insert(row, h);
        }
    }

    pub fn add_sheet(&mut self, name: &str) -> Result<usize, String> {
        valid_sheet_name(name)?;
        if self.sheets.iter().any(|s| s.name.eq_ignore_ascii_case(name.trim())) {
            return Err(format!("Ein Blatt mit dem Namen „{}“ existiert bereits.", name.trim()));
        }
        self.sheets.push(Sheet::new(name.trim()));
        Ok(self.sheets.len() - 1)
    }

    pub fn remove_sheet(&mut self, index: usize) -> Result<(), String> {
        if self.sheets.len() <= 1 {
            return Err("Die Arbeitsmappe muss mindestens ein Blatt enthalten.".into());
        }
        if index >= self.sheets.len() {
            return Err("Blatt nicht gefunden.".into());
        }
        self.sheets.remove(index);
        if self.active >= self.sheets.len() {
            self.active = self.sheets.len() - 1;
        }
        Ok(())
    }

    pub fn rename_sheet(&mut self, index: usize, name: &str) -> Result<(), String> {
        valid_sheet_name(name)?;
        if index >= self.sheets.len() {
            return Err("Blatt nicht gefunden.".into());
        }
        if self.sheets.iter().enumerate().any(|(i, s)| i != index && s.name.eq_ignore_ascii_case(name.trim())) {
            return Err(format!("Ein Blatt mit dem Namen „{}“ existiert bereits.", name.trim()));
        }
        self.sheets[index].name = name.trim().to_string();
        Ok(())
    }

    /// Bounding box `(max_row, max_col)` of cells that hold input.
    pub fn used_bounds(&self, sheet: usize) -> (u32, u32) {
        let mut max_r = 0;
        let mut max_c = 0;
        if let Some(sh) = self.sheets.get(sheet) {
            for (&(r, c), cell) in &sh.cells {
                if !cell.input.trim().is_empty() {
                    max_r = max_r.max(r);
                    max_c = max_c.max(c);
                }
            }
        }
        (max_r, max_c)
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    pub fn from_json(json: &str) -> Result<Workbook, String> {
        if !json.trim_start_matches('\u{feff}').trim_start().starts_with('{') {
            return Err("Die Datei ist beschädigt oder keine gültige Calc-Arbeitsmappe.".to_string());
        }
        let mut wb: Workbook = serde_json::from_str(json)
            .map_err(|_| "Die Datei ist beschädigt oder keine gültige Calc-Arbeitsmappe.".to_string())?;
        if wb.format != CALC_FORMAT {
            return Err(format!("Die Datei gehört zu einem anderen Programm (Format „{}“).", wb.format));
        }
        if wb.sheets.is_empty() {
            wb.sheets.push(Sheet::new(&crate::i18n::t("Tabelle1")));
        }
        wb.sanitize_loaded();
        Ok(wb)
    }

    /// Clean untrusted workbook data after loading from JSON or importing .xlsx.
    /// Drops out-of-range cells and formats, and limits expensive collections
    /// (charts, merges, conditional rules, row heights, shapes) so a crafted
    /// file cannot freeze the app.
    pub fn sanitize_loaded(&mut self) {
        if self.sheets.is_empty() {
            return;
        }
        if self.sheets.len() > MAX_SHEETS {
            self.sheets.truncate(MAX_SHEETS);
        }
        if self.active >= self.sheets.len() {
            self.active = 0;
        }
        let mut cell_budget = MAX_CELLS_PER_WORKBOOK;
        for sh in &mut self.sheets {
            sh.cells.retain(|(r, c), cell| {
                if *r == 0 || *c == 0 || *r > MAX_ROWS || *c > MAX_COLS {
                    return false;
                }
                crate::safety::clean_color(&mut cell.format.color);
                crate::safety::clean_color(&mut cell.format.fill);
                true
            });
            // Cap stored cells per sheet and across the workbook (BTreeMap order
            // keeps the first rows/columns deterministically).
            let keep = sh.cells.len().min(MAX_CELLS_PER_SHEET).min(cell_budget);
            if sh.cells.len() > keep {
                sh.cells = std::mem::take(&mut sh.cells).into_iter().take(keep).collect();
            }
            cell_budget -= sh.cells.len();
            sh.col_widths.retain(|c, w| *c >= 1 && *c <= MAX_COLS && w.is_finite());
            for w in sh.col_widths.values_mut() {
                *w = w.clamp(24.0, 600.0);
            }
            sh.row_heights.retain(|r, h| *r >= 1 && *r <= MAX_ROWS && h.is_finite());
            if sh.row_heights.len() > MAX_ROW_HEIGHTS {
                sh.row_heights = std::mem::take(&mut sh.row_heights).into_iter().take(MAX_ROW_HEIGHTS).collect();
            }
            for h in sh.row_heights.values_mut() {
                *h = h.clamp(12.0, 400.0);
            }
            sh.shapes.truncate(MAX_SHAPES_PER_SHEET);
            for shape in &mut sh.shapes {
                if !shape.fill.trim().is_empty() {
                    crate::safety::clean_color_or(&mut shape.fill, "");
                }
                if !shape.line.trim().is_empty() {
                    crate::safety::clean_color_or(&mut shape.line, "#2b579a");
                }
            }
            // Merge ranges: normalize corners, clamp to sheet bounds, cap count.
            let mut merges = Vec::new();
            for m in sh.merges.drain(..) {
                if merges.len() >= MAX_MERGES_PER_SHEET {
                    break;
                }
                let (r1, r2) = (m[0].min(m[2]), m[0].max(m[2]));
                let (c1, c2) = (m[1].min(m[3]), m[1].max(m[3]));
                if r1 == 0 || c1 == 0 || r1 > MAX_ROWS || c1 > MAX_COLS {
                    continue;
                }
                merges.push([r1, c1, r2.min(MAX_ROWS), c2.min(MAX_COLS)]);
            }
            sh.merges = merges;
            // Print area: normalize corners and clamp to sheet bounds.
            sh.print_area = sh.print_area.and_then(|a| {
                let (r1, r2) = (a[0].min(a[2]), a[0].max(a[2]));
                let (c1, c2) = (a[1].min(a[3]), a[1].max(a[3]));
                if r1 == 0 || c1 == 0 || r1 > MAX_ROWS || c1 > MAX_COLS {
                    None
                } else {
                    Some([r1, c1, r2.min(MAX_ROWS), c2.min(MAX_COLS)])
                }
            });
            sh.charts.truncate(MAX_CHARTS_PER_SHEET);
            for chart in &mut sh.charts {
                chart.kind = match chart.kind.as_str() {
                    "line" => "line".to_string(),
                    "pie" => "pie".to_string(),
                    _ => "bar".to_string(),
                };
                let max_r = MAX_ROWS.saturating_sub(1);
                let max_c = MAX_COLS.saturating_sub(1);
                chart.r0 = chart.r0.min(max_r);
                chart.c0 = chart.c0.min(max_c);
                chart.r1 = chart.r1.max(chart.r0).min(max_r);
                chart.c1 = chart.c1.max(chart.c0).min(max_c);
                if chart.c1 - chart.c0 >= 64 {
                    chart.c1 = chart.c0 + 63;
                }
                let cols = (chart.c1 - chart.c0 + 1) as u64;
                let max_rows = (MAX_CHART_CELLS / cols.max(1)).max(1) as u32;
                if chart.r1 - chart.r0 + 1 > max_rows {
                    chart.r1 = chart.r0.saturating_add(max_rows - 1).min(max_r);
                }
            }
            // Conditional formatting: cap rule count and clamp ranges.
            let mut conds = Vec::new();
            let mut expr_rules = 0usize;
            let mut expr_formula_bytes = 0usize;
            for mut cond in sh.conditionals.drain(..) {
                if conds.len() >= MAX_CONDITIONALS_PER_SHEET {
                    break;
                }
                let (r1, r2) = (cond.range[0].min(cond.range[2]), cond.range[0].max(cond.range[2]));
                let (c1, c2) = (cond.range[1].min(cond.range[3]), cond.range[1].max(cond.range[3]));
                if r1 == 0 || c1 == 0 || r1 > MAX_ROWS || c1 > MAX_COLS {
                    continue;
                }
                cond.range = [r1, c1, r2.min(MAX_ROWS), c2.min(MAX_COLS)];
                // Condition formulas are shifted and parsed for every visible cell,
                // so oversized or excessive formulas would freeze rendering.
                cond.formulas.truncate(16);
                if cond.is_expression() {
                    let f = cond.formulas.first().map(|s| s.trim()).unwrap_or("");
                    if f.is_empty()
                        || f.len() > MAX_CONDITIONAL_FORMULA_BYTES
                        || expr_rules >= MAX_EXPRESSION_CONDITIONALS_PER_SHEET
                        || expr_formula_bytes + f.len() > MAX_CONDITIONAL_FORMULA_TOTAL_BYTES
                    {
                        continue;
                    }
                    expr_rules += 1;
                    expr_formula_bytes += f.len();
                } else if cond.formulas.iter().any(|f| f.len() > MAX_CONDITIONAL_CRITERIA_BYTES) {
                    continue;
                }
                for col in &mut cond.colors {
                    crate::safety::clean_color_or(col, "#638ec6");
                }
                crate::safety::clean_color(&mut cond.fill);
                crate::safety::clean_color(&mut cond.color);
                conds.push(cond);
            }
            sh.conditionals = conds;
        }
    }
}

// ---------------------------------------------------------------------------
// Values and errors
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Number(f64),
    Text(String),
    Bool(bool),
    Empty,
}

#[derive(Clone, Debug, PartialEq)]
pub enum CalcError {
    Syntax(String),
    Ref,
    Name(String),
    DivZero,
    Cycle,
    Value,
    Num,
    Na,
    ArgCount,
}

impl CalcError {
    /// Error code as shown in the cell, in the current UI language
    /// (German Excel style; English and Russian use their usual tokens).
    pub fn code(&self) -> String {
        use crate::i18n::Lang;
        let lang = crate::i18n::current();
        let pick = |de: &'static str, en: &'static str, ru: &'static str| match lang {
            Lang::De => de,
            Lang::En => en,
            Lang::Ru => ru,
        };
        match self {
            CalcError::Syntax(msg) => {
                let _ = msg;
                pick("#FEHLER!", "#ERROR!", "#ОШИБКА!").to_string()
            }
            CalcError::Ref => pick("#BEZUG!", "#REF!", "#ССЫЛКА!").to_string(),
            // Unbekannte Funktion: Name nennen, statt nur #NAME? zu zeigen.
            CalcError::Name(n) => {
                let name_code = pick("#NAME?", "#NAME?", "#ИМЯ?");
                if n.is_empty() {
                    name_code.to_string()
                } else {
                    format!("{name_code}({n})")
                }
            }
            CalcError::DivZero => pick("#DIV/0!", "#DIV/0!", "#ДЕЛ/0!").to_string(),
            CalcError::Cycle => pick("#ZKREIS!", "#CYCLE!", "#ЦИКЛ!").to_string(),
            CalcError::Value => pick("#WERT!", "#VALUE!", "#ЗНАЧ!").to_string(),
            CalcError::Num => pick("#ZAHL!", "#NUM!", "#ЧИСЛО!").to_string(),
            CalcError::Na => pick("#NV!", "#N/A", "#Н/Д").to_string(),
            CalcError::ArgCount => pick("#FEHLER!", "#ERROR!", "#ОШИБКА!").to_string(),
        }
    }
}

fn to_number(value: &Value) -> Result<f64, CalcError> {
    match value {
        Value::Number(n) => Ok(*n),
        Value::Bool(b) => Ok(if *b { 1.0 } else { 0.0 }),
        Value::Empty => Ok(0.0),
        Value::Text(t) => parse_number(t).ok_or(CalcError::Value),
    }
}

fn to_bool(value: &Value) -> Result<bool, CalcError> {
    match value {
        Value::Bool(b) => Ok(*b),
        Value::Number(n) => Ok(*n != 0.0),
        Value::Empty => Ok(false),
        Value::Text(t) => match t.trim().to_uppercase().as_str() {
            "WAHR" | "TRUE" | "ИСТИНА" | "ЛОЖЬ" | "FALSE" => {
                let truthy = matches!(t.trim().to_uppercase().as_str(), "WAHR" | "TRUE" | "ИСТИНА");
                Ok(truthy)
            }
            _ => Err(CalcError::Value),
        },
    }
}

/// Display text of a boolean value in the current UI language.
pub fn bool_text(b: bool) -> String {
    use crate::i18n::Lang;
    match (crate::i18n::current(), b) {
        (Lang::De, true) => "WAHR".to_string(),
        (Lang::De, false) => "FALSCH".to_string(),
        (Lang::En, true) => "TRUE".to_string(),
        (Lang::En, false) => "FALSE".to_string(),
        (Lang::Ru, true) => "ИСТИНА".to_string(),
        (Lang::Ru, false) => "ЛОЖЬ".to_string(),
    }
}

fn to_text(value: &Value) -> String {
    match value {
        Value::Text(t) => t.clone(),
        Value::Number(n) => format_number(*n, NumberFormat::General),
        Value::Bool(b) => bool_text(*b),
        Value::Empty => String::new(),
    }
}

/// Excel-like comparison. Empty adapts to the other operand's type.
fn compare_values(a: &Value, b: &Value) -> Result<std::cmp::Ordering, CalcError> {
    use std::cmp::Ordering;
    Ok(match (a, b) {
        (Value::Empty, Value::Empty) => Ordering::Equal,
        (Value::Empty, Value::Number(n)) => 0.0f64.partial_cmp(n).unwrap(),
        (Value::Number(n), Value::Empty) => n.partial_cmp(&0.0).unwrap(),
        (Value::Empty, Value::Text(t)) => "".cmp(&t.to_lowercase()),
        (Value::Text(t), Value::Empty) => t.to_lowercase().as_str().cmp(""),
        (Value::Empty, Value::Bool(x)) => false.cmp(x),
        (Value::Bool(x), Value::Empty) => x.cmp(&false),
        (Value::Number(x), Value::Number(y)) => x.partial_cmp(y).unwrap_or(Ordering::Equal),
        (Value::Text(x), Value::Text(y)) => x.to_lowercase().cmp(&y.to_lowercase()),
        (Value::Bool(x), Value::Bool(y)) => x.cmp(y),
        // Mixed types: numbers < text < logical (Excel order).
        (Value::Number(_), Value::Text(_)) => Ordering::Less,
        (Value::Text(_), Value::Number(_)) => Ordering::Greater,
        (Value::Number(_), Value::Bool(_)) => Ordering::Less,
        (Value::Bool(_), Value::Number(_)) => Ordering::Greater,
        (Value::Text(_), Value::Bool(_)) => Ordering::Less,
        (Value::Bool(_), Value::Text(_)) => Ordering::Greater,
    })
}

// ---------------------------------------------------------------------------
// Number parsing and formatting (German display conventions)
// ---------------------------------------------------------------------------

/// Parse user input into a number. Accepts German ("1.234,56") and
/// English ("1,234.56") grouping, decimal comma or point, a trailing `%`,
/// currency symbols and spaces.
pub fn parse_number(raw: &str) -> Option<f64> {
    let mut s: String = raw.trim().chars().filter(|c| !matches!(c, ' ' | '\u{a0}' | '\u{202f}' | '€' | '$')).collect();
    if s.is_empty() {
        return None;
    }
    let mut percent = false;
    if let Some(stripped) = s.strip_suffix('%') {
        percent = true;
        s = stripped.to_string();
    }
    let dots = s.matches('.').count();
    let commas = s.matches(',').count();
    let normalized: String = if dots > 0 && commas > 0 {
        if s.rfind('.') > s.rfind(',') {
            s.replace(',', "")
        } else {
            s.replace('.', "").replace(',', ".")
        }
    } else if commas > 0 {
        if commas == 1 {
            s.replace(',', ".")
        } else {
            s.replace(',', "")
        }
    } else if dots > 1 {
        s.replace('.', "")
    } else {
        s
    };
    if !normalized.chars().all(|c| c.is_ascii_digit() || matches!(c, '+' | '-' | '.' | 'e' | 'E')) {
        return None;
    }
    if !normalized.chars().any(|c| c.is_ascii_digit()) {
        return None;
    }
    let value: f64 = normalized.parse().ok()?;
    if !value.is_finite() {
        return None;
    }
    Some(if percent { value / 100.0 } else { value })
}

/// Thousands separator of the current UI language.
fn thousands_sep() -> &'static str {
    match crate::i18n::current() {
        crate::i18n::Lang::De => ".",
        crate::i18n::Lang::En => ",",
        crate::i18n::Lang::Ru => "\u{00A0}",
    }
}

/// Decimal mark of the current UI language.
fn decimal_sep() -> &'static str {
    match crate::i18n::current() {
        crate::i18n::Lang::En => ".",
        _ => ",",
    }
}

fn group_thousands(digits: &str) -> String {
    let sep = thousands_sep();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    let n = digits.len();
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (n - i) % 3 == 0 {
            out.push_str(sep);
        }
        out.push(ch);
    }
    out
}

/// Round half away from zero and return `(negative, integer digits, fraction digits)`.
fn split_fixed(value: f64, decimals: usize) -> (bool, String, String) {
    let rounded = format!("{:.*}", decimals, value.abs());
    let (int_part, frac_part) = match rounded.split_once('.') {
        Some((i, f)) => (i.to_string(), f.to_string()),
        None => (rounded, String::new()),
    };
    let all_zero = int_part.chars().all(|c| c == '0') && frac_part.chars().all(|c| c == '0');
    let negative = value < 0.0 && !all_zero;
    (negative, int_part, frac_part)
}

fn format_scientific(value: f64) -> String {
    let raw = format!("{:.5E}", value.abs());
    if let Some((mantissa, exp)) = raw.split_once('E') {
        let mantissa = mantissa.trim_end_matches('0').trim_end_matches('.').replace('.', decimal_sep());
        let exp_num: i32 = exp.parse().unwrap_or(0);
        let sign = if value < 0.0 { "-" } else { "" };
        return format!("{sign}{mantissa}E{}{:02}", if exp_num < 0 { "-" } else { "+" }, exp_num.abs());
    }
    raw.replace('.', decimal_sep())
}

/// Date text in the conventions of the UI language.
fn format_date(y: i64, m: u32, d: u32, lang: crate::i18n::Lang) -> String {
    match lang {
        crate::i18n::Lang::En => format!("{m:02}/{d:02}/{y:04}"),
        _ => format!("{d:02}.{m:02}.{y:04}"),
    }
}

/// Format a number in the conventions of the current UI language
/// (German: `1.234,56`; English: `1,234.56`; Russian: `1 234,56`).
pub fn format_number(value: f64, format: NumberFormat) -> String {
    if value.is_nan() {
        return CalcError::Num.code();
    }
    if value.is_infinite() {
        return if value > 0.0 { "∞".into() } else { "-∞".into() };
    }
    let lang = crate::i18n::current();
    let sep = decimal_sep();
    match format {
        NumberFormat::General => format_general(value),
        NumberFormat::Integer => {
            let (neg, int_part, _) = split_fixed(value, 0);
            format!("{}{}", if neg { "-" } else { "" }, group_thousands(&int_part))
        }
        NumberFormat::Decimal2 => {
            let (neg, int_part, frac) = split_fixed(value, 2);
            format!("{}{}{}{}", if neg { "-" } else { "" }, group_thousands(&int_part), sep, frac)
        }
        NumberFormat::Percent => {
            let scaled = value * 100.0;
            let (neg, int_part, frac) = split_fixed(scaled, 2);
            let frac = frac.trim_end_matches('0');
            let body = if frac.is_empty() { group_thousands(&int_part) } else { format!("{}{}{}", group_thousands(&int_part), sep, frac) };
            format!("{}{}%", if neg { "-" } else { "" }, body)
        }
        NumberFormat::Currency => {
            let (neg, int_part, frac) = split_fixed(value, 2);
            let sign = if neg { "-" } else { "" };
            let number = format!("{}{}{}{}", sign, group_thousands(&int_part), sep, frac);
            match lang {
                crate::i18n::Lang::En => format!("€{number}"),
                _ => format!("{number} €"),
            }
        }
        NumberFormat::Date => match date_parts(value) {
            Some((y, m, d)) => format_date(y, m, d, lang),
            None => format_general(value),
        },
        NumberFormat::DateTime => match date_parts(value) {
            Some((y, m, d)) => {
                let (hh, mm, _) = time_parts(value);
                format!("{} {hh:02}:{mm:02}", format_date(y, m, d, lang))
            }
            None => format_general(value),
        },
        NumberFormat::Time => {
            let (hh, mm, _) = time_parts(value);
            format!("{hh:02}:{mm:02}")
        }
    }
}

/// Datumsteile aus einer Seriennummer (1900-System).
fn date_parts(value: f64) -> Option<(i64, u32, u32)> {
    if !value.is_finite() || value < 0.0 || value > 2_958_465.0 {
        return None;
    }
    let serial = value.floor() as i64;
    // 1900-System: Seriennummer 1 = 01.01.1900; ab Serie 60 gilt der
    // 30.12.1899 als Nullpunkt (die Lücke um den 29.02.1900 wird wie in
    // gängigen Tabellenprogrammen behandelt).
    let days = if serial < 60 { -25568 + serial } else { -25569 + serial };
    Some(civil_from_days(days))
}

/// Uhrzeit-Teile `(Stunde, Minute, Sekunde)` aus dem Tagesanteil.
fn time_parts(value: f64) -> (u32, u32, u32) {
    let frac = value.rem_euclid(1.0);
    let total = ((frac * 86400.0).round() as u32) % 86400;
    (total / 3600, (total / 60) % 60, total % 60)
}

/// Tage seit dem 01.01.1970 fuer ein Datum (gregorianischer Kalender).
pub fn days_from_civil(y: i64, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = (y - era * 400) as u64;
    let mp = if m > 2 { m - 3 } else { m + 9 } as u64;
    let doy = (153 * mp + 2) / 5 + d as u64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe as i64 - 719_468
}

fn serial_from_days(days: i64) -> i64 {
    if days < -25569 {
        days + 25568
    } else {
        days + 25569
    }
}

/// Seriennummer (1900-System) fuer ein Datum mit Uhrzeit.
pub fn date_serial(y: i64, m: u32, d: u32, hh: u32, mm: u32, ss: u32) -> f64 {
    serial_from_days(days_from_civil(y, m, d)) as f64 + (hh as f64 * 3600.0 + mm as f64 * 60.0 + ss as f64) / 86400.0
}

fn looks_like_datetime(s: &str) -> bool {
    let t = s.trim();
    if t.contains(':') {
        return true;
    }
    let dots = t.chars().filter(|c| *c == '.').count();
    if dots == 2 && t.chars().all(|c| c.is_ascii_digit() || c == '.' || c == ' ') {
        return true;
    }
    t.contains('-') && t.len() >= 8 && t.chars().take(4).all(|c| c.is_ascii_digit())
}

/// Erkennt Datum und Uhrzeit in Eingaben: "TT.MM.JJJJ", "JJJJ-MM-TT" (auch mit
/// " HH:MM[:SS]") und "HH:MM[:SS]". Liefert Seriennummer und Zahlenformat.
/// Heutiges Datum als Excel-Seriennummer (für HEUTE()).
/// In WebAssembly gibt es keine Systemzeit; dort setzt die Oberfläche den Wert
/// beim Start über `set_today_serial`.
static TODAY_SERIAL: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

pub fn set_today_serial(serial: f64) {
    if serial > 0.0 {
        TODAY_SERIAL.store(serial as u32, std::sync::atomic::Ordering::Relaxed);
    }
}

pub fn today_serial() -> f64 {
    let set = TODAY_SERIAL.load(std::sync::atomic::Ordering::Relaxed);
    if set > 0 {
        return set as f64;
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        return (secs / 86400) as f64 + 25569.0;
    }
    #[cfg(target_arch = "wasm32")]
    {
        // Rückfall, falls die Oberfläche das Datum noch nicht gesetzt hat: 01.01.2025.
        45658.0
    }
}

pub fn parse_datetime_literal(input: &str) -> Option<(f64, NumberFormat)> {
    let s = input.trim().replace('T', " ");
    if s.is_empty() {
        return None;
    }
    let (date_part, time_part) = match s.split_once(' ') {
        Some((d, t)) => (d.trim(), Some(t.trim())),
        None => (s.as_str(), None),
    };
    let parse_time = |t: &str| -> Option<(u32, u32, u32)> {
        let mut it = t.split(':');
        let h: u32 = it.next()?.trim().parse().ok()?;
        let m: u32 = it.next()?.trim().parse().ok()?;
        let sec: u32 = match it.next() {
            Some(v) => v.trim().parse().ok()?,
            None => 0,
        };
        if it.next().is_some() || h > 23 || m > 59 || sec > 59 {
            return None;
        }
        Some((h, m, sec))
    };
    let parse_date = |d: &str| -> Option<(i64, u32, u32)> {
        let is_dot = d.contains('.');
        let b: Vec<&str> = if is_dot { d.split('.').collect() } else { d.split('-').collect() };
        if b.len() != 3 {
            return None;
        }
        let (y, m, day): (i64, u32, u32) = if is_dot {
            (b[2].parse().ok()?, b[1].parse().ok()?, b[0].parse().ok()?)
        } else {
            (b[0].parse().ok()?, b[1].parse().ok()?, b[2].parse().ok()?)
        };
        if !(1900..=9999).contains(&y) || m < 1 || m > 12 || day < 1 || day > 31 {
            return None;
        }
        let (y2, m2, d2) = civil_from_days(days_from_civil(y, m, day));
        if (y2, m2, d2) != (y, m, day) {
            return None;
        }
        Some((y, m, day))
    };
    if let (Some((y, m, d)), Some(t)) = (parse_date(date_part), time_part) {
        let (hh, mm, ss) = parse_time(t)?;
        return Some((date_serial(y, m, d, hh, mm, ss), NumberFormat::DateTime));
    }
    if time_part.is_none() {
        if let Some((y, m, d)) = parse_date(date_part) {
            return Some((date_serial(y, m, d, 0, 0, 0), NumberFormat::Date));
        }
        if s.contains(':') {
            if let Some((hh, mm, ss)) = parse_time(&s) {
                return Some(((hh as f64 * 3600.0 + mm as f64 * 60.0 + ss as f64) / 86400.0, NumberFormat::Time));
            }
        }
    }
    None
}

/// Datum aus Tagen seit dem 01.01.1970 (gregorianischer Kalender).
fn civil_from_days(z0: i64) -> (i64, u32, u32) {
    let z = z0 + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

fn decimal_places(code: &str) -> usize {
    let bytes: Vec<char> = code.chars().collect();
    let start = bytes.iter().position(|c| *c == '.' || *c == ',');
    match start {
        Some(i) if bytes[..i].iter().any(|c| *c == '0' || *c == '#') => {
            bytes[i + 1..].iter().take_while(|c| **c == '0' || **c == '#').count()
        }
        _ => 0,
    }
}

fn format_date_like(value: f64, code: &str) -> String {
    let (y, mo, d) = date_parts(value).unwrap_or((1970, 1, 1));
    let (hh, mi, ss) = time_parts(value);
    let chars: Vec<char> = code.chars().collect();
    let mut out = String::new();
    let mut i = 0usize;
    let mut prev_time = false;
    while i < chars.len() {
        let c = chars[i];
        let rest = &chars[i..];
        let starts = |pat: &str| rest.len() >= pat.len() && rest[..pat.len()].iter().collect::<String>() == pat;
        if starts("jjjj") || starts("yyyy") {
            out.push_str(&format!("{y:04}"));
            i += 4;
            prev_time = false;
        } else if starts("jj") || starts("yy") {
            out.push_str(&format!("{:02}", y.rem_euclid(100)));
            i += 2;
            prev_time = false;
        } else if starts("tt") || starts("dd") {
            out.push_str(&format!("{d:02}"));
            i += 2;
            prev_time = false;
        } else if starts("hh") {
            out.push_str(&format!("{hh:02}"));
            i += 2;
            prev_time = true;
        } else if starts("mm") {
            if prev_time || (i > 0 && chars[i - 1] == ':') {
                out.push_str(&format!("{mi:02}"));
            } else {
                out.push_str(&format!("{mo:02}"));
            }
            i += 2;
            prev_time = false;
        } else if starts("ss") {
            out.push_str(&format!("{ss:02}"));
            i += 2;
            prev_time = false;
        } else if c == 't' || c == 'd' {
            out.push_str(&format!("{d}"));
            i += 1;
            prev_time = false;
        } else if c == 'h' {
            out.push_str(&format!("{hh}"));
            i += 1;
            prev_time = true;
        } else if c == 'm' {
            if prev_time || (i > 0 && chars[i - 1] == ':') {
                out.push_str(&format!("{mi}"));
            } else {
                out.push_str(&format!("{mo}"));
            }
            i += 1;
            prev_time = false;
        } else if c == 'j' || c == 'y' {
            out.push_str(&format!("{y:04}"));
            i += 1;
            prev_time = false;
        } else {
            out.push(c);
            i += 1;
            prev_time = false;
        }
    }
    out
}

/// TEXT(Wert; "Format"): Datums-, Uhrzeit- und Zahlenformate (deutsche Schreibweise).
fn format_text(value: &Value, code: &str) -> String {
    let clean: String = code.chars().filter(|c| *c != '"').collect();
    let lower = clean.to_ascii_lowercase();
    let n = to_number(value).ok();
    let date_like = lower.contains("jj")
        || lower.contains("yy")
        || lower.contains("tt")
        || lower.contains("dd")
        || (lower.contains("mm") && (lower.contains("hh") || lower.contains(':')));
    if date_like {
        if let Some(x) = n {
            return format_date_like(x, &lower);
        }
    }
    if let Some(x) = n {
        let dec = decimal_places(&lower);
        if lower.contains('%') {
            return format!("{:.*}%", dec, x * 100.0).replace('.', ",");
        }
        if lower.chars().any(|c| c == '0' || c == '#') {
            let grouped = lower.contains("#.##0") || lower.contains("#,##0") || lower.contains("#.###");
            let raw = format!("{:.*}", dec, x);
            let (int_part, frac_part) = match raw.split_once('.') {
                Some((a, b)) => (a.to_string(), Some(b.to_string())),
                None => (raw.clone(), None),
            };
            let (sign, digits) = match int_part.strip_prefix('-') {
                Some(d) => ("-", d.to_string()),
                None => ("", int_part),
            };
            let int_fmt = if grouped { group_thousands(&digits) } else { digits };
            let mut out = format!("{sign}{int_fmt}");
            if let Some(f) = frac_part {
                out.push(',');
                out.push_str(&f);
            }
            return out;
        }
    }
    to_text(value)
}

fn format_general(value: f64) -> String {
    if value == 0.0 {
        return "0".to_string();
    }
    let abs = value.abs();
    if abs >= 1e11 || abs < 1e-9 {
        // Excel switches to scientific notation here as well.
        return format_scientific(value);
    }
    if value.fract() == 0.0 && abs < 1e15 {
        return format!("{:.0}", value);
    }
    let raw = format!("{:.10}", value);
    let trimmed = raw.trim_end_matches('0').trim_end_matches('.');
    trimmed.replace('.', decimal_sep())
}

// ---------------------------------------------------------------------------
// Formula tokenizer and parser
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
enum Tok {
    Num(f64),
    Str(String),
    Ident(String),
    LParen,
    RParen,
    Comma,
    Plus,
    Minus,
    Star,
    Slash,
    Caret,
    Amp,
    Eq,
    Ne,
    Lt,
    Gt,
    Le,
    Ge,
    Colon,
    Percent,
    Bang,
    QIdent(String),
    ErrLit(CalcError),
}

fn tokenize(src: &str) -> Result<Vec<Tok>, CalcError> {
    let chars: Vec<char> = src.chars().collect();
    let mut i = 0usize;
    let mut out = Vec::new();
    let len = chars.len();
    // Deutsche Schreibweise: Semikolon trennt Argumente, Komma ist Dezimaltrennzeichen.
    // Ohne Semikolon und ohne Klammern (reine Rechnung wie "=A1*3,5") gilt das Komma
    // ebenfalls als Dezimaltrennzeichen, ebenso bei Funktionen mit nur einem Argument
    // (z. B. ABS(-4,5)). Sonst trennt das Komma Argumente (englische Art).
    let single_arg = ["ABS", "LÄNGE", "LEN", "HEUTE", "TODAY", "WURZEL", "SQRT", "GANZZAHL", "INT", "NICHT", "NOT"];
    let head = src.split('(').next().unwrap_or("").trim().to_ascii_uppercase();
    let german = src.contains(';') || !src.contains('(') || single_arg.contains(&head.as_str());
    while i < len {
        let c = chars[i];
        match c {
            ' ' | '\t' | '\n' | '\r' => i += 1,
            '(' => {
                out.push(Tok::LParen);
                i += 1;
            }
            ')' => {
                out.push(Tok::RParen);
                i += 1;
            }
            '+' => {
                out.push(Tok::Plus);
                i += 1;
            }
            '-' => {
                out.push(Tok::Minus);
                i += 1;
            }
            '*' => {
                out.push(Tok::Star);
                i += 1;
            }
            '/' => {
                out.push(Tok::Slash);
                i += 1;
            }
            '^' => {
                out.push(Tok::Caret);
                i += 1;
            }
            '&' => {
                out.push(Tok::Amp);
                i += 1;
            }
            ':' => {
                out.push(Tok::Colon);
                i += 1;
            }
            '%' => {
                out.push(Tok::Percent);
                i += 1;
            }
            '!' => {
                out.push(Tok::Bang);
                i += 1;
            }
            '\'' => {
                // Blattname in Hochkommas, z. B. 'Mein Blatt'!A1 (sonst Text).
                i += 1;
                let mut s = String::new();
                loop {
                    if i >= len {
                        return Err(CalcError::Syntax("Hochkomma nicht geschlossen".into()));
                    }
                    if chars[i] == '\'' {
                        if i + 1 < len && chars[i + 1] == '\'' {
                            s.push('\'');
                            i += 2;
                            continue;
                        }
                        i += 1;
                        break;
                    }
                    s.push(chars[i]);
                    i += 1;
                }
                out.push(Tok::QIdent(s));
            }
            '=' => {
                out.push(Tok::Eq);
                i += 1;
            }
            '<' => {
                if i + 1 < len && chars[i + 1] == '=' {
                    out.push(Tok::Le);
                    i += 2;
                } else if i + 1 < len && chars[i + 1] == '>' {
                    out.push(Tok::Ne);
                    i += 2;
                } else {
                    out.push(Tok::Lt);
                    i += 1;
                }
            }
            '>' => {
                if i + 1 < len && chars[i + 1] == '=' {
                    out.push(Tok::Ge);
                    i += 2;
                } else {
                    out.push(Tok::Gt);
                    i += 1;
                }
            }
            ';' => {
                out.push(Tok::Comma);
                i += 1;
            }
            ',' => {
                // Im deutschen Modus zwischen Ziffern: Dezimaltrennzeichen, sonst Trenner.
                if german && i > 0 && i + 1 < len && chars[i - 1].is_ascii_digit() && chars[i + 1].is_ascii_digit() {
                    // Der Zahlteil wurde schon als Nummer gelesen; hier beginnt eine neue Zahl.
                    out.push(Tok::Comma);
                    // Eigentlich müsste die vorige Zahl den Bruchteil übernehmen; das erledigt
                    // die Zahlenerkennung unten, deshalb hier nur den Trenner setzen, wenn
                    // keine Ziffer davor steht. (Wird unten nicht erreicht, siehe Zahlzweig.)
                    i += 1;
                } else {
                    out.push(Tok::Comma);
                    i += 1;
                }
            }
            '"' => {
                i += 1;
                let mut s = String::new();
                loop {
                    if i >= len {
                        return Err(CalcError::Syntax("Anführungszeichen nicht geschlossen".into()));
                    }
                    if chars[i] == '"' {
                        if i + 1 < len && chars[i + 1] == '"' {
                            s.push('"');
                            i += 2;
                            continue;
                        }
                        i += 1;
                        break;
                    }
                    s.push(chars[i]);
                    i += 1;
                }
                out.push(Tok::Str(s));
            }
            _ if c.is_ascii_digit() || (c == '.' && i + 1 < len && chars[i + 1].is_ascii_digit()) => {
                let start = i;
                while i < len && chars[i].is_ascii_digit() {
                    i += 1;
                }
                if german && i < len && chars[i] == ',' && i + 1 < len && chars[i + 1].is_ascii_digit() {
                    i += 1;
                    while i < len && chars[i].is_ascii_digit() {
                        i += 1;
                    }
                } else if i < len && chars[i] == '.' {
                    i += 1;
                    while i < len && chars[i].is_ascii_digit() {
                        i += 1;
                    }
                }
                if i < len && (chars[i] == 'e' || chars[i] == 'E') {
                    let save = i;
                    i += 1;
                    if i < len && (chars[i] == '+' || chars[i] == '-') {
                        i += 1;
                    }
                    if i < len && chars[i].is_ascii_digit() {
                        while i < len && chars[i].is_ascii_digit() {
                            i += 1;
                        }
                    } else {
                        i = save;
                    }
                }
                let text: String = chars[start..i].iter().collect::<String>().replace(',', ".");
                let n: f64 = text.parse().map_err(|_| CalcError::Syntax(format!("Ungültige Zahl: {text}")))?;
                out.push(Tok::Num(n));
            }
            _ if c.is_alphabetic() || c == '_' || c == '$' || c == '.' => {
                let start = i;
                while i < len && (chars[i].is_alphanumeric() || matches!(chars[i], '_' | '$' | '.')) {
                    i += 1;
                }
                let text: String = chars[start..i].iter().collect();
                out.push(Tok::Ident(text));
            }
            '#' => {
                let start = i;
                i += 1;
                while i < len && (chars[i].is_alphanumeric() || matches!(chars[i], '!' | '?' | '/' | '_' | '.')) {
                    i += 1;
                }
                let text: String = chars[start..i].iter().collect();
                let err = match text.to_uppercase().as_str() {
                    "#BEZUG!" => CalcError::Ref,
                    "#DIV/0!" => CalcError::DivZero,
                    "#WERT!" => CalcError::Value,
                    "#ZAHL!" => CalcError::Num,
                    "#NV!" => CalcError::Na,
                    "#ZKREIS!" => CalcError::Cycle,
                    "#FEHLER!" => CalcError::Syntax(String::new()),
                    "#NAME?" => CalcError::Name(String::new()),
                    _ => return Err(CalcError::Syntax(format!("Unbekannter Fehlerwert: {text}"))),
                };
                out.push(Tok::ErrLit(err));
            }
            _ => return Err(CalcError::Syntax(format!("Unerwartetes Zeichen: {c}"))),
        }
    }
    Ok(out)
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Pow,
    Concat,
    Eq,
    Ne,
    Lt,
    Gt,
    Le,
    Ge,
}

#[derive(Clone, Debug)]
enum Expr {
    Num(f64),
    Str(String),
    Bool(bool),
    Ref(u32, u32),
    /// Normalized range: r1 <= r2, c1 <= c2.
    Range(u32, u32, u32, u32),
    /// Bezug auf ein anderes Blatt: Blatt!A1
    SheetRef(String, u32, u32),
    /// Bereich auf einem anderen Blatt: Blatt!A1:B5
    SheetRange(String, u32, u32, u32, u32),
    Unary(char, Box<Expr>),
    Binary(BinOp, Box<Expr>, Box<Expr>),
    Percent(Box<Expr>),
    Call(String, Vec<Expr>),
    /// Fehlerwert wie `#BEZUG!` direkt in der Formel.
    Err(CalcError),
}

fn cell_ref_from_ident(ident: &str) -> Option<(u32, u32)> {
    let s = ident.replace('$', "");
    let letters: String = s.chars().take_while(|c| c.is_ascii_alphabetic()).collect();
    let digits: String = s.chars().skip(letters.len()).collect();
    if letters.is_empty() || letters.len() > 3 || digits.is_empty() || digits.len() > 7 || !digits.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let col = column_index(&letters)?;
    let row: u32 = digits.parse().ok()?;
    if row == 0 || row > 1_048_576 || col == 0 || col > 16_384 {
        return None;
    }
    Some((row, col))
}

const MAX_PARSE_DEPTH: usize = 128;

struct Parser {
    toks: Vec<Tok>,
    pos: usize,
    depth: usize,
    nodes: usize,
}

impl Parser {
    fn bump_node(&mut self) -> Result<(), CalcError> {
        self.nodes += 1;
        if self.nodes > MAX_PARSE_NODES {
            return Err(CalcError::Syntax("Formel ist zu lang oder zu verschachtelt".into()));
        }
        Ok(())
    }
    fn enter(&mut self) -> Result<(), CalcError> {
        if self.depth >= MAX_PARSE_DEPTH {
            return Err(CalcError::Syntax("Formel ist zu tief verschachtelt".into()));
        }
        self.depth += 1;
        Ok(())
    }
    fn leave(&mut self) {
        self.depth = self.depth.saturating_sub(1);
    }
    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.pos)
    }
    fn peek_at(&self, offset: usize) -> Option<&Tok> {
        self.toks.get(self.pos + offset)
    }
    fn next(&mut self) -> Option<Tok> {
        let t = self.toks.get(self.pos).cloned();
        if t.is_some() {
            self.pos += 1;
        }
        t
    }

    fn parse_expr(&mut self) -> Result<Expr, CalcError> {
        self.enter()?;
        let result = self.parse_cmp();
        self.leave();
        result
    }

    fn parse_cmp(&mut self) -> Result<Expr, CalcError> {
        let mut left = self.parse_concat()?;
        loop {
            let op = match self.peek() {
                Some(Tok::Eq) => BinOp::Eq,
                Some(Tok::Ne) => BinOp::Ne,
                Some(Tok::Lt) => BinOp::Lt,
                Some(Tok::Gt) => BinOp::Gt,
                Some(Tok::Le) => BinOp::Le,
                Some(Tok::Ge) => BinOp::Ge,
                _ => break,
            };
            self.next();
            let right = self.parse_concat()?;
            self.bump_node()?;
            left = Expr::Binary(op, Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    fn parse_concat(&mut self) -> Result<Expr, CalcError> {
        let mut left = self.parse_add()?;
        while matches!(self.peek(), Some(Tok::Amp)) {
            self.next();
            let right = self.parse_add()?;
            self.bump_node()?;
            left = Expr::Binary(BinOp::Concat, Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    fn parse_add(&mut self) -> Result<Expr, CalcError> {
        let mut left = self.parse_mul()?;
        loop {
            let op = match self.peek() {
                Some(Tok::Plus) => BinOp::Add,
                Some(Tok::Minus) => BinOp::Sub,
                _ => break,
            };
            self.next();
            let right = self.parse_mul()?;
            self.bump_node()?;
            left = Expr::Binary(op, Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    fn parse_mul(&mut self) -> Result<Expr, CalcError> {
        let mut left = self.parse_unary()?;
        loop {
            let op = match self.peek() {
                Some(Tok::Star) => BinOp::Mul,
                Some(Tok::Slash) => BinOp::Div,
                _ => break,
            };
            self.next();
            let right = self.parse_unary()?;
            self.bump_node()?;
            left = Expr::Binary(op, Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<Expr, CalcError> {
        self.enter()?;
        if let Err(e) = self.bump_node() {
            self.leave();
            return Err(e);
        }
        let result = match self.peek() {
            Some(Tok::Minus) => {
                self.next();
                self.parse_unary().map(|e| Expr::Unary('-', Box::new(e)))
            }
            Some(Tok::Plus) => {
                self.next();
                self.parse_unary()
            }
            _ => self.parse_power(),
        };
        self.leave();
        result
    }

    fn parse_power(&mut self) -> Result<Expr, CalcError> {
        let base = self.parse_postfix()?;
        if matches!(self.peek(), Some(Tok::Caret)) {
            self.next();
            let exponent = self.parse_unary()?;
            self.bump_node()?;
            return Ok(Expr::Binary(BinOp::Pow, Box::new(base), Box::new(exponent)));
        }
        Ok(base)
    }

    fn parse_postfix(&mut self) -> Result<Expr, CalcError> {
        let mut e = self.parse_primary()?;
        while matches!(self.peek(), Some(Tok::Percent)) {
            self.next();
            self.bump_node()?;
            e = Expr::Percent(Box::new(e));
        }
        Ok(e)
    }

    fn parse_sheet_target(&mut self, sheet: String) -> Result<Expr, CalcError> {
        let Some(Tok::Ident(name)) = self.next() else {
            return Err(CalcError::Syntax("Zellbezug nach Blattname erwartet".into()));
        };
        let Some((r, c)) = cell_ref_from_ident(&name) else {
            return Err(CalcError::Ref);
        };
        if matches!(self.peek(), Some(Tok::Colon)) {
            if let Some(Tok::Ident(other)) = self.peek_at(1).cloned() {
                if let Some((r2, c2)) = cell_ref_from_ident(&other) {
                    self.next();
                    self.next();
                    let (r1, r2) = (r.min(r2), r.max(r2));
                    let (c1, c2) = (c.min(c2), c.max(c2));
                    return Ok(Expr::SheetRange(sheet, r1, c1, r2, c2));
                }
            }
        }
        Ok(Expr::SheetRef(sheet, r, c))
    }

    fn parse_primary(&mut self) -> Result<Expr, CalcError> {
        match self.next() {
            Some(Tok::Num(n)) => Ok(Expr::Num(n)),
            Some(Tok::Str(s)) => Ok(Expr::Str(s)),
            Some(Tok::ErrLit(e)) => Ok(Expr::Err(e)),
            Some(Tok::QIdent(name)) => {
                if matches!(self.peek(), Some(Tok::Bang)) {
                    self.next();
                    self.parse_sheet_target(name)
                } else {
                    Ok(Expr::Str(name))
                }
            }
            Some(Tok::LParen) => {
                let e = self.parse_expr()?;
                match self.next() {
                    Some(Tok::RParen) => Ok(e),
                    _ => Err(CalcError::Syntax("Schließende Klammer fehlt".into())),
                }
            }
            Some(Tok::Ident(name)) => {
                if matches!(self.peek(), Some(Tok::Bang)) {
                    self.next();
                    return self.parse_sheet_target(name);
                }
                if matches!(self.peek(), Some(Tok::LParen)) {
                    self.next();
                    let mut args = Vec::new();
                    if matches!(self.peek(), Some(Tok::RParen)) {
                        self.next();
                        return Ok(Expr::Call(name.to_uppercase(), args));
                    }
                    loop {
                        if matches!(self.peek(), Some(Tok::Comma)) {
                            // Empty argument, e.g. =WENN(A1;1;)
                            args.push(Expr::Str(String::new()));
                            self.next();
                            continue;
                        }
                        if matches!(self.peek(), Some(Tok::RParen)) {
                            break;
                        }
                        args.push(self.parse_expr()?);
                        match self.peek() {
                            Some(Tok::Comma) => {
                                self.next();
                            }
                            Some(Tok::RParen) => break,
                            _ => return Err(CalcError::Syntax("Argument oder „)“ erwartet".into())),
                        }
                    }
                    match self.next() {
                        Some(Tok::RParen) => Ok(Expr::Call(name.to_uppercase(), args)),
                        _ => Err(CalcError::Syntax("Schließende Klammer fehlt".into())),
                    }
                } else if let Some((r, c)) = cell_ref_from_ident(&name) {
                    if matches!(self.peek(), Some(Tok::Colon)) {
                        if let Some(Tok::Ident(other)) = self.peek_at(1).cloned() {
                            if let Some((r2, c2)) = cell_ref_from_ident(&other) {
                                self.next();
                                self.next();
                                let (r1, r2) = (r.min(r2), r.max(r2));
                                let (c1, c2) = (c.min(c2), c.max(c2));
                                return Ok(Expr::Range(r1, c1, r2, c2));
                            }
                        }
                    }
                    Ok(Expr::Ref(r, c))
                } else {
                    match name.to_uppercase().as_str() {
                        "WAHR" | "TRUE" | "ИСТИНА" => Ok(Expr::Bool(true)),
                        "FALSCH" | "FALSE" | "ЛОЖЬ" => Ok(Expr::Bool(false)),
                        _ => Err(CalcError::Name(name)),
                    }
                }
            }
            Some(Tok::Minus) => {
                let e = self.parse_unary()?;
                Ok(Expr::Unary('-', Box::new(e)))
            }
            Some(Tok::Plus) => self.parse_unary(),
            _ => Err(CalcError::Syntax("Ausdruck unvollständig".into())),
        }
    }
}

pub fn parse_formula(formula: &str) -> Result<Expr, CalcError> {
    if formula.len() > MAX_FORMULA_BYTES {
        return Err(CalcError::Syntax("Formel ist zu lang".into()));
    }
    let toks = tokenize(formula)?;
    if toks.is_empty() {
        return Err(CalcError::Syntax("Leere Formel".into()));
    }
    if toks.len() > MAX_FORMULA_TOKENS {
        return Err(CalcError::Syntax("Formel hat zu viele Teile".into()));
    }
    let mut parser = Parser { toks, pos: 0, depth: 0, nodes: 0 };
    let expr = parser.parse_expr()?;
    if parser.pos < parser.toks.len() {
        return Err(CalcError::Syntax("Überzähliger Teil am Formelende".into()));
    }
    Ok(expr)
}

// ---------------------------------------------------------------------------
// Engine
// ---------------------------------------------------------------------------

const MAX_RANGE_CELLS: u64 = 500_000;
const MAX_DEPTH: usize = 256;

/// Caches computed cell values. Call [`Engine::invalidate`] after any change
/// to the workbook; unchanged cells are then recalculated only when read.
#[derive(Clone, Debug, Default)]
pub struct Engine {
    cache: HashMap<(usize, u32, u32), Result<Value, CalcError>>,
    stack: Vec<(usize, u32, u32)>,
    /// Results of conditional-formatting formulas, keyed by the shifted formula.
    /// Rules without relative references share one entry across all cells.
    cond_cache: HashMap<(usize, String), Result<Value, CalcError>>,
}

fn range_size(r1: u32, c1: u32, r2: u32, c2: u32) -> Result<u64, CalcError> {
    let n = (r2 as u64 - r1 as u64 + 1) * (c2 as u64 - c1 as u64 + 1);
    if n > MAX_RANGE_CELLS {
        return Err(CalcError::Value);
    }
    Ok(n)
}

fn literal_value(input: &str) -> Value {
    if let Some(rest) = input.strip_prefix('\'') {
        return Value::Text(rest.to_string());
    }
    if looks_like_datetime(input) {
        if let Some((serial, _)) = parse_datetime_literal(input) {
            return Value::Number(serial);
        }
    }
    if let Some(n) = parse_number(input) {
        return Value::Number(n);
    }
    match input.trim().to_uppercase().as_str() {
        "WAHR" | "TRUE" | "ИСТИНА" => Value::Bool(true),
        "FALSCH" | "FALSE" | "ЛОЖЬ" => Value::Bool(false),
        _ => Value::Text(input.to_string()),
    }
}

/// Blattindex zu einem Namen (Groß-/Kleinschreibung egal); unbekannt -> #BEZUG!.
fn sheet_index(wb: &Workbook, name: &str) -> Result<usize, CalcError> {
    wb.sheets.iter().position(|s| s.name.eq_ignore_ascii_case(name.trim())).ok_or(CalcError::Ref)
}

/// Bereichsgrenzen eines Ausdrucks, auch mit Blattbezug: `(Blatt, r1, c1, r2, c2)`.
fn range_parts(expr: &Expr, current: usize, wb: &Workbook) -> Option<(usize, u32, u32, u32, u32)> {
    match expr {
        Expr::Range(r1, c1, r2, c2) => Some((current, *r1, *c1, *r2, *c2)),
        Expr::SheetRange(name, r1, c1, r2, c2) => sheet_index(wb, name).ok().map(|s| (s, *r1, *c1, *r2, *c2)),
        _ => None,
    }
}

impl Engine {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn invalidate(&mut self) {
        self.cache.clear();
        self.stack.clear();
        self.cond_cache.clear();
    }

    pub fn cached_count(&self) -> usize {
        self.cache.len()
    }

    /// Raw value of a cell (number, text, logical or empty).
    pub fn cell_value(&mut self, wb: &Workbook, sheet: usize, row: u32, col: u32) -> Result<Value, CalcError> {
        let key = (sheet, row, col);
        if let Some(v) = self.cache.get(&key) {
            return v.clone();
        }
        let Some(sh) = wb.sheets.get(sheet) else {
            return Err(CalcError::Ref);
        };
        let Some(cell) = sh.cells.get(&(row, col)) else {
            return Ok(Value::Empty);
        };
        let input = cell.input.trim();
        if input.is_empty() {
            return Ok(Value::Empty);
        }
        if self.stack.contains(&key) {
            return Err(CalcError::Cycle);
        }
        if self.stack.len() >= MAX_DEPTH {
            return Err(CalcError::Value);
        }
        self.stack.push(key);
        let result = if let Some(formula) = input.strip_prefix('=') {
            match parse_formula(formula) {
                Ok(expr) => self.eval(wb, sheet, &expr),
                Err(e) => Err(e),
            }
        } else {
            Ok(literal_value(input))
        };
        self.stack.pop();
        let result = match result {
            Ok(Value::Number(n)) if !n.is_finite() => Err(CalcError::Num),
            other => other,
        };
        self.cache.insert(key, result.clone());
        result
    }

    /// Formatted display text for a cell, including number format and errors.
    pub fn display(&mut self, wb: &Workbook, sheet: usize, row: u32, col: u32) -> String {
        match self.cell_value(wb, sheet, row, col) {
            Ok(Value::Empty) => String::new(),
            Ok(Value::Text(t)) => t,
            Ok(Value::Bool(b)) => bool_text(b),
            Ok(Value::Number(n)) => {
                let fmt = wb.sheets.get(sheet).and_then(|s| s.cells.get(&(row, col))).map(|c| c.format.number).unwrap_or_default();
                format_number(n, fmt)
            }
            Err(e) => e.code(),
        }
    }

    /// Namen unbekannter Funktionen (oder Namen), die auf diesem Blatt als
    /// Fehler in Zellen stehen – für den Hinweis in der Statuszeile.
    pub fn unknown_functions(&mut self, wb: &Workbook, sheet: usize) -> Vec<String> {
        let cells: Vec<(u32, u32)> = wb.sheets.get(sheet).map(|s| s.cells.keys().copied().collect()).unwrap_or_default();
        let mut names: Vec<String> = Vec::new();
        for (r, c) in cells {
            if let Err(CalcError::Name(n)) = self.cell_value(wb, sheet, r, c) {
                if !n.is_empty() && !names.contains(&n) {
                    names.push(n);
                }
            }
        }
        names
    }

    /// Value of a cell as number, or an error when it is not numeric.
    pub fn number_at(&mut self, wb: &Workbook, sheet: usize, row: u32, col: u32) -> Result<f64, CalcError> {
        let v = self.cell_value(wb, sheet, row, col)?;
        to_number(&v)
    }

    /// Wertet eine freie Formel (mit oder ohne führendes „=“) im Blatt `sheet` aus.
    pub fn eval_formula(&mut self, wb: &Workbook, sheet: usize, formula: &str) -> Result<Value, CalcError> {
        let f = formula.trim().trim_start_matches('=');
        match parse_formula(f) {
            Ok(expr) => self.eval(wb, sheet, &expr),
            Err(e) => Err(e),
        }
    }

    /// Formel-Regel der bedingten Formatierung: Die Formel gilt für die linke
    /// obere Zelle von `range`; relative Bezüge werden für jede Zelle verschoben.
    /// Wahr, wenn die Formel WAHR oder eine Zahl ungleich 0 ergibt.
    pub fn eval_condition(&mut self, wb: &Workbook, sheet: usize, row: u32, col: u32, range: [u32; 4], formula: &str) -> bool {
        let formula = formula.trim();
        if formula.is_empty() || formula.len() > MAX_CONDITIONAL_FORMULA_BYTES {
            return false;
        }
        let dr = row as i32 - range[0] as i32;
        let dc = col as i32 - range[1] as i32;
        let shifted = shift_refs(formula, dr, dc);
        if shifted.len() > MAX_FORMULA_BYTES {
            return false;
        }
        // Cache results by shifted formula (bounded by size and entry count), so
        // repeated cells and repaints do not re-parse the formula.
        let result = if shifted.len() <= 2_048 {
            let key = (sheet, shifted.clone());
            if let Some(cached) = self.cond_cache.get(&key) {
                cached.clone()
            } else {
                let r = self.eval_formula(wb, sheet, &shifted);
                if self.cond_cache.len() < 2_048 {
                    self.cond_cache.insert(key, r.clone());
                }
                r
            }
        } else {
            self.eval_formula(wb, sheet, &shifted)
        };
        match result {
            Ok(Value::Bool(b)) => b,
            Ok(Value::Number(n)) => n.abs() > 1e-12,
            Ok(Value::Text(t)) => {
                let u = t.to_uppercase();
                u == "WAHR" || u == "TRUE" || u == "ИСТИНА"
            }
            _ => false,
        }
    }

    /// Prüft einen Eingabetext gegen eine Datenüberprüfung (ohne die Zelle zu ändern).
    /// Für `custom` muss die Zelle vorher den neuen Wert enthalten.
    pub fn validation_text_ok(&mut self, wb: &Workbook, sheet: usize, r: u32, c: u32, rule: &DataValidation, text: &str) -> bool {
        let t = text.trim();
        if t.is_empty() {
            return true;
        }
        match rule.kind.as_str() {
            "list" => {
                let vals = dv_list_values(wb, self, sheet, rule);
                if vals.is_empty() {
                    return true;
                }
                vals.iter().any(|v| {
                    let vt = v.trim();
                    vt == t
                        || vt.eq_ignore_ascii_case(t)
                        || match (vt.replace(',', ".").parse::<f64>(), t.replace(',', ".").parse::<f64>()) {
                            (Ok(a), Ok(b)) => (a - b).abs() < 1e-9,
                            _ => false,
                        }
                })
            }
            "whole" | "decimal" => {
                let Some(v) = dv_number(t) else { return false };
                if rule.kind == "whole" && (v.fract()).abs() > 1e-9 {
                    return false;
                }
                let Some(a) = dv_number(&rule.formula1) else { return true };
                let b = dv_number(&rule.formula2);
                dv_compare(v, &rule.operator, a, b)
            }
            "textLength" => {
                let Some(a) = dv_number(&rule.formula1) else { return true };
                let b = dv_number(&rule.formula2);
                dv_compare(t.chars().count() as f64, &rule.operator, a, b)
            }
            "date" => {
                let Some(v) = dv_number(t) else { return false };
                let Some(a) = dv_number(&rule.formula1) else { return true };
                let b = dv_number(&rule.formula2);
                dv_compare(v, &rule.operator, a, b)
            }
            "custom" => {
                let f = rule.formula1.trim().trim_start_matches('=');
                if f.is_empty() {
                    return true;
                }
                self.eval_condition(wb, sheet, r, c, rule.range, f)
            }
            _ => true,
        }
    }

    /// Gültigkeit des aktuellen Zellwerts.
    pub fn validation_ok(&mut self, wb: &Workbook, sheet: usize, r: u32, c: u32, rule: &DataValidation) -> bool {
        let text = wb.sheets.get(sheet).map(|s| s.input(r, c)).unwrap_or("");
        self.validation_text_ok(wb, sheet, r, c, rule, text)
    }

    fn eval(&mut self, wb: &Workbook, sheet: usize, expr: &Expr) -> Result<Value, CalcError> {
        match expr {
            Expr::Num(n) => Ok(Value::Number(*n)),
            Expr::Str(s) => Ok(Value::Text(s.clone())),
            Expr::Bool(b) => Ok(Value::Bool(*b)),
            Expr::Ref(r, c) => {
                if *r < 1 || *r > MAX_ROWS || *c < 1 || *c > MAX_COLS {
                    return Err(CalcError::Ref);
                }
                self.cell_value(wb, sheet, *r, *c)
            }
            Expr::Range(r1, c1, r2, c2) => {
                range_size((*r1).min(*r2), (*c1).min(*c2), (*r1).max(*r2), (*c1).max(*c2))?;
                self.cell_value(wb, sheet, *r1, *c1)
            }
            Expr::SheetRef(name, r, c) => {
                if *r < 1 || *r > MAX_ROWS || *c < 1 || *c > MAX_COLS {
                    return Err(CalcError::Ref);
                }
                let si = sheet_index(wb, name)?;
                self.cell_value(wb, si, *r, *c)
            }
            Expr::SheetRange(name, r1, c1, r2, c2) => {
                range_size((*r1).min(*r2), (*c1).min(*c2), (*r1).max(*r2), (*c1).max(*c2))?;
                let si = sheet_index(wb, name)?;
                self.cell_value(wb, si, *r1, *c1)
            }
            Expr::Unary(op, inner) => {
                let v = self.eval(wb, sheet, inner)?;
                let n = to_number(&v)?;
                Ok(Value::Number(if *op == '-' { -n } else { n }))
            }
            Expr::Percent(inner) => {
                let v = self.eval(wb, sheet, inner)?;
                Ok(Value::Number(to_number(&v)? / 100.0))
            }
            Expr::Binary(op, a, b) => {
                let va = self.eval(wb, sheet, a)?;
                let vb = self.eval(wb, sheet, b)?;
                binary_op(*op, &va, &vb)
            }
            Expr::Call(name, args) => self.call(wb, sheet, name, args),
            Expr::Err(e) => Err(e.clone()),
        }
    }

    fn collect_numbers(&mut self, wb: &Workbook, sheet: usize, args: &[Expr]) -> Result<Vec<f64>, CalcError> {
        let mut out = Vec::new();
        for arg in args {
            if let Some((si, r1, c1, r2, c2)) = range_parts(arg, sheet, wb) {
                range_size(r1, c1, r2, c2)?;
                for r in r1..=r2 {
                    for c in c1..=c2 {
                        if let Value::Number(n) = self.cell_value(wb, si, r, c)? {
                            out.push(n);
                        }
                    }
                }
                continue;
            }
            match arg {
                other => {
                    let v = self.eval(wb, sheet, other)?;
                    match v {
                        Value::Number(n) => out.push(n),
                        Value::Bool(b) => out.push(if b { 1.0 } else { 0.0 }),
                        Value::Empty => {}
                        Value::Text(t) => match parse_number(&t) {
                            Some(n) => out.push(n),
                            None => return Err(CalcError::Value),
                        },
                    }
                }
            }
        }
        Ok(out)
    }

    fn range_values(&mut self, wb: &Workbook, sheet: usize, expr: &Expr) -> Result<Vec<Value>, CalcError> {
        if let Some((si, r1, c1, r2, c2)) = range_parts(expr, sheet, wb) {
            range_size(r1, c1, r2, c2)?;
            let mut out = Vec::new();
            for r in r1..=r2 {
                for c in c1..=c2 {
                    out.push(self.cell_value(wb, si, r, c)?);
                }
            }
            return Ok(out);
        }
        Ok(vec![self.eval(wb, sheet, expr)?])
    }

    fn arg_value(&mut self, wb: &Workbook, sheet: usize, args: &[Expr], index: usize) -> Result<Value, CalcError> {
        match args.get(index) {
            Some(a) => self.eval(wb, sheet, a),
            None => Err(CalcError::ArgCount),
        }
    }

    fn call(&mut self, wb: &Workbook, sheet: usize, name: &str, args: &[Expr]) -> Result<Value, CalcError> {
        let name = name.to_uppercase();
        let n = name.as_str();
        match n {
            "WENN" | "IF" | "ЕСЛИ" => {
                if args.len() < 2 || args.len() > 3 {
                    return Err(CalcError::ArgCount);
                }
                let cond = self.eval(wb, sheet, &args[0])?;
                if to_bool(&cond)? {
                    self.eval(wb, sheet, &args[1])
                } else if args.len() == 3 {
                    self.eval(wb, sheet, &args[2])
                } else {
                    Ok(Value::Bool(false))
                }
            }
            "WENNFEHLER" | "IFERROR" | "ЕСЛИОШИБКА" => {
                if args.len() != 2 {
                    return Err(CalcError::ArgCount);
                }
                match self.eval(wb, sheet, &args[0]) {
                    Ok(v) => Ok(v),
                    Err(_) => self.eval(wb, sheet, &args[1]),
                }
            }
            "SUMME" | "SUM" | "СУММ" => {
                let nums = self.collect_numbers(wb, sheet, args)?;
                Ok(Value::Number(nums.iter().sum()))
            }
            "MITTELWERT" | "AVERAGE" | "СРЗНАЧ" => {
                let nums = self.collect_numbers(wb, sheet, args)?;
                if nums.is_empty() {
                    return Err(CalcError::DivZero);
                }
                Ok(Value::Number(nums.iter().sum::<f64>() / nums.len() as f64))
            }
            "MIN" | "МИН" => {
                let nums = self.collect_numbers(wb, sheet, args)?;
                let min = nums.iter().cloned().fold(f64::INFINITY, f64::min);
                Ok(Value::Number(if nums.is_empty() { 0.0 } else { min }))
            }
            "MAX" | "МАКС" => {
                let nums = self.collect_numbers(wb, sheet, args)?;
                Ok(Value::Number(if nums.is_empty() { 0.0 } else { nums.iter().cloned().fold(f64::NEG_INFINITY, f64::max) }))
            }
            "ANZAHL" | "COUNT" | "СЧЁТ" | "СЧЕТ" => {
                let nums = self.collect_numbers(wb, sheet, args)?;
                Ok(Value::Number(nums.len() as f64))
            }
            "ANZAHL2" | "COUNTA" | "СЧЁТЗ" | "СЧЕТЗ" => {
                let mut count = 0usize;
                for arg in args {
                    for v in self.range_values(wb, sheet, arg)? {
                        if v != Value::Empty {
                            count += 1;
                        }
                    }
                }
                Ok(Value::Number(count as f64))
            }
            "PRODUKT" | "PRODUCT" | "ПРОИЗВЕД" => {
                let nums = self.collect_numbers(wb, sheet, args)?;
                if nums.is_empty() {
                    return Ok(Value::Number(0.0));
                }
                Ok(Value::Number(nums.iter().product()))
            }
            "MEDIAN" | "МЕДИАНА" => {
                let mut nums = self.collect_numbers(wb, sheet, args)?;
                if nums.is_empty() {
                    return Err(CalcError::Num);
                }
                nums.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
                let mid = nums.len() / 2;
                let v = if nums.len() % 2 == 1 { nums[mid] } else { (nums[mid - 1] + nums[mid]) / 2.0 };
                Ok(Value::Number(v))
            }
            "UND" | "AND" | "И" | "ODER" | "OR" | "ИЛИ" => {
                let is_and = matches!(n, "UND" | "AND" | "И");
                if args.is_empty() {
                    return Err(CalcError::ArgCount);
                }
                let mut result = is_and;
                for arg in args {
                    for v in self.range_values(wb, sheet, arg)? {
                        match v {
                            Value::Empty => {}
                            other => {
                                let b = to_bool(&other)?;
                                result = if is_and { result && b } else { result || b };
                            }
                        }
                    }
                }
                Ok(Value::Bool(result))
            }
            "NICHT" | "NOT" | "НЕ" => {
                let v = self.arg_value(wb, sheet, args, 0)?;
                Ok(Value::Bool(!to_bool(&v)?))
            }
            "RUNDEN" | "ROUND" | "ОКРУГЛ" | "AUFRUNDEN" | "ROUNDUP" | "ОКРУГЛВВЕРХ" | "ABRUNDEN" | "ROUNDDOWN" | "ОКРУГЛВНИЗ" => {
                let v = self.arg_value(wb, sheet, args, 0)?;
                let x = to_number(&v)?;
                let digits_v = if args.len() > 1 { self.arg_value(wb, sheet, args, 1)? } else { Value::Number(0.0) };
                let digits = to_number(&digits_v)?.trunc() as i32;
                let factor = 10f64.powi(digits.clamp(-15, 15));
                let scaled = x * factor;
                let rounded = match n {
                    "RUNDEN" | "ROUND" | "ОКРУГЛ" => {
                        if scaled >= 0.0 {
                            (scaled + 0.5).floor()
                        } else {
                            (scaled - 0.5).ceil()
                        }
                    }
                    "AUFRUNDEN" | "ROUNDUP" | "ОКРУГЛВВЕРХ" => {
                        if scaled >= 0.0 {
                            scaled.ceil()
                        } else {
                            scaled.floor()
                        }
                    }
                    _ => {
                        if scaled >= 0.0 {
                            scaled.floor()
                        } else {
                            scaled.ceil()
                        }
                    }
                };
                Ok(Value::Number(rounded / factor))
            }
            "ABS" | "АБС" => Ok(Value::Number(to_number(&self.arg_value(wb, sheet, args, 0)?)?.abs())),
            "HEUTE" | "TODAY" | "СЕГОДНЯ" => {
                if !args.is_empty() {
                    return Err(CalcError::ArgCount);
                }
                Ok(Value::Number(today_serial()))
            }
            "DATUM" | "DATE" | "ДАТА" => {
                if args.len() != 3 {
                    return Err(CalcError::ArgCount);
                }
                let y = to_number(&self.arg_value(wb, sheet, args, 0)?)?.trunc() as i64;
                let m = to_number(&self.arg_value(wb, sheet, args, 1)?)?.trunc() as i64;
                let d = to_number(&self.arg_value(wb, sheet, args, 2)?)?.trunc() as i64;
                let total_months = y * 12 + (m - 1);
                let yy = total_months.div_euclid(12);
                let mm = (total_months.rem_euclid(12) + 1) as u32;
                if !(0..=9999).contains(&yy) {
                    return Err(CalcError::Num);
                }
                let serial = serial_from_days(days_from_civil(yy, mm, 1)) + d - 1;
                Ok(Value::Number(serial as f64))
            }
            "TEXT" | "ТЕКСТ" => {
                if args.len() != 2 {
                    return Err(CalcError::ArgCount);
                }
                let v = self.arg_value(wb, sheet, args, 0)?;
                let code = to_text(&self.arg_value(wb, sheet, args, 1)?);
                Ok(Value::Text(format_text(&v, &code)))
            }
            "GANZZAHL" | "INT" | "ЦЕЛОЕ" => Ok(Value::Number(to_number(&self.arg_value(wb, sheet, args, 0)?)?.floor())),
            "REST" | "MOD" | "ОСТАТ" => {
                let a = to_number(&self.arg_value(wb, sheet, args, 0)?)?;
                let b = to_number(&self.arg_value(wb, sheet, args, 1)?)?;
                if b == 0.0 {
                    return Err(CalcError::DivZero);
                }
                Ok(Value::Number(a - b * (a / b).floor()))
            }
            "WURZEL" | "SQRT" | "КОРЕНЬ" => {
                let x = to_number(&self.arg_value(wb, sheet, args, 0)?)?;
                if x < 0.0 {
                    return Err(CalcError::Num);
                }
                Ok(Value::Number(x.sqrt()))
            }
            "POTENZ" | "POWER" | "СТЕПЕНЬ" => {
                let a = to_number(&self.arg_value(wb, sheet, args, 0)?)?;
                let b = to_number(&self.arg_value(wb, sheet, args, 1)?)?;
                Ok(Value::Number(a.powf(b)))
            }
            "VORZEICHEN" | "SIGN" | "ЗНАК" => {
                let x = to_number(&self.arg_value(wb, sheet, args, 0)?)?;
                Ok(Value::Number(if x > 0.0 { 1.0 } else if x < 0.0 { -1.0 } else { 0.0 }))
            }
            "EXP" | "ЭКСП" => Ok(Value::Number(to_number(&self.arg_value(wb, sheet, args, 0)?)?.exp())),
            "LN" => {
                let x = to_number(&self.arg_value(wb, sheet, args, 0)?)?;
                if x <= 0.0 {
                    return Err(CalcError::Num);
                }
                Ok(Value::Number(x.ln()))
            }
            "LOG" | "LOG10" => {
                let x = to_number(&self.arg_value(wb, sheet, args, 0)?)?;
                if x <= 0.0 {
                    return Err(CalcError::Num);
                }
                Ok(Value::Number(x.log10()))
            }
            "PI" | "ПИ" => Ok(Value::Number(std::f64::consts::PI)),
            "LÄNGE" | "LAENGE" | "LEN" | "ДЛСТР" => {
                let t = to_text(&self.arg_value(wb, sheet, args, 0)?);
                Ok(Value::Number(t.chars().count() as f64))
            }
            "LINKS" | "LEFT" | "ЛЕВСИМВ" => {
                let t = to_text(&self.arg_value(wb, sheet, args, 0)?);
                let count = if args.len() > 1 { to_number(&self.arg_value(wb, sheet, args, 1)?)?.trunc().max(0.0) as usize } else { 1 };
                Ok(Value::Text(t.chars().take(count).collect()))
            }
            "RECHTS" | "RIGHT" | "ПРАВСИМВ" => {
                let t = to_text(&self.arg_value(wb, sheet, args, 0)?);
                let count = if args.len() > 1 { to_number(&self.arg_value(wb, sheet, args, 1)?)?.trunc().max(0.0) as usize } else { 1 };
                let total = t.chars().count();
                Ok(Value::Text(t.chars().skip(total.saturating_sub(count)).collect()))
            }
            "TEIL" | "MID" | "ПСТР" => {
                let t = to_text(&self.arg_value(wb, sheet, args, 0)?);
                let start = to_number(&self.arg_value(wb, sheet, args, 1)?)?.trunc().max(1.0) as usize;
                let count = to_number(&self.arg_value(wb, sheet, args, 2)?)?.trunc().max(0.0) as usize;
                Ok(Value::Text(t.chars().skip(start - 1).take(count).collect()))
            }
            "GROSS" | "UPPER" | "ПРОПИСН" => Ok(Value::Text(to_text(&self.arg_value(wb, sheet, args, 0)?).to_uppercase())),
            "KLEIN" | "LOWER" | "СТРОЧН" => Ok(Value::Text(to_text(&self.arg_value(wb, sheet, args, 0)?).to_lowercase())),
            "GLÄTTEN" | "GLAETTEN" | "TRIM" | "СЖПРОБЕЛЫ" => {
                let t = to_text(&self.arg_value(wb, sheet, args, 0)?);
                Ok(Value::Text(t.split_whitespace().collect::<Vec<_>>().join(" ")))
            }
            "VERKETTEN" | "CONCATENATE" | "CONCAT" | "TEXTKETTE" | "СЦЕПИТЬ" => {
                let mut out = String::new();
                for arg in args {
                    for v in self.range_values(wb, sheet, arg)? {
                        out.push_str(&to_text(&v));
                    }
                }
                Ok(Value::Text(out))
            }
            "WERT" | "VALUE" | "ЗНАЧЕН" => {
                let t = to_text(&self.arg_value(wb, sheet, args, 0)?);
                parse_number(&t).map(Value::Number).ok_or(CalcError::Value)
            }
            "ZÄHLENWENN" | "ZAEHLENWENN" | "COUNTIF" | "СЧЁТЕСЛИ" | "СЧЕТЕСЛИ" => {
                if args.len() != 2 {
                    return Err(CalcError::ArgCount);
                }
                let values = self.range_values(wb, sheet, &args[0])?;
                let criteria = self.arg_value(wb, sheet, args, 1)?;
                let count = values.iter().filter(|v| matches_criteria(v, &criteria)).count();
                Ok(Value::Number(count as f64))
            }
            "SUMMEWENN" | "SUMIF" | "СУММЕСЛИ" => {
                if args.len() < 2 || args.len() > 3 {
                    return Err(CalcError::ArgCount);
                }
                let values = self.range_values(wb, sheet, &args[0])?;
                let criteria = self.arg_value(wb, sheet, args, 1)?;
                let sum_values = if args.len() == 3 { self.range_values(wb, sheet, &args[2])? } else { values.clone() };
                let mut total = 0.0;
                for (i, v) in values.iter().enumerate() {
                    if matches_criteria(v, &criteria) {
                        if let Some(Value::Number(x)) = sum_values.get(i) {
                            total += x;
                        }
                    }
                }
                Ok(Value::Number(total))
            }
            "MITTELWERTWENN" | "AVERAGEIF" | "СРЗНАЧЕСЛИ" => {
                if args.len() < 2 || args.len() > 3 {
                    return Err(CalcError::ArgCount);
                }
                let values = self.range_values(wb, sheet, &args[0])?;
                let criteria = self.arg_value(wb, sheet, args, 1)?;
                let avg_values = if args.len() == 3 { self.range_values(wb, sheet, &args[2])? } else { values.clone() };
                let mut total = 0.0;
                let mut count = 0usize;
                for (i, v) in values.iter().enumerate() {
                    if matches_criteria(v, &criteria) {
                        if let Some(Value::Number(x)) = avg_values.get(i) {
                            total += x;
                            count += 1;
                        }
                    }
                }
                if count == 0 {
                    return Err(CalcError::DivZero);
                }
                Ok(Value::Number(total / count as f64))
            }
            "SVERWEIS" | "VLOOKUP" | "ВПР" => {
                if args.len() < 3 || args.len() > 4 {
                    return Err(CalcError::ArgCount);
                }
                let lookup = self.arg_value(wb, sheet, args, 0)?;
                let (si, r1, c1, r2, c2) = range_parts(&args[1], sheet, wb).ok_or(CalcError::Value)?;
                let col_index = to_number(&self.arg_value(wb, sheet, args, 2)?)?.trunc() as i64;
                if col_index < 1 || c1 as i64 + col_index - 1 > c2 as i64 {
                    return Err(CalcError::Ref);
                }
                let approx = if args.len() == 4 { to_bool(&self.arg_value(wb, sheet, args, 3)?)? } else { true };
                let target_col = (c1 as i64 + col_index - 1) as u32;
                let mut found: Option<u32> = None;
                for r in r1..=r2 {
                    let key = self.cell_value(wb, si, r, c1)?;
                    if !approx {
                        if compare_values(&key, &lookup)? == std::cmp::Ordering::Equal && key != Value::Empty {
                            found = Some(r);
                            break;
                        }
                    } else {
                        match (&key, &lookup) {
                            (Value::Number(k), Value::Number(l)) => {
                                if k <= l {
                                    found = Some(r);
                                } else {
                                    break;
                                }
                            }
                            (Value::Text(k), Value::Text(l)) => {
                                if k.to_lowercase().as_str() <= l.to_lowercase().as_str() {
                                    found = Some(r);
                                } else {
                                    break;
                                }
                            }
                            _ => {}
                        }
                    }
                }
                match found {
                    Some(r) => self.cell_value(wb, si, r, target_col),
                    None => Err(CalcError::Na),
                }
            }
            "WVERWEIS" | "HLOOKUP" | "ГПР" => {
                if args.len() < 3 || args.len() > 4 {
                    return Err(CalcError::ArgCount);
                }
                let lookup = self.arg_value(wb, sheet, args, 0)?;
                let (si, r1, c1, r2, c2) = range_parts(&args[1], sheet, wb).ok_or(CalcError::Value)?;
                let row_index = to_number(&self.arg_value(wb, sheet, args, 2)?)?.trunc() as i64;
                if row_index < 1 || r1 as i64 + row_index - 1 > r2 as i64 {
                    return Err(CalcError::Ref);
                }
                let approx = if args.len() == 4 { to_bool(&self.arg_value(wb, sheet, args, 3)?)? } else { true };
                let target_row = (r1 as i64 + row_index - 1) as u32;
                let mut found: Option<u32> = None;
                for cc in c1..=c2 {
                    let key = self.cell_value(wb, si, r1, cc)?;
                    if !approx {
                        if compare_values(&key, &lookup)? == std::cmp::Ordering::Equal && key != Value::Empty {
                            found = Some(cc);
                            break;
                        }
                    } else {
                        match (&key, &lookup) {
                            (Value::Number(k), Value::Number(l)) => {
                                if k <= l {
                                    found = Some(cc);
                                } else {
                                    break;
                                }
                            }
                            (Value::Text(k), Value::Text(l)) => {
                                if k.to_lowercase().as_str() <= l.to_lowercase().as_str() {
                                    found = Some(cc);
                                } else {
                                    break;
                                }
                            }
                            _ => {}
                        }
                    }
                }
                match found {
                    Some(cc) => self.cell_value(wb, si, target_row, cc),
                    None => Err(CalcError::Na),
                }
            }
            "INDEX" | "ИНДЕКС" => {
                if args.len() < 2 || args.len() > 3 {
                    return Err(CalcError::ArgCount);
                }
                let (si, r1, c1, r2, c2) = range_parts(&args[0], sheet, wb).ok_or(CalcError::Value)?;
                let row_off = to_number(&self.arg_value(wb, sheet, args, 1)?)?.trunc() as i64;
                let col_off = if args.len() == 3 { to_number(&self.arg_value(wb, sheet, args, 2)?)?.trunc() as i64 } else { 1 };
                if row_off < 1 || col_off < 1 || r1 as i64 + row_off - 1 > r2 as i64 || c1 as i64 + col_off - 1 > c2 as i64 {
                    return Err(CalcError::Ref);
                }
                self.cell_value(wb, si, (r1 as i64 + row_off - 1) as u32, (c1 as i64 + col_off - 1) as u32)
            }
            "VERGLEICH" | "MATCH" | "ПОИСКПОЗ" => {
                if args.len() < 2 || args.len() > 3 {
                    return Err(CalcError::ArgCount);
                }
                let lookup = self.arg_value(wb, sheet, args, 0)?;
                let values = self.range_values(wb, sheet, &args[1])?;
                let match_type = if args.len() == 3 { to_number(&self.arg_value(wb, sheet, args, 2)?)?.trunc() as i32 } else { 1 };
                if match_type == 0 {
                    for (i, v) in values.iter().enumerate() {
                        if *v != Value::Empty && compare_values(v, &lookup)? == std::cmp::Ordering::Equal {
                            return Ok(Value::Number((i + 1) as f64));
                        }
                    }
                    return Err(CalcError::Na);
                }
                let mut best: Option<usize> = None;
                for (i, v) in values.iter().enumerate() {
                    if *v == Value::Empty {
                        continue;
                    }
                    let ord = compare_values(v, &lookup)?;
                    let ok = if match_type > 0 { ord != std::cmp::Ordering::Greater } else { ord != std::cmp::Ordering::Less };
                    if ok {
                        best = Some(i);
                    } else if match_type > 0 {
                        break;
                    }
                }
                match best {
                    Some(i) => Ok(Value::Number((i + 1) as f64)),
                    None => Err(CalcError::Na),
                }
            }
            _ => Err(CalcError::Name(name)),
        }
    }
}

fn binary_op(op: BinOp, a: &Value, b: &Value) -> Result<Value, CalcError> {
    use std::cmp::Ordering;
    match op {
        BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div | BinOp::Pow => {
            let x = to_number(a)?;
            let y = to_number(b)?;
            let r = match op {
                BinOp::Add => x + y,
                BinOp::Sub => x - y,
                BinOp::Mul => x * y,
                BinOp::Div => {
                    if y == 0.0 {
                        return Err(CalcError::DivZero);
                    }
                    x / y
                }
                BinOp::Pow => x.powf(y),
                _ => unreachable!(),
            };
            if !r.is_finite() {
                return Err(CalcError::Num);
            }
            Ok(Value::Number(r))
        }
        BinOp::Concat => Ok(Value::Text(format!("{}{}", to_text(a), to_text(b)))),
        BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Gt | BinOp::Le | BinOp::Ge => {
            let ord = compare_values(a, b)?;
            let result = match op {
                BinOp::Eq => ord == Ordering::Equal,
                BinOp::Ne => ord != Ordering::Equal,
                BinOp::Lt => ord == Ordering::Less,
                BinOp::Gt => ord == Ordering::Greater,
                BinOp::Le => ord != Ordering::Greater,
                BinOp::Ge => ord != Ordering::Less,
                _ => unreachable!(),
            };
            Ok(Value::Bool(result))
        }
    }
}

/// Criteria used by SUMEWENN/COUNTIF: numbers, text, comparisons (`">5"`,
/// `"<>0"`, `"<=3"`) and simple wildcards (`*`, `?`).
fn matches_criteria(value: &Value, criteria: &Value) -> bool {
    match criteria {
        Value::Number(n) => match value {
            Value::Number(x) => (x - n).abs() < 1e-12,
            _ => false,
        },
        Value::Bool(b) => matches!(value, Value::Bool(x) if x == b),
        Value::Empty => *value == Value::Empty,
        Value::Text(raw) => {
            let s = raw.trim();
            let (op, rest) = if let Some(r) = s.strip_prefix(">=") {
                (">=", r)
            } else if let Some(r) = s.strip_prefix("<=") {
                ("<=", r)
            } else if let Some(r) = s.strip_prefix("<>") {
                ("<>", r)
            } else if let Some(r) = s.strip_prefix('>') {
                (">", r)
            } else if let Some(r) = s.strip_prefix('<') {
                ("<", r)
            } else if let Some(r) = s.strip_prefix('=') {
                ("=", r)
            } else {
                ("=", s)
            };
            let rest = rest.trim();
            if let Some(num) = parse_number(rest) {
                let x = match value {
                    Value::Number(x) => Some(*x),
                    Value::Bool(b) => Some(if *b { 1.0 } else { 0.0 }),
                    Value::Empty => Some(0.0),
                    Value::Text(t) => parse_number(t),
                };
                return match x {
                    Some(x) => match op {
                        ">=" => x >= num,
                        "<=" => x <= num,
                        "<>" => (x - num).abs() >= 1e-12,
                        ">" => x > num,
                        "<" => x < num,
                        _ => (x - num).abs() < 1e-12,
                    },
                    None => op == "<>",
                };
            }
            let text = match value {
                Value::Text(t) => t.clone(),
                Value::Bool(b) => bool_text(*b),
                Value::Number(n) => format_number(*n, NumberFormat::General),
                Value::Empty => String::new(),
            };
            let text_l = text.to_lowercase();
            let pat_l = rest.to_lowercase();
            let equal = if pat_l.contains('*') || pat_l.contains('?') { wildcard_match(&pat_l, &text_l) } else { text_l == pat_l };
            match op {
                "<>" => !equal,
                _ => equal,
            }
        }
    }
}

fn wildcard_match(pattern: &str, text: &str) -> bool {
    let p: Vec<char> = pattern.chars().collect();
    let t: Vec<char> = text.chars().collect();
    // Iterative wildcard matching with backtracking for '*'.
    let (mut pi, mut ti) = (0usize, 0usize);
    let mut star: Option<usize> = None;
    let mut mark = 0usize;
    while ti < t.len() {
        if pi < p.len() && (p[pi] == '?' || p[pi] == t[ti]) {
            pi += 1;
            ti += 1;
        } else if pi < p.len() && p[pi] == '*' {
            star = Some(pi);
            mark = ti;
            pi += 1;
        } else if let Some(s) = star {
            pi = s + 1;
            mark += 1;
            ti = mark;
        } else {
            return false;
        }
    }
    while pi < p.len() && p[pi] == '*' {
        pi += 1;
    }
    pi == p.len()
}


/// Shift relative cell references in a formula by (dr, dc) rows/columns.
/// References with `$` stay fixed (`$A$1`, `$A1`, `A$1`); text in quotes is untouched.
pub fn shift_formula(formula: &str, dr: i32, dc: i32) -> String {
    if !formula.starts_with('=') {
        return formula.to_string();
    }
    let chars: Vec<char> = formula.chars().collect();
    let mut out = String::new();
    let mut i = 0usize;
    let mut in_str = false;
    while i < chars.len() {
        let c = chars[i];
        if c == '"' {
            in_str = !in_str;
            out.push(c);
            i += 1;
            continue;
        }
        let prev_ok = i == 0 || {
            let p = chars[i - 1];
            !(p.is_ascii_alphanumeric() || p == '_' || p == '$' || p == '.')
        };
        if !in_str && prev_ok && (c == '$' || c.is_ascii_uppercase()) {
            let mut j = i;
            let col_abs = chars.get(j) == Some(&'$');
            if col_abs {
                j += 1;
            }
            let col_start = j;
            while j < chars.len() && chars[j].is_ascii_uppercase() {
                j += 1;
            }
            let col_len = j - col_start;
            let row_abs = chars.get(j) == Some(&'$');
            let mut k = j + if row_abs { 1 } else { 0 };
            let row_start = k;
            while k < chars.len() && chars[k].is_ascii_digit() {
                k += 1;
            }
            let row_len = k - row_start;
            let next_ok = k >= chars.len() || {
                let n = chars[k];
                !(n.is_ascii_alphanumeric() || n == '_' || n == '(' || n == '$')
            };
            if col_len >= 1 && col_len <= 3 && row_len >= 1 && row_len <= 6 && next_ok {
                let col_s: String = chars[col_start..col_start + col_len].iter().collect();
                let row_s: String = chars[row_start..row_start + row_len].iter().collect();
                let col = col_s.chars().fold(0i64, |a, ch| a * 26 + (ch as i64 - 64));
                let row: i64 = row_s.parse().unwrap_or(1);
                let nc = if col_abs { col } else { col + dc as i64 };
                let nr = if row_abs { row } else { row + dr as i64 };
                if nc >= 1 && nc <= 16384 && nr >= 1 && nr <= 1048576 {
                    if col_abs {
                        out.push('$');
                    }
                    out.push_str(&column_name(nc as u32));
                    if row_abs {
                        out.push('$');
                    }
                    out.push_str(&nr.to_string());
                } else {
                    out.push_str("#BEZUG!");
                }
                i = k;
                continue;
            }
        }
        out.push(c);
        i += 1;
    }
    out
}

/// Value to put into a filled cell: formulas are shifted, everything else is copied.
pub fn fill_value(input: &str, dr: i32, dc: i32) -> String {
    if input.starts_with('=') {
        shift_formula(input, dr, dc)
    } else {
        input.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sheet_with(rows: &[(&str, &str)]) -> (Workbook, Engine) {
        let mut wb = Workbook::default();
        for (addr, input) in rows {
            let (r, c) = parse_address(addr).unwrap();
            wb.set_input(0, r, c, input);
        }
        (wb, Engine::new())
    }

    fn show(wb: &mut Workbook, engine: &mut Engine, addr: &str) -> String {
        let (r, c) = parse_address(addr).unwrap();
        engine.display(wb, 0, r, c)
    }

    #[test]
    fn parser_rejects_deep_nesting() {
        let parens = format!("{}1{}", "(".repeat(5000), ")".repeat(5000));
        assert!(matches!(parse_formula(&parens), Err(CalcError::Syntax(_))));
        let unary = format!("{}1", "-".repeat(5000));
        assert!(matches!(parse_formula(&unary), Err(CalcError::Syntax(_))));
        let calls = format!("{}1{}", "ABS(".repeat(5000), ")".repeat(5000));
        assert!(matches!(parse_formula(&calls), Err(CalcError::Syntax(_))));
        assert!(parse_formula("((((1+2))))").is_ok());
    }

    #[test]
    fn parser_rejects_flat_chains() {
        let plus = format!("{}1", "1+".repeat(5000));
        assert!(matches!(parse_formula(&plus), Err(CalcError::Syntax(_))));
        let long = format!("{}1", "1+".repeat(15_000));
        assert!(matches!(parse_formula(&long), Err(CalcError::Syntax(_))));
        let mul = format!("{}1", "1*".repeat(5000));
        assert!(matches!(parse_formula(&mul), Err(CalcError::Syntax(_))));
        let pct = format!("1{}", "%".repeat(10_000));
        assert!(matches!(parse_formula(&pct), Err(CalcError::Syntax(_))));
        let concat = format!("{}1", "\"a\"&".repeat(3000));
        assert!(matches!(parse_formula(&concat), Err(CalcError::Syntax(_))));
        // 2,000 terms stays valid (3,999 nodes, below the 4,096 node cap).
        let ok = format!("{}1", "1+".repeat(1999));
        assert!(parse_formula(&ok).is_ok());
    }

    #[test]
    fn oversized_conditional_formulas_are_rejected() {
        let big = format!("=A1>{}", "9".repeat(MAX_FORMULA_BYTES + 100));
        let json = format!(
            r##"{{"format":"strudel-calc","version":1,"name":"X","active":0,"sheets":[{{"name":"S","cells":[[[1,1],{{"input":"5"}}]],"conditionals":[{{"range":[1,1,50000,256],"op":"expression","formulas":["{big}"],"fill":"#ffee00"}},{{"range":[1,1,10,10],"op":"expression","formulas":["A1>1"],"fill":"#eeffee"}}]}}]}}"##
        );
        let mut wb = Workbook::from_json(&json).unwrap();
        assert_eq!(wb.sheets[0].conditionals.len(), 1);
        assert_eq!(wb.sheets[0].conditionals[0].formulas[0], "A1>1");
        let mut e = Engine::new();
        assert!(e.eval_condition(&wb, 0, 1, 1, [1, 1, 10, 10], "A1>1"));
        let huge = format!("A1+{}", "1+".repeat(MAX_FORMULA_BYTES));
        assert!(!e.eval_condition(&wb, 0, 1, 1, [1, 1, 50000, 256], &huge));
    }

    #[test]
    fn json_chart_ranges_and_cells_are_clamped() {
        let json = r##"{"format":"strudel-calc","version":1,"name":"X","active":0,"sheets":[{"name":"S","cells":[[[1,1],{"input":"1"}],[[99999,1],{"input":"far"}]],"charts":[{"id":1,"kind":"pie","r0":0,"c0":0,"r1":4000000000,"c1":4294967295}]}]}"##;
        let wb = Workbook::from_json(json).unwrap();
        let sh = &wb.sheets[0];
        assert!(sh.cells.len() == 1);
        assert!(sh.cells.contains_key(&(1, 1)));
        let c = &sh.charts[0];
        assert_eq!(c.kind, "pie");
        assert!(c.r1 < MAX_ROWS && c.c1 < MAX_COLS);
        assert!((u64::from(c.r1 - c.r0 + 1)) * u64::from(c.c1 - c.c0 + 1) <= MAX_CHART_CELLS);
    }

    #[test]
    fn json_limits_merges_charts_conditionals_and_heights() {
        let chart = r#"{"id":1,"kind":"bar","r0":0,"c0":0,"r1":4294967295,"c1":4294967295}"#;
        let charts = vec![chart; 30].join(",");
        let cond = r##"{"range":[1,1,4294967295,4294967295],"op":"colorScale","colors":["#ffffff","#ff0000"]}"##;
        let conds = vec![cond; 200].join(",");
        let heights: Vec<String> = (0..5000).map(|i| format!("[{},30.0]", i + 1)).collect();
        let json = format!(
            r#"{{"format":"strudel-calc","version":1,"name":"X","active":0,"sheets":[{{"name":"S","merges":[[1,1,20000000,20000000],[0,0,0,0]],"charts":[{charts}],"conditionals":[{conds}],"row_heights":[{}],"col_widths":[[1,999999.0],[300,50.0]],"print_area":[1,1,999999,999999]}}]}}"#,
            heights.join(",")
        );
        let wb = Workbook::from_json(&json).unwrap();
        let sh = &wb.sheets[0];
        assert_eq!(sh.merges, vec![[1, 1, MAX_ROWS, MAX_COLS]]);
        assert!(sh.charts.len() <= MAX_CHARTS_PER_SHEET);
        let c = &sh.charts[0];
        assert!((u64::from(c.r1 - c.r0 + 1)) * u64::from(c.c1 - c.c0 + 1) <= MAX_CHART_CELLS);
        assert!(sh.conditionals.len() <= MAX_CONDITIONALS_PER_SHEET);
        assert_eq!(sh.conditionals[0].range, [1, 1, MAX_ROWS, MAX_COLS]);
        assert_eq!(sh.row_heights.len(), MAX_ROW_HEIGHTS);
        assert_eq!(sh.col_widths.get(&1), Some(&600.0));
        assert!(sh.col_widths.get(&300).is_none());
        assert_eq!(sh.print_area, Some([1, 1, MAX_ROWS, MAX_COLS]));
    }

    #[test]
    fn json_limits_sheets_cells_and_conditional_formula_budget() {
        // Thousands of sheets are truncated and the active index stays valid.
        let sheets: Vec<String> = (0..(MAX_SHEETS + 20)).map(|i| format!(r#"{{"name":"S{i}"}}"#)).collect();
        let json = format!(
            r#"{{"format":"strudel-calc","version":1,"name":"X","active":9999,"sheets":[{}]}}"#,
            sheets.join(",")
        );
        let wb = Workbook::from_json(&json).unwrap();
        assert_eq!(wb.sheets.len(), MAX_SHEETS);
        assert!(wb.active < wb.sheets.len());

        // More than MAX_CELLS_PER_SHEET cells: the first cells are kept.
        let cells: Vec<String> = (0..(MAX_CELLS_PER_SHEET + 500))
            .map(|i| format!(r#"[[{},{}],{{"input":"1"}}]"#, i / 2 + 1, i % 2 + 1))
            .collect();
        let json = format!(
            r#"{{"format":"strudel-calc","version":1,"name":"X","active":0,"sheets":[{{"name":"S","cells":[{}]}}]}}"#,
            cells.join(",")
        );
        let wb = Workbook::from_json(&json).unwrap();
        assert_eq!(wb.sheets[0].cells.len(), MAX_CELLS_PER_SHEET);
        assert!(wb.sheets[0].cells.contains_key(&(1, 1)));

        // Expression rules: at most 16 rules and 2 KB of formulas per sheet.
        let f = format!("SUM({})", vec!["1"; 400].join(";"));
        let rule = format!(r##"{{"range":[1,1,50000,256],"op":"expression","formulas":["{f}"],"fill":"#ffee00"}}"##);
        let rules = vec![rule; 64].join(",");
        let json = format!(
            r#"{{"format":"strudel-calc","version":1,"name":"X","active":0,"sheets":[{{"name":"S","conditionals":[{rules}]}}]}}"#
        );
        let wb = Workbook::from_json(&json).unwrap();
        let sh = &wb.sheets[0];
        let expr: Vec<&Conditional> = sh.conditionals.iter().filter(|c| c.is_expression()).collect();
        assert!(expr.len() <= MAX_EXPRESSION_CONDITIONALS_PER_SHEET);
        let bytes: usize = expr.iter().filter_map(|c| c.formulas.first()).map(|f| f.trim().len()).sum();
        assert!(bytes <= MAX_CONDITIONAL_FORMULA_TOTAL_BYTES);

        // A valid expression formula evaluated for many cells is cached per shifted formula.
        let big = format!("SUM({})", vec!["1"; 400].join(";"));
        let rule = format!(r##"{{"range":[1,1,50000,256],"op":"expression","formulas":["{big}"],"fill":"#ffee00"}}"##);
        let json = format!(
            r#"{{"format":"strudel-calc","version":1,"name":"X","active":0,"sheets":[{{"name":"S","conditionals":[{rule}]}}]}}"#
        );
        let wb = Workbook::from_json(&json).unwrap();
        let formula = wb.sheets[0].conditionals[0].formulas[0].clone();
        let mut e = Engine::new();
        for r in 1..=200 {
            assert!(e.eval_condition(&wb, 0, r, 1, [1, 1, 50000, 256], &formula));
        }
    }

    #[test]
    fn column_names_and_addresses() {
        assert_eq!(column_name(1), "A");
        assert_eq!(column_name(26), "Z");
        assert_eq!(column_name(27), "AA");
        assert_eq!(column_name(52), "AZ");
        assert_eq!(column_index("AZ"), Some(52));
        assert_eq!(column_index("az"), Some(52));
        assert_eq!(parse_address("B12"), Some((12, 2)));
        assert_eq!(parse_address(" $AZ$50000 "), Some((50000, 52)));
        assert_eq!(parse_address("A0"), None);
        assert_eq!(parse_address("BA1"), Some((1, 53)));
        assert_eq!(parse_address("IV1"), Some((1, 256)));
        assert_eq!(parse_address("IW1"), None);
        assert_eq!(parse_address("A50001"), None);
        assert_eq!(parse_address("12"), None);
        assert_eq!(address(12, 2), "B12");
    }

    #[test]
    fn parse_number_german_and_english() {
        assert_eq!(parse_number("42"), Some(42.0));
        assert_eq!(parse_number("-3,5"), Some(-3.5));
        assert_eq!(parse_number("1.234,56"), Some(1234.56));
        assert_eq!(parse_number("1,234.56"), Some(1234.56));
        assert_eq!(parse_number("1.234.567"), Some(1234567.0));
        assert_eq!(parse_number("1,234,567"), Some(1234567.0));
        assert_eq!(parse_number("50%"), Some(0.5));
        assert_eq!(parse_number("1.234,50 €"), Some(1234.5));
        assert_eq!(parse_number("1 000"), Some(1000.0));
        assert_eq!(parse_number("abc"), None);
        assert_eq!(parse_number(""), None);
        assert_eq!(parse_number("inf"), None);
        assert_eq!(parse_number("NaN"), None);
        assert_eq!(parse_number("1e3"), Some(1000.0));
    }

    #[test]
    fn number_formatting() {
        assert_eq!(format_number(1234.5, NumberFormat::General), "1234,5");
        assert_eq!(format_number(42.0, NumberFormat::General), "42");
        assert_eq!(format_number(-0.25, NumberFormat::General), "-0,25");
        assert_eq!(format_number(1234567.891, NumberFormat::Decimal2), "1.234.567,89");
        assert_eq!(format_number(-1234.5, NumberFormat::Decimal2), "-1.234,50");
        assert_eq!(format_number(1234.6, NumberFormat::Integer), "1.235");
        assert_eq!(format_number(0.5, NumberFormat::Percent), "50%");
        assert_eq!(format_number(0.125, NumberFormat::Percent), "12,5%");
        assert_eq!(format_number(1234.5, NumberFormat::Currency), "1.234,50 €");
        assert_eq!(format_number(0.0, NumberFormat::Currency), "0,00 €");
        assert_eq!(format_number(1.5e12, NumberFormat::General), "1,5E+12");
    }

    #[test]
    fn literals_and_basic_arithmetic() {
        let (mut wb, mut e) = sheet_with(&[("A1", "2"), ("A2", "3,5"), ("A3", "=A1+A2*2"), ("A4", "=(A1+A2)*2"), ("A5", "=A3/A1"), ("A6", "=2^3"), ("A7", "=10%"), ("A8", "=-A1"), ("B1", "Hallo"), ("B2", "'123")]);
        assert_eq!(show(&mut wb, &mut e, "A3"), "9");
        assert_eq!(show(&mut wb, &mut e, "A4"), "11");
        assert_eq!(show(&mut wb, &mut e, "A5"), "4,5");
        assert_eq!(show(&mut wb, &mut e, "A6"), "8");
        assert_eq!(show(&mut wb, &mut e, "A7"), "0,1");
        assert_eq!(show(&mut wb, &mut e, "A8"), "-2");
        assert_eq!(show(&mut wb, &mut e, "B1"), "Hallo");
        assert_eq!(show(&mut wb, &mut e, "B2"), "123");
        assert_eq!(e.cell_value(&wb, 0, 2, 2).unwrap(), Value::Text("123".into()));
    }

    #[test]
    fn sum_average_if_and_ranges() {
        let (mut wb, mut e) = sheet_with(&[
            ("A1", "10"), ("A2", "20"), ("A3", "30"), ("A4", "Text"), ("A5", "40"),
            ("B1", "=SUMME(A1:A5)"),
            ("B2", "=MITTELWERT(A1:A5)"),
            ("B3", "=WENN(B1>90;\"groß\";\"klein\")"),
            ("B4", "=WENN(B1<90;1/0;\"ok\")"),
            ("B5", "=WENN(A1=10;SUMME(A1:A3);0)"),
            ("B6", "=SUM(A1,A2,A5)"),
            ("B7", "=AVERAGE(A1:A5;5)"),
            ("B8", "=MAX(A1:A5)-MIN(A1:A5)"),
            ("B9", "=ANZAHL(A1:A5)"),
            ("B10", "=ANZAHL2(A1:A5)"),
            ("B11", "=PRODUKT(A1:A3)"),
            ("B12", "=MEDIAN(A1:A5)"),
            ("B13", "=SUMME(A1:A3)/ANZAHL(A1:A3)"),
        ]);
        assert_eq!(show(&mut wb, &mut e, "B1"), "100");
        assert_eq!(show(&mut wb, &mut e, "B2"), "25");
        assert_eq!(show(&mut wb, &mut e, "B3"), "groß");
        assert_eq!(show(&mut wb, &mut e, "B4"), "ok");
        assert_eq!(show(&mut wb, &mut e, "B5"), "60");
        assert_eq!(show(&mut wb, &mut e, "B6"), "70");
        assert_eq!(show(&mut wb, &mut e, "B7"), "21");
        assert_eq!(show(&mut wb, &mut e, "B8"), "30");
        assert_eq!(show(&mut wb, &mut e, "B9"), "4");
        assert_eq!(show(&mut wb, &mut e, "B10"), "5");
        assert_eq!(show(&mut wb, &mut e, "B11"), "6000");
        assert_eq!(show(&mut wb, &mut e, "B12"), "25");
        assert_eq!(show(&mut wb, &mut e, "B13"), "20");
    }

    #[test]
    fn errors_are_reported_as_codes() {
        let (mut wb, mut e) = sheet_with(&[
            ("A1", "=1/0"),
            ("A2", "=UNBEKANNT(1)"),
            ("A3", "=SUMME("),
            ("A4", "=A5"),
            ("A5", "=A4"),
            ("A6", "=A1+1"),
            ("A7", "=WURZEL(-1)"),
            ("A8", "=\"a\"+1"),
            ("A9", "=B1"),
        ]);
        assert_eq!(show(&mut wb, &mut e, "A1"), "#DIV/0!");
        assert_eq!(show(&mut wb, &mut e, "A2"), "#NAME?(UNBEKANNT)");
        assert_eq!(e.unknown_functions(&wb, 0), vec!["UNBEKANNT".to_string()]);
        assert_eq!(show(&mut wb, &mut e, "A3"), "#FEHLER!");
        assert_eq!(show(&mut wb, &mut e, "A4"), "#ZKREIS!");
        assert_eq!(show(&mut wb, &mut e, "A5"), "#ZKREIS!");
        assert_eq!(show(&mut wb, &mut e, "A6"), "#DIV/0!");
        assert_eq!(show(&mut wb, &mut e, "A7"), "#ZAHL!");
        assert_eq!(show(&mut wb, &mut e, "A8"), "#WERT!");
        assert_eq!(show(&mut wb, &mut e, "B1"), "");
    }

    #[test]
    fn cache_recalculation_and_invalidation() {
        let (mut wb, mut e) = sheet_with(&[("A1", "5"), ("A2", "=A1*2"), ("A3", "=A2+1")]);
        assert_eq!(show(&mut wb, &mut e, "A3"), "11");
        assert!(e.cached_count() >= 3);
        wb.set_input(0, 1, 1, "10");
        // Stale until invalidated.
        assert_eq!(show(&mut wb, &mut e, "A3"), "11");
        e.invalidate();
        assert_eq!(e.cached_count(), 0);
        assert_eq!(show(&mut wb, &mut e, "A3"), "21");
        wb.set_input(0, 1, 1, "");
        e.invalidate();
        assert_eq!(show(&mut wb, &mut e, "A3"), "1");
    }

    #[test]
    fn logic_comparison_text_and_math_functions() {
        let (mut wb, mut e) = sheet_with(&[
            ("A1", "5"), ("A2", "10"),
            ("B1", "=UND(A1<A2;A2=10)"),
            ("B2", "=ODER(A1>A2;FALSCH)"),
            ("B3", "=NICHT(WAHR)"),
            ("B4", "=A1<>A2"),
            ("B5", "=A1&\" von \"&A2"),
            ("B6", "=RUNDEN(3.14159;2)"),
            ("B7", "=RUNDEN(2.5;0)"),
            ("B8", "=RUNDEN(-2.5;0)"),
            ("B9", "=AUFRUNDEN(3.1;0)"),
            ("B10", "=ABRUNDEN(3.9;0)"),
            ("B11", "=REST(10;3)"),
            ("B12", "=ABS(-4)+GANZZAHL(2.9)"),
            ("B13", "=POTENZ(2;10)"),
            ("B14", "=WURZEL(81)"),
            ("B15", "=LÄNGE(\"Strudel\")"),
            ("B16", "=LINKS(\"StrudelOffice\";7)"),
            ("B17", "=RECHTS(\"StrudelOffice\";6)"),
            ("B18", "=TEIL(\"StrudelOffice\";8;6)"),
            ("B19", "=GROSS(\"abc\")&KLEIN(\"DEF\")"),
            ("B20", "=GLÄTTEN(\"  viel   Platz  \")"),
            ("B21", "=WERT(\"1.234,5\")+0.5"),
            ("B22", "=WENNFEHLER(1/0;99)"),
            ("B23", "=2+3*4^2"),
            ("B24", "=VORZEICHEN(-3)"),
            ("B25", "=VERKETTEN(\"a\";\"b\";1)"),
        ]);
        assert_eq!(show(&mut wb, &mut e, "B1"), "WAHR");
        assert_eq!(show(&mut wb, &mut e, "B2"), "FALSCH");
        assert_eq!(show(&mut wb, &mut e, "B3"), "FALSCH");
        assert_eq!(show(&mut wb, &mut e, "B4"), "WAHR");
        assert_eq!(show(&mut wb, &mut e, "B5"), "5 von 10");
        assert_eq!(show(&mut wb, &mut e, "B6"), "3,14");
        assert_eq!(show(&mut wb, &mut e, "B7"), "3");
        assert_eq!(show(&mut wb, &mut e, "B8"), "-3");
        assert_eq!(show(&mut wb, &mut e, "B9"), "4");
        assert_eq!(show(&mut wb, &mut e, "B10"), "3");
        assert_eq!(show(&mut wb, &mut e, "B11"), "1");
        assert_eq!(show(&mut wb, &mut e, "B12"), "6");
        assert_eq!(show(&mut wb, &mut e, "B13"), "1024");
        assert_eq!(show(&mut wb, &mut e, "B14"), "9");
        assert_eq!(show(&mut wb, &mut e, "B15"), "7");
        assert_eq!(show(&mut wb, &mut e, "B16"), "Strudel");
        assert_eq!(show(&mut wb, &mut e, "B17"), "Office");
        assert_eq!(show(&mut wb, &mut e, "B18"), "Office");
        assert_eq!(show(&mut wb, &mut e, "B19"), "ABCdef");
        assert_eq!(show(&mut wb, &mut e, "B20"), "viel Platz");
        assert_eq!(show(&mut wb, &mut e, "B21"), "1235");
        assert_eq!(show(&mut wb, &mut e, "B22"), "99");
        assert_eq!(show(&mut wb, &mut e, "B23"), "50");
        assert_eq!(show(&mut wb, &mut e, "B24"), "-1");
        assert_eq!(show(&mut wb, &mut e, "B25"), "ab1");
    }

    #[test]
    fn conditionals_and_lookup_functions() {
        let (mut wb, mut e) = sheet_with(&[
            ("A1", "Apfel"), ("B1", "10"),
            ("A2", "Banane"), ("B2", "20"),
            ("A3", "Kirsche"), ("B3", "30"),
            ("A4", "Apfel"), ("B4", "15"),
            ("D1", "10"), ("D2", "25"), ("D3", "40"),
            ("E1", "=ZÄHLENWENN(A1:A4;\"Apfel\")"),
            ("E2", "=ZÄHLENWENN(B1:B4;\">15\")"),
            ("E3", "=ZÄHLENWENN(A1:A4;\"*e*\")"),
            ("E4", "=SUMMEWENN(A1:A4;\"Apfel\";B1:B4)"),
            ("E5", "=MITTELWERTWENN(B1:B4;\">10\")"),
            ("E6", "=SVERWEIS(\"Kirsche\";A1:B4;2;FALSCH)"),
            ("E7", "=SVERWEIS(\"Birne\";A1:B4;2;FALSCH)"),
            ("E8", "=SVERWEIS(25;D1:D3;1;WAHR)"),
            ("E9", "=INDEX(A1:B4;2;2)"),
            ("E10", "=VERGLEICH(\"Banane\";A1:A4;0)"),
            ("E11", "=VERGLEICH(25;D1:D3;1)"),
            ("E12", "=VERGLEICH(\"x\";A1:A4;0)"),
            ("E13", "=WENN(ODER(A1=\"Apfel\";A1=\"Birne\");\"Obst\";\"?\")"),
        ]);
        assert_eq!(show(&mut wb, &mut e, "E1"), "2");
        assert_eq!(show(&mut wb, &mut e, "E2"), "2");
        assert_eq!(show(&mut wb, &mut e, "E3"), "4");
        assert_eq!(show(&mut wb, &mut e, "E4"), "25");
        assert_eq!(show(&mut wb, &mut e, "E5"), "21,6666666667");
        assert_eq!(show(&mut wb, &mut e, "E6"), "30");
        assert_eq!(show(&mut wb, &mut e, "E7"), "#NV!");
        assert_eq!(show(&mut wb, &mut e, "E8"), "25");
        assert_eq!(show(&mut wb, &mut e, "E9"), "20");
        assert_eq!(show(&mut wb, &mut e, "E10"), "2");
        assert_eq!(show(&mut wb, &mut e, "E11"), "2");
        assert_eq!(show(&mut wb, &mut e, "E12"), "#NV!");
        assert_eq!(show(&mut wb, &mut e, "E13"), "Obst");
    }

    #[test]
    fn formats_and_json_roundtrip() {
        let mut wb = Workbook::default();
        wb.set_input(0, 1, 1, "1234.5");
        wb.update_format(0, 1, 1, |f| {
            f.bold = true;
            f.number = NumberFormat::Currency;
            f.fill = Some("#fff2cc".into());
            f.align = HAlign::Right;
        });
        wb.set_column_width(0, 2, 180.0);
        wb.set_row_height(0, 3, 40.0);
        wb.set_input(0, 5, 5, "=SUMME(A1:A4)");
        let json = wb.to_json();
        let loaded = Workbook::from_json(&json).unwrap();
        assert_eq!(wb, loaded);
        let mut e = Engine::new();
        assert_eq!(e.display(&loaded, 0, 1, 1), "1.234,50 €");
        assert_eq!(e.display(&loaded, 0, 5, 5), "1234,5");
        assert_eq!(loaded.sheets[0].column_width(2), 180.0);
        assert_eq!(loaded.sheets[0].row_height(3), 40.0);
        assert!(Workbook::from_json("{\"format\":\"x\"}").is_err());
    }

    #[test]
    fn sheet_management() {
        let mut wb = Workbook::default();
        let idx = wb.add_sheet("Umsatz").unwrap();
        assert_eq!(idx, 1);
        assert!(wb.add_sheet("umsatz").is_err());
        assert!(wb.add_sheet("").is_err());
        assert!(wb.add_sheet("a/b").is_err());
        assert!(wb.rename_sheet(1, "Gewinn").is_ok());
        assert_eq!(wb.sheets[1].name, "Gewinn");
        assert!(wb.remove_sheet(1).is_ok());
        assert_eq!(wb.sheets.len(), 1);
        assert!(wb.remove_sheet(0).is_err());
    }

    #[test]
    fn repeated_sums_are_fast_after_caching() {
        let mut wb = Workbook::default();
        for r in 1..=2000u32 {
            wb.set_input(0, r, 1, &(r as f64).to_string());
        }
        wb.set_input(0, 1, 2, "=SUMME(A1:A2000)");
        wb.set_input(0, 2, 2, "=MITTELWERT(A1:A2000)");
        wb.set_input(0, 3, 2, "=B1+1");
        let mut e = Engine::new();
        assert_eq!(e.display(&wb, 0, 1, 2), "2001000");
        assert_eq!(e.display(&wb, 0, 2, 2), "1000,5");
        assert_eq!(e.display(&wb, 0, 3, 2), "2001001");
        let cached = e.cached_count();
        // Reading again is served from the cache and does not grow it.
        for _ in 0..100 {
            let _ = e.display(&wb, 0, 1, 2);
        }
        assert_eq!(e.cached_count(), cached);
        assert!(cached <= 2004);
    }

    #[test]
    fn large_sheet_edits_recalculate_dependents_correctly() {
        let rows = 2000u32;
        let mut wb = Workbook::default();
        for r in 1..=rows {
            wb.set_input(0, r, 1, &format!("{r}"));
            wb.set_input(0, r, 2, &format!("=A{r}*2"));
        }
        wb.set_input(0, 1, 3, &format!("=SUMME(B1:B{rows})"));
        let mut e = Engine::new();
        let total = |wb: &Workbook, e: &mut Engine| e.number_at(wb, 0, 1, 3).unwrap();
        let base = rows as f64 * (rows as f64 + 1.0);
        assert_eq!(total(&wb, &mut e), base);
        // One input changes: one invalidation, then the whole column and the
        // total are correct again.
        wb.set_input(0, 1, 1, "100");
        e.invalidate();
        assert_eq!(e.cached_count(), 0);
        assert_eq!(total(&wb, &mut e), base + 198.0);
        // Reading again without a change is served from the cache and does not
        // grow it.
        let cached = e.cached_count();
        assert_eq!(total(&wb, &mut e), base + 198.0);
        assert_eq!(e.cached_count(), cached);
        // Save and load keep every cell.
        let back = Workbook::from_json(&wb.to_json()).unwrap();
        assert_eq!(back.sheets[0].cells.len(), rows as usize * 2 + 1);
        assert_eq!(back.sheets[0].input(1, 3), format!("=SUMME(B1:B{rows})"));
    }

    #[test]
    fn malformed_and_foreign_json_are_rejected_with_readable_messages() {
        for bad in ["", "{", "null", "{\"sheets\": 5}"] {
            let msg = Workbook::from_json(bad).unwrap_err();
            assert!(msg.starts_with("Die Datei"), "{bad}: {msg}");
        }
        // A Slides file is not a Calc workbook.
        let foreign = crate::slides::Presentation::default().to_json();
        let msg = Workbook::from_json(&foreign).unwrap_err();
        assert!(msg.contains("beschädigt") || msg.contains("anderen Programm"), "{msg}");
        // An empty sheet list is repaired with one default sheet.
        let wb = Workbook::from_json("{\"format\":\"strudel-calc\",\"sheets\":[]}").unwrap();
        assert_eq!(wb.sheets.len(), 1);
        assert_eq!(wb.active, 0);
    }

    #[test]
    fn shift_formula_moves_relative_refs() {
        assert_eq!(shift_formula("=A1+B2", 1, 0), "=A2+B3");
        assert_eq!(shift_formula("=A1+B2", 0, 1), "=B1+C2");
        assert_eq!(shift_formula("=SUM(A1:A5)", 2, 0), "=SUM(A3:A7)");
        assert_eq!(shift_formula("=SUMME(A1:A5)", 0, 2), "=SUMME(C1:C5)");
        assert_eq!(shift_formula("=$A$1+A1+$A1+A$1", 1, 1), "=$A$1+B2+$A2+B$1");
        assert_eq!(shift_formula("=A1*LOG10(B2)", 1, 0), "=A2*LOG10(B3)");
        assert_eq!(shift_formula("=A1&\"A1\"", 1, 0), "=A2&\"A1\"");
        assert_eq!(shift_formula("=A1", 0, -1), "=#BEZUG!");
        assert_eq!(shift_formula("=TABELLE1+A1", 1, 0), "=TABELLE1+A2");
        assert_eq!(fill_value("12", 3, 0), "12");
        assert_eq!(fill_value("=A1*2", 3, 0), "=A4*2");
    }

    #[test]
    fn shapes_add_reorder_delete_and_roundtrip() {
        let mut wb = Workbook::default();
        let sh = &mut wb.sheets[0];
        let a = sh.add_shape("rect", 10.0, 20.0);
        let b = sh.add_shape("ellipse", 50.0, 60.0);
        let c = sh.add_shape("arrow", 0.0, 0.0);
        assert_eq!((a, b, c), (1, 2, 3));
        assert_eq!(sh.add_shape("star", 0.0, 0.0), 0);
        // Default sizes per kind and default colours.
        assert_eq!((sh.shape(a).unwrap().w, sh.shape(a).unwrap().h), (180.0, 100.0));
        assert_eq!((sh.shape(b).unwrap().w, sh.shape(b).unwrap().h), (140.0, 100.0));
        assert_eq!((sh.shape(c).unwrap().w, sh.shape(c).unwrap().h), (170.0, 44.0));
        assert_eq!(sh.shape(a).unwrap().fill, "#dbe5f4");
        assert_eq!(sh.shape(c).unwrap().fill, "");
        assert_eq!(sh.shape(a).unwrap().line, "#2b579a");
        // Z-order: ids in drawing order.
        let ids = |s: &Sheet| s.shapes.iter().map(|x| x.id).collect::<Vec<_>>();
        assert_eq!(ids(sh), vec![1, 2, 3]);
        assert!(sh.reorder_shape(1, true));
        assert_eq!(ids(sh), vec![2, 3, 1]);
        assert!(sh.reorder_shape(1, false));
        assert_eq!(ids(sh), vec![1, 2, 3]);
        assert!(!sh.reorder_shape(99, true));
        // Move and resize, then save and load.
        let s1 = sh.shape_mut(2).unwrap();
        s1.x = 70.0;
        s1.y = 80.0;
        s1.w = 220.0;
        assert!(sh.remove_shape(3));
        assert!(!sh.remove_shape(3));
        let json = wb.to_json();
        let back = Workbook::from_json(&json).unwrap();
        let shapes = &back.sheets[0].shapes;
        assert_eq!(shapes.len(), 2);
        assert_eq!(shapes[1], Shape { id: 2, kind: "ellipse".into(), x: 70.0, y: 80.0, w: 220.0, h: 100.0, fill: "#dbe5f4".into(), line: "#2b579a".into() });
        // Older files without shapes still load.
        let old = Workbook::from_json("{\"format\":\"strudel-calc\",\"sheets\":[{\"name\":\"Alt\",\"cells\":[]}]}").unwrap();
        assert!(old.sheets[0].shapes.is_empty());
    }

    #[test]
    fn russian_and_english_formulas_and_localized_error_codes() {
        use crate::i18n::{set_current, Lang};
        set_current(Lang::Ru);
        let (mut wb, mut e) = sheet_with(&[
            ("A1", "2"),
            ("A2", "4"),
            ("B1", "=СУММ(A1:A2)"),
            ("B2", "=СРЗНАЧ(A1:A2)"),
            ("B3", "=ЕСЛИ(A1<A2;\"да\";\"нет\")"),
            ("B4", "=ЕСЛИОШИБКА(1/0;42)"),
            ("B5", "=ДЛСТР(\"привет\")"),
            ("B6", "=1/0"),
            ("B7", "=НЕИЗВЕСТНО()"),
            ("B8", "=B8"),
        ]);
        assert_eq!(show(&mut wb, &mut e, "B1"), "6");
        assert_eq!(show(&mut wb, &mut e, "B2"), "3");
        assert_eq!(show(&mut wb, &mut e, "B3"), "да");
        assert_eq!(show(&mut wb, &mut e, "B4"), "42");
        assert_eq!(show(&mut wb, &mut e, "B5"), "6");
        assert_eq!(show(&mut wb, &mut e, "B6"), "#ДЕЛ/0!");
        assert_eq!(show(&mut wb, &mut e, "B7"), "#ИМЯ?(НЕИЗВЕСТНО)");
        assert_eq!(show(&mut wb, &mut e, "B8"), "#ЦИКЛ!");

        set_current(Lang::En);
        let (mut wb, mut e) = sheet_with(&[
            ("A1", "2"),
            ("A2", "4"),
            ("B1", "=SUM(A1:A2)"),
            ("B2", "=1/0"),
            ("B3", "=IF(A1>1;TRUE;FALSE)"),
            ("B4", "=B4"),
        ]);
        assert_eq!(show(&mut wb, &mut e, "B1"), "6");
        assert_eq!(show(&mut wb, &mut e, "B2"), "#DIV/0!");
        assert_eq!(show(&mut wb, &mut e, "B3"), "TRUE");
        assert_eq!(show(&mut wb, &mut e, "B4"), "#CYCLE!");
        assert_eq!(format_number(1234567.891, NumberFormat::Currency), "€1,234,567.89");
        assert_eq!(format_number(1234567.891, NumberFormat::Decimal2), "1,234,567.89");
        assert_eq!(format_number(0.3494, NumberFormat::Percent), "34.94%");
        assert_eq!(format_number(date_serial(2026, 12, 25, 0, 0, 0), NumberFormat::Date), "12/25/2026");

        set_current(Lang::Ru);
        assert_eq!(format_number(1234.5, NumberFormat::Decimal2), "1\u{a0}234,50");
        assert_eq!(format_number(1234.5, NumberFormat::Currency), "1\u{a0}234,50 €");
        assert_eq!(format_number(date_serial(2026, 12, 25, 0, 0, 0), NumberFormat::Date), "25.12.2026");
        assert_eq!(format_number(f64::NAN, NumberFormat::General), "#ЧИСЛО!");
        set_current(Lang::De);
    }
}


#[cfg(test)]
mod tests_i {
    use super::*;

    fn wb_data() -> Workbook {
        let mut wb = Workbook::default();
        wb.add_sheet("Tabelle2").unwrap();
        wb.add_sheet("Mein Blatt").unwrap();
        for (addr, input) in [("A1", "10"), ("A2", "20"), ("B1", "Apfel"), ("B2", "Birne"), ("C1", "5"), ("C2", "7"), ("D1", "Apfel"), ("E1", "Birne"), ("D2", "5"), ("E2", "7")] {
            let (r, c) = parse_address(addr).unwrap();
            wb.set_input(1, r, c, input);
        }
        for (addr, input) in [("A1", "100"), ("A2", "200")] {
            let (r, c) = parse_address(addr).unwrap();
            wb.set_input(2, r, c, input);
        }
        wb
    }

    #[test]
    fn sheet_references_and_everyday_functions() {
        let mut wb = wb_data();
        let cases = [
            ("A1", "=Tabelle2!A1+Tabelle2!A2", "30"),
            ("A2", "='Mein Blatt'!A1*2", "200"),
            ("A3", "=SUMME(Tabelle2!A1:A2)", "30"),
            ("A4", "=SUMME('Mein Blatt'!A1:A2)", "300"),
            ("A5", "=MITTELWERT(Tabelle2!A1:A2)", "15"),
            ("A6", "=MIN(Tabelle2!A1:A2;'Mein Blatt'!A1)", "10"),
            ("A7", "=MAX(Tabelle2!A1:A2;'Mein Blatt'!A1)", "100"),
            ("A8", "=ANZAHL(Tabelle2!A1:A2)", "2"),
            ("A9", "=WENN(Tabelle2!A1>5;\"groß\";\"klein\")", "groß"),
            ("A10", "=SVERWEIS(\"Birne\";Tabelle2!B1:C2;2;FALSCH)", "7"),
            ("A11", "=WVERWEIS(\"Birne\";Tabelle2!D1:E2;2;FALSCH)", "7"),
            ("A12", "=INDEX(Tabelle2!C1:C2;2)", "7"),
            ("A13", "=VERGLEICH(\"Birne\";Tabelle2!B1:B2;0)", "2"),
            ("A14", "=RUNDEN(3,14159;2)", "3,14"),
            ("A15", "=ABRUNDEN(3,9;0)", "3"),
            ("A16", "=AUFRUNDEN(3,1;0)", "4"),
            ("A17", "=ABS(-4,5)", "4,5"),
            ("A18", "=LÄNGE(\"Strudel\")", "7"),
            ("A19", "=LINKS(\"StrudelOffice\";7)", "Strudel"),
            ("A20", "=RECHTS(\"StrudelOffice\";6)", "Office"),
            ("A21", "=TEIL(\"StrudelOffice\";8;3)", "Off"),
            ("A22", "=VERKETTEN(\"Hallo\";\" \";\"Welt\")", "Hallo Welt"),
            ("A23", "=TEXT(45658;\"TT.MM.JJJJ\")", "01.01.2025"),
            ("A24", "=ZÄHLENWENN(Tabelle2!C1:C2;\">6\")", "1"),
            ("A25", "=SUMMEWENN(Tabelle2!C1:C2;\">6\";Tabelle2!C1:C2)", "7"),
            ("A28", "=A29+1", "#ZKREIS!"),
            ("A29", "=A28+1", "#ZKREIS!"),
            ("A30", "=Tabelle2!A1+Unbekannt!A1", "#BEZUG!"),
        ];
        // Zirkelbezug: beide Formeln zuerst setzen, dann prüfen
        for (addr, f) in [("A28", "=A29+1"), ("A29", "=A28+1")] {
            let (r, c) = parse_address(addr).unwrap();
            wb.set_input(0, r, c, f);
        }
        for (addr, f, want) in cases {
            let (r, c) = parse_address(addr).unwrap();
            wb.set_input(0, r, c, f);
            let mut e = Engine::new();
            let got = e.display(&wb, 0, r, c);
            assert_eq!(got, want, "{} = {}", addr, f);
            assert!(!got.contains("#NAME?"), "{} = {} ergab #NAME?", addr, f);
        }
        // HEUTE und DATUM rechnen (Seriennummer) und zeigen das Datum an
        for (addr, f) in [("A26", "=DATUM(2026;12;23)"), ("A27", "=HEUTE()")] {
            let (r, c) = parse_address(addr).unwrap();
            wb.set_input(0, r, c, f);
            let mut fmt = CellFormat::default();
            fmt.number = NumberFormat::Date;
            wb.set_format(0, r, c, fmt);
            let mut e = Engine::new();
            match e.cell_value(&wb, 0, r, c) {
                Ok(Value::Number(n)) => assert!(n > 40000.0, "{} = {} -> {}", addr, f, n),
                other => panic!("{} = {} -> {:?}", addr, f, other),
            }
            let shown = e.display(&wb, 0, r, c);
            assert!(shown.len() == 10 && shown.matches('.').count() == 2, "{} zeigt {}", f, shown);
        }
        let (r, c) = parse_address("A26").unwrap();
        assert_eq!(Engine::new().display(&wb, 0, r, c), "23.12.2026");
    }

    #[test]
    fn date_and_time_input_is_recognised_and_calculable() {
        assert_eq!(parse_datetime_literal("23.12.2026").map(|(_, f)| f), Some(NumberFormat::Date));
        assert_eq!(parse_datetime_literal("2026-12-23").map(|(_, f)| f), Some(NumberFormat::Date));
        assert_eq!(parse_datetime_literal("09:15").map(|(_, f)| f), Some(NumberFormat::Time));
        assert_eq!(parse_datetime_literal("23.12.2026 14:30").map(|(_, f)| f), Some(NumberFormat::DateTime));

        fn put(wb: &mut Workbook, addr: &str, input: &str, nf: Option<NumberFormat>) -> (u32, u32) {
            let (r, c) = parse_address(addr).unwrap();
            wb.set_input(0, r, c, input);
            if let Some(n) = nf {
                let mut f = CellFormat::default();
                f.number = n;
                wb.set_format(0, r, c, f);
            }
            (r, c)
        }
        let mut wb = Workbook::default();
        let mut e = Engine::new();
        let (r, c) = put(&mut wb, "B1", "23.12.2026 14:30", Some(NumberFormat::DateTime));
        assert_eq!(e.display(&wb, 0, r, c), "23.12.2026 14:30");
        match e.cell_value(&wb, 0, r, c) {
            Ok(Value::Number(n)) => assert!(n > 46000.0, "Datum+Uhrzeit Seriennummer {}", n),
            other => panic!("Datum+Uhrzeit nicht als Zahl: {:?}", other),
        }
        let (r, c) = put(&mut wb, "B2", "09:15", Some(NumberFormat::Time));
        assert_eq!(e.display(&wb, 0, r, c), "09:15");
        // Uhrzeit lässt sich weiterrechnen
        let (r, c) = put(&mut wb, "B3", "=B2+1/24", Some(NumberFormat::Time));
        assert_eq!(e.display(&wb, 0, r, c), "10:15");
        let (r, c) = put(&mut wb, "B4", "=B1+0,5", Some(NumberFormat::DateTime));
        assert_eq!(e.display(&wb, 0, r, c), "24.12.2026 02:30");
        let (r, c) = put(&mut wb, "B5", "=B3-B2", Some(NumberFormat::Decimal2));
        let _ = (r, c);
        // 1 Stunde als Zahl
        assert_eq!(Engine::new().display(&wb, 0, r, c), "0,04");
    }
}

#[cfg(test)]
mod tests_j {
    use super::*;

    #[test]
    fn unknown_function_shows_its_name_and_hint_list() {
        let mut wb = Workbook::default();
        let mut e = Engine::new();
        wb.set_input(0, 1, 1, "=FOOBAR(1;2)");
        wb.set_input(0, 2, 1, "=SUMME(1;2)");
        assert_eq!(e.display(&wb, 0, 1, 1), "#NAME?(FOOBAR)");
        assert_eq!(e.unknown_functions(&wb, 0), vec!["FOOBAR".to_string()]);
        assert_eq!(e.display(&wb, 0, 2, 1), "3");
    }

    /// Beispiele aus jeder Gruppe der Liste in README.md: unbekannt → #NAME?(NAME),
    /// unterstützte Vergleichsfunktionen → kein Fehler.
    #[test]
    fn readme_unsupported_function_list_matches_the_engine() {
        let mut wb = Workbook::default();
        let mut e = Engine::new();
        let unknown: &[(&str, &str)] = &[
            ("A1", "=XVERWEIS(1;A2:A3;B2:B3)"),
            ("A2", "=WENNS(1>2;1;WAHR;2)"),
            ("A3", "=SUMMEWENNS(B1:B3;A1:A3;\"x\")"),
            ("A4", "=SUMMENPRODUKT(A1:A2;B1:B2)"),
            ("A5", "=KGRÖSST(A1:A3;1)"),
            ("A6", "=RANG(1;A1:A3)"),
            ("A7", "=JAHR(HEUTE())"),
            ("A8", "=TAGE(HEUTE();HEUTE())"),
            ("A9", "=SUCHEN(\"a\";\"abc\")"),
            ("A10", "=WECHSELN(\"aa\";\"a\";\"b\")"),
            ("A11", "=ZEILE()"),
            ("A12", "=SPALTE()"),
            ("A13", "=QUOTIENT(7;2)"),
            ("A14", "=INDIREKT(\"A1\")"),
            ("A15", "=BEREICH.VERSCHIEBEN(A1;1;1)"),
        ];
        let mut seen: Vec<String> = Vec::new();
        for (i, (cell, f)) in unknown.iter().enumerate() {
            let row = i as u32 + 1;
            wb.set_input(0, row, 1, f);
            let name = f.trim_start_matches('=').split('(').next().unwrap();
            assert_eq!(e.display(&wb, 0, row, 1), format!("#NAME?({name})"), "{cell}: {f}");
            let list = e.unknown_functions(&wb, 0);
            for n in list {
                if !seen.contains(&n) {
                    seen.push(n);
                }
            }
        }
        assert_eq!(seen.len(), unknown.len(), "jede unbekannte Funktion wird in der Statuszeile genannt: {seen:?}");
        // Unterstützte Beispiele aus derselben Liste bleiben fehlerfrei.
        let ok: &[(&str, &str)] = &[
            ("=SUMME(1;2)", "3"),
            ("=WENN(WAHR;1;2)", "1"),
            ("=RUNDEN(1,5;0)", "2"),
            ("=VORZEICHEN(-3)", "-1"),
            ("=LOG(100)", "2"),
            ("=SVERWEIS(1;A1:B2;2;FALSCH)", ""),
        ];
        let mut wb2 = Workbook::default();
        let mut e2 = Engine::new();
        for (i, (f, want)) in ok.iter().enumerate() {
            let row = 1 + i as u32;
            wb2.set_input(0, row, 1, f);
            let got = e2.display(&wb2, 0, row, 1);
            assert!(!got.starts_with("#NAME?"), "{f} → {got}");
            if !want.is_empty() {
                assert_eq!(got, *want, "{f}");
            }
        }
    }

    #[test]
    fn conditionals_match_numbers_text_and_ranges() {
        let mk = |op: &str, f: &[&str]| Conditional { range: [1, 1, 3, 1], op: op.into(), formulas: f.iter().map(|s| s.to_string()).collect(), fill: Some("#ffff00".into()), color: None, bold: false, colors: Vec::new() };
        assert!(mk("greaterThan", &["10"]).matches(&Value::Number(10.5)));
        assert!(!mk("greaterThan", &["10"]).matches(&Value::Number(10.0)));
        assert!(mk("lessThanOrEqual", &["10"]).matches(&Value::Number(10.0)));
        assert!(mk("notBetween", &["1", "5"]).matches(&Value::Number(6.0)));
        assert!(mk("equal", &["\"ja\""]).matches(&Value::Text("JA".into())));
    }

    #[test]
    fn text_rule_and_color_scale() {
        // Text-Regel: enthält, Groß-/Kleinschreibung egal; Zahlen werden als Text verglichen.
        let t = Conditional { range: [1, 1, 3, 1], op: "containsText".into(), formulas: vec!["dez".into()], fill: Some("#ffe699".into()), color: None, bold: false, colors: Vec::new() };
        assert!(t.matches(&Value::Text("Dezember".into())));
        assert!(!t.matches(&Value::Text("November".into())));
        assert!(t.matches(&Value::Number(1234.0)) == false);
        assert!(!t.matches(&Value::Empty));
        let digits = Conditional { formulas: vec!["234".into()], ..t.clone() };
        assert!(digits.matches(&Value::Number(1234.0)));
        // Farbskala: klein = erste Farbe, groß = letzte Farbe, Mitte = mittlere Farbe.
        let sc = Conditional { range: [1, 1, 3, 1], op: "colorScale".into(), formulas: Vec::new(), fill: None, color: None, bold: false, colors: vec!["#f8696b".into(), "#ffeb84".into(), "#63be7b".into()] };
        assert_eq!(sc.scale_color(0.0, 0.0, 100.0).as_deref(), Some("#f8696b"));
        assert_eq!(sc.scale_color(100.0, 0.0, 100.0).as_deref(), Some("#63be7b"));
        assert_eq!(sc.scale_color(50.0, 0.0, 100.0).as_deref(), Some("#ffeb84"));
        assert_eq!(sc.scale_color(0.0, 5.0, 5.0).as_deref(), Some("#ffeb84"), "gleicher Bereich: Mitte");
        assert!(!sc.matches(&Value::Number(1.0)), "Farbskala ist keine Treffer-Regel");
        let two = Conditional { colors: vec!["#ffffff".into(), "#000000".into()], ..sc.clone() };
        assert_eq!(two.scale_color(50.0, 0.0, 100.0).as_deref(), Some("#808080"));
        assert_eq!(mix_hex("#ff0000", "#0000ff", 0.5), "#800080");
        // Aktion für die Oberfläche: eine Regel mit nur einer Farbe ist keine gültige Farbskala.
        let empty = Conditional { colors: Vec::new(), ..sc };
        assert!(empty.scale_color(1.0, 0.0, 2.0).is_none());
    }

    #[test]
    fn shift_refs_moves_relative_references_only() {
        assert_eq!(shift_refs("B4>15000", 1, 0), "B5>15000");
        assert_eq!(shift_refs("B4>15000", 0, 2), "D4>15000");
        assert_eq!(shift_refs("$B$4>B4", 3, 1), "$B$4>C7");
        assert_eq!(shift_refs("SUMME(B2:B4)>100", 1, 0), "SUMME(B3:B5)>100");
        assert_eq!(shift_refs("\"B4\"&B4", 1, 0), "\"B4\"&B5");
        assert_eq!(shift_refs("B4>15000", 0, -1), "A4>15000");
        assert_eq!(shift_refs("A4>15000", 0, -1), "#BEZUG!>15000");
        assert_eq!(shift_refs("B4>15000", -4, 0), "#BEZUG!>15000");
        assert_eq!(shift_refs("B4>15000", 0, 0), "B4>15000");
    }

    #[test]
    fn expression_rule_evaluates_formula_per_row() {
        let mut wb = Workbook::default();
        let sh = &mut wb.sheets[0];
        for i in 0..3u32 {
            sh.cells.insert((4 + i, 1), Cell { input: format!("{}", (i + 1) * 10), ..Default::default() });
            sh.cells.insert((4 + i, 2), Cell { input: format!("{}", (i + 1) * 10), ..Default::default() });
        }
        let mut eng = Engine::new();
        let range = [4, 1, 6, 1];
        assert!(!eng.eval_condition(&wb, 0, 4, 1, range, "B4>15"));
        assert!(eng.eval_condition(&wb, 0, 5, 1, range, "=B4>15"));
        assert!(eng.eval_condition(&wb, 0, 6, 1, range, "B4>15"));
        assert!(eng.eval_formula(&wb, 0, "SUMME(B4:B5)").is_ok());
        let c = Conditional { range, op: COND_EXPR.into(), formulas: vec!["B4>15".into()], fill: None, color: None, bold: false, colors: Vec::new() };
        assert!(c.is_expression());
        assert!(!c.matches(&Value::Number(99.0)));
        let bar = Conditional { range, op: COND_DATABAR.into(), formulas: Vec::new(), fill: None, color: None, bold: false, colors: Vec::new() };
        assert!(bar.is_data_bar());
        assert_eq!(bar.bar_color(), "#638ec6");
        let icons = Conditional { range, op: COND_ICONSET.into(), formulas: Vec::new(), fill: None, color: None, bold: false, colors: Vec::new() };
        assert!(icons.is_icon_set());
        assert_eq!(icons.icon_thresholds(), [0.0, 33.0, 67.0]);
    }

    #[test]
    fn databar_bounds_read_fixed_values_or_auto() {
        let mk = |f: Vec<&str>| Conditional {
            range: [1, 1, 3, 1],
            op: COND_DATABAR.into(),
            formulas: f.into_iter().map(|s| s.to_string()).collect(),
            fill: None,
            color: None,
            bold: false,
            colors: vec!["#5b9bd5".into()],
        };
        // Beide Werte fest.
        assert_eq!(mk(vec!["0", "20000"]).bar_bounds(), (Some(0.0), Some(20000.0)));
        // Nur das Minimum fest, Maximum automatisch.
        assert_eq!(mk(vec!["-50", ""]).bar_bounds(), (Some(-50.0), None));
        // Nur das Maximum fest, Minimum automatisch.
        assert_eq!(mk(vec!["", "100"]).bar_bounds(), (None, Some(100.0)));
        // Nichts gesetzt oder unlesbar: automatisch.
        assert_eq!(mk(Vec::new()).bar_bounds(), (None, None));
        assert_eq!(mk(vec!["abc", " "]).bar_bounds(), (None, None));
        // Kommazahl mit deutschem Komma wird nicht als Zahl gelesen, "12.5" schon.
        assert_eq!(mk(vec!["12.5", "99.75"]).bar_bounds(), (Some(12.5), Some(99.75)));
        assert_eq!(mk(Vec::new()).bar_color(), "#5b9bd5");
    }

    #[test]
    fn hidden_rows_collapse_height_and_are_not_saved() {
        let mut wb = Workbook::default();
        let sh = &mut wb.sheets[0];
        sh.cells.insert((2, 1), Cell { input: "x".into(), ..Default::default() });
        sh.set_hidden_rows(&[2]);
        assert_eq!(sh.row_height(2), 0.0);
        assert_eq!(sh.row_height(1), DEFAULT_ROW_HEIGHT);
        let json = wb.to_json();
        assert!(!json.contains("hidden_rows"));
        let back = Workbook::from_json(&json).unwrap();
        assert!(back.sheets[0].hidden_rows.is_empty());
        assert_eq!(back.sheets[0].input(2, 1), "x");
    }
}


// ---------------------------------------------------------------------------
// Pivot-Tabellen: Auswertung eines Zellbereichs (erste Zeile = Kopfzeile)
// ---------------------------------------------------------------------------

/// Rechenarten der Pivot-Tabelle: (id, Bezeichnung)
pub const PIVOT_AGGS: &[(&str, &str)] = &[("sum", "Summe"), ("count", "Anzahl"), ("avg", "Mittelwert"), ("min", "Min"), ("max", "Max")];

pub fn pivot_agg_label(agg: &str) -> &'static str {
    PIVOT_AGGS.iter().find(|(id, _)| *id == agg).map(|(_, l)| *l).unwrap_or("Summe")
}

/// Verknüpfung eines Pivot-Blatts mit seinen Quelldaten (Bereich 1-basiert, inklusive).
#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
pub struct PivotSpec {
    pub source_sheet: String,
    pub r0: u32,
    pub c0: u32,
    pub r1: u32,
    pub c1: u32,
    pub row_field: String,
    #[serde(default)]
    pub col_field: String,
    pub val_field: String,
    #[serde(default = "pivot_agg_default")]
    pub agg: String,
}

fn pivot_agg_default() -> String {
    "sum".to_string()
}

/// Ab dieser Größe wird ein Pivot-Blatt nach einer Quelländerung nicht mehr
/// automatisch neu gerechnet; es zeigt stattdessen den Hinweis „Pivot veraltet, bitte aktualisieren“.
pub const PIVOT_AUTO_MAX_ROWS: u32 = 5_000;
pub const PIVOT_AUTO_MAX_CELLS: u64 = 50_000;

fn pivot_auto_too_large(spec: &PivotSpec) -> bool {
    let rows = spec.r1.max(spec.r0).saturating_sub(spec.r1.min(spec.r0));
    let cols = spec.c1.max(spec.c0).saturating_sub(spec.c1.min(spec.c0)) as u64 + 1;
    rows > PIVOT_AUTO_MAX_ROWS || rows as u64 * cols > PIVOT_AUTO_MAX_CELLS
}

#[derive(Clone, Debug, PartialEq)]
pub struct PivotResult {
    pub row_field: String,
    pub col_field: String,
    pub val_field: String,
    pub agg: String,
    pub rows: Vec<String>,
    pub cols: Vec<String>,
    pub values: Vec<Vec<Option<f64>>>,
    pub row_totals: Vec<Option<f64>>,
    pub col_totals: Vec<Option<f64>>,
    pub grand_total: Option<f64>,
    pub record_count: usize,
}

#[derive(Clone, Copy)]
struct PivotAcc {
    n: u32,
    num_n: u32,
    sum: f64,
    min: f64,
    max: f64,
}

impl Default for PivotAcc {
    fn default() -> Self {
        Self { n: 0, num_n: 0, sum: 0.0, min: f64::INFINITY, max: f64::NEG_INFINITY }
    }
}

impl PivotAcc {
    fn add(&mut self, v: Option<f64>) {
        self.n += 1;
        if let Some(x) = v {
            self.num_n += 1;
            self.sum += x;
            self.min = self.min.min(x);
            self.max = self.max.max(x);
        }
    }
    fn merge(&mut self, o: &PivotAcc) {
        self.n += o.n;
        self.num_n += o.num_n;
        self.sum += o.sum;
        if o.num_n > 0 {
            self.min = self.min.min(o.min);
            self.max = self.max.max(o.max);
        }
    }
    fn value(&self, agg: &str) -> Option<f64> {
        match agg {
            "count" => if self.n > 0 { Some(self.n as f64) } else { None },
            "avg" => if self.num_n > 0 { Some(self.sum / self.num_n as f64) } else { None },
            "min" => if self.num_n > 0 { Some(self.min) } else { None },
            "max" => if self.num_n > 0 { Some(self.max) } else { None },
            _ => if self.num_n > 0 { Some(self.sum) } else { None },
        }
    }
}

fn pivot_range_ref(sheet: &str, r0: u32, c0: u32, r1: u32, c1: u32) -> String {
    format!("{}!{}:{}", sheet, address(r0, c0), address(r1, c1))
}

/// Kopfzeile (erste Zeile) des Bereichs als Feldnamen; leere Zellen erhalten den Spaltennamen.
pub fn pivot_headers(engine: &mut Engine, wb: &Workbook, sheet: usize, r0: u32, c0: u32, r1: u32, c1: u32) -> Vec<String> {
    let (r0, r1) = (r0.min(r1), r0.max(r1));
    let (c0, c1) = (c0.min(c1), c0.max(c1));
    if sheet >= wb.sheets.len() || r0 == 0 || c0 == 0 {
        return Vec::new();
    }
    let mut out = Vec::new();
    for c in c0..=c1.min(MAX_COLS) {
        let h = engine.display(wb, sheet, r0, c).trim().to_string();
        out.push(if h.is_empty() { column_name(c) } else { h });
    }
    let _ = r1;
    out
}

/// Rechnet die Pivot-Tabelle aus dem Quelldatenbereich aus (erste Zeile = Kopfzeile).
pub fn pivot_compute(engine: &mut Engine, wb: &Workbook, source_sheet: &str, spec: &PivotSpec) -> Result<PivotResult, String> {
    let sheet = wb.sheets.iter().position(|s| s.name == source_sheet).ok_or_else(|| format!("Quellblatt „{source_sheet}“ nicht gefunden."))?;
    let (r0, r1) = (spec.r0.min(spec.r1), spec.r0.max(spec.r1));
    let (c0, c1) = (spec.c0.min(spec.c1), spec.c0.max(spec.c1));
    if r0 == 0 || c0 == 0 || r1 > MAX_ROWS || c1 > MAX_COLS {
        return Err("Ungültiger Datenbereich.".into());
    }
    if r1 <= r0 || c1 < c0 {
        return Err("Der Bereich braucht eine Kopfzeile und mindestens eine Datenzeile.".into());
    }
    let headers = pivot_headers(engine, wb, sheet, r0, c0, r1, c1);
    let find_col = |name: &str| -> Option<u32> {
        let n = name.trim();
        headers.iter().position(|h| h == n).or_else(|| headers.iter().position(|h| h.eq_ignore_ascii_case(n))).map(|i| c0 + i as u32)
    };
    let row_col = find_col(&spec.row_field).ok_or_else(|| format!("Zeilenfeld „{}“ steht nicht in der Kopfzeile.", spec.row_field))?;
    let val_col = find_col(&spec.val_field).ok_or_else(|| format!("Wertefeld „{}“ steht nicht in der Kopfzeile.", spec.val_field))?;
    let col_col = if spec.col_field.trim().is_empty() { None } else { Some(find_col(&spec.col_field).ok_or_else(|| format!("Spaltenfeld „{}“ steht nicht in der Kopfzeile.", spec.col_field))?) };
    let agg = match spec.agg.as_str() {
        "count" | "avg" | "min" | "max" => spec.agg.as_str(),
        _ => "sum",
    };

    let mut rows: Vec<String> = Vec::new();
    let mut cols: Vec<String> = Vec::new();
    let mut grid: Vec<Vec<PivotAcc>> = Vec::new();
    let mut row_acc: Vec<PivotAcc> = Vec::new();
    let mut col_acc: Vec<PivotAcc> = Vec::new();
    let mut grand = PivotAcc::default();
    let mut record_count = 0usize;

    for r in (r0 + 1)..=r1 {
        let val_text = engine.display(wb, sheet, r, val_col).trim().to_string();
        if val_text.is_empty() {
            continue;
        }
        let num = match engine.cell_value(wb, sheet, r, val_col) {
            Ok(Value::Number(n)) if n.is_finite() => Some(n),
            _ => None,
        };
        let rl = engine.display(wb, sheet, r, row_col).trim().to_string();
        let rl = if rl.is_empty() { "(leer)".to_string() } else { rl };
        let cl = match col_col {
            Some(cc) => {
                let t = engine.display(wb, sheet, r, cc).trim().to_string();
                if t.is_empty() { "(leer)".to_string() } else { t }
            }
            None => String::new(),
        };
        let ri = match rows.iter().position(|x| *x == rl) {
            Some(i) => i,
            None => {
                rows.push(rl);
                grid.push(Vec::new());
                row_acc.push(PivotAcc::default());
                rows.len() - 1
            }
        };
        let ci = if col_col.is_some() {
            match cols.iter().position(|x| *x == cl) {
                Some(i) => i,
                None => {
                    cols.push(cl);
                    for row in grid.iter_mut() {
                        row.resize(cols.len(), PivotAcc::default());
                    }
                    col_acc.push(PivotAcc::default());
                    // Alle bisherigen Zeilen um die neue Spalte erweitern.
                    for (i, row) in grid.iter_mut().enumerate() {
                        if row.len() < cols.len() {
                            row.resize(cols.len(), PivotAcc::default());
                        }
                        let _ = i;
                    }
                    cols.len() - 1
                }
            }
        } else { 0 };
        if col_col.is_none() && cols.is_empty() {
            let agg_label = crate::i18n::t(pivot_agg_label(agg));
            cols.push(crate::i18n::format_template(crate::i18n::current(), "{} von {}", &[agg_label.as_str(), spec.val_field.as_str()]));
            grid.resize(grid.len().max(ri + 1), vec![PivotAcc::default(); 1]);
            col_acc.push(PivotAcc::default());
        }
        grid[ri].resize(cols.len(), PivotAcc::default());
        grid[ri][ci].add(num);
        row_acc[ri].add(num);
        col_acc[ci].add(num);
        grand.add(num);
        record_count += 1;
    }
    if rows.is_empty() {
        return Err("Keine Daten mit Werten im Bereich gefunden.".into());
    }
    let values: Vec<Vec<Option<f64>>> = grid.iter().map(|row| row.iter().map(|a| a.value(agg)).collect()).collect();
    let row_totals: Vec<Option<f64>> = row_acc.iter().map(|a| a.value(agg)).collect();
    let col_totals: Vec<Option<f64>> = col_acc.iter().map(|a| a.value(agg)).collect();
    Ok(PivotResult {
        row_field: spec.row_field.clone(),
        col_field: spec.col_field.clone(),
        val_field: spec.val_field.clone(),
        agg: agg.to_string(),
        rows,
        cols,
        values,
        row_totals,
        col_totals,
        grand_total: grand.value(agg),
        record_count,
    })
}

fn pivot_num_input(v: f64, agg: &str) -> String {
    if agg == "count" || (v.fract().abs() < 1e-9) {
        format!("{}", v.round() as i64)
    } else if agg == "avg" {
        format!("{:.2}", v)
    } else {
        format!("{}", (v * 1e9).round() / 1e9)
    }
}

/// Schreibt die Pivot-Auswertung als Werte (mit Kopfzeile, Summenspalte und -zeile) in ein Blatt.
pub fn pivot_write_sheet(sheet: &mut Sheet, res: &PivotResult) {
    sheet.cells.clear();
    sheet.merges.clear();
    sheet.charts.clear();
    sheet.conditionals.clear();
    sheet.pivot_stale = false;
    let head = CellFormat { bold: true, fill: Some("#dbe5f4".to_string()), ..Default::default() };
    let total = CellFormat { bold: true, fill: Some("#eef2f8".to_string()), ..Default::default() };
    let total_label = if res.agg == "sum" { crate::i18n::t("Summe") } else { crate::i18n::t("Gesamt") };
    let put = |cells: &mut BTreeMap<(u32, u32), Cell>, r: u32, c: u32, text: &str, fmt: CellFormat| {
        if text.is_empty() {
            return;
        }
        cells.insert((r, c), Cell { input: text.to_string(), format: fmt });
    };
    let pivot_agg = crate::i18n::t(pivot_agg_label(&res.agg));
    let pivot_title = crate::i18n::format_template(
        crate::i18n::current(),
        "Pivot-Tabelle: {} von {}",
        &[pivot_agg.as_str(), res.val_field.as_str()],
    );
    put(&mut sheet.cells, 1, 1, &pivot_title, CellFormat { bold: true, ..Default::default() });
    // Ohne Spaltenfeld gibt es nur die eine Wertspalte; eine zusätzliche
    // Summenspalte würde dieselben Zahlen ein zweites Mal zeigen.
    let has_col = !res.col_field.trim().is_empty();
    let corner = if has_col { format!("{} \\ {}", res.row_field, res.col_field) } else { res.row_field.clone() };
    let last_col = if has_col { 1 + res.cols.len() as u32 + 1 } else { 1 + res.cols.len() as u32 };
    let header_row = 2u32;
    put(&mut sheet.cells, header_row, 1, &corner, head.clone());
    for (ci, label) in res.cols.iter().enumerate() {
        put(&mut sheet.cells, header_row, 2 + ci as u32, label, head.clone());
    }
    if has_col {
        put(&mut sheet.cells, header_row, last_col, &total_label, head.clone());
    }
    for (ri, label) in res.rows.iter().enumerate() {
        let r = header_row + 1 + ri as u32;
        put(&mut sheet.cells, r, 1, label, CellFormat::default());
        for ci in 0..res.cols.len() {
            if let Some(Some(v)) = res.values.get(ri).and_then(|row| row.get(ci)) {
                put(&mut sheet.cells, r, 2 + ci as u32, &pivot_num_input(*v, &res.agg), CellFormat::default());
            }
        }
        if has_col {
            if let Some(Some(v)) = res.row_totals.get(ri) {
                put(&mut sheet.cells, r, last_col, &pivot_num_input(*v, &res.agg), total.clone());
            }
        }
    }
    let r_total = header_row + 1 + res.rows.len() as u32;
    put(&mut sheet.cells, r_total, 1, &total_label, total.clone());
    for (ci, ct) in res.col_totals.iter().enumerate() {
        if let Some(v) = ct {
            put(&mut sheet.cells, r_total, 2 + ci as u32, &pivot_num_input(*v, &res.agg), total.clone());
        }
    }
    if let Some(v) = res.grand_total {
        put(&mut sheet.cells, r_total, last_col, &pivot_num_input(v, &res.agg), total.clone());
    }
    if !sheet.col_widths.contains_key(&1) {
        sheet.col_widths.insert(1, 180.0);
    }
    // Rahmen um die Tabelle (nur Format, keine Werte).
    for r in header_row..=r_total {
        for c in 1..=last_col {
            if let Some(cell) = sheet.cells.get_mut(&(r, c)) {
                cell.format.border = true;
            }
        }
    }

}

#[cfg(test)]
mod tests_dv {
    use super::*;

    fn rule(kind: &str, op: &str, f1: &str, f2: &str) -> DataValidation {
        DataValidation { kind: kind.into(), operator: op.into(), formula1: f1.into(), formula2: f2.into(), ..Default::default() }
    }

    #[test]
    fn data_validation_list_inline_and_range() {
        let mut wb = Workbook::default();
        wb.set_input(0, 1, 1, "Offen");
        wb.set_input(0, 2, 1, "In Arbeit");
        wb.set_input(0, 3, 1, "Fertig");
        let mut e = Engine::new();
        let inline = DataValidation { range: [1, 2, 3, 2], formula1: "\"Offen,In Arbeit,Fertig\"".into(), ..rule("list", "", "", "") };
        assert!(e.validation_text_ok(&wb, 0, 1, 2, &inline, "Offen"));
        assert!(e.validation_text_ok(&wb, 0, 1, 2, &inline, "in arbeit"));
        assert!(!e.validation_text_ok(&wb, 0, 1, 2, &inline, "Gesperrt"));
        assert!(e.validation_text_ok(&wb, 0, 1, 2, &inline, ""));
        let range = DataValidation { range: [1, 2, 3, 2], formula1: "A1:A3".into(), ..rule("list", "", "", "") };
        let vals = dv_list_values(&wb, &mut e, 0, &range);
        assert_eq!(vals, vec!["Offen", "In Arbeit", "Fertig"]);
        assert!(e.validation_text_ok(&wb, 0, 2, 2, &range, "In Arbeit"));
        assert!(!e.validation_text_ok(&wb, 0, 2, 2, &range, "Nein"));
        assert_eq!(dv_list_input_text("\"A,B,C\""), "A;B;C");
        assert_eq!(parse_range_text("$B$2:$B$10"), Some([2, 2, 10, 2]));
        assert_eq!(parse_range_text("'Blatt 1'!A1:B3"), Some([1, 1, 3, 2]));
        let sh = &wb.sheets[0];
        let mut sh2 = sh.clone();
        sh2.validations.push(inline.clone());
        assert!(sh2.validation_at(2, 2).is_some());
        assert!(sh2.validation_at(4, 2).is_none());
    }

    #[test]
    fn data_validation_whole_decimal_length_date_custom() {
        let mut wb = Workbook::default();
        let mut e = Engine::new();
        let whole = rule("whole", "between", "1", "10");
        assert!(e.validation_text_ok(&wb, 0, 1, 1, &whole, "5"));
        assert!(e.validation_text_ok(&wb, 0, 1, 1, &whole, "10"));
        assert!(!e.validation_text_ok(&wb, 0, 1, 1, &whole, "0"));
        assert!(!e.validation_text_ok(&wb, 0, 1, 1, &whole, "5.5"));
        assert!(!e.validation_text_ok(&wb, 0, 1, 1, &whole, "abc"));
        let greater = rule("whole", "greaterThan", "3", "");
        assert!(e.validation_text_ok(&wb, 0, 1, 1, &greater, "4"));
        assert!(!e.validation_text_ok(&wb, 0, 1, 1, &greater, "3"));
        let dec = rule("decimal", "lessThan", "2.5", "");
        assert!(e.validation_text_ok(&wb, 0, 1, 1, &dec, "2,4"));
        assert!(!e.validation_text_ok(&wb, 0, 1, 1, &dec, "2,5"));
        let eq = rule("decimal", "equal", "7", "");
        assert!(e.validation_text_ok(&wb, 0, 1, 1, &eq, "7,0"));
        assert!(!e.validation_text_ok(&wb, 0, 1, 1, &eq, "7,1"));
        let len = rule("textLength", "between", "2", "5");
        assert!(e.validation_text_ok(&wb, 0, 1, 1, &len, "abc"));
        assert!(!e.validation_text_ok(&wb, 0, 1, 1, &len, "a"));
        assert!(!e.validation_text_ok(&wb, 0, 1, 1, &len, "abcdef"));
        let date = rule("date", "between", "01.01.2025", "31.12.2025");
        assert!(e.validation_text_ok(&wb, 0, 1, 1, &date, "15.06.2025"));
        assert!(!e.validation_text_ok(&wb, 0, 1, 1, &date, "01.01.2026"));
        assert!(e.validation_text_ok(&wb, 0, 1, 1, &date, "45672"));
        let custom = DataValidation { range: [5, 2, 5, 2], formula1: "=B5<10".into(), ..rule("custom", "", "", "") };
        wb.set_input(0, 5, 2, "5");
        assert!(e.validation_ok(&wb, 0, 5, 2, &custom));
        wb.set_input(0, 5, 2, "15");
        e.invalidate();
        assert!(!e.validation_ok(&wb, 0, 5, 2, &custom));
    }
}
#[cfg(test)]
mod tests_p7 {
    use super::*;

    fn put(wb: &mut Workbook, si: usize, addr: &str, input: &str) {
        let (r, c) = parse_address(addr).unwrap();
        wb.set_input(si, r, c, input);
    }

    #[test]
    fn transform_refs_insert_delete_simple() {
        let ins = SheetOp::InsertRows { pos: 2, count: 1 };
        assert_eq!(transform_refs("=A5", ins, "Daten", "Daten"), "=A6");
        assert_eq!(transform_refs("=A1", ins, "Daten", "Daten"), "=A1");
        assert_eq!(transform_refs("=$A$2+A$1+B2", ins, "Daten", "Daten"), "=$A$3+A$1+B3");
        assert_eq!(transform_refs("=SUMME(A1:A5)", ins, "Daten", "Daten"), "=SUMME(A1:A6)");
        assert_eq!(transform_refs("=SUMME(A2:A5)", ins, "Daten", "Daten"), "=SUMME(A3:A6)");
        // Andere Blätter: unqualifiziert bleibt, qualifiziert wandert mit.
        assert_eq!(transform_refs("=A5+1", ins, "Daten", "Übersicht"), "=A5+1");
        assert_eq!(transform_refs("=Daten!A5+1", ins, "Daten", "Übersicht"), "=Daten!A6+1");
        assert_eq!(transform_refs("='Mein Blatt'!A5:B5", ins, "Mein Blatt", "Übersicht"), "='Mein Blatt'!A6:B6");
        // Texte und Funktionsnamen bleiben unangetastet.
        assert_eq!(transform_refs("=WENN(A5>0;\"A5 bleibt\";\"B2\")", ins, "Daten", "Daten"), "=WENN(A6>0;\"A5 bleibt\";\"B2\")");
        let del = SheetOp::DeleteRows { pos: 5, count: 1 };
        assert_eq!(transform_refs("=A5+1", del, "Daten", "Daten"), "=#BEZUG!+1");
        assert_eq!(transform_refs("=SUMME(A1:A5)", del, "Daten", "Daten"), "=SUMME(A1:A4)");
        assert_eq!(transform_refs("=SUMME(A5:A8)", del, "Daten", "Daten"), "=SUMME(A5:A7)");
        assert_eq!(transform_refs("=SUMME(A5:A5)", del, "Daten", "Daten"), "=SUMME(#BEZUG!)");
        assert_eq!(transform_refs("=SUMME(A6:A8)", del, "Daten", "Daten"), "=SUMME(A5:A7)");
        let dc = SheetOp::DeleteCols { pos: 2, count: 1 };
        assert_eq!(transform_refs("=B2+C2", dc, "Daten", "Daten"), "=#BEZUG!+B2");
    }

    #[test]
    fn insert_row_moves_cells_formats_and_formulas() {
        let mut wb = Workbook::default();
        wb.sheets[0].name = "Daten".into();
        wb.add_sheet("Übersicht").unwrap();
        put(&mut wb, 0, "A1", "10");
        put(&mut wb, 0, "A2", "20");
        put(&mut wb, 0, "A3", "30");
        put(&mut wb, 0, "B1", "=A1*2");
        put(&mut wb, 0, "B2", "=SUMME(A1:A3)");
        put(&mut wb, 0, "B3", "=$A$2+A$1");
        put(&mut wb, 0, "C2", "=Übersicht!A1");
        put(&mut wb, 1, "A1", "=Daten!A2");
        put(&mut wb, 1, "A2", "=A1");
        wb.set_format(0, 2, 2, CellFormat { bold: true, ..Default::default() });
        wb.set_column_width(0, 1, 140.0);
        wb.set_row_height(0, 3, 33.0);
        wb.sheets[0].merges.push([2, 2, 3, 3]);
        wb.sheets[0].print_area = Some([1, 1, 4, 4]);
        wb.insert_rows(0, 2, 1);
        // Zellen verschoben, Formeln angepasst.
        assert_eq!(wb.sheets[0].input(1, 1), "10");
        assert_eq!(wb.sheets[0].input(2, 1), "");
        assert_eq!(wb.sheets[0].input(3, 1), "20");
        assert_eq!(wb.sheets[0].input(4, 1), "30");
        assert_eq!(wb.sheets[0].input(1, 2), "=A1*2");
        assert_eq!(wb.sheets[0].input(3, 2), "=SUMME(A1:A4)");
        assert_eq!(wb.sheets[0].input(4, 2), "=$A$3+A$1");
        assert_eq!(wb.sheets[0].input(3, 3), "=Übersicht!A1");
        assert_eq!(wb.sheets[1].input(1, 1), "=Daten!A3");
        assert_eq!(wb.sheets[1].input(2, 1), "=A1");
        // Format, Breite, Höhe, Verbund, Druckbereich wandern.
        assert!(wb.sheets[0].format(3, 2).bold);
        assert!(!wb.sheets[0].format(2, 2).bold);
        assert_eq!(wb.sheets[0].col_widths.get(&1), Some(&140.0));
        assert_eq!(wb.sheets[0].row_heights.get(&4), Some(&33.0));
        assert_eq!(wb.sheets[0].merges, vec![[3, 2, 4, 3]]);
        assert_eq!(wb.sheets[0].print_area, Some([1, 1, 5, 4]));
        // Werte stimmen nach Einfügen.
        let mut e = Engine::new();
        assert_eq!(e.display(&wb, 0, 3, 2), "60");
        assert_eq!(e.display(&wb, 0, 4, 2), "30");
        assert_eq!(e.display(&wb, 1, 1, 1), "20");
    }

    #[test]
    fn insert_cols_moves_ranges_charts_conditionals_validations_and_pivot() {
        let mut wb = Workbook::default();
        wb.sheets[0].name = "Daten".into();
        wb.add_sheet("Pivot").unwrap();
        put(&mut wb, 0, "A1", "1");
        put(&mut wb, 0, "B1", "2");
        put(&mut wb, 0, "C1", "3");
        put(&mut wb, 0, "A2", "=C1+B1");
        wb.sheets[0].charts.push(Chart {
            id: 1, kind: "bar".into(), r0: 1, c0: 1, r1: 3, c1: 3,
            x: 0.0, y: 0.0, w: 200.0, h: 120.0, title: String::new(), x_title: String::new(), y_title: String::new(), show_legend: true, show_labels: false,
        });
        wb.sheets[0].conditionals.push(Conditional {
            range: [1, 1, 3, 1], op: "expression".into(), formulas: vec!["B2>5".into()],
            fill: Some("#ff0000".into()), color: None, bold: false, colors: vec![],
        });
        wb.sheets[0].conditionals.push(Conditional {
            range: [1, 3, 3, 3], op: "dataBar".into(), formulas: vec![], fill: None, color: None, bold: false, colors: vec!["#4a90d9".into()],
        });
        let mut dv_list = DataValidation::default();
        dv_list.range = [1, 2, 2, 2];
        dv_list.kind = "list".into();
        dv_list.formula1 = "B1:B2".into();
        wb.sheets[0].validations.push(dv_list);
        let mut dv_custom = DataValidation::default();
        dv_custom.range = [1, 4, 1, 4];
        dv_custom.kind = "custom".into();
        dv_custom.formula1 = "B1>0".into();
        wb.sheets[0].validations.push(dv_custom);
        wb.sheets[1].pivot = Some(PivotSpec {
            source_sheet: "Daten".into(), r0: 1, c0: 1, r1: 4, c1: 3,
            row_field: "A".into(), col_field: String::new(), val_field: "B".into(), agg: "sum".into(),
        });
        put(&mut wb, 1, "A5", "=Daten!B1");
        wb.insert_cols(0, 2, 1);
        assert_eq!(wb.sheets[0].input(1, 3), "2");
        assert_eq!(wb.sheets[0].input(1, 2), "");
        assert_eq!(wb.sheets[0].input(2, 1), "=D1+C1");
        let ch = &wb.sheets[0].charts[0];
        assert_eq!((ch.r0, ch.c0, ch.r1, ch.c1), (1, 2, 3, 4));
        assert_eq!(wb.sheets[0].conditionals[0].range, [1, 1, 3, 1]);
        assert_eq!(wb.sheets[0].conditionals[0].formulas[0], "C2>5");
        assert_eq!(wb.sheets[0].conditionals[1].range, [1, 4, 3, 4]);
        let v = &wb.sheets[0].validations[0];
        assert_eq!(v.range, [1, 3, 2, 3]);
        assert_eq!(v.formula1, "C1:C2");
        let v2 = &wb.sheets[0].validations[1];
        assert_eq!(v2.range, [1, 5, 1, 5]);
        assert_eq!(v2.formula1, "C1>0");
        let p = wb.sheets[1].pivot.as_ref().unwrap();
        assert_eq!((p.r0, p.c0, p.r1, p.c1), (1, 1, 4, 4));
        assert_eq!(wb.sheets[1].input(5, 1), "=Daten!C1");
    }

    #[test]
    fn delete_rows_removes_or_shrinks_tables_and_gives_ref_error() {
        let mut wb = Workbook::default();
        wb.sheets[0].name = "Daten".into();
        wb.add_sheet("Pivot").unwrap();
        put(&mut wb, 0, "A1", "1");
        put(&mut wb, 0, "A2", "2");
        put(&mut wb, 0, "A3", "3");
        put(&mut wb, 0, "B1", "=A2+1");
        put(&mut wb, 0, "D1", "=SUMME(A1:A3)");
        put(&mut wb, 0, "B3", "=A3*10");
        wb.sheets[0].merges.push([2, 2, 2, 2]);
        wb.sheets[0].merges.push([1, 4, 3, 4]);
        wb.sheets[0].charts.push(Chart {
            id: 1, kind: "bar".into(), r0: 1, c0: 1, r1: 3, c1: 1,
            x: 0.0, y: 0.0, w: 200.0, h: 120.0, title: String::new(), x_title: String::new(), y_title: String::new(), show_legend: true, show_labels: false,
        });
        wb.sheets[0].conditionals.push(Conditional {
            range: [2, 2, 2, 2], op: "dataBar".into(), formulas: vec![], fill: None, color: None, bold: false, colors: vec!["#4a90d9".into()],
        });
        wb.sheets[0].conditionals.push(Conditional {
            range: [1, 1, 3, 1], op: "expression".into(), formulas: vec!["A2>5".into()],
            fill: Some("#ff0000".into()), color: None, bold: false, colors: vec![],
        });
        let mut dv = DataValidation::default();
        dv.range = [2, 2, 2, 2];
        dv.kind = "list".into();
        dv.formula1 = "\"Ja,Nein\"".into();
        wb.sheets[0].validations.push(dv);
        let mut dv2 = DataValidation::default();
        dv2.range = [1, 3, 3, 3];
        dv2.kind = "list".into();
        dv2.formula1 = "A1:A3".into();
        wb.sheets[0].validations.push(dv2);
        wb.sheets[1].pivot = Some(PivotSpec {
            source_sheet: "Daten".into(), r0: 1, c0: 1, r1: 3, c1: 1,
            row_field: "A".into(), col_field: String::new(), val_field: "B".into(), agg: "sum".into(),
        });
        wb.delete_rows(0, 2, 1);
        assert_eq!(wb.sheets[0].input(1, 1), "1");
        assert_eq!(wb.sheets[0].input(2, 1), "3");
        assert_eq!(wb.sheets[0].input(3, 1), "");
        assert_eq!(wb.sheets[0].input(1, 2), "=#BEZUG!+1");
        assert_eq!(wb.sheets[0].input(1, 4), "=SUMME(A1:A2)");
        assert_eq!(wb.sheets[0].input(2, 2), "=A2*10");
        assert_eq!(wb.sheets[0].merges, vec![[1, 4, 2, 4]]);
        let ch = &wb.sheets[0].charts[0];
        assert_eq!((ch.r0, ch.c0, ch.r1, ch.c1), (1, 1, 2, 1));
        assert_eq!(wb.sheets[0].conditionals.len(), 1);
        assert_eq!(wb.sheets[0].conditionals[0].range, [1, 1, 2, 1]);
        assert_eq!(wb.sheets[0].conditionals[0].formulas[0], "#BEZUG!>5");
        assert_eq!(wb.sheets[0].validations.len(), 1);
        assert_eq!(wb.sheets[0].validations[0].range, [1, 3, 2, 3]);
        assert_eq!(wb.sheets[0].validations[0].formula1, "A1:A2");
        let p = wb.sheets[1].pivot.as_ref().unwrap();
        assert_eq!((p.r0, p.c0, p.r1, p.c1), (1, 1, 2, 1));
        let mut e = Engine::new();
        assert_eq!(e.display(&wb, 0, 1, 2), "#BEZUG!");
        assert_eq!(e.display(&wb, 0, 2, 2), "30");
    }

    #[test]
    fn delete_cols_and_fully_deleted_objects() {
        let mut wb = Workbook::default();
        wb.sheets[0].name = "Daten".into();
        put(&mut wb, 0, "A1", "1");
        put(&mut wb, 0, "B1", "2");
        put(&mut wb, 0, "C1", "3");
        put(&mut wb, 0, "A2", "=C1+B1+SUMME(A1:C1)");
        wb.sheets[0].charts.push(Chart {
            id: 1, kind: "bar".into(), r0: 1, c0: 1, r1: 2, c1: 1,
            x: 0.0, y: 0.0, w: 200.0, h: 120.0, title: String::new(), x_title: String::new(), y_title: String::new(), show_legend: true, show_labels: false,
        });
        let mut dv = DataValidation::default();
        dv.range = [1, 2, 2, 2];
        dv.kind = "list".into();
        dv.formula1 = "A1:A2".into();
        wb.sheets[0].validations.push(dv);
        wb.delete_cols(0, 2, 1);
        assert_eq!(wb.sheets[0].input(1, 1), "1");
        assert_eq!(wb.sheets[0].input(1, 2), "3");
        assert_eq!(wb.sheets[0].input(1, 3), "");
        assert_eq!(wb.sheets[0].input(2, 1), "=B1+#BEZUG!+SUMME(A1:B1)");
        assert!(wb.sheets[0].charts.is_empty());
        assert!(wb.sheets[0].validations.is_empty());
        let mut e = Engine::new();
        assert_eq!(e.display(&wb, 0, 2, 1), "#BEZUG!");
        // Einzelne gelöschte Zelle in Formel ergibt #BEZUG!.
        put(&mut wb, 0, "B1", "=#BEZUG!+1");
        e.invalidate();
        assert_eq!(e.display(&wb, 0, 1, 2), "#BEZUG!");
    }
    #[test]
    fn shapes_and_charts_move_with_anchor_and_vanish_on_delete() {
        let mut wb = Workbook::default();
        wb.sheets[0].name = "Daten".into();
        wb.sheets[0].row_heights.insert(2, 40.0);
        wb.sheets[0].add_shape("rect", 0.0, 24.0); // Anker A2
        wb.sheets[0].add_shape("ellipse", 100.0, 0.0); // Anker B1
        wb.sheets[0].charts.push(Chart {
            id: 1, kind: "bar".into(), r0: 0, c0: 0, r1: 2, c1: 1,
            x: 0.0, y: 0.0, w: 200.0, h: 120.0, title: String::new(), x_title: String::new(), y_title: String::new(), show_legend: true, show_labels: false,
        });
        // Zwei Zeilen vor A2 einfügen: die Form auf A2 wandert um 2 Standardzeilen nach unten.
        wb.insert_rows(0, 2, 2);
        let s0 = &wb.sheets[0].shapes[0];
        assert_eq!((s0.x, s0.y), (0.0, 72.0));
        let s1 = &wb.sheets[0].shapes[1];
        assert_eq!((s1.x, s1.y), (100.0, 0.0));
        let ch = &wb.sheets[0].charts[0];
        assert_eq!((ch.r0, ch.c0, ch.r1, ch.c1), (0, 0, 4, 1));
        assert_eq!((ch.x, ch.y), (0.0, 0.0));
        // Eine Spalte vor B einfügen: die Form auf B1 wandert um eine Standardspalte nach rechts.
        wb.insert_cols(0, 2, 1);
        let s1 = &wb.sheets[0].shapes[1];
        assert_eq!((s1.x, s1.y), (196.0, 0.0));
        let ch = &wb.sheets[0].charts[0];
        assert_eq!((ch.r0, ch.c0, ch.r1, ch.c1), (0, 0, 4, 2));
        // Die Zeile mit der ersten Form (alte Zeile 2, jetzt Zeile 4) löschen: Form weg, Rest bleibt.
        wb.delete_rows(0, 4, 1);
        assert_eq!(wb.sheets[0].shapes.len(), 1);
        assert_eq!(wb.sheets[0].shapes[0].id, 2);
        assert_eq!(wb.sheets[0].charts.len(), 1);
        assert_eq!((wb.sheets[0].charts[0].r0, wb.sheets[0].charts[0].r1), (0, 3));
        // Zeile 1 mit Diagramm- und Formanker löschen: nichts Verwaistes bleibt zurück.
        wb.delete_rows(0, 1, 1);
        assert!(wb.sheets[0].shapes.is_empty());
        assert!(wb.sheets[0].charts.is_empty());

        // Löschen einer benutzerdefiniert hohen Zeile verschiebt Objekte darunter um deren Höhe.
        let mut wb2 = Workbook::default();
        wb2.sheets[0].row_heights.insert(2, 50.0);
        wb2.sheets[0].add_shape("rect", 0.0, 74.0); // Anker A3, Beginn = 24 + 50
        wb2.delete_rows(0, 2, 1);
        assert_eq!(wb2.sheets[0].shapes[0].y, 24.0);
        // Löschen einer Spalte entfernt Formen mit Anker in dieser Spalte.
        let mut wb3 = Workbook::default();
        wb3.sheets[0].col_widths.insert(2, 150.0);
        wb3.sheets[0].add_shape("rect", 96.0, 0.0); // Anker B1
        wb3.sheets[0].add_shape("rect", 300.0, 0.0); // Anker D1
        wb3.delete_cols(0, 2, 1);
        assert_eq!(wb3.sheets[0].shapes.len(), 1);
        assert_eq!(wb3.sheets[0].shapes[0].x, 150.0); // 300 - 150 (Breite alte Spalte B)
    }

    #[test]
    fn pivot_recalculates_after_source_insert_delete_and_marks_stale_when_too_large() {
        let mut wb = Workbook::default();
        wb.sheets[0].name = "Daten".into();
        wb.add_sheet("Pivot").unwrap();
        put(&mut wb, 0, "A1", "Monat");
        put(&mut wb, 0, "B1", "Produkt");
        put(&mut wb, 0, "C1", "Umsatz");
        put(&mut wb, 0, "A2", "Jan");
        put(&mut wb, 0, "B2", "A");
        put(&mut wb, 0, "C2", "10");
        put(&mut wb, 0, "A3", "Jan");
        put(&mut wb, 0, "B3", "B");
        put(&mut wb, 0, "C3", "20");
        put(&mut wb, 0, "A4", "Feb");
        put(&mut wb, 0, "B4", "A");
        put(&mut wb, 0, "C4", "15");
        let spec = PivotSpec {
            source_sheet: "Daten".into(), r0: 1, c0: 1, r1: 4, c1: 3,
            row_field: "Monat".into(), col_field: "Produkt".into(), val_field: "Umsatz".into(), agg: "sum".into(),
        };
        let mut e = Engine::new();
        let res = pivot_compute(&mut e, &wb, "Daten", &spec).unwrap();
        wb.sheets[1].pivot = Some(spec);
        pivot_write_sheet(&mut wb.sheets[1], &res);
        assert_eq!(wb.sheets[1].input(5, 4), "45");
        assert!(!wb.sheets[1].pivot_stale);

        // Zeile einfügen: Bereich wandert mit, Pivot rechnet sich selbst neu.
        wb.insert_rows(0, 2, 1);
        let p = wb.sheets[1].pivot.as_ref().unwrap();
        assert_eq!((p.r0, p.c0, p.r1, p.c1), (1, 1, 5, 3));
        assert_eq!(wb.sheets[1].input(5, 4), "45");
        assert!(!wb.sheets[1].pivot_stale);
        // Neue Daten in die eingefügte Zeile, dann alte Zeile mit 10 löschen: Pivot zieht nach.
        put(&mut wb, 0, "A2", "Jan");
        put(&mut wb, 0, "B2", "A");
        put(&mut wb, 0, "C2", "30");
        wb.delete_rows(0, 3, 1);
        let p = wb.sheets[1].pivot.as_ref().unwrap();
        assert_eq!((p.r0, p.c0, p.r1, p.c1), (1, 1, 4, 3));
        assert_eq!(wb.sheets[1].input(3, 2), "30");
        assert_eq!(wb.sheets[1].input(5, 4), "65");
        assert!(!wb.sheets[1].pivot_stale);

        // Sehr große Quelle: kein automatisches Neu-Rechnen, alter Inhalt bleibt,
        // stale-Flag setzt den Hinweis; manuelles Rechnen löscht das Flag wieder.
        assert!(!pivot_auto_too_large(p));
        let big = PivotSpec {
            source_sheet: "Daten".into(), r0: 1, c0: 1, r1: PIVOT_AUTO_MAX_ROWS + 2, c1: 3,
            row_field: "Monat".into(), col_field: "Produkt".into(), val_field: "Umsatz".into(), agg: "sum".into(),
        };
        assert!(pivot_auto_too_large(&big));
        wb.sheets[1].pivot = Some(big);
        wb.sheets[1].pivot_stale = false;
        wb.sheets[1].cells.insert((10, 10), Cell { input: "ALT".into(), format: CellFormat::default() });
        wb.insert_rows(0, 2, 1);
        assert!(wb.sheets[1].pivot_stale);
        assert_eq!(wb.sheets[1].input(10, 10), "ALT");
        assert_eq!(wb.sheets[1].input(5, 4), "65");
        let spec2 = wb.sheets[1].pivot.clone().unwrap();
        let mut e2 = Engine::new();
        let res2 = pivot_compute(&mut e2, &wb, "Daten", &spec2).unwrap();
        pivot_write_sheet(&mut wb.sheets[1], &res2);
        assert!(!wb.sheets[1].pivot_stale);
        assert_eq!(wb.sheets[1].input(10, 10), "");
    }

}
