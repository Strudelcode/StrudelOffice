//! Uniform-grid broad-phase index for slide-object hit testing.
//! Stores indices rather than cloned objects and preserves back-to-front order.
use crate::presentation::{Rect, Slide};

const DEFAULT_CELL_SIZE: f32 = 256.0;
const MAX_CELLS_PER_OBJECT: i64 = 64;
const MAX_QUERY_CELLS: i64 = 4_096;

#[derive(Debug, Clone)]
pub struct SpatialIndex {
    cell_size: f32,
    buckets: std::collections::HashMap<(i32, i32), Vec<usize>>,
    oversized: Vec<usize>,
    object_count: usize,
    slide_id: u64,
}
impl Default for SpatialIndex { fn default() -> Self { Self::new(DEFAULT_CELL_SIZE) } }

impl SpatialIndex {
    pub fn new(cell_size: f32) -> Self {
        let cell_size = if cell_size.is_finite() && cell_size >= 16.0 { cell_size } else { DEFAULT_CELL_SIZE };
        Self { cell_size, buckets: std::collections::HashMap::new(), oversized: Vec::new(), object_count: 0, slide_id: 0 }
    }
    fn cell_range(&self, r: Rect) -> Option<(i32, i32, i32, i32)> {
        if [r.x, r.y, r.width, r.height].iter().any(|v| !v.is_finite()) || r.width <= 0.0 || r.height <= 0.0 { return None; }
        Some(((r.x / self.cell_size).floor() as i32, (r.y / self.cell_size).floor() as i32,
            ((r.x + r.width) / self.cell_size).floor() as i32, ((r.y + r.height) / self.cell_size).floor() as i32))
    }
    fn intersects(a: Rect, b: Rect) -> bool {
        a.x < b.x + b.width && a.x + a.width > b.x && a.y < b.y + b.height && a.y + a.height > b.y
    }
    pub fn rebuild(&mut self, slide: &Slide) {
        self.buckets.clear();
        self.oversized.clear();
        self.object_count = slide.objects.len();
        self.slide_id = slide.id;
        self.buckets.reserve(slide.objects.len().min(4_096));
        for (index, object) in slide.objects.iter().enumerate() {
            let Some((min_x, min_y, max_x, max_y)) = self.cell_range(object.bounds) else { continue; };
            let width = i64::from(max_x) - i64::from(min_x) + 1;
            let height = i64::from(max_y) - i64::from(min_y) + 1;
            if width <= 0 || height <= 0 || width.saturating_mul(height) > MAX_CELLS_PER_OBJECT {
                self.oversized.push(index);
                continue;
            }
            for y in min_y..=max_y { for x in min_x..=max_x { self.buckets.entry((x, y)).or_default().push(index); } }
        }
    }
    /// Returns exact intersections in stable paint order. Huge queries use a
    /// bounded linear fallback rather than constructing an unbounded cell set.
    pub fn query(&self, slide: &Slide, area: Rect) -> Vec<usize> {
        let Some((min_x, min_y, max_x, max_y)) = self.cell_range(area) else { return Vec::new(); };
        let width = i64::from(max_x) - i64::from(min_x) + 1;
        let height = i64::from(max_y) - i64::from(min_y) + 1;
        if width <= 0 || height <= 0 || width.saturating_mul(height) > MAX_QUERY_CELLS || self.object_count != slide.objects.len() || self.slide_id != slide.id {
            return slide.objects.iter().enumerate().filter_map(|(i, o)| Self::intersects(o.bounds, area).then_some(i)).collect();
        }
        let mut candidates = self.oversized.clone();
        for y in min_y..=max_y { for x in min_x..=max_x {
            if let Some(indices) = self.buckets.get(&(x, y)) { candidates.extend_from_slice(indices); }
        }}
        candidates.sort_unstable();
        candidates.dedup();
        candidates.retain(|i| slide.objects.get(*i).is_some_and(|o| Self::intersects(o.bounds, area)));
        candidates
    }
    pub fn indexed_object_count(&self) -> usize { self.object_count }
    pub fn bucket_count(&self) -> usize { self.buckets.len() }
    pub fn estimated_heap_bytes(&self) -> usize {
        let values = self.buckets.values().map(|v| v.capacity().saturating_mul(std::mem::size_of::<usize>())).sum::<usize>();
        std::mem::size_of::<Self>()
            .saturating_add(self.buckets.capacity().saturating_mul(std::mem::size_of::<((i32, i32), Vec<usize>)>()))
            .saturating_add(values)
            .saturating_add(self.oversized.capacity().saturating_mul(std::mem::size_of::<usize>()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::presentation::{Presentation, SlideObject};
    fn add(slide: &mut Slide, x: f32, y: f32, w: f32, h: f32) {
        slide.add_object(Rect { x, y, width: w, height: h },
            SlideObject::Rectangle { fill: "#FFFFFF".into(), outline: "#000000".into(), outline_width: 1.0 }).unwrap();
    }
    #[test] fn query_is_exact_and_preserves_paint_order() {
        let mut p = Presentation::default(); let s = &mut p.slides[0];
        add(s, 10.0, 10.0, 40.0, 40.0); add(s, 500.0, 500.0, 40.0, 40.0); add(s, 30.0, 30.0, 40.0, 40.0);
        let mut index = SpatialIndex::default(); index.rebuild(s);
        assert_eq!(index.query(s, Rect { x: 20.0, y: 20.0, width: 20.0, height: 20.0 }), vec![0, 2]);
    }
    #[test] fn oversized_objects_are_still_found() {
        let mut p = Presentation::default(); let s = &mut p.slides[0];
        add(s, -10_000.0, -10_000.0, 20_000.0, 20_000.0); add(s, 20.0, 20.0, 30.0, 30.0);
        let mut index = SpatialIndex::default(); index.rebuild(s);
        assert_eq!(index.query(s, Rect { x: 25.0, y: 25.0, width: 5.0, height: 5.0 }), vec![0, 1]);
    }
    #[test] fn huge_viewport_uses_bounded_fallback() {
        let mut p = Presentation::default(); let s = &mut p.slides[0];
        add(s, 10.0, 10.0, 40.0, 40.0); add(s, 2_000.0, 2_000.0, 40.0, 40.0);
        let mut index = SpatialIndex::default(); index.rebuild(s);
        assert_eq!(index.query(s, Rect { x: -100_000.0, y: -100_000.0, width: 200_000.0, height: 200_000.0 }), vec![0, 1]);
    }
    #[test] fn object_count_mismatch_falls_back_to_live_objects() {
        let mut p = Presentation::default(); let s = &mut p.slides[0]; add(s, 10.0, 10.0, 40.0, 40.0);
        let mut index = SpatialIndex::default(); index.rebuild(s); add(s, 20.0, 20.0, 40.0, 40.0);
        assert_eq!(index.query(s, Rect { x: 0.0, y: 0.0, width: 100.0, height: 100.0 }), vec![0, 1]);
    }
    #[test] fn different_slide_with_same_object_count_uses_live_fallback() {
        let mut first = Presentation::default();
        let mut second = Presentation::default();
        add(&mut first.slides[0], 10.0, 10.0, 40.0, 40.0);
        add(&mut second.slides[0], 500.0, 500.0, 40.0, 40.0);
        let mut index = SpatialIndex::default();
        index.rebuild(&first.slides[0]);
        assert!(index.query(&second.slides[0], Rect { x: 0.0, y: 0.0, width: 100.0, height: 100.0 }).is_empty());
    }
    #[test] fn invalid_queries_return_no_candidates() {
        let p = Presentation::default(); let s = &p.slides[0]; let index = SpatialIndex::default();
        assert!(index.query(s, Rect { x: f32::NAN, y: 0.0, width: 10.0, height: 10.0 }).is_empty());
        assert!(index.query(s, Rect { x: 0.0, y: 0.0, width: 0.0, height: 10.0 }).is_empty());
    }
}
