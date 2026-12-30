//! Slides: presentation model, slide layouts, shapes, design themes and
//! save/load. Coordinates are in slide units; a 16:9 slide is 960 x 540.

use crate::writer::{clamp_text, Align};
use serde::{Deserialize, Serialize};

pub const SLIDES_FORMAT: &str = "strudel-slides";
pub const SLIDES_VERSION: u32 = 1;
pub const SLIDE_W: f32 = 960.0;
pub const SLIDE_H: f32 = 540.0;
/// Limits for untrusted presentations so a crafted file cannot freeze the app.
pub const MAX_SLIDES: usize = 300;
pub const MAX_OBJECTS_PER_SLIDE: usize = 300;
pub const MAX_OBJECTS_TOTAL: usize = 5_000;
pub const MAX_ANIMATIONS_PER_SLIDE: usize = 300;
pub const MAX_SLIDE_TEXT_BYTES: usize = 1_000_000;
pub const MAX_OBJECT_TEXT_BYTES: usize = 100_000;
pub const MAX_NOTES_TEXT_BYTES: usize = 50_000;
pub const MAX_EXPORT_NOTES: usize = 100;

fn is_false(value: &bool) -> bool {
    !*value
}
fn is_zero(value: &f32) -> bool {
    *value == 0.0
}
fn is_default_align(a: &Align) -> bool {
    *a == Align::Left
}
fn is_default_valign(v: &VAlign) -> bool {
    *v == VAlign::Top
}
fn is_default_line_width(w: &f32) -> bool {
    (*w - 2.0).abs() < 0.001
}
fn is_default_font_size(s: &f32) -> bool {
    (*s - 18.0).abs() < 0.001
}

#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Debug, Default)]
#[serde(rename_all = "lowercase")]
pub enum VAlign {
    #[default]
    Top,
    Middle,
    Bottom,
}

#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Debug, Default)]
#[serde(rename_all = "lowercase")]
pub enum TextRole {
    #[default]
    Free,
    Title,
    Body,
}

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum ShapeKind {
    Text {
        #[serde(default)]
        text: String,
        #[serde(default = "default_font")]
        font: String,
        #[serde(default = "default_font_size", skip_serializing_if = "is_default_font_size")]
        size: f32,
        #[serde(default = "default_text_color")]
        color: String,
        #[serde(default, skip_serializing_if = "is_false")]
        bold: bool,
        #[serde(default, skip_serializing_if = "is_false")]
        italic: bool,
        #[serde(default, skip_serializing_if = "is_false")]
        underline: bool,
        #[serde(default, skip_serializing_if = "is_default_align")]
        align: Align,
        #[serde(default, skip_serializing_if = "is_default_valign")]
        valign: VAlign,
        #[serde(default, skip_serializing_if = "is_false")]
        bullet: bool,
        #[serde(default, skip_serializing_if = "is_false")]
        role_is_title: bool,
        #[serde(default, skip_serializing_if = "is_false")]
        role_is_body: bool,
        /// Eigene Schriftart/Schriftfarbe/Größe (überstimmt den Folienmaster).
        #[serde(default, skip_serializing_if = "is_false")]
        own_font: bool,
        #[serde(default, skip_serializing_if = "is_false")]
        own_color: bool,
        #[serde(default, skip_serializing_if = "is_false")]
        own_rect: bool,
    },
    Rect {
        #[serde(default, skip_serializing_if = "is_zero")]
        radius: f32,
    },
    Ellipse,
    Triangle,
    Arrow,
    Line,
    /// Inserted picture (data URL), stretched to the object bounds.
    Picture {
        #[serde(default)]
        src: String,
    },
}

fn default_font() -> String {
    "Calibri".to_string()
}
fn default_text_color() -> String {
    "#262626".to_string()
}
fn default_font_size() -> f32 {
    18.0
}

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
pub struct SlideObject {
    pub id: u32,
    #[serde(flatten)]
    pub kind: ShapeKind,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fill: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line: Option<String>,
    #[serde(default = "default_line_width", skip_serializing_if = "is_default_line_width")]
    pub line_width: f32,
}

fn default_line_width() -> f32 {
    2.0
}

impl SlideObject {
    pub fn is_text(&self) -> bool {
        matches!(self.kind, ShapeKind::Text { .. })
    }
    pub fn text_role(&self) -> TextRole {
        match &self.kind {
            ShapeKind::Text { role_is_title: true, .. } => TextRole::Title,
            ShapeKind::Text { role_is_body: true, .. } => TextRole::Body,
            _ => TextRole::Free,
        }
    }
    pub fn text(&self) -> &str {
        match &self.kind {
            ShapeKind::Text { text, .. } => text,
            _ => "",
        }
    }
    pub fn set_text(&mut self, value: String) {
        if let ShapeKind::Text { text, .. } = &mut self.kind {
            *text = value;
        }
    }
    /// Human readable name for the selection pane and status messages.
    pub fn kind_label(&self) -> &'static str {
        match &self.kind {
            ShapeKind::Text { .. } => "Textfeld",
            ShapeKind::Rect { .. } => "Rechteck",
            ShapeKind::Ellipse => "Ellipse",
            ShapeKind::Triangle => "Dreieck",
            ShapeKind::Arrow => "Pfeil",
            ShapeKind::Line => "Linie",
            ShapeKind::Picture { .. } => "Bild",
        }
    }
}

/// One animation of an object on a slide.
#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
pub struct Animation {
    /// Id of the animated object on the slide.
    #[serde(default)]
    pub object: u32,
    /// "appear", "fly-left", "fly-right", "fly-up" (entrance) or "fade-out", "disappear" (exit).
    #[serde(default)]
    pub effect: String,
    /// Duration in milliseconds.
    #[serde(default = "default_anim_ms")]
    pub duration: u32,
    /// Verzögerung in Millisekunden, bevor die Animation startet.
    #[serde(default)]
    pub delay: u32,
    /// Auslöser: "click" (wartet auf einen Klick), "with" (mit der vorherigen
    /// Animation) oder "after" (direkt nach der vorherigen).
    #[serde(default = "default_anim_trigger")]
    pub trigger: String,
}

pub fn default_anim_ms() -> u32 {
    700
}

pub fn default_anim_trigger() -> String {
    "click".to_string()
}

/// Auslöser-Arten: (id, label)
pub const ANIM_TRIGGERS: &[(&str, &str)] = &[("click", "Beim Klick"), ("with", "Mit vorheriger"), ("after", "Nach vorheriger")];

impl Animation {
    pub fn trigger_label(&self) -> &'static str {
        ANIM_TRIGGERS.iter().find(|(id, _)| *id == self.trigger).map(|(_, l)| *l).unwrap_or("Klick")
    }
}

/// All animation effects: (id, label). The first entries are entrances, the last two are exits.
pub const ANIM_EFFECTS: &[(&str, &str)] = &[
    ("fade-in", "Einblenden"),
    ("fly-left", "Von links hereingleiten"),
    ("fly-right", "Von rechts hereingleiten"),
    ("fly-down", "Von oben hereingleiten"),
    ("fly-up", "Von unten hereingleiten"),
    ("fade-out", "Ausblenden"),
    ("appear", "Erscheinen"),
    ("disappear", "Verschwinden"),
];

impl Animation {
    /// True for effects that make an object appear, false for exit effects.
    pub fn is_entrance(effect: &str) -> bool {
        matches!(effect, "appear" | "fade-in" | "fly-left" | "fly-right" | "fly-up" | "fly-down")
    }
    pub fn effect_label(&self) -> &'static str {
        ANIM_EFFECTS.iter().find(|(id, _)| *id == self.effect).map(|(_, l)| *l).unwrap_or("Unbekannt")
    }
}

/// Playback state of one object after a given number of animations ran.
#[derive(Clone, Debug, PartialEq)]
pub struct ObjectPlay {
    pub id: u32,
    /// False when the object is hidden at this step.
    pub visible: bool,
    /// Animation that runs right now (the last played one), or empty.
    pub effect: String,
    pub duration: u32,
    /// True when the running animation is an exit (the object ends hidden).
    pub leaving: bool,
}

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
pub struct Slide {
    pub id: u32,
    #[serde(default)]
    pub notes: String,
    /// Background override; `None` uses the presentation theme.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub background: Option<String>,
    #[serde(default)]
    pub objects: Vec<SlideObject>,
    /// Animations of this slide in playback order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub animations: Vec<Animation>,
}

impl Slide {
    /// Adds an animation for `object`. Returns false for an unknown object or effect.
    pub fn add_animation(&mut self, object: u32, effect: &str, duration: u32) -> bool {
        self.add_animation_triggered(object, effect, duration, "click")
    }

    /// Fügt eine Animation mit Auslöser ("click", "with", "after") hinzu.
    pub fn add_animation_triggered(&mut self, object: u32, effect: &str, duration: u32, trigger: &str) -> bool {
        if !ANIM_EFFECTS.iter().any(|(id, _)| *id == effect) || !self.objects.iter().any(|o| o.id == object) {
            return false;
        }
        let trigger = if ANIM_TRIGGERS.iter().any(|(id, _)| *id == trigger) { trigger } else { "click" };
        self.animations.push(Animation { object, effect: effect.to_string(), duration: duration.clamp(100, 5000), delay: 0, trigger: trigger.to_string() });
        true
    }

    /// Nächster Klick-Schritt in der Präsentation: spielt die nächste Animation
    /// und alle, die mit ihr oder direkt danach laufen.
    pub fn next_step(&self, played: usize) -> usize {
        let len = self.animations.len();
        let mut i = (played + 1).min(len);
        while i < len && self.animations[i].trigger != "click" {
            i += 1;
        }
        i
    }

    /// Vorheriger Klick-Schritt: Anfang der Gruppe, die zuletzt gespielt wurde.
    pub fn prev_step(&self, played: usize) -> usize {
        if played == 0 {
            return 0;
        }
        let mut i = (played - 1).min(self.animations.len());
        while i > 0 && self.animations[i].trigger != "click" {
            i -= 1;
        }
        i
    }

    pub fn remove_animation(&mut self, index: usize) -> bool {
        if index < self.animations.len() {
            self.animations.remove(index);
            true
        } else {
            false
        }
    }

    /// Moves animation `index` by `delta` places (-1 = earlier, +1 = later).
    pub fn move_animation(&mut self, index: usize, delta: i32) -> bool {
        let len = self.animations.len();
        if index >= len {
            return false;
        }
        let target = index as i32 + delta;
        if target < 0 || target >= len as i32 {
            return false;
        }
        self.animations.swap(index, target as usize);
        true
    }

    /// Startzeit (ms ab Beginn der Vorschau) und Dauer jeder Animation in
    /// Reihenfolge. „Beim Klick“ beginnt nach der vorherigen Klick-Gruppe,
    /// „Mit vorheriger“ startet wie die vorherige Animation, „Nach vorheriger“
    /// nach deren Ende; die Verzögerung wird jeweils addiert.
    pub fn animation_schedule(&self) -> Vec<(u32, u32)> {
        let mut out: Vec<(u32, u32)> = Vec::with_capacity(self.animations.len());
        let mut group_end = 0u32;
        let mut prev_start = 0u32;
        let mut prev_end = 0u32;
        for (i, a) in self.animations.iter().enumerate() {
            let dur = a.duration.clamp(100, 5000);
            let base = match a.trigger.as_str() {
                "with" if i > 0 => prev_start,
                "after" if i > 0 => prev_end,
                _ => group_end,
            };
            let start = base.saturating_add(a.delay.min(10_000));
            let end = start.saturating_add(dur);
            if a.trigger == "click" || i == 0 {
                group_end = end;
            } else if end > group_end {
                group_end = end;
            }
            out.push((start, dur));
            prev_start = start;
            prev_end = end;
        }
        out
    }

    /// State of every object (in drawing order) after `played` animations ran.
    /// The last played animation is returned as `effect` so the UI can run it.
    /// Objects with a pending entrance animation are hidden; objects whose exit
    /// animation already ran are hidden too.
    /// Like [`Slide::objects_at`], but `animating` tells whether the last played
    /// animation is still running. When it has finished (`false`), an object
    /// whose exit animation was the last played one is hidden (removed).
    pub fn objects_at_ex(&self, played: usize, animating: bool) -> Vec<ObjectPlay> {
        let mut plays = self.objects_at(played);
        if !animating {
            if let Some(p) = plays.iter_mut().find(|p| p.leaving) {
                p.visible = false;
                p.effect.clear();
                p.duration = 0;
                p.leaving = false;
            }
        }
        plays
    }

    pub fn objects_at(&self, played: usize) -> Vec<ObjectPlay> {
        let played = played.min(self.animations.len());
        let mut plays: Vec<ObjectPlay> = self
            .objects
            .iter()
            .map(|o| ObjectPlay {
                id: o.id,
                // An object with an entrance animation waits hidden until it runs.
                visible: !self.animations.iter().any(|a| a.object == o.id && Animation::is_entrance(&a.effect)),
                effect: String::new(),
                duration: 0,
                leaving: false,
            })
            .collect();
        for (i, a) in self.animations.iter().take(played).enumerate() {
            if !ANIM_EFFECTS.iter().any(|(id, _)| *id == a.effect) {
                continue;
            }
            let last = i + 1 == played;
            let Some(p) = plays.iter_mut().find(|p| p.id == a.object) else {
                continue;
            };
            p.effect.clear();
            p.duration = 0;
            p.leaving = false;
            if Animation::is_entrance(&a.effect) {
                p.visible = true;
                if last {
                    p.effect = a.effect.clone();
                    p.duration = a.duration;
                }
            } else if last {
                // The exit animation runs now; the object stays visible while it
                // plays and the animation ends hidden.
                p.effect = a.effect.clone();
                p.duration = a.duration;
                p.leaving = true;
            } else {
                p.visible = false;
            }
        }
        plays
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlideLayout {
    Title,
    TitleContent,
    TitleOnly,
    Blank,
}

impl SlideLayout {
    pub fn label(self) -> &'static str {
        match self {
            SlideLayout::Title => "Titelfolie",
            SlideLayout::TitleContent => "Titel und Inhalt",
            SlideLayout::TitleOnly => "Nur Titel",
            SlideLayout::Blank => "Leer",
        }
    }
    pub fn id(self) -> &'static str {
        match self {
            SlideLayout::Title => "title",
            SlideLayout::TitleContent => "title-content",
            SlideLayout::TitleOnly => "title-only",
            SlideLayout::Blank => "blank",
        }
    }
    pub fn from_id(id: &str) -> Option<SlideLayout> {
        match id {
            "title" => Some(SlideLayout::Title),
            "title-content" => Some(SlideLayout::TitleContent),
            "title-only" => Some(SlideLayout::TitleOnly),
            "blank" => Some(SlideLayout::Blank),
            _ => None,
        }
    }
    pub const ALL: [SlideLayout; 4] = [SlideLayout::Title, SlideLayout::TitleContent, SlideLayout::TitleOnly, SlideLayout::Blank];
}

/// A design theme (Entwurf). Colors are CSS hex values; `decor` picks a
/// decorative accent drawn by the renderer behind the objects.
#[derive(Clone, Copy, Debug)]
pub struct Theme {
    pub id: &'static str,
    pub name: &'static str,
    pub bg: &'static str,
    pub bg_color: &'static str,
    pub title_color: &'static str,
    pub text_color: &'static str,
    pub accent: &'static str,
    pub accent2: &'static str,
    pub shape_fill: &'static str,
    pub shape_line: &'static str,
    pub font: &'static str,
    pub dark: bool,
    pub decor: &'static str,
}

pub const THEMES: &[Theme] = &[
    Theme {
        id: "strudel",
        name: "Strudel Blau",
        bg: "#ffffff",
        bg_color: "#ffffff",
        title_color: "#1f3864",
        text_color: "#262626",
        accent: "#2b579a",
        accent2: "#86a8e0",
        shape_fill: "#dbe5f4",
        shape_line: "#2b579a",
        font: "Calibri",
        dark: false,
        decor: "bar",
    },
    Theme {
        id: "nordlicht",
        name: "Nordlicht",
        bg: "linear-gradient(135deg,#0b1f3a 0%,#12395c 55%,#0e5a63 100%)",
        bg_color: "#0f2a47",
        title_color: "#ffffff",
        text_color: "#dbe9f7",
        accent: "#5cc8ff",
        accent2: "#8ef0d0",
        shape_fill: "#1c4a70",
        shape_line: "#5cc8ff",
        font: "Calibri Light",
        dark: true,
        decor: "glow",
    },
    Theme {
        id: "honig",
        name: "Honig",
        bg: "#fff8ec",
        bg_color: "#fff8ec",
        title_color: "#5b3a12",
        text_color: "#3d2c15",
        accent: "#d98b1f",
        accent2: "#f2c14e",
        shape_fill: "#fbe3b8",
        shape_line: "#c97c12",
        font: "Georgia",
        dark: false,
        decor: "bar",
    },
    Theme {
        id: "wald",
        name: "Wald",
        bg: "#f3f7f1",
        bg_color: "#f3f7f1",
        title_color: "#1d4026",
        text_color: "#24342a",
        accent: "#2e7d4f",
        accent2: "#9ccfae",
        shape_fill: "#d9eadf",
        shape_line: "#2e7d4f",
        font: "Calibri",
        dark: false,
        decor: "side",
    },
    Theme {
        id: "lavendel",
        name: "Lavendel",
        bg: "linear-gradient(160deg,#f8f5fd 0%,#efe8fb 100%)",
        bg_color: "#f6f2fc",
        title_color: "#3b2a63",
        text_color: "#2f2a3d",
        accent: "#6b4fc9",
        accent2: "#b7a4ef",
        shape_fill: "#e6defa",
        shape_line: "#6b4fc9",
        font: "Calibri",
        dark: false,
        decor: "frame",
    },
    Theme {
        id: "graphit",
        name: "Graphit",
        bg: "linear-gradient(135deg,#1c1e23 0%,#262a31 100%)",
        bg_color: "#1f2126",
        title_color: "#ffffff",
        text_color: "#d6d8de",
        accent: "#ff8a3d",
        accent2: "#ffc38a",
        shape_fill: "#343841",
        shape_line: "#ff8a3d",
        font: "Calibri",
        dark: true,
        decor: "side",
    },
];

pub fn theme(id: &str) -> &'static Theme {
    THEMES.iter().find(|t| t.id == id).unwrap_or(&THEMES[0])
}

/// Standardposition und -größe der Master-Platzhalter (Folie 16:9).
pub const MASTER_TITLE_RECT: [f32; 4] = [60.0, 36.0, 840.0, 80.0];
pub const MASTER_BODY_RECT: [f32; 4] = [60.0, 140.0, 840.0, 340.0];

/// Folienmaster: Werte, die alle Folien übernehmen, solange sie nicht selbst
/// eine eigene Formatierung haben (Hintergrund der Folie, Schrift/Farbe/Position
/// eines Textfelds mit eigenem Flag).
#[derive(Clone, Serialize, Deserialize, PartialEq, Debug, Default)]
pub struct SlideMaster {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bg_color: Option<String>,
    /// Hintergrundbild als data URL.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bg_image: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title_font: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title_color: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body_font: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body_color: Option<String>,
    /// Platzhalter Titel: [x, y, w, h] in Folieneinheiten.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title_rect: Option<[f32; 4]>,
    /// Platzhalter Inhalt: [x, y, w, h] in Folieneinheiten.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body_rect: Option<[f32; 4]>,
}

impl SlideMaster {
    pub fn is_empty(&self) -> bool {
        self.bg_color.is_none()
            && self.bg_image.is_none()
            && self.title_font.is_none()
            && self.title_color.is_none()
            && self.body_font.is_none()
            && self.body_color.is_none()
            && self.title_rect.is_none()
            && self.body_rect.is_none()
    }
}

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
pub struct Presentation {
    #[serde(default = "slides_format_id")]
    pub format: String,
    #[serde(default = "slides_version_id")]
    pub version: u32,
    #[serde(default)]
    pub title: String,
    #[serde(default = "default_theme_id")]
    pub theme: String,
    #[serde(default = "default_width")]
    pub width: f32,
    #[serde(default = "default_height")]
    pub height: f32,
    /// Folienmaster (Hintergrund, Schriften, Farben, Platzhalter).
    #[serde(default, skip_serializing_if = "SlideMaster::is_empty")]
    pub master: SlideMaster,
    pub slides: Vec<Slide>,
    #[serde(default = "default_next_id")]
    pub next_id: u32,
    /// Folienübergang (siehe [`TRANSITIONS`]); gilt für alle Folien.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub transition: String,
    /// Inhalte, die beim Import nicht übernommen wurden und deshalb auch
    /// nicht exportiert werden können (z. B. weitere Animationseffekte).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub export_notes: Vec<String>,
    /// Marks generated sample content (for example `slides-default@1`) so the
    /// app can re-localize it when the interface language changes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub i18n_sample: Option<String>,
}

/// Folienübergänge: (id, Bezeichnung). Der erste Eintrag ist kein Übergang.
pub const TRANSITIONS: &[(&str, &str)] = &[
    ("none", "Kein Übergang"),
    ("fade", "Überblenden"),
    ("push-left", "Schieben von links"),
    ("push-right", "Schieben von rechts"),
    ("push-up", "Schieben von oben"),
    ("push-down", "Schieben von unten"),
    ("wipe", "Aufdecken"),
    ("dissolve", "Auflösen"),
];

/// Gültige Übergangs-ID? Unbekannte werden zu "none".
pub fn valid_transition(id: &str) -> String {
    if TRANSITIONS.iter().any(|(t, _)| *t == id) {
        id.to_string()
    } else {
        "none".to_string()
    }
}

pub fn transition_label(id: &str) -> &'static str {
    TRANSITIONS.iter().find(|(t, _)| *t == id).map(|(_, l)| *l).unwrap_or("Kein Übergang")
}

fn slides_format_id() -> String {
    SLIDES_FORMAT.to_string()
}
fn slides_version_id() -> u32 {
    SLIDES_VERSION
}
fn default_theme_id() -> String {
    "strudel".to_string()
}
fn default_width() -> f32 {
    SLIDE_W
}
fn default_height() -> f32 {
    SLIDE_H
}
fn default_next_id() -> u32 {
    1
}

impl Default for Presentation {
    fn default() -> Self {
        let mut p = Self {
            format: slides_format_id(),
            version: slides_version_id(),
            title: crate::i18n::t("Präsentation1"),
            theme: default_theme_id(),
            width: SLIDE_W,
            height: SLIDE_H,
            master: SlideMaster::default(),
            slides: Vec::new(),
            next_id: 1,
            transition: "none".to_string(),
            export_notes: Vec::new(),
            i18n_sample: None,
        };
        // Start with a title slide, like a new PowerPoint presentation.
        let objects = p.layout_objects(SlideLayout::Title);
        let slide = Slide { id: p.take_id(), notes: String::new(), background: None, objects, animations: Vec::new() };
        p.slides.push(slide);
        p
    }
}

impl Presentation {
    pub fn theme(&self) -> &'static Theme {
        theme(&self.theme)
    }

    fn take_id(&mut self) -> u32 {
        let id = self.next_id.max(1);
        self.next_id = id + 1;
        id
    }

    fn text_object(&self, t: &Theme, x: f32, y: f32, w: f32, h: f32, text: &str, is_title: bool, size: f32, align: Align, valign: VAlign) -> SlideObject {
        SlideObject {
            id: 0,
            kind: ShapeKind::Text {
                text: text.to_string(),
                font: t.font.to_string(),
                size,
                color: if is_title { t.title_color.to_string() } else { t.text_color.to_string() },
                bold: false,
                italic: false,
                underline: false,
                align,
                valign,
                bullet: !is_title && text.starts_with('\u{2022}'),
                role_is_title: is_title,
                role_is_body: !is_title,
                own_font: false,
                own_color: false,
                own_rect: false,
            },
            x,
            y,
            w,
            h,
            fill: None,
            line: None,
            line_width: 2.0,
        }
    }

    /// Create the objects for a layout using the current theme.
    pub fn layout_objects(&mut self, layout: SlideLayout) -> Vec<SlideObject> {
        let t = *self.theme();
        let mut out = Vec::new();
        match layout {
            SlideLayout::Title => {
                out.push(self.text_object(&t, 80.0, 150.0, 800.0, 120.0, &crate::i18n::t("Präsentationstitel"), true, 44.0, Align::Center, VAlign::Bottom));
                out.push(self.text_object(&t, 80.0, 290.0, 800.0, 60.0, &crate::i18n::t("Untertitel"), false, 24.0, Align::Center, VAlign::Top));
            }
            SlideLayout::TitleContent => {
                out.push(self.text_object(&t, 60.0, 36.0, 840.0, 80.0, &crate::i18n::t("Titel hinzufügen"), true, 36.0, Align::Left, VAlign::Bottom));
                out.push(self.text_object(&t, 60.0, 140.0, 840.0, 340.0, &crate::i18n::t("Text hinzufügen"), false, 22.0, Align::Left, VAlign::Top));
            }
            SlideLayout::TitleOnly => {
                out.push(self.text_object(&t, 60.0, 36.0, 840.0, 80.0, &crate::i18n::t("Titel hinzufügen"), true, 36.0, Align::Left, VAlign::Bottom));
            }
            SlideLayout::Blank => {}
        }
        for o in &mut out {
            o.id = self.take_id();
        }
        out
    }

    pub fn insert_slide(&mut self, index: usize, layout: SlideLayout) -> usize {
        let id = self.take_id();
        let objects = self.layout_objects(layout);
        let index = index.min(self.slides.len());
        let mut slide = Slide { id, notes: String::new(), background: None, objects, animations: Vec::new() };
        let m = self.master.clone();
        self.apply_master_to_slide(&mut slide, &m);
        self.slides.insert(index, slide);
        index
    }

    pub fn duplicate_slide(&mut self, index: usize) -> Result<usize, String> {
        let Some(src) = self.slides.get(index).cloned() else {
            return Err("Folie nicht gefunden.".into());
        };
        let mut copy = src.clone();
        copy.id = self.take_id();
        for o in &mut copy.objects {
            o.id = self.take_id();
        }
        let insert_at = index + 1;
        self.slides.insert(insert_at, copy);
        Ok(insert_at)
    }

    pub fn remove_slide(&mut self, index: usize) -> Result<(), String> {
        if index >= self.slides.len() {
            return Err("Folie nicht gefunden.".into());
        }
        if self.slides.len() <= 1 {
            return Err("Die Präsentation muss mindestens eine Folie enthalten.".into());
        }
        self.slides.remove(index);
        Ok(())
    }

    pub fn move_slide(&mut self, from: usize, to: usize) -> bool {
        if from >= self.slides.len() || to >= self.slides.len() || from == to {
            return false;
        }
        let slide = self.slides.remove(from);
        self.slides.insert(to, slide);
        true
    }

    pub fn add_object(&mut self, slide: usize, kind: ShapeKind, x: f32, y: f32, w: f32, h: f32) -> Option<u32> {
        if slide >= self.slides.len() {
            return None;
        }
        let id = self.take_id();
        let t = self.theme();
        let (fill, line) = match &kind {
            ShapeKind::Text { .. } | ShapeKind::Line | ShapeKind::Picture { .. } => (None, None),
            _ => (Some(t.shape_fill.to_string()), Some(t.shape_line.to_string())),
        };
        let obj = SlideObject { id, kind, x, y, w, h, fill, line, line_width: 2.0 };
        self.slides[slide].objects.push(obj);
        Some(id)
    }

    /// Insert a picture centered on the slide, scaled to fit inside it.
    pub fn add_picture(&mut self, slide: usize, src: &str, natural_w: f32, natural_h: f32) -> Option<u32> {
        let (sw, sh) = (self.width, self.height);
        let max_w = sw * 0.6;
        let max_h = sh * 0.6;
        let nw = if natural_w > 1.0 { natural_w } else { 4.0 };
        let nh = if natural_h > 1.0 { natural_h } else { 3.0 };
        let k = (max_w / nw).min(max_h / nh).min(1.0);
        let (w, h) = ((nw * k).max(40.0), (nh * k).max(30.0));
        self.add_object(slide, ShapeKind::Picture { src: src.to_string() }, (sw - w) / 2.0, (sh - h) / 2.0, w, h)
    }

    pub fn add_shape(&mut self, slide: usize, shape: &str) -> Option<u32> {
        match shape {
            "text" => {
                let t = *self.theme();
                let kind = ShapeKind::Text {
                    text: crate::i18n::t("Text hinzufügen"),
                    font: t.font.to_string(),
                    size: 24.0,
                    color: t.text_color.to_string(),
                    bold: false,
                    italic: false,
                    underline: false,
                    align: Align::Left,
                    valign: VAlign::Top,
                    bullet: false,
                    role_is_title: false,
                    role_is_body: false,
                    own_font: false,
                    own_color: false,
                    own_rect: false,
                };
                self.add_object(slide, kind, 300.0, 210.0, 360.0, 70.0)
            }
            "rect" => self.add_object(slide, ShapeKind::Rect { radius: 0.0 }, 340.0, 190.0, 280.0, 160.0),
            "round" => self.add_object(slide, ShapeKind::Rect { radius: 24.0 }, 340.0, 190.0, 280.0, 160.0),
            "ellipse" => self.add_object(slide, ShapeKind::Ellipse, 360.0, 170.0, 240.0, 180.0),
            "triangle" => self.add_object(slide, ShapeKind::Triangle, 380.0, 170.0, 200.0, 180.0),
            "arrow" => self.add_object(slide, ShapeKind::Arrow, 300.0, 230.0, 360.0, 90.0),
            "line" => self.add_object(slide, ShapeKind::Line, 280.0, 270.0, 400.0, 2.0),
            _ => None,
        }
    }

    pub fn find_object(&self, slide: usize, id: u32) -> Option<&SlideObject> {
        self.slides.get(slide)?.objects.iter().find(|o| o.id == id)
    }

    pub fn find_object_mut(&mut self, slide: usize, id: u32) -> Option<&mut SlideObject> {
        self.slides.get_mut(slide)?.objects.iter_mut().find(|o| o.id == id)
    }

    pub fn remove_object(&mut self, slide: usize, id: u32) -> bool {
        if let Some(s) = self.slides.get_mut(slide) {
            let before = s.objects.len();
            s.objects.retain(|o| o.id != id);
            // Animations of a deleted object go away with it.
            s.animations.retain(|a| a.object != id);
            return s.objects.len() != before;
        }
        false
    }

    pub fn duplicate_object(&mut self, slide: usize, id: u32) -> Option<u32> {
        let src = self.find_object(slide, id)?.clone();
        self.paste_object(slide, &src)
    }

    /// Fügt eine Kopie eines Objekts (z. B. aus der Zwischenablage) leicht
    /// versetzt auf der Folie ein und liefert die neue Objekt-ID.
    pub fn paste_object(&mut self, slide: usize, src: &SlideObject) -> Option<u32> {
        let new_id = self.take_id();
        let mut copy = src.clone();
        copy.id = new_id;
        copy.x = (copy.x + 24.0).min(self.width - copy.w).max(0.0);
        copy.y = (copy.y + 24.0).min(self.height - copy.h).max(0.0);
        self.slides.get_mut(slide)?.objects.push(copy);
        Some(new_id)
    }

    /// Move an object, keeping it on the slide.
    pub fn move_object(&mut self, slide: usize, id: u32, x: f32, y: f32) -> bool {
        let (w, h) = match self.find_object(slide, id) {
            Some(o) => (o.w, o.h),
            None => return false,
        };
        let x = x.clamp(0.0, (self.width - w).max(0.0));
        let y = y.clamp(0.0, (self.height - h).max(0.0));
        if let Some(o) = self.find_object_mut(slide, id) {
            o.x = x;
            o.y = y;
            return true;
        }
        false
    }

    /// Set new bounds (resize), keeping a minimum size and the slide bounds.
    pub fn set_bounds(&mut self, slide: usize, id: u32, x: f32, y: f32, w: f32, h: f32) -> bool {
        let is_text = self.find_object(slide, id).map(|o| o.is_text()).unwrap_or(false);
        let min_w = if is_text { 40.0 } else { 8.0 };
        let min_h = if is_text { 24.0 } else { 2.0 };
        let w = w.clamp(min_w, self.width);
        let h = h.clamp(min_h, self.height);
        let x = x.clamp(0.0, (self.width - w).max(0.0));
        let y = y.clamp(0.0, (self.height - h).max(0.0));
        if let Some(o) = self.find_object_mut(slide, id) {
            o.x = x;
            o.y = y;
            o.w = w;
            o.h = h;
            return true;
        }
        false
    }

    pub fn bring_forward(&mut self, slide: usize, id: u32) -> bool {
        if let Some(s) = self.slides.get_mut(slide) {
            if let Some(pos) = s.objects.iter().position(|o| o.id == id) {
                if pos + 1 < s.objects.len() {
                    s.objects.swap(pos, pos + 1);
                    return true;
                }
            }
        }
        false
    }

    pub fn send_backward(&mut self, slide: usize, id: u32) -> bool {
        if let Some(s) = self.slides.get_mut(slide) {
            if let Some(pos) = s.objects.iter().position(|o| o.id == id) {
                if pos > 0 {
                    s.objects.swap(pos, pos - 1);
                    return true;
                }
            }
        }
        false
    }

    pub fn bring_to_front(&mut self, slide: usize, id: u32) -> bool {
        if let Some(s) = self.slides.get_mut(slide) {
            if let Some(pos) = s.objects.iter().position(|o| o.id == id) {
                let o = s.objects.remove(pos);
                s.objects.push(o);
                return true;
            }
        }
        false
    }

    pub fn send_to_back(&mut self, slide: usize, id: u32) -> bool {
        if let Some(s) = self.slides.get_mut(slide) {
            if let Some(pos) = s.objects.iter().position(|o| o.id == id) {
                let o = s.objects.remove(pos);
                s.objects.insert(0, o);
                return true;
            }
        }
        false
    }

    /// Switch the design. Title/body text and shapes that still use the old
    /// theme colors are re-colored to the new theme.
    pub fn apply_theme(&mut self, theme_id: &str) {
        let old = *self.theme();
        let new = theme(theme_id);
        self.theme = new.id.to_string();
        let recolor = |value: &str| -> Option<String> {
            let v = value.to_ascii_lowercase();
            if v == old.title_color.to_ascii_lowercase() {
                Some(new.title_color.to_string())
            } else if v == old.text_color.to_ascii_lowercase() {
                Some(new.text_color.to_string())
            } else {
                None
            }
        };
        for slide in &mut self.slides {
            for o in &mut slide.objects {
                if let ShapeKind::Text { font, color, role_is_title, role_is_body, own_font, own_color, .. } = &mut o.kind {
                    let is_default_role = *role_is_title || *role_is_body;
                    if is_default_role {
                        if !*own_font {
                            *font = new.font.to_string();
                        }
                        if !*own_color {
                            *color = if *role_is_title { new.title_color.to_string() } else { new.text_color.to_string() };
                        }
                    } else if let Some(c) = recolor(color) {
                        *color = c;
                    }
                }
                let fill_matches = o.fill.as_deref().map(|f| f.eq_ignore_ascii_case(old.shape_fill)).unwrap_or(false);
                if fill_matches {
                    o.fill = Some(new.shape_fill.to_string());
                }
                let line_matches = o.line.as_deref().map(|l| l.eq_ignore_ascii_case(old.shape_line)).unwrap_or(false);
                if line_matches {
                    o.line = Some(new.shape_line.to_string());
                }
            }
        }
        self.apply_master();
    }

    /// Wendet die Masterwerte auf eine einzelne Folie an (Textfelder mit Titel-
    /// oder Textrolle, die keine eigene Formatierung haben).
    pub fn apply_master_to_slide(&self, slide: &mut Slide, master: &SlideMaster) {
        apply_master_fields(slide, master, self.width, self.height);
    }

    /// Wendet den Folienmaster auf alle Folien an; eigene Formatierungen bleiben.
    pub fn apply_master(&mut self) {
        let m = self.master.clone();
        let (pw, ph) = (self.width, self.height);
        for slide in &mut self.slides {
            apply_master_fields(slide, &m, pw, ph);
        }
    }

    /// Setzt den Folienmaster zurück; Titelfelder ohne eigene Formatierung
    /// übernehmen wieder Schrift und Farbe des Designs.
    pub fn reset_master(&mut self) {
        self.master = SlideMaster::default();
        let t = *self.theme();
        for slide in &mut self.slides {
            for o in &mut slide.objects {
                let ShapeKind::Text { font, color, role_is_title, role_is_body, own_font, own_color, .. } = &mut o.kind else { continue };
                if !*role_is_title && !*role_is_body {
                    continue;
                }
                if !*own_font {
                    *font = t.font.to_string();
                }
                if !*own_color {
                    *color = if *role_is_title { t.title_color.to_string() } else { t.text_color.to_string() };
                }
            }
        }
    }

    pub fn word_count(&self) -> usize {
        self.slides.iter().flat_map(|s| s.objects.iter()).map(|o| o.text().split_whitespace().count()).sum()
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    /// Clean untrusted presentation data after loading from JSON or importing .pptx.
    /// Limits slide/object/animation counts and total text so a crafted file
    /// cannot freeze the app.
    pub fn sanitize_loaded(&mut self) {
        let mut text_budget = MAX_SLIDE_TEXT_BYTES;
        clamp_text(&mut self.title, 1_000, &mut text_budget);
        clamp_text(&mut self.theme, 200, &mut text_budget);
        if let Some(f) = &mut self.master.title_font {
            clamp_text(f, 200, &mut text_budget);
        }
        if let Some(f) = &mut self.master.body_font {
            clamp_text(f, 200, &mut text_budget);
        }
        self.slides.truncate(MAX_SLIDES);
        self.export_notes.truncate(MAX_EXPORT_NOTES);
        for note in &mut self.export_notes {
            clamp_text(note, 500, &mut text_budget);
        }
        let mut object_budget = MAX_OBJECTS_TOTAL;
        for slide in &mut self.slides {
            let keep = slide.objects.len().min(MAX_OBJECTS_PER_SLIDE).min(object_budget);
            slide.objects.truncate(keep);
            object_budget -= slide.objects.len();
            clamp_text(&mut slide.notes, MAX_NOTES_TEXT_BYTES, &mut text_budget);
            for o in &mut slide.objects {
                match &mut o.kind {
                    ShapeKind::Text { text, font, .. } => {
                        clamp_text(text, MAX_OBJECT_TEXT_BYTES, &mut text_budget);
                        clamp_text(font, 200, &mut text_budget);
                    }
                    ShapeKind::Picture { src } => {
                        if src.len() > 8 * 1024 * 1024 {
                            *src = String::new();
                        }
                    }
                    _ => {}
                }
            }
            slide.animations.truncate(MAX_ANIMATIONS_PER_SLIDE);
            let ids: std::collections::HashSet<u32> = slide.objects.iter().map(|o| o.id).collect();
            slide.animations.retain(|a| ANIM_EFFECTS.iter().any(|(id, _)| *id == a.effect) && ids.contains(&a.object));
        }
    }

    /// Clean untrusted presentation data from every load path (file, draft or
    /// collaboration snapshot): caps, unique ids and strict colors/images/classes.
    pub fn sanitize_untrusted(&mut self) {
        self.sanitize_loaded();
        // Guarantee unique ids and a fresh id counter.
        let mut max_id = 0u32;
        for s in &self.slides {
            max_id = max_id.max(s.id);
            for o in &s.objects {
                max_id = max_id.max(o.id);
            }
        }
        self.next_id = max_id.saturating_add(1).max(1);
        if self.width < 320.0 || self.height < 180.0 {
            self.width = SLIDE_W;
            self.height = SLIDE_H;
        }
        // Untrusted JSON must not reach CSS/HTML attributes or class lists.
        self.transition = valid_transition(&self.transition);
        crate::safety::clean_color(&mut self.master.bg_color);
        crate::safety::clean_color(&mut self.master.title_color);
        crate::safety::clean_color(&mut self.master.body_color);
        crate::safety::clean_image(&mut self.master.bg_image);
        for s in &mut self.slides {
            crate::safety::clean_color(&mut s.background);
            s.animations.retain(|a| {
                ANIM_EFFECTS.iter().any(|(id, _)| *id == a.effect) && s.objects.iter().any(|o| o.id == a.object)
            });
            for a in &mut s.animations {
                a.duration = a.duration.clamp(100, 5000);
                a.delay = a.delay.min(60_000);
                if !ANIM_TRIGGERS.iter().any(|(id, _)| *id == a.trigger) {
                    a.trigger = "click".to_string();
                }
            }
            for o in &mut s.objects {
                crate::safety::clean_color(&mut o.fill);
                crate::safety::clean_color(&mut o.line);
                match &mut o.kind {
                    ShapeKind::Text { color, .. } => {
                        crate::safety::clean_color_or(color, &default_text_color());
                    }
                    ShapeKind::Picture { src } => {
                        *src = crate::safety::data_image(src).unwrap_or_default();
                    }
                    _ => {}
                }
            }
        }
    }

    pub fn from_json(json: &str) -> Result<Presentation, String> {
        if !json.trim_start_matches('\u{feff}').trim_start().starts_with('{') {
            return Err("Die Datei ist beschädigt oder keine gültige Slides-Präsentation.".to_string());
        }
        let mut p: Presentation = serde_json::from_str(json)
            .map_err(|_| "Die Datei ist beschädigt oder keine gültige Slides-Präsentation.".to_string())?;
        if p.format != SLIDES_FORMAT {
            return Err(format!("Die Datei gehört zu einem anderen Programm (Format „{}“).", p.format));
        }
        if p.slides.is_empty() {
            return Ok(Presentation::default());
        }
        p.sanitize_untrusted();
        Ok(p)
    }
}

/// Wendet Masterwerte auf die Textfelder einer Folie an, die sie nicht selbst
/// überschreiben (eigene Schrift/Farbe/Position bleibt erhalten).
fn apply_master_fields(slide: &mut Slide, master: &SlideMaster, pw: f32, ph: f32) {
    for o in &mut slide.objects {
        let ShapeKind::Text { font, color, role_is_title, role_is_body, own_font, own_color, own_rect, .. } = &mut o.kind else { continue };
        let is_title = *role_is_title;
        if !is_title && !*role_is_body {
            continue;
        }
        if !*own_font {
            let mf = if is_title { &master.title_font } else { &master.body_font };
            if let Some(f) = mf {
                *font = f.clone();
            }
        }
        if !*own_color {
            let mc = if is_title { &master.title_color } else { &master.body_color };
            if let Some(c) = mc {
                *color = c.clone();
            }
        }
        if !*own_rect {
            let mr = if is_title { master.title_rect } else { master.body_rect };
            if let Some([x, y, w, h]) = mr {
                let w = w.clamp(40.0, pw);
                let h = h.clamp(24.0, ph);
                o.w = w;
                o.h = h;
                o.x = x.clamp(0.0, (pw - w).max(0.0));
                o.y = y.clamp(0.0, (ph - h).max(0.0));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_import_sanitizes_markup_fields() {
        let p = Presentation::default();
        let mut v = serde_json::to_value(&p).unwrap();
        v["transition"] = serde_json::json!("x\"><img src=x onerror=1>");
        v["master"]["bg_color"] = serde_json::json!("red;background-image:url(http://x/leak)");
        v["master"]["bg_image"] = serde_json::json!("url(http://x/leak.png)");
        v["slides"][0]["background"] = serde_json::json!("red\"><img src=x onerror=1>");
        v["slides"][0]["objects"][0]["color"] = serde_json::json!("#fff;background:url(http://x/leak)");
        v["slides"][0]["objects"][0]["fill"] = serde_json::json!("red\"><img src=x onerror=1>");
        let obj_id = p.slides[0].objects[0].id;
        v["slides"][0]["animations"] = serde_json::json!([{"object": obj_id, "effect": "x\"><img src=x onerror=1>", "duration": 999999, "delay": 0, "trigger": "click"}]);
        let parsed = Presentation::from_json(&v.to_string()).unwrap();
        assert_eq!(parsed.transition, "none");
        assert!(parsed.master.bg_color.is_none());
        assert!(parsed.master.bg_image.is_none());
        assert!(parsed.slides[0].background.is_none());
        assert!(parsed.slides[0].animations.is_empty());
        assert!(parsed.slides[0].objects[0].fill.is_none());
        if let ShapeKind::Text { color, .. } = &parsed.slides[0].objects[0].kind {
            assert_eq!(color, "#262626");
        }
    }

    #[test]
    fn default_presentation_has_title_slide() {
        let p = Presentation::default();
        assert_eq!(p.slides.len(), 1);
        assert_eq!(p.slides[0].objects.len(), 2);
        assert_eq!(p.slides[0].objects[0].text(), "Präsentationstitel");
        assert_eq!(p.slides[0].objects[0].text_role(), TextRole::Title);
        let ids: Vec<u32> = p.slides[0].objects.iter().map(|o| o.id).collect();
        assert_ne!(ids[0], ids[1]);
    }

    #[test]
    fn slides_add_duplicate_remove_and_move() {
        let mut p = Presentation::default();
        let i = p.insert_slide(1, SlideLayout::TitleContent);
        assert_eq!(i, 1);
        assert_eq!(p.slides.len(), 2);
        assert_eq!(p.slides[1].objects.len(), 2);
        let dup = p.duplicate_slide(1).unwrap();
        assert_eq!(dup, 2);
        assert_eq!(p.slides.len(), 3);
        // Duplicated objects get fresh ids.
        let ids1: Vec<u32> = p.slides[1].objects.iter().map(|o| o.id).collect();
        let ids2: Vec<u32> = p.slides[2].objects.iter().map(|o| o.id).collect();
        assert!(ids1.iter().all(|id| !ids2.contains(id)));
        let dup_id = p.slides[2].id;
        assert!(p.move_slide(2, 0));
        assert_eq!(p.slides[0].id, dup_id);
        assert_ne!(p.slides[0].id, p.slides[1].id);
        assert!(p.remove_slide(0).is_ok());
        assert_eq!(p.slides.len(), 2);
        p.remove_slide(1).unwrap();
        assert!(p.remove_slide(0).is_err());
        assert_eq!(p.slides.len(), 1);
    }

    #[test]
    fn objects_add_move_resize_and_z_order() {
        let mut p = Presentation::default();
        let id = p.add_shape(0, "rect").unwrap();
        let obj = p.find_object(0, id).unwrap().clone();
        assert_eq!(obj.kind_label(), "Rechteck");
        assert!(obj.fill.is_some());
        assert!(p.move_object(0, id, -50.0, 2000.0));
        let o = p.find_object(0, id).unwrap();
        assert_eq!(o.x, 0.0);
        assert_eq!(o.y, p.height - o.h);
        assert!(p.set_bounds(0, id, 100.0, 100.0, 1.0, 1.0));
        let o = p.find_object(0, id).unwrap();
        assert_eq!((o.w, o.h), (8.0, 2.0));
        // z-order
        let top = p.slides[0].objects.last().unwrap().id;
        assert!(p.send_to_back(0, top));
        assert_eq!(p.slides[0].objects[0].id, top);
        assert!(p.bring_forward(0, top));
        assert_eq!(p.slides[0].objects[1].id, top);
        assert!(p.bring_to_front(0, id));
        assert_eq!(p.slides[0].objects.last().unwrap().id, id);
        assert!(p.send_backward(0, id));
        // duplicate + remove
        let copy = p.duplicate_object(0, id).unwrap();
        assert!(p.find_object(0, copy).is_some());
        assert!(p.remove_object(0, copy));
        assert!(p.find_object(0, copy).is_none());
        assert!(!p.remove_object(0, 999_999));
    }

    #[test]
    fn shapes_get_theme_colors() {
        let mut p = Presentation::default();
        for shape in ["text", "rect", "round", "ellipse", "triangle", "arrow", "line"] {
            assert!(p.add_shape(0, shape).is_some(), "shape {shape}");
        }
        assert!(p.add_shape(0, "unknown").is_none());
        let t = p.theme();
        let rect = p.slides[0].objects.iter().find(|o| o.kind_label() == "Rechteck").unwrap();
        assert_eq!(rect.fill.as_deref(), Some(t.shape_fill));
        assert_eq!(rect.line.as_deref(), Some(t.shape_line));
    }

    #[test]
    fn theme_switch_recolors_default_text_and_shapes() {
        let mut p = Presentation::default();
        let rect = p.add_shape(0, "rect").unwrap();
        // A custom colored free text keeps its color.
        let mut custom = SlideObject {
            id: 0,
            kind: ShapeKind::Text {
                text: "Eigene Farbe".into(),
                font: "Georgia".into(),
                size: 18.0,
                color: "#ff00ff".into(),
                bold: false,
                italic: false,
                underline: false,
                align: Align::Left,
                valign: VAlign::Top,
                bullet: false,
                role_is_title: false,
                role_is_body: false,
                own_font: false,
                own_color: false,
                own_rect: false,
            },
            x: 10.0,
            y: 10.0,
            w: 200.0,
            h: 40.0,
            fill: None,
            line: None,
            line_width: 2.0,
        };
        custom.id = p.next_id + 100;
        p.slides[0].objects.push(custom);
        p.apply_theme("nordlicht");
        let t = theme("nordlicht");
        let old = theme("strudel");
        assert_ne!(old.title_color, t.title_color);
        let title = &p.slides[0].objects[0];
        match &title.kind {
            ShapeKind::Text { color, font, .. } => {
                assert_eq!(color, t.title_color);
                assert_eq!(font, t.font);
            }
            _ => panic!("title must be text"),
        }
        let rect_obj = p.find_object(0, rect).unwrap();
        assert_eq!(rect_obj.fill.as_deref(), Some(t.shape_fill));
        assert_eq!(rect_obj.line.as_deref(), Some(t.shape_line));
        let custom = p.slides[0].objects.last().unwrap();
        match &custom.kind {
            ShapeKind::Text { color, .. } => assert_eq!(color, "#ff00ff"),
            _ => panic!(),
        }
    }

    #[test]
    fn json_limits_slides_objects_animations_and_text() {
        let mut p = Presentation::default();
        let base = p.slides[0].objects[0].clone();
        let make_objects = |count: usize, id_base: u32| -> Vec<SlideObject> {
            (0..count)
                .map(|i| {
                    let mut o = base.clone();
                    o.id = id_base + i as u32;
                    o
                })
                .collect()
        };
        let mut first = p.slides[0].clone();
        first.id = 1;
        first.objects = make_objects(MAX_OBJECTS_PER_SLIDE + 5, 1);
        first.animations = vec![
            Animation { object: 1, effect: "fade-in".into(), duration: 500, delay: 0, trigger: "click".into() };
            MAX_ANIMATIONS_PER_SLIDE + 5
        ];
        first.notes = "n".repeat(MAX_NOTES_TEXT_BYTES + 100);
        if let ShapeKind::Text { text, .. } = &mut first.objects[0].kind {
            *text = "x".repeat(MAX_OBJECT_TEXT_BYTES + 100);
        }
        let mut slides = vec![first];
        for i in 1..MAX_SLIDES + 5 {
            let mut s = p.slides[0].clone();
            s.id = i as u32 + 1;
            s.animations.clear();
            s.notes.clear();
            s.objects = make_objects(20, (i as u32 + 1) * 10_000);
            slides.push(s);
        }
        p.slides = slides;
        p.next_id = 1;
        let back = Presentation::from_json(&p.to_json()).unwrap();
        assert_eq!(back.slides.len(), MAX_SLIDES);
        assert_eq!(back.slides[0].objects.len(), MAX_OBJECTS_PER_SLIDE);
        assert!(back.slides.iter().all(|s| s.objects.len() <= MAX_OBJECTS_PER_SLIDE));
        assert_eq!(back.slides.iter().map(|s| s.objects.len()).sum::<usize>(), MAX_OBJECTS_TOTAL);
        assert!(back.slides.iter().all(|s| s.animations.len() <= MAX_ANIMATIONS_PER_SLIDE));
        assert!(back.slides[0].notes.len() <= MAX_NOTES_TEXT_BYTES);
        match &back.slides[0].objects[0].kind {
            ShapeKind::Text { text, .. } => assert!(text.len() <= MAX_OBJECT_TEXT_BYTES),
            _ => panic!("first object must be text"),
        }
    }

    #[test]
    fn json_roundtrip_preserves_presentation() {
        let mut p = Presentation::default();
        p.insert_slide(1, SlideLayout::TitleContent);
        p.add_shape(1, "ellipse");
        p.add_shape(1, "arrow");
        p.add_shape(1, "round");
        p.slides[1].notes = "Notizen für Folie 2".into();
        p.slides[1].background = Some("#112233".into());
        p.apply_theme("graphit");
        p.title = "Quartalsbericht".into();
        let json = p.to_json();
        let loaded = Presentation::from_json(&json).unwrap();
        assert_eq!(p.slides, loaded.slides);
        assert_eq!(p.theme, loaded.theme);
        assert_eq!(p.title, loaded.title);
        assert_eq!(loaded.next_id, loaded.slides.iter().flat_map(|s| s.objects.iter()).map(|o| o.id).max().unwrap() + 1);
        assert!(Presentation::from_json("{\"format\":\"x\"}").is_err());
        assert!(Presentation::from_json("nope").is_err());
    }

    #[test]
    fn word_count_counts_slide_text() {
        let p = Presentation::default();
        assert_eq!(p.word_count(), 2);
    }

    #[test]
    fn transition_and_theme_survive_save_and_load() {
        let mut p = Presentation::default();
        assert_eq!(p.theme().id, "strudel");
        p.transition = "fade".into();
        p.apply_theme("nordlicht");
        assert_eq!(p.theme().id, "nordlicht");
        let back = Presentation::from_json(&p.to_json()).unwrap();
        assert_eq!(back.transition, "fade");
        assert_eq!(back.theme().id, "nordlicht");
        // Unknown theme ids fall back to the default theme instead of failing.
        let mut p2 = Presentation::default();
        p2.apply_theme("gibt-es-nicht");
        assert_eq!(p2.theme().id, "strudel");
    }

    #[test]
    fn broken_and_foreign_json_are_rejected_with_readable_messages() {
        for bad in ["", "oops", "{}"] {
            let msg = Presentation::from_json(bad).unwrap_err();
            assert!(msg.starts_with("Die Datei"), "{bad}: {msg}");
        }
        // A Writer file is not a presentation.
        let foreign = crate::writer::Document::default().to_json();
        let msg = Presentation::from_json(&foreign).unwrap_err();
        assert!(msg.contains("beschädigt") || msg.contains("anderen Programm"), "{msg}");
    }

    #[test]
    fn text_edit_and_bounds_are_clamped_to_the_slide() {
        let mut p = Presentation::default();
        let id = p.slides[0].objects[0].id;
        p.find_object_mut(0, id).unwrap().set_text("Mein Titel".into());
        assert_eq!(p.slides[0].objects[0].text(), "Mein Titel");
        assert_eq!(p.slides[0].objects[0].text_role(), TextRole::Title);
        // Moving far outside and shrinking to zero is clamped to sane values.
        assert!(p.set_bounds(0, id, -500.0, -500.0, 0.0, 0.0));
        let o = p.find_object(0, id).unwrap();
        assert!(o.x >= 0.0 && o.y >= 0.0 && o.w >= 8.0 && o.h >= 2.0);
        assert!(o.x + o.w <= p.width + 0.01 && o.y + o.h <= p.height + 0.01);
    }

    #[test]
    fn picture_roundtrip_and_fit() {
        let mut p = Presentation::default();
        let n = p.slides.len();
        assert!(n >= 1);
        let id = p.add_picture(0, "data:image/png;base64,AAAA", 2000.0, 1000.0).unwrap();
        let o = p.slides[0].objects.iter().find(|o| o.id == id).unwrap();
        assert_eq!(o.kind_label(), "Bild");
        assert!((o.w - 576.0).abs() < 0.01 && (o.h - 288.0).abs() < 0.01, "{} x {}", o.w, o.h);
        assert!(o.fill.is_none() && o.line.is_none());
        let json = p.to_json();
        let back = Presentation::from_json(&json).unwrap();
        let ob = back.slides[0].objects.iter().find(|o| o.id == id).unwrap();
        assert!(matches!(&ob.kind, ShapeKind::Picture { src } if src.ends_with("AAAA")));
        // Missing src still loads (defaults) and stays a picture.
        let o2: SlideObject = serde_json::from_str(r#"{"id":7,"type":"picture","x":0,"y":0,"w":10,"h":10}"#).unwrap();
        assert_eq!(o2.kind_label(), "Bild");
    }

    #[test]
    fn animations_run_in_order_and_survive_save() {
        let mut p = Presentation::default();
        // Title slide has at least two objects (title + subtitle).
        let ids: Vec<u32> = p.slides[0].objects.iter().map(|o| o.id).collect();
        assert!(ids.len() >= 2, "seed slide objects: {ids:?}");
        let (title, sub) = (ids[0], ids[1]);
        let s = &mut p.slides[0];
        assert!(!s.add_animation(999, "appear", 500), "unknown object");
        assert!(!s.add_animation(title, "explode", 500), "unknown effect");
        assert!(s.add_animation(title, "fly-left", 800));
        assert!(s.add_animation(sub, "fade-out", 400));
        assert!(s.add_animation(title, "disappear", 200));
        assert_eq!(s.animations[0].effect_label(), "Von links hereingleiten");
        assert_eq!(s.animations[1].effect_label(), "Ausblenden");
        assert!(Animation::is_entrance("appear") && Animation::is_entrance("fly-up"));
        assert!(Animation::is_entrance("fade-in") && Animation::is_entrance("fly-down"));
        assert!(!Animation::is_entrance("fade-out") && !Animation::is_entrance("disappear"));

        // Step 0: title is hidden (waits for its entrance), subtitle visible.
        let at = |step: usize| {
            let plays = p.slides[0].objects_at(step);
            let f = |id: u32| plays.iter().find(|x| x.id == id).cloned().unwrap();
            (f(title), f(sub))
        };
        let (t0, s0) = at(0);
        assert!(!t0.visible && t0.effect.is_empty());
        assert!(s0.visible && s0.effect.is_empty());
        // Step 1: title flies in from the left.
        let (t1, _) = at(1);
        assert!(t1.visible && t1.effect == "fly-left" && t1.duration == 800 && !t1.leaving);
        // Step 2: subtitle fades out (visible while the animation runs).
        let (t2, s2) = at(2);
        assert!(t2.visible && t2.effect.is_empty(), "title stays, no replay");
        assert!(s2.visible && s2.effect == "fade-out" && s2.duration == 400 && s2.leaving);
        // Step 3: subtitle is gone, title disappears.
        let (t3, s3) = at(3);
        assert!(t3.visible && t3.effect == "disappear" && t3.leaving);
        assert!(!s3.visible && s3.effect.is_empty());
        // Beyond the end the same state is reported; the UI suppresses the
        // effect class when the user steps back.
        assert_eq!(at(4), at(3));

        // Reordering and removing.
        let s = &mut p.slides[0];
        assert!(s.move_animation(0, 1));
        assert_eq!(s.animations[0].object, sub);
        assert!(!s.move_animation(0, -1));
        assert!(!s.move_animation(2, 1));
        assert!(s.remove_animation(0));
        assert_eq!(s.animations.len(), 2);
        assert!(!s.remove_animation(9));

        // Save and load keep order, effect, duration and object.
        let back = Presentation::from_json(&p.to_json()).unwrap();
        assert_eq!(back.slides[0].animations, p.slides[0].animations);
        assert_eq!(back.slides[0].animations[0].duration, 800);
        // Deleting an object drops its animations.
        let mut p2 = back;
        let sub2 = p2.slides[0].animations[0].object;
        assert!(p2.remove_object(0, sub2));
        assert!(p2.slides[0].animations.iter().all(|a| a.object != sub2));
        // Files without animations still load; missing duration defaults to 700 ms.
        let old: Slide = serde_json::from_str(r#"{"id":1,"objects":[]}"#).unwrap();
        assert!(old.animations.is_empty());
        let a: Animation = serde_json::from_str(r#"{"object":2,"effect":"appear"}"#).unwrap();
        assert_eq!(a.duration, 700);
        assert_eq!(a.delay, 0);
    }

    #[test]
    fn animation_schedule_uses_trigger_and_delay() {
        let mut p = Presentation::default();
        let ids: Vec<u32> = p.slides[0].objects.iter().map(|o| o.id).collect();
        let (a, b) = (ids[0], ids[1]);
        let s = &mut p.slides[0];
        assert!(s.add_animation_triggered(a, "fade-in", 500, "click"));
        assert!(s.add_animation_triggered(b, "fly-down", 700, "with"));
        assert!(s.add_animation_triggered(a, "fade-out", 400, "after"));
        assert!(s.add_animation_triggered(b, "fly-left", 600, "click"));
        s.animations[0].delay = 200;
        s.animations[1].delay = 100;
        s.animations[2].delay = 300;
        s.animations[3].delay = 0;
        let sched = s.animation_schedule();
        // a: 200..700; b mit: 300..1000; a nach: 1000+300=1300..1700; b Klick danach: 1700..2300
        assert_eq!(sched, vec![(200, 500), (300, 700), (1300, 400), (1700, 600)]);
        // Rückwärtskompatibel: alte JSON-Dateien ohne delay laden mit 0.
        let old: Animation = serde_json::from_str(r#"{"object":2,"effect":"fly-left","duration":800,"trigger":"with"}"#).unwrap();
        assert_eq!(old.delay, 0);
    }
}

#[cfg(test)]
mod tests_j {
    use super::*;

    #[test]
    fn finished_exit_animation_hides_object_and_back_shows_it_again() {
        let mut p = Presentation::default();
        let oid = p.slides[0].objects[0].id;
        assert!(p.slides[0].add_animation_triggered(oid, "fade-out", 500, "click"));
        let s = &p.slides[0];
        // Während die Ausblend-Animation läuft: sichtbar, mit Effekt.
        let playing = s.objects_at_ex(1, true);
        let pl = playing.iter().find(|x| x.id == oid).unwrap();
        assert!(pl.visible && pl.leaving && pl.effect == "fade-out");
        // Nach Ablauf: Objekt ist weg (nicht mit Deckkraft 0 im Dokument).
        let done = s.objects_at_ex(1, false);
        let pl = done.iter().find(|x| x.id == oid).unwrap();
        assert!(!pl.visible && !pl.leaving && pl.effect.is_empty() && pl.duration == 0);
        // Zurückblättern: Objekt ist sauber wieder da.
        let back = s.objects_at_ex(0, false);
        let pl = back.iter().find(|x| x.id == oid).unwrap();
        assert!(pl.visible && !pl.leaving && pl.effect.is_empty());
    }

    #[test]
    fn transition_list_and_validation() {
        for want in ["none", "fade", "push-left", "push-right", "push-up", "push-down", "wipe", "dissolve"] {
            assert!(TRANSITIONS.iter().any(|(id, _)| *id == want), "Übergang {want} fehlt");
            assert_eq!(valid_transition(want), want);
        }
        assert_eq!(valid_transition("split"), "none");
        assert_eq!(transition_label("fade"), "Überblenden");
        assert_eq!(transition_label("wipe"), "Aufdecken");
    }
}

#[cfg(test)]
mod tests_master {
    use super::*;

    #[test]
    fn master_applies_to_inheriting_slides_and_keeps_own_formatting() {
        let mut p = Presentation::default();
        p.insert_slide(1, SlideLayout::TitleContent);
        // Eigenes Format auf dem Titel von Folie 2: Farbe und Position.
        let title_id = p.slides[1].objects[0].id;
        if let Some(o) = p.find_object_mut(1, title_id) {
            if let ShapeKind::Text { color, own_color, own_rect, .. } = &mut o.kind {
                *color = "#ff0000".into();
                *own_color = true;
                *own_rect = true;
            }
            o.x = 20.0;
        }
        p.master.bg_color = Some("#eef2ff".into());
        p.master.title_font = Some("Georgia".into());
        p.master.title_color = Some("#112233".into());
        p.master.body_font = Some("Verdana".into());
        p.master.body_color = Some("#445566".into());
        p.master.title_rect = Some([100.0, 20.0, 700.0, 90.0]);
        p.master.body_rect = Some([100.0, 150.0, 700.0, 300.0]);
        p.apply_master();
        // Folie 1: Titel erbt Schrift, Farbe und Platzhaltergröße.
        match &p.slides[0].objects[0].kind {
            ShapeKind::Text { font, color, .. } => {
                assert_eq!(font, "Georgia");
                assert_eq!(color, "#112233");
            }
            _ => panic!("Titel muss Text sein"),
        }
        assert_eq!((p.slides[0].objects[0].x, p.slides[0].objects[0].y, p.slides[0].objects[0].w, p.slides[0].objects[0].h), (100.0, 20.0, 700.0, 90.0));
        // Folie 1: Untertitel hat die Textrolle und erbt die Textwerte.
        match &p.slides[0].objects[1].kind {
            ShapeKind::Text { font, color, .. } => {
                assert_eq!(font, "Verdana");
                assert_eq!(color, "#445566");
            }
            _ => panic!("Untertitel muss Text sein"),
        }
        assert_eq!((p.slides[0].objects[1].x, p.slides[0].objects[1].y), (100.0, 150.0));
        // Folie 2: eigener Titel behält Farbe und Position, übernimmt aber die Schriftart.
        let t2 = p.find_object(1, title_id).unwrap();
        match &t2.kind {
            ShapeKind::Text { font, color, .. } => {
                assert_eq!(font, "Georgia");
                assert_eq!(color, "#ff0000");
            }
            _ => panic!("Titel muss Text sein"),
        }
        assert_eq!((t2.x, t2.y), (20.0, 36.0));
        // Freies Textfeld bleibt unberührt.
        let free = p.add_shape(1, "text").unwrap();
        let free_before = p.find_object(1, free).unwrap().clone();
        p.apply_master();
        assert_eq!(p.find_object(1, free).unwrap(), &free_before);
        // Eigener Folienhintergrund bleibt erhalten; Folien ohne eigenen Hintergrund bleiben None (Master greift beim Zeichnen).
        p.slides[1].background = Some("#000000".into());
        let back = Presentation::from_json(&p.to_json()).unwrap();
        assert_eq!(back.master, p.master);
        assert_eq!(back.slides[1].background.as_deref(), Some("#000000"));
        assert!(back.slides[0].background.is_none());
        // Neue Folie übernimmt den Master sofort.
        let i = p.insert_slide(2, SlideLayout::TitleContent);
        match &p.slides[i].objects[0].kind {
            ShapeKind::Text { font, color, .. } => {
                assert_eq!(font, "Georgia");
                assert_eq!(color, "#112233");
            }
            _ => panic!("Titel muss Text sein"),
        }
        assert_eq!((p.slides[i].objects[0].x, p.slides[i].objects[0].y, p.slides[i].objects[0].w, p.slides[i].objects[0].h), (100.0, 20.0, 700.0, 90.0));
        // Zurücksetzen: Master leer, erbende Felder wieder im Design, eigenes Format bleibt.
        p.reset_master();
        assert!(p.master.is_empty());
        let t = *p.theme();
        match &p.slides[0].objects[0].kind {
            ShapeKind::Text { font, color, .. } => {
                assert_eq!(font, t.font);
                assert_eq!(color, t.title_color);
            }
            _ => panic!("Titel muss Text sein"),
        }
        match &p.find_object(1, title_id).unwrap().kind {
            ShapeKind::Text { color, .. } => assert_eq!(color, "#ff0000"),
            _ => panic!("Titel muss Text sein"),
        }
    }
}
