//! Slides front end: thumbnail pane, canvas with drag & resize, text editing,
//! design themes, properties pane, notes and the presentation mode.

use crate::dom;
use crate::icons::icon;
use crate::writer_ui::font_stack;
use crate::{backstage_html, push_modal, tabs_html, topbar_html, App, View, STORE_SLIDES};
use strudel_core::slides::{Presentation, ShapeKind, Slide, SlideLayout, SlideObject, Theme, VAlign, MASTER_BODY_RECT, MASTER_TITLE_RECT, THEMES};
use strudel_core::writer::Align;
use wasm_bindgen::prelude::Closure;
use wasm_bindgen::JsCast;
use web_sys::{Element, HtmlElement, HtmlInputElement, HtmlSelectElement, HtmlTextAreaElement, MouseEvent};

const TABS: &[(&str, &str)] = &[("file", "Datei"), ("start", "Start"), ("insert", "Einfügen"), ("draw", "Zeichnen"), ("design", "Entwurf"), ("transitions", "Übergänge"), ("animations", "Animationen"), ("slideshow", "Bildschirmpräsentation"), ("review", "Überprüfen"), ("view", "Ansicht")];
const FONTS: &[&str] = &["Calibri", "Calibri Light", "Arial", "Georgia", "Times New Roman", "Verdana", "Segoe UI", "Cambria"];
const SIZES: &[f32] = &[12.0, 14.0, 16.0, 18.0, 20.0, 24.0, 28.0, 32.0, 36.0, 40.0, 44.0, 48.0, 54.0, 60.0, 72.0, 80.0, 96.0];
const THUMB_SCALE: f64 = 0.12;
const HANDLES: [&str; 8] = ["nw", "n", "ne", "e", "se", "s", "sw", "w"];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PresentMode {
    Normal,
    Present,
}

#[derive(Clone)]
pub struct DragState {
    pub object: u32,
    pub handle: Option<&'static str>,
    pub start_x: f64,
    pub start_y: f64,
    pub orig: (f32, f32, f32, f32),
    pub cur: (f32, f32, f32, f32),
    pub moved: bool,
    pub scale: f64,
    pub undo_pushed: bool,
}

pub struct SlidesState {
    pub pres: Presentation,
    pub active: usize,
    pub selected: Option<u32>,
    pub editing: Option<u32>,
    pub tab: String,
    pub mode: PresentMode,
    pub present_index: usize,
    pub show_notes: bool,
    pub undo: Vec<(Presentation, usize, Option<u32>)>,
    pub redo: Vec<(Presentation, usize, Option<u32>)>,
    pub canvas_scale: f64,
    pub saved_label: String,
    pub drag: Option<DragState>,
    /// How many animations of the current slide have played in the presentation.
    pub present_step: usize,
    /// True when stepping back: objects show their state without replaying an effect.
    pub present_instant: bool,
    /// True while the last played animation still runs; false once it has finished.
    pub present_animating: bool,
    /// Duration for new animations, in milliseconds.
    pub anim_default: u32,
    /// Trigger for new animations: "click", "with" or "after".
    pub anim_trigger: String,
    /// Internal clipboard for objects (Strg+C / Strg+X / Strg+V).
    pub clip: Option<SlideObject>,
    /// Zoom-Faktor bezogen auf „an das Fenster angepasst“ (1.0 = 100 %).
    pub zoom: f64,
    /// Rechte Seitenleiste ist aufgeklappt.
    pub props_open: bool,
    /// Suchen-und-Ersetzen-Leiste ist offen.
    pub find_open: bool,
    /// Letzter Suchbegriff und Ersatztext.
    pub find_query: String,
    pub replace_query: String,
    /// Letzter Treffer: (Folie, Objekt-Index im Folien-Array, Startzeichen).
    pub find_cur: Option<(usize, usize, usize)>,
    /// Druckart: "slides" (eine Folie pro Seite), "handout" (Handzettel) oder "notes" (Notizen).
    pub print_mode: String,
    /// Folien pro Handzettel-Seite: 1, 2, 4 oder 6.
    pub handout_per: u32,
    /// Fenster „Folienmaster“ ist offen.
    pub master_open: bool,
    /// Während einer laufenden Farbwahl (Live-Eingabe) schon ein Rückgängig-Schritt vorgemerkt.
    pub master_live: bool,
    /// Animations-Zeitachse ist eingeblendet.
    pub anim_panel: bool,
    /// Animationsvorschau läuft im Bühnenbereich.
    pub anim_playing: bool,
    /// Zähler, damit ein alter Zeitgeber eine neue Vorschau nicht stoppt.
    pub anim_play_id: u32,
    /// Ziehen eines Balkens in der Zeitachse.
    pub tl_drag: Option<TimelineDrag>,
}

#[derive(Clone)]
pub struct TimelineDrag {
    pub index: usize,
    /// "move" (Verzögerung) oder "dur" (Dauer).
    pub mode: &'static str,
    pub start_x: f64,
    pub orig_delay: u32,
    pub orig_dur: u32,
    pub px_per_ms: f64,
    pub undo_pushed: bool,
}

impl SlidesState {
    pub fn load() -> Self {
        let mut pres = dom::storage_get(STORE_SLIDES).and_then(|json| Presentation::from_json(&json).ok()).unwrap_or_default();
        if crate::i18n::sync_slides_sample(&mut pres) {
            dom::storage_set(STORE_SLIDES, &pres.to_json());
        }
        Self {
            pres,
            active: 0,
            selected: None,
            editing: None,
            tab: "start".to_string(),
            mode: PresentMode::Normal,
            present_index: 0,
            show_notes: true,
            undo: Vec::new(),
            redo: Vec::new(),
            canvas_scale: 0.6,
            saved_label: "Lokal gespeichert".to_string(),
            drag: None,
            present_step: 0,
            present_instant: false,
            present_animating: false,
            anim_default: 700,
            anim_trigger: "click".to_string(),
            clip: None,
            zoom: 1.0,
            props_open: true,
            find_open: false,
            find_query: String::new(),
            replace_query: String::new(),
            find_cur: None,
            print_mode: "slides".to_string(),
            handout_per: 4,
            master_open: false,
            master_live: false,
            anim_panel: false,
            anim_playing: false,
            anim_play_id: 0,
            tl_drag: None,
        }
    }

    /// Re-localize untouched generated content after a language change.
    /// Returns true when the presentation was replaced.
    pub fn refresh_generated(&mut self) -> bool {
        if !crate::i18n::sync_slides_sample(&mut self.pres) {
            return false;
        }
        self.active = self.active.min(self.pres.slides.len().saturating_sub(1));
        let keep = |id: Option<u32>| id.filter(|id| self.pres.find_object(self.active, *id).is_some());
        self.selected = keep(self.selected);
        self.editing = keep(self.editing);
        self.undo.clear();
        self.redo.clear();
        self.present_index = self.present_index.min(self.pres.slides.len().saturating_sub(1));
        let anims = self.pres.slides.get(self.present_index).map(|s| s.animations.len()).unwrap_or(0);
        self.present_step = self.present_step.min(anims);
        self.drag = None;
        self.clip = None;
        true
    }

    pub fn blank() -> Self {
        let mut st = Self::load();
        st.pres = Presentation::default();
        st.active = 0;
        st.selected = None;
        st.editing = None;
        st.undo.clear();
        st.redo.clear();
        st.mode = PresentMode::Normal;
        st.present_index = 0;
        st.present_step = 0;
        st.present_instant = false;
        st.present_animating = false;
        st.zoom = 1.0;
        st.props_open = true;
        st.print_mode = "slides".to_string();
        st.handout_per = 4;
        st.anim_panel = false;
        st.anim_playing = false;
        st.anim_play_id = 0;
        st.tl_drag = None;
        st
    }
}

// ---------------------------------------------------------------------------
// HTML builders (shared by canvas, thumbnails and presentation mode)
// ---------------------------------------------------------------------------

fn esc(s: &str) -> String {
    dom::esc(s)
}

fn decor_html(t: &Theme) -> String {
    match t.decor {
        "bar" => format!(
            "<div style=\"position:absolute;left:0;right:0;bottom:0;height:10px;background:{a}\"></div><div style=\"position:absolute;right:40px;top:34px;width:56px;height:8px;background:{a2};opacity:.75\"></div>",
            a = t.accent,
            a2 = t.accent2
        ),
        "glow" => format!(
            "<div style=\"position:absolute;right:-120px;top:-150px;width:480px;height:480px;border-radius:50%;background:radial-gradient(circle,{a2}55 0%,transparent 70%)\"></div><div style=\"position:absolute;left:-110px;bottom:-170px;width:440px;height:440px;border-radius:50%;background:radial-gradient(circle,{a}66 0%,transparent 70%)\"></div>",
            a = t.accent,
            a2 = t.accent2
        ),
        "side" => format!(
            "<div style=\"position:absolute;left:0;top:0;bottom:0;width:14px;background:{a}\"></div><div style=\"position:absolute;right:36px;bottom:32px;width:62px;height:62px;border-radius:50%;border:6px solid {a2};opacity:.55\"></div>",
            a = t.accent,
            a2 = t.accent2
        ),
        "frame" => format!(
            "<div style=\"position:absolute;left:18px;top:18px;right:18px;bottom:18px;border:3px solid {a};opacity:.5\"></div><div style=\"position:absolute;right:18px;top:18px;width:72px;height:6px;background:{a2}\"></div>",
            a = t.accent,
            a2 = t.accent2
        ),
        _ => String::new(),
    }
}

/// Hintergrund einer Folie als CSS-Deklarationen (ohne führendes „background:“).
/// Eigener Folienhintergrund geht vor Folienmaster, dieser vor dem Design.
fn safe_color(value: &str, fallback: &str) -> String {
    strudel_core::safety::hex_color(value).unwrap_or_else(|| fallback.to_string())
}

fn slide_bg_css(slide: &Slide, pres: &Presentation) -> String {
    if let Some(c) = slide.background.as_deref().and_then(strudel_core::safety::hex_color) {
        return format!("background:{c};");
    }
    let m = &pres.master;
    if let Some(img) = m.bg_image.as_deref().and_then(strudel_core::safety::data_image) {
        let base = m.bg_color.as_deref().and_then(strudel_core::safety::hex_color).unwrap_or_else(|| "#ffffff".to_string());
        return format!("background-color:{base};background-image:url({img});background-size:cover;background-position:center;background-repeat:no-repeat;");
    }
    let bg = m.bg_color.as_deref().and_then(strudel_core::safety::hex_color).unwrap_or_else(|| pres.theme().bg.to_string());
    format!("background:{bg};")
}

/// Hintergrundfarbe einer Folie für den Farbwähler (Master/Design als Vorgabe).
fn slide_bg_color(slide: &Slide, pres: &Presentation) -> String {
    slide
        .background
        .as_deref()
        .and_then(strudel_core::safety::hex_color)
        .or_else(|| pres.master.bg_color.as_deref().and_then(strudel_core::safety::hex_color))
        .unwrap_or_else(|| pres.theme().bg_color.to_string())
}

fn text_inner_html(text: &str, bullet: bool) -> String {
    if bullet {
        text.split('\n')
            .map(|line| {
                let l = line.trim_end();
                if l.is_empty() {
                    String::new()
                } else if l.starts_with('\u{2022}') || l.starts_with("- ") || l.starts_with("* ") {
                    esc(l.trim_start_matches(['\u{2022}', '-', '*', ' ']))
                } else {
                    format!("\u{2022} {}", esc(l))
                }
            })
            .collect::<Vec<_>>()
            .join("\n")
    } else {
        esc(text)
    }
}

fn text_css(kind: &ShapeKind, scale: f64) -> String {
    if let ShapeKind::Text { font, size, color, bold, italic, underline, align, valign, .. } = kind {
        let justify = match valign {
            VAlign::Top => "flex-start",
            VAlign::Middle => "center",
            VAlign::Bottom => "flex-end",
        };
        format!(
            "font-family:{};font-size:{:.2}px;color:{};text-align:{};justify-content:{};{}{}{}",
            font_stack(font),
            (*size as f64) * scale,
            safe_color(color, "#262626"),
            align.as_str(),
            justify,
            if *bold { "font-weight:700;" } else { "" },
            if *italic { "font-style:italic;" } else { "" },
            if *underline { "text-decoration:underline;" } else { "" },
        )
    } else {
        String::new()
    }
}

fn handles_html() -> String {
    let mut out = String::new();
    for h in HANDLES {
        let (left, top, cursor) = match h {
            "nw" => ("-5px", "-5px", "nwse-resize"),
            "n" => ("calc(50% - 5px)", "-5px", "ns-resize"),
            "ne" => ("calc(100% - 5px)", "-5px", "nesw-resize"),
            "e" => ("calc(100% - 5px)", "calc(50% - 5px)", "ew-resize"),
            "se" => ("calc(100% - 5px)", "calc(100% - 5px)", "nwse-resize"),
            "s" => ("calc(50% - 5px)", "calc(100% - 5px)", "ns-resize"),
            "sw" => ("-5px", "calc(100% - 5px)", "nesw-resize"),
            _ => ("-5px", "calc(50% - 5px)", "ew-resize"),
        };
        out.push_str(&format!("<div class=\"sl-handle\" data-handle=\"{h}\" style=\"left:{left};top:{top};cursor:{cursor}\"></div>"));
    }
    out
}

/// Render one object. `interactive` adds data attributes and handles.
fn object_html(obj: &SlideObject, scale: f64, selected: bool, interactive: bool, hide_text: bool) -> String {
    let x = obj.x as f64 * scale;
    let y = obj.y as f64 * scale;
    let w = obj.w as f64 * scale;
    let h = obj.h as f64 * scale;
    let mut attrs = String::new();
    if interactive {
        attrs.push_str(&format!(" data-object=\"{}\"", obj.id));
    }
    let sel_class = if selected { " selected" } else { "" };
    let base = format!("left:{x:.2}px;top:{y:.2}px;width:{w:.2}px;height:{h:.2}px;");
    let inner = match &obj.kind {
        ShapeKind::Text { text, bullet, .. } => {
            let visibility = if hide_text { "visibility:hidden;" } else { "" };
            format!(
                "<div style=\"width:100%;height:100%;display:flex;flex-direction:column;overflow:hidden;white-space:pre-wrap;overflow-wrap:break-word;line-height:1.16;{}box-sizing:border-box;padding:2px 4px;{}\">{}</div>",
                text_css(&obj.kind, scale),
                visibility,
                text_inner_html(text, *bullet)
            )
        }
        ShapeKind::Picture { src } => format!(
            "<img src=\"{}\" alt=\"{}\" draggable=\"false\" style=\"width:100%;height:100%;object-fit:fill;display:block;pointer-events:none\">",
            esc(&strudel_core::safety::data_image(src).unwrap_or_default()),
            esc(&crate::i18n::tr("Bild"))
        ),
        ShapeKind::Rect { radius } => {
            let r = (*radius as f64 * scale).max(0.0);
            let fill = safe_color(obj.fill.as_deref().unwrap_or("transparent"), "transparent");
            let border = match &obj.line {
                Some(l) if obj.line_width > 0.0 => format!("border:{:.2}px solid {};", (obj.line_width as f64 * scale).max(1.0), safe_color(l, "#888888")),
                _ => String::new(),
            };
            format!("<div style=\"width:100%;height:100%;box-sizing:border-box;border-radius:{r:.2}px;background:{};{border}\"></div>", fill)
        }
        ShapeKind::Ellipse => {
            let fill = safe_color(obj.fill.as_deref().unwrap_or("transparent"), "transparent");
            let border = match &obj.line {
                Some(l) if obj.line_width > 0.0 => format!("border:{:.2}px solid {};", (obj.line_width as f64 * scale).max(1.0), safe_color(l, "#888888")),
                _ => String::new(),
            };
            format!("<div style=\"width:100%;height:100%;box-sizing:border-box;border-radius:50%;background:{};{border}\"></div>", fill)
        }
        ShapeKind::Triangle | ShapeKind::Arrow | ShapeKind::Line => {
            let vw = obj.w.max(1.0);
            let vh = obj.h.max(1.0);
            let fill = obj.fill.as_deref().map(|c| safe_color(c, "none")).unwrap_or_else(|| "none".to_string());
            let stroke = safe_color(obj.line.as_deref().unwrap_or("#888888"), "#888888");
            let sw = obj.line_width.max(0.1);
            let shape = match &obj.kind {
                ShapeKind::Triangle => format!("<polygon points=\"{:.1},0 {:.1},{:.1} 0,{:.1}\" fill=\"{}\" stroke=\"{}\" stroke-width=\"{sw}\" stroke-linejoin=\"round\"/>", vw / 2.0, vw, vh, vh, fill, stroke),
                ShapeKind::Arrow => format!(
                    "<polygon points=\"0,{a:.1} {b:.1},{a:.1} {b:.1},0 {c:.1},{m:.1} {b:.1},{d:.1} {b:.1},{e:.1} 0,{e:.1}\" fill=\"{}\" stroke=\"{}\" stroke-width=\"{sw}\" stroke-linejoin=\"round\"/>",
                    fill,
                    stroke,
                    a = vh * 0.3,
                    b = vw * 0.62,
                    c = vw,
                    d = vh,
                    e = vh * 0.7,
                    m = vh * 0.5
                ),
                _ => format!("<line x1=\"0\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{}\" stroke-width=\"{sw}\" stroke-linecap=\"round\"/>", vh / 2.0, vw, vh / 2.0, stroke),
            };
            format!("<svg width=\"100%\" height=\"100%\" viewBox=\"0 0 {vw:.1} {vh:.1}\" preserveAspectRatio=\"none\" style=\"display:block;overflow:visible\">{shape}</svg>")
        }
    };
    let handles = if interactive && selected { handles_html() } else { String::new() };
    format!("<div class=\"sl-obj{sel_class}\"{attrs} style=\"{base}\">{inner}{handles}</div>")
}

fn slide_objects_html(slide: &Slide, scale: f64, selected: Option<u32>, interactive: bool, editing: Option<u32>) -> String {
    let mut out = String::new();
    for obj in &slide.objects {
        out.push_str(&object_html(obj, scale, interactive && selected == Some(obj.id), interactive, editing == Some(obj.id)));
    }
    out
}

fn thumb_html(pres: &Presentation, index: usize, active: bool) -> String {
    let slide = &pres.slides[index];
    let t = pres.theme();
    let w = pres.width as f64 * THUMB_SCALE;
    let h = pres.height as f64 * THUMB_SCALE;
    format!(
        "<div class=\"sl-thumb-wrap{}\" data-action=\"slides:slide:{index}\"><div class=\"sl-thumb-num\">{}</div><div class=\"sl-thumb\" style=\"width:{w:.2}px;height:{h:.2}px;{bg}\">{decor}{objects}</div></div>",
        if active { " active" } else { "" },
        index + 1,
        bg = slide_bg_css(slide, pres),
        decor = decor_html(t),
        objects = slide_objects_html(slide, THUMB_SCALE, None, false, None)
    )
}

pub fn thumbs_inner_html(st: &SlidesState) -> String {
    (0..st.pres.slides.len()).map(|i| thumb_html(&st.pres, i, i == st.active)).collect()
}

fn canvas_html(st: &SlidesState) -> String {
    let pres = &st.pres;
    let slide = &pres.slides[st.active.min(pres.slides.len().saturating_sub(1))];
    let t = pres.theme();
    let s = st.canvas_scale;
    let w = pres.width as f64 * s;
    let h = pres.height as f64 * s;
    if st.anim_playing {
        let sched = slide.animation_schedule();
        return format!(
            "<div class=\"sl-canvas sl-playing\" id=\"sl-canvas\" style=\"width:{w:.1}px;height:{h:.1}px;{bg}\">{decor}{objects}<div class=\"sl-play-badge\">▶ Animationsvorschau läuft</div></div>",
            bg = slide_bg_css(slide, pres),
            decor = decor_html(t),
            objects = playback_objects_html(slide, s, &sched),
        );
    }
    let mut html = format!(
        "<div class=\"sl-canvas\" id=\"sl-canvas\" style=\"width:{w:.1}px;height:{h:.1}px;{bg}\">{decor}{objects}",
        bg = slide_bg_css(slide, pres),
        decor = decor_html(t),
        objects = slide_objects_html(slide, s, st.selected, true, st.editing)
    );
    if let Some(edit_id) = st.editing {
        if let Some(obj) = slide.objects.iter().find(|o| o.id == edit_id) {
            let left = obj.x as f64 * s;
            let top = obj.y as f64 * s;
            let ew = obj.w as f64 * s;
            let eh = obj.h as f64 * s;
            let value = match &obj.kind {
                ShapeKind::Text { text, bullet, .. } => text_inner_html(text, *bullet),
                _ => String::new(),
            };
            html.push_str(&format!(
                "<textarea id=\"sl-textedit\" class=\"sl-textedit\" data-field=\"sl-textedit\" spellcheck=\"false\" style=\"left:{left:.1}px;top:{top:.1}px;width:{ew:.1}px;height:{eh:.1}px;{}\">{}</textarea>",
                text_css(&obj.kind, s),
                esc(&value)
            ));
        }
    }
    html.push_str("</div>");
    html
}

fn props_html(st: &SlidesState) -> String {
    let slide = &st.pres.slides[st.active];
    let mut html = String::new();
    if let Some(id) = st.selected {
        if let Some(obj) = slide.objects.iter().find(|o| o.id == id) {
            html.push_str(&format!("<h3>{}</h3>", esc(obj.kind_label())));
            html.push_str("<div class=\"prop-row\">");
            html.push_str(&prop_num("x", "X", obj.x));
            html.push_str(&prop_num("y", "Y", obj.y));
            html.push_str("</div><div class=\"prop-row\">");
            html.push_str(&prop_num("w", "Breite", obj.w));
            html.push_str(&prop_num("h", "Höhe", obj.h));
            html.push_str("</div>");
            match &obj.kind {
                ShapeKind::Text { font, size, color, bold, italic, underline, align, valign, bullet, .. } => {
                    html.push_str(&format!(
                        "<div class=\"prop-color\"><span>Textfarbe</span><input type=\"color\" id=\"sl-prop-textcolor\" data-field=\"sl-prop:textcolor\" value=\"{}\"></div>",
                        hex_or(color, "#262626")
                    ));
                    html.push_str(&format!(
                        "<div class=\"prop-color\"><span>Schriftgröße</span><input type=\"number\" class=\"prop-numin\" id=\"sl-prop-fontsize\" data-field=\"sl-prop:fontsize\" min=\"8\" max=\"200\" step=\"1\" value=\"{}\"></div>",
                        size.round() as i32
                    ));
                    html.push_str(&format!("<div class=\"prop-row prop-tags\"><span class=\"prop-tag{}\">Fett</span><span class=\"prop-tag{}\">Kursiv</span><span class=\"prop-tag{}\">Unterstrichen</span><span class=\"prop-tag{}\">Aufzählung</span></div>", tag(*bold), tag(*italic), tag(*underline), tag(*bullet)));
                    html.push_str(&format!(
                        "<div class=\"prop-hint\">Schrift: {} · Ausrichtung: {} · {}</div>",
                        esc(font),
                        match align {
                            Align::Left => "links",
                            Align::Center => "zentriert",
                            Align::Right => "rechts",
                            Align::Justify => "Blocksatz",
                        },
                        match valign {
                            VAlign::Top => "oben",
                            VAlign::Middle => "mittig",
                            VAlign::Bottom => "unten",
                        }
                    ));
                    let _ = color;
                }
                _ => {
                    let fill = obj.fill.clone().unwrap_or_else(|| "#ffffff".into());
                    let line = obj.line.clone().unwrap_or_else(|| "#888888".into());
                    html.push_str(&format!(
                        "<div class=\"prop-color\"><span>Füllfarbe</span><input type=\"color\" id=\"sl-prop-fill\" data-field=\"sl-prop:fill\" value=\"{}\"></div>",
                        hex_or(&fill, "#ffffff")
                    ));
                    html.push_str(&format!(
                        "<div class=\"prop-color\"><span>Linienfarbe</span><input type=\"color\" id=\"sl-prop-line\" data-field=\"sl-prop:line\" value=\"{}\"></div>",
                        hex_or(&line, "#888888")
                    ));
                    if let ShapeKind::Rect { radius } = &obj.kind {
                        html.push_str(&format!(
                            "<div class=\"prop-color\"><span>Eckenradius</span><input type=\"number\" class=\"prop-numin\" id=\"sl-prop-radius\" data-field=\"sl-prop:radius\" min=\"0\" max=\"300\" step=\"2\" value=\"{}\"></div>",
                            radius.round() as i32
                        ));
                    }
                }
            }
            html.push_str("<div class=\"prop-hint\">Ziehen verschiebt das Objekt, die Punkte ändern die Größe. Doppelklick auf Text öffnet die Bearbeitung, Entf löscht das Objekt.</div>");
            return html;
        }
    }
    html.push_str("<h3>Folie</h3>");
    let bg = slide_bg_color(slide, &st.pres);
    html.push_str(&format!(
        "<div class=\"prop-color\"><span>Hintergrund</span><input type=\"color\" id=\"sl-bg\" data-field=\"sl-bg\" value=\"{}\"></div>",
        hex_or(&bg, "#ffffff")
    ));
    html.push_str("<div class=\"prop-row\"><button class=\"btn\" data-action=\"slides:bg:reset\">Designhintergrund verwenden</button></div>");
    html.push_str(&format!(
        "<div class=\"prop-hint\">Design: <b>{}</b><br>Folie {} von {}<br>Doppelklick auf ein Textfeld bearbeitet den Text. Klicken Sie ein Objekt an, um es zu verschieben oder zu skalieren.</div>",
        st.pres.theme().name,
        st.active + 1,
        st.pres.slides.len()
    ));
    html
}

fn prop_num(key: &str, label: &str, value: f32) -> String {
    format!(
        "<div class=\"prop-field\"><label>{label}</label><input type=\"number\" id=\"sl-prop-{key}\" data-field=\"sl-prop:{key}\" step=\"1\" value=\"{}\"></div>",
        value.round() as i32
    )
}

fn tag(on: bool) -> &'static str {
    if on {
        " on"
    } else {
        ""
    }
}

fn hex_or(value: &str, fallback: &str) -> String {
    let v = value.trim();
    if v.len() == 7 && v.starts_with('#') && v[1..].chars().all(|c| c.is_ascii_hexdigit()) {
        v.to_ascii_lowercase()
    } else {
        fallback.to_string()
    }
}

fn sync_swatches(st: &SlidesState) {
    // Sheet-tab style "active" markers are part of the re-rendered ribbon.
    let _ = st;
}

// ---------------------------------------------------------------------------
// Ribbon
// ---------------------------------------------------------------------------

fn ribbon_panel(st: &SlidesState) -> String {
    match st.tab.as_str() {
        "start" => start_panel(st),
        "insert" => insert_panel(),
        "draw" => draw_panel(),
        "design" => design_panel(st),
        "transitions" => transitions_panel(st),
        "animations" => animations_panel(st),
        "slideshow" => slideshow_panel(),
        "review" => review_panel(st),
        "view" => view_panel(st),
        _ => String::new(),
    }
}

fn draw_panel() -> String {
    format!(
        r##"<div class="ribbon-panel">
  <div class="rgroup"><div class="rgroup-body">
    <button class="rbtn keep-focus" data-action="slides:shape:text" title="Textfeld einfügen">{textbox}<span class="lbl">Textfeld</span></button>
    <button class="rbtn keep-focus" data-action="slides:shape:round" title="Abgerundetes Rechteck">{sround}<span class="lbl">Rundung</span></button>
    <button class="rbtn keep-focus" data-action="slides:shape:rect" title="Rechteck einfügen">{srect}<span class="lbl">Rechteck</span></button>
    <button class="rbtn keep-focus" data-action="slides:shape:ellipse" title="Ellipse einfügen">{sell}<span class="lbl">Ellipse</span></button>
    <button class="rbtn keep-focus" data-action="slides:shape:triangle" title="Dreieck einfügen">{stri}<span class="lbl">Dreieck</span></button>
    <button class="rbtn keep-focus" data-action="slides:shape:arrow" title="Pfeil einfügen">{sarr}<span class="lbl">Pfeil</span></button>
    <button class="rbtn keep-focus" data-action="slides:shape:line" title="Linie einfügen">{sline}<span class="lbl">Linie</span></button>
    <button class="rbtn keep-focus" data-action="slides:image" title="Bild von der Festplatte einfügen">{image}<span class="lbl">Bilder</span></button>
    <div class="rrow">
      <label class="colorline" title="Füllfarbe"><span>Füllfarbe</span><input type="color" id="sl-fill" data-field="sl-fill" value="#dbe5f4"></label>
      <label class="colorline" title="Linienfarbe"><span>Linienfarbe</span><input type="color" id="sl-line" data-field="sl-line" value="#2b579a"></label>
    </div>
  </div><div class="rgroup-label">Formen</div></div>
  <div class="rgroup"><div class="rgroup-body">
    <button class="rbtn keep-focus" data-action="slides:obj:front" title="Objekt nach vorne holen">{front}<span class="lbl">Nach vorne</span></button>
    <button class="rbtn keep-focus" data-action="slides:obj:back" title="Objekt nach hinten schicken">{back}<span class="lbl">Nach hinten</span></button>
    <button class="rbtn keep-focus" data-action="slides:obj:dup" title="Objekt duplizieren">{dup}<span class="lbl">Duplizieren</span></button>
    <button class="rbtn keep-focus" data-action="slides:obj:del" title="Objekt löschen">{trash}<span class="lbl">Löschen</span></button>
  </div><div class="rgroup-label">Anordnen</div></div>
</div>"##,
        textbox = icon("textbox"),
        sround = icon("shape-round"),
        srect = icon("shape-rect"),
        sell = icon("shape-ellipse"),
        stri = icon("shape-triangle"),
        sarr = icon("shape-arrow"),
        sline = icon("shape-line"),
        image = icon("image"),
        front = icon("front"),
        back = icon("back"),
        dup = icon("copy"),
        trash = icon("trash"),
    )
}

fn review_panel(st: &SlidesState) -> String {
    let idx = st.active.min(st.pres.slides.len().saturating_sub(1));
    let objs = st.pres.slides.get(idx).map(|s| s.objects.len()).unwrap_or(0);
    format!(
        r##"<div class="ribbon-panel">
  <div class="rgroup"><div class="rgroup-body">
    <button class="rbtn keep-focus {act_notes}" data-action="slides:notes" title="Notizbereich ein-/ausblenden">{notes}<span class="lbl">Notizen</span></button>
    <button class="rbtn keep-focus" data-action="slides:present:current" title="Präsentation ab der aktuellen Folie starten (Umschalt+F5)">{present}<span class="lbl">Ab dieser Folie prüfen</span></button>
  </div><div class="rgroup-label">Prüfen</div></div>
  <div class="rgroup"><div class="rgroup-body"><div class="hint">Folien: {count} · Objekte auf dieser Folie: {objs}<br>Notizen stehen im Präsentationsmodus mit der Taste N zur Verfügung.</div></div><div class="rgroup-label">Hinweis</div></div>
  {collab}
</div>"##,
        collab = crate::collab::ribbon_group("slides"),
        act_notes = if st.show_notes { "active" } else { "" },
        notes = icon("notes"),
        present = icon("present"),
        count = st.pres.slides.len(),
        objs = objs,
    )
}

fn has_text_selection(st: &SlidesState) -> bool {
    st.selected.and_then(|id| st.pres.find_object(st.active, id)).map(|o| o.is_text()).unwrap_or(false)
}

fn start_panel(st: &SlidesState) -> String {
    let mut font_opts = String::new();
    for f in FONTS {
        font_opts.push_str(&format!("<option value=\"{f}\">{f}</option>"));
    }
    let mut size_opts = String::new();
    for s in SIZES {
        size_opts.push_str(&format!("<option value=\"{s}\">{s}</option>"));
    }
    let mut layout_opts = String::new();
    for l in SlideLayout::ALL {
        layout_opts.push_str(&format!("<option value=\"{}\">{}</option>", l.id(), l.label()));
    }
    format!(
        r##"<div class="ribbon-panel">
  <div class="rgroup"><div class="rgroup-body">
    <button class="rbtn keep-focus" data-action="slides:paste" title="Einfügen: kopiertes Objekt auf dieser Folie einfügen (Strg+V)">{paste}<span class="lbl">Einfügen</span></button>
    <div class="rstack">
      <button class="rbtn icon keep-focus" data-action="slides:cut" title="Ausschneiden (Strg+X)">{cut}</button>
      <button class="rbtn icon keep-focus" data-action="slides:copy" title="Kopieren (Strg+C)">{copy}</button>
    </div>
  </div><div class="rgroup-label">Zwischenablage</div></div>

  <div class="rgroup"><div class="rgroup-body">
    <div class="rstack">
      <button class="rbtn sm keep-focus" data-action="slides:undo" title="Rückgängig (Strg+Z)">{undo}<span class="lbl">Rückgängig</span></button>
      <button class="rbtn sm keep-focus" data-action="slides:redo" title="Wiederholen (Strg+Y)">{redo}<span class="lbl">Wiederholen</span></button>
    </div>
    <button class="rbtn sm keep-focus {act_find}" id="sl-find-btn" data-action="slides:find" title="Suchen und Ersetzen über alle Folien (Strg+H)">{find}<span class="lbl">Suchen und Ersetzen</span></button>
  </div><div class="rgroup-label">Bearbeiten</div></div>

  <div class="rgroup"><div class="rgroup-body">
    <button class="rbtn keep-focus" data-action="slides:slide:new" title="Neue Folie mit dem gewählten Layout">{snew}<span class="lbl">Neue Folie</span></button>
    <div class="rrow">
      <select id="sl-layout" class="rsel" title="Layout für neue Folien">{layout_opts}</select>
      <div class="rrow h">
        <button class="rbtn icon keep-focus" data-action="slides:slide:up" title="Folie nach oben verschieben"><span class="chev">▲</span></button>
        <button class="rbtn icon keep-focus" data-action="slides:slide:down" title="Folie nach unten verschieben"><span class="chev">▼</span></button>
      </div>
    </div>
    <div class="rstack">
      <button class="rbtn sm keep-focus" data-action="slides:slide:dup" title="Aktuelle Folie duplizieren">{dup}<span class="lbl">Duplizieren</span></button>
      <button class="rbtn sm keep-focus" data-action="slides:slide:del" title="Aktuelle Folie löschen">{trash}<span class="lbl">Löschen</span></button>
    </div>
  </div><div class="rgroup-label">Folien</div></div>

  <div class="rgroup"><div class="rgroup-body">
    <div class="rrow">
      <div class="rrow h">
        <select id="sl-font" class="rsel w-font" data-field="sl-font" title="Schriftart">{font_opts}</select>
        <select id="sl-size" class="rsel w-size" data-field="sl-size" title="Schriftgrad">{size_opts}</select>
      </div>
      <div class="rrow h">
        <button class="rbtn icon keep-focus" data-action="slides:bold" title="Fett"><span class="glyph b">B</span></button>
        <button class="rbtn icon keep-focus" data-action="slides:italic" title="Kursiv"><span class="glyph i">I</span></button>
        <button class="rbtn icon keep-focus" data-action="slides:underline" title="Unterstrichen"><span class="glyph u">U</span></button>
        <span class="rsep"></span>
        <label class="colorbtn" title="Textfarbe"><span class="glyph a">A</span><input type="color" id="sl-color" data-field="sl-color" value="#262626"><span class="colorbar"></span></label>
      </div>
    </div>
  </div><div class="rgroup-label">Schrift</div></div>

  <div class="rgroup"><div class="rgroup-body"><div class="rrow">
    <div class="rrow h">
      <button class="rbtn icon keep-focus" data-action="slides:align:left" title="Linksbündig">{al}</button>
      <button class="rbtn icon keep-focus" data-action="slides:align:center" title="Zentriert">{ac}</button>
      <button class="rbtn icon keep-focus" data-action="slides:align:right" title="Rechtsbündig">{ar}</button>
    </div>
    <div class="rrow h valign-row">
      <button class="rbtn icon wide keep-focus" data-action="slides:valign:top" title="Oben ausrichten">Oben</button>
      <button class="rbtn icon wide keep-focus" data-action="slides:valign:middle" title="Mittig ausrichten">Mitte</button>
      <button class="rbtn icon wide keep-focus" data-action="slides:valign:bottom" title="Unten ausrichten">Unten</button>
    </div>
  </div></div><div class="rgroup-label">Absatz</div></div>

  <div class="rgroup"><div class="rgroup-body">
    <div class="sl-shape-grid">
      <button class="rbtn icon keep-focus" data-action="slides:shape:text" title="Textfeld einfügen">{textbox}</button>
      <button class="rbtn icon keep-focus" data-action="slides:shape:rect" title="Rechteck einfügen">{srect}</button>
      <button class="rbtn icon keep-focus" data-action="slides:shape:ellipse" title="Ellipse einfügen">{sell}</button>
      <button class="rbtn icon keep-focus" data-action="slides:shape:triangle" title="Dreieck einfügen">{stri}</button>
      <button class="rbtn icon keep-focus" data-action="slides:shape:arrow" title="Pfeil einfügen">{sarr}</button>
      <button class="rbtn icon keep-focus" data-action="slides:shape:line" title="Linie einfügen">{sline}</button>
    </div>
    <div class="rstack">
      <label class="colorline" title="Füllfarbe"><span>Füllfarbe</span><input type="color" id="sl-fill" data-field="sl-fill" value="#dbe5f4"></label>
      <label class="colorline" title="Linienfarbe"><span>Linienfarbe</span><input type="color" id="sl-line" data-field="sl-line" value="#2b579a"></label>
    </div>
  </div><div class="rgroup-label">Zeichnen</div></div>

  <div class="rgroup low"><div class="rgroup-body"><div class="rrow">
    <div class="rrow h">
      <button class="rbtn sm keep-focus" data-action="slides:obj:front" title="Objekt nach vorne holen">{front}<span class="lbl">Nach vorne</span></button>
      <button class="rbtn sm keep-focus" data-action="slides:obj:back" title="Objekt nach hinten schicken">{back}<span class="lbl">Nach hinten</span></button>
    </div>
    <div class="rrow h">
      <button class="rbtn sm keep-focus" data-action="slides:obj:dup" title="Objekt duplizieren">{dup}<span class="lbl">Duplizieren</span></button>
      <button class="rbtn sm keep-focus" data-action="slides:obj:del" title="Objekt löschen">{trash}<span class="lbl">Löschen</span></button>
    </div>
  </div></div><div class="rgroup-label">Anordnen</div></div>
</div>"##,
        snew = icon("slide-new"),
        dup = icon("copy"),
        trash = icon("trash"),
        paste = icon("paste"),
        cut = icon("cut"),
        copy = icon("copy"),
        undo = icon("undo"),
        redo = icon("redo"),
        font_opts = font_opts,
        size_opts = size_opts,
        layout_opts = layout_opts,
        al = icon("align-left"),
        ac = icon("align-center"),
        ar = icon("align-right"),
        textbox = icon("textbox"),
        srect = icon("shape-rect"),
        sell = icon("shape-ellipse"),
        stri = icon("shape-triangle"),
        sarr = icon("shape-arrow"),
        sline = icon("shape-line"),
        front = icon("front"),
        back = icon("back"),
        find = icon("search"),
        act_find = if st.find_open { "active" } else { "" },
    )
}

fn insert_panel() -> String {
    let layouts = SlideLayout::ALL;
    let snew = icon("slide-new");
    let mut layout_btns = String::new();
    for l in layouts {
        layout_btns.push_str(&format!(
            "<button class=\"rbtn keep-focus\" data-action=\"slides:slide:new:{}\" title=\"Neue Folie: {}\">{snew}<span class=\"lbl\">{}</span></button>",
            l.id(),
            l.label(),
            l.label()
        ));
    }
    format!(
        r##"<div class="ribbon-panel">
  <div class="rgroup"><div class="rgroup-body">{layout_btns}</div><div class="rgroup-label">Folien</div></div>
  <div class="rgroup"><div class="rgroup-body">
    <button class="rbtn keep-focus" data-action="slides:image" title="Bild von der Festplatte einfügen">{image}<span class="lbl">Bilder</span></button>
  </div><div class="rgroup-label">Bilder</div></div>
  <div class="rgroup"><div class="rgroup-body">
    <button class="rbtn keep-focus" data-action="slides:shape:text" title="Textfeld einfügen">{textbox}<span class="lbl">Textfeld</span></button>
    <button class="rbtn keep-focus" data-action="slides:shape:rect" title="Rechteck">{srect}<span class="lbl">Rechteck</span></button>
    <button class="rbtn keep-focus" data-action="slides:shape:round" title="Abgerundetes Rechteck">{sround}<span class="lbl">Rundung</span></button>
    <button class="rbtn keep-focus" data-action="slides:shape:ellipse" title="Ellipse">{sell}<span class="lbl">Ellipse</span></button>
    <button class="rbtn keep-focus" data-action="slides:shape:triangle" title="Dreieck">{stri}<span class="lbl">Dreieck</span></button>
    <button class="rbtn keep-focus" data-action="slides:shape:arrow" title="Pfeil">{sarr}<span class="lbl">Pfeil</span></button>
    <button class="rbtn keep-focus" data-action="slides:shape:line" title="Linie">{sline}<span class="lbl">Linie</span></button>
  </div><div class="rgroup-label">Formen</div></div>
</div>"##,
        layout_btns = layout_btns,
        image = icon("image"),
        textbox = icon("textbox"),
        srect = icon("shape-rect"),
        sround = icon("shape-round"),
        sell = icon("shape-ellipse"),
        stri = icon("shape-triangle"),
        sarr = icon("shape-arrow"),
        sline = icon("shape-line"),
    )
}

fn design_panel(st: &SlidesState) -> String {
    let mut cards = String::new();
    for t in THEMES {
        let active = st.pres.theme == t.id;
        cards.push_str(&format!(
            r##"<button class="design-card keep-focus{act}" data-action="slides:theme:{id}" title="Design {name}">
  <span class="design-preview" style="background:{bg}">
    <span class="dp-bar" style="background:{title};width:52%"></span>
    <span class="dp-bar thin" style="background:{text};width:72%;opacity:.55"></span>
    <span class="dp-bar thin" style="background:{text};width:60%;opacity:.4"></span>
    <span class="dp-accent" style="background:{accent}"></span>
  </span>
  <span class="design-name">{name}</span>
</button>"##,
            act = if active { " active" } else { "" },
            id = t.id,
            name = t.name,
            bg = t.bg,
            title = t.title_color,
            text = t.text_color,
            accent = t.accent,
        ));
    }
    format!(
        r##"<div class="ribbon-panel">
  <div class="rgroup"><div class="rgroup-body"><div class="r-gallery">{cards}</div></div><div class="rgroup-label">Designs</div></div>
  <div class="rgroup"><div class="rgroup-body">
    <button class="rbtn keep-focus" data-action="slides:bg:reset" title="Designhintergrund für die aktuelle Folie">{page}<span class="lbl">Designhintergrund</span></button>
    <div class="hint">Das Design legt Hintergrund, Schrift und Farben fest.<br>Eigene Farben einzelner Formen bleiben erhalten.</div>
  </div><div class="rgroup-label">Anpassen</div></div>
</div>"##,
        cards = cards,
        page = icon("page"),
    )
}

fn transitions_panel(st: &SlidesState) -> String {
    let mut btns = String::new();
    for (id, label) in strudel_core::slides::TRANSITIONS {
        let act = if st.pres.transition == *id { " active" } else { "" };
        let ic = match *id {
            "none" => icon("close"),
            _ => icon("present"),
        };
        btns.push_str(&format!(
            "<button class=\"rbtn keep-focus{act}\" data-action=\"slides:transition:{id}\" title=\"{label}\">{ic}<span class=\"lbl\">{label}</span></button>"
        ));
    }
    format!(
        r##"<div class="ribbon-panel">
  <div class="rgroup"><div class="rgroup-body">{btns}</div><div class="rgroup-label">Übergang zu dieser Folie</div></div>
  <div class="rgroup"><div class="rgroup-body"><div class="hint">Der Übergang gilt für alle Folien und wird im Präsentationsmodus abgespielt. Überblenden, Schieben, Aufdecken und Auflösen werden auch beim Import und Export von .pptx erhalten.</div></div><div class="rgroup-label">Hinweis</div></div>
</div>"##
    )
}

fn fmt_secs(ms: u32) -> String {
    let val = ms as f64 / 1000.0;
    match crate::i18n::current() {
        strudel_core::i18n::Lang::De => format!("{val:.1}").replace('.', ",") + " s",
        strudel_core::i18n::Lang::En => format!("{val:.1} s"),
        strudel_core::i18n::Lang::Ru => format!("{val:.1}").replace('.', ",") + " с",
    }
}

fn effect_title(effect: &str) -> &'static str {
    strudel_core::slides::ANIM_EFFECTS.iter().find(|(id, _)| *id == effect).map(|(_, l)| *l).unwrap_or("Animation")
}

fn animations_panel(st: &SlidesState) -> String {
    let idx = active_slide(st);
    let slide = &st.pres.slides[idx];
    let selected = st.selected;
    let dur = selected.and_then(|id| slide.animations.iter().rev().find(|a| a.object == id)).map(|a| a.duration).unwrap_or(st.anim_default);
    let mut dur_opts = String::new();
    for ms in [300u32, 500, 700, 1000, 1500, 2000] {
        dur_opts.push_str(&format!("<option value=\"{ms}\"{}>{}</option>", if dur == ms { " selected" } else { "" }, fmt_secs(ms)));
    }
    let fx = [
        ("fade-in", "◉", "Einblenden", "Objekt wird eingeblendet"),
        ("fly-left", "→", "Von links", "Objekt gleitet von links herein"),
        ("fly-right", "←", "Von rechts", "Objekt gleitet von rechts herein"),
        ("fly-down", "↓", "Von oben", "Objekt gleitet von oben herein"),
        ("fly-up", "↑", "Von unten", "Objekt gleitet von unten herein"),
        ("appear", "◇", "Erscheinen", "Objekt erscheint an seiner Stelle"),
        ("fade-out", "◐", "Ausblenden", "Objekt blendet sich aus"),
        ("disappear", "✕", "Verschwinden", "Objekt verschwindet sofort"),
    ];
    let mut btns = String::new();
    for (id, glyph, label, title) in fx {
        btns.push_str(&format!(
            "<button class=\"rbtn keep-focus\" data-action=\"slides:anim:{id}\" title=\"{title} (für das gewählte Objekt)\"><span class=\"glyph anim-ic\">{glyph}</span><span class=\"lbl\">{label}</span></button>"
        ));
    }
    let trig = selected.and_then(|id| slide.animations.iter().rev().find(|a| a.object == id)).map(|a| a.trigger.clone()).unwrap_or_else(|| st.anim_trigger.clone());
    let mut trig_opts = String::new();
    for (id, label) in strudel_core::slides::ANIM_TRIGGERS {
        trig_opts.push_str(&format!("<option value=\"{id}\"{}>{label}</option>", if trig == *id { " selected" } else { "" }));
    }
    let mut rows = String::new();
    for (i, a) in slide.animations.iter().enumerate() {
        let name = slide.objects.iter().find(|o| o.id == a.object).map(|o| o.kind_label()).unwrap_or("Objekt");
        rows.push_str(&format!(
            "<div class=\"anim-row{act}\" title=\"{name}: {eff}, {trig}\"><span class=\"anim-num\">{n}</span><span class=\"anim-name\">{name} · {eff} · {trig}</span><span class=\"anim-dur\">{d}</span><button class=\"anim-btn\" data-action=\"slides:anim:up:{i}\" title=\"Früher abspielen\">▲</button><button class=\"anim-btn\" data-action=\"slides:anim:down:{i}\" title=\"Später abspielen\">▼</button><button class=\"anim-btn anim-del\" data-action=\"slides:anim:del:{i}\" title=\"Animation entfernen\">✕</button></div>",
            act = if selected == Some(a.object) { " active" } else { "" },
            n = i + 1,
            name = dom::esc(name),
            eff = a.effect_label(),
            trig = a.trigger_label(),
            d = fmt_secs(a.duration),
            i = i,
        ));
    }
    if rows.is_empty() {
        rows = "<div class=\"anim-empty\">Noch keine Animationen auf dieser Folie.<br>Erst ein Objekt auf der Folie anklicken, dann links einen Effekt wählen.</div>".to_string();
    }
    let total = slide.animations.len();
    format!(
        r##"<div class="ribbon-panel">
  <div class="rgroup"><div class="rgroup-body">{btns}</div><div class="rgroup-label">Animation hinzufügen</div></div>
  <div class="rgroup"><div class="rgroup-body">
    <label class="anim-durwrap" title="Dauer für neue Animationen und für die letzte Animation des gewählten Objekts"><span class="anim-durlbl">Dauer</span>
      <select id="sl-anim-dur" class="rsel w-size" data-field="sl-anim-dur">{dur_opts}</select>
    </label>
  </div><div class="rgroup-label">Dauer</div></div>
  <div class="rgroup"><div class="rgroup-body">
    <label class="anim-durwrap" title="Auslöser für neue Animationen und für die letzte Animation des gewählten Objekts"><span class="anim-durlbl">Auslöser</span>
      <select id="sl-anim-trigger" class="rsel w-size" data-field="sl-anim-trigger">{trig_opts}</select>
    </label>
  </div><div class="rgroup-label">Auslöser</div></div>
  <div class="rgroup"><div class="rgroup-body"><div class="anim-list" id="anim-list">{rows}</div></div><div class="rgroup-label">Reihenfolge auf dieser Folie ({total})</div></div>
</div>"##,
        btns = btns,
        dur_opts = dur_opts,
        trig_opts = trig_opts,
        rows = rows,
        total = total,
    )
}

fn fmt_secs_num(ms: u32) -> String {
    format!("{:.1}", ms as f64 / 1000.0)
}

/// Bereich „Animation“: Zeitachse der gewählten Folie mit Objekten, Effekt,
/// Startart, Dauer, Verzögerung, ziehbaren Balken und Abspielen/Stopp.
fn timeline_panel_html(st: &SlidesState) -> String {
    let idx = active_slide(st);
    let slide = &st.pres.slides[idx];
    let sched = slide.animation_schedule();
    let max_end = sched.iter().map(|(s, d)| s + d).max().unwrap_or(0);
    let span_ms = (((max_end + 999) / 1000) + 1).max(4) * 1000;
    let mut ticks = String::new();
    for s in 0..=(span_ms / 1000) {
        let pct = s as f64 * 1000.0 / span_ms as f64 * 100.0;
        ticks.push_str(&format!("<span class=\"sl-tl-tick\" style=\"left:{pct:.2}%\">{s}</span>"));
    }
    let mut rows = String::new();
    for obj in &slide.objects {
        let mut anim_indices: Vec<usize> = slide.animations.iter().enumerate().filter(|(_, a)| a.object == obj.id).map(|(i, _)| i).collect();
        if anim_indices.is_empty() {
            let mut opts = String::from("<option value=\"\">Keine Animation</option>");
            for (id, label) in strudel_core::slides::ANIM_EFFECTS {
                opts.push_str(&format!("<option value=\"{id}\">{label}</option>"));
            }
            rows.push_str(&format!(
                "<div class=\"sl-tl-row sl-tl-empty\"><span class=\"sl-tl-obj\">{name}</span><select class=\"rsel sl-tl-sel\" data-field=\"sl-tl:add:{oid}\" title=\"Animation für dieses Objekt hinzufügen\">{opts}</select><span class=\"sl-tl-hint\">Effekt wählen, um eine Animation anzulegen.</span></div>",
                name = esc(obj.kind_label()),
                oid = obj.id,
                opts = opts,
            ));
            continue;
        }
        // Objekte mit mehreren Animationen erscheinen in Reihenfolge; das erste Vorkommen trägt die Reihenfolge-Knöpfe.
        let first = anim_indices.remove(0);
        anim_indices.insert(0, first);
        let mut first_for_obj = true;
        for i in anim_indices {
            let a = &slide.animations[i];
            let (start, dur) = sched.get(i).copied().unwrap_or((a.delay, a.duration));
            let left = start as f64 / span_ms as f64 * 100.0;
            let width = (dur as f64 / span_ms as f64 * 100.0).max(1.5);
            let mut eff_opts = String::new();
            for (id, label) in strudel_core::slides::ANIM_EFFECTS {
                eff_opts.push_str(&format!("<option value=\"{id}\"{}>{label}</option>", if a.effect == *id { " selected" } else { "" }));
            }
            let mut trig_opts = String::new();
            for (id, label) in strudel_core::slides::ANIM_TRIGGERS {
                trig_opts.push_str(&format!("<option value=\"{id}\"{}>{label}</option>", if a.trigger == *id { " selected" } else { "" }));
            }
            let order = if first_for_obj {
                format!("<span class=\"sl-tl-ord\"><button class=\"anim-btn\" data-action=\"slides:anim:up:{i}\" title=\"Früher abspielen\">▲</button><button class=\"anim-btn\" data-action=\"slides:anim:down:{i}\" title=\"Später abspielen\">▼</button></span>")
            } else {
                String::new()
            };
            first_for_obj = false;
            let kind = if strudel_core::slides::Animation::is_entrance(&a.effect) { "sl-tl-in" } else { "sl-tl-exit" };
            rows.push_str(&format!(
                "<div class=\"sl-tl-row{act}\">\
<div class=\"sl-tl-ctrl\"><span class=\"sl-tl-obj\" title=\"{name}\">{name}</span>\
<select class=\"rsel sl-tl-sel\" data-field=\"sl-tl:effect:{i}\" title=\"Effekt\">{eff_opts}</select>\
<select class=\"rsel sl-tl-sel\" data-field=\"sl-tl:trigger:{i}\" title=\"Startart\">{trig_opts}</select>\
<input class=\"sl-tl-num\" type=\"number\" data-field=\"sl-tl:dur:{i}\" min=\"0.1\" max=\"5\" step=\"0.1\" value=\"{durv}\" title=\"Dauer in Sekunden\">\
<input class=\"sl-tl-num\" type=\"number\" data-field=\"sl-tl:delay:{i}\" min=\"0\" max=\"10\" step=\"0.1\" value=\"{delv}\" title=\"Verzögerung in Sekunden\">\
{order}\
<button class=\"anim-btn anim-del\" data-action=\"slides:anim:del:{i}\" title=\"Animation entfernen\">✕</button></div>\
<div class=\"sl-tl-track\" data-span=\"{span_ms}\"><div class=\"sl-tl-bar {kind}\" data-action=\"slides:tl:bar\" data-tl-index=\"{i}\" style=\"left:{left:.2}%;width:{width:.2}%;\" title=\"Ziehen: Verzögerung ändern (Start {st:.1} s) · rechte Kante: Dauer\"><span class=\"sl-tl-bar-lbl\">{durlbl}</span><span class=\"sl-tl-bar-handle\" data-tl-handle=\"dur\" data-tl-index=\"{i}\"></span></div></div>\
</div>",
                act = if st.selected == Some(a.object) { " active" } else { "" },
                name = esc(obj.kind_label()),
                i = i,
                durv = fmt_secs_num(a.duration),
                delv = fmt_secs_num(a.delay),
                st = start as f64 / 1000.0,
                durlbl = fmt_secs(dur),
                span_ms = span_ms,
            ));
        }
    }
    if slide.objects.is_empty() {
        rows = "<div class=\"sl-tl-none\">Diese Folie hat noch keine Objekte. Erst ein Textfeld oder eine Form auf der Folie anlegen.</div>".to_string();
    }
    let n = slide.animations.len();
    let total_s = span_ms / 1000;
    let play_dis = if n == 0 { " disabled" } else { "" };
    let stop_cls = if st.anim_playing { " playing" } else { "" };
    let state = if st.anim_playing { " · Vorschau läuft …" } else { "" };
    format!(
        r##"<div class="sl-timeline" id="sl-timeline">
  <div class="sl-tl-head"><b>Animation</b><span class="sl-tl-sub">Folie {slide_no} · {n} Animation(en) · Zeitleiste 0–{total_s} s{state}</span>
    <span class="sl-tl-actions"><button class="btn sl-tl-btn sl-tl-play{play_cls}" data-action="slides:anim:play" title="Animationsvorschau im Bühnenbereich abspielen"{play_dis}>▶ Abspielen</button><button class="btn sl-tl-btn sl-tl-stop" data-action="slides:anim:stop" title="Animationsvorschau beenden">■ Stopp</button></span>
  </div>
  <div class="sl-tl-ruler"><div class="sl-tl-ruler-track">{ticks}<span class="sl-tl-unit">Sekunden</span></div></div>
  <div class="sl-tl-body">{rows}</div>
  <div class="sl-tl-foot">Balken ziehen ändert die Verzögerung, die rechte Kante die Dauer. Dauer und Verzögerung lassen sich auch als Sekunden eintippen. „Abspielen“ zeigt die Folie mit allen Animationen im Bühnenbereich.</div>
</div>"##,
        slide_no = idx + 1,
        n = n,
        total_s = total_s,
        state = state,
        play_dis = play_dis,
        play_cls = if st.anim_playing { " playing" } else { "" },
        ticks = ticks,
        rows = rows,
    )
}

fn slideshow_panel() -> String {
    format!(
        r##"<div class="ribbon-panel">
  <div class="rgroup"><div class="rgroup-body">
    <button class="rbtn keep-focus" data-action="slides:present:start" title="Präsentation von der ersten Folie starten (F5)">{play}<span class="lbl">Von Anfang</span></button>
    <button class="rbtn keep-focus" data-action="slides:present:current" title="Präsentation ab der aktuellen Folie starten (Umschalt+F5)">{present}<span class="lbl">Ab aktueller Folie</span></button>
  </div><div class="rgroup-label">Präsentation starten</div></div>
  <div class="rgroup"><div class="rgroup-body"><div class="hint">Im Präsentationsmodus: → / Leertaste = nächste Folie, ← = zurück, Pos1 / Ende = erste / letzte Folie, Esc = beenden.<br>Ein Klick auf die rechte Bildschirmhälfte blättert vor, ein Klick auf die linke zurück.</div></div><div class="rgroup-label">Steuerung</div></div>
</div>"##,
        play = icon("play"),
        present = icon("present"),
    )
}

fn view_panel(st: &SlidesState) -> String {
    format!(
        r##"<div class="ribbon-panel">
  <div class="rgroup"><div class="rgroup-body">
    <button class="rbtn keep-focus active" data-action="slides:view:normal" title="Normale Ansicht">{present}<span class="lbl">Normal</span></button>
    <button class="rbtn keep-focus {act_notes}" data-action="slides:notes" title="Notizbereich ein-/ausblenden">{notes}<span class="lbl">Notizen</span></button>
    <button class="rbtn keep-focus" data-action="slides:master:open" title="Folienmaster bearbeiten: Hintergrund, Schriften, Farben und Platzhalter für alle Folien">{master}<span class="lbl">Folienmaster</span></button>
    <button class="rbtn keep-focus{act_anim}" data-action="slides:anim:panel" title="Animations-Zeitachse unter der Folie ein-/ausblenden">{play}<span class="lbl">Animation</span></button>
  </div><div class="rgroup-label">Ansichten</div></div>
  <div class="rgroup"><div class="rgroup-body">
    <button class="rbtn keep-focus{act_slides}" data-action="slides:print:mode:slides" title="Druckvorschau: eine Folie pro Seite">{present}<span class="lbl">Folien</span></button>
    <button class="rbtn keep-focus{act_handout}" data-action="slides:print:mode:handout" title="Handzettel: mehrere Folien als kleine Bilder auf einer Seite">{handout}<span class="lbl">Handzettel</span></button>
    <button class="rbtn keep-focus{act_pnotes}" data-action="slides:print:mode:notes" title="Notizen: eine Folie mit ihrem Notiztext pro Seite">{notes}<span class="lbl">Notizen</span></button>
    <div class="rrow h"><label class="sl-ho-wrap" title="Folien pro Handzettel-Seite"><span class="sl-ho-lbl">Folien pro Seite</span><select id="sl-handout-n" class="rsel" data-field="sl-handout-n">{per_opts}</select></label></div>
  </div><div class="rgroup-label">Drucken</div></div>
  <div class="rgroup"><div class="rgroup-body"><div class="hint">Folien: {count} · Design: {theme}<br>Die Ansicht passt die Folie automatisch an die Fenstergröße an.</div></div><div class="rgroup-label">Information</div></div>
</div>"##,
        present = icon("present"),
        notes = icon("notes"),
        master = icon("page"),
        handout = icon("page"),
        act_slides = if st.print_mode == "slides" { " active" } else { "" },
        act_handout = if st.print_mode == "handout" { " active" } else { "" },
        act_pnotes = if st.print_mode == "notes" { " active" } else { "" },
        per_opts = [1u32, 2, 4, 6].iter().map(|n| format!("<option value=\"{n}\"{}>{n}</option>", if st.handout_per == *n { " selected" } else { "" })).collect::<String>(),
        act_notes = if st.show_notes { "active" } else { "" },
        act_anim = if st.anim_panel { " active" } else { "" },
        play = icon("play"),
        count = st.pres.slides.len(),
        theme = st.pres.theme().name,
    )
}

// ---------------------------------------------------------------------------
// Folienmaster: Fenster und Werte
// ---------------------------------------------------------------------------

fn master_font_opts(current: &str) -> String {
    let mut opts = String::new();
    let mut found = false;
    for f in FONTS {
        if *f == current {
            found = true;
        }
        opts.push_str(&format!("<option value=\"{f}\"{}>{f}</option>", if *f == current { " selected" } else { "" }));
    }
    if !found && !current.is_empty() {
        opts.push_str(&format!("<option value=\"{}\" selected>{}</option>", esc(current), esc(current)));
    }
    opts
}

fn master_num(key: &str, label: &str, value: f32) -> String {
    format!(
        "<div class=\"prop-field\"><label>{label}</label><input type=\"number\" id=\"sl-master-{key}\" data-field=\"sl-master:{key}\" step=\"1\" value=\"{}\"></div>",
        value.round() as i32
    )
}

/// Werte, die das Master-Fenster zeigt: Masterwert, sonst Designwert.
fn master_display(st: &SlidesState) -> (String, String, String, String, String, String, [f32; 4], [f32; 4]) {
    let t = st.pres.theme();
    let m = &st.pres.master;
    (
        m.bg_color.as_deref().and_then(strudel_core::safety::hex_color).unwrap_or_else(|| t.bg_color.to_string()),
        m.title_font.clone().unwrap_or_else(|| t.font.to_string()),
        m.title_color.as_deref().and_then(strudel_core::safety::hex_color).unwrap_or_else(|| t.title_color.to_string()),
        m.body_font.clone().unwrap_or_else(|| t.font.to_string()),
        m.body_color.as_deref().and_then(strudel_core::safety::hex_color).unwrap_or_else(|| t.text_color.to_string()),
        String::new(),
        m.title_rect.unwrap_or(MASTER_TITLE_RECT),
        m.body_rect.unwrap_or(MASTER_BODY_RECT),
    )
}

fn master_dialog_html(st: &SlidesState) -> String {
    let (bg, tfont, tcolor, bfont, bcolor, _, trect, brect) = master_display(st);
    let has_img = st.pres.master.bg_image.is_some();
    let prev = match st.pres.master.bg_image.as_deref().and_then(strudel_core::safety::data_image) {
        Some(u) => format!("style=\"background-color:{};background-image:url({});background-size:cover;background-position:center;\"", esc(&bg), u),
        None => format!("style=\"background:{};\"", esc(&bg)),
    };
    let img_txt = if has_img {
        "Ein Hintergrundbild ist gesetzt. Es überdeckt die Hintergrundfarbe; „Bild entfernen“ nimmt es wieder weg."
    } else {
        "Ohne Bild gilt die Hintergrundfarbe. Eigene Folienhintergründe bleiben erhalten."
    };
    let img_off = if has_img { "" } else { " disabled" };
    format!(
        r##"<div class="modal-backdrop sl-master-back" data-action="slides:master:close">
  <div id="sl-master-dialog" class="modal sl-master-dialog" data-action="modal:noop" role="dialog" aria-label="Folienmaster">
    <h3>Folienmaster</h3>
    <p class="sl-master-sub">Diese Werte gelten für alle Folien. Eigene Formatierungen einzelner Folien und Textfelder bleiben erhalten.</p>
    <div class="sl-master-grid">
      <section class="sl-master-sec">
        <h4>Hintergrund</h4>
        <div class="sl-master-prev" {prev}></div>
        <div class="prop-color"><span>Hintergrundfarbe</span><input type="color" id="sl-master-bg-color" data-field="sl-master:bg-color" value="{bg}"></div>
        <div class="sl-master-row">
          <button class="btn keep-focus" data-action="slides:master:bg-image" title="Bild von der Festplatte als Hintergrund für alle Folien">Bild wählen…</button>
          <button class="btn keep-focus" data-action="slides:master:bg-image-clear" title="Hintergrundbild entfernen"{img_off}>Bild entfernen</button>
        </div>
        <div class="sl-master-hint">{img_txt}</div>
      </section>
      <section class="sl-master-sec">
        <h4>Titel</h4>
        <div class="sl-master-row"><label class="sl-master-fld">Schriftart<select id="sl-master-title-font" class="rsel" data-field="sl-master:title-font">{tfont_opts}</select></label></div>
        <div class="prop-color"><span>Schriftfarbe</span><input type="color" id="sl-master-title-color" data-field="sl-master:title-color" value="{tcolor}"></div>
        <div class="sl-master-lbl">Platzhalter: Position und Größe (X, Y, Breite, Höhe)</div>
        <div class="prop-row">{tx}{ty}</div>
        <div class="prop-row">{tw}{th}</div>
      </section>
      <section class="sl-master-sec">
        <h4>Text / Inhalt</h4>
        <div class="sl-master-row"><label class="sl-master-fld">Schriftart<select id="sl-master-body-font" class="rsel" data-field="sl-master:body-font">{bfont_opts}</select></label></div>
        <div class="prop-color"><span>Schriftfarbe</span><input type="color" id="sl-master-body-color" data-field="sl-master:body-color" value="{bcolor}"></div>
        <div class="sl-master-lbl">Platzhalter: Position und Größe (X, Y, Breite, Höhe)</div>
        <div class="prop-row">{bx}{by}</div>
        <div class="prop-row">{bw}{bh}</div>
      </section>
    </div>
    <div class="modal-actions sl-master-actions">
      <button class="btn keep-focus" data-action="slides:master:reset" title="Alle Masterwerte entfernen; das Design wieder verwenden">Master zurücksetzen</button>
      <button class="btn primary keep-focus" data-action="slides:master:close">Schließen</button>
    </div>
  </div>
</div>"##,
        prev = prev,
        bg = bg,
        img_off = img_off,
        img_txt = img_txt,
        tfont_opts = master_font_opts(&tfont),
        tcolor = tcolor,
        tx = master_num("title-x", "X", trect[0]),
        ty = master_num("title-y", "Y", trect[1]),
        tw = master_num("title-w", "Breite", trect[2]),
        th = master_num("title-h", "Höhe", trect[3]),
        bfont_opts = master_font_opts(&bfont),
        bcolor = bcolor,
        bx = master_num("body-x", "X", brect[0]),
        by = master_num("body-y", "Y", brect[1]),
        bw = master_num("body-w", "Breite", brect[2]),
        bh = master_num("body-h", "Höhe", brect[3]),
    )
}

/// Zeichnet das Master-Fenster in #modal-root (leert es, wenn das Fenster zu ist).
pub fn render_master_ui(app: &App) {
    let html = if app.slides.master_open { master_dialog_html(&app.slides) } else { String::new() };
    dom::set_html("modal-root", &html);
}

/// Live-Farbwahl im Master-Fenster: Farbwert sofort übernehmen, aber nur einen
/// Rückgängig-Schritt für die ganze Farbwahl vormerken.
pub fn on_master_input(app: &mut App, field: &str, value: &str) {
    if !field.starts_with("sl-master:") || !field.ends_with("-color") {
        return;
    }
    let first = !app.slides.master_live;
    app.slides.master_live = true;
    master_change(app, field, value, first, true);
}

/// Ändert einen Masterwert, wendet den Master auf alle Folien an und zeichnet neu.
fn master_change(app: &mut App, field: &str, value: &str, record_undo: bool, live: bool) {
    if app.slides.editing.is_some() {
        commit_text_edit(app);
    }
    let mut changed = false;
    {
        let st = &mut app.slides;
        let before = st.pres.master.clone();
        let snapshot = if record_undo { Some((st.pres.clone(), st.active, st.selected)) } else { None };
        let key = field.strip_prefix("sl-master:").unwrap_or(field);
        let hex = hex_or(value, "");
        match key {
            "bg-color" => {
                if !hex.is_empty() {
                    st.pres.master.bg_color = Some(hex);
                }
            }
            "title-font" | "body-font" => {
                let v = value.trim();
                if !v.is_empty() {
                    if key == "title-font" {
                        st.pres.master.title_font = Some(v.to_string());
                    } else {
                        st.pres.master.body_font = Some(v.to_string());
                    }
                }
            }
            "title-color" | "body-color" => {
                if !hex.is_empty() {
                    if key == "title-color" {
                        st.pres.master.title_color = Some(hex);
                    } else {
                        st.pres.master.body_color = Some(hex);
                    }
                }
            }
            "title-x" | "title-y" | "title-w" | "title-h" | "body-x" | "body-y" | "body-w" | "body-h" => {
                let Ok(v) = value.trim().replace(',', ".").parse::<f32>() else { return };
                let is_title = key.starts_with("title-");
                let mut r = if is_title { st.pres.master.title_rect.unwrap_or(MASTER_TITLE_RECT) } else { st.pres.master.body_rect.unwrap_or(MASTER_BODY_RECT) };
                match key.rsplit('-').next().unwrap_or("x") {
                    "x" => r[0] = v,
                    "y" => r[1] = v,
                    "w" => r[2] = v,
                    _ => r[3] = v,
                }
                let (pw, ph) = (st.pres.width, st.pres.height);
                r[2] = r[2].clamp(40.0, pw);
                r[3] = r[3].clamp(24.0, ph);
                r[0] = r[0].clamp(0.0, (pw - r[2]).max(0.0));
                r[1] = r[1].clamp(0.0, (ph - r[3]).max(0.0));
                if is_title {
                    st.pres.master.title_rect = Some(r);
                } else {
                    st.pres.master.body_rect = Some(r);
                }
            }
            _ => return,
        }
        if st.pres.master != before {
            if let Some(snap) = snapshot {
                st.undo.push(snap);
                if st.undo.len() > 40 {
                    st.undo.remove(0);
                }
                st.redo.clear();
            }
            st.pres.apply_master();
            changed = true;
        }
    }
    if !changed {
        return;
    }
    mark_changed(app);
    refresh_thumbs(app);
    refresh_canvas(app);
    refresh_props(app);
    sync_toolbar(app);
    refresh_status(app);
    if !live {
        render_master_ui(app);
    }
}

fn status_bar(st: &SlidesState) -> String {
    let z = (st.zoom * 100.0).round() as i32;
    format!(
        r##"<div class="statusbar"><div class="sb-left"><span id="sb-slides-left" class="sb-item">Folie 1 von 1</span></div><div class="sb-spacer"></div><div class="sb-right"><button class="sb-btn active" data-action="slides:view:normal" title="Normale Ansicht">Normal</button><button class="sb-btn {act_notes}" data-action="slides:notes" title="Notizbereich ein-/ausblenden">Notizen</button><button class="sb-btn" data-action="slides:present:start" title="Präsentation starten (F5)">Präsentation</button><span class="sb-sep"></span><button class="sb-btn {act_props}" data-action="slides:sidebar" title="Rechte Seitenleiste ein-/ausklappen">Seitenleiste</button><span class="sb-sep"></span><button class="sb-btn" data-action="slides:zoom-out" title="Verkleinern">−</button><input type="range" id="sb-zoom" class="sb-zoom" data-field="sb-zoom" min="50" max="200" step="10" value="{z}" title="Zoom in Prozent (100 % = an das Fenster angepasst)" aria-label="Zoom"><button class="sb-btn" data-action="slides:zoom-in" title="Vergrößern">+</button><span id="sb-zoom-val" class="sb-item sb-zoomval">{z} %</span><span class="sb-sep"></span><span id="sb-slides-design" class="sb-item">Design: {theme}</span><span class="sb-sep"></span><span class="sb-item">{lang_label}</span></div></div>"##,
        act_notes = if st.show_notes { "active" } else { "" },
        act_props = if st.props_open { "active" } else { "" },
        z = z,
        theme = dom::esc(st.pres.theme().name),
        lang_label = crate::i18n::proofing_label(),
    )
}

// ---------------------------------------------------------------------------
// Shell render + refresh helpers
// ---------------------------------------------------------------------------

pub fn render(app: &mut App) {
    let topbar = topbar_html("Slides", &app.slides.pres.title, &app.slides.saved_label, "slides");
    let tabs = tabs_html("slides", TABS, &app.slides.tab);
    let (ribbon_body, body) = if app.slides.tab == "file" {
        let p = &app.slides.pres;
        let info = format!("{} Folie(n) · Design „{}“ · automatisch lokal gespeichert", p.slides.len(), p.theme().name);
        (String::new(), backstage_html("slides", &p.title, &info, "Präsentation"))
    } else {
        (format!("<div class=\"ribbon-body\">{}</div>", ribbon_panel(&app.slides)), main_html(app))
    };
    dom::root().set_class_name("view-slides");
    dom::set_root_html(&format!("{topbar}<div class=\"ribbon\">{tabs}{ribbon_body}</div>{body}"));
    crate::fit_ribbon();
    refresh_all(app);
}

fn main_html(app: &App) -> String {
    let st = &app.slides;
    let notes_cls = if st.show_notes { "" } else { " collapsed" };
    let timeline = if st.anim_panel { timeline_panel_html(st) } else { String::new() };
    let find_bar = if st.find_open { sl_find_bar_html(st) } else { String::new() };
    let notes = &st.pres.slides[st.active].notes;
    let props_cls = if st.props_open { "" } else { " collapsed" };
    let toggle_title = if st.props_open { "Seitenleiste zuklappen" } else { "Seitenleiste aufklappen" };
    let chev = if st.props_open { "›" } else { "‹" };
    format!(
        r##"<div class="app-body">
  <div class="slides-main">
    <div class="sl-thumbs" id="sl-thumbs"></div>
    <div class="sl-center">
      {find_bar}
      <div class="sl-stage" id="sl-stage"></div>
      {timeline}
      <div class="sl-notes{notes_cls}" id="sl-notes-wrap">
        <div class="sl-notes-label">Notizen</div>
        <textarea id="sl-notes" data-field="sl-notes" placeholder="Klicken Sie, um Notizen für diese Folie hinzuzufügen." spellcheck="false">{notes}</textarea>
      </div>
    </div>
    <div class="sl-props-wrap">
      <button class="sl-props-toggle keep-focus" data-action="slides:sidebar" title="{toggle_title}" aria-label="{toggle_title}" aria-expanded="{expanded}"><span class="sl-props-chev">{chev}</span></button>
      <div class="sl-props{props_cls}" id="sl-props"></div>
    </div>
  </div>
  {status}
</div>
"##,
        notes_cls = notes_cls,
        timeline = timeline,
        find_bar = find_bar,
        notes = esc(notes),
        props_cls = props_cls,
        toggle_title = toggle_title,
        chev = chev,
        expanded = if st.props_open { "true" } else { "false" },
        status = status_bar(&app.slides),
    )
}

fn refresh_all(app: &mut App) {
    refresh_thumbs(app);
    refresh_canvas(app);
    refresh_props(app);
    sync_toolbar(app);
    refresh_status(app);
}

fn refresh_thumbs(app: &mut App) {
    let html = thumbs_inner_html(&app.slides);
    dom::set_html("sl-thumbs", &html);
}

fn refresh_canvas(app: &mut App) {
    let (vw, vh) = dom::el_by_id::<HtmlElement>("sl-stage").map(|s| (s.client_width() as f64, s.client_height() as f64)).unwrap_or((0.0, 0.0));
    let (pw, ph) = (app.slides.pres.width.max(1.0) as f64, app.slides.pres.height.max(1.0) as f64);
    let zoom = app.slides.zoom.clamp(0.5, 2.0);
    // 100 % = Folie passt in das Fenster; der Zoomregler vergrößert/verkleinert von dort aus.
    let fit = if vw > 80.0 && vh > 80.0 {
        (((vw - 56.0) / pw).min((vh - 56.0) / ph)).clamp(0.15, 2.0)
    } else {
        app.slides.canvas_scale / zoom.max(0.1)
    };
    let scale = (fit * zoom).clamp(0.15, 3.0);
    app.slides.canvas_scale = scale;
    let html = canvas_html(&app.slides);
    dom::set_html("sl-stage", &html);
    if app.slides.editing.is_some() {
        if let Some(ta) = dom::el_by_id::<HtmlTextAreaElement>("sl-textedit") {
            let _ = ta.focus();
            let v = ta.value();
            let placeholders = ["Titel hinzufügen", "Text hinzufügen", "Präsentationstitel", "Untertitel"];
            if placeholders.iter().any(|p| v == *p || v == crate::i18n::tr(p)) {
                ta.select();
            } else {
                let len = v.encode_utf16().count() as u32;
                let _ = ta.set_selection_range(len, len);
            }
        }
    }
}

fn refresh_props(app: &mut App) {
    let html = props_html(&app.slides);
    dom::set_html("sl-props", &html);
}

fn refresh_status(app: &mut App) {
    let st = &app.slides;
    dom::set_text("sb-slides-left", &format!("Folie {} von {}", st.active + 1, st.pres.slides.len()));
    dom::set_text("sb-slides-design", &format!("Design: {}", st.pres.theme().name));
    // Zoom: der Regler zeigt den Faktor (100 % = an das Fenster angepasst), die Zahl die tatsächliche Größe.
    let pct = (st.canvas_scale * 100.0).round() as i32;
    dom::set_text("sb-zoom-val", &format!("{pct} %"));
    let want = format!("{}", (st.zoom * 100.0).round() as i32);
    if let Some(inp) = dom::el_by_id::<HtmlInputElement>("sb-zoom") {
        if inp.value() != want {
            inp.set_value(&want);
        }
    }
}

/// Übernimmt den Zoomregler: Bühne neu zeichnen und Zahlen aktualisieren.
fn apply_zoom(app: &mut App) {
    refresh_canvas(app);
    refresh_status(app);
}

fn selected_text(st: &SlidesState) -> Option<(String, f32, String, bool, bool, bool, Align, VAlign)> {
    let id = st.selected?;
    let obj = st.pres.find_object(st.active, id)?;
    match &obj.kind {
        ShapeKind::Text { font, size, color, bold, italic, underline, align, valign, .. } => Some((font.clone(), *size, color.clone(), *bold, *italic, *underline, *align, *valign)),
        _ => None,
    }
}

fn sync_toolbar(app: &mut App) {
    let st = &app.slides;
    let toggle = |action: &str, on: bool| {
        if let Some(el) = dom::qs(&format!("#app [data-action=\"{action}\"]")) {
            let _ = if on { el.class_list().add_1("active") } else { el.class_list().remove_1("active") };
        }
    };
    let text = selected_text(st);
    let (bold, italic, underline, align, valign) = match &text {
        Some((_, _, _, b, i, u, a, v)) => (*b, *i, *u, Some(*a), Some(*v)),
        None => (false, false, false, None, None),
    };
    toggle("slides:bold", bold);
    toggle("slides:italic", italic);
    toggle("slides:underline", underline);
    toggle("slides:align:left", align == Some(Align::Left));
    toggle("slides:align:center", align == Some(Align::Center));
    toggle("slides:align:right", align == Some(Align::Right));
    toggle("slides:valign:top", valign == Some(VAlign::Top));
    toggle("slides:valign:middle", valign == Some(VAlign::Middle));
    toggle("slides:valign:bottom", valign == Some(VAlign::Bottom));
    for (id, _) in strudel_core::slides::TRANSITIONS {
        toggle(&format!("slides:transition:{id}"), st.pres.transition == *id);
    }
    toggle("slides:notes", st.show_notes);
    if let Some((font, size, color, _, _, _, _, _)) = &text {
        if let Some(sel) = dom::el_by_id::<HtmlSelectElement>("sl-font") {
            if FONTS.contains(&font.as_str()) {
                sel.set_value(font);
            }
        }
        if let Some(sel) = dom::el_by_id::<HtmlSelectElement>("sl-size") {
            let v = format!("{}", size.round() as i32);
            sel.set_value(&v);
            if sel.value() != v {
                let nearest = SIZES.iter().cloned().min_by(|a, b| (a - size).abs().partial_cmp(&(b - size).abs()).unwrap_or(std::cmp::Ordering::Equal)).unwrap_or(24.0);
                sel.set_value(&format!("{}", nearest.round() as i32));
            }
        }
        if let Some(inp) = dom::el_by_id::<HtmlInputElement>("sl-color") {
            inp.set_value(&hex_or(color, "#262626"));
        }
    }
    let selected_shape = st.selected.and_then(|id| st.pres.find_object(st.active, id)).filter(|o| !o.is_text());
    if let Some(obj) = selected_shape {
        if let Some(inp) = dom::el_by_id::<HtmlInputElement>("sl-fill") {
            let v = obj.fill.as_deref().map(|f| hex_or(f, "#dbe5f4")).unwrap_or_else(|| "#ffffff".to_string());
            inp.set_value(&v);
        }
        if let Some(inp) = dom::el_by_id::<HtmlInputElement>("sl-line") {
            let v = obj.line.as_deref().map(|l| hex_or(l, "#2b579a")).unwrap_or_else(|| "#000000".to_string());
            inp.set_value(&v);
        }
    }
    sync_swatches(st);
}

pub fn autosave(app: &App) {
    dom::storage_set(STORE_SLIDES, &app.slides.pres.to_json());
    crate::collab::touch();
}

fn push_undo(st: &mut SlidesState) {
    st.undo.push((st.pres.clone(), st.active, st.selected));
    if st.undo.len() > 40 {
        st.undo.remove(0);
    }
    st.redo.clear();
}

fn mark_changed(app: &mut App) {
    app.slides.saved_label = "Ungespeicherte Änderung".into();
    autosave(app);
}

// ---------------------------------------------------------------------------
// Editing operations
// ---------------------------------------------------------------------------

fn active_slide(st: &SlidesState) -> usize {
    st.active.min(st.pres.slides.len().saturating_sub(1))
}

fn new_slide(app: &mut App, layout: SlideLayout) {
    commit_text_edit(app);
    let st = &mut app.slides;
    push_undo(st);
    let at = active_slide(st) + 1;
    let idx = st.pres.insert_slide(at, layout);
    st.active = idx;
    st.selected = None;
    st.editing = None;
    mark_changed(app);
    render(app);
}

fn select_slide(app: &mut App, index: usize) {
    commit_text_edit(app);
    let st = &mut app.slides;
    if index >= st.pres.slides.len() {
        return;
    }
    st.active = index;
    st.selected = None;
    st.editing = None;
    if let Some(ta) = dom::el_by_id::<HtmlTextAreaElement>("sl-notes") {
        ta.set_value(&st.pres.slides[index].notes);
    }
    refresh_thumbs(app);
    refresh_canvas(app);
    refresh_props(app);
    sync_toolbar(app);
    refresh_status(app);
}

fn start_text_edit(app: &mut App, id: u32) {
    let st = &mut app.slides;
    let Some(obj) = st.pres.find_object(st.active, id) else { return };
    if !obj.is_text() {
        return;
    }
    st.selected = Some(id);
    st.editing = Some(id);
    refresh_canvas(app);
    refresh_props(app);
    sync_toolbar(app);
}

fn commit_text_edit(app: &mut App) {
    let Some(id) = app.slides.editing.take() else { return };
    let Some(ta) = dom::el_by_id::<HtmlTextAreaElement>("sl-textedit") else {
        refresh_canvas(app);
        return;
    };
    let mut value = ta.value().replace("\r\n", "\n");
    while value.ends_with('\n') {
        value.pop();
    }
    let active = active_slide(&app.slides);
    let old = app.slides.pres.find_object(active, id).map(|o| o.text().to_string()).unwrap_or_default();
    if old != value {
        push_undo(&mut app.slides);
        if let Some(obj) = app.slides.pres.find_object_mut(active, id) {
            if let ShapeKind::Text { bullet, text, .. } = &mut obj.kind {
                // The editor shows bullet markers; store plain lines.
                let plain: Vec<&str> = if *bullet { value.lines().map(|l| l.trim_start_matches(['\u{2022}', '-', '*', ' '])).collect() } else { value.lines().collect() };
                *text = plain.join("\n");
            }
        }
        mark_changed(app);
    }
    refresh_thumbs(app);
    refresh_canvas(app);
    refresh_props(app);
    sync_toolbar(app);
}

fn cancel_text_edit(app: &mut App) {
    if app.slides.editing.take().is_some() {
        refresh_canvas(app);
        refresh_props(app);
    }
}

fn shape_selected(app: &mut App, f: impl FnOnce(&mut SlideObject)) {
    let st = &mut app.slides;
    let active = active_slide(st);
    let Some(id) = st.selected else { return };
    let Some(before_obj) = st.pres.find_object(active, id).cloned() else { return };
    let mut after = before_obj.clone();
    f(&mut after);
    if after == before_obj {
        return;
    }
    push_undo(st);
    if let Some(obj) = st.pres.find_object_mut(active, id) {
        *obj = after;
    }
    mark_changed(app);
    refresh_canvas(app);
    refresh_props(app);
    sync_toolbar(app);
    refresh_thumbs(app);
}

fn set_text_attr(app: &mut App, f: impl FnOnce(&mut ShapeKind)) {
    shape_selected(app, |obj| {
        if matches!(obj.kind, ShapeKind::Text { .. }) {
            f(&mut obj.kind);
        }
    });
}

fn add_animation_action(app: &mut App, effect: &str) {
    let Some(id) = app.slides.selected else {
        dom::toast("Bitte zuerst ein Objekt auf der Folie anklicken, dann einen Effekt wählen.");
        return;
    };
    let idx = active_slide(&app.slides);
    let ms = app.slides.anim_default;
    let trig = app.slides.anim_trigger.clone();
    push_undo(&mut app.slides);
    if app.slides.pres.slides[idx].add_animation_triggered(id, effect, ms, &trig) {
        mark_changed(app);
        render(app);
        let trig_label = strudel_core::slides::ANIM_TRIGGERS.iter().find(|(t, _)| *t == trig).map(|(_, l)| *l).unwrap_or("Klick");
        dom::toast(&format!("Animation „{}“ hinzugefügt ({} · {}).", effect_title(effect), fmt_secs(ms), trig_label));
    }
}

fn anim_move(app: &mut App, index: usize, delta: i32) {
    let idx = active_slide(&app.slides);
    push_undo(&mut app.slides);
    if app.slides.pres.slides[idx].move_animation(index, delta) {
        mark_changed(app);
        render(app);
    }
}

fn anim_delete(app: &mut App, index: usize) {
    let idx = active_slide(&app.slides);
    push_undo(&mut app.slides);
    stop_anim_silent(app);
    if app.slides.pres.slides[idx].remove_animation(index) {
        mark_changed(app);
        render(app);
        dom::toast("Animation entfernt.");
    }
}

fn stop_anim_silent(app: &mut App) {
    if app.slides.anim_playing {
        app.slides.anim_playing = false;
        app.slides.anim_play_id = app.slides.anim_play_id.wrapping_add(1);
    }
}

fn parse_secs_ms(value: &str) -> Option<u32> {
    let v: f64 = value.trim().replace(',', ".").parse().ok()?;
    if !v.is_finite() {
        return None;
    }
    Some((v * 1000.0).round().max(0.0) as u32)
}

/// „Abspielen“: spielt die Animationen der aktuellen Folie im Bühnenbereich ab.
fn anim_play(app: &mut App) {
    commit_text_edit(app);
    let idx = active_slide(&app.slides);
    if app.slides.pres.slides[idx].animations.is_empty() {
        dom::toast("Diese Folie hat noch keine Animationen. Zuerst bei einem Objekt einen Effekt wählen.");
        return;
    }
    app.slides.anim_panel = true;
    app.slides.anim_playing = true;
    app.slides.anim_play_id = app.slides.anim_play_id.wrapping_add(1);
    let id = app.slides.anim_play_id;
    let sched = app.slides.pres.slides[idx].animation_schedule();
    let total = sched.iter().map(|(s, d)| s + d).max().unwrap_or(0);
    render(app);
    let cb = Closure::once_into_js(move || {
        crate::with_app(|app| {
            if app.view == View::Slides && app.slides.anim_playing && app.slides.anim_play_id == id {
                app.slides.anim_playing = false;
                render(app);
            }
        });
    });
    if let Some(win) = web_sys::window() {
        let _ = win.set_timeout_with_callback_and_timeout_and_arguments_0(cb.unchecked_ref(), (total + 250) as i32);
    }
}

fn anim_stop(app: &mut App) {
    if !app.slides.anim_playing {
        return;
    }
    app.slides.anim_playing = false;
    app.slides.anim_play_id = app.slides.anim_play_id.wrapping_add(1);
    render(app);
}

/// Eingaben und Auswahlen der Animations-Zeitachse.
fn tl_change(app: &mut App, field: &str, value: &str) {
    let mut it = field.splitn(3, ':');
    let _ = it.next();
    let kind = it.next().unwrap_or("");
    let arg = it.next().unwrap_or("");
    let idx = active_slide(&app.slides);
    if kind == "add" {
        let obj: u32 = match arg.parse() {
            Ok(v) => v,
            Err(_) => return,
        };
        let effect = value.trim();
        if effect.is_empty() {
            return;
        }
        push_undo(&mut app.slides);
        let ms = app.slides.anim_default;
        let trig = app.slides.anim_trigger.clone();
        stop_anim_silent(app);
        if app.slides.pres.slides[idx].add_animation_triggered(obj, effect, ms, &trig) {
            mark_changed(app);
        } else {
            app.slides.undo.pop();
        }
        render(app);
        return;
    }
    let ai: usize = match arg.parse() {
        Ok(v) => v,
        Err(_) => return,
    };
    let Some(cur) = app.slides.pres.slides[idx].animations.get(ai).cloned() else { return };
    let mut next = cur.clone();
    match kind {
        "effect" => {
            if !strudel_core::slides::ANIM_EFFECTS.iter().any(|(id, _)| *id == value) {
                render(app);
                return;
            }
            next.effect = value.to_string();
        }
        "trigger" => {
            if !strudel_core::slides::ANIM_TRIGGERS.iter().any(|(id, _)| *id == value) {
                render(app);
                return;
            }
            next.trigger = value.to_string();
        }
        "dur" => match parse_secs_ms(value) {
            Some(ms) => next.duration = ms.clamp(100, 5000),
            None => {
                render(app);
                return;
            }
        },
        "delay" => match parse_secs_ms(value) {
            Some(ms) => next.delay = ms.clamp(0, 10_000),
            None => {
                render(app);
                return;
            }
        },
        _ => return,
    }
    if next == cur {
        render(app);
        return;
    }
    push_undo(&mut app.slides);
    stop_anim_silent(app);
    if let Some(a) = app.slides.pres.slides[idx].animations.get_mut(ai) {
        *a = next;
    }
    mark_changed(app);
    render(app);
}

/// Mousedown auf einen Balken oder dessen rechte Kante in der Zeitachse.
pub fn on_timeline_mousedown(app: &mut App, target: &Element, ev: &MouseEvent) -> bool {
    if app.slides.mode != PresentMode::Normal {
        return false;
    }
    if target.closest("#sl-timeline").ok().flatten().is_none() {
        return false;
    }
    let Some(bar) = target.closest("[data-tl-index]").ok().flatten() else { return false };
    let Some(track) = bar.closest(".sl-tl-track").ok().flatten() else { return false };
    let Some(index) = bar.get_attribute("data-tl-index").and_then(|v| v.parse::<usize>().ok()) else { return false };
    let mode: &'static str = if target.get_attribute("data-tl-handle").as_deref() == Some("dur") { "dur" } else { "move" };
    let w = track.client_width() as f64;
    let span: f64 = track.get_attribute("data-span").and_then(|v| v.parse().ok()).unwrap_or(4000.0);
    if w < 10.0 {
        return false;
    }
    let idx = active_slide(&app.slides);
    let Some((orig_delay, orig_dur)) = app.slides.pres.slides[idx].animations.get(index).map(|a| (a.delay, a.duration)) else { return false };
    stop_anim_silent(app);
    app.slides.tl_drag = Some(TimelineDrag {
        index,
        mode,
        start_x: ev.client_x() as f64,
        orig_delay,
        orig_dur,
        px_per_ms: w / span.max(1.0),
        undo_pushed: false,
    });
    true
}

/// Ziehen in der Zeitachse: Balken verschieben ändert die Verzögerung, die
/// rechte Kante ändert die Dauer (Raster 0,1 s).
pub fn on_timeline_move(app: &mut App, client_x: f64) {
    let Some(mut d) = app.slides.tl_drag.clone() else { return };
    let dx = client_x - d.start_x;
    let delta_ms = (dx / d.px_per_ms) as i64;
    let idx = active_slide(&app.slides);
    let Some(cur) = app.slides.pres.slides[idx].animations.get(d.index).cloned() else { return };
    let (new_delay, new_dur) = if d.mode == "dur" {
        (cur.delay, (((d.orig_dur as i64 + delta_ms).clamp(100, 5000) as u32) / 100) * 100)
    } else {
        ((((d.orig_delay as i64 + delta_ms).clamp(0, 10_000) as u32) / 100) * 100, cur.duration)
    };
    if new_delay == cur.delay && new_dur == cur.duration {
        return;
    }
    if !d.undo_pushed {
        push_undo(&mut app.slides);
        d.undo_pushed = true;
    }
    if let Some(a) = app.slides.pres.slides[idx].animations.get_mut(d.index) {
        a.delay = new_delay;
        a.duration = new_dur;
    }
    app.slides.tl_drag = Some(d);
    mark_changed(app);
    render(app);
}

pub fn on_timeline_end(app: &mut App) {
    app.slides.tl_drag = None;
}

fn add_shape(app: &mut App, kind: &str) {
    commit_text_edit(app);
    let st = &mut app.slides;
    let active = active_slide(st);
    push_undo(st);
    match st.pres.add_shape(active, kind) {
        Some(id) => {
            st.selected = Some(id);
            st.editing = None;
            mark_changed(app);
            refresh_thumbs(app);
            refresh_canvas(app);
            refresh_props(app);
            sync_toolbar(app);
        }
        None => {
            st.undo.pop();
            dom::toast("Form konnte nicht eingefügt werden.");
        }
    }
}

fn delete_selected(app: &mut App) {
    let st = &mut app.slides;
    let active = active_slide(st);
    let Some(id) = st.selected.take() else { return };
    push_undo(st);
    st.editing = None;
    st.pres.remove_object(active, id);
    mark_changed(app);
    refresh_thumbs(app);
    refresh_canvas(app);
    refresh_props(app);
    sync_toolbar(app);
}

fn duplicate_selected(app: &mut App) {
    let st = &mut app.slides;
    let active = active_slide(st);
    let Some(id) = st.selected else { return };
    push_undo(st);
    if let Some(new_id) = st.pres.duplicate_object(active, id) {
        st.selected = Some(new_id);
        st.editing = None;
        mark_changed(app);
        refresh_thumbs(app);
        refresh_canvas(app);
        refresh_props(app);
        sync_toolbar(app);
    } else {
        st.undo.pop();
    }
}

/// Strg+C: gewähltes Objekt in die interne Zwischenablage legen.
fn copy_selected(app: &mut App) {
    let st = &mut app.slides;
    let active = active_slide(st);
    let Some(id) = st.selected else {
        dom::toast("Bitte zuerst ein Objekt auf der Folie anklicken.");
        return;
    };
    if let Some(obj) = st.pres.find_object(active, id) {
        st.clip = Some(obj.clone());
        dom::toast("Objekt kopiert. Mit Strg+V auf einer Folie einfügen.");
    }
}

/// Ausschneiden: Objekt in die Zwischenablage legen und von der Folie entfernen.
fn cut_selected(app: &mut App) {
    if app.slides.selected.is_none() {
        dom::toast("Bitte zuerst ein Objekt auf der Folie anklicken.");
        return;
    }
    copy_selected(app);
    delete_selected(app);
    dom::toast("Objekt ausgeschnitten. Mit Strg+V auf einer Folie einfügen.");
}

/// Strg+V: Objekt aus der internen Zwischenablage auf der aktiven Folie einfügen.
fn paste_clip(app: &mut App) {
    let st = &mut app.slides;
    let active = active_slide(st);
    let Some(src) = st.clip.clone() else {
        dom::toast("Die Zwischenablage ist leer – bitte zuerst ein Objekt kopieren oder ausschneiden (Strg+C / Strg+X).");
        return;
    };
    push_undo(st);
    if let Some(new_id) = st.pres.paste_object(active, &src) {
        st.selected = Some(new_id);
        st.editing = None;
        mark_changed(app);
        refresh_thumbs(app);
        refresh_canvas(app);
        refresh_props(app);
        sync_toolbar(app);
    } else {
        st.undo.pop();
    }
}

/// "Speichern" (Strg+S): schreibt die Präsentation als .pptx.
fn save_file(app: &mut App) {
    save_with(app, "pptx");
}

/// Schreibt die Präsentation im gewählten Format: "pptx" (für andere
/// Büroprogramme) oder "json" (StrudelOffice-Datei .strudel.json).
fn save_with(app: &mut App, format: &str) {
    commit_text_edit(app);
    autosave(app);
    let base = crate::writer_ui::sanitize_filename(&app.slides.pres.title);
    app.slides.saved_label = "Lokal gespeichert".into();
    if format == "json" {
        let name = format!("{base}.strudel.json");
        dom::download(&name, "application/json", &app.slides.pres.to_json());
        dom::toast(&format!("„{name}“ wurde als StrudelOffice-Datei (.strudel.json) in den Download-Ordner gespeichert."));
    } else {
        let bytes = strudel_core::pptx::export_pptx(&app.slides.pres);
        let name = format!("{base}.pptx");
        dom::download_bytes(&name, strudel_core::MIME_PPTX, &bytes);
        let notes = strudel_core::pptx::export_notes(&app.slides.pres);
        let extra = if notes.is_empty() {
            String::new()
        } else {
            format!(" Nicht exportiert: {}.", notes.join("; "))
        };
        dom::toast(&format!("„{name}“ wurde als Slides-Präsentation (.pptx) in den Download-Ordner gespeichert.{extra}"));
    }
}

/// "Speichern unter": Dateiname und Format wählen, dann herunterladen.
pub fn ask_save_as(app: &mut App) {
    let title = app.slides.pres.title.clone();
    crate::push_modal(app, crate::Modal {
        title: "Speichern unter".into(),
        message: "Wählen Sie Namen und Format. Als Slides-Präsentation (.pptx) können Sie die Datei in anderen Büroprogrammen öffnen; als StrudelOffice-Datei (.strudel.json) nur in StrudelOffice.".into(),
        input: Some(title),
        formats: vec![
            ("pptx".into(), "Slides-Präsentation (.pptx) – für andere Büroprogramme".into()),
            ("json".into(), "StrudelOffice-Datei (.strudel.json) – nur für StrudelOffice".into()),
        ],
        placeholder: "Dateiname".into(),
        confirm_label: "Speichern".into(),
        action: "do:save-as".into(),
        cancel: true,
        danger: false,
    });
}

pub fn do_save_as(app: &mut App, value: &str, format: &str) {
    commit_text_edit(app);
    let base = value.trim().trim_end_matches(".pptx").trim_end_matches(".strudel.json").trim_end_matches(".json").trim();
    if base.is_empty() {
        return;
    }
    app.slides.pres.title = base.chars().take(80).collect();
    app.slides.tab = "start".into();
    save_with(app, format);
    render(app);
}

/// A .pptx file was imported: take over the presentation and say what was left out.
pub fn on_imported(app: &mut App, name: &str, mut pres: Presentation, note: &str) {
    pres.i18n_sample = Some(crate::i18n::USER_CONTENT_TAG.to_string());
    let st = &mut app.slides;
    st.pres = pres;
    st.active = 0;
    st.selected = None;
    st.editing = None;
    st.undo.clear();
    st.redo.clear();
    st.tab = "start".into();
    st.mode = PresentMode::Normal;
    st.saved_label = "Lokal gespeichert".into();
    st.anim_default = 700;
    st.anim_trigger = "click".into();
    autosave(app);
    render(app);
    dom::toast(&format!("„{name}“ importiert. {note}"));
}

pub fn on_file_loaded(app: &mut App, name: &str, content: &str) {
    match Presentation::from_json(content) {
        Ok(pres) => {
            let st = &mut app.slides;
            st.pres = pres;
            st.active = 0;
            st.selected = None;
            st.editing = None;
            st.undo.clear();
            st.redo.clear();
            st.tab = "start".into();
            st.mode = PresentMode::Normal;
            st.saved_label = "Lokal gespeichert".into();
            autosave(app);
            render(app);
            dom::toast(&format!("„{name}“ wurde geöffnet."));
        }
        Err(e) => crate::error_modal(app, "Datei konnte nicht geöffnet werden", &format!("„{name}“ konnte nicht geöffnet werden.\n\n{e}")),
    }
}

// ---------------------------------------------------------------------------
// Presentation mode
// ---------------------------------------------------------------------------

fn anim_css_name(effect: &str) -> &'static str {
    match effect {
        "appear" => "sl-appear",
        "fade-in" => "sl-fade-in",
        "fly-left" => "sl-fly-left",
        "fly-right" => "sl-fly-right",
        "fly-down" => "sl-fly-down",
        "fly-up" => "sl-fly-up",
        "fade-out" => "sl-fade-out",
        _ => "sl-disappear",
    }
}

/// Animationsvorschau im Bühnenbereich: alle Objekte mit ihren Zeitangaben
/// (Start = Verzögerung, Dauer) als CSS-Animationen.
fn playback_objects_html(slide: &Slide, scale: f64, sched: &[(u32, u32)]) -> String {
    let mut out = String::new();
    for obj in &slide.objects {
        let mut html = object_html(obj, scale, false, false, false);
        let mut anims: Vec<String> = Vec::new();
        for (i, a) in slide.animations.iter().enumerate() {
            if a.object != obj.id {
                continue;
            }
            let (start, dur) = sched.get(i).copied().unwrap_or((a.delay, a.duration));
            // Die erste Animation eines Objekts hält auch vor ihrem Start den Anfangszustand
            // ("both"): Objekte mit Eingang warten unsichtbar. Weitere Animationen desselben
            // Objekts nutzen "forwards", damit sie mit ihrem backwards-Füllzustand die
            // vorherige Animation nicht schon vor ihrem Start überschreiben.
            let fill = if anims.is_empty() { "both" } else { "forwards" };
            anims.push(format!("{} {}ms {}ms {}", anim_css_name(&a.effect), dur, start, fill));
        }
        if !anims.is_empty() {
            html = html.replacen("class=\"sl-obj", "class=\"sl-obj sl-anim", 1);
            html = html.replacen("style=\"", &format!("style=\"animation:{};", anims.join(", ")), 1);
        }
        out.push_str(&html);
    }
    out
}

/// Objects of a slide in presentation mode at a given animation step.
/// Objects with a pending entrance animation are left out; the animation that
/// just ran gets its CSS classes and duration so it plays in the browser.
fn present_objects_html(slide: &Slide, scale: f64, step: usize, instant: bool, animating: bool) -> String {
    let plays = slide.objects_at_ex(step, animating);
    let mut out = String::new();
    for obj in &slide.objects {
        let Some(p) = plays.iter().find(|p| p.id == obj.id) else { continue };
        if !p.visible {
            continue;
        }
        let mut html = object_html(obj, scale, false, false, false);
        if !instant
            && animating
            && !p.effect.is_empty()
            && strudel_core::slides::ANIM_EFFECTS.iter().any(|(id, _)| *id == p.effect)
        {
            let cls = format!(" sl-anim {} {}", if p.leaving { "sl-out" } else { "sl-in" }, anim_css_name(&p.effect));
            html = html.replacen("class=\"sl-obj", &format!("class=\"sl-obj{cls}"), 1);
            html = html.replacen("style=\"", &format!("style=\"--d:{}ms;", p.duration), 1);
        }
        out.push_str(&html);
    }
    out
}

pub fn enter_present(app: &mut App, from_start: bool) {
    commit_text_edit(app);
    let st = &mut app.slides;
    st.mode = PresentMode::Present;
    st.present_index = if from_start { 0 } else { active_slide(st) };
    st.present_step = 0;
    st.present_instant = false;
    st.present_animating = false;
    render_present(app);
    if let Some(el) = dom::doc().document_element() {
        let _ = el.request_fullscreen();
    }
}

pub fn exit_present(app: &mut App) {
    if app.slides.mode != PresentMode::Present {
        return;
    }
    app.slides.mode = PresentMode::Normal;
    dom::set_html("present-root", "");
    let d = dom::doc();
    if d.fullscreen_element().is_some() {
        let _ = d.exit_fullscreen();
    }
    refresh_canvas(app);
}

/// After the running animation has ended: redraw the slide in its final state.
/// An object whose exit animation just finished is then removed from the DOM
/// (it does not stay behind with opacity 0).
fn schedule_settle(delay_ms: i32) {
    let cb = Closure::once_into_js(move || {
        crate::with_app(|app| {
            if app.slides.mode == PresentMode::Present {
                app.slides.present_animating = false;
                render_present(app);
            }
        });
    });
    if let Some(win) = web_sys::window() {
        let _ = win.set_timeout_with_callback_and_timeout_and_arguments_0(cb.unchecked_ref(), delay_ms);
    }
}

fn present_next(app: &mut App) {
    let len = app.slides.pres.slides.len();
    if app.slides.present_index < len {
        // First play the next click step of this slide (the clicked animation
        // and all that run with or after it), then go on.
        let idx = app.slides.present_index;
        let (total, anim) = {
            let sl = &app.slides.pres.slides[idx];
            (sl.animations.len(), sl.animations.clone())
        };
        if app.slides.present_step < total {
            let step = app.slides.pres.slides[idx].next_step(app.slides.present_step);
            app.slides.present_step = step;
            app.slides.present_instant = false;
            // Effects without a visible run (appear/disappear) settle at once;
            // fly/fade effects run and settle after their duration.
            let run = step > 0 && step <= anim.len() && !matches!(anim[step - 1].effect.as_str(), "appear" | "disappear");
            app.slides.present_animating = run;
            render_present(app);
            if run {
                schedule_settle(anim[step - 1].duration as i32 + 90);
            }
            return;
        }
    }
    if app.slides.present_index + 1 < len {
        app.slides.present_index += 1;
    } else {
        app.slides.present_index = len;
    }
    app.slides.present_step = 0;
    app.slides.present_instant = false;
    app.slides.present_animating = false;
    render_present(app);
}

fn present_prev(app: &mut App) {
    let len = app.slides.pres.slides.len();
    if len == 0 {
        return;
    }
    if app.slides.present_index >= len {
        // From the end screen back to the last slide, all animations done.
        app.slides.present_index = len - 1;
        app.slides.present_step = app.slides.pres.slides[len - 1].animations.len();
        app.slides.present_instant = true;
        render_present(app);
        return;
    }
    if app.slides.present_step > 0 {
        let idx = app.slides.present_index;
        app.slides.present_step = app.slides.pres.slides[idx].prev_step(app.slides.present_step);
        app.slides.present_instant = true;
        app.slides.present_animating = false;
        render_present(app);
        return;
    }
    if app.slides.present_index == 0 {
        return;
    }
    app.slides.present_index = (app.slides.present_index - 1).min(len - 1);
    app.slides.present_step = app.slides.pres.slides[app.slides.present_index].animations.len();
    app.slides.present_instant = true;
    render_present(app);
}

pub fn render_present(app: &App) {
    let st = &app.slides;
    if st.mode != PresentMode::Present {
        dom::set_html("present-root", "");
        return;
    }
    let win_w: f64 = dom::win().inner_width().ok().and_then(|v| v.as_f64()).unwrap_or(1280.0);
    let win_h: f64 = dom::win().inner_height().ok().and_then(|v| v.as_f64()).unwrap_or(720.0);
    let len = st.pres.slides.len();
    let tr = strudel_core::slides::valid_transition(&st.pres.transition);
    let html = if st.present_index >= len {
        r##"<div class="sl-present"><div class="sl-present-end" data-action="slides:present:exit"><div>Ende der Präsentation</div><div class="sl-present-sub">Klicken oder Esc zum Beenden</div></div></div>"##.to_string()
    } else {
        let pres = &st.pres;
        let slide = &pres.slides[st.present_index];
        let t = pres.theme();
        let notes_h = if st.show_notes { 118.0 } else { 0.0 };
        let scale = (((win_w - 24.0) / pres.width as f64).min((win_h - 44.0 - notes_h) / pres.height as f64)).clamp(0.1, 4.0);
        let w = pres.width as f64 * scale;
        let h = pres.height as f64 * scale;
        let notes = if st.show_notes {
            let text = if slide.notes.trim().is_empty() {
                crate::i18n::tr("(keine Notizen zu dieser Folie)")
            } else {
                esc(slide.notes.trim()).replace('\n', "<br>")
            };
            format!("<div class=\"sl-present-notes\" data-action=\"slides:present:noop\"><b>Notizen</b><span data-i18n=\"off\">{text}</span></div>")
        } else {
            String::new()
        };
        let lang = crate::i18n::current();
        let anim = if slide.animations.is_empty() {
            String::new()
        } else {
            let step = st.present_step.min(slide.animations.len()).to_string();
            let total = slide.animations.len().to_string();
            format!(" {}", strudel_core::i18n::format_template(lang, "· Animation {} von {}", &[&step, &total]))
        };
        let idx_s = (st.present_index + 1).to_string();
        let len_s = len.to_string();
        let hint = strudel_core::i18n::format_template(
            lang,
            "Folie {} / {} · N = Notizen{} · Esc beendet · ← → blättern",
            &[&idx_s, &len_s, &anim],
        );
        format!(
            "<div class=\"sl-present\" data-action=\"slides:present:next\"><div class=\"sl-present-prev\" data-action=\"slides:present:prev\"></div><div class=\"sl-present-slide{trcls}\" style=\"width:{w:.1}px;height:{h:.1}px;{bg}\">{decor}{objects}</div>{notes}<div class=\"sl-present-hint\" data-i18n=\"off\">{hint}</div></div>",
            trcls = if tr == "none" { String::new() } else { format!(" sl-tr-{tr}") },
            bg = slide_bg_css(slide, pres),
            decor = decor_html(t),
            objects = present_objects_html(slide, scale, st.present_step, st.present_instant, st.present_animating),
            notes = notes,
            hint = esc(&hint),
        )
    };
    dom::set_html("present-root", &html);
}

// ---------------------------------------------------------------------------
// Event handlers
// ---------------------------------------------------------------------------

pub fn on_change(app: &mut App, field: &str, value: &str) {
    match field {
        "sl-anim-trigger" => {
            let trig = if strudel_core::slides::ANIM_TRIGGERS.iter().any(|(id, _)| *id == value) { value.to_string() } else { "click".to_string() };
            app.slides.anim_trigger = trig.clone();
            if let Some(id) = app.slides.selected {
                let idx = active_slide(&app.slides);
                let old = app.slides.pres.slides[idx].animations.iter().rev().find(|a| a.object == id).map(|a| a.trigger.clone());
                if old.is_some() && old.as_deref() != Some(trig.as_str()) {
                    push_undo(&mut app.slides);
                    if let Some(a) = app.slides.pres.slides[idx].animations.iter_mut().rev().find(|a| a.object == id) {
                        a.trigger = trig.clone();
                    }
                    mark_changed(app);
                    render(app);
                }
            }
        }
        "sl-anim-dur" => {
            let ms = value.trim().parse::<u32>().unwrap_or(700).clamp(100, 5000);
            app.slides.anim_default = ms;
            if let Some(id) = app.slides.selected {
                let idx = active_slide(&app.slides);
                let old = app.slides.pres.slides[idx].animations.iter().rev().find(|a| a.object == id).map(|a| a.duration);
                if old.is_some() && old != Some(ms) {
                    push_undo(&mut app.slides);
                    if let Some(a) = app.slides.pres.slides[idx].animations.iter_mut().rev().find(|a| a.object == id) {
                        a.duration = ms;
                    }
                    mark_changed(app);
                    render(app);
                }
            }
        }
        "sl-font" => {
            let v = value.trim().to_string();
            set_text_attr(app, |k| {
                if let ShapeKind::Text { font, own_font, .. } = k {
                    *font = v;
                    *own_font = true;
                }
            });
        }
        "sl-size" => {
            if let Ok(sz) = value.trim().parse::<f32>() {
                set_text_attr(app, |k| {
                    if let ShapeKind::Text { size, .. } = k {
                        *size = sz.clamp(8.0, 200.0);
                    }
                });
            }
        }
        "sl-color" => {
            let c = hex_or(value, "#000000");
            set_text_attr(app, |k| {
                if let ShapeKind::Text { color, own_color, .. } = k {
                    *color = c.clone();
                    *own_color = true;
                }
            });
        }
        "sl-fill" => {
            let c = hex_or(value, "#ffffff");
            shape_selected(app, |obj| {
                if !obj.is_text() {
                    obj.fill = Some(c.clone());
                }
            });
        }
        "sl-line" => {
            let c = hex_or(value, "#000000");
            shape_selected(app, |obj| {
                if !obj.is_text() {
                    obj.line = Some(c.clone());
                }
            });
        }
        "sl-prop:x" | "sl-prop:y" | "sl-prop:w" | "sl-prop:h" => {
            let Ok(v) = value.trim().replace(',', ".").parse::<f32>() else { return };
            let Some(id) = app.slides.selected else { return };
            let active = active_slide(&app.slides);
            let Some(obj) = app.slides.pres.find_object(active, id).cloned() else { return };
            let (mut x, mut y, mut w, mut h) = (obj.x, obj.y, obj.w, obj.h);
            match field {
                "sl-prop:x" => x = v,
                "sl-prop:y" => y = v,
                "sl-prop:w" => w = v,
                "sl-prop:h" => h = v,
                _ => {}
            }
            push_undo(&mut app.slides);
            app.slides.pres.set_bounds(active, id, x, y, w, h);
            if let Some(obj) = app.slides.pres.find_object_mut(active, id) {
                if let ShapeKind::Text { role_is_title, role_is_body, own_rect, .. } = &mut obj.kind {
                    if *role_is_title || *role_is_body {
                        *own_rect = true;
                    }
                }
            }
            mark_changed(app);
            refresh_canvas(app);
            refresh_props(app);
            refresh_thumbs(app);
        }
        "sl-prop:textcolor" => {
            let c = hex_or(value, "#262626");
            set_text_attr(app, |k| {
                if let ShapeKind::Text { color, own_color, .. } = k {
                    *color = c.clone();
                    *own_color = true;
                }
            });
        }
        "sl-prop:fontsize" => {
            if let Ok(sz) = value.trim().parse::<f32>() {
                set_text_attr(app, |k| {
                    if let ShapeKind::Text { size, .. } = k {
                        *size = sz.clamp(8.0, 200.0);
                    }
                });
            }
        }
        "sl-prop:fill" => {
            let c = hex_or(value, "#ffffff");
            shape_selected(app, |obj| obj.fill = Some(c.clone()));
        }
        "sl-prop:line" => {
            let c = hex_or(value, "#888888");
            shape_selected(app, |obj| obj.line = Some(c.clone()));
        }
        "sl-prop:radius" => {
            if let Ok(r) = value.trim().parse::<f32>() {
                shape_selected(app, |obj| {
                    if let ShapeKind::Rect { radius } = &mut obj.kind {
                        *radius = r.clamp(0.0, 300.0);
                    }
                });
            }
        }
        "sl-handout-n" => {
            app.slides.handout_per = match value.trim() {
                "1" => 1,
                "2" => 2,
                "6" => 6,
                _ => 4,
            };
            if dom::qs("#print-root .print-preview").is_some() {
                app.slides.print_mode = "handout".into();
                crate::print_ui::open(app);
            }
            render(app);
        }
        "sl-bg" => {
            let c = hex_or(value, "#ffffff");
            let st = &mut app.slides;
            let active = active_slide(st);
            push_undo(st);
            st.pres.slides[active].background = Some(c);
            mark_changed(app);
            refresh_canvas(app);
            refresh_thumbs(app);
            refresh_props(app);
        }
        _ if field.starts_with("sl-master:") => {
            let live = app.slides.master_live;
            if !live {
                master_change(app, field, value, true, false);
            } else {
                // Ende einer Live-Farbwahl: Wert ist schon gesetzt, Schritt nicht doppelt vormerken.
                app.slides.master_live = false;
                master_change(app, field, value, false, false);
            }
        }
        _ if field.starts_with("sl-tl:") => tl_change(app, field, value),
        "sl-notes" => {
            let st = &mut app.slides;
            let active = active_slide(st);
            st.pres.slides[active].notes = value.to_string();
            mark_changed(app);
        }
        "sl-textedit" => {
            // Committed on blur/change.
            commit_text_edit(app);
        }
        _ => {}
    }
}

pub fn on_notes_input(app: &mut App, value: &str) {
    let st = &mut app.slides;
    let active = active_slide(st);
    st.pres.slides[active].notes = value.to_string();
    st.saved_label = "Ungespeicherte Änderung".into();
    autosave(app);
}

pub fn on_dblclick(app: &mut App, target: &Element) {
    if app.view != View::Slides || app.slides.mode != PresentMode::Normal {
        return;
    }
    if target.closest(".sl-thumb-wrap").ok().flatten().is_some() {
        return;
    }
    if let Some(obj_el) = target.closest("#sl-canvas .sl-obj").ok().flatten() {
        if let Some(id) = obj_el.get_attribute("data-object").and_then(|v| v.parse::<u32>().ok()) {
            let is_text = app.slides.pres.find_object(app.slides.active, id).map(|o| o.is_text()).unwrap_or(false);
            if is_text {
                start_text_edit(app, id);
            }
        }
    }
}

/// Select the slide object under the pointer for the context menu (no drag).
pub fn ctx_select(app: &mut App, target: &Element) -> bool {
    if app.slides.mode != PresentMode::Normal || app.slides.editing.is_some() {
        return false;
    }
    if let Some(obj_el) = target.closest(".sl-canvas .sl-obj").ok().flatten() {
        if let Some(id) = obj_el.get_attribute("data-object").and_then(|v| v.parse::<u32>().ok()) {
            app.slides.selected = Some(id);
            refresh_canvas(app);
            refresh_props(app);
            sync_toolbar(app);
            return true;
        }
    }
    false
}

pub fn on_stage_mousedown(app: &mut App, target: &Element, ev: &MouseEvent) -> bool {
    if app.slides.mode != PresentMode::Normal || app.slides.editing.is_some() {
        return false;
    }
    if target.closest("#sl-stage").ok().flatten().is_none() {
        return false;
    }
    if let Some(obj_el) = target.closest(".sl-obj").ok().flatten() {
        let Some(id) = obj_el.get_attribute("data-object").and_then(|v| v.parse::<u32>().ok()) else { return false };
        let handle = target.closest(".sl-handle").ok().flatten().and_then(|h| h.get_attribute("data-handle"));
        let handle_static: Option<&'static str> = match handle.as_deref() {
            Some("nw") => Some("nw"),
            Some("n") => Some("n"),
            Some("ne") => Some("ne"),
            Some("e") => Some("e"),
            Some("se") => Some("se"),
            Some("s") => Some("s"),
            Some("sw") => Some("sw"),
            Some("w") => Some("w"),
            _ => None,
        };
        app.slides.selected = Some(id);
        refresh_canvas(app);
        refresh_props(app);
        sync_toolbar(app);
        let active = active_slide(&app.slides);
        let Some(obj) = app.slides.pres.find_object(active, id) else { return true };
        let scale = app.slides.canvas_scale.max(0.05);
        app.slides.drag = Some(DragState {
            object: id,
            handle: handle_static,
            start_x: ev.client_x() as f64,
            start_y: ev.client_y() as f64,
            orig: (obj.x, obj.y, obj.w, obj.h),
            cur: (obj.x, obj.y, obj.w, obj.h),
            moved: false,
            scale,
            undo_pushed: false,
        });
        ev.prevent_default();
        return true;
    }
    // Click on empty canvas area: deselect.
    if app.slides.selected.is_some() {
        app.slides.selected = None;
        refresh_canvas(app);
        refresh_props(app);
        sync_toolbar(app);
    }
    false
}

pub fn on_drag_move(app: &mut App, client_x: f64, client_y: f64) {
    let Some(mut d) = app.slides.drag.clone() else { return };
    let dx = ((client_x - d.start_x) / d.scale) as f32;
    let dy = ((client_y - d.start_y) / d.scale) as f32;
    if !d.moved && dx.abs() < 0.6 && dy.abs() < 0.6 {
        return;
    }
    d.moved = true;
    if !d.undo_pushed {
        push_undo(&mut app.slides);
        d.undo_pushed = true;
    }
    let (ox, oy, ow, oh) = d.orig;
    let (pw, ph) = (app.slides.pres.width, app.slides.pres.height);
    let (mut nx, mut ny, mut nw, mut nh) = (ox, oy, ow, oh);
    match d.handle {
        None => {
            nx = (ox + dx).clamp(0.0, (pw - ow).max(0.0));
            ny = (oy + dy).clamp(0.0, (ph - oh).max(0.0));
        }
        Some(h) => {
            if h.contains('e') {
                nw = (ow + dx).clamp(16.0, pw - ox);
            }
            if h.contains('s') {
                nh = (oh + dy).clamp(8.0, ph - oy);
            }
            if h.contains('w') {
                let new_x = (ox + dx).clamp(0.0, ox + ow - 16.0);
                nw = ox + ow - new_x;
                nx = new_x;
            }
            if h.contains('n') {
                let new_y = (oy + dy).clamp(0.0, oy + oh - 8.0);
                nh = oy + oh - new_y;
                ny = new_y;
            }
            if ow.max(nw) < 16.0 {
                nw = 16.0;
            }
        }
    }
    d.cur = (nx, ny, nw, nh);
    app.slides.drag = Some(d.clone());
    let s = d.scale;
    if let Some(el) = dom::qs(&format!("#sl-canvas .sl-obj[data-object=\"{}\"]", d.object)) {
        if let Some(el) = el.dyn_ref::<HtmlElement>() {
            let st = el.style();
            let _ = st.set_property("left", &format!("{:.2}px", nx as f64 * s));
            let _ = st.set_property("top", &format!("{:.2}px", ny as f64 * s));
            let _ = st.set_property("width", &format!("{:.2}px", nw as f64 * s));
            let _ = st.set_property("height", &format!("{:.2}px", nh as f64 * s));
        }
    }
}

pub fn on_drag_end(app: &mut App) {
    let Some(d) = app.slides.drag.take() else { return };
    if !d.moved {
        return;
    }
    let active = active_slide(&app.slides);
    let (x, y, w, h) = d.cur;
    app.slides.pres.set_bounds(active, d.object, x, y, w, h);
    if let Some(obj) = app.slides.pres.find_object_mut(active, d.object) {
        if let ShapeKind::Text { role_is_title, role_is_body, own_rect, .. } = &mut obj.kind {
            if *role_is_title || *role_is_body {
                *own_rect = true;
            }
        }
    }
    mark_changed(app);
    refresh_canvas(app);
    refresh_thumbs(app);
    refresh_props(app);
}

// ---------------------------------------------------------------------------
// Actions
// ---------------------------------------------------------------------------

pub fn action(app: &mut App, rest: &str) {
    if let Some(tab) = rest.strip_prefix("tab:") {
        commit_text_edit(app);
        app.slides.tab = tab.to_string();
        render(app);
        return;
    }
    if let Some(idx) = rest.strip_prefix("slide:") {
        if let Ok(i) = idx.parse::<usize>() {
            if app.slides.anim_playing {
                app.slides.anim_playing = false;
                app.slides.anim_play_id = app.slides.anim_play_id.wrapping_add(1);
            }
            select_slide(app, i);
            return;
        }
    }
    match rest {
        "new" => {
            app.slides = SlidesState::blank();
            autosave(app);
            render(app);
            dom::toast("Neue Präsentation mit einer Titelfolie.");
        }
        "save" => save_file(app),
        "save-as" => ask_save_as(app),
        "open" => dom::pick_file(".json,.strudel,application/json"),
        "slide:new" => {
            let layout = SlideLayout::from_id(&dom::input_value("sl-layout")).unwrap_or(SlideLayout::TitleContent);
            new_slide(app, layout);
        }
        "slide:dup" => {
            commit_text_edit(app);
            let st = &mut app.slides;
            push_undo(st);
            let active = active_slide(st);
            match st.pres.duplicate_slide(active) {
                Ok(i) => {
                    st.active = i;
                    st.selected = None;
                    mark_changed(app);
                    render(app);
                }
                Err(e) => {
                    st.undo.pop();
                    dom::toast(&e);
                }
            }
        }
        "slide:del" => {
            commit_text_edit(app);
            let st = &mut app.slides;
            let active = active_slide(st);
            push_undo(st);
            match st.pres.remove_slide(active) {
                Ok(()) => {
                    st.active = active.min(st.pres.slides.len() - 1);
                    st.selected = None;
                    mark_changed(app);
                    render(app);
                }
                Err(e) => {
                    st.undo.pop();
                    dom::toast(&e);
                }
            }
        }
        "slide:up" => {
            commit_text_edit(app);
            let st = &mut app.slides;
            let active = active_slide(st);
            if active > 0 {
                push_undo(st);
                if st.pres.move_slide(active, active - 1) {
                    st.active = active - 1;
                    mark_changed(app);
                    render(app);
                }
            }
        }
        "slide:down" => {
            commit_text_edit(app);
            let st = &mut app.slides;
            let active = active_slide(st);
            if active + 1 < st.pres.slides.len() {
                push_undo(st);
                if st.pres.move_slide(active, active + 1) {
                    st.active = active + 1;
                    mark_changed(app);
                    render(app);
                }
            }
        }
        "bold" => set_text_attr(app, |k| {
            if let ShapeKind::Text { bold, .. } = k {
                *bold = !*bold;
            }
        }),
        "italic" => set_text_attr(app, |k| {
            if let ShapeKind::Text { italic, .. } = k {
                *italic = !*italic;
            }
        }),
        "underline" => set_text_attr(app, |k| {
            if let ShapeKind::Text { underline, .. } = k {
                *underline = !*underline;
            }
        }),
        "notes" => {
            commit_text_edit(app);
            app.slides.show_notes = !app.slides.show_notes;
            render(app);
        }
        "image" => dom::pick_image(),
        "anim:appear" | "anim:fade-in" | "anim:fly-left" | "anim:fly-right" | "anim:fly-down" | "anim:fly-up" | "anim:fade-out" | "anim:disappear" => {
            add_animation_action(app, rest.strip_prefix("anim:").unwrap_or("appear"));
        }
        "anim:panel" => {
            commit_text_edit(app);
            app.slides.anim_panel = !app.slides.anim_panel;
            if !app.slides.anim_panel {
                app.slides.anim_playing = false;
                app.slides.anim_play_id = app.slides.anim_play_id.wrapping_add(1);
            }
            render(app);
        }
        "anim:play" => anim_play(app),
        "anim:stop" => anim_stop(app),
        "tl:bar" => {}
        "present:noop" => {}
        "obj:front" => {
            let st = &mut app.slides;
            let active = active_slide(st);
            if let Some(id) = st.selected {
                push_undo(st);
                if !st.pres.bring_to_front(active, id) {
                    st.undo.pop();
                } else {
                    mark_changed(app);
                    refresh_canvas(app);
                    refresh_thumbs(app);
                }
            }
        }
        "obj:forward" => {
            let st = &mut app.slides;
            let active = active_slide(st);
            if let Some(id) = st.selected {
                push_undo(st);
                if !st.pres.bring_forward(active, id) {
                    st.undo.pop();
                } else {
                    mark_changed(app);
                    refresh_canvas(app);
                    refresh_thumbs(app);
                }
            }
        }
        "obj:back" => {
            let st = &mut app.slides;
            let active = active_slide(st);
            if let Some(id) = st.selected {
                push_undo(st);
                if !st.pres.send_to_back(active, id) {
                    st.undo.pop();
                } else {
                    mark_changed(app);
                    refresh_canvas(app);
                    refresh_thumbs(app);
                }
            }
        }
        "obj:backward" => {
            let st = &mut app.slides;
            let active = active_slide(st);
            if let Some(id) = st.selected {
                push_undo(st);
                if !st.pres.send_backward(active, id) {
                    st.undo.pop();
                } else {
                    mark_changed(app);
                    refresh_canvas(app);
                    refresh_thumbs(app);
                }
            }
        }
        "obj:dup" => duplicate_selected(app),
        "obj:del" => delete_selected(app),
        "bg:reset" => {
            let st = &mut app.slides;
            let active = active_slide(st);
            if st.pres.slides[active].background.is_some() {
                push_undo(st);
                st.pres.slides[active].background = None;
                mark_changed(app);
                refresh_canvas(app);
                refresh_thumbs(app);
                refresh_props(app);
            }
        }
        "find" => find_open(app),
        "find-next" => find_next(app, false),
        "find-prev" => find_next(app, true),
        "find-close" => find_close(app),
        "replace-one" => replace_one(app),
        "replace-all" => replace_all(app),
        "copy" => {
            commit_text_edit(app);
            copy_selected(app);
        }
        "cut" => {
            commit_text_edit(app);
            cut_selected(app);
        }
        "paste" => {
            commit_text_edit(app);
            paste_clip(app);
        }
        "undo" => undo(app),
        "redo" => redo(app),
        "sidebar" => {
            commit_text_edit(app);
            app.slides.props_open = !app.slides.props_open;
            render(app);
        }
        "zoom-in" => {
            app.slides.zoom = (app.slides.zoom + 0.1).min(2.0);
            apply_zoom(app);
        }
        "zoom-out" => {
            app.slides.zoom = (app.slides.zoom - 0.1).max(0.5);
            apply_zoom(app);
        }
        "zoom-fit" => {
            app.slides.zoom = 1.0;
            apply_zoom(app);
        }
        "master:open" => {
            commit_text_edit(app);
            app.slides.master_open = true;
            app.slides.master_live = false;
            render(app);
            render_master_ui(app);
        }
        "master:close" => {
            app.slides.master_open = false;
            app.slides.master_live = false;
            render_master_ui(app);
        }
        "master:reset" => {
            commit_text_edit(app);
            if !app.slides.pres.master.is_empty() {
                push_undo(&mut app.slides);
                app.slides.pres.reset_master();
                mark_changed(app);
                refresh_thumbs(app);
                refresh_canvas(app);
                refresh_props(app);
                sync_toolbar(app);
                refresh_status(app);
                render_master_ui(app);
                dom::toast("Folienmaster zurückgesetzt: Es gelten wieder die Werte des Designs.");
            }
        }
        "master:bg-image" => dom::pick_image(),
        "master:bg-image-clear" => {
            if app.slides.pres.master.bg_image.is_some() {
                push_undo(&mut app.slides);
                app.slides.pres.master.bg_image = None;
                mark_changed(app);
                refresh_thumbs(app);
                refresh_canvas(app);
                refresh_props(app);
                refresh_status(app);
                render_master_ui(app);
            }
        }
        "print:mode:slides" | "print:mode:handout" | "print:mode:notes" => {
            commit_text_edit(app);
            app.slides.print_mode = rest.rsplit(':').next().unwrap_or("slides").to_string();
            crate::print_ui::open(app);
        }
        "view:normal" => exit_present(app),
        "present:start" => enter_present(app, true),
        "present:current" => enter_present(app, false),
        "present:next" => present_next(app),
        "present:prev" => present_prev(app),
        "present:exit" => exit_present(app),
        _ => {
            if let Some(tail) = rest.strip_prefix("anim:up:") {
                let i: usize = tail.parse().unwrap_or(usize::MAX);
                anim_move(app, i, -1);
            } else if let Some(tail) = rest.strip_prefix("anim:down:") {
                let i: usize = tail.parse().unwrap_or(usize::MAX);
                anim_move(app, i, 1);
            } else if let Some(tail) = rest.strip_prefix("anim:del:") {
                let i: usize = tail.parse().unwrap_or(usize::MAX);
                anim_delete(app, i);
            } else if let Some(layout) = rest.strip_prefix("slide:new:") {
                new_slide(app, SlideLayout::from_id(layout).unwrap_or(SlideLayout::TitleContent));
            } else if let Some(shape) = rest.strip_prefix("shape:") {
                add_shape(app, shape);
            } else if let Some(id) = rest.strip_prefix("theme:") {
                commit_text_edit(app);
                let st = &mut app.slides;
                if st.pres.theme != id && THEMES.iter().any(|t| t.id == id) {
                    push_undo(st);
                    st.pres.apply_theme(id);
                    mark_changed(app);
                    render(app);
                }
            } else if let Some(a) = rest.strip_prefix("align:") {
                let al = match a {
                    "center" => Align::Center,
                    "right" => Align::Right,
                    _ => Align::Left,
                };
                set_text_attr(app, |k| {
                    if let ShapeKind::Text { align, .. } = k {
                        *align = al;
                    }
                });
            } else if let Some(v) = rest.strip_prefix("valign:") {
                let va = match v {
                    "middle" => VAlign::Middle,
                    "bottom" => VAlign::Bottom,
                    _ => VAlign::Top,
                };
                set_text_attr(app, |k| {
                    if let ShapeKind::Text { valign, .. } = k {
                        *valign = va;
                    }
                });
            } else if let Some(t) = rest.strip_prefix("transition:") {
                let st = &mut app.slides;
                st.pres.transition = strudel_core::slides::valid_transition(t);
                mark_changed(app);
                sync_toolbar(app);
                refresh_status(app);
            }
        }
    }
}

fn undo(app: &mut App) {
    if crate::collab::intercept_undo(app, false) {
        return;
    }
    commit_text_edit(app);
    let Some((pres, active, selected)) = app.slides.undo.pop() else { return };
    let current = (std::mem::replace(&mut app.slides.pres, pres), app.slides.active, app.slides.selected);
    app.slides.redo.push(current);
    app.slides.active = active.min(app.slides.pres.slides.len() - 1);
    app.slides.selected = selected.filter(|id| app.slides.pres.find_object(app.slides.active, *id).is_some());
    app.slides.editing = None;
    mark_changed(app);
    if app.slides.tab != "file" {
        render(app);
    }
}

fn redo(app: &mut App) {
    if crate::collab::intercept_undo(app, true) {
        return;
    }
    let Some((pres, active, selected)) = app.slides.redo.pop() else { return };
    let current = (std::mem::replace(&mut app.slides.pres, pres), app.slides.active, app.slides.selected);
    app.slides.undo.push(current);
    app.slides.active = active.min(app.slides.pres.slides.len() - 1);
    app.slides.selected = selected.filter(|id| app.slides.pres.find_object(app.slides.active, *id).is_some());
    app.slides.editing = None;
    mark_changed(app);
    if app.slides.tab != "file" {
        render(app);
    }
}

pub fn on_resize(app: &mut App) {
    if app.slides.mode == PresentMode::Present {
        render_present(app);
    } else if app.view == View::Slides && app.slides.tab != "file" {
        refresh_canvas(app);
    }
}

pub fn on_keydown(app: &mut App, ev: &web_sys::KeyboardEvent) -> bool {
    let key = ev.key();
    let k = key.to_ascii_lowercase();
    let ctrl = ev.ctrl_key() || ev.meta_key();
    if app.slides.mode == PresentMode::Present {
        match key.as_str() {
            "ArrowRight" | "ArrowDown" | " " | "PageDown" | "Enter" => {
                ev.prevent_default();
                present_next(app);
                return true;
            }
            "ArrowLeft" | "ArrowUp" | "PageUp" | "Backspace" => {
                ev.prevent_default();
                present_prev(app);
                return true;
            }
            "Escape" => {
                ev.prevent_default();
                exit_present(app);
                return true;
            }
            "Home" => {
                ev.prevent_default();
                app.slides.present_index = 0;
                app.slides.present_step = 0;
                app.slides.present_instant = false;
                render_present(app);
                return true;
            }
            "End" => {
                ev.prevent_default();
                let last = app.slides.pres.slides.len().saturating_sub(1);
                app.slides.present_index = last;
                app.slides.present_step = app.slides.pres.slides.get(last).map(|s| s.animations.len()).unwrap_or(0);
                app.slides.present_instant = true;
                render_present(app);
                return true;
            }
            "n" | "N" => {
                ev.prevent_default();
                app.slides.show_notes = !app.slides.show_notes;
                render_present(app);
                return true;
            }
            _ => return false,
        }
    }
    if app.slides.editing.is_some() {
        if key == "Escape" {
            ev.prevent_default();
            cancel_text_edit(app);
            return true;
        }
        if key == "Enter" && ctrl {
            ev.prevent_default();
            commit_text_edit(app);
            return true;
        }
        return false;
    }
    if ctrl && !ev.alt_key() {
        match k.as_str() {
            "h" | "f" => {
                ev.prevent_default();
                find_open(app);
                return true;
            }
            "s" => {
                ev.prevent_default();
                if ev.shift_key() {
                    ask_save_as(app);
                } else {
                    save_file(app);
                }
                return true;
            }
            "o" => {
                ev.prevent_default();
                dom::pick_file(".json,.strudel,application/json");
                return true;
            }
            "p" => {
                ev.prevent_default();
                crate::print_ui::open(app);
                return true;
            }
            "z" => {
                if !app.slides.undo.is_empty() {
                    ev.prevent_default();
                    if ev.shift_key() {
                        redo(app);
                    } else {
                        undo(app);
                    }
                    return true;
                }
            }
            "y" => {
                if !app.slides.redo.is_empty() {
                    ev.prevent_default();
                    redo(app);
                    return true;
                }
            }
            "d" => {
                ev.prevent_default();
                duplicate_selected(app);
                return true;
            }
            "c" => {
                ev.prevent_default();
                copy_selected(app);
                return true;
            }
            "x" => {
                ev.prevent_default();
                copy_selected(app);
                if app.slides.selected.is_some() {
                    delete_selected(app);
                }
                return true;
            }
            "v" => {
                ev.prevent_default();
                paste_clip(app);
                return true;
            }
            "b" => {
                ev.prevent_default();
                action(app, "bold");
                return true;
            }
            "i" => {
                ev.prevent_default();
                action(app, "italic");
                return true;
            }
            "u" => {
                ev.prevent_default();
                action(app, "underline");
                return true;
            }
            _ => {}
        }
    }
    if k == "f12" {
        ev.prevent_default();
        ask_save_as(app);
        return true;
    }
    match key.as_str() {
        "F5" => {
            ev.prevent_default();
            enter_present(app, !ev.shift_key());
            true
        }
        "Delete" | "Backspace" => {
            if app.slides.selected.is_some() {
                ev.prevent_default();
                delete_selected(app);
                return true;
            }
            false
        }
        "Escape" => {
            if app.slides.tab == "file" {
                app.slides.tab = "start".into();
                render(app);
                return true;
            }
            if app.slides.find_open {
                find_close(app);
                return true;
            }
            if app.slides.selected.is_some() {
                app.slides.selected = None;
                refresh_canvas(app);
                refresh_props(app);
                sync_toolbar(app);
                return true;
            }
            false
        }
        "Enter" | "F2" => {
            if app.slides.tab != "file" {
                if let Some(id) = app.slides.selected {
                    let is_text = app.slides.pres.find_object(app.slides.active, id).map(|o| o.is_text()).unwrap_or(false);
                    if is_text {
                        ev.prevent_default();
                        start_text_edit(app, id);
                        return true;
                    }
                }
            }
            false
        }
        "ArrowLeft" | "ArrowRight" | "ArrowUp" | "ArrowDown" => {
            if app.slides.tab == "file" || app.slides.selected.is_none() {
                return false;
            }
            let step = if ev.shift_key() { 10.0 } else { 1.0 };
            let (dx, dy) = match key.as_str() {
                "ArrowLeft" => (-step, 0.0),
                "ArrowRight" => (step, 0.0),
                "ArrowUp" => (0.0, -step),
                _ => (0.0, step),
            };
            let Some(id) = app.slides.selected else { return false };
            let active = active_slide(&app.slides);
            let Some(obj) = app.slides.pres.find_object(active, id).cloned() else { return false };
            push_undo(&mut app.slides);
            app.slides.pres.move_object(active, id, obj.x + dx, obj.y + dy);
            mark_changed(app);
            refresh_canvas(app);
            refresh_props(app);
            refresh_thumbs(app);
            ev.prevent_default();
            true
        }
        _ => false,
    }
}

pub fn ask_rename(app: &mut App) {
    let title = app.slides.pres.title.clone();
    push_modal(app, crate::Modal {
        title: "Präsentation umbenennen".into(),
        message: "Geben Sie einen neuen Namen für die Präsentation ein.".into(),
        input: Some(title),
        placeholder: "Präsentationsname".into(),
        confirm_label: "Umbenennen".into(),
        action: "do:rename".into(),
        formats: Vec::new(),
        cancel: true,
        danger: false,
    });
}

pub fn do_rename(app: &mut App, value: &str) {
    let name = value.trim();
    if name.is_empty() {
        return;
    }
    app.slides.pres.title = name.chars().take(80).collect();
    app.slides.tab = "start".into();
    render(app);
    autosave(app);
}

// ---------------------------------------------------------------------------
// Pictures, status-bar zoom and print
// ---------------------------------------------------------------------------

/// Called when the image picker returned a file (data URL).
pub fn on_image_loaded(app: &mut App, data_url: &str, natural_w: f32, natural_h: f32) {
    if app.view != View::Slides || !data_url.starts_with("data:image/") {
        return;
    }
    if app.slides.master_open {
        // Bild als Hintergrund des Folienmasters.
        push_undo(&mut app.slides);
        app.slides.pres.master.bg_image = Some(data_url.to_string());
        mark_changed(app);
        refresh_all(app);
        render_master_ui(app);
        dom::toast("Hintergrundbild für den Folienmaster gesetzt.");
        return;
    }
    if app.slides.editing.is_some() {
        commit_text_edit(app);
    }
    let slide = app.slides.active;
    push_undo(&mut app.slides);
    let Some(id) = app.slides.pres.add_picture(slide, data_url, natural_w, natural_h) else { return };
    app.slides.selected = Some(id);
    mark_changed(app);
    refresh_all(app);
    dom::toast("Bild eingefügt – ziehen zum Verschieben, an den Eckpunkten ziehen zum Skalieren.");
}

/// Live-Zoom, während der Regler in der Statuszeile gezogen wird.
pub fn set_zoom_live(app: &mut App, value: &str) {
    if let Ok(v) = value.trim().replace(',', ".").parse::<f64>() {
        app.slides.zoom = (v / 100.0).clamp(0.5, 2.0);
        apply_zoom(app);
    }
}

/// Printable pages for the print preview: one landscape page per slide.
// ---------------------------------------------------------------------------
// Suchen und Ersetzen über alle Folien
// ---------------------------------------------------------------------------

fn sl_find_bar_html(st: &SlidesState) -> String {
    format!(
        r##"<div class="sl-find w-find" id="sl-find" role="search" aria-label="Suchen und Ersetzen">
  <div class="w-find-row">
    <label class="w-find-lbl" for="sl-find-input">Suchen</label>
    <input id="sl-find-input" class="w-find-in" type="text" value="{q}" placeholder="Text auf allen Folien suchen" spellcheck="false" autocomplete="off">
    <button class="w-find-btn keep-focus" data-action="slides:find-next" title="Nächster Treffer (Enter im Suchfeld)">Weitersuchen</button>
    <button class="w-find-btn keep-focus" data-action="slides:find-prev" title="Vorheriger Treffer (Umschalt+Enter)">Zurück</button>
    <button class="w-find-x keep-focus" data-action="slides:find-close" title="Leiste schließen (Esc)">✕</button>
  </div>
  <div class="w-find-row">
    <label class="w-find-lbl" for="sl-replace-input">Ersetzen</label>
    <input id="sl-replace-input" class="w-find-in" type="text" value="{r}" placeholder="Neuer Text (leer = löschen)" spellcheck="false" autocomplete="off">
    <button class="w-find-btn keep-focus" data-action="slides:replace-one" title="Aktuellen Treffer ersetzen und zum nächsten springen">Ersetzen</button>
    <button class="w-find-btn keep-focus" data-action="slides:replace-all" title="Alle Treffer auf allen Folien ersetzen (mit Strg+Z rückgängig)">Alle ersetzen</button>
    <label class="w-find-chk" title="Groß- und Kleinschreibung beachten"><input type="checkbox" id="sl-find-case"> Groß/Klein</label>
    <span id="sl-find-info" class="w-find-info" aria-live="polite"></span>
  </div>
  <div class="w-find-hint">Kürzel: <b>Strg+H</b> öffnet Suchen und Ersetzen über alle Folien · <b>Enter</b> sucht weiter · <b>Esc</b> schließt. Der aktuelle Treffer wird auf der Folie gelb markiert.</div>
</div>"##,
        q = esc(&st.find_query),
        r = esc(&st.replace_query),
    )
}

fn sl_find_case() -> bool {
    dom::el_by_id::<HtmlInputElement>("sl-find-case").map(|i| i.checked()).unwrap_or(false)
}

fn sl_find_needle(app: &mut App) -> String {
    if dom::qs("#sl-find-input").is_some() {
        let v = dom::input_value("sl-find-input");
        if v != app.slides.find_query {
            app.slides.find_cur = None;
        }
        app.slides.find_query = v.clone();
        v
    } else {
        app.slides.find_query.clone()
    }
}

fn sl_find_replacement(app: &mut App) -> String {
    if dom::qs("#sl-replace-input").is_some() {
        let v = dom::input_value("sl-replace-input");
        app.slides.replace_query = v.clone();
        v
    } else {
        app.slides.replace_query.clone()
    }
}

/// Alle Treffer in Textobjekten: (Folie, Objekt-Index, Objekt-ID, Start, Ende, Nr. im Objekt).
fn sl_find_matches(pres: &Presentation, needle: &str, case: bool) -> Vec<(usize, usize, u32, usize, usize, usize)> {
    let fold = |c: char| if case { c } else { c.to_lowercase().next().unwrap_or(c) };
    let n_chars: Vec<char> = needle.chars().map(fold).collect();
    let mut out = Vec::new();
    if n_chars.is_empty() {
        return out;
    }
    for (si, slide) in pres.slides.iter().enumerate() {
        for (oi, obj) in slide.objects.iter().enumerate() {
            let ShapeKind::Text { text, .. } = &obj.kind else { continue };
            let hay: Vec<char> = text.chars().map(fold).collect();
            let n = n_chars.len();
            let mut i = 0;
            let mut ord = 0usize;
            while i + n <= hay.len() {
                if hay[i..i + n] == n_chars[..] {
                    out.push((si, oi, obj.id, i, i + n, ord));
                    ord += 1;
                    i += n;
                } else {
                    i += 1;
                }
            }
        }
    }
    out
}

/// Hebt den Treffer Nr. `ord` im Textobjekt `id` auf der Bühne gelb hervor (CSS Custom Highlight).
fn sl_highlight(id: u32, ord: usize) {
    let js = format!(
        "(function(){{try{{var inp=document.getElementById('sl-find-input');var chk=document.getElementById('sl-find-case');var needle=inp?inp.value:'';var cs=!!(chk&&chk.checked);if(window.CSS&&CSS.highlights)CSS.highlights.delete('so-find');if(!needle||!window.Highlight||!window.CSS||!CSS.highlights)return;var el=document.querySelector('#sl-canvas .sl-obj[data-object=\"{id}\"]');if(!el)return;var w=document.createTreeWalker(el,NodeFilter.SHOW_TEXT,null),nodes=[],lens=[],n;while((n=w.nextNode())){{nodes.push(n);lens.push(n.nodeValue.length);}}var full='';for(var i=0;i<nodes.length;i++)full+=nodes[i].nodeValue;var hay=cs?full:full.toLowerCase();var ndl=cs?needle:needle.toLowerCase();var pos=-1,from=0,k=-1;while(true){{pos=hay.indexOf(ndl,from);if(pos<0)break;k++;if(k==={ord})break;from=pos+ndl.length;}}if(pos<0)return;function loc(off){{var acc=0;for(var i=0;i<nodes.length;i++){{if(off<=acc+lens[i])return[nodes[i],off-acc];acc+=lens[i];}}return null;}}var a=loc(pos),b=loc(pos+ndl.length);if(!a||!b)return;var r=document.createRange();r.setStart(a[0],a[1]);r.setEnd(b[0],b[1]);CSS.highlights.set('so-find',new Highlight(r));}}catch(e){{}}}})()"
    );
    let _ = js_sys::eval(&js);
}

fn sl_clear_highlight() {
    let _ = js_sys::eval("(function(){try{if(window.CSS&&CSS.highlights)CSS.highlights.delete('so-find');}catch(e){}})()");
}

pub fn find_open(app: &mut App) {
    if app.slides.tab == "file" {
        app.slides.tab = "start".into();
    }
    commit_text_edit(app);
    let was = app.slides.find_open;
    app.slides.find_open = true;
    if !was || dom::qs("#sl-find").is_none() {
        render(app);
    }
    dom::focus_id("sl-find-input");
    if let Some(inp) = dom::el_by_id::<HtmlInputElement>("sl-find-input") {
        let _ = inp.select();
    }
}

pub fn find_close(app: &mut App) {
    if !app.slides.find_open {
        sl_clear_highlight();
        return;
    }
    app.slides.find_open = false;
    app.slides.find_cur = None;
    sl_clear_highlight();
    render(app);
}

/// Springt zum Treffer: Folie zeigen, Objekt markieren, Treffer gelb hervorheben.
fn sl_goto_match(app: &mut App, m: (usize, usize, u32, usize, usize, usize), total: usize, idx: usize) {
    let (si, oi, id, start, _end, ord) = m;
    app.slides.selected = Some(id);
    app.slides.editing = None;
    if si != app.slides.active {
        app.slides.active = si;
        if let Some(ta) = dom::el_by_id::<HtmlTextAreaElement>("sl-notes") {
            ta.set_value(&app.slides.pres.slides[si].notes);
        }
    }
    app.slides.find_cur = Some((si, oi, start));
    refresh_thumbs(app);
    refresh_canvas(app);
    refresh_props(app);
    sync_toolbar(app);
    refresh_status(app);
    sl_highlight(id, ord);
    dom::set_text("sl-find-info", &format!("Treffer {idx} von {total} (Folie {})", si + 1));
    dom::focus_id("sl-find-input");
}

/// Nächster (oder mit `backwards` vorheriger) Treffer; springt am Ende wieder nach vorn.
pub fn find_next(app: &mut App, backwards: bool) {
    if app.slides.tab == "file" {
        return;
    }
    sl_clear_highlight();
    let needle = sl_find_needle(app);
    if needle.is_empty() {
        dom::toast("Bitte zuerst einen Suchbegriff eingeben.");
        dom::focus_id("sl-find-input");
        return;
    }
    if app.slides.editing.is_some() {
        commit_text_edit(app);
    }
    let case = sl_find_case();
    let matches = sl_find_matches(&app.slides.pres, &needle, case);
    if matches.is_empty() {
        dom::set_text("sl-find-info", "0 Treffer");
        dom::toast(&format!("„{needle}“ wurde in der Präsentation nicht gefunden."));
        dom::focus_id("sl-find-input");
        return;
    }
    let cur = app.slides.find_cur;
    let hit_idx = if backwards {
        match cur {
            Some((cs, co, cst)) => matches.iter().rposition(|m| (m.0, m.1, m.3) < (cs, co, cst)).unwrap_or(matches.len() - 1),
            None => matches.len() - 1,
        }
    } else {
        match cur {
            Some((cs, co, cst)) => matches.iter().position(|m| (m.0, m.1, m.3) > (cs, co, cst)).unwrap_or(0),
            None => 0,
        }
    };
    let m = matches[hit_idx];
    sl_goto_match(app, m, matches.len(), hit_idx + 1);
}

/// Ersetzt Textzeichen `s..e` im Textobjekt `id` auf Folie `si`.
fn replace_in_object(pres: &mut Presentation, si: usize, id: u32, s: usize, e: usize, repl: &str) -> bool {
    let Some(obj) = pres.slides.get_mut(si).and_then(|sl| sl.objects.iter_mut().find(|o| o.id == id)) else { return false };
    let ShapeKind::Text { text, .. } = &mut obj.kind else { return false };
    let chars: Vec<char> = text.chars().collect();
    if s > e || e > chars.len() {
        return false;
    }
    let mut next: String = chars[..s].iter().collect();
    next.push_str(repl);
    next.extend(chars[e..].iter());
    *text = next;
    true
}

/// Ersetzt den nächsten Treffer (nach der aktuellen Position) und bleibt auf der Folie.
pub fn replace_one(app: &mut App) {
    if app.slides.tab == "file" {
        return;
    }
    let needle = sl_find_needle(app);
    if needle.is_empty() {
        dom::toast("Bitte zuerst einen Suchbegriff eingeben.");
        dom::focus_id("sl-find-input");
        return;
    }
    let repl = sl_find_replacement(app);
    if app.slides.editing.is_some() {
        commit_text_edit(app);
    }
    let case = sl_find_case();
    let matches = sl_find_matches(&app.slides.pres, &needle, case);
    if matches.is_empty() {
        dom::set_text("sl-find-info", "0 Treffer");
        dom::toast(&format!("„{needle}“ wurde in der Präsentation nicht gefunden."));
        return;
    }
    let cur = app.slides.find_cur;
    let hit_idx = match cur {
        Some((cs, co, cst)) => matches.iter().position(|m| (m.0, m.1, m.3) > (cs, co, cst)).unwrap_or(0),
        None => 0,
    };
    let (si, oi, id, s, e, _ord) = matches[hit_idx];
    push_undo(&mut app.slides);
    let ok = replace_in_object(&mut app.slides.pres, si, id, s, e, &repl);
    if !ok {
        app.slides.undo.pop();
        return;
    }
    sl_clear_highlight();
    app.slides.find_cur = Some((si, oi, s + repl.chars().count()));
    app.slides.selected = Some(id);
    app.slides.editing = None;
    if si != app.slides.active {
        app.slides.active = si;
        if let Some(ta) = dom::el_by_id::<HtmlTextAreaElement>("sl-notes") {
            ta.set_value(&app.slides.pres.slides[si].notes);
        }
    }
    mark_changed(app);
    refresh_thumbs(app);
    refresh_canvas(app);
    refresh_props(app);
    sync_toolbar(app);
    refresh_status(app);
    dom::set_text("sl-find-info", &format!("1 Ersetzung (Folie {})", si + 1));
    dom::toast("1 Ersetzung vorgenommen – mit Strg+Z rückgängig zu machen. Enter sucht weiter.");
    dom::focus_id("sl-find-input");
}

/// Ersetzt alle Treffer auf allen Folien (ein Rückgängig-Schritt).
pub fn replace_all(app: &mut App) {
    if app.slides.tab == "file" {
        return;
    }
    let needle = sl_find_needle(app);
    if needle.is_empty() {
        dom::toast("Bitte zuerst einen Suchbegriff eingeben.");
        dom::focus_id("sl-find-input");
        return;
    }
    let repl = sl_find_replacement(app);
    if app.slides.editing.is_some() {
        commit_text_edit(app);
    }
    let case = sl_find_case();
    let matches = sl_find_matches(&app.slides.pres, &needle, case);
    if matches.is_empty() {
        dom::set_text("sl-find-info", "0 Treffer");
        dom::toast(&format!("„{needle}“ wurde in der Präsentation nicht gefunden."));
        return;
    }
    push_undo(&mut app.slides);
    let mut by_obj: Vec<(usize, u32, Vec<(usize, usize)>)> = Vec::new();
    for (si, _oi, id, s, e, _ord) in &matches {
        if let Some(last) = by_obj.last_mut() {
            if last.0 == *si && last.1 == *id {
                last.2.push((*s, *e));
                continue;
            }
        }
        by_obj.push((*si, *id, vec![(*s, *e)]));
    }
    let mut count = 0usize;
    for (si, id, ranges) in by_obj {
        for (s, e) in ranges.into_iter().rev() {
            if replace_in_object(&mut app.slides.pres, si, id, s, e, &repl) {
                count += 1;
            }
        }
    }
    if count == 0 {
        app.slides.undo.pop();
        return;
    }
    app.slides.find_cur = None;
    sl_clear_highlight();
    mark_changed(app);
    refresh_thumbs(app);
    refresh_canvas(app);
    refresh_props(app);
    sync_toolbar(app);
    refresh_status(app);
    dom::set_text("sl-find-info", &format!("{count} Ersetzung(en)"));
    dom::toast(&format!("{count} Ersetzung(en) vorgenommen – mit Strg+Z rückgängig zu machen."));
    dom::focus_id("sl-find-input");
}

/// Eine Folie als frei skalierbares Bild (für Handzettel und Notizseiten).
fn slide_scaled_html(pres: &Presentation, slide: &Slide, scale: f64) -> String {
    let w = pres.width as f64 * scale;
    let h = pres.height as f64 * scale;
    format!(
        "<div class=\"pr-ho-slide\" style=\"width:{w:.2}px;height:{h:.2}px;\"><div class=\"pr-ho-inner\" style=\"width:{pw:.1}px;height:{ph:.1}px;transform:scale({scale:.5});transform-origin:top left;{bg}\">{decor}{objects}</div></div>",
        pw = pres.width,
        ph = pres.height,
        bg = slide_bg_css(slide, pres),
        decor = decor_html(pres.theme()),
        objects = slide_objects_html(slide, 1.0, None, false, None),
    )
}

/// Eine Folie pro Querformat-Seite (bisheriger Druck).
fn slide_pages(st: &SlidesState) -> String {
    let pres = &st.pres;
    let t = pres.theme();
    let total = pres.slides.len().max(1);
    let mut html = String::new();
    for (i, slide) in pres.slides.iter().enumerate() {
        let page_lbl = esc(&crate::i18n::tr(&format!("Folie {} / {}", i + 1, total)));
        html.push_str(&format!(
            "<div class=\"pr-page pr-landscape pr-slides\"><div class=\"pr-slide-wrap\"><div class=\"pr-slide\" style=\"{bg}\">{decor}{objects}</div></div><div class=\"pr-foot\"><span>{title}</span><span>{page_lbl}</span></div></div>",
            bg = slide_bg_css(slide, pres),
            decor = decor_html(t),
            objects = slide_objects_html(slide, 1.0, None, false, None),
            title = esc(&pres.title),
        ));
    }
    html
}

/// Handzettel: 1, 2, 4 oder 6 Folien als kleine Bilder im Raster, mit Foliennummern.
fn handout_pages(st: &SlidesState) -> String {
    let pres = &st.pres;
    let per: usize = match st.handout_per {
        1 => 1,
        2 => 2,
        6 => 6,
        _ => 4,
    };
    let (cols, rows): (usize, usize) = match per {
        1 => (1, 1),
        2 => (1, 2),
        4 => (2, 2),
        _ => (2, 3),
    };
    let gap = 16.0f64;
    let label_h = 22.0f64;
    let usable_w = 1043.0 - (cols as f64 - 1.0) * gap;
    let usable_h = 700.0 - (rows as f64 - 1.0) * gap;
    let cell_w = usable_w / cols as f64;
    let cell_h = (usable_h / rows as f64 - label_h).max(40.0);
    let scale = (cell_w / pres.width.max(1.0) as f64).min(cell_h / pres.height.max(1.0) as f64);
    let cell_total = cell_h + label_h;
    let total = pres.slides.len().max(1);
    let pages = pres.slides.len().div_ceil(per).max(1);
    let mut html = String::new();
    for p in 0..pages {
        let mut cells = String::new();
        for k in 0..per {
            let idx = p * per + k;
            match pres.slides.get(idx) {
                Some(slide) => {
                    let num_lbl = esc(&crate::i18n::tr(&format!("Folie {}", idx + 1)));
                    cells.push_str(&format!(
                        "<div class=\"pr-ho-cell\" style=\"height:{cell_total:.2}px;\">{}<div class=\"pr-ho-num\">{num_lbl}</div></div>",
                        slide_scaled_html(pres, slide, scale),
                    ));
                }
                None => cells.push_str(&format!("<div class=\"pr-ho-cell pr-ho-empty\" style=\"height:{cell_total:.2}px;\"></div>")),
            }
        }
        let foot_lbl = esc(&crate::i18n::tr(&format!(
            "Handzettel · {} Folie(n) pro Seite · Seite {} / {}",
            per,
            p + 1,
            pages
        )));
        html.push_str(&format!(
            "<div class=\"pr-page pr-landscape pr-handout\"><div class=\"pr-ho-grid\" style=\"grid-template-columns:repeat({cols},1fr);row-gap:{gap}px;\">{cells}</div><div class=\"pr-foot\"><span>{title}</span><span>{foot_lbl}</span></div></div>",
            title = esc(&pres.title),
        ));
    }
    let _ = total;
    html
}

/// Notizen: pro Seite eine Folie mit ihrem Notiztext darunter.
fn notes_pages(st: &SlidesState) -> String {
    let pres = &st.pres;
    let total = pres.slides.len().max(1);
    let scale = 720.0 / pres.width.max(1.0) as f64;
    let mut html = String::new();
    for (i, slide) in pres.slides.iter().enumerate() {
        let notes = if slide.notes.trim().is_empty() {
            crate::i18n::tr("(keine Notizen)")
        } else {
            esc(slide.notes.trim()).replace('\n', "<br>")
        };
        let head_num = esc(&crate::i18n::tr(&format!("Folie {} / {}", i + 1, total)));
        let notes_lbl = esc(&crate::i18n::tr("Notizen"));
        html.push_str(&format!(
            "<div class=\"pr-page pr-portrait pr-notes-page\"><div class=\"pr-notes-head\"><span>{head_num}</span><span>{title}</span></div><div class=\"pr-notes-slide\">{slide}</div><div class=\"pr-notes-box\"><div class=\"pr-notes-lbl\">{notes_lbl}</div><div class=\"pr-notes-text{empty}\">{notes}</div></div></div>",
            title = esc(&pres.title),
            slide = slide_scaled_html(pres, slide, scale),
            empty = if slide.notes.trim().is_empty() { " pr-notes-empty" } else { "" },
            notes = notes,
        ));
    }
    html
}

/// Druckseiten für den vorhandenen Druckweg: Folien, Handzettel oder Notizen.
pub fn print_pages(st: &SlidesState) -> String {
    match st.print_mode.as_str() {
        "handout" => handout_pages(st),
        "notes" => notes_pages(st),
        _ => slide_pages(st),
    }
}
