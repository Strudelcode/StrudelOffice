//! UTF-8-safe range normalization primitives for text layout and selection.
//! All offsets are byte offsets, matching Rust string slicing semantics.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ByteRange { pub start: usize, pub end: usize }

impl ByteRange {
    pub fn new(start: usize, end: usize) -> Self { Self { start: start.min(end), end: start.max(end) } }
    pub fn len(self) -> usize { self.end.saturating_sub(self.start) }
    pub fn is_empty(self) -> bool { self.start == self.end }
    pub fn intersects(self, other: Self) -> bool { self.start < other.end && other.start < self.end }
}

/// Clamp a requested byte range to the string and expand endpoints to UTF-8 boundaries.
pub fn normalize_byte_range(text: &str, start: isize, end: isize) -> ByteRange {
    let mut start = start.max(0) as usize;
    let mut end = end.max(0) as usize;
    start = start.min(text.len()); end = end.min(text.len());
    if start > end { std::mem::swap(&mut start, &mut end); }
    while start > 0 && !text.is_char_boundary(start) { start -= 1; }
    while end < text.len() && !text.is_char_boundary(end) { end += 1; }
    ByteRange { start, end }
}

pub fn previous_char_boundary(text: &str, offset: usize) -> usize {
    let range = normalize_byte_range(text, 0, offset.min(text.len()) as isize);
    let mut previous = 0;
    for (index, _) in text.char_indices() { if index >= range.end { break; } previous = index; }
    previous
}

pub fn next_char_boundary(text: &str, offset: usize) -> usize {
    let range = normalize_byte_range(text, offset.min(text.len()) as isize, text.len() as isize);
    text[range.start..].char_indices().nth(1).map(|(index, _)| range.start + index).unwrap_or(text.len())
}

pub fn line_start(text: &str, offset: usize) -> usize {
    let offset = normalize_byte_range(text, 0, offset.min(text.len()) as isize).end;
    text[..offset].rfind('\n').map(|index| index + 1).unwrap_or(0)
}

pub fn line_end(text: &str, offset: usize) -> usize {
    let offset = normalize_byte_range(text, 0, offset.min(text.len()) as isize).end;
    text[offset..].find('\n').map(|index| offset + index).unwrap_or(text.len())
}

pub fn paragraph_ranges(text: &str) -> Vec<ByteRange> {
    let mut ranges = Vec::new(); let mut start = 0;
    for (index, character) in text.char_indices() {
        if character == '\n' { ranges.push(ByteRange { start, end: index }); start = index + 1; }
    }
    if start <= text.len() { ranges.push(ByteRange { start, end: text.len() }); }
    ranges
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranges_are_ordered_clamped_and_utf8_safe() {
        let text = "aé🙂z";
        assert_eq!(normalize_byte_range(text, 3, 6), ByteRange { start: 3, end: 7 });
        assert_eq!(normalize_byte_range(text, -5, 99), ByteRange { start: 0, end: text.len() });
        assert_eq!(normalize_byte_range(text, 6, 2), ByteRange { start: 1, end: 7 });
        assert_eq!(normalize_byte_range(text, 4, 4), ByteRange { start: 3, end: 7 });
    }

    #[test]
    fn character_boundaries_do_not_claim_to_be_grapheme_boundaries() {
        let text = "e\u{301}🙂";
        assert_eq!(previous_char_boundary(text, text.len()), 3);
        assert_eq!(next_char_boundary(text, 0), 1);
        assert_eq!(next_char_boundary(text, 1), 3);
        assert_eq!(next_char_boundary(text, 3), text.len());
    }

    #[test]
    fn line_and_paragraph_ranges_cover_empty_and_trailing_lines() {
        assert_eq!(line_start("one\ntwo", 5), 4);
        assert_eq!(line_end("one\ntwo", 5), 7);
        assert_eq!(paragraph_ranges("a\nb\n"), vec![
            ByteRange { start: 0, end: 1 },
            ByteRange { start: 2, end: 3 },
            ByteRange { start: 4, end: 4 },
        ]);
        assert_eq!(paragraph_ranges(""), vec![ByteRange { start: 0, end: 0 }]);
    }

    #[test]
    fn byte_range_helpers_handle_touching_and_empty_ranges() {
        let left = ByteRange::new(8, 2);
        assert_eq!(left, ByteRange { start: 2, end: 8 });
        assert_eq!(left.len(), 6);
        assert!(left.intersects(ByteRange::new(7, 9)));
        assert!(!left.intersects(ByteRange::new(8, 10)));
        assert!(ByteRange::new(4, 4).is_empty());
    }
}
