//! Import von Slides-Präsentationen im .pptx-Format (ZIP mit XML-Teilen).
//!
//! Übernommen werden die Folien in ihrer Reihenfolge, Textrahmen mit Größe und
//! Position, Bilder, einfache Formen (Rechteck, rundes Rechteck, Ellipse,
//! Dreieck, Pfeil, Linie), Folienhintergrund, Foliennotizen, der
//! Folienübergang „Überblenden“ (fade) und Animationen (Erscheinen, Einfliegen,
//! Ausblenden, Verschwinden) mit Klick-Auslöser je Objekt. Farben aus dem
//! Design (theme1.xml) werden in feste Farben aufgelöst.
//!
//! `export_pptx` schreibt denselben Umfang wieder als .pptx.

use crate::ooxml::{self, XEl, Zip};
use crate::slides::{Presentation, ShapeKind, Slide, SlideMaster, SlideObject, VAlign};
use crate::writer::Align;
use std::collections::HashMap;

const MSG_NO_PRES: &str = "Die Datei enthält keine Slides-Präsentation (ppt/presentation.xml fehlt).";
/// 1 Pixel bei 96 dpi in EMU (914400 / 96).
const EMU_PER_PX: f32 = 9525.0;
/// 1 Punkt in Pixel bei 96 dpi.
const PT_TO_PX: f32 = 96.0 / 72.0;

type Rect = (f32, f32, f32, f32);

#[derive(Default)]
struct MasterGeom {
    by_type: HashMap<String, Rect>,
    by_idx: HashMap<String, String>,
}

impl MasterGeom {
    fn rect_for(&self, ph_type: &str, idx: Option<&str>) -> Option<Rect> {
        if let Some(r) = self.by_type.get(ph_type) {
            return Some(*r);
        }
        // Platzhalter mit Index: über den Master-Typ auflösen (z. B. idx="1" -> body).
        if let Some(i) = idx {
            if let Some(t) = self.by_idx.get(i) {
                if let Some(r) = self.by_type.get(t) {
                    return Some(*r);
                }
            }
        }
        match ph_type {
            "title" | "ctrTitle" => self.by_type.get("title").copied(),
            "subTitle" | "body" | "obj" => self.by_type.get("body").copied(),
            _ => None,
        }
    }
}

fn xfrm_rect(el: &XEl) -> Option<Rect> {
    let off = el.child("off")?;
    let ext = el.child("ext")?;
    let x = off.attr_f("x") / EMU_PER_PX;
    let y = off.attr_f("y") / EMU_PER_PX;
    let w = ext.attr_f("cx") / EMU_PER_PX;
    let h = ext.attr_f("cy") / EMU_PER_PX;
    Some((x, y, w, h))
}

fn sp_xfrm(sp: &XEl) -> Option<Rect> {
    sp.child("spPr").and_then(|p| p.child("xfrm")).and_then(xfrm_rect)
}

fn srgb(el: &XEl) -> Option<String> {
    let c = el.attr("val")?;
    if c.len() == 6 && c.chars().all(|ch| ch.is_ascii_hexdigit()) {
        Some(format!("#{}", c.to_ascii_lowercase()))
    } else {
        None
    }
}

fn solid_fill_color(el: &XEl, theme: &ooxml::Theme) -> Option<String> {
    let fill = el.child("solidFill")?;
    if let Some(c) = fill.child("srgbClr").and_then(srgb) {
        return Some(c);
    }
    // Designfarbe (z. B. accent1) mit Helligkeitsanpassung in eine feste Farbe auflösen.
    let sc = fill.child("schemeClr")?;
    let name = sc.attr("val")?;
    let lm = sc.child("lumMod").and_then(|x| x.attr("val")).and_then(|v| v.parse::<f64>().ok());
    let lo = sc.child("lumOff").and_then(|x| x.attr("val")).and_then(|v| v.parse::<f64>().ok());
    let tint = match (lm, lo) {
        (_, Some(o)) if o != 0.0 => Some((o / 100000.0).clamp(-1.0, 1.0)),
        (Some(m), _) if m < 100000.0 => Some((m / 100000.0 - 1.0).clamp(-1.0, 1.0)),
        _ => None,
    };
    theme.resolve_name(name, tint)
}

fn is_dark(hex: &str) -> bool {
    let v = hex.trim_start_matches('#');
    if v.len() != 6 {
        return false;
    }
    let r = u32::from_str_radix(&v[0..2], 16).unwrap_or(255);
    let g = u32::from_str_radix(&v[2..4], 16).unwrap_or(255);
    let b = u32::from_str_radix(&v[4..6], 16).unwrap_or(255);
    (r * 299 + g * 587 + b * 114) / 1000 < 110
}

fn ph_info(sp: &XEl) -> Option<(String, Option<String>)> {
    let ph = sp.child("nvSpPr")?.child("nvPr")?.child("ph")?;
    let t = ph.attr("type").unwrap_or("obj").to_string();
    let idx = ph.attr("idx").map(|s| s.to_string());
    Some((t, idx))
}

/// Liest den Folienmaster: Platzhalter-Geometrie für die Vererbung fehlender
/// Platzhalterpositionen sowie die Masterwerte (Hintergrund, Schriften, Farben,
/// Platzhaltergrößen).
fn load_master(zip: &Zip, master_path: &str, theme: &ooxml::Theme) -> (MasterGeom, SlideMaster) {
    let mut g = MasterGeom::default();
    let mut m = SlideMaster::default();
    let Ok(Some(text)) = zip.read_text(master_path) else { return (g, m) };
    let Ok(root) = ooxml::parse_xml(&text) else { return (g, m) };
    let mrels = ooxml::read_rels(zip, master_path);
    if let Some(csld) = root.child("cSld") {
        if let Some(bg_pr) = csld.child("bg").and_then(|b| b.child("bgPr")) {
            m.bg_color = solid_fill_color(bg_pr, theme);
        }
        // Hintergrundbild des Masters: Bild in der Master-Formliste.
        if let Some(tree) = csld.child("spTree") {
            let mut pics = Vec::new();
            tree.find_all("pic", &mut pics);
            for pic in pics {
                if let Some(rid) = pic.find("blip").and_then(|b| b.attr("embed")) {
                    if let Some(target) = ooxml::rel_target(&mrels, rid) {
                        if let Ok(Some(bytes)) = zip.read(&target) {
                            m.bg_image = Some(ooxml::data_url(&bytes));
                            break;
                        }
                    }
                }
            }
        }
    }
    let mut sps = Vec::new();
    root.find_all("sp", &mut sps);
    for sp in sps {
        let Some((t, idx)) = ph_info(sp) else { continue };
        let key = match t.as_str() {
            "ctrTitle" | "title" => "title",
            "subTitle" | "body" | "obj" => "body",
            _ => continue,
        };
        if let Some(r) = sp_xfrm(sp) {
            g.by_type.entry(key.to_string()).or_insert(r);
            if let Some(i) = idx {
                g.by_idx.entry(i).or_insert_with(|| key.to_string());
            }
            if key == "title" && m.title_rect.is_none() {
                m.title_rect = Some([r.0, r.1, r.2, r.3]);
            }
            if key == "body" && m.body_rect.is_none() {
                m.body_rect = Some([r.0, r.1, r.2, r.3]);
            }
        }
    }
    if let Some(tx) = root.child("txStyles") {
        let read_style = |name: &str| -> (Option<String>, Option<String>) {
            let Some(st) = tx.child(name) else { return (None, None) };
            let Some(rpr) = st.find("defRPr") else { return (None, None) };
            let color = solid_fill_color(rpr, theme);
            let font = rpr.child("latin").and_then(|l| l.attr("typeface")).map(|s| s.to_string());
            (font, color)
        };
        let (tf, tc) = read_style("titleStyle");
        let (bf, bc) = read_style("bodyStyle");
        m.title_font = tf;
        m.title_color = tc;
        m.body_font = bf;
        m.body_color = bc;
    }
    (g, m)
}

struct SlideCtx<'a> {
    zip: &'a Zip<'a>,
    rels: &'a [ooxml::Rel],
    master: &'a MasterGeom,
    theme: &'a ooxml::Theme,
    out: &'a mut Presentation,
    /// XML-Formkennung (cNvPr id) -> Objektkennung in StrudelOffice (für Animationen).
    ids: &'a mut HashMap<String, u32>,
}

fn convert_sp(sp: &XEl, ctx: &mut SlideCtx, tx: Option<(f32, f32, f32)>) -> Option<SlideObject> {
    let ph = ph_info(sp);
    if let Some((t, _)) = &ph {
        // Nicht sichtbare Platzhalter (Datum, Fußzeile, Foliennummer) überspringen.
        if matches!(t.as_str(), "dt" | "ftr" | "sldNum" | "hdr") {
            return None;
        }
    }
    let sp_pr = sp.child("spPr");
    let prst = sp_pr.and_then(|p| p.child("prstGeom")).and_then(|p| p.attr("prst")).unwrap_or("rect").to_string();
    let mut fill = sp_pr.and_then(|p| solid_fill_color(p, ctx.theme));
    let mut line = sp_pr.and_then(|p| p.child("ln")).and_then(|p| solid_fill_color(p, ctx.theme));
    let mut line_w = 2.0f32;
    if let Some(ln) = sp_pr.and_then(|p| p.child("ln")) {
        let w = ln.attr_f("w");
        if w > 0.0 {
            line_w = (w / EMU_PER_PX).clamp(0.5, 20.0);
        }
    }
    // Text?
    let mut text = String::new();
    let mut bullet = false;
    let mut align: Option<Align> = None;
    let mut valign = VAlign::Top;
    let mut size_px: Option<f32> = None;
    let mut bold = false;
    let mut italic = false;
    let mut underline = false;
    let mut color: Option<String> = None;
    let mut font: Option<String> = None;
    if let Some(tx_body) = sp.child("txBody") {
        if let Some(body_pr) = tx_body.child("bodyPr") {
            valign = match body_pr.attr("anchor") {
                Some("ctr") => VAlign::Middle,
                Some("b") => VAlign::Bottom,
                _ => VAlign::Top,
            };
        }
        let mut lines: Vec<String> = Vec::new();
        for p in tx_body.kids_named("p") {
            if let Some(ppr) = p.child("pPr") {
                if let Some(al) = ppr.attr("algn") {
                    align = Some(match al {
                        "ctr" => Align::Center,
                        "r" => Align::Right,
                        "just" | "dist" => Align::Justify,
                        _ => Align::Left,
                    });
                }
                if ppr.child("buChar").is_some() || ppr.child("buAutoNum").is_some() || ppr.child("buBlip").is_some() {
                    bullet = true;
                }
            }
            let mut line = String::new();
            for k in p.elems() {
                match k.name.as_str() {
                    "r" | "fld" => {
                        for t in k.kids_named("t") {
                            line.push_str(&t.all_text());
                        }
                        if let Some(rpr) = k.child("rPr") {
                            if size_px.is_none() {
                                let sz = rpr.attr_f("sz");
                                if sz > 100.0 {
                                    size_px = Some((sz / 100.0) * PT_TO_PX);
                                }
                            }
                            if rpr.attr("b") == Some("1") || rpr.attr("b") == Some("true") {
                                bold = true;
                            }
                            if rpr.attr("i") == Some("1") || rpr.attr("i") == Some("true") {
                                italic = true;
                            }
                            if matches!(rpr.attr("u"), Some("sng") | Some("dbl") | Some("heavy")) {
                                underline = true;
                            }
                            if color.is_none() {
                                color = solid_fill_color(rpr, ctx.theme);
                            }
                            if font.is_none() {
                                font = rpr.child("latin").and_then(|l| l.attr("typeface")).map(|s| s.to_string());
                            }
                        }
                    }
                    "br" => line.push('\n'),
                    _ => {}
                }
            }
            lines.push(line);
        }
        while lines.last().map(|l| l.trim().is_empty()).unwrap_or(false) {
            lines.pop();
        }
        text = lines.join("\n");
    }
    let rect = sp_xfrm(sp)
        .or_else(|| ph.as_ref().and_then(|(t, idx)| ctx.master.rect_for(t, idx.as_deref())))
        .or_else(|| {
            // Letzter Ausweg für Platzhalter ohne Master: Standardposition.
            ph.as_ref().map(|(t, _)| match t.as_str() {
                "title" | "ctrTitle" => (ctx.out.width * 0.05, ctx.out.height * 0.04, ctx.out.width * 0.9, ctx.out.height * 0.2),
                _ => (ctx.out.width * 0.05, ctx.out.height * 0.3, ctx.out.width * 0.9, ctx.out.height * 0.6),
            })
        })?;
    let (mut x, mut y, mut w, mut h) = rect;
    if let Some((sx, sy, s)) = tx {
        x = sx + x * s;
        y = sy + y * s;
        w *= s;
        h *= s;
    }
    if w <= 0.0 || h <= 0.0 {
        return None;
    }

    let is_ph = ph.is_some();
    let kind = if is_ph || !text.is_empty() {
        let ph_type = ph.as_ref().map(|(t, _)| t.as_str()).unwrap_or("");
        let is_title = matches!(ph_type, "title" | "ctrTitle");
        let is_body = matches!(ph_type, "body" | "obj" | "subTitle");
        if text.is_empty() {
            return None;
        }
        let default_size = match ph_type {
            "title" | "ctrTitle" => 40.0 * PT_TO_PX,
            "subTitle" => 24.0 * PT_TO_PX,
            _ => 18.0 * PT_TO_PX,
        };
        let default_color = match &fill {
            Some(f) if is_dark(f) => "#ffffff".to_string(),
            _ => "#262626".to_string(),
        };
        ShapeKind::Text {
            text,
            font: font.unwrap_or_else(|| "Calibri".to_string()),
            size: size_px.unwrap_or(default_size).clamp(8.0, 200.0),
            color: color.unwrap_or(default_color),
            bold,
            italic,
            underline,
            align: align.unwrap_or(if ph_type == "ctrTitle" { Align::Center } else { Align::Left }),
            valign,
            bullet,
            role_is_title: is_title,
            role_is_body: is_body,
            own_font: false,
            own_color: false,
            own_rect: false,
        }
    } else {
        match prst.as_str() {
            "ellipse" | "circle" => ShapeKind::Ellipse,
            "triangle" | "rtTriangle" => ShapeKind::Triangle,
            "rightArrow" | "leftArrow" | "upArrow" | "downArrow" | "leftRightArrow" | "arrow" => ShapeKind::Arrow,
            "line" | "straightConnector1" | "bentConnector2" | "bentConnector3" => ShapeKind::Line,
            "roundRect" => ShapeKind::Rect { radius: 12.0 },
            _ => ShapeKind::Rect { radius: 0.0 },
        }
    };
    if !matches!(kind, ShapeKind::Text { .. }) {
        // Formen ohne eigene Füllung bekommen die StrudelOffice-Standardfarben.
        if fill.is_none() {
            fill = Some("#dbe5f4".to_string());
        }
        if line.is_none() && !matches!(kind, ShapeKind::Line) {
            line = Some("#2b579a".to_string());
        }
    }
    let id = ctx.out.next_id.max(1);
    ctx.out.next_id = id + 1;
    if let Some(cid) = sp.find("cNvPr").and_then(|c| c.attr("id")) {
        ctx.ids.insert(cid.to_string(), id);
    }
    Some(SlideObject { id, kind, x, y, w, h, fill, line, line_width: line_w })
}

fn convert_pic(pic: &XEl, ctx: &mut SlideCtx, tx: Option<(f32, f32, f32)>) -> Option<SlideObject> {
    let rect = pic.child("spPr").and_then(|p| p.child("xfrm")).and_then(xfrm_rect)?;
    let rid = pic.find("blip").and_then(|b| b.attr("embed")).map(|s| s.to_string())?;
    let target = ooxml::rel_target(ctx.rels, &rid)?;
    let data = ctx.zip.read(&target).ok()??;
    let (mut x, mut y, mut w, mut h) = rect;
    if let Some((sx, sy, s)) = tx {
        x = sx + x * s;
        y = sy + y * s;
        w *= s;
        h *= s;
    }
    if w <= 0.0 || h <= 0.0 {
        return None;
    }
    let id = ctx.out.next_id.max(1);
    ctx.out.next_id = id + 1;
    if let Some(cid) = pic.find("cNvPr").and_then(|c| c.attr("id")) {
        ctx.ids.insert(cid.to_string(), id);
    }
    let mut fill = None;
    if let Some(sp_pr) = pic.child("spPr") {
        if let Some(ln) = sp_pr.child("ln") {
            fill = solid_fill_color(ln, ctx.theme);
        }
    }
    Some(SlideObject { id, kind: ShapeKind::Picture { src: ooxml::data_url(&data) }, x, y, w, h, fill: None, line: fill, line_width: 1.0 })
}

/// Formen in einer Gruppe: Kinder werden mit der Gruppenmatrix umgerechnet.
fn convert_tree(el: &XEl, ctx: &mut SlideCtx, tx: Option<(f32, f32, f32)>, out: &mut Vec<SlideObject>) {
    for k in el.elems() {
        match k.name.as_str() {
            "sp" => {
                if let Some(o) = convert_sp(k, ctx, tx) {
                    out.push(o);
                }
            }
            "pic" => {
                if let Some(o) = convert_pic(k, ctx, tx) {
                    out.push(o);
                }
            }
            "cxnSp" => {
                // Verbindungslinie: wie eine Linie behandeln.
                if let Some(mut o) = convert_sp(k, ctx, tx) {
                    o.kind = ShapeKind::Line;
                    out.push(o);
                }
            }
            "grpSp" => {
                let xf = k.child("grpSpPr").and_then(|g| g.child("xfrm"));
                let mut child_tx = tx;
                if let Some(xf) = xf {
                    if let (Some(off), Some(ext), Some(ch_off), Some(ch_ext)) = (xf.child("off"), xf.child("ext"), xf.child("chOff"), xf.child("chExt")) {
                        let ox = off.attr_f("x") / EMU_PER_PX;
                        let oy = off.attr_f("y") / EMU_PER_PX;
                        let cw = ext.attr_f("cx");
                        let chw = ch_ext.attr_f("cx");
                        let s = if chw.abs() > 1.0 { cw / chw } else { 1.0 };
                        let cox = ch_off.attr_f("x") / EMU_PER_PX;
                        let coy = ch_off.attr_f("y") / EMU_PER_PX;
                        // Kind-Koordinaten: (ox + (cx - cox) * s)
                        let (bx, by, bs) = tx.unwrap_or((0.0, 0.0, 1.0));
                        child_tx = Some((bx + (ox - cox * s) * bs, by + (oy - coy * s) * bs, bs * s));
                    }
                }
                convert_tree(k, ctx, child_tx, out);
            }
            _ => {}
        }
    }
}

fn notes_text(root: &XEl) -> String {
    let mut lines: Vec<String> = Vec::new();
    let mut sps = Vec::new();
    root.find_all("sp", &mut sps);
    for sp in sps {
        let Some((t, _)) = ph_info(sp) else { continue };
        if t != "body" {
            continue;
        }
        let Some(tx) = sp.child("txBody") else { continue };
        for p in tx.kids_named("p") {
            let mut line = String::new();
            for k in p.elems() {
                if k.name == "r" || k.name == "fld" {
                    for te in k.kids_named("t") {
                        line.push_str(&te.all_text());
                    }
                } else if k.name == "br" {
                    line.push('\n');
                }
            }
            lines.push(line);
        }
    }
    while lines.last().map(|l| l.trim().is_empty()).unwrap_or(false) {
        lines.pop();
    }
    let text = lines.join("\n");
    text.trim().to_string()
}

/// Effekt einer Animationsangabe aus `<p:timing>` auf einen StrudelOffice-Effekt
/// abbilden. Liefert `(effect, ist_ausblenden)`.
fn map_timing_effect(cTn: &XEl, filters: &[String]) -> Option<&'static str> {
    let class = cTn.attr("presetClass")?;
    let pid: i32 = cTn.attr("presetID").and_then(|v| v.parse().ok()).unwrap_or(0);
    let sub: i32 = cTn.attr("presetSubtype").and_then(|v| v.parse().ok()).unwrap_or(0);
    match class {
        "entr" => {
            let is_fly = pid == 2 || filters.iter().any(|f| f.starts_with("slide"));
            if is_fly {
                Some(match sub {
                    1 => "fly-down",
                    2 => "fly-right",
                    4 => "fly-up",
                    8 => "fly-left",
                    _ => {
                        if filters.iter().any(|f| f.contains("Right")) {
                            "fly-right"
                        } else if filters.iter().any(|f| f.contains("Top")) {
                            "fly-down"
                        } else if filters.iter().any(|f| f.contains("Bottom")) {
                            "fly-up"
                        } else {
                            "fly-left"
                        }
                    }
                })
            } else if pid == 10 || filters.iter().any(|f| f.eq_ignore_ascii_case("fade")) {
                Some("fade-in")
            } else {
                Some("appear")
            }
        }
        "exit" => {
            if pid == 10 || filters.iter().any(|f| f.eq_ignore_ascii_case("fade")) {
                Some("fade-out")
            } else {
                Some("disappear")
            }
        }
        _ => None,
    }
}

/// Liest die Animationsliste (`<p:timing>`) einer Folie: jeder Klick-Schritt
/// wird zu einer Gruppe von Animationen; die erste wartet auf einen Klick
/// ("click"), weitere in derselben Gruppe laufen mit ("with") oder danach ("after").
fn parse_timing(root: &XEl, slide: &mut Slide, ids: &HashMap<String, u32>) {
    let Some(timing) = root.child("timing") else { return };
    let mut ctns = Vec::new();
    timing.find_all("cTn", &mut ctns);
    let Some(main) = ctns.iter().find(|c| c.attr("nodeType") == Some("mainSeq")) else { return };
    let Some(list) = main.child("childTnLst") else { return };
    for group in list.kids_named("par") {
        let gctn = group.child("cTn");
        let delay = gctn
            .and_then(|c| c.child("stCondLst"))
            .and_then(|c| c.child("cond"))
            .and_then(|c| c.attr("delay"))
            .unwrap_or("indefinite");
        let group_trigger = if delay == "indefinite" { "click" } else { "after" };
        let mut inside = Vec::new();
        group.find_all("cTn", &mut inside);
        let mut first = true;
        for ctn in inside {
            let Some(class) = ctn.attr("presetClass") else { continue };
            if class != "entr" && class != "exit" {
                continue;
            }
            let mut filters = Vec::new();
            let mut fx = Vec::new();
            ctn.find_all("animEffect", &mut fx);
            for fe in fx {
                if let Some(f) = fe.attr("filter") {
                    filters.push(f.to_string());
                }
            }
            let Some(effect) = map_timing_effect(ctn, &filters) else { continue };
            let Some(spid) = ctn.find("spTgt").and_then(|t| t.attr("spid")) else { continue };
            let Some(&object) = ids.get(spid) else { continue };
            let mut dur: i64 = 0;
            let mut dur_ctns = Vec::new();
            ctn.find_all("cTn", &mut dur_ctns);
            for dc in dur_ctns {
                if let Some(d) = dc.attr("dur").and_then(|v| v.parse::<i64>().ok()) {
                    if d > dur {
                        dur = d;
                    }
                }
            }
            let duration = if dur > 1 { dur as u32 } else { crate::slides::default_anim_ms() };
            let node = ctn.attr("nodeType").unwrap_or("");
            let trigger = if first {
                group_trigger
            } else if node == "afterEffect" {
                "after"
            } else {
                "with"
            };
            let delay = ctn
                .child("stCondLst")
                .and_then(|s| s.child("cond"))
                .and_then(|c| c.attr("delay"))
                .and_then(|d| d.parse::<u32>().ok())
                .unwrap_or(0)
                .min(10_000);
            first = false;
            let before = slide.animations.len();
            if slide.add_animation_triggered(object, effect, duration, trigger) && slide.animations.len() > before {
                if let Some(a) = slide.animations.last_mut() {
                    a.delay = delay;
                }
            }
        }
    }
}

/// Map a `<p:transition>` child element to a StrudelOffice transition id.
fn map_transition(name: &str, dir: Option<&str>) -> Option<&'static str> {
    match name {
        "fade" => Some("fade"),
        "push" => Some(match dir.unwrap_or("l") {
            "r" => "push-right",
            "u" => "push-up",
            "d" => "push-down",
            _ => "push-left",
        }),
        "wipe" => Some("wipe"),
        "dissolve" => Some("dissolve"),
        _ => None,
    }
}

/// Transition element for the export (`<p:transition>…`), or empty for "none".
fn transition_xml(id: &str) -> String {
    match id {
        "fade" => "<p:transition spd=\"med\"><p:fade/></p:transition>".to_string(),
        "push-left" => "<p:transition spd=\"med\"><p:push dir=\"l\"/></p:transition>".to_string(),
        "push-right" => "<p:transition spd=\"med\"><p:push dir=\"r\"/></p:transition>".to_string(),
        "push-up" => "<p:transition spd=\"med\"><p:push dir=\"u\"/></p:transition>".to_string(),
        "push-down" => "<p:transition spd=\"med\"><p:push dir=\"d\"/></p:transition>".to_string(),
        "wipe" => "<p:transition spd=\"med\"><p:wipe dir=\"l\"/></p:transition>".to_string(),
        "dissolve" => "<p:transition spd=\"med\"><p:dissolve/></p:transition>".to_string(),
        _ => String::new(),
    }
}

/// Collect slide content the import cannot take over (other transitions,
/// animation effects beyond the supported ones). Also stored in
/// `Presentation::export_notes`, so that an export reports them instead of
/// dropping them silently.
fn unsupported_notes(zip: &Zip) -> Vec<String> {
    let mut other_transition = false;
    let mut other_anim = false;
    for n in zip.names() {
        if n.starts_with("ppt/slides/slide") && n.ends_with(".xml") {
            if let Ok(Some(text)) = zip.read_text(&n) {
                if let Ok(root) = ooxml::parse_xml(&text) {
                    if let Some(t) = root.child("transition") {
                        if t.elems().any(|e| e.name != "sndAc" && map_transition(&e.name, e.attr("dir")).is_none()) {
                            other_transition = true;
                        }
                    }
                    if let Some(timing) = root.child("timing") {
                        let mut ctns = Vec::new();
                        timing.find_all("cTn", &mut ctns);
                        if ctns.iter().any(|c| matches!(c.attr("presetClass"), Some("emph") | Some("path") | Some("verb"))) {
                            other_anim = true;
                        }
                    }
                }
            }
        }
    }
    let mut notes = Vec::new();
    if other_transition {
        notes.push("Weitere Folienübergänge (unterstützt: Überblenden, Schieben, Aufdecken, Auflösen)".to_string());
    }
    if other_anim {
        notes.push("Weitere Animationseffekte (unterstützt: Einblenden, Erscheinen, Einfliegen, Ausblenden, Verschwinden)".to_string());
    }
    notes
}

/// Hinweise auf Folieninhalte, die der Import nicht übernimmt.
pub fn import_hints(data: &[u8]) -> Vec<String> {
    let Ok(zip) = Zip::open(data) else { return Vec::new() };
    unsupported_notes(&zip)
}

/// Hinweise für den Export: Inhalte, die beim Import nicht übernommen wurden
/// und deshalb in der exportierten Datei fehlen.
pub fn export_notes(pres: &Presentation) -> Vec<String> {
    pres.export_notes.clone()
}

pub fn import_pptx(data: &[u8], name: &str) -> Result<Presentation, String> {
    let zip = Zip::open(data)?;
    let Some(xml) = zip.read_text("ppt/presentation.xml")? else {
        return Err(MSG_NO_PRES.to_string());
    };
    let root = ooxml::parse_xml(&xml)?;
    let rels = ooxml::read_rels(&zip, "ppt/presentation.xml");
    let theme = ooxml::Theme::load(&zip);
    let mut pres = Presentation::default();
    pres.title = ooxml::core_title(&zip).unwrap_or_else(|| crate::docx::title_from_name(name));
    pres.slides.clear();
    pres.next_id = 1;
    pres.transition = "none".to_string();
    pres.export_notes = unsupported_notes(&zip);
    if let Some(sz) = root.child("sldSz") {
        let w = sz.attr_f("cx") / EMU_PER_PX;
        let h = sz.attr_f("cy") / EMU_PER_PX;
        if (200.0..=4000.0).contains(&w) && (200.0..=4000.0).contains(&h) && sz.attr("cx").is_some() {
            pres.width = w;
            pres.height = h;
        }
    }
    let master_path = ooxml::rel_of_kind(&rels, "slideMaster").unwrap_or_else(|| "ppt/slideMasters/slideMaster1.xml".to_string());
    let (master, master_slide) = load_master(&zip, &master_path, &theme);
    pres.master = master_slide;
    let Some(list) = root.child("sldIdLst") else {
        return Err("Die Präsentation enthält keine Folien.".to_string());
    };
    for sid in list.kids_named("sldId") {
        let Some(rid) = sid.attr("id").or_else(|| sid.attrs.iter().find(|(k, _)| k == "id").map(|(_, v)| v.as_str())) else { continue };
        // r:id wird beim Parsen zu "id"; die Attribute enthalten sowohl "id" (sldId) als auch "id" (r:id) –
        // deshalb hier über die Reihenfolge: nimm das Ziel, das auf eine Folie zeigt.
        let _ = rid;
        let mut target: Option<String> = None;
        for (_, v) in &sid.attrs {
            if let Some(t) = ooxml::rel_target(&rels, v) {
                if t.starts_with("ppt/slides/") {
                    target = Some(t);
                    break;
                }
            }
        }
        let Some(target) = target else { continue };
        let Some(sxml) = zip.read_text(&target)? else { continue };
        let sroot = ooxml::parse_xml(&sxml)?;
        // Übergang: der erste unterstützte Übergang einer Folie gilt für die
        // Präsentation; nicht unterstützte meldet unsupported_notes().
        if pres.transition == "none" {
            if let Some(t) = sroot.child("transition") {
                for e in t.elems() {
                    if e.name == "sndAc" {
                        continue;
                    }
                    if let Some(id) = map_transition(&e.name, e.attr("dir")) {
                        pres.transition = id.to_string();
                        break;
                    }
                }
            }
        }
        let srels = ooxml::read_rels(&zip, &target);
        let mut slide = Slide { id: 0, notes: String::new(), background: None, objects: Vec::new(), animations: Vec::new() };
        if let Some(csld) = sroot.child("cSld") {
            if let Some(bg) = csld.child("bg") {
                slide.background = bg.child("bgPr").and_then(|b| solid_fill_color(b, &theme));
            }
            let mut ids: HashMap<String, u32> = HashMap::new();
            if let Some(tree) = csld.child("spTree") {
                let mut objects = Vec::new();
                {
                    let mut ctx = SlideCtx { zip: &zip, rels: &srels, master: &master, theme: &theme, out: &mut pres, ids: &mut ids };
                    convert_tree(tree, &mut ctx, None, &mut objects);
                }
                slide.objects = objects;
            }
            let _ = &ids;
            parse_timing(&sroot, &mut slide, &ids);
        }
        if let Some(notes_path) = ooxml::rel_of_kind(&srels, "notesSlide") {
            if let Ok(Some(nxml)) = zip.read_text(&notes_path) {
                if let Ok(nroot) = ooxml::parse_xml(&nxml) {
                    slide.notes = notes_text(&nroot);
                }
            }
        }
        let id = pres.next_id.max(1);
        pres.next_id = id + 1;
        slide.id = id;
        pres.slides.push(slide);
    }
    if pres.slides.is_empty() {
        return Err("Die Präsentation enthält keine lesbaren Folien.".to_string());
    }
    pres.sanitize_loaded();
    Ok(pres)
}

// ---------------------------------------------------------------------------
// Export: Slides-Präsentation -> .pptx
// ---------------------------------------------------------------------------

const XML_HEAD: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n";
const NS_A: &str = "http://schemas.openxmlformats.org/drawingml/2006/main";
const NS_R: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const NS_P: &str = "http://schemas.openxmlformats.org/presentationml/2006/main";
const K_SLIDE: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/slide";
const K_SLIDE_LAYOUT: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideLayout";
const K_SLIDE_MASTER: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideMaster";
const K_NOTES_SLIDE: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/notesSlide";
const K_NOTES_MASTER: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/notesMaster";
const K_IMAGE: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/image";
const K_THEME: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/theme";
const K_PRES_PROPS: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/presProps";
const K_VIEW_PROPS: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/viewProps";
const K_TABLE_STYLES: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/tableStyles";
const K_OFFICE_DOC: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument";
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

fn emu(v: f32) -> i64 {
    (v as f64 * EMU_PER_PX as f64).round() as i64
}

fn pct_sz(px: f32) -> i64 {
    ((px as f64 * 0.75 * 100.0).round() as i64).max(100)
}

fn hex6(c: &str) -> Option<String> {
    let v = c.trim().trim_start_matches('#');
    if v.len() == 6 && v.chars().all(|ch| ch.is_ascii_hexdigit()) {
        Some(v.to_ascii_uppercase())
    } else {
        None
    }
}

fn grp_xml() -> String {
    "<p:nvGrpSpPr><p:cNvPr id=\"1\" name=\"\"/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr><a:xfrm><a:off x=\"0\" y=\"0\"/><a:ext cx=\"0\" cy=\"0\"/><a:chOff x=\"0\" y=\"0\"/><a:chExt cx=\"0\" cy=\"0\"/></a:xfrm></p:grpSpPr>".to_string()
}

fn xfrm_xml(o: &SlideObject) -> String {
    format!(
        "<a:xfrm><a:off x=\"{}\" y=\"{}\"/><a:ext cx=\"{}\" cy=\"{}\"/></a:xfrm>",
        emu(o.x),
        emu(o.y),
        emu(o.w).max(1),
        emu(o.h).max(1)
    )
}

fn solid_or_none(color: Option<&str>) -> String {
    match color.and_then(hex6) {
        Some(h) => format!("<a:solidFill><a:srgbClr val=\"{h}\"/></a:solidFill>"),
        None => "<a:noFill/>".to_string(),
    }
}

fn ln_xml(color: Option<&str>, width_px: f32) -> String {
    match color.and_then(hex6) {
        Some(h) => format!(
            "<a:ln w=\"{}\"><a:solidFill><a:srgbClr val=\"{h}\"/></a:solidFill></a:ln>",
            emu(width_px).clamp(3175, 190500)
        ),
        None => "<a:ln><a:noFill/></a:ln>".to_string(),
    }
}

fn text_body_xml(text: &str, font: &str, size: f32, color: &str, bold: bool, italic: bool, underline: bool, align: Align, valign: VAlign, bullet: bool) -> String {
    let anchor = match valign {
        VAlign::Top => "t",
        VAlign::Middle => "ctr",
        VAlign::Bottom => "b",
    };
    let mut s = format!("<p:txBody><a:bodyPr wrap=\"square\" lIns=\"91440\" tIns=\"45720\" rIns=\"91440\" bIns=\"45720\" anchor=\"{anchor}\"/><a:lstStyle/>");
    let sz = pct_sz(size);
    let col = hex6(color).unwrap_or_else(|| "000000".to_string());
    let face = ooxml::xesc(font);
    let mut attrs = String::from(" lang=\"de-DE\"");
    attrs.push_str(&format!(" sz=\"{sz}\""));
    if bold {
        attrs.push_str(" b=\"1\"");
    }
    if italic {
        attrs.push_str(" i=\"1\"");
    }
    if underline {
        attrs.push_str(" u=\"sng\"");
    }
    let rpr = format!("<a:rPr{attrs}><a:solidFill><a:srgbClr val=\"{col}\"/></a:solidFill><a:latin typeface=\"{face}\"/></a:rPr>");
    let algn = match align {
        Align::Center => Some("ctr"),
        Align::Right => Some("r"),
        Align::Justify => Some("just"),
        Align::Left => None,
    };
    let mut ppr_attrs = String::new();
    if let Some(a) = algn {
        ppr_attrs.push_str(&format!(" algn=\"{a}\""));
    }
    if bullet {
        ppr_attrs.push_str(" marL=\"228600\" indent=\"-228600\"");
    }
    let ppr = if ppr_attrs.is_empty() {
        String::new()
    } else if bullet {
        format!("<a:pPr{ppr_attrs}><a:buFont typeface=\"Arial\"/><a:buChar char=\"•\"/></a:pPr>")
    } else {
        format!("<a:pPr{ppr_attrs}/>")
    };
    let lines: Vec<&str> = text.split('\n').collect();
    for line in lines {
        if line.is_empty() {
            s.push_str(&format!("<a:p><a:endParaRPr lang=\"de-DE\" sz=\"{sz}\"/></a:p>"));
        } else {
            s.push_str(&format!("<a:p>{ppr}<a:r>{rpr}<a:t>{}</a:t></a:r></a:p>", ooxml::xesc(line)));
        }
    }
    s.push_str("</p:txBody>");
    s
}

fn shape_xml(o: &SlideObject, id: u32) -> String {
    let prst = match &o.kind {
        ShapeKind::Rect { radius } => {
            if *radius > 0.0 {
                "roundRect"
            } else {
                "rect"
            }
        }
        ShapeKind::Ellipse => "ellipse",
        ShapeKind::Triangle => "triangle",
        ShapeKind::Arrow => "rightArrow",
        ShapeKind::Line => "line",
        _ => return String::new(),
    };
    format!(
        "<p:sp><p:nvSpPr><p:cNvPr id=\"{id}\" name=\"Form {id}\"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr>{}<a:prstGeom prst=\"{prst}\"><a:avLst/></a:prstGeom>{}{}</p:spPr></p:sp>",
        xfrm_xml(o),
        solid_or_none(o.fill.as_deref()),
        ln_xml(o.line.as_deref(), o.line_width)
    )
}

fn text_sp_xml(o: &SlideObject, id: u32) -> String {
    let ShapeKind::Text { text, font, size, color, bold, italic, underline, align, valign, bullet, role_is_title, role_is_body, .. } = &o.kind else {
        return String::new();
    };
    let nv = if *role_is_title {
        format!("<p:nvSpPr><p:cNvPr id=\"{id}\" name=\"Titel {id}\"/><p:cNvSpPr><a:spLocks noGrp=\"1\"/></p:cNvSpPr><p:nvPr><p:ph type=\"title\"/></p:nvPr></p:nvSpPr>")
    } else if *role_is_body {
        format!("<p:nvSpPr><p:cNvPr id=\"{id}\" name=\"Text {id}\"/><p:cNvSpPr><a:spLocks noGrp=\"1\"/></p:cNvSpPr><p:nvPr><p:ph type=\"body\" idx=\"1\"/></p:nvPr></p:nvSpPr>")
    } else {
        format!("<p:nvSpPr><p:cNvPr id=\"{id}\" name=\"Textfeld {id}\"/><p:cNvSpPr txBox=\"1\"/><p:nvPr/></p:nvSpPr>")
    };
    let fill = solid_or_none(o.fill.as_deref());
    let line = match &o.line {
        Some(c) => ln_xml(Some(c), o.line_width),
        None => "<a:ln><a:noFill/></a:ln>".to_string(),
    };
    let body = text_body_xml(text, font, *size, color, *bold, *italic, *underline, *align, *valign, *bullet);
    format!("<p:sp>{nv}<p:spPr>{}<a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom>{fill}{line}</p:spPr>{body}</p:sp>", xfrm_xml(o))
}

fn pic_xml(o: &SlideObject, id: u32, rid: &str) -> String {
    let ln = match &o.line {
        Some(c) => ln_xml(Some(c), o.line_width),
        None => String::new(),
    };
    format!(
        "<p:pic><p:nvPicPr><p:cNvPr id=\"{id}\" name=\"Bild {id}\"/><p:cNvPicPr><a:picLocks noChangeAspect=\"1\"/></p:cNvPicPr><p:nvPr/></p:nvPicPr><p:blipFill><a:blip r:embed=\"{rid}\"/><a:stretch><a:fillRect/></a:stretch></p:blipFill><p:spPr>{}<a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom>{ln}</p:spPr></p:pic>",
        xfrm_xml(o)
    )
}

struct Media {
    /// (Endung, Bytes)
    items: Vec<(String, Vec<u8>)>,
    map: HashMap<String, usize>,
}

impl Media {
    fn new() -> Self {
        Self { items: Vec::new(), map: HashMap::new() }
    }
    fn add(&mut self, src: &str, rels: &mut Rels) -> Option<String> {
        let (mime, bytes) = ooxml::decode_data_url(src)?;
        let ext = ooxml::ext_for_mime(&mime).to_string();
        let idx = match self.map.get(src) {
            Some(i) => *i,
            None => {
                let i = self.items.len();
                self.items.push((ext.clone(), bytes));
                self.map.insert(src.to_string(), i);
                i
            }
        };
        let (ext, _) = &self.items[idx];
        Some(rels.add(K_IMAGE, &format!("../media/image{}.{ext}", idx + 1)))
    }
}

fn slide_xml(slide: &Slide, pres: &Presentation, rels: &mut Rels, media: &mut Media, notes_rid: Option<&str>) -> String {
    let mut bg = String::new();
    if let Some(c) = slide.background.as_deref().and_then(hex6) {
        bg = format!("<p:bg><p:bgPr><a:solidFill><a:srgbClr val=\"{c}\"/></a:solidFill><a:effectLst/></p:bgPr></p:bg>");
    }
    let mut objs = String::new();
    let mut xids: HashMap<u32, u32> = HashMap::new();
    let mut next = 2u32; // 1 gehört der Gruppenform
    for o in &slide.objects {
        let id = next;
        next += 1;
        xids.insert(o.id, id);
        let xml = match &o.kind {
            ShapeKind::Text { .. } => text_sp_xml(o, id),
            ShapeKind::Picture { src } => match media.add(src, rels) {
                Some(rid) => pic_xml(o, id, &rid),
                None => String::new(),
            },
            _ => shape_xml(o, id),
        };
        objs.push_str(&xml);
    }
    // Der Notizen-Verweis muss als Beziehung existieren, auch wenn er im
    // Folien-XML nicht steht; deshalb hier nur die Beziehung anlegen.
    let _ = notes_rid;
    let transition = transition_xml(&pres.transition);
    let transition = transition.as_str();
    let timing = timing_xml(slide, &xids);
    format!(
        "{XML_HEAD}<p:sld xmlns:a=\"{NS_A}\" xmlns:r=\"{NS_R}\" xmlns:p=\"{NS_P}\"><p:cSld>{bg}<p:spTree>{}{objs}</p:spTree></p:cSld><p:clrMapOvr><a:masterClrMapping/></p:clrMapOvr>{transition}{timing}</p:sld>",
        grp_xml()
    )
}

/// Schreibt die Animationen einer Folie als `<p:timing>`: jede Animation mit
/// Auslöser „Klick“ beginnt eine eigene Klick-Gruppe, „Mit vorheriger“ und
/// „Danach“ laufen in derselben Gruppe.
fn timing_xml(slide: &Slide, xids: &HashMap<u32, u32>) -> String {
    if slide.animations.is_empty() {
        return String::new();
    }
    let mut groups: Vec<Vec<&crate::slides::Animation>> = Vec::new();
    for a in &slide.animations {
        if groups.is_empty() || a.trigger == "click" {
            groups.push(vec![a]);
        } else if let Some(g) = groups.last_mut() {
            g.push(a);
        }
    }
    let mut id = 3i64;
    let mut next_id = || {
        let v = id;
        id += 1;
        v
    };
    let root_id = next_id();
    let seq_id = next_id();
    let mut groups_xml = String::new();
    for g in groups {
        let gid = next_id();
        let mut fx = String::new();
        for (gi, a) in g.iter().enumerate() {
            let Some(&spid) = xids.get(&a.object) else { continue };
            let eid = next_id();
            let sid = next_id();
            let aid = next_id();
            let dur = a.duration.clamp(100, 5000);
            let node = match a.trigger.as_str() {
                "with" => "withEffect",
                "after" => "afterEffect",
                _ => "clickEffect",
            };
            let delay = a.delay.min(10_000);
            let (class, preset, subtype, set_to, filter) = match a.effect.as_str() {
                "fade-in" => ("entr", 10, 0, "visible", Some("fade")),
                "fly-left" => ("entr", 2, 8, "visible", Some("slide(fromLeft)")),
                "fly-right" => ("entr", 2, 2, "visible", Some("slide(fromRight)")),
                "fly-down" => ("entr", 2, 1, "visible", Some("slide(fromTop)")),
                "fly-up" => ("entr", 2, 4, "visible", Some("slide(fromBottom)")),
                "fade-out" => ("exit", 10, 0, "hidden", Some("fade")),
                "disappear" => ("exit", 1, 0, "hidden", None),
                _ => ("entr", 1, 0, "visible", Some("fade")),
            };
            let anim = match filter {
                Some(f) => format!(
                    "<p:animEffect transition=\"{}\"><p:cBhvr><p:cTn id=\"{aid}\" dur=\"{dur}\"/><p:tgtEl><p:spTgt spid=\"{spid}\"/></p:tgtEl></p:cBhvr></p:animEffect>",
                    if class == "exit" { "out" } else { "in" }
                ),
                None => String::new(),
            };
            fx.push_str(&format!(
                "<p:par><p:cTn id=\"{eid}\" presetID=\"{preset}\" presetClass=\"{class}\" presetSubtype=\"{subtype}\" fill=\"hold\" grpId=\"0\" nodeType=\"{node}\"><p:stCondLst><p:cond delay=\"{delay}\"/></p:stCondLst><p:childTnLst><p:set><p:cBhvr><p:cTn id=\"{sid}\" dur=\"1\" fill=\"hold\"><p:stCondLst><p:cond delay=\"0\"/></p:stCondLst></p:cTn><p:tgtEl><p:spTgt spid=\"{spid}\"/></p:tgtEl><p:attrNameLst><p:attrName>style.visibility</p:attrName></p:attrNameLst></p:cBhvr><p:to><p:strVal val=\"{set_to}\"/></p:to></p:set>{anim}</p:childTnLst></p:cTn></p:par>"
            ));
        }
        if fx.is_empty() {
            continue;
        }
        let delay = if g.first().map(|a| a.trigger.as_str()) == Some("after") { "0" } else { "indefinite" };
        groups_xml.push_str(&format!(
            "<p:par><p:cTn id=\"{gid}\" fill=\"hold\"><p:stCondLst><p:cond delay=\"{delay}\"/></p:stCondLst><p:childTnLst>{fx}</p:childTnLst></p:cTn></p:par>"
        ));
    }
    if groups_xml.is_empty() {
        return String::new();
    }
    format!(
        "<p:timing><p:tnLst><p:par><p:cTn id=\"{root_id}\" dur=\"indefinite\" restart=\"never\" nodeType=\"tmRoot\"><p:childTnLst><p:seq concurrent=\"1\" nextAc=\"seek\"><p:cTn id=\"{seq_id}\" dur=\"indefinite\" nodeType=\"mainSeq\"><p:childTnLst>{groups_xml}</p:childTnLst></p:cTn><p:prevCondLst><p:cond evt=\"onPrev\" delay=\"0\"><p:tgtEl><p:sldTgt/></p:tgtEl></p:cond></p:prevCondLst><p:nextCondLst><p:cond evt=\"onNext\" delay=\"0\"><p:tgtEl><p:sldTgt/></p:tgtEl></p:cond></p:nextCondLst></p:seq></p:childTnLst></p:cTn></p:par></p:tnLst></p:timing>"
    )
}

fn notes_xml(notes: &str) -> String {
    let mut ps = String::new();
    for line in notes.split('\n') {
        if line.is_empty() {
            ps.push_str("<a:p><a:endParaRPr lang=\"de-DE\"/></a:p>");
        } else {
            ps.push_str(&format!("<a:p><a:r><a:rPr lang=\"de-DE\"/><a:t>{}</a:t></a:r></a:p>", ooxml::xesc(line)));
        }
    }
    format!(
        "{XML_HEAD}<p:notes xmlns:a=\"{NS_A}\" xmlns:r=\"{NS_R}\" xmlns:p=\"{NS_P}\"><p:cSld><p:spTree>{}<p:sp><p:nvSpPr><p:cNvPr id=\"2\" name=\"Notiztext\"/><p:cNvSpPr/><p:nvPr><p:ph type=\"body\" idx=\"1\"/></p:nvPr></p:nvSpPr><p:spPr/><p:txBody><a:bodyPr/><a:lstStyle/>{ps}</p:txBody></p:sp></p:spTree></p:cSld><p:clrMapOvr><a:masterClrMapping/></p:clrMapOvr></p:notes>",
        grp_xml()
    )
}

fn slide_layout_xml() -> String {
    format!(
        "{XML_HEAD}<p:sldLayout xmlns:a=\"{NS_A}\" xmlns:r=\"{NS_R}\" xmlns:p=\"{NS_P}\" type=\"blank\" preserve=\"1\"><p:cSld name=\"Leer\"><p:spTree>{}</p:spTree></p:cSld><p:clrMapOvr><a:masterClrMapping/></p:clrMapOvr></p:sldLayout>",
        grp_xml()
    )
}

fn master_def_rpr(font: &Option<String>, color: &Option<String>, sz: &str) -> String {
    let mut inner = String::new();
    if let Some(c) = color.as_deref().and_then(hex6) {
        inner.push_str(&format!("<a:solidFill><a:srgbClr val=\"{c}\"/></a:solidFill>"));
    }
    if let Some(f) = font.as_deref() {
        inner.push_str(&format!("<a:latin typeface=\"{}\"/>", ooxml::xesc(f)));
    }
    if inner.is_empty() {
        format!("<a:defRPr sz=\"{sz}\"/>")
    } else {
        format!("<a:defRPr sz=\"{sz}\">{inner}</a:defRPr>")
    }
}

fn slide_master_xml(pres: &Presentation, rels: &mut Rels, media: &mut Media) -> String {
    let m = &pres.master;
    let bg = match m.bg_color.as_deref().and_then(hex6) {
        Some(c) => format!("<p:bg><p:bgPr><a:solidFill><a:srgbClr val=\"{c}\"/></a:solidFill><a:effectLst/></p:bgPr></p:bg>"),
        None => "<p:bg><p:bgRef idx=\"1001\"><a:schemeClr val=\"bg1\"/></p:bgRef></p:bg>".to_string(),
    };
    // Hintergrundbild als bildschirmfüllendes Bild in der Master-Formliste.
    let img_pic = match m.bg_image.as_deref().and_then(|img| media.add(img, rels)) {
        Some(rid) => format!(
            "<p:pic><p:nvPicPr><p:cNvPr id=\"4\" name=\"Masterhintergrund\"/><p:cNvPicPr><a:picLocks noChangeAspect=\"1\"/></p:cNvPicPr><p:nvPr/></p:nvPicPr><p:blipFill><a:blip r:embed=\"{rid}\"/><a:stretch><a:fillRect/></a:stretch></p:blipFill><p:spPr><a:xfrm><a:off x=\"0\" y=\"0\"/><a:ext cx=\"{w}\" cy=\"{h}\"/></a:xfrm><a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom></p:spPr></p:pic>",
            w = emu(pres.width).max(1),
            h = emu(pres.height).max(1)
        ),
        None => String::new(),
    };
    let ph_xml = |id: u32, name: &str, ph: &str, r: [f32; 4]| -> String {
        format!(
            "<p:sp><p:nvSpPr><p:cNvPr id=\"{id}\" name=\"{name}\"/><p:cNvSpPr><a:spLocks noGrp=\"1\"/></p:cNvSpPr><p:nvPr>{ph}</p:nvPr></p:nvSpPr><p:spPr><a:xfrm><a:off x=\"{}\" y=\"{}\"/><a:ext cx=\"{}\" cy=\"{}\"/></a:xfrm><a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom></p:spPr></p:sp>",
            emu(r[0]),
            emu(r[1]),
            emu(r[2]).max(1),
            emu(r[3]).max(1)
        )
    };
    let mut phs = String::new();
    if let Some(r) = m.title_rect {
        phs.push_str(&ph_xml(2, "Titelplatzhalter", "<p:ph type=\"title\"/>", r));
    }
    if let Some(r) = m.body_rect {
        phs.push_str(&ph_xml(3, "Inhaltsplatzhalter", "<p:ph type=\"body\" idx=\"1\"/>", r));
    }
    format!(
        "{XML_HEAD}<p:sldMaster xmlns:a=\"{NS_A}\" xmlns:r=\"{NS_R}\" xmlns:p=\"{NS_P}\"><p:cSld>{bg}<p:spTree>{grp}{img_pic}{phs}</p:spTree></p:cSld><p:clrMap bg1=\"lt1\" tx1=\"dk1\" bg2=\"lt2\" tx2=\"dk2\" accent1=\"accent1\" accent2=\"accent2\" accent3=\"accent3\" accent4=\"accent4\" accent5=\"accent5\" accent6=\"accent6\" hlink=\"hlink\" folHlink=\"folHlink\"/><p:sldLayoutIdLst><p:sldLayoutId id=\"2147483649\" r:id=\"rId1\"/></p:sldLayoutIdLst><p:txStyles><p:titleStyle><a:lvl1pPr algn=\"l\">{title}</a:lvl1pPr></p:titleStyle><p:bodyStyle><a:lvl1pPr>{body}</a:lvl1pPr></p:bodyStyle><p:otherStyle><a:lvl1pPr><a:defRPr sz=\"1800\"/></a:lvl1pPr></p:otherStyle></p:txStyles></p:sldMaster>",
        grp = grp_xml(),
        img_pic = img_pic,
        phs = phs,
        title = master_def_rpr(&m.title_font, &m.title_color, "4400"),
        body = master_def_rpr(&m.body_font, &m.body_color, "2800"),
    )
}

fn notes_master_xml() -> String {
    format!(
        "{XML_HEAD}<p:notesMaster xmlns:a=\"{NS_A}\" xmlns:r=\"{NS_R}\" xmlns:p=\"{NS_P}\"><p:cSld><p:spTree>{}</p:spTree></p:cSld><p:clrMap bg1=\"lt1\" tx1=\"dk1\" bg2=\"lt2\" tx2=\"dk2\" accent1=\"accent1\" accent2=\"accent2\" accent3=\"accent3\" accent4=\"accent4\" accent5=\"accent5\" accent6=\"accent6\" hlink=\"hlink\" folHlink=\"folHlink\"/><p:notesStyle><a:lvl1pPr marL=\"0\" algn=\"l\"><a:defRPr sz=\"1200\"/></a:lvl1pPr></p:notesStyle></p:notesMaster>",
        grp_xml()
    )
}

/// Schreibt eine Präsentation als .pptx: Folien in Reihenfolge, Textrahmen mit
/// Position, Größe und Schrift, Bilder, einfache Formen, Notizen, Folienformat
/// und den Übergang („Einblenden“ = fade). Nicht geschrieben werden
/// Animationen (die das Modell kennt, für die es aber keinen Export gibt) und
/// Designfarben – Farben werden als feste RGB-Werte übernommen.
pub fn export_pptx(pres: &Presentation) -> Vec<u8> {
    let width_emu = emu(pres.width).max(914400);
    let height_emu = emu(pres.height).max(914400);

    // Beziehungen der Präsentation: Master, Folien, ggf. Notizenmaster, Eigenschaften.
    let mut prels = Rels::new();
    let master_rid = prels.add(K_SLIDE_MASTER, "slideMasters/slideMaster1.xml");
    // Folien: immer mindestens eine (eine Präsentation ohne Folie ist in
    // anderen Programmen nicht gültig).
    let blank: Slide;
    let slides: Vec<&Slide> = if pres.slides.is_empty() {
        blank = Slide { id: 1, notes: String::new(), background: None, objects: Vec::new(), animations: Vec::new() };
        vec![&blank]
    } else {
        pres.slides.iter().collect()
    };
    let slide_rids: Vec<String> = (0..slides.len()).map(|i| prels.add(K_SLIDE, &format!("slides/slide{}.xml", i + 1))).collect();
    let has_notes = slides.iter().any(|s| !s.notes.trim().is_empty());
    let notes_master_rid = if has_notes { Some(prels.add(K_NOTES_MASTER, "notesMasters/notesMaster1.xml")) } else { None };
    prels.add(K_PRES_PROPS, "presProps.xml");
    prels.add(K_VIEW_PROPS, "viewProps.xml");
    prels.add(K_THEME, "theme/theme1.xml");
    prels.add(K_TABLE_STYLES, "tableStyles.xml");

    let mut pres_xml = format!("{XML_HEAD}<p:presentation xmlns:a=\"{NS_A}\" xmlns:r=\"{NS_R}\" xmlns:p=\"{NS_P}\" saveSubsetFonts=\"1\"><p:sldMasterIdLst><p:sldMasterId id=\"2147483648\" r:id=\"{master_rid}\"/></p:sldMasterIdLst>");
    if let Some(rid) = &notes_master_rid {
        pres_xml.push_str(&format!("<p:notesMasterIdLst><p:notesMasterId r:id=\"{rid}\"/></p:notesMasterIdLst>"));
    }
    pres_xml.push_str("<p:sldIdLst>");
    for (i, rid) in slide_rids.iter().enumerate() {
        pres_xml.push_str(&format!("<p:sldId id=\"{}\" r:id=\"{rid}\"/>", 256 + i));
    }
    pres_xml.push_str(&format!("</p:sldIdLst><p:sldSz cx=\"{width_emu}\" cy=\"{height_emu}\"/><p:notesSz cx=\"{height_emu}\" cy=\"{width_emu}\"/></p:presentation>"));

    let mut media = Media::new();
    let mut slide_parts: Vec<(String, String)> = Vec::new(); // (xml, rels)
    let mut notes_parts: Vec<(String, String, usize)> = Vec::new(); // (xml, rels, slide index)
    for (i, s) in slides.iter().enumerate() {
        let mut rels = Rels::new();
        rels.add(K_SLIDE_LAYOUT, "../slideLayouts/slideLayout1.xml");
        let has_n = !s.notes.trim().is_empty();
        let notes_no = notes_parts.len() + 1;
        let notes_rid = if has_n { Some(rels.add(K_NOTES_SLIDE, &format!("../notesSlides/notesSlide{notes_no}.xml"))) } else { None };
        let xml = slide_xml(s, pres, &mut rels, &mut media, notes_rid.as_deref());
        if let Some(_) = notes_rid {
            let mut nrels = Rels::new();
            nrels.add(K_SLIDE, &format!("../slides/slide{}.xml", i + 1));
            nrels.add(K_NOTES_MASTER, "../notesMasters/notesMaster1.xml");
            notes_parts.push((notes_xml(s.notes.trim_end()), nrels.xml(), i));
        }
        slide_parts.push((xml, rels.xml()));
    }

    let mut overrides = String::new();
    for i in 0..slide_parts.len() {
        overrides.push_str(&format!(
            "<Override PartName=\"/ppt/slides/slide{}.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.presentationml.slide+xml\"/>",
            i + 1
        ));
    }
    for i in 0..notes_parts.len() {
        overrides.push_str(&format!(
            "<Override PartName=\"/ppt/notesSlides/notesSlide{}.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.presentationml.notesSlide+xml\"/>",
            i + 1
        ));
    }
    let mut notes_master_ct = String::new();
    if has_notes {
        notes_master_ct = "<Override PartName=\"/ppt/notesMasters/notesMaster1.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.presentationml.notesMaster+xml\"/>".to_string();
    }
    let content_types = format!(
        r#"{XML_HEAD}<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Default Extension="png" ContentType="image/png"/><Default Extension="jpeg" ContentType="image/jpeg"/><Default Extension="jpg" ContentType="image/jpeg"/><Default Extension="gif" ContentType="image/gif"/><Default Extension="bmp" ContentType="image/bmp"/><Default Extension="webp" ContentType="image/webp"/><Override PartName="/ppt/presentation.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.presentation.main+xml"/><Override PartName="/ppt/slideMasters/slideMaster1.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.slideMaster+xml"/><Override PartName="/ppt/slideLayouts/slideLayout1.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.slideLayout+xml"/>{overrides}{notes_master_ct}<Override PartName="/ppt/theme/theme1.xml" ContentType="application/vnd.openxmlformats-officedocument.theme+xml"/><Override PartName="/ppt/presProps.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.presProps+xml"/><Override PartName="/ppt/viewProps.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.viewProps+xml"/><Override PartName="/ppt/tableStyles.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.tableStyles+xml"/><Override PartName="/docProps/core.xml" ContentType="application/vnd.openxmlformats-package.core-properties+xml"/><Override PartName="/docProps/app.xml" ContentType="application/vnd.openxmlformats-officedocument.extended-properties+xml"/></Types>"#
    );
    let root_rels = format!(
        r#"{XML_HEAD}<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="{K_OFFICE_DOC}" Target="ppt/presentation.xml"/><Relationship Id="rId2" Type="{K_CORE}" Target="docProps/core.xml"/><Relationship Id="rId3" Type="{K_APP}" Target="docProps/app.xml"/></Relationships>"#
    );
    let mut master_rels = Rels::new();
    master_rels.add(K_SLIDE_LAYOUT, "../slideLayouts/slideLayout1.xml");
    master_rels.add(K_THEME, "../theme/theme1.xml");
    let mut layout_rels = Rels::new();
    layout_rels.add(K_SLIDE_MASTER, "../slideMasters/slideMaster1.xml");
    let mut notes_master_rels = Rels::new();
    notes_master_rels.add(K_THEME, "../theme/theme1.xml");
    let pres_props = format!("{XML_HEAD}<p:presentationPr xmlns:a=\"{NS_A}\" xmlns:r=\"{NS_R}\" xmlns:p=\"{NS_P}\"/>");
    let view_props = format!("{XML_HEAD}<p:viewPr xmlns:a=\"{NS_A}\" xmlns:r=\"{NS_R}\" xmlns:p=\"{NS_P}\"><p:normalViewPr><p:restoredLeft sz=\"15620\"/><p:restoredTop sz=\"94660\"/></p:normalViewPr><p:gridSpacing cx=\"76200\" cy=\"76200\"/></p:viewPr>");
    let table_styles = format!("{XML_HEAD}<a:tblStyleLst xmlns:a=\"{NS_A}\" def=\"{{5C22544A-7EE6-4342-B048-85BDC9FD1C3A}}\"/>");

    let master_xml = slide_master_xml(pres, &mut master_rels, &mut media);
    let mut zip = ooxml::ZipWriter::new();
    zip.add_text("[Content_Types].xml", &content_types);
    zip.add_text("_rels/.rels", &root_rels);
    zip.add_text("docProps/core.xml", &ooxml::core_xml(&pres.title));
    zip.add_text("docProps/app.xml", &ooxml::app_xml());
    zip.add_text("ppt/presentation.xml", &pres_xml);
    zip.add_text("ppt/_rels/presentation.xml.rels", &prels.xml());
    zip.add_text("ppt/slideMasters/slideMaster1.xml", &master_xml);
    zip.add_text("ppt/slideMasters/_rels/slideMaster1.xml.rels", &master_rels.xml());
    zip.add_text("ppt/slideLayouts/slideLayout1.xml", &slide_layout_xml());
    zip.add_text("ppt/slideLayouts/_rels/slideLayout1.xml.rels", &layout_rels.xml());
    zip.add_text("ppt/theme/theme1.xml", &ooxml::theme_xml());
    zip.add_text("ppt/presProps.xml", &pres_props);
    zip.add_text("ppt/viewProps.xml", &view_props);
    zip.add_text("ppt/tableStyles.xml", &table_styles);
    if has_notes {
        zip.add_text("ppt/notesMasters/notesMaster1.xml", &notes_master_xml());
        zip.add_text("ppt/notesMasters/_rels/notesMaster1.xml.rels", &notes_master_rels.xml());
    }
    for (i, (xml, rels)) in slide_parts.iter().enumerate() {
        zip.add_text(&format!("ppt/slides/slide{}.xml", i + 1), xml);
        zip.add_text(&format!("ppt/slides/_rels/slide{}.xml.rels", i + 1), rels);
    }
    for (i, (xml, rels, _)) in notes_parts.iter().enumerate() {
        zip.add_text(&format!("ppt/notesSlides/notesSlide{}.xml", i + 1), xml);
        zip.add_text(&format!("ppt/notesSlides/_rels/notesSlide{}.xml.rels", i + 1), rels);
    }
    for (i, (ext, bytes)) in media.items.iter().enumerate() {
        zip.add(&format!("ppt/media/image{}.{ext}", i + 1), bytes);
    }
    zip.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    const BASIS: &[u8] = include_bytes!("../../../testdata/import-basis.pptx");

    #[test]
    fn imports_slides_in_order_with_text_placeholders_shapes_picture_and_notes() {
        let pres = import_pptx(BASIS, "import-basis.pptx").unwrap();
        assert_eq!(pres.title, "import-basis");
        assert_eq!(pres.slides.len(), 3);
        // 16:9-Folie 13,333 x 7,5 Zoll -> 1280 x 720 px
        assert!((pres.width - 1280.0).abs() < 2.0, "Breite {}", pres.width);
        assert!((pres.height - 720.0).abs() < 2.0, "Höhe {}", pres.height);
        // Folie 1: Titel + Untertitel
        let s1 = &pres.slides[0];
        let title = s1.objects.iter().find(|o| o.text_role() == crate::slides::TextRole::Title).expect("Titel fehlt");
        assert_eq!(title.text(), "Import-Basis");
        assert!(s1.objects.iter().any(|o| o.text() == "Folien aus einer fremden Datei"));
        // Folie 2: Titel, Text mit 3 Absätzen, Rechteck, Notiz
        let s2 = &pres.slides[1];
        let title2 = s2.objects.iter().find(|o| o.text_role() == crate::slides::TextRole::Title).unwrap();
        assert_eq!(title2.text(), "Erste Folie");
        assert!(matches!(&title2.kind, ShapeKind::Text { size, .. } if (size - 28.0 * PT_TO_PX).abs() < 0.5), "Titelgröße");
        let body = s2.objects.iter().find(|o| o.text().starts_with("Erster Punkt")).expect("Textrahmen fehlt");
        assert_eq!(body.text(), "Erster Punkt\nZweiter Punkt\nDritter Punkt");
        assert!(matches!(body.kind, ShapeKind::Text { size, .. } if (size - 20.0 * PT_TO_PX).abs() < 0.5));
        // Textrahmen hat Größe und Position vom Master übernommen (Body: 48, 168, 864, 475 px)
        assert!((body.x - 48.0).abs() < 1.0 && (body.y - 168.0).abs() < 1.0, "Position {},{}", body.x, body.y);
        assert!((body.w - 864.0).abs() < 1.5 && (body.h - 475.0).abs() < 1.5, "Größe {}x{}", body.w, body.h);
        let rect = s2.objects.iter().find(|o| matches!(o.kind, ShapeKind::Rect { .. })).expect("Rechteck fehlt");
        assert_eq!(rect.fill.as_deref(), Some("#2b579a"));
        assert_eq!(rect.line.as_deref(), Some("#1f3b6b"));
        assert!((rect.x - 10.6 * 96.0).abs() < 1.0 && (rect.y - 0.5 * 96.0).abs() < 1.0);
        assert_eq!(s2.notes, "Notiz zur ersten Folie: ruhig sprechen.");
        assert!(s2.animations.is_empty(), "Animationen werden nicht importiert");
        // Folie 3: freies Textfeld, Ellipse, Pfeil, Bild, Notiz
        let s3 = &pres.slides[2];
        let tb = s3.objects.iter().find(|o| o.text() == "Freies Textfeld").expect("Textfeld fehlt");
        assert!(matches!(tb.kind, ShapeKind::Text { bold: true, .. }));
        assert!((tb.x - 96.0).abs() < 1.0 && (tb.w - 576.0).abs() < 1.0);
        assert!(s3.objects.iter().any(|o| matches!(o.kind, ShapeKind::Ellipse) && o.fill.as_deref() == Some("#dbe5f4")));
        assert!(s3.objects.iter().any(|o| matches!(o.kind, ShapeKind::Arrow) && o.fill.as_deref() == Some("#e8a33d")));
        let pic = s3.objects.iter().find(|o| matches!(o.kind, ShapeKind::Picture { .. })).expect("Bild fehlt");
        if let ShapeKind::Picture { src } = &pic.kind {
            assert!(src.starts_with("data:image/png;base64,"));
        }
        assert!((pic.x - 7.5 * 96.0).abs() < 1.0 && (pic.w - 4.0 * 96.0).abs() < 2.0, "Bild {},{}", pic.x, pic.w);
        assert_eq!(s3.notes, "Dritte Folie mit Bild und Formen.");
        // Speichern und neu laden
        let json = pres.to_json();
        let back = Presentation::from_json(&json).unwrap();
        assert_eq!(back.slides.len(), 3);
        assert_eq!(back.slides[1].notes, s2.notes);
        assert_eq!(back.slides[2].objects.len(), s3.objects.len());
    }

    #[test]
    fn typical_twenty_slides_import() {
        let data = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../testdata/typisch-20-folien.pptx")).unwrap();
        let pres = import_pptx(&data, "typisch-20-folien.pptx").unwrap();
        assert_eq!(pres.slides.len(), 20);
        assert_eq!(pres.slides[0].objects.iter().find(|o| o.text_role() == crate::slides::TextRole::Title).unwrap().text(), "Quartalsbericht Strudel");
        let s4 = &pres.slides[4];
        assert_eq!(s4.objects.iter().find(|o| o.text_role() == crate::slides::TextRole::Title).unwrap().text(), "Folie 4: Thema 4");
        assert!(s4.objects.iter().any(|o| matches!(o.kind, ShapeKind::Rect { .. })));
        assert_eq!(s4.notes, "Notiz zu Folie 4.");
        let body = s4.objects.iter().find(|o| o.text().starts_with("Erster Punkt")).unwrap();
        assert_eq!(body.text().lines().count(), 5);
        // Folie 5 hat zusätzlich ein Bild
        let s5 = &pres.slides[5];
        assert_eq!(s5.objects.iter().find(|o| o.text_role() == crate::slides::TextRole::Title).unwrap().text(), "Folie 5: Thema 5");
        assert!(s5.objects.iter().any(|o| matches!(o.kind, ShapeKind::Picture { .. })));
        assert_eq!(s5.notes, "Notiz zu Folie 5.");
        // Übergänge und Animationen werden nicht importiert
        assert!(pres.slides.iter().all(|s| s.animations.is_empty()));
        assert_eq!(pres.transition, "none");
    }

    #[test]
    fn broken_or_foreign_files_give_clear_german_errors() {
        let broken = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../testdata/kaputt.pptx")).unwrap();
        assert!(import_pptx(&broken, "kaputt.pptx").unwrap_err().contains("beschädigt"));
        let wrong = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../testdata/falsch.pptx")).unwrap();
        assert!(import_pptx(&wrong, "falsch.pptx").is_err());
    }
}


#[cfg(test)]
mod tests_i {
    use super::*;

    fn every_day_file() -> Vec<u8> {
        std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../testdata/alltag-slides.pptx")).unwrap()
    }

    #[test]
    fn transitions_animations_and_theme_colors_import_and_export() {
        let data = every_day_file();
        // Überblenden und Aufdecken werden jetzt unterstützt: keine Hinweise.
        let hints = import_hints(&data);
        assert!(hints.is_empty(), "Hinweise: {:?}", hints);
        let pres = import_pptx(&data, "alltag-slides.pptx").unwrap();
        assert_eq!(pres.slides.len(), 2);
        assert_eq!(pres.transition, "fade");
        // Designfarben: accent1 = #4f81bd, accent2 = #c0504d aus dem Theme der Datei
        let s1 = &pres.slides[0];
        let rect = s1.objects.iter().find(|o| matches!(o.kind, ShapeKind::Rect { .. })).expect("Rechteck");
        assert_eq!(rect.fill.as_deref(), Some("#4f81bd"));
        assert_eq!(rect.line.as_deref(), Some("#c0504d"));
        let oval = s1.objects.iter().find(|o| matches!(o.kind, ShapeKind::Ellipse)).expect("Ellipse");
        assert_eq!(oval.fill.as_deref(), Some("#c0504d"));
        let title = s1.objects.iter().find(|o| o.text().contains("Designfarben")).expect("Text");
        if let ShapeKind::Text { color, .. } = &title.kind {
            assert_eq!(color, "#4f81bd");
        } else {
            panic!("kein Text");
        }
        // Animationen: Klick 1 (a erscheint, b fliegt mit), Klick 2 (c verschwindet)
        let s2 = &pres.slides[1];
        assert_eq!(s2.animations.len(), 3, "{:?}", s2.animations);
        let a = s2.objects.iter().find(|o| o.text().contains("Klick 1")).expect("Objekt a").id;
        let b = s2.objects.iter().find(|o| o.text().contains("Mit vorheriger")).expect("Objekt b").id;
        let c = s2.objects.iter().find(|o| o.text().contains("Klick 2")).expect("Objekt c").id;
        let got: Vec<(&str, &str, u32, u32)> = s2.animations.iter().map(|x| (x.effect.as_str(), x.trigger.as_str(), x.duration, x.object)).collect();
        assert_eq!(got[0], ("fade-in", "click", 500, a));
        assert_eq!(got[1], ("fly-left", "with", 700, b));
        assert_eq!(got[2].0, "disappear");
        assert_eq!(got[2].1, "click");
        assert_eq!(got[2].3, c);
        // Klick-Schritte: 0 -> 2 (a und b) -> 3 (c) -> zurück 2 -> 0
        assert_eq!(s2.next_step(0), 2);
        assert_eq!(s2.next_step(2), 3);
        assert_eq!(s2.prev_step(3), 2);
        assert_eq!(s2.prev_step(2), 0);

        // Export und erneuter Import: Übergang, Auslöser, Effekte, Dauer und Objekte bleiben gleich
        let out = export_pptx(&pres);
        let back = import_pptx(&out, "export.pptx").unwrap();
        assert_eq!(back.transition, "fade");
        let sb = &back.slides[1];
        assert_eq!(sb.animations.len(), 3);
        for (x, y) in s2.animations.iter().zip(sb.animations.iter()) {
            assert_eq!((x.effect.as_str(), x.trigger.as_str(), x.duration), (y.effect.as_str(), y.trigger.as_str(), y.duration));
            let oa = s2.objects.iter().position(|o| o.id == x.object);
            let ob = sb.objects.iter().position(|o| o.id == y.object);
            assert_eq!(oa, ob);
        }
        let rb = back.slides[0].objects.iter().find(|o| matches!(o.kind, ShapeKind::Rect { .. })).unwrap();
        assert_eq!(rb.fill.as_deref(), Some("#4f81bd"));
        assert!(import_hints(&out).is_empty(), "Export erzeugt keine Hinweise: {:?}", import_hints(&out));
    }
}

#[cfg(test)]
mod tests_j {
    use super::*;

    #[test]
    fn every_transition_roundtrips_and_reports_unsupported_notes() {
        let data = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../testdata/j-slides.pptx")).unwrap();
        assert!(import_hints(&data).is_empty(), "Hinweise: {:?}", import_hints(&data));
        let pres = import_pptx(&data, "j-slides.pptx").unwrap();
        assert_eq!(pres.slides.len(), 3);
        assert_eq!(pres.transition, "push-left");
        assert!(export_notes(&pres).is_empty());
        for (id, _) in crate::slides::TRANSITIONS {
            let mut p = pres.clone();
            p.transition = id.to_string();
            let out = export_pptx(&p);
            let z = ooxml::Zip::open(&out).unwrap();
            let s1 = z.read_text("ppt/slides/slide1.xml").unwrap().unwrap();
            if *id == "none" {
                assert!(!s1.contains("<p:transition"), "none darf kein Übergangselement schreiben");
            } else {
                assert!(s1.contains("<p:transition"), "{id}: Übergangselement fehlt");
            }
            let back = import_pptx(&out, "x.pptx").unwrap();
            assert_eq!(back.transition, *id, "Übergang {id} kommt nicht zurück");
        }
        assert!(export_pptx(&pres).len() > 1000);
    }

    #[test]
    fn export_notes_report_what_was_not_imported() {
        // Nicht übernommene Übergänge/Animationen werden beim Export genannt.
        let data = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../testdata/j-slides.pptx")).unwrap();
        let mut p = import_pptx(&data, "j-slides.pptx").unwrap();
        p.transition = "none".into();
        p.export_notes.push("Weitere Folienübergänge (unterstützt: Überblenden, Schieben, Aufdecken, Auflösen)".into());
        let notes = export_notes(&p);
        assert_eq!(notes.len(), 1);
        assert!(notes[0].contains("Folienübergänge"));
        // Normaler Export: keine Hinweise.
        let p2 = import_pptx(&data, "j-slides.pptx").unwrap();
        assert!(export_notes(&p2).is_empty());
        let back = import_pptx(&export_pptx(&p2), "x.pptx").unwrap();
        assert!(export_notes(&back).is_empty());
    }
}

#[cfg(test)]
mod tests_master {
    use super::*;
    use crate::slides::SlideLayout;

    #[test]
    fn slide_master_roundtrips_through_pptx() {
        let mut p = Presentation::default();
        p.master.bg_color = Some("#eef2ff".into());
        p.master.bg_image = Some("data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==".into());
        p.master.title_font = Some("Georgia".into());
        p.master.title_color = Some("#112233".into());
        p.master.body_font = Some("Verdana".into());
        p.master.body_color = Some("#445566".into());
        p.master.title_rect = Some([100.0, 20.0, 700.0, 90.0]);
        p.master.body_rect = Some([100.0, 150.0, 700.0, 300.0]);
        p.apply_master();
        p.insert_slide(1, SlideLayout::TitleContent);
        let bytes = export_pptx(&p);
        let back = import_pptx(&bytes, "master.pptx").unwrap();
        let (a, b) = (&p.master, &back.master);
        assert_eq!(a.bg_color, b.bg_color);
        assert_eq!(a.title_color, b.title_color);
        assert_eq!(a.body_color, b.body_color);
        assert_eq!(a.title_font, b.title_font);
        assert_eq!(a.body_font, b.body_font);
        assert_eq!(a.bg_image.as_deref().map(|s| s.len()), b.bg_image.as_deref().map(|s| s.len()));
        for (x, y) in [(a.title_rect.unwrap(), b.title_rect.unwrap()), (a.body_rect.unwrap(), b.body_rect.unwrap())] {
            for i in 0..4 {
                assert!((x[i] - y[i]).abs() < 0.05, "{x:?} vs {y:?}");
            }
        }
        // Eine Präsentation ohne Master behält einen leeren Master.
        let plain = import_pptx(&export_pptx(&Presentation::default()), "plain.pptx").unwrap();
        assert!(plain.master.is_empty());
    }
}

#[cfg(test)]
mod tests_anim_timeline {
    use super::*;

    #[test]
    fn effects_triggers_delays_and_durations_roundtrip() {
        let mut p = Presentation::default();
        let ids: Vec<u32> = p.slides[0].objects.iter().map(|o| o.id).collect();
        let (a, b) = (ids[0], ids[1]);
        {
            let s = &mut p.slides[0];
            assert!(s.add_animation_triggered(a, "fade-in", 800, "click"));
            assert!(s.add_animation_triggered(b, "fly-down", 600, "with"));
            assert!(s.add_animation_triggered(a, "fade-out", 400, "after"));
            assert!(s.add_animation_triggered(b, "fly-right", 500, "click"));
            s.animations[0].delay = 250;
            s.animations[1].delay = 150;
            s.animations[2].delay = 300;
            s.animations[3].delay = 0;
        }
        let orig = p.slides[0].animations.clone();
        let out = export_pptx(&p);
        assert!(export_notes(&p).is_empty());
        let back = import_pptx(&out, "anim.pptx").unwrap();
        assert!(import_hints(&out).is_empty(), "Hinweise: {:?}", import_hints(&out));
        let got = &back.slides[0].animations;
        assert_eq!(got.len(), 4, "{got:?}");
        let want: Vec<(&str, &str, u32, u32)> = orig.iter().map(|x| (x.effect.as_str(), x.trigger.as_str(), x.duration, x.delay)).collect();
        let have: Vec<(&str, &str, u32, u32)> = got.iter().map(|x| (x.effect.as_str(), x.trigger.as_str(), x.duration, x.delay)).collect();
        assert_eq!(want, vec![
            ("fade-in", "click", 800, 250),
            ("fly-down", "with", 600, 150),
            ("fade-out", "after", 400, 300),
            ("fly-right", "click", 500, 0),
        ]);
        assert_eq!(have, want);
        let oa = p.slides[0].objects.iter().position(|o| o.id == orig[0].object);
        let ob = back.slides[0].objects.iter().position(|o| o.id == got[0].object);
        assert_eq!(oa, ob);
    }
}
