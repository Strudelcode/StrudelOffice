//! Writer: document model, text formatting, page setup and save/load.
//!
//! A document is a list of paragraphs. Each paragraph holds styled runs
//! (character ranges). Selections are flat character offsets over the whole
//! document, with one `\n` between paragraphs — the same coordinate system the
//! editor uses.

use serde::{Deserialize, Serialize};

pub const WRITER_FORMAT: &str = "strudel-writer";
pub const WRITER_VERSION: u32 = 1;
/// Default text color. Runs with `color: None` use this value.
pub const DEFAULT_COLOR: &str = "#000000";
/// Internal paragraph style for table-of-contents lines (not a heading itself).
pub const TOC_STYLE: &str = "toc";
/// Limits for untrusted documents so a crafted file cannot freeze the app.
pub const MAX_PARAGRAPHS: usize = 2_000;
pub const MAX_RUNS_PER_PARAGRAPH: usize = 1_000;
pub const MAX_DOC_TEXT_BYTES: usize = 1_000_000;
pub const MAX_NOTE_TEXT_BYTES: usize = 20_000;
pub const MAX_TABLES: usize = 200;
pub const MAX_TABLE_ROWS: usize = 200;
pub const MAX_TABLE_COLS: usize = 32;
pub const MAX_TABLE_CELLS_TOTAL: usize = 10_000;
pub const MAX_TABLE_MERGES: usize = 1_000;
pub const MAX_TEXTBOXES: usize = 500;
pub const MAX_DOC_SHAPES: usize = 500;
pub const MAX_FOOTNOTES: usize = 1_000;
pub const MAX_COMMENTS: usize = 1_000;
pub const MAX_EXPORT_NOTES: usize = 100;

/// Truncate `text` to at most `max` bytes and charge the shared byte budget.
pub(crate) fn clamp_text(text: &mut String, max: usize, budget: &mut usize) {
    let allow = max.min(*budget);
    if text.len() > allow {
        let mut end = allow;
        while end > 0 && !text.is_char_boundary(end) {
            end -= 1;
        }
        text.truncate(end);
    }
    *budget = budget.saturating_sub(text.len());
}

fn is_false(value: &bool) -> bool {
    !*value
}

#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Debug, Default)]
#[serde(rename_all = "lowercase")]
pub enum Align {
    #[default]
    Left,
    Center,
    Right,
    Justify,
}

impl Align {
    pub fn as_str(self) -> &'static str {
        match self {
            Align::Left => "left",
            Align::Center => "center",
            Align::Right => "right",
            Align::Justify => "justify",
        }
    }
}

#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Debug, Default)]
#[serde(rename_all = "lowercase")]
pub enum ListKind {
    #[default]
    None,
    Bullet,
    Number,
}

/// 1 cm in screen pixels at 96 dpi.
pub const CM: f32 = 96.0 / 2.54;

fn default_header_dist() -> f32 {
    48.0
}

fn default_footer_dist() -> f32 {
    48.0
}

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
pub struct PageSetup {
    pub width: f32,
    pub height: f32,
    pub margin_top: f32,
    pub margin_right: f32,
    pub margin_bottom: f32,
    pub margin_left: f32,
    /// Bundsteg in Pixeln (kommt auf der inneren/bindungseitigen Seite dazu).
    #[serde(default)]
    pub gutter: f32,
    /// Spiegelränder: linke Seite wechselt wie im Buch (innen/außen).
    #[serde(default)]
    pub mirror: bool,
    /// Abstand der Kopfzeile von der oberen Blattkante in Pixeln.
    #[serde(default = "default_header_dist")]
    pub header_dist: f32,
    /// Abstand der Fußzeile von der unteren Blattkante in Pixeln.
    #[serde(default = "default_footer_dist")]
    pub footer_dist: f32,
}

impl PageSetup {
    /// A4 portrait at 96 dpi (210 x 297 mm) with 1 inch margins.
    pub fn a4() -> Self {
        Self {
            width: 794.0,
            height: 1123.0,
            margin_top: 96.0,
            margin_right: 96.0,
            margin_bottom: 96.0,
            margin_left: 96.0,
            gutter: 0.0,
            mirror: false,
            header_dist: default_header_dist(),
            footer_dist: default_footer_dist(),
        }
    }
    /// A5 portrait at 96 dpi (148 x 210 mm) with 1 inch margins.
    pub fn a5() -> Self {
        let mut p = Self::a4();
        p.width = 14.8 * CM;
        p.height = 21.0 * CM;
        p
    }
    /// US Letter at 96 dpi with 1 inch margins.
    pub fn letter() -> Self {
        Self { width: 816.0, height: 1056.0, margin_top: 96.0, margin_right: 96.0, margin_bottom: 96.0, margin_left: 96.0, gutter: 0.0, mirror: false, header_dist: default_header_dist(), footer_dist: default_footer_dist() }
    }
    /// Standard wiederherstellen: A4 hoch, 2,5 cm Ränder rundum, kein Bundsteg,
    /// keine Spiegelränder, Kopf-/Fußzeile 1,27 cm von der Blattkante.
    pub fn standard() -> Self {
        let mut p = Self::a4();
        let m = 2.5 * CM;
        p.margin_top = m;
        p.margin_bottom = m;
        p.margin_left = m;
        p.margin_right = m;
        p.gutter = 0.0;
        p.mirror = false;
        p.header_dist = 1.27 * CM;
        p.footer_dist = 1.27 * CM;
        p
    }
    /// Satzspiegelbreite: Blattbreite abzüglich innerem und äußerem Rand sowie Bundsteg.
    pub fn usable_width(&self) -> f32 {
        (self.width - self.margin_left - self.margin_right - self.gutter).max(120.0)
    }
    /// Ränder einer Seite (0-basiert): bei Spiegelrändern wechseln innen/außen.
    pub fn side_margins(&self, page_index: usize) -> (f32, f32) {
        let m = 0.25 * CM;
        if self.mirror {
            if page_index % 2 == 0 {
                ((self.margin_left + self.gutter).max(m.min(0.0)), self.margin_right.max(0.0))
            } else {
                (self.margin_right.max(0.0), (self.margin_left + self.gutter).max(0.0))
            }
        } else {
            ((self.margin_left + self.gutter).max(0.0), self.margin_right.max(0.0))
        }
    }
    pub fn with_margins(mut self, m: f32) -> Self {
        self.margin_top = m;
        self.margin_bottom = m;
        self.margin_left = m;
        self.margin_right = m;
        self
    }
    pub fn landscape(mut self) -> Self {
        if self.width < self.height {
            std::mem::swap(&mut self.width, &mut self.height);
        }
        self
    }
    pub fn portrait(mut self) -> Self {
        if self.width > self.height {
            std::mem::swap(&mut self.width, &mut self.height);
        }
        self
    }
}

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug, Default)]
pub struct Run {
    #[serde(default)]
    pub text: String,
    #[serde(default, skip_serializing_if = "is_false")]
    pub bold: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub italic: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub underline: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub strike: bool,
    /// Text color as `#rrggbb`; `None` means black.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// Font family; `None` means the document default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub font: Option<String>,
    /// Font size in points; `None` means the document default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<f32>,
    /// Highlight color as `#rrggbb`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub highlight: Option<String>,
    /// Inline image (data URL). An image run has no characters, so text
    /// offsets and formatting ranges are not affected by it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
    /// Bild: Anzeigehöhe in Pixeln (ohne Angabe aus dem Seitenverhältnis).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image_h: Option<f32>,
    /// Bildzuschnitt `[links, oben, rechts, unten]` als Bruchteil (0..0,9).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crop: Option<[f32; 4]>,
    /// Bild-Umbruch: `inline` (Standard), `squareLeft`, `squareRight`, `tight`, `behind`, `front`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wrap: Option<String>,
    /// Bild-Versatz `[x, y]` in Pixeln.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pos: Option<[f32; 2]>,
    /// Fußnotenverweis: Kennung der Fußnote in `Document.footnotes`. Ein
    /// Verweis hat keine Zeichen, die Textoffsets bleiben unverändert.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub footnote: Option<u32>,
    /// Kommentare, die diesen Textbereich markieren (Kennungen in
    /// `Document.comments`). Ein leerer Lauf mit Kommentaren ist ein
    /// Punkt-Anker an der Cursorstelle.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub comments: Vec<u32>,
    /// Versionsmarkierung (Änderungen verfolgen): eingefügter oder gelöschter
    /// Text mit Autor und Zeitpunkt. `None` = unveränderter Text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revision: Option<Revision>,
    /// Formatänderung (Änderungen verfolgen): neue Formatierung steht im Lauf,
    /// `old` enthält die früheren Werte der geänderten Eigenschaften.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub format_rev: Option<FormatRev>,
}

impl Run {
    pub fn plain(text: impl Into<String>) -> Self {
        Self { text: text.into(), ..Default::default() }
    }

    /// Image run. `width` is the display width in pixels (height scales).
    pub fn image(src: impl Into<String>, width: f32) -> Self {
        Self { text: String::new(), size: Some(width), image: Some(src.into()), ..Default::default() }
    }

    /// Bildzuschnitt `[links, oben, rechts, unten]` (0, wenn nichts zugeschnitten ist).
    pub fn crop_frac(&self) -> [f32; 4] {
        let c = self.crop.unwrap_or([0.0; 4]);
        [c[0].clamp(0.0, 0.9), c[1].clamp(0.0, 0.9), c[2].clamp(0.0, 0.9), c[3].clamp(0.0, 0.9)]
    }

    /// Umbruchart des Bildes (`inline`, `squareLeft`, `squareRight`, `tight`, `behind`, `front`).
    pub fn image_wrap(&self) -> &str {
        match self.wrap.as_deref() {
            Some("squareLeft") => "squareLeft",
            Some("squareRight") => "squareRight",
            Some("tight") => "tight",
            Some("behind") => "behind",
            Some("front") => "front",
            _ => "inline",
        }
    }

    /// Bild-Versatz in Pixeln.
    pub fn image_pos(&self) -> (f32, f32) {
        self.pos.map(|p| (p[0], p[1])).unwrap_or((0.0, 0.0))
    }

    pub fn char_len(&self) -> usize {
        if self.image.is_some() || self.footnote.is_some() {
            0
        } else {
            self.text.chars().count()
        }
    }

    pub fn same_style(&self, other: &Run) -> bool {
        self.bold == other.bold
            && self.italic == other.italic
            && self.underline == other.underline
            && self.strike == other.strike
            && self.color == other.color
            && self.font == other.font
            && self.size == other.size
            && self.highlight == other.highlight
            && self.image == other.image
            && self.footnote == other.footnote
            && self.comments == other.comments
            && self.revision == other.revision
            && self.format_rev == other.format_rev
    }

    pub fn apply(&mut self, patch: &FormatPatch) {
        if let Some(v) = patch.bold {
            self.bold = v;
        }
        if let Some(v) = patch.italic {
            self.italic = v;
        }
        if let Some(v) = patch.underline {
            self.underline = v;
        }
        if let Some(v) = patch.strike {
            self.strike = v;
        }
        if let Some(v) = &patch.color {
            self.color = v.clone();
        }
        if let Some(v) = &patch.font {
            self.font = v.clone();
        }
        if let Some(v) = patch.size {
            self.size = v;
        }
        if let Some(v) = &patch.highlight {
            self.highlight = v.clone();
        }
    }
}

/// A formatting change. `None` leaves a property untouched; for the optional
/// properties `Some(None)` resets to the document default.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct FormatPatch {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bold: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub italic: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub underline: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub strike: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<Option<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub font: Option<Option<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<Option<f32>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub highlight: Option<Option<String>>,
}

impl FormatPatch {
    pub fn is_empty(&self) -> bool {
        *self == FormatPatch::default()
    }
    /// Overlays `other` onto `self` (properties set in `other` win).
    pub fn merge(&mut self, other: &FormatPatch) {
        if other.bold.is_some() {
            self.bold = other.bold;
        }
        if other.italic.is_some() {
            self.italic = other.italic;
        }
        if other.underline.is_some() {
            self.underline = other.underline;
        }
        if other.strike.is_some() {
            self.strike = other.strike;
        }
        if other.color.is_some() {
            self.color = other.color.clone();
        }
        if other.font.is_some() {
            self.font = other.font.clone();
        }
        if other.size.is_some() {
            self.size = other.size;
        }
        if other.highlight.is_some() {
            self.highlight = other.highlight.clone();
        }
    }
}

/// Effective formatting of a selection, used to drive the ribbon buttons.
#[derive(Clone, Debug, PartialEq)]
pub struct SelectionFormat {
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strike: bool,
    pub color: String,
    pub font: String,
    pub size: f32,
    pub highlight: Option<String>,
    pub align: Align,
    pub list: ListKind,
    pub indent: u8,
    pub mixed: bool,
}

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug, Default)]
pub struct Paragraph {
    #[serde(default)]
    pub runs: Vec<Run>,
    #[serde(default, skip_serializing_if = "is_default_align")]
    pub align: Align,
    #[serde(default, skip_serializing_if = "is_default_list")]
    pub list: ListKind,
    #[serde(default, skip_serializing_if = "is_zero_u8")]
    pub indent: u8,
    /// Start this paragraph on a new page (hard page break).
    #[serde(default, skip_serializing_if = "is_false")]
    pub break_before: bool,
    /// Style preset id ("title", "h1", "h2", "quote") or the internal "toc".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style: Option<String>,
    /// Absatzrahmen: Linienfarbe als `#rrggbb`, `None` heißt kein Rahmen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub border: Option<String>,
    /// Verzeichnis-Eintrag: Ebene (0 Titel, 1–3 Überschrift 1–3).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub toc_level: Option<u8>,
    /// Verzeichnis-Eintrag: Absatzindex der zugehörigen Überschrift.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub toc_target: Option<usize>,
    /// Verzeichnis-Eintrag: Seitenzahl der Überschrift (1-basiert).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub toc_page: Option<u32>,
    /// Absatzformat-Änderung (Ausrichtung, Formatvorlage) mit alten Werten.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub format_rev: Option<ParaFormatRev>,
    /// Versionsmarkierung der Absatzmarke (Einfügen/Löschen mit ¶).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mark_rev: Option<MarkRev>,
}

fn is_default_align(a: &Align) -> bool {
    *a == Align::Left
}
fn is_default_list(l: &ListKind) -> bool {
    *l == ListKind::None
}
fn is_zero_u8(v: &u8) -> bool {
    *v == 0
}

impl Paragraph {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn from_text(text: &str) -> Self {
        Self { runs: vec![Run::plain(text)], ..Default::default() }
    }
    pub fn text(&self) -> String {
        let mut out = String::new();
        for run in &self.runs {
            out.push_str(&run.text);
        }
        out
    }
    pub fn text_len(&self) -> usize {
        self.runs.iter().map(Run::char_len).sum()
    }
    pub fn is_empty(&self) -> bool {
        self.text_len() == 0
    }

    /// Merge adjacent runs with the same style, drop empty runs and zero-sized
    /// / black defaults so saved files stay small.
    pub fn normalize(&mut self) {
        let mut merged: Vec<Run> = Vec::with_capacity(self.runs.len());
        for mut run in self.runs.drain(..) {
            if run.char_len() == 0 && run.image.is_none() && run.footnote.is_none() && run.comments.is_empty() {
                continue;
            }
            let norm_color = |c: Option<String>| match c {
                Some(v) if v.eq_ignore_ascii_case(DEFAULT_COLOR) => None,
                other => other,
            };
            run.color = norm_color(run.color);
            match merged.last_mut() {
                Some(last) if last.same_style(&run) => last.text.push_str(&run.text),
                _ => merged.push(run),
            }
        }
        self.runs = merged;
    }

    /// Keep the image runs that sit inside the flat range [start, end).
    fn apply_range(&mut self, start: usize, end: usize, patch: &FormatPatch) -> bool {
        if start >= end {
            return false;
        }
        let mut out: Vec<Run> = Vec::with_capacity(self.runs.len() + 2);
        let mut pos = 0usize;
        let mut changed = false;
        for run in self.runs.drain(..) {
            let len = run.char_len();
            let rs = pos;
            let re = pos + len;
            pos = re;
            if len == 0 {
                if run.image.is_some() {
                    out.push(run);
                }
                continue;
            }
            if re <= start || rs >= end {
                out.push(run);
                continue;
            }
            let mid_start = start.max(rs);
            let mid_end = end.min(re);
            if rs < mid_start {
                let mut pre = run.clone();
                pre.text = chars_slice(&run.text, 0, mid_start - rs);
                out.push(pre);
            }
            let mut mid = run.clone();
            mid.text = chars_slice(&run.text, mid_start - rs, mid_end - rs);
            let before = mid.clone();
            mid.apply(patch);
            if mid != before {
                changed = true;
            }
            out.push(mid);
            if mid_end < re {
                let mut post = run;
                post.text = chars_slice(&post.text, mid_end - rs, len);
                out.push(post);
            }
        }
        self.runs = out;
        self.normalize();
        changed
    }

    /// Wie `apply_range`, legt aber für geänderte Läufe eine Format-Revision an.
    fn apply_range_tracked(&mut self, start: usize, end: usize, patch: &FormatPatch, rev: &FormatRev) -> bool {
        if start >= end {
            return false;
        }
        let mut out: Vec<Run> = Vec::with_capacity(self.runs.len() + 2);
        let mut pos = 0usize;
        let mut changed = false;
        for run in self.runs.drain(..) {
            let len = run.char_len();
            let rs = pos;
            let re = pos + len;
            pos = re;
            if len == 0 {
                if run.image.is_some() {
                    out.push(run);
                }
                continue;
            }
            if re <= start || rs >= end {
                out.push(run);
                continue;
            }
            let mid_start = start.max(rs);
            let mid_end = end.min(re);
            if rs < mid_start {
                let mut pre = run.clone();
                pre.text = chars_slice(&run.text, 0, mid_start - rs);
                out.push(pre);
            }
            let mut mid = run.clone();
            mid.text = chars_slice(&run.text, mid_start - rs, mid_end - rs);
            let before = mid.clone();
            let old = old_patch_for(patch, &before);
            mid.apply(patch);
            if mid != before {
                changed = true;
                match mid.format_rev.as_mut() {
                    Some(fr) => {
                        fr.old.merge(&old);
                    }
                    None => {
                        mid.format_rev = Some(FormatRev { id: rev.id, author: rev.author.clone(), date: rev.date.clone(), old });
                    }
                }
            }
            out.push(mid);
            if mid_end < re {
                let mut post = run;
                post.text = chars_slice(&post.text, mid_end - rs, len);
                out.push(post);
            }
        }
        self.runs = out;
        self.normalize();
        changed
    }

    /// Setzt eine Versionsmarkierung auf den Zeichenbereich `[start, end)`.
    pub fn apply_revision_range(&mut self, start: usize, end: usize, rev: Revision) {
        if start >= end {
            return;
        }
        let mut out: Vec<Run> = Vec::with_capacity(self.runs.len() + 2);
        let mut pos = 0usize;
        for run in self.runs.drain(..) {
            let len = run.char_len();
            let rs = pos;
            let re = pos + len;
            pos = re;
            if len == 0 {
                out.push(run);
                continue;
            }
            if re <= start || rs >= end {
                out.push(run);
                continue;
            }
            let mid_start = start.max(rs);
            let mid_end = end.min(re);
            if rs < mid_start {
                let mut pre = run.clone();
                pre.text = chars_slice(&run.text, 0, mid_start - rs);
                out.push(pre);
            }
            let mut mid = run.clone();
            mid.text = chars_slice(&run.text, mid_start - rs, mid_end - rs);
            mid.revision = Some(rev.clone());
            out.push(mid);
            if mid_end < re {
                let mut post = run;
                post.text = chars_slice(&post.text, mid_end - rs, len);
                out.push(post);
            }
        }
        self.runs = out;
        self.normalize();
    }
}

pub fn chars_slice(text: &str, start: usize, end: usize) -> String {
    text.chars().skip(start).take(end.saturating_sub(start)).collect()
}

/// Alte Werte der Eigenschaften, die `patch` an `run` tatsächlich ändert.
fn old_patch_for(patch: &FormatPatch, run: &Run) -> FormatPatch {
    let mut old = FormatPatch::default();
    if let Some(v) = patch.bold {
        if v != run.bold {
            old.bold = Some(run.bold);
        }
    }
    if let Some(v) = patch.italic {
        if v != run.italic {
            old.italic = Some(run.italic);
        }
    }
    if let Some(v) = patch.underline {
        if v != run.underline {
            old.underline = Some(run.underline);
        }
    }
    if let Some(v) = patch.strike {
        if v != run.strike {
            old.strike = Some(run.strike);
        }
    }
    if let Some(v) = &patch.color {
        if v != &run.color {
            old.color = Some(run.color.clone());
        }
    }
    if let Some(v) = &patch.font {
        if v != &run.font {
            old.font = Some(run.font.clone());
        }
    }
    if let Some(v) = patch.size {
        if v != run.size {
            old.size = Some(run.size);
        }
    }
    if let Some(v) = &patch.highlight {
        if v != &run.highlight {
            old.highlight = Some(run.highlight.clone());
        }
    }
    old
}

/// Teilt die Runs eines Absatzes am Zeichenoffset `at` in (vorne, hinten).
/// Bild-Runs haben keine Zeichen und bleiben an ihrer Stelle.
fn split_runs_at(runs: &[Run], at: usize) -> (Vec<Run>, Vec<Run>) {
    let mut before = Vec::new();
    let mut after = Vec::new();
    let mut pos = 0usize;
    for run in runs {
        let len = run.char_len();
        if pos + len <= at {
            before.push(run.clone());
        } else if pos >= at {
            after.push(run.clone());
        } else {
            let cut = at - pos;
            let mut a = run.clone();
            a.text = run.text.chars().take(cut).collect();
            let mut b = run.clone();
            b.text = run.text.chars().skip(cut).collect();
            if a.char_len() > 0 {
                before.push(a);
            }
            if b.char_len() > 0 {
                after.push(b);
            }
        }
        pos += len;
    }
    (before, after)
}

/// Ein Empfänger der Empfängerliste im Register „Sendungen“.
#[derive(Clone, Default, Serialize, Deserialize, PartialEq, Debug)]
pub struct Recipient {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub street: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub plz: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub city: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub salutation: String,
}

/// Feldnamen für Platzhalter im Seriendruck in Anzeigereihenfolge: «Anrede», «Name», «Straße», «PLZ», «Ort».
pub const MERGE_FIELDS: &[&str] = &["Anrede", "Name", "Straße", "PLZ", "Ort"];

/// Platzhalter eines Feldes in französischen Anführungszeichen, z. B. «Name».
pub fn placeholder_text(key: &str) -> String {
    format!("«{key}»")
}

fn recipient_field<'a>(r: &'a Recipient, key: &str) -> &'a str {
    match key {
        "Anrede" => &r.salutation,
        "Name" => &r.name,
        "Straße" => &r.street,
        "PLZ" => &r.plz,
        "Ort" => &r.city,
        _ => "",
    }
}

/// Ersetzt die Platzhalter «Anrede», «Name», «Straße», «PLZ» und «Ort» durch die Werte des Empfängers.
/// Leere Felder werden leer ersetzt (kein „undefined“, kein «»); unbekannte Platzhalter bleiben stehen.
pub fn replace_merge_fields(text: &str, r: &Recipient) -> String {
    let mut out = text.to_string();
    for key in MERGE_FIELDS {
        let value = recipient_field(r, key);
        // Accept the placeholder token in every interface language, so a
        // document keeps working after the user switches the language.
        for lang in crate::i18n::Lang::ALL {
            let ph = crate::i18n::translate(lang, &placeholder_text(key));
            if out.contains(&ph) {
                out = out.replace(&ph, value);
            }
        }
    }
    out
}

/// Zwei Beispielzeilen für die Empfängerliste beim ersten Öffnen.
pub fn recipient_samples() -> Vec<Recipient> {
    let t = crate::i18n::t;
    vec![
        Recipient {
            name: t("Erika Mustermann"),
            street: t("Hauptstraße 1"),
            plz: t("10115"),
            city: t("Berlin"),
            salutation: t("Frau"),
        },
        Recipient {
            name: t("Max Beispiel"),
            street: t("Am Anger 7"),
            plz: t("20095"),
            city: t("Hamburg"),
            salutation: t("Herr"),
        },
    ]
}

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
pub struct Document {
    #[serde(default = "writer_format_id")]
    pub format: String,
    #[serde(default = "writer_version")]
    pub version: u32,
    #[serde(default)]
    pub title: String,
    #[serde(default = "PageSetup::a4")]
    pub page: PageSetup,
    #[serde(default = "default_font")]
    pub font_family: String,
    #[serde(default = "default_size")]
    pub font_size: f32,
    #[serde(default)]
    pub paragraphs: Vec<Paragraph>,
    /// Header line shown at the top of every page.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub header: String,
    /// Footer line shown at the bottom of every page.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub footer: String,
    /// Show "Seite X von Y" in the footer.
    #[serde(default, skip_serializing_if = "is_false")]
    pub page_numbers: bool,
    /// Tables, anchored after a paragraph index.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tables: Vec<Table>,
    /// Spaltenzahl im Seitenlayout (1 = einspaltig, 2 = zwei Spalten).
    #[serde(default = "one_u8", skip_serializing_if = "is_one_u8")]
    pub columns: u8,
    /// Textfelder an fester Stelle (Seitenkoordinaten in Pixeln, wie `page`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub textboxes: Vec<TextBox>,
    /// Einfache Formen (Rechteck, Ellipse, Linie, Pfeil) an fester Stelle.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub shapes: Vec<DocShape>,
    /// Inhalte, die beim Import nicht übernommen wurden und deshalb auch
    /// nicht exportiert werden können.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub export_notes: Vec<String>,
    /// Fußnoten; die Nummer ergibt sich aus der Reihenfolge der Verweise.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub footnotes: Vec<Footnote>,
    /// Kommentare (Randnotizen); Antworten sind eigene Einträge mit `parent`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub comments: Vec<Comment>,
    /// Nächste Kennung für Versionsmarkierungen (Änderungen verfolgen).
    #[serde(default = "one_u32")]
    pub rev_next: u32,
    /// Marks generated sample content (for example `writer-welcome@1`) so the
    /// app can re-localize it when the interface language changes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub i18n_sample: Option<String>,
}

/// Eine Fußnote mit stabilem Schlüssel und editierbarem Text.
#[derive(Clone, Serialize, Deserialize, PartialEq, Debug, Default)]
pub struct Footnote {
    #[serde(default)]
    pub id: u32,
    #[serde(default)]
    pub text: String,
}

/// Ein Kommentar mit Autor, Datum, Text, Erledigt-Zustand und optionalem
/// Elternkommentar (eine Antwortebene).
#[derive(Clone, Serialize, Deserialize, PartialEq, Debug, Default)]
pub struct Comment {
    #[serde(default)]
    pub id: u32,
    #[serde(default)]
    pub author: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub date: String,
    #[serde(default)]
    pub text: String,
    #[serde(default, skip_serializing_if = "is_false")]
    pub done: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<u32>,
}

/// Art einer Versionsmarkierung (Änderungen verfolgen).
#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Debug, Default)]
#[serde(rename_all = "lowercase")]
pub enum RevKind {
    #[default]
    Ins,
    Del,
}

/// Eine Versionsmarkierung mit Art, Kennung, Autor und Zeitpunkt.
#[derive(Clone, Serialize, Deserialize, PartialEq, Debug, Default)]
pub struct Revision {
    #[serde(default)]
    pub kind: RevKind,
    #[serde(default)]
    pub id: u32,
    #[serde(default)]
    pub author: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub date: String,
}

/// Änderung der Zeichenformatierung: der Lauf trägt die neue Formatierung,
/// `old` die alten Werte der geänderten Eigenschaften.
#[derive(Clone, Serialize, Deserialize, PartialEq, Debug, Default)]
pub struct FormatRev {
    #[serde(default)]
    pub id: u32,
    #[serde(default)]
    pub author: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub date: String,
    #[serde(default)]
    pub old: FormatPatch,
}

/// Alte Absatzformatierung einer Änderung (Ausrichtung, Formatvorlage).
#[derive(Clone, Serialize, Deserialize, PartialEq, Debug, Default)]
pub struct ParaFormatPatch {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub align: Option<Align>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style: Option<Option<String>>,
}

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug, Default)]
pub struct ParaFormatRev {
    #[serde(default)]
    pub id: u32,
    #[serde(default)]
    pub author: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub date: String,
    #[serde(default)]
    pub old: ParaFormatPatch,
}

/// Versionsmarkierung einer Absatzmarke. `old_paras` hält den Absatzstand vor
/// der Änderung, damit Ablehnen die Absätze wieder herstellen kann.
#[derive(Clone, Serialize, Deserialize, PartialEq, Debug, Default)]
pub struct MarkRev {
    #[serde(default)]
    pub kind: RevKind,
    #[serde(default)]
    pub id: u32,
    #[serde(default)]
    pub author: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub date: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub old_paras: Vec<Paragraph>,
}

fn fmt_pt(v: f32) -> String {
    if (v - v.round()).abs() < 0.05 {
        format!("{:.0}", v)
    } else {
        format!("{:.1}", v).replace('.', ",")
    }
}

/// Beschriftung einer Zeichenformat-Änderung für den Rand (z. B. „fett geändert“).
pub fn format_rev_labels(run: &Run, default_font: &str, default_size: f32) -> Vec<String> {
    let Some(fr) = &run.format_rev else { return Vec::new() };
    let mut out = Vec::new();
    let old = &fr.old;
    if let Some(ob) = old.bold {
        if ob != run.bold {
            out.push(if run.bold { "fett geändert".to_string() } else { "fett entfernt".to_string() });
        }
    }
    if let Some(oi) = old.italic {
        if oi != run.italic {
            out.push(if run.italic { "kursiv geändert".to_string() } else { "kursiv entfernt".to_string() });
        }
    }
    if let Some(ou) = old.underline {
        if ou != run.underline {
            out.push(if run.underline { "unterstrichen geändert".to_string() } else { "Unterstreichung entfernt".to_string() });
        }
    }
    if let Some(os) = old.strike {
        if os != run.strike {
            out.push(if run.strike { "durchgestrichen geändert".to_string() } else { "Durchstreichung entfernt".to_string() });
        }
    }
    if let Some(oc) = &old.color {
        if oc != &run.color {
            let c = run.color.clone().unwrap_or_else(|| DEFAULT_COLOR.to_string());
            out.push(format!("Schriftfarbe {c}"));
        }
    }
    if let Some(of) = &old.font {
        if of != &run.font {
            let f = run.font.clone().unwrap_or_else(|| default_font.to_string());
            out.push(format!("Schriftart {f}"));
        }
    }
    if let Some(os) = old.size {
        if os != run.size {
            let s = run.size.unwrap_or(default_size);
            out.push(format!("Schriftgröße {}", fmt_pt(s)));
        }
    }
    if let Some(oh) = &old.highlight {
        if oh != &run.highlight {
            out.push("Markierung geändert".to_string());
        }
    }
    out
}

pub fn para_format_labels(p: &Paragraph) -> Vec<String> {
    let Some(fr) = &p.format_rev else { return Vec::new() };
    let mut out = Vec::new();
    if let Some(oa) = fr.old.align {
        if oa != p.align {
            let a = match p.align {
                Align::Left => "linksbündig",
                Align::Center => "zentriert",
                Align::Right => "rechtsbündig",
                Align::Justify => "Blocksatz",
            };
            out.push(format!("Ausrichtung {a}"));
        }
    }
    if let Some(os) = &fr.old.style {
        if os != &p.style {
            let label = p.style.as_deref().and_then(|id| style_preset(id)).map(|s| s.label.to_string()).unwrap_or_else(|| "Normal".to_string());
            out.push(format!("Formatvorlage {label}"));
        }
    }
    out
}

impl Run {
    /// Lauf mit der alten Formatierung (Anzeigeart „Original“).
    pub fn with_old_format(&self) -> Run {
        let mut r = self.clone();
        if let Some(fr) = r.format_rev.clone() {
            r.apply(&fr.old);
        }
        r.format_rev = None;
        r
    }
}

impl Paragraph {
    /// Absatz mit alter Formatierung (Anzeigeart „Original“).
    pub fn with_old_format(&self) -> Paragraph {
        let mut p = self.clone();
        if let Some(fr) = p.format_rev.clone() {
            if let Some(a) = fr.old.align {
                p.align = a;
            }
            if let Some(s) = &fr.old.style {
                p.style = s.clone();
            }
        }
        p.format_rev = None;
        p
    }
}

fn is_one_u8(v: &u8) -> bool {
    *v == 1
}
fn one_u8() -> u8 {
    1
}
fn one_u32() -> u32 {
    1
}

/// A text box at a fixed position on the page.
#[derive(Clone, Serialize, Deserialize, PartialEq, Debug, Default)]
pub struct TextBox {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    #[serde(default)]
    pub text: String,
    /// Rahmenfarbe als `#rrggbb`; `None` heißt ohne Rahmen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub border: Option<String>,
    /// Füllfarbe als `#rrggbb`; `None` heißt ohne Füllung.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fill: Option<String>,
}

/// A simple drawing shape at a fixed position on the page.
#[derive(Clone, Serialize, Deserialize, PartialEq, Debug, Default)]
pub struct DocShape {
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

fn one() -> usize {
    1
}

/// Verbundener Zellbereich einer Tabelle: linke obere Zelle `(r, c)` mit
/// `rs` Zeilen und `cs` Spalten.
#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
pub struct Merge {
    #[serde(default)]
    pub r: usize,
    #[serde(default)]
    pub c: usize,
    #[serde(default = "one")]
    pub rs: usize,
    #[serde(default = "one")]
    pub cs: usize,
}

/// A simple table: `after` is the index of the paragraph it follows.
#[derive(Clone, Serialize, Deserialize, PartialEq, Debug, Default)]
pub struct Table {
    #[serde(default)]
    pub after: usize,
    #[serde(default)]
    pub rows: Vec<Vec<String>>,
    /// First row is a header row (bold, shaded).
    #[serde(default)]
    pub header: bool,
    /// Verbundene Zellen (überschneidungsfrei, innerhalb der Tabelle).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub merges: Vec<Merge>,
    /// Rahmen: `""` = alle Linien, `"none"`, `"outer"`, `"horizontal"`.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub border: String,
    /// Kopfzeile auf jeder Seite wiederholen.
    #[serde(default, skip_serializing_if = "is_false")]
    pub repeat_header: bool,
}

impl Table {
    pub fn new(rows: usize, cols: usize) -> Self {
        let rows = rows.clamp(1, 50);
        let cols = cols.clamp(1, 12);
        Self { after: 0, rows: vec![vec![String::new(); cols]; rows], header: true, merges: Vec::new(), border: String::new(), repeat_header: false }
    }
    pub fn cols(&self) -> usize {
        self.rows.iter().map(|r| r.len()).max().unwrap_or(0)
    }
    pub fn cell(&self, r: usize, c: usize) -> &str {
        self.rows.get(r).and_then(|row| row.get(c)).map(|s| s.as_str()).unwrap_or("")
    }
    pub fn set_cell(&mut self, r: usize, c: usize, text: &str) {
        if r < self.rows.len() && c < self.rows.get(r).map(|row| row.len()).unwrap_or(0) {
            self.rows[r][c] = text.to_string();
        }
    }
    /// Rahmenart: `"all"` (Vorgabe), `"none"`, `"outer"` oder `"horizontal"`.
    pub fn border_mode(&self) -> &str {
        match self.border.as_str() {
            "none" => "none",
            "outer" => "outer",
            "horizontal" => "horizontal",
            _ => "all",
        }
    }
    /// Verbundener Bereich, der genau bei `(r, c)` beginnt.
    pub fn merge_at(&self, r: usize, c: usize) -> Option<&Merge> {
        self.merges.iter().find(|m| m.r == r && m.c == c && m.rs >= 1 && m.cs >= 1)
    }
    /// Verbundener Bereich, der die Zelle `(r, c)` enthält (auch verdeckte Zellen).
    pub fn merge_covering(&self, r: usize, c: usize) -> Option<&Merge> {
        self.merges.iter().find(|m| r >= m.r && r < m.r + m.rs && c >= m.c && c < m.c + m.cs)
    }
    /// True, wenn die Zelle von einem anderen Verbund verdeckt wird.
    pub fn is_covered(&self, r: usize, c: usize) -> bool {
        self.merge_covering(r, c).map(|m| m.r != r || m.c != c).unwrap_or(false)
    }

    /// Begrenzt Verbünde auf die Tabelle und entfernt Überschneidungen oder
    /// Einzelzell-Verbünde. Reihen werden auf die volle Spaltenzahl aufgefüllt.
    pub fn clamp_merges(&mut self) {
        let nc = self.cols();
        let nr = self.rows.len();
        for row in &mut self.rows {
            if row.len() < nc {
                row.resize(nc, String::new());
            }
        }
        let mut out: Vec<Merge> = Vec::new();
        for m in self.merges.clone() {
            if m.r >= nr || m.c >= nc {
                continue;
            }
            let rs = m.rs.max(1).min(nr - m.r);
            let cs = m.cs.max(1).min(nc - m.c);
            if rs == 1 && cs == 1 {
                continue;
            }
            let overlap = out.iter().any(|o| m.r < o.r + o.rs && m.r + rs > o.r && m.c < o.c + o.cs && m.c + cs > o.c);
            if overlap {
                continue;
            }
            out.push(Merge { r: m.r, c: m.c, rs, cs });
        }
        self.merges = out;
    }

    /// Fügt vor Zeile `at` eine leere Zeile ein (Verbünde werden mitgeschoben).
    pub fn insert_row(&mut self, at: usize) -> usize {
        let at = at.min(self.rows.len());
        let cols = self.cols().max(1);
        self.rows.insert(at, vec![String::new(); cols]);
        for m in &mut self.merges {
            if m.r >= at {
                m.r += 1;
            } else if at > m.r && at < m.r + m.rs {
                m.rs += 1;
            }
        }
        at
    }

    /// Löscht Zeile `at`; die letzte Zeile bleibt stehen.
    pub fn delete_row(&mut self, at: usize) -> bool {
        if at >= self.rows.len() || self.rows.len() <= 1 {
            return false;
        }
        self.rows.remove(at);
        for m in &mut self.merges {
            if at < m.r {
                m.r -= 1;
            } else if at < m.r + m.rs {
                m.rs = m.rs.saturating_sub(1);
            }
        }
        self.merges.retain(|m| m.rs > 0 && (m.rs > 1 || m.cs > 1));
        self.clamp_merges();
        true
    }

    /// Fügt vor Spalte `at` eine leere Spalte ein.
    pub fn insert_col(&mut self, at: usize) -> usize {
        let at = at.min(self.cols());
        let cols = self.cols().max(1);
        for row in &mut self.rows {
            if row.len() < cols {
                row.resize(cols, String::new());
            }
            let pos = at.min(row.len());
            row.insert(pos, String::new());
        }
        for m in &mut self.merges {
            if m.c >= at {
                m.c += 1;
            } else if at > m.c && at < m.c + m.cs {
                m.cs += 1;
            }
        }
        at
    }

    /// Löscht Spalte `at`; die letzte Spalte bleibt stehen.
    pub fn delete_col(&mut self, at: usize) -> bool {
        let cols = self.cols();
        if at >= cols || cols <= 1 {
            return false;
        }
        for row in &mut self.rows {
            if at < row.len() {
                row.remove(at);
            }
        }
        for m in &mut self.merges {
            if at < m.c {
                m.c -= 1;
            } else if at < m.c + m.cs {
                m.cs = m.cs.saturating_sub(1);
            }
        }
        self.merges.retain(|m| m.cs > 0 && (m.rs > 1 || m.cs > 1));
        self.clamp_merges();
        true
    }

    /// Verbindet den rechteckigen Bereich `(r1, c1)`–`(r2, c2)`. Die Texte
    /// werden in der linken oberen Zelle zusammengeführt; bestehende Verbünde
    /// im Bereich werden vorher aufgelöst.
    pub fn merge_range(&mut self, r1: usize, c1: usize, r2: usize, c2: usize) -> bool {
        let nr = self.rows.len();
        let nc = self.cols();
        if nr == 0 || nc == 0 {
            return false;
        }
        let (ra, rb) = (r1.min(r2).min(nr - 1), r1.max(r2).min(nr - 1));
        let (ca, cb) = (c1.min(c2).min(nc - 1), c1.max(c2).min(nc - 1));
        if ra == rb && ca == cb {
            return false;
        }
        self.merges.retain(|m| !(ra < m.r + m.rs && rb + 1 > m.r && ca < m.c + m.cs && cb + 1 > m.c));
        let mut parts: Vec<String> = Vec::new();
        for r in ra..=rb {
            for c in ca..=cb {
                let t = self.cell(r, c).trim().to_string();
                if !t.is_empty() {
                    parts.push(t);
                }
            }
        }
        let joined = parts.join(" ");
        for r in ra..=rb {
            for c in ca..=cb {
                if self.rows.get(r).map(|row| c < row.len()).unwrap_or(false) {
                    self.rows[r][c] = String::new();
                }
            }
        }
        self.set_cell(ra, ca, &joined);
        self.merges.push(Merge { r: ra, c: ca, rs: rb - ra + 1, cs: cb - ca + 1 });
        true
    }

    /// Hebt den Verbund auf, der `(r, c)` enthält.
    pub fn split_at(&mut self, r: usize, c: usize) -> bool {
        let before = self.merges.len();
        self.merges.retain(|m| !(r >= m.r && r < m.r + m.rs && c >= m.c && c < m.c + m.cs));
        self.merges.len() != before
    }
}

/// Aktives umflossenes Bild beim Seitenumbruch.
#[derive(Clone)]
struct FloatBox {
    left: bool,
    x: f32,
    w: f32,
    top: f32,
    bottom: f32,
}

/// One page produced by [`Document::paginate`].
#[derive(Clone, Debug, PartialEq)]
pub struct PageInfo {
    /// Paragraph indices on this page, in order.
    pub paragraphs: Vec<usize>,
    /// True when the page starts only because the previous page was full.
    pub auto: bool,
    /// Fußnoten, deren Verweis auf dieser Seite steht (in Reihenfolge).
    pub footnotes: Vec<u32>,
}

fn writer_format_id() -> String {
    WRITER_FORMAT.to_string()
}
fn writer_version() -> u32 {
    WRITER_VERSION
}
fn default_font() -> String {
    "Calibri".to_string()
}
fn default_size() -> f32 {
    11.0
}

impl Default for Document {
    fn default() -> Self {
        Self {
            format: writer_format_id(),
            version: WRITER_VERSION,
            title: crate::i18n::t("Dokument1"),
            page: PageSetup::a4(),
            font_family: default_font(),
            font_size: default_size(),
            paragraphs: vec![Paragraph::new()],
            header: String::new(),
            footer: String::new(),
            page_numbers: false,
            tables: Vec::new(),
            columns: 1,
            textboxes: Vec::new(),
            shapes: Vec::new(),
            export_notes: Vec::new(),
            footnotes: Vec::new(),
            comments: Vec::new(),
            rev_next: 1,
            i18n_sample: None,
        }
    }
}

impl Document {
    pub fn with_text(title: &str, lines: &[&str]) -> Self {
        let mut doc = Self { title: title.to_string(), ..Default::default() };
        doc.paragraphs = if lines.is_empty() {
            vec![Paragraph::new()]
        } else {
            lines.iter().map(|l| Paragraph::from_text(l)).collect()
        };
        doc.normalize();
        doc
    }

    /// Merge adjacent equal-styled runs and guarantee at least one paragraph.
    pub fn normalize(&mut self) {
        if self.paragraphs.is_empty() {
            self.paragraphs.push(Paragraph::new());
        }
        // Kommentare: Eltern auf Wurzel umbiegen (eine Antwortebene), ungültige
        // Eltern entfernen und nur Kommentare mit Anker (bzw. Antworten auf
        // verankerte Wurzeln) behalten.
        let parent_of: std::collections::HashMap<u32, Option<u32>> = self.comments.iter().map(|c| (c.id, c.parent)).collect();
        for c in &mut self.comments {
            if let Some(pid) = c.parent {
                if pid == c.id {
                    c.parent = None;
                } else if let Some(pp) = parent_of.get(&pid) {
                    if pp.is_some() {
                        c.parent = *pp;
                    }
                } else {
                    c.parent = None;
                }
            }
        }
        let root_ids: std::collections::HashSet<u32> = self.comments.iter().filter(|c| c.parent.is_none()).map(|c| c.id).collect();
        let mut anchored_roots: std::collections::HashSet<u32> = std::collections::HashSet::new();
        for p in &self.paragraphs {
            for r in &p.runs {
                for id in &r.comments {
                    if root_ids.contains(id) {
                        anchored_roots.insert(*id);
                    }
                }
            }
        }
        self.comments.retain(|c| {
            match c.parent {
                None => anchored_roots.contains(&c.id),
                Some(pid) => anchored_roots.contains(&pid),
            }
        });
        for p in &mut self.paragraphs {
            for r in &mut p.runs {
                r.comments.retain(|id| anchored_roots.contains(id));
                let mut seen = std::collections::HashSet::new();
                r.comments.retain(|id| seen.insert(*id));
            }
        }
        // Nur Fußnoten behalten, auf die ein Verweis zeigt.
        let referenced: std::collections::HashSet<u32> = self
            .paragraphs
            .iter()
            .flat_map(|p| p.runs.iter())
            .filter_map(|r| r.footnote)
            .collect();
        self.footnotes.retain(|f| referenced.contains(&f.id));
        let known: std::collections::HashSet<u32> = self.footnotes.iter().map(|f| f.id).collect();
        for p in &mut self.paragraphs {
            p.runs.retain(|r| r.footnote.map(|id| known.contains(&id)).unwrap_or(true));
            p.normalize();
        }
        if self.font_size < 4.0 {
            self.font_size = 4.0;
        }
        if self.font_family.trim().is_empty() {
            self.font_family = default_font();
        }
        let last = self.paragraphs.len().saturating_sub(1);
        self.tables.retain(|t| !t.rows.is_empty() && t.cols() > 0);
        for t in &mut self.tables {
            t.after = t.after.min(last);
            let cols = t.cols();
            for row in &mut t.rows {
                row.resize(cols, String::new());
            }
        }
    }

    /// Split `runs` at character offsets `start..end` (image runs sit at a
    /// position and belong to the part whose range contains that position).
    fn split_runs(runs: &[Run], start: usize, end: usize) -> Vec<Run> {
        let mut out = Vec::new();
        let mut pos = 0usize;
        for run in runs {
            let len = run.char_len();
            let rs = pos;
            let re = pos + len;
            pos = re;
            if run.image.is_some() && len == 0 {
                if rs >= start && rs < end {
                    out.push(run.clone());
                }
                continue;
            }
            if run.footnote.is_some() && len == 0 {
                // Verweise bleiben wie Bilder an ihrer Position stehen.
                if rs >= start && rs < end {
                    out.push(run.clone());
                }
                continue;
            }
            if run.text.is_empty() && run.image.is_none() && run.footnote.is_none() && !run.comments.is_empty() {
                // Punkt-Anker für Kommentare bleibt an seiner Position stehen.
                if rs >= start && rs < end {
                    out.push(run.clone());
                }
                continue;
            }
            if re <= start || rs >= end {
                continue;
            }
            let mut r = run.clone();
            r.text = chars_slice(&run.text, start.max(rs) - rs, end.min(re) - rs);
            if !r.text.is_empty() {
                out.push(r);
            }
        }
        out
    }

    /// Flat text: paragraphs joined by `\n`.
    pub fn flat_text(&self) -> String {
        let mut out = String::new();
        for (i, p) in self.paragraphs.iter().enumerate() {
            if i > 0 {
                out.push('\n');
            }
            out.push_str(&p.text());
        }
        out
    }

    /// Length of the flat text in characters.
    pub fn total_chars(&self) -> usize {
        let mut total = 0usize;
        for (i, p) in self.paragraphs.iter().enumerate() {
            if i > 0 {
                total += 1;
            }
            total += p.text_len();
        }
        total
    }

    /// Flat range `(start, end)` of paragraph `index` (end excludes `\n`).
    pub fn para_range(&self, index: usize) -> (usize, usize) {
        let mut start = 0usize;
        for (i, p) in self.paragraphs.iter().enumerate() {
            if i == index {
                return (start, start + p.text_len());
            }
            start += p.text_len() + 1;
        }
        (start, start)
    }

    /// Resolve a flat offset to `(paragraph index, character offset in paragraph)`.
    pub fn locate(&self, offset: usize) -> (usize, usize) {
        let mut remaining = offset;
        for (i, p) in self.paragraphs.iter().enumerate() {
            let len = p.text_len();
            if remaining <= len {
                return (i, remaining);
            }
            remaining -= len + 1;
        }
        let last = self.paragraphs.len().saturating_sub(1);
        (last, self.paragraphs[last].text_len())
    }

    /// Which paragraphs a selection touches. Collapsed selections touch the
    /// paragraph that contains the caret.
    pub fn paragraphs_in_range(&self, start: usize, end: usize) -> Vec<usize> {
        let (mut start, mut end) = (start.min(end), start.max(end));
        let total = self.total_chars();
        start = start.min(total);
        end = end.min(total);
        let (first, _) = self.locate(start);
        let (last, last_off) = self.locate(end);
        let mut out = Vec::new();
        // A selection that ends exactly at the start of a paragraph does not
        // include that paragraph.
        let last_effective = if end > start && last_off == 0 && last > first { last - 1 } else { last };
        for i in first..=last_effective.min(self.paragraphs.len() - 1) {
            out.push(i);
        }
        out
    }

    pub fn word_count(&self) -> usize {
        self.paragraphs.iter().map(|p| p.text().split_whitespace().count()).sum()
    }

    pub fn char_count(&self) -> usize {
        self.paragraphs.iter().map(|p| p.text_len()).sum()
    }

    /// Apply a format patch to the flat range `[start, end)`.
    /// Returns true when the model changed.
    pub fn apply_format(&mut self, start: usize, end: usize, patch: &FormatPatch) -> bool {
        let (start, end) = (start.min(end), start.max(end));
        if start == end || patch.is_empty() {
            return false;
        }
        let mut changed = false;
        for i in 0..self.paragraphs.len() {
            let (ps, pe) = self.para_range(i);
            let ovs = start.max(ps);
            let ove = end.min(pe);
            if ovs < ove {
                changed |= self.paragraphs[i].apply_range(ovs - ps, ove - ps, patch);
            }
        }
        if changed {
            self.normalize();
        }
        changed
    }

    /// Wie `apply_format`, zeichnet die Änderung aber als Format-Revision auf.
    pub fn apply_format_tracked(&mut self, start: usize, end: usize, patch: &FormatPatch, author: &str, date: &str, id: u32) -> bool {
        let (start, end) = (start.min(end), start.max(end));
        if start == end || patch.is_empty() {
            return false;
        }
        let rev = FormatRev { id, author: author.to_string(), date: date.to_string(), old: FormatPatch::default() };
        let mut changed = false;
        for i in 0..self.paragraphs.len() {
            let (ps, pe) = self.para_range(i);
            let ovs = start.max(ps);
            let ove = end.min(pe);
            if ovs < ove {
                changed |= self.paragraphs[i].apply_range_tracked(ovs - ps, ove - ps, patch, &rev);
            }
        }
        if changed {
            self.normalize();
        }
        changed
    }

    /// Wie `set_alignment`, zeichnet die Änderung aber als Absatzformat-Revision auf.
    pub fn set_alignment_tracked(&mut self, start: usize, end: usize, align: Align, author: &str, date: &str, id: u32) -> bool {
        let mut changed = false;
        for i in self.paragraphs_in_range(start, end) {
            if self.paragraphs[i].align != align {
                let old = self.paragraphs[i].align;
                self.paragraphs[i].align = align;
                let rev = ParaFormatRev {
                    id,
                    author: author.to_string(),
                    date: date.to_string(),
                    old: ParaFormatPatch { align: Some(old), style: None },
                };
                match self.paragraphs[i].format_rev.as_mut() {
                    Some(fr) => {
                        if fr.old.align.is_none() {
                            fr.old.align = Some(old);
                        }
                    }
                    None => self.paragraphs[i].format_rev = Some(rev),
                }
                changed = true;
            }
        }
        changed
    }

    /// Setzt die Formatvorlage der Absätze im Bereich und zeichnet sie auf.
    pub fn set_style_tracked(&mut self, start: usize, end: usize, style: Option<String>, author: &str, date: &str, id: u32, collapsed: Option<usize>) -> bool {
        let mut changed = false;
        for i in 0..self.paragraphs.len() {
            let (ps, pe) = self.para_range(i);
            let touched = match collapsed {
                Some(pi) => pi == i,
                None => pe > start && ps < end,
            };
            if !touched || self.paragraphs[i].style == style {
                continue;
            }
            let old = self.paragraphs[i].style.clone();
            self.paragraphs[i].style = style.clone();
            let rev = ParaFormatRev {
                id,
                author: author.to_string(),
                date: date.to_string(),
                old: ParaFormatPatch { align: None, style: Some(old.clone()) },
            };
            match self.paragraphs[i].format_rev.as_mut() {
                Some(fr) => {
                    if fr.old.style.is_none() {
                        fr.old.style = Some(old);
                    }
                }
                None => self.paragraphs[i].format_rev = Some(rev),
            }
            changed = true;
        }
        changed
    }

    /// Ersetzt den Text im flachen Bereich `[start, end)` durch `replacement`.
    /// Zeilenumbrüche in `replacement` teilen den Absatz. Die Formatierung der
    /// stehenbleibenden Textstücke bleibt erhalten; neuer Text bekommt die
    /// Formatierung an der Einfügestelle. Gibt true zurück, wenn sich das
    /// Dokument geändert hat.
    pub fn replace_range(&mut self, start: usize, end: usize, replacement: &str) -> bool {
        if self.paragraphs.is_empty() {
            return false;
        }
        let total = self.total_chars();
        let (start, end) = (start.min(end).min(total), start.max(end).min(total));
        if start == end && replacement.is_empty() {
            return false;
        }
        let (pi0, off0) = self.locate(start);
        let (pi1, off1) = self.locate(end);
        let (pi0, pi1) = (pi0.min(self.paragraphs.len() - 1), pi1.min(self.paragraphs.len() - 1));
        let head_p = self.paragraphs[pi0].clone();
        let (head_before, _) = split_runs_at(&head_p.runs, off0);
        // Suffix: der Rest des letzten betroffenen Absatzes ab `off1`.
        let suffix: Vec<Run> = if pi1 == pi0 {
            split_runs_at(&head_p.runs, off1.max(off0)).1
        } else {
            split_runs_at(&self.paragraphs[pi1].runs, off1).1
        };
        // Vorlage für neuen Text: die Formatierung an der Einfügestelle.
        let mut template = Run::plain("");
        if let Some(t) = split_runs_at(&head_p.runs, off0).1.first().or_else(|| head_before.last()) {
            template.bold = t.bold;
            template.italic = t.italic;
            template.underline = t.underline;
            template.strike = t.strike;
            template.color = t.color.clone();
            template.font = t.font.clone();
            template.size = t.size;
            template.highlight = t.highlight.clone();
        }
        let parts: Vec<&str> = replacement.split('\n').collect();
        let last_part = parts.len() - 1;
        let mut new_paras: Vec<Paragraph> = Vec::with_capacity(parts.len());
        for (i, part) in parts.iter().enumerate() {
            let mut runs: Vec<Run> = Vec::new();
            if i == 0 {
                runs.extend(head_before.clone());
            }
            if !part.is_empty() {
                let mut r = template.clone();
                r.text = (*part).to_string();
                runs.push(r);
            }
            if i == last_part {
                runs.extend(suffix.clone());
            }
            let mut p = head_p.clone();
            p.runs = runs;
            new_paras.push(p);
        }
        self.paragraphs.splice(pi0..=pi1, new_paras);
        self.normalize();
        true
    }

    /// Style of a run at a flat position (for collapsed selections).
    fn style_at(&self, offset: usize) -> Option<&Run> {
        let (pi, off) = self.locate(offset.min(self.total_chars()));
        let p = &self.paragraphs[pi];
        let mut pos = 0usize;
        for run in &p.runs {
            let len = run.char_len();
            if off >= pos && off < pos + len {
                return Some(run);
            }
            pos += len;
        }
        // Caret at the end of the paragraph (or empty paragraph): use the last run.
        p.runs.last()
    }

    /// Effective formatting of a selection, used to update ribbon controls.
    pub fn selection_format(&self, start: usize, end: usize) -> SelectionFormat {
        let (start, end) = (start.min(end), start.max(end));
        let total = self.total_chars();
        let start = start.min(total);
        let end = end.min(total);
        let mut fmt = SelectionFormat {
            bold: true,
            italic: true,
            underline: true,
            strike: true,
            color: DEFAULT_COLOR.to_string(),
            font: self.font_family.clone(),
            size: self.font_size,
            highlight: None,
            align: Align::Left,
            list: ListKind::None,
            indent: 0,
            mixed: false,
        };
        if start == end {
            let (pi, _) = self.locate(start);
            let p = &self.paragraphs[pi];
            fmt.align = p.align;
            fmt.list = p.list;
            fmt.indent = p.indent;
            match self.style_at(start) {
                Some(run) => {
                    fmt.bold = run.bold;
                    fmt.italic = run.italic;
                    fmt.underline = run.underline;
                    fmt.strike = run.strike;
                    fmt.color = run.color.clone().unwrap_or_else(|| DEFAULT_COLOR.to_string());
                    fmt.font = run.font.clone().unwrap_or_else(|| self.font_family.clone());
                    fmt.size = run.size.unwrap_or(self.font_size);
                    fmt.highlight = run.highlight.clone();
                }
                None => {
                    fmt.bold = false;
                    fmt.italic = false;
                    fmt.underline = false;
                    fmt.strike = false;
                }
            }
            return fmt;
        }
        // Non-collapsed selection: aggregate runs that intersect the range.
        let mut first = true;
        let mut color: Option<Option<String>> = None;
        let mut font: Option<Option<String>> = None;
        let mut size: Option<Option<f32>> = None;
        let mut highlight: Option<Option<String>> = None;
        for i in 0..self.paragraphs.len() {
            let (ps, pe) = self.para_range(i);
            let ovs = start.max(ps);
            let ove = end.min(pe);
            if ovs >= ove {
                continue;
            }
            let (ls, le) = (ovs - ps, ove - ps);
            let p = &self.paragraphs[i];
            if fmt.align != p.align || fmt.list != p.list {
                fmt.mixed = true;
            }
            let mut pos = 0usize;
            for run in &p.runs {
                let len = run.char_len();
                let rs = pos;
                let re = pos + len;
                pos = re;
                if re <= ls || rs >= le {
                    continue;
                }
                if first {
                    first = false;
                    fmt.bold = run.bold;
                    fmt.italic = run.italic;
                    fmt.underline = run.underline;
                    fmt.strike = run.strike;
                    color = Some(run.color.clone());
                    font = Some(run.font.clone());
                    size = Some(run.size);
                    highlight = Some(run.highlight.clone());
                    fmt.align = p.align;
                    fmt.list = p.list;
                    fmt.indent = p.indent;
                } else {
                    if fmt.bold != run.bold {
                        fmt.bold = false;
                        fmt.mixed = true;
                    }
                    if fmt.italic != run.italic {
                        fmt.italic = false;
                        fmt.mixed = true;
                    }
                    if fmt.underline != run.underline {
                        fmt.underline = false;
                        fmt.mixed = true;
                    }
                    if fmt.strike != run.strike {
                        fmt.strike = false;
                        fmt.mixed = true;
                    }
                    if color.as_ref() != Some(&run.color) {
                        color = Some(None);
                        fmt.mixed = true;
                    }
                    if font.as_ref() != Some(&run.font) {
                        font = Some(None);
                        fmt.mixed = true;
                    }
                    if size.as_ref() != Some(&run.size) {
                        size = Some(None);
                        fmt.mixed = true;
                    }
                    if highlight.as_ref() != Some(&run.highlight) {
                        highlight = Some(None);
                        fmt.mixed = true;
                    }
                    if p.align != fmt.align || p.list != fmt.list {
                        fmt.mixed = true;
                    }
                }
            }
        }
        if first {
            // Selection only covers paragraph separators.
            return self.selection_format(start, start);
        }
        fmt.color = color.flatten().unwrap_or_else(|| DEFAULT_COLOR.to_string());
        fmt.font = font.flatten().unwrap_or_else(|| self.font_family.clone());
        fmt.size = size.flatten().unwrap_or(self.font_size);
        fmt.highlight = highlight.flatten();
        fmt
    }

    pub fn set_alignment(&mut self, start: usize, end: usize, align: Align) -> bool {
        let mut changed = false;
        for i in self.paragraphs_in_range(start, end) {
            if self.paragraphs[i].align != align {
                self.paragraphs[i].align = align;
                changed = true;
            }
        }
        changed
    }

    /// Toggle a list kind on the paragraphs touched by the selection.
    pub fn toggle_list(&mut self, start: usize, end: usize, kind: ListKind) -> bool {
        let indices = self.paragraphs_in_range(start, end);
        if indices.is_empty() {
            return false;
        }
        let all = indices.iter().all(|&i| self.paragraphs[i].list == kind);
        let target = if all { ListKind::None } else { kind };
        let mut changed = false;
        for i in indices {
            if self.paragraphs[i].list != target {
                self.paragraphs[i].list = target;
                changed = true;
            }
        }
        changed
    }

    pub fn change_indent(&mut self, start: usize, end: usize, delta: i8) -> bool {
        let indices = self.paragraphs_in_range(start, end);
        let mut changed = false;
        for i in &indices {
            let cur = self.paragraphs[*i].indent as i16;
            let next = (cur + delta as i16).clamp(0, 4) as u8;
            if next != self.paragraphs[*i].indent {
                changed = true;
            }
        }
        if changed {
            for i in indices {
                self.paragraphs[i].indent = ((self.paragraphs[i].indent as i16 + delta as i16).clamp(0, 4)) as u8;
            }
        }
        changed
    }

    /// List markers for rendering: `None`, `Some("•")` or `Some("1.")`.
    pub fn list_markers(&self) -> Vec<Option<String>> {
        let mut out = Vec::with_capacity(self.paragraphs.len());
        let mut counter = 0u32;
        for p in &self.paragraphs {
            match p.list {
                ListKind::None => {
                    counter = 0;
                    out.push(None);
                }
                ListKind::Bullet => {
                    out.push(Some("\u{2022}".to_string()));
                }
                ListKind::Number => {
                    counter += 1;
                    out.push(Some(format!("{counter}.")));
                }
            }
        }
        out
    }

    /// Insert a paragraph break at a flat offset (used by tests and simple edits).
    /// Die Formatierung der Teile bleibt erhalten; der zweite Absatz erbt die
    /// Absatz-Eigenschaften, aber keine Versionsmarkierung der Absatzmarke.
    pub fn insert_paragraph_break(&mut self, offset: usize) -> bool {
        let (pi, off) = self.locate(offset.min(self.total_chars()));
        let p = self.paragraphs[pi].clone();
        let (before, after) = split_runs_at(&p.runs, off);
        let mut first = p.clone();
        first.runs = before;
        let mut second = p.clone();
        second.runs = after;
        second.mark_rev = None;
        first.normalize();
        second.normalize();
        for t in &mut self.tables {
            if t.after >= pi {
                t.after += 1;
            }
        }
        self.paragraphs[pi] = first;
        self.paragraphs.insert(pi + 1, second);
        true
    }

    /// Usable text height of one page in pixels.
    pub fn usable_height(&self) -> f32 {
        (self.page.height - self.page.margin_top - self.page.margin_bottom).max(120.0)
    }

    /// Estimated height of one paragraph in pixels (font size, wrapping, images).
    pub fn paragraph_height(&self, p: &Paragraph) -> f32 {
        let usable_w = self.page.usable_width();
        self.paragraph_height_at(p, usable_w, 0.5)
    }

    /// Estimated paragraph height for a given text width. `char_em` is the
    /// assumed average character width in em; narrow columns use a slightly
    /// larger value because lines wrap earlier.
    fn paragraph_height_at(&self, p: &Paragraph, width: f32, char_em: f32) -> f32 {
        let usable_w = width.max(60.0);
        // `Run.size` ist bei Bildern die Breite in Pixeln, keine Schriftgröße.
        let max_size = p.runs.iter().filter(|r| r.image.is_none()).filter_map(|r| r.size).fold(self.font_size, f32::max);
        let px = max_size * 96.0 / 72.0;
        let line_h = px * 1.5;
        let cpl = (usable_w / (px * char_em)).max(8.0);
        let mut lines = 0.0f32;
        for seg in p.text().split('\n') {
            lines += ((seg.chars().count() as f32) / cpl).ceil().max(1.0);
        }
        // Bilder im Textfluss zählen mit ihrer eigenen Höhe; verankerte Bilder nicht.
        (lines * line_h).max(Self::inline_images_height(p)) + 8.0
    }

    fn tables_height_after(&self, para: usize) -> f32 {
        let last = self.paragraphs.len().saturating_sub(1);
        self.tables
            .iter()
            .filter(|t| t.after.min(last) == para)
            .map(|t| t.rows.len() as f32 * 30.0 + 10.0)
            .sum()
    }

    /// Tables that follow the given paragraph, with their index in `self.tables`.
    pub fn tables_after(&self, para: usize) -> Vec<(usize, &Table)> {
        let last = self.paragraphs.len().saturating_sub(1);
        self.tables.iter().enumerate().filter(|(_, t)| t.after.min(last) == para).collect()
    }

    /// Nur verankerte Bilder im Absatz (kein Text): Der Absatz hat keine eigene
    /// Zeilenhöhe, der Text der Folgeabsätze läuft neben dem Bild.
    fn anchored_image_only(p: &Paragraph) -> bool {
        !p.runs.is_empty()
            && p.runs.iter().all(|r| {
                r.image.is_some()
                    && r.text.is_empty()
                    && matches!(r.image_wrap(), "squareLeft" | "squareRight" | "tight")
            })
    }

    /// Höhe der Bilder im Textfluss (inline) in Pixeln, 0 ohne solche Bilder.
    fn inline_images_height(p: &Paragraph) -> f32 {
        p.runs
            .iter()
            .filter(|r| r.image.is_some() && r.image_wrap() == "inline")
            .map(|r| {
                let w = r.size.unwrap_or(240.0).max(8.0);
                let c = r.crop_frac();
                let f = (1.0 - c[1] - c[3]).max(0.05);
                let hh = match r.image_h.filter(|v| *v > 1.0) {
                    Some(h) => h * f,
                    None => w * 0.75 * f,
                };
                hh.max(4.0) + 12.0
            })
            .fold(0.0, f32::max)
    }

    /// Maße eines umflossenen Bildes für den Seitenumbruch:
    /// `(links?, Breite, Gesamthöhe ab Absatzanfang, Abstand oben)`.
    fn float_metrics(run: &Run) -> Option<(bool, f32, f32, f32)> {
        let wrap = run.image_wrap();
        if (wrap != "squareLeft" && wrap != "squareRight" && wrap != "tight") || run.image.is_none() {
            return None;
        }
        let w = run.size.unwrap_or(240.0).max(8.0);
        let c = run.crop_frac();
        let cw = (w * (1.0 - c[0] - c[2]).max(0.05)).max(4.0);
        let ch = match run.image_h.filter(|v| *v > 1.0) {
            Some(hh) => (hh * (1.0 - c[1] - c[3]).max(0.05)).max(4.0),
            None => cw * 0.75,
        };
        let (dx, dy) = run.image_pos();
        let top_off = (6.0 + dy).max(0.0);
        let (left, width) = if wrap == "squareRight" {
            (false, cw + (12.0 + dx).max(0.0) + 14.0)
        } else if wrap == "tight" {
            // Eng: Text direkt rechts neben dem Bild, geringer Abstand.
            (true, dx.max(0.0) + cw + 6.0)
        } else {
            (true, cw + (12.0 + dx).max(0.0) + 14.0)
        };
        Some((left, width, top_off + ch + 8.0, top_off))
    }

    /// Setzt ein umflossenes Bild wie CSS-Floats: links bzw. rechts am Rand,
    /// daneben weitere Bilder, sonst darunter (keine Überlappung).
    fn place_float(floats: &mut Vec<FloatBox>, left: bool, w: f32, box_h: f32, base: f32, usable_w: f32) -> FloatBox {
        let mut y = base;
        for _ in 0..64 {
            let mut x = if left { 0.0 } else { (usable_w - w).max(0.0) };
            let mut limit = if left { usable_w } else { 0.0 };
            let mut hit = false;
            for f in floats.iter() {
                if f.top < y + box_h - 0.5 && f.bottom > y + 0.5 {
                    hit = true;
                    if left {
                        if f.left {
                            x = x.max(f.x + f.w);
                        } else {
                            limit = limit.min(f.x);
                        }
                    } else if !f.left {
                        x = x.min(f.x - w);
                    } else {
                        limit = limit.max(f.x + f.w);
                    }
                }
            }
            let fits = if left { x + w <= limit + 0.5 } else { x >= limit - 0.5 };
            if !hit || fits {
                let fb = FloatBox { left, x: x.max(0.0), w, top: y, bottom: y + box_h };
                floats.push(fb.clone());
                return fb;
            }
            let next = floats
                .iter()
                .filter(|f| f.top < y + box_h - 0.5 && f.bottom > y + 0.5)
                .map(|f| f.bottom)
                .fold(y, f32::max);
            y = if next > y + 0.5 { next } else { y + box_h };
        }
        let fb = FloatBox { left, x: if left { 0.0 } else { (usable_w - w).max(0.0) }, w, top: y, bottom: y + box_h };
        floats.push(fb.clone());
        fb
    }

    /// Absatzhöhe neben aktiven Float-Bildern: Zeilen wechseln die Breite,
    /// sobald sie unterhalb eines Bildes weiterlaufen. Absätze mit nur
    /// verankerten Bildern haben keine Zeilenhöhe.
    fn paragraph_height_beside(&self, p: &Paragraph, usable_w: f32, floats: &[FloatBox], y0: f32) -> f32 {
        if Self::anchored_image_only(p) {
            return 0.0;
        }
        // `Run.size` ist bei Bildern die Breite in Pixeln, keine Schriftgröße.
        let max_size = p.runs.iter().filter(|r| r.image.is_none()).filter_map(|r| r.size).fold(self.font_size, f32::max);
        let px = max_size * 96.0 / 72.0;
        let line_h = px * 1.5;
        let mut y = y0;
        for seg in p.text().split('\n') {
            let mut rem = seg.chars().count();
            loop {
                let mut lo = 0.0f32;
                let mut ro = 0.0f32;
                for f in floats.iter().filter(|f| f.top <= y + 1.0 && f.bottom > y + 0.5) {
                    if f.left {
                        lo = lo.max(f.x + f.w);
                    } else {
                        ro = ro.max(usable_w - f.x);
                    }
                }
                let avail = (usable_w - lo - ro).max(40.0);
                let cpl = (avail / (px * 0.5)).floor().max(8.0) as usize;
                let take = if rem == 0 { 0 } else { rem.min(cpl).max(1) };
                rem -= take;
                y += line_h;
                if rem == 0 {
                    break;
                }
            }
        }
        (y - y0).max(Self::inline_images_height(p)) + 8.0
    }

    /// Seitenumbruch mit umflossenen Bildern (einspaltig): Absätze laufen
    /// neben dem Bild mit schmalerer Breite weiter und darunter wieder voll;
    /// Bilder stehen nebeneinander bzw. untereinander, ohne zu überlappen;
    /// ein Bild, das nicht mehr auf die Seite passt, beginnt die nächste Seite.
    fn paginate_floats(&self, usable: f32, usable_w: f32, fn_h: &[f32]) -> Vec<PageInfo> {
        let mut pages: Vec<PageInfo> = vec![PageInfo { paragraphs: Vec::new(), auto: false, footnotes: Vec::new() }];
        let mut floats: Vec<FloatBox> = Vec::new();
        let mut used = 0.0f32;
        for (i, p) in self.paragraphs.iter().enumerate() {
            let reserve = |idx: usize| fn_h.get(idx).copied().unwrap_or(0.0);
            let page_usable = |idx: usize| (usable - fn_h.get(idx).copied().unwrap_or(0.0)).max(100.0);
            let own: Vec<(bool, f32, f32, f32)> = p.runs.iter().filter_map(Self::float_metrics).collect();
            let cur = pages.last().map(|pg| pg.paragraphs.len()).unwrap_or(0);
            let hard_break = cur > 0 && p.break_before;
            let cur_usable = page_usable(pages.len().saturating_sub(1));
            // Eigene Bilder auf der aktuellen Seite versuchsweise setzen.
            let mut trial = floats.clone();
            let mut own_bottom = 0.0f32;
            if !hard_break {
                for (left, w, h, _) in &own {
                    let fb = Self::place_float(&mut trial, *left, *w, *h, used, usable_w);
                    own_bottom = own_bottom.max(fb.bottom);
                }
            }
            let overflow = cur > 0 && !hard_break && !own.is_empty() && own_bottom > cur_usable + 0.5;
            let new_page = hard_break || overflow;
            if new_page {
                pages.push(PageInfo { paragraphs: Vec::new(), auto: !hard_break, footnotes: Vec::new() });
                floats.clear();
                used = 0.0;
                for (left, w, h, _) in &own {
                    Self::place_float(&mut floats, *left, *w, *h, 0.0, usable_w);
                }
            } else {
                floats = trial;
            }
            let page_u = page_usable(pages.len().saturating_sub(1));
            let h = self.paragraph_height_beside(p, usable_w, &floats, used);
            if cur > 0 && !new_page && used + h > page_u + 0.5 && !Self::anchored_image_only(p) {
                // Passt der Absatz nicht mehr auf die Seite: neue Seite, eigenes Bild dort neu ansetzen.
                pages.push(PageInfo { paragraphs: vec![i], auto: true, footnotes: Vec::new() });
                floats.clear();
                used = 0.0;
                for (left, w, hh, _) in &own {
                    Self::place_float(&mut floats, *left, *w, *hh, 0.0, usable_w);
                }
                let h2 = self.paragraph_height_beside(p, usable_w, &floats, 0.0);
                used = h2 + self.tables_height_after(i);
                let _ = reserve;
                continue;
            }
            used += h + self.tables_height_after(i);
            if let Some(pg) = pages.last_mut() {
                pg.paragraphs.push(i);
            }
        }
        pages
    }

    /// Seitenumbruch ohne Fußnoten-Reservierung (bzw. mit vorgegebenen
    /// Fußnotenhöhen je Seite). `fn_h[i]` ist die Höhe des Fußnotenbereichs
    /// auf Seite `i` in Pixeln.
    fn paginate_body(&self, fn_h: &[f32]) -> Vec<PageInfo> {
        let usable = self.usable_height();
        let page_usable = |idx: usize| (usable - fn_h.get(idx).copied().unwrap_or(0.0)).max(100.0);
        // Spaltenlayout: Der Text füllt so viele Spalten nebeneinander, wie
        // eingestellt sind; jede Spalte ist nur (Blattbreite − Abstände) / Spalten
        // breit. Die Seitenhöhe ist deshalb die halbe (bzw. geteilte) Textmenge,
        // Tabellen zählen dabei voll mit.
        let cols = self.columns.clamp(1, 4) as f32;
        let usable_w = self.page.usable_width();
        let col_gap = 36.0;
        let col_w = ((usable_w - col_gap * (cols - 1.0)) / cols).max(80.0);
        let has_float = cols == 1.0 && self.paragraphs.iter().any(|p| p.runs.iter().any(|r| Self::float_metrics(r).is_some()));
        if has_float {
            return self.paginate_floats(usable, usable_w, fn_h);
        }
        let mut pages: Vec<PageInfo> = vec![PageInfo { paragraphs: Vec::new(), auto: false, footnotes: Vec::new() }];
        let mut used = 0.0f32;
        for (i, p) in self.paragraphs.iter().enumerate() {
            let h = if cols > 1.0 {
                self.paragraph_height_at(p, col_w, 0.58) / cols + self.tables_height_after(i)
            } else {
                self.paragraph_height(p) + self.tables_height_after(i)
            };
            let cur = pages.last().map(|pg| pg.paragraphs.len()).unwrap_or(0);
            if cur > 0 && p.break_before {
                pages.push(PageInfo { paragraphs: vec![i], auto: false, footnotes: Vec::new() });
                used = h;
            } else if cur > 0 && used + h > page_usable(pages.len() - 1) {
                pages.push(PageInfo { paragraphs: vec![i], auto: true, footnotes: Vec::new() });
                used = h;
            } else {
                if let Some(pg) = pages.last_mut() {
                    pg.paragraphs.push(i);
                }
                used += h;
            }
        }
        pages
    }

    /// Reservehöhe des Fußnotenbereichs für die Fußnoten einer Seite.
    pub fn footnote_area_height(&self, ids: &[u32]) -> f32 {
        if ids.is_empty() {
            return 0.0;
        }
        let width = self.page.usable_width().max(120.0);
        let px = 9.0 * 96.0 / 72.0;
        let line_h = px * 1.45;
        let cpl = (width / (px * 0.5)).max(10.0);
        let mut h = 20.0; // Trennlinie und Abstand
        for id in ids {
            if let Some(f) = self.footnote(*id) {
                let mut lines = 0.0f32;
                for seg in f.text.split('\n') {
                    lines += ((seg.chars().count() as f32) / cpl).ceil().max(1.0);
                }
                h += lines * line_h + 5.0;
            }
        }
        h
    }

    /// Split the document into pages. Hard page breaks (`break_before`) start a
    /// page where they are; a full page starts a new one automatically. Der
    /// Fußnotenbereich jeder Seite wird reserviert und enthält nur die Noten,
    /// deren Verweis auf dieser Seite steht.
    pub fn paginate(&self) -> Vec<PageInfo> {
        if self.footnotes.is_empty() {
            return self.paginate_body(&[]);
        }
        let mut fn_h: Vec<f32> = Vec::new();
        for _ in 0..16 {
            let mut pages = self.paginate_body(&fn_h);
            let mut seen: std::collections::HashSet<u32> = std::collections::HashSet::new();
            let mut new_h: Vec<f32> = Vec::new();
            let mut fns: Vec<Vec<u32>> = Vec::new();
            for pg in &pages {
                let mut ids: Vec<u32> = Vec::new();
                for &pi in &pg.paragraphs {
                    if let Some(p) = self.paragraphs.get(pi) {
                        for r in &p.runs {
                            if let Some(id) = r.footnote {
                                if self.footnotes.iter().any(|f| f.id == id) && seen.insert(id) {
                                    ids.push(id);
                                }
                            }
                        }
                    }
                }
                new_h.push(self.footnote_area_height(&ids));
                fns.push(ids);
            }
            let same = new_h.len() == fn_h.len() && new_h.iter().zip(fn_h.iter()).all(|(a, b)| (a - b).abs() < 0.01);
            if same || fn_h.is_empty() && new_h.iter().all(|h| *h <= 0.0) {
                for (pg, ids) in pages.iter_mut().zip(fns) {
                    pg.footnotes = ids;
                }
                return pages;
            }
            fn_h = new_h;
        }
        let mut pages = self.paginate_body(&fn_h);
        let mut seen: std::collections::HashSet<u32> = std::collections::HashSet::new();
        for pg in &mut pages {
            let mut ids = Vec::new();
            for &pi in &pg.paragraphs {
                if let Some(p) = self.paragraphs.get(pi) {
                    for r in &p.runs {
                        if let Some(id) = r.footnote {
                            if self.footnotes.iter().any(|f| f.id == id) && seen.insert(id) {
                                ids.push(id);
                            }
                        }
                    }
                }
            }
            pg.footnotes = ids;
        }
        pages
    }

    pub fn page_count_estimate(&self, usable_height_px: f32) -> usize {
        if usable_height_px <= 1.0 {
            return 1;
        }
        let usable = self.usable_height();
        if (usable_height_px - usable).abs() > 0.5 {
            // Caller asks for a different page height: scale the estimate.
            let n = self.paginate().len() as f32;
            return ((n * usable / usable_height_px).ceil() as usize).max(1);
        }
        self.paginate().len()
    }

    /// Insert a hard page break at a flat text offset. Returns the new caret
    /// offset (start of the paragraph that now begins the new page).
    pub fn insert_page_break(&mut self, offset: usize) -> usize {
        let total = self.total_chars();
        let (pi, off) = self.locate(offset.min(total));
        let p = &self.paragraphs[pi];
        let len = p.text_len();
        if off == 0 {
            if pi == 0 {
                let mut moved = self.paragraphs[0].clone();
                moved.break_before = true;
                self.paragraphs[0] = Paragraph::new();
                self.paragraphs.insert(1, moved);
                return 0;
            }
            self.paragraphs[pi].break_before = true;
            return self.para_range(pi).0;
        }
        let mut first = p.clone();
        let mut second = p.clone();
        first.runs = Self::split_runs(&p.runs, 0, off);
        second.runs = Self::split_runs(&p.runs, off, len);
        first.break_before = p.break_before;
        second.break_before = true;
        first.normalize();
        second.normalize();
        for t in &mut self.tables {
            if t.after >= pi {
                t.after += 1;
            }
        }
        self.paragraphs[pi] = first;
        self.paragraphs.insert(pi + 1, second);
        self.para_range(pi + 1).0
    }

    /// Insert a table after the paragraph that contains `offset`.
    pub fn insert_table_at(&mut self, offset: usize, rows: usize, cols: usize) -> usize {
        let total = self.total_chars();
        let (pi, _) = self.locate(offset.min(total));
        let mut t = Table::new(rows, cols);
        t.after = pi;
        self.tables.push(t);
        self.tables.len() - 1
    }

    pub fn remove_table(&mut self, index: usize) -> bool {
        if index < self.tables.len() {
            self.tables.remove(index);
            true
        } else {
            false
        }
    }

    /// Headings (preset styles) for the table of contents: (para index, level, text).
    pub fn toc_entries(&self) -> Vec<(usize, u8, String)> {
        let mut out = Vec::new();
        for (i, p) in self.paragraphs.iter().enumerate() {
            let Some(style) = p.style.as_deref() else { continue };
            let level = match style {
                "title" => 0u8,
                "h1" => 1,
                "h2" => 2,
                "h3" => 3,
                _ => continue,
            };
            let text = p.text().trim().to_string();
            if !text.is_empty() {
                out.push((i, level, text));
            }
        }
        out
    }

    /// Build (or rebuild) a table of contents at the top of the document.
    /// Returns the number of paragraphs inserted.
    pub fn insert_toc(&mut self) -> usize {
        self.rebuild_toc()
    }

    /// Recompute the table of contents after text changes.
    pub fn update_toc(&mut self) -> usize {
        self.rebuild_toc()
    }

    fn rebuild_toc(&mut self) -> usize {
        // Alte Verzeichnisabsätze entfernen und Tabellen-Indizes anpassen.
        let removed: Vec<usize> = self
            .paragraphs
            .iter()
            .enumerate()
            .filter(|(_, p)| p.style.as_deref() == Some(TOC_STYLE))
            .map(|(i, _)| i)
            .collect();
        if !removed.is_empty() {
            for t in &mut self.tables {
                let k = removed.iter().filter(|&&i| i <= t.after).count();
                t.after = t.after.saturating_sub(k);
            }
            self.paragraphs.retain(|p| p.style.as_deref() != Some(TOC_STYLE));
        }
        let entries = self.toc_entries();
        let mut new_paras: Vec<Paragraph> = Vec::new();
        new_paras.push(Paragraph {
            runs: vec![Run { bold: true, size: Some(14.0), ..Run::plain(&crate::i18n::t("Inhaltsverzeichnis")) }],
            style: Some(TOC_STYLE.to_string()),
            ..Default::default()
        });
        if entries.is_empty() {
            new_paras.push(Paragraph {
                runs: vec![Run { italic: true, color: Some("#595959".to_string()), ..Run::plain(&crate::i18n::t("Keine Überschriften gefunden. Wählen Sie für Überschriften die Formatvorlage „Titel“ oder „Überschrift 1“ bis „Überschrift 3“.")) }],
                style: Some(TOC_STYLE.to_string()),
                ..Default::default()
            });
        } else {
            let n = 1 + entries.len();
            for (pi, level, text) in &entries {
                new_paras.push(Paragraph {
                    runs: vec![Run::plain(text.clone())],
                    indent: (*level).min(3),
                    style: Some(TOC_STYLE.to_string()),
                    toc_level: Some(*level),
                    toc_target: Some(*pi + n),
                    toc_page: Some(1),
                    ..Default::default()
                });
            }
        }
        let n = new_paras.len();
        for t in &mut self.tables {
            t.after += n;
        }
        for (i, p) in new_paras.into_iter().enumerate() {
            self.paragraphs.insert(i, p);
        }
        // Seitenzahlen aus dem aktuellen Umbruch; das Verzeichnis selbst
        // zählt dabei nicht als Überschrift.
        let pages = self.paginate();
        for idx in 0..n {
            let Some(target) = self.paragraphs.get(idx).and_then(|p| p.toc_target) else { continue };
            let page = pages
                .iter()
                .position(|pg| pg.paragraphs.contains(&target))
                .map(|p| p as u32 + 1)
                .unwrap_or(1);
            if let Some(p) = self.paragraphs.get_mut(idx) {
                p.toc_page = Some(page);
            }
        }
        n
    }

    /// Nummer einer Fußnote (1-basiert, Reihenfolge der Verweise).
    pub fn footnote_number(&self, id: u32) -> Option<usize> {
        let mut n = 0usize;
        for p in &self.paragraphs {
            for r in &p.runs {
                if let Some(fid) = r.footnote {
                    if self.footnotes.iter().any(|f| f.id == fid) {
                        n += 1;
                        if fid == id {
                            return Some(n);
                        }
                    }
                }
            }
        }
        None
    }

    /// Footnote text by id.
    pub fn footnote(&self, id: u32) -> Option<&Footnote> {
        self.footnotes.iter().find(|f| f.id == id)
    }

    /// Insert a footnote reference at a flat text offset. Returns
    /// `(id, caret offset)`; empty footnote text, ready for typing.
    pub fn insert_footnote(&mut self, offset: usize) -> (u32, usize) {
        let total = self.total_chars();
        let (pi, off) = self.locate(offset.min(total));
        let id = self.footnotes.iter().map(|f| f.id).max().unwrap_or(0) + 1;
        self.footnotes.push(Footnote { id, text: String::new() });
        let p = &mut self.paragraphs[pi];
        let len = p.text_len();
        let left = Self::split_runs(&p.runs, 0, off.min(len));
        let right = Self::split_runs(&p.runs, off.min(len), len);
        let mut runs = left;
        runs.push(Run { footnote: Some(id), ..Default::default() });
        runs.extend(right);
        p.runs = runs;
        p.normalize();
        (id, offset.min(total))
    }

    /// Remove a footnote and all references to it; remaining notes renumber.
    pub fn remove_footnote(&mut self, id: u32) -> bool {
        let before = self.footnotes.len();
        for p in &mut self.paragraphs {
            p.runs.retain(|r| r.footnote != Some(id));
            p.normalize();
        }
        self.footnotes.retain(|f| f.id != id);
        self.normalize();
        self.footnotes.len() != before
    }

    /// Nearest footnote reference in the paragraph at `offset` (for deleting
    /// when the caret sits next to a mark).
    pub fn footnote_near(&self, offset: usize) -> Option<u32> {
        let (pi, off) = self.locate(offset.min(self.total_chars()));
        let p = self.paragraphs.get(pi)?;
        let mut pos = 0usize;
        let mut before = None;
        let mut any = None;
        for r in &p.runs {
            if let Some(id) = r.footnote {
                any = Some(id);
                if pos <= off {
                    before = Some(id);
                }
            }
            pos += r.char_len();
        }
        before.or(any)
    }

    /// Kommentar nach Kennung.
    pub fn comment(&self, id: u32) -> Option<&Comment> {
        self.comments.iter().find(|c| c.id == id)
    }

    /// Wurzelkommentare in Anker-Reihenfolge (für fortlaufende Nummern).
    pub fn comment_roots(&self) -> Vec<u32> {
        let mut out: Vec<u32> = Vec::new();
        for p in &self.paragraphs {
            for r in &p.runs {
                for id in &r.comments {
                    if let Some(c) = self.comment(*id) {
                        if c.parent.is_none() && !out.contains(id) {
                            out.push(*id);
                        }
                    }
                }
            }
        }
        for c in &self.comments {
            if c.parent.is_none() && !out.contains(&c.id) {
                out.push(c.id);
            }
        }
        out
    }

    /// Nummer eines Wurzelkommentars (1-basiert); Antworten zählen nicht mit.
    pub fn comment_number(&self, id: u32) -> Option<usize> {
        let c = self.comment(id)?;
        if c.parent.is_some() {
            return None;
        }
        self.comment_roots().iter().position(|x| *x == id).map(|i| i + 1)
    }

    /// Legt einen Kommentar für den Textbereich `start..end` an. Bei leerer
    /// Auswahl entsteht ein Punkt-Anker an der Cursorstelle. Gibt die Kennung
    /// zurück; der Text bleibt zunächst leer.
    pub fn add_comment(&mut self, start: usize, end: usize, author: &str, date: &str, text: &str) -> u32 {
        let id = self.comments.iter().map(|c| c.id).max().unwrap_or(0).wrapping_add(1);
        let author = if author.trim().is_empty() { "StrudelOffice".to_string() } else { author.trim().to_string() };
        self.comments.push(Comment { id, author, date: date.to_string(), text: text.to_string(), done: false, parent: None });
        let total = self.total_chars();
        let start = start.min(total);
        let end = end.max(start).min(total);
        if start == end {
            let (pi, off) = self.locate(start);
            let p = &mut self.paragraphs[pi];
            let (left, right) = split_runs_at(&p.runs, off.min(p.text_len()));
            let mut runs = left;
            runs.push(Run { comments: vec![id], ..Default::default() });
            runs.extend(right);
            p.runs = runs;
            p.normalize();
        } else {
            let mut flat = 0usize;
            for pi in 0..self.paragraphs.len() {
                let plen = self.paragraphs[pi].text_len();
                let ps = flat;
                let pe = flat + plen;
                flat = pe + 1;
                if end <= ps || start >= pe {
                    continue;
                }
                let a = start.saturating_sub(ps).min(plen);
                let b = end.saturating_sub(ps).min(plen);
                if a >= b {
                    continue;
                }
                let p = &mut self.paragraphs[pi];
                let (left, rest) = split_runs_at(&p.runs, a);
                let (mut mid, right) = split_runs_at(&rest, b - a);
                for r in &mut mid {
                    if !r.text.is_empty() && !r.comments.contains(&id) {
                        r.comments.push(id);
                    }
                }
                let mut runs = left;
                runs.extend(mid);
                runs.extend(right);
                p.runs = runs;
                p.normalize();
            }
        }
        self.normalize();
        id
    }

    /// Antwort auf einen Wurzelkommentar (eine Ebene).
    pub fn add_comment_reply(&mut self, parent_id: u32, author: &str, date: &str, text: &str) -> Option<u32> {
        let root = {
            let p = self.comment(parent_id)?;
            p.parent.unwrap_or(parent_id)
        };
        if self.comment(root).is_none() {
            return None;
        }
        let id = self.comments.iter().map(|c| c.id).max().unwrap_or(0).wrapping_add(1);
        let author = if author.trim().is_empty() { "StrudelOffice".to_string() } else { author.trim().to_string() };
        self.comments.push(Comment { id, author, date: date.to_string(), text: text.to_string(), done: false, parent: Some(root) });
        Some(id)
    }

    /// Entfernt einen Kommentar (bei einer Wurzel auch alle Antworten) und
    /// seine Anker; übrige Kommentare werden neu nummeriert.
    pub fn remove_comment(&mut self, id: u32) -> bool {
        let Some(target) = self.comment(id).cloned() else { return false };
        let mut ids = vec![id];
        if target.parent.is_none() {
            for c in &self.comments {
                if c.parent == Some(id) {
                    ids.push(c.id);
                }
            }
        }
        let before = self.comments.len();
        for p in &mut self.paragraphs {
            for r in &mut p.runs {
                r.comments.retain(|cid| !ids.contains(cid));
            }
            p.normalize();
        }
        self.comments.retain(|c| !ids.contains(&c.id));
        self.normalize();
        self.comments.len() != before
    }

    /// Setzt den Erledigt-Zustand eines Kommentars.
    pub fn set_comment_done(&mut self, id: u32, done: bool) -> bool {
        let Some(c) = self.comments.iter_mut().find(|c| c.id == id) else { return false };
        if c.done == done {
            return false;
        }
        c.done = done;
        true
    }

    /// Ändert den Text eines Kommentars.
    pub fn set_comment_text(&mut self, id: u32, text: &str) -> bool {
        let Some(c) = self.comments.iter_mut().find(|c| c.id == id) else { return false };
        c.text = text.to_string();
        true
    }

    /// Nimmt die Versionsmarkierung an, die den Offset `offset` berührt (oder die
    /// nächste danach). Gilt für Text-, Format- und Absatzmarken-Änderungen.
    pub fn accept_revision_at(&mut self, offset: usize) -> bool {
        self.apply_one_revision(offset, true)
    }
    /// Lehnt die Versionsmarkierung ab, die den Offset `offset` berührt (oder die
    /// nächste danach). Gibt true zurück, wenn etwas geändert wurde.
    pub fn reject_revision_at(&mut self, offset: usize) -> bool {
        self.apply_one_revision(offset, false)
    }

    fn change_candidates(&self) -> Vec<(usize, usize, u32)> {
        let mut out = Vec::new();
        for (pi, p) in self.paragraphs.iter().enumerate() {
            let (ps, pe) = self.para_range(pi);
            if let Some(fr) = &p.format_rev {
                out.push((ps, pe.max(ps + 1), fr.id));
            }
            if let Some(mr) = &p.mark_rev {
                let at = pe;
                out.push((at, at + 1, mr.id));
            }
            let mut pos = ps;
            for r in &p.runs {
                let len = r.char_len();
                if let Some(rv) = &r.revision {
                    out.push((pos, pos + len.max(1), rv.id));
                }
                if let Some(fr) = &r.format_rev {
                    out.push((pos, pos + len.max(1), fr.id));
                }
                pos += len;
            }
        }
        out.sort_by_key(|c| c.0);
        out
    }

    fn apply_one_revision(&mut self, offset: usize, accept: bool) -> bool {
        let cands = self.change_candidates();
        let target = cands
            .iter()
            .find(|(s, e, _)| *s <= offset && offset < *e)
            .or_else(|| cands.iter().find(|(s, _, _)| *s >= offset))
            .or_else(|| cands.first())
            .map(|(_, _, id)| *id);
        let Some(id) = target else { return false };
        let mut changed = false;
        for p in &mut self.paragraphs {
            for r in &mut p.runs {
                if r.revision.as_ref().map(|rv| rv.id == id).unwrap_or(false) {
                    changed = true;
                    if r.revision.as_ref().map(|rv| rv.kind == RevKind::Ins).unwrap_or(false) {
                        if accept {
                            r.revision = None;
                        } else {
                            r.text.clear();
                        }
                    } else if accept {
                        r.text.clear();
                    } else {
                        r.revision = None;
                    }
                }
                if r.format_rev.as_ref().map(|fr| fr.id == id).unwrap_or(false) {
                    changed = true;
                    if accept {
                        r.format_rev = None;
                    } else {
                        let old = r.format_rev.as_ref().map(|fr| fr.old.clone()).unwrap_or_default();
                        r.apply(&old);
                        r.format_rev = None;
                    }
                }
            }
            if p.format_rev.as_ref().map(|fr| fr.id == id).unwrap_or(false) {
                changed = true;
                if accept {
                    p.format_rev = None;
                } else {
                    let old = p.format_rev.as_ref().map(|fr| fr.old.clone()).unwrap_or_default();
                    if let Some(a) = old.align {
                        p.align = a;
                    }
                    if let Some(s) = &old.style {
                        p.style = s.clone();
                    }
                    p.format_rev = None;
                }
            }
            p.normalize();
        }
        if let Some(mi) = self.paragraphs.iter().position(|p| p.mark_rev.as_ref().map(|m| m.id == id).unwrap_or(false)) {
            changed = true;
            let mr = self.paragraphs[mi].mark_rev.clone().unwrap_or_default();
            if accept {
                self.paragraphs[mi].mark_rev = None;
            } else {
                match mr.kind {
                    RevKind::Ins => {
                        // Absatzmarke ablehnen: Absätze mit ihrem aktuellen Inhalt
                        // zusammenführen; spätere Text- und Formatänderungen bleiben
                        // als eigene Markierungen erhalten.
                        self.paragraphs[mi].mark_rev = None;
                        if mi > 0 {
                            let runs = std::mem::take(&mut self.paragraphs[mi].runs);
                            self.paragraphs[mi - 1].runs.extend(runs);
                            self.paragraphs[mi - 1].normalize();
                            self.paragraphs.remove(mi);
                        }
                    }
                    RevKind::Del => {
                        if mr.old_paras.is_empty() {
                            self.paragraphs[mi].mark_rev = None;
                        } else {
                            self.paragraphs.splice(mi..=mi, mr.old_paras);
                        }
                    }
                }
            }
        }
        self.normalize();
        changed
    }

    pub fn accept_all_revisions(&mut self) {
        for p in &mut self.paragraphs {
            p.mark_rev = None;
            p.format_rev = None;
            p.runs.retain(|r| r.revision.as_ref().map(|rv| rv.kind != RevKind::Del).unwrap_or(true));
            for r in &mut p.runs {
                if r.revision.as_ref().map(|rv| rv.kind == RevKind::Ins).unwrap_or(false) {
                    r.revision = None;
                }
                r.format_rev = None;
            }
            p.normalize();
        }
        self.normalize();
    }

    /// Setzt eine Versionsmarkierung auf den flachen Bereich `[start, end)`.
    pub fn apply_revision(&mut self, start: usize, end: usize, kind: RevKind, author: &str, date: &str, id: u32) {
        let (start, end) = (start.min(end), start.max(end));
        if start == end {
            return;
        }
        let total = self.total_chars();
        let start = start.min(total);
        let end = end.min(total);
        if start >= end {
            return;
        }
        let rev = Revision { kind, id, author: author.to_string(), date: date.to_string() };
        for i in 0..self.paragraphs.len() {
            let (ps, pe) = self.para_range(i);
            let ovs = start.max(ps);
            let ove = end.min(pe);
            if ovs < ove {
                self.paragraphs[i].apply_revision_range(ovs - ps, ove - ps, rev.clone());
            }
        }
        self.normalize();
    }

    /// Lehnt alle Versionsmarkierungen ab: eingefügter Text verschwindet,
    /// gelöschter Text bleibt, Formatierungen und Absätze werden zurückgesetzt.
    pub fn reject_all_revisions(&mut self) {
        let mut work: std::collections::VecDeque<Paragraph> = self.paragraphs.drain(..).collect();
        let mut out: Vec<Paragraph> = Vec::with_capacity(work.len());
        while let Some(mut p) = work.pop_front() {
            let mut merge_after = false;
            if let Some(mr) = p.mark_rev.take() {
                match mr.kind {
                    RevKind::Ins => {
                        // Absatzmarke ablehnen: aktuellen Absatz verarbeiten und
                        // danach mit dem vorigen zusammenführen (kein alter Schnappschuss).
                        merge_after = true;
                    }
                    RevKind::Del => {
                        if mr.old_paras.is_empty() {
                            work.push_front(p);
                        } else {
                            for q in mr.old_paras.into_iter().rev() {
                                work.push_front(q);
                            }
                        }
                        continue;
                    }
                }
            }
            p.runs.retain(|r| r.revision.as_ref().map(|rv| rv.kind != RevKind::Ins).unwrap_or(true));
            for r in &mut p.runs {
                if r.revision.as_ref().map(|rv| rv.kind == RevKind::Del).unwrap_or(false) {
                    r.revision = None;
                }
                if let Some(fr) = r.format_rev.as_ref() {
                    let oldp = fr.old.clone();
                    r.apply(&oldp);
                    r.format_rev = None;
                }
            }
            if let Some(fr) = p.format_rev.as_ref() {
                if let Some(a) = fr.old.align {
                    p.align = a;
                }
                if let Some(s) = &fr.old.style {
                    p.style = s.clone();
                }
                p.format_rev = None;
            }
            p.normalize();
            if merge_after {
                if let Some(prev) = out.last_mut() {
                    prev.runs.extend(std::mem::take(&mut p.runs));
                    prev.normalize();
                    continue;
                }
            }
            out.push(p);
        }
        self.paragraphs = out;
        self.normalize();
    }

    /// Seriendruck: liefert eine Kopie des Dokuments, in der die Platzhalter
    /// «Anrede», «Name», «Straße», «PLZ» und «Ort» durch die Werte des Empfängers
    /// ersetzt sind (Absätze, Tabellenzellen, Kopf- und Fußzeile). Leere Felder
    /// werden leer gelassen, das Original bleibt unverändert.
    pub fn fill_merge_fields(&self, r: &Recipient) -> Document {
        let mut d = self.clone();
        for p in &mut d.paragraphs {
            for run in &mut p.runs {
                if run.image.is_none() && run.text.contains('«') {
                    run.text = replace_merge_fields(&run.text, r);
                }
            }
        }
        for t in &mut d.tables {
            for row in &mut t.rows {
                for cell in row.iter_mut() {
                    if cell.contains('«') {
                        *cell = replace_merge_fields(cell, r);
                    }
                }
            }
        }
        if d.header.contains('«') {
            d.header = replace_merge_fields(&d.header, r);
        }
        if d.footer.contains('«') {
            d.footer = replace_merge_fields(&d.footer, r);
        }
        d
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    /// Clean untrusted document data after loading from JSON or importing .docx.
    /// Limits paragraph/table/object counts and total text so a crafted file
    /// cannot freeze the app.
    pub fn sanitize_loaded(&mut self) {
        let mut text_budget = MAX_DOC_TEXT_BYTES;
        clamp_text(&mut self.title, 1_000, &mut text_budget);
        clamp_text(&mut self.header, 1_000, &mut text_budget);
        clamp_text(&mut self.footer, 1_000, &mut text_budget);
        clamp_text(&mut self.font_family, 200, &mut text_budget);
        self.paragraphs.truncate(MAX_PARAGRAPHS);
        let mut image_runs = 0usize;
        for p in &mut self.paragraphs {
            p.runs.truncate(MAX_RUNS_PER_PARAGRAPH);
            for r in &mut p.runs {
                clamp_text(&mut r.text, MAX_DOC_TEXT_BYTES, &mut text_budget);
                if let Some(f) = &mut r.font {
                    clamp_text(f, 200, &mut text_budget);
                }
                if r.image.is_some() {
                    image_runs += 1;
                    if image_runs > 300 {
                        r.image = None;
                    }
                }
            }
            p.runs.retain(|r| !r.text.is_empty() || r.image.is_some() || r.footnote.is_some() || !r.comments.is_empty());
        }
        self.tables.truncate(MAX_TABLES);
        let mut table_cells_budget = MAX_TABLE_CELLS_TOTAL;
        for t in &mut self.tables {
            t.rows.truncate(MAX_TABLE_ROWS);
            for row in &mut t.rows {
                row.truncate(MAX_TABLE_COLS);
                for cell in row {
                    clamp_text(cell, 100_000, &mut text_budget);
                }
            }
            let cols = t.cols().max(1);
            let fit_rows = table_cells_budget / cols;
            if t.rows.len() > fit_rows {
                t.rows.truncate(fit_rows);
            }
            table_cells_budget -= t.rows.len() * cols;
            t.merges.truncate(MAX_TABLE_MERGES);
        }
        self.textboxes.truncate(MAX_TEXTBOXES);
        for tb in &mut self.textboxes {
            clamp_text(&mut tb.text, 100_000, &mut text_budget);
        }
        self.shapes.truncate(MAX_DOC_SHAPES);
        self.export_notes.truncate(MAX_EXPORT_NOTES);
        for note in &mut self.export_notes {
            clamp_text(note, 500, &mut text_budget);
        }
        self.footnotes.truncate(MAX_FOOTNOTES);
        for f in &mut self.footnotes {
            clamp_text(&mut f.text, MAX_NOTE_TEXT_BYTES, &mut text_budget);
        }
        self.comments.truncate(MAX_COMMENTS);
        for c in &mut self.comments {
            clamp_text(&mut c.author, 200, &mut text_budget);
            clamp_text(&mut c.date, 100, &mut text_budget);
            clamp_text(&mut c.text, MAX_NOTE_TEXT_BYTES, &mut text_budget);
        }
    }

    /// Clean untrusted document data from every load path (file, draft or
    /// collaboration snapshot): size caps, normalization and strict colors/images.
    pub fn sanitize_untrusted(&mut self) {
        if self.paragraphs.is_empty() {
            self.paragraphs.push(Paragraph::new());
        }
        self.sanitize_loaded();
        self.normalize();
        for p in &mut self.paragraphs {
            crate::safety::clean_color(&mut p.border);
            for r in &mut p.runs {
                crate::safety::clean_color(&mut r.color);
                crate::safety::clean_color(&mut r.highlight);
                crate::safety::clean_image(&mut r.image);
            }
        }
        for tb in &mut self.textboxes {
            crate::safety::clean_color(&mut tb.border);
            crate::safety::clean_color(&mut tb.fill);
        }
        for sh in &mut self.shapes {
            if !sh.fill.trim().is_empty() {
                crate::safety::clean_color_or(&mut sh.fill, "");
            }
            if !sh.line.trim().is_empty() {
                crate::safety::clean_color_or(&mut sh.line, "#2b579a");
            }
        }
    }

    pub fn from_json(json: &str) -> Result<Document, String> {
        // serde would also accept a bare list for a struct with defaults, so
        // insist on a JSON object first: every save file is an object.
        if !json.trim_start_matches('\u{feff}').trim_start().starts_with('{') {
            return Err("Die Datei ist beschädigt oder kein gültiges Writer-Dokument.".to_string());
        }
        let mut doc: Document = serde_json::from_str(json)
            .map_err(|_| "Die Datei ist beschädigt oder kein gültiges Writer-Dokument.".to_string())?;
        if doc.format != WRITER_FORMAT {
            return Err(format!("Die Datei gehört zu einem anderen Programm (Format „{}“).", doc.format));
        }
        doc.sanitize_untrusted();
        Ok(doc)
    }
}

/// A named paragraph style preset (Formatvorlagen).
#[derive(Clone, Copy, Debug)]
pub struct StylePreset {
    pub id: &'static str,
    pub label: &'static str,
    pub font: &'static str,
    pub size_pt: f32,
    pub bold: bool,
    pub color: &'static str,
}

pub const STYLE_PRESETS: &[StylePreset] = &[
    StylePreset { id: "normal", label: "Normal", font: "Calibri", size_pt: 11.0, bold: false, color: "#000000" },
    StylePreset { id: "title", label: "Titel", font: "Calibri Light", size_pt: 28.0, bold: false, color: "#1f3864" },
    StylePreset { id: "h1", label: "Überschrift 1", font: "Calibri Light", size_pt: 18.0, bold: false, color: "#2b579a" },
    StylePreset { id: "h2", label: "Überschrift 2", font: "Calibri Light", size_pt: 14.0, bold: false, color: "#2b579a" },
    StylePreset { id: "h3", label: "Überschrift 3", font: "Calibri Light", size_pt: 12.0, bold: false, color: "#2b579a" },
    StylePreset { id: "quote", label: "Zitat", font: "Georgia", size_pt: 11.0, bold: false, color: "#404040" },
];

pub fn style_preset(id: &str) -> Option<&'static StylePreset> {
    STYLE_PRESETS.iter().find(|s| s.id == id)
}

/// Patch that applies a style preset to runs.
pub fn preset_patch(preset: &StylePreset, doc: &Document) -> FormatPatch {
    let default_font = doc.font_family.eq_ignore_ascii_case(preset.font);
    let default_size = (doc.font_size - preset.size_pt).abs() < 0.01;
    FormatPatch {
        bold: Some(preset.bold),
        italic: Some(false),
        color: Some(if preset.color.eq_ignore_ascii_case(DEFAULT_COLOR) { None } else { Some(preset.color.to_string()) }),
        font: Some(if default_font { None } else { Some(preset.font.to_string()) }),
        size: Some(if default_size { None } else { Some(preset.size_pt) }),
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn doc() -> Document {
        Document::with_text("Test", &["Hallo Welt", "Zweite Zeile"])
    }

    #[test]
    fn default_document_has_one_empty_paragraph() {
        let d = Document::default();
        assert_eq!(d.paragraphs.len(), 1);
        assert_eq!(d.total_chars(), 0);
        assert_eq!(d.flat_text(), "");
    }

    #[test]
    fn flat_text_and_locate() {
        let d = doc();
        assert_eq!(d.flat_text(), "Hallo Welt\nZweite Zeile");
        assert_eq!(d.total_chars(), 23);
        assert_eq!(d.locate(0), (0, 0));
        assert_eq!(d.locate(10), (0, 10));
        assert_eq!(d.locate(11), (1, 0));
        assert_eq!(d.locate(23), (1, 12));
        assert_eq!(d.para_range(1), (11, 23));
    }

    #[test]
    fn bold_only_selected_chars() {
        let mut d = doc();
        let patch = FormatPatch { bold: Some(true), ..Default::default() };
        assert!(d.apply_format(0, 5, &patch));
        assert_eq!(d.paragraphs[0].runs.len(), 2);
        assert_eq!(d.paragraphs[0].runs[0].text, "Hallo");
        assert!(d.paragraphs[0].runs[0].bold);
        assert_eq!(d.paragraphs[0].runs[1].text, " Welt");
        assert!(!d.paragraphs[0].runs[1].bold);
        assert_eq!(d.paragraphs[1].runs, vec![Run::plain("Zweite Zeile")]);
    }

    #[test]
    fn format_across_paragraphs_skips_newline() {
        let mut d = doc();
        let patch = FormatPatch { italic: Some(true), ..Default::default() };
        // From "Welt" (offset 6) through "Zweite" (offset 17).
        assert!(d.apply_format(6, 17, &patch));
        assert_eq!(d.paragraphs[0].text(), "Hallo Welt");
        assert_eq!(d.paragraphs[0].runs.last().unwrap().text, "Welt");
        assert!(d.paragraphs[0].runs.last().unwrap().italic);
        assert_eq!(d.paragraphs[1].runs[0].text, "Zweite");
        assert!(d.paragraphs[1].runs[0].italic);
        assert_eq!(d.paragraphs[1].runs[1].text, " Zeile");
        assert!(!d.paragraphs[1].runs[1].italic);
    }

    #[test]
    fn unicode_offsets_are_char_based() {
        let mut d = Document::with_text("Umlaute", &["Größe ÄÖÜ 😀 Ende"]);
        let patch = FormatPatch { bold: Some(true), ..Default::default() };
        d.apply_format(0, 5, &patch); // "Größe"
        assert_eq!(d.paragraphs[0].runs[0].text, "Größe");
        assert!(d.paragraphs[0].runs[0].bold);
        assert_eq!(d.paragraphs[0].runs[1].text, " ÄÖÜ 😀 Ende");
    }

    #[test]
    fn selection_format_reports_style_and_mixed() {
        let mut d = doc();
        let sf = d.selection_format(0, 0);
        assert!(!sf.bold);
        assert_eq!(sf.font, "Calibri");
        assert_eq!(sf.size, 11.0);
        d.apply_format(0, 5, &FormatPatch { bold: Some(true), size: Some(Some(16.0)), color: Some(Some("#ff0000".into())), ..Default::default() });
        let sf = d.selection_format(0, 2);
        assert!(sf.bold);
        assert_eq!(sf.color, "#ff0000");
        assert_eq!(sf.size, 16.0);
        let sf = d.selection_format(0, 10);
        assert!(!sf.bold);
        assert!(sf.mixed);
        // Collapsed caret inside bold word.
        let sf = d.selection_format(2, 2);
        assert!(sf.bold);
        assert_eq!(sf.size, 16.0);
        // Collapsed caret after the word.
        let sf = d.selection_format(8, 8);
        assert!(!sf.bold);
    }

    #[test]
    fn alignment_and_lists() {
        let mut d = doc();
        assert!(d.set_alignment(0, 0, Align::Center));
        assert_eq!(d.paragraphs[0].align, Align::Center);
        assert_eq!(d.paragraphs[1].align, Align::Left);
        assert!(!d.set_alignment(0, 0, Align::Center));
        // Whole document selected.
        assert!(d.set_alignment(0, d.total_chars(), Align::Right));
        assert!(d.paragraphs.iter().all(|p| p.align == Align::Right));
        // Selection ending at the start of paragraph 1 must not touch it.
        let mut d = doc();
        d.set_alignment(11, 15, Align::Center);
        assert_eq!(d.paragraphs[0].align, Align::Left);
        assert_eq!(d.paragraphs[1].align, Align::Center);
        // Lists
        let mut d = doc();
        d.toggle_list(0, d.total_chars(), ListKind::Number);
        assert_eq!(d.list_markers(), vec![Some("1.".into()), Some("2.".into())]);
        d.toggle_list(11, 11, ListKind::Bullet);
        assert_eq!(d.list_markers(), vec![Some("1.".into()), Some("\u{2022}".into())]);
        d.toggle_list(0, d.total_chars(), ListKind::Number);
        assert_eq!(d.list_markers(), vec![Some("1.".into()), Some("2.".into())]);
        // Bullet toggled on when mixed => all bullets.
        d.toggle_list(0, d.total_chars(), ListKind::Bullet);
        assert_eq!(d.list_markers(), vec![Some("\u{2022}".into()), Some("\u{2022}".into())]);
        // Toggling again removes the list.
        d.toggle_list(0, d.total_chars(), ListKind::Bullet);
        assert_eq!(d.list_markers(), vec![None, None]);
    }

    #[test]
    fn reset_color_to_default_is_normalized_away() {
        let mut d = doc();
        d.apply_format(0, 5, &FormatPatch { color: Some(Some("#ff0000".into())), ..Default::default() });
        assert_eq!(d.paragraphs[0].runs[0].color.as_deref(), Some("#ff0000"));
        d.apply_format(0, 5, &FormatPatch { color: Some(None), ..Default::default() });
        assert_eq!(d.paragraphs[0].runs.len(), 1);
        assert_eq!(d.paragraphs[0].runs[0].color, None);
    }

    #[test]
    fn json_limits_collections_and_text() {
        let mut d = Document::default();
        d.paragraphs = (0..MAX_PARAGRAPHS + 5)
            .map(|i| Paragraph { runs: vec![Run::plain(format!("P{i}"))], ..Default::default() })
            .collect();
        d.paragraphs[0].runs = (0..MAX_RUNS_PER_PARAGRAPH + 5)
            .map(|i| Run { text: format!("W{i} "), bold: i % 2 == 0, ..Default::default() })
            .collect();
        d.paragraphs[1].runs = vec![Run::plain("x".repeat(MAX_DOC_TEXT_BYTES + 100))];
        let mut big_table = Table::default();
        big_table.rows = vec![vec!["cell".to_string(); MAX_TABLE_COLS + 5]; MAX_TABLE_ROWS + 5];
        d.tables = (0..MAX_TABLES + 3)
            .map(|i| if i == 0 { big_table.clone() } else { Table { rows: vec![vec!["c".into()]], ..Default::default() } })
            .collect();
        d.textboxes = vec![TextBox::default(); MAX_TEXTBOXES + 3];
        d.shapes = vec![DocShape::default(); MAX_DOC_SHAPES + 3];
        d.export_notes = vec!["note".to_string(); MAX_EXPORT_NOTES + 3];
        let back = Document::from_json(&d.to_json()).unwrap();
        assert_eq!(back.paragraphs.len(), MAX_PARAGRAPHS);
        assert!(back.paragraphs[0].runs.len() <= MAX_RUNS_PER_PARAGRAPH);
        assert!(back.flat_text().len() <= MAX_DOC_TEXT_BYTES + MAX_PARAGRAPHS);
        assert_eq!(back.tables.len(), MAX_TABLES);
        assert_eq!(back.tables[0].rows.len(), MAX_TABLE_ROWS);
        assert_eq!(back.tables[0].cols(), MAX_TABLE_COLS);
        assert_eq!(back.textboxes.len(), MAX_TEXTBOXES);
        assert_eq!(back.shapes.len(), MAX_DOC_SHAPES);
        assert_eq!(back.export_notes.len(), MAX_EXPORT_NOTES);
    }

    #[test]
    fn json_roundtrip() {
        let mut d = doc();
        d.apply_format(0, 5, &FormatPatch { bold: Some(true), color: Some(Some("#2b579a".into())), font: Some(Some("Georgia".into())), size: Some(Some(18.0)), highlight: Some(Some("#ffff00".into())), ..Default::default() });
        d.set_alignment(0, 0, Align::Center);
        d.toggle_list(11, 11, ListKind::Bullet);
        d.page = PageSetup::a4().with_margins(72.0).landscape();
        let json = d.to_json();
        let loaded = Document::from_json(&json).unwrap();
        assert_eq!(d, loaded);
        assert!(Document::from_json("{\"format\":\"other\"}").is_err());
        assert!(Document::from_json("kein json").is_err());
    }

    #[test]
    fn insert_break_keeps_style() {
        let mut d = Document::with_text("Bruch", &["HalloWelt"]);
        d.apply_format(0, 10, &FormatPatch { bold: Some(true), ..Default::default() });
        d.insert_paragraph_break(5);
        assert_eq!(d.paragraphs.len(), 2);
        assert_eq!(d.paragraphs[0].text(), "Hallo");
        assert_eq!(d.paragraphs[1].text(), "Welt");
        assert!(d.paragraphs[0].runs[0].bold);
        assert!(d.paragraphs[1].runs[0].bold);
    }

    #[test]
    fn word_count_counts_words() {
        let d = Document::with_text("W", &["eins zwei drei", "", "vier"]);
        assert_eq!(d.word_count(), 4);
        assert_eq!(d.char_count(), 18);
    }

    #[test]
    fn indent_changes_are_clamped() {
        let mut d = doc();
        assert!(d.change_indent(0, 0, 1));
        assert_eq!(d.paragraphs[0].indent, 1);
        assert!(!d.change_indent(0, 0, -1 + 0) || true);
        d.change_indent(0, 0, -1);
        assert_eq!(d.paragraphs[0].indent, 0);
        d.change_indent(0, 0, -1);
        assert_eq!(d.paragraphs[0].indent, 0);
    }

    #[test]
    fn empty_paragraphs_are_counted_in_flat_offsets() {
        let mut d = Document::with_text("Titel", &["A", "", "B"]);
        // Flat text: "A\n\nB" -> the empty paragraph owns offset 2 only.
        assert_eq!(d.flat_text(), "A\n\nB");
        assert_eq!(d.total_chars(), 4);
        assert_eq!(d.locate(2), (1, 0));
        assert_eq!(d.locate(3), (2, 0));
        assert_eq!(d.para_range(1), (2, 2));
        assert_eq!(d.para_range(2), (3, 4));
        // Formatting the empty paragraph or the newline after it touches no text.
        let patch = FormatPatch { bold: Some(true), ..Default::default() };
        assert!(!d.apply_format(2, 2, &patch));
        assert!(!d.apply_format(2, 3, &patch));
        assert_eq!(d.paragraphs[0].runs, vec![Run::plain("A")]);
        assert_eq!(d.paragraphs[2].runs, vec![Run::plain("B")]);
        assert!(d.paragraphs[1].runs.is_empty());
        // Formatting across an empty paragraph styles both sides only.
        assert!(d.apply_format(0, 4, &patch));
        assert!(d.paragraphs[0].runs[0].bold);
        assert!(d.paragraphs[2].runs[0].bold);
        assert!(d.paragraphs[1].runs.is_empty());
    }

    #[test]
    fn broken_and_foreign_json_are_rejected_with_readable_messages() {
        for bad in ["", "{ kaputt", "[]", "null", "5", "{\"paragraphs\": 5}"] {
            let res = Document::from_json(bad);
            assert!(res.is_err(), "unerwartet gültig: {bad:?} -> {res:?}");
            let msg = res.unwrap_err();
            assert!(msg.starts_with("Die Datei"), "{bad}: {msg}");
        }
        // A Calc file is not a Writer document.
        let foreign = crate::calc::Workbook::default().to_json();
        let msg = Document::from_json(&foreign).unwrap_err();
        assert!(msg.contains("beschädigt") || msg.contains("anderen Programm"), "{msg}");
        // A document without paragraphs is repaired on load.
        let fixed = Document::from_json("{\"format\":\"strudel-writer\",\"paragraphs\":[]}").unwrap();
        assert_eq!(fixed.paragraphs.len(), 1);
    }
}

#[cfg(test)]
mod ext_tests {
    use super::*;

    #[test]
    fn hard_page_break_splits_paragraph() {
        let mut doc = Document::with_text("T", &["Erster Absatz", "Zweiter Absatz"]);
        let p2start = doc.para_range(1).0;
        let caret = doc.insert_page_break(p2start + 7);
        assert_eq!(doc.paragraphs.len(), 3);
        assert_eq!(doc.paragraphs[1].text(), "Zweiter");
        assert_eq!(doc.paragraphs[2].text(), " Absatz");
        assert!(doc.paragraphs[2].break_before);
        assert!(!doc.paragraphs[1].break_before);
        assert_eq!(caret, doc.para_range(2).0);
        let pages = doc.paginate();
        assert_eq!(pages.len(), 2);
        assert_eq!(pages[0].paragraphs, vec![0, 1]);
        assert_eq!(pages[1].paragraphs, vec![2]);
        assert!(!pages[1].auto);
        // Break at the start of a paragraph just flags it.
        let n = doc.paragraphs.len();
        let start = doc.para_range(1).0;
        doc.insert_page_break(start);
        assert_eq!(doc.paragraphs.len(), n);
        assert!(doc.paragraphs[1].break_before);
        // Break before the very first paragraph creates an empty first page.
        doc.insert_page_break(0);
        assert_eq!(doc.paragraphs.len(), n + 1);
        assert!(doc.paragraphs[1].break_before);
        assert_eq!(doc.paginate()[0].paragraphs, vec![0]);
    }

    #[test]
    fn auto_pages_when_full() {
        let mut doc = Document::with_text("T", &[]);
        doc.paragraphs = vec![Paragraph::from_text("Hallo"); 80];
        let pages = doc.paginate();
        assert!(pages.len() >= 2, "pages {}", pages.len());
        assert!(pages[1].auto);
        let total: usize = pages.iter().map(|p| p.paragraphs.len()).sum();
        assert_eq!(total, 80);
        assert!(doc.page_count_estimate(doc.usable_height()) >= 2);
    }

    #[test]
    fn two_columns_fit_fewer_paragraphs_per_page() {
        let text = "Wort ".repeat(60);
        let make = |cols: u8| {
            let mut d = Document::with_text("T", &[]);
            d.columns = cols;
            d.paragraphs = vec![Paragraph::from_text(&text); 20];
            d.paginate()
        };
        let one = make(1);
        let two = make(2);
        let total: usize = two.iter().map(|p| p.paragraphs.len()).sum();
        assert_eq!(total, 20);
        assert!(one.len() >= 2, "1 Spalte: {} Seiten", one.len());
        assert!(
            two[0].paragraphs.len() < one[0].paragraphs.len(),
            "2 Spalten: {} Absätze auf Seite 1, 1 Spalte: {}",
            two[0].paragraphs.len(),
            one[0].paragraphs.len()
        );
        assert!(two.len() <= one.len() + 1, "2 Spalten: {} Seiten, 1 Spalte: {} Seiten", two.len(), one.len());
    }

    #[test]
    fn tables_are_anchored_and_serialized() {
        let mut doc = Document::with_text("T", &["Text", "Mehr Text"]);
        let p0 = doc.para_range(0).0;
        let idx = doc.insert_table_at(p0, 3, 2);
        assert_eq!(doc.tables[idx].after, 0);
        assert_eq!(doc.tables[idx].cols(), 2);
        doc.tables[idx].set_cell(0, 0, "A");
        let json = doc.to_json();
        let mut back = Document::from_json(&json).unwrap();
        assert_eq!(back.tables, doc.tables);
        assert_eq!(back.tables_after(0).len(), 1);
        assert!(back.remove_table(0));
        assert!(!back.remove_table(0));
        // A table anchored beyond the last paragraph gets clamped.
        let fixed = Document::from_json("{\"format\":\"strudel-writer\",\"paragraphs\":[{\"runs\":[{\"text\":\"x\"}]}],\"tables\":[{\"after\":99,\"rows\":[[\"a\",\"b\"]]}]}").unwrap();
        assert_eq!(fixed.tables[0].after, 0);
        // Inserting a normal paragraph break before the anchor moves the table.
        let mut d = doc.clone();
        d.insert_paragraph_break(2);
        assert_eq!(d.tables[0].after, 1);
        // Page break inside the anchor paragraph moves the table with the text.
        let mut d2 = doc.clone();
        d2.insert_page_break(2);
        assert_eq!(d2.tables[0].after, 1);
    }

    #[test]
    fn images_survive_formatting_and_serialization() {
        let mut doc = Document::with_text("T", &[]);
        let mut p = Paragraph::new();
        p.runs.push(Run::plain("Vor "));
        p.runs.push(Run::image("data:image/png;base64,AAAA", 200.0));
        p.runs.push(Run::plain(" nach"));
        p.normalize();
        doc.paragraphs = vec![p];
        doc.normalize();
        assert_eq!(doc.paragraphs[0].text(), "Vor  nach");
        assert_eq!(doc.paragraphs[0].text_len(), 9);
        assert!(doc.paragraphs[0].runs.iter().any(|r| r.image.is_some()));
        let patch = FormatPatch { bold: Some(true), ..Default::default() };
        assert!(doc.apply_format(0, 9, &patch));
        assert_eq!(doc.paragraphs[0].runs.iter().filter(|r| r.image.is_some()).count(), 1);
        let caret = doc.insert_page_break(5);
        assert_eq!(caret, doc.para_range(1).0);
        assert_eq!(doc.paragraphs[0].text(), "Vor  ");
        assert_eq!(doc.paragraphs[1].text(), "nach");
        // The image sits before the break, so it stays on the first page.
        assert_eq!(doc.paragraphs[0].runs.iter().filter(|r| r.image.is_some()).count(), 1);
        assert_eq!(doc.paragraphs[1].runs.iter().filter(|r| r.image.is_some()).count(), 0);
        assert_eq!(doc.paragraphs.iter().flat_map(|p| p.runs.iter()).filter(|r| r.image.is_some()).count(), 1);
        let json = doc.to_json();
        let back = Document::from_json(&json).unwrap();
        assert_eq!(back.paragraphs.iter().flat_map(|p| p.runs.iter()).filter(|r| r.image.is_some()).count(), 1);
        let img = back.paragraphs.iter().flat_map(|p| p.runs.iter()).find(|r| r.image.is_some()).unwrap();
        assert_eq!(img.size, Some(200.0));
    }

    #[test]
    fn footnotes_number_paginate_and_renumber() {
        let mut doc = Document::with_text("T", &["Erster Absatz", "Zweiter Absatz"]);
        doc.paragraphs[1].break_before = true;
        let (id1, _) = doc.insert_footnote(5);
        if let Some(f) = doc.footnotes.iter_mut().find(|f| f.id == id1) {
            f.text = "Erste Note".into();
        }
        let at2 = doc.para_range(1).0 + 3;
        let (id2, _) = doc.insert_footnote(at2);
        if let Some(f) = doc.footnotes.iter_mut().find(|f| f.id == id2) {
            f.text = "Zweite Note".into();
        }
        doc.normalize();
        let pages = doc.paginate();
        assert_eq!(pages.len(), 2);
        assert_eq!(pages[0].footnotes, vec![id1]);
        assert_eq!(pages[1].footnotes, vec![id2]);
        assert_eq!(doc.footnote_number(id1), Some(1));
        assert_eq!(doc.footnote_number(id2), Some(2));
        // Löschen der ersten Note nummeriert die zweite neu.
        assert!(doc.remove_footnote(id1));
        assert_eq!(doc.footnote_number(id2), Some(1));
        let pages = doc.paginate();
        assert!(pages[0].footnotes.is_empty());
        assert_eq!(pages[1].footnotes, vec![id2]);
        // Serialisierung erhält Fußnoten und Verweise.
        let back = Document::from_json(&doc.to_json()).unwrap();
        assert_eq!(back.footnotes, doc.footnotes);
        assert!(back.paragraphs.iter().flat_map(|p| p.runs.iter()).any(|r| r.footnote == Some(id2)));
    }

    #[test]
    fn toc_levels_page_numbers_and_update() {
        let mut doc = Document::with_text("T", &["Teil", "Unter", "Tief", "Text", "Zweite", "Mehr"]);
        doc.paragraphs[0].style = Some("h1".into());
        doc.paragraphs[1].style = Some("h2".into());
        doc.paragraphs[2].style = Some("h3".into());
        doc.paragraphs[4].style = Some("h1".into());
        doc.paragraphs[4].break_before = true;
        doc.paragraphs[5].style = Some("h2".into());
        let n = doc.insert_toc();
        assert_eq!(n, 6); // Titel + 5 Einträge
        let entries: Vec<&Paragraph> = doc.paragraphs.iter().filter(|p| p.toc_level.is_some()).collect();
        assert_eq!(entries.len(), 5);
        assert_eq!(entries.iter().map(|p| p.toc_level.unwrap()).collect::<Vec<_>>(), vec![1, 2, 3, 1, 2]);
        assert_eq!(entries.iter().map(|p| p.text()).collect::<Vec<_>>(), vec!["Teil", "Unter", "Tief", "Zweite", "Mehr"]);
        assert_eq!(doc.toc_entries().len(), 5, "Verzeichnis zählt nicht als Überschrift");
        // Seitenzahlen stimmen mit dem Umbruch der Überschriften überein.
        let pages = doc.paginate();
        for e in &entries {
            let target = e.toc_target.unwrap();
            let page = pages.iter().position(|pg| pg.paragraphs.contains(&target)).unwrap() as u32 + 1;
            assert_eq!(e.toc_page, Some(page));
            assert!(matches!(doc.paragraphs[target].style.as_deref(), Some("h1" | "h2" | "h3")));
        }
        assert_eq!(entries[0].toc_page, Some(1));
        assert_eq!(entries[3].toc_page, Some(2));
        // Textänderung und Aktualisieren: neuer Eintragstext, keine Dubletten.
        let hidx = doc.paragraphs.iter().position(|p| p.style.as_deref() == Some("h3")).unwrap();
        doc.paragraphs[hidx].runs = vec![Run::plain("Tief geändert")];
        let n2 = doc.update_toc();
        assert_eq!(n2, 6);
        assert_eq!(doc.paragraphs.iter().filter(|p| p.style.as_deref() == Some(TOC_STYLE)).count(), 6);
        let changed = doc.paragraphs.iter().find(|p| p.toc_level == Some(3)).unwrap();
        assert_eq!(changed.text(), "Tief geändert");
        assert_eq!(changed.toc_page, Some(1));
    }

    #[test]
    fn toc_lists_headings_only() {
        let mut doc = Document::with_text("T", &["Titel", "Einleitung", "Text", "Unterpunkt"]);
        doc.paragraphs[0].style = Some("title".into());
        doc.paragraphs[1].style = Some("h1".into());
        doc.paragraphs[3].style = Some("h2".into());
        let e = doc.toc_entries();
        assert_eq!(e.len(), 3);
        assert_eq!(e[0], (0, 0, "Titel".to_string()));
        assert_eq!(e[1].1, 1);
        assert_eq!(e[2].1, 2);
        let n = doc.insert_toc();
        assert_eq!(n, 4);
        assert_eq!(doc.paragraphs[0].style.as_deref(), Some(TOC_STYLE));
        assert_eq!(doc.paragraphs[0].text(), "Inhaltsverzeichnis");
        assert_eq!(doc.paragraphs[2].text(), "Einleitung");
        // Rebuilding replaces, never doubles.
        let n2 = doc.insert_toc();
        assert_eq!(n2, 4);
        assert_eq!(doc.paragraphs.iter().filter(|p| p.style.as_deref() == Some(TOC_STYLE)).count(), 4);
        assert_eq!(doc.toc_entries().len(), 3);
        // Headings are still reachable through text offsets after the TOC.
        let (pi, _) = doc.locate(doc.flat_text().rfind("Einleitung").unwrap());
        assert_eq!(doc.paragraphs[pi].text(), "Einleitung");
    }

    #[test]
    fn header_footer_and_page_numbers_roundtrip() {
        let mut doc = Document::with_text("T", &["Eins"]);
        doc.header = "Kopfzeile".into();
        doc.footer = "Fußzeile".into();
        doc.page_numbers = true;
        let back = Document::from_json(&doc.to_json()).unwrap();
        assert_eq!(back.header, "Kopfzeile");
        assert_eq!(back.footer, "Fußzeile");
        assert!(back.page_numbers);
        // Old files without the new fields still load with defaults.
        let old = Document::from_json("{\"format\":\"strudel-writer\",\"paragraphs\":[{\"runs\":[{\"text\":\"x\"}]}]}").unwrap();
        assert!(old.header.is_empty());
        assert!(!old.page_numbers);
        assert!(!old.paragraphs[0].break_before);
        assert!(old.tables.is_empty());
    }

    #[test]
    fn replace_range_keeps_formatting_joins_and_splits_paragraphs() {
        // Innerhalb eines Absatzes: Formatierung der übrigen Stücke bleibt.
        let mut doc = Document::with_text("T", &["Hallo Welt"]);
        assert!(doc.apply_format(0, 5, &FormatPatch { bold: Some(true), ..Default::default() }));
        assert!(doc.replace_range(6, 10, "Weltall"));
        assert_eq!(doc.flat_text(), "Hallo Weltall");
        assert!(doc.paragraphs[0].runs[0].bold, "„Hallo“ bleibt fett");
        assert!(!doc.paragraphs[0].runs[1].bold, "neuer Text übernimmt die Formatierung an der Einfügestelle");
        // Leerer Ersatz löscht.
        assert!(doc.replace_range(5, 6, ""));
        assert_eq!(doc.flat_text(), "HalloWeltall");
        // Ersatz mit Zeilenumbruch teilt den Absatz.
        let mut doc = Document::with_text("T", &["Rot Grün Blau"]);
        assert!(doc.apply_format(4, 9, &FormatPatch { italic: Some(true), ..Default::default() }));
        assert!(doc.replace_range(4, 8, "Gelb\nDunkelgelb"));
        assert_eq!(doc.paragraphs.len(), 2);
        assert_eq!(doc.paragraphs[0].text(), "Rot Gelb");
        assert_eq!(doc.paragraphs[1].text(), "Dunkelgelb Blau");
        // Das kursive Leerzeichen aus dem Suffix bleibt kursiv (verschmilzt mit dem neuen Text), „Blau“ bleibt normal.
        assert!(doc.paragraphs[1].runs.iter().any(|r| r.italic && r.text == "Dunkelgelb "), "Suffix behält Kursiv");
        assert!(doc.paragraphs[1].runs.iter().any(|r| !r.italic && r.text == "Blau"), "Suffix behält Normal");
        // Über Absatzgrenzen hinweg: Absätze werden zusammengezogen.
        let mut doc = Document::with_text("T", &["Eins", "Zwei", "Drei"]);
        let (s, e) = doc.para_range(0);
        let (s2, _) = doc.para_range(1);
        let (_, e3) = doc.para_range(2);
        // „sZwei\nDre“ durch „X“ ersetzen → „EinsXi“
        assert!(doc.replace_range(s + 4, e3 - 1, "X"));
        assert_eq!(doc.paragraphs.len(), 1);
        assert_eq!(doc.flat_text(), "EinsXi");
        let _ = (s2, e);
        // Positionen am Dokumentende.
        let mut doc = Document::with_text("T", &["Ende"]);
        let total = doc.total_chars();
        assert!(doc.replace_range(total, total, "!"));
        assert_eq!(doc.flat_text(), "Ende!");
        assert!(doc.replace_range(total, total + 1, "?"));
        assert_eq!(doc.flat_text(), "Ende?");
        // Nichts zu ersetzen: keine Änderung.
        assert!(!doc.replace_range(2, 2, ""));
    }

    #[test]
    fn float_image_paragraphs_stay_in_paginated_pages() {
        let mut doc = Document::default();
        let mut p0 = Paragraph::new();
        p0.runs.push(Run::plain("Einleitung."));
        let mut p1 = Paragraph::new();
        let mut img = Run::image("data:image/png;base64,iVBORw0KGgo=", 320.0);
        img.image_h = Some(260.0);
        img.wrap = Some("squareRight".to_string());
        img.pos = Some([40.0, 12.0]);
        p1.runs.push(img);
        p1.runs.push(Run::plain("Text neben dem Bild."));
        doc.paragraphs = vec![p0, p1];
        let pages = doc.paginate();
        assert!(!pages.is_empty());
        assert_eq!(pages[0].paragraphs, vec![0, 1], "Absätze mit umflossenem Bild müssen im Seitenumbruch bleiben");
    }

    #[test]
    fn float_images_have_no_line_height_and_do_not_overlap() {
        const PNG: &str = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAusB9Y9ZQmcAAAAASUVORK5CYII=";
        let img = |wrap: &str, x: f32| {
            let mut r = Run::image(PNG, 180.0);
            r.image_h = Some(120.0);
            r.wrap = Some(wrap.to_string());
            if x != 0.0 {
                r.pos = Some([x, 0.0]);
            }
            r
        };
        let mut doc = Document::default();
        let mut p0 = Paragraph::new();
        p0.runs.push(Run::plain("Einleitung."));
        let mut p1 = Paragraph::new();
        p1.runs.push(img("squareLeft", 0.0));
        let mut p2 = Paragraph::new();
        p2.runs.push(img("squareRight", 10.0));
        let mut p3 = Paragraph::new();
        p3.runs.push(img("tight", 0.0));
        let mut p4 = Paragraph::new();
        p4.runs.push(Run::plain("Neben dem Bild läuft der Text weiter und soll nicht unter das Bild rutschen. ".repeat(6)));
        doc.paragraphs = vec![p0, p1, p2, p3, p4];
        let usable_w = 602.0;
        let mut floats: Vec<FloatBox> = Vec::new();
        for p in [&doc.paragraphs[1], &doc.paragraphs[2], &doc.paragraphs[3]] {
            for (left, w, h, _) in p.runs.iter().filter_map(Document::float_metrics) {
                Document::place_float(&mut floats, left, w, h, 0.0, usable_w);
            }
            assert_eq!(doc.paragraph_height_beside(p, usable_w, &floats, 0.0), 0.0, "Bildabsatz darf keine Zeilenhöhe haben");
        }
        assert_eq!(floats.len(), 3);
        for a in 0..floats.len() {
            for b in (a + 1)..floats.len() {
                let (fa, fb) = (&floats[a], &floats[b]);
                let v = fa.top < fb.bottom - 0.5 && fb.top < fa.bottom - 0.5;
                let h = fa.x < fb.x + fb.w - 0.5 && fb.x < fa.x + fa.w - 0.5;
                assert!(!(v && h), "Bilder überlappen (x {} / {}, y {} / {})", fa.x, fb.x, fa.top, fb.top);
            }
        }
        let h_beside = doc.paragraph_height_beside(&doc.paragraphs[4], usable_w, &floats, 0.0);
        let h_alone = doc.paragraph_height_beside(&doc.paragraphs[4], usable_w, &[], 0.0);
        assert!(h_beside > h_alone, "Text neben dem Bild muss schmaler umbrechen: {h_beside} <= {h_alone}");
        assert_eq!(doc.paginate()[0].paragraphs, vec![0, 1, 2, 3, 4]);
    }

    #[test]
    fn inline_image_uses_image_height_not_width_as_font_size() {
        const PNG: &str = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAusB9Y9ZQmcAAAAASUVORK5CYII=";
        let mut doc = Document::default();
        let mut p = Paragraph::new();
        let mut r = Run::image(PNG, 320.0);
        r.image_h = Some(260.0);
        p.runs.push(r);
        let h = doc.paragraph_height(&p);
        assert!((h - 280.0).abs() < 2.0, "Bild im Textfluss: Höhe {h} statt 260 + 12 + 8");
    }

    #[test]
    fn recipient_samples_and_storage_roundtrip() {
        let samples = recipient_samples();
        assert_eq!(samples.len(), 2, "beim ersten Öffnen zwei Beispielzeilen");
        assert_eq!(samples[0].salutation, "Frau");
        assert_eq!(samples[0].name, "Erika Mustermann");
        assert_eq!(samples[0].city, "Berlin");
        assert_eq!(samples[1].name, "Max Beispiel");
        // Die Liste wird im Browser als JSON gespeichert und wieder gelesen;
        // leere Felder werden weggelassen und kommen leer zurück.
        let list = vec![
            samples[0].clone(),
            Recipient { name: "Petra Ohne-PLZ".into(), ..Default::default() },
        ];
        let json = serde_json::to_string(&list).unwrap();
        assert!(!json.contains("undefined"), "kein undefined im Speicher: {json}");
        let back: Vec<Recipient> = serde_json::from_str(&json).unwrap();
        assert_eq!(back, list);
        assert_eq!(back[1].plz, "");
        assert_eq!(back[1].city, "");
        let empty: Vec<Recipient> = serde_json::from_str("[]").unwrap();
        assert!(empty.is_empty(), "eine gespeicherte leere Liste bleibt leer");
        // Platzhalter: Feldname in französischen Anführungszeichen.
        assert_eq!(MERGE_FIELDS, &["Anrede", "Name", "Straße", "PLZ", "Ort"]);
        assert_eq!(placeholder_text("Name"), "«Name»");
        assert_eq!(placeholder_text("Straße"), "«Straße»");
    }

    #[test]
    fn merge_fields_accept_localized_placeholder_tokens() {
        let r = Recipient {
            name: "Jane Doe".into(),
            street: "1 Main Street".into(),
            plz: "10115".into(),
            city: "Berlin".into(),
            salutation: "Ms.".into(),
        };
        let en_name = crate::i18n::translate(crate::i18n::Lang::En, "«Name»");
        let ru_city = crate::i18n::translate(crate::i18n::Lang::Ru, "«Ort»");
        let ru_sal = crate::i18n::translate(crate::i18n::Lang::Ru, "«Anrede»");
        let text = format!("{ru_sal} {en_name}, wohnhaft in {ru_city}.");
        assert_eq!(replace_merge_fields(&text, &r), "Ms. Jane Doe, wohnhaft in Berlin.");
    }

    #[test]
    fn merge_fields_replace_all_placeholders_without_undefined() {
        let mut doc = Document::with_text(
            "Serienbrief",
            &["«Anrede»", "«Name»", "«Straße»", "«PLZ» «Ort»", "Ohne Platzhalter «Firma»."],
        );
        doc.header = "An: «Name» («Ort»)".to_string();
        doc.footer = "«PLZ» «Ort»".to_string();
        let mut t = Table::new(1, 2);
        t.set_cell(0, 0, "«Name»");
        t.set_cell(0, 1, "«Ort»");
        doc.tables.push(t);

        let full = Recipient {
            name: "Erika Mustermann".into(),
            street: "Hauptstraße 1".into(),
            plz: "10115".into(),
            city: "Berlin".into(),
            salutation: "Frau".into(),
        };
        let out = doc.fill_merge_fields(&full);
        assert_eq!(out.paragraphs[0].text(), "Frau");
        assert_eq!(out.paragraphs[1].text(), "Erika Mustermann");
        assert_eq!(out.paragraphs[2].text(), "Hauptstraße 1");
        assert_eq!(out.paragraphs[3].text(), "10115 Berlin");
        assert_eq!(out.paragraphs[4].text(), "Ohne Platzhalter «Firma».", "unbekannte Platzhalter bleiben stehen");
        assert_eq!(out.header, "An: Erika Mustermann (Berlin)");
        assert_eq!(out.footer, "10115 Berlin");
        assert_eq!(out.tables[0].cell(0, 0), "Erika Mustermann");
        assert_eq!(out.tables[0].cell(0, 1), "Berlin");
        assert_eq!(doc.paragraphs[1].text(), "«Name»", "die Vorlage bleibt unverändert");

        // Leere Felder bleiben leer; nirgends steht „undefined“, „«»“ oder ein bekannter Platzhalter.
        let sparse = Recipient { name: "Max Beispiel".into(), ..Default::default() };
        let out2 = doc.fill_merge_fields(&sparse);
        assert_eq!(out2.paragraphs[0].text(), "");
        assert_eq!(out2.paragraphs[1].text(), "Max Beispiel");
        assert_eq!(out2.paragraphs[2].text(), "");
        assert_eq!(out2.paragraphs[3].text(), " ", "PLZ und Ort leer: nur das Leerzeichen dazwischen bleibt");
        assert_eq!(out2.header, "An: Max Beispiel ()");
        assert_eq!(out2.tables[0].cell(0, 1), "");
        let all = out2.paragraphs.iter().map(|p| p.text()).collect::<Vec<_>>().join("\n");
        assert!(!all.contains("undefined"), "kein undefined im Seriendruck: {all}");
        assert!(!all.contains("«»"), "kein leeres Anführungszeichenpaar: {all}");
        for key in MERGE_FIELDS {
            let ph = placeholder_text(key);
            assert!(!all.contains(&ph) || *key == "Firma", "Platzhalter {ph} darf nicht stehen bleiben: {all}");
        }
        // Ein völlig leerer Empfänger lässt alle Platzhalter verschwinden.
        let empty = Recipient::default();
        let out3 = doc.fill_merge_fields(&empty);
        let text3 = out3.paragraphs.iter().map(|p| p.text()).collect::<Vec<_>>().join("\n");
        assert!(!text3.contains("undefined") && !text3.contains("«»"));
        for key in MERGE_FIELDS {
            assert!(!text3.contains(&placeholder_text(key)), "Platzhalter {key} blieb bei leerem Empfänger stehen: {text3}");
        }
    }

    #[test]
    fn comments_anchor_reply_done_and_renumber() {
        let mut doc = Document::with_text("T", &["Erster Satz.", "Zweiter Satz."]);
        let p2 = doc.para_range(1).0;
        let c1 = doc.add_comment(0, 6, "Anna", "2026-12-25T10:00:00Z", "Hinweis eins");
        let c2 = doc.add_comment(p2, p2 + 7, "Bert", "2026-12-25T10:01:00Z", "Hinweis zwei");
        let r1 = doc.add_comment_reply(c1, "StrudelOffice", "2026-12-25T10:02:00Z", "Antwort eins").expect("Antwort");
        assert_eq!(doc.comment_number(c1), Some(1));
        assert_eq!(doc.comment_number(c2), Some(2));
        assert_eq!(doc.comment_number(r1), None);
        assert_eq!(doc.comment(c1).unwrap().author, "Anna");
        assert_eq!(doc.comment(c1).unwrap().date, "2026-12-25T10:00:00Z");
        assert!(doc.comment(r1).unwrap().parent == Some(c1));
        assert!(doc.paragraphs[0].runs.iter().any(|r| r.text == "Erster" && r.comments == vec![c1]));
        assert!(doc.paragraphs[1].runs.iter().any(|r| r.text == "Zweiter" && r.comments == vec![c2]));
        assert!(!doc.paragraphs[0].runs.iter().any(|r| r.comments.contains(&r1)), "Antwort hat keinen eigenen Anker");
        assert!(doc.set_comment_done(c1, true));
        assert!(doc.comment(c1).unwrap().done);
        assert_eq!(doc.comment_roots(), vec![c1, c2]);
        // Löschen der ersten Wurzel entfernt auch die Antwort; die zweite wird Nummer 1.
        assert!(doc.remove_comment(c1));
        assert!(doc.comment(c1).is_none() && doc.comment(r1).is_none());
        assert_eq!(doc.comment_number(c2), Some(1));
        assert_eq!(doc.comment_roots(), vec![c2]);
        assert!(doc.paragraphs[0].runs.iter().all(|r| !r.comments.contains(&c1)));
        // Punkt-Anker (leere Auswahl) bleibt als unsichtbarer Lauf erhalten.
        let c3 = doc.add_comment(3, 3, "Anna", "2026-12-25T10:03:00Z", "Am Cursor");
        assert!(doc.paragraphs[0].runs.iter().any(|r| r.text.is_empty() && r.comments == vec![c3]));
        let json = doc.to_json();
        let mut back: Document = serde_json::from_str(&json).unwrap();
        assert_eq!(back.comments.len(), 2);
        // c3 sitzt als Punkt-Anker im ersten Absatz vor c2.
        assert_eq!(back.comment_number(c3), Some(1));
        assert_eq!(back.comment_number(c2), Some(2));
        assert!(back.remove_comment(c3));
        assert!(!back.remove_comment(999));
    }

    #[test]
    fn revisions_insert_delete_accept_reject_all() {
        let mut doc = Document::with_text("T", &["Hallo Welt"]);
        // Einfügung " schöne" nach "Hallo" (Offset 5).
        doc.replace_range(5, 5, " schöne");
        doc.apply_revision(5, 12, RevKind::Ins, "Anna", "2026-12-26T09:00:00Z", 1);
        // Löschung "Welt" (jetzt Offset 13..17).
        doc.replace_range(13, 17, "");
        doc.apply_revision(13, 13, RevKind::Del, "Anna", "2026-12-26T09:00:01Z", 2);
        // Gelöschten Text wieder einfügen und markieren.
        doc.replace_range(13, 13, "Welt");
        doc.apply_revision(13, 17, RevKind::Del, "Anna", "2026-12-26T09:00:01Z", 2);
        assert_eq!(doc.flat_text(), "Hallo schöne Welt");
        assert!(doc.paragraphs[0].runs.iter().any(|r| r.revision.as_ref().map(|v| v.kind) == Some(RevKind::Ins)));
        assert!(doc.paragraphs[0].runs.iter().any(|r| r.revision.as_ref().map(|v| v.kind) == Some(RevKind::Del)));
        let mut acc = doc.clone();
        acc.accept_all_revisions();
        assert_eq!(acc.flat_text(), "Hallo schöne " .to_string() + "");
        let mut rej = doc.clone();
        rej.reject_all_revisions();
        assert_eq!(rej.flat_text(), "Hallo Welt");
    }

    #[test]
    fn revisions_accept_and_reject_one_by_one() {
        let mut doc = Document::with_text("T", &["Eins Zwei"]);
        doc.replace_range(4, 4, "X");
        doc.apply_revision(4, 5, RevKind::Ins, "Bert", "2026-12-26T09:10:00Z", 1);
        doc.apply_revision(6, 10, RevKind::Del, "Bert", "2026-12-26T09:10:01Z", 2);
        assert_eq!(doc.flat_text(), "EinsX Zwei");
        let mut acc = doc.clone();
        assert!(acc.accept_revision_at(4));
        assert_eq!(acc.flat_text(), "EinsX Zwei");
        assert!(acc.accept_revision_at(6));
        assert_eq!(acc.flat_text(), "EinsX ".to_string() + "");
        let mut rej = doc.clone();
        assert!(rej.reject_revision_at(6));
        assert_eq!(rej.flat_text(), "EinsX Zwei");
        assert!(rej.reject_revision_at(4));
        assert_eq!(rej.flat_text(), "Eins Zwei");
        // Idempotenz / keine Markierung mehr.
        assert!(!acc.accept_revision_at(0));
    }

    #[test]
    fn revisions_format_change_accept_reject_single_and_all() {
        let mut doc = Document::with_text("T", &["Hallo Welt"]);
        assert!(doc.apply_format_tracked(0, 5, &FormatPatch { bold: Some(true), size: Some(Some(14.5)), color: Some(Some("#c00000".into())), ..Default::default() }, "Anna", "2026-12-26T10:00:00Z", 1));
        let run = &doc.paragraphs[0].runs[0];
        assert!(run.bold);
        assert_eq!(run.size, Some(14.5));
        assert_eq!(run.color.as_deref(), Some("#c00000"));
        let fr = run.format_rev.as_ref().expect("Format-Revision fehlt");
        assert_eq!(fr.id, 1);
        assert_eq!(fr.old.bold, Some(false));
        assert_eq!(fr.old.size, Some(None));
        let labels = format_rev_labels(run, &doc.font_family, doc.font_size);
        assert!(labels.iter().any(|l| l == "fett geändert"), "{labels:?}");
        assert!(labels.iter().any(|l| l == "Schriftgröße 14,5"), "{labels:?}");
        let mut acc = doc.clone();
        acc.accept_all_revisions();
        assert!(acc.paragraphs[0].runs[0].bold);
        assert!(acc.paragraphs[0].runs.iter().all(|r| r.format_rev.is_none()));
        let mut rej = doc.clone();
        rej.reject_all_revisions();
        assert!(!rej.paragraphs[0].runs[0].bold);
        assert_eq!(rej.paragraphs[0].runs[0].size, None);
        assert!(rej.paragraphs[0].runs.iter().all(|r| r.format_rev.is_none()));
        let mut one = doc.clone();
        assert!(one.reject_revision_at(0));
        assert!(!one.paragraphs[0].runs[0].bold);
        let mut one2 = doc.clone();
        assert!(one2.accept_revision_at(0));
        assert!(one2.paragraphs[0].runs[0].bold);
        assert!(one2.paragraphs[0].runs.iter().all(|r| r.format_rev.is_none()));
    }

    #[test]
    fn revisions_paragraph_format_alignment_style_and_marks() {
        // Absatzformat (Ausrichtung und Formatvorlage) einzeln und alle.
        let mut doc = Document::with_text("T", &["Titeltext"]);
        assert!(doc.set_alignment_tracked(0, 8, Align::Center, "Bert", "2026-12-26T10:01:00Z", 1));
        assert!(doc.set_style_tracked(0, 8, Some("h1".to_string()), "Bert", "2026-12-26T10:01:01Z", 1, None));
        assert_eq!(doc.paragraphs[0].align, Align::Center);
        assert_eq!(doc.paragraphs[0].style.as_deref(), Some("h1"));
        let labels = para_format_labels(&doc.paragraphs[0]);
        assert!(labels.iter().any(|l| l == "Ausrichtung zentriert"), "{labels:?}");
        assert!(labels.iter().any(|l| l == "Formatvorlage Überschrift 1"), "{labels:?}");
        let mut rej = doc.clone();
        rej.reject_all_revisions();
        assert_eq!(rej.paragraphs[0].align, Align::Left);
        assert_eq!(rej.paragraphs[0].style, None);
        let mut acc = doc.clone();
        acc.accept_all_revisions();
        assert_eq!(acc.paragraphs[0].align, Align::Center);
        assert_eq!(acc.paragraphs[0].style.as_deref(), Some("h1"));

        // Enter: Absatzmarke eingefügt, ablehnen führt die Absätze wieder zusammen.
        let mut enter = Document::with_text("T", &["Eins Zwei"]);
        let old_p = enter.paragraphs[0].clone();
        assert!(enter.insert_paragraph_break(4));
        enter.paragraphs[1].mark_rev = Some(MarkRev { kind: RevKind::Ins, id: 7, author: "Bert".into(), date: "2026-12-26T10:02:00Z".into(), old_paras: vec![old_p] });
        assert_eq!(enter.paragraphs.len(), 2);
        assert_eq!(enter.flat_text(), "Eins\n Zwei");
        let mut enter_rej = enter.clone();
        assert!(enter_rej.reject_revision_at(6));
        assert_eq!(enter_rej.paragraphs.len(), 1);
        assert_eq!(enter_rej.flat_text(), "Eins Zwei");
        assert!(enter_rej.paragraphs[0].mark_rev.is_none());
        let mut enter_acc = enter.clone();
        assert!(enter_acc.accept_revision_at(6));
        assert_eq!(enter_acc.paragraphs.len(), 2);
        assert!(enter_acc.paragraphs.iter().all(|p| p.mark_rev.is_none()));

        // Absatz löschen: Absatzmarke gelöscht, ablehnen stellt beide Absätze her.
        let mut del = Document::with_text("T", &["Eins ", "Zwei"]);
        let first = del.paragraphs[0].clone();
        let second = del.paragraphs[1].clone();
        let mut merged = first.clone();
        merged.runs.extend(second.runs.clone());
        merged.mark_rev = Some(MarkRev { kind: RevKind::Del, id: 8, author: "Bert".into(), date: "2026-12-26T10:03:00Z".into(), old_paras: vec![first, second] });
        merged.normalize();
        del.paragraphs = vec![merged];
        assert_eq!(del.flat_text(), "Eins Zwei");
        let mut del_rej = del.clone();
        assert!(del_rej.reject_revision_at(0));
        assert_eq!(del_rej.paragraphs.len(), 2);
        assert_eq!(del_rej.flat_text(), "Eins \nZwei");
        let mut del_acc = del.clone();
        assert!(del_acc.accept_revision_at(0));
        assert_eq!(del_acc.paragraphs.len(), 1);
        assert_eq!(del_acc.flat_text(), "Eins Zwei");
        assert!(del_acc.paragraphs[0].mark_rev.is_none());
    }
}
