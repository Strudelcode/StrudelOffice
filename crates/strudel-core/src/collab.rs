//! Shared-session building blocks for StrudelOffice (same browser, no server).
//!
//! A document is split into small, addressable units (one paragraph in Writer,
//! one cell or sheet metadata in Calc, one slide object in Slides). Changes are
//! plain `(key, value)` pairs; two windows exchange only the units that really
//! changed. The logic is pure Rust so it can be tested without a browser.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::BTreeMap;

pub const KIND_WRITER: &str = "writer";
pub const KIND_CALC: &str = "calc";
pub const KIND_SLIDES: &str = "slides";

pub type Units = BTreeMap<String, Value>;

/// One changed unit. `None` removes the unit (paragraph, cell, object, …).
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Change {
    pub key: String,
    pub value: Option<Value>,
}

/// Split a serialized document into addressable units.
pub fn split(kind: &str, value: &Value) -> Units {
    match kind {
        KIND_WRITER => split_writer(value),
        KIND_CALC => split_calc(value),
        KIND_SLIDES => split_slides(value),
        _ => {
            let mut m = Units::new();
            m.insert("meta".to_string(), value.clone());
            m
        }
    }
}

/// Rebuild a serialized document from units (inverse of [`split`]).
pub fn join(kind: &str, units: &Units) -> Value {
    match kind {
        KIND_WRITER => join_writer(units),
        KIND_CALC => join_calc(units),
        KIND_SLIDES => join_slides(units),
        _ => units.get("meta").cloned().unwrap_or(Value::Null),
    }
}

/// Units that differ between two snapshots.
pub fn diff(old: &Units, new: &Units) -> Vec<Change> {
    let mut out = Vec::new();
    for (k, v) in new {
        if old.get(k) != Some(v) {
            out.push(Change { key: k.clone(), value: Some(v.clone()) });
        }
    }
    for k in old.keys() {
        if !new.contains_key(k) {
            out.push(Change { key: k.clone(), value: None });
        }
    }
    out
}

/// Apply changes to a unit map in place (or create a new map).
pub fn apply_units(base: &Units, changes: &[Change]) -> Units {
    let mut out = base.clone();
    for c in changes {
        match &c.value {
            Some(v) => {
                out.insert(c.key.clone(), v.clone());
            }
            None => {
                out.remove(&c.key);
            }
        }
    }
    out
}

/// Apply a patch directly to a serialized document.
pub fn apply_patch(kind: &str, base: &Value, changes: &[Change]) -> Value {
    let units = split(kind, base);
    join(kind, &apply_units(&units, changes))
}

// ---------------------------------------------------------------------------
// Writer: meta + p:<index> + t:<index> + tb:<index> + sh:<index>
//         + fn:<index> + cm:<index>
// ---------------------------------------------------------------------------

const WRITER_ARRAYS: [(&str, &str); 6] = [
    ("paragraphs", "p"),
    ("tables", "t"),
    ("textboxes", "tb"),
    ("shapes", "sh"),
    ("footnotes", "fn"),
    ("comments", "cm"),
];

fn split_writer(value: &Value) -> Units {
    let mut units = Units::new();
    let mut meta = value.as_object().cloned().unwrap_or_default();
    for (field, prefix) in WRITER_ARRAYS {
        if let Some(arr) = meta.remove(field).and_then(|v| v.as_array().cloned()) {
            for (i, item) in arr.into_iter().enumerate() {
                units.insert(format!("{prefix}:{i}"), item);
            }
        }
    }
    units.insert("meta".to_string(), Value::Object(meta));
    units
}

fn join_writer(units: &Units) -> Value {
    let mut out = match units.get("meta") {
        Some(Value::Object(m)) => m.clone(),
        _ => Map::new(),
    };
    for (field, prefix) in WRITER_ARRAYS {
        let arr = collect_numeric(units, prefix);
        if !arr.is_empty() || field == "paragraphs" {
            out.insert(field.to_string(), Value::Array(arr));
        }
    }
    Value::Object(out)
}

fn collect_numeric(units: &Units, prefix: &str) -> Vec<Value> {
    let mut indexed: Vec<(usize, Value)> = Vec::new();
    let pat = format!("{prefix}:");
    for (k, v) in units {
        if let Some(rest) = k.strip_prefix(&pat) {
            if let Ok(i) = rest.parse::<usize>() {
                indexed.push((i, v.clone()));
            }
        }
    }
    indexed.sort_by_key(|(i, _)| *i);
    indexed.into_iter().map(|(_, v)| v).collect()
}

// ---------------------------------------------------------------------------
// Calc: meta + sm:<sheet> (sheet metadata without cells) + c:<sheet>:<r>:<c>
// ---------------------------------------------------------------------------

fn split_calc(value: &Value) -> Units {
    let mut units = Units::new();
    let mut meta = value.as_object().cloned().unwrap_or_default();
    if let Some(sheets) = meta.remove("sheets").and_then(|v| v.as_array().cloned()) {
        for (si, sheet) in sheets.into_iter().enumerate() {
            let mut sm = sheet.as_object().cloned().unwrap_or_default();
            if let Some(cells) = sm.remove("cells").and_then(|v| v.as_array().cloned()) {
                for pair in cells {
                    if let Some(arr) = pair.as_array() {
                        if arr.len() == 2 {
                            if let Some(rc) = arr[0].as_array() {
                                if rc.len() == 2 {
                                    if let (Some(r), Some(c)) = (rc[0].as_u64(), rc[1].as_u64()) {
                                        units.insert(format!("c:{si}:{r}:{c}"), arr[1].clone());
                                    }
                                }
                            }
                        }
                    }
                }
            }
            units.insert(format!("sm:{si}"), Value::Object(sm));
        }
    }
    units.insert("meta".to_string(), Value::Object(meta));
    units
}

fn join_calc(units: &Units) -> Value {
    let mut out = match units.get("meta") {
        Some(Value::Object(m)) => m.clone(),
        _ => Map::new(),
    };
    let mut sheets: BTreeMap<usize, Map<String, Value>> = BTreeMap::new();
    let mut cells: BTreeMap<usize, Vec<(u32, u32, Value)>> = BTreeMap::new();
    for (k, v) in units {
        if let Some(i) = k.strip_prefix("sm:").and_then(|s| s.parse::<usize>().ok()) {
            if let Some(m) = v.as_object() {
                sheets.entry(i).or_default().extend(m.clone());
            }
        } else if let Some(rest) = k.strip_prefix("c:") {
            let parts: Vec<&str> = rest.split(':').collect();
            if parts.len() == 3 {
                if let (Ok(si), Ok(r), Ok(c)) = (parts[0].parse::<usize>(), parts[1].parse::<u32>(), parts[2].parse::<u32>()) {
                    cells.entry(si).or_default().push((r, c, v.clone()));
                }
            }
        }
    }
    let mut indices: Vec<usize> = sheets.keys().chain(cells.keys()).copied().collect();
    indices.sort_unstable();
    indices.dedup();
    let mut sheet_arr = Vec::new();
    for si in indices {
        let mut m = sheets.remove(&si).unwrap_or_default();
        let mut list = cells.remove(&si).unwrap_or_default();
        list.sort_by_key(|(r, c, _)| (*r, *c));
        let cell_json: Vec<Value> = list
            .into_iter()
            .map(|(r, c, cell)| Value::Array(vec![Value::Array(vec![Value::from(r), Value::from(c)]), cell]))
            .collect();
        m.insert("cells".to_string(), Value::Array(cell_json));
        sheet_arr.push(Value::Object(m));
    }
    out.insert("sheets".to_string(), Value::Array(sheet_arr));
    Value::Object(out)
}

// ---------------------------------------------------------------------------
// Slides: meta + s:<slide>:m (notes, background, animations, id)
//         + s:<slide>:o:<index> (one slide object with text and position)
// ---------------------------------------------------------------------------

fn split_slides(value: &Value) -> Units {
    let mut units = Units::new();
    let mut meta = value.as_object().cloned().unwrap_or_default();
    if let Some(slides) = meta.remove("slides").and_then(|v| v.as_array().cloned()) {
        for (si, slide) in slides.into_iter().enumerate() {
            let mut sm = slide.as_object().cloned().unwrap_or_default();
            if let Some(objects) = sm.remove("objects").and_then(|v| v.as_array().cloned()) {
                for (oi, obj) in objects.into_iter().enumerate() {
                    units.insert(format!("s:{si}:o:{oi}"), obj);
                }
            }
            units.insert(format!("s:{si}:m"), Value::Object(sm));
        }
    }
    units.insert("meta".to_string(), Value::Object(meta));
    units
}

fn join_slides(units: &Units) -> Value {
    let mut out = match units.get("meta") {
        Some(Value::Object(m)) => m.clone(),
        _ => Map::new(),
    };
    let mut slides: BTreeMap<usize, Map<String, Value>> = BTreeMap::new();
    let mut objects: BTreeMap<usize, Vec<(usize, Value)>> = BTreeMap::new();
    for (k, v) in units {
        if let Some(rest) = k.strip_prefix("s:") {
            let parts: Vec<&str> = rest.split(':').collect();
            if parts.len() == 2 && parts[1] == "m" {
                if let Ok(si) = parts[0].parse::<usize>() {
                    if let Some(m) = v.as_object() {
                        slides.entry(si).or_default().extend(m.clone());
                    }
                }
            } else if parts.len() == 3 && parts[1] == "o" {
                if let (Ok(si), Ok(oi)) = (parts[0].parse::<usize>(), parts[2].parse::<usize>()) {
                    objects.entry(si).or_default().push((oi, v.clone()));
                }
            }
        }
    }
    let mut indices: Vec<usize> = slides.keys().chain(objects.keys()).copied().collect();
    indices.sort_unstable();
    indices.dedup();
    let mut slide_arr = Vec::new();
    for si in indices {
        let mut m = slides.remove(&si).unwrap_or_default();
        let mut list = objects.remove(&si).unwrap_or_default();
        list.sort_by_key(|(i, _)| *i);
        m.insert("objects".to_string(), Value::Array(list.into_iter().map(|(_, v)| v).collect()));
        slide_arr.push(Value::Object(m));
    }
    out.insert("slides".to_string(), Value::Array(slide_arr));
    Value::Object(out)
}


// ---------------------------------------------------------------------------
// Sicheres Rueckgaengig fuer geteilte Sitzungen
// ---------------------------------------------------------------------------

/// One unit change inside a local undo step: value before and after the step.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct StepChange {
    pub key: String,
    pub before: Option<Value>,
    pub after: Option<Value>,
}

/// A local edit batch that can be undone safely while other windows edit too.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
pub struct LocalStep {
    pub changes: Vec<StepChange>,
}

/// Build an undo step from the unit diff of one sent local batch.
pub fn step_from_diff(before_units: &Units, changes: &[Change]) -> LocalStep {
    LocalStep {
        changes: changes
            .iter()
            .map(|c| StepChange {
                key: c.key.clone(),
                before: before_units.get(&c.key).cloned(),
                after: c.value.clone(),
            })
            .collect(),
    }
}

/// Safe undo: revert only units that still hold the value our step left behind.
/// Units changed by another window in the meantime are skipped untouched.
pub fn safe_revert(current_units: &Units, step: &LocalStep) -> Vec<Change> {
    step.changes
        .iter()
        .filter(|c| current_units.get(&c.key) == c.after.as_ref())
        .map(|c| Change { key: c.key.clone(), value: c.before.clone() })
        .collect()
}

/// Safe redo: re-apply only units that still hold the value before our step.
pub fn safe_reapply(current_units: &Units, step: &LocalStep) -> Vec<Change> {
    step.changes
        .iter()
        .filter(|c| current_units.get(&c.key) == c.before.as_ref())
        .map(|c| Change { key: c.key.clone(), value: c.after.clone() })
        .collect()
}

// ---------------------------------------------------------------------------
// Sitzungsspeicher (Wiederverbinden nach Neuladen)
// ---------------------------------------------------------------------------

/// What one browser window remembers in sessionStorage about its session.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct ResumeEntry {
    pub app: String,
    pub sid: String,
    pub role: String,
    #[serde(default)]
    pub ended: bool,
}

pub fn valid_app(app: &str) -> bool {
    matches!(app, KIND_WRITER | KIND_CALC | KIND_SLIDES)
}

pub fn valid_sid(sid: &str) -> bool {
    sid.len() == 4 && sid.bytes().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
}

pub fn encode_resume(app: &str, sid: &str, role: &str, ended: bool) -> String {
    serde_json::to_string(&ResumeEntry {
        app: app.to_string(),
        sid: sid.to_string(),
        role: role.to_string(),
        ended,
    })
    .unwrap_or_default()
}

/// Parse and validate a stored resume entry. Invalid/foreign data returns None.
pub fn decode_resume(text: &str) -> Option<ResumeEntry> {
    let entry: ResumeEntry = serde_json::from_str(text).ok()?;
    if !valid_app(&entry.app) || !valid_sid(&entry.sid) {
        return None;
    }
    if entry.role != "host" && entry.role != "guest" {
        return None;
    }
    Some(entry)
}

/// Can this stored entry automatically resume in the given program?
pub fn can_resume(entry: &ResumeEntry, app: &str) -> bool {
    !entry.ended && entry.app == app && valid_app(app) && valid_sid(&entry.sid)
}


// ---------------------------------------------------------------------------
// P14: Lebenszeichen (Heartbeat) und Fortschritt beim Beitritt
// ---------------------------------------------------------------------------

/// A peer sends a heartbeat about every 2 s; it is stale after about 6 s.
pub const HEARTBEAT_INTERVAL_MS: u64 = 2000;
pub const HEARTBEAT_TIMEOUT_MS: u64 = 6000;

/// True when a peer has not been heard for longer than the timeout.
pub fn peer_is_stale(last_seen_ms: u64, now_ms: u64, timeout_ms: u64) -> bool {
    now_ms.saturating_sub(last_seen_ms) > timeout_ms
}

/// Keys of all peers whose heartbeat is older than the timeout, sorted.
pub fn stale_peers(seen: &BTreeMap<String, u64>, now_ms: u64, timeout_ms: u64) -> Vec<String> {
    seen.iter()
        .filter(|(_, last)| peer_is_stale(**last, now_ms, timeout_ms))
        .map(|(id, _)| id.clone())
        .collect()
}

/// True when a new heartbeat should be sent (at least `interval_ms` since last).
pub fn heartbeat_due(last_beat_ms: u64, now_ms: u64, interval_ms: u64) -> bool {
    now_ms.saturating_sub(last_beat_ms) >= interval_ms
}

/// Integer percentage 0..=100 of `done` out of `total` (floored, capped).
/// An empty total counts as 0 until completion is set explicitly.
pub fn progress_percent(done: usize, total: usize) -> u32 {
    if total == 0 {
        return 0;
    }
    let pct = (done as u128 * 100) / total as u128;
    pct.min(100) as u32
}

/// Split a length into contiguous (start, end) ranges of at most `chunk_size`.
/// The ranges cover 0..total exactly once; empty input yields no ranges.
pub fn chunk_ranges(total: usize, chunk_size: usize) -> Vec<(usize, usize)> {
    if total == 0 || chunk_size == 0 {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mut start = 0usize;
    while start < total {
        let end = (start + chunk_size).min(total);
        out.push((start, end));
        start = end;
    }
    out
}

/// Byte ranges for an UTF-8 string; every boundary is moved back to a valid
/// character boundary so the chunks can be sent as plain text.
pub fn text_chunk_ranges(text: &str, chunk_bytes: usize) -> Vec<(usize, usize)> {
    if text.is_empty() || chunk_bytes == 0 {
        return Vec::new();
    }
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut start = 0usize;
    while start < bytes.len() {
        let mut end = (start + chunk_bytes).min(bytes.len());
        if end < bytes.len() {
            while end > start && !text.is_char_boundary(end) {
                end -= 1;
            }
            if end == start {
                // A single multi-byte character is larger than chunk_bytes.
                end = start + 1;
                while end < bytes.len() && !text.is_char_boundary(end) {
                    end += 1;
                }
            }
        }
        out.push((start, end));
        start = end;
    }
    out
}

/// Fast unit snapshot straight from a Calc workbook (same layout as split_calc
/// on the serialized workbook, without building the whole Value tree first).
pub fn calc_units_from_workbook(wb: &crate::calc::Workbook) -> Units {
    let mut units = Units::new();
    let mut meta = Map::new();
    meta.insert("format".to_string(), Value::String(wb.format.clone()));
    meta.insert("version".to_string(), Value::from(wb.version));
    meta.insert("name".to_string(), Value::String(wb.name.clone()));
    meta.insert("active".to_string(), Value::from(wb.active));
    units.insert("meta".to_string(), Value::Object(meta));
    for (si, sheet) in wb.sheets.iter().enumerate() {
        let mut sm_sheet = sheet.clone();
        sm_sheet.cells.clear();
        if let Ok(mut v) = serde_json::to_value(&sm_sheet) {
            if let Some(obj) = v.as_object_mut() {
                obj.remove("cells");
            }
            units.insert(format!("sm:{si}"), v);
        }
        for ((r, c), cell) in &sheet.cells {
            let mut cm = Map::new();
            if !cell.input.is_empty() {
                cm.insert("input".to_string(), Value::String(cell.input.clone()));
            }
            if !cell.format.is_default() {
                if let Ok(v) = serde_json::to_value(&cell.format) {
                    cm.insert("format".to_string(), v);
                }
            }
            units.insert(format!("c:{si}:{r}:{c}"), Value::Object(cm));
        }
    }
    units
}

// ---------------------------------------------------------------------------
// Tests: merge logic for all three programs
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calc::{Cell, Sheet, Workbook};
    use crate::slides::{Presentation, ShapeKind, Slide, SlideObject};
    use crate::writer::{Document, Paragraph, Run};

    fn para(text: &str) -> Paragraph {
        let mut p = Paragraph::new();
        p.runs.push(Run { text: text.to_string(), bold: true, ..Default::default() });
        p
    }

    fn change_patch(kind: &str, base: &Value, after: &Value) -> Vec<Change> {
        let a = split(kind, base);
        let b = split(kind, after);
        diff(&a, &b)
    }

    fn slide_with_text(id: u32, text: &str, x: f32) -> Slide {
        Slide {
            id,
            notes: String::new(),
            background: None,
            objects: vec![SlideObject {
                id: 1,
                kind: ShapeKind::Text { text: text.to_string(), font: "Calibri".into(), size: 24.0, color: "#000000".into(), bold: false, italic: false, underline: false, align: crate::writer::Align::Left, valign: crate::slides::VAlign::Top, bullet: false, role_is_title: false, role_is_body: false, own_font: false, own_color: false, own_rect: false },
                x,
                y: 10.0,
                w: 300.0,
                h: 80.0,
                fill: None,
                line: None,
                line_width: 2.0,
            }],
            animations: Vec::new(),
        }
    }

    #[test]
    fn split_join_writer_roundtrip() {
        let mut doc = Document::default();
        doc.title = "Test".into();
        doc.paragraphs = vec![para("Eins"), para("Zwei")];
        let value = serde_json::to_value(&doc).unwrap();
        let back = join(KIND_WRITER, &split(KIND_WRITER, &value));
        let doc2: Document = serde_json::from_value(back).unwrap();
        assert_eq!(doc, doc2);
    }

    #[test]
    fn writer_diff_contains_only_one_paragraph() {
        let mut base = Document::default();
        base.paragraphs = vec![para("Eins"), para("Zwei"), para("Drei")];
        let mut after = base.clone();
        after.paragraphs[1] = para("Zwei geändert");
        let v0 = serde_json::to_value(&base).unwrap();
        let v1 = serde_json::to_value(&after).unwrap();
        let changes = change_patch(KIND_WRITER, &v0, &v1);
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].key, "p:1");
        let merged: Document = serde_json::from_value(apply_patch(KIND_WRITER, &v0, &changes)).unwrap();
        assert_eq!(merged.paragraphs[1].text(), "Zwei geändert");
        assert_eq!(merged.paragraphs[0].text(), "Eins");
    }

    #[test]
    fn concurrent_writer_changes_at_different_places_both_survive() {
        let mut base = Document::default();
        base.paragraphs = vec![para("Eins"), para("Zwei"), para("Drei")];
        let v0 = serde_json::to_value(&base).unwrap();
        let mut left = base.clone();
        left.paragraphs[0] = para("Links neu");
        let mut right = base.clone();
        right.paragraphs[2] = para("Rechts neu");
        let p_left = change_patch(KIND_WRITER, &v0, &serde_json::to_value(&left).unwrap());
        let p_right = change_patch(KIND_WRITER, &v0, &serde_json::to_value(&right).unwrap());
        // Beide Fenster empfangen die Änderung des anderen in beliebiger Reihenfolge.
        let merged_a: Document = serde_json::from_value(apply_patch(KIND_WRITER, &serde_json::to_value(&left).unwrap(), &p_right)).unwrap();
        let merged_b: Document = serde_json::from_value(apply_patch(KIND_WRITER, &serde_json::to_value(&right).unwrap(), &p_left)).unwrap();
        for d in [&merged_a, &merged_b] {
            assert_eq!(d.paragraphs[0].text(), "Links neu");
            assert_eq!(d.paragraphs[1].text(), "Zwei");
            assert_eq!(d.paragraphs[2].text(), "Rechts neu");
        }
    }

    #[test]
    fn same_writer_paragraph_last_change_wins() {
        let mut base = Document::default();
        base.paragraphs = vec![para("Alt")];
        let v0 = serde_json::to_value(&base).unwrap();
        let mut a = base.clone();
        a.paragraphs[0] = para("Von links");
        let mut b = base.clone();
        b.paragraphs[0] = para("Von rechts");
        let pa = change_patch(KIND_WRITER, &v0, &serde_json::to_value(&a).unwrap());
        let pb = change_patch(KIND_WRITER, &v0, &serde_json::to_value(&b).unwrap());
        let after_a_then_b = apply_patch(KIND_WRITER, &serde_json::to_value(&a).unwrap(), &pb);
        let d: Document = serde_json::from_value(after_a_then_b).unwrap();
        assert_eq!(d.paragraphs[0].text(), "Von rechts");
    }

    #[test]
    fn calc_patch_keeps_formula_and_other_cells() {
        let mut wb = Workbook::default();
        let mut sh = Sheet::new("Blatt1");
        sh.cells.insert((1, 1), Cell { input: "4".into(), ..Default::default() });
        sh.cells.insert((1, 2), Cell { input: "=A1*3".into(), ..Default::default() });
        wb.sheets = vec![sh];
        let v0 = serde_json::to_value(&wb).unwrap();
        let mut wb2 = wb.clone();
        wb2.sheets[0].cells.insert((2, 1), Cell { input: "=A1+1".into(), ..Default::default() });
        let changes = change_patch(KIND_CALC, &v0, &serde_json::to_value(&wb2).unwrap());
        assert_eq!(changes.len(), 1);
        assert!(changes[0].key.starts_with("c:0:2:1"));
        let merged: Workbook = serde_json::from_value(apply_patch(KIND_CALC, &v0, &changes)).unwrap();
        assert_eq!(merged.sheets[0].cells.get(&(1, 2)).unwrap().input, "=A1*3");
        assert_eq!(merged.sheets[0].cells.get(&(2, 1)).unwrap().input, "=A1+1");
    }

    #[test]
    fn concurrent_calc_cells_merge_both_windows() {
        let mut wb = Workbook::default();
        wb.sheets = vec![Sheet::new("Tabelle1")];
        let v0 = serde_json::to_value(&wb).unwrap();
        let mut left = wb.clone();
        left.sheets[0].cells.insert((1, 1), Cell { input: "10".into(), ..Default::default() });
        let mut right = wb.clone();
        right.sheets[0].cells.insert((3, 2), Cell { input: "=A1*2".into(), ..Default::default() });
        let pl = change_patch(KIND_CALC, &v0, &serde_json::to_value(&left).unwrap());
        let pr = change_patch(KIND_CALC, &v0, &serde_json::to_value(&right).unwrap());
        let ma: Workbook = serde_json::from_value(apply_patch(KIND_CALC, &serde_json::to_value(&left).unwrap(), &pr)).unwrap();
        let mb: Workbook = serde_json::from_value(apply_patch(KIND_CALC, &serde_json::to_value(&right).unwrap(), &pl)).unwrap();
        for m in [&ma, &mb] {
            assert_eq!(m.sheets[0].cells.get(&(1, 1)).unwrap().input, "10");
            assert_eq!(m.sheets[0].cells.get(&(3, 2)).unwrap().input, "=A1*2");
        }
    }

    #[test]
    fn slides_split_join_roundtrip_and_one_object_patch() {
        let p = Presentation {
            title: "Vortrag".into(),
            slides: vec![slide_with_text(1, "Titel", 24.0), slide_with_text(2, "Zweite", 48.0)],
            next_id: 3,
            ..Default::default()
        };
        let v0 = serde_json::to_value(&p).unwrap();
        let back: Presentation = serde_json::from_value(join(KIND_SLIDES, &split(KIND_SLIDES, &v0))).unwrap();
        assert_eq!(p, back);
        let mut p2 = p.clone();
        p2.slides[1].objects[0].x = 120.0;
        let changes = change_patch(KIND_SLIDES, &v0, &serde_json::to_value(&p2).unwrap());
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].key, "s:1:o:0");
    }

    #[test]
    fn concurrent_slides_text_and_position_both_survive() {
        let mut p = Presentation::default();
        p.slides = vec![slide_with_text(1, "Start", 24.0)];
        let mut p_more = p.clone();
        p_more.slides[0].objects.push(SlideObject {
            id: 2,
            kind: ShapeKind::Rect { radius: 0.0 },
            x: 5.0, y: 5.0, w: 100.0, h: 50.0,
            fill: Some("#ff0000".into()), line: None, line_width: 2.0,
        });
        // Basis mit zwei Objekten, dann ändert links den Text, rechts die Position.
        let v0 = serde_json::to_value(&p_more).unwrap();
        let mut left = p_more.clone();
        left.slides[0].objects[0].set_text("Neu links".into());
        let mut right = p_more.clone();
        right.slides[0].objects[1].x = 80.0;
        let pl = change_patch(KIND_SLIDES, &v0, &serde_json::to_value(&left).unwrap());
        let pr = change_patch(KIND_SLIDES, &v0, &serde_json::to_value(&right).unwrap());
        let ma: Presentation = serde_json::from_value(apply_patch(KIND_SLIDES, &serde_json::to_value(&left).unwrap(), &pr)).unwrap();
        let mb: Presentation = serde_json::from_value(apply_patch(KIND_SLIDES, &serde_json::to_value(&right).unwrap(), &pl)).unwrap();
        for m in [&ma, &mb] {
            assert_eq!(m.slides[0].objects[0].text(), "Neu links");
            assert_eq!(m.slides[0].objects[0].x, 24.0);
            assert_eq!(m.slides[0].objects[1].x, 80.0);
        }
    }

    #[test]
    fn deleting_units_is_sent_and_applied() {
        let mut base = Document::default();
        base.paragraphs = vec![para("Eins"), para("Zwei"), para("Drei")];
        let v0 = serde_json::to_value(&base).unwrap();
        let mut after = base.clone();
        after.paragraphs.remove(1);
        let changes = change_patch(KIND_WRITER, &v0, &serde_json::to_value(&after).unwrap());
        assert!(changes.iter().any(|c| c.key == "p:2" && c.value.is_none()));
        let merged: Document = serde_json::from_value(apply_patch(KIND_WRITER, &v0, &changes)).unwrap();
        assert_eq!(merged.paragraphs.len(), 2);
        assert_eq!(merged.paragraphs[1].text(), "Drei");
    }

    #[test]
    fn calc_formula_kept_when_cell_changed_elsewhere() {
        let mut wb = Workbook::default();
        let mut sh = Sheet::new("Tabelle1");
        sh.cells.insert((1, 1), Cell { input: "2".into(), ..Default::default() });
        sh.cells.insert((2, 1), Cell { input: "=A1+5".into(), ..Default::default() });
        wb.sheets = vec![sh];
        let v0 = serde_json::to_value(&wb).unwrap();
        let units = split(KIND_CALC, &v0);
        let changes = vec![
            Change { key: "c:0:1:1".into(), value: Some(serde_json::to_value(Cell { input: "7".into(), ..Default::default() }).unwrap()) },
        ];
        let merged: Workbook = serde_json::from_value(join(KIND_CALC, &apply_units(&units, &changes))).unwrap();
        assert_eq!(merged.sheets[0].cells.get(&(1, 1)).unwrap().input, "7");
        assert_eq!(merged.sheets[0].cells.get(&(2, 1)).unwrap().input, "=A1+5", "Formel bleibt unverändert erhalten");
    }
    #[test]
    fn safe_revert_restores_own_units_only_when_unchanged() {
        let mut base = BTreeMap::new();
        base.insert("p:0".to_string(), serde_json::json!("alt"));
        base.insert("p:1".to_string(), serde_json::json!("bleibt"));
        let after = vec![
            Change { key: "p:0".into(), value: Some(serde_json::json!("neu")) },
        ];
        let step = step_from_diff(&base, &after);
        let current = apply_units(&base, &after);
        let rev = safe_revert(&current, &step);
        assert_eq!(rev.len(), 1);
        assert_eq!(rev[0].key, "p:0");
        assert_eq!(rev[0].value, Some(serde_json::json!("alt")));
    }

    #[test]
    fn safe_revert_skips_foreign_changed_unit() {
        let mut base = BTreeMap::new();
        base.insert("p:0".to_string(), serde_json::json!("alt"));
        let step = step_from_diff(&base, &[Change { key: "p:0".into(), value: Some(serde_json::json!("meins")) }]);
        let mut current = apply_units(&base, &[Change { key: "p:0".into(), value: Some(serde_json::json!("meins")) }]);
        // Ein anderes Fenster hat dieselbe Stelle danach geaendert.
        current.insert("p:0".to_string(), serde_json::json!("fremd"));
        let rev = safe_revert(&current, &step);
        assert!(rev.is_empty(), "fremde Aenderung darf nicht ueberschrieben werden");
    }

    #[test]
    fn safe_revert_mixed_skips_only_foreign_spot() {
        let mut base = BTreeMap::new();
        base.insert("p:0".to_string(), serde_json::json!("A0"));
        base.insert("p:1".to_string(), serde_json::json!("B0"));
        let changes = vec![
            Change { key: "p:0".into(), value: Some(serde_json::json!("A1")) },
            Change { key: "p:1".into(), value: Some(serde_json::json!("B1")) },
        ];
        let step = step_from_diff(&base, &changes);
        let mut current = apply_units(&base, &changes);
        current.insert("p:1".to_string(), serde_json::json!("B-fremd"));
        let rev = safe_revert(&current, &step);
        assert_eq!(rev.len(), 1);
        assert_eq!(rev[0].key, "p:0");
        let reverted = apply_units(&current, &rev);
        assert_eq!(reverted.get("p:0").unwrap(), &serde_json::json!("A0"));
        assert_eq!(reverted.get("p:1").unwrap(), &serde_json::json!("B-fremd"));
    }

    #[test]
    fn safe_reapply_after_revert_and_skips_foreign() {
        let mut base = BTreeMap::new();
        base.insert("c:0:1:1".to_string(), serde_json::json!({"input":"1"}));
        base.insert("c:0:2:1".to_string(), serde_json::json!({"input":"2"}));
        let changes = vec![
            Change { key: "c:0:1:1".into(), value: Some(serde_json::json!({"input":"10"})) },
            Change { key: "c:0:2:1".into(), value: Some(serde_json::json!({"input":"20"})) },
        ];
        let step = step_from_diff(&base, &changes);
        let edited = apply_units(&base, &changes);
        let rev = safe_revert(&edited, &step);
        let after_undo = apply_units(&edited, &rev);
        assert_eq!(after_undo, base);
        let redo = safe_reapply(&after_undo, &step);
        assert_eq!(redo.len(), 2);
        let after_redo = apply_units(&after_undo, &redo);
        assert_eq!(after_redo.get("c:0:1:1").unwrap()["input"], "10");
        // Fremde Aenderung vor dem Wiederholen: diese Zelle wird uebersprungen.
        let mut foreign = after_undo.clone();
        foreign.insert("c:0:2:1".to_string(), serde_json::json!({"input":"99"}));
        let redo2 = safe_reapply(&foreign, &step);
        assert_eq!(redo2.len(), 1);
        assert_eq!(redo2[0].key, "c:0:1:1");
        let after_redo2 = apply_units(&foreign, &redo2);
        assert_eq!(after_redo2.get("c:0:2:1").unwrap()["input"], "99");
    }

    #[test]
    fn undo_steps_on_same_unit_chain_correctly() {
        let mut u0 = BTreeMap::new();
        u0.insert("p:0".to_string(), serde_json::json!("0"));
        let step1 = step_from_diff(&u0, &[Change { key: "p:0".into(), value: Some(serde_json::json!("1")) }]);
        let u1 = apply_units(&u0, &[Change { key: "p:0".into(), value: Some(serde_json::json!("1")) }]);
        let step2 = step_from_diff(&u1, &[Change { key: "p:0".into(), value: Some(serde_json::json!("2")) }]);
        let u2 = apply_units(&u1, &[Change { key: "p:0".into(), value: Some(serde_json::json!("2")) }]);
        let r2 = safe_revert(&u2, &step2);
        let back1 = apply_units(&u2, &r2);
        assert_eq!(back1.get("p:0").unwrap(), &serde_json::json!("1"));
        let r1 = safe_revert(&back1, &step1);
        let back0 = apply_units(&back1, &r1);
        assert_eq!(back0.get("p:0").unwrap(), &serde_json::json!("0"));
    }

    #[test]
    fn resume_entry_roundtrip_host_and_guest() {
        let text = encode_resume(KIND_WRITER, "K7QF", "host", false);
        let e = decode_resume(&text).expect("gueltiger Eintrag");
        assert_eq!(e.app, KIND_WRITER);
        assert_eq!(e.sid, "K7QF");
        assert_eq!(e.role, "host");
        assert!(!e.ended);
        assert!(can_resume(&e, KIND_WRITER));
        let g = decode_resume(&encode_resume(KIND_CALC, "AB12", "guest", false)).unwrap();
        assert_eq!(g.role, "guest");
        assert!(can_resume(&g, KIND_CALC));
        assert!(!can_resume(&g, KIND_WRITER));
    }

    #[test]
    fn resume_entry_rejects_invalid_or_foreign_data() {
        assert!(decode_resume("kein json").is_none());
        assert!(decode_resume("{\"app\":\"writer\",\"sid\":\"K7Q\",\"role\":\"host\"}").is_none());
        assert!(decode_resume("{\"app\":\"writer\",\"sid\":\"k7qf\",\"role\":\"host\"}").is_none());
        assert!(decode_resume("{\"app\":\"writer\",\"sid\":\"K7QF\",\"role\":\"admin\"}").is_none());
        assert!(decode_resume("{\"app\":\"pdf\",\"sid\":\"K7QF\",\"role\":\"guest\"}").is_none());
    }

    #[test]
    fn resume_entry_ended_is_not_auto_resumed() {
        let text = encode_resume(KIND_SLIDES, "ZZ99", "guest", true);
        let e = decode_resume(&text).unwrap();
        assert!(e.ended);
        assert!(!can_resume(&e, KIND_SLIDES));
        assert_eq!(e.sid, "ZZ99");
    }

    #[test]
    fn resume_safe_undo_writer_keeps_formatting_and_foreign_para() {
        let mut base = Document::default();
        base.paragraphs = vec![para("Eins"), para("Zwei")];
        let before = split(KIND_WRITER, &serde_json::to_value(&base).unwrap());
        let mut mine = base.clone();
        mine.paragraphs[0] = para("Meins");
        let changes = diff(&before, &split(KIND_WRITER, &serde_json::to_value(&mine).unwrap()));
        let step = step_from_diff(&before, &changes);
        let mut current = split(KIND_WRITER, &serde_json::to_value(&mine).unwrap());
        // Fremdes Fenster aendert Absatz 2, nachdem unser Schritt gesendet wurde.
        let mut foreign_doc = mine.clone();
        foreign_doc.paragraphs[1] = para("Fremd");
        current = split(KIND_WRITER, &serde_json::to_value(&foreign_doc).unwrap());
        let rev = safe_revert(&current, &step);
        let merged: Document = serde_json::from_value(join(KIND_WRITER, &apply_units(&current, &rev))).unwrap();
        assert_eq!(merged.paragraphs[0].text(), "Eins");
        assert_eq!(merged.paragraphs[1].text(), "Fremd");
    }

    #[test]
    fn heartbeat_stale_boundary_is_six_seconds() {
        assert!(!peer_is_stale(1000, 7000, HEARTBEAT_TIMEOUT_MS));
        assert!(peer_is_stale(1000, 7001, HEARTBEAT_TIMEOUT_MS));
        assert!(peer_is_stale(0, 6001, HEARTBEAT_TIMEOUT_MS));
        assert!(!peer_is_stale(5000, 4000, HEARTBEAT_TIMEOUT_MS));
    }

    #[test]
    fn stale_peers_lists_only_old_peers_in_order() {
        let mut seen = BTreeMap::new();
        seen.insert("B".to_string(), 1000u64);
        seen.insert("A".to_string(), 1000u64);
        seen.insert("C".to_string(), 5500u64);
        seen.insert("D".to_string(), 500u64);
        let stale = stale_peers(&seen, 7001, HEARTBEAT_TIMEOUT_MS);
        assert_eq!(stale, vec!["A".to_string(), "B".to_string(), "D".to_string()]);
        let stale2 = stale_peers(&seen, 7000, HEARTBEAT_TIMEOUT_MS);
        assert_eq!(stale2, vec!["D".to_string()]);
    }

    #[test]
    fn heartbeat_due_uses_interval() {
        assert!(!heartbeat_due(1000, 2999, HEARTBEAT_INTERVAL_MS));
        assert!(heartbeat_due(1000, 3000, HEARTBEAT_INTERVAL_MS));
        assert!(heartbeat_due(1000, 9000, HEARTBEAT_INTERVAL_MS));
        assert!(heartbeat_due(0, 2000, HEARTBEAT_INTERVAL_MS));
    }

    #[test]
    fn progress_percent_is_floored_and_capped() {
        assert_eq!(progress_percent(0, 100), 0);
        assert_eq!(progress_percent(40, 100), 40);
        assert_eq!(progress_percent(1, 3), 33);
        assert_eq!(progress_percent(99, 100), 99);
        assert_eq!(progress_percent(100, 100), 100);
        assert_eq!(progress_percent(150, 100), 100);
        assert_eq!(progress_percent(5, 0), 0);
    }

    #[test]
    fn progress_percent_monotonic_over_chunks() {
        let total = 1_000_000usize;
        let chunks = chunk_ranges(total, 250_000);
        let mut last = 0;
        let mut done = 0;
        for (start, end) in &chunks {
            assert_eq!(done, *start);
            done = *end;
            let p = progress_percent(done, total);
            assert!(p >= last);
            last = p;
        }
        assert_eq!(done, total);
        assert_eq!(last, 100);
        assert_eq!(progress_percent(400_000, total), 40);
    }

    #[test]
    fn chunk_ranges_cover_everything_once() {
        assert!(chunk_ranges(0, 100).is_empty());
        assert!(chunk_ranges(100, 0).is_empty());
        assert_eq!(chunk_ranges(10, 100), vec![(0, 10)]);
        let ranges = chunk_ranges(10, 3);
        assert_eq!(ranges, vec![(0, 3), (3, 6), (6, 9), (9, 10)]);
        let mut pos = 0;
        for (s, e) in ranges {
            assert_eq!(s, pos);
            assert!(e > s);
            pos = e;
        }
        assert_eq!(pos, 10);
    }

    #[test]
    fn text_chunks_respect_utf8_boundaries() {
        let text = "Grüße … 50.000 Zeilen";
        let ranges = text_chunk_ranges(text, 4);
        let mut rebuilt = String::new();
        for (s, e) in &ranges {
            assert!(text.is_char_boundary(*s));
            assert!(text.is_char_boundary(*e));
            assert!(*e - *s <= 4);
            rebuilt.push_str(&text[*s..*e]);
        }
        assert_eq!(rebuilt, text);
        assert!(text_chunk_ranges("", 4).is_empty());
        assert!(text_chunk_ranges("abc", 0).is_empty());
    }

    #[test]
    fn calc_units_from_workbook_matches_split() {
        let mut wb = crate::calc::Workbook::default();
        wb.name = "Test".into();
        let mut cell = crate::calc::Cell::default();
        cell.input = "=A1*2".into();
        wb.sheets[0].cells.insert((2, 1), cell);
        let mut plain = crate::calc::Cell::default();
        plain.input = "Hallo".into();
        wb.sheets[0].cells.insert((1, 1), plain);
        wb.sheets[0].col_widths.insert(1, 120.0);
        let direct = calc_units_from_workbook(&wb);
        let value = serde_json::to_value(&wb).unwrap();
        let split = split(KIND_CALC, &value);
        assert_eq!(direct, split);
        assert_eq!(join(KIND_CALC, &direct), value);
    }

}
