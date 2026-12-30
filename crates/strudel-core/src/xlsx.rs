//! Import von Calc-Arbeitsmappen im .xlsx-Format (ZIP mit XML-Teilen).
//!
//! Übernommen werden alle Blätter, Zellwerte, Zahlen- und Datumsformate,
//! Formeln (als Formeln, nicht als Werte), Rahmen, Zellfarben, Fett/Kursiv,
//! Schriftfarbe und -größe, Spaltenbreiten und verbundene Zellen. Nicht
//! übernommen werden u. a. bedingte Formatierungen, Diagramme, Bilder,
//! Pivot-Tabellen, Kommentare und Formeln mit Blattbezügen oder Funktionen,
//! die der Calc-Rechenkern nicht kennt. Ein Druckbereich (`_xlnm.Print_Area`)
//! wird übernommen.
//!
//! `export_xlsx` schreibt denselben Umfang wieder als .xlsx; Formeln bleiben
//! echte Formeln.

use crate::calc::{Cell, CellFormat, Chart, Conditional, HAlign, NumberFormat, Sheet, Shape, Workbook, COND_DATABAR, COND_EXPR, COND_ICONSET, COND_OPS, COND_SCALE, COND_TEXT, MAX_COLS, MAX_ROWS};
use crate::ooxml::{self, XEl, Zip};
use std::collections::HashMap;

const MSG_NO_WORKBOOK: &str = "Die Datei enthält keine Calc-Arbeitsmappe (xl/workbook.xml fehlt).";

fn parse_cell_ref(s: &str) -> Option<(u32, u32)> {
    // "$A$1" (absolute Bezüge, z. B. im Druckbereich) genauso lesen wie "A1".
    let clean: String = s.chars().filter(|c| *c != '$').collect();
    let s = clean.as_str();
    let letters: String = s.chars().take_while(|c| c.is_ascii_alphabetic()).collect();
    let digits: String = s.chars().skip(letters.len()).take_while(|c| c.is_ascii_digit()).collect();
    if letters.is_empty() || letters.len() > 3 || digits.is_empty() {
        return None;
    }
    let mut col: u32 = 0;
    for ch in letters.chars() {
        col = col * 26 + (ch.to_ascii_uppercase() as u32 - 'A' as u32 + 1);
    }
    let row: u32 = digits.parse().ok()?;
    if row == 0 || col == 0 {
        return None;
    }
    Some((row, col))
}

/// "A1:D1" -> (1, 1, 1, 4)
fn parse_range(s: &str) -> Option<[u32; 4]> {
    let (a, b) = s.split_once(':')?;
    let (r1, c1) = parse_cell_ref(a.trim())?;
    let (r2, c2) = parse_cell_ref(b.trim())?;
    Some([r1.min(r2), c1.min(c2), r1.max(r2), c1.max(c2)])
}

fn column_letters(col: u32) -> String {
    let mut n = col;
    let mut out = Vec::new();
    while n > 0 {
        let rem = (n - 1) % 26;
        out.push((b'A' + rem as u8) as char);
        n = (n - 1) / 26;
    }
    out.iter().rev().collect()
}

/// Verschiebt relative Bezüge in einer Formel (für geteilte Formeln).
pub fn shift_formula(formula: &str, dr: i64, dc: i64) -> String {
    if dr == 0 && dc == 0 {
        return formula.to_string();
    }
    let chars: Vec<char> = formula.chars().collect();
    let mut out = String::with_capacity(formula.len() + 8);
    let mut i = 0;
    let mut in_str = false;
    while i < chars.len() {
        let c = chars[i];
        if c == '"' {
            in_str = !in_str;
            out.push(c);
            i += 1;
            continue;
        }
        if in_str {
            out.push(c);
            i += 1;
            continue;
        }
        let is_ref_char = |c: char| c.is_ascii_alphanumeric() || c == '$';
        if c == '$' || c.is_ascii_alphabetic() {
            let start = i;
            let mut j = i;
            while j < chars.len() && is_ref_char(chars[j]) {
                j += 1;
            }
            let tok: String = chars[start..j].iter().collect();
            // Blattbezug (Sheet!A1), Funktionsname oder schon hinter "!": unverändert lassen.
            let after = chars.get(j).copied();
            let is_sheet = after == Some('!');
            let is_fn = after == Some('(') || out.ends_with('!');
            let shifted = if is_sheet || is_fn {
                None
            } else {
                shift_ref(&tok, dr, dc)
            };
            match shifted {
                Some(s) => out.push_str(&s),
                None => out.push_str(&tok),
            }
            i = j;
            continue;
        }
        out.push(c);
        i += 1;
    }
    out
}

fn shift_ref(tok: &str, dr: i64, dc: i64) -> Option<String> {
    let bytes = tok.as_bytes();
    let mut i = 0;
    let col_abs = if bytes.get(i) == Some(&b'$') {
        i += 1;
        true
    } else {
        false
    };
    let cs = i;
    while i < bytes.len() && bytes[i].is_ascii_alphabetic() {
        i += 1;
    }
    let col_part = &tok[cs..i];
    if col_part.is_empty() || col_part.len() > 3 {
        return None;
    }
    let row_abs = if bytes.get(i) == Some(&b'$') {
        i += 1;
        true
    } else {
        false
    };
    let rs = i;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
    }
    if i != bytes.len() || rs == i {
        return None;
    }
    let row: i64 = tok[rs..i].parse().ok()?;
    let mut col: i64 = 0;
    for ch in col_part.chars() {
        col = col * 26 + (ch.to_ascii_uppercase() as i64 - 'A' as i64 + 1);
    }
    let nr = if row_abs { row } else { row + dr };
    let nc = if col_abs { col } else { col + dc };
    if nr < 1 || nc < 1 {
        return None;
    }
    Some(format!("{}{}{}{}", if col_abs { "$" } else { "" }, column_letters(nc as u32), if row_abs { "$" } else { "" }, nr))
}

fn xlsx_hex(rgb: &str) -> Option<String> {
    let v = rgb.trim();
    // ARGB (8 Stellen) oder RGB (6 Stellen)
    let hex = if v.len() == 8 {
        &v[2..]
    } else if v.len() == 6 {
        v
    } else {
        return None;
    };
    if !hex.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let lower = hex.to_ascii_lowercase();
    if lower == "000000" {
        None
    } else {
        Some(format!("#{lower}"))
    }
}

/// Übersetzt eine Zahlenformat-Kennung in eines der Calc-Formate.
fn map_number_format(id: u32, codes: &HashMap<u32, String>) -> NumberFormat {
    if let Some(code) = codes.get(&id) {
        return format_code_to_kind(code);
    }
    match id {
        0 => NumberFormat::General,
        1 | 3 | 5 | 6 | 7 | 8 => NumberFormat::Integer,
        2 | 4 => NumberFormat::Decimal2,
        9 | 10 => NumberFormat::Percent,
        14 | 15 | 16 | 17 => NumberFormat::Date,
        22 => NumberFormat::DateTime,
        18 | 19 | 20 | 21 | 45 | 46 | 47 => NumberFormat::Time,
        37 | 38 | 39 | 40 | 41 | 42 | 43 | 44 => NumberFormat::Currency,
        _ => NumberFormat::General,
    }
}

fn format_code_to_kind(code: &str) -> NumberFormat {
    // Literale in Anführungszeichen und [..]-Abschnitte entfernen, damit
    // z. B. "[$-407]TT.MM.JJJJ" oder "0.00 \"€\"" richtig erkannt werden.
    let mut clean = String::new();
    let mut in_quote = false;
    let mut in_bracket = false;
    for c in code.chars() {
        match c {
            '"' => in_quote = !in_quote,
            '[' if !in_quote => in_bracket = true,
            ']' if !in_quote && in_bracket => in_bracket = false,
            '\\' | '_' | '*' => {}
            _ if !in_quote && !in_bracket => clean.push(c.to_ascii_lowercase()),
            _ => {}
        }
    }
    let has = |ch: char| clean.contains(ch);
    let has_date = has('y') || (has('d') && (has('m') || has('.')));
    let has_time = has('h') || has('s');
    if has_date && has_time {
        return NumberFormat::DateTime;
    }
    if has_date {
        return NumberFormat::Date;
    }
    if has_time {
        return NumberFormat::Time;
    }
    if has('%') {
        return NumberFormat::Percent;
    }
    if clean.contains('€') || clean.contains("$") || clean.contains('£') {
        return NumberFormat::Currency;
    }
    let digits = clean.chars().filter(|c| *c == '0' || *c == '#').count();
    if has('.') {
        // Nachkommastellen zählen
        let frac = clean.split('.').nth(1).unwrap_or("");
        let frac_digits = frac.chars().filter(|c| *c == '0' || *c == '#').count();
        if frac_digits >= 3 {
            return NumberFormat::General;
        }
        return NumberFormat::Decimal2;
    }
    if has('0') && !has('e') {
        if digits > 0 && !clean.contains('#') {
            return NumberFormat::Integer;
        }
        return NumberFormat::Integer;
    }
    NumberFormat::General
}

#[derive(Clone, Default)]
struct FontInfo {
    bold: bool,
    italic: bool,
    underline: bool,
    color: Option<String>,
    name: Option<String>,
    size: Option<f32>,
}

#[derive(Clone, Default)]
struct Xf {
    fmt: CellFormat,
}

/// Differentielles Format einer bedingten Formatierung (Füllung, Schriftfarbe, fett).
#[derive(Clone, Default, Debug, PartialEq)]
struct Dxf {
    fill: Option<String>,
    color: Option<String>,
    bold: bool,
}

struct Styles {
    xfs: Vec<Xf>,
    dxfs: Vec<Dxf>,
}

/// Farbe eines Farb-Elements: `rgb="FFrrggbb"` oder `theme="n"` (+ `tint`) aus dem Design.
fn color_of(el: &XEl, theme: &ooxml::Theme) -> Option<String> {
    if let Some(c) = el.attr("rgb").and_then(xlsx_hex) {
        return Some(c);
    }
    let tidx = el.attr("theme").and_then(|v| v.parse::<usize>().ok())?;
    let tint = el.attr("tint").and_then(|v| v.parse::<f64>().ok());
    theme.resolve(tidx, tint)
}

impl Styles {
    fn load(zip: &Zip, theme: &ooxml::Theme) -> Styles {
        let mut styles = Styles { xfs: Vec::new(), dxfs: Vec::new() };
        let Ok(Some(text)) = zip.read_text("xl/styles.xml") else { return styles };
        let Ok(root) = ooxml::parse_xml(&text) else { return styles };
        let mut codes: HashMap<u32, String> = HashMap::new();
        if let Some(nf) = root.child("numFmts") {
            for f in nf.kids_named("numFmt") {
                if let (Some(id), Some(code)) = (f.attr("numFmtId").and_then(|v| v.parse::<u32>().ok()), f.attr("formatCode")) {
                    codes.insert(id, code.to_string());
                }
            }
        }
        let mut fonts: Vec<FontInfo> = Vec::new();
        if let Some(fs) = root.child("fonts") {
            for f in fs.kids_named("font") {
                let b = f.child("b").map(|e| !matches!(e.attr("val"), Some("0") | Some("false"))).unwrap_or(false);
                let i = f.child("i").map(|e| !matches!(e.attr("val"), Some("0") | Some("false"))).unwrap_or(false);
                let u = f.child("u").map(|e| !matches!(e.attr("val"), Some("none") | Some("0"))).unwrap_or(false);
                let color = f.child("color").and_then(|c| color_of(c, theme));
                let name = f.child("name").and_then(|n| n.attr("val")).map(|s| s.to_string());
                let size = f.child("sz").and_then(|s| s.attr("val")).and_then(|v| v.parse::<f32>().ok()).filter(|v| *v > 1.0);
                fonts.push(FontInfo { bold: b, italic: i, underline: u, color, name, size });
            }
        }
        let mut fills: Vec<Option<String>> = Vec::new();
        if let Some(fs) = root.child("fills") {
            for f in fs.kids_named("fill") {
                let mut col = None;
                if let Some(pf) = f.child("patternFill") {
                    let pat = pf.attr("patternType").unwrap_or("none");
                    if pat != "none" {
                        if let Some(c) = pf.child("fgColor").and_then(|c| color_of(c, theme)) {
                            col = Some(c);
                        }
                    }
                }
                fills.push(col);
            }
        }
        let mut borders: Vec<bool> = Vec::new();
        if let Some(bs) = root.child("borders") {
            for b in bs.kids_named("border") {
                let has = ["left", "right", "top", "bottom"].iter().any(|side| {
                    b.child(side).and_then(|s| s.attr("style")).map(|st| st != "none").unwrap_or(false)
                });
                borders.push(has);
            }
        }
        if let Some(xfs) = root.child("cellXfs") {
            for xf in xfs.kids_named("xf") {
                let num_id = xf.attr("numFmtId").and_then(|v| v.parse::<u32>().ok()).unwrap_or(0);
                let font_id = xf.attr("fontId").and_then(|v| v.parse::<usize>().ok()).unwrap_or(0);
                let fill_id = xf.attr("fillId").and_then(|v| v.parse::<usize>().ok()).unwrap_or(0);
                let border_id = xf.attr("borderId").and_then(|v| v.parse::<usize>().ok()).unwrap_or(0);
                let mut fmt = CellFormat::default();
                if let Some(f) = fonts.get(font_id) {
                    fmt.bold = f.bold;
                    fmt.italic = f.italic;
                    fmt.underline = f.underline;
                    fmt.color = f.color.clone();
                    // Calibri 11 ist der Standard und wird nicht extra gespeichert.
                    fmt.font = f.name.clone().filter(|n| !n.eq_ignore_ascii_case("Calibri"));
                    fmt.font_size = f.size.filter(|v| (*v - 11.0).abs() > 0.01);
                }
                if let Some(Some(c)) = fills.get(fill_id) {
                    fmt.fill = Some(c.clone());
                }
                if borders.get(border_id).copied().unwrap_or(false) {
                    fmt.border = true;
                }
                fmt.number = map_number_format(num_id, &codes);
                if let Some(al) = xf.child("alignment") {
                    fmt.align = match al.attr("horizontal") {
                        Some("center") | Some("centerContinuous") => HAlign::Center,
                        Some("right") => HAlign::Right,
                        Some("left") => HAlign::Left,
                        _ => HAlign::General,
                    };
                    fmt.wrap = matches!(al.attr("wrapText"), Some("1") | Some("true"));
                }
                styles.xfs.push(Xf { fmt });
            }
        }
        if let Some(ds) = root.child("dxfs") {
            for d in ds.kids_named("dxf") {
                let mut dxf = Dxf::default();
                if let Some(font) = d.child("font") {
                    dxf.bold = font.child("b").map(|e| !matches!(e.attr("val"), Some("0") | Some("false"))).unwrap_or(false);
                    dxf.color = font.child("color").and_then(|c| color_of(c, theme));
                }
                if let Some(fill) = d.child("fill") {
                    if let Some(pf) = fill.child("patternFill") {
                        dxf.fill = pf.child("bgColor").and_then(|c| color_of(c, theme)).or_else(|| pf.child("fgColor").and_then(|c| color_of(c, theme)));
                    } else if let Some(sf) = fill.child("gradientFill") {
                        let mut stops = Vec::new();
                        sf.find_all("stop", &mut stops);
                        dxf.fill = stops.first().and_then(|st| st.child("color")).and_then(|c| color_of(c, theme));
                    }
                }
                styles.dxfs.push(dxf);
            }
        }
        styles
    }

    fn fmt(&self, idx: usize) -> CellFormat {
        self.xfs.get(idx).map(|x| x.fmt.clone()).unwrap_or_default()
    }
}

fn load_shared_strings(zip: &Zip) -> Vec<String> {
    let mut out = Vec::new();
    let Ok(Some(text)) = zip.read_text("xl/sharedStrings.xml") else { return out };
    let Ok(root) = ooxml::parse_xml(&text) else { return out };
    for si in root.kids_named("si") {
        let mut s = String::new();
        for k in si.elems() {
            match k.name.as_str() {
                "t" => s.push_str(&k.all_text()),
                "r" => {
                    for t in k.kids_named("t") {
                        s.push_str(&t.all_text());
                    }
                }
                _ => {}
            }
        }
        out.push(s);
    }
    out
}

/// Text einer Zelle mit `t="inlineStr"` (auch mit formatierten Teilstücken).
fn inline_text(is: &XEl) -> String {
    let mut s = String::new();
    for k in is.elems() {
        match k.name.as_str() {
            "t" => s.push_str(&k.all_text()),
            "r" => {
                for t in k.kids_named("t") {
                    s.push_str(&t.all_text());
                }
            }
            _ => {}
        }
    }
    s
}

fn fast_local<'a>(raw: &'a str) -> &'a str {
    match raw.find(':') {
        Some(p) => &raw[p + 1..],
        None => raw,
    }
}

fn with_attr<R>(e: &quick_xml::events::BytesStart, key: &str, f: impl FnOnce(&str) -> R) -> Option<R> {
    for a in e.attributes().flatten() {
        if fast_local(a.key.as_ref()) == key {
            return Some(f(a.value.as_ref()));
        }
    }
    None
}

fn attr_t(e: &quick_xml::events::BytesStart) -> &'static str {
    let k = with_attr(e, "t", |v| match v {
        "s" => 1u8,
        "inlineStr" => 2,
        "str" => 3,
        "b" => 4,
        "e" => 5,
        _ => 0,
    })
    .unwrap_or(0);
    match k {
        1 => "s",
        2 => "inlineStr",
        3 => "str",
        4 => "b",
        5 => "e",
        _ => "n",
    }
}

fn attr_code(e: &quick_xml::events::BytesStart, key: &str) -> Option<u32> {
    with_attr(e, key, |v| v.parse::<u32>().ok()).flatten()
}

const T_OTHER: u8 = 0;
const T_SHEETDATA: u8 = 1;
const T_ROW: u8 = 2;
const T_CELL: u8 = 3;
const T_V: u8 = 4;
const T_F: u8 = 5;
const T_IS: u8 = 6;
const T_T: u8 = 7;

fn tag_code(name: &str) -> u8 {
    match name {
        "sheetData" => T_SHEETDATA,
        "row" => T_ROW,
        "c" => T_CELL,
        "v" => T_V,
        "f" => T_F,
        "is" => T_IS,
        "t" => T_T,
        _ => T_OTHER,
    }
}

fn fast_ref_char(name: &str) -> Option<char> {
    let num = name.strip_prefix('#')?;
    let code = if let Some(hex) = num.strip_prefix('x').or_else(|| num.strip_prefix('X')) {
        u32::from_str_radix(hex, 16).ok()?
    } else {
        num.parse::<u32>().ok()?
    };
    char::from_u32(code)
}

/// Schneller Weg für einfache Arbeitsblätter: liest Zeilen und Zellen direkt
/// als Strom, ohne für die ganze Tabelle einen XML-Baum aufzubauen. Blätter
/// mit Sonderinhalten (verbundene Zellen, Spaltenbreiten, bedingte
/// Formatierungen, Zeichnungen usw.) gehen weiter über den vollständigen Weg.
fn scan_attr<'a>(tag: &'a str, key: &str) -> Option<&'a str> {
    let b = tag.as_bytes();
    let kb = key.as_bytes();
    if kb.is_empty() || b.len() <= kb.len() {
        return None;
    }
    let mut i = 0usize;
    while i + kb.len() < b.len() {
        if (i == 0 || b[i - 1].is_ascii_whitespace()) && &b[i..i + kb.len()] == kb {
            let mut j = i + kb.len();
            while j < b.len() && b[j].is_ascii_whitespace() {
                j += 1;
            }
            if j < b.len() && b[j] == b'=' {
                j += 1;
                while j < b.len() && b[j].is_ascii_whitespace() {
                    j += 1;
                }
                if j < b.len() && (b[j] == b'"' || b[j] == b'\'') {
                    let q = b[j];
                    j += 1;
                    let start = j;
                    while j < b.len() && b[j] != q {
                        j += 1;
                    }
                    return Some(&tag[start..j]);
                }
            }
        }
        i += 1;
    }
    None
}

fn append_unescaped(s: &str, out: &mut String) {
    if !s.contains('&') {
        out.push_str(s);
        return;
    }
    let b = s.as_bytes();
    let mut i = 0usize;
    while i < b.len() {
        if b[i] == b'&' {
            if let Some(semi) = s[i..].find(';') {
                let ent = &s[i + 1..i + semi];
                let ch = match ent {
                    "amp" => Some('&'),
                    "lt" => Some('<'),
                    "gt" => Some('>'),
                    "quot" => Some('"'),
                    "apos" => Some('\''),
                    other => fast_ref_char(other),
                };
                if let Some(ch) = ch {
                    out.push(ch);
                    i += semi + 1;
                    continue;
                }
            }
        }
        let ch = s[i..].chars().next().unwrap_or('\0');
        out.push(ch);
        i += ch.len_utf8();
    }
}

/// Schneller Weg für einfache Arbeitsblätter: liest Zeilen und Zellen direkt
/// aus dem XML-Text, ohne einen Baum oder Ereignisobjekte je Zelle aufzubauen.
/// Blätter mit Sonderinhalten (verbundene Zellen, Spaltenbreiten, bedingte
/// Formatierungen, Zeichnungen usw.) gehen weiter über den vollständigen Weg.
fn import_sheet_fast(xml: &str, name: &str, shared: &[String], styles: &Styles) -> Option<Sheet> {
    for tag in [
        "<cols", "<mergeCells", "<conditionalFormatting", "<dataValidations", "<autoFilter", "<drawing",
        "<hyperlinks", "<tableParts", "<pivot", "<legacyDrawing", "<extLst", "<sheetProtection",
    ] {
        if xml.contains(tag) {
            return None;
        }
    }
    let mut sheet = Sheet::new(name);
    let Some(sd0) = xml.find("<sheetData") else { return Some(sheet) };
    let sd_tag_end = sd0 + xml[sd0..].find('>')?;
    if xml[sd0..sd_tag_end].ends_with('/') {
        return Some(sheet);
    }
    let data_start = sd_tag_end + 1;
    let data_end = xml[data_start..].find("</sheetData>").map(|i| data_start + i).unwrap_or(xml.len());
    let mut row_counter: u32 = 0;
    let mut shared_formulas: HashMap<String, (String, u32, u32)> = HashMap::new();
    let mut pos = data_start;
    while pos < data_end {
        let Some(ro) = xml[pos..data_end].find("<row") else { break };
        let rs = pos + ro;
        let after_name = rs + 4;
        if after_name >= data_end {
            break;
        }
        let first = xml.as_bytes()[after_name];
        if !(first.is_ascii_whitespace() || first == b'>' || first == b'/') {
            pos = after_name;
            continue;
        }
        let Some(rt_rel) = xml[rs..].find('>') else { break };
        let rt_end = rs + rt_rel;
        let rtag = &xml[rs..rt_end];
        row_counter = scan_attr(rtag, "r").and_then(|v| v.parse::<u32>().ok()).unwrap_or(row_counter + 1);
        if let Some(ht) = scan_attr(rtag, "ht").and_then(|v| v.parse::<f32>().ok()) {
            if ht > 0.0 && row_counter >= 1 && row_counter <= MAX_ROWS {
                let px = (ht * 4.0 / 3.0).clamp(12.0, 400.0);
                if (px - crate::calc::DEFAULT_ROW_HEIGHT).abs() > 0.5 {
                    sheet.row_heights.insert(row_counter, (px * 10.0).round() / 10.0);
                }
            }
        }
        if rtag.ends_with('/') {
            pos = rt_end + 1;
            continue;
        }
        let row_content_start = rt_end + 1;
        let row_end = xml[row_content_start..data_end].find("</row>").map(|i| row_content_start + i).unwrap_or(data_end);
        let row_xml = &xml[..row_end];
        let mut col_counter: u32 = 1;
        let mut cpos = row_content_start;
        while cpos < row_end {
            let Some(co) = row_xml[cpos..].find("<c") else { break };
            let cs = cpos + co;
            let after_c = cs + 2;
            if after_c >= row_end {
                break;
            }
            let cf = xml.as_bytes()[after_c];
            if !(cf.is_ascii_whitespace() || cf == b'>' || cf == b'/') {
                cpos = after_c;
                continue;
            }
            let ct_rel = row_xml[cs..].find('>')?;
            let ct_end = cs + ct_rel;
            let ctag = &xml[cs..ct_end];
            let (row_i, col_i) = match scan_attr(ctag, "r").and_then(parse_cell_ref) {
                Some((r, c)) => {
                    col_counter = c + 1;
                    (r, c)
                }
                None => (row_counter, col_counter),
            };
            let xf = scan_attr(ctag, "s").and_then(|v| v.parse::<usize>().ok()).unwrap_or(0);
            let t = scan_attr(ctag, "t").unwrap_or("n");
            if row_i == 0 || row_i > MAX_ROWS || col_i == 0 || col_i > MAX_COLS {
                col_counter = col_counter.saturating_add(1);
                cpos = ct_end + 1;
                continue;
            }
            let fmt = styles.fmt(xf);
            let mut input = String::new();
            if ctag.ends_with('/') {
                cpos = ct_end + 1;
            } else {
                let content_start = ct_end + 1;
                let cend = row_xml[content_start..].find("</c>").map(|i| content_start + i).unwrap_or(row_end);
                let content = &xml[content_start..cend];
                // Formel: einfache Formeln direkt als Schnitt aus dem XML-Text
                // übernehmen (ohne Zwischenkopien), damit große Blätter schnell bleiben.
                let mut f_type = "";
                let mut f_si = "";
                let mut has_f = false;
                let mut f_slice = "";
                let mut f_owned = String::new();
                if let Some(fi) = content.find("<f") {
                    let after = fi + 2;
                    let ok_boundary = content.as_bytes().get(after).map(|b| b.is_ascii_whitespace() || *b == b'>' || *b == b'/').unwrap_or(false);
                    if ok_boundary {
                        let ft_rel = content[fi..].find('>')?;
                        let ft_end = fi + ft_rel;
                        let ftag = &content[fi..ft_end];
                        f_type = scan_attr(ftag, "t").unwrap_or("");
                        f_si = scan_attr(ftag, "si").unwrap_or("");
                        has_f = true;
                        if !ftag.ends_with('/') {
                            let fs_start = ft_end + 1;
                            let fs_end = content[fs_start..].find("</f>").map(|i| fs_start + i).unwrap_or(content.len());
                            let raw = &content[fs_start..fs_end];
                            if raw.contains('&') {
                                append_unescaped(raw, &mut f_owned);
                                f_slice = f_owned.as_str();
                            } else {
                                f_slice = raw;
                            }
                        }
                    }
                }
                if has_f && (!f_slice.trim().is_empty() || f_type == "shared") {
                    let ft = f_slice.trim();
                    let mut put_formula = |ftext: &str, input: &mut String| {
                        if ftext.contains("_xlfn.") || ftext.contains("_xlws.") {
                            let cleaned = ftext.replace("_xlfn.", "").replace("_xlws.", "");
                            input.reserve(cleaned.len() + 1);
                            input.push('=');
                            input.push_str(&cleaned);
                        } else {
                            input.reserve(ftext.len() + 1);
                            input.push('=');
                            input.push_str(ftext);
                        }
                    };
                    if f_type == "shared" {
                        if !ft.is_empty() {
                            if !f_si.is_empty() {
                                shared_formulas.insert(f_si.to_string(), (ft.to_string(), row_i, col_i));
                            }
                            put_formula(ft, &mut input);
                        } else if let Some((master, mr, mc)) = shared_formulas.get(f_si) {
                            let shifted = shift_formula(master, row_i as i64 - *mr as i64, col_i as i64 - *mc as i64);
                            put_formula(&shifted, &mut input);
                        }
                    } else if !ft.is_empty() {
                        put_formula(ft, &mut input);
                    }
                }
                if input.is_empty() {
                    match t {
                        "inlineStr" => {
                            if let Some(ii) = content.find("<is") {
                                let after = ii + 3;
                                let ok_boundary = content.as_bytes().get(after).map(|b| b.is_ascii_whitespace() || *b == b'>' || *b == b'/').unwrap_or(false);
                                if ok_boundary {
                                    let is_tag_end = ii + content[ii..].find('>')?;
                                    let mut k = is_tag_end + 1;
                                    let is_end = content[k..].find("</is>").map(|i| k + i).unwrap_or(content.len());
                                    while k < is_end {
                                        let Some(tt_rel) = content[k..is_end].find("<t") else { break };
                                        let ts = k + tt_rel;
                                        let after_t = ts + 2;
                                        let ok_t = content.as_bytes().get(after_t).map(|b| b.is_ascii_whitespace() || *b == b'>' || *b == b'/').unwrap_or(false);
                                        if !ok_t {
                                            k = after_t;
                                            continue;
                                        }
                                        let tt_end = ts + content[ts..].find('>')?;
                                        let ttag = &content[ts..tt_end];
                                        if ttag.ends_with('/') {
                                            k = tt_end + 1;
                                            continue;
                                        }
                                        let text_start = tt_end + 1;
                                        let text_end = content[text_start..].find("</t>").map(|i| text_start + i).unwrap_or(is_end);
                                        append_unescaped(&content[text_start..text_end], &mut input);
                                        k = text_end + 4;
                                    }
                                }
                            }
                        }
                        _ => {
                            let mut v_raw = "";
                            let mut v_owned = String::new();
                            if let Some(vi) = content.find("<v") {
                                let after = vi + 2;
                                let ok_boundary = content.as_bytes().get(after).map(|b| b.is_ascii_whitespace() || *b == b'>' || *b == b'/').unwrap_or(false);
                                if ok_boundary {
                                    let vt_end = vi + content[vi..].find('>')?;
                                    let vtag = &content[vi..vt_end];
                                    if !vtag.ends_with('/') {
                                        let vs = vt_end + 1;
                                        let ve = content[vs..].find("</v>").map(|i| vs + i).unwrap_or(content.len());
                                        let raw = &content[vs..ve];
                                        if raw.contains('&') {
                                            append_unescaped(raw, &mut v_owned);
                                            v_raw = v_owned.as_str();
                                        } else {
                                            v_raw = raw;
                                        }
                                    }
                                }
                            }
                            match t {
                                "s" => {
                                    if let Ok(idx) = v_raw.trim().parse::<usize>() {
                                        if let Some(s) = shared.get(idx) {
                                            input = s.clone();
                                        }
                                    }
                                }
                                "str" => input = v_raw.to_string(),
                                "b" => input = if v_raw.trim() == "1" { "WAHR".to_string() } else { "FALSCH".to_string() },
                                "e" => input = String::new(),
                                _ => {
                                    let v = v_raw.trim();
                                    if !v.is_empty() {
                                        input = v.to_string();
                                    }
                                }
                            }
                        }
                    }
                }
                cpos = cend + 4;
            }
            if input.is_empty() && fmt == CellFormat::default() {
                col_counter = col_counter.saturating_add(1);
                continue;
            }
            sheet.cells.insert((row_i, col_i), Cell { input, format: fmt });
            col_counter = col_counter.saturating_add(1);
        }
        pos = row_end + 6;
    }
    Some(sheet)
}

fn import_sheet(xml: &str, name: &str, shared: &[String], styles: &Styles, theme: &ooxml::Theme) -> Result<Sheet, String> {
    if let Some(sh) = import_sheet_fast(xml, name, shared, styles) {
        return Ok(sh);
    }
    let root = ooxml::parse_xml(xml)?;
    let mut sheet = Sheet::new(name);
    if let Some(p) = root.find("pivot") {
        let num = |k: &str| p.attr(k).and_then(|v| v.parse::<u32>().ok()).unwrap_or(0);
        sheet.pivot = Some(crate::calc::PivotSpec {
            source_sheet: p.attr("sourceSheet").unwrap_or("").to_string(),
            r0: num("r0"),
            c0: num("c0"),
            r1: num("r1"),
            c1: num("c1"),
            row_field: p.attr("rowField").unwrap_or("").to_string(),
            col_field: p.attr("colField").unwrap_or("").to_string(),
            val_field: p.attr("valField").unwrap_or("").to_string(),
            agg: p.attr("agg").unwrap_or("sum").to_string(),
        });
    }
    // Spaltenbreiten: Excel-Breite (Zeichen) * 7 + 5 = Pixel bei Schriftgröße 11.
    if let Some(cols) = root.child("cols") {
        for col in cols.kids_named("col") {
            if col.attr("customWidth") == Some("0") {
                continue;
            }
            let width = col.attr_f("width");
            if width <= 0.0 {
                continue;
            }
            let px = (width * 7.0 + 5.0).clamp(24.0, 600.0);
            let min = col.attr("min").and_then(|v| v.parse::<u32>().ok()).unwrap_or(1);
            let max = col.attr("max").and_then(|v| v.parse::<u32>().ok()).unwrap_or(min).min(MAX_COLS);
            for c in min..=max {
                if c >= 1 && c <= MAX_COLS {
                    if (px - crate::calc::DEFAULT_COL_WIDTH).abs() > 0.5 {
                        sheet.col_widths.insert(c, px.round());
                    }
                }
            }
        }
    }
    if let Some(mc) = root.child("mergeCells") {
        for m in mc.kids_named("mergeCell") {
            if let Some(range) = m.attr("ref").and_then(parse_range) {
                if range[2] <= MAX_ROWS && range[3] <= MAX_COLS {
                    sheet.merges.push(range);
                }
            }
        }
    }
    if let Some(data) = root.child("sheetData") {
        // Geteilte Formeln: si -> (Formeltext, Zeile, Spalte der Meisterzelle)
        let mut shared_formulas: HashMap<String, (String, u32, u32)> = HashMap::new();
        let mut row_counter: u32 = 0;
        for row in data.kids_named("row") {
            row_counter = row.attr("r").and_then(|v| v.parse::<u32>().ok()).unwrap_or(row_counter + 1);
            // Zeilenhöhe in Punkt (pt) -> Pixel (96 dpi); nur ausdrücklich gesetzte Höhen.
            if let Some(ht) = row.attr("ht").and_then(|v| v.parse::<f32>().ok()) {
                if ht > 0.0 && row_counter >= 1 && row_counter <= MAX_ROWS {
                    let px = (ht * 4.0 / 3.0).clamp(12.0, 400.0);
                    if (px - crate::calc::DEFAULT_ROW_HEIGHT).abs() > 0.5 {
                        sheet.row_heights.insert(row_counter, (px * 10.0).round() / 10.0);
                    }
                }
            }
            let mut col_counter: u32 = 1;
            for c in row.kids_named("c") {
                let (row_i, col_i) = match c.attr("r").and_then(parse_cell_ref) {
                    Some((r, cc)) => {
                        col_counter = cc + 1;
                        (r, cc)
                    }
                    None => (row_counter, col_counter),
                };
                if row_i == 0 || row_i > MAX_ROWS || col_i == 0 || col_i > MAX_COLS {
                    col_counter += 1;
                    continue;
                }
                let xf_idx = c.attr("s").and_then(|v| v.parse::<usize>().ok()).unwrap_or(0);
                let fmt = styles.fmt(xf_idx);
                let t = c.attr("t").unwrap_or("n");
                let v_text = c.child("v").map(|v| v.all_text()).unwrap_or_default();
                // Formel?
                let mut input = String::new();
                if let Some(f) = c.child("f") {
                    let ft = f.all_text();
                    let ft = ft.trim();
                    let kind = f.attr("t").unwrap_or("");
                    let si = f.attr("si").unwrap_or("").to_string();
                    let formula: Option<String> = if kind == "shared" {
                        if !ft.is_empty() {
                            shared_formulas.insert(si.clone(), (ft.to_string(), row_i, col_i));
                            Some(ft.to_string())
                        } else if let Some((master, mr, mc)) = shared_formulas.get(&si) {
                            Some(shift_formula(master, row_i as i64 - *mr as i64, col_i as i64 - *mc as i64))
                        } else {
                            None
                        }
                    } else if ft.is_empty() {
                        None
                    } else {
                        Some(ft.to_string())
                    };
                    if let Some(mut ftext) = formula {
                        // Neuere Funktionen tragen in der Datei das Präfix "_xlfn." – das kennt der Rechner nicht.
                        ftext = ftext.replace("_xlfn.", "").replace("_xlws.", "");
                        input = format!("={ftext}");
                    }
                }
                if input.is_empty() {
                    match t {
                        "s" => {
                            if let Ok(idx) = v_text.trim().parse::<usize>() {
                                if let Some(s) = shared.get(idx) {
                                    input = s.clone();
                                }
                            }
                        }
                        "inlineStr" => {
                            if let Some(is) = c.child("is") {
                                input = inline_text(is);
                            }
                        }
                        "str" => input = v_text.clone(),
                        "b" => input = if v_text.trim() == "1" { "WAHR".to_string() } else { "FALSCH".to_string() },
                        "e" => input = String::new(),
                        _ => {
                            let v = v_text.trim();
                            if !v.is_empty() {
                                input = v.to_string();
                            }
                        }
                    }
                }
                if input.is_empty() && fmt == CellFormat::default() {
                    continue;
                }
                sheet.cells.insert((row_i, col_i), Cell { input, format: fmt });
                col_counter += 1;
            }
        }
    }
    // Bedingte Formatierungen: Zellwert-Regeln, Text-Regeln („enthält“) und Farbskalen.
    let mut cfs: Vec<&XEl> = Vec::new();
    root.find_all("conditionalFormatting", &mut cfs);
    for cf in cfs {
        for r in cf.attr("sqref").unwrap_or("").split_whitespace() {
            let Some(range) = parse_range(r) else { continue };
            for rule in cf.kids_named("cfRule") {
                let ty = rule.attr("type").unwrap_or("");
                let op = rule.attr("operator").unwrap_or("greaterThan");
                let dxf = rule.attr("dxfId").and_then(|v| v.parse::<usize>().ok()).and_then(|i| styles.dxfs.get(i));
                let mut c = Conditional { range, op: op.to_string(), formulas: Vec::new(), fill: None, color: None, bold: false, colors: Vec::new() };
                if ty == COND_SCALE {
                    // Farbskala: 2 oder 3 Farben, Reihenfolge klein → groß.
                    let colors: Vec<String> = rule.child("colorScale").map(|cs| cs.kids_named("color").filter_map(|col| color_of(col, theme)).collect()).unwrap_or_default();
                    if colors.len() < 2 {
                        continue;
                    }
                    c.op = COND_SCALE.to_string();
                    c.colors = colors.into_iter().take(3).collect();
                    sheet.conditionals.push(c);
                    continue;
                }
                if ty == COND_DATABAR {
                    // Datenbalken: Farbe aus <dataBar><color>, Vorgabe Blau.
                    // Mindest-/Höchstwert aus den ersten beiden cfvo-Werten
                    // (type="num"), sonst automatisch (leer).
                    let db = rule.child("dataBar");
                    let color = db
                        .and_then(|d| d.child("color"))
                        .and_then(|col| color_of(col, theme))
                        .unwrap_or_else(|| "#638ec6".to_string());
                    let mut bounds: [String; 2] = [String::new(), String::new()];
                    if let Some(d) = db {
                        for (i, v) in d.kids_named("cfvo").take(2).enumerate() {
                            if v.attr("type") == Some("num") {
                                let val = v.attr("val").unwrap_or("").trim();
                                if !val.is_empty() {
                                    bounds[i] = val.to_string();
                                }
                            }
                        }
                    }
                    c.op = COND_DATABAR.to_string();
                    c.colors = vec![color];
                    if !bounds[0].is_empty() || !bounds[1].is_empty() {
                        c.formulas = bounds.to_vec();
                    }
                    sheet.conditionals.push(c);
                    continue;
                }
                if ty == COND_ICONSET {
                    // Symbolsatz: Schwellen aus den cfvo-Werten (Prozent). Die Vorgabe
                    // 0/33/67 wird als leere Liste gespeichert; andere Zeichenzahlen
                    // werden als 3-Zeichen-Satz dargestellt.
                    let mut vals: Vec<String> = rule
                        .child("iconSet")
                        .map(|is| is.kids_named("cfvo").filter_map(|v| v.attr("val").map(|s| s.trim().to_string())).filter(|v| !v.is_empty()).collect())
                        .unwrap_or_default();
                    if vals.len() != 3 {
                        push_note(&mut sheet.unsupported, "Symbolsätze mit anderer Zeichenzahl werden als 3 Zeichen dargestellt");
                        vals.clear();
                    }
                    if vals.len() == 3 && vals[0] == "0" && vals[1] == "33" && vals[2] == "67" {
                        vals.clear();
                    }
                    c.op = COND_ICONSET.to_string();
                    c.formulas = vals;
                    sheet.conditionals.push(c);
                    continue;
                }
                if ty == COND_EXPR {
                    // Formel-Regel: Bedingung aus <formula> (ohne führendes „=“).
                    let formula = rule
                        .kids_named("formula")
                        .next()
                        .map(|f| f.all_text().trim().trim_start_matches('=').to_string())
                        .unwrap_or_default();
                    if formula.is_empty() {
                        continue;
                    }
                    c.op = COND_EXPR.to_string();
                    c.formulas = vec![formula];
                } else if ty == "containsText" {
                    let text = rule
                        .attr("text")
                        .map(|t| t.to_string())
                        .or_else(|| rule.kids_named("formula").next().map(|f| f.all_text().trim().to_string()))
                        .unwrap_or_default();
                    if text.trim().is_empty() {
                        continue;
                    }
                    c.op = COND_TEXT.to_string();
                    c.formulas = vec![text];
                } else if ty == "cellIs" && COND_OPS.contains(&op) {
                    c.formulas = rule.kids_named("formula").map(|f| f.all_text().trim().to_string()).filter(|f| !f.is_empty()).collect();
                } else {
                    push_note(&mut sheet.unsupported, "Weitere Regeln bedingter Formatierungen (nur Zellwert-, Text-, Formel-, Datenbalken-, Symbolsatz- und Farbskala-Regeln)");
                    continue;
                }
                if let Some(d) = dxf {
                    c.fill = d.fill.clone();
                    c.color = d.color.clone();
                    c.bold = d.bold;
                }
                if c.fill.is_none() && c.color.is_none() && !c.bold {
                    continue;
                }
                sheet.conditionals.push(c);
            }
        }
    }
    if let Some(dvs) = root.child("dataValidations") {
        'rules: for dv in dvs.kids_named("dataValidation") {
            if sheet.validations.len() >= crate::calc::MAX_VALIDATIONS_PER_SHEET {
                push_note(&mut sheet.unsupported, "Weitere Datenüberprüfungen (nur die ersten 256 werden übernommen)");
                break;
            }
            let ty = dv.attr("type").unwrap_or("none");
            let kind = match ty {
                "list" => "list",
                "whole" => "whole",
                "decimal" => "decimal",
                "textLength" => "textLength",
                "date" => "date",
                "custom" => "custom",
                other => {
                    let note = format!("Datenüberprüfung mit unbekanntem Typ „{other}“");
                    push_note(&mut sheet.unsupported, &note);
                    continue;
                }
            };
            let f1 = dv.child("formula1").map(|e| e.all_text().trim().to_string()).unwrap_or_default();
            let f2 = dv.child("formula2").map(|e| e.all_text().trim().to_string()).unwrap_or_default();
            if f1.is_empty() {
                continue;
            }
            if f1.len() > crate::calc::MAX_VALIDATION_FORMULA_BYTES || f2.len() > crate::calc::MAX_VALIDATION_FORMULA_BYTES {
                push_note(&mut sheet.unsupported, "Datenüberprüfung mit zu langer Formel wird nicht übernommen");
                continue;
            }
            let op = dv.attr("operator").unwrap_or(if kind == "between" { "between" } else { "between" }).to_string();
            let op = match op.as_str() {
                "between" | "notBetween" | "greaterThan" | "greaterThanOrEqual" | "lessThan" | "lessThanOrEqual" | "equal" | "notEqual" => op,
                _ => "between".to_string(),
            };
            let style = dv.attr("errorStyle").unwrap_or("stop").to_ascii_lowercase();
            let error_style = match style.as_str() {
                "warning" => "warning",
                "information" => "information",
                _ => "stop",
            };
            let show_dropdown = dv.attr("showDropDown") != Some("1") && dv.attr("showDropDown") != Some("true");
            let show_error = dv.attr("showErrorMessage") != Some("0") && dv.attr("showErrorMessage") != Some("false");
            for sq in dv.attr("sqref").unwrap_or("").split_whitespace() {
                if sheet.validations.len() >= crate::calc::MAX_VALIDATIONS_PER_SHEET {
                    push_note(&mut sheet.unsupported, "Weitere Datenüberprüfungen (nur die ersten 256 werden übernommen)");
                    break 'rules;
                }
                let Some(range) = parse_range(sq) else { continue };
                if range[2] > MAX_ROWS || range[3] > MAX_COLS {
                    continue;
                }
                sheet.validations.push(crate::calc::DataValidation {
                    range,
                    kind: kind.to_string(),
                    operator: op.clone(),
                    formula1: f1.clone(),
                    formula2: f2.clone(),
                    show_dropdown,
                    show_error,
                    prompt_title: dv.attr("promptTitle").unwrap_or("").to_string(),
                    prompt: dv.attr("prompt").unwrap_or("").to_string(),
                    error_title: dv.attr("errorTitle").unwrap_or("").to_string(),
                    error: dv.attr("error").unwrap_or("").to_string(),
                    error_style: error_style.to_string(),
                });
            }
        }
    }
    Ok(sheet)
}

fn push_note(notes: &mut Vec<String>, note: &str) {
    if !notes.iter().any(|n| n == note) {
        notes.push(note.to_string());
    }
}

/// "Tabelle1!$A$1:$B$5" oder "A1:B5" -> [r1, c1, r2, c2].
fn parse_qualified_range(s: &str) -> Option<[u32; 4]> {
    let part = s.rsplit('!').next()?.trim().trim_matches('\'');
    if let Some(r) = parse_range(part) {
        return Some(r);
    }
    let (r, c) = parse_cell_ref(part)?;
    Some([r, c, r, c])
}

/// Position (Pixel) eines `xdr:from`-Ankers: Spalte/Zeile (0-basiert) + Versatz.
fn anchor_pos(sheet: &Sheet, from: &XEl) -> (f64, f64) {
    let num = |name: &str| from.child(name).and_then(|c| c.all_text().trim().parse::<f64>().ok()).unwrap_or(0.0);
    let col = (num("col") as u32).min(MAX_COLS) as i64;
    let row = (num("row") as u32).min(MAX_ROWS) as i64;
    let mut x = num("colOff") / 9525.0;
    for c in 1..=col {
        x += sheet.column_width(c as u32) as f64;
    }
    let mut y = num("rowOff") / 9525.0;
    for r in 1..=row {
        y += sheet.row_height(r as u32) as f64;
    }
    (x, y)
}

/// Position und Größe (Pixel) eines Zeichnungsankers.
fn anchor_geom(sheet: &Sheet, a: &XEl) -> (f32, f32, f32, f32) {
    if let Some(from) = a.child("from") {
        let (x0, y0) = anchor_pos(sheet, from);
        if let Some(to) = a.child("to") {
            let (x1, y1) = anchor_pos(sheet, to);
            return (x0 as f32, y0 as f32, (x1 - x0).max(1.0) as f32, (y1 - y0).max(1.0) as f32);
        }
        let ext = a.child("ext");
        let w = ext.map(|e| e.attr_f("cx") / 9525.0).unwrap_or(100.0);
        let h = ext.map(|e| e.attr_f("cy") / 9525.0).unwrap_or(60.0);
        return (x0 as f32, y0 as f32, w, h);
    }
    let pos = a.child("pos");
    let x = pos.map(|p| p.attr_f("x") / 9525.0).unwrap_or(0.0);
    let y = pos.map(|p| p.attr_f("y") / 9525.0).unwrap_or(0.0);
    let ext = a.child("ext");
    let w = ext.map(|e| e.attr_f("cx") / 9525.0).unwrap_or(100.0);
    let h = ext.map(|e| e.attr_f("cy") / 9525.0).unwrap_or(60.0);
    (x, y, w, h)
}

fn srgb_of(el: &XEl) -> Option<String> {
    el.child("srgbClr").and_then(|c| c.attr("val")).and_then(xlsx_hex)
}

fn import_chart(zip: &Zip, target: &str, x: f32, y: f32, w: f32, h: f32, sheet: &mut Sheet) {
    let Ok(Some(xml)) = zip.read_text(target) else { return };
    let Ok(root) = ooxml::parse_xml(&xml) else { return };
    let (kind, chart_el) = if let Some(el) = root.find("barChart").or_else(|| root.find("bar3DChart")) {
        ("bar", el)
    } else if let Some(el) = root.find("lineChart").or_else(|| root.find("line3DChart")) {
        ("line", el)
    } else if let Some(el) = root.find("pieChart").or_else(|| root.find("pie3DChart")) {
        ("pie", el)
    } else {
        push_note(&mut sheet.unsupported, "Weitere Diagrammtypen (unterstützt: Säulen, Linien, Kreis)");
        return;
    };
    let mut sers: Vec<&XEl> = Vec::new();
    chart_el.find_all("ser", &mut sers);
    let mut vr: Option<[u32; 4]> = None;
    let mut c1_max = 0u32;
    let mut r1_max = 0u32;
    for ser in &sers {
        if let Some(vrng) = ser.find("val").and_then(|v| v.find("f")).map(|f| f.all_text()).as_deref().and_then(parse_qualified_range) {
            if vr.is_none() {
                vr = Some(vrng);
            }
            c1_max = c1_max.max(vrng[3]);
            r1_max = r1_max.max(vrng[2]);
        }
    }
    let Some(vr) = vr else {
        push_note(&mut sheet.unsupported, "Diagramme ohne Zellbezug");
        return;
    };
    let cr = sers.first().and_then(|s| s.find("cat")).and_then(|c| c.find("f")).map(|f| f.all_text()).and_then(|t| parse_qualified_range(&t));
    let (r0, r1, c0, c1) = if let Some(cr) = cr {
        let r0 = vr[0].min(cr[0]).saturating_sub(1);
        let r1 = r1_max.max(cr[2]).saturating_sub(1);
        let c0 = if cr[1] < vr[1] { cr[1] } else { vr[1] }.saturating_sub(1);
        let c1 = c1_max.max(cr[3]).saturating_sub(1);
        (r0, r1, c0, c1)
    } else {
        (vr[0].saturating_sub(1), r1_max.saturating_sub(1), vr[1].saturating_sub(1), c1_max.saturating_sub(1))
    };
    if r1 < r0 || c1 < c0 || r1 >= MAX_ROWS || c1 >= MAX_COLS {
        push_note(&mut sheet.unsupported, "Diagramme ohne gültigen Zellbezug");
        return;
    }
    let title = root.child("chart").and_then(|ch| ch.child("title")).map(|t| t.all_text().trim().to_string()).unwrap_or_default();
    let x_title = root.find("catAx").and_then(|a| a.child("title")).map(|t| t.all_text().trim().to_string()).unwrap_or_default();
    let y_title = root.find("valAx").and_then(|a| a.child("title")).map(|t| t.all_text().trim().to_string()).unwrap_or_default();
    let show_legend = root.find("legend").is_some();
    let show_labels = chart_el.find("dLbls").is_some();
    let id = sheet.charts.iter().map(|c| c.id).max().unwrap_or(0) + 1;
    sheet.charts.push(Chart {
        id,
        kind: kind.into(),
        r0,
        c0,
        r1,
        c1,
        x,
        y,
        w,
        h,
        title,
        x_title,
        y_title,
        show_legend,
        show_labels,
    });
}

/// Liest Zeichnungen eines Blatts: Formen und Diagramme.
fn import_drawing(zip: &Zip, sheet_target: &str, sheet: &mut Sheet) -> Result<(), String> {
    let srels = ooxml::read_rels(zip, sheet_target);
    let Some(dpath) = ooxml::rel_of_kind(&srels, "drawing") else { return Ok(()) };
    let Ok(Some(dxml)) = zip.read_text(&dpath) else { return Ok(()) };
    let droot = ooxml::parse_xml(&dxml)?;
    let drels = ooxml::read_rels(zip, &dpath);
    for kind in ["twoCellAnchor", "oneCellAnchor", "absoluteAnchor"] {
        for a in droot.kids_named(kind) {
            let (x, y, w, h) = anchor_geom(sheet, a);
            if let Some(sp) = a.child("sp") {
                let prst = sp.find("prstGeom").and_then(|g| g.attr("prst")).unwrap_or("rect");
                let kind = match prst {
                    "rect" | "roundRect" => "rect",
                    "ellipse" | "oval" => "ellipse",
                    "line" | "straightConnector1" => "line",
                    "rightArrow" | "leftArrow" | "upArrow" | "downArrow" => "arrow",
                    _ => {
                        push_note(&mut sheet.unsupported, "Weitere Formen (nur Rechteck, Ellipse, Linie, Pfeil)");
                        continue;
                    }
                };
                let sp_pr = sp.child("spPr");
                let fill = match sp_pr {
                    Some(p) => {
                        if p.child("noFill").is_some() {
                            String::new()
                        } else {
                            p.child("solidFill").and_then(srgb_of).unwrap_or_default()
                        }
                    }
                    None => String::new(),
                };
                let line = sp_pr.and_then(|p| p.child("ln")).and_then(|l| l.child("solidFill")).and_then(srgb_of).unwrap_or_default();
                let id = sheet.shapes.iter().map(|s| s.id).max().unwrap_or(0) + 1;
                sheet.shapes.push(Shape { id, kind: kind.to_string(), x, y, w, h, fill, line });
            } else if let Some(gf) = a.child("graphicFrame") {
                let rid = gf.find("chart").and_then(|c| c.attr("id")).unwrap_or("");
                if let Some(target) = ooxml::rel_target(&drels, rid) {
                    import_chart(zip, &target, x, y, w, h, sheet);
                }
            } else if a.find("pic").is_some() {
                push_note(&mut sheet.unsupported, "Bilder");
            }
        }
    }
    Ok(())
}

/// Hinweise auf Inhalte, die der Import nicht übernimmt. Was jetzt übernommen
/// wird (Diagramme, bedingte Formatierungen, Formen), erscheint hier nicht.
pub fn import_hints(data: &[u8]) -> Vec<String> {
    let Ok(wb) = import_xlsx(data, "") else { return Vec::new() };
    let mut out: Vec<String> = Vec::new();
    for sh in &wb.sheets {
        for n in &sh.unsupported {
            if !out.contains(n) {
                out.push(n.clone());
            }
        }
    }
    out
}

/// Hinweise für den Export: Inhalte, die beim Import nicht übernommen wurden
/// und deshalb in der exportierten Datei fehlen.
pub fn export_notes(wb: &Workbook) -> Vec<String> {
    let mut out = Vec::new();
    for sh in &wb.sheets {
        for n in &sh.unsupported {
            let line = format!("Blatt „{}“: {} (beim Import nicht übernommen, daher nicht exportiert)", sh.name, n);
            if !out.contains(&line) {
                out.push(line);
            }
        }
    }
    out
}

pub fn import_xlsx(data: &[u8], name: &str) -> Result<Workbook, String> {
    let zip = Zip::open(data)?;
    let Some(xml) = zip.read_text("xl/workbook.xml")? else {
        return Err(MSG_NO_WORKBOOK.to_string());
    };
    let root = ooxml::parse_xml(&xml)?;
    let rels = ooxml::read_rels(&zip, "xl/workbook.xml");
    let shared = load_shared_strings(&zip);
    let theme = ooxml::Theme::load(&zip);
    let styles = Styles::load(&zip, &theme);
    let mut wb = Workbook::default();
    wb.name = ooxml::core_title(&zip).unwrap_or_else(|| crate::docx::title_from_name(name));
    wb.sheets.clear();
    // Druckbereiche: localSheetId -> Bereich (Blatt wird unten zugeordnet).
    let mut print_areas: HashMap<usize, [u32; 4]> = HashMap::new();
    if let Some(dns) = root.child("definedNames") {
        for d in dns.kids_named("definedName") {
            let name = d.attr("name").unwrap_or("");
            if name == "_xlnm.Print_Area" || name.eq_ignore_ascii_case("Print_Area") || name.ends_with("!Print_Area") {
                if let Some(idx) = d.attr("localSheetId").and_then(|v| v.parse::<usize>().ok()) {
                    let text = d.all_text();
                    let range_part = text.rsplit('!').next().unwrap_or(&text);
                    if let Some(range) = parse_range(range_part.trim()) {
                        if range[2] <= MAX_ROWS && range[3] <= MAX_COLS {
                            print_areas.insert(idx, range);
                        }
                    }
                }
            }
        }
    }
    let sheets_el = root.child("sheets").ok_or_else(|| "Die Arbeitsmappe enthält keine Blätter.".to_string())?;
    for s in sheets_el.kids_named("sheet") {
        let sname = s.attr("name").unwrap_or("Blatt").chars().take(31).collect::<String>();
        let rid = s.attr("id").unwrap_or("");
        let Some(target) = ooxml::rel_target(&rels, rid) else { continue };
        let Some(sxml) = zip.read_text(&target)? else { continue };
        let mut sheet = import_sheet(&sxml, &sname, &shared, &styles, &theme)?;
        sheet.hidden = s.attr("state") == Some("hidden");
        sheet.print_area = print_areas.get(&wb.sheets.len()).copied();
        import_drawing(&zip, &target, &mut sheet)?;
        if sxml.contains("<legacyDrawing") {
            push_note(&mut sheet.unsupported, "Kommentare");
        }
        wb.sheets.push(sheet);
    }
    if wb.sheets.is_empty() {
        return Err("Die Arbeitsmappe enthält keine lesbaren Blätter.".to_string());
    }
    wb.active = root
        .find("workbookView")
        .and_then(|v| v.attr("activeTab"))
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(0)
        .min(wb.sheets.len() - 1);
    // Aktives Blatt darf nicht ausgeblendet sein.
    if wb.sheets[wb.active].hidden {
        if let Some(i) = wb.sheets.iter().position(|s| !s.hidden) {
            wb.active = i;
        } else {
            wb.sheets.iter_mut().for_each(|s| s.hidden = false);
        }
    }
    wb.sanitize_loaded();
    Ok(wb)
}

// ---------------------------------------------------------------------------
// Export: Calc-Arbeitsmappe -> .xlsx
// ---------------------------------------------------------------------------

const XML_HEAD: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n";
const NS_MAIN: &str = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
const NS_REL: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const K_OFFICE_DOC: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument";
const K_WORKSHEET: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet";
const K_STYLES: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles";
const K_THEME: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/theme";
const K_SHARED: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/sharedStrings";
const K_CORE: &str = "http://schemas.openxmlformats.org/package/2006/relationships/metadata/core-properties";
const K_APP: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/extended-properties";

const CURRENCY_FMT_ID: u32 = 164;
const CURRENCY_FMT_CODE: &str = "#,##0.00 €";
const DATETIME_FMT_ID: u32 = 165;
const DATETIME_FMT_CODE: &str = "dd.mm.yyyy hh:mm";

fn hex6(c: &str) -> Option<String> {
    let v = c.trim().trim_start_matches('#');
    if v.len() == 6 && v.chars().all(|ch| ch.is_ascii_hexdigit()) {
        Some(v.to_ascii_uppercase())
    } else {
        None
    }
}

fn num_fmt_id(n: NumberFormat) -> u32 {
    match n {
        NumberFormat::General => 0,
        NumberFormat::Integer => 1,
        NumberFormat::Decimal2 => 2,
        NumberFormat::Percent => 10,
        NumberFormat::Currency => CURRENCY_FMT_ID,
        NumberFormat::Date => 14,
        NumberFormat::DateTime => DATETIME_FMT_ID,
        NumberFormat::Time => 20,
    }
}

fn trim_float(v: f32) -> String {
    let s = format!("{:.4}", v);
    let s = s.trim_end_matches('0').trim_end_matches('.').to_string();
    if s.is_empty() || s == "-" {
        "0".to_string()
    } else {
        s
    }
}

/// Sammelt Schriften, Füllungen, Rahmen und Zellformate und vergibt Indizes.
struct StyleTable {
    fonts: Vec<String>,
    fills: Vec<String>,
    borders: Vec<String>,
    xfs: Vec<String>,
    xf_keys: Vec<String>,
    font_map: std::collections::HashMap<String, usize>,
    fill_map: std::collections::HashMap<String, usize>,
    border_map: std::collections::HashMap<String, usize>,
    xf_map: std::collections::HashMap<String, usize>,
    need_currency: bool,
    need_datetime: bool,
}

impl StyleTable {
    fn new() -> Self {
        // Schrift 0 und Füllung 0/1 sind Pflichtteile jeder Arbeitsmappe.
        let mut t = StyleTable {
            fonts: vec!["<font><sz val=\"11\"/><name val=\"Calibri\"/></font>".to_string()],
            fills: vec![
                "<fill><patternFill patternType=\"none\"/></fill>".to_string(),
                "<fill><patternFill patternType=\"gray125\"/></fill>".to_string(),
            ],
            borders: vec!["<border><left/><right/><top/><bottom/><diagonal/></border>".to_string()],
            xfs: Vec::new(),
            xf_keys: Vec::new(),
            font_map: std::collections::HashMap::new(),
            fill_map: std::collections::HashMap::new(),
            border_map: std::collections::HashMap::new(),
            xf_map: std::collections::HashMap::new(),
            need_currency: false,
            need_datetime: false,
        };
        // Zellformat 0: alles Standard.
        let key = "0|0|0|0|||0";
        t.xfs.push("<xf numFmtId=\"0\" fontId=\"0\" fillId=\"0\" borderId=\"0\" xfId=\"0\"/>".to_string());
        t.xf_keys.push(key.to_string());
        t
    }

    fn font(&mut self, f: &CellFormat) -> usize {
        let mut xml = String::from("<font>");
        if f.bold {
            xml.push_str("<b/>");
        }
        if f.italic {
            xml.push_str("<i/>");
        }
        if f.underline {
            xml.push_str("<u/>");
        }
        if let Some(sz) = f.font_size {
            if sz > 1.0 {
                xml.push_str(&format!("<sz val=\"{}\"/>", trim_float(sz)));
            }
        }
        if let Some(c) = &f.color {
            if let Some(h) = hex6(c) {
                xml.push_str(&format!("<color rgb=\"FF{h}\"/>"));
            }
        }
        if let Some(n) = &f.font {
            xml.push_str(&format!("<name val=\"{}\"/>", ooxml::xesc(n)));
        }
        xml.push_str("</font>");
        if xml == "<font></font>" {
            return 0;
        }
        if let Some(i) = self.font_map.get(&xml) {
            return *i;
        }
        let i = self.fonts.len();
        self.fonts.push(xml.clone());
        self.font_map.insert(xml, i);
        i
    }

    fn fill(&mut self, c: &str) -> usize {
        let Some(h) = hex6(c) else { return 0 };
        let xml = format!("<fill><patternFill patternType=\"solid\"><fgColor rgb=\"FF{h}\"/><bgColor indexed=\"64\"/></patternFill></fill>");
        if let Some(i) = self.fill_map.get(&xml) {
            return *i;
        }
        let i = self.fills.len();
        self.fills.push(xml.clone());
        self.fill_map.insert(xml, i);
        i
    }

    fn border(&mut self, on: bool) -> usize {
        if !on {
            return 0;
        }
        let xml = "<border><left style=\"thin\"><color indexed=\"64\"/></left><right style=\"thin\"><color indexed=\"64\"/></right><top style=\"thin\"><color indexed=\"64\"/></top><bottom style=\"thin\"><color indexed=\"64\"/></bottom><diagonal/></border>".to_string();
        if let Some(i) = self.border_map.get(&xml) {
            return *i;
        }
        let i = self.borders.len();
        self.borders.push(xml.clone());
        self.border_map.insert(xml, i);
        i
    }

    /// Index des Zellformats für `f`.
    fn xf(&mut self, f: &CellFormat) -> usize {
        if f == &CellFormat::default() {
            return 0;
        }
        let num = num_fmt_id(f.number);
        if num == CURRENCY_FMT_ID {
            self.need_currency = true;
        }
        if num == DATETIME_FMT_ID {
            self.need_datetime = true;
        }
        let font = self.font(f);
        let fill = match &f.fill {
            Some(c) => self.fill(c),
            None => 0,
        };
        let border = self.border(f.border);
        let key = format!(
            "{num}|{font}|{fill}|{border}|{}|{}|{}",
            match f.align {
                HAlign::Left => "l",
                HAlign::Center => "c",
                HAlign::Right => "r",
                HAlign::General => "",
            },
            if f.wrap { "w" } else { "" },
            if f.border { "b" } else { "" }
        );
        if let Some(i) = self.xf_map.get(&key) {
            return *i;
        }
        let mut xml = format!("<xf numFmtId=\"{num}\" fontId=\"{font}\" fillId=\"{fill}\" borderId=\"{border}\" xfId=\"0\"");
        if num != 0 {
            xml.push_str(" applyNumberFormat=\"1\"");
        }
        if font != 0 {
            xml.push_str(" applyFont=\"1\"");
        }
        if fill != 0 {
            xml.push_str(" applyFill=\"1\"");
        }
        if border != 0 {
            xml.push_str(" applyBorder=\"1\"");
        }
        let h = match f.align {
            HAlign::Left => Some("left"),
            HAlign::Center => Some("center"),
            HAlign::Right => Some("right"),
            HAlign::General => None,
        };
        if h.is_some() || f.wrap {
            xml.push_str(" applyAlignment=\"1\"><alignment");
            if let Some(h) = h {
                xml.push_str(&format!(" horizontal=\"{h}\""));
            }
            if f.wrap {
                xml.push_str(" wrapText=\"1\"");
            }
            xml.push_str("/></xf>");
        } else {
            xml.push_str("/>");
        }
        let i = self.xfs.len();
        self.xfs.push(xml);
        self.xf_keys.push(key.clone());
        self.xf_map.insert(key, i);
        i
    }

    fn xml(&self) -> String {
        let mut s = format!("{XML_HEAD}<styleSheet xmlns=\"{NS_MAIN}\">");
        if self.need_currency || self.need_datetime {
            let mut parts = String::new();
            if self.need_currency {
                parts.push_str(&format!("<numFmt numFmtId=\"{CURRENCY_FMT_ID}\" formatCode=\"{}\"/>", ooxml::xesc(CURRENCY_FMT_CODE)));
            }
            if self.need_datetime {
                parts.push_str(&format!("<numFmt numFmtId=\"{DATETIME_FMT_ID}\" formatCode=\"{}\"/>", ooxml::xesc(DATETIME_FMT_CODE)));
            }
            s.push_str(&format!("<numFmts count=\"{}\" >{}</numFmts>", if self.need_currency && self.need_datetime { 2 } else { 1 }, parts));
            s = s.replace("\" >", "\">");
        }
        s.push_str(&format!("<fonts count=\"{}\">", self.fonts.len()));
        for f in &self.fonts {
            s.push_str(f);
        }
        s.push_str("</fonts>");
        s.push_str(&format!("<fills count=\"{}\">", self.fills.len()));
        for f in &self.fills {
            s.push_str(f);
        }
        s.push_str("</fills>");
        s.push_str(&format!("<borders count=\"{}\">", self.borders.len()));
        for b in &self.borders {
            s.push_str(b);
        }
        s.push_str("</borders><cellStyleXfs count=\"1\"><xf numFmtId=\"0\" fontId=\"0\" fillId=\"0\" borderId=\"0\"/></cellStyleXfs>");
        s.push_str(&format!("<cellXfs count=\"{}\">", self.xfs.len()));
        for x in &self.xfs {
            s.push_str(x);
        }
        s.push_str("</cellXfs><cellStyles count=\"1\"><cellStyle name=\"Normal\" xfId=\"0\" builtinId=\"0\"/></cellStyles><dxfs count=\"0\"/><tableStyles count=\"0\" defaultTableStyle=\"TableStyleMedium2\" defaultPivotStyle=\"PivotStyleLight16\"/></styleSheet>");
        s
    }
}

struct SharedStrings {
    list: Vec<String>,
    map: std::collections::HashMap<String, usize>,
    refs: usize,
}

impl SharedStrings {
    fn new() -> Self {
        Self { list: Vec::new(), map: std::collections::HashMap::new(), refs: 0 }
    }
    fn add(&mut self, text: &str) -> usize {
        self.refs += 1;
        if let Some(i) = self.map.get(text) {
            return *i;
        }
        let i = self.list.len();
        self.list.push(text.to_string());
        self.map.insert(text.to_string(), i);
        i
    }
    fn xml(&self) -> String {
        let mut s = format!("{XML_HEAD}<sst xmlns=\"{NS_MAIN}\" count=\"{}\" uniqueCount=\"{}\">", self.refs, self.list.len());
        for t in &self.list {
            s.push_str(&format!("<si><t xml:space=\"preserve\">{}</t></si>", ooxml::xesc(t)));
        }
        s.push_str("</sst>");
        s
    }
}

/// Blattname so kürzen, dass andere Programme ihn akzeptieren (max. 31 Zeichen,
/// keine eckigen Klammern, Doppelpunkt, Stern, Fragezeichen, Schrägstrich).
fn safe_sheet_name(name: &str, index: usize, used: &[String]) -> String {
    let mut base: String = name
        .chars()
        .map(|c| if matches!(c, '[' | ']' | ':' | '*' | '?' | '/' | '\\') { ' ' } else { c })
        .collect::<String>()
        .trim()
        .trim_matches('\'')
        .chars()
        .take(31)
        .collect();
    if base.is_empty() {
        base = format!("Blatt{}", index + 1);
    }
    let mut candidate = base.clone();
    let mut n = 2;
    while used.iter().any(|u| u.eq_ignore_ascii_case(&candidate)) {
        let suffix = format!("_{n}");
        let keep = 31usize.saturating_sub(suffix.len());
        candidate = format!("{}{}", base.chars().take(keep).collect::<String>(), suffix);
        n += 1;
    }
    candidate
}

/// Zahl aus dem Zelltext? Gibt die Schreibweise zurück, die wieder gelesen
/// werden kann (nur wenn sie verlustfrei ist).
fn numeric_text(input: &str) -> Option<String> {
    if input.is_empty() || input != input.trim() || !input.is_ascii() {
        return None;
    }
    let v: f64 = input.parse().ok()?;
    if !v.is_finite() {
        return None;
    }
    if input == format!("{v}") || input == v.to_string() {
        Some(input.to_string())
    } else if v.fract() == 0.0 && input.parse::<i64>().is_ok() {
        Some(input.to_string())
    } else {
        None
    }
}

fn cell_xml(r: u32, c: u32, cell: Option<&Cell>, styles: &mut StyleTable, strings: &mut SharedStrings, refs: &mut usize) -> String {
    let Some(cell) = cell else { return String::new() };
    let xf = styles.xf(&cell.format);
    let coord = format!("{}{}", column_letters(c), r);
    let input = cell.input.as_str();
    *refs += 1;
    if let Some(f) = input.strip_prefix('=') {
        if !f.trim().is_empty() {
            return format!("<c r=\"{coord}\" s=\"{xf}\"><f>{}</f></c>", ooxml::xesc(f));
        }
    }
    if input.is_empty() {
        return format!("<c r=\"{coord}\" s=\"{xf}\"/>");
    }
    if input == "WAHR" {
        return format!("<c r=\"{coord}\" s=\"{xf}\" t=\"b\"><v>1</v></c>");
    }
    if input == "FALSCH" {
        return format!("<c r=\"{coord}\" s=\"{xf}\" t=\"b\"><v>0</v></c>");
    }
    if let Some(num) = numeric_text(input) {
        return format!("<c r=\"{coord}\" s=\"{xf}\"><v>{num}</v></c>");
    }
    let idx = strings.add(input);
    format!("<c r=\"{coord}\" s=\"{xf}\" t=\"s\"><v>{idx}</v></c>")
}

fn range_ref(r: [u32; 4]) -> String {
    format!("{}{}:{}{}", column_letters(r[1].max(1)), r[0].max(1), column_letters(r[3].max(1)), r[2].max(1))
}

fn hex_rgb(v: &str) -> String {
    let t = v.trim().trim_start_matches('#');
    if t.len() == 6 && t.chars().all(|c| c.is_ascii_hexdigit()) {
        t.to_uppercase()
    } else {
        "000000".to_string()
    }
}

fn dxfs_xml(dxfs: &[Dxf]) -> String {
    if dxfs.is_empty() {
        return "<dxfs count=\"0\"/>".to_string();
    }
    let mut s = format!("<dxfs count=\"{}\">", dxfs.len());
    for d in dxfs {
        s.push_str("<dxf>");
        if d.bold || d.color.is_some() {
            s.push_str("<font>");
            if d.bold {
                s.push_str("<b/>");
            }
            if let Some(c) = &d.color {
                s.push_str(&format!("<color rgb=\"FF{}\"/>", hex_rgb(c)));
            }
            s.push_str("</font>");
        }
        if let Some(f) = &d.fill {
            s.push_str(&format!("<fill><patternFill><bgColor rgb=\"FF{}\"/></patternFill></fill>", hex_rgb(f)));
        }
        s.push_str("</dxf>");
    }
    s.push_str("</dxfs>");
    s
}

fn sheet_xml(sheet: &Sheet, styles: &mut StyleTable, strings: &mut SharedStrings, dxfs: &mut Vec<Dxf>, drawing: Option<&str>) -> String {
    // Verbundene Bereiche und Zellen für die Dimensionsangabe berücksichtigen.
    let mut max_r = 0u32;
    let mut max_c = 0u32;
    for &(r, c) in sheet.cells.keys() {
        if r > 0 && c > 0 {
            max_r = max_r.max(r);
            max_c = max_c.max(c);
        }
    }
    for m in &sheet.merges {
        max_r = max_r.max(m[2]);
        max_c = max_c.max(m[3]);
    }
    let dim = if max_r == 0 || max_c == 0 { "A1".to_string() } else { format!("A1:{}{}", column_letters(max_c.min(MAX_COLS)), max_r.min(MAX_ROWS)) };

    let mut s = format!("{XML_HEAD}<worksheet xmlns=\"{NS_MAIN}\" xmlns:r=\"{NS_REL}\">");
    s.push_str("<dimension ref=\"");
    s.push_str(&dim);
    s.push_str("\"/><sheetViews><sheetView workbookViewId=\"0\"/></sheetViews><sheetFormatPr defaultRowHeight=\"15\"/>");

    // Spaltenbreiten: Pixel zurück in Zeichenbreite (wie beim Import: px = Breite * 7 + 5).
    let mut cols: Vec<(u32, f32)> = sheet
        .col_widths
        .iter()
        .filter(|(c, w)| **c >= 1 && **c <= MAX_COLS && (**w - crate::calc::DEFAULT_COL_WIDTH).abs() > 0.5)
        .map(|(c, w)| (*c, ((*w - 5.0) / 7.0).clamp(0.5, 80.0)))
        .collect();
    cols.sort_by_key(|(c, _)| *c);
    if !cols.is_empty() {
        s.push_str("<cols>");
        let mut i = 0;
        while i < cols.len() {
            let (start, width) = cols[i];
            let mut end = start;
            let mut j = i + 1;
            while j < cols.len() && cols[j].0 == end + 1 && (cols[j].1 - width).abs() < 0.0001 {
                end = cols[j].0;
                j += 1;
            }
            let w = format!("{:.4}", width);
            let w = w.trim_end_matches('0').trim_end_matches('.');
            s.push_str(&format!("<col min=\"{start}\" max=\"{end}\" width=\"{w}\" customWidth=\"1\"/>"));
            i = j;
        }
        s.push_str("</cols>");
    }

    // Zellen zeilenweise (BTreeMap nach (Zeile, Spalte) sortiert), dazu
    // Zeilen mit eigener Höhe (Pixel -> Punkt).
    let mut heights: std::collections::BTreeMap<u32, f32> = sheet
        .row_heights
        .iter()
        .filter(|(r, h)| **r >= 1 && **r <= MAX_ROWS && (**h - crate::calc::DEFAULT_ROW_HEIGHT).abs() > 0.5)
        .map(|(r, h)| (*r, (*h * 0.75 * 100.0).round() / 100.0))
        .collect();
    let mut row_ids: std::collections::BTreeSet<u32> = sheet.cells.keys().filter(|(r, c)| *r >= 1 && *r <= MAX_ROWS && *c >= 1 && *c <= MAX_COLS).map(|(r, _)| *r).collect();
    row_ids.extend(heights.keys().copied());
    s.push_str("<sheetData>");
    let mut refs = 0usize;
    for r in row_ids {
        let ht = heights.remove(&r);
        match ht {
            Some(pt) => {
                let txt = format!("{:.2}", pt);
                let txt = txt.trim_end_matches('0').trim_end_matches('.').to_string();
                s.push_str(&format!("<row r=\"{r}\" ht=\"{txt}\" customHeight=\"1\">"));
            }
            None => s.push_str(&format!("<row r=\"{r}\">")),
        }
        for (&(rr, c), cell) in sheet.cells.range((r, 0)..=(r, MAX_COLS)) {
            if rr != r {
                continue;
            }
            let _ = rr;
            s.push_str(&cell_xml(r, c, Some(cell), styles, strings, &mut refs));
        }
        s.push_str("</row>");
    }
    s.push_str("</sheetData>");

    if !sheet.merges.is_empty() {
        let list: Vec<[u32; 4]> = sheet
            .merges
            .iter()
            .copied()
            .filter(|m| m[2] <= MAX_ROWS && m[3] <= MAX_COLS && m[0] >= 1 && m[1] >= 1)
            .collect();
        if !list.is_empty() {
            s.push_str(&format!("<mergeCells count=\"{}\">", list.len()));
            for m in &list {
                s.push_str(&format!("<mergeCell ref=\"{}:{}\"/>", format!("{}{}", column_letters(m[1]), m[0]), format!("{}{}", column_letters(m[3]), m[2])));
            }
            s.push_str("</mergeCells>");
        }
    }
    // Bedingte Formatierungen: Farbskalen, Text-Regeln und Zellwert-Regeln
    // (letztere mit differentiellem Format in styles.xml).
    let mut prio = 0u32;
    for c in &sheet.conditionals {
        if c.is_color_scale() {
            let cols: Vec<&String> = c.colors.iter().filter(|h| hex_rgb(h).len() == 6).take(3).collect();
            if cols.len() < 2 {
                continue;
            }
            prio += 1;
            let cfvo = if cols.len() >= 3 { "<cfvo type=\"min\"/><cfvo type=\"percentile\" val=\"50\"/><cfvo type=\"max\"/>" } else { "<cfvo type=\"min\"/><cfvo type=\"max\"/>" };
            let colors: String = cols.iter().map(|h| format!("<color rgb=\"FF{}\"/>", hex_rgb(h))).collect();
            s.push_str(&format!(
                "<conditionalFormatting sqref=\"{}\"><cfRule type=\"colorScale\" priority=\"{prio}\"><colorScale>{cfvo}{colors}</colorScale></cfRule></conditionalFormatting>",
                range_ref(c.range)
            ));
            continue;
        }
        if c.is_data_bar() {
            let hex = hex_rgb(&c.bar_color());
            if hex.len() != 6 {
                continue;
            }
            prio += 1;
            let (bmin, bmax) = c.bar_bounds();
            let num = |v: f64| {
                if v.fract().abs() < 1e-9 {
                    format!("{}", v as i64)
                } else {
                    format!("{v}")
                }
            };
            let cfvo = |b: Option<f64>, auto: &str| match b {
                Some(v) => format!("<cfvo type=\"num\" val=\"{}\"/>", num(v)),
                None => format!("<cfvo type=\"{auto}\"/>"),
            };
            s.push_str(&format!(
                "<conditionalFormatting sqref=\"{}\"><cfRule type=\"dataBar\" priority=\"{prio}\"><dataBar>{}{}<color rgb=\"FF{hex}\"/></dataBar></cfRule></conditionalFormatting>",
                range_ref(c.range),
                cfvo(bmin, "min"),
                cfvo(bmax, "max")
            ));
            continue;
        }
        if c.is_icon_set() {
            let th: Vec<String> = if c.formulas.len() == 3 { c.formulas.clone() } else { vec!["0".into(), "33".into(), "67".into()] };
            prio += 1;
            let cfvo: String = th.iter().map(|v| format!("<cfvo type=\"percent\" val=\"{}\"/>", ooxml::xesc(v.trim()))).collect();
            s.push_str(&format!(
                "<conditionalFormatting sqref=\"{}\"><cfRule type=\"iconSet\" priority=\"{prio}\"><iconSet iconSet=\"3TrafficLights1\">{cfvo}</iconSet></cfRule></conditionalFormatting>",
                range_ref(c.range)
            ));
            continue;
        }
        if c.fill.is_none() && c.color.is_none() && !c.bold {
            continue;
        }
        let dxf = Dxf { fill: c.fill.clone(), color: c.color.clone(), bold: c.bold };
        let id = match dxfs.iter().position(|d| *d == dxf) {
            Some(i) => i,
            None => {
                dxfs.push(dxf);
                dxfs.len() - 1
            }
        };
        prio += 1;
        if c.is_text_rule() {
            // Text-Regel: Excel erwartet den Suchtext als Attribut und eine
            // Formel, die im linken oberen Zell eine SEARCH-Funktion ausführt.
            let text = c.formulas.first().cloned().unwrap_or_default();
            let first_cell = format!("{}{}", column_letters(c.range[1]), c.range[0]);
            let formula = format!("NOT(ISERROR(SEARCH(\"{}\",{})))", text.replace('"', "\"\""), first_cell);
            s.push_str(&format!(
                "<conditionalFormatting sqref=\"{}\"><cfRule type=\"containsText\" dxfId=\"{id}\" priority=\"{prio}\" operator=\"containsText\" text=\"{}\"><formula>{}</formula></cfRule></conditionalFormatting>",
                range_ref(c.range),
                ooxml::xesc(&text),
                ooxml::xesc(&formula)
            ));
            continue;
        }
        if c.is_expression() {
            let formula = c.formulas.first().map(|f| f.trim().trim_start_matches('=')).unwrap_or("");
            if formula.is_empty() {
                continue;
            }
            s.push_str(&format!(
                "<conditionalFormatting sqref=\"{}\"><cfRule type=\"expression\" dxfId=\"{id}\" priority=\"{prio}\"><formula>{}</formula></cfRule></conditionalFormatting>",
                range_ref(c.range),
                ooxml::xesc(formula)
            ));
            continue;
        }
        let forms: String = c.formulas.iter().map(|f| format!("<formula>{}</formula>", ooxml::xesc(f))).collect();
        s.push_str(&format!(
            "<conditionalFormatting sqref=\"{}\"><cfRule type=\"cellIs\" dxfId=\"{id}\" priority=\"{prio}\" operator=\"{}\">{forms}</cfRule></conditionalFormatting>",
            range_ref(c.range),
            c.operator()
        ));
    }
    // Datenüberprüfungen: echte dataValidation-Einträge mit Formeln, Texten und Fehlerstil.
    let dvs: Vec<&crate::calc::DataValidation> = sheet.validations.iter().filter(|v| v.range[0] >= 1 && v.range[1] >= 1 && v.range[2] <= MAX_ROWS && v.range[3] <= MAX_COLS).collect();
    if !dvs.is_empty() {
        s.push_str(&format!("<dataValidations count=\"{}\">", dvs.len()));
        for v in dvs {
            let ty = match v.kind.as_str() {
                "list" => "list",
                "whole" => "whole",
                "decimal" => "decimal",
                "textLength" => "textLength",
                "date" => "date",
                "custom" => "custom",
                _ => continue,
            };
            let f1 = if v.kind == "list" {
                let t = v.formula1.trim();
                if t.starts_with('"') {
                    t.to_string()
                } else if let Some(r) = crate::calc::parse_range_text(t) {
                    range_ref(r)
                } else {
                    let vals = crate::calc::dv_list_input_text(t);
                    format!("\"{}\"", vals.replace(';', ","))
                }
            } else if v.kind == "custom" {
                v.formula1.trim().trim_start_matches('=').to_string()
            } else {
                v.formula1.trim().to_string()
            };
            let style = match v.error_style.as_str() {
                "warning" => "warning",
                "information" => "information",
                _ => "stop",
            };
            let show_input = !v.prompt_title.is_empty() || !v.prompt.is_empty();
            s.push_str(&format!(
                "<dataValidation type=\"{ty}\" errorStyle=\"{style}\" allowBlank=\"1\" showDropDown=\"{dd}\" showErrorMessage=\"{se}\" showInputMessage=\"{si}\"",
                dd = if v.show_dropdown { "0" } else { "1" },
                se = if v.show_error { "1" } else { "0" },
                si = if show_input { "1" } else { "0" },
            ));
            if !v.error_title.is_empty() {
                s.push_str(&format!(" errorTitle=\"{}\"", ooxml::xesc(&v.error_title)));
            }
            if !v.error.is_empty() {
                s.push_str(&format!(" error=\"{}\"", ooxml::xesc(&v.error)));
            }
            if !v.prompt_title.is_empty() {
                s.push_str(&format!(" promptTitle=\"{}\"", ooxml::xesc(&v.prompt_title)));
            }
            if !v.prompt.is_empty() {
                s.push_str(&format!(" prompt=\"{}\"", ooxml::xesc(&v.prompt)));
            }
            if matches!(v.kind.as_str(), "whole" | "decimal" | "textLength" | "date") {
                let op = match v.operator.as_str() {
                    "greaterThan" | "greaterThanOrEqual" | "lessThan" | "lessThanOrEqual" | "equal" | "notEqual" | "notBetween" => v.operator.as_str(),
                    _ => "between",
                };
                s.push_str(&format!(" operator=\"{op}\""));
            }
            s.push_str(&format!(" sqref=\"{}\">", range_ref(v.range)));
            s.push_str(&format!("<formula1>{}</formula1>", ooxml::xesc(&f1)));
            if matches!(v.kind.as_str(), "whole" | "decimal" | "textLength" | "date") && !v.formula2.trim().is_empty() {
                s.push_str(&format!("<formula2>{}</formula2>", ooxml::xesc(v.formula2.trim())));
            }
            s.push_str("</dataValidation>");
        }
        s.push_str("</dataValidations>");
    }
    if let Some(rid) = drawing {
        s.push_str(&format!("<drawing r:id=\"{rid}\"/>"));
    }
    s.push_str("<pageMargins left=\"0.7\" right=\"0.7\" top=\"0.75\" bottom=\"0.75\" header=\"0.3\" footer=\"0.3\"/>");
    if let Some(p) = &sheet.pivot {
        s.push_str(&format!(
            "<extLst><ext uri=\"{{B1C2D3E4-0000-4000-8000-000000000009}}\"><pivot xmlns=\"urn:strudeloffice:pivot\" sourceSheet=\"{}\" r0=\"{}\" c0=\"{}\" r1=\"{}\" c1=\"{}\" rowField=\"{}\" colField=\"{}\" valField=\"{}\" agg=\"{}\"/></ext></extLst>",
            ooxml::xesc(&p.source_sheet), p.r0, p.c0, p.r1, p.c1,
            ooxml::xesc(&p.row_field), ooxml::xesc(&p.col_field), ooxml::xesc(&p.val_field), ooxml::xesc(&p.agg)
        ));
    }
    s.push_str("</worksheet>");
    s
}

// ---------------------------------------------------------------------------
// Export: Zeichnungen (Formen, Diagramme)
// ---------------------------------------------------------------------------

const NS_XDR: &str = "http://schemas.openxmlformats.org/drawingml/2006/spreadsheetDrawing";
const NS_A: &str = "http://schemas.openxmlformats.org/drawingml/2006/main";
const NS_C: &str = "http://schemas.openxmlformats.org/drawingml/2006/chart";
const K_DRAWING: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/drawing";
const K_CHART: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/chart";
const NS_PKG_REL: &str = "http://schemas.openxmlformats.org/package/2006/relationships";

/// Blattposition (Pixel) -> Anker aus Spalte/Zeile (0-basiert) und Versatz in EMU.
fn anchor_from(sheet: &Sheet, x: f32, y: f32) -> (u32, i64, u32, i64) {
    let mut rem = x.max(0.0) as f64;
    let mut col = 1u32;
    while col < MAX_COLS && rem >= sheet.column_width(col) as f64 {
        rem -= sheet.column_width(col) as f64;
        col += 1;
    }
    let mut remy = y.max(0.0) as f64;
    let mut row = 1u32;
    while row < MAX_ROWS && remy >= sheet.row_height(row) as f64 {
        remy -= sheet.row_height(row) as f64;
        row += 1;
    }
    (col - 1, (rem * 9525.0).round() as i64, row - 1, (remy * 9525.0).round() as i64)
}

fn from_xml(sheet: &Sheet, x: f32, y: f32, cx: i64, cy: i64) -> String {
    let (col, col_off, row, row_off) = anchor_from(sheet, x, y);
    format!(
        "<xdr:from><xdr:col>{col}</xdr:col><xdr:colOff>{col_off}</xdr:colOff><xdr:row>{row}</xdr:row><xdr:rowOff>{row_off}</xdr:rowOff></xdr:from><xdr:ext cx=\"{cx}\" cy=\"{cy}\"/>"
    )
}

fn shape_anchor_xml(sh: &Shape, sheet: &Sheet, id: u32) -> String {
    let cx = ((sh.w.max(8.0) as f64) * 9525.0).round() as i64;
    let cy = ((sh.h.max(8.0) as f64) * 9525.0).round() as i64;
    let prst = match sh.kind.as_str() {
        "ellipse" => "ellipse",
        "line" => "line",
        "arrow" => "rightArrow",
        _ => "rect",
    };
    let fill = match sh.kind.as_str() {
        "line" | "arrow" => String::new(),
        _ => sh.fill.clone(),
    };
    let fill_xml = if fill.trim().is_empty() {
        "<a:noFill/>".to_string()
    } else {
        format!("<a:solidFill><a:srgbClr val=\"{}\"/></a:solidFill>", hex_rgb(&fill))
    };
    let ln_xml = if sh.line.trim().is_empty() {
        "<a:ln><a:noFill/></a:ln>".to_string()
    } else {
        format!("<a:ln w=\"19050\"><a:solidFill><a:srgbClr val=\"{}\"/></a:solidFill></a:ln>", hex_rgb(&sh.line))
    };
    format!(
        "<xdr:oneCellAnchor>{}<xdr:sp macro=\"\" textlink=\"\"><xdr:nvSpPr><xdr:cNvPr id=\"{id}\" name=\"Form {id}\"/><xdr:cNvSpPr/></xdr:nvSpPr><xdr:spPr><a:xfrm><a:off x=\"0\" y=\"0\"/><a:ext cx=\"{cx}\" cy=\"{cy}\"/></a:xfrm><a:prstGeom prst=\"{prst}\"><a:avLst/></a:prstGeom>{fill_xml}{ln_xml}</xdr:spPr></xdr:sp><xdr:clientData/></xdr:oneCellAnchor>",
        from_xml(sheet, sh.x, sh.y, cx, cy)
    )
}

fn chart_anchor_xml(ch: &Chart, sheet: &Sheet, id: u32, rel: u32) -> String {
    let cx = ((ch.w.max(40.0) as f64) * 9525.0).round() as i64;
    let cy = ((ch.h.max(40.0) as f64) * 9525.0).round() as i64;
    format!(
        "<xdr:oneCellAnchor>{}<xdr:graphicFrame macro=\"\"><xdr:nvGraphicFramePr><xdr:cNvPr id=\"{id}\" name=\"Diagramm {id}\"/><xdr:cNvGraphicFramePr/></xdr:nvGraphicFramePr><xdr:xfrm><a:off x=\"0\" y=\"0\"/><a:ext cx=\"0\" cy=\"0\"/></xdr:xfrm><a:graphic><a:graphicData uri=\"{NS_C}\"><c:chart xmlns:c=\"{NS_C}\" xmlns:r=\"{NS_REL}\" r:id=\"rId{rel}\"/></a:graphicData></a:graphic></xdr:graphicFrame><xdr:clientData/></xdr:oneCellAnchor>",
        from_xml(sheet, ch.x, ch.y, cx, cy)
    )
}

fn sheet_range_ref(name: &str, r1: u32, c1: u32, r2: u32, c2: u32) -> String {
    format!("'{}'!${}${}:${}${}", name.replace('\'', "''"), column_letters(c1), r1, column_letters(c2), r2)
}

fn chart_title_xml(text: &str) -> String {
    if text.trim().is_empty() {
        String::new()
    } else {
        format!(
            "<c:tx><c:rich><a:bodyPr/><a:lstStyle/><a:p><a:r><a:t>{}</a:t></a:r></a:p></c:rich></c:tx><c:overlay val=\"0\"/>",
            ooxml::xesc(text.trim())
        )
    }
}

/// Diagramm als eigenständiger Diagrammteil (Säulen, Linien oder Kreis), mit
/// Zellbezügen auf das Blatt, optionalen Achsentiteln, Legende und Datenbeschriftungen.
fn chart_xml(sheet_name: &str, c: &Chart) -> String {
    // Modell: Daten liegen in Zeilen r0+1..=r1+1 und Spalten c0+1..=c1+1.
    let r0 = c.r0 + 1;
    let r1 = c.r1.max(c.r0) + 1;
    let c0 = c.c0 + 1;
    let c1 = c.c1.max(c.c0) + 1;
    let single = c1 == c0;
    let first_val = if single { c0 } else { c0 + 1 };
    let kind = match c.kind.as_str() {
        "line" => "line",
        "pie" => "pie",
        _ => "bar",
    };
    let last_val = if kind == "pie" { first_val } else { c1 };
    let mut sers = String::new();
    let mut idx = 0u32;
    for vc in first_val..=last_val {
        let val_ref = sheet_range_ref(sheet_name, r0, vc, r1, vc);
        let cat_xml = if single {
            let mut pts = String::new();
            for (i, r) in (r0..=r1).enumerate() {
                pts.push_str(&format!("<c:pt idx=\"{i}\"><c:v>{r}</c:v></c:pt>"));
            }
            format!("<c:cat><c:strLit><c:ptCount val=\"{}\"/>{pts}</c:strLit></c:cat>", r1 - r0 + 1)
        } else {
            let cr = sheet_range_ref(sheet_name, r0, c0, r1, c0);
            format!("<c:cat><c:strRef><c:f>{}</c:f></c:strRef></c:cat>", ooxml::xesc(&cr))
        };
        let dlbls = if c.show_labels { "<c:dLbls><c:showVal val=\"1\"/></c:dLbls>" } else { "" };
        sers.push_str(&format!(
            "<c:ser><c:idx val=\"{idx}\"/><c:order val=\"{idx}\"/><c:tx><c:v>{}</c:v></c:tx>{dlbls}{cat_xml}<c:val><c:numRef><c:f>{}</c:f></c:numRef></c:val></c:ser>",
            ooxml::xesc(&column_letters(vc)),
            ooxml::xesc(&val_ref)
        ));
        idx += 1;
    }
    let title = if c.title.trim().is_empty() {
        String::new()
    } else {
        format!("<c:title>{}</c:title>", chart_title_xml(&c.title))
    };
    let plot = match kind {
        "line" => format!(
            "<c:lineChart><c:grouping val=\"standard\"/><c:varyColors val=\"0\"/>{sers}<c:marker val=\"1\"/><c:axId val=\"100\"/><c:axId val=\"200\"/></c:lineChart>"
        ),
        "pie" => format!("<c:pieChart><c:varyColors val=\"1\"/>{sers}</c:pieChart>"),
        _ => format!(
            "<c:barChart><c:barDir val=\"col\"/><c:grouping val=\"clustered\"/><c:varyColors val=\"0\"/>{sers}<c:axId val=\"100\"/><c:axId val=\"200\"/></c:barChart>"
        ),
    };
    let axes = if kind == "pie" {
        String::new()
    } else {
        let xt = if c.x_title.trim().is_empty() { String::new() } else { format!("<c:title>{}</c:title>", chart_title_xml(&c.x_title)) };
        let yt = if c.y_title.trim().is_empty() { String::new() } else { format!("<c:title>{}</c:title>", chart_title_xml(&c.y_title)) };
        format!(
            "<c:catAx><c:axId val=\"100\"/><c:scaling><c:orientation val=\"minMax\"/></c:scaling><c:delete val=\"0\"/><c:axPos val=\"b\"/>{xt}<c:crossAx val=\"200\"/></c:catAx><c:valAx><c:axId val=\"200\"/><c:scaling><c:orientation val=\"minMax\"/></c:scaling><c:delete val=\"0\"/><c:axPos val=\"l\"/>{yt}<c:crossAx val=\"100\"/></c:valAx>"
        )
    };
    let legend = if c.show_legend { "<c:legend><c:legendPos val=\"b\"/><c:overlay val=\"0\"/></c:legend>" } else { "" };
    format!(
        "{XML_HEAD}<c:chartSpace xmlns:c=\"{NS_C}\" xmlns:a=\"{NS_A}\" xmlns:r=\"{NS_REL}\"><c:chart>{title}<c:plotArea><c:layout/>{plot}{axes}</c:plotArea>{legend}</c:chart></c:chartSpace>"
    )
}

/// Schreibt eine Calc-Arbeitsmappe als .xlsx: alle Blätter, Werte, Formeln
/// (als Formeln), Zahlen- und Datumsformate, Rahmen, Füllfarben, Schrift,
/// Ausrichtung, Spaltenbreiten, verbundene Zellen und Druckbereich.
/// Nicht geschrieben werden gezeichnete Formen, Zeilenhöhen, Bilder und
/// Diagramme (die das Modell nicht kennt bzw. die der Import weglässt).
pub fn export_xlsx(wb: &Workbook) -> Vec<u8> {
    let mut styles = StyleTable::new();
    let mut strings = SharedStrings::new();
    let mut used_names: Vec<String> = Vec::new();
    let mut names: Vec<String> = Vec::new();
    for (i, sh) in wb.sheets.iter().enumerate() {
        let n = safe_sheet_name(&sh.name, i, &used_names);
        used_names.push(n.clone());
        names.push(n);
    }
    if names.is_empty() {
        names.push("Blatt1".to_string());
    }
    let sheet_count = names.len();

    let mut dxfs: Vec<Dxf> = Vec::new();
    let mut extra_parts: Vec<(String, String)> = Vec::new();
    let mut sheet_rels_parts: Vec<(usize, String)> = Vec::new();
    let mut extra_overrides = String::new();
    let mut drawing_rids: Vec<Option<String>> = Vec::new();
    let mut drawing_no = 0u32;
    let mut chart_no = 0u32;
    for i in 0..sheet_count {
        let Some(sh) = wb.sheets.get(i) else {
            drawing_rids.push(None);
            continue;
        };
        if sh.shapes.is_empty() && sh.charts.is_empty() {
            drawing_rids.push(None);
            continue;
        }
        drawing_no += 1;
        let dno = drawing_no;
        let mut anchors = String::new();
        let mut drels = String::new();
        let mut rel_id = 0u32;
        let mut obj_id = 1u32;
        for shp in &sh.shapes {
            anchors.push_str(&shape_anchor_xml(shp, sh, obj_id));
            obj_id += 1;
        }
        for ch in &sh.charts {
            chart_no += 1;
            rel_id += 1;
            extra_parts.push((format!("xl/charts/chart{chart_no}.xml"), chart_xml(&names[i], ch)));
            drels.push_str(&format!(
                "<Relationship Id=\"rId{rel_id}\" Type=\"{K_CHART}\" Target=\"../charts/chart{chart_no}.xml\"/>"
            ));
            extra_overrides.push_str(&format!(
                "<Override PartName=\"/xl/charts/chart{chart_no}.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.drawingml.chart+xml\"/>"
            ));
            anchors.push_str(&chart_anchor_xml(ch, sh, obj_id, rel_id));
            obj_id += 1;
        }
        let dxml = format!("{XML_HEAD}<xdr:wsDr xmlns:xdr=\"{NS_XDR}\" xmlns:a=\"{NS_A}\">{anchors}</xdr:wsDr>");
        extra_parts.push((format!("xl/drawings/drawing{dno}.xml"), dxml));
        if !drels.is_empty() {
            extra_parts.push((
                format!("xl/drawings/_rels/drawing{dno}.xml.rels"),
                format!("{XML_HEAD}<Relationships xmlns=\"{NS_PKG_REL}\">{drels}</Relationships>"),
            ));
        }
        extra_overrides.push_str(&format!(
            "<Override PartName=\"/xl/drawings/drawing{dno}.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.drawing+xml\"/>"
        ));
        sheet_rels_parts.push((
            i + 1,
            format!("{XML_HEAD}<Relationships xmlns=\"{NS_PKG_REL}\"><Relationship Id=\"rId1\" Type=\"{K_DRAWING}\" Target=\"../drawings/drawing{dno}.xml\"/></Relationships>"),
        ));
        drawing_rids.push(Some("rId1".to_string()));
    }

    let mut sheet_parts: Vec<String> = Vec::new();
    for i in 0..sheet_count {
        // Fehlende Blätter (leere Arbeitsmappe) werden als leeres Blatt geschrieben.
        let rid = drawing_rids[i].as_deref();
        match wb.sheets.get(i) {
            Some(sh) => sheet_parts.push(sheet_xml(sh, &mut styles, &mut strings, &mut dxfs, rid)),
            None => sheet_parts.push(sheet_xml(&Sheet::new(&names[i]), &mut styles, &mut strings, &mut dxfs, rid)),
        }
    }

    // workbook.xml
    let mut wb_xml = format!("{XML_HEAD}<workbook xmlns=\"{NS_MAIN}\" xmlns:r=\"{NS_REL}\"><workbookPr/><bookViews><workbookView activeTab=\"{}\"/></bookViews><sheets>", wb.active.min(sheet_count - 1));
    for (i, n) in names.iter().enumerate() {
        let hidden = wb.sheets.get(i).map(|s| s.hidden).unwrap_or(false);
        wb_xml.push_str(&format!(
            "<sheet name=\"{}\" sheetId=\"{}\" r:id=\"rId{}\"{}/>",
            ooxml::xesc(n),
            i + 1,
            i + 1,
            if hidden { " state=\"hidden\"" } else { "" }
        ));
    }
    wb_xml.push_str("</sheets>");
    // Druckbereiche als benannte Bereiche ("_xlnm.Print_Area").
    let mut defs = String::new();
    for (i, sh) in wb.sheets.iter().enumerate() {
        if i >= sheet_count {
            break;
        }
        if let Some(a) = sh.print_area {
            let (r1, c1, r2, c2) = (a[0].max(1), a[1].max(1), a[2].min(MAX_ROWS).max(a[0].max(1)), a[3].min(MAX_COLS).max(a[1].max(1)));
            let quoted = names[i].replace('\'', "''");
            defs.push_str(&format!(
                "<definedName name=\"_xlnm.Print_Area\" localSheetId=\"{i}\">'{}'!${}${}:${}${}</definedName>",
                ooxml::xesc(&quoted),
                column_letters(c1),
                r1,
                column_letters(c2),
                r2
            ));
        }
    }
    if !defs.is_empty() {
        wb_xml.push_str(&format!("<definedNames>{defs}</definedNames>"));
    }
    wb_xml.push_str("<calcPr calcId=\"191029\" fullCalcOnLoad=\"1\"/></workbook>");

    // Beziehungen der Arbeitsmappe: Blätter, Formate, Thema, Zeichenketten.
    let mut wb_rels = format!("{XML_HEAD}<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">");
    for i in 0..sheet_count {
        wb_rels.push_str(&format!("<Relationship Id=\"rId{}\" Type=\"{K_WORKSHEET}\" Target=\"worksheets/sheet{}.xml\"/>", i + 1, i + 1));
    }
    let styles_rid = sheet_count + 1;
    let theme_rid = sheet_count + 2;
    let shared_rid = sheet_count + 3;
    wb_rels.push_str(&format!("<Relationship Id=\"rId{styles_rid}\" Type=\"{K_STYLES}\" Target=\"styles.xml\"/>"));
    wb_rels.push_str(&format!("<Relationship Id=\"rId{theme_rid}\" Type=\"{K_THEME}\" Target=\"theme/theme1.xml\"/>"));
    wb_rels.push_str(&format!("<Relationship Id=\"rId{shared_rid}\" Type=\"{K_SHARED}\" Target=\"sharedStrings.xml\"/>"));
    wb_rels.push_str("</Relationships>");

    let mut overrides = String::new();
    for i in 0..sheet_count {
        overrides.push_str(&format!(
            "<Override PartName=\"/xl/worksheets/sheet{}.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml\"/>",
            i + 1
        ));
    }
    let content_types = format!(
        r#"{XML_HEAD}<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/>{overrides}{extra_overrides}<Override PartName="/xl/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.styles+xml"/><Override PartName="/xl/sharedStrings.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sharedStrings+xml"/><Override PartName="/xl/theme/theme1.xml" ContentType="application/vnd.openxmlformats-officedocument.theme+xml"/><Override PartName="/docProps/core.xml" ContentType="application/vnd.openxmlformats-package.core-properties+xml"/><Override PartName="/docProps/app.xml" ContentType="application/vnd.openxmlformats-officedocument.extended-properties+xml"/></Types>"#
    );
    let root_rels = format!(
        r#"{XML_HEAD}<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="{K_OFFICE_DOC}" Target="xl/workbook.xml"/><Relationship Id="rId2" Type="{K_CORE}" Target="docProps/core.xml"/><Relationship Id="rId3" Type="{K_APP}" Target="docProps/app.xml"/></Relationships>"#
    );

    let mut zip = ooxml::ZipWriter::new();
    zip.add_text("[Content_Types].xml", &content_types);
    zip.add_text("_rels/.rels", &root_rels);
    zip.add_text("docProps/core.xml", &ooxml::core_xml(&wb.name));
    zip.add_text("docProps/app.xml", &ooxml::app_xml());
    zip.add_text("xl/workbook.xml", &wb_xml);
    zip.add_text("xl/_rels/workbook.xml.rels", &wb_rels);
    for (i, part) in sheet_parts.iter().enumerate() {
        zip.add_text(&format!("xl/worksheets/sheet{}.xml", i + 1), part);
    }
    for (path, xml) in &extra_parts {
        zip.add_text(path, xml);
    }
    for (n, xml) in &sheet_rels_parts {
        zip.add_text(&format!("xl/worksheets/_rels/sheet{n}.xml.rels"), xml);
    }
    let styles_xml_text = styles.xml().replace("<dxfs count=\"0\"/>", &dxfs_xml(&dxfs));
    zip.add_text("xl/styles.xml", &styles_xml_text);
    zip.add_text("xl/sharedStrings.xml", &strings.xml());
    zip.add_text("xl/theme/theme1.xml", &ooxml::theme_xml());
    zip.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    const BASIS: &[u8] = include_bytes!("../../../testdata/import-basis.xlsx");

    #[test]
    fn imports_sheets_values_formats_formulas_borders_fills_widths_and_merges() {
        let wb = import_xlsx(BASIS, "import-basis.xlsx").unwrap();
        assert_eq!(wb.name, "import-basis");
        assert_eq!(wb.sheets.len(), 2);
        assert_eq!(wb.sheets[0].name, "Umsatz");
        assert_eq!(wb.sheets[1].name, "Notizen");
        let sh = &wb.sheets[0];
        // Verbundene Zelle A1:D1
        assert_eq!(sh.merges, vec![[1, 1, 1, 4]]);
        assert_eq!(sh.merge_at(1, 1), Some([1, 1, 1, 4]));
        assert!(sh.merge_covers(1, 3));
        // Titelzelle: Text, fett, weiß, Füllung, zentriert
        let a1 = sh.cells.get(&(1, 1)).unwrap();
        assert_eq!(a1.input, "Umsatzübersicht");
        assert!(a1.format.bold);
        assert_eq!(a1.format.color.as_deref(), Some("#ffffff"));
        assert_eq!(a1.format.fill.as_deref(), Some("#2b579a"));
        assert_eq!(a1.format.align, HAlign::Center);
        // Kopfzeile: fett, Füllung, Rahmen, Text
        let b2 = sh.cells.get(&(2, 2)).unwrap();
        assert_eq!(b2.input, "Umsatz");
        assert!(b2.format.bold);
        assert_eq!(b2.format.fill.as_deref(), Some("#dbe5f4"));
        assert!(b2.format.border);
        // Datum: Seriennummer + Datumsformat
        let a3 = sh.cells.get(&(3, 1)).unwrap();
        assert_eq!(a3.input, "45672");
        assert_eq!(a3.format.number, NumberFormat::Date);
        assert_eq!(crate::calc::format_number(45672.0, NumberFormat::Date), "15.01.2025");
        // Zahlen mit Währung und Prozent
        let c3 = sh.cells.get(&(3, 3)).unwrap();
        assert_eq!(c3.input, "8100");
        assert_eq!(c3.format.number, NumberFormat::Currency);
        // Formeln bleiben Formeln
        let d3 = sh.cells.get(&(3, 4)).unwrap();
        assert_eq!(d3.input, "=B3/C3");
        assert_eq!(d3.format.number, NumberFormat::Percent);
        assert_eq!(sh.input(6, 2), "=SUM(B3:B5)");
        assert_eq!(sh.format(6, 2).number, NumberFormat::Currency);
        assert_eq!(sh.input(6, 4), "=AVERAGE(D3:D5)");
        // Die Formeln werden vom Rechenwerk ausgewertet
        let mut engine = crate::calc::Engine::new();
        let v = engine.cell_value(&wb, 0, 6, 2).unwrap();
        assert_eq!(v, crate::calc::Value::Number(46320.5), "Summe falsch: {v:?}");
        // Rahmen nur dort, wo sie gesetzt sind
        assert!(sh.format(4, 2).border);
        assert!(!sh.format(8, 1).border);
        // Kursive rote Notiz
        let a8 = sh.cells.get(&(8, 1)).unwrap();
        assert!(a8.format.italic);
        assert_eq!(a8.format.color.as_deref(), Some("#c00000"));
        // Spaltenbreiten
        assert_eq!(sh.column_width(1), 159.0); // 22 * 7 + 5
        assert_eq!(sh.column_width(2), 117.0); // 16 * 7 + 5
        assert_eq!(sh.column_width(3), crate::calc::DEFAULT_COL_WIDTH);
        // Zweites Blatt
        assert_eq!(wb.sheets[1].cells.get(&(2, 2)).unwrap().input, "bestanden");
        assert_eq!(wb.sheets[1].cells.get(&(3, 2)).unwrap().input, "7");
        // Speichern und neu laden
        let json = wb.to_json();
        let back = Workbook::from_json(&json).unwrap();
        assert_eq!(back.sheets[0].merges, vec![[1, 1, 1, 4]]);
        assert_eq!(back.sheets[0].input(6, 2), "=SUM(B3:B5)");
        assert_eq!(back.sheets[0].format(3, 1).number, NumberFormat::Date);
    }

    #[test]
    fn typical_five_thousand_cells_import() {
        let data = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../testdata/typisch-5000-zellen.xlsx")).unwrap();
        let wb = import_xlsx(&data, "typisch-5000-zellen.xlsx").unwrap();
        assert_eq!(wb.sheets.len(), 2);
        let sh = &wb.sheets[0];
        let filled = sh.cells.values().filter(|c| !c.input.is_empty()).count();
        assert_eq!(filled, 5009, "befüllte Zellen: {filled}");
        assert_eq!(sh.input(3, 2), "Nord");
        assert_eq!(sh.input(3, 6), "=D3*E3");
        assert_eq!(sh.format(3, 1).number, NumberFormat::Date);
        assert_eq!(sh.format(3, 6).number, NumberFormat::Currency);
        let mut engine = crate::calc::Engine::new();
        let v = engine.cell_value(&wb, 0, 3, 6).unwrap();
        assert!(matches!(v, crate::calc::Value::Number(n) if n > 0.0), "Umsatz: {v:?}");
        // Blatt 2 verweist auf Blatt 1 – der Rechner kennt keine Blattbezüge, die Formel bleibt aber erhalten.
        assert_eq!(wb.sheets[1].input(1, 2), "=SUM(Daten!F3:F627)");
    }

    #[test]
    fn maps_excel_formats_and_shifts_shared_formulas() {
        assert_eq!(format_code_to_kind("#,##0.00 €"), NumberFormat::Currency);
        assert_eq!(format_code_to_kind("0.0%"), NumberFormat::Percent);
        assert_eq!(format_code_to_kind("DD.MM.YYYY"), NumberFormat::Date);
        assert_eq!(format_code_to_kind("yyyy-mm-dd"), NumberFormat::Date);
        assert_eq!(format_code_to_kind("0.00"), NumberFormat::Decimal2);
        assert_eq!(format_code_to_kind("#,##0"), NumberFormat::Integer);
        assert_eq!(format_code_to_kind("General"), NumberFormat::General);
        assert_eq!(map_number_format(14, &HashMap::new()), NumberFormat::Date);
        assert_eq!(map_number_format(9, &HashMap::new()), NumberFormat::Percent);
        assert_eq!(shift_formula("SUM(B3:B5)", 2, 0), "SUM(B5:B7)");
        assert_eq!(shift_formula("B3*$C$1", 1, 1), "C4*$C$1");
        assert_eq!(shift_formula("SUM(A1:A5)/ANZAHL(A1:A5)", 0, 2), "SUM(C1:C5)/ANZAHL(C1:C5)");
        assert_eq!(shift_formula("Daten!F3+\"B3\"", 1, 0), "Daten!F3+\"B3\"");
        assert_eq!(parse_range("A1:D1"), Some([1, 1, 1, 4]));
        assert_eq!(parse_cell_ref("AB12"), Some((12, 28)));
        assert_eq!(column_letters(28), "AB");
        // Datumsformate: Seriennummern des 1900-Systems
        assert_eq!(crate::calc::format_number(1.0, NumberFormat::Date), "01.01.1900");
        assert_eq!(crate::calc::format_number(59.0, NumberFormat::Date), "28.02.1900");
        assert_eq!(crate::calc::format_number(61.0, NumberFormat::Date), "01.03.1900");
        assert_eq!(crate::calc::format_number(45672.0, NumberFormat::Date), "15.01.2025");
        assert_eq!(crate::calc::format_number(45672.75, NumberFormat::Date), "15.01.2025");
    }

    #[test]
    fn broken_or_foreign_files_give_clear_german_errors() {
        let broken = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../testdata/kaputt.xlsx")).unwrap();
        assert!(import_xlsx(&broken, "kaputt.xlsx").unwrap_err().contains("beschädigt"));
        let wrong = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../testdata/falsch.xlsx")).unwrap();
        assert!(import_xlsx(&wrong, "falsch.xlsx").is_err());
    }
}


#[cfg(test)]
mod tests_i {
    use super::*;
    use crate::calc::{parse_address, CellFormat, Engine, NumberFormat, Value, Workbook};

    fn as_calc(wb: &Workbook) -> Workbook {
        let out = export_xlsx(wb);
        match crate::import_office(&out, "x.xlsx").unwrap() {
            crate::Imported::Calc(w) => w,
            _ => panic!("kein Calc-Import"),
        }
    }

    #[test]
    fn row_heights_and_datetime_formats_roundtrip() {
        let mut wb = Workbook::default();
        wb.set_row_height(0, 3, 54.0);
        wb.set_row_height(0, 7, 30.0);
        let (r, c) = parse_address("A1").unwrap();
        wb.set_input(0, r, c, "23.12.2026 14:30");
        let mut f = CellFormat::default();
        f.number = NumberFormat::DateTime;
        wb.set_format(0, r, c, f);
        let (r, c) = parse_address("A2").unwrap();
        wb.set_input(0, r, c, "09:15");
        let mut f = CellFormat::default();
        f.number = NumberFormat::Time;
        wb.set_format(0, r, c, f);
        let back = as_calc(&wb);
        assert!((back.sheets[0].row_height(3) - 54.0).abs() <= 0.3, "Zeilenhöhe 3: {}", back.sheets[0].row_height(3));
        assert!((back.sheets[0].row_height(7) - 30.0).abs() <= 0.3, "Zeilenhöhe 7: {}", back.sheets[0].row_height(7));
        assert_eq!(back.sheets[0].format(1, 1).number, NumberFormat::DateTime);
        assert_eq!(back.sheets[0].format(2, 1).number, NumberFormat::Time);
        let mut e = Engine::new();
        assert_eq!(e.display(&back, 0, 1, 1), "23.12.2026 14:30");
        assert_eq!(e.display(&back, 0, 2, 1), "09:15");
    }

    const THEME: &str = r#"<a:theme xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" name="Test"><a:themeElements><a:clrScheme name="Test">
<a:dk1><a:srgbClr val="000000"/></a:dk1><a:lt1><a:srgbClr val="FFFFFF"/></a:lt1><a:dk2><a:srgbClr val="1F3864"/></a:dk2><a:lt2><a:srgbClr val="DBE5F4"/></a:lt2>
<a:accent1><a:srgbClr val="4472C4"/></a:accent1><a:accent2><a:srgbClr val="ED7D31"/></a:accent2><a:accent3><a:srgbClr val="A5A5A5"/></a:accent3><a:accent4><a:srgbClr val="FFC000"/></a:accent4><a:accent5><a:srgbClr val="5B9BD5"/></a:accent5><a:accent6><a:srgbClr val="70AD47"/></a:accent6>
<a:hlink><a:srgbClr val="0563C1"/></a:hlink><a:folHlink><a:srgbClr val="954F72"/></a:folHlink></a:clrScheme></a:themeElements></a:theme>"#;

    #[test]
    fn theme_colors_from_design_are_resolved() {
        let mut wb = Workbook::default();
        let (r, c) = parse_address("A1").unwrap();
        wb.set_input(0, r, c, "Designfarbe");
        let mut f = CellFormat::default();
        f.color = Some("#123456".into());
        f.fill = Some("#654321".into());
        wb.set_format(0, r, c, f);
        let out = export_xlsx(&wb);
        // Paket umbauen: feste Farben durch Designbezüge ersetzen, eigenes theme1.xml ergänzen.
        let zip = crate::ooxml::Zip::open(&out).unwrap();
        let mut zw = crate::ooxml::ZipWriter::new();
        for n in zip.names() {
            let mut data = zip.read(&n).unwrap().unwrap();
            if n == "xl/styles.xml" {
                let t = String::from_utf8(data).unwrap();
                assert!(t.contains("FF123456") || t.contains("ff123456"));
                let t = t.replace("FF123456", "AAAAAA").replace("ff123456", "AAAAAA");
                let t = t.replace("FF654321", "BBBBBB").replace("ff654321", "BBBBBB");
                let t = t.replace("rgb=\"AAAAAA\"", "theme=\"4\"");
                let t = t.replace("rgb=\"BBBBBB\"", "theme=\"4\" tint=\"0.5\"");
                data = t.into_bytes();
            }
            if n == "xl/theme/theme1.xml" {
                // Design der Datei durch ein eigenes Theme ersetzen (accent1 = 4472C4)
                data = THEME.as_bytes().to_vec();
            }
            zw.add(&n, &data);
        }
        let patched = zw.finish();
        let back = match crate::import_office(&patched, "theme.xlsx").unwrap() {
            crate::Imported::Calc(w) => w,
            _ => panic!("kein Calc"),
        };
        let fm = back.sheets[0].format(1, 1);
        // Schrift: accent1 aus theme1.xml, nicht die Ersatzfarbe
        assert_eq!(fm.color.as_deref(), Some("#4472c4"));
        // Füllung: accent1 mit Aufhellung tint=0,5
        let zip2 = crate::ooxml::Zip::open(&patched).unwrap();
        let theme = crate::ooxml::Theme::load(&zip2);
        let want_fill = theme.resolve(4, Some(0.5));
        assert!(want_fill.is_some());
        assert_eq!(fm.fill, want_fill);
        assert_ne!(fm.fill.as_deref(), Some("#654321"));
        // Und die Anzeige rechnet normal weiter
        assert!(fm.fill.unwrap().len() == 7);
    }

    #[test]
    fn everyday_file_imports_values_hints_row_heights_and_theme_colors() {
        let data = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../testdata/alltag-calc.xlsx")).unwrap();
        // Diagramm und bedingte Formatierung werden jetzt übernommen: keine Hinweise.
        let hints = import_hints(&data);
        assert!(hints.is_empty(), "Hinweise: {:?}", hints);
        let wb = match crate::import_office(&data, "alltag-calc.xlsx").unwrap() {
            crate::Imported::Calc(w) => w,
            _ => panic!("kein Calc"),
        };
        assert_eq!(wb.sheets[0].charts.len(), 1, "Diagramm auf Blatt 1");
        assert_eq!((wb.sheets[0].charts[0].r0, wb.sheets[0].charts[0].c0, wb.sheets[0].charts[0].r1, wb.sheets[0].charts[0].c1), (0, 2, 1, 2));
        assert_eq!(wb.sheets[0].charts[0].title, "Werte");
        let sh = &wb.sheets[0];
        let mut e = Engine::new();
        let want = [
            ("A1", "30"),
            ("A2", "200"),
            ("A3", "30"),
            ("A4", "300"),
            ("A5", "15"),
            ("A6", "10"),
            ("A7", "100"),
            ("A8", "2"),
            ("A9", "groß"),
            ("A10", "7"),
            ("A11", "7"),
            ("A12", "7"),
            ("A13", "2"),
            ("A14", "3,14"),
            ("A15", "3"),
            ("A16", "4"),
            ("A17", "4,5"),
            ("A18", "7"),
            ("A19", "Strudel"),
            ("A20", "Office"),
            ("A21", "Off"),
            ("A22", "Hallo Welt"),
            ("A23", "01.01.2025"),
            ("A24", "1"),
            ("A25", "7"),
            ("A28", "#ZKREIS!"),
            ("B1", "23.12.2026 14:30"),
            ("B2", "09:15"),
            ("B3", "10:15"),
        ];
        for (addr, val) in want {
            let (r, c) = calc_addr(addr);
            let got = e.display(&wb, 0, r, c);
            assert_eq!(got, val, "{} (Eingabe {:?})", addr, sh.input(r, c));
        }
        // TODAY()+B2: Datum mit Uhrzeit, Format erkannt
        let (r, c) = calc_addr("B4");
        match e.cell_value(&wb, 0, r, c) {
            Ok(Value::Number(n)) => assert!(n > 40000.0),
            other => panic!("B4: {:?}", other),
        }
        assert!(e.display(&wb, 0, r, c).contains("09:15"));
        // Zeilenhöhen: 36 pt -> 48 px, 54 pt -> 72 px
        assert!((sh.row_height(5) - 48.0).abs() <= 0.3, "Zeile 5: {}", sh.row_height(5));
        assert!((sh.row_height(12) - 72.0).abs() <= 0.3, "Zeile 12: {}", sh.row_height(12));
        // Designfarben: D1 nutzt accent1 (theme=4) und accent2 mit tint (theme=5 tint=0,6)
        let fm = sh.format(1, 4);
        assert!(fm.color.is_some() && fm.color.as_deref() != Some("#aaaaaa"), "Schriftfarbe {:?}", fm.color);
        assert!(fm.fill.is_some() && fm.fill.as_deref() != Some("#bbbbbb"), "Füllung {:?}", fm.fill);
    }

    fn calc_addr(addr: &str) -> (u32, u32) {
        let col: u32 = addr.chars().filter(|c| c.is_ascii_alphabetic()).map(|c| c as u32 - 64).sum();
        let row: u32 = addr.chars().filter(|c| c.is_ascii_digit()).collect::<String>().parse().unwrap();
        (row, col)
    }
}

#[cfg(test)]
mod tests_j {
    use super::*;
    use crate::calc::{Chart, Conditional, Value, Workbook};
    use crate::roundtrip::compare_xlsx;

    fn j_calc() -> Vec<u8> {
        std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../testdata/j-calc.xlsx")).unwrap()
    }

    #[test]
    fn chart_conditional_formatting_and_shapes_import_export_and_roundtrip() {
        let data = j_calc();
        let hints = import_hints(&data);
        assert!(hints.is_empty(), "Hinweise: {:?}", hints);
        let wb = import_xlsx(&data, "j-calc.xlsx").unwrap();
        let sh = &wb.sheets[0];
        assert_eq!(sh.charts.len(), 1);
        let ch = &sh.charts[0];
        assert_eq!((ch.r0, ch.c0, ch.r1, ch.c1), (0, 0, 4, 1), "Datenbereich A1:B5");
        assert_eq!(ch.kind, "bar");
        assert_eq!(ch.title, "Werte");
        assert!((ch.x - 288.0).abs() < 0.5 && (ch.y - 24.0).abs() < 0.5, "Diagramm-Lage: {} {}", ch.x, ch.y);
        assert!((ch.w - 566.9).abs() < 1.0 && (ch.h - 340.2).abs() < 1.0, "Diagramm-Größe: {}×{}", ch.w, ch.h);
        assert_eq!(sh.conditionals.len(), 1);
        let c = &sh.conditionals[0];
        assert_eq!(c.range, [2, 2, 5, 2]);
        assert_eq!(c.op, "greaterThan");
        assert_eq!(c.formulas, vec!["150".to_string()]);
        assert_eq!(c.fill.as_deref(), Some("#ffff00"));
        assert_eq!(c.color.as_deref(), Some("#9c0006"));
        assert_eq!(sh.shapes.len(), 3);
        let kinds: Vec<&str> = sh.shapes.iter().map(|s| s.kind.as_str()).collect();
        assert_eq!(kinds, vec!["ellipse", "arrow", "rect"]);
        assert_eq!(sh.shapes[0].fill, "#fde9d9");
        assert_eq!(sh.shapes[0].line, "#c0504d");
        assert_eq!(sh.shapes[1].fill, "");
        let big = &sh.shapes[2];
        assert!((big.x - 300.0).abs() < 0.5 && (big.y - 760.0).abs() < 0.5 && (big.w - 260.0).abs() < 0.5 && (big.h - 520.0).abs() < 0.5, "große Form: {:?}", big);
        // Export -> Import: keine Abweichung
        let out = export_xlsx(&wb);
        assert!(export_notes(&wb).is_empty());
        let back = import_xlsx(&out, "export.xlsx").unwrap();
        assert_eq!(compare_xlsx(&wb, &back), Vec::<String>::new());
        // Echte Teile im Export: Diagramm, Zeichnung, bedingte Formatierung
        let zip = ooxml::Zip::open(&out).unwrap();
        assert!(zip.has("xl/charts/chart1.xml"));
        assert!(zip.has("xl/drawings/drawing1.xml"));
        assert!(zip.has("xl/drawings/_rels/drawing1.xml.rels"));
        assert!(zip.has("xl/worksheets/_rels/sheet1.xml.rels"));
        let sheet = zip.read_text("xl/worksheets/sheet1.xml").unwrap().unwrap();
        assert!(sheet.contains("<conditionalFormatting sqref=\"B2:B5\">"), "bedingte Formatierung fehlt");
        assert!(sheet.contains("<drawing r:id=\"rId1\"/>"), "Zeichnungsverweis fehlt");
        let chart = zip.read_text("xl/charts/chart1.xml").unwrap().unwrap();
        assert!(chart.contains("Tabelle1&apos;!$B$1:$B$5"), "Datenbezug: {}", chart);
        assert!(chart.contains("Werte"));
        let styles = zip.read_text("xl/styles.xml").unwrap().unwrap();
        assert!(styles.contains("<dxfs count=\"1\">"), "dxf fehlt: {}", &styles[styles.len().saturating_sub(600)..]);
    }

    #[test]
    fn conditional_matching_and_export_notes() {
        let c = Conditional { range: [1, 1, 5, 1], op: "between".into(), formulas: vec!["10".into(), "20".into()], fill: Some("#ffff00".into()), color: None, bold: false, colors: Vec::new() };
        assert!(c.matches(&Value::Number(15.0)));
        assert!(!c.matches(&Value::Number(25.0)));
        let eq = Conditional { range: [1, 1, 5, 1], op: "equal".into(), formulas: vec!["\"offen\"".into()], fill: Some("#ffffff".into()), color: None, bold: false, colors: Vec::new() };
        assert!(eq.matches(&Value::Text("Offen".into())));
        assert!(!eq.matches(&Value::Text("zu".into())));
        // Nicht übernommene Inhalte werden beim Export genannt.
        let mut wb = Workbook::default();
        wb.sheets[0].unsupported.push("Datenüberprüfungen".into());
        wb.sheets[0].charts.push(Chart { id: 1, kind: "bar".into(), r0: 0, c0: 0, r1: 2, c1: 1, x: 10.0, y: 10.0, w: 300.0, h: 200.0, title: String::new(), x_title: String::new(), y_title: String::new(), show_legend: true, show_labels: false });
        let notes = export_notes(&wb);
        assert_eq!(notes.len(), 1);
        assert!(notes[0].contains("Datenüberprüfungen"));
    }

    #[test]
    fn text_and_color_scale_rules_roundtrip() {
        let mut wb = Workbook::default();
        let sh = &mut wb.sheets[0];
        sh.name = "Regeln".into();
        sh.cells.insert((1, 1), Cell { input: "Dezember".into(), ..Default::default() });
        sh.cells.insert((2, 1), Cell { input: "100".into(), ..Default::default() });
        sh.cells.insert((3, 1), Cell { input: "200".into(), ..Default::default() });
        sh.cells.insert((4, 1), Cell { input: "300".into(), ..Default::default() });
        sh.conditionals.push(Conditional { range: [1, 1, 1, 1], op: COND_TEXT.into(), formulas: vec!["dez".into()], fill: Some("#ffe699".into()), color: Some("#7f6000".into()), bold: true, colors: Vec::new() });
        sh.conditionals.push(Conditional { range: [2, 1, 4, 1], op: COND_SCALE.into(), formulas: Vec::new(), fill: None, color: None, bold: false, colors: vec!["#f8696b".into(), "#ffeb84".into(), "#63be7b".into()] });
        let out = export_xlsx(&wb);
        let zip = ooxml::Zip::open(&out).unwrap();
        let sheet = zip.read_text("xl/worksheets/sheet1.xml").unwrap().unwrap();
        assert!(sheet.contains("<cfRule type=\"containsText\" dxfId=\"0\" priority=\"1\" operator=\"containsText\" text=\"dez\"><formula>NOT(ISERROR(SEARCH(&quot;dez&quot;,A1)))</formula></cfRule>"), "Text-Regel: {}", sheet);
        assert!(sheet.contains("<cfRule type=\"colorScale\" priority=\"2\"><colorScale><cfvo type=\"min\"/><cfvo type=\"percentile\" val=\"50\"/><cfvo type=\"max\"/><color rgb=\"FFF8696B\"/><color rgb=\"FFFFEB84\"/><color rgb=\"FF63BE7B\"/></colorScale></cfRule>"), "Farbskala: {}", sheet);
        let back = import_xlsx(&out, "export.xlsx").unwrap();
        let rules = &back.sheets[0].conditionals;
        assert_eq!(rules.len(), 2, "Regeln: {:?}", rules);
        assert_eq!(rules[0].op, "containsText");
        assert_eq!(rules[0].formulas, vec!["dez".to_string()]);
        assert_eq!(rules[0].fill.as_deref(), Some("#ffe699"));
        assert_eq!(rules[0].color.as_deref(), Some("#7f6000"));
        assert!(rules[0].bold);
        assert_eq!(rules[1].op, "colorScale");
        assert_eq!(rules[1].colors, vec!["#f8696b".to_string(), "#ffeb84".to_string(), "#63be7b".to_string()]);
        assert_eq!(compare_xlsx(&wb, &back), Vec::<String>::new());
    }

    #[test]
    fn expression_databar_iconset_rules_roundtrip() {
        let mut wb = Workbook::default();
        let sh = &mut wb.sheets[0];
        sh.name = "Regeln".into();
        for r in 1..=4u32 {
            sh.cells.insert((r, 1), Cell { input: format!("{}", r * 100), ..Default::default() });
            sh.cells.insert((r, 2), Cell { input: format!("{}", r * 10), ..Default::default() });
        }
        // Formel-Regel auf A1:A4: B1>25 (gilt je Zeile verschoben)
        sh.conditionals.push(Conditional { range: [1, 1, 4, 1], op: COND_EXPR.into(), formulas: vec!["B1>25".into()], fill: Some("#c6efce".into()), color: Some("#006100".into()), bold: false, colors: Vec::new() });
        // Datenbalken auf B1:B4
        sh.conditionals.push(Conditional { range: [1, 2, 4, 2], op: COND_DATABAR.into(), formulas: Vec::new(), fill: None, color: None, bold: false, colors: vec!["#5b9bd5".into()] });
        // Symbolsatz mit Vorgabeschwellen auf A1:A4
        sh.conditionals.push(Conditional { range: [1, 1, 4, 1], op: COND_ICONSET.into(), formulas: Vec::new(), fill: None, color: None, bold: false, colors: Vec::new() });
        // Symbolsatz mit eigenen Schwellen auf B1:B4
        sh.conditionals.push(Conditional { range: [1, 2, 4, 2], op: COND_ICONSET.into(), formulas: vec!["0".into(), "40".into(), "80".into()], fill: None, color: None, bold: false, colors: Vec::new() });
        let out = export_xlsx(&wb);
        let zip = ooxml::Zip::open(&out).unwrap();
        let sheet = zip.read_text("xl/worksheets/sheet1.xml").unwrap().unwrap();
        assert!(sheet.contains("<cfRule type=\"expression\" dxfId=\"0\" priority=\"1\"><formula>B1&gt;25</formula></cfRule>"), "{sheet}");
        assert!(sheet.contains("<cfRule type=\"dataBar\" priority=\"2\"><dataBar><cfvo type=\"min\"/><cfvo type=\"max\"/><color rgb=\"FF5B9BD5\"/></dataBar></cfRule>"), "{sheet}");
        assert!(sheet.contains("<cfRule type=\"iconSet\" priority=\"3\"><iconSet iconSet=\"3TrafficLights1\"><cfvo type=\"percent\" val=\"0\"/><cfvo type=\"percent\" val=\"33\"/><cfvo type=\"percent\" val=\"67\"/></iconSet></cfRule>"), "{sheet}");
        assert!(sheet.contains("<cfRule type=\"iconSet\" priority=\"4\"><iconSet iconSet=\"3TrafficLights1\"><cfvo type=\"percent\" val=\"0\"/><cfvo type=\"percent\" val=\"40\"/><cfvo type=\"percent\" val=\"80\"/></iconSet></cfRule>"), "{sheet}");
        let back = import_xlsx(&out, "export.xlsx").unwrap();
        let rules = &back.sheets[0].conditionals;
        assert_eq!(rules.len(), 4, "Regeln: {:?}", rules);
        assert_eq!(rules[0].op, COND_EXPR);
        assert_eq!(rules[0].formulas, vec!["B1>25".to_string()]);
        assert_eq!(rules[0].fill.as_deref(), Some("#c6efce"));
        assert_eq!(rules[0].color.as_deref(), Some("#006100"));
        assert_eq!(rules[1].op, COND_DATABAR);
        assert_eq!(rules[1].colors, vec!["#5b9bd5".to_string()]);
        assert_eq!(rules[2].op, COND_ICONSET);
        assert!(rules[2].formulas.is_empty());
        assert_eq!(rules[3].op, COND_ICONSET);
        assert_eq!(rules[3].formulas, vec!["0".to_string(), "40".to_string(), "80".to_string()]);
        assert_eq!(compare_xlsx(&wb, &back), Vec::<String>::new());
    }

    #[test]
    fn databar_fixed_min_and_max_survive_xlsx_roundtrip() {
        let mut wb = Workbook::default();
        let sh = &mut wb.sheets[0];
        sh.name = "Balken".into();
        for r in 1..=3u32 {
            sh.cells.insert((r, 1), Cell { input: format!("{}", r * 1000), ..Default::default() });
            sh.cells.insert((r, 3), Cell { input: format!("{}", r * 10), ..Default::default() });
            sh.cells.insert((r, 5), Cell { input: format!("{}", r * 5), ..Default::default() });
        }
        let mk = |range: [u32; 4], f: Vec<&str>| Conditional {
            range,
            op: COND_DATABAR.into(),
            formulas: f.into_iter().map(|s| s.to_string()).collect(),
            fill: None,
            color: None,
            bold: false,
            colors: vec!["#5b9bd5".into()],
        };
        // Minimum und Maximum fest, nur Minimum fest, nur Maximum fest, beides automatisch.
        sh.conditionals.push(mk([1, 1, 3, 1], vec!["0", "20000"]));
        sh.conditionals.push(mk([1, 3, 3, 3], vec!["-50", ""]));
        sh.conditionals.push(mk([1, 5, 3, 5], vec!["", "100"]));
        sh.conditionals.push(mk([5, 1, 7, 1], Vec::new()));

        let out = export_xlsx(&wb);
        let zip = ooxml::Zip::open(&out).unwrap();
        let sheet = zip.read_text("xl/worksheets/sheet1.xml").unwrap().unwrap();
        assert!(
            sheet.contains("<dataBar><cfvo type=\"num\" val=\"0\"/><cfvo type=\"num\" val=\"20000\"/><color rgb=\"FF5B9BD5\"/></dataBar>"),
            "feste Werte fehlen im Export: {sheet}"
        );
        assert!(
            sheet.contains("<dataBar><cfvo type=\"num\" val=\"-50\"/><cfvo type=\"max\"/><color rgb=\"FF5B9BD5\"/></dataBar>"),
            "Minimum fest / Maximum auto fehlt im Export: {sheet}"
        );
        assert!(
            sheet.contains("<dataBar><cfvo type=\"min\"/><cfvo type=\"num\" val=\"100\"/><color rgb=\"FF5B9BD5\"/></dataBar>"),
            "Minimum auto / Maximum fest fehlt im Export: {sheet}"
        );
        assert!(
            sheet.contains("<dataBar><cfvo type=\"min\"/><cfvo type=\"max\"/><color rgb=\"FF5B9BD5\"/></dataBar>"),
            "automatische Grenzen fehlen im Export: {sheet}"
        );

        let back = import_xlsx(&out, "export.xlsx").unwrap();
        let rules = &back.sheets[0].conditionals;
        assert_eq!(rules.len(), 4, "Regeln: {:?}", rules);
        for (r, want) in rules.iter().zip([
            (Some(0.0), Some(20000.0)),
            (Some(-50.0), None),
            (None, Some(100.0)),
            (None, None),
        ]) {
            assert_eq!(r.op, COND_DATABAR);
            assert_eq!(r.bar_bounds(), want, "Grenzen nach dem Reimport: {:?}", r.formulas);
            assert_eq!(r.bar_color(), "#5b9bd5");
        }
        assert_eq!(compare_xlsx(&wb, &back), Vec::<String>::new());
    }
}

#[cfg(test)]
mod tests_charts_edit {
    use super::*;

    fn sheet_with_data() -> Workbook {
        let mut wb = Workbook::default();
        let sh = &mut wb.sheets[0];
        sh.cells.insert((1, 1), Cell { input: "Monat".into(), ..Default::default() });
        sh.cells.insert((1, 2), Cell { input: "Umsatz".into(), ..Default::default() });
        for (r, (m, v)) in [("Jan", "10"), ("Feb", "25"), ("Mär", "18")].iter().enumerate() {
            sh.cells.insert((r as u32 + 2, 1), Cell { input: m.to_string(), ..Default::default() });
            sh.cells.insert((r as u32 + 2, 2), Cell { input: v.to_string(), ..Default::default() });
        }
        wb
    }

    #[test]
    fn line_and_pie_charts_with_options_roundtrip() {
        let mut wb = sheet_with_data();
        wb.sheets[0].charts.push(Chart {
            id: 1,
            kind: "line".into(),
            r0: 0,
            c0: 0,
            r1: 3,
            c1: 1,
            x: 120.0,
            y: 40.0,
            w: 480.0,
            h: 300.0,
            title: "Umsatz je Monat".into(),
            x_title: "Monat".into(),
            y_title: "Euro".into(),
            show_legend: false,
            show_labels: true,
        });
        wb.sheets[0].charts.push(Chart {
            id: 2,
            kind: "pie".into(),
            r0: 0,
            c0: 0,
            r1: 3,
            c1: 1,
            x: 640.0,
            y: 40.0,
            w: 320.0,
            h: 260.0,
            title: "Anteil".into(),
            x_title: String::new(),
            y_title: String::new(),
            show_legend: true,
            show_labels: false,
        });
        let out = export_xlsx(&wb);
        let zip = ooxml::Zip::open(&out).unwrap();
        let c1 = zip.read_text("xl/charts/chart1.xml").unwrap().unwrap();
        assert!(c1.contains("<c:lineChart>"), "Linienchart fehlt: {c1}");
        assert!(c1.contains("Umsatz je Monat") && c1.contains("Monat") && c1.contains("Euro"));
        assert!(c1.contains("<c:dLbls><c:showVal val=\"1\"/></c:dLbls>"));
        assert!(!c1.contains("<c:legend>"));
        let c2 = zip.read_text("xl/charts/chart2.xml").unwrap().unwrap();
        assert!(c2.contains("<c:pieChart>"), "Kreischart fehlt: {c2}");
        assert!(c2.contains("<c:legend>"));
        assert!(!c2.contains("<c:catAx>"));
        assert!(!c2.contains("<c:dLbls>"));
        let back = import_xlsx(&out, "charts.xlsx").unwrap();
        let charts = &back.sheets[0].charts;
        assert_eq!(charts.len(), 2);
        let l = &charts[0];
        assert_eq!((l.kind.as_str(), l.r0, l.c0, l.r1, l.c1), ("line", 0, 0, 3, 1));
        assert_eq!(l.title, "Umsatz je Monat");
        assert_eq!(l.x_title, "Monat");
        assert_eq!(l.y_title, "Euro");
        assert!(!l.show_legend && l.show_labels);
        assert!((l.x - 120.0).abs() < 0.5 && (l.w - 480.0).abs() < 0.5);
        let p = &charts[1];
        assert_eq!(p.kind, "pie");
        assert_eq!(p.title, "Anteil");
        assert!(p.show_legend && !p.show_labels);
        assert!(p.x_title.is_empty() && p.y_title.is_empty());
    }
}

#[cfg(test)]
mod tests_pivot {
    use super::*;
    use crate::calc::{pivot_compute, pivot_write_sheet, Engine, PivotSpec, PIVOT_AGGS};

    fn data_wb() -> Workbook {
        let mut wb = Workbook::default();
        let rows = [
            ["Monat", "Produkt", "Umsatz"],
            ["Jan", "A", "10"],
            ["Jan", "B", "20"],
            ["Feb", "A", "15"],
            ["Feb", "B", "5"],
            ["Mär", "A", "8"],
        ];
        for (ri, row) in rows.iter().enumerate() {
            for (ci, v) in row.iter().enumerate() {
                wb.set_input(0, ri as u32 + 1, ci as u32 + 1, v);
            }
        }
        wb
    }

    #[test]
    fn pivot_rows_columns_aggregations_and_xlsx_roundtrip() {
        let mut wb = data_wb();
        let mut eng = Engine::new();
        let base = PivotSpec {
            source_sheet: "Tabelle1".into(),
            r0: 1, c0: 1, r1: 6, c1: 3,
            row_field: "Monat".into(),
            col_field: "Produkt".into(),
            val_field: "Umsatz".into(),
            agg: "sum".into(),
        };
        let res = pivot_compute(&mut eng, &wb, "Tabelle1", &base).unwrap();
        assert_eq!(res.rows, vec!["Jan", "Feb", "Mär"]);
        assert_eq!(res.cols, vec!["A", "B"]);
        assert_eq!(res.values, vec![
            vec![Some(10.0), Some(20.0)],
            vec![Some(15.0), Some(5.0)],
            vec![Some(8.0), None],
        ]);
        assert_eq!(res.row_totals, vec![Some(30.0), Some(20.0), Some(8.0)]);
        assert_eq!(res.col_totals, vec![Some(33.0), Some(25.0)]);
        assert_eq!(res.grand_total, Some(58.0));
        assert_eq!(res.record_count, 5);

        // Weitere Rechenarten
        for (agg, want) in [("count", 58.0), ("avg", 58.0 / 5.0), ("min", 5.0), ("max", 20.0)] {
            let spec = PivotSpec { agg: agg.into(), ..base.clone() };
            let r = pivot_compute(&mut eng, &wb, "Tabelle1", &spec).unwrap();
            let g = r.grand_total.unwrap();
            if agg == "count" {
                assert_eq!(g, 5.0);
            } else if agg == "sum" {
                assert_eq!(g, want);
            } else {
                assert!((g - want).abs() < 1e-9, "agg {agg}: {g} != {want}");
            }
            assert_eq!(r.rows.len(), 3);
            assert_eq!(r.cols.len(), 2);
        }
        assert_eq!(PIVOT_AGGS.len(), 5);

        // Neues Blatt „Pivot“ schreiben, als .xlsx speichern und wieder öffnen.
        let mut ps = Sheet::new("Pivot");
        pivot_write_sheet(&mut ps, &res);
        ps.pivot = Some(base.clone());
        wb.sheets.push(ps);
        wb.active = 1;
        let bytes = export_xlsx(&wb);
        let zip = ooxml::Zip::open(&bytes).unwrap();
        let px = zip.read_text("xl/worksheets/sheet2.xml").unwrap().unwrap();
        assert!(px.contains("<pivot ") && px.contains("sourceSheet=\"Tabelle1\""), "Pivot-Verknüpfung fehlt");
        let back = import_xlsx(&bytes, "pivot.xlsx").unwrap();
        assert_eq!(back.sheets.len(), 2);
        let sh = &back.sheets[1];
        assert_eq!(sh.name, "Pivot");
        assert_eq!(sh.input(2, 1), "Monat \\ Produkt");
        assert_eq!(sh.input(2, 2), "A");
        assert_eq!(sh.input(2, 3), "B");
        assert_eq!(sh.input(2, 4), "Summe");
        assert_eq!(sh.input(3, 1), "Jan");
        assert_eq!(sh.input(3, 2), "10");
        assert_eq!(sh.input(3, 3), "20");
        assert_eq!(sh.input(3, 4), "30");
        assert_eq!(sh.input(5, 2), "8");
        assert_eq!(sh.input(6, 1), "Summe");
        assert_eq!(sh.input(6, 2), "33");
        assert_eq!(sh.input(6, 3), "25");
        assert_eq!(sh.input(6, 4), "58");
        let spec = sh.pivot.clone().expect("Pivot-Verknüpfung nach Reimport");
        assert_eq!(spec, base);
        // Nach Änderung der Quelle neu rechnen (Aktualisieren).
        wb.set_input(0, 2, 3, "15");
        let mut wb2 = back.clone();
        wb2.set_input(0, 2, 3, "15");
        let mut eng2 = Engine::new();
        let res2 = pivot_compute(&mut eng2, &wb2, "Tabelle1", &spec).unwrap();
        assert_eq!(res2.grand_total, Some(63.0));
    }
}

#[cfg(test)]
mod tests_dv_xlsx {
    use super::*;
    use crate::calc::{DataValidation, Workbook};

    #[test]
    fn data_validation_export_import_roundtrip() {
        let mut wb = Workbook::default();
        wb.sheets[0].name = "Prüfung".into();
        wb.sheets[0].validations.push(DataValidation {
            range: [2, 2, 10, 2], kind: "list".into(), operator: "".into(),
            formula1: "Offen;In Arbeit;Fertig".into(), formula2: "".into(), show_dropdown: true, show_error: true,
            prompt_title: "Status".into(), prompt: "Bitte Status wählen.".into(),
            error_title: "Falscher Status".into(), error: "Nur Offen, In Arbeit oder Fertig.".into(),
            error_style: "stop".into(),
        });
        wb.sheets[0].validations.push(DataValidation {
            range: [2, 3, 10, 3], kind: "whole".into(), operator: "between".into(),
            formula1: "1".into(), formula2: "10".into(), show_dropdown: true, show_error: true,
            prompt_title: "".into(), prompt: "".into(), error_title: "Zahl 1–10".into(), error: "Bitte 1 bis 10.".into(),
            error_style: "warning".into(),
        });
        wb.sheets[0].validations.push(DataValidation {
            range: [2, 4, 10, 4], kind: "custom".into(), operator: "between".into(),
            formula1: "LÄNGE(D2)<=5".into(), formula2: "".into(), show_dropdown: true, show_error: true,
            prompt_title: "".into(), prompt: "".into(), error_title: "".into(), error: "".into(),
            error_style: "information".into(),
        });
        wb.sheets[0].validations.push(DataValidation {
            range: [1, 5, 1, 5], kind: "list".into(), operator: "".into(),
            formula1: "A2:A4".into(), formula2: "".into(), show_dropdown: false, show_error: false,
            prompt_title: "".into(), prompt: "".into(), error_title: "".into(), error: "".into(),
            error_style: "stop".into(),
        });
        wb.sheets[0].validations.push(DataValidation {
            range: [5, 5, 5, 5], kind: "date".into(), operator: "greaterThan".into(),
            formula1: "01.01.2025".into(), formula2: "".into(), show_dropdown: true, show_error: true,
            prompt_title: "".into(), prompt: "".into(), error_title: "".into(), error: "".into(),
            error_style: "stop".into(),
        });
        let out = export_xlsx(&wb);
        let zip = ooxml::Zip::open(&out).unwrap();
        let xml = zip.read_text("xl/worksheets/sheet1.xml").unwrap().unwrap();
        assert!(xml.contains("<dataValidations count=\"5\">"), "dataValidations fehlen: {xml}");
        assert!(xml.contains("type=\"list\""), "list fehlt");
        assert!(xml.contains("type=\"whole\"") && xml.contains("operator=\"between\""), "whole/operator fehlt");
        assert!(xml.contains("type=\"custom\""), "custom fehlt");
        assert!(xml.contains("<formula1>&quot;Offen,In Arbeit,Fertig&quot;</formula1>") || xml.contains("<formula1>\"Offen,In Arbeit,Fertig\"</formula1>"), "Listenformel: {xml}");
        assert!(xml.contains("formula1>1</formula1><formula2>10</formula2>"), "Grenzen fehlen");
        assert!(xml.contains("showDropDown=\"0\""), "Pfeil-Attribut fehlt");
        assert!(xml.contains("showDropDown=\"1\""), "ausgeblendeter Pfeil fehlt");
        assert!(xml.contains("errorStyle=\"warning\""), "Warnungsstil fehlt");
        assert!(xml.contains("errorStyle=\"information\""), "Informationsstil fehlt");
        assert!(xml.contains("promptTitle=\"Status\"") && xml.contains("prompt=\"Bitte Status wählen.\""), "Eingabemeldung fehlt");
        assert!(xml.contains("errorTitle=\"Falscher Status\"") && xml.contains("error=\"Nur Offen, In Arbeit oder Fertig.\""), "Fehlermeldung fehlt");
        assert!(xml.contains("sqref=\"B2:B10\"") && xml.contains("sqref=\"E1:E1\""), "sqref fehlt");
        let back = import_xlsx(&out, "dv.xlsx").unwrap();
        let sh = &back.sheets[0];
        assert!(sh.unsupported.is_empty(), "Datenüberprüfungen dürfen nicht mehr als nicht übernommen gelten: {:?}", sh.unsupported);
        assert_eq!(sh.validations.len(), 5);
        let v = &sh.validations[0];
        assert_eq!((v.range, v.kind.as_str(), v.formula1.as_str()), ([2, 2, 10, 2], "list", "\"Offen,In Arbeit,Fertig\""));
        assert!(v.show_dropdown && v.show_error);
        assert_eq!((v.prompt_title.as_str(), v.prompt.as_str(), v.error_title.as_str(), v.error.as_str(), v.error_style.as_str()), ("Status", "Bitte Status wählen.", "Falscher Status", "Nur Offen, In Arbeit oder Fertig.", "stop"));
        let w = &sh.validations[1];
        assert_eq!((w.kind.as_str(), w.operator.as_str(), w.formula1.as_str(), w.formula2.as_str(), w.error_style.as_str()), ("whole", "between", "1", "10", "warning"));
        let c = &sh.validations[2];
        assert_eq!((c.kind.as_str(), c.formula1.as_str(), c.error_style.as_str()), ("custom", "LÄNGE(D2)<=5", "information"));
        let n = &sh.validations[3];
        assert!(!n.show_dropdown && !n.show_error, "Pfeil/Fehlerhinweis aus");
        let d = &sh.validations[4];
        assert_eq!((d.kind.as_str(), d.operator.as_str(), d.formula1.as_str()), ("date", "greaterThan", "01.01.2025"));
    }
}
