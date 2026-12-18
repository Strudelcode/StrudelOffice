//! Deterministic slide-canvas geometry constraints and clipping primitives.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect { pub x: f32, pub y: f32, pub width: f32, pub height: f32 }

impl Rect {
    pub fn is_finite(self) -> bool { self.x.is_finite() && self.y.is_finite() && self.width.is_finite() && self.height.is_finite() }
    pub fn is_empty(self) -> bool { self.width <= 0.0 || self.height <= 0.0 }
    pub fn right(self) -> f32 { self.x + self.width }
    pub fn bottom(self) -> f32 { self.y + self.height }
    pub fn area(self) -> f32 { if self.is_empty() { 0.0 } else { self.width * self.height } }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GeometryError { NonFinite, InvalidCanvas, NegativeExtent }

pub fn validate_rect(rect: Rect) -> Result<Rect, GeometryError> {
    if !rect.is_finite() { return Err(GeometryError::NonFinite); }
    if rect.width < 0.0 || rect.height < 0.0 { return Err(GeometryError::NegativeExtent); }
    Ok(rect)
}

pub fn intersect(rect: Rect, clip: Rect) -> Result<Rect, GeometryError> {
    validate_rect(rect)?; validate_rect(clip)?;
    let left = rect.x.max(clip.x); let top = rect.y.max(clip.y);
    let right = rect.right().min(clip.right()); let bottom = rect.bottom().min(clip.bottom());
    if right <= left || bottom <= top { return Ok(Rect { x: 0.0, y: 0.0, width: 0.0, height: 0.0 }); }
    Ok(Rect { x: left, y: top, width: right-left, height: bottom-top })
}

pub fn clamp_to_canvas(rect: Rect, canvas_width: f32, canvas_height: f32) -> Result<Rect, GeometryError> {
    if !canvas_width.is_finite() || !canvas_height.is_finite() || canvas_width <= 0.0 || canvas_height <= 0.0 { return Err(GeometryError::InvalidCanvas); }
    intersect(rect, Rect { x: 0.0, y: 0.0, width: canvas_width, height: canvas_height })
}

pub fn normalize_position(value: f32, extent: f32) -> Result<f32, GeometryError> {
    if !value.is_finite() || !extent.is_finite() { return Err(GeometryError::NonFinite); }
    if extent <= 0.0 { return Err(GeometryError::InvalidCanvas); }
    Ok((value / extent).clamp(0.0, 1.0))
}

pub fn denormalize_position(value: f32, extent: f32) -> Result<f32, GeometryError> {
    if !value.is_finite() || !extent.is_finite() { return Err(GeometryError::NonFinite); }
    if extent <= 0.0 { return Err(GeometryError::InvalidCanvas); }
    Ok(value.clamp(0.0, 1.0) * extent)
}

#[derive(Clone, Copy)]
struct GeometryCase { x:f32, y:f32, width:f32, height:f32, expected_x:f32, expected_y:f32, expected_width:f32, expected_height:f32 }

#[cfg(test)]
mod tests {
    use super::*;
    const GEOMETRY_CASES: &[GeometryCase] = &[
    GeometryCase {
        x: -10.0, y: -8.0, width: 1.0, height: 1.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: -9.0, y: -8.0, width: 2.0, height: 2.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: -8.0, y: -8.0, width: 3.0, height: 3.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: -7.0, y: -8.0, width: 4.0, height: 4.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: -6.0, y: -8.0, width: 5.0, height: 5.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: -5.0, y: -8.0, width: 6.0, height: 6.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: -4.0, y: -8.0, width: 7.0, height: 7.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: -3.0, y: -8.0, width: 8.0, height: 8.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: -2.0, y: -8.0, width: 9.0, height: 9.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 7.0, expected_height: 1.0,
    },
    GeometryCase {
        x: -1.0, y: -8.0, width: 10.0, height: 10.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 9.0, expected_height: 2.0,
    },
    GeometryCase {
        x: 0.0, y: -8.0, width: 11.0, height: 11.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 11.0, expected_height: 3.0,
    },
    GeometryCase {
        x: 1.0, y: -8.0, width: 12.0, height: 12.0,
        expected_x: 1.0, expected_y: 0.0, expected_width: 12.0, expected_height: 4.0,
    },
    GeometryCase {
        x: 2.0, y: -8.0, width: 13.0, height: 13.0,
        expected_x: 2.0, expected_y: 0.0, expected_width: 13.0, expected_height: 5.0,
    },
    GeometryCase {
        x: 3.0, y: -8.0, width: 14.0, height: 1.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 4.0, y: -8.0, width: 15.0, height: 2.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 5.0, y: -8.0, width: 16.0, height: 3.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 6.0, y: -8.0, width: 17.0, height: 4.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 7.0, y: -8.0, width: 1.0, height: 5.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 8.0, y: -8.0, width: 2.0, height: 6.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 9.0, y: -8.0, width: 3.0, height: 7.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 10.0, y: -8.0, width: 4.0, height: 8.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 11.0, y: -8.0, width: 5.0, height: 9.0,
        expected_x: 11.0, expected_y: 0.0, expected_width: 5.0, expected_height: 1.0,
    },
    GeometryCase {
        x: 12.0, y: -8.0, width: 6.0, height: 10.0,
        expected_x: 12.0, expected_y: 0.0, expected_width: 6.0, expected_height: 2.0,
    },
    GeometryCase {
        x: 13.0, y: -8.0, width: 7.0, height: 11.0,
        expected_x: 13.0, expected_y: 0.0, expected_width: 7.0, expected_height: 3.0,
    },
    GeometryCase {
        x: 14.0, y: -8.0, width: 8.0, height: 12.0,
        expected_x: 14.0, expected_y: 0.0, expected_width: 6.0, expected_height: 4.0,
    },
    GeometryCase {
        x: 15.0, y: -8.0, width: 9.0, height: 13.0,
        expected_x: 15.0, expected_y: 0.0, expected_width: 5.0, expected_height: 5.0,
    },
    GeometryCase {
        x: 16.0, y: -8.0, width: 10.0, height: 1.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 17.0, y: -8.0, width: 11.0, height: 2.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 18.0, y: -8.0, width: 12.0, height: 3.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 19.0, y: -8.0, width: 13.0, height: 4.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 20.0, y: -8.0, width: 14.0, height: 5.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 21.0, y: -8.0, width: 15.0, height: 6.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 22.0, y: -8.0, width: 16.0, height: 7.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 23.0, y: -8.0, width: 17.0, height: 8.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 24.0, y: -8.0, width: 1.0, height: 9.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 25.0, y: -8.0, width: 2.0, height: 10.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 26.0, y: -8.0, width: 3.0, height: 11.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 27.0, y: -8.0, width: 4.0, height: 12.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 28.0, y: -8.0, width: 5.0, height: 13.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 29.0, y: -8.0, width: 6.0, height: 1.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: -10.0, y: -7.0, width: 7.0, height: 2.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: -9.0, y: -7.0, width: 8.0, height: 3.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: -8.0, y: -7.0, width: 9.0, height: 4.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: -7.0, y: -7.0, width: 10.0, height: 5.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: -6.0, y: -7.0, width: 11.0, height: 6.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: -5.0, y: -7.0, width: 12.0, height: 7.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: -4.0, y: -7.0, width: 13.0, height: 8.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 9.0, expected_height: 1.0,
    },
    GeometryCase {
        x: -3.0, y: -7.0, width: 14.0, height: 9.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 11.0, expected_height: 2.0,
    },
    GeometryCase {
        x: -2.0, y: -7.0, width: 15.0, height: 10.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 13.0, expected_height: 3.0,
    },
    GeometryCase {
        x: -1.0, y: -7.0, width: 16.0, height: 11.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 15.0, expected_height: 4.0,
    },
    GeometryCase {
        x: 0.0, y: -7.0, width: 17.0, height: 12.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 17.0, expected_height: 5.0,
    },
    GeometryCase {
        x: 1.0, y: -7.0, width: 1.0, height: 13.0,
        expected_x: 1.0, expected_y: 0.0, expected_width: 1.0, expected_height: 6.0,
    },
    GeometryCase {
        x: 2.0, y: -7.0, width: 2.0, height: 1.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 3.0, y: -7.0, width: 3.0, height: 2.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 4.0, y: -7.0, width: 4.0, height: 3.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 5.0, y: -7.0, width: 5.0, height: 4.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 6.0, y: -7.0, width: 6.0, height: 5.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 7.0, y: -7.0, width: 7.0, height: 6.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 8.0, y: -7.0, width: 8.0, height: 7.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 9.0, y: -7.0, width: 9.0, height: 8.0,
        expected_x: 9.0, expected_y: 0.0, expected_width: 9.0, expected_height: 1.0,
    },
    GeometryCase {
        x: 10.0, y: -7.0, width: 10.0, height: 9.0,
        expected_x: 10.0, expected_y: 0.0, expected_width: 10.0, expected_height: 2.0,
    },
    GeometryCase {
        x: 11.0, y: -7.0, width: 11.0, height: 10.0,
        expected_x: 11.0, expected_y: 0.0, expected_width: 9.0, expected_height: 3.0,
    },
    GeometryCase {
        x: 12.0, y: -7.0, width: 12.0, height: 11.0,
        expected_x: 12.0, expected_y: 0.0, expected_width: 8.0, expected_height: 4.0,
    },
    GeometryCase {
        x: 13.0, y: -7.0, width: 13.0, height: 12.0,
        expected_x: 13.0, expected_y: 0.0, expected_width: 7.0, expected_height: 5.0,
    },
    GeometryCase {
        x: 14.0, y: -7.0, width: 14.0, height: 13.0,
        expected_x: 14.0, expected_y: 0.0, expected_width: 6.0, expected_height: 6.0,
    },
    GeometryCase {
        x: 15.0, y: -7.0, width: 15.0, height: 1.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 16.0, y: -7.0, width: 16.0, height: 2.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 17.0, y: -7.0, width: 17.0, height: 3.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 18.0, y: -7.0, width: 1.0, height: 4.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 19.0, y: -7.0, width: 2.0, height: 5.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 20.0, y: -7.0, width: 3.0, height: 6.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 21.0, y: -7.0, width: 4.0, height: 7.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 22.0, y: -7.0, width: 5.0, height: 8.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 23.0, y: -7.0, width: 6.0, height: 9.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 24.0, y: -7.0, width: 7.0, height: 10.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 25.0, y: -7.0, width: 8.0, height: 11.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 26.0, y: -7.0, width: 9.0, height: 12.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 27.0, y: -7.0, width: 10.0, height: 13.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 28.0, y: -7.0, width: 11.0, height: 1.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 29.0, y: -7.0, width: 12.0, height: 2.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: -10.0, y: -6.0, width: 13.0, height: 3.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: -9.0, y: -6.0, width: 14.0, height: 4.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: -8.0, y: -6.0, width: 15.0, height: 5.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: -7.0, y: -6.0, width: 16.0, height: 6.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: -6.0, y: -6.0, width: 17.0, height: 7.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 11.0, expected_height: 1.0,
    },
    GeometryCase {
        x: -5.0, y: -6.0, width: 1.0, height: 8.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: -4.0, y: -6.0, width: 2.0, height: 9.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: -3.0, y: -6.0, width: 3.0, height: 10.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: -2.0, y: -6.0, width: 4.0, height: 11.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 2.0, expected_height: 5.0,
    },
    GeometryCase {
        x: -1.0, y: -6.0, width: 5.0, height: 12.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 4.0, expected_height: 6.0,
    },
    GeometryCase {
        x: 0.0, y: -6.0, width: 6.0, height: 13.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 6.0, expected_height: 7.0,
    },
    GeometryCase {
        x: 1.0, y: -6.0, width: 7.0, height: 1.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 2.0, y: -6.0, width: 8.0, height: 2.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 3.0, y: -6.0, width: 9.0, height: 3.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 4.0, y: -6.0, width: 10.0, height: 4.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 5.0, y: -6.0, width: 11.0, height: 5.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 6.0, y: -6.0, width: 12.0, height: 6.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 7.0, y: -6.0, width: 13.0, height: 7.0,
        expected_x: 7.0, expected_y: 0.0, expected_width: 13.0, expected_height: 1.0,
    },
    GeometryCase {
        x: 8.0, y: -6.0, width: 14.0, height: 8.0,
        expected_x: 8.0, expected_y: 0.0, expected_width: 12.0, expected_height: 2.0,
    },
    GeometryCase {
        x: 9.0, y: -6.0, width: 15.0, height: 9.0,
        expected_x: 9.0, expected_y: 0.0, expected_width: 11.0, expected_height: 3.0,
    },
    GeometryCase {
        x: 10.0, y: -6.0, width: 16.0, height: 10.0,
        expected_x: 10.0, expected_y: 0.0, expected_width: 10.0, expected_height: 4.0,
    },
    GeometryCase {
        x: 11.0, y: -6.0, width: 17.0, height: 11.0,
        expected_x: 11.0, expected_y: 0.0, expected_width: 9.0, expected_height: 5.0,
    },
    GeometryCase {
        x: 12.0, y: -6.0, width: 1.0, height: 12.0,
        expected_x: 12.0, expected_y: 0.0, expected_width: 1.0, expected_height: 6.0,
    },
    GeometryCase {
        x: 13.0, y: -6.0, width: 2.0, height: 13.0,
        expected_x: 13.0, expected_y: 0.0, expected_width: 2.0, expected_height: 7.0,
    },
    GeometryCase {
        x: 14.0, y: -6.0, width: 3.0, height: 1.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 15.0, y: -6.0, width: 4.0, height: 2.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 16.0, y: -6.0, width: 5.0, height: 3.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 17.0, y: -6.0, width: 6.0, height: 4.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 18.0, y: -6.0, width: 7.0, height: 5.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 19.0, y: -6.0, width: 8.0, height: 6.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 20.0, y: -6.0, width: 9.0, height: 7.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 21.0, y: -6.0, width: 10.0, height: 8.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 22.0, y: -6.0, width: 11.0, height: 9.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 23.0, y: -6.0, width: 12.0, height: 10.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 24.0, y: -6.0, width: 13.0, height: 11.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 25.0, y: -6.0, width: 14.0, height: 12.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 26.0, y: -6.0, width: 15.0, height: 13.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 27.0, y: -6.0, width: 16.0, height: 1.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 28.0, y: -6.0, width: 17.0, height: 2.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 29.0, y: -6.0, width: 1.0, height: 3.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: -10.0, y: -5.0, width: 2.0, height: 4.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: -9.0, y: -5.0, width: 3.0, height: 5.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: -8.0, y: -5.0, width: 4.0, height: 6.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: -7.0, y: -5.0, width: 5.0, height: 7.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: -6.0, y: -5.0, width: 6.0, height: 8.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: -5.0, y: -5.0, width: 7.0, height: 9.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 2.0, expected_height: 4.0,
    },
    GeometryCase {
        x: -4.0, y: -5.0, width: 8.0, height: 10.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 4.0, expected_height: 5.0,
    },
    GeometryCase {
        x: -3.0, y: -5.0, width: 9.0, height: 11.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 6.0, expected_height: 6.0,
    },
    GeometryCase {
        x: -2.0, y: -5.0, width: 10.0, height: 12.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 8.0, expected_height: 7.0,
    },
    GeometryCase {
        x: -1.0, y: -5.0, width: 11.0, height: 13.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 10.0, expected_height: 8.0,
    },
    GeometryCase {
        x: 0.0, y: -5.0, width: 12.0, height: 1.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 1.0, y: -5.0, width: 13.0, height: 2.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 2.0, y: -5.0, width: 14.0, height: 3.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 3.0, y: -5.0, width: 15.0, height: 4.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 4.0, y: -5.0, width: 16.0, height: 5.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 5.0, y: -5.0, width: 17.0, height: 6.0,
        expected_x: 5.0, expected_y: 0.0, expected_width: 15.0, expected_height: 1.0,
    },
    GeometryCase {
        x: 6.0, y: -5.0, width: 1.0, height: 7.0,
        expected_x: 6.0, expected_y: 0.0, expected_width: 1.0, expected_height: 2.0,
    },
    GeometryCase {
        x: 7.0, y: -5.0, width: 2.0, height: 8.0,
        expected_x: 7.0, expected_y: 0.0, expected_width: 2.0, expected_height: 3.0,
    },
    GeometryCase {
        x: 8.0, y: -5.0, width: 3.0, height: 9.0,
        expected_x: 8.0, expected_y: 0.0, expected_width: 3.0, expected_height: 4.0,
    },
    GeometryCase {
        x: 9.0, y: -5.0, width: 4.0, height: 10.0,
        expected_x: 9.0, expected_y: 0.0, expected_width: 4.0, expected_height: 5.0,
    },
    GeometryCase {
        x: 10.0, y: -5.0, width: 5.0, height: 11.0,
        expected_x: 10.0, expected_y: 0.0, expected_width: 5.0, expected_height: 6.0,
    },
    GeometryCase {
        x: 11.0, y: -5.0, width: 6.0, height: 12.0,
        expected_x: 11.0, expected_y: 0.0, expected_width: 6.0, expected_height: 7.0,
    },
    GeometryCase {
        x: 12.0, y: -5.0, width: 7.0, height: 13.0,
        expected_x: 12.0, expected_y: 0.0, expected_width: 7.0, expected_height: 8.0,
    },
    GeometryCase {
        x: 13.0, y: -5.0, width: 8.0, height: 1.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 14.0, y: -5.0, width: 9.0, height: 2.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 15.0, y: -5.0, width: 10.0, height: 3.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 16.0, y: -5.0, width: 11.0, height: 4.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 17.0, y: -5.0, width: 12.0, height: 5.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 18.0, y: -5.0, width: 13.0, height: 6.0,
        expected_x: 18.0, expected_y: 0.0, expected_width: 2.0, expected_height: 1.0,
    },
    GeometryCase {
        x: 19.0, y: -5.0, width: 14.0, height: 7.0,
        expected_x: 19.0, expected_y: 0.0, expected_width: 1.0, expected_height: 2.0,
    },
    GeometryCase {
        x: 20.0, y: -5.0, width: 15.0, height: 8.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 21.0, y: -5.0, width: 16.0, height: 9.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 22.0, y: -5.0, width: 17.0, height: 10.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 23.0, y: -5.0, width: 1.0, height: 11.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 24.0, y: -5.0, width: 2.0, height: 12.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 25.0, y: -5.0, width: 3.0, height: 13.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 26.0, y: -5.0, width: 4.0, height: 1.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 27.0, y: -5.0, width: 5.0, height: 2.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 28.0, y: -5.0, width: 6.0, height: 3.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 29.0, y: -5.0, width: 7.0, height: 4.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: -10.0, y: -4.0, width: 8.0, height: 5.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: -9.0, y: -4.0, width: 9.0, height: 6.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: -8.0, y: -4.0, width: 10.0, height: 7.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 2.0, expected_height: 3.0,
    },
    GeometryCase {
        x: -7.0, y: -4.0, width: 11.0, height: 8.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 4.0, expected_height: 4.0,
    },
    GeometryCase {
        x: -6.0, y: -4.0, width: 12.0, height: 9.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 6.0, expected_height: 5.0,
    },
    GeometryCase {
        x: -5.0, y: -4.0, width: 13.0, height: 10.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 8.0, expected_height: 6.0,
    },
    GeometryCase {
        x: -4.0, y: -4.0, width: 14.0, height: 11.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 10.0, expected_height: 7.0,
    },
    GeometryCase {
        x: -3.0, y: -4.0, width: 15.0, height: 12.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 12.0, expected_height: 8.0,
    },
    GeometryCase {
        x: -2.0, y: -4.0, width: 16.0, height: 13.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 14.0, expected_height: 9.0,
    },
    GeometryCase {
        x: -1.0, y: -4.0, width: 17.0, height: 1.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 0.0, y: -4.0, width: 1.0, height: 2.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 1.0, y: -4.0, width: 2.0, height: 3.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 2.0, y: -4.0, width: 3.0, height: 4.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 3.0, y: -4.0, width: 4.0, height: 5.0,
        expected_x: 3.0, expected_y: 0.0, expected_width: 4.0, expected_height: 1.0,
    },
    GeometryCase {
        x: 4.0, y: -4.0, width: 5.0, height: 6.0,
        expected_x: 4.0, expected_y: 0.0, expected_width: 5.0, expected_height: 2.0,
    },
    GeometryCase {
        x: 5.0, y: -4.0, width: 6.0, height: 7.0,
        expected_x: 5.0, expected_y: 0.0, expected_width: 6.0, expected_height: 3.0,
    },
    GeometryCase {
        x: 6.0, y: -4.0, width: 7.0, height: 8.0,
        expected_x: 6.0, expected_y: 0.0, expected_width: 7.0, expected_height: 4.0,
    },
    GeometryCase {
        x: 7.0, y: -4.0, width: 8.0, height: 9.0,
        expected_x: 7.0, expected_y: 0.0, expected_width: 8.0, expected_height: 5.0,
    },
    GeometryCase {
        x: 8.0, y: -4.0, width: 9.0, height: 10.0,
        expected_x: 8.0, expected_y: 0.0, expected_width: 9.0, expected_height: 6.0,
    },
    GeometryCase {
        x: 9.0, y: -4.0, width: 10.0, height: 11.0,
        expected_x: 9.0, expected_y: 0.0, expected_width: 10.0, expected_height: 7.0,
    },
    GeometryCase {
        x: 10.0, y: -4.0, width: 11.0, height: 12.0,
        expected_x: 10.0, expected_y: 0.0, expected_width: 10.0, expected_height: 8.0,
    },
    GeometryCase {
        x: 11.0, y: -4.0, width: 12.0, height: 13.0,
        expected_x: 11.0, expected_y: 0.0, expected_width: 9.0, expected_height: 9.0,
    },
    GeometryCase {
        x: 12.0, y: -4.0, width: 13.0, height: 1.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 13.0, y: -4.0, width: 14.0, height: 2.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 14.0, y: -4.0, width: 15.0, height: 3.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 15.0, y: -4.0, width: 16.0, height: 4.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 16.0, y: -4.0, width: 17.0, height: 5.0,
        expected_x: 16.0, expected_y: 0.0, expected_width: 4.0, expected_height: 1.0,
    },
    GeometryCase {
        x: 17.0, y: -4.0, width: 1.0, height: 6.0,
        expected_x: 17.0, expected_y: 0.0, expected_width: 1.0, expected_height: 2.0,
    },
    GeometryCase {
        x: 18.0, y: -4.0, width: 2.0, height: 7.0,
        expected_x: 18.0, expected_y: 0.0, expected_width: 2.0, expected_height: 3.0,
    },
    GeometryCase {
        x: 19.0, y: -4.0, width: 3.0, height: 8.0,
        expected_x: 19.0, expected_y: 0.0, expected_width: 1.0, expected_height: 4.0,
    },
    GeometryCase {
        x: 20.0, y: -4.0, width: 4.0, height: 9.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 21.0, y: -4.0, width: 5.0, height: 10.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 22.0, y: -4.0, width: 6.0, height: 11.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 23.0, y: -4.0, width: 7.0, height: 12.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 24.0, y: -4.0, width: 8.0, height: 13.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 25.0, y: -4.0, width: 9.0, height: 1.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 26.0, y: -4.0, width: 10.0, height: 2.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 27.0, y: -4.0, width: 11.0, height: 3.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 28.0, y: -4.0, width: 12.0, height: 4.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 29.0, y: -4.0, width: 13.0, height: 5.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: -10.0, y: -3.0, width: 14.0, height: 6.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 4.0, expected_height: 3.0,
    },
    GeometryCase {
        x: -9.0, y: -3.0, width: 15.0, height: 7.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 6.0, expected_height: 4.0,
    },
    GeometryCase {
        x: -8.0, y: -3.0, width: 16.0, height: 8.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 8.0, expected_height: 5.0,
    },
    GeometryCase {
        x: -7.0, y: -3.0, width: 17.0, height: 9.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 10.0, expected_height: 6.0,
    },
    GeometryCase {
        x: -6.0, y: -3.0, width: 1.0, height: 10.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: -5.0, y: -3.0, width: 2.0, height: 11.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: -4.0, y: -3.0, width: 3.0, height: 12.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: -3.0, y: -3.0, width: 4.0, height: 13.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 1.0, expected_height: 10.0,
    },
    GeometryCase {
        x: -2.0, y: -3.0, width: 5.0, height: 1.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: -1.0, y: -3.0, width: 6.0, height: 2.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 0.0, y: -3.0, width: 7.0, height: 3.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 1.0, y: -3.0, width: 8.0, height: 4.0,
        expected_x: 1.0, expected_y: 0.0, expected_width: 8.0, expected_height: 1.0,
    },
    GeometryCase {
        x: 2.0, y: -3.0, width: 9.0, height: 5.0,
        expected_x: 2.0, expected_y: 0.0, expected_width: 9.0, expected_height: 2.0,
    },
    GeometryCase {
        x: 3.0, y: -3.0, width: 10.0, height: 6.0,
        expected_x: 3.0, expected_y: 0.0, expected_width: 10.0, expected_height: 3.0,
    },
    GeometryCase {
        x: 4.0, y: -3.0, width: 11.0, height: 7.0,
        expected_x: 4.0, expected_y: 0.0, expected_width: 11.0, expected_height: 4.0,
    },
    GeometryCase {
        x: 5.0, y: -3.0, width: 12.0, height: 8.0,
        expected_x: 5.0, expected_y: 0.0, expected_width: 12.0, expected_height: 5.0,
    },
    GeometryCase {
        x: 6.0, y: -3.0, width: 13.0, height: 9.0,
        expected_x: 6.0, expected_y: 0.0, expected_width: 13.0, expected_height: 6.0,
    },
    GeometryCase {
        x: 7.0, y: -3.0, width: 14.0, height: 10.0,
        expected_x: 7.0, expected_y: 0.0, expected_width: 13.0, expected_height: 7.0,
    },
    GeometryCase {
        x: 8.0, y: -3.0, width: 15.0, height: 11.0,
        expected_x: 8.0, expected_y: 0.0, expected_width: 12.0, expected_height: 8.0,
    },
    GeometryCase {
        x: 9.0, y: -3.0, width: 16.0, height: 12.0,
        expected_x: 9.0, expected_y: 0.0, expected_width: 11.0, expected_height: 9.0,
    },
    GeometryCase {
        x: 10.0, y: -3.0, width: 17.0, height: 13.0,
        expected_x: 10.0, expected_y: 0.0, expected_width: 10.0, expected_height: 10.0,
    },
    GeometryCase {
        x: 11.0, y: -3.0, width: 1.0, height: 1.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 12.0, y: -3.0, width: 2.0, height: 2.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 13.0, y: -3.0, width: 3.0, height: 3.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 14.0, y: -3.0, width: 4.0, height: 4.0,
        expected_x: 14.0, expected_y: 0.0, expected_width: 4.0, expected_height: 1.0,
    },
    GeometryCase {
        x: 15.0, y: -3.0, width: 5.0, height: 5.0,
        expected_x: 15.0, expected_y: 0.0, expected_width: 5.0, expected_height: 2.0,
    },
    GeometryCase {
        x: 16.0, y: -3.0, width: 6.0, height: 6.0,
        expected_x: 16.0, expected_y: 0.0, expected_width: 4.0, expected_height: 3.0,
    },
    GeometryCase {
        x: 17.0, y: -3.0, width: 7.0, height: 7.0,
        expected_x: 17.0, expected_y: 0.0, expected_width: 3.0, expected_height: 4.0,
    },
    GeometryCase {
        x: 18.0, y: -3.0, width: 8.0, height: 8.0,
        expected_x: 18.0, expected_y: 0.0, expected_width: 2.0, expected_height: 5.0,
    },
    GeometryCase {
        x: 19.0, y: -3.0, width: 9.0, height: 9.0,
        expected_x: 19.0, expected_y: 0.0, expected_width: 1.0, expected_height: 6.0,
    },
    GeometryCase {
        x: 20.0, y: -3.0, width: 10.0, height: 10.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 21.0, y: -3.0, width: 11.0, height: 11.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 22.0, y: -3.0, width: 12.0, height: 12.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 23.0, y: -3.0, width: 13.0, height: 13.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 24.0, y: -3.0, width: 14.0, height: 1.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 25.0, y: -3.0, width: 15.0, height: 2.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 26.0, y: -3.0, width: 16.0, height: 3.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 27.0, y: -3.0, width: 17.0, height: 4.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 28.0, y: -3.0, width: 1.0, height: 5.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 29.0, y: -3.0, width: 2.0, height: 6.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: -10.0, y: -2.0, width: 3.0, height: 7.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: -9.0, y: -2.0, width: 4.0, height: 8.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: -8.0, y: -2.0, width: 5.0, height: 9.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: -7.0, y: -2.0, width: 6.0, height: 10.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: -6.0, y: -2.0, width: 7.0, height: 11.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 1.0, expected_height: 9.0,
    },
    GeometryCase {
        x: -5.0, y: -2.0, width: 8.0, height: 12.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 3.0, expected_height: 10.0,
    },
    GeometryCase {
        x: -4.0, y: -2.0, width: 9.0, height: 13.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 5.0, expected_height: 11.0,
    },
    GeometryCase {
        x: -3.0, y: -2.0, width: 10.0, height: 1.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: -2.0, y: -2.0, width: 11.0, height: 2.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: -1.0, y: -2.0, width: 12.0, height: 3.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 11.0, expected_height: 1.0,
    },
    GeometryCase {
        x: 0.0, y: -2.0, width: 13.0, height: 4.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 13.0, expected_height: 2.0,
    },
    GeometryCase {
        x: 1.0, y: -2.0, width: 14.0, height: 5.0,
        expected_x: 1.0, expected_y: 0.0, expected_width: 14.0, expected_height: 3.0,
    },
    GeometryCase {
        x: 2.0, y: -2.0, width: 15.0, height: 6.0,
        expected_x: 2.0, expected_y: 0.0, expected_width: 15.0, expected_height: 4.0,
    },
    GeometryCase {
        x: 3.0, y: -2.0, width: 16.0, height: 7.0,
        expected_x: 3.0, expected_y: 0.0, expected_width: 16.0, expected_height: 5.0,
    },
    GeometryCase {
        x: 4.0, y: -2.0, width: 17.0, height: 8.0,
        expected_x: 4.0, expected_y: 0.0, expected_width: 16.0, expected_height: 6.0,
    },
    GeometryCase {
        x: 5.0, y: -2.0, width: 1.0, height: 9.0,
        expected_x: 5.0, expected_y: 0.0, expected_width: 1.0, expected_height: 7.0,
    },
    GeometryCase {
        x: 6.0, y: -2.0, width: 2.0, height: 10.0,
        expected_x: 6.0, expected_y: 0.0, expected_width: 2.0, expected_height: 8.0,
    },
    GeometryCase {
        x: 7.0, y: -2.0, width: 3.0, height: 11.0,
        expected_x: 7.0, expected_y: 0.0, expected_width: 3.0, expected_height: 9.0,
    },
    GeometryCase {
        x: 8.0, y: -2.0, width: 4.0, height: 12.0,
        expected_x: 8.0, expected_y: 0.0, expected_width: 4.0, expected_height: 10.0,
    },
    GeometryCase {
        x: 9.0, y: -2.0, width: 5.0, height: 13.0,
        expected_x: 9.0, expected_y: 0.0, expected_width: 5.0, expected_height: 11.0,
    },
    GeometryCase {
        x: 10.0, y: -2.0, width: 6.0, height: 1.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 11.0, y: -2.0, width: 7.0, height: 2.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 12.0, y: -2.0, width: 8.0, height: 3.0,
        expected_x: 12.0, expected_y: 0.0, expected_width: 8.0, expected_height: 1.0,
    },
    GeometryCase {
        x: 13.0, y: -2.0, width: 9.0, height: 4.0,
        expected_x: 13.0, expected_y: 0.0, expected_width: 7.0, expected_height: 2.0,
    },
    GeometryCase {
        x: 14.0, y: -2.0, width: 10.0, height: 5.0,
        expected_x: 14.0, expected_y: 0.0, expected_width: 6.0, expected_height: 3.0,
    },
    GeometryCase {
        x: 15.0, y: -2.0, width: 11.0, height: 6.0,
        expected_x: 15.0, expected_y: 0.0, expected_width: 5.0, expected_height: 4.0,
    },
    GeometryCase {
        x: 16.0, y: -2.0, width: 12.0, height: 7.0,
        expected_x: 16.0, expected_y: 0.0, expected_width: 4.0, expected_height: 5.0,
    },
    GeometryCase {
        x: 17.0, y: -2.0, width: 13.0, height: 8.0,
        expected_x: 17.0, expected_y: 0.0, expected_width: 3.0, expected_height: 6.0,
    },
    GeometryCase {
        x: 18.0, y: -2.0, width: 14.0, height: 9.0,
        expected_x: 18.0, expected_y: 0.0, expected_width: 2.0, expected_height: 7.0,
    },
    GeometryCase {
        x: 19.0, y: -2.0, width: 15.0, height: 10.0,
        expected_x: 19.0, expected_y: 0.0, expected_width: 1.0, expected_height: 8.0,
    },
    GeometryCase {
        x: 20.0, y: -2.0, width: 16.0, height: 11.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 21.0, y: -2.0, width: 17.0, height: 12.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 22.0, y: -2.0, width: 1.0, height: 13.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 23.0, y: -2.0, width: 2.0, height: 1.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 24.0, y: -2.0, width: 3.0, height: 2.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 25.0, y: -2.0, width: 4.0, height: 3.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 26.0, y: -2.0, width: 5.0, height: 4.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 27.0, y: -2.0, width: 6.0, height: 5.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 28.0, y: -2.0, width: 7.0, height: 6.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 29.0, y: -2.0, width: 8.0, height: 7.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: -10.0, y: -1.0, width: 9.0, height: 8.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: -9.0, y: -1.0, width: 10.0, height: 9.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 1.0, expected_height: 8.0,
    },
    GeometryCase {
        x: -8.0, y: -1.0, width: 11.0, height: 10.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 3.0, expected_height: 9.0,
    },
    GeometryCase {
        x: -7.0, y: -1.0, width: 12.0, height: 11.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 5.0, expected_height: 10.0,
    },
    GeometryCase {
        x: -6.0, y: -1.0, width: 13.0, height: 12.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 7.0, expected_height: 11.0,
    },
    GeometryCase {
        x: -5.0, y: -1.0, width: 14.0, height: 13.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 9.0, expected_height: 12.0,
    },
    GeometryCase {
        x: -4.0, y: -1.0, width: 15.0, height: 1.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: -3.0, y: -1.0, width: 16.0, height: 2.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 13.0, expected_height: 1.0,
    },
    GeometryCase {
        x: -2.0, y: -1.0, width: 17.0, height: 3.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 15.0, expected_height: 2.0,
    },
    GeometryCase {
        x: -1.0, y: -1.0, width: 1.0, height: 4.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 0.0, y: -1.0, width: 2.0, height: 5.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 2.0, expected_height: 4.0,
    },
    GeometryCase {
        x: 1.0, y: -1.0, width: 3.0, height: 6.0,
        expected_x: 1.0, expected_y: 0.0, expected_width: 3.0, expected_height: 5.0,
    },
    GeometryCase {
        x: 2.0, y: -1.0, width: 4.0, height: 7.0,
        expected_x: 2.0, expected_y: 0.0, expected_width: 4.0, expected_height: 6.0,
    },
    GeometryCase {
        x: 3.0, y: -1.0, width: 5.0, height: 8.0,
        expected_x: 3.0, expected_y: 0.0, expected_width: 5.0, expected_height: 7.0,
    },
    GeometryCase {
        x: 4.0, y: -1.0, width: 6.0, height: 9.0,
        expected_x: 4.0, expected_y: 0.0, expected_width: 6.0, expected_height: 8.0,
    },
    GeometryCase {
        x: 5.0, y: -1.0, width: 7.0, height: 10.0,
        expected_x: 5.0, expected_y: 0.0, expected_width: 7.0, expected_height: 9.0,
    },
    GeometryCase {
        x: 6.0, y: -1.0, width: 8.0, height: 11.0,
        expected_x: 6.0, expected_y: 0.0, expected_width: 8.0, expected_height: 10.0,
    },
    GeometryCase {
        x: 7.0, y: -1.0, width: 9.0, height: 12.0,
        expected_x: 7.0, expected_y: 0.0, expected_width: 9.0, expected_height: 11.0,
    },
    GeometryCase {
        x: 8.0, y: -1.0, width: 10.0, height: 13.0,
        expected_x: 8.0, expected_y: 0.0, expected_width: 10.0, expected_height: 12.0,
    },
    GeometryCase {
        x: 9.0, y: -1.0, width: 11.0, height: 1.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 10.0, y: -1.0, width: 12.0, height: 2.0,
        expected_x: 10.0, expected_y: 0.0, expected_width: 10.0, expected_height: 1.0,
    },
    GeometryCase {
        x: 11.0, y: -1.0, width: 13.0, height: 3.0,
        expected_x: 11.0, expected_y: 0.0, expected_width: 9.0, expected_height: 2.0,
    },
    GeometryCase {
        x: 12.0, y: -1.0, width: 14.0, height: 4.0,
        expected_x: 12.0, expected_y: 0.0, expected_width: 8.0, expected_height: 3.0,
    },
    GeometryCase {
        x: 13.0, y: -1.0, width: 15.0, height: 5.0,
        expected_x: 13.0, expected_y: 0.0, expected_width: 7.0, expected_height: 4.0,
    },
    GeometryCase {
        x: 14.0, y: -1.0, width: 16.0, height: 6.0,
        expected_x: 14.0, expected_y: 0.0, expected_width: 6.0, expected_height: 5.0,
    },
    GeometryCase {
        x: 15.0, y: -1.0, width: 17.0, height: 7.0,
        expected_x: 15.0, expected_y: 0.0, expected_width: 5.0, expected_height: 6.0,
    },
    GeometryCase {
        x: 16.0, y: -1.0, width: 1.0, height: 8.0,
        expected_x: 16.0, expected_y: 0.0, expected_width: 1.0, expected_height: 7.0,
    },
    GeometryCase {
        x: 17.0, y: -1.0, width: 2.0, height: 9.0,
        expected_x: 17.0, expected_y: 0.0, expected_width: 2.0, expected_height: 8.0,
    },
    GeometryCase {
        x: 18.0, y: -1.0, width: 3.0, height: 10.0,
        expected_x: 18.0, expected_y: 0.0, expected_width: 2.0, expected_height: 9.0,
    },
    GeometryCase {
        x: 19.0, y: -1.0, width: 4.0, height: 11.0,
        expected_x: 19.0, expected_y: 0.0, expected_width: 1.0, expected_height: 10.0,
    },
    GeometryCase {
        x: 20.0, y: -1.0, width: 5.0, height: 12.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 21.0, y: -1.0, width: 6.0, height: 13.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 22.0, y: -1.0, width: 7.0, height: 1.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 23.0, y: -1.0, width: 8.0, height: 2.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 24.0, y: -1.0, width: 9.0, height: 3.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 25.0, y: -1.0, width: 10.0, height: 4.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 26.0, y: -1.0, width: 11.0, height: 5.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 27.0, y: -1.0, width: 12.0, height: 6.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 28.0, y: -1.0, width: 13.0, height: 7.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 29.0, y: -1.0, width: 14.0, height: 8.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: -10.0, y: 0.0, width: 15.0, height: 9.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 5.0, expected_height: 9.0,
    },
    GeometryCase {
        x: -9.0, y: 0.0, width: 16.0, height: 10.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 7.0, expected_height: 10.0,
    },
    GeometryCase {
        x: -8.0, y: 0.0, width: 17.0, height: 11.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 9.0, expected_height: 11.0,
    },
    GeometryCase {
        x: -7.0, y: 0.0, width: 1.0, height: 12.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: -6.0, y: 0.0, width: 2.0, height: 13.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: -5.0, y: 0.0, width: 3.0, height: 1.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: -4.0, y: 0.0, width: 4.0, height: 2.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: -3.0, y: 0.0, width: 5.0, height: 3.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 2.0, expected_height: 3.0,
    },
    GeometryCase {
        x: -2.0, y: 0.0, width: 6.0, height: 4.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 4.0, expected_height: 4.0,
    },
    GeometryCase {
        x: -1.0, y: 0.0, width: 7.0, height: 5.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 6.0, expected_height: 5.0,
    },
    GeometryCase {
        x: 0.0, y: 0.0, width: 8.0, height: 6.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 8.0, expected_height: 6.0,
    },
    GeometryCase {
        x: 1.0, y: 0.0, width: 9.0, height: 7.0,
        expected_x: 1.0, expected_y: 0.0, expected_width: 9.0, expected_height: 7.0,
    },
    GeometryCase {
        x: 2.0, y: 0.0, width: 10.0, height: 8.0,
        expected_x: 2.0, expected_y: 0.0, expected_width: 10.0, expected_height: 8.0,
    },
    GeometryCase {
        x: 3.0, y: 0.0, width: 11.0, height: 9.0,
        expected_x: 3.0, expected_y: 0.0, expected_width: 11.0, expected_height: 9.0,
    },
    GeometryCase {
        x: 4.0, y: 0.0, width: 12.0, height: 10.0,
        expected_x: 4.0, expected_y: 0.0, expected_width: 12.0, expected_height: 10.0,
    },
    GeometryCase {
        x: 5.0, y: 0.0, width: 13.0, height: 11.0,
        expected_x: 5.0, expected_y: 0.0, expected_width: 13.0, expected_height: 11.0,
    },
    GeometryCase {
        x: 6.0, y: 0.0, width: 14.0, height: 12.0,
        expected_x: 6.0, expected_y: 0.0, expected_width: 14.0, expected_height: 12.0,
    },
    GeometryCase {
        x: 7.0, y: 0.0, width: 15.0, height: 13.0,
        expected_x: 7.0, expected_y: 0.0, expected_width: 13.0, expected_height: 13.0,
    },
    GeometryCase {
        x: 8.0, y: 0.0, width: 16.0, height: 1.0,
        expected_x: 8.0, expected_y: 0.0, expected_width: 12.0, expected_height: 1.0,
    },
    GeometryCase {
        x: 9.0, y: 0.0, width: 17.0, height: 2.0,
        expected_x: 9.0, expected_y: 0.0, expected_width: 11.0, expected_height: 2.0,
    },
    GeometryCase {
        x: 10.0, y: 0.0, width: 1.0, height: 3.0,
        expected_x: 10.0, expected_y: 0.0, expected_width: 1.0, expected_height: 3.0,
    },
    GeometryCase {
        x: 11.0, y: 0.0, width: 2.0, height: 4.0,
        expected_x: 11.0, expected_y: 0.0, expected_width: 2.0, expected_height: 4.0,
    },
    GeometryCase {
        x: 12.0, y: 0.0, width: 3.0, height: 5.0,
        expected_x: 12.0, expected_y: 0.0, expected_width: 3.0, expected_height: 5.0,
    },
    GeometryCase {
        x: 13.0, y: 0.0, width: 4.0, height: 6.0,
        expected_x: 13.0, expected_y: 0.0, expected_width: 4.0, expected_height: 6.0,
    },
    GeometryCase {
        x: 14.0, y: 0.0, width: 5.0, height: 7.0,
        expected_x: 14.0, expected_y: 0.0, expected_width: 5.0, expected_height: 7.0,
    },
    GeometryCase {
        x: 15.0, y: 0.0, width: 6.0, height: 8.0,
        expected_x: 15.0, expected_y: 0.0, expected_width: 5.0, expected_height: 8.0,
    },
    GeometryCase {
        x: 16.0, y: 0.0, width: 7.0, height: 9.0,
        expected_x: 16.0, expected_y: 0.0, expected_width: 4.0, expected_height: 9.0,
    },
    GeometryCase {
        x: 17.0, y: 0.0, width: 8.0, height: 10.0,
        expected_x: 17.0, expected_y: 0.0, expected_width: 3.0, expected_height: 10.0,
    },
    GeometryCase {
        x: 18.0, y: 0.0, width: 9.0, height: 11.0,
        expected_x: 18.0, expected_y: 0.0, expected_width: 2.0, expected_height: 11.0,
    },
    GeometryCase {
        x: 19.0, y: 0.0, width: 10.0, height: 12.0,
        expected_x: 19.0, expected_y: 0.0, expected_width: 1.0, expected_height: 12.0,
    },
    GeometryCase {
        x: 20.0, y: 0.0, width: 11.0, height: 13.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 21.0, y: 0.0, width: 12.0, height: 1.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 22.0, y: 0.0, width: 13.0, height: 2.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 23.0, y: 0.0, width: 14.0, height: 3.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 24.0, y: 0.0, width: 15.0, height: 4.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 25.0, y: 0.0, width: 16.0, height: 5.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 26.0, y: 0.0, width: 17.0, height: 6.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 27.0, y: 0.0, width: 1.0, height: 7.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 28.0, y: 0.0, width: 2.0, height: 8.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 29.0, y: 0.0, width: 3.0, height: 9.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: -10.0, y: 1.0, width: 4.0, height: 10.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: -9.0, y: 1.0, width: 5.0, height: 11.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: -8.0, y: 1.0, width: 6.0, height: 12.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: -7.0, y: 1.0, width: 7.0, height: 13.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: -6.0, y: 1.0, width: 8.0, height: 1.0,
        expected_x: 0.0, expected_y: 1.0, expected_width: 2.0, expected_height: 1.0,
    },
    GeometryCase {
        x: -5.0, y: 1.0, width: 9.0, height: 2.0,
        expected_x: 0.0, expected_y: 1.0, expected_width: 4.0, expected_height: 2.0,
    },
    GeometryCase {
        x: -4.0, y: 1.0, width: 10.0, height: 3.0,
        expected_x: 0.0, expected_y: 1.0, expected_width: 6.0, expected_height: 3.0,
    },
    GeometryCase {
        x: -3.0, y: 1.0, width: 11.0, height: 4.0,
        expected_x: 0.0, expected_y: 1.0, expected_width: 8.0, expected_height: 4.0,
    },
    GeometryCase {
        x: -2.0, y: 1.0, width: 12.0, height: 5.0,
        expected_x: 0.0, expected_y: 1.0, expected_width: 10.0, expected_height: 5.0,
    },
    GeometryCase {
        x: -1.0, y: 1.0, width: 13.0, height: 6.0,
        expected_x: 0.0, expected_y: 1.0, expected_width: 12.0, expected_height: 6.0,
    },
    GeometryCase {
        x: 0.0, y: 1.0, width: 14.0, height: 7.0,
        expected_x: 0.0, expected_y: 1.0, expected_width: 14.0, expected_height: 7.0,
    },
    GeometryCase {
        x: 1.0, y: 1.0, width: 15.0, height: 8.0,
        expected_x: 1.0, expected_y: 1.0, expected_width: 15.0, expected_height: 8.0,
    },
    GeometryCase {
        x: 2.0, y: 1.0, width: 16.0, height: 9.0,
        expected_x: 2.0, expected_y: 1.0, expected_width: 16.0, expected_height: 9.0,
    },
    GeometryCase {
        x: 3.0, y: 1.0, width: 17.0, height: 10.0,
        expected_x: 3.0, expected_y: 1.0, expected_width: 17.0, expected_height: 10.0,
    },
    GeometryCase {
        x: 4.0, y: 1.0, width: 1.0, height: 11.0,
        expected_x: 4.0, expected_y: 1.0, expected_width: 1.0, expected_height: 11.0,
    },
    GeometryCase {
        x: 5.0, y: 1.0, width: 2.0, height: 12.0,
        expected_x: 5.0, expected_y: 1.0, expected_width: 2.0, expected_height: 12.0,
    },
    GeometryCase {
        x: 6.0, y: 1.0, width: 3.0, height: 13.0,
        expected_x: 6.0, expected_y: 1.0, expected_width: 3.0, expected_height: 13.0,
    },
    GeometryCase {
        x: 7.0, y: 1.0, width: 4.0, height: 1.0,
        expected_x: 7.0, expected_y: 1.0, expected_width: 4.0, expected_height: 1.0,
    },
    GeometryCase {
        x: 8.0, y: 1.0, width: 5.0, height: 2.0,
        expected_x: 8.0, expected_y: 1.0, expected_width: 5.0, expected_height: 2.0,
    },
    GeometryCase {
        x: 9.0, y: 1.0, width: 6.0, height: 3.0,
        expected_x: 9.0, expected_y: 1.0, expected_width: 6.0, expected_height: 3.0,
    },
    GeometryCase {
        x: 10.0, y: 1.0, width: 7.0, height: 4.0,
        expected_x: 10.0, expected_y: 1.0, expected_width: 7.0, expected_height: 4.0,
    },
    GeometryCase {
        x: 11.0, y: 1.0, width: 8.0, height: 5.0,
        expected_x: 11.0, expected_y: 1.0, expected_width: 8.0, expected_height: 5.0,
    },
    GeometryCase {
        x: 12.0, y: 1.0, width: 9.0, height: 6.0,
        expected_x: 12.0, expected_y: 1.0, expected_width: 8.0, expected_height: 6.0,
    },
    GeometryCase {
        x: 13.0, y: 1.0, width: 10.0, height: 7.0,
        expected_x: 13.0, expected_y: 1.0, expected_width: 7.0, expected_height: 7.0,
    },
    GeometryCase {
        x: 14.0, y: 1.0, width: 11.0, height: 8.0,
        expected_x: 14.0, expected_y: 1.0, expected_width: 6.0, expected_height: 8.0,
    },
    GeometryCase {
        x: 15.0, y: 1.0, width: 12.0, height: 9.0,
        expected_x: 15.0, expected_y: 1.0, expected_width: 5.0, expected_height: 9.0,
    },
    GeometryCase {
        x: 16.0, y: 1.0, width: 13.0, height: 10.0,
        expected_x: 16.0, expected_y: 1.0, expected_width: 4.0, expected_height: 10.0,
    },
    GeometryCase {
        x: 17.0, y: 1.0, width: 14.0, height: 11.0,
        expected_x: 17.0, expected_y: 1.0, expected_width: 3.0, expected_height: 11.0,
    },
    GeometryCase {
        x: 18.0, y: 1.0, width: 15.0, height: 12.0,
        expected_x: 18.0, expected_y: 1.0, expected_width: 2.0, expected_height: 12.0,
    },
    GeometryCase {
        x: 19.0, y: 1.0, width: 16.0, height: 13.0,
        expected_x: 19.0, expected_y: 1.0, expected_width: 1.0, expected_height: 13.0,
    },
    GeometryCase {
        x: 20.0, y: 1.0, width: 17.0, height: 1.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 21.0, y: 1.0, width: 1.0, height: 2.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 22.0, y: 1.0, width: 2.0, height: 3.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 23.0, y: 1.0, width: 3.0, height: 4.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 24.0, y: 1.0, width: 4.0, height: 5.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 25.0, y: 1.0, width: 5.0, height: 6.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 26.0, y: 1.0, width: 6.0, height: 7.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 27.0, y: 1.0, width: 7.0, height: 8.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 28.0, y: 1.0, width: 8.0, height: 9.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 29.0, y: 1.0, width: 9.0, height: 10.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: -10.0, y: 2.0, width: 10.0, height: 11.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: -9.0, y: 2.0, width: 11.0, height: 12.0,
        expected_x: 0.0, expected_y: 2.0, expected_width: 2.0, expected_height: 12.0,
    },
    GeometryCase {
        x: -8.0, y: 2.0, width: 12.0, height: 13.0,
        expected_x: 0.0, expected_y: 2.0, expected_width: 4.0, expected_height: 13.0,
    },
    GeometryCase {
        x: -7.0, y: 2.0, width: 13.0, height: 1.0,
        expected_x: 0.0, expected_y: 2.0, expected_width: 6.0, expected_height: 1.0,
    },
    GeometryCase {
        x: -6.0, y: 2.0, width: 14.0, height: 2.0,
        expected_x: 0.0, expected_y: 2.0, expected_width: 8.0, expected_height: 2.0,
    },
    GeometryCase {
        x: -5.0, y: 2.0, width: 15.0, height: 3.0,
        expected_x: 0.0, expected_y: 2.0, expected_width: 10.0, expected_height: 3.0,
    },
    GeometryCase {
        x: -4.0, y: 2.0, width: 16.0, height: 4.0,
        expected_x: 0.0, expected_y: 2.0, expected_width: 12.0, expected_height: 4.0,
    },
    GeometryCase {
        x: -3.0, y: 2.0, width: 17.0, height: 5.0,
        expected_x: 0.0, expected_y: 2.0, expected_width: 14.0, expected_height: 5.0,
    },
    GeometryCase {
        x: -2.0, y: 2.0, width: 1.0, height: 6.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: -1.0, y: 2.0, width: 2.0, height: 7.0,
        expected_x: 0.0, expected_y: 2.0, expected_width: 1.0, expected_height: 7.0,
    },
    GeometryCase {
        x: 0.0, y: 2.0, width: 3.0, height: 8.0,
        expected_x: 0.0, expected_y: 2.0, expected_width: 3.0, expected_height: 8.0,
    },
    GeometryCase {
        x: 1.0, y: 2.0, width: 4.0, height: 9.0,
        expected_x: 1.0, expected_y: 2.0, expected_width: 4.0, expected_height: 9.0,
    },
    GeometryCase {
        x: 2.0, y: 2.0, width: 5.0, height: 10.0,
        expected_x: 2.0, expected_y: 2.0, expected_width: 5.0, expected_height: 10.0,
    },
    GeometryCase {
        x: 3.0, y: 2.0, width: 6.0, height: 11.0,
        expected_x: 3.0, expected_y: 2.0, expected_width: 6.0, expected_height: 11.0,
    },
    GeometryCase {
        x: 4.0, y: 2.0, width: 7.0, height: 12.0,
        expected_x: 4.0, expected_y: 2.0, expected_width: 7.0, expected_height: 12.0,
    },
    GeometryCase {
        x: 5.0, y: 2.0, width: 8.0, height: 13.0,
        expected_x: 5.0, expected_y: 2.0, expected_width: 8.0, expected_height: 13.0,
    },
    GeometryCase {
        x: 6.0, y: 2.0, width: 9.0, height: 1.0,
        expected_x: 6.0, expected_y: 2.0, expected_width: 9.0, expected_height: 1.0,
    },
    GeometryCase {
        x: 7.0, y: 2.0, width: 10.0, height: 2.0,
        expected_x: 7.0, expected_y: 2.0, expected_width: 10.0, expected_height: 2.0,
    },
    GeometryCase {
        x: 8.0, y: 2.0, width: 11.0, height: 3.0,
        expected_x: 8.0, expected_y: 2.0, expected_width: 11.0, expected_height: 3.0,
    },
    GeometryCase {
        x: 9.0, y: 2.0, width: 12.0, height: 4.0,
        expected_x: 9.0, expected_y: 2.0, expected_width: 11.0, expected_height: 4.0,
    },
    GeometryCase {
        x: 10.0, y: 2.0, width: 13.0, height: 5.0,
        expected_x: 10.0, expected_y: 2.0, expected_width: 10.0, expected_height: 5.0,
    },
    GeometryCase {
        x: 11.0, y: 2.0, width: 14.0, height: 6.0,
        expected_x: 11.0, expected_y: 2.0, expected_width: 9.0, expected_height: 6.0,
    },
    GeometryCase {
        x: 12.0, y: 2.0, width: 15.0, height: 7.0,
        expected_x: 12.0, expected_y: 2.0, expected_width: 8.0, expected_height: 7.0,
    },
    GeometryCase {
        x: 13.0, y: 2.0, width: 16.0, height: 8.0,
        expected_x: 13.0, expected_y: 2.0, expected_width: 7.0, expected_height: 8.0,
    },
    GeometryCase {
        x: 14.0, y: 2.0, width: 17.0, height: 9.0,
        expected_x: 14.0, expected_y: 2.0, expected_width: 6.0, expected_height: 9.0,
    },
    GeometryCase {
        x: 15.0, y: 2.0, width: 1.0, height: 10.0,
        expected_x: 15.0, expected_y: 2.0, expected_width: 1.0, expected_height: 10.0,
    },
    GeometryCase {
        x: 16.0, y: 2.0, width: 2.0, height: 11.0,
        expected_x: 16.0, expected_y: 2.0, expected_width: 2.0, expected_height: 11.0,
    },
    GeometryCase {
        x: 17.0, y: 2.0, width: 3.0, height: 12.0,
        expected_x: 17.0, expected_y: 2.0, expected_width: 3.0, expected_height: 12.0,
    },
    GeometryCase {
        x: 18.0, y: 2.0, width: 4.0, height: 13.0,
        expected_x: 18.0, expected_y: 2.0, expected_width: 2.0, expected_height: 13.0,
    },
    GeometryCase {
        x: 19.0, y: 2.0, width: 5.0, height: 1.0,
        expected_x: 19.0, expected_y: 2.0, expected_width: 1.0, expected_height: 1.0,
    },
    GeometryCase {
        x: 20.0, y: 2.0, width: 6.0, height: 2.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 21.0, y: 2.0, width: 7.0, height: 3.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 22.0, y: 2.0, width: 8.0, height: 4.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 23.0, y: 2.0, width: 9.0, height: 5.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 24.0, y: 2.0, width: 10.0, height: 6.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 25.0, y: 2.0, width: 11.0, height: 7.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 26.0, y: 2.0, width: 12.0, height: 8.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 27.0, y: 2.0, width: 13.0, height: 9.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 28.0, y: 2.0, width: 14.0, height: 10.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 29.0, y: 2.0, width: 15.0, height: 11.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: -10.0, y: 3.0, width: 16.0, height: 12.0,
        expected_x: 0.0, expected_y: 3.0, expected_width: 6.0, expected_height: 12.0,
    },
    GeometryCase {
        x: -9.0, y: 3.0, width: 17.0, height: 13.0,
        expected_x: 0.0, expected_y: 3.0, expected_width: 8.0, expected_height: 13.0,
    },
    GeometryCase {
        x: -8.0, y: 3.0, width: 1.0, height: 1.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: -7.0, y: 3.0, width: 2.0, height: 2.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: -6.0, y: 3.0, width: 3.0, height: 3.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: -5.0, y: 3.0, width: 4.0, height: 4.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: -4.0, y: 3.0, width: 5.0, height: 5.0,
        expected_x: 0.0, expected_y: 3.0, expected_width: 1.0, expected_height: 5.0,
    },
    GeometryCase {
        x: -3.0, y: 3.0, width: 6.0, height: 6.0,
        expected_x: 0.0, expected_y: 3.0, expected_width: 3.0, expected_height: 6.0,
    },
    GeometryCase {
        x: -2.0, y: 3.0, width: 7.0, height: 7.0,
        expected_x: 0.0, expected_y: 3.0, expected_width: 5.0, expected_height: 7.0,
    },
    GeometryCase {
        x: -1.0, y: 3.0, width: 8.0, height: 8.0,
        expected_x: 0.0, expected_y: 3.0, expected_width: 7.0, expected_height: 8.0,
    },
    GeometryCase {
        x: 0.0, y: 3.0, width: 9.0, height: 9.0,
        expected_x: 0.0, expected_y: 3.0, expected_width: 9.0, expected_height: 9.0,
    },
    GeometryCase {
        x: 1.0, y: 3.0, width: 10.0, height: 10.0,
        expected_x: 1.0, expected_y: 3.0, expected_width: 10.0, expected_height: 10.0,
    },
    GeometryCase {
        x: 2.0, y: 3.0, width: 11.0, height: 11.0,
        expected_x: 2.0, expected_y: 3.0, expected_width: 11.0, expected_height: 11.0,
    },
    GeometryCase {
        x: 3.0, y: 3.0, width: 12.0, height: 12.0,
        expected_x: 3.0, expected_y: 3.0, expected_width: 12.0, expected_height: 12.0,
    },
    GeometryCase {
        x: 4.0, y: 3.0, width: 13.0, height: 13.0,
        expected_x: 4.0, expected_y: 3.0, expected_width: 13.0, expected_height: 13.0,
    },
    GeometryCase {
        x: 5.0, y: 3.0, width: 14.0, height: 1.0,
        expected_x: 5.0, expected_y: 3.0, expected_width: 14.0, expected_height: 1.0,
    },
    GeometryCase {
        x: 6.0, y: 3.0, width: 15.0, height: 2.0,
        expected_x: 6.0, expected_y: 3.0, expected_width: 14.0, expected_height: 2.0,
    },
    GeometryCase {
        x: 7.0, y: 3.0, width: 16.0, height: 3.0,
        expected_x: 7.0, expected_y: 3.0, expected_width: 13.0, expected_height: 3.0,
    },
    GeometryCase {
        x: 8.0, y: 3.0, width: 17.0, height: 4.0,
        expected_x: 8.0, expected_y: 3.0, expected_width: 12.0, expected_height: 4.0,
    },
    GeometryCase {
        x: 9.0, y: 3.0, width: 1.0, height: 5.0,
        expected_x: 9.0, expected_y: 3.0, expected_width: 1.0, expected_height: 5.0,
    },
    GeometryCase {
        x: 10.0, y: 3.0, width: 2.0, height: 6.0,
        expected_x: 10.0, expected_y: 3.0, expected_width: 2.0, expected_height: 6.0,
    },
    GeometryCase {
        x: 11.0, y: 3.0, width: 3.0, height: 7.0,
        expected_x: 11.0, expected_y: 3.0, expected_width: 3.0, expected_height: 7.0,
    },
    GeometryCase {
        x: 12.0, y: 3.0, width: 4.0, height: 8.0,
        expected_x: 12.0, expected_y: 3.0, expected_width: 4.0, expected_height: 8.0,
    },
    GeometryCase {
        x: 13.0, y: 3.0, width: 5.0, height: 9.0,
        expected_x: 13.0, expected_y: 3.0, expected_width: 5.0, expected_height: 9.0,
    },
    GeometryCase {
        x: 14.0, y: 3.0, width: 6.0, height: 10.0,
        expected_x: 14.0, expected_y: 3.0, expected_width: 6.0, expected_height: 10.0,
    },
    GeometryCase {
        x: 15.0, y: 3.0, width: 7.0, height: 11.0,
        expected_x: 15.0, expected_y: 3.0, expected_width: 5.0, expected_height: 11.0,
    },
    GeometryCase {
        x: 16.0, y: 3.0, width: 8.0, height: 12.0,
        expected_x: 16.0, expected_y: 3.0, expected_width: 4.0, expected_height: 12.0,
    },
    GeometryCase {
        x: 17.0, y: 3.0, width: 9.0, height: 13.0,
        expected_x: 17.0, expected_y: 3.0, expected_width: 3.0, expected_height: 13.0,
    },
    GeometryCase {
        x: 18.0, y: 3.0, width: 10.0, height: 1.0,
        expected_x: 18.0, expected_y: 3.0, expected_width: 2.0, expected_height: 1.0,
    },
    GeometryCase {
        x: 19.0, y: 3.0, width: 11.0, height: 2.0,
        expected_x: 19.0, expected_y: 3.0, expected_width: 1.0, expected_height: 2.0,
    },
    GeometryCase {
        x: 20.0, y: 3.0, width: 12.0, height: 3.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 21.0, y: 3.0, width: 13.0, height: 4.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 22.0, y: 3.0, width: 14.0, height: 5.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 23.0, y: 3.0, width: 15.0, height: 6.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 24.0, y: 3.0, width: 16.0, height: 7.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 25.0, y: 3.0, width: 17.0, height: 8.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 26.0, y: 3.0, width: 1.0, height: 9.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 27.0, y: 3.0, width: 2.0, height: 10.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 28.0, y: 3.0, width: 3.0, height: 11.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 29.0, y: 3.0, width: 4.0, height: 12.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: -10.0, y: 4.0, width: 5.0, height: 13.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: -9.0, y: 4.0, width: 6.0, height: 1.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: -8.0, y: 4.0, width: 7.0, height: 2.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: -7.0, y: 4.0, width: 8.0, height: 3.0,
        expected_x: 0.0, expected_y: 4.0, expected_width: 1.0, expected_height: 3.0,
    },
    GeometryCase {
        x: -6.0, y: 4.0, width: 9.0, height: 4.0,
        expected_x: 0.0, expected_y: 4.0, expected_width: 3.0, expected_height: 4.0,
    },
    GeometryCase {
        x: -5.0, y: 4.0, width: 10.0, height: 5.0,
        expected_x: 0.0, expected_y: 4.0, expected_width: 5.0, expected_height: 5.0,
    },
    GeometryCase {
        x: -4.0, y: 4.0, width: 11.0, height: 6.0,
        expected_x: 0.0, expected_y: 4.0, expected_width: 7.0, expected_height: 6.0,
    },
    GeometryCase {
        x: -3.0, y: 4.0, width: 12.0, height: 7.0,
        expected_x: 0.0, expected_y: 4.0, expected_width: 9.0, expected_height: 7.0,
    },
    GeometryCase {
        x: -2.0, y: 4.0, width: 13.0, height: 8.0,
        expected_x: 0.0, expected_y: 4.0, expected_width: 11.0, expected_height: 8.0,
    },
    GeometryCase {
        x: -1.0, y: 4.0, width: 14.0, height: 9.0,
        expected_x: 0.0, expected_y: 4.0, expected_width: 13.0, expected_height: 9.0,
    },
    GeometryCase {
        x: 0.0, y: 4.0, width: 15.0, height: 10.0,
        expected_x: 0.0, expected_y: 4.0, expected_width: 15.0, expected_height: 10.0,
    },
    GeometryCase {
        x: 1.0, y: 4.0, width: 16.0, height: 11.0,
        expected_x: 1.0, expected_y: 4.0, expected_width: 16.0, expected_height: 11.0,
    },
    GeometryCase {
        x: 2.0, y: 4.0, width: 17.0, height: 12.0,
        expected_x: 2.0, expected_y: 4.0, expected_width: 17.0, expected_height: 12.0,
    },
    GeometryCase {
        x: 3.0, y: 4.0, width: 1.0, height: 13.0,
        expected_x: 3.0, expected_y: 4.0, expected_width: 1.0, expected_height: 12.0,
    },
    GeometryCase {
        x: 4.0, y: 4.0, width: 2.0, height: 1.0,
        expected_x: 4.0, expected_y: 4.0, expected_width: 2.0, expected_height: 1.0,
    },
    GeometryCase {
        x: 5.0, y: 4.0, width: 3.0, height: 2.0,
        expected_x: 5.0, expected_y: 4.0, expected_width: 3.0, expected_height: 2.0,
    },
    GeometryCase {
        x: 6.0, y: 4.0, width: 4.0, height: 3.0,
        expected_x: 6.0, expected_y: 4.0, expected_width: 4.0, expected_height: 3.0,
    },
    GeometryCase {
        x: 7.0, y: 4.0, width: 5.0, height: 4.0,
        expected_x: 7.0, expected_y: 4.0, expected_width: 5.0, expected_height: 4.0,
    },
    GeometryCase {
        x: 8.0, y: 4.0, width: 6.0, height: 5.0,
        expected_x: 8.0, expected_y: 4.0, expected_width: 6.0, expected_height: 5.0,
    },
    GeometryCase {
        x: 9.0, y: 4.0, width: 7.0, height: 6.0,
        expected_x: 9.0, expected_y: 4.0, expected_width: 7.0, expected_height: 6.0,
    },
    GeometryCase {
        x: 10.0, y: 4.0, width: 8.0, height: 7.0,
        expected_x: 10.0, expected_y: 4.0, expected_width: 8.0, expected_height: 7.0,
    },
    GeometryCase {
        x: 11.0, y: 4.0, width: 9.0, height: 8.0,
        expected_x: 11.0, expected_y: 4.0, expected_width: 9.0, expected_height: 8.0,
    },
    GeometryCase {
        x: 12.0, y: 4.0, width: 10.0, height: 9.0,
        expected_x: 12.0, expected_y: 4.0, expected_width: 8.0, expected_height: 9.0,
    },
    GeometryCase {
        x: 13.0, y: 4.0, width: 11.0, height: 10.0,
        expected_x: 13.0, expected_y: 4.0, expected_width: 7.0, expected_height: 10.0,
    },
    GeometryCase {
        x: 14.0, y: 4.0, width: 12.0, height: 11.0,
        expected_x: 14.0, expected_y: 4.0, expected_width: 6.0, expected_height: 11.0,
    },
    GeometryCase {
        x: 15.0, y: 4.0, width: 13.0, height: 12.0,
        expected_x: 15.0, expected_y: 4.0, expected_width: 5.0, expected_height: 12.0,
    },
    GeometryCase {
        x: 16.0, y: 4.0, width: 14.0, height: 13.0,
        expected_x: 16.0, expected_y: 4.0, expected_width: 4.0, expected_height: 12.0,
    },
    GeometryCase {
        x: 17.0, y: 4.0, width: 15.0, height: 1.0,
        expected_x: 17.0, expected_y: 4.0, expected_width: 3.0, expected_height: 1.0,
    },
    GeometryCase {
        x: 18.0, y: 4.0, width: 16.0, height: 2.0,
        expected_x: 18.0, expected_y: 4.0, expected_width: 2.0, expected_height: 2.0,
    },
    GeometryCase {
        x: 19.0, y: 4.0, width: 17.0, height: 3.0,
        expected_x: 19.0, expected_y: 4.0, expected_width: 1.0, expected_height: 3.0,
    },
    GeometryCase {
        x: 20.0, y: 4.0, width: 1.0, height: 4.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 21.0, y: 4.0, width: 2.0, height: 5.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 22.0, y: 4.0, width: 3.0, height: 6.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 23.0, y: 4.0, width: 4.0, height: 7.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 24.0, y: 4.0, width: 5.0, height: 8.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 25.0, y: 4.0, width: 6.0, height: 9.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 26.0, y: 4.0, width: 7.0, height: 10.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 27.0, y: 4.0, width: 8.0, height: 11.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 28.0, y: 4.0, width: 9.0, height: 12.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    GeometryCase {
        x: 29.0, y: 4.0, width: 10.0, height: 13.0,
        expected_x: 0.0, expected_y: 0.0, expected_width: 0.0, expected_height: 0.0,
    },
    ];
    #[test]
    fn deterministic_canvas_clipping_matrix() {
        let canvas = Rect { x:0.0, y:0.0, width:20.0, height:16.0 };
        for case in GEOMETRY_CASES {
            let actual = intersect(Rect { x:case.x,y:case.y,width:case.width,height:case.height }, canvas).unwrap();
            assert_eq!((actual.x,actual.y,actual.width,actual.height),(case.expected_x,case.expected_y,case.expected_width,case.expected_height));
            assert!(actual.x >= 0.0 && actual.y >= 0.0);
            assert!(actual.right() <= canvas.right() && actual.bottom() <= canvas.bottom());
            assert!(actual.width >= 0.0 && actual.height >= 0.0);
        }
    }
    #[test]
    fn intersection_is_commutative_and_bounded() {
        for a in 0..20 { for b in 0..20 { for c in 1..8 { for d in 1..8 {
            let left=Rect{x:a as f32,y:b as f32,width:c as f32,height:d as f32};
            let right=Rect{x:(19-a) as f32,y:(19-b) as f32,width:d as f32,height:c as f32};
            assert_eq!(intersect(left,right).unwrap(),intersect(right,left).unwrap());
        }}}}
    }
    #[test]
    fn normalization_and_denormalization_are_bounded() {
        for step in -100..=200 { let value=step as f32/100.0; let normalized=normalize_position(value,1920.0).unwrap();
            assert!((0.0..=1.0).contains(&normalized));
            let restored=denormalize_position(normalized,1920.0).unwrap();
            assert!((0.0..=1920.0).contains(&restored));
        }
    }
    #[test]
    fn malformed_geometry_is_rejected() {
        assert_eq!(validate_rect(Rect{x:0.0,y:0.0,width:-1.0,height:1.0}),Err(GeometryError::NegativeExtent));
        assert_eq!(validate_rect(Rect{x:f32::NAN,y:0.0,width:1.0,height:1.0}),Err(GeometryError::NonFinite));
        assert_eq!(clamp_to_canvas(Rect{x:0.0,y:0.0,width:1.0,height:1.0},0.0,10.0),Err(GeometryError::InvalidCanvas));
    }
}
