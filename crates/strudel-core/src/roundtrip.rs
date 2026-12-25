//! Rundlauf-Test: Office-Datei importieren, als Office-Datei exportieren,
//! wieder importieren und vergleichen. Alle Abweichungen werden als Liste
//! zurückgegeben; eine leere Liste heißt: Der Rundlauf ist verlustfrei.

use crate::calc::{CellFormat, Sheet, Workbook};
use crate::docx;
use crate::pptx;
use crate::slides::{Presentation, ShapeKind, SlideObject};
use crate::writer::{Document, ListKind};
use crate::xlsx;
use crate::Imported;

/// Ergebnis eines Rundlaufs.
#[derive(Debug, Clone)]
pub struct Report {
    pub name: String,
    pub kind: &'static str,
    pub export_ext: &'static str,
    pub exported_bytes: usize,
    pub deviations: Vec<String>,
}

fn near(a: f32, b: f32, tol: f32) -> bool {
    (a - b).abs() <= tol
}

fn norm_color(c: &Option<String>) -> Option<String> {
    match c {
        Some(v) if v.eq_ignore_ascii_case("#000000") => None,
        Some(v) => Some(v.to_ascii_lowercase()),
        None => None,
    }
}

fn norm_font(f: &Option<String>) -> Option<String> {
    f.as_ref().map(|v| v.to_ascii_lowercase())
}

/// Vergleicht zwei Writer-Dokumente (Original und nach dem Rundlauf).
pub fn compare_docx(a: &Document, b: &Document) -> Vec<String> {
    let mut d = Vec::new();
    if a.title != b.title {
        d.push(format!("Titel: „{}“ -> „{}“", a.title, b.title));
    }
    if !a.font_family.eq_ignore_ascii_case(&b.font_family) {
        d.push(format!("Standardschrift: {} -> {}", a.font_family, b.font_family));
    }
    if !near(a.font_size, b.font_size, 0.01) {
        d.push(format!("Standardschriftgröße: {} -> {}", a.font_size, b.font_size));
    }
    for (label, x, y) in [
        ("Seitenbreite", a.page.width, b.page.width),
        ("Seitenhöhe", a.page.height, b.page.height),
        ("Rand oben", a.page.margin_top, b.page.margin_top),
        ("Rand rechts", a.page.margin_right, b.page.margin_right),
        ("Rand unten", a.page.margin_bottom, b.page.margin_bottom),
        ("Rand links", a.page.margin_left, b.page.margin_left),
    ] {
        if !near(x, y, 0.05) {
            d.push(format!("{label}: {x} -> {y} px"));
        }
    }
    if a.header != b.header {
        d.push(format!("Kopfzeile: „{}“ -> „{}“", a.header, b.header));
    }
    if a.footer != b.footer {
        d.push(format!("Fußzeile: „{}“ -> „{}“", a.footer, b.footer));
    }
    if a.page_numbers != b.page_numbers {
        d.push(format!("Seitenzahl in der Fußzeile: {} -> {}", a.page_numbers, b.page_numbers));
    }
    if a.columns != b.columns {
        d.push(format!("Spalten: {} -> {}", a.columns, b.columns));
    }
    if a.textboxes.len() != b.textboxes.len() {
        d.push(format!("Textfelder: {} -> {}", a.textboxes.len(), b.textboxes.len()));
    }
    for (i, (ta, tb)) in a.textboxes.iter().zip(b.textboxes.iter()).enumerate() {
        if ta.text != tb.text {
            d.push(format!("Textfeld {i}: Text „{}“ -> „{}“", ta.text, tb.text));
        }
        if !near(ta.x, tb.x, 0.05) || !near(ta.y, tb.y, 0.05) || !near(ta.w, tb.w, 0.05) || !near(ta.h, tb.h, 0.05) {
            d.push(format!("Textfeld {i}: Lage {}×{} @({},{}) -> {}×{} @({},{})", ta.w, ta.h, ta.x, ta.y, tb.w, tb.h, tb.x, tb.y));
        }
        if norm_color(&ta.border) != norm_color(&tb.border) {
            d.push(format!("Textfeld {i}: Rahmen {:?} -> {:?}", ta.border, tb.border));
        }
        if norm_color(&ta.fill) != norm_color(&tb.fill) {
            d.push(format!("Textfeld {i}: Füllung {:?} -> {:?}", ta.fill, tb.fill));
        }
    }
    if a.shapes.len() != b.shapes.len() {
        d.push(format!("Formen: {} -> {}", a.shapes.len(), b.shapes.len()));
    }
    for (i, (sa, sb)) in a.shapes.iter().zip(b.shapes.iter()).enumerate() {
        if sa.kind != sb.kind {
            d.push(format!("Form {i}: Art {} -> {}", sa.kind, sb.kind));
        }
        if !near(sa.x, sb.x, 0.05) || !near(sa.y, sb.y, 0.05) || !near(sa.w, sb.w, 0.05) || !near(sa.h, sb.h, 0.05) {
            d.push(format!("Form {i}: Lage {}×{} @({},{}) -> {}×{} @({},{})", sa.w, sa.h, sa.x, sa.y, sb.w, sb.h, sb.x, sb.y));
        }
        if norm_color(&Some(sa.fill.clone())) != norm_color(&Some(sb.fill.clone())) {
            d.push(format!("Form {i}: Füllung {:?} -> {:?}", sa.fill, sb.fill));
        }
        if norm_color(&Some(sa.line.clone())) != norm_color(&Some(sb.line.clone())) {
            d.push(format!("Form {i}: Linie {:?} -> {:?}", sa.line, sb.line));
        }
    }
    if a.paragraphs.len() != b.paragraphs.len() {
        d.push(format!("Absatzzahl: {} -> {}", a.paragraphs.len(), b.paragraphs.len()));
    }
    for (i, (pa, pb)) in a.paragraphs.iter().zip(b.paragraphs.iter()).enumerate() {
        let ta = pa.text();
        let tb = pb.text();
        if ta != tb {
            let short = |t: &str| t.chars().take(40).collect::<String>();
            d.push(format!("Absatz {i}: Text „{}“ -> „{}“", short(&ta), short(&tb)));
            continue;
        }
        let sa = pa.style.as_deref().filter(|s| *s != "normal");
        let sb = pb.style.as_deref().filter(|s| *s != "normal");
        if sa != sb {
            d.push(format!("Absatz {i}: Formatvorlage {:?} -> {:?}", sa, sb));
        }
        if pa.align != pb.align {
            d.push(format!("Absatz {i}: Ausrichtung {:?} -> {:?}", pa.align, pb.align));
        }
        if pa.list != pb.list || pa.indent != pb.indent {
            d.push(format!("Absatz {i}: Liste {:?}/{} -> {:?}/{}", pa.list, pa.indent, pb.list, pb.indent));
        }
        if pa.break_before != pb.break_before {
            d.push(format!("Absatz {i}: Seitenumbruch davor {} -> {}", pa.break_before, pb.break_before));
        }
        if norm_color(&pa.border) != norm_color(&pb.border) {
            d.push(format!("Absatz {i}: Rahmen {:?} -> {:?}", pa.border, pb.border));
        }
        if pa.runs.len() != pb.runs.len() {
            d.push(format!("Absatz {i}: Textstücke {} -> {}", pa.runs.len(), pb.runs.len()));
            continue;
        }
        for (j, (ra, rb)) in pa.runs.iter().zip(pb.runs.iter()).enumerate() {
            if ra.text != rb.text {
                d.push(format!("Absatz {i}, Stück {j}: Text weicht ab"));
            }
            if ra.bold != rb.bold || ra.italic != rb.italic || ra.underline != rb.underline || ra.strike != rb.strike {
                d.push(format!(
                    "Absatz {i}, Stück {j}: Fett/Kursiv/Unterstrichen/Durchgestrichen {:?} -> {:?}",
                    (ra.bold, ra.italic, ra.underline, ra.strike),
                    (rb.bold, rb.italic, rb.underline, rb.strike)
                ));
            }
            if norm_color(&ra.color) != norm_color(&rb.color) {
                d.push(format!("Absatz {i}, Stück {j}: Farbe {:?} -> {:?}", ra.color, rb.color));
            }
            if norm_color(&ra.highlight) != norm_color(&rb.highlight) {
                d.push(format!("Absatz {i}, Stück {j}: Hervorhebung {:?} -> {:?}", ra.highlight, rb.highlight));
            }
            if norm_font(&ra.font) != norm_font(&rb.font) {
                d.push(format!("Absatz {i}, Stück {j}: Schriftart {:?} -> {:?}", ra.font, rb.font));
            }
            match (ra.size, rb.size) {
                (None, None) => {}
                (Some(x), Some(y)) if near(x, y, 0.01) => {}
                _ => d.push(format!("Absatz {i}, Stück {j}: Schriftgröße {:?} -> {:?}", ra.size, rb.size)),
            }
            match (&ra.image, &rb.image) {
                (None, None) => {}
                (Some(x), Some(y)) => {
                    if x != y {
                        d.push(format!("Absatz {i}, Stück {j}: Bildinhalt weicht ab"));
                    }
                    if !near(ra.size.unwrap_or(0.0), rb.size.unwrap_or(0.0), 0.05) {
                        d.push(format!("Absatz {i}, Stück {j}: Bildbreite {:?} -> {:?}", ra.size, rb.size));
                    }
                    if ra.image_wrap() != rb.image_wrap() {
                        d.push(format!("Absatz {i}, Stück {j}: Bildumbruch {} -> {}", ra.image_wrap(), rb.image_wrap()));
                    }
                    let (xa, ya) = ra.image_pos();
                    let (xb, yb) = rb.image_pos();
                    if !near(xa, xb, 0.5) || !near(ya, yb, 0.5) {
                        d.push(format!("Absatz {i}, Stück {j}: Bildversatz ({xa}, {ya}) -> ({xb}, {yb})"));
                    }
                }
                _ => d.push(format!("Absatz {i}, Stück {j}: Bild fehlt nach dem Rundlauf")),
            }
        }
    }
    if a.tables.len() != b.tables.len() {
        d.push(format!("Tabellenzahl: {} -> {}", a.tables.len(), b.tables.len()));
    }
    for (i, (ta, tb)) in a.tables.iter().zip(b.tables.iter()).enumerate() {
        if ta.after != tb.after {
            d.push(format!("Tabelle {i}: Position nach Absatz {} -> {}", ta.after, tb.after));
        }
        if ta.header != tb.header {
            d.push(format!("Tabelle {i}: Kopfzeile {} -> {}", ta.header, tb.header));
        }
        if ta.rows != tb.rows {
            d.push(format!("Tabelle {i}: Zellen weichen ab ({} -> {} Zeilen)", ta.rows.len(), tb.rows.len()));
        }
        if ta.merges != tb.merges {
            d.push(format!("Tabelle {i}: verbundene Zellen {:?} -> {:?}", ta.merges, tb.merges));
        }
        if ta.border != tb.border {
            d.push(format!("Tabelle {i}: Rahmen {:?} -> {:?}", ta.border, tb.border));
        }
        if ta.repeat_header != tb.repeat_header {
            d.push(format!("Tabelle {i}: Kopfzeile wiederholen {} -> {}", ta.repeat_header, tb.repeat_header));
        }
    }
    d
}

fn compare_fmt(a: &CellFormat, b: &CellFormat) -> Vec<String> {
    let mut d = Vec::new();
    if a.bold != b.bold || a.italic != b.italic || a.underline != b.underline {
        d.push(format!("Schrift {:?} -> {:?}", (a.bold, a.italic, a.underline), (b.bold, b.italic, b.underline)));
    }
    if a.font != b.font {
        d.push(format!("Schriftart {:?} -> {:?}", a.font, b.font));
    }
    if a.font_size != b.font_size {
        d.push(format!("Schriftgröße {:?} -> {:?}", a.font_size, b.font_size));
    }
    if norm_color(&a.color) != norm_color(&b.color) {
        d.push(format!("Schriftfarbe {:?} -> {:?}", a.color, b.color));
    }
    if norm_color(&a.fill) != norm_color(&b.fill) {
        d.push(format!("Füllung {:?} -> {:?}", a.fill, b.fill));
    }
    if a.align != b.align {
        d.push(format!("Ausrichtung {:?} -> {:?}", a.align, b.align));
    }
    if a.number != b.number {
        d.push(format!("Zahlenformat {:?} -> {:?}", a.number, b.number));
    }
    if a.wrap != b.wrap {
        d.push(format!("Zeilenumbruch {} -> {}", a.wrap, b.wrap));
    }
    if a.border != b.border {
        d.push(format!("Rahmen {} -> {}", a.border, b.border));
    }
    d
}

/// Vergleicht zwei Calc-Arbeitsmappen.
pub fn compare_xlsx(a: &Workbook, b: &Workbook) -> Vec<String> {
    let mut d = Vec::new();
    if a.name != b.name {
        d.push(format!("Name: „{}“ -> „{}“", a.name, b.name));
    }
    if a.active != b.active {
        d.push(format!("aktives Blatt: {} -> {}", a.active, b.active));
    }
    if a.sheets.len() != b.sheets.len() {
        d.push(format!("Blattzahl: {} -> {}", a.sheets.len(), b.sheets.len()));
        return d;
    }
    for (i, (sa, sb)) in a.sheets.iter().zip(b.sheets.iter()).enumerate() {
        let label = format!("Blatt {} („{}“)", i + 1, sa.name);
        if sa.name != sb.name {
            d.push(format!("{label}: Name „{}“ -> „{}“", sa.name, sb.name));
        }
        // Zellen
        let mut keys: Vec<(u32, u32)> = sa.cells.keys().copied().collect();
        for k in sb.cells.keys() {
            if !sa.cells.contains_key(k) {
                keys.push(*k);
            }
        }
        keys.sort();
        let mut cell_diffs = 0usize;
        for k in &keys {
            let ca = sa.cells.get(k);
            let cb = sb.cells.get(k);
            match (ca, cb) {
                (Some(x), Some(y)) => {
                    if x.input != y.input {
                        cell_diffs += 1;
                        if cell_diffs <= 5 {
                            d.push(format!("{label}, Zelle R{}C{}: Wert „{}“ -> „{}“", k.0, k.1, x.input, y.input));
                        }
                    } else {
                        for m in compare_fmt(&x.format, &y.format) {
                            cell_diffs += 1;
                            if cell_diffs <= 5 {
                                d.push(format!("{label}, Zelle R{}C{}: {m}", k.0, k.1));
                            }
                        }
                    }
                }
                (Some(x), None) => {
                    cell_diffs += 1;
                    if cell_diffs <= 5 {
                        d.push(format!("{label}, Zelle R{}C{}: „{}“ fehlt nach dem Rundlauf", k.0, k.1, x.input));
                    }
                }
                (None, Some(y)) => {
                    cell_diffs += 1;
                    if cell_diffs <= 5 {
                        d.push(format!("{label}, Zelle R{}C{}: „{}“ ist neu", k.0, k.1, y.input));
                    }
                }
                _ => {}
            }
        }
        if cell_diffs > 5 {
            d.push(format!("{label}: insgesamt {cell_diffs} abweichende Zellen"));
        }
        // Spaltenbreiten
        let mut cols: Vec<u32> = sa.col_widths.keys().copied().collect();
        for c in sb.col_widths.keys() {
            if !sa.col_widths.contains_key(c) {
                cols.push(*c);
            }
        }
        cols.sort();
        let mut width_diffs = 0usize;
        for c in cols {
            let wa = sa.column_width(c);
            let wb = sb.column_width(c);
            if !near(wa, wb, 0.51) {
                width_diffs += 1;
                if width_diffs <= 5 {
                    d.push(format!("{label}, Spalte {c}: Breite {wa} -> {wb} px"));
                }
            }
        }
        // Verbundene Zellen und Druckbereich
        let mut ma = sa.merges.clone();
        let mut mb = sb.merges.clone();
        ma.sort();
        mb.sort();
        if ma != mb {
            d.push(format!("{label}: verbundene Zellen {:?} -> {:?}", sa.merges, sb.merges));
        }
        if sa.print_area != sb.print_area {
            d.push(format!("{label}: Druckbereich {:?} -> {:?}", sa.print_area, sb.print_area));
        }
        // Zeilenhöhen (Pixel, Toleranz 0,2 px wegen Rundung auf Punkt)
        let mut rows: Vec<u32> = sa.row_heights.keys().chain(sb.row_heights.keys()).copied().collect();
        rows.sort();
        rows.dedup();
        for r in rows {
            let ha = sa.row_height(r);
            let hb = sb.row_height(r);
            if (ha - hb).abs() > 0.2 {
                d.push(format!("{label}, Zeile {r}: Höhe {ha} -> {hb} px"));
            }
        }
        // Formen
        if sa.shapes.len() != sb.shapes.len() {
            d.push(format!("{label}: Formen {} -> {}", sa.shapes.len(), sb.shapes.len()));
        }
        for (j, (xa, xb)) in sa.shapes.iter().zip(sb.shapes.iter()).enumerate() {
            if xa.kind != xb.kind {
                d.push(format!("{label}, Form {}: Art {} -> {}", j + 1, xa.kind, xb.kind));
            }
            if !near(xa.x, xb.x, 0.05) || !near(xa.y, xb.y, 0.05) || !near(xa.w, xb.w, 0.05) || !near(xa.h, xb.h, 0.05) {
                d.push(format!("{label}, Form {}: Lage {}×{} @({},{}) -> {}×{} @({},{})", j + 1, xa.w, xa.h, xa.x, xa.y, xb.w, xb.h, xb.x, xb.y));
            }
            if norm_color(&Some(xa.fill.clone())) != norm_color(&Some(xb.fill.clone())) {
                d.push(format!("{label}, Form {}: Füllung {:?} -> {:?}", j + 1, xa.fill, xb.fill));
            }
            if norm_color(&Some(xa.line.clone())) != norm_color(&Some(xb.line.clone())) {
                d.push(format!("{label}, Form {}: Linie {:?} -> {:?}", j + 1, xa.line, xb.line));
            }
        }
        // Diagramme
        if sa.charts.len() != sb.charts.len() {
            d.push(format!("{label}: Diagramme {} -> {}", sa.charts.len(), sb.charts.len()));
        }
        for (j, (xa, xb)) in sa.charts.iter().zip(sb.charts.iter()).enumerate() {
            if xa.r0 != xb.r0 || xa.c0 != xb.c0 || xa.r1 != xb.r1 || xa.c1 != xb.c1 {
                d.push(format!("{label}, Diagramm {}: Bereich R{}C{}:R{}C{} -> R{}C{}:R{}C{}", j + 1, xa.r0, xa.c0, xa.r1, xa.c1, xb.r0, xb.c0, xb.r1, xb.c1));
            }
            if xa.kind != xb.kind {
                d.push(format!("{label}, Diagramm {}: Art {} -> {}", j + 1, xa.kind, xb.kind));
            }
            if !near(xa.x, xb.x, 0.05) || !near(xa.y, xb.y, 0.05) || !near(xa.w, xb.w, 0.05) || !near(xa.h, xb.h, 0.05) {
                d.push(format!("{label}, Diagramm {}: Lage {}×{} @({},{}) -> {}×{} @({},{})", j + 1, xa.w, xa.h, xa.x, xa.y, xb.w, xb.h, xb.x, xb.y));
            }
            if xa.title != xb.title {
                d.push(format!("{label}, Diagramm {}: Titel „{}“ -> „{}“", j + 1, xa.title, xb.title));
            }
        }
        // Bedingte Formatierungen
        if sa.conditionals.len() != sb.conditionals.len() {
            d.push(format!("{label}: bedingte Formatierungen {} -> {}", sa.conditionals.len(), sb.conditionals.len()));
        }
        for (j, (xa, xb)) in sa.conditionals.iter().zip(sb.conditionals.iter()).enumerate() {
            if xa.range != xb.range || xa.op != xb.op || xa.formulas != xb.formulas {
                d.push(format!("{label}, bedingte Formatierung {}: {:?} {:?} {:?} -> {:?} {:?} {:?}", j + 1, xa.range, xa.op, xa.formulas, xb.range, xb.op, xb.formulas));
            }
            if norm_color(&xa.fill) != norm_color(&xb.fill) || norm_color(&xa.color) != norm_color(&xb.color) || xa.bold != xb.bold {
                d.push(format!("{label}, bedingte Formatierung {}: Format {:?}/{:?}/{} -> {:?}/{:?}/{}", j + 1, xa.fill, xa.color, xa.bold, xb.fill, xb.color, xb.bold));
            }
        }
    }
    d
}

fn compare_obj(i: usize, a: &SlideObject, b: &SlideObject) -> Vec<String> {
    let mut d = Vec::new();
    let spot = |m: String| format!("Folie {i}, Objekt {m}");
    let kind_a = a.kind_label();
    let kind_b = b.kind_label();
    if kind_a != kind_b {
        d.push(spot(format!("Art {kind_a} -> {kind_b}")));
        return d;
    }
    for (label, x, y) in [("x", a.x, b.x), ("y", a.y, b.y), ("Breite", a.w, b.w), ("Höhe", a.h, b.h)] {
        if !near(x, y, 0.05) {
            d.push(spot(format!("{label}: {x} -> {y} px")));
        }
    }
    if norm_color(&a.fill) != norm_color(&b.fill) {
        d.push(spot(format!("Füllung {:?} -> {:?}", a.fill, b.fill)));
    }
    if norm_color(&a.line) != norm_color(&b.line) {
        d.push(spot(format!("Linie {:?} -> {:?}", a.line, b.line)));
    }
    if !near(a.line_width, b.line_width, 0.05) {
        d.push(spot(format!("Linienstärke {} -> {}", a.line_width, b.line_width)));
    }
    match (&a.kind, &b.kind) {
        (ShapeKind::Rect { radius: ra }, ShapeKind::Rect { radius: rb }) => {
            if (*ra > 0.0) != (*rb > 0.0) {
                d.push(spot(format!("Eckenradius {ra} -> {rb}")));
            }
        }
        (ShapeKind::Text { .. }, ShapeKind::Text { .. }) => {
            if a.text() != b.text() {
                d.push(spot(format!("Text „{}“ -> „{}“", a.text(), b.text())));
            }
            if a.text_role() != b.text_role() {
                d.push(spot(format!("Textrolle {:?} -> {:?}", a.text_role(), b.text_role())));
            }
            if let (
                ShapeKind::Text { font: fa, size: sa, color: ca, bold: ba, italic: ia, underline: ua, align: aa, valign: va, bullet: bua, .. },
                ShapeKind::Text { font: fb, size: sb, color: cb, bold: bb, italic: ib, underline: ub, align: ab, valign: vb, bullet: bub, .. },
            ) = (&a.kind, &b.kind)
            {
                if !fa.eq_ignore_ascii_case(fb) {
                    d.push(spot(format!("Schriftart {fa} -> {fb}")));
                }
                if !near(*sa, *sb, 0.02) {
                    d.push(spot(format!("Schriftgröße {sa} -> {sb} px")));
                }
                if norm_color(&Some(ca.clone())) != norm_color(&Some(cb.clone())) {
                    d.push(spot(format!("Schriftfarbe {ca} -> {cb}")));
                }
                if (*ba, *ia, *ua) != (*bb, *ib, *ub) {
                    d.push(spot(format!("Fett/Kursiv/Unterstrichen {:?} -> {:?}", (*ba, *ia, *ua), (*bb, *ib, *ub))));
                }
                if *aa != *ab {
                    d.push(spot(format!("Ausrichtung {:?} -> {:?}", aa, ab)));
                }
                if *va != *vb {
                    d.push(spot(format!("vertikale Ausrichtung {:?} -> {:?}", va, vb)));
                }
                if *bua != *bub {
                    d.push(spot(format!("Aufzählungszeichen {} -> {}", bua, bub)));
                }
            }
        }
        (ShapeKind::Picture { src: sa }, ShapeKind::Picture { src: sb }) => {
            if sa != sb {
                d.push(spot("Bildinhalt weicht ab".to_string()));
            }
        }
        _ => {}
    }
    d
}

/// Vergleicht zwei Präsentationen.
pub fn compare_pptx(a: &Presentation, b: &Presentation) -> Vec<String> {
    let mut d = Vec::new();
    if a.title != b.title {
        d.push(format!("Titel: „{}“ -> „{}“", a.title, b.title));
    }
    if !near(a.width, b.width, 0.05) || !near(a.height, b.height, 0.05) {
        d.push(format!("Folienformat: {}×{} -> {}×{} px", a.width, a.height, b.width, b.height));
    }
    if a.transition != b.transition {
        d.push(format!("Übergang: „{}“ -> „{}“", a.transition, b.transition));
    }
    if a.theme != b.theme {
        d.push(format!("Design: „{}“ -> „{}“ (Designfarben werden als feste Farben geschrieben)", a.theme, b.theme));
    }
    if a.slides.len() != b.slides.len() {
        d.push(format!("Folienzahl: {} -> {}", a.slides.len(), b.slides.len()));
        return d;
    }
    for (i, (sa, sb)) in a.slides.iter().zip(b.slides.iter()).enumerate() {
        let n = i + 1;
        if sa.notes != sb.notes {
            d.push(format!("Folie {n}: Notizen „{}“ -> „{}“", sa.notes, sb.notes));
        }
        if norm_color(&sa.background) != norm_color(&sb.background) {
            d.push(format!("Folie {n}: Hintergrund {:?} -> {:?}", sa.background, sb.background));
        }
        if sa.animations.len() != sb.animations.len() {
            d.push(format!("Folie {n}: Animationen {} -> {}", sa.animations.len(), sb.animations.len()));
        } else {
            for (j, (aa, ab)) in sa.animations.iter().zip(sb.animations.iter()).enumerate() {
                let oa = sa.objects.iter().position(|o| o.id == aa.object);
                let ob = sb.objects.iter().position(|o| o.id == ab.object);
                if oa != ob {
                    d.push(format!("Folie {n}, Animation {}: Objekt {:?} -> {:?}", j + 1, oa, ob));
                }
                if aa.effect != ab.effect || aa.trigger != ab.trigger || aa.duration != ab.duration {
                    d.push(format!(
                        "Folie {n}, Animation {}: {} / {} / {} ms -> {} / {} / {} ms",
                        j + 1,
                        aa.effect,
                        aa.trigger,
                        aa.duration,
                        ab.effect,
                        ab.trigger,
                        ab.duration
                    ));
                }
            }
        }
        if sa.objects.len() != sb.objects.len() {
            d.push(format!("Folie {n}: Objekte {} -> {}", sa.objects.len(), sb.objects.len()));
        }
        for (oa, ob) in sa.objects.iter().zip(sb.objects.iter()) {
            d.extend(compare_obj(n, oa, ob));
        }
    }
    d
}

/// Führt den Rundlauf für eine Datei aus (Import -> Export -> Import -> Vergleich).
pub fn roundtrip(name: &str, data: &[u8]) -> Result<Report, String> {
    let imported = crate::import_office(data, name)?;
    match imported {
        Imported::Writer(doc) => {
            let out = docx::export_docx(&doc);
            crate::ooxml::verify_package(&out).map_err(|e| format!("Export .docx ungültig: {e}"))?;
            let doc2 = match crate::import_office(&out, "export.docx").map_err(|e| format!("Rückimport .docx: {e}"))? {
                Imported::Writer(d) => d,
                _ => return Err("Rückimport ergab kein Writer-Dokument".to_string()),
            };
            let deviations = compare_docx(&doc, &doc2);
            Ok(Report { name: name.to_string(), kind: "Writer", export_ext: ".docx", exported_bytes: out.len(), deviations })
        }
        Imported::Calc(wb) => {
            let out = xlsx::export_xlsx(&wb);
            crate::ooxml::verify_package(&out).map_err(|e| format!("Export .xlsx ungültig: {e}"))?;
            let wb2 = match crate::import_office(&out, "export.xlsx").map_err(|e| format!("Rückimport .xlsx: {e}"))? {
                Imported::Calc(w) => w,
                _ => return Err("Rückimport ergab keine Calc-Arbeitsmappe".to_string()),
            };
            let deviations = compare_xlsx(&wb, &wb2);
            Ok(Report { name: name.to_string(), kind: "Calc", export_ext: ".xlsx", exported_bytes: out.len(), deviations })
        }
        Imported::Slides(pres) => {
            let out = pptx::export_pptx(&pres);
            crate::ooxml::verify_package(&out).map_err(|e| format!("Export .pptx ungültig: {e}"))?;
            let pres2 = match crate::import_office(&out, "export.pptx").map_err(|e| format!("Rückimport .pptx: {e}"))? {
                Imported::Slides(p) => p,
                _ => return Err("Rückimport ergab keine Slides-Präsentation".to_string()),
            };
            let deviations = compare_pptx(&pres, &pres2);
            Ok(Report { name: name.to_string(), kind: "Slides", export_ext: ".pptx", exported_bytes: out.len(), deviations })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILES: &[&str] = &[
        "import-basis.docx",
        "typisch-20-seiten.docx",
        "import-basis.xlsx",
        "typisch-5000-zellen.xlsx",
        "import-basis.pptx",
        "typisch-20-folien.pptx",
        "alltag-writer.docx",
        "alltag-calc.xlsx",
        "alltag-slides.pptx",
        "j-calc.xlsx",
        "j-slides.pptx",
        "j-writer.docx",
    ];

    #[test]
    fn every_testdata_document_survives_the_roundtrip_without_deviations() {
        let base = concat!(env!("CARGO_MANIFEST_DIR"), "/../../testdata/");
        let mut problems = Vec::new();
        for file in FILES {
            let data = std::fs::read(format!("{base}{file}")).unwrap();
            match roundtrip(file, &data) {
                Ok(rep) => {
                    assert!(rep.exported_bytes > 500, "{file}: Export ist verdächtig klein");
                    for dev in &rep.deviations {
                        problems.push(format!("{file}: {dev}"));
                    }
                }
                Err(e) => problems.push(format!("{file}: {e}")),
            }
        }
        assert!(problems.is_empty(), "Abweichungen im Rundlauf:\n{}", problems.join("\n"));
    }

    #[test]
    fn print_area_transition_and_merge_roundtrip() {
        // Druckbereich (Calc)
        let mut wb = Workbook::default();
        let mut sh = Sheet::new("Daten");
        sh.cells.insert((1, 1), crate::calc::Cell { input: "59,95 €".to_string(), format: CellFormat::default() });
        sh.cells.insert((2, 1), crate::calc::Cell { input: "=1+2".to_string(), format: CellFormat::default() });
        sh.print_area = Some([1, 1, 20, 8]);
        sh.merges.push([1, 1, 1, 4]);
        wb.sheets = vec![sh];
        let out = xlsx::export_xlsx(&wb);
        let back = match crate::import_office(&out, "x.xlsx").unwrap() {
            Imported::Calc(w) => w,
            _ => panic!("kein Calc"),
        };
        assert_eq!(back.sheets[0].print_area, Some([1, 1, 20, 8]));
        assert_eq!(back.sheets[0].merges, vec![[1, 1, 1, 4]]);
        assert_eq!(back.sheets[0].input(2, 1), "=1+2");
        assert!(compare_xlsx(&wb, &back).is_empty(), "{:?}", compare_xlsx(&wb, &back));
        // Ein zweites Blatt mit Druckbereich und Sonderzeichen im Namen
        let mut sh2 = Sheet::new("Zwei 'Blatt' zwei");
        sh2.print_area = Some([2, 2, 9, 3]);
        wb.sheets.push(sh2);
        let back = match crate::import_office(&xlsx::export_xlsx(&wb), "x.xlsx").unwrap() {
            Imported::Calc(w) => w,
            _ => panic!("kein Calc"),
        };
        assert_eq!(back.sheets[1].name, "Zwei 'Blatt' zwei");
        assert_eq!(back.sheets[1].print_area, Some([2, 2, 9, 3]));

        // Übergang „Einblenden“ (Slides)
        let mut pres = Presentation::default();
        pres.title = "Test".to_string();
        pres.transition = "fade".to_string();
        let out = pptx::export_pptx(&pres);
        let back = match crate::import_office(&out, "x.pptx").unwrap() {
            Imported::Slides(p) => p,
            _ => panic!("kein Slides"),
        };
        assert_eq!(back.transition, "fade");
        assert!(compare_pptx(&pres, &back).is_empty(), "{:?}", compare_pptx(&pres, &back));

        // Kopf-/Fußzeile mit Seitenzahl (Writer)
        let mut doc = Document::with_text("Bericht", &["Erster Absatz", "Zweiter Absatz"]);
        doc.header = "Kopfzeile".to_string();
        doc.footer = "Vertraulich".to_string();
        doc.page_numbers = true;
        doc.page = crate::writer::PageSetup::letter().with_margins(72.0).landscape();
        let out = docx::export_docx(&doc);
        let back = match crate::import_office(&out, "x.docx").unwrap() {
            Imported::Writer(d) => d,
            _ => panic!("kein Writer"),
        };
        assert_eq!(back.header, "Kopfzeile");
        assert_eq!(back.footer, "Vertraulich");
        assert!(back.page_numbers);
        assert!(compare_docx(&doc, &back).is_empty(), "{:?}", compare_docx(&doc, &back));

        // Aufzählungen und Nummerierungen mit Einzug bleiben erhalten
        let mut doc = Document::with_text("Listen", &["Punkt", "Schritt"]);
        doc.paragraphs[0].list = ListKind::Bullet;
        doc.paragraphs[0].indent = 1;
        doc.paragraphs[1].list = ListKind::Number;
        doc.paragraphs[1].indent = 2;
        let back = match crate::import_office(&docx::export_docx(&doc), "l.docx").unwrap() {
            Imported::Writer(d) => d,
            _ => panic!("kein Writer"),
        };
        assert!(compare_docx(&doc, &back).is_empty(), "{:?}", compare_docx(&doc, &back));
    }
}
