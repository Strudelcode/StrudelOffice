//! Presentation quality checks and rehearsal planning.
//!
//! The checks are pure functions over a lightweight semantic projection. They
//! do not inspect pixels, allocate render textures or mutate slide objects.

use std::collections::{BTreeMap, BTreeSet};

pub const MAX_ISSUES: usize = 20_000;
pub const MAX_TEXT_SAMPLE: usize = 2_000;
pub const DEFAULT_WORDS_PER_MINUTE: u32 = 130;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity { Info, Suggestion, Warning, Error }

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum IssueCode {
    EmptySlide,
    MissingTitle,
    DenseText,
    TinyText,
    MissingAltText,
    LowContrast,
    OffCanvas,
    Overlap,
    DuplicateSlide,
    InconsistentTitle,
    MissingNotes,
    LongSlide,
    ShortSlide,
    UnusedLayout,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QualityIssue {
    pub code: IssueCode,
    pub severity: Severity,
    pub slide_id: u64,
    pub object_id: Option<u64>,
    pub message: String,
    pub recommendation: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TextObject {
    pub id: u64,
    pub text: String,
    pub font_size_pt: f32,
    pub has_alt_text: bool,
    pub bounds: Rect,
    pub foreground: Color,
    pub background: Color,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect { pub x: f32, pub y: f32, pub width: f32, pub height: f32 }

impl Rect {
    pub fn right(self) -> f32 { self.x + self.width }
    pub fn bottom(self) -> f32 { self.y + self.height }
    pub fn area(self) -> f32 { self.width.max(0.0) * self.height.max(0.0) }
    pub fn intersects(self, other: Self) -> bool {
        self.x < other.right() && other.x < self.right() && self.y < other.bottom() && other.y < self.bottom()
    }
    pub fn inside(self, width: f32, height: f32) -> bool {
        self.x >= 0.0 && self.y >= 0.0 && self.right() <= width && self.bottom() <= height
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Color { pub red: u8, pub green: u8, pub blue: u8, pub alpha: u8 }

impl Color {
    pub fn luminance(self) -> f64 {
        fn channel(value: u8) -> f64 {
            let value = value as f64 / 255.0;
            if value <= 0.04045 { value / 12.92 } else { ((value + 0.055) / 1.055).powf(2.4) }
        }
        0.2126 * channel(self.red) + 0.7152 * channel(self.green) + 0.0722 * channel(self.blue)
    }
    pub fn contrast_ratio(self, other: Self) -> f64 {
        let first = self.luminance(); let second = other.luminance();
        (first.max(second) + 0.05) / (first.min(second) + 0.05)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SlideSummary {
    pub id: u64,
    pub title: String,
    pub notes: String,
    pub objects: Vec<TextObject>,
    pub duration_seconds: Option<u32>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DeckSummary {
    pub width: f32,
    pub height: f32,
    pub slides: Vec<SlideSummary>,
}

impl DeckSummary {
    pub fn validate(&self) -> Result<(), QualityError> {
        if !self.width.is_finite() || !self.height.is_finite() || self.width <= 0.0 || self.height <= 0.0 {
            return Err(QualityError::InvalidCanvas);
        }
        if self.slides.len() > 100_000 { return Err(QualityError::ResourceLimit); }
        if self.slides.iter().any(|slide| slide.objects.len() > 100_000) { return Err(QualityError::ResourceLimit); }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QualityError { InvalidCanvas, ResourceLimit, InvalidTiming }

#[derive(Clone, Debug, PartialEq)]
pub struct QualityOptions {
    pub min_body_font_pt: f32,
    pub min_title_font_pt: f32,
    pub min_contrast: f64,
    pub max_words_per_slide: usize,
    pub require_notes: bool,
    pub detect_overlaps: bool,
}

impl Default for QualityOptions {
    fn default() -> Self {
        Self { min_body_font_pt: 18.0, min_title_font_pt: 28.0, min_contrast: 4.5, max_words_per_slide: 80, require_notes: false, detect_overlaps: true }
    }
}

pub fn inspect(deck: &DeckSummary, options: &QualityOptions) -> Result<Vec<QualityIssue>, QualityError> {
    deck.validate()?;
    let mut issues = Vec::new();
    let mut title_frequency = BTreeMap::<String, usize>::new();
    let mut slide_fingerprints = BTreeMap::<String, u64>::new();
    for slide in &deck.slides {
        let title = slide.title.trim().to_lowercase();
        if !title.is_empty() { *title_frequency.entry(title).or_default() += 1; }
        if slide.objects.is_empty() && slide.title.trim().is_empty() {
            push_issue(&mut issues, IssueCode::EmptySlide, Severity::Warning, slide.id, None, "Slide has no visible content", "Add a heading, image, diagram or remove the empty slide.");
        }
        if slide.title.trim().is_empty() {
            push_issue(&mut issues, IssueCode::MissingTitle, Severity::Suggestion, slide.id, None, "Slide has no explicit title", "Add a concise title to improve navigation and comprehension.");
        }
        if options.require_notes && slide.notes.trim().is_empty() {
            push_issue(&mut issues, IssueCode::MissingNotes, Severity::Suggestion, slide.id, None, "Speaker notes are empty", "Add a short speaking cue or mark the slide as self-explanatory.");
        }
        let mut word_count = 0usize;
        let mut fingerprint_parts = Vec::new();
        for object in &slide.objects {
            let words = object.text.split_whitespace().count();
            word_count = word_count.saturating_add(words);
            fingerprint_parts.push(object.text.to_lowercase());
            if !object.has_alt_text && !object.text.trim().is_empty() {
                push_issue(&mut issues, IssueCode::MissingAltText, Severity::Suggestion, slide.id, Some(object.id), "Object has no alternative description", "Provide a concise description for assistive technology.");
            }
            if object.font_size_pt.is_finite() && object.font_size_pt > 0.0 && object.font_size_pt < options.min_body_font_pt {
                push_issue(&mut issues, IssueCode::TinyText, Severity::Warning, slide.id, Some(object.id), "Text may be too small to read at presentation distance", "Increase the font size or split the content across slides.");
            }
            if object.foreground.contrast_ratio(object.background) < options.min_contrast {
                push_issue(&mut issues, IssueCode::LowContrast, Severity::Warning, slide.id, Some(object.id), "Text contrast is below the configured threshold", "Choose a stronger foreground/background contrast pair.");
            }
            if !object.bounds.inside(deck.width, deck.height) {
                push_issue(&mut issues, IssueCode::OffCanvas, Severity::Warning, slide.id, Some(object.id), "Object extends beyond the slide canvas", "Move or resize the object so its full bounds are visible.");
            }
        }
        if word_count > options.max_words_per_slide {
            push_issue(&mut issues, IssueCode::DenseText, Severity::Suggestion, slide.id, None, "Slide contains more text than the configured reading budget", "Convert paragraphs into key points or split the slide.");
        }
        if options.detect_overlaps {
            for left in 0..slide.objects.len() {
                for right in left + 1..slide.objects.len() {
                    let a = &slide.objects[left]; let b = &slide.objects[right];
                    if a.bounds.intersects(b.bounds) && a.bounds.area().min(b.bounds.area()) > 16.0 {
                        push_issue(&mut issues, IssueCode::Overlap, Severity::Info, slide.id, Some(b.id), "Two object bounds overlap", "Check whether the overlap is intentional and does not obscure text.");
                    }
                }
            }
        }
        let fingerprint = fingerprint_parts.join("|");
        if !fingerprint.is_empty() {
            if let Some(previous) = slide_fingerprints.insert(fingerprint, slide.id) {
                push_issue(&mut issues, IssueCode::DuplicateSlide, Severity::Suggestion, slide.id, None, format!("Slide content resembles slide {previous}"), "Check whether the repeated slide is intentional.");
            }
        }
        if let Some(duration) = slide.duration_seconds {
            if duration > 600 { push_issue(&mut issues, IssueCode::LongSlide, Severity::Info, slide.id, None, "Slide is assigned more than ten minutes", "Consider splitting the explanation into smaller sections."); }
            if duration == 0 { push_issue(&mut issues, IssueCode::ShortSlide, Severity::Info, slide.id, None, "Slide has a zero-second timing", "Set a positive duration or use manual advance."); }
        }
    }
    for slide in &deck.slides {
        if !slide.title.trim().is_empty() && title_frequency.get(&slide.title.trim().to_lowercase()).copied().unwrap_or(0) > 1 {
            push_issue(&mut issues, IssueCode::InconsistentTitle, Severity::Info, slide.id, None, "A slide title is repeated", "Use a more descriptive title or verify the repeated section.");
        }
    }
    Ok(issues)
}

fn push_issue(issues: &mut Vec<QualityIssue>, code: IssueCode, severity: Severity, slide_id: u64, object_id: Option<u64>, message: impl Into<String>, recommendation: impl Into<String>) {
    if issues.len() >= MAX_ISSUES { return; }
    issues.push(QualityIssue { code, severity, slide_id, object_id, message: message.into(), recommendation: recommendation.into() });
}

#[derive(Clone, Debug, PartialEq)]
pub struct RehearsalEntry { pub slide_id: u64, pub target_seconds: u32, pub speaker_words: usize }

#[derive(Clone, Debug, PartialEq)]
pub struct RehearsalPlan { pub entries: Vec<RehearsalEntry>, pub total_seconds: u64, pub estimated_minutes: f64 }

pub fn rehearsal_plan(deck: &DeckSummary, words_per_minute: u32, include_notes: bool) -> Result<RehearsalPlan, QualityError> {
    deck.validate()?;
    if words_per_minute == 0 || words_per_minute > 1_000 { return Err(QualityError::InvalidTiming); }
    let mut entries = Vec::with_capacity(deck.slides.len());
    let mut total = 0u64;
    for slide in &deck.slides {
        let words = if include_notes { slide.notes.split_whitespace().count() } else { slide.objects.iter().map(|item| item.text.split_whitespace().count()).sum() };
        let estimate = ((words as u64 * 60) / words_per_minute as u64).max(5) as u32;
        let seconds = slide.duration_seconds.unwrap_or(estimate);
        total = total.saturating_add(seconds as u64);
        entries.push(RehearsalEntry { slide_id: slide.id, target_seconds: seconds, speaker_words: words });
    }
    Ok(RehearsalPlan { entries, total_seconds: total, estimated_minutes: total as f64 / 60.0 })
}

#[derive(Clone, Debug, PartialEq)]
pub struct SlideLayoutPreset { pub name: String, pub title: Rect, pub body: Rect, pub footer: Rect, pub columns: u8 }

pub fn layout_presets(width: f32, height: f32, margin: f32, gap: f32) -> Result<Vec<SlideLayoutPreset>, QualityError> {
    if !width.is_finite() || !height.is_finite() || !margin.is_finite() || !gap.is_finite() || width <= margin*2.0 || height <= margin*2.0 || gap < 0.0 {
        return Err(QualityError::InvalidCanvas);
    }
    let content_width = width - margin*2.0;
    let title_height = height * 0.18;
    let footer_height = height * 0.06;
    let body_y = margin + title_height + gap;
    let body_height = (height - margin - body_y - footer_height - gap).max(1.0);
    let one = Rect { x:margin, y:body_y, width:content_width, height:body_height };
    let column_width = (content_width-gap)/2.0;
    let left = Rect { x:margin, y:body_y, width:column_width, height:body_height };
    let right = Rect { x:margin+column_width+gap, y:body_y, width:column_width, height:body_height };
    let title = Rect { x:margin, y:margin, width:content_width, height:title_height };
    let footer = Rect { x:margin, y:height-margin-footer_height, width:content_width, height:footer_height };
    Ok(vec![
        SlideLayoutPreset{name:"Title and content".into(),title,body:one,footer,columns:1},
        SlideLayoutPreset{name:"Two columns".into(),title,body:left,footer,columns:2},
        SlideLayoutPreset{name:"Comparison".into(),title,body:right,footer,columns:2},
    ])
}

pub fn estimate_reading_time(text: &str, words_per_minute: u32) -> Result<u32, QualityError> {
    if words_per_minute == 0 { return Err(QualityError::InvalidTiming); }
    let words = text.split_whitespace().count() as u64;
    Ok(((words * 60 + words_per_minute as u64 - 1) / words_per_minute as u64).min(u32::MAX as u64) as u32)
}

pub fn unused_layout_ids(used: &[u64], available: &[u64]) -> Vec<u64> {
    let used: BTreeSet<u64> = used.iter().copied().collect();
    available.iter().copied().filter(|id| !used.contains(id)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn deck() -> DeckSummary {
        DeckSummary { width:1280.0,height:720.0,slides:vec![SlideSummary{id:1,title:"Overview".into(),notes:"Explain the plan".into(),objects:vec![TextObject{id:1,text:"Small body copy".into(),font_size_pt:12.0,has_alt_text:false,bounds:Rect{x:1200.0,y:690.0,width:100.0,height:50.0},foreground:Color{red:120,green:120,blue:120,alpha:255},background:Color{red:255,green:255,blue:255,alpha:255}}],duration_seconds:None}]}
    }
    #[test] fn contrast_ratio_is_symmetric() {
        let black=Color{red:0,green:0,blue:0,alpha:255}; let white=Color{red:255,green:255,blue:255,alpha:255};
        assert!((black.contrast_ratio(white)-white.contrast_ratio(black)).abs()<0.001);
        assert!(black.contrast_ratio(white)>20.0);
    }
    #[test] fn inspection_reports_accessibility_and_geometry() {
        let issues=inspect(&deck(),&QualityOptions::default()).unwrap();
        assert!(issues.iter().any(|issue|issue.code==IssueCode::TinyText));
        assert!(issues.iter().any(|issue|issue.code==IssueCode::MissingAltText));
        assert!(issues.iter().any(|issue|issue.code==IssueCode::OffCanvas));
    }
    #[test] fn rehearsal_uses_notes_and_explicit_duration() {
        let mut value=deck(); value.slides[0].duration_seconds=Some(90);
        let plan=rehearsal_plan(&value,130,true).unwrap();
        assert_eq!(plan.total_seconds,90);
        assert_eq!(plan.entries[0].speaker_words,3);
    }
    #[test] fn layout_presets_stay_inside_canvas() {
        for preset in layout_presets(1280.0,720.0,40.0,20.0).unwrap() {
            assert!(preset.title.inside(1280.0,720.0));
            assert!(preset.body.inside(1280.0,720.0));
            assert!(preset.footer.inside(1280.0,720.0));
        }
    }
    #[test] fn reading_time_rounds_up() { assert_eq!(estimate_reading_time("one two three", 120).unwrap(),2); }
    #[test] fn unused_layouts_are_deterministic() { assert_eq!(unused_layout_ids(&[2,2],&[1,2,3]),vec![1,3]); }
}
