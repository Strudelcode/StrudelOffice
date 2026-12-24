//! Slides: presentation model, slide layouts, shapes, design themes and
//! save/load. Coordinates are in slide units; a 16:9 slide is 960 x 540.

use crate::writer::Align;
use serde::{Deserialize, Serialize};

pub const SLIDES_FORMAT: &str = "strudel-slides";
pub const SLIDES_VERSION: u32 = 1;
pub const SLIDE_W: f32 = 960.0;
pub const SLIDE_H: f32 = 540.0;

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
pub const ANIM_TRIGGERS: &[(&str, &str)] = &[("click", "Klick"), ("with", "Mit vorheriger"), ("after", "Danach")];

impl Animation {
    pub fn trigger_label(&self) -> &'static str {
        ANIM_TRIGGERS.iter().find(|(id, _)| *id == self.trigger).map(|(_, l)| *l).unwrap_or("Klick")
    }
}

/// All animation effects: (id, label). The first four are entrances, the last two are exits.
pub const ANIM_EFFECTS: &[(&str, &str)] = &[
    ("appear", "Erscheinen"),
    ("fly-left", "Einfliegen von links"),
    ("fly-right", "Einfliegen von rechts"),
    ("fly-up", "Einfliegen von unten"),
    ("fade-out", "Ausblenden"),
    ("disappear", "Verschwinden"),
];

impl Animation {
    /// True for effects that make an object appear, false for exit effects.
    pub fn is_entrance(effect: &str) -> bool {
        matches!(effect, "appear" | "fly-left" | "fly-right" | "fly-up")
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
        self.animations.push(Animation { object, effect: effect.to_string(), duration: duration.clamp(100, 5000), trigger: trigger.to_string() });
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
            title: "Präsentation1".to_string(),
            theme: default_theme_id(),
            width: SLIDE_W,
            height: SLIDE_H,
            slides: Vec::new(),
            next_id: 1,
            transition: "none".to_string(),
            export_notes: Vec::new(),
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
                out.push(self.text_object(&t, 80.0, 150.0, 800.0, 120.0, "Präsentationstitel", true, 44.0, Align::Center, VAlign::Bottom));
                out.push(self.text_object(&t, 80.0, 290.0, 800.0, 60.0, "Untertitel", false, 24.0, Align::Center, VAlign::Top));
            }
            SlideLayout::TitleContent => {
                out.push(self.text_object(&t, 60.0, 36.0, 840.0, 80.0, "Titel hinzufügen", true, 36.0, Align::Left, VAlign::Bottom));
                out.push(self.text_object(&t, 60.0, 140.0, 840.0, 340.0, "Text hinzufügen", false, 22.0, Align::Left, VAlign::Top));
            }
            SlideLayout::TitleOnly => {
                out.push(self.text_object(&t, 60.0, 36.0, 840.0, 80.0, "Titel hinzufügen", true, 36.0, Align::Left, VAlign::Bottom));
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
        self.slides.insert(index, Slide { id, notes: String::new(), background: None, objects, animations: Vec::new() });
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
                    text: "Text hinzufügen".into(),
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
                if let ShapeKind::Text { font, color, role_is_title, role_is_body, .. } = &mut o.kind {
                    let is_default_role = *role_is_title || *role_is_body;
                    if is_default_role {
                        *font = new.font.to_string();
                        *color = if *role_is_title { new.title_color.to_string() } else { new.text_color.to_string() };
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
    }

    pub fn word_count(&self) -> usize {
        self.slides.iter().flat_map(|s| s.objects.iter()).map(|o| o.text().split_whitespace().count()).sum()
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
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
        // Guarantee unique ids and a fresh id counter.
        let mut max_id = 0u32;
        for s in &p.slides {
            max_id = max_id.max(s.id);
            for o in &s.objects {
                max_id = max_id.max(o.id);
            }
        }
        p.next_id = max_id.saturating_add(1).max(1);
        if p.width < 320.0 || p.height < 180.0 {
            p.width = SLIDE_W;
            p.height = SLIDE_H;
        }
        Ok(p)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
        assert_eq!(s.animations[0].effect_label(), "Einfliegen von links");
        assert_eq!(s.animations[1].effect_label(), "Ausblenden");
        assert!(Animation::is_entrance("appear") && Animation::is_entrance("fly-up"));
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
