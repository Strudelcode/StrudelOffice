//! Versioned presentation model, independent from the UI renderer.
use serde::{Deserialize, Serialize};

use std::path::Path;


pub const PRESENTATION_FORMAT_VERSION: u32 = 1;

pub const MAX_PRESENTATION_BYTES: usize = 50 * 1024 * 1024;

pub const MAX_SLIDES: usize = 1_000;

pub const MAX_OBJECTS_PER_SLIDE: usize = 10_000;

pub const MAX_OBJECT_TEXT_BYTES: usize = 1 * 1024 * 1024;

pub const MAX_TOTAL_PRESENTATION_TEXT_BYTES: usize = 16 * 1024 * 1024;

pub const MAX_SLIDE_TEXT_BYTES: usize = 4 * 1024 * 1024;


#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Size { pub width: f32, pub height: f32 }

impl Default for Size {
    fn default() -> Self { Self { width: 1280.0, height: 720.0 } }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Rect { pub x: f32, pub y: f32, pub width: f32, pub height: f32 }

impl Rect {
    pub fn validate(self) -> Result<(), PresentationError> {
        if [self.x, self.y, self.width, self.height].iter().any(|value| !value.is_finite())
            || self.width <= 0.0 || self.height <= 0.0
            || self.width > 100_000.0 || self.height > 100_000.0
            || self.x.abs() > 1_000_000.0 || self.y.abs() > 1_000_000.0 {
            return Err(PresentationError::InvalidGeometry);

        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectAlignment { Left, HorizontalCenter, Right, Top, VerticalCenter, Bottom }

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum SlideObject {
    TextBox { text: String, font_size: f32, bold: bool, italic: bool },
    Rectangle { fill: String, outline: String, outline_width: f32 },
    Ellipse { fill: String, outline: String, outline_width: f32 },
    Image { source: String, alt_text: String },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PositionedObject {
    pub id: u64,
    pub bounds: Rect,
    pub object: SlideObject,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Slide {
    pub id: u64,
    pub title: String,
    pub notes: String,
    pub background: String,
    pub objects: Vec<PositionedObject>,
}

impl Slide {
    pub fn text_bytes(&self) -> usize { slide_text_bytes(self) }

    pub fn blank(id: u64) -> Self {
        Self { id, title: format!("Slide {id}"), notes: String::new(), background: "#FFFFFF".into(), objects: Vec::new() }
    }

    pub fn add_object(&mut self, bounds: Rect, object: SlideObject) -> Result<u64, PresentationError> {
        bounds.validate()?;

        if self.objects.len() >= MAX_OBJECTS_PER_SLIDE {
            return Err(PresentationError::ResourceLimit);

        }
        validate_object(&object)?;

        if slide_text_bytes(self).saturating_add(object_text_bytes(&object)) > MAX_SLIDE_TEXT_BYTES {
            return Err(PresentationError::ResourceLimit);

        }
        let id = self.objects.iter().map(|item| item.id).max().unwrap_or(0)
            .checked_add(1).ok_or(PresentationError::ResourceLimit)?;

        self.objects.push(PositionedObject { id, bounds, object });

        Ok(id)
    }

    pub fn remove_object(&mut self, id: u64) -> bool {
        let old_len = self.objects.len();

        self.objects.retain(|object| object.id != id);

        old_len != self.objects.len()
    }

    pub fn move_object(&mut self, id: u64, bounds: Rect) -> Result<(), PresentationError> {
        bounds.validate()?;

        let object = self.objects.iter_mut().find(|object| object.id == id).ok_or(PresentationError::ObjectNotFound)?;

        object.bounds = bounds;

        Ok(())
    }

    pub fn send_to_back(&mut self, id: u64) -> Result<(), PresentationError> {
        let index = self.objects.iter().position(|object| object.id == id).ok_or(PresentationError::ObjectNotFound)?;

        let object = self.objects.remove(index);

        self.objects.insert(0, object);

        Ok(())
    }

    pub fn bring_to_front(&mut self, id: u64) -> Result<(), PresentationError> {
        let index = self.objects.iter().position(|object| object.id == id).ok_or(PresentationError::ObjectNotFound)?;

        let object = self.objects.remove(index);

        self.objects.push(object);

        Ok(())
    }
    
    pub fn duplicate_object(&mut self, id: u64) -> Result<u64, PresentationError> {
        if self.objects.len() >= MAX_OBJECTS_PER_SLIDE {
            return Err(PresentationError::ResourceLimit);

        }
        let mut duplicate=self.objects.iter().find(|object|object.id==id).cloned().ok_or(PresentationError::ObjectNotFound)?;

        duplicate.id=self.objects.iter().map(|object|object.id).max().unwrap_or(0)
            .checked_add(1).ok_or(PresentationError::ResourceLimit)?;

        duplicate.bounds.x+=24.0;
 duplicate.bounds.y+=24.0;
 duplicate.bounds.validate()?;

        if slide_text_bytes(self).saturating_add(object_text_bytes(&duplicate.object)) > MAX_SLIDE_TEXT_BYTES {
            return Err(PresentationError::ResourceLimit);

        }
        let new_id=duplicate.id;
 self.objects.push(duplicate);
 Ok(new_id)
    }

    pub fn align_objects(&mut self, ids: &[u64], alignment: ObjectAlignment) -> Result<(), PresentationError> {
        let mut indices=Vec::new();

        for id in ids {
            let index=self.objects.iter().position(|object|object.id==*id).ok_or(PresentationError::ObjectNotFound)?;

            if !indices.contains(&index) { indices.push(index);
 }
        }
        if indices.len()<2 { return Err(PresentationError::InvalidSelection);
 }
        let left=indices.iter().map(|i|self.objects[*i].bounds.x).fold(f32::INFINITY,f32::min);

        let right=indices.iter().map(|i|self.objects[*i].bounds.x+self.objects[*i].bounds.width).fold(f32::NEG_INFINITY,f32::max);

        let top=indices.iter().map(|i|self.objects[*i].bounds.y).fold(f32::INFINITY,f32::min);

        let bottom=indices.iter().map(|i|self.objects[*i].bounds.y+self.objects[*i].bounds.height).fold(f32::NEG_INFINITY,f32::max);

        for index in indices {
            let bounds=&mut self.objects[index].bounds;

            match alignment {
                ObjectAlignment::Left=>bounds.x=left, ObjectAlignment::HorizontalCenter=>bounds.x=(left+right-bounds.width)/2.0,
                ObjectAlignment::Right=>bounds.x=right-bounds.width, ObjectAlignment::Top=>bounds.y=top,
                ObjectAlignment::VerticalCenter=>bounds.y=(top+bottom-bounds.height)/2.0, ObjectAlignment::Bottom=>bounds.y=bottom-bounds.height,
            }
        }
        Ok(())
    }

    /// Aligns selected object origins to a finite, bounded grid spacing.
    pub fn snap_objects_to_grid(&mut self, ids: &[u64], spacing: f32) -> Result<usize, PresentationError> {
        if !spacing.is_finite() || !(1.0..=256.0).contains(&spacing) {
            return Err(PresentationError::InvalidSelection);

        }
        let mut indices = Vec::new();

        for id in ids {
            let index = self.objects.iter().position(|object| object.id == *id)
                .ok_or(PresentationError::ObjectNotFound)?;

            if !indices.contains(&index) { indices.push(index);
 }
        }
        if indices.is_empty() { return Err(PresentationError::InvalidSelection);
 }
        let mut changed = 0usize;

        for index in indices {
            let bounds = &mut self.objects[index].bounds;

            let x = (bounds.x / spacing).round() * spacing;

            let y = (bounds.y / spacing).round() * spacing;

            if x != bounds.x || y != bounds.y {
                bounds.x = x;

                bounds.y = y;

                changed += 1;

            }
        }
        Ok(changed)
    }

    pub fn distribute_objects(&mut self, ids: &[u64], horizontal: bool) -> Result<(), PresentationError> {
        let mut indices=Vec::new();

        for id in ids {
            let index=self.objects.iter().position(|object|object.id==*id).ok_or(PresentationError::ObjectNotFound)?;

            if !indices.contains(&index) { indices.push(index);
 }
        }
        if indices.len()<3 { return Err(PresentationError::InvalidSelection);
 }
        indices.sort_by(|a,b| if horizontal {self.objects[*a].bounds.x.total_cmp(&self.objects[*b].bounds.x)} else {self.objects[*a].bounds.y.total_cmp(&self.objects[*b].bounds.y)});

        let first=self.objects[indices[0]].bounds;
 let last=self.objects[*indices.last().unwrap()].bounds;

        let span=if horizontal {last.x+last.width-first.x} else {last.y+last.height-first.y};

        let total:f32=indices.iter().map(|i|if horizontal {self.objects[*i].bounds.width}else{self.objects[*i].bounds.height}).sum();

        let gap=(span-total)/(indices.len()-1) as f32;

        if !gap.is_finite() || gap<0.0 {return Err(PresentationError::InvalidSelection);
}
        let mut cursor=if horizontal {first.x}else{first.y};

        for index in indices { let bounds=&mut self.objects[index].bounds;
 if horizontal {bounds.x=cursor;
cursor+=bounds.width+gap;
} else {bounds.y=cursor;
cursor+=bounds.height+gap;
} }
        Ok(())
    }

}


fn object_text_bytes(object: &SlideObject) -> usize {
    match object {
        SlideObject::TextBox { text, .. } => text.len(),
        SlideObject::Rectangle { fill, outline, .. } | SlideObject::Ellipse { fill, outline, .. } => fill.len().saturating_add(outline.len()),
        SlideObject::Image { source, alt_text } => source.len().saturating_add(alt_text.len()),
    }
}

fn slide_text_bytes(slide: &Slide) -> usize {
    slide.title.len().saturating_add(slide.notes.len()).saturating_add(slide.background.len())
        .saturating_add(slide.objects.iter().map(|item| object_text_bytes(&item.object)).sum::<usize>())
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Presentation {
    pub format_version: u32,
    pub title: String,
    pub page_size: Size,
    pub slides: Vec<Slide>,
    pub active_slide: usize,
    next_slide_id: u64,
}

impl Default for Presentation {
    fn default() -> Self {
        Self {
            format_version: PRESENTATION_FORMAT_VERSION,
            title: "Untitled presentation".into(),
            page_size: Size::default(),
            slides: vec![Slide::blank(1)],
            active_slide: 0,
            next_slide_id: 2,
        }
    }
}

impl Presentation {
    /// Estimates retained heap bytes for slide, object and owned string data.
    /// Image source files are references only;
 decoded image memory is not included.
    pub fn estimated_heap_bytes(&self) -> usize {
        let mut bytes = std::mem::size_of::<Self>()
            .saturating_add(self.title.capacity())
            .saturating_add(self.slides.capacity().saturating_mul(std::mem::size_of::<Slide>()));

        for slide in &self.slides {
            bytes = bytes.saturating_add(slide.title.capacity())
                .saturating_add(slide.notes.capacity())
                .saturating_add(slide.background.capacity())
                .saturating_add(slide.objects.capacity().saturating_mul(std::mem::size_of::<PositionedObject>()));

            for positioned in &slide.objects {
                bytes = bytes.saturating_add(match &positioned.object {
                    SlideObject::TextBox { text, .. } => text.capacity(),
                    SlideObject::Rectangle { fill, outline, .. } | SlideObject::Ellipse { fill, outline, .. } => fill.capacity().saturating_add(outline.capacity()),
                    SlideObject::Image { source, alt_text } => source.capacity().saturating_add(alt_text.capacity()),
                });

            }
        }
        bytes
    }

    pub fn text_bytes(&self) -> usize {
        self.title.len().saturating_add(self.slides.iter().map(slide_text_bytes).sum::<usize>())
    }

    pub fn add_slide(&mut self) -> Result<usize, PresentationError> {
        self.validate()?;

        if self.slides.len() >= MAX_SLIDES {
            return Err(PresentationError::ResourceLimit);

        }
        let id = self.next_slide_id;

        let next_id = id.checked_add(1).ok_or(PresentationError::ResourceLimit)?;

        let slide = Slide::blank(id);

        if self.text_bytes().saturating_add(slide_text_bytes(&slide))
            > MAX_TOTAL_PRESENTATION_TEXT_BYTES {
            return Err(PresentationError::ResourceLimit);

        }
        self.slides.push(slide);

        self.next_slide_id = next_id;

        Ok(self.slides.len() - 1)
    }

    pub fn duplicate_slide(&mut self, index: usize) -> Result<usize, PresentationError> {
        self.validate()?;

        if self.slides.len() >= MAX_SLIDES {
            return Err(PresentationError::ResourceLimit);

        }
        let mut duplicate = self.slides.get(index).cloned().ok_or(PresentationError::SlideNotFound)?;

        let next_id = self.next_slide_id.checked_add(1).ok_or(PresentationError::ResourceLimit)?;

        duplicate.id = self.next_slide_id;

        for (next_id, object) in duplicate.objects.iter_mut().enumerate() {
            object.id = next_id as u64 + 1;

        }
        duplicate.title.push_str(" (copy)");

        if duplicate.title.len() > 4_096 {
            return Err(PresentationError::ResourceLimit);

        }
        let projected_text_bytes = self.text_bytes().saturating_add(slide_text_bytes(&duplicate));

        if projected_text_bytes > MAX_TOTAL_PRESENTATION_TEXT_BYTES
            || slide_text_bytes(&duplicate) > MAX_SLIDE_TEXT_BYTES {
            return Err(PresentationError::ResourceLimit);

        }
        self.slides.insert(index + 1, duplicate);

        self.next_slide_id = next_id;

        Ok(index + 1)
    }

    pub fn remove_slide(&mut self, index: usize) -> Result<(), PresentationError> {
        if self.slides.len() <= 1 { return Err(PresentationError::CannotRemoveLastSlide);
 }
        if index >= self.slides.len() { return Err(PresentationError::SlideNotFound);
 }
        self.slides.remove(index);

        self.active_slide = self.active_slide.min(self.slides.len() - 1);

        Ok(())
    }

    pub fn encode(&self) -> Result<Vec<u8>, serde_json::Error> { serde_json::to_vec_pretty(self) }

    pub fn save_atomic(&self, path: &Path) -> Result<(), PresentationError> {
        self.validate()?;

        office_ui::files::DocumentFileService::write_atomic_with_limit(
            path,
            MAX_PRESENTATION_BYTES as u64,
            |writer| serde_json::to_writer_pretty(writer, self)
                .map_err(|error| std::io::Error::new(std::io::ErrorKind::Other, error)),
        )
        .map_err(|error| match error {
            office_ui::files::DocumentFileError::TooLarge { .. } => PresentationError::ResourceLimit,
            other => PresentationError::Io(other.to_string()),
        })
    }

    pub fn load(path: &Path) -> Result<Self, PresentationError> {
        let bytes = office_ui::files::DocumentFileService::read_with_limit(path, MAX_PRESENTATION_BYTES as u64)
            .map_err(|error| match error {
                office_ui::files::DocumentFileError::TooLarge { .. } => PresentationError::ResourceLimit,
                other => PresentationError::Io(other.to_string()),
            })?;

        Self::decode(&bytes)
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, PresentationError> {
        if bytes.len() > MAX_PRESENTATION_BYTES {
            return Err(PresentationError::ResourceLimit);

        }
        let presentation: Self = serde_json::from_slice(bytes)
            .map_err(|error| PresentationError::InvalidData(error.to_string()))?;

        presentation.validate()?;

        Ok(presentation)
    }

    pub fn validate(&self) -> Result<(), PresentationError> {
        if self.format_version != PRESENTATION_FORMAT_VERSION {
            return Err(PresentationError::UnsupportedVersion(self.format_version));

        }
        if !self.page_size.width.is_finite() || !self.page_size.height.is_finite()
            || self.page_size.width <= 0.0 || self.page_size.height <= 0.0
            || self.page_size.width > 100_000.0 || self.page_size.height > 100_000.0 {
            return Err(PresentationError::InvalidGeometry);

        }
        if self.slides.is_empty() || self.active_slide >= self.slides.len() {
            return Err(PresentationError::InvalidData("presentation must contain a valid active slide".into()));

        }
        if self.slides.len() > MAX_SLIDES || self.title.len() > 4_096 {
            return Err(PresentationError::ResourceLimit);

        }
        let mut slide_ids = std::collections::HashSet::new();

        let mut total_text_bytes = self.title.len();

        for slide in &self.slides {
            if slide.title.len() > 4_096 || slide.notes.len() > MAX_OBJECT_TEXT_BYTES
                || slide.background.len() > 32 || slide.objects.len() > MAX_OBJECTS_PER_SLIDE
                || slide_text_bytes(slide) > MAX_SLIDE_TEXT_BYTES {
                return Err(PresentationError::ResourceLimit);

            }
            total_text_bytes = total_text_bytes
                .checked_add(slide.title.len())
                .and_then(|total| total.checked_add(slide.notes.len()))
                .and_then(|total| total.checked_add(slide.background.len()))
                .ok_or(PresentationError::ResourceLimit)?;

            if !slide_ids.insert(slide.id) { return Err(PresentationError::InvalidData("slide IDs must be unique".into()));
 }
            let mut object_ids = std::collections::HashSet::new();

            for object in &slide.objects {
                if !object_ids.insert(object.id) { return Err(PresentationError::InvalidData("object IDs must be unique within a slide".into()));
 }
                object.bounds.validate()?;

                validate_object(&object.object)?;

                total_text_bytes = total_text_bytes.checked_add(object_text_bytes(&object.object))
                    .ok_or(PresentationError::ResourceLimit)?;

                if total_text_bytes > MAX_TOTAL_PRESENTATION_TEXT_BYTES {
                    return Err(PresentationError::ResourceLimit);

                }
            }
            if total_text_bytes > MAX_TOTAL_PRESENTATION_TEXT_BYTES {
                return Err(PresentationError::ResourceLimit);

            }
        }
        if self.next_slide_id == 0 || slide_ids.iter().any(|id| *id >= self.next_slide_id) {
            return Err(PresentationError::InvalidData("next slide ID must be greater than every existing slide ID".into()));

        }
        Ok(())
    }
}

fn validate_object(object: &SlideObject) -> Result<(), PresentationError> {
    let strings_are_bounded = match object {
        SlideObject::TextBox { text, .. } => text.len() <= MAX_OBJECT_TEXT_BYTES,
        SlideObject::Rectangle { fill, outline, .. } | SlideObject::Ellipse { fill, outline, .. } =>
            fill.len() <= 32 && outline.len() <= 32,
        SlideObject::Image { source, alt_text } => source.len() <= 16_384 && alt_text.len() <= 4_096,
    };

    if !strings_are_bounded { return Err(PresentationError::ResourceLimit);
 }
    match object {
        SlideObject::TextBox { font_size, .. } if !font_size.is_finite() || !(1.0..=500.0).contains(font_size) => Err(PresentationError::InvalidObject),
        SlideObject::Rectangle { outline_width, .. } | SlideObject::Ellipse { outline_width, .. }
            if !outline_width.is_finite() || !(0.0..=100.0).contains(outline_width) => Err(PresentationError::InvalidObject),
        SlideObject::Image { source, .. } if source.trim().is_empty() => Err(PresentationError::InvalidObject),
        _ => Ok(()),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PresentationError {
    UnsupportedVersion(u32),
    InvalidGeometry,
    InvalidObject,
    InvalidData(String),
    SlideNotFound,
    ObjectNotFound,
    CannotRemoveLastSlide,
    InvalidSelection,
    ResourceLimit,
    Io(String),
}
impl std::fmt::Display for PresentationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnsupportedVersion(version) => write!(f, "unsupported presentation version {version}"),
            Self::InvalidGeometry => f.write_str("slide or object geometry is invalid"),
            Self::InvalidObject => f.write_str("slide object contains invalid properties"),
            Self::InvalidData(message) => write!(f, "invalid presentation: {message}"),
            Self::SlideNotFound => f.write_str("slide does not exist"),
            Self::ObjectNotFound => f.write_str("object does not exist"),
            Self::CannotRemoveLastSlide => f.write_str("a presentation must contain at least one slide"),
            Self::InvalidSelection => f.write_str("selection needs at least two objects and a valid layout"),
            Self::ResourceLimit => f.write_str("presentation exceeds a configured safety limit"),
            Self::Io(message) => write!(f, "presentation I/O failed: {message}"),
        }
    }
}
impl std::error::Error for PresentationError {}

#[cfg(test)]
mod tests {
    use super::*;


 

    #[test]
    fn slide_rejects_object_growth_beyond_its_text_budget() {
        let mut slide = Slide::blank(1);

        for id in 1..=4 {
            slide.objects.push(PositionedObject {
                id,
                bounds: Rect { x: 0.0, y: 0.0, width: 10.0, height: 10.0 },
                object: SlideObject::TextBox {
                    text: "x".repeat(MAX_OBJECT_TEXT_BYTES),
                    font_size: 12.0,
                    bold: false,
                    italic: false,
                },
            });

        }
        assert_eq!(
            slide.add_object(
                Rect { x: 0.0, y: 0.0, width: 10.0, height: 10.0 },
                SlideObject::TextBox { text: "overflow".into(), font_size: 12.0, bold: false, italic: false },
            ),
            Err(PresentationError::ResourceLimit)
        );

    }

    #[test]
    fn presentation_rejects_aggregate_text_over_budget_across_slides() {
        let mut presentation = Presentation::default();

        presentation.slides.clear();

        for slide_id in 1..=5 {
            let mut slide = Slide::blank(slide_id);

            slide.notes = "n".repeat(900_000);

            for object_id in 1..=3 {
                slide.objects.push(PositionedObject {
                    id: object_id,
                    bounds: Rect { x: 0.0, y: 0.0, width: 10.0, height: 10.0 },
                    object: SlideObject::TextBox {
                        text: "x".repeat(MAX_OBJECT_TEXT_BYTES),
                        font_size: 12.0,
                        bold: false,
                        italic: false,
                    },
                });

            }
            presentation.slides.push(slide);

        }
        presentation.next_slide_id = 6;

        assert_eq!(presentation.validate(), Err(PresentationError::ResourceLimit));

    }

    #[test]
    fn presentation_counts_shape_and_image_metadata_toward_text_budget() {
        let mut presentation = Presentation::default();

        presentation.slides[0].objects.push(PositionedObject {
            id: 1,
            bounds: Rect { x: 0.0, y: 0.0, width: 10.0, height: 10.0 },
            object: SlideObject::Image {
                source: "x".repeat(16_384),
                alt_text: "y".repeat(4_096),
            },
        });

        assert!(presentation.validate().is_ok());


        for id in 2..=17 {
            presentation.slides[0].objects.push(PositionedObject {
                id,
                bounds: Rect { x: 20.0, y: 20.0, width: 10.0, height: 10.0 },
                object: SlideObject::TextBox {
                    text: "z".repeat(MAX_OBJECT_TEXT_BYTES),
                    font_size: 12.0,
                    bold: false,
                    italic: false,
                },
            });

        }
        assert_eq!(presentation.validate(), Err(PresentationError::ResourceLimit));

    }

    #[test]
    fn presentation_round_trips() {
        let mut presentation = Presentation::default();

        presentation.slides[0].add_object(
            Rect { x: 80.0, y: 90.0, width: 500.0, height: 120.0 },
            SlideObject::TextBox { text: "Hello".into(), font_size: 48.0, bold: true, italic: false },
        ).unwrap();

        let bytes = presentation.encode().unwrap();

        assert_eq!(Presentation::decode(&bytes).unwrap(), presentation);

    }

    #[test]
    fn presentation_saves_and_reopens_through_shared_safe_file_service() {
        let directory = tempfile::tempdir().unwrap();

        let path = directory.path().join("pitch.slides");

        let mut presentation = Presentation::default();

        presentation.slides[0].title = "Overview".into();

        presentation.save_atomic(&path).unwrap();

        assert_eq!(Presentation::load(&path).unwrap(), presentation);

    }

    #[test]
    fn speaker_notes_and_slide_background_round_trip() {
        let mut presentation = Presentation::default();

        presentation.slides[0].title = "Quarterly results".into();

        presentation.slides[0].notes = "Mention the updated forecast.".into();

        presentation.slides[0].background = "#101827".into();

        let bytes = presentation.encode().unwrap();

        let loaded = Presentation::decode(&bytes).unwrap();

        assert_eq!(loaded.slides[0].title, "Quarterly results");

        assert_eq!(loaded.slides[0].notes, "Mention the updated forecast.");

        assert_eq!(loaded.slides[0].background, "#101827");

    }

    #[test]
    fn slide_and_object_identifiers_fail_safely_at_integer_limits() {
        let mut slide = Slide::blank(1);

        slide.objects.push(PositionedObject {
            id: u64::MAX,
            bounds: Rect { x: 0.0, y: 0.0, width: 10.0, height: 10.0 },
            object: SlideObject::Rectangle { fill: "#fff".into(), outline: "#000".into(), outline_width: 1.0 },
        });

        assert_eq!(
            slide.add_object(
                Rect { x: 20.0, y: 20.0, width: 10.0, height: 10.0 },
                SlideObject::Ellipse { fill: "#fff".into(), outline: "#000".into(), outline_width: 1.0 },
            ),
            Err(PresentationError::ResourceLimit)
        );


        let mut presentation = Presentation::default();

        presentation.next_slide_id = u64::MAX;

        assert_eq!(presentation.add_slide(), Err(PresentationError::ResourceLimit));

    }

    #[test]
    fn decode_rejects_reused_or_stale_next_slide_identifier() {
        let mut presentation = Presentation::default();

        presentation.next_slide_id = 1;

        assert!(matches!(presentation.validate(), Err(PresentationError::InvalidData(_))));

    }

    #[test]
    fn slide_add_duplicate_and_remove_keep_a_valid_active_index() {
        let mut presentation = Presentation::default();

        let second = presentation.add_slide().unwrap();

        presentation.slides[second].title = "Agenda".into();

        let copy = presentation.duplicate_slide(second).unwrap();

        assert_eq!(presentation.slides[copy].title, "Agenda (copy)");

        presentation.active_slide = copy;

        presentation.remove_slide(copy).unwrap();

        assert!(presentation.active_slide < presentation.slides.len());

        assert_eq!(presentation.remove_slide(0), Err(PresentationError::CannotRemoveLastSlide));

    }

    #[test]
    fn objects_support_move_remove_and_z_order() {
        let mut slide = Slide::blank(1);

        let bounds = Rect { x: 0.0, y: 0.0, width: 100.0, height: 100.0 };

        let first = slide.add_object(bounds, SlideObject::Rectangle { fill: "#fff".into(), outline: "#000".into(), outline_width: 1.0 }).unwrap();

        let second = slide.add_object(bounds, SlideObject::Ellipse { fill: "#eee".into(), outline: "#111".into(), outline_width: 2.0 }).unwrap();

        slide.bring_to_front(first).unwrap();

        assert_eq!(slide.objects.last().unwrap().id, first);

        slide.send_to_back(first).unwrap();

        assert_eq!(slide.objects.first().unwrap().id, first);

        slide.move_object(second, Rect { x: 10.0, y: 10.0, width: 50.0, height: 50.0 }).unwrap();

        assert!(slide.remove_object(first));

        assert!(!slide.remove_object(first));

    }

    #[test]
    fn object_alignment_distribution_and_duplication_work_on_multiple_objects() {
        let mut slide=Slide::blank(1);

        let a=slide.add_object(Rect{x:10.0,y:20.0,width:40.0,height:30.0},SlideObject::Rectangle{fill:"#fff".into(),outline:"#000".into(),outline_width:1.0}).unwrap();

        let b=slide.add_object(Rect{x:100.0,y:80.0,width:20.0,height:20.0},SlideObject::Ellipse{fill:"#eee".into(),outline:"#111".into(),outline_width:1.0}).unwrap();

        let c=slide.add_object(Rect{x:220.0,y:140.0,width:60.0,height:40.0},SlideObject::Rectangle{fill:"#ddd".into(),outline:"#222".into(),outline_width:1.0}).unwrap();

        slide.align_objects(&[a,b,c],ObjectAlignment::Left).unwrap();

        assert_eq!(slide.objects.iter().find(|o|o.id==b).unwrap().bounds.x,10.0);

        slide.distribute_objects(&[a,b,c],true).unwrap();

        let duplicate=slide.duplicate_object(b).unwrap();
 assert_ne!(duplicate,b);
 assert_eq!(slide.objects.len(),4);

    }

    #[test]
    fn alignment_rejects_missing_or_too_small_selections() {
        let mut slide=Slide::blank(1);

        let id=slide.add_object(Rect{x:0.0,y:0.0,width:20.0,height:20.0},SlideObject::Ellipse{fill:"#fff".into(),outline:"#000".into(),outline_width:1.0}).unwrap();

        assert_eq!(slide.align_objects(&[id],ObjectAlignment::Left),Err(PresentationError::InvalidSelection));

        assert_eq!(slide.distribute_objects(&[id],true),Err(PresentationError::InvalidSelection));

    }

    #[test]
    fn invalid_geometry_and_object_properties_are_rejected() {
        let mut presentation = Presentation::default();

        presentation.slides[0].add_object(
            Rect { x: 0.0, y: 0.0, width: -1.0, height: 10.0 },
            SlideObject::Rectangle { fill: "red".into(), outline: "black".into(), outline_width: 1.0 },
        ).unwrap_err();

        assert_eq!(presentation.slides[0].add_object(
            Rect { x: 0.0, y: 0.0, width: 10.0, height: 10.0 },
            SlideObject::TextBox { text: "x".into(), font_size: f32::NAN, bold: false, italic: false },
        ), Err(PresentationError::InvalidObject));

    }

    #[test]
    fn retained_memory_estimate_includes_slide_object_text() {
        let empty = Presentation::default().estimated_heap_bytes();

        let mut presentation = Presentation::default();

        presentation.slides[0].add_object(
            Rect { x: 0.0, y: 0.0, width: 400.0, height: 100.0 },
            SlideObject::TextBox { text: "x".repeat(4096), font_size: 18.0, bold: false, italic: false },
        ).unwrap();

        assert!(presentation.estimated_heap_bytes() >= empty + 4096);

    }

    #[test]
    fn presentation_rejects_oversized_input_before_deserialization() {
        let bytes = vec![b' ';
 MAX_PRESENTATION_BYTES + 1];

        assert_eq!(Presentation::decode(&bytes), Err(PresentationError::ResourceLimit));

    }

    #[test]
    fn presentation_validation_bounds_slide_object_and_text_counts() {
        let mut presentation = Presentation::default();

        presentation.slides[0].notes = "x".repeat(MAX_OBJECT_TEXT_BYTES + 1);

        assert_eq!(presentation.validate(), Err(PresentationError::ResourceLimit));


        let mut slide = Slide::blank(1);

        for index in 0..MAX_OBJECTS_PER_SLIDE {
            slide.objects.push(PositionedObject {
                id: index as u64 + 1,
                bounds: Rect { x: 0.0, y: 0.0, width: 1.0, height: 1.0 },
                object: SlideObject::TextBox {
                    text: String::new(), font_size: 12.0, bold: false, italic: false,
                },
            });

        }
        assert_eq!(
            slide.add_object(
                Rect { x: 0.0, y: 0.0, width: 1.0, height: 1.0 },
                SlideObject::TextBox { text: "overflow".into(), font_size: 12.0, bold: false, italic: false },
            ),
            Err(PresentationError::ResourceLimit)
        );

    }

    #[test]
    fn adding_and_duplicating_slides_respect_aggregate_text_budget_atomically() {
        let mut presentation = Presentation::default();

        presentation.slides = (0..4).map(|index| {
            let mut slide = Slide::blank(index + 1);

            slide.notes = "n".repeat(900_000);

            for object_id in 1..=3 {
                slide.objects.push(PositionedObject {
                    id: object_id,
                    bounds: Rect { x: 0.0, y: 0.0, width: 10.0, height: 10.0 },
                    object: SlideObject::TextBox {
                        text: "x".repeat(1_000_000),
                        font_size: 12.0,
                        bold: false,
                        italic: false,
                    },
                });

            }
            slide
        }).collect();

        presentation.next_slide_id = 5;

        assert_eq!(presentation.validate(), Ok(()));

        let before_count = presentation.slides.len();

        let before_next_id = presentation.next_slide_id;

        assert_eq!(presentation.duplicate_slide(0), Err(PresentationError::ResourceLimit));

        assert_eq!(presentation.slides.len(), before_count);

        assert_eq!(presentation.next_slide_id, before_next_id);


        let mut small = Presentation::default();

        assert_eq!(small.add_slide(), Ok(1));

        assert_eq!(small.validate(), Ok(()));

    }

    #[test]
    fn duplicating_a_slide_rejects_title_growth_past_field_limit() {
        let mut presentation = Presentation::default();

        presentation.slides[0].title = "t".repeat(4_090);

        let before_next_id = presentation.next_slide_id;

        assert_eq!(presentation.duplicate_slide(0), Err(PresentationError::ResourceLimit));

        assert_eq!(presentation.slides.len(), 1);

        assert_eq!(presentation.next_slide_id, before_next_id);

    }

    #[test]
    fn slide_duplication_respects_the_global_slide_limit() {
        let mut presentation = Presentation::default();

        presentation.slides = (0..MAX_SLIDES).map(|id| Slide::blank(id as u64 + 1)).collect();

        assert_eq!(presentation.duplicate_slide(0), Err(PresentationError::ResourceLimit));

    }

    #[test]
    fn presentation_load_checks_file_size_before_allocating_the_payload() {
        let directory = tempfile::tempdir().unwrap();

        let path = directory.path().join("oversized.slides");

        let file = std::fs::File::create(&path).unwrap();

        file.set_len(MAX_PRESENTATION_BYTES as u64 + 1).unwrap();

        assert_eq!(Presentation::load(&path), Err(PresentationError::ResourceLimit));

    }
    #[test]
    fn snapping_selected_objects_to_grid_is_bounded_and_idempotent() {
        let mut slide = Slide::blank(1);

        let first = slide.add_object(Rect { x: 13.0, y: 29.0, width: 20.0, height: 20.0 },
            SlideObject::Rectangle { fill: "#FFFFFF".into(), outline: "#000000".into(), outline_width: 1.0 }).unwrap();

        let second = slide.add_object(Rect { x: 40.0, y: 40.0, width: 20.0, height: 20.0 },
            SlideObject::Ellipse { fill: "#FFFFFF".into(), outline: "#000000".into(), outline_width: 1.0 }).unwrap();

        assert_eq!(slide.snap_objects_to_grid(&[first, second], 8.0), Ok(2));

        assert_eq!(slide.objects[0].bounds.x, 16.0);

        assert_eq!(slide.objects[0].bounds.y, 32.0);

        assert_eq!(slide.snap_objects_to_grid(&[first, second], 8.0), Ok(0));

        assert_eq!(slide.snap_objects_to_grid(&[first], 0.0), Err(PresentationError::InvalidSelection));

    }

}
