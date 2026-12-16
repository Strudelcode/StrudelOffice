//! Deterministic, editable slide layout presets.
//!
//! Layouts create ordinary slide objects rather than a special rendering layer,
//! so every generated element remains selectable and editable by the user.
use crate::presentation::{PresentationError, Rect, Size, Slide, SlideObject};

pub const MAX_LAYOUT_TEXT_BYTES: usize = 64 * 1024;
pub const MAX_LAYOUT_OBJECTS: usize = 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LayoutPreset {
    Title, TitleAndBody, TwoColumns, ThreeCards, Quote, SectionDivider,
    ImageLeft, ImageRight, Closing,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LayoutContent {
    pub title: String,
    pub subtitle: String,
    pub body: String,
    pub secondary: String,
    pub tertiary: String,
    pub quote: String,
    pub attribution: String,
    pub footer: String,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LayoutSlot { pub bounds: Rect, pub role: SlotRole, pub font_size: f32, pub bold: bool }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlotRole { Title, Subtitle, Body, Secondary, Tertiary, Quote, Attribution, Footer, Accent }
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LayoutError { InvalidPageSize, ContentTooLarge, SlideNotEmpty, ResourceLimit, InvalidText }
impl std::fmt::Display for LayoutError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::InvalidPageSize => "slide page size is invalid",
            Self::ContentTooLarge => "layout content exceeds its size limit",
            Self::SlideNotEmpty => "a layout can only be applied to an empty slide",
            Self::ResourceLimit => "layout would exceed the slide object limit",
            Self::InvalidText => "layout text contains unsupported control characters",
        })
    }
}
impl std::error::Error for LayoutError {}

fn validate(page: Size, content: &LayoutContent) -> Result<(), LayoutError> {
    if !page.width.is_finite() || !page.height.is_finite()
        || page.width < 160.0 || page.height < 90.0
        || page.width > 20_000.0 || page.height > 20_000.0 {
        return Err(LayoutError::InvalidPageSize);
    }
    let bytes = [&content.title, &content.subtitle, &content.body, &content.secondary,
        &content.tertiary, &content.quote, &content.attribution, &content.footer]
        .iter().map(|value| value.len()).sum::<usize>();
    if bytes > MAX_LAYOUT_TEXT_BYTES { return Err(LayoutError::ContentTooLarge); }
    if [&content.title, &content.subtitle, &content.body, &content.secondary,
        &content.tertiary, &content.quote, &content.attribution, &content.footer]
        .iter().any(|value| value.chars().any(|ch| ch == '\0')) {
        return Err(LayoutError::InvalidText);
    }
    Ok(())
}

pub fn slots(preset: LayoutPreset, page: Size) -> Result<Vec<LayoutSlot>, LayoutError> {
    validate(page, &LayoutContent::default())?;
    let w = page.width;
    let h = page.height;
    let margin = w.min(h) * 0.075;
    let gap = margin * 0.55;
    let content_top = margin + h * 0.16;
    let body_bottom = h - margin * 1.65;
    let title = |bounds| LayoutSlot { bounds, role: SlotRole::Title, font_size: (h * 0.075).clamp(28.0, 72.0), bold: true };
    let subtitle = |bounds| LayoutSlot { bounds, role: SlotRole::Subtitle, font_size: (h * 0.038).clamp(16.0, 32.0), bold: false };
    let body = |bounds, role| LayoutSlot { bounds, role, font_size: (h * 0.031).clamp(15.0, 26.0), bold: false };
    let footer = LayoutSlot { bounds: Rect { x: margin, y: h - margin * 0.85, width: w - margin * 2.0, height: margin * 0.45 }, role: SlotRole::Footer, font_size: 12.0, bold: false };
    let slots = match preset {
        LayoutPreset::Title => vec![
            title(Rect { x: margin, y: h * 0.31, width: w - margin * 2.0, height: h * 0.18 }),
            subtitle(Rect { x: margin, y: h * 0.52, width: w - margin * 2.0, height: h * 0.10 }),
            footer,
        ],
        LayoutPreset::TitleAndBody => vec![
            title(Rect { x: margin, y: margin * 0.85, width: w - margin * 2.0, height: h * 0.13 }),
            subtitle(Rect { x: margin, y: margin + h * 0.12, width: w - margin * 2.0, height: h * 0.07 }),
            body(Rect { x: margin, y: content_top, width: w - margin * 2.0, height: body_bottom - content_top }, SlotRole::Body),
            footer,
        ],
        LayoutPreset::TwoColumns | LayoutPreset::ImageLeft | LayoutPreset::ImageRight => {
            let column = (w - margin * 2.0 - gap) / 2.0;
            let left = margin;
            let right = margin + column + gap;
            let body_x = if preset == LayoutPreset::ImageRight { left } else { right };
            let media_x = if preset == LayoutPreset::ImageRight { right } else { left };
            vec![
                title(Rect { x: margin, y: margin * 0.85, width: w - margin * 2.0, height: h * 0.13 }),
                body(Rect { x: body_x, y: content_top, width: column, height: body_bottom - content_top }, SlotRole::Body),
                LayoutSlot { bounds: Rect { x: media_x, y: content_top, width: column, height: body_bottom - content_top }, role: SlotRole::Secondary, font_size: 18.0, bold: false },
                footer,
            ]
        },
        LayoutPreset::ThreeCards => {
            let column = (w - margin * 2.0 - gap * 2.0) / 3.0;
            vec![
                title(Rect { x: margin, y: margin * 0.85, width: w - margin * 2.0, height: h * 0.13 }),
                body(Rect { x: margin, y: content_top, width: column, height: body_bottom - content_top }, SlotRole::Body),
                body(Rect { x: margin + column + gap, y: content_top, width: column, height: body_bottom - content_top }, SlotRole::Secondary),
                body(Rect { x: margin + (column + gap) * 2.0, y: content_top, width: column, height: body_bottom - content_top }, SlotRole::Tertiary),
                footer,
            ]
        },
        LayoutPreset::Quote => vec![
            LayoutSlot { bounds: Rect { x: margin * 1.5, y: h * 0.22, width: w - margin * 3.0, height: h * 0.43 }, role: SlotRole::Quote, font_size: (h * 0.055).clamp(24.0, 52.0), bold: false },
            subtitle(Rect { x: margin * 1.5, y: h * 0.70, width: w - margin * 3.0, height: h * 0.09 }),
            footer,
        ],
        LayoutPreset::SectionDivider => vec![
            LayoutSlot { bounds: Rect { x: margin, y: h * 0.37, width: w - margin * 2.0, height: h * 0.18 }, role: SlotRole::Title, font_size: (h * 0.085).clamp(32.0, 80.0), bold: true },
            subtitle(Rect { x: margin, y: h * 0.57, width: w - margin * 2.0, height: h * 0.09 }),
            footer,
        ],
        LayoutPreset::Closing => vec![
            title(Rect { x: margin, y: h * 0.34, width: w - margin * 2.0, height: h * 0.16 }),
            subtitle(Rect { x: margin, y: h * 0.54, width: w - margin * 2.0, height: h * 0.09 }),
            footer,
        ],
    };
    if slots.len() > MAX_LAYOUT_OBJECTS { return Err(LayoutError::ResourceLimit); }
    for slot in &slots {
        let b = slot.bounds;
        if ![b.x, b.y, b.width, b.height, slot.font_size].iter().all(|v| v.is_finite())
            || b.x < 0.0 || b.y < 0.0 || b.width <= 0.0 || b.height <= 0.0
            || b.x + b.width > w + 0.1 || b.y + b.height > h + 0.1 {
            return Err(LayoutError::InvalidPageSize);
        }
    }
    Ok(slots)
}

fn text_for(role: SlotRole, content: &LayoutContent) -> &str {
    match role {
        SlotRole::Title => &content.title,
        SlotRole::Subtitle => &content.subtitle,
        SlotRole::Body => &content.body,
        SlotRole::Secondary => &content.secondary,
        SlotRole::Tertiary => &content.tertiary,
        SlotRole::Quote => &content.quote,
        SlotRole::Attribution => &content.attribution,
        SlotRole::Footer => &content.footer,
        SlotRole::Accent => "",
    }
}

/// Apply a preset as normal text objects; no custom renderer or locked layout
/// metadata is required. Existing slide content is never silently overwritten.
pub fn apply(slide: &mut Slide, page: Size, preset: LayoutPreset, content: &LayoutContent) -> Result<usize, LayoutError> {
    validate(page, content)?;
    if !slide.objects.is_empty() { return Err(LayoutError::SlideNotEmpty); }
    let layout = slots(preset, page)?;
    if layout.len() > MAX_LAYOUT_OBJECTS { return Err(LayoutError::ResourceLimit); }
    let mut created = 0usize;
    for slot in layout {
        let text = text_for(slot.role, content);
        if text.is_empty() { continue; }
        let object = SlideObject::TextBox {
            text: text.to_owned(),
            font_size: slot.font_size,
            bold: slot.bold,
            italic: slot.role == SlotRole::Quote,
        };
        slide.add_object(slot.bounds, object).map_err(|error| match error {
            PresentationError::ResourceLimit => LayoutError::ResourceLimit,
            _ => LayoutError::InvalidPageSize,
        })?;
        created += 1;
    }
    Ok(created)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn page() -> Size { Size { width: 1280.0, height: 720.0 } }
    #[test] fn every_preset_produces_finite_in_bounds_slots() {
        for preset in [LayoutPreset::Title, LayoutPreset::TitleAndBody, LayoutPreset::TwoColumns,
            LayoutPreset::ThreeCards, LayoutPreset::Quote, LayoutPreset::SectionDivider,
            LayoutPreset::ImageLeft, LayoutPreset::ImageRight, LayoutPreset::Closing] {
            for slot in slots(preset, page()).unwrap() {
                assert!(slot.bounds.x >= 0.0 && slot.bounds.y >= 0.0);
                assert!(slot.bounds.x + slot.bounds.width <= 1280.1);
                assert!(slot.bounds.y + slot.bounds.height <= 720.1);
            }
        }
    }
    #[test] fn three_column_layout_has_equal_width_slots() {
        let result = slots(LayoutPreset::ThreeCards, page()).unwrap();
        let widths: Vec<_> = result.iter().filter(|slot| matches!(slot.role, SlotRole::Body | SlotRole::Secondary | SlotRole::Tertiary)).map(|slot| slot.bounds.width).collect();
        assert_eq!(widths.len(), 3);
        assert!(widths.iter().all(|width| (*width - widths[0]).abs() < 0.001));
    }
    #[test] fn applying_layout_creates_editable_text_objects() {
        let mut slide = Slide::blank(1);
        let content = LayoutContent { title: "Quarterly review".into(), subtitle: "Results".into(), body: "Revenue grew.".into(), ..Default::default() };
        assert_eq!(apply(&mut slide, page(), LayoutPreset::TitleAndBody, &content).unwrap(), 3);
        assert_eq!(slide.objects.len(), 3);
        assert!(matches!(&slide.objects[0].object, SlideObject::TextBox { .. }));
    }
    #[test] fn existing_content_is_never_overwritten() {
        let mut slide = Slide::blank(1);
        slide.add_object(Rect { x: 1.0, y: 1.0, width: 20.0, height: 20.0 }, SlideObject::TextBox { text: "keep".into(), font_size: 12.0, bold: false, italic: false }).unwrap();
        assert_eq!(apply(&mut slide, page(), LayoutPreset::Title, &LayoutContent::default()), Err(LayoutError::SlideNotEmpty));
        assert_eq!(slide.objects.len(), 1);
    }
    #[test] fn invalid_sizes_and_unbounded_content_are_rejected() {
        assert_eq!(slots(LayoutPreset::Title, Size { width: f32::NAN, height: 720.0 }), Err(LayoutError::InvalidPageSize));
        let content = LayoutContent { title: "x".repeat(MAX_LAYOUT_TEXT_BYTES + 1), ..Default::default() };
        assert_eq!(apply(&mut Slide::blank(1), page(), LayoutPreset::Title, &content), Err(LayoutError::ContentTooLarge));
    }
    #[test] fn empty_placeholders_do_not_create_empty_objects() {
        let mut slide = Slide::blank(1);
        let content = LayoutContent { title: "Title".into(), ..Default::default() };
        let count = apply(&mut slide, page(), LayoutPreset::Title, &content).unwrap();
        assert_eq!(count, 1);
        assert_eq!(slide.objects.len(), 1);
    }
}
