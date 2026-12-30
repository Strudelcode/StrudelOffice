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
use crate::writer::{Align, Comment, DocShape, Document, Footnote, FormatPatch, FormatRev, ListKind, MarkRev, Merge, ParaFormatPatch, ParaFormatRev, Paragraph, RevKind, Revision, Run, Table, TextBox, TOC_STYLE, CM};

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

    /// Ist der Stil ein Verzeichnis-Stil (TOC 1–3, TOC Heading)?
    fn is_toc_style(&self, style_id: &str) -> bool {
        let id = style_id.to_lowercase();
        if id.starts_with("toc") || id.starts_with("inhaltsverzeichnis") {
            return true;
        }
        let n = self.map.get(style_id).map(|d| d.name.trim().to_lowercase()).unwrap_or_default();
        n.starts_with("toc") || n.starts_with("inhaltsverzeichnis")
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
                Some('2') => Some("h2"),
                Some('3') => Some("h3"),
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

fn old_format_patch(old: &Run, new: &Run) -> FormatPatch {
    let mut p = FormatPatch::default();
    if old.bold != new.bold { p.bold = Some(old.bold); }
    if old.italic != new.italic { p.italic = Some(old.italic); }
    if old.underline != new.underline { p.underline = Some(old.underline); }
    if old.strike != new.strike { p.strike = Some(old.strike); }
    if old.color != new.color { p.color = Some(old.color.clone()); }
    if old.font != new.font { p.font = Some(old.font.clone()); }
    if old.size != new.size { p.size = Some(old.size); }
    if old.highlight != new.highlight { p.highlight = Some(old.highlight.clone()); }
    p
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
            if a.find("wrapTight").is_some() {
                wrap = "tight";
            } else if let Some(ws) = a.find("wrapSquare") {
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
    CommentStart(u32),
    CommentEnd(u32),
    CommentRef(u32),
}

/// Sammelt den Inhalt eines Absatzes in Lesereihenfolge.
fn collect_items(el: &XEl, zip: &Zip, rels: &[ooxml::Rel], theme: &ooxml::Theme, out: &mut Vec<Item>, in_field: &mut u32, depth: usize, usable: f32, rev_ctx: Option<Revision>) {
    if depth > 10 {
        return;
    }
    for k in el.elems() {
        match k.name.as_str() {
            "pPr" => {}
            "commentRangeStart" | "commentRangeEnd" => {
                if let Some(id) = k.attr("id").and_then(|v| v.parse::<u32>().ok()) {
                    out.push(if k.name == "commentRangeStart" { Item::CommentStart(id) } else { Item::CommentEnd(id) });
                }
            }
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
                let mut footnote: Option<u32> = None;
                let mut comment_ref: Option<u32> = None;
                for c in k.elems() {
                    match c.name.as_str() {
                        "t" | "delText" => text.push_str(&c.all_text()),
                        "tab" => text.push(' '),
                        "footnoteReference" => {
                            footnote = c.attr("id").and_then(|v| v.parse::<u32>().ok());
                        }
                        "commentReference" => {
                            comment_ref = c.attr("id").and_then(|v| v.parse::<u32>().ok());
                        }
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
                if let Some(id) = footnote {
                    out.push(Item::Run(Run { footnote: Some(id), ..Default::default() }));
                }
                if !text.is_empty() {
                    let mut run = Run { text, ..Default::default() };
                    if let Some(rpr) = k.child("rPr") {
                        run_props(rpr, &mut run, theme);
                        if let Some(rc) = rpr.child("rPrChange") {
                            let mut oldrun = Run::default();
                            if let Some(orp) = rc.child("rPr") {
                                run_props(orp, &mut oldrun, theme);
                            }
                            let old = old_format_patch(&oldrun, &run);
                            if !old.is_empty() {
                                run.format_rev = Some(FormatRev {
                                    id: rc.attr("id").and_then(|v| v.parse::<u32>().ok()).unwrap_or(0),
                                    author: rc.attr("author").unwrap_or("").to_string(),
                                    date: rc.attr("date").unwrap_or("").to_string(),
                                    old,
                                });
                            }
                        }
                    }
                    if let Some(rv) = rev_ctx.clone() {
                        run.revision = Some(rv);
                    }
                    out.push(Item::Run(run));
                }
                if let Some(img) = run_image(k, zip, rels, usable) {
                    out.push(Item::Run(img));
                }
                if page_break {
                    out.push(Item::PageBreak);
                }
                if let Some(id) = comment_ref {
                    out.push(Item::CommentRef(id));
                }
            }
            "fldSimple" => {
                let instr = k.attr("instr").unwrap_or("").to_ascii_uppercase();
                if !instr.contains("PAGE") {
                    collect_items(k, zip, rels, theme, out, in_field, depth + 1, usable, rev_ctx.clone());
                }
            }
            "hyperlink" | "smartTag" | "sdtContent" => collect_items(k, zip, rels, theme, out, in_field, depth + 1, usable, rev_ctx.clone()),
            "ins" => {
                let id = k.attr("id").and_then(|v| v.parse::<u32>().ok()).unwrap_or(0);
                let author = k.attr("author").unwrap_or("").to_string();
                let date = k.attr("date").unwrap_or("").to_string();
                let rev = Revision { kind: RevKind::Ins, id, author, date };
                collect_items(k, zip, rels, theme, out, in_field, depth + 1, usable, Some(rev));
            }
            "del" => {
                let id = k.attr("id").and_then(|v| v.parse::<u32>().ok()).unwrap_or(0);
                let author = k.attr("author").unwrap_or("").to_string();
                let date = k.attr("date").unwrap_or("").to_string();
                let rev = Revision { kind: RevKind::Del, id, author, date };
                collect_items(k, zip, rels, theme, out, in_field, depth + 1, usable, Some(rev));
            }
            "sdt" => {
                if let Some(c) = k.child("sdtContent") {
                    collect_items(c, zip, rels, theme, out, in_field, depth + 1, usable, rev_ctx.clone());
                }
            }
            // Alternativer Inhalt (DrawingML + VML-Fallback): nur den ersten Zweig lesen.
            "AlternateContent" => {
                if let Some(branch) = k.child("Choice").or_else(|| k.child("Fallback")) {
                    collect_items(branch, zip, rels, theme, out, in_field, depth + 1, usable, rev_ctx.clone());
                }
            }
            _ => {}
        }
    }
}

/// Wandelt ein `<w:p>` in Absätze um. Seitenumbrüche teilen den Absatz bzw.
/// lassen den nächsten Absatz auf einer neuen Seite beginnen.
fn convert_paragraph(p: &XEl, zip: &Zip, rels: &[ooxml::Rel], styles: &Styles, theme: &ooxml::Theme, pending_break: &mut bool, out: &mut Vec<Paragraph>, usable: f32, comment_open: &mut Vec<u32>, comment_range_ids: &mut std::collections::HashSet<u32>, comment_has_text: &mut std::collections::HashSet<u32>) {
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

    let mut pformat_rev: Option<ParaFormatRev> = None;
    if let Some(pc) = ppr.and_then(|x| x.child("pPrChange")) {
        let oldppr = pc.child("pPr");
        let old_style = oldppr
            .and_then(|x| x.child("pStyle"))
            .and_then(|x| x.attr("val"))
            .and_then(|id| styles.preset_of(id))
            .map(|s| s.to_string());
        let old_align = match oldppr.and_then(|x| x.child("jc")).and_then(|x| x.attr("val")) {
            Some("center") => Align::Center,
            Some("right") | Some("end") => Align::Right,
            Some("both") | Some("distribute") => Align::Justify,
            _ => Align::Left,
        };
        let cur_style = preset.map(|s| s.to_string());
        let mut oldp = ParaFormatPatch::default();
        if old_style != cur_style {
            oldp.style = Some(old_style);
        }
        if old_align != align {
            oldp.align = Some(old_align);
        }
        if oldp.align.is_some() || oldp.style.is_some() {
            pformat_rev = Some(ParaFormatRev {
                id: pc.attr("id").and_then(|v| v.parse::<u32>().ok()).unwrap_or(0),
                author: pc.attr("author").unwrap_or("").to_string(),
                date: pc.attr("date").unwrap_or("").to_string(),
                old: oldp,
            });
        }
    }
    let mut mark_rev: Option<MarkRev> = None;
    if let Some(rpr) = ppr.and_then(|x| x.child("rPr")) {
        for tag in ["ins", "del"] {
            if let Some(e) = rpr.child(tag) {
                mark_rev = Some(MarkRev {
                    kind: if tag == "ins" { RevKind::Ins } else { RevKind::Del },
                    id: e.attr("id").and_then(|v| v.parse::<u32>().ok()).unwrap_or(0),
                    author: e.attr("author").unwrap_or("").to_string(),
                    date: e.attr("date").unwrap_or("").to_string(),
                    old_paras: Vec::new(),
                });
                break;
            }
        }
    }
    let mut items = Vec::new();
    let mut in_field = 0u32;
    collect_items(p, zip, rels, theme, &mut items, &mut in_field, 0, usable, None);
    // Kommentarbereiche dieses Absatzes zuerst sammeln: ein commentReference
    // ohne commentRangeStart/End ist ein Punkt-Anker an der Cursorstelle.
    for it in &items {
        match it {
            Item::CommentStart(id) | Item::CommentEnd(id) => {
                comment_range_ids.insert(*id);
            }
            _ => {}
        }
    }
    let mut segments: Vec<Vec<Run>> = vec![Vec::new()];
    let mut had_break = false;
    for it in items {
        match it {
            Item::Run(mut r) => {
                if !comment_open.is_empty() && !r.text.is_empty() {
                    for id in comment_open.iter() {
                        if !r.comments.contains(id) {
                            r.comments.push(*id);
                        }
                        comment_has_text.insert(*id);
                    }
                }
                segments.last_mut().unwrap().push(r);
            }
            Item::CommentStart(id) => {
                if !comment_open.contains(&id) {
                    comment_open.push(id);
                }
            }
            Item::CommentEnd(id) => {
                comment_open.retain(|x| *x != id);
            }
            Item::CommentRef(id) => {
                // Ohne Text im Bereich (Punkt-Anker) bleibt die Referenz ein
                // unsichtbarer Anker an der Cursorstelle.
                if !comment_has_text.contains(&id) {
                    segments.last_mut().unwrap().push(Run { comments: vec![id], ..Default::default() });
                }
            }
            Item::PageBreak => {
                had_break = true;
                segments.push(Vec::new());
            }
        }
    }
    let make = |runs: Vec<Run>| {
        let mut para = Paragraph { runs, align, list, indent, style: preset.map(|s| s.to_string()), border: border.clone(), format_rev: pformat_rev.clone(), mark_rev: mark_rev.clone(), ..Default::default() };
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
    if xml.contains("<w:pict") && !xml.contains("wps:wsp") {
        hints.push("Formen in älterer Darstellung (VML)".to_string());
    }
    // Nicht übernommene Formarten nennt der Import selbst (siehe export_notes).
    hints
}

fn is_toc_paragraph(el: &XEl, styles: &Styles) -> bool {
    if let Some(sid) = el.child("pPr").and_then(|p| p.child("pStyle")).and_then(|p| p.attr("val")) {
        if styles.is_toc_style(sid) {
            return true;
        }
    }
    let mut instr: Vec<&XEl> = Vec::new();
    el.find_all("instrText", &mut instr);
    instr.iter().any(|i| i.all_text().to_ascii_uppercase().contains("TOC"))
}

fn body_has_toc(el: &XEl) -> bool {
    let mut instr: Vec<&XEl> = Vec::new();
    el.find_all("instrText", &mut instr);
    if instr.iter().any(|i| i.all_text().to_ascii_uppercase().contains("TOC")) {
        return true;
    }
    let mut styles: Vec<&XEl> = Vec::new();
    el.find_all("pStyle", &mut styles);
    styles.iter().any(|s| s.attr("val").map(|v| v.to_ascii_lowercase().starts_with("toc")).unwrap_or(false))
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
    doc.footnotes.clear();
    doc.comments.clear();
    // Kommentare aus word/comments.xml und Thread-/Erledigt-Daten aus
    // word/commentsExtended.xml (Word 2013+: paraId, paraIdParent, done).
    let mut para_id_to_cid: std::collections::HashMap<String, u32> = std::collections::HashMap::new();
    if let Ok(Some(cxml)) = zip.read_text("word/comments.xml") {
        if let Ok(croot) = ooxml::parse_xml(&cxml) {
            for c in croot.kids_named("comment") {
                let Some(id) = c.attr("id").and_then(|v| v.parse::<i64>().ok()) else { continue };
                if id < 0 || doc.comments.iter().any(|x| x.id == id as u32) {
                    continue;
                }
                let author_raw = c.attr("author").unwrap_or("").trim();
                let author = if author_raw.is_empty() { "StrudelOffice".to_string() } else { author_raw.to_string() };
                let date = c.attr("date").unwrap_or("").to_string();
                let mut lines: Vec<String> = Vec::new();
                let mut last_para_id = String::new();
                for p in c.kids_named("p") {
                    if let Some(pid) = p.attr("paraId") {
                        last_para_id = pid.to_string();
                    }
                    let mut t = String::new();
                    collect_plain_text(p, &mut t, 0);
                    lines.push(t.trim().to_string());
                }
                let text = lines.join("\n").trim().to_string();
                doc.comments.push(Comment { id: id as u32, author, date, text, done: false, parent: None });
                if !last_para_id.is_empty() {
                    para_id_to_cid.insert(last_para_id, id as u32);
                }
            }
        }
    }
    if let Ok(Some(exml)) = zip.read_text("word/commentsExtended.xml") {
        if let Ok(eroot) = ooxml::parse_xml(&exml) {
            for ce in eroot.kids_named("commentEx") {
                let Some(pid) = ce.attr("paraId") else { continue };
                let Some(cid) = para_id_to_cid.get(pid).copied() else { continue };
                let done = matches!(ce.attr("done"), Some("1" | "true" | "on"));
                let parent = ce.attr("paraIdParent").and_then(|pp| para_id_to_cid.get(pp).copied());
                if let Some(c) = doc.comments.iter_mut().find(|c| c.id == cid) {
                    c.done = done;
                    c.parent = parent.filter(|p| *p != c.id);
                }
            }
        }
    }
    // Fußnoten aus word/footnotes.xml (Trennlinien mit negativer/0-Kennung
    // werden übersprungen).
    if let Ok(Some(fxml)) = zip.read_text("word/footnotes.xml") {
        if let Ok(froot) = ooxml::parse_xml(&fxml) {
            for f in froot.kids_named("footnote") {
                let Some(id) = f.attr("id").and_then(|v| v.parse::<i64>().ok()) else { continue };
                if id <= 0 {
                    continue;
                }
                let kind = f.attr("type").unwrap_or("");
                if kind == "separator" || kind == "continuationSeparator" || kind == "continuationNotice" {
                    continue;
                }
                let mut lines: Vec<String> = Vec::new();
                for p in f.kids_named("p") {
                    let mut t = String::new();
                    collect_plain_text(p, &mut t, 0);
                    let t = t.trim().to_string();
                    if !t.is_empty() {
                        lines.push(t);
                    }
                }
                let text = lines.join("\n");
                if !doc.footnotes.iter().any(|n| n.id == id as u32) {
                    doc.footnotes.push(Footnote { id: id as u32, text });
                }
            }
        }
    }
    let has_toc = body_has_toc(body);
    scan_textboxes_and_shapes(body, &mut doc);
    // Satzspiegelbreite vorab aus sectPr lesen, damit importierte Bilder mit
    // „Quadrat rechts“ ihren X-Versatz richtig zurückrechnen können.
    let mut import_usable = doc.page.usable_width();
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
    let mut comment_open: Vec<u32> = Vec::new();
    let mut comment_range_ids: std::collections::HashSet<u32> = std::collections::HashSet::new();
    let mut comment_has_text: std::collections::HashSet<u32> = std::collections::HashSet::new();

    for el in pending {
        match el.name.as_str() {
            "p" => {
                // Verzeichnis-Feld und seine Einträge werden übersprungen;
                // das Verzeichnis wird unten aus den Überschriften neu gebaut.
                if has_toc && is_toc_paragraph(el, &styles) {
                    continue;
                }
                if has_toc && el.find("fldChar").is_some() {
                    let mut t = String::new();
                    collect_plain_text(el, &mut t, 0);
                    if t.trim().is_empty() {
                        continue;
                    }
                }
                // Absätze, die nur ein Textfeld oder eine Form tragen, sind
                // keine Textabsätze (werden oben als Textfeld/Form gelesen).
                if el.find("wsp").is_some() && {
                    let mut t = String::new();
                    collect_plain_text(el, &mut t, 0);
                    t.trim().is_empty()
                } {
                    continue;
                }
                convert_paragraph(
                    el, &zip, &rels, &styles, &theme, &mut pending_break, &mut doc.paragraphs, import_usable,
                    &mut comment_open, &mut comment_range_ids, &mut comment_has_text,
                )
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
    // Absatzmarken-Löschung: Word führt den folgenden Absatz im selben
    // Absatz zusammen; die alte Trennung bleibt für „Ablehnen“ erhalten.
    let mut mi = 0usize;
    while mi < doc.paragraphs.len() {
        let is_del = doc.paragraphs[mi].mark_rev.as_ref().map(|m| m.kind == RevKind::Del).unwrap_or(false);
        if is_del && mi + 1 < doc.paragraphs.len() {
            let first = doc.paragraphs[mi].clone();
            let mut first_clean = first.clone();
            first_clean.mark_rev = None;
            let second = doc.paragraphs.remove(mi + 1);
            let mut merged = first.clone();
            merged.runs.extend(second.runs.clone());
            merged.normalize();
            if let Some(mr) = merged.mark_rev.as_mut() {
                mr.old_paras = vec![first_clean, second];
            }
            doc.paragraphs[mi] = merged;
            continue;
        }
        mi += 1;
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
            doc.page.gutter = pick("gutter", 0.0).min(4.0 * CM);
            doc.page.header_dist = pick("header", 48.0).min(10.0 * CM);
            doc.page.footer_dist = pick("footer", 48.0).min(10.0 * CM);
        }
        // Spiegelränder stehen in settings.xml (<w:mirrorMargins/>).
        if let Ok(Some(settings_xml)) = zip.read_text("word/settings.xml") {
            if let Ok(sroot) = ooxml::parse_xml(&settings_xml) {
                doc.page.mirror = sroot.find("mirrorMargins").is_some();
            }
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
    if has_toc {
        // Echtes Inhaltsverzeichnis wieder als interne TOC-Absätze aufbauen.
        doc.insert_toc();
    }
    doc.sanitize_loaded();
    doc.normalize();
    Ok(doc)
}

pub(crate) fn title_from_name(name: &str) -> String {
    let base = name.rsplit(['/', '\\']).next().unwrap_or(name);
    let stem = base.rsplit_once('.').map(|(s, _)| s).unwrap_or(base).trim();
    if stem.is_empty() {
        crate::i18n::t("Dokument1")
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
const K_FOOTNOTES: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/footnotes";
const K_COMMENTS: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/comments";
const K_COMMENTS_EXT: &str = "http://schemas.microsoft.com/office/2011/relationships/commentsExtended";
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

fn rpr_props(run: &Run) -> String {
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
    s
}

fn rpr_xml(run: &Run) -> String {
    let mut s = rpr_props(run);
    if let Some(fr) = &run.format_rev {
        let old = run.with_old_format();
        let op = rpr_props(&old);
        let oldrpr = if op.is_empty() { "<w:rPr/>".to_string() } else { format!("<w:rPr>{op}</w:rPr>") };
        s.push_str(&format!(
            "<w:rPrChange w:id=\"{}\" w:author=\"{}\" w:date=\"{}\">{}</w:rPrChange>",
            fr.id,
            ooxml::xesc(&fr.author),
            ooxml::xesc(&fr.date),
            oldrpr
        ));
    }
    if s.is_empty() {
        s
    } else {
        format!("<w:rPr>{s}</w:rPr>")
    }
}

fn text_run_xml(run: &Run, deleted: bool) -> String {
    let rpr = rpr_xml(run);
    let mut inner = String::new();
    let mut buf = String::new();
    let flush = |buf: &mut String, inner: &mut String| {
        if !buf.is_empty() {
            let tag = if deleted { "w:delText" } else { "w:t" };
            inner.push_str(&format!("<{tag} xml:space=\"preserve\">{}</{tag}>", ooxml::xesc(buf)));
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
        "tight" => (
            emu(dx),
            emu(dy),
            "<wp:wrapTight wrapText=\"right\"><wp:wrapPolygon edited=\"0\"><wp:start x=\"0\" y=\"0\"/><wp:lineTo x=\"0\" y=\"21600\"/><wp:lineTo x=\"21600\" y=\"21600\"/><wp:lineTo x=\"21600\" y=\"0\"/><wp:lineTo x=\"0\" y=\"0\"/></wp:wrapPolygon></wp:wrapTight>".to_string(),
            false,
        ),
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

struct TocEntryCtx<'a> {
    anchor: Option<&'a str>,
    first: bool,
    last: bool,
}

/// Verzeichnis-Eintrag als Teil eines echten Word-TOC-Felds: Hyperlink zum
/// Textmarken-Ziel der Überschrift, Tab mit Füllpunkten und PAGEREF-Feld.
fn toc_entry_xml(p: &Paragraph, ctx: &TocEntryCtx, usable: f32) -> String {
    let level = p.toc_level.unwrap_or(1);
    let style_n = if level == 0 { 1 } else { level.min(3) };
    let tab_pos = (usable * 15.0).round().clamp(1000.0, 20000.0) as i64;
    let indent = level as i64 * 284;
    let text = ooxml::xesc(&p.text());
    let page = p.toc_page.unwrap_or(1);
    let mut inner = format!("<w:r><w:t xml:space=\"preserve\">{text}</w:t></w:r><w:r><w:tab/></w:r>");
    if let Some(anchor) = ctx.anchor {
        inner.push_str(&format!(
            "<w:r><w:fldChar w:fldCharType=\"begin\"/></w:r><w:r><w:instrText xml:space=\"preserve\"> PAGEREF {anchor} \\h </w:instrText></w:r><w:r><w:fldChar w:fldCharType=\"separate\"/></w:r><w:r><w:t>{page}</w:t></w:r><w:r><w:fldChar w:fldCharType=\"end\"/></w:r>"
        ));
    } else {
        inner.push_str(&format!("<w:r><w:t>{page}</w:t></w:r>"));
    }
    let body = if let Some(anchor) = ctx.anchor {
        format!("<w:hyperlink w:anchor=\"{anchor}\">{inner}</w:hyperlink>")
    } else {
        inner
    };
    let mut runs = String::new();
    if ctx.first {
        runs.push_str("<w:r><w:fldChar w:fldCharType=\"begin\"/></w:r><w:r><w:instrText xml:space=\"preserve\"> TOC \\o \"1-3\" \\h \\z \\u </w:instrText></w:r><w:r><w:fldChar w:fldCharType=\"separate\"/></w:r>");
    }
    runs.push_str(&body);
    if ctx.last {
        runs.push_str("<w:r><w:fldChar w:fldCharType=\"end\"/></w:r>");
    }
    format!(
        "<w:p><w:pPr><w:pStyle w:val=\"TOC{style_n}\"/><w:tabs><w:tab w:val=\"right\" w:leader=\"dot\" w:pos=\"{tab_pos}\"/></w:tabs><w:ind w:left=\"{indent}\"/></w:pPr>{runs}</w:p>"
    )
}

struct CommentExportState<'a> {
    roots: &'a std::collections::HashSet<u32>,
    replies: &'a std::collections::HashMap<u32, Vec<u32>>,
    refs_done: &'a mut std::collections::HashSet<u32>,
}

fn comment_thread(replies: &std::collections::HashMap<u32, Vec<u32>>, id: u32) -> Vec<u32> {
    let mut v = vec![id];
    if let Some(rs) = replies.get(&id) {
        v.extend(rs.iter().copied());
    }
    v
}

fn comment_starts(replies: &std::collections::HashMap<u32, Vec<u32>>, id: u32) -> String {
    let mut s = String::new();
    for cid in comment_thread(replies, id) {
        s.push_str(&format!("<w:commentRangeStart w:id=\"{cid}\"/>"));
    }
    s
}

fn comment_ends(replies: &std::collections::HashMap<u32, Vec<u32>>, refs_done: &mut std::collections::HashSet<u32>, id: u32) -> String {
    let mut s = String::new();
    for cid in comment_thread(replies, id) {
        s.push_str(&format!("<w:commentRangeEnd w:id=\"{cid}\"/>"));
        if refs_done.insert(cid) {
            s.push_str(&format!(
                "<w:r><w:rPr><w:rStyle w:val=\"CommentReference\"/></w:rPr><w:commentReference w:id=\"{cid}\"/></w:r>"
            ));
        }
    }
    s
}

fn para_xml(p: &Paragraph, media: &mut Media, rels: &mut Rels, docpr: &mut u32, usable: f32, toc: Option<TocEntryCtx>, cstate: &mut CommentExportState) -> String {
    if let Some(ctx) = &toc {
        return toc_entry_xml(p, ctx, usable);
    }
    let mut ppr = String::new();
    match p.style.as_deref() {
        Some("title") => ppr.push_str("<w:pStyle w:val=\"Title\"/>"),
        Some("h1") => ppr.push_str("<w:pStyle w:val=\"Heading1\"/>"),
        Some("h2") => ppr.push_str("<w:pStyle w:val=\"Heading2\"/>"),
        Some("h3") => ppr.push_str("<w:pStyle w:val=\"Heading3\"/>"),
        Some("toc") => ppr.push_str("<w:pStyle w:val=\"TOCHeading\"/>"),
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
    if let Some(mr) = &p.mark_rev {
        let tag = if mr.kind == RevKind::Ins { "w:ins" } else { "w:del" };
        ppr.push_str(&format!(
            "<w:rPr><{tag} w:id=\"{}\" w:author=\"{}\" w:date=\"{}\"/></w:rPr>",
            mr.id,
            ooxml::xesc(&mr.author),
            ooxml::xesc(&mr.date)
        ));
    }
    if let Some(fr) = &p.format_rev {
        let mut oldppr = String::new();
        if let Some(st) = &fr.old.style {
            match st.as_deref() {
                Some("title") => oldppr.push_str("<w:pStyle w:val=\"Title\"/>"),
                Some("h1") => oldppr.push_str("<w:pStyle w:val=\"Heading1\"/>"),
                Some("h2") => oldppr.push_str("<w:pStyle w:val=\"Heading2\"/>"),
                Some("h3") => oldppr.push_str("<w:pStyle w:val=\"Heading3\"/>"),
                Some("toc") => oldppr.push_str("<w:pStyle w:val=\"TOCHeading\"/>"),
                Some("quote") => oldppr.push_str("<w:pStyle w:val=\"Quote\"/>"),
                _ => {}
            }
        }
        if let Some(a) = fr.old.align {
            match a {
                Align::Center => oldppr.push_str("<w:jc w:val=\"center\"/>"),
                Align::Right => oldppr.push_str("<w:jc w:val=\"right\"/>"),
                Align::Justify => oldppr.push_str("<w:jc w:val=\"both\"/>"),
                Align::Left => {}
            }
        }
        let oldpr = if oldppr.is_empty() { "<w:pPr/>".to_string() } else { format!("<w:pPr>{oldppr}</w:pPr>") };
        ppr.push_str(&format!(
            "<w:pPrChange w:id=\"{}\" w:author=\"{}\" w:date=\"{}\">{}</w:pPrChange>",
            fr.id,
            ooxml::xesc(&fr.author),
            ooxml::xesc(&fr.date),
            oldpr
        ));
    }
    let mut runs = String::new();
    let mut active: Vec<u32> = Vec::new();
    for r in &p.runs {
        let ids: Vec<u32> = r.comments.iter().copied().filter(|id| cstate.roots.contains(id)).collect();
        for id in active.clone() {
            if !ids.contains(&id) {
                runs.push_str(&comment_ends(cstate.replies, cstate.refs_done, id));
                active.retain(|x| *x != id);
            }
        }
        for id in &ids {
            if !active.contains(id) {
                runs.push_str(&comment_starts(cstate.replies, *id));
                active.push(*id);
            }
        }
        if let Some(id) = r.footnote {
            runs.push_str(&format!("<w:r><w:rPr><w:rStyle w:val=\"FootnoteReference\"/></w:rPr><w:footnoteReference w:id=\"{id}\"/></w:r>"));
        } else if r.image.is_some() {
            runs.push_str(&image_run(r, media, rels, docpr, usable));
        } else if !r.text.is_empty() {
            let deleted = r.revision.as_ref().map(|rv| rv.kind == RevKind::Del).unwrap_or(false);
            let inner = text_run_xml(r, deleted);
            if let Some(rv) = &r.revision {
                let tag = if rv.kind == RevKind::Ins { "w:ins" } else { "w:del" };
                let esc_author = ooxml::xesc(&rv.author);
                runs.push_str(&format!(
                    "<{tag} w:id=\"{id}\" w:author=\"{author}\" w:date=\"{date}\">{inner}</{tag}>",
                    tag = tag,
                    id = rv.id,
                    author = esc_author,
                    date = ooxml::xesc(&rv.date),
                    inner = inner
                ));
            } else {
                runs.push_str(&inner);
            }
        } else if !ids.is_empty() {
            // Punkt-Anker: Bereich sofort schließen und Referenz ausgeben.
            for id in active.clone() {
                runs.push_str(&comment_ends(cstate.replies, cstate.refs_done, id));
            }
            active.clear();
        }
    }
    for id in active.clone() {
        runs.push_str(&comment_ends(cstate.replies, cstate.refs_done, id));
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

/// Echte Word-Fußnoten: Trennlinien und je Fußnote ein Absatz mit
/// `footnoteRef` (automatische Nummer) und Text.
fn footnotes_xml(doc: &Document) -> String {
    let mut s = format!(
        "{XML_HEAD}<w:footnotes xmlns:w=\"{NS_W}\" xmlns:r=\"{NS_R}\">"
    );
    s.push_str("<w:footnote w:type=\"separator\" w:id=\"-1\"><w:p><w:pPr><w:spacing w:after=\"0\" w:line=\"240\" w:lineRule=\"auto\"/></w:pPr><w:r><w:separator/></w:r></w:p></w:footnote>");
    s.push_str("<w:footnote w:type=\"continuationSeparator\" w:id=\"0\"><w:p><w:pPr><w:spacing w:after=\"0\" w:line=\"240\" w:lineRule=\"auto\"/></w:pPr><w:r><w:continuationSeparator/></w:r></w:p></w:footnote>");
    for f in &doc.footnotes {
        let referenced = doc.paragraphs.iter().flat_map(|p| p.runs.iter()).any(|r| r.footnote == Some(f.id));
        if !referenced {
            continue;
        }
        let mut text_runs = String::new();
        for (li, line) in f.text.split('\n').enumerate() {
            if li > 0 {
                text_runs.push_str("<w:r><w:br/></w:r>");
            }
            if !line.is_empty() {
                text_runs.push_str(&format!("<w:r><w:t xml:space=\"preserve\">{}</w:t></w:r>", ooxml::xesc(line)));
            }
        }
        s.push_str(&format!(
            "<w:footnote w:id=\"{}\"><w:p><w:pPr><w:pStyle w:val=\"FootnoteText\"/></w:pPr><w:r><w:rPr><w:rStyle w:val=\"FootnoteReference\"/></w:rPr><w:footnoteRef/></w:r><w:r><w:t xml:space=\"preserve\"> </w:t></w:r>{text_runs}</w:p></w:footnote>",
            f.id
        ));
    }
    s.push_str("</w:footnotes>");
    s
}

fn comment_para_id(id: u32) -> String {
    format!("{:08X}", 0x20000000u32.wrapping_add(id))
}

fn comment_initials(author: &str) -> String {
    let s: String = author
        .split_whitespace()
        .filter_map(|w| w.chars().next())
        .take(2)
        .flat_map(|c| c.to_uppercase())
        .collect();
    if s.is_empty() { "S".to_string() } else { s }
}

/// Echte Word-Kommentare in `word/comments.xml` (Autor, Datum, Text).
fn comments_xml(doc: &Document, ids: &[u32]) -> String {
    let mut s = format!(
        "{XML_HEAD}<w:comments xmlns:w=\"{NS_W}\" xmlns:r=\"{NS_R}\" xmlns:w14=\"http://schemas.microsoft.com/office/word/2010/wordml\">"
    );
    for id in ids {
        let Some(c) = doc.comment(*id) else { continue };
        let author = if c.author.trim().is_empty() { "StrudelOffice" } else { c.author.trim() };
        let date_attr = if c.date.trim().is_empty() { String::new() } else { format!(" w:date=\"{}\"", ooxml::xesc(c.date.trim())) };
        s.push_str(&format!(
            "<w:comment w:id=\"{}\" w:author=\"{}\" w:initials=\"{}\"{}>",
            c.id,
            ooxml::xesc(author),
            ooxml::xesc(&comment_initials(author)),
            date_attr
        ));
        let lines: Vec<&str> = if c.text.is_empty() { vec![""] } else { c.text.split('\n').collect() };
        let n_lines = lines.len();
        for (li, line) in lines.iter().enumerate() {
            let pid_attr = if li + 1 == n_lines { format!(" w14:paraId=\"{}\"", comment_para_id(c.id)) } else { String::new() };
            let mut runs = String::new();
            if li == 0 {
                runs.push_str("<w:r><w:rPr><w:rStyle w:val=\"CommentReference\"/></w:rPr><w:annotationRef/></w:r>");
            }
            if !line.is_empty() {
                runs.push_str(&format!("<w:r><w:t xml:space=\"preserve\">{}</w:t></w:r>", ooxml::xesc(line)));
            }
            s.push_str(&format!("<w:p{pid_attr}><w:pPr><w:pStyle w:val=\"CommentText\"/></w:pPr>{runs}</w:p>"));
        }
        s.push_str("</w:comment>");
    }
    s.push_str("</w:comments>");
    s
}

/// Thread- und Erledigt-Daten für Word (commentsExtended.xml): paraId,
/// paraIdParent für Antworten und w15:done für erledigte Kommentare.
fn comments_extended_xml(doc: &Document, ids: &[u32]) -> String {
    let mut s = format!(
        "{XML_HEAD}<w15:commentsEx xmlns:w15=\"http://schemas.microsoft.com/office/word/2012/wordml\">"
    );
    for id in ids {
        let Some(c) = doc.comment(*id) else { continue };
        let parent_attr = c.parent.map(|p| format!(" w15:paraIdParent=\"{}\"", comment_para_id(p))).unwrap_or_default();
        s.push_str(&format!(
            "<w15:commentEx w15:paraId=\"{}\"{} w15:done=\"{}\"/>",
            comment_para_id(c.id),
            parent_attr,
            if c.done { "1" } else { "0" }
        ));
    }
    s.push_str("</w15:commentsEx>");
    s
}

fn styles_xml(font_family: &str, font_size: f32) -> String {
    let ff = ooxml::xesc(font_family);
    let sz = (font_size * 2.0).round().clamp(2.0, 400.0) as i64;
    format!(
        r#"{XML_HEAD}<w:styles xmlns:w="{NS_W}"><w:docDefaults><w:rPrDefault><w:rPr><w:rFonts w:ascii="{ff}" w:hAnsi="{ff}" w:cs="{ff}"/><w:sz w:val="{sz}"/><w:szCs w:val="{sz}"/><w:lang w:val="de-DE"/></w:rPr></w:rPrDefault><w:pPrDefault><w:pPr><w:spacing w:after="120" w:line="259" w:lineRule="auto"/></w:pPr></w:pPrDefault></w:docDefaults><w:style w:type="paragraph" w:default="1" w:styleId="Normal"><w:name w:val="Normal"/><w:qFormat/></w:style><w:style w:type="paragraph" w:styleId="Title"><w:name w:val="Title"/><w:basedOn w:val="Normal"/><w:next w:val="Normal"/><w:qFormat/><w:pPr><w:spacing w:before="240" w:after="120"/></w:pPr><w:rPr><w:rFonts w:ascii="Calibri Light" w:hAnsi="Calibri Light"/><w:color w:val="1F3864"/><w:sz w:val="56"/><w:szCs w:val="56"/></w:rPr></w:style><w:style w:type="paragraph" w:styleId="Heading1"><w:name w:val="heading 1"/><w:basedOn w:val="Normal"/><w:next w:val="Normal"/><w:qFormat/><w:pPr><w:keepNext/><w:spacing w:before="240" w:after="120"/><w:outlineLvl w:val="0"/></w:pPr><w:rPr><w:rFonts w:ascii="Calibri Light" w:hAnsi="Calibri Light"/><w:color w:val="2B579A"/><w:sz w:val="36"/><w:szCs w:val="36"/></w:rPr></w:style><w:style w:type="paragraph" w:styleId="Heading2"><w:name w:val="heading 2"/><w:basedOn w:val="Normal"/><w:next w:val="Normal"/><w:qFormat/><w:pPr><w:keepNext/><w:spacing w:before="200" w:after="100"/><w:outlineLvl w:val="1"/></w:pPr><w:rPr><w:rFonts w:ascii="Calibri Light" w:hAnsi="Calibri Light"/><w:color w:val="2B579A"/><w:sz w:val="28"/><w:szCs w:val="28"/></w:rPr></w:style><w:style w:type="paragraph" w:styleId="Heading3"><w:name w:val="heading 3"/><w:basedOn w:val="Normal"/><w:next w:val="Normal"/><w:qFormat/><w:pPr><w:keepNext/><w:spacing w:before="160" w:after="80"/><w:outlineLvl w:val="2"/></w:pPr><w:rPr><w:rFonts w:ascii="Calibri Light" w:hAnsi="Calibri Light"/><w:color w:val="2B579A"/><w:sz w:val="24"/><w:szCs w:val="24"/></w:rPr></w:style><w:style w:type="paragraph" w:styleId="TOCHeading"><w:name w:val="TOC Heading"/><w:basedOn w:val="Normal"/><w:next w:val="Normal"/><w:qFormat/><w:pPr><w:spacing w:before="240" w:after="120"/></w:pPr><w:rPr><w:b/><w:sz w:val="28"/><w:szCs w:val="28"/></w:rPr></w:style><w:style w:type="paragraph" w:styleId="TOC1"><w:name w:val="toc 1"/><w:basedOn w:val="Normal"/><w:next w:val="Normal"/><w:uiPriority w:val="39"/><w:pPr><w:tabs><w:tab w:val="right" w:leader="dot" w:pos="9000"/></w:tabs><w:spacing w:after="60"/></w:pPr></w:style><w:style w:type="paragraph" w:styleId="TOC2"><w:name w:val="toc 2"/><w:basedOn w:val="Normal"/><w:next w:val="Normal"/><w:uiPriority w:val="39"/><w:pPr><w:tabs><w:tab w:val="right" w:leader="dot" w:pos="9000"/></w:tabs><w:spacing w:after="60"/></w:pPr></w:style><w:style w:type="paragraph" w:styleId="TOC3"><w:name w:val="toc 3"/><w:basedOn w:val="Normal"/><w:next w:val="Normal"/><w:uiPriority w:val="39"/><w:pPr><w:tabs><w:tab w:val="right" w:leader="dot" w:pos="9000"/></w:tabs><w:spacing w:after="60"/></w:pPr></w:style><w:style w:type="paragraph" w:styleId="FootnoteText"><w:name w:val="footnote text"/><w:basedOn w:val="Normal"/><w:uiPriority w:val="99"/><w:unhideWhenUsed/><w:pPr><w:spacing w:after="0" w:line="240" w:lineRule="auto"/></w:pPr><w:rPr><w:sz w:val="18"/><w:szCs w:val="18"/></w:rPr></w:style><w:style w:type="paragraph" w:styleId="Quote"><w:name w:val="Quote"/><w:basedOn w:val="Normal"/><w:next w:val="Normal"/><w:qFormat/><w:pPr><w:pBdr><w:left w:val="single" w:sz="18" w:space="8" w:color="2B579A"/></w:pBdr><w:ind w:left="284"/></w:pPr><w:rPr><w:rFonts w:ascii="Georgia" w:hAnsi="Georgia"/><w:color w:val="404040"/></w:rPr></w:style><w:style w:type="character" w:default="1" w:styleId="DefaultParagraphFont"><w:name w:val="Default Paragraph Font"/><w:uiPriority w:val="1"/><w:semiHidden/><w:unhideWhenUsed/></w:style><w:style w:type="character" w:styleId="FootnoteReference"><w:name w:val="footnote reference"/><w:basedOn w:val="DefaultParagraphFont"/><w:uiPriority w:val="99"/><w:unhideWhenUsed/><w:rPr><w:vertAlign w:val="superscript"/></w:rPr></w:style><w:style w:type="paragraph" w:styleId="CommentText"><w:name w:val="annotation text"/><w:basedOn w:val="Normal"/><w:uiPriority w:val="99"/><w:unhideWhenUsed/><w:pPr><w:spacing w:after="0" w:line="240" w:lineRule="auto"/></w:pPr><w:rPr><w:sz w:val="20"/><w:szCs w:val="20"/></w:rPr></w:style><w:style w:type="character" w:styleId="CommentReference"><w:name w:val="annotation reference"/><w:basedOn w:val="DefaultParagraphFont"/><w:uiPriority w:val="99"/><w:semiHidden/><w:unhideWhenUsed/><w:rPr><w:sz w:val="16"/><w:szCs w:val="16"/></w:rPr></w:style><w:style w:type="table" w:default="1" w:styleId="TableNormal"><w:name w:val="Normal Table"/><w:uiPriority w:val="99"/><w:semiHidden/><w:unhideWhenUsed/><w:tblPr><w:tblInd w:w="0" w:type="dxa"/><w:tblCellMar><w:top w:w="0" w:type="dxa"/><w:left w:w="108" w:type="dxa"/><w:bottom w:w="0" w:type="dxa"/><w:right w:w="108" w:type="dxa"/></w:tblCellMar></w:tblPr></w:style></w:styles>"#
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
/// mit Seitenzahl-Feld. Fußnoten werden als echte Word-Fußnoten
/// (`footnotes.xml`), das Inhaltsverzeichnis als echtes TOC-Feld geschrieben.
/// Nicht geschrieben werden Spalten, Textfelder und Formen.
pub fn export_docx(doc: &Document) -> Vec<u8> {
    let mut rels = Rels::new();
    rels.add(K_STYLES, "styles.xml");
    rels.add(K_NUMBERING, "numbering.xml");
    rels.add(K_SETTINGS, "settings.xml");
    let header_rid = if !doc.header.is_empty() { Some(rels.add(K_HEADER, "header1.xml")) } else { None };
    let footer_rid = if !doc.footer.is_empty() || doc.page_numbers { Some(rels.add(K_FOOTER, "footer1.xml")) } else { None };
    let has_footnotes = doc
        .paragraphs
        .iter()
        .flat_map(|p| p.runs.iter())
        .filter_map(|r| r.footnote)
        .any(|id| doc.footnote(id).is_some());
    let footnote_rid = if has_footnotes { Some(rels.add(K_FOOTNOTES, "footnotes.xml")) } else { None };
    let anchored_roots: std::collections::HashSet<u32> = doc
        .paragraphs
        .iter()
        .flat_map(|p| p.runs.iter())
        .flat_map(|r| r.comments.iter().copied())
        .filter(|id| doc.comment(*id).map(|c| c.parent.is_none()).unwrap_or(false))
        .collect();
    let has_comments = !anchored_roots.is_empty();
    let mut comment_replies: std::collections::HashMap<u32, Vec<u32>> = std::collections::HashMap::new();
    for c in &doc.comments {
        if let Some(p) = c.parent {
            if anchored_roots.contains(&p) {
                comment_replies.entry(p).or_default().push(c.id);
            }
        }
    }
    let comment_ids: Vec<u32> = doc
        .comments
        .iter()
        .filter(|c| match c.parent {
            None => anchored_roots.contains(&c.id),
            Some(p) => anchored_roots.contains(&p),
        })
        .map(|c| c.id)
        .collect();
    let comment_rid = if has_comments { Some(rels.add(K_COMMENTS, "comments.xml")) } else { None };
    let comment_ext_rid = if has_comments { Some(rels.add(K_COMMENTS_EXT, "commentsExtended.xml")) } else { None };

    let mut media = Media { items: Vec::new() };
    let mut docpr = 1u32;
    let n = doc.paragraphs.len();
    // Textmarken für Überschriften und Positionen der Verzeichnis-Einträge.
    let mut anchors: std::collections::HashMap<usize, String> = std::collections::HashMap::new();
    for (k, (pi, _, _)) in doc.toc_entries().into_iter().enumerate() {
        anchors.insert(pi, format!("_TocStrudel{}", k + 1));
    }
    let toc_indices: Vec<usize> = doc
        .paragraphs
        .iter()
        .enumerate()
        .filter(|(_, p)| p.style.as_deref() == Some(TOC_STYLE) && p.toc_level.is_some())
        .map(|(i, _)| i)
        .collect();
    let first_toc = toc_indices.first().copied();
    let last_toc = toc_indices.last().copied();
    let mut body = String::new();
    let mut last_table = false;
    let usable = doc.page.usable_width();
    let mut comment_refs_done: std::collections::HashSet<u32> = std::collections::HashSet::new();
    for (i, p) in doc.paragraphs.iter().enumerate() {
        let is_toc_entry = p.style.as_deref() == Some(TOC_STYLE) && p.toc_level.is_some();
        let toc_ctx = if is_toc_entry {
            let anchor = p.toc_target.and_then(|t| anchors.get(&t)).map(|s| s.as_str());
            Some(TocEntryCtx { anchor, first: first_toc == Some(i), last: last_toc == Some(i) })
        } else {
            None
        };
        let split_del = p.mark_rev.as_ref().filter(|m| m.kind == RevKind::Del && m.old_paras.len() >= 2).cloned();
        if let Some(mr) = split_del {
            // Gelöschte Absatzmarke: Word schreibt die beiden Absätze getrennt
            // und markiert die Marke des ersten mit w:del.
            let mut p1 = mr.old_paras[0].clone();
            p1.mark_rev = Some(MarkRev { kind: RevKind::Del, id: mr.id, author: mr.author.clone(), date: mr.date.clone(), old_paras: Vec::new() });
            let p2 = mr.old_paras[1].clone();
            let mut cs1 = CommentExportState { roots: &anchored_roots, replies: &comment_replies, refs_done: &mut comment_refs_done };
            body.push_str(&para_xml(&p1, &mut media, &mut rels, &mut docpr, usable, None, &mut cs1));
            let mut cs2 = CommentExportState { roots: &anchored_roots, replies: &comment_replies, refs_done: &mut comment_refs_done };
            body.push_str(&para_xml(&p2, &mut media, &mut rels, &mut docpr, usable, toc_ctx, &mut cs2));
        } else {
            let mut cstate = CommentExportState { roots: &anchored_roots, replies: &comment_replies, refs_done: &mut comment_refs_done };
            let mut xml = para_xml(p, &mut media, &mut rels, &mut docpr, usable, toc_ctx, &mut cstate);
            if let Some(name) = anchors.get(&i) {
                let id = i + 1;
                xml = xml.replacen("<w:p>", &format!("<w:p><w:bookmarkStart w:id=\"{id}\" w:name=\"{name}\"/>"), 1);
                xml = xml.replacen("</w:p>", &format!("<w:bookmarkEnd w:id=\"{id}\"/></w:p>"), 1);
            }
            body.push_str(&xml);
        }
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
        "<w:pgMar w:top=\"{}\" w:right=\"{}\" w:bottom=\"{}\" w:left=\"{}\" w:header=\"{}\" w:footer=\"{}\" w:gutter=\"{}\"/>",
        tw(doc.page.margin_top),
        tw(doc.page.margin_right),
        tw(doc.page.margin_bottom),
        tw(doc.page.margin_left),
        tw(doc.page.header_dist),
        tw(doc.page.footer_dist),
        tw(doc.page.gutter)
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
    if footnote_rid.is_some() {
        overrides.push_str("<Override PartName=\"/word/footnotes.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.footnotes+xml\"/>");
    }
    if comment_rid.is_some() {
        overrides.push_str("<Override PartName=\"/word/comments.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.comments+xml\"/>");
    }
    if comment_ext_rid.is_some() {
        overrides.push_str("<Override PartName=\"/word/commentsExtended.xml\" ContentType=\"application/vnd.ms-word.commentsExtended+xml\"/>");
    }
    let content_types = format!(
        r#"{XML_HEAD}<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Default Extension="png" ContentType="image/png"/><Default Extension="jpeg" ContentType="image/jpeg"/><Default Extension="jpg" ContentType="image/jpeg"/><Default Extension="gif" ContentType="image/gif"/><Default Extension="bmp" ContentType="image/bmp"/><Default Extension="webp" ContentType="image/webp"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/><Override PartName="/word/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.styles+xml"/><Override PartName="/word/numbering.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.numbering+xml"/><Override PartName="/word/settings.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.settings+xml"/>{overrides}<Override PartName="/docProps/core.xml" ContentType="application/vnd.openxmlformats-package.core-properties+xml"/><Override PartName="/docProps/app.xml" ContentType="application/vnd.openxmlformats-officedocument.extended-properties+xml"/></Types>"#
    );
    let root_rels = format!(
        r#"{XML_HEAD}<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="{K_OFFICE_DOC}" Target="word/document.xml"/><Relationship Id="rId2" Type="{K_CORE}" Target="docProps/core.xml"/><Relationship Id="rId3" Type="{K_APP}" Target="docProps/app.xml"/></Relationships>"#
    );
    let settings = format!(
        r#"{XML_HEAD}<w:settings xmlns:w="{NS_W}"><w:zoom w:percent="100"/><w:defaultTabStop w:val="720"/><w:characterSpacingControl w:val="doNotCompress"/>{}</w:settings>"#,
        if doc.page.mirror { "<w:mirrorMargins/>" } else { "" }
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
    if footnote_rid.is_some() {
        zip.add_text("word/footnotes.xml", &footnotes_xml(doc));
    }
    if comment_rid.is_some() {
        zip.add_text("word/comments.xml", &comments_xml(doc, &comment_ids));
        zip.add_text("word/commentsExtended.xml", &comments_extended_xml(doc, &comment_ids));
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

#[cfg(test)]
mod tests_o {
    use super::*;

    #[test]
    fn table_merges_borders_and_repeated_header_survive_docx_roundtrip() {
        let mut doc = Document::default();
        // Absatz vor und nach der Tabelle (Word braucht am Dokumentende einen Absatz).
        doc.paragraphs = vec![Paragraph::new(), Paragraph::new()];
        let mut t = Table::new(3, 3);
        t.header = true;
        t.repeat_header = true;
        t.border = "outer".to_string();
        t.rows = vec![
            vec!["A".into(), "B".into(), "C".into()],
            vec!["D".into(), "E".into(), "F".into()],
            vec!["G".into(), "H".into(), "".into()],
        ];
        t.merges = vec![Merge { r: 0, c: 0, rs: 1, cs: 2 }, Merge { r: 1, c: 2, rs: 2, cs: 1 }];
        t.set_cell(0, 1, "");
        t.set_cell(2, 2, "");
        doc.tables.push(t);

        let out = export_docx(&doc);
        let xml = ooxml::Zip::open(&out).unwrap().read_text("word/document.xml").unwrap().unwrap();
        assert!(xml.contains("<w:gridSpan w:val=\"2\"/>"), "gridSpan fehlt");
        assert!(xml.contains("<w:vMerge w:val=\"restart\"/>"), "vMerge restart fehlt");
        assert!(xml.contains("<w:vMerge/>"), "vMerge continue fehlt");
        assert!(xml.contains("<w:tblHeader/>"), "tblHeader fehlt");
        assert!(xml.contains("<w:insideV w:val=\"nil\"/>"));

        let back = import_docx(&out, "export.docx").unwrap();
        let bt = back.tables.first().expect("Tabelle fehlt");
        assert!(bt.header);
        assert!(bt.repeat_header, "wiederholte Kopfzeile ging verloren");
        assert_eq!(bt.border_mode(), "outer");
        let mut want = doc.tables[0].merges.clone();
        let mut got = bt.merges.clone();
        want.sort_by_key(|m| (m.r, m.c));
        got.sort_by_key(|m| (m.r, m.c));
        assert_eq!(got, want, "verbundene Zellen gingen verloren");
        assert_eq!(bt.rows, doc.tables[0].rows);
        assert_eq!(crate::roundtrip::compare_docx(&doc, &back), Vec::<String>::new());
    }

    #[test]
    fn square_right_image_keeps_x_offset_through_docx_roundtrip() {
        const PNG: &str = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAusB9Y9ZQmcAAAAASUVORK5CYII=";
        let mut doc = Document::default();
        doc.paragraphs = vec![Paragraph::new()];
        let mut run = Run::image(PNG, 320.0);
        run.image_h = Some(260.0);
        run.wrap = Some("squareRight".to_string());
        run.pos = Some([40.0, 12.0]);
        doc.paragraphs[0].runs.push(run);

        let out = export_docx(&doc);
        let xml = ooxml::Zip::open(&out).unwrap().read_text("word/document.xml").unwrap().unwrap();
        assert!(xml.contains("<wp:wrapSquare wrapText=\"left\"/>"), "Quadrat rechts fehlt im Export");
        // Satzspiegel 602 px − Bildbreite 320 px + X-Versatz 40 px = 322 px = 3.067.050 EMU.
        assert!(xml.contains("<wp:posOffset>3067050</wp:posOffset>"), "X-Lage im Export weicht ab");

        let back = import_docx(&out, "export.docx").unwrap();
        let r = back.paragraphs[0].runs.iter().find(|r| r.image.is_some()).expect("Bild fehlt nach dem Reimport");
        assert_eq!(r.image_wrap(), "squareRight");
        let (x, y) = r.image_pos();
        assert!((x - 40.0).abs() < 0.5, "X-Versatz nach Reimport: {x}");
        assert!((y - 12.0).abs() < 0.5, "Y-Versatz nach Reimport: {y}");
        assert_eq!(crate::roundtrip::compare_docx(&doc, &back), Vec::<String>::new());
    }

    #[test]
    fn square_left_image_offset_is_unchanged_through_docx_roundtrip() {
        const PNG: &str = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAusB9Y9ZQmcAAAAASUVORK5CYII=";
        let mut doc = Document::default();
        doc.paragraphs = vec![Paragraph::new()];
        let mut run = Run::image(PNG, 320.0);
        run.image_h = Some(260.0);
        run.wrap = Some("squareLeft".to_string());
        run.pos = Some([40.0, 12.0]);
        doc.paragraphs[0].runs.push(run);

        let out = export_docx(&doc);
        let xml = ooxml::Zip::open(&out).unwrap().read_text("word/document.xml").unwrap().unwrap();
        assert!(xml.contains("<wp:wrapSquare wrapText=\"right\"/>"), "Quadrat links fehlt im Export");
        // X-Versatz bleibt bei Quadrat links unverändert 40 px = 381.000 EMU.
        assert!(xml.contains("<wp:posOffset>381000</wp:posOffset>"), "X-Lage bei Quadrat links weicht ab");

        let back = import_docx(&out, "export.docx").unwrap();
        let r = back.paragraphs[0].runs.iter().find(|r| r.image.is_some()).expect("Bild fehlt nach dem Reimport");
        assert_eq!(r.image_wrap(), "squareLeft");
        let (x, y) = r.image_pos();
        assert!((x - 40.0).abs() < 0.5, "X-Versatz nach Reimport: {x}");
        assert!((y - 12.0).abs() < 0.5, "Y-Versatz nach Reimport: {y}");
        assert_eq!(crate::roundtrip::compare_docx(&doc, &back), Vec::<String>::new());
    }

    #[test]
    fn tight_image_keeps_wrap_through_docx_roundtrip() {
        const PNG: &str = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAusB9Y9ZQmcAAAAASUVORK5CYII=";
        let mut doc = Document::default();
        doc.paragraphs = vec![Paragraph::new()];
        let mut run = Run::image(PNG, 200.0);
        run.image_h = Some(140.0);
        run.wrap = Some("tight".to_string());
        run.pos = Some([24.0, 8.0]);
        doc.paragraphs[0].runs.push(run);

        let out = export_docx(&doc);
        let xml = ooxml::Zip::open(&out).unwrap().read_text("word/document.xml").unwrap().unwrap();
        assert!(xml.contains("<wp:wrapTight wrapText=\"right\">"), "Eng fehlt im Export");
        assert!(xml.contains("<wp:wrapPolygon"), "Umgrenzung für Eng fehlt im Export");
        // X-Versatz bleibt bei Eng unverändert 24 px = 228.600 EMU.
        assert!(xml.contains("<wp:posOffset>228600</wp:posOffset>"), "X-Lage bei Eng weicht ab");

        let back = import_docx(&out, "export.docx").unwrap();
        let r = back.paragraphs[0].runs.iter().find(|r| r.image.is_some()).expect("Bild fehlt nach dem Reimport");
        assert_eq!(r.image_wrap(), "tight");
        let (x, y) = r.image_pos();
        assert!((x - 24.0).abs() < 0.5, "X-Versatz nach Reimport: {x}");
        assert!((y - 8.0).abs() < 0.5, "Y-Versatz nach Reimport: {y}");
        assert_eq!(crate::roundtrip::compare_docx(&doc, &back), Vec::<String>::new());

        // Der Rundlauf-Vergleich erkennt eine geänderte Umbruchart.
        let mut changed = doc.clone();
        if let Some(run) = changed.paragraphs[0].runs.iter_mut().find(|r| r.image.is_some()) {
            run.wrap = Some("squareLeft".to_string());
        }
        let diffs = crate::roundtrip::compare_docx(&changed, &back);
        assert!(diffs.iter().any(|d| d.contains("Bildumbruch squareLeft -> tight")), "compare_docx meldet den Umbruch nicht: {diffs:?}");
    }

    #[test]
    fn wrap_around_images_survive_docx_roundtrip_with_same_pages() {
        const PNG: &str = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAusB9Y9ZQmcAAAAASUVORK5CYII=";
        let img = |wrap: &str| {
            let mut r = Run::image(PNG, 180.0);
            r.image_h = Some(120.0);
            r.wrap = Some(wrap.to_string());
            r
        };
        let mut doc = Document::default();
        doc.paragraphs = vec![
            Paragraph { runs: vec![Run::plain("Einleitung.")], ..Default::default() },
            Paragraph { runs: vec![img("squareLeft")], ..Default::default() },
            Paragraph { runs: vec![img("squareRight")], ..Default::default() },
            Paragraph { runs: vec![img("tight")], ..Default::default() },
            Paragraph { runs: vec![Run::plain("Neben dem Bild läuft der Text weiter und bleibt neben dem Bild. ".repeat(5))], ..Default::default() },
        ];
        let out = export_docx(&doc);
        let xml = ooxml::Zip::open(&out).unwrap().read_text("word/document.xml").unwrap().unwrap();
        assert!(xml.contains("<wp:wrapSquare wrapText=\"right\"/>"));
        assert!(xml.contains("<wp:wrapSquare wrapText=\"left\"/>"));
        assert!(xml.contains("<wp:wrapTight"));

        let back = import_docx(&out, "export.docx").unwrap();
        let wraps: Vec<&str> = back.paragraphs.iter().flat_map(|p| p.runs.iter()).filter(|r| r.image.is_some()).map(|r| r.image_wrap()).collect();
        assert_eq!(wraps, vec!["squareLeft", "squareRight", "tight"]);
        assert_eq!(crate::roundtrip::compare_docx(&doc, &back), Vec::<String>::new());
        assert_eq!(doc.paginate(), back.paginate(), "Seitenumbruch nach dem Reimport");
    }

    #[test]
    fn footnotes_and_toc_roundtrip_as_real_word_parts() {
        let mut doc = Document::with_text("T", &["Einleitung", "Text", "Anhang"]);
        doc.paragraphs[0].style = Some("h1".into());
        doc.paragraphs[1].style = Some("h2".into());
        doc.paragraphs[2].style = Some("h1".into());
        doc.paragraphs[2].break_before = true;
        let (id1, _) = doc.insert_footnote(4);
        if let Some(f) = doc.footnotes.iter_mut().find(|f| f.id == id1) {
            f.text = "Erste Fußnote".into();
        }
        let at2 = doc.para_range(2).0 + 2;
        let (id2, _) = doc.insert_footnote(at2);
        if let Some(f) = doc.footnotes.iter_mut().find(|f| f.id == id2) {
            f.text = "Zweite Fußnote".into();
        }
        doc.insert_toc();
        let out = export_docx(&doc);
        let zip = Zip::open(&out).unwrap();
        let document = zip.read_text("word/document.xml").unwrap().unwrap();
        let footnotes = zip.read_text("word/footnotes.xml").unwrap().expect("footnotes.xml fehlt");
        let styles = zip.read_text("word/styles.xml").unwrap().unwrap();
        let rels = zip.read_text("word/_rels/document.xml.rels").unwrap().unwrap();
        let ct = zip.read_text("[Content_Types].xml").unwrap().unwrap();
        assert!(footnotes.contains("<w:footnoteRef/>") && footnotes.contains("Erste Fußnote") && footnotes.contains("Zweite Fußnote"));
        assert_eq!(document.matches("<w:footnoteReference").count(), 2);
        assert!(document.contains("TOC \\o \"1-3\""));
        assert!(document.contains("PAGEREF _TocStrudel") && document.contains("<w:hyperlink w:anchor=\"_TocStrudel"));
        assert!(document.contains("w:leader=\"dot\"") && document.contains("<w:bookmarkStart"));
        assert!(styles.contains("Heading3") && styles.contains("FootnoteText") && styles.contains("TOC1") && styles.contains("TOCHeading"));
        assert!(rels.contains("footnotes.xml") && ct.contains("footnotes+xml"));

        let back = import_docx(&out, "export.docx").unwrap();
        assert_eq!(back.footnotes.len(), 2);
        assert_eq!(back.footnote(id1).map(|f| f.text.as_str()), Some("Erste Fußnote"));
        assert_eq!(back.footnote(id2).map(|f| f.text.as_str()), Some("Zweite Fußnote"));
        assert_eq!(back.footnote_number(id1), Some(1));
        assert_eq!(back.footnote_number(id2), Some(2));
        let toc_texts: Vec<String> = back.paragraphs.iter().filter(|p| p.toc_level.is_some()).map(|p| p.text()).collect();
        assert_eq!(toc_texts, vec!["Einleitung", "Text", "Anhang"]);
        assert_eq!(back.toc_entries().len(), 3);
        assert_eq!(back.paragraphs.iter().filter(|p| p.style.as_deref() == Some("toc")).count(), 4);
        let pages = back.paginate();
        for p in back.paragraphs.iter().filter(|p| p.toc_level.is_some()) {
            let target = p.toc_target.unwrap();
            let page = pages.iter().position(|pg| pg.paragraphs.contains(&target)).unwrap() as u32 + 1;
            assert_eq!(p.toc_page, Some(page));
        }
        // Fußnoten bleiben auf ihren Seiten (Verweis 1 auf Seite 1, Verweis 2 auf Seite 2).
        assert_eq!(pages[0].footnotes, vec![id1]);
        assert_eq!(pages[1].footnotes, vec![id2]);
    }

    #[test]
    fn comments_and_replies_roundtrip_as_real_word_parts() {
        let mut doc = Document::with_text("T", &["Erster Satz.", "Zweiter Satz."]);
        let p2 = doc.para_range(1).0;
        let c1 = doc.add_comment(0, 6, "Anna Prüfer", "2026-12-25T10:00:00Z", "Hinweis eins");
        let c2 = doc.add_comment(p2, p2 + 7, "Bert", "2026-12-25T10:01:00Z", "Hinweis zwei");
        let r1 = doc.add_comment_reply(c1, "StrudelOffice", "2026-12-25T10:02:00Z", "Antwort eins").unwrap();
        doc.set_comment_done(c1, true);
        let out = export_docx(&doc);
        let zip = Zip::open(&out).unwrap();
        let document = zip.read_text("word/document.xml").unwrap().unwrap();
        let comments = zip.read_text("word/comments.xml").unwrap().expect("comments.xml fehlt");
        let ext = zip.read_text("word/commentsExtended.xml").unwrap().expect("commentsExtended.xml fehlt");
        let styles = zip.read_text("word/styles.xml").unwrap().unwrap();
        let rels = zip.read_text("word/_rels/document.xml.rels").unwrap().unwrap();
        let ct = zip.read_text("[Content_Types].xml").unwrap().unwrap();
        assert!(comments.contains("<w:comments") && comments.contains("w14:paraId=\""));
        assert!(comments.contains("w:author=\"Anna Prüfer\"") && comments.contains("w:date=\"2026-12-25T10:00:00Z\""));
        assert!(comments.contains("Hinweis eins") && comments.contains("Hinweis zwei") && comments.contains("Antwort eins"));
        assert!(comments.contains("<w:pStyle w:val=\"CommentText\"/>") && comments.contains("<w:annotationRef/>"));
        assert!(ext.contains("<w15:commentsEx") && ext.contains("w15:paraIdParent=\""));
        assert!(ext.contains("w15:done=\"1\"") && ext.contains("w15:done=\"0\""));
        assert!(document.contains(&format!("<w:commentRangeStart w:id=\"{c1}\"/>")));
        assert!(document.contains(&format!("<w:commentRangeEnd w:id=\"{c1}\"/>")));
        assert!(document.contains(&format!("<w:commentReference w:id=\"{c1}\"/>")));
        assert!(document.contains(&format!("<w:commentRangeStart w:id=\"{r1}\"/>")));
        assert!(document.contains(&format!("<w:commentReference w:id=\"{r1}\"/>")));
        assert!(document.contains(&format!("<w:commentReference w:id=\"{c2}\"/>")));
        assert!(styles.contains("CommentText") && styles.contains("CommentReference"));
        assert!(rels.contains("comments.xml") && rels.contains("commentsExtended.xml") && ct.contains("comments+xml") && ct.contains("commentsExtended+xml"));

        let back = import_docx(&out, "export.docx").unwrap();
        assert_eq!(back.comments.len(), 3);
        let b1 = back.comment(c1).expect("Kommentar 1 fehlt");
        assert_eq!(b1.author, "Anna Prüfer");
        assert_eq!(b1.date, "2026-12-25T10:00:00Z");
        assert_eq!(b1.text, "Hinweis eins");
        assert!(b1.done);
        assert_eq!(b1.parent, None);
        let br = back.comment(r1).expect("Antwort fehlt");
        assert_eq!(br.parent, Some(c1));
        assert_eq!(br.author, "StrudelOffice");
        assert_eq!(br.text, "Antwort eins");
        let b2 = back.comment(c2).expect("Kommentar 2 fehlt");
        assert_eq!(b2.author, "Bert");
        assert!(!b2.done);
        assert_eq!(back.comment_number(c1), Some(1));
        assert_eq!(back.comment_number(c2), Some(2));
        assert!(back.paragraphs[0].runs.iter().any(|r| r.text == "Erster" && r.comments == vec![c1]));
        assert!(back.paragraphs[1].runs.iter().any(|r| r.text == "Zweiter" && r.comments == vec![c2]));
        assert!(!back.paragraphs[0].runs.iter().any(|r| r.comments.contains(&r1)));

        // Punkt-Anker (leere Auswahl) überlebt Export und Import.
        let mut pt = Document::with_text("P", &["Punkttext"]);
        let c3 = pt.add_comment(2, 2, "Anna", "2026-12-25T10:04:00Z", "Am Cursor");
        let out2 = export_docx(&pt);
        let back2 = import_docx(&out2, "punkt.docx").unwrap();
        assert_eq!(back2.comments.len(), 1);
        assert_eq!(back2.comment(c3).unwrap().text, "Am Cursor");
        assert!(back2.paragraphs[0].runs.iter().any(|r| r.text.is_empty() && r.comments == vec![c3]));
    }

    #[test]
    fn placeholders_stay_normal_text_in_docx_roundtrip() {
        // Platzhalter des Seriendrucks sind gewöhnlicher Text («…») und müssen
        // beim Export als .docx und beim Reimport unverändert erhalten bleiben.
        let mut doc = Document::with_text(
            "Serienbrief",
            &["«Anrede»", "«Name»", "«Straße»", "«PLZ» «Ort»", "Ohne Platzhalter."],
        );
        doc.header = "An: «Name»".to_string();
        let out = export_docx(&doc);
        let back = import_docx(&out, "export.docx").unwrap();
        let texts: Vec<String> = back.paragraphs.iter().map(|p| p.text()).collect();
        assert_eq!(texts, vec!["«Anrede»", "«Name»", "«Straße»", "«PLZ» «Ort»", "Ohne Platzhalter."]);
        assert_eq!(back.header, "An: «Name»");
        assert_eq!(crate::roundtrip::compare_docx(&doc, &back), Vec::<String>::new());
    }

    #[test]
    fn revisions_export_import_and_accept_roundtrip() {
        let mut doc = Document::with_text("T", &["Hallo Welt"]);
        doc.replace_range(5, 5, " schöne");
        doc.apply_revision(5, 12, RevKind::Ins, "Anna Prüfer", "2026-12-26T09:00:00Z", 1);
        doc.apply_revision(13, 17, RevKind::Del, "Anna Prüfer", "2026-12-26T09:00:05Z", 2);
        let out = export_docx(&doc);
        let zip = Zip::open(&out).unwrap();
        let xml = zip.read_text("word/document.xml").unwrap().unwrap();
        assert!(xml.contains("<w:ins w:id=\"1\" w:author=\"Anna Prüfer\" w:date=\"2026-12-26T09:00:00Z\">"), "w:ins fehlt");
        assert!(xml.contains("<w:del w:id=\"2\" w:author=\"Anna Prüfer\" w:date=\"2026-12-26T09:00:05Z\">"), "w:del fehlt");
        assert!(xml.contains("<w:delText xml:space=\"preserve\">Welt</w:delText>"), "w:delText fehlt");
        assert!(xml.contains("<w:t xml:space=\"preserve\"> schöne</w:t>"), "Einfügungstext fehlt");
        let back = import_docx(&out, "export.docx").unwrap();
        assert_eq!(back.flat_text(), "Hallo schöne Welt");
        let ins: Vec<_> = back.paragraphs[0].runs.iter().filter(|r| r.revision.as_ref().map(|v| v.kind) == Some(RevKind::Ins)).collect();
        let del: Vec<_> = back.paragraphs[0].runs.iter().filter(|r| r.revision.as_ref().map(|v| v.kind) == Some(RevKind::Del)).collect();
        assert!(ins.iter().any(|r| r.text == " schöne" && r.revision.as_ref().unwrap().author == "Anna Prüfer"));
        assert!(del.iter().any(|r| r.text == "Welt" && r.revision.as_ref().unwrap().date == "2026-12-26T09:00:05Z"));
        let mut acc = back.clone();
        acc.accept_all_revisions();
        assert_eq!(acc.flat_text(), "Hallo schöne ");
        let out2 = export_docx(&acc);
        let back2 = import_docx(&out2, "acc.docx").unwrap();
        assert_eq!(back2.flat_text(), "Hallo schöne ");
        assert!(back2.paragraphs[0].runs.iter().all(|r| r.revision.is_none()));
        let mut rej = back.clone();
        rej.reject_all_revisions();
        assert_eq!(rej.flat_text(), "Hallo Welt");
    }

    #[test]
    fn revisions_format_and_paragraph_mark_roundtrip() {
        let mut doc = Document::with_text("T", &["Hallo Welt"]);
        doc.apply_format_tracked(0, 5, &FormatPatch { bold: Some(true), size: Some(Some(14.0)), color: Some(Some("#c00000".into())), ..Default::default() }, "Anna Prüfer", "2026-12-26T11:00:00Z", 1);
        doc.set_alignment_tracked(0, 10, Align::Center, "Anna Prüfer", "2026-12-26T11:00:01Z", 2);
        let old_p = doc.paragraphs[0].clone();
        doc.insert_paragraph_break(5);
        doc.paragraphs[1].mark_rev = Some(MarkRev { kind: RevKind::Ins, id: 3, author: "Anna Prüfer".into(), date: "2026-12-26T11:00:02Z".into(), old_paras: vec![old_p] });
        let out = export_docx(&doc);
        let zip = Zip::open(&out).unwrap();
        let xml = zip.read_text("word/document.xml").unwrap().unwrap();
        assert!(xml.contains("<w:rPrChange w:id=\"1\" w:author=\"Anna Prüfer\" w:date=\"2026-12-26T11:00:00Z\">"), "rPrChange fehlt: {xml}");
        assert!(xml.contains("<w:rPrChange") && xml.contains("<w:b/>"), "alte Fett-Formatierung fehlt");
        assert!(xml.contains("<w:pPrChange w:id=\"2\" w:author=\"Anna Prüfer\" w:date=\"2026-12-26T11:00:01Z\">"), "pPrChange fehlt");
        assert!(xml.contains("<w:rPr><w:ins w:id=\"3\" w:author=\"Anna Prüfer\" w:date=\"2026-12-26T11:00:02Z\"/></w:rPr>"), "Absatzmarken-w:ins fehlt");

        let back = import_docx(&out, "fmt.docx").unwrap();
        assert_eq!(back.flat_text(), "Hallo\n Welt");
        let br = &back.paragraphs[0].runs[0];
        assert!(br.bold);
        assert_eq!(br.size, Some(14.0));
        assert_eq!(br.color.as_deref(), Some("#c00000"));
        assert_eq!(br.format_rev.as_ref().unwrap().old.bold, Some(false));
        assert_eq!(back.paragraphs[0].align, Align::Center);
        assert_eq!(back.paragraphs[0].format_rev.as_ref().unwrap().old.align, Some(Align::Left));
        assert_eq!(back.paragraphs[1].mark_rev.as_ref().unwrap().kind, RevKind::Ins);

        // Ablehnen: alte Formatierung und ein Absatz.
        let mut rej = back.clone();
        rej.reject_all_revisions();
        assert_eq!(rej.paragraphs.len(), 1);
        assert_eq!(rej.flat_text(), "Hallo Welt");
        assert!(!rej.paragraphs[0].runs[0].bold);
        assert_eq!(rej.paragraphs[0].align, Align::Left);

        // Übernehmen: neue Formatierung, zwei Absätze; erneut speichern und öffnen.
        let mut acc = back.clone();
        acc.accept_all_revisions();
        assert_eq!(acc.paragraphs.len(), 2);
        assert_eq!(acc.paragraphs[0].align, Align::Center);
        assert!(acc.paragraphs[0].runs[0].bold);
        let out2 = export_docx(&acc);
        let back2 = import_docx(&out2, "fmt-acc.docx").unwrap();
        assert_eq!(back2.flat_text(), "Hallo\n Welt");
        assert!(back2.paragraphs[0].runs[0].bold);
        assert_eq!(back2.paragraphs[0].align, Align::Center);
        assert!(back2.paragraphs.iter().all(|p| p.format_rev.is_none() && p.mark_rev.is_none()));
        assert!(back2.paragraphs[0].runs.iter().all(|r| r.format_rev.is_none()));

        // Absatzmarke gelöscht: Export mit w:del, Import führt zusammen, Ablehnen trennt wieder.
        let mut merged = acc.paragraphs[0].clone();
        let first = merged.clone();
        let second = acc.paragraphs[1].clone();
        merged.runs.extend(second.runs.clone());
        merged.mark_rev = Some(MarkRev { kind: RevKind::Del, id: 4, author: "Anna Prüfer".into(), date: "2026-12-26T11:00:03Z".into(), old_paras: vec![first, second] });
        merged.normalize();
        let mut deldoc = acc.clone();
        deldoc.paragraphs = vec![merged];
        let out3 = export_docx(&deldoc);
        let z3 = Zip::open(&out3).unwrap();
        let x3 = z3.read_text("word/document.xml").unwrap().unwrap();
        assert!(x3.contains("<w:rPr><w:del w:id=\"4\" w:author=\"Anna Prüfer\" w:date=\"2026-12-26T11:00:03Z\"/></w:rPr>"), "Absatzmarken-w:del fehlt");
        let back3 = import_docx(&out3, "del.docx").unwrap();
        assert_eq!(back3.paragraphs.len(), 1);
        let mut back3_rej = back3.clone();
        back3_rej.reject_all_revisions();
        assert_eq!(back3_rej.paragraphs.len(), 2);
        assert_eq!(back3_rej.flat_text(), "Hallo\n Welt");
        let mut back3_acc = back3.clone();
        back3_acc.accept_all_revisions();
        assert_eq!(back3_acc.paragraphs.len(), 1);
        assert_eq!(back3_acc.flat_text(), "Hallo Welt");
    }
}

#[cfg(test)]
mod tests_page_setup {
    use super::*;
    use crate::writer::PageSetup;

    #[test]
    fn page_format_margins_gutter_mirror_and_header_distance_roundtrip() {
        let mut doc = Document::default();
        let mut page = PageSetup::a5();
        page.margin_top = 2.0 * CM;
        page.margin_bottom = 2.2 * CM;
        page.margin_left = 3.0 * CM;
        page.margin_right = 1.8 * CM;
        page.gutter = 0.7 * CM;
        page.mirror = true;
        page.header_dist = 1.1 * CM;
        page.footer_dist = 1.4 * CM;
        doc.page = page.clone();
        doc.header = "Kopfzeile".into();
        doc.footer = "Fußzeile".into();
        doc.paragraphs = vec![Paragraph::new()];

        let bytes = export_docx(&doc);
        let zip = Zip::open(&bytes).unwrap();
        let document_xml = zip.read_text("word/document.xml").unwrap().unwrap();
        let settings_xml = zip.read_text("word/settings.xml").unwrap().unwrap();
        let pgsz = format!("<w:pgSz w:w=\"{}\" w:h=\"{}\"", (page.width * 15.0).round() as i64, (page.height * 15.0).round() as i64);
        assert!(document_xml.contains(&pgsz), "pgSz fehlt: {}", &document_xml[document_xml.find("pgSz").unwrap_or(0)..]);
        assert!(document_xml.contains(&format!("w:gutter=\"{}\"", (page.gutter * 15.0).round() as i64)));
        assert!(document_xml.contains(&format!("w:header=\"{}\"", (page.header_dist * 15.0).round() as i64)));
        assert!(document_xml.contains(&format!("w:footer=\"{}\"", (page.footer_dist * 15.0).round() as i64)));
        assert!(settings_xml.contains("<w:mirrorMargins/>"));
        let back = import_docx(&bytes, "seite.docx").unwrap();
        assert!((back.page.width - page.width).abs() < 1.0);
        assert!((back.page.height - page.height).abs() < 1.0);
        assert!((back.page.margin_top - page.margin_top).abs() < 0.5);
        assert!((back.page.margin_bottom - page.margin_bottom).abs() < 0.5);
        assert!((back.page.margin_left - page.margin_left).abs() < 0.5);
        assert!((back.page.margin_right - page.margin_right).abs() < 0.5);
        assert!((back.page.gutter - page.gutter).abs() < 0.5);
        assert!((back.page.header_dist - page.header_dist).abs() < 0.5);
        assert!((back.page.footer_dist - page.footer_dist).abs() < 0.5);
        assert!(back.page.mirror);
        // A5 quer, ohne Spiegelränder
        let mut p2 = PageSetup::a5().landscape();
        p2.gutter = 0.0;
        let mut d2 = Document::default();
        d2.page = p2.clone();
        let b2 = import_docx(&export_docx(&d2), "quer.docx").unwrap();
        assert!(b2.page.width > b2.page.height);
        assert!(!b2.page.mirror);
        // Standard wiederherstellen: A4 hoch, 2,5 cm rundum
        let std = PageSetup::standard();
        assert!((std.width - 794.0).abs() < 1.0 && (std.height - 1123.0).abs() < 1.0);
        let cm = 2.5 * CM;
        assert!((std.margin_left - cm).abs() < 0.01 && (std.margin_top - cm).abs() < 0.01);
        assert_eq!((std.gutter, std.mirror), (0.0, false));
        // Spiegelränder: Seite 1 innen links, Seite 2 innen rechts
        let (l0, r0) = page.side_margins(0);
        let (l1, r1) = page.side_margins(1);
        assert!((l0 - (page.margin_left + page.gutter)).abs() < 0.01 && (r0 - page.margin_right).abs() < 0.01);
        assert!((l1 - page.margin_right).abs() < 0.01 && (r1 - (page.margin_left + page.gutter)).abs() < 0.01);
        assert!((page.usable_width() - (page.width - page.margin_left - page.margin_right - page.gutter)).abs() < 0.01);
    }
}
