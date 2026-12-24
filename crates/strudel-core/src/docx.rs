//! Import von Writer-Dokumenten im .docx-Format (ZIP mit XML-Teilen).
//!
//! Übernommen werden Überschriften und Absätze, Fett/Kursiv/Unterstrichen/
//! Durchgestrichen, Schriftart, Schriftgröße, Text- und Hervorhebungsfarben,
//! Ausrichtung, Aufzählungen und Nummerierungen, Tabellen, Bilder,
//! Seitenumbrüche sowie Kopf- und Fußzeile mit Seitenzahl. Nicht
//! unterstützte Gestaltung (z. B. Spalten, Textfelder, Formen, Rahmen) wird
//! vereinfacht oder weggelassen; Text und Reihenfolge bleiben erhalten.
//!
//! `export_docx` schreibt denselben Umfang wieder als .docx (Office Open XML).

use crate::ooxml::{self, XEl, Zip};
use crate::writer::{Align, DocShape, Document, ListKind, Merge, Paragraph, Run, Table, TextBox};

pub(crate) struct Styles {
    font: Option<String>,
    size: Option<f32>,
    /// styleId -> Definition
    map: std::collections::HashMap<String, StyleDef>,
    /// numId -> true = Aufzählung (bullet), false = Nummerierung
    num_kind: std::collections::HashMap<String, bool>,
}

#[derive(Clone, Default)]
struct StyleDef {
    name: String,
    based_on: Option<String>,
    num_id: Option<String>,
    ilvl: u8,
}

impl Styles {
    fn load(zip: &Zip) -> Styles {
        let mut st = Styles {
            font: None,
            size: None,
            map: std::collections::HashMap::new(),
            num_kind: std::collections::HashMap::new(),
        };
        if let Ok(Some(text)) = zip.read_text("word/styles.xml") {
            if let Ok(root) = ooxml::parse_xml(&text) {
                if let Some(def) = root.find("docDefaults").and_then(|d| d.find("rPrDefault")).and_then(|d| d.find("rPr")) {
                    st.font = rfonts(def);
                    st.size = def.child("sz").and_then(|s| s.attr("val")).and_then(|v| v.parse::<f32>().ok()).map(|v| v / 2.0);
                }
                for s in root.kids_named("style") {
                    let Some(id) = s.attr("styleId") else { continue };
                    let mut d = StyleDef {
                        name: String::new(),
                        based_on: s.child("basedOn").and_then(|b| b.attr("val")).map(|v| v.to_string()),
                        num_id: None,
                        ilvl: 0,
                    };
                    if let Some(n) = s.child("name").and_then(|n| n.attr("val")) {
                        d.name = n.to_string();
                    }
                    if let Some(np) = s.child("pPr").and_then(|p| p.child("numPr")) {
                        d.num_id = np.child("numId").and_then(|n| n.attr("val")).map(|v| v.to_string());
                        d.ilvl = np.child("ilvl").and_then(|n| n.attr("val")).and_then(|v| v.parse::<u8>().ok()).unwrap_or(0);
                    }
                    st.map.insert(id.to_string(), d);
                }
            }
        }
        if let Ok(Some(text)) = zip.read_text("word/numbering.xml") {
            if let Ok(root) = ooxml::parse_xml(&text) {
                let mut abs: std::collections::HashMap<String, bool> = std::collections::HashMap::new();
                for a in root.kids_named("abstractNum") {
                    let Some(id) = a.attr("abstractNumId") else { continue };
                    let bullet = a
                        .kids_named("lvl")
                        .find(|l| l.attr("ilvl") == Some("0"))
                        .and_then(|l| l.child("numFmt"))
                        .and_then(|f| f.attr("val"))
                        .map(|v| v == "bullet")
                        .unwrap_or(true);
                    abs.insert(id.to_string(), bullet);
                }
                for n in root.kids_named("num") {
                    if let (Some(id), Some(a)) = (n.attr("numId"), n.child("abstractNumId").and_then(|a| a.attr("val"))) {
                        if let Some(b) = abs.get(a) {
                            st.num_kind.insert(id.to_string(), *b);
                        }
                    }
                }
            }
        }
        st
    }

    /// Sucht die Nummerierung eines Stils entlang der basedOn-Kette.
    fn num_of(&self, style_id: &str) -> Option<(String, u8)> {
        let mut cur = Some(style_id.to_string());
        for _ in 0..8 {
            let id = cur?;
            let def = self.map.get(&id)?;
            if let Some(n) = &def.num_id {
                return Some((n.clone(), def.ilvl));
            }
            cur = def.based_on.clone();
        }
        None
    }

    /// Überschrift oder Preset anhand des Stilnamens ("heading 1" usw.).
    fn preset_of(&self, style_id: &str) -> Option<&'static str> {
        let def = self.map.get(style_id)?;
        let n = def.name.trim().to_lowercase();
        let n = n.as_str();
        if n == "title" || n == "titel" {
            Some("title")
        } else if n == "heading 1" || n == "heading1" || n == "überschrift 1" {
            Some("h1")
        } else if n.starts_with("heading") || n.starts_with("überschrift") {
            match n.chars().filter(|c| c.is_ascii_digit()).next() {
                Some('1') => Some("h1"),
                _ => Some("h2"),
            }
        } else if n.contains("quote") || n.contains("zitat") {
            Some("quote")
        } else {
            None
        }
    }
}

fn rfonts(rpr: &XEl) -> Option<String> {
    let rf = rpr.child("rFonts")?;
    rf.attr("ascii").or_else(|| rf.attr("hAnsi")).map(|s| s.to_string())
}

fn on_off(el: Option<&XEl>) -> bool {
    match el {
        None => false,
        Some(e) => !matches!(e.attr("val"), Some("0") | Some("false") | Some("off")),
    }
}

fn hex_color(val: &str) -> Option<String> {
    let v = val.trim();
    if v.len() == 6 && v.chars().all(|c| c.is_ascii_hexdigit()) && v != "000000" {
        Some(format!("#{}", v.to_ascii_lowercase()))
    } else {
        None
    }
}

fn highlight_color(name: &str) -> Option<String> {
    let c = match name {
        "yellow" => "#ffff00",
        "green" => "#00ff00",
        "cyan" => "#00ffff",
        "magenta" => "#ff00ff",
        "blue" => "#0000ff",
        "red" => "#ff0000",
        "darkBlue" => "#000080",
        "darkCyan" => "#008080",
        "darkGreen" => "#008000",
        "darkMagenta" => "#800080",
        "darkRed" => "#800000",
        "darkYellow" => "#808000",
        "darkGray" => "#808080",
        "lightGray" => "#c0c0c0",
        "black" => "#000000",
        _ => return None,
    };
    Some(c.to_string())
}

fn run_props(rpr: &XEl, run: &mut Run, theme: &ooxml::Theme) {
    run.bold = on_off(rpr.child("b"));
    run.italic = on_off(rpr.child("i"));
    let u = rpr.child("u");
    run.underline = u.map(|u| !matches!(u.attr("val"), Some("none") | Some("0") | Some("false"))).unwrap_or(false);
    run.strike = on_off(rpr.child("strike")) || on_off(rpr.child("dstrike"));
    if let Some(c) = rpr.child("color") {
        // Designfarbe (themeColor) hat Vorrang vor dem zwischengespeicherten Wert.
        let mut color = None;
        if let Some(tc) = c.attr("themeColor") {
            let tint = if let Some(v) = c.attr("themeTint") {
                u32::from_str_radix(v, 16).ok().map(|b| b as f64 / 255.0)
            } else if let Some(v) = c.attr("themeShade") {
                u32::from_str_radix(v, 16).ok().map(|b| -(1.0 - b as f64 / 255.0))
            } else {
                None
            };
            color = theme.resolve_name(tc, tint);
        }
        if color.is_none() {
            color = c.attr("val").and_then(hex_color);
        }
        run.color = color;
    }
    if let Some(h) = rpr.child("highlight").and_then(|h| h.attr("val")) {
        run.highlight = highlight_color(h);
    }
    if run.highlight.is_none() {
        if let Some(shd) = rpr.child("shd") {
            if let Some(tc) = shd.attr("themeFill") {
                run.highlight = theme.resolve_name(tc, None);
            }
            if run.highlight.is_none() {
                if let Some(fill) = shd.attr("fill") {
                    run.highlight = hex_color(fill);
                }
            }
        }
    }
    run.font = rfonts(rpr);
    run.size = rpr.child("sz").and_then(|s| s.attr("val")).and_then(|v| v.parse::<f32>().ok()).map(|v| v / 2.0);
}

fn run_image(r: &XEl, zip: &Zip, rels: &[ooxml::Rel], usable: f32) -> Option<Run> {
    // DrawingML: wp:extent (Größe) + a:blip r:embed (Bild); VML: v:imagedata r:id.
    let mut rid: Option<String> = None;
    let mut width = 240.0f32;
    let mut height: Option<f32> = None;
    if let Some(b) = r.find("blip") {
        rid = b.attr("embed").or_else(|| b.attr("link")).map(|s| s.to_string());
    }
    if rid.is_none() {
        if let Some(img) = r.find("imagedata") {
            rid = img.attr("id").map(|s| s.to_string());
        }
    }
    if let Some(ext) = r.find("extent") {
        let cx = ext.attr_f("cx");
        if cx > 0.0 {
            width = (cx / 9525.0).clamp(12.0, 900.0);
        }
        let cy = ext.attr_f("cy");
        if cy > 0.0 {
            height = Some((cy / 9525.0).clamp(8.0, 4000.0));
        }
    }
    let rid = rid?;
    let target = ooxml::rel_target(rels, &rid)?;
    let data = zip.read(&target).ok()??;
    let mut run = Run::image(ooxml::data_url(&data), width);
    run.image_h = height;
    // Zuschnitt (a:srcRect, Werte in 1/1000 Prozent).
    if let Some(sr) = r.find("srcRect") {
        let g = |k: &str| sr.attr(k).and_then(|v| v.parse::<f32>().ok()).map(|v| (v / 100000.0).clamp(0.0, 0.9)).unwrap_or(0.0);
        let c = [g("l"), g("t"), g("r"), g("b")];
        if c.iter().any(|v| *v > 0.0005) {
            run.crop = Some(c);
        }
    }
    // Verankerung: Umbruch (Quadrat links/rechts, hinter/vor dem Text) und Versatz.
    if let Some(a) = r.find("anchor") {
        let behind = a.attr("behindDoc") == Some("1");
        let mut wrap = if behind { "behind" } else { "front" };
        if !behind {
            if let Some(ws) = a.find("wrapSquare") {
                wrap = if ws.attr("wrapText") == Some("left") { "squareRight" } else { "squareLeft" };
            }
        }
        let off = |tag: &str| {
            a.find(tag)
                .and_then(|p| p.find("posOffset"))
                .and_then(|e| e.all_text().trim().parse::<f32>().ok())
                .map(|v| v / 9525.0)
                .unwrap_or(0.0)
        };
        let (px, py) = (off("positionH"), off("positionV"));
        // Bei „Quadrat links“ ist der gespeicherte Versatz direkt der X-Versatz;
        // bei „Quadrat rechts“ ist er die Lage ab linker Satzspiegelkante
        // (Export: usable − Breite + dx), daher hier zurückrechnen.
        let dx = if wrap == "squareRight" { px - (usable - width) } else { px };
        let dx = dx.clamp(-2000.0, 4000.0);
        let dy = py.clamp(-2000.0, 6000.0);
        run.wrap = Some(wrap.to_string());
        if dx.abs() > 0.01 || dy.abs() > 0.01 {
            run.pos = Some([dx, dy]);
        }
    }
    Some(run)
}

enum Item {
    Run(Run),
    PageBreak,
}

/// Sammelt den Inhalt eines Absatzes in Lesereihenfolge.
fn collect_items(el: &XEl, zip: &Zip, rels: &[ooxml::Rel], theme: &ooxml::Theme, out: &mut Vec<Item>, in_field: &mut u32, depth: usize, usable: f32) {
    if depth > 10 {
        return;
    }
    for k in el.elems() {
        match k.name.as_str() {
            "pPr" => {}
            "r" => {
                // Felder (z. B. Seitenzahl, Datum) werden samt ihrem Ergebnis
                // übersprungen: alles zwischen fldChar begin und end.
                let mut instr = String::new();
                let mut begin = false;
                let mut end = false;
                for c in k.elems() {
                    match c.name.as_str() {
                        "fldChar" => match c.attr("fldCharType") {
                            Some("begin") => begin = true,
                            Some("end") => end = true,
                            _ => {}
                        },
                        "instrText" => instr.push_str(&c.all_text()),
                        _ => {}
                    }
                }
                if begin {
                    *in_field += 1;
                }
                let skip = *in_field > 0 || !instr.is_empty();
                if end && *in_field > 0 {
                    *in_field -= 1;
                }
                if skip {
                    continue;
                }
                let mut text = String::new();
                let mut page_break = false;
                for c in k.elems() {
                    match c.name.as_str() {
                        "t" => text.push_str(&c.all_text()),
                        "tab" => text.push(' '),
                        "br" => {
                            if c.attr("type") == Some("page") {
                                page_break = true;
                            } else {
                                text.push('\n');
                            }
                        }
                        "cr" => text.push('\n'),
                        "noBreakHyphen" => text.push('-'),
                        _ => {}
                    }
                }
                if !text.is_empty() {
                    let mut run = Run { text, ..Default::default() };
                    if let Some(rpr) = k.child("rPr") {
                        run_props(rpr, &mut run, theme);
                    }
                    out.push(Item::Run(run));
                }
                if let Some(img) = run_image(k, zip, rels, usable) {
                    out.push(Item::Run(img));
                }
                if page_break {
                    out.push(Item::PageBreak);
                }
            }
            "fldSimple" => {
                let instr = k.attr("instr").unwrap_or("").to_ascii_uppercase();
                if !instr.contains("PAGE") {
                    collect_items(k, zip, rels, theme, out, in_field, depth + 1, usable);
                }
            }
            "hyperlink" | "ins" | "smartTag" | "sdtContent" => collect_items(k, zip, rels, theme, out, in_field, depth + 1, usable),
            "sdt" => {
                if let Some(c) = k.child("sdtContent") {
                    collect_items(c, zip, rels, theme, out, in_field, depth + 1, usable);
                }
            }
            // Alternativer Inhalt (DrawingML + VML-Fallback): nur den ersten Zweig lesen.
            "AlternateContent" => {
                if let Some(branch) = k.child("Choice").or_else(|| k.child("Fallback")) {
                    collect_items(branch, zip, rels, theme, out, in_field, depth + 1, usable);
                }
            }
            _ => {}
        }
    }
}

/// Wandelt ein `<w:p>` in Absätze um. Seitenumbrüche teilen den Absatz bzw.
/// lassen den nächsten Absatz auf einer neuen Seite beginnen.
fn convert_paragraph(p: &XEl, zip: &Zip, rels: &[ooxml::Rel], styles: &Styles, theme: &ooxml::Theme, pending_break: &mut bool, out: &mut Vec<Paragraph>, usable: f32) {
    let ppr = p.child("pPr");
    let style_id = ppr.and_then(|x| x.child("pStyle")).and_then(|x| x.attr("val")).map(|s| s.to_string());
    let preset = style_id.as_deref().and_then(|id| styles.preset_of(id));
    let align = match ppr.and_then(|x| x.child("jc")).and_then(|x| x.attr("val")) {
        Some("center") => Align::Center,
        Some("right") | Some("end") => Align::Right,
        Some("both") | Some("distribute") => Align::Justify,
        _ => Align::Left,
    };
    let mut list = ListKind::None;
    let mut indent = 0u8;
    let num = ppr
        .and_then(|x| x.child("numPr"))
        .and_then(|np| {
            let id = np.child("numId").and_then(|n| n.attr("val")).map(|s| s.to_string())?;
            let ilvl = np.child("ilvl").and_then(|n| n.attr("val")).and_then(|v| v.parse::<u8>().ok()).unwrap_or(0);
            Some((id, ilvl))
        })
        .or_else(|| style_id.as_deref().and_then(|id| styles.num_of(id)));
    if let Some((id, ilvl)) = num {
        if id != "0" {
            let bullet = styles.num_kind.get(&id).copied().unwrap_or_else(|| {
                !style_id.as_deref().map(|s| s.to_lowercase().contains("number")).unwrap_or(false)
            });
            list = if bullet { ListKind::Bullet } else { ListKind::Number };
            indent = ilvl.min(8);
        }
    }
    let own_break = ppr.map(|x| on_off(x.child("pageBreakBefore"))).unwrap_or(false);
    // Absatzrahmen: Farbe der ersten sichtbaren Rahmenlinie.
    let border = ppr.and_then(|x| x.child("pBdr")).and_then(|b| {
        ["top", "left", "bottom", "right", "start", "end"].iter().find_map(|side| {
            let e = b.child(side)?;
            let val = e.attr("val").unwrap_or("single");
            if val == "nil" || val == "none" {
                return None;
            }
            let c = e.attr("color").map(docx_color).unwrap_or_else(|| "#000000".to_string());
            Some(c)
        })
    });

    let mut items = Vec::new();
    let mut in_field = 0u32;
    collect_items(p, zip, rels, theme, &mut items, &mut in_field, 0, usable);
    let mut segments: Vec<Vec<Run>> = vec![Vec::new()];
    let mut had_break = false;
    for it in items {
        match it {
            Item::Run(r) => segments.last_mut().unwrap().push(r),
            Item::PageBreak => {
                had_break = true;
                segments.push(Vec::new());
            }
        }
    }
    let make = |runs: Vec<Run>| {
        let mut para = Paragraph { runs, align, list, indent, style: preset.map(|s| s.to_string()), border: border.clone(), ..Default::default() };
        para.normalize();
        para
    };
    let n = segments.len();
    let last_empty = segments.last().map(|s| s.is_empty()).unwrap_or(true);
    if n == 1 && segments[0].is_empty() && !had_break {
        // Echter leerer Absatz bleibt als Leerzeile erhalten.
        let mut para = make(Vec::new());
        para.break_before = own_break || *pending_break;
        *pending_break = false;
        out.push(para);
        return;
    }
    for (i, seg) in segments.iter().enumerate() {
        if seg.is_empty() {
            if i + 1 < n {
                // Umbruch ohne Text davor: der nächste Abschnitt beginnt neu.
                continue;
            }
            // Umbruch am Absatzende: der nächste Absatz beginnt auf neuer Seite.
            *pending_break = true;
            continue;
        }
        let mut para = make(seg.clone());
        para.break_before = if i == 0 { own_break || *pending_break } else { true };
        if i == 0 {
            *pending_break = false;
        }
        out.push(para);
    }
    let _ = last_empty;
}

fn header_footer_text(root: &XEl, page_field: &mut bool) -> String {
    let mut lines: Vec<String> = Vec::new();
    let mut ps = Vec::new();
    root.find_all("p", &mut ps);
    for p in ps {
        let mut line = String::new();
        let mut in_field = 0u32;
        collect_hf(p, &mut line, page_field, &mut in_field, 0);
        let t = line.trim().to_string();
        if !t.is_empty() {
            lines.push(t);
        }
    }
    lines.join("  ·  ")
}

/// Sammelt den Text einer Kopf- oder Fußzeile. Felder (z. B. PAGE) werden
/// erkannt und ihr gesamter Inhalt zwischen `fldChar begin` und `end`
/// übersprungen – auch das Ergebnis, das im Dokument als Zahl steht.
fn collect_hf(el: &XEl, out: &mut String, page_field: &mut bool, in_field: &mut u32, depth: usize) {
    if depth > 8 {
        return;
    }
    for k in el.elems() {
        match k.name.as_str() {
            "t" => {
                if *in_field == 0 {
                    out.push_str(&k.all_text());
                }
            }
            "tab" => {
                if *in_field == 0 {
                    out.push(' ');
                }
            }
            "fldSimple" => {
                let instr = k.attr("instr").unwrap_or("").to_ascii_uppercase();
                if instr.contains("PAGE") {
                    *page_field = true;
                }
            }
            "r" => {
                let mut begin = false;
                let mut end = false;
                let mut instr = String::new();
                for c in k.elems() {
                    match c.name.as_str() {
                        "fldChar" => match c.attr("fldCharType") {
                            Some("begin") => begin = true,
                            Some("end") => end = true,
                            _ => {}
                        },
                        "instrText" => instr.push_str(&c.all_text()),
                        _ => {}
                    }
                }
                if begin {
                    *in_field += 1;
                }
                let up = instr.to_ascii_uppercase();
                if up.contains("PAGE") {
                    *page_field = true;
                }
                let skip = *in_field > 0 || !instr.is_empty();
                if end && *in_field > 0 {
                    *in_field -= 1;
                }
                if !skip {
                    collect_hf(k, out, page_field, in_field, depth + 1);
                }
            }
            "hyperlink" | "ins" | "smartTag" | "sdt" | "sdtContent" => collect_hf(k, out, page_field, in_field, depth + 1),
            _ => {}
        }
    }
}

fn flatten<'a>(el: &'a XEl, out: &mut Vec<&'a XEl>) {
    for k in el.elems() {
        match k.name.as_str() {
            "p" | "tbl" => out.push(k),
            "sdt" => {
                if let Some(c) = k.child("sdtContent") {
                    flatten(c, out);
                }
            }
            "ins" | "smartTag" => flatten(k, out),
            _ => {}
        }
    }
}

fn collect_plain_text(el: &XEl, out: &mut String, depth: usize) {
    if depth > 8 {
        return;
    }
    for k in el.elems() {
        match k.name.as_str() {
            "t" => out.push_str(&k.all_text()),
            "tab" => out.push(' '),
            "r" | "hyperlink" | "ins" | "smartTag" | "sdt" | "sdtContent" => collect_plain_text(k, out, depth + 1),
            _ => {}
        }
    }
}

fn all_runs_bold(el: &XEl) -> bool {
    let mut any = false;
    let mut all = true;
    for k in el.elems() {
        match k.name.as_str() {
            "r" => {
                let mut text = String::new();
                for c in k.elems() {
                    if c.name == "t" {
                        text.push_str(&c.all_text());
                    }
                }
                if !text.trim().is_empty() {
                    any = true;
                    let bold = k.child("rPr").map(|r| on_off(r.child("b"))).unwrap_or(false);
                    if !bold {
                        all = false;
                    }
                }
            }
            "hyperlink" | "ins" | "smartTag" | "sdt" | "sdtContent" => {
                if all_runs_bold(k) {
                    any = true;
                } else {
                    all = false;
                }
            }
            _ => {}
        }
    }
    any && all
}

/// Text aus einem Textfeld (`w:txbxContent`): Absätze mit Zeilenumbruch.
fn textbox_text(tx: &XEl) -> String {
    let mut lines: Vec<String> = Vec::new();
    for p in tx.kids_named("p") {
        let mut t = String::new();
        collect_plain_text(p, &mut t, 0);
        let t = t.trim().to_string();
        if !t.is_empty() {
            lines.push(t);
        }
    }
    lines.join("\n")
}

/// `RRGGBB` oder `auto` -> `#rrggbb`.
fn docx_color(v: &str) -> String {
    let t = v.trim();
    if t.len() >= 6 {
        let hex = &t[t.len() - 6..];
        if hex.chars().all(|c| c.is_ascii_hexdigit()) {
            return format!("#{}", hex.to_ascii_lowercase());
        }
    }
    "#000000".to_string()
}

fn hex_no_hash(v: &str) -> String {
    let t = v.trim().trim_start_matches('#');
    if t.len() == 6 && t.chars().all(|c| c.is_ascii_hexdigit()) {
        t.to_uppercase()
    } else {
        "000000".to_string()
    }
}

/// Liest Textfelder und einfache Formen aus DrawingML-Ankern (`wp:anchor`)
/// und eingebetteten Zeichnungen (`wp:inline`). Position in Pixeln
/// (Seitenkoordinaten), Größe aus `wp:extent`.
fn scan_textboxes_and_shapes(root: &XEl, doc: &mut Document) {
    let mut anchors: Vec<&XEl> = Vec::new();
    root.find_all("anchor", &mut anchors);
    let mut inlines: Vec<&XEl> = Vec::new();
    root.find_all("inline", &mut inlines);
    let ml = doc.page.margin_left;
    let mt = doc.page.margin_top;
    let mut seen: Vec<(i64, i64, i64, i64, String)> = Vec::new();
    for (is_inline, a) in inlines.iter().map(|a| (true, *a)).chain(anchors.iter().map(|a| (false, *a))) {
        let Some(wsp) = a.find("wsp") else { continue };
        let ext = a.find("extent");
        let cx = ext.and_then(|e| e.attr("cx")).and_then(|v| v.parse::<f32>().ok()).unwrap_or(0.0);
        let cy = ext.and_then(|e| e.attr("cy")).and_then(|v| v.parse::<f32>().ok()).unwrap_or(0.0);
        let w = (cx / 9525.0).clamp(8.0, 4000.0);
        let h = (cy / 9525.0).clamp(8.0, 4000.0);
        let mut offs: Vec<&XEl> = Vec::new();
        a.find_all("posOffset", &mut offs);
        let (x, y) = if !is_inline && offs.len() >= 2 {
            let px = offs[0].all_text().trim().parse::<f32>().unwrap_or(0.0) / 9525.0;
            let py = offs[1].all_text().trim().parse::<f32>().unwrap_or(0.0) / 9525.0;
            (px.clamp(0.0, 4000.0), py.clamp(0.0, 6000.0))
        } else {
            // Ohne feste Position: links oben im Satzspiegel, untereinander gestapelt.
            let n = (doc.textboxes.len() + doc.shapes.len()) as f32;
            (ml, mt + 24.0 + n * 110.0)
        };
        let colors: Vec<String> = {
            let mut srs: Vec<&XEl> = Vec::new();
            wsp.find_all("srgbClr", &mut srs);
            srs.iter().filter_map(|c| c.attr("val")).map(docx_color).collect()
        };
        let has_nofill = wsp.child("spPr").map(|p| p.child("noFill").is_some()).unwrap_or(false);
        if let Some(tx) = a.find("txbxContent") {
            let text = textbox_text(tx);
            if text.is_empty() {
                continue;
            }
            let key = ((x * 100.0) as i64, (y * 100.0) as i64, (w * 100.0) as i64, (h * 100.0) as i64, text.clone());
            if seen.contains(&key) {
                continue;
            }
            seen.push(key);
            let border = colors.get(1).cloned();
            let fill = if has_nofill { None } else { colors.first().cloned().or_else(|| Some("#ffffff".to_string())) };
            doc.textboxes.push(TextBox { x, y, w, h, text, border, fill });
        } else {
            // Form: Füllung/Linie aus den Farben, Art aus `prstGeom`.
            let prst = {
                let mut geoms: Vec<&XEl> = Vec::new();
                wsp.find_all("prstGeom", &mut geoms);
                geoms.first().and_then(|g| g.attr("prst")).unwrap_or("rect").to_string()
            };
            let kind = match prst.as_str() {
                "rect" | "roundRect" => "rect",
                "ellipse" | "oval" => "ellipse",
                "line" | "straightConnector1" => "line",
                "rightArrow" | "leftArrow" | "upArrow" | "downArrow" => "arrow",
                other => {
                    let note = format!("Weitere Formen (näherungsweise als Rechteck übernommen: {other})");
                    if !doc.export_notes.contains(&note) {
                        doc.export_notes.push(note);
                    }
                    "rect"
                }
            };
            let key = ((x * 100.0) as i64, (y * 100.0) as i64, (w * 100.0) as i64, (h * 100.0) as i64, format!("{kind}:{}", colors.join(",")));
            if seen.contains(&key) {
                continue;
            }
            seen.push(key);
            let fill = if has_nofill { String::new() } else { colors.first().cloned().unwrap_or_default() };
            let line = colors.get(1).cloned().unwrap_or_else(|| "#2b579a".to_string());
            doc.shapes.push(DocShape { kind: kind.to_string(), x, y, w, h, fill, line });
        }
    }
}

/// Hinweise auf Inhalte, die der Import nicht übernimmt. Was übernommen wird
/// (Spalten, Textfelder, Absatzrahmen, einfache Formen), erscheint hier nicht.
pub fn import_hints(data: &[u8]) -> Vec<String> {
    let mut hints: Vec<String> = Vec::new();
    let Ok(zip) = Zip::open(data) else { return hints };
    let Ok(Some(xml)) = zip.read_text("word/document.xml") else { return hints };
    if xml.contains("footnoteReference") {
        hints.push("Fußnoten".to_string());
    }
    if xml.contains("<w:pict") && !xml.contains("wps:wsp") {
        hints.push("Formen in älterer Darstellung (VML)".to_string());
    }
    // Nicht übernommene Formarten nennt der Import selbst (siehe export_notes).
    hints
}

/// Hinweise für den Export: Inhalte, die beim Import nicht übernommen wurden
/// und deshalb in der exportierten Datei fehlen.
pub fn export_notes(doc: &Document) -> Vec<String> {
    doc.export_notes.clone()
}

pub fn import_docx(data: &[u8], name: &str) -> Result<Document, String> {
    let zip = Zip::open(data)?;
    let Some(xml) = zip.read_text("word/document.xml")? else {
        return Err("Die Datei enthält kein Writer-Dokument (word/document.xml fehlt).".to_string());
    };
    let root = ooxml::parse_xml(&xml)?;
    let rels = ooxml::read_rels(&zip, "word/document.xml");
    let styles = Styles::load(&zip);
    let theme = ooxml::Theme::load(&zip);
    let body = root.find("body").ok_or_else(|| "Die Datei ist beschädigt (Dokumentinhalt fehlt).".to_string())?;

    let mut doc = Document::default();
    doc.title = ooxml::core_title(&zip).unwrap_or_else(|| title_from_name(name));
    if let Some(f) = &styles.font {
        doc.font_family = f.clone();
    }
    if let Some(s) = styles.size {
        if (6.0..=48.0).contains(&s) {
            doc.font_size = s;
        }
    }
    doc.paragraphs.clear();
    doc.tables.clear();
    doc.textboxes.clear();
    doc.shapes.clear();
    doc.export_notes.clear();
    doc.columns = 1;
    scan_textboxes_and_shapes(body, &mut doc);
    // Satzspiegelbreite vorab aus sectPr lesen, damit importierte Bilder mit
    // „Quadrat rechts“ ihren X-Versatz richtig zurückrechnen können.
    let mut import_usable = (doc.page.width - doc.page.margin_left - doc.page.margin_right).max(120.0);
    if let Some(sect) = root.find("sectPr") {
        let mut pw = doc.page.width;
        if let Some(sz) = sect.child("pgSz") {
            let w = sz.attr_f("w") / 15.0;
            let h = sz.attr_f("h") / 15.0;
            if (300.0..=3000.0).contains(&w) && (300.0..=3000.0).contains(&h) && sz.attr("w").is_some() {
                pw = w;
            }
        }
        let mut ml = doc.page.margin_left;
        let mut mr = doc.page.margin_right;
        if let Some(m) = sect.child("pgMar") {
            let pick = |attr: &str, default: f32| {
                let v = m.attr_f(attr) / 15.0;
                if m.attr(attr).is_some() && (0.0..=500.0).contains(&v) {
                    v
                } else {
                    default
                }
            };
            ml = pick("left", ml);
            mr = pick("right", mr);
        }
        import_usable = (pw - ml - mr).max(120.0);
    }
    let mut pending: Vec<&XEl> = Vec::new();
    flatten(body, &mut pending);
    let mut pending_break = false;

    for el in pending {
        match el.name.as_str() {
            "p" => {
                // Absätze, die nur ein Textfeld oder eine Form tragen, sind
                // keine Textabsätze (werden oben als Textfeld/Form gelesen).
                if el.find("wsp").is_some() && {
                    let mut t = String::new();
                    collect_plain_text(el, &mut t, 0);
                    t.trim().is_empty()
                } {
                    continue;
                }
                convert_paragraph(el, &zip, &rels, &styles, &theme, &mut pending_break, &mut doc.paragraphs, import_usable)
            }
            "tbl" => {
                #[derive(Clone)]
                struct OpenV {
                    col: usize,
                    start_row: usize,
                    cs: usize,
                    continued: bool,
                }
                let mut rows: Vec<Vec<String>> = Vec::new();
                let mut merges: Vec<Merge> = Vec::new();
                let mut open: Vec<OpenV> = Vec::new();
                let mut first = true;
                let mut header = false;
                let mut repeat_header = false;
                let mut border = String::new();
                if let Some(b) = el.child("tblPr").and_then(|p| p.child("tblBorders")) {
                    let on = |side: &str| -> bool {
                        !matches!(b.child(side).and_then(|e| e.attr("val")).unwrap_or("single"), "nil" | "none" | "")
                    };
                    let (t_, l_, b_, r_, ih, iv) = (on("top"), on("left"), on("bottom"), on("right"), on("insideH"), on("insideV"));
                    border = if !t_ && !l_ && !b_ && !r_ && !ih && !iv {
                        "none"
                    } else if !ih && !iv {
                        "outer"
                    } else if t_ && b_ && ih && !l_ && !r_ && !iv {
                        "horizontal"
                    } else {
                        ""
                    }
                    .to_string();
                }
                for (ri, tr) in el.kids_named("tr").enumerate() {
                    if ri == 0 && tr.child("trPr").map(|p| p.child("tblHeader").is_some()).unwrap_or(false) {
                        repeat_header = true;
                    }
                    for o in &mut open {
                        o.continued = false;
                    }
                    let mut row: Vec<String> = Vec::new();
                    for tc in tr.kids_named("tc") {
                        let tcpr = tc.child("tcPr");
                        let span = tcpr
                            .and_then(|p| p.child("gridSpan"))
                            .and_then(|g| g.attr("val"))
                            .and_then(|v| v.parse::<usize>().ok())
                            .unwrap_or(1)
                            .clamp(1, 20);
                        let vmerge = tcpr.and_then(|p| p.child("vMerge")).map(|v| v.attr("val") == Some("restart"));
                        let mut parts: Vec<String> = Vec::new();
                        for p in tc.kids_named("p") {
                            let mut text = String::new();
                            collect_plain_text(p, &mut text, 0);
                            let t = text.trim().to_string();
                            if !t.is_empty() {
                                parts.push(t);
                            }
                        }
                        let text = parts.join(" ");
                        if first && !text.is_empty() {
                            let mut n = 0;
                            let mut all = true;
                            for p in tc.kids_named("p") {
                                let mut t2 = String::new();
                                collect_plain_text(p, &mut t2, 0);
                                if !t2.trim().is_empty() {
                                    n += 1;
                                    if !all_runs_bold(p) {
                                        all = false;
                                    }
                                }
                            }
                            if n > 0 && all {
                                header = true;
                            }
                        }
                        let col = row.len();
                        match vmerge {
                            Some(true) => {
                                open.push(OpenV { col, start_row: ri, cs: span, continued: true });
                                row.push(text);
                                for _ in 1..span {
                                    row.push(String::new());
                                }
                            }
                            Some(false) => {
                                if let Some(o) = open.iter_mut().find(|o| o.col == col) {
                                    o.continued = true;
                                }
                                row.push(String::new());
                                for _ in 1..span {
                                    row.push(String::new());
                                }
                            }
                            None => {
                                row.push(text);
                                for _ in 1..span {
                                    row.push(String::new());
                                }
                                if span > 1 {
                                    merges.push(Merge { r: ri, c: col, rs: 1, cs: span });
                                }
                            }
                        }
                    }
                    if !row.is_empty() {
                        rows.push(row);
                    }
                    let done: Vec<OpenV> = open.iter().filter(|o| !o.continued).cloned().collect();
                    open.retain(|o| o.continued);
                    for o in done {
                        let rs = ri.saturating_sub(o.start_row);
                        if rs >= 1 && (rs > 1 || o.cs > 1) {
                            merges.push(Merge { r: o.start_row, c: o.col, rs, cs: o.cs });
                        }
                    }
                    first = false;
                }
                let nrows = rows.len();
                for o in open {
                    let rs = nrows.saturating_sub(o.start_row);
                    if rs >= 1 && (rs > 1 || o.cs > 1) {
                        merges.push(Merge { r: o.start_row, c: o.col, rs, cs: o.cs });
                    }
                }
                if !rows.is_empty() {
                    if doc.paragraphs.is_empty() {
                        doc.paragraphs.push(Paragraph::new());
                    }
                    let mut t = Table { after: doc.paragraphs.len() - 1, rows, header, merges, border, repeat_header };
                    t.clamp_merges();
                    doc.tables.push(t);
                }
            }
            _ => {}
        }
    }
    if doc.paragraphs.is_empty() {
        doc.paragraphs.push(Paragraph::new());
    }

    // Seite, Kopf- und Fußzeile aus sectPr.
    if let Some(sect) = root.find("sectPr") {
        if let Some(sz) = sect.child("pgSz") {
            let w = sz.attr_f("w") / 15.0;
            let h = sz.attr_f("h") / 15.0;
            if (300.0..=3000.0).contains(&w) && (300.0..=3000.0).contains(&h) && sz.attr("w").is_some() {
                doc.page.width = w;
                doc.page.height = h;
            }
        }
        if let Some(m) = sect.child("pgMar") {
            let pick = |attr: &str, default: f32| {
                let v = m.attr_f(attr) / 15.0;
                if m.attr(attr).is_some() && (0.0..=500.0).contains(&v) {
                    v
                } else {
                    default
                }
            };
            doc.page.margin_top = pick("top", doc.page.margin_top);
            doc.page.margin_right = pick("right", doc.page.margin_right);
            doc.page.margin_bottom = pick("bottom", doc.page.margin_bottom);
            doc.page.margin_left = pick("left", doc.page.margin_left);
        }
        if let Some(c) = sect.child("cols") {
            let num = c.attr("num").and_then(|v| v.parse::<u32>().ok()).unwrap_or(1);
            doc.columns = num.clamp(1, 4) as u8;
        }
        let mut page_field = false;
        if let Some(href) = sect.kids_named("headerReference").find(|h| h.attr("type").map(|t| t == "default").unwrap_or(true)) {
            if let Some(target) = href.attr("id").and_then(|id| ooxml::rel_target(&rels, id)) {
                if let Ok(Some(text)) = zip.read_text(&target) {
                    if let Ok(hroot) = ooxml::parse_xml(&text) {
                        let mut ignore = false;
                        doc.header = header_footer_text(&hroot, &mut ignore);
                    }
                }
            }
        }
        if let Some(fref) = sect.kids_named("footerReference").find(|h| h.attr("type").map(|t| t == "default").unwrap_or(true)) {
            if let Some(target) = fref.attr("id").and_then(|id| ooxml::rel_target(&rels, id)) {
                if let Ok(Some(text)) = zip.read_text(&target) {
                    if let Ok(froot) = ooxml::parse_xml(&text) {
                        doc.footer = header_footer_text(&froot, &mut page_field);
                    }
                }
            }
        }
        // "Seite " vor dem Seitenzahl-Feld: die Seitenzahl zeigt StrudelOffice selbst
        // als "Seite X von Y" an; ein Wort "Seite" davor würde doppelt erscheinen.
        if page_field {
            let mut f = doc.footer.trim().to_string();
            for word in ["Seite", "Page", "S."] {
                if f.to_lowercase().ends_with(&word.to_lowercase()) {
                    f.truncate(f.len() - word.len());
                    f = f.trim_end_matches([' ', '·', '-', '–', '/', '|']).trim().to_string();
                    break;
                }
            }
            doc.footer = f;
        }
        doc.page_numbers = page_field;
    }
    doc.normalize();
    Ok(doc)
}

pub(crate) fn title_from_name(name: &str) -> String {
    let base = name.rsplit(['/', '\\']).next().unwrap_or(name);
    let stem = base.rsplit_once('.').map(|(s, _)| s).unwrap_or(base).trim();
    if stem.is_empty() {
        "Dokument1".to_string()
    } else {
        stem.to_string()
    }
}

// ---------------------------------------------------------------------------
// Export: Writer-Dokument -> .docx
// ---------------------------------------------------------------------------

const NS_W: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
const NS_R: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const NS_WP: &str = "http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing";
const NS_A: &str = "http://schemas.openxmlformats.org/drawingml/2006/main";
const NS_PIC: &str = "http://schemas.openxmlformats.org/drawingml/2006/picture";
const XML_HEAD: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n";

const K_OFFICE_DOC: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument";
const K_STYLES: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles";
const K_NUMBERING: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/numbering";
const K_SETTINGS: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/settings";
const K_HEADER: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/header";
const K_FOOTER: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/footer";
const K_IMAGE: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/image";
const K_CORE: &str = "http://schemas.openxmlformats.org/package/2006/relationships/metadata/core-properties";
const K_APP: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/extended-properties";

struct Rels {
    items: Vec<(&'static str, String)>,
}

impl Rels {
    fn new() -> Self {
        Self { items: Vec::new() }
    }
    fn add(&mut self, kind: &'static str, target: &str) -> String {
        self.items.push((kind, target.to_string()));
        format!("rId{}", self.items.len())
    }
    fn xml(&self) -> String {
        let mut s = String::from(XML_HEAD);
        s.push_str("<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">");
        for (i, (kind, target)) in self.items.iter().enumerate() {
            s.push_str(&format!("<Relationship Id=\"rId{}\" Type=\"{kind}\" Target=\"{}\"/>", i + 1, ooxml::xesc(target)));
        }
        s.push_str("</Relationships>");
        s
    }
}

fn hex6(c: &str) -> Option<String> {
    let v = c.trim().trim_start_matches('#');
    if v.len() == 6 && v.chars().all(|ch| ch.is_ascii_hexdigit()) {
        Some(v.to_ascii_uppercase())
    } else {
        None
    }
}

struct Media {
    /// (Endung, Bytes, Beziehungs-Id)
    items: Vec<(String, Vec<u8>, String)>,
}

impl Media {
    fn add(&mut self, src: &str, rels: &mut Rels) -> Option<(String, String, f32, f32)> {
        let (mime, bytes) = ooxml::decode_data_url(src)?;
        let ext = ooxml::ext_for_mime(&mime).to_string();
        let (iw, ih) = ooxml::image_size(&bytes);
        if let Some((_, _, rid)) = self.items.iter().find(|(e, b, _)| *e == ext && *b == bytes) {
            return Some((rid.clone(), ext, iw, ih));
        }
        let n = self.items.len() + 1;
        let rid = rels.add(K_IMAGE, &format!("media/image{n}.{ext}"));
        self.items.push((ext.clone(), bytes, rid.clone()));
        Some((rid, ext, iw, ih))
    }
}

fn rpr_xml(run: &Run) -> String {
    let mut s = String::new();
    if let Some(f) = &run.font {
        let f = ooxml::xesc(f);
        s.push_str(&format!("<w:rFonts w:ascii=\"{f}\" w:hAnsi=\"{f}\" w:cs=\"{f}\"/>"));
    }
    if run.bold {
        s.push_str("<w:b/><w:bCs/>");
    }
    if run.italic {
        s.push_str("<w:i/><w:iCs/>");
    }
    if run.strike {
        s.push_str("<w:strike/>");
    }
    if let Some(c) = &run.color {
        if let Some(hex) = hex6(c) {
            s.push_str(&format!("<w:color w:val=\"{hex}\"/>"));
        }
    }
    if let Some(sz) = run.size {
        if run.image.is_none() {
            let half = (sz * 2.0).round().clamp(2.0, 400.0) as i64;
            s.push_str(&format!("<w:sz w:val=\"{half}\"/><w:szCs w:val=\"{half}\"/>"));
        }
    }
    if run.underline {
        s.push_str("<w:u w:val=\"single\"/>");
    }
    if let Some(h) = &run.highlight {
        if let Some(hex) = hex6(h) {
            s.push_str(&format!("<w:shd w:val=\"clear\" w:color=\"auto\" w:fill=\"{hex}\"/>"));
        }
    }
    if s.is_empty() {
        s
    } else {
        format!("<w:rPr>{s}</w:rPr>")
    }
}

fn text_run_xml(run: &Run) -> String {
    let rpr = rpr_xml(run);
    let mut inner = String::new();
    let mut buf = String::new();
    let flush = |buf: &mut String, inner: &mut String| {
        if !buf.is_empty() {
            inner.push_str(&format!("<w:t xml:space=\"preserve\">{}</w:t>", ooxml::xesc(buf)));
            buf.clear();
        }
    };
    for ch in run.text.chars() {
        match ch {
            '\n' => {
                flush(&mut buf, &mut inner);
                inner.push_str("<w:br/>");
            }
            '\t' => {
                flush(&mut buf, &mut inner);
                inner.push_str("<w:tab/>");
            }
            '\r' => {}
            c => buf.push(c),
        }
    }
    flush(&mut buf, &mut inner);
    format!("<w:r>{rpr}{inner}</w:r>")
}

/// Bildlauf: `run` kann Zuschnitt, Größe, Versatz und Umbruch tragen.
/// `usable` ist die Breite des Satzspiegels (für „Quadrat rechts“).
fn image_run(run: &Run, media: &mut Media, rels: &mut Rels, docpr: &mut u32, usable: f32) -> String {
    let Some(src) = run.image.as_deref() else { return String::new() };
    let width = run.size.unwrap_or(240.0).clamp(8.0, 900.0);
    let Some((rid, ext, iw, ih)) = media.add(src, rels) else { return String::new() };
    let w = width;
    let h = run.image_h.filter(|v| *v > 1.0).unwrap_or(w * ih / iw.max(1.0)).clamp(8.0, 4000.0);
    let cx = ((w as f64) * 9525.0).round() as i64;
    let cy = ((h as f64) * 9525.0).round() as i64;
    let id = *docpr;
    *docpr += 1;
    let crop = run.crop_frac();
    let src_rect = if crop.iter().any(|v| *v > 0.0005) {
        format!(
            "<a:srcRect l=\"{}\" t=\"{}\" r=\"{}\" b=\"{}\"/>",
            (crop[0] * 100000.0).round() as i64,
            (crop[1] * 100000.0).round() as i64,
            (crop[2] * 100000.0).round() as i64,
            (crop[3] * 100000.0).round() as i64
        )
    } else {
        String::new()
    };
    let pic = format!(
        r#"<a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/picture"><pic:pic><pic:nvPicPr><pic:cNvPr id="{id}" name="image{id}.{ext}"/><pic:cNvPicPr/></pic:nvPicPr><pic:blipFill><a:blip r:embed="{rid}"/>{src_rect}<a:stretch><a:fillRect/></a:stretch></pic:blipFill><pic:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="{cx}" cy="{cy}"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></pic:spPr></pic:pic></a:graphicData></a:graphic>"#,
        src_rect = src_rect
    );
    let wrap = run.image_wrap();
    if wrap == "inline" {
        return format!(
            r#"<w:r><w:drawing><wp:inline distT="0" distB="0" distL="0" distR="0"><wp:extent cx="{cx}" cy="{cy}"/><wp:effectExtent l="0" t="0" r="0" b="0"/><wp:docPr id="{id}" name="Bild {id}"/><wp:cNvGraphicFramePr><a:graphicFrameLocks noChangeAspect="1"/></wp:cNvGraphicFramePr>{pic}</wp:inline></w:drawing></w:r>"#,
            pic = pic
        );
    }
    let (dx, dy) = run.image_pos();
    let emu = |v: f32| ((v as f64) * 9525.0).round() as i64;
    let (ph_off, pv_off, wrap_xml, behind) = match wrap {
        "squareLeft" => (emu(dx), emu(dy), "<wp:wrapSquare wrapText=\"right\"/>".to_string(), false),
        "squareRight" => (emu(usable - w + dx), emu(dy), "<wp:wrapSquare wrapText=\"left\"/>".to_string(), false),
        "behind" => (emu(dx), emu(dy), "<wp:wrapNone/>".to_string(), true),
        _ => (emu(dx), emu(dy), "<wp:wrapNone/>".to_string(), false),
    };
    let (ph_rel, pv_rel) = if wrap.starts_with("square") { ("column", "paragraph") } else { ("column", "paragraph") };
    format!(
        r#"<w:r><w:drawing><wp:anchor distT="0" distB="0" distL="114300" distR="114300" simplePos="0" relativeHeight="{rh}" behindDoc="{behind}" locked="0" layoutInCell="1" allowOverlap="1"><wp:simplePos x="0" y="0"/><wp:positionH relativeFrom="{ph_rel}"><wp:posOffset>{ph_off}</wp:posOffset></wp:positionH><wp:positionV relativeFrom="{pv_rel}"><wp:posOffset>{pv_off}</wp:posOffset></wp:positionV><wp:extent cx="{cx}" cy="{cy}"/><wp:effectExtent l="0" t="0" r="0" b="0"/>{wrap_xml}<wp:docPr id="{id}" name="Bild {id}"/><wp:cNvGraphicFramePr><a:graphicFrameLocks noChangeAspect="1"/></wp:cNvGraphicFramePr>{pic}</wp:anchor></w:drawing></w:r>"#,
        rh = if behind { 1 } else { 4 },
        behind = if behind { 1 } else { 0 },
        ph_rel = ph_rel,
        pv_rel = pv_rel,
        ph_off = ph_off,
        pv_off = pv_off,
        wrap_xml = wrap_xml,
        pic = pic
    )
}

fn para_xml(p: &Paragraph, media: &mut Media, rels: &mut Rels, docpr: &mut u32, usable: f32) -> String {
    let mut ppr = String::new();
    match p.style.as_deref() {
        Some("title") => ppr.push_str("<w:pStyle w:val=\"Title\"/>"),
        Some("h1") => ppr.push_str("<w:pStyle w:val=\"Heading1\"/>"),
        Some("h2") => ppr.push_str("<w:pStyle w:val=\"Heading2\"/>"),
        Some("quote") => ppr.push_str("<w:pStyle w:val=\"Quote\"/>"),
        _ => {}
    }
    if p.break_before {
        ppr.push_str("<w:pageBreakBefore/>");
    }
    if let Some(color) = &p.border {
        let c = hex_no_hash(color);
        ppr.push_str(&format!(
            "<w:pBdr><w:top w:val=\"single\" w:sz=\"6\" w:space=\"4\" w:color=\"{c}\"/><w:left w:val=\"single\" w:sz=\"6\" w:space=\"4\" w:color=\"{c}\"/><w:bottom w:val=\"single\" w:sz=\"6\" w:space=\"4\" w:color=\"{c}\"/><w:right w:val=\"single\" w:sz=\"6\" w:space=\"4\" w:color=\"{c}\"/></w:pBdr>"
        ));
    }
    let ilvl = p.indent.min(8);
    match p.list {
        ListKind::Bullet => ppr.push_str(&format!("<w:numPr><w:ilvl w:val=\"{ilvl}\"/><w:numId w:val=\"1\"/></w:numPr>")),
        ListKind::Number => ppr.push_str(&format!("<w:numPr><w:ilvl w:val=\"{ilvl}\"/><w:numId w:val=\"2\"/></w:numPr>")),
        ListKind::None => {}
    }
    let jc = match p.align {
        Align::Center => Some("center"),
        Align::Right => Some("right"),
        Align::Justify => Some("both"),
        Align::Left => None,
    };
    if let Some(j) = jc {
        ppr.push_str(&format!("<w:jc w:val=\"{j}\"/>"));
    }
    let mut runs = String::new();
    for r in &p.runs {
        if r.image.is_some() {
            runs.push_str(&image_run(r, media, rels, docpr, usable));
        } else if !r.text.is_empty() {
            runs.push_str(&text_run_xml(r));
        }
    }
    let ppr = if ppr.is_empty() { String::new() } else { format!("<w:pPr>{ppr}</w:pPr>") };
    format!("<w:p>{ppr}{runs}</w:p>")
}

/// DrawingML anchor for a shape or text box at a fixed page position.
/// `inner` is the `<wps:wsp>` content (already built for the box at 0,0).
fn anchor_xml(id: u32, name: &str, x: f32, y: f32, w: f32, h: f32, prst: &str, inner: &str) -> String {
    let emu = |v: f32| ((v.max(0.0) as f64) * 9525.0).round() as i64;
    let (ox, oy, cx, cy) = (emu(x), emu(y), emu(w).max(1), emu(h).max(1));
    format!(
        r#"<w:p><w:r><w:drawing><wp:anchor distT="0" distB="0" distL="0" distR="0" simplePos="0" relativeHeight="2" behindDoc="0" locked="0" layoutInCell="1" allowOverlap="1"><wp:simplePos x="0" y="0"/><wp:positionH relativeFrom="page"><wp:posOffset>{ox}</wp:posOffset></wp:positionH><wp:positionV relativeFrom="page"><wp:posOffset>{oy}</wp:posOffset></wp:positionV><wp:extent cx="{cx}" cy="{cy}"/><wp:effectExtent l="0" t="0" r="0" b="0"/><wp:wrapNone/><wp:docPr id="{id}" name="{name}"/><wp:cNvGraphicFramePr/><a:graphic><a:graphicData uri="http://schemas.microsoft.com/office/word/2010/wordprocessingShape"><wps:wsp><wps:cNvSpPr txBox="1"/><wps:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="{cx}" cy="{cy}"/></a:xfrm><a:prstGeom prst="{prst}"><a:avLst/></a:prstGeom>{spPr}</wps:spPr>{txbx}<wps:bodyPr rot="0" vert="horz" wrap="square" lIns="45720" tIns="22860" rIns="45720" bIns="22860" anchor="t"><a:noAutofit/></wps:bodyPr></wps:wsp></a:graphicData></a:graphic></wp:anchor></w:drawing></w:r></w:p>"#,
        name = ooxml::xesc(name),
        prst = prst,
        spPr = inner_part(inner, "fill"),
        txbx = inner_part(inner, "txbx"),
    )
}

/// Splits the helper string built by [`textbox_wsp`] / [`shape_wsp`] into
/// the fill part and the text box part.
fn inner_part(inner: &str, which: &str) -> String {
    let (fill, tx) = inner.split_once("\u{1}").unwrap_or((inner, ""));
    if which == "fill" {
        fill.to_string()
    } else {
        tx.to_string()
    }
}

/// Fill/line XML for a shape. `fill` empty = no fill.
fn fill_xml(fill: &str, line: &str) -> String {
    let mut s = String::new();
    if fill.trim().is_empty() {
        s.push_str("<a:noFill/>");
    } else {
        s.push_str(&format!("<a:solidFill><a:srgbClr val=\"{}\"/></a:solidFill>", hex_no_hash(fill)));
    }
    if line.trim().is_empty() {
        s.push_str("<a:ln><a:noFill/></a:ln>");
    } else {
        s.push_str(&format!("<a:ln w=\"12700\"><a:solidFill><a:srgbClr val=\"{}\"/></a:solidFill></a:ln>", hex_no_hash(line)));
    }
    s
}

fn textbox_xml(tb: &TextBox, docpr: &mut u32) -> String {
    let id = *docpr;
    *docpr += 1;
    let mut paras = String::new();
    for line in tb.text.split('\n') {
        if line.is_empty() {
            paras.push_str("<w:p/>");
        } else {
            paras.push_str(&format!("<w:p><w:r><w:t xml:space=\"preserve\">{}</w:t></w:r></w:p>", ooxml::xesc(line)));
        }
    }
    let txbx = format!("<wps:txbx><w:txbxContent>{paras}</w:txbxContent></wps:txbx>");
    let fill = fill_xml(tb.fill.as_deref().unwrap_or(""), tb.border.as_deref().unwrap_or(""));
    anchor_xml(id, &format!("Textfeld {id}"), tb.x, tb.y, tb.w, tb.h, "rect", &format!("{fill}\u{1}{txbx}"))
}

fn docshape_xml(sh: &DocShape, docpr: &mut u32) -> String {
    let id = *docpr;
    *docpr += 1;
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
    let sp = fill_xml(&fill, &sh.line);
    anchor_xml(id, &format!("Form {id}"), sh.x, sh.y, sh.w, sh.h, prst, &format!("{sp}\u{1}"))
}

fn table_tc_xml(text: &str, cs: usize, is_head: bool, cw: i64, vmerge: Option<bool>) -> String {
    let mut tcpr = format!("<w:tcW w:w=\"{}\" w:type=\"dxa\"/>", cw * cs.max(1) as i64);
    if cs > 1 {
        tcpr.push_str(&format!("<w:gridSpan w:val=\"{cs}\"/>"));
    }
    if let Some(restart) = vmerge {
        tcpr.push_str(if restart { "<w:vMerge w:val=\"restart\"/>" } else { "<w:vMerge/>" });
    }
    if is_head {
        tcpr.push_str("<w:shd w:val=\"clear\" w:color=\"auto\" w:fill=\"DBE5F4\"/>");
    }
    tcpr.push_str("<w:vAlign w:val=\"center\"/>");
    if text.is_empty() && vmerge == Some(false) {
        return format!("<w:tc><w:tcPr>{tcpr}</w:tcPr><w:p/></w:tc>");
    }
    let ppr = if is_head { "<w:pPr><w:rPr><w:b/><w:color w:val=\"1F3864\"/></w:rPr></w:pPr>" } else { "" };
    let rpr = if is_head { "<w:rPr><w:b/><w:color w:val=\"1F3864\"/></w:rPr>" } else { "" };
    let mut runs = String::new();
    for (li, line) in text.split('\n').enumerate() {
        if li > 0 {
            runs.push_str(&format!("<w:r>{rpr}<w:br/></w:r>"));
        }
        if !line.is_empty() {
            runs.push_str(&format!("<w:r>{rpr}<w:t xml:space=\"preserve\">{}</w:t></w:r>", ooxml::xesc(line)));
        }
    }
    format!("<w:tc><w:tcPr>{tcpr}</w:tcPr><w:p>{ppr}{runs}</w:p></w:tc>")
}

fn table_xml(t: &Table) -> String {
    let cols = t.cols().max(1);
    let cw = (9000i64 / cols as i64).max(200);
    let mut x = String::from("<w:tbl><w:tblPr><w:tblW w:w=\"0\" w:type=\"auto\"/><w:tblBorders>");
    let mode = t.border_mode();
    let on = |side: &str| -> bool {
        match mode {
            "none" => false,
            "outer" => matches!(side, "top" | "left" | "bottom" | "right"),
            "horizontal" => matches!(side, "top" | "bottom" | "insideH"),
            _ => true,
        }
    };
    for side in ["top", "left", "bottom", "right", "insideH", "insideV"] {
        if on(side) {
            x.push_str(&format!("<w:{side} w:val=\"single\" w:sz=\"4\" w:space=\"0\" w:color=\"auto\"/>"));
        } else {
            x.push_str(&format!("<w:{side} w:val=\"nil\"/>"));
        }
    }
    x.push_str("</w:tblBorders><w:tblCellMar><w:top w:w=\"28\" w:type=\"dxa\"/><w:left w:w=\"108\" w:type=\"dxa\"/><w:bottom w:w=\"28\" w:type=\"dxa\"/><w:right w:w=\"108\" w:type=\"dxa\"/></w:tblCellMar></w:tblPr><w:tblGrid>");
    for _ in 0..cols {
        x.push_str(&format!("<w:gridCol w:w=\"{cw}\"/>"));
    }
    x.push_str("</w:tblGrid>");
    for ri in 0..t.rows.len() {
        let is_head = t.header && ri == 0;
        x.push_str("<w:tr>");
        if is_head && t.repeat_header {
            x.push_str("<w:trPr><w:tblHeader/></w:trPr>");
        }
        let mut ci = 0usize;
        while ci < cols {
            if let Some(m) = t.merge_covering(ri, ci) {
                if ci == m.c {
                    if ri == m.r {
                        let vm = if m.rs > 1 { Some(true) } else { None };
                        x.push_str(&table_tc_xml(t.cell(ri, ci), m.cs, is_head, cw, vm));
                    } else {
                        x.push_str(&table_tc_xml("", m.cs, false, cw, Some(false)));
                    }
                    ci += m.cs.max(1);
                    continue;
                }
                ci += 1;
                continue;
            }
            x.push_str(&table_tc_xml(t.cell(ri, ci), 1, is_head, cw, None));
            ci += 1;
        }
        x.push_str("</w:tr>");
    }
    x.push_str("</w:tbl>");
    x
}

fn header_xml(text: &str) -> String {
    let mut s = format!("{XML_HEAD}<w:hdr xmlns:w=\"{NS_W}\" xmlns:r=\"{NS_R}\">");
    for line in text.split('\n') {
        if line.is_empty() {
            s.push_str("<w:p/>");
        } else {
            s.push_str(&format!("<w:p><w:r><w:t xml:space=\"preserve\">{}</w:t></w:r></w:p>", ooxml::xesc(line)));
        }
    }
    s.push_str("</w:hdr>");
    s
}

fn footer_xml(text: &str, page_numbers: bool) -> String {
    let text = text.trim_end();
    let mut runs = String::new();
    if !text.is_empty() {
        runs.push_str(&format!("<w:r><w:t xml:space=\"preserve\">{}</w:t></w:r>", ooxml::xesc(text)));
    }
    if page_numbers {
        if !text.is_empty() {
            runs.push_str("<w:r><w:t xml:space=\"preserve\"> · Seite </w:t></w:r>");
        } else {
            runs.push_str("<w:r><w:t xml:space=\"preserve\">Seite </w:t></w:r>");
        }
        runs.push_str("<w:r><w:fldChar w:fldCharType=\"begin\"/></w:r><w:r><w:instrText xml:space=\"preserve\"> PAGE </w:instrText></w:r><w:r><w:fldChar w:fldCharType=\"separate\"/></w:r><w:r><w:t>1</w:t></w:r><w:r><w:fldChar w:fldCharType=\"end\"/></w:r>");
    }
    if runs.is_empty() {
        runs.push_str("<w:r><w:t xml:space=\"preserve\"></w:t></w:r>");
    }
    format!("{XML_HEAD}<w:ftr xmlns:w=\"{NS_W}\" xmlns:r=\"{NS_R}\"><w:p>{runs}</w:p></w:ftr>")
}

fn styles_xml(font_family: &str, font_size: f32) -> String {
    let ff = ooxml::xesc(font_family);
    let sz = (font_size * 2.0).round().clamp(2.0, 400.0) as i64;
    format!(
        r#"{XML_HEAD}<w:styles xmlns:w="{NS_W}"><w:docDefaults><w:rPrDefault><w:rPr><w:rFonts w:ascii="{ff}" w:hAnsi="{ff}" w:cs="{ff}"/><w:sz w:val="{sz}"/><w:szCs w:val="{sz}"/><w:lang w:val="de-DE"/></w:rPr></w:rPrDefault><w:pPrDefault><w:pPr><w:spacing w:after="120" w:line="259" w:lineRule="auto"/></w:pPr></w:pPrDefault></w:docDefaults><w:style w:type="paragraph" w:default="1" w:styleId="Normal"><w:name w:val="Normal"/><w:qFormat/></w:style><w:style w:type="paragraph" w:styleId="Title"><w:name w:val="Title"/><w:basedOn w:val="Normal"/><w:next w:val="Normal"/><w:qFormat/><w:pPr><w:spacing w:before="240" w:after="120"/></w:pPr><w:rPr><w:rFonts w:ascii="Calibri Light" w:hAnsi="Calibri Light"/><w:color w:val="1F3864"/><w:sz w:val="56"/><w:szCs w:val="56"/></w:rPr></w:style><w:style w:type="paragraph" w:styleId="Heading1"><w:name w:val="heading 1"/><w:basedOn w:val="Normal"/><w:next w:val="Normal"/><w:qFormat/><w:pPr><w:keepNext/><w:spacing w:before="240" w:after="120"/><w:outlineLvl w:val="0"/></w:pPr><w:rPr><w:rFonts w:ascii="Calibri Light" w:hAnsi="Calibri Light"/><w:color w:val="2B579A"/><w:sz w:val="36"/><w:szCs w:val="36"/></w:rPr></w:style><w:style w:type="paragraph" w:styleId="Heading2"><w:name w:val="heading 2"/><w:basedOn w:val="Normal"/><w:next w:val="Normal"/><w:qFormat/><w:pPr><w:keepNext/><w:spacing w:before="200" w:after="100"/><w:outlineLvl w:val="1"/></w:pPr><w:rPr><w:rFonts w:ascii="Calibri Light" w:hAnsi="Calibri Light"/><w:color w:val="2B579A"/><w:sz w:val="28"/><w:szCs w:val="28"/></w:rPr></w:style><w:style w:type="paragraph" w:styleId="Quote"><w:name w:val="Quote"/><w:basedOn w:val="Normal"/><w:next w:val="Normal"/><w:qFormat/><w:pPr><w:pBdr><w:left w:val="single" w:sz="18" w:space="8" w:color="2B579A"/></w:pBdr><w:ind w:left="284"/></w:pPr><w:rPr><w:rFonts w:ascii="Georgia" w:hAnsi="Georgia"/><w:color w:val="404040"/></w:rPr></w:style><w:style w:type="character" w:default="1" w:styleId="DefaultParagraphFont"><w:name w:val="Default Paragraph Font"/><w:uiPriority w:val="1"/><w:semiHidden/><w:unhideWhenUsed/></w:style><w:style w:type="table" w:default="1" w:styleId="TableNormal"><w:name w:val="Normal Table"/><w:uiPriority w:val="99"/><w:semiHidden/><w:unhideWhenUsed/><w:tblPr><w:tblInd w:w="0" w:type="dxa"/><w:tblCellMar><w:top w:w="0" w:type="dxa"/><w:left w:w="108" w:type="dxa"/><w:bottom w:w="0" w:type="dxa"/><w:right w:w="108" w:type="dxa"/></w:tblCellMar></w:tblPr></w:style></w:styles>"#
    )
}

fn numbering_xml() -> String {
    let mut s = format!("{XML_HEAD}<w:numbering xmlns:w=\"{NS_W}\">");
    // abstractNum 0: Aufzählung, abstractNum 1: Nummerierung – je 9 Ebenen.
    for (id, number) in [(0, false), (1, true)] {
        s.push_str(&format!("<w:abstractNum w:abstractNumId=\"{id}\"><w:multiLevelType w:val=\"hybridMultilevel\"/>"));
        for lvl in 0..9 {
            let left = 720 * (lvl + 1);
            let (fmt, text) = if number { ("decimal", format!("%{}", lvl + 1)) } else { ("bullet", "•".to_string()) };
            s.push_str(&format!(
                "<w:lvl w:ilvl=\"{lvl}\"><w:start w:val=\"1\"/><w:numFmt w:val=\"{fmt}\"/><w:lvlText w:val=\"{text}\"/><w:lvlJc w:val=\"left\"/><w:pPr><w:ind w:left=\"{left}\" w:hanging=\"360\"/></w:pPr></w:lvl>"
            ));
        }
        s.push_str("</w:abstractNum>");
    }
    s.push_str("<w:num w:numId=\"1\"><w:abstractNumId w:val=\"0\"/></w:num><w:num w:numId=\"2\"><w:abstractNumId w:val=\"1\"/></w:num></w:numbering>");
    s
}

/// Schreibt ein Writer-Dokument als .docx. Übernommen wird alles, was auch
/// der Import liest: Überschriften, Absätze, Schrift, Größe, Fett/Kursiv/
/// Unterstrichen/Durchgestrichen, Farben, Ausrichtung, Listen, Tabellen,
/// Bilder, Seitenumbrüche, Seitenformat mit Rändern sowie Kopf- und Fußzeile
/// mit Seitenzahl-Feld. Nicht geschrieben werden Spalten, Textfelder, Formen
/// und Fußnoten (die das Modell nicht kennt).
pub fn export_docx(doc: &Document) -> Vec<u8> {
    let mut rels = Rels::new();
    rels.add(K_STYLES, "styles.xml");
    rels.add(K_NUMBERING, "numbering.xml");
    rels.add(K_SETTINGS, "settings.xml");
    let header_rid = if !doc.header.is_empty() { Some(rels.add(K_HEADER, "header1.xml")) } else { None };
    let footer_rid = if !doc.footer.is_empty() || doc.page_numbers { Some(rels.add(K_FOOTER, "footer1.xml")) } else { None };

    let mut media = Media { items: Vec::new() };
    let mut docpr = 1u32;
    let n = doc.paragraphs.len();
    let mut body = String::new();
    let mut last_table = false;
    let usable = (doc.page.width - doc.page.margin_left - doc.page.margin_right).max(120.0);
    for (i, p) in doc.paragraphs.iter().enumerate() {
        body.push_str(&para_xml(p, &mut media, &mut rels, &mut docpr, usable));
        last_table = false;
        for t in doc.tables.iter().filter(|t| t.after == i) {
            body.push_str(&table_xml(t));
            last_table = true;
        }
    }
    for t in doc.tables.iter().filter(|t| t.after >= n) {
        body.push_str(&table_xml(t));
        last_table = true;
    }
    // Textfelder und Formen an fester Stelle. Sie stehen nach den Absätzen und
    // sind selbst Absätze – der Absatz nach einer Tabelle am Dokumentende ist
    // damit schon vorhanden (kein leeres Extra-Blatt beim erneuten Öffnen).
    for tb in &doc.textboxes {
        body.push_str(&textbox_xml(tb, &mut docpr));
        last_table = false;
    }
    for sh in &doc.shapes {
        body.push_str(&docshape_xml(sh, &mut docpr));
        last_table = false;
    }
    // Word erwartet nach einer Tabelle am Dokumentende noch einen Absatz.
    if body.is_empty() || last_table {
        body.push_str("<w:p/>");
    }

    let tw = |px: f32| -> i64 { (px * 15.0).round().clamp(0.0, 30000.0) as i64 };
    let pw = tw(doc.page.width).max(1000);
    let ph = tw(doc.page.height).max(1000);
    let mut sect = String::from("<w:sectPr>");
    if let Some(rid) = &header_rid {
        sect.push_str(&format!("<w:headerReference w:type=\"default\" r:id=\"{rid}\"/>"));
    }
    if let Some(rid) = &footer_rid {
        sect.push_str(&format!("<w:footerReference w:type=\"default\" r:id=\"{rid}\"/>"));
    }
    sect.push_str(&format!("<w:pgSz w:w=\"{pw}\" w:h=\"{ph}\"{} />", if pw > ph { " w:orient=\"landscape\"" } else { "" }));
    sect.push_str(&format!(
        "<w:pgMar w:top=\"{}\" w:right=\"{}\" w:bottom=\"{}\" w:left=\"{}\" w:header=\"720\" w:footer=\"720\" w:gutter=\"0\"/>",
        tw(doc.page.margin_top),
        tw(doc.page.margin_right),
        tw(doc.page.margin_bottom),
        tw(doc.page.margin_left)
    ));
    if doc.columns > 1 {
        sect.push_str(&format!("<w:cols w:num=\"{}\" w:space=\"720\"/><w:docGrid w:linePitch=\"360\"/></w:sectPr>", doc.columns.clamp(1, 4)));
    } else {
        sect.push_str("<w:cols w:space=\"720\"/><w:docGrid w:linePitch=\"360\"/></w:sectPr>");
    }

    let document = format!(
        r#"{XML_HEAD}<w:document xmlns:w="{NS_W}" xmlns:r="{NS_R}" xmlns:wp="{NS_WP}" xmlns:a="{NS_A}" xmlns:pic="{NS_PIC}" xmlns:wps="http://schemas.microsoft.com/office/word/2010/wordprocessingShape"><w:body>{body}{sect}</w:body></w:document>"#
    );

    let mut overrides = String::new();
    if header_rid.is_some() {
        overrides.push_str("<Override PartName=\"/word/header1.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.header+xml\"/>");
    }
    if footer_rid.is_some() {
        overrides.push_str("<Override PartName=\"/word/footer1.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.footer+xml\"/>");
    }
    let content_types = format!(
        r#"{XML_HEAD}<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Default Extension="png" ContentType="image/png"/><Default Extension="jpeg" ContentType="image/jpeg"/><Default Extension="jpg" ContentType="image/jpeg"/><Default Extension="gif" ContentType="image/gif"/><Default Extension="bmp" ContentType="image/bmp"/><Default Extension="webp" ContentType="image/webp"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/><Override PartName="/word/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.styles+xml"/><Override PartName="/word/numbering.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.numbering+xml"/><Override PartName="/word/settings.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.settings+xml"/>{overrides}<Override PartName="/docProps/core.xml" ContentType="application/vnd.openxmlformats-package.core-properties+xml"/><Override PartName="/docProps/app.xml" ContentType="application/vnd.openxmlformats-officedocument.extended-properties+xml"/></Types>"#
    );
    let root_rels = format!(
        r#"{XML_HEAD}<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="{K_OFFICE_DOC}" Target="word/document.xml"/><Relationship Id="rId2" Type="{K_CORE}" Target="docProps/core.xml"/><Relationship Id="rId3" Type="{K_APP}" Target="docProps/app.xml"/></Relationships>"#
    );
    let settings = format!(
        r#"{XML_HEAD}<w:settings xmlns:w="{NS_W}"><w:zoom w:percent="100"/><w:defaultTabStop w:val="720"/><w:characterSpacingControl w:val="doNotCompress"/></w:settings>"#
    );

    let mut zip = ooxml::ZipWriter::new();
    zip.add_text("[Content_Types].xml", &content_types);
    zip.add_text("_rels/.rels", &root_rels);
    zip.add_text("docProps/core.xml", &ooxml::core_xml(&doc.title));
    zip.add_text("docProps/app.xml", &ooxml::app_xml());
    zip.add_text("word/document.xml", &document);
    zip.add_text("word/_rels/document.xml.rels", &rels.xml());
    zip.add_text("word/styles.xml", &styles_xml(&doc.font_family, doc.font_size));
    zip.add_text("word/numbering.xml", &numbering_xml());
    zip.add_text("word/settings.xml", &settings);
    if header_rid.is_some() {
        zip.add_text("word/header1.xml", &header_xml(&doc.header));
    }
    if footer_rid.is_some() {
        zip.add_text("word/footer1.xml", &footer_xml(&doc.footer, doc.page_numbers));
    }
    for (i, (ext, bytes, _)) in media.items.iter().enumerate() {
        zip.add(&format!("word/media/image{}.{ext}", i + 1), bytes);
    }
    zip.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    const BASIS: &[u8] = include_bytes!("../../../testdata/import-basis.docx");

    #[test]
    fn imports_headings_text_formatting_lists_table_image_break_header_footer() {
        let doc = import_docx(BASIS, "import-basis.docx").unwrap();
        assert_eq!(doc.title, "Import-Basis");
        // Überschrift 1 als Preset, mit Text
        let h1 = doc.paragraphs.iter().find(|p| p.style.as_deref() == Some("h1")).expect("Überschrift 1 fehlt");
        assert_eq!(h1.text(), "Import-Basis");
        let h2 = doc.paragraphs.iter().find(|p| p.style.as_deref() == Some("h2")).expect("Überschrift 2 fehlt");
        assert_eq!(h2.text(), "Abschnitt zwei");
        // Formatierte Läufe im zweiten Absatz
        let fmt = doc.paragraphs.iter().find(|p| p.text().starts_with("Fett und kursiv")).expect("Formatabsatz fehlt");
        let txt = fmt.text();
        assert_eq!(txt, "Fett und kursiv, unterstrichen sowie groß und bunt.");
        let bold = fmt.runs.iter().find(|r| r.text == "Fett").unwrap();
        assert!(bold.bold);
        let italic = fmt.runs.iter().find(|r| r.text == "kursiv").unwrap();
        assert!(italic.italic);
        let under = fmt.runs.iter().find(|r| r.text == "unterstrichen").unwrap();
        assert!(under.underline);
        let big = fmt.runs.iter().find(|r| r.text == "groß und bunt").unwrap();
        assert_eq!(big.size, Some(16.0));
        assert_eq!(big.font.as_deref(), Some("Arial"));
        assert_eq!(big.color.as_deref(), Some("#c00000"));
        // Ausrichtung
        assert!(doc.paragraphs.iter().any(|p| p.align == Align::Center && p.text() == "Dieser Absatz ist zentriert."));
        assert!(doc.paragraphs.iter().any(|p| p.align == Align::Right && p.text() == "Dieser Absatz ist rechtsbündig."));
        assert!(doc.paragraphs.iter().any(|p| p.align == Align::Justify && p.text().starts_with("Ein Blocksatz-Absatz")));
        // Listen: Aufzählung und Nummerierung, Reihenfolge bleibt
        let bullets: Vec<String> = doc.paragraphs.iter().filter(|p| p.list == ListKind::Bullet).map(|p| p.text()).collect();
        assert_eq!(bullets, vec!["Erster Punkt".to_string(), "Zweiter Punkt".to_string()]);
        let numbers: Vec<String> = doc.paragraphs.iter().filter(|p| p.list == ListKind::Number).map(|p| p.text()).collect();
        assert_eq!(numbers, vec!["Erster Schritt".to_string(), "Zweiter Schritt".to_string()]);
        // Tabelle: 3 x 3, Kopfzeile fett, steht nach dem Absatz davor
        let tbl = doc.tables.first().expect("Tabelle fehlt");
        assert!(tbl.header);
        assert_eq!(tbl.rows.len(), 3);
        assert_eq!(tbl.rows[0], vec!["Monat", "Umsatz", "Gewinn"]);
        assert_eq!(tbl.rows[2], vec!["Feb", "150", "40"]);
        let anchor = doc.paragraphs.get(tbl.after).map(|p| p.text()).unwrap_or_default();
        assert_eq!(anchor, "Zweiter Schritt");
        // Bild als Daten-URL mit Breite (2,2 Zoll = 211 px)
        let img = doc.paragraphs.iter().flat_map(|p| p.runs.iter()).find(|r| r.image.is_some()).expect("Bild fehlt");
        let src = img.image.as_ref().unwrap();
        assert!(src.starts_with("data:image/png;base64,"));
        assert!((img.size.unwrap_or(0.0) - 211.2).abs() < 2.0);
        // Reihenfolge: Bild steht zwischen "Nach der Tabelle" und "Text nach dem Bild"
        let idx_img = doc.paragraphs.iter().position(|p| p.runs.iter().any(|r| r.image.is_some())).unwrap();
        let idx_before = doc.paragraphs.iter().position(|p| p.text() == "Nach der Tabelle folgt ein Bild:").unwrap();
        let idx_after = doc.paragraphs.iter().position(|p| p.text() == "Text nach dem Bild.").unwrap();
        assert!(idx_before < idx_img && idx_img < idx_after);
        // Seitenumbruch: der Absatz danach beginnt auf neuer Seite
        let after = doc.paragraphs.iter().find(|p| p.text() == "Text auf Seite zwei des Basisdokuments.").expect("Text nach Umbruch fehlt");
        assert!(after.break_before);
        let before = doc.paragraphs.iter().position(|p| p.text() == "Text nach dem Bild.").unwrap();
        let after_idx = doc.paragraphs.iter().position(|p| p.text() == "Text auf Seite zwei des Basisdokuments.").unwrap();
        assert!(after_idx > before);
        // Kopf- und Fußzeile mit Seitenzahl
        assert_eq!(doc.header, "StrudelOffice Testbericht");
        // Das Wort "Seite" vor dem Seitenzahl-Feld wird entfernt (die Seitenzahl zeigt StrudelOffice selbst an).
        assert_eq!(doc.footer, "");
        assert!(doc.page_numbers);
        // Speichern und neu laden verliert nichts
        let json = doc.to_json();
        let back = Document::from_json(&json).unwrap();
        assert_eq!(back.paragraphs.len(), doc.paragraphs.len());
        assert_eq!(back.tables, doc.tables);
        assert_eq!(back.header, doc.header);
        assert!(back.page_numbers);
    }

    #[test]
    fn typical_twenty_page_document_imports_completely() {
        let data = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../testdata/typisch-20-seiten.docx")).unwrap();
        let doc = import_docx(&data, "typisch-20-seiten.docx").unwrap();
        assert_eq!(doc.paragraphs.len(), 90, "Absätze");
        assert_eq!(doc.tables.len(), 5, "Tabellen fehlen");
        assert_eq!(doc.tables[0].rows.len(), 5);
        assert_eq!(doc.tables[0].rows[0][0], "Spalte 1");
        let images = doc.paragraphs.iter().flat_map(|p| p.runs.iter()).filter(|r| r.image.is_some()).count();
        assert_eq!(images, 4);
        let h1 = doc.paragraphs.iter().filter(|p| p.style.as_deref() == Some("h1")).count();
        assert_eq!(h1, 15); // Titel + 14 Kapitel
        assert!(doc.paragraphs.iter().any(|p| p.text() == "14. Kapitel: Ergebnisse und Einordnung"));
        let breaks = doc.paragraphs.iter().filter(|p| p.break_before).count();
        assert!(breaks >= 4, "Seitenumbrüche fehlen: {breaks}");
        // Reihenfolge: letzter Absatz stammt aus dem letzten Kapitel
        let last_text: Vec<String> = doc.paragraphs.iter().rev().take(4).map(|p| p.text()).collect();
        assert!(last_text.iter().any(|t| t.contains("14.2 zur Umsetzung")), "{last_text:?}");
    }

    #[test]
    fn broken_or_foreign_files_give_clear_german_errors() {
        let broken = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../testdata/kaputt.docx")).unwrap();
        let err = import_docx(&broken, "kaputt.docx").unwrap_err();
        assert!(err.contains("beschädigt"), "{err}");
        let wrong = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../testdata/falsch.docx")).unwrap();
        let err = import_docx(&wrong, "falsch.docx").unwrap_err();
        assert!(err.contains("beschädigt"), "{err}");
        let empty = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../testdata/leer.docx")).unwrap();
        assert!(import_docx(&empty, "leer.docx").is_err());
    }
}


#[cfg(test)]
mod tests_i {
    use super::*;

    #[test]
    fn columns_textbox_and_theme_color_are_imported_with_hint() {
        let data = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../testdata/alltag-writer.docx")).unwrap();
        // Spalten und Textfelder werden jetzt übernommen: keine Hinweise mehr.
        let hints = import_hints(&data);
        assert!(hints.is_empty(), "Hinweise: {:?}", hints);
        let doc = import_docx(&data, "alltag-writer.docx").unwrap();
        let text: String = doc.paragraphs.iter().map(|p| p.text()).collect::<Vec<_>>().join("\n");
        assert!(!text.contains("Text im Textfeld bleibt erhalten"), "Textfeld ist kein Absatz mehr: {}", text);
        assert!(text.contains("Absatz im Spaltenlayout"), "Text: {}", text);
        assert_eq!(doc.columns, 2, "zwei Spalten");
        assert_eq!(doc.textboxes.len(), 1);
        assert!(doc.textboxes[0].text.contains("Text im Textfeld bleibt erhalten"));
        assert!(doc.textboxes[0].text.contains("Zweite Zeile im Feld"));
        // Designfarbe accent2 (#c0504d aus dem Theme der Datei) statt der Ersatzfarbe #123456
        let run = doc
            .paragraphs
            .iter()
            .flat_map(|p| p.runs.iter())
            .find(|r| r.text.contains("Designfarbe"))
            .expect("Absatz mit Designfarbe");
        assert_eq!(run.color.as_deref(), Some("#c0504d"));
        // Rundlauf: Textfeld, Rahmen und Spalten bleiben erhalten
        let out = export_docx(&doc);
        let back = import_docx(&out, "export.docx").unwrap();
        assert_eq!(back.columns, 2);
        assert_eq!(back.textboxes.len(), 1);
        assert!(back.textboxes[0].text.contains("Text im Textfeld bleibt erhalten"));
        assert_eq!(crate::roundtrip::compare_docx(&doc, &back), Vec::<String>::new());
        assert!(import_hints(&out).is_empty(), "Export erzeugt keine Hinweise: {:?}", import_hints(&out));
    }
}

#[cfg(test)]
mod tests_j {
    use super::*;

    #[test]
    fn columns_border_textbox_and_shape_import_export_and_roundtrip() {
        let data = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../testdata/j-writer.docx")).unwrap();
        let hints = import_hints(&data);
        assert!(hints.is_empty(), "Hinweise: {:?}", hints);
        let doc = import_docx(&data, "j-writer.docx").unwrap();
        assert_eq!(doc.columns, 2);
        assert_eq!(doc.textboxes.len(), 1);
        let tb = &doc.textboxes[0];
        assert_eq!(tb.text, "Textfeld an fester Stelle\nZweite Zeile im Feld");
        assert!((tb.x - 180.0).abs() < 0.05 && (tb.y - 240.0).abs() < 0.05 && (tb.w - 240.0).abs() < 0.05 && (tb.h - 90.0).abs() < 0.05, "Textfeld-Lage: {:?}", tb);
        assert_eq!(tb.border.as_deref(), Some("#2b579a"));
        assert_eq!(tb.fill.as_deref(), Some("#dbe5f4"));
        assert_eq!(doc.shapes.len(), 1);
        let s = &doc.shapes[0];
        assert_eq!(s.kind, "ellipse");
        assert_eq!(s.fill, "#fde9d9");
        assert_eq!(s.line, "#c0504d");
        assert!((s.x - 470.0).abs() < 0.05 && (s.y - 250.0).abs() < 0.05 && (s.w - 140.0).abs() < 0.05 && (s.h - 100.0).abs() < 0.05, "Form-Lage: {:?}", s);
        let framed: Vec<&Paragraph> = doc.paragraphs.iter().filter(|p| p.border.is_some()).collect();
        assert_eq!(framed.len(), 1);
        assert_eq!(framed[0].border.as_deref(), Some("#c0504d"));
        assert!(framed[0].text().contains("Absatz mit Rahmen"));
        // Textfeld ist kein Absatz mehr
        let text: String = doc.paragraphs.iter().map(|p| p.text()).collect::<Vec<_>>().join("\n");
        assert!(!text.contains("Textfeld an fester Stelle"));
        // Export -> Import: keine Abweichung; echte Teile im Export
        let out = export_docx(&doc);
        assert!(export_notes(&doc).is_empty());
        let back = import_docx(&out, "export.docx").unwrap();
        assert_eq!(crate::roundtrip::compare_docx(&doc, &back), Vec::<String>::new());
        let xml = ooxml::Zip::open(&out).unwrap().read_text("word/document.xml").unwrap().unwrap();
        assert!(xml.contains("<w:pBdr>"));
        assert!(xml.contains("<w:cols w:num=\"2\""), "Spalten fehlen");
        assert!(xml.contains("txbxContent"));
        assert!(xml.contains("prst=\"ellipse\""));
        assert!(xml.contains("<wp:posOffset>1714500</wp:posOffset>")); // 180 px
        assert!(import_hints(&out).is_empty());
    }
}
