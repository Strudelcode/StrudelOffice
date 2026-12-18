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

pub fn previous_grapheme_boundary(text: &str, offset: usize) -> usize {
    let range = normalize_byte_range(text, 0, offset.min(text.len()) as isize);
    let mut previous = 0;
    for (index, _) in text.char_indices() { if index >= range.end { break; } previous = index; }
    previous
}

pub fn next_grapheme_boundary(text: &str, offset: usize) -> usize {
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

#[derive(Clone, Copy)]
struct RangeCase { text: &'static str, start: isize, end: isize, expected_start: usize, expected_end: usize }

#[cfg(test)]
mod tests {
    use super::*;
    const RANGE_CASES: &[RangeCase] = &[
    RangeCase {
        text: "aé🙂z",
        start: -2, end: -1, expected_start: 0, expected_end: 0,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 5, end: 10, expected_start: 5, expected_end: 10,
    },
    RangeCase {
        text: "ß漢字é",
        start: 2, end: 9, expected_start: 2, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 8, end: 6, expected_start: 6, expected_end: 6,
    },
    RangeCase {
        text: "mañana café",
        start: 10, end: 7, expected_start: 10, expected_end: 10,
    },
    RangeCase {
        text: "aé🙂z",
        start: 3, end: 6, expected_start: 2, expected_end: 5,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 4, end: 5, expected_start: 4, expected_end: 5,
    },
    RangeCase {
        text: "ß漢字é",
        start: 7, end: 4, expected_start: 5, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: -1, end: 9, expected_start: 0, expected_end: 6,
    },
    RangeCase {
        text: "mañana café",
        start: 13, end: 8, expected_start: 11, expected_end: 11,
    },
    RangeCase {
        text: "aé🙂z",
        start: -2, end: 1, expected_start: 0, expected_end: 1,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 3, end: 0, expected_start: 3, expected_end: 3,
    },
    RangeCase {
        text: "ß漢字é",
        start: 2, end: -1, expected_start: 2, expected_end: 2,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 1, end: -1, expected_start: 0, expected_end: 2,
    },
    RangeCase {
        text: "mañana café",
        start: 0, end: 9, expected_start: 0, expected_end: 9,
    },
    RangeCase {
        text: "aé🙂z",
        start: 3, end: 8, expected_start: 2, expected_end: 5,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 2, end: 15, expected_start: 2, expected_end: 13,
    },
    RangeCase {
        text: "ß漢字é",
        start: 7, end: 6, expected_start: 5, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 3, end: 2, expected_start: 3, expected_end: 3,
    },
    RangeCase {
        text: "mañana café",
        start: 3, end: 10, expected_start: 3, expected_end: 10,
    },
    RangeCase {
        text: "aé🙂z",
        start: -2, end: 3, expected_start: 0, expected_end: 4,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 1, end: 10, expected_start: 1, expected_end: 10,
    },
    RangeCase {
        text: "ß漢字é",
        start: 2, end: 1, expected_start: 2, expected_end: 2,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 5, end: 5, expected_start: 5, expected_end: 5,
    },
    RangeCase {
        text: "mañana café",
        start: 6, end: 11, expected_start: 6, expected_end: 11,
    },
    RangeCase {
        text: "aé🙂z",
        start: 3, end: 10, expected_start: 2, expected_end: 5,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 0, end: 5, expected_start: 0, expected_end: 5,
    },
    RangeCase {
        text: "ß漢字é",
        start: 7, end: 8, expected_start: 5, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 7, end: 8, expected_start: 6, expected_end: 6,
    },
    RangeCase {
        text: "mañana café",
        start: 9, end: 12, expected_start: 9, expected_end: 11,
    },
    RangeCase {
        text: "aé🙂z",
        start: -2, end: 5, expected_start: 0, expected_end: 5,
    },
    RangeCase {
        text: "StrudelOffice",
        start: -1, end: 0, expected_start: 0, expected_end: 0,
    },
    RangeCase {
        text: "ß漢字é",
        start: 2, end: 3, expected_start: 2, expected_end: 3,
    },
    RangeCase {
        text: "😀x🧪y",
        start: -2, end: 11, expected_start: 0, expected_end: 6,
    },
    RangeCase {
        text: "mañana café",
        start: 12, end: 13, expected_start: 11, expected_end: 11,
    },
    RangeCase {
        text: "aé🙂z",
        start: 3, end: 0, expected_start: 2, expected_end: 4,
    },
    RangeCase {
        text: "StrudelOffice",
        start: -2, end: 15, expected_start: 0, expected_end: 13,
    },
    RangeCase {
        text: "ß漢字é",
        start: 7, end: 10, expected_start: 5, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 0, end: 1, expected_start: 0, expected_end: 2,
    },
    RangeCase {
        text: "mañana café",
        start: -1, end: 14, expected_start: 0, expected_end: 11,
    },
    RangeCase {
        text: "aé🙂z",
        start: -2, end: 7, expected_start: 0, expected_end: 5,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 15, end: 10, expected_start: 13, expected_end: 13,
    },
    RangeCase {
        text: "ß漢字é",
        start: 2, end: 5, expected_start: 2, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 2, end: 4, expected_start: 2, expected_end: 5,
    },
    RangeCase {
        text: "mañana café",
        start: 2, end: 15, expected_start: 2, expected_end: 11,
    },
    RangeCase {
        text: "aé🙂z",
        start: 3, end: 2, expected_start: 2, expected_end: 4,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 14, end: 5, expected_start: 13, expected_end: 13,
    },
    RangeCase {
        text: "ß漢字é",
        start: 7, end: 0, expected_start: 5, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 4, end: 7, expected_start: 3, expected_end: 6,
    },
    RangeCase {
        text: "mañana café",
        start: 5, end: 16, expected_start: 5, expected_end: 11,
    },
    RangeCase {
        text: "aé🙂z",
        start: -2, end: 9, expected_start: 0, expected_end: 5,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 13, end: 0, expected_start: 13, expected_end: 13,
    },
    RangeCase {
        text: "ß漢字é",
        start: 2, end: 7, expected_start: 2, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 6, end: 10, expected_start: 6, expected_end: 6,
    },
    RangeCase {
        text: "mañana café",
        start: 8, end: -1, expected_start: 8, expected_end: 8,
    },
    RangeCase {
        text: "aé🙂z",
        start: 3, end: 4, expected_start: 2, expected_end: 4,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 12, end: 15, expected_start: 12, expected_end: 13,
    },
    RangeCase {
        text: "ß漢字é",
        start: 7, end: 2, expected_start: 5, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 8, end: 0, expected_start: 6, expected_end: 6,
    },
    RangeCase {
        text: "mañana café",
        start: 11, end: 0, expected_start: 11, expected_end: 11,
    },
    RangeCase {
        text: "aé🙂z",
        start: -2, end: -1, expected_start: 0, expected_end: 0,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 11, end: 10, expected_start: 11, expected_end: 11,
    },
    RangeCase {
        text: "ß漢字é",
        start: 2, end: 9, expected_start: 2, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: -1, end: 3, expected_start: 0, expected_end: 3,
    },
    RangeCase {
        text: "mañana café",
        start: -2, end: 1, expected_start: 0, expected_end: 1,
    },
    RangeCase {
        text: "aé🙂z",
        start: 3, end: 6, expected_start: 2, expected_end: 5,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 10, end: 5, expected_start: 10, expected_end: 10,
    },
    RangeCase {
        text: "ß漢字é",
        start: 7, end: 4, expected_start: 5, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 1, end: 6, expected_start: 0, expected_end: 6,
    },
    RangeCase {
        text: "mañana café",
        start: 1, end: 2, expected_start: 1, expected_end: 2,
    },
    RangeCase {
        text: "aé🙂z",
        start: -2, end: 1, expected_start: 0, expected_end: 1,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 9, end: 0, expected_start: 9, expected_end: 9,
    },
    RangeCase {
        text: "ß漢字é",
        start: 2, end: -1, expected_start: 2, expected_end: 2,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 3, end: 9, expected_start: 3, expected_end: 6,
    },
    RangeCase {
        text: "mañana café",
        start: 4, end: 3, expected_start: 4, expected_end: 4,
    },
    RangeCase {
        text: "aé🙂z",
        start: 3, end: 8, expected_start: 2, expected_end: 5,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 8, end: 15, expected_start: 8, expected_end: 13,
    },
    RangeCase {
        text: "ß漢字é",
        start: 7, end: 6, expected_start: 5, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 5, end: -1, expected_start: 5, expected_end: 5,
    },
    RangeCase {
        text: "mañana café",
        start: 7, end: 4, expected_start: 7, expected_end: 7,
    },
    RangeCase {
        text: "aé🙂z",
        start: -2, end: 3, expected_start: 0, expected_end: 4,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 7, end: 10, expected_start: 7, expected_end: 10,
    },
    RangeCase {
        text: "ß漢字é",
        start: 2, end: 1, expected_start: 2, expected_end: 2,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 7, end: 2, expected_start: 6, expected_end: 6,
    },
    RangeCase {
        text: "mañana café",
        start: 10, end: 5, expected_start: 10, expected_end: 10,
    },
    RangeCase {
        text: "aé🙂z",
        start: 3, end: 10, expected_start: 2, expected_end: 5,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 6, end: 5, expected_start: 6, expected_end: 6,
    },
    RangeCase {
        text: "ß漢字é",
        start: 7, end: 8, expected_start: 5, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: -2, end: 5, expected_start: 0, expected_end: 5,
    },
    RangeCase {
        text: "mañana café",
        start: 13, end: 6, expected_start: 11, expected_end: 11,
    },
    RangeCase {
        text: "aé🙂z",
        start: -2, end: 5, expected_start: 0, expected_end: 5,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 5, end: 0, expected_start: 5, expected_end: 5,
    },
    RangeCase {
        text: "ß漢字é",
        start: 2, end: 3, expected_start: 2, expected_end: 3,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 0, end: 8, expected_start: 0, expected_end: 6,
    },
    RangeCase {
        text: "mañana café",
        start: 0, end: 7, expected_start: 0, expected_end: 7,
    },
    RangeCase {
        text: "aé🙂z",
        start: 3, end: 0, expected_start: 2, expected_end: 4,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 4, end: 15, expected_start: 4, expected_end: 13,
    },
    RangeCase {
        text: "ß漢字é",
        start: 7, end: 10, expected_start: 5, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 2, end: 11, expected_start: 2, expected_end: 6,
    },
    RangeCase {
        text: "mañana café",
        start: 3, end: 8, expected_start: 3, expected_end: 8,
    },
    RangeCase {
        text: "aé🙂z",
        start: -2, end: 7, expected_start: 0, expected_end: 5,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 3, end: 10, expected_start: 3, expected_end: 10,
    },
    RangeCase {
        text: "ß漢字é",
        start: 2, end: 5, expected_start: 2, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 4, end: 1, expected_start: 3, expected_end: 5,
    },
    RangeCase {
        text: "mañana café",
        start: 6, end: 9, expected_start: 6, expected_end: 9,
    },
    RangeCase {
        text: "aé🙂z",
        start: 3, end: 2, expected_start: 2, expected_end: 4,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 2, end: 5, expected_start: 2, expected_end: 5,
    },
    RangeCase {
        text: "ß漢字é",
        start: 7, end: 0, expected_start: 5, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 6, end: 4, expected_start: 6, expected_end: 6,
    },
    RangeCase {
        text: "mañana café",
        start: 9, end: 10, expected_start: 9, expected_end: 10,
    },
    RangeCase {
        text: "aé🙂z",
        start: -2, end: 9, expected_start: 0, expected_end: 5,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 1, end: 0, expected_start: 1, expected_end: 1,
    },
    RangeCase {
        text: "ß漢字é",
        start: 2, end: 7, expected_start: 2, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 8, end: 7, expected_start: 6, expected_end: 6,
    },
    RangeCase {
        text: "mañana café",
        start: 12, end: 11, expected_start: 11, expected_end: 11,
    },
    RangeCase {
        text: "aé🙂z",
        start: 3, end: 4, expected_start: 2, expected_end: 4,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 0, end: 15, expected_start: 0, expected_end: 13,
    },
    RangeCase {
        text: "ß漢字é",
        start: 7, end: 2, expected_start: 5, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: -1, end: 10, expected_start: 0, expected_end: 6,
    },
    RangeCase {
        text: "mañana café",
        start: -1, end: 12, expected_start: 0, expected_end: 11,
    },
    RangeCase {
        text: "aé🙂z",
        start: -2, end: -1, expected_start: 0, expected_end: 0,
    },
    RangeCase {
        text: "StrudelOffice",
        start: -1, end: 10, expected_start: 0, expected_end: 10,
    },
    RangeCase {
        text: "ß漢字é",
        start: 2, end: 9, expected_start: 2, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 1, end: 0, expected_start: 0, expected_end: 2,
    },
    RangeCase {
        text: "mañana café",
        start: 2, end: 13, expected_start: 2, expected_end: 11,
    },
    RangeCase {
        text: "aé🙂z",
        start: 3, end: 6, expected_start: 2, expected_end: 5,
    },
    RangeCase {
        text: "StrudelOffice",
        start: -2, end: 5, expected_start: 0, expected_end: 5,
    },
    RangeCase {
        text: "ß漢字é",
        start: 7, end: 4, expected_start: 5, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 3, end: 3, expected_start: 3, expected_end: 3,
    },
    RangeCase {
        text: "mañana café",
        start: 5, end: 14, expected_start: 5, expected_end: 11,
    },
    RangeCase {
        text: "aé🙂z",
        start: -2, end: 1, expected_start: 0, expected_end: 1,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 15, end: 0, expected_start: 13, expected_end: 13,
    },
    RangeCase {
        text: "ß漢字é",
        start: 2, end: -1, expected_start: 2, expected_end: 2,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 5, end: 6, expected_start: 5, expected_end: 6,
    },
    RangeCase {
        text: "mañana café",
        start: 8, end: 15, expected_start: 8, expected_end: 11,
    },
    RangeCase {
        text: "aé🙂z",
        start: 3, end: 8, expected_start: 2, expected_end: 5,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 14, end: 15, expected_start: 13, expected_end: 13,
    },
    RangeCase {
        text: "ß漢字é",
        start: 7, end: 6, expected_start: 5, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 7, end: 9, expected_start: 6, expected_end: 6,
    },
    RangeCase {
        text: "mañana café",
        start: 11, end: 16, expected_start: 11, expected_end: 11,
    },
    RangeCase {
        text: "aé🙂z",
        start: -2, end: 3, expected_start: 0, expected_end: 4,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 13, end: 10, expected_start: 13, expected_end: 13,
    },
    RangeCase {
        text: "ß漢字é",
        start: 2, end: 1, expected_start: 2, expected_end: 2,
    },
    RangeCase {
        text: "😀x🧪y",
        start: -2, end: -1, expected_start: 0, expected_end: 0,
    },
    RangeCase {
        text: "mañana café",
        start: -2, end: -1, expected_start: 0, expected_end: 0,
    },
    RangeCase {
        text: "aé🙂z",
        start: 3, end: 10, expected_start: 2, expected_end: 5,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 12, end: 5, expected_start: 12, expected_end: 12,
    },
    RangeCase {
        text: "ß漢字é",
        start: 7, end: 8, expected_start: 5, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 0, end: 2, expected_start: 0, expected_end: 2,
    },
    RangeCase {
        text: "mañana café",
        start: 1, end: 0, expected_start: 1, expected_end: 1,
    },
    RangeCase {
        text: "aé🙂z",
        start: -2, end: 5, expected_start: 0, expected_end: 5,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 11, end: 0, expected_start: 11, expected_end: 11,
    },
    RangeCase {
        text: "ß漢字é",
        start: 2, end: 3, expected_start: 2, expected_end: 3,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 2, end: 5, expected_start: 2, expected_end: 5,
    },
    RangeCase {
        text: "mañana café",
        start: 4, end: 1, expected_start: 4, expected_end: 4,
    },
    RangeCase {
        text: "aé🙂z",
        start: 3, end: 0, expected_start: 2, expected_end: 4,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 10, end: 15, expected_start: 10, expected_end: 13,
    },
    RangeCase {
        text: "ß漢字é",
        start: 7, end: 10, expected_start: 5, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 4, end: 8, expected_start: 3, expected_end: 6,
    },
    RangeCase {
        text: "mañana café",
        start: 7, end: 2, expected_start: 7, expected_end: 7,
    },
    RangeCase {
        text: "aé🙂z",
        start: -2, end: 7, expected_start: 0, expected_end: 5,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 9, end: 10, expected_start: 9, expected_end: 10,
    },
    RangeCase {
        text: "ß漢字é",
        start: 2, end: 5, expected_start: 2, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 6, end: 11, expected_start: 6, expected_end: 6,
    },
    RangeCase {
        text: "mañana café",
        start: 10, end: 3, expected_start: 10, expected_end: 10,
    },
    RangeCase {
        text: "aé🙂z",
        start: 3, end: 2, expected_start: 2, expected_end: 4,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 8, end: 5, expected_start: 8, expected_end: 8,
    },
    RangeCase {
        text: "ß漢字é",
        start: 7, end: 0, expected_start: 5, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 8, end: 1, expected_start: 6, expected_end: 6,
    },
    RangeCase {
        text: "mañana café",
        start: 13, end: 4, expected_start: 11, expected_end: 11,
    },
    RangeCase {
        text: "aé🙂z",
        start: -2, end: 9, expected_start: 0, expected_end: 5,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 7, end: 0, expected_start: 7, expected_end: 7,
    },
    RangeCase {
        text: "ß漢字é",
        start: 2, end: 7, expected_start: 2, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: -1, end: 4, expected_start: 0, expected_end: 5,
    },
    RangeCase {
        text: "mañana café",
        start: 0, end: 5, expected_start: 0, expected_end: 5,
    },
    RangeCase {
        text: "aé🙂z",
        start: 3, end: 4, expected_start: 2, expected_end: 4,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 6, end: 15, expected_start: 6, expected_end: 13,
    },
    RangeCase {
        text: "ß漢字é",
        start: 7, end: 2, expected_start: 5, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 1, end: 7, expected_start: 0, expected_end: 6,
    },
    RangeCase {
        text: "mañana café",
        start: 3, end: 6, expected_start: 3, expected_end: 6,
    },
    RangeCase {
        text: "aé🙂z",
        start: -2, end: -1, expected_start: 0, expected_end: 0,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 5, end: 10, expected_start: 5, expected_end: 10,
    },
    RangeCase {
        text: "ß漢字é",
        start: 2, end: 9, expected_start: 2, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 3, end: 10, expected_start: 3, expected_end: 6,
    },
    RangeCase {
        text: "mañana café",
        start: 6, end: 7, expected_start: 6, expected_end: 7,
    },
    RangeCase {
        text: "aé🙂z",
        start: 3, end: 6, expected_start: 2, expected_end: 5,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 4, end: 5, expected_start: 4, expected_end: 5,
    },
    RangeCase {
        text: "ß漢字é",
        start: 7, end: 4, expected_start: 5, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 5, end: 0, expected_start: 5, expected_end: 5,
    },
    RangeCase {
        text: "mañana café",
        start: 9, end: 8, expected_start: 9, expected_end: 9,
    },
    RangeCase {
        text: "aé🙂z",
        start: -2, end: 1, expected_start: 0, expected_end: 1,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 3, end: 0, expected_start: 3, expected_end: 3,
    },
    RangeCase {
        text: "ß漢字é",
        start: 2, end: -1, expected_start: 2, expected_end: 2,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 7, end: 3, expected_start: 6, expected_end: 6,
    },
    RangeCase {
        text: "mañana café",
        start: 12, end: 9, expected_start: 11, expected_end: 11,
    },
    RangeCase {
        text: "aé🙂z",
        start: 3, end: 8, expected_start: 2, expected_end: 5,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 2, end: 15, expected_start: 2, expected_end: 13,
    },
    RangeCase {
        text: "ß漢字é",
        start: 7, end: 6, expected_start: 5, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: -2, end: 6, expected_start: 0, expected_end: 6,
    },
    RangeCase {
        text: "mañana café",
        start: -1, end: 10, expected_start: 0, expected_end: 10,
    },
    RangeCase {
        text: "aé🙂z",
        start: -2, end: 3, expected_start: 0, expected_end: 4,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 1, end: 10, expected_start: 1, expected_end: 10,
    },
    RangeCase {
        text: "ß漢字é",
        start: 2, end: 1, expected_start: 2, expected_end: 2,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 0, end: 9, expected_start: 0, expected_end: 6,
    },
    RangeCase {
        text: "mañana café",
        start: 2, end: 11, expected_start: 2, expected_end: 11,
    },
    RangeCase {
        text: "aé🙂z",
        start: 3, end: 10, expected_start: 2, expected_end: 5,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 0, end: 5, expected_start: 0, expected_end: 5,
    },
    RangeCase {
        text: "ß漢字é",
        start: 7, end: 8, expected_start: 5, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 2, end: -1, expected_start: 2, expected_end: 2,
    },
    RangeCase {
        text: "mañana café",
        start: 5, end: 12, expected_start: 5, expected_end: 11,
    },
    RangeCase {
        text: "aé🙂z",
        start: -2, end: 5, expected_start: 0, expected_end: 5,
    },
    RangeCase {
        text: "StrudelOffice",
        start: -1, end: 0, expected_start: 0, expected_end: 0,
    },
    RangeCase {
        text: "ß漢字é",
        start: 2, end: 3, expected_start: 2, expected_end: 3,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 4, end: 2, expected_start: 3, expected_end: 5,
    },
    RangeCase {
        text: "mañana café",
        start: 8, end: 13, expected_start: 8, expected_end: 11,
    },
    RangeCase {
        text: "aé🙂z",
        start: 3, end: 0, expected_start: 2, expected_end: 4,
    },
    RangeCase {
        text: "StrudelOffice",
        start: -2, end: 15, expected_start: 0, expected_end: 13,
    },
    RangeCase {
        text: "ß漢字é",
        start: 7, end: 10, expected_start: 5, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 6, end: 5, expected_start: 6, expected_end: 6,
    },
    RangeCase {
        text: "mañana café",
        start: 11, end: 14, expected_start: 11, expected_end: 11,
    },
    RangeCase {
        text: "aé🙂z",
        start: -2, end: 7, expected_start: 0, expected_end: 5,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 15, end: 10, expected_start: 13, expected_end: 13,
    },
    RangeCase {
        text: "ß漢字é",
        start: 2, end: 5, expected_start: 2, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 8, end: 8, expected_start: 6, expected_end: 6,
    },
    RangeCase {
        text: "mañana café",
        start: -2, end: 15, expected_start: 0, expected_end: 11,
    },
    RangeCase {
        text: "aé🙂z",
        start: 3, end: 2, expected_start: 2, expected_end: 4,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 14, end: 5, expected_start: 13, expected_end: 13,
    },
    RangeCase {
        text: "ß漢字é",
        start: 7, end: 0, expected_start: 5, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: -1, end: 11, expected_start: 0, expected_end: 6,
    },
    RangeCase {
        text: "mañana café",
        start: 1, end: 16, expected_start: 1, expected_end: 11,
    },
    RangeCase {
        text: "aé🙂z",
        start: -2, end: 9, expected_start: 0, expected_end: 5,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 13, end: 0, expected_start: 13, expected_end: 13,
    },
    RangeCase {
        text: "ß漢字é",
        start: 2, end: 7, expected_start: 2, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 1, end: 1, expected_start: 0, expected_end: 2,
    },
    RangeCase {
        text: "mañana café",
        start: 4, end: -1, expected_start: 4, expected_end: 4,
    },
    RangeCase {
        text: "aé🙂z",
        start: 3, end: 4, expected_start: 2, expected_end: 4,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 12, end: 15, expected_start: 12, expected_end: 13,
    },
    RangeCase {
        text: "ß漢字é",
        start: 7, end: 2, expected_start: 5, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 3, end: 4, expected_start: 3, expected_end: 5,
    },
    RangeCase {
        text: "mañana café",
        start: 7, end: 0, expected_start: 7, expected_end: 7,
    },
    RangeCase {
        text: "aé🙂z",
        start: -2, end: -1, expected_start: 0, expected_end: 0,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 11, end: 10, expected_start: 11, expected_end: 11,
    },
    RangeCase {
        text: "ß漢字é",
        start: 2, end: 9, expected_start: 2, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 5, end: 7, expected_start: 5, expected_end: 6,
    },
    RangeCase {
        text: "mañana café",
        start: 10, end: 1, expected_start: 10, expected_end: 10,
    },
    RangeCase {
        text: "aé🙂z",
        start: 3, end: 6, expected_start: 2, expected_end: 5,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 10, end: 5, expected_start: 10, expected_end: 10,
    },
    RangeCase {
        text: "ß漢字é",
        start: 7, end: 4, expected_start: 5, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 7, end: 10, expected_start: 6, expected_end: 6,
    },
    RangeCase {
        text: "mañana café",
        start: 13, end: 2, expected_start: 11, expected_end: 11,
    },
    RangeCase {
        text: "aé🙂z",
        start: -2, end: 1, expected_start: 0, expected_end: 1,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 9, end: 0, expected_start: 9, expected_end: 9,
    },
    RangeCase {
        text: "ß漢字é",
        start: 2, end: -1, expected_start: 2, expected_end: 2,
    },
    RangeCase {
        text: "😀x🧪y",
        start: -2, end: 0, expected_start: 0, expected_end: 0,
    },
    RangeCase {
        text: "mañana café",
        start: 0, end: 3, expected_start: 0, expected_end: 3,
    },
    RangeCase {
        text: "aé🙂z",
        start: 3, end: 8, expected_start: 2, expected_end: 5,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 8, end: 15, expected_start: 8, expected_end: 13,
    },
    RangeCase {
        text: "ß漢字é",
        start: 7, end: 6, expected_start: 5, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 0, end: 3, expected_start: 0, expected_end: 3,
    },
    RangeCase {
        text: "mañana café",
        start: 3, end: 4, expected_start: 3, expected_end: 4,
    },
    RangeCase {
        text: "aé🙂z",
        start: -2, end: 3, expected_start: 0, expected_end: 4,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 7, end: 10, expected_start: 7, expected_end: 10,
    },
    RangeCase {
        text: "ß漢字é",
        start: 2, end: 1, expected_start: 2, expected_end: 2,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 2, end: 6, expected_start: 2, expected_end: 6,
    },
    RangeCase {
        text: "mañana café",
        start: 6, end: 5, expected_start: 6, expected_end: 6,
    },
    RangeCase {
        text: "aé🙂z",
        start: 3, end: 10, expected_start: 2, expected_end: 5,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 6, end: 5, expected_start: 6, expected_end: 6,
    },
    RangeCase {
        text: "ß漢字é",
        start: 7, end: 8, expected_start: 5, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 4, end: 9, expected_start: 3, expected_end: 6,
    },
    RangeCase {
        text: "mañana café",
        start: 9, end: 6, expected_start: 9, expected_end: 9,
    },
    RangeCase {
        text: "aé🙂z",
        start: -2, end: 5, expected_start: 0, expected_end: 5,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 5, end: 0, expected_start: 5, expected_end: 5,
    },
    RangeCase {
        text: "ß漢字é",
        start: 2, end: 3, expected_start: 2, expected_end: 3,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 6, end: -1, expected_start: 6, expected_end: 6,
    },
    RangeCase {
        text: "mañana café",
        start: 12, end: 7, expected_start: 11, expected_end: 11,
    },
    RangeCase {
        text: "aé🙂z",
        start: 3, end: 0, expected_start: 2, expected_end: 4,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 4, end: 15, expected_start: 4, expected_end: 13,
    },
    RangeCase {
        text: "ß漢字é",
        start: 7, end: 10, expected_start: 5, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 8, end: 2, expected_start: 6, expected_end: 6,
    },
    RangeCase {
        text: "mañana café",
        start: -1, end: 8, expected_start: 0, expected_end: 8,
    },
    RangeCase {
        text: "aé🙂z",
        start: -2, end: 7, expected_start: 0, expected_end: 5,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 3, end: 10, expected_start: 3, expected_end: 10,
    },
    RangeCase {
        text: "ß漢字é",
        start: 2, end: 5, expected_start: 2, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: -1, end: 5, expected_start: 0, expected_end: 5,
    },
    RangeCase {
        text: "mañana café",
        start: 2, end: 9, expected_start: 2, expected_end: 9,
    },
    RangeCase {
        text: "aé🙂z",
        start: 3, end: 2, expected_start: 2, expected_end: 4,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 2, end: 5, expected_start: 2, expected_end: 5,
    },
    RangeCase {
        text: "ß漢字é",
        start: 7, end: 0, expected_start: 5, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 1, end: 8, expected_start: 0, expected_end: 6,
    },
    RangeCase {
        text: "mañana café",
        start: 5, end: 10, expected_start: 5, expected_end: 10,
    },
    RangeCase {
        text: "aé🙂z",
        start: -2, end: 9, expected_start: 0, expected_end: 5,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 1, end: 0, expected_start: 1, expected_end: 1,
    },
    RangeCase {
        text: "ß漢字é",
        start: 2, end: 7, expected_start: 2, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 3, end: 11, expected_start: 3, expected_end: 6,
    },
    RangeCase {
        text: "mañana café",
        start: 8, end: 11, expected_start: 8, expected_end: 11,
    },
    RangeCase {
        text: "aé🙂z",
        start: 3, end: 4, expected_start: 2, expected_end: 4,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 0, end: 15, expected_start: 0, expected_end: 13,
    },
    RangeCase {
        text: "ß漢字é",
        start: 7, end: 2, expected_start: 5, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 5, end: 1, expected_start: 5, expected_end: 5,
    },
    RangeCase {
        text: "mañana café",
        start: 11, end: 12, expected_start: 11, expected_end: 11,
    },
    RangeCase {
        text: "aé🙂z",
        start: -2, end: -1, expected_start: 0, expected_end: 0,
    },
    RangeCase {
        text: "StrudelOffice",
        start: -1, end: 10, expected_start: 0, expected_end: 10,
    },
    RangeCase {
        text: "ß漢字é",
        start: 2, end: 9, expected_start: 2, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 7, end: 4, expected_start: 6, expected_end: 6,
    },
    RangeCase {
        text: "mañana café",
        start: -2, end: 13, expected_start: 0, expected_end: 11,
    },
    RangeCase {
        text: "aé🙂z",
        start: 3, end: 6, expected_start: 2, expected_end: 5,
    },
    RangeCase {
        text: "StrudelOffice",
        start: -2, end: 5, expected_start: 0, expected_end: 5,
    },
    RangeCase {
        text: "ß漢字é",
        start: 7, end: 4, expected_start: 5, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: -2, end: 7, expected_start: 0, expected_end: 6,
    },
    RangeCase {
        text: "mañana café",
        start: 1, end: 14, expected_start: 1, expected_end: 11,
    },
    RangeCase {
        text: "aé🙂z",
        start: -2, end: 1, expected_start: 0, expected_end: 1,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 15, end: 0, expected_start: 13, expected_end: 13,
    },
    RangeCase {
        text: "ß漢字é",
        start: 2, end: -1, expected_start: 2, expected_end: 2,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 0, end: 10, expected_start: 0, expected_end: 6,
    },
    RangeCase {
        text: "mañana café",
        start: 4, end: 15, expected_start: 4, expected_end: 11,
    },
    RangeCase {
        text: "aé🙂z",
        start: 3, end: 8, expected_start: 2, expected_end: 5,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 14, end: 15, expected_start: 13, expected_end: 13,
    },
    RangeCase {
        text: "ß漢字é",
        start: 7, end: 6, expected_start: 5, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 2, end: 0, expected_start: 2, expected_end: 2,
    },
    RangeCase {
        text: "mañana café",
        start: 7, end: 16, expected_start: 7, expected_end: 11,
    },
    RangeCase {
        text: "aé🙂z",
        start: -2, end: 3, expected_start: 0, expected_end: 4,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 13, end: 10, expected_start: 13, expected_end: 13,
    },
    RangeCase {
        text: "ß漢字é",
        start: 2, end: 1, expected_start: 2, expected_end: 2,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 4, end: 3, expected_start: 3, expected_end: 5,
    },
    RangeCase {
        text: "mañana café",
        start: 10, end: -1, expected_start: 10, expected_end: 10,
    },
    RangeCase {
        text: "aé🙂z",
        start: 3, end: 10, expected_start: 2, expected_end: 5,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 12, end: 5, expected_start: 12, expected_end: 12,
    },
    RangeCase {
        text: "ß漢字é",
        start: 7, end: 8, expected_start: 5, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 6, end: 6, expected_start: 6, expected_end: 6,
    },
    RangeCase {
        text: "mañana café",
        start: 13, end: 0, expected_start: 11, expected_end: 11,
    },
    RangeCase {
        text: "aé🙂z",
        start: -2, end: 5, expected_start: 0, expected_end: 5,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 11, end: 0, expected_start: 11, expected_end: 11,
    },
    RangeCase {
        text: "ß漢字é",
        start: 2, end: 3, expected_start: 2, expected_end: 3,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 8, end: 9, expected_start: 6, expected_end: 6,
    },
    RangeCase {
        text: "mañana café",
        start: 0, end: 1, expected_start: 0, expected_end: 1,
    },
    RangeCase {
        text: "aé🙂z",
        start: 3, end: 0, expected_start: 2, expected_end: 4,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 10, end: 15, expected_start: 10, expected_end: 13,
    },
    RangeCase {
        text: "ß漢字é",
        start: 7, end: 10, expected_start: 5, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: -1, end: -1, expected_start: 0, expected_end: 0,
    },
    RangeCase {
        text: "mañana café",
        start: 3, end: 2, expected_start: 3, expected_end: 3,
    },
    RangeCase {
        text: "aé🙂z",
        start: -2, end: 7, expected_start: 0, expected_end: 5,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 9, end: 10, expected_start: 9, expected_end: 10,
    },
    RangeCase {
        text: "ß漢字é",
        start: 2, end: 5, expected_start: 2, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 1, end: 2, expected_start: 0, expected_end: 2,
    },
    RangeCase {
        text: "mañana café",
        start: 6, end: 3, expected_start: 6, expected_end: 6,
    },
    RangeCase {
        text: "aé🙂z",
        start: 3, end: 2, expected_start: 2, expected_end: 4,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 8, end: 5, expected_start: 8, expected_end: 8,
    },
    RangeCase {
        text: "ß漢字é",
        start: 7, end: 0, expected_start: 5, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 3, end: 5, expected_start: 3, expected_end: 5,
    },
    RangeCase {
        text: "mañana café",
        start: 9, end: 4, expected_start: 9, expected_end: 9,
    },
    RangeCase {
        text: "aé🙂z",
        start: -2, end: 9, expected_start: 0, expected_end: 5,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 7, end: 0, expected_start: 7, expected_end: 7,
    },
    RangeCase {
        text: "ß漢字é",
        start: 2, end: 7, expected_start: 2, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 5, end: 8, expected_start: 5, expected_end: 6,
    },
    RangeCase {
        text: "mañana café",
        start: 12, end: 5, expected_start: 11, expected_end: 11,
    },
    RangeCase {
        text: "aé🙂z",
        start: 3, end: 4, expected_start: 2, expected_end: 4,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 6, end: 15, expected_start: 6, expected_end: 13,
    },
    RangeCase {
        text: "ß漢字é",
        start: 7, end: 2, expected_start: 5, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 7, end: 11, expected_start: 6, expected_end: 6,
    },
    RangeCase {
        text: "mañana café",
        start: -1, end: 6, expected_start: 0, expected_end: 6,
    },
    RangeCase {
        text: "aé🙂z",
        start: -2, end: -1, expected_start: 0, expected_end: 0,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 5, end: 10, expected_start: 5, expected_end: 10,
    },
    RangeCase {
        text: "ß漢字é",
        start: 2, end: 9, expected_start: 2, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: -2, end: 1, expected_start: 0, expected_end: 2,
    },
    RangeCase {
        text: "mañana café",
        start: 2, end: 7, expected_start: 2, expected_end: 7,
    },
    RangeCase {
        text: "aé🙂z",
        start: 3, end: 6, expected_start: 2, expected_end: 5,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 4, end: 5, expected_start: 4, expected_end: 5,
    },
    RangeCase {
        text: "ß漢字é",
        start: 7, end: 4, expected_start: 5, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 0, end: 4, expected_start: 0, expected_end: 5,
    },
    RangeCase {
        text: "mañana café",
        start: 5, end: 8, expected_start: 5, expected_end: 8,
    },
    RangeCase {
        text: "aé🙂z",
        start: -2, end: 1, expected_start: 0, expected_end: 1,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 3, end: 0, expected_start: 3, expected_end: 3,
    },
    RangeCase {
        text: "ß漢字é",
        start: 2, end: -1, expected_start: 2, expected_end: 2,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 2, end: 7, expected_start: 2, expected_end: 6,
    },
    RangeCase {
        text: "mañana café",
        start: 8, end: 9, expected_start: 8, expected_end: 9,
    },
    RangeCase {
        text: "aé🙂z",
        start: 3, end: 8, expected_start: 2, expected_end: 5,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 2, end: 15, expected_start: 2, expected_end: 13,
    },
    RangeCase {
        text: "ß漢字é",
        start: 7, end: 6, expected_start: 5, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 4, end: 10, expected_start: 3, expected_end: 6,
    },
    RangeCase {
        text: "mañana café",
        start: 11, end: 10, expected_start: 11, expected_end: 11,
    },
    RangeCase {
        text: "aé🙂z",
        start: -2, end: 3, expected_start: 0, expected_end: 4,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 1, end: 10, expected_start: 1, expected_end: 10,
    },
    RangeCase {
        text: "ß漢字é",
        start: 2, end: 1, expected_start: 2, expected_end: 2,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 6, end: 0, expected_start: 6, expected_end: 6,
    },
    RangeCase {
        text: "mañana café",
        start: -2, end: 11, expected_start: 0, expected_end: 11,
    },
    RangeCase {
        text: "aé🙂z",
        start: 3, end: 10, expected_start: 2, expected_end: 5,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 0, end: 5, expected_start: 0, expected_end: 5,
    },
    RangeCase {
        text: "ß漢字é",
        start: 7, end: 8, expected_start: 5, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 8, end: 3, expected_start: 6, expected_end: 6,
    },
    RangeCase {
        text: "mañana café",
        start: 1, end: 12, expected_start: 1, expected_end: 11,
    },
    RangeCase {
        text: "aé🙂z",
        start: -2, end: 5, expected_start: 0, expected_end: 5,
    },
    RangeCase {
        text: "StrudelOffice",
        start: -1, end: 0, expected_start: 0, expected_end: 0,
    },
    RangeCase {
        text: "ß漢字é",
        start: 2, end: 3, expected_start: 2, expected_end: 3,
    },
    RangeCase {
        text: "😀x🧪y",
        start: -1, end: 6, expected_start: 0, expected_end: 6,
    },
    RangeCase {
        text: "mañana café",
        start: 4, end: 13, expected_start: 4, expected_end: 11,
    },
    RangeCase {
        text: "aé🙂z",
        start: 3, end: 0, expected_start: 2, expected_end: 4,
    },
    RangeCase {
        text: "StrudelOffice",
        start: -2, end: 15, expected_start: 0, expected_end: 13,
    },
    RangeCase {
        text: "ß漢字é",
        start: 7, end: 10, expected_start: 5, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 1, end: 9, expected_start: 0, expected_end: 6,
    },
    RangeCase {
        text: "mañana café",
        start: 7, end: 14, expected_start: 7, expected_end: 11,
    },
    RangeCase {
        text: "aé🙂z",
        start: -2, end: 7, expected_start: 0, expected_end: 5,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 15, end: 10, expected_start: 13, expected_end: 13,
    },
    RangeCase {
        text: "ß漢字é",
        start: 2, end: 5, expected_start: 2, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 3, end: -1, expected_start: 3, expected_end: 3,
    },
    RangeCase {
        text: "mañana café",
        start: 10, end: 15, expected_start: 10, expected_end: 11,
    },
    RangeCase {
        text: "aé🙂z",
        start: 3, end: 2, expected_start: 2, expected_end: 4,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 14, end: 5, expected_start: 13, expected_end: 13,
    },
    RangeCase {
        text: "ß漢字é",
        start: 7, end: 0, expected_start: 5, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 5, end: 2, expected_start: 5, expected_end: 5,
    },
    RangeCase {
        text: "mañana café",
        start: 13, end: 16, expected_start: 11, expected_end: 11,
    },
    RangeCase {
        text: "aé🙂z",
        start: -2, end: 9, expected_start: 0, expected_end: 5,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 13, end: 0, expected_start: 13, expected_end: 13,
    },
    RangeCase {
        text: "ß漢字é",
        start: 2, end: 7, expected_start: 2, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 7, end: 5, expected_start: 6, expected_end: 6,
    },
    RangeCase {
        text: "mañana café",
        start: 0, end: -1, expected_start: 0, expected_end: 0,
    },
    RangeCase {
        text: "aé🙂z",
        start: 3, end: 4, expected_start: 2, expected_end: 4,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 12, end: 15, expected_start: 12, expected_end: 13,
    },
    RangeCase {
        text: "ß漢字é",
        start: 7, end: 2, expected_start: 5, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: -2, end: 8, expected_start: 0, expected_end: 6,
    },
    RangeCase {
        text: "mañana café",
        start: 3, end: 0, expected_start: 3, expected_end: 3,
    },
    RangeCase {
        text: "aé🙂z",
        start: -2, end: -1, expected_start: 0, expected_end: 0,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 11, end: 10, expected_start: 11, expected_end: 11,
    },
    RangeCase {
        text: "ß漢字é",
        start: 2, end: 9, expected_start: 2, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 0, end: 11, expected_start: 0, expected_end: 6,
    },
    RangeCase {
        text: "mañana café",
        start: 6, end: 1, expected_start: 6, expected_end: 6,
    },
    RangeCase {
        text: "aé🙂z",
        start: 3, end: 6, expected_start: 2, expected_end: 5,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 10, end: 5, expected_start: 10, expected_end: 10,
    },
    RangeCase {
        text: "ß漢字é",
        start: 7, end: 4, expected_start: 5, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 2, end: 1, expected_start: 2, expected_end: 2,
    },
    RangeCase {
        text: "mañana café",
        start: 9, end: 2, expected_start: 9, expected_end: 9,
    },
    RangeCase {
        text: "aé🙂z",
        start: -2, end: 1, expected_start: 0, expected_end: 1,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 9, end: 0, expected_start: 9, expected_end: 9,
    },
    RangeCase {
        text: "ß漢字é",
        start: 2, end: -1, expected_start: 2, expected_end: 2,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 4, end: 4, expected_start: 3, expected_end: 5,
    },
    RangeCase {
        text: "mañana café",
        start: 12, end: 3, expected_start: 11, expected_end: 11,
    },
    RangeCase {
        text: "aé🙂z",
        start: 3, end: 8, expected_start: 2, expected_end: 5,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 8, end: 15, expected_start: 8, expected_end: 13,
    },
    RangeCase {
        text: "ß漢字é",
        start: 7, end: 6, expected_start: 5, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 6, end: 7, expected_start: 6, expected_end: 6,
    },
    RangeCase {
        text: "mañana café",
        start: -1, end: 4, expected_start: 0, expected_end: 4,
    },
    RangeCase {
        text: "aé🙂z",
        start: -2, end: 3, expected_start: 0, expected_end: 4,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 7, end: 10, expected_start: 7, expected_end: 10,
    },
    RangeCase {
        text: "ß漢字é",
        start: 2, end: 1, expected_start: 2, expected_end: 2,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 8, end: 10, expected_start: 6, expected_end: 6,
    },
    RangeCase {
        text: "mañana café",
        start: 2, end: 5, expected_start: 2, expected_end: 5,
    },
    RangeCase {
        text: "aé🙂z",
        start: 3, end: 10, expected_start: 2, expected_end: 5,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 6, end: 5, expected_start: 6, expected_end: 6,
    },
    RangeCase {
        text: "ß漢字é",
        start: 7, end: 8, expected_start: 5, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: -1, end: 0, expected_start: 0, expected_end: 0,
    },
    RangeCase {
        text: "mañana café",
        start: 5, end: 6, expected_start: 5, expected_end: 6,
    },
    RangeCase {
        text: "aé🙂z",
        start: -2, end: 5, expected_start: 0, expected_end: 5,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 5, end: 0, expected_start: 5, expected_end: 5,
    },
    RangeCase {
        text: "ß漢字é",
        start: 2, end: 3, expected_start: 2, expected_end: 3,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 1, end: 3, expected_start: 0, expected_end: 3,
    },
    RangeCase {
        text: "mañana café",
        start: 8, end: 7, expected_start: 8, expected_end: 8,
    },
    RangeCase {
        text: "aé🙂z",
        start: 3, end: 0, expected_start: 2, expected_end: 4,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 4, end: 15, expected_start: 4, expected_end: 13,
    },
    RangeCase {
        text: "ß漢字é",
        start: 7, end: 10, expected_start: 5, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 3, end: 6, expected_start: 3, expected_end: 6,
    },
    RangeCase {
        text: "mañana café",
        start: 11, end: 8, expected_start: 11, expected_end: 11,
    },
    RangeCase {
        text: "aé🙂z",
        start: -2, end: 7, expected_start: 0, expected_end: 5,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 3, end: 10, expected_start: 3, expected_end: 10,
    },
    RangeCase {
        text: "ß漢字é",
        start: 2, end: 5, expected_start: 2, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 5, end: 9, expected_start: 5, expected_end: 6,
    },
    RangeCase {
        text: "mañana café",
        start: -2, end: 9, expected_start: 0, expected_end: 9,
    },
    RangeCase {
        text: "aé🙂z",
        start: 3, end: 2, expected_start: 2, expected_end: 4,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 2, end: 5, expected_start: 2, expected_end: 5,
    },
    RangeCase {
        text: "ß漢字é",
        start: 7, end: 0, expected_start: 5, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 7, end: -1, expected_start: 6, expected_end: 6,
    },
    RangeCase {
        text: "mañana café",
        start: 1, end: 10, expected_start: 1, expected_end: 10,
    },
    RangeCase {
        text: "aé🙂z",
        start: -2, end: 9, expected_start: 0, expected_end: 5,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 1, end: 0, expected_start: 1, expected_end: 1,
    },
    RangeCase {
        text: "ß漢字é",
        start: 2, end: 7, expected_start: 2, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: -2, end: 2, expected_start: 0, expected_end: 2,
    },
    RangeCase {
        text: "mañana café",
        start: 4, end: 11, expected_start: 4, expected_end: 11,
    },
    RangeCase {
        text: "aé🙂z",
        start: 3, end: 4, expected_start: 2, expected_end: 4,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 0, end: 15, expected_start: 0, expected_end: 13,
    },
    RangeCase {
        text: "ß漢字é",
        start: 7, end: 2, expected_start: 5, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 0, end: 5, expected_start: 0, expected_end: 5,
    },
    RangeCase {
        text: "mañana café",
        start: 7, end: 12, expected_start: 7, expected_end: 11,
    },
    RangeCase {
        text: "aé🙂z",
        start: -2, end: -1, expected_start: 0, expected_end: 0,
    },
    RangeCase {
        text: "StrudelOffice",
        start: -1, end: 10, expected_start: 0, expected_end: 10,
    },
    RangeCase {
        text: "ß漢字é",
        start: 2, end: 9, expected_start: 2, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 2, end: 8, expected_start: 2, expected_end: 6,
    },
    RangeCase {
        text: "mañana café",
        start: 10, end: 13, expected_start: 10, expected_end: 11,
    },
    RangeCase {
        text: "aé🙂z",
        start: 3, end: 6, expected_start: 2, expected_end: 5,
    },
    RangeCase {
        text: "StrudelOffice",
        start: -2, end: 5, expected_start: 0, expected_end: 5,
    },
    RangeCase {
        text: "ß漢字é",
        start: 7, end: 4, expected_start: 5, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 4, end: 11, expected_start: 3, expected_end: 6,
    },
    RangeCase {
        text: "mañana café",
        start: 13, end: 14, expected_start: 11, expected_end: 11,
    },
    RangeCase {
        text: "aé🙂z",
        start: -2, end: 1, expected_start: 0, expected_end: 1,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 15, end: 0, expected_start: 13, expected_end: 13,
    },
    RangeCase {
        text: "ß漢字é",
        start: 2, end: -1, expected_start: 2, expected_end: 2,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 6, end: 1, expected_start: 6, expected_end: 6,
    },
    RangeCase {
        text: "mañana café",
        start: 0, end: 15, expected_start: 0, expected_end: 11,
    },
    RangeCase {
        text: "aé🙂z",
        start: 3, end: 8, expected_start: 2, expected_end: 5,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 14, end: 15, expected_start: 13, expected_end: 13,
    },
    RangeCase {
        text: "ß漢字é",
        start: 7, end: 6, expected_start: 5, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 8, end: 4, expected_start: 6, expected_end: 6,
    },
    RangeCase {
        text: "mañana café",
        start: 3, end: 16, expected_start: 3, expected_end: 11,
    },
    RangeCase {
        text: "aé🙂z",
        start: -2, end: 3, expected_start: 0, expected_end: 4,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 13, end: 10, expected_start: 13, expected_end: 13,
    },
    RangeCase {
        text: "ß漢字é",
        start: 2, end: 1, expected_start: 2, expected_end: 2,
    },
    RangeCase {
        text: "😀x🧪y",
        start: -1, end: 7, expected_start: 0, expected_end: 6,
    },
    RangeCase {
        text: "mañana café",
        start: 6, end: -1, expected_start: 6, expected_end: 6,
    },
    RangeCase {
        text: "aé🙂z",
        start: 3, end: 10, expected_start: 2, expected_end: 5,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 12, end: 5, expected_start: 12, expected_end: 12,
    },
    RangeCase {
        text: "ß漢字é",
        start: 7, end: 8, expected_start: 5, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 1, end: 10, expected_start: 0, expected_end: 6,
    },
    RangeCase {
        text: "mañana café",
        start: 9, end: 0, expected_start: 9, expected_end: 9,
    },
    RangeCase {
        text: "aé🙂z",
        start: -2, end: 5, expected_start: 0, expected_end: 5,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 11, end: 0, expected_start: 11, expected_end: 11,
    },
    RangeCase {
        text: "ß漢字é",
        start: 2, end: 3, expected_start: 2, expected_end: 3,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 3, end: 0, expected_start: 3, expected_end: 3,
    },
    RangeCase {
        text: "mañana café",
        start: 12, end: 1, expected_start: 11, expected_end: 11,
    },
    RangeCase {
        text: "aé🙂z",
        start: 3, end: 0, expected_start: 2, expected_end: 4,
    },
    RangeCase {
        text: "StrudelOffice",
        start: 10, end: 15, expected_start: 10, expected_end: 13,
    },
    RangeCase {
        text: "ß漢字é",
        start: 7, end: 10, expected_start: 5, expected_end: 5,
    },
    RangeCase {
        text: "😀x🧪y",
        start: 5, end: 3, expected_start: 5, expected_end: 5,
    },
    RangeCase {
        text: "mañana café",
        start: -1, end: 2, expected_start: 0, expected_end: 2,
    },
    ];
    #[test]
    fn deterministic_utf8_boundary_matrix() {
        for case in RANGE_CASES {
            let actual = normalize_byte_range(case.text, case.start, case.end);
            assert_eq!((actual.start, actual.end), (case.expected_start, case.expected_end), "text={:?} range=({}, {})", case.text, case.start, case.end);
            assert!(case.text.is_char_boundary(actual.start));
            assert!(case.text.is_char_boundary(actual.end));
            assert!(actual.start <= actual.end && actual.end <= case.text.len());
        }
    }
    #[test]
    fn line_and_paragraph_ranges_cover_all_bytes_without_overlap() {
        let samples = ["", "one", "one\\ntwo", "a\\n\\nb", "é\\n🙂\\nend"];
        for sample in samples {
            let ranges = paragraph_ranges(sample);
            assert_eq!(ranges.first().map(|r| r.start), Some(0));
            assert_eq!(ranges.last().map(|r| r.end), Some(sample.len()));
            for pair in ranges.windows(2) { assert_eq!(pair[0].end + 1, pair[1].start); }
            for range in ranges { assert!(sample.is_char_boundary(range.start)); assert!(sample.is_char_boundary(range.end)); }
        }
    }
    #[test]
    fn line_queries_never_return_non_boundary_offsets() {
        let sample = "alpha\\néclair\\n🙂omega";
        for offset in 0..=sample.len() {
            let start = line_start(sample, offset); let end = line_end(sample, offset);
            assert!(sample.is_char_boundary(start)); assert!(sample.is_char_boundary(end));
            assert!(start <= end && end <= sample.len());
        }
    }
    #[test]
    fn byte_ranges_have_consistent_intersection_semantics() {
        for a in 0..64 { for b in a..64 { for c in 0..64 { for d in c..64 {
            let left = ByteRange { start: a, end: b }; let right = ByteRange { start: c, end: d };
            assert_eq!(left.intersects(right), a < d && c < b);
        }}}}
    }
}
