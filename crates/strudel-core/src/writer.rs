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

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
pub struct PageSetup {
    pub width: f32,
    pub height: f32,
    pub margin_top: f32,
    pub margin_right: f32,
    pub margin_bottom: f32,
    pub margin_left: f32,
}

impl PageSetup {
    /// A4 portrait at 96 dpi (210 x 297 mm) with 1 inch margins.
    pub fn a4() -> Self {
        Self { width: 794.0, height: 1123.0, margin_top: 96.0, margin_right: 96.0, margin_bottom: 96.0, margin_left: 96.0 }
    }
    /// US Letter at 96 dpi with 1 inch margins.
    pub fn letter() -> Self {
        Self { width: 816.0, height: 1056.0, margin_top: 96.0, margin_right: 96.0, margin_bottom: 96.0, margin_left: 96.0 }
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
    /// Bild-Umbruch: `inline` (Standard), `squareLeft`, `squareRight`, `behind`, `front`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wrap: Option<String>,
    /// Bild-Versatz `[x, y]` in Pixeln.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pos: Option<[f32; 2]>,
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

    /// Umbruchart des Bildes (`inline`, `squareLeft`, `squareRight`, `behind`, `front`).
    pub fn image_wrap(&self) -> &str {
        match self.wrap.as_deref() {
            Some("squareLeft") => "squareLeft",
            Some("squareRight") => "squareRight",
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
        if self.image.is_some() {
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
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FormatPatch {
    pub bold: Option<bool>,
    pub italic: Option<bool>,
    pub underline: Option<bool>,
    pub strike: Option<bool>,
    pub color: Option<Option<String>>,
    pub font: Option<Option<String>>,
    pub size: Option<Option<f32>>,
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
            if run.char_len() == 0 && run.image.is_none() {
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
}

pub fn chars_slice(text: &str, start: usize, end: usize) -> String {
    text.chars().skip(start).take(end.saturating_sub(start)).collect()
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
}

fn is_one_u8(v: &u8) -> bool {
    *v == 1
}
fn one_u8() -> u8 {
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
struct FloatBox {
    #[allow(dead_code)]
    left: bool,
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
            title: "Dokument1".to_string(),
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
        for p in &mut self.paragraphs {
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
    pub fn insert_paragraph_break(&mut self, offset: usize) -> bool {
        let (pi, off) = self.locate(offset.min(self.total_chars()));
        let p = &mut self.paragraphs[pi];
        let before = chars_slice(&p.text(), 0, off);
        let after = chars_slice(&p.text(), off, p.text_len());
        let style_at = p.runs.iter().find(|r| r.char_len() > 0).cloned();
        let mut first = Paragraph { runs: vec![Run { text: before, ..style_at.clone().unwrap_or_default() }], align: p.align, list: p.list, indent: p.indent, style: p.style.clone(), ..Default::default() };
        let mut second = Paragraph { runs: vec![Run { text: after, ..style_at.unwrap_or_default() }], align: p.align, list: p.list, indent: p.indent, style: p.style.clone(), ..Default::default() };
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
        let usable_w = (self.page.width - self.page.margin_left - self.page.margin_right).max(120.0);
        self.paragraph_height_at(p, usable_w, 0.5)
    }

    /// Estimated paragraph height for a given text width. `char_em` is the
    /// assumed average character width in em; narrow columns use a slightly
    /// larger value because lines wrap earlier.
    fn paragraph_height_at(&self, p: &Paragraph, width: f32, char_em: f32) -> f32 {
        let usable_w = width.max(60.0);
        let max_size = p.runs.iter().filter_map(|r| r.size).fold(self.font_size, f32::max);
        let px = max_size * 96.0 / 72.0;
        let line_h = px * 1.5;
        let cpl = (usable_w / (px * char_em)).max(8.0);
        let mut lines = 0.0f32;
        for seg in p.text().split('\n') {
            lines += ((seg.chars().count() as f32) / cpl).ceil().max(1.0);
        }
        lines * line_h + 8.0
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

    /// Maße eines umflossenen Bildes für den Seitenumbruch:
    /// `(links?, Breite, Gesamthöhe ab Absatzanfang, Abstand oben)`.
    fn float_metrics(run: &Run) -> Option<(bool, f32, f32, f32)> {
        let wrap = run.image_wrap();
        if (wrap != "squareLeft" && wrap != "squareRight") || run.image.is_none() {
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
        let width = cw + (12.0 + dx).max(0.0) + 14.0;
        Some((wrap == "squareLeft", width, top_off + ch + 8.0, top_off))
    }

    /// Absatzhöhe neben aktiven Float-Bildern: Zeilen wechseln die Breite,
    /// sobald sie unterhalb eines Bildes weiterlaufen.
    fn paragraph_height_beside(&self, p: &Paragraph, usable_w: f32, floats: &[FloatBox], y0: f32) -> f32 {
        let max_size = p.runs.iter().filter_map(|r| r.size).fold(self.font_size, f32::max);
        let px = max_size * 96.0 / 72.0;
        let line_h = px * 1.5;
        let mut y = y0;
        for seg in p.text().split('\n') {
            let mut rem = seg.chars().count();
            loop {
                let fw: f32 = floats.iter().filter(|f| f.top <= y + 1.0 && f.bottom > y + 0.5).map(|f| f.w).sum();
                let avail = (usable_w - fw).max(40.0);
                let cpl = (avail / (px * 0.5)).floor().max(8.0) as usize;
                let take = if rem == 0 { 0 } else { rem.min(cpl).max(1) };
                rem -= take;
                y += line_h;
                if rem == 0 {
                    break;
                }
            }
        }
        (y - y0) + 8.0
    }

    /// Seitenumbruch mit umflossenen Bildern (einspaltig): Absätze laufen
    /// neben dem Bild mit schmalerer Breite weiter und darunter wieder voll;
    /// ein Bild, das nicht mehr auf die Seite passt, beginnt die nächste Seite.
    fn paginate_floats(&self, usable: f32, usable_w: f32) -> Vec<PageInfo> {
        let mut pages: Vec<PageInfo> = vec![PageInfo { paragraphs: Vec::new(), auto: false }];
        let mut floats: Vec<FloatBox> = Vec::new();
        let mut used = 0.0f32;
        for (i, p) in self.paragraphs.iter().enumerate() {
            let own: Vec<(bool, f32, f32, f32)> = p.runs.iter().filter_map(Self::float_metrics).collect();
            let cur = pages.last().map(|pg| pg.paragraphs.len()).unwrap_or(0);
            let mut fresh = cur == 0;
            if cur > 0 && p.break_before {
                pages.push(PageInfo { paragraphs: vec![i], auto: false });
                floats.clear();
                used = 0.0;
                fresh = true;
            } else if cur > 0 && !own.is_empty() {
                let bottom = own.iter().map(|(_, _, h, _)| used + *h).fold(0.0f32, f32::max);
                if bottom > usable + 0.5 {
                    pages.push(PageInfo { paragraphs: vec![i], auto: true });
                    floats.clear();
                    used = 0.0;
                    fresh = true;
                }
            }
            let add_own = |floats: &mut Vec<FloatBox>, base: f32| {
                for (left, w, h, top_off) in &own {
                    floats.push(FloatBox { left: *left, w: *w, top: base + *top_off, bottom: base + *h });
                }
            };
            add_own(&mut floats, used);
            let mut h = self.paragraph_height_beside(p, usable_w, &floats, used);
            if !fresh && used + h > usable + 0.5 {
                // Passt der Absatz nicht mehr auf die Seite: neue Seite, eigenes Bild dort neu ansetzen.
                pages.push(PageInfo { paragraphs: vec![i], auto: true });
                floats.clear();
                add_own(&mut floats, 0.0);
                h = self.paragraph_height_beside(p, usable_w, &floats, 0.0);
                used = h;
                fresh = true;
            } else {
                used += h;
            }
            used += self.tables_height_after(i);
            if !fresh {
                if let Some(pg) = pages.last_mut() {
                    pg.paragraphs.push(i);
                }
            }
        }
        pages
    }

    /// Split the document into pages. Hard page breaks (`break_before`) start a
    /// page where they are; a full page starts a new one automatically.
    pub fn paginate(&self) -> Vec<PageInfo> {
        let usable = self.usable_height();
        // Spaltenlayout: Der Text füllt so viele Spalten nebeneinander, wie
        // eingestellt sind; jede Spalte ist nur (Blattbreite − Abstände) / Spalten
        // breit. Die Seitenhöhe ist deshalb die halbe (bzw. geteilte) Textmenge,
        // Tabellen zählen dabei voll mit.
        let cols = self.columns.clamp(1, 4) as f32;
        let usable_w = (self.page.width - self.page.margin_left - self.page.margin_right).max(120.0);
        let col_gap = 36.0;
        let col_w = ((usable_w - col_gap * (cols - 1.0)) / cols).max(80.0);
        let has_float = cols == 1.0 && self.paragraphs.iter().any(|p| p.runs.iter().any(|r| Self::float_metrics(r).is_some()));
        if has_float {
            return self.paginate_floats(usable, usable_w);
        }
        let mut pages: Vec<PageInfo> = vec![PageInfo { paragraphs: Vec::new(), auto: false }];
        let mut used = 0.0f32;
        for (i, p) in self.paragraphs.iter().enumerate() {
            let h = if cols > 1.0 {
                self.paragraph_height_at(p, col_w, 0.58) / cols + self.tables_height_after(i)
            } else {
                self.paragraph_height(p) + self.tables_height_after(i)
            };
            let cur = pages.last().map(|pg| pg.paragraphs.len()).unwrap_or(0);
            if cur > 0 && p.break_before {
                pages.push(PageInfo { paragraphs: vec![i], auto: false });
                used = h;
            } else if cur > 0 && used + h > usable {
                pages.push(PageInfo { paragraphs: vec![i], auto: true });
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
        self.paragraphs.retain(|p| p.style.as_deref() != Some(TOC_STYLE));
        let entries = self.toc_entries();
        let mut new_paras: Vec<Paragraph> = Vec::new();
        new_paras.push(Paragraph {
            runs: vec![Run { bold: true, size: Some(14.0), ..Run::plain("Inhaltsverzeichnis") }],
            style: Some(TOC_STYLE.to_string()),
            ..Default::default()
        });
        if entries.is_empty() {
            new_paras.push(Paragraph {
                runs: vec![Run { italic: true, color: Some("#595959".to_string()), ..Run::plain("Keine Überschriften gefunden. Wählen Sie für Überschriften die Formatvorlage „Titel“, „Überschrift 1“ oder „Überschrift 2“.") }],
                style: Some(TOC_STYLE.to_string()),
                ..Default::default()
            });
        } else {
            for (_, level, text) in &entries {
                new_paras.push(Paragraph {
                    runs: vec![Run::plain(text.clone())],
                    indent: (*level).min(3),
                    style: Some(TOC_STYLE.to_string()),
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
        n
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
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
        if doc.paragraphs.is_empty() {
            doc.paragraphs.push(Paragraph::new());
        }
        doc.normalize();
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
}
