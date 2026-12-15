//! Bounded piece-table storage for large text documents.
//!
//! The editor still uses egui's String-backed widget. This engine is the
//! storage foundation for migrating editing commands without copying the whole
//! document on each keystroke. Public offsets are UTF-8 byte offsets.
use std::ops::Range;

pub const MAX_DOCUMENT_BYTES: usize = 25 * 1024 * 1024;
pub const MAX_ADDED_BYTES: usize = 25 * 1024 * 1024;
pub const MAX_PIECES: usize = 100_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Source { Original, Add }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Piece { source: Source, start: usize, end: usize }

impl Piece {
    fn len(self) -> usize { self.end - self.start }
    fn is_empty(self) -> bool { self.start == self.end }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TextBufferError {
    DocumentTooLarge, AddBufferTooLarge, TooManyPieces, InvalidRange, NotCharBoundary,
}

impl std::fmt::Display for TextBufferError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::DocumentTooLarge => "text document exceeds the configured byte limit",
            Self::AddBufferTooLarge => "piece-table edit buffer reached its byte limit; compact the document",
            Self::TooManyPieces => "text document has too many edit fragments; compact the document",
            Self::InvalidRange => "text range is outside the document or has reversed bounds",
            Self::NotCharBoundary => "text offset splits a UTF-8 character",
        })
    }
}
impl std::error::Error for TextBufferError {}

/// Append-only piece table with bounded document, add-buffer and piece counts.
/// Deleted bytes remain in the append buffer until explicit idle-time compaction.
#[derive(Debug, Clone)]
pub struct TextBuffer {
    original: String,
    add: String,
    pieces: Vec<Piece>,
    len: usize,
}

impl Default for TextBuffer { fn default() -> Self { Self::new("") } }

impl TextBuffer {
    pub fn new(text: impl Into<String>) -> Self {
        let original = text.into();
        let len = original.len();
        let pieces = if len == 0 { Vec::new() } else {
            vec![Piece { source: Source::Original, start: 0, end: len }]
        };
        Self { original, add: String::new(), pieces, len }
    }

    pub fn len_bytes(&self) -> usize { self.len }
    pub fn is_empty(&self) -> bool { self.len == 0 }
    pub fn piece_count(&self) -> usize { self.pieces.len() }
    pub fn added_bytes(&self) -> usize { self.add.len() }
    pub fn retained_bytes(&self) -> usize {
        self.original.capacity().saturating_add(self.add.capacity())
            .saturating_add(self.pieces.capacity().saturating_mul(std::mem::size_of::<Piece>()))
    }
    pub fn should_compact(&self) -> bool {
        self.add.len() >= 1024 * 1024 && self.add.len() > self.len.saturating_mul(2).max(64 * 1024)
    }

    fn source_text(&self, source: Source) -> &str {
        match source { Source::Original => &self.original, Source::Add => &self.add }
    }
    fn piece_text(&self, piece: Piece) -> &str {
        &self.source_text(piece.source)[piece.start..piece.end]
    }

    fn check_offset(&self, offset: usize) -> Result<(), TextBufferError> {
        if offset > self.len { return Err(TextBufferError::InvalidRange); }
        if offset == self.len { return Ok(()); }
        let mut logical = 0usize;
        for piece in &self.pieces {
            let end = logical + piece.len();
            if offset <= end {
                let local = piece.start + offset.saturating_sub(logical);
                return if self.source_text(piece.source).is_char_boundary(local) {
                    Ok(())
                } else { Err(TextBufferError::NotCharBoundary) };
            }
            logical = end;
        }
        Ok(())
    }

    fn check_range(&self, range: &Range<usize>) -> Result<(), TextBufferError> {
        if range.start > range.end || range.end > self.len { return Err(TextBufferError::InvalidRange); }
        self.check_offset(range.start)?;
        self.check_offset(range.end)
    }

    fn split_at(&mut self, offset: usize) -> Result<usize, TextBufferError> {
        self.check_offset(offset)?;
        if offset == 0 { return Ok(0); }
        if offset == self.len { return Ok(self.pieces.len()); }
        let mut logical = 0usize;
        for index in 0..self.pieces.len() {
            let piece = self.pieces[index];
            let next = logical + piece.len();
            if offset == logical { return Ok(index); }
            if offset == next { return Ok(index + 1); }
            if offset < next {
                let split = piece.start + offset - logical;
                self.pieces[index] = Piece { end: split, ..piece };
                self.pieces.insert(index + 1, Piece { start: split, ..piece });
                return Ok(index + 1);
            }
            logical = next;
        }
        Ok(self.pieces.len())
    }

    fn coalesce(&mut self) {
        let mut write = 0usize;
        for read in 0..self.pieces.len() {
            let piece = self.pieces[read];
            if piece.is_empty() { continue; }
            if write > 0 {
                let previous = &mut self.pieces[write - 1];
                if previous.source == piece.source && previous.end == piece.start {
                    previous.end = piece.end;
                    continue;
                }
            }
            self.pieces[write] = piece;
            write += 1;
        }
        self.pieces.truncate(write);
    }

    pub fn insert(&mut self, offset: usize, text: &str) -> Result<(), TextBufferError> {
        self.check_offset(offset)?;
        if text.is_empty() { return Ok(()); }
        if self.len.saturating_add(text.len()) > MAX_DOCUMENT_BYTES {
            return Err(TextBufferError::DocumentTooLarge);
        }
        if self.add.len().saturating_add(text.len()) > MAX_ADDED_BYTES {
            return Err(TextBufferError::AddBufferTooLarge);
        }
        if self.pieces.len().saturating_add(2) > MAX_PIECES {
            return Err(TextBufferError::TooManyPieces);
        }
        let index = self.split_at(offset)?;
        let start = self.add.len();
        self.add.push_str(text);
        self.pieces.insert(index, Piece { source: Source::Add, start, end: start + text.len() });
        self.len += text.len();
        self.coalesce();
        Ok(())
    }

    pub fn delete(&mut self, range: Range<usize>) -> Result<(), TextBufferError> {
        self.check_range(&range)?;
        if range.is_empty() { return Ok(()); }
        let end = self.split_at(range.end)?;
        let start = self.split_at(range.start)?;
        self.pieces.drain(start..end);
        self.len -= range.end - range.start;
        self.coalesce();
        Ok(())
    }

    pub fn replace(&mut self, range: Range<usize>, text: &str) -> Result<(), TextBufferError> {
        self.check_range(&range)?;
        let resulting_len = self.len - (range.end - range.start);
        if resulting_len.saturating_add(text.len()) > MAX_DOCUMENT_BYTES {
            return Err(TextBufferError::DocumentTooLarge);
        }
        if self.add.len().saturating_add(text.len()) > MAX_ADDED_BYTES {
            return Err(TextBufferError::AddBufferTooLarge);
        }
        if range.is_empty() { return self.insert(range.start, text); }
        let end = self.split_at(range.end)?;
        let start = self.split_at(range.start)?;
        self.pieces.drain(start..end);
        self.len = resulting_len;
        self.coalesce();
        self.insert(range.start, text)
    }

    pub fn slice(&self, range: Range<usize>) -> Result<String, TextBufferError> {
        self.check_range(&range)?;
        if range.is_empty() { return Ok(String::new()); }
        let mut output = String::with_capacity(range.end - range.start);
        let mut logical = 0usize;
        for piece in &self.pieces {
            let piece_end = logical + piece.len();
            let start = range.start.max(logical);
            let end = range.end.min(piece_end);
            if start < end {
                let local_start = piece.start + start - logical;
                let local_end = piece.start + end - logical;
                output.push_str(&self.source_text(piece.source)[local_start..local_end]);
            }
            if piece_end >= range.end { break; }
            logical = piece_end;
        }
        Ok(output)
    }

    pub fn to_string(&self) -> String {
        let mut output = String::with_capacity(self.len);
        for piece in &self.pieces { output.push_str(self.piece_text(*piece)); }
        output
    }
    pub fn char_count(&self) -> usize {
        self.pieces.iter().map(|piece| self.piece_text(*piece).chars().count()).sum()
    }
    pub fn line_count(&self) -> usize {
        if self.len == 0 { return 0; }
        1 + self.pieces.iter().map(|piece| self.piece_text(*piece).bytes().filter(|b| *b == b'\n').count()).sum::<usize>()
    }
    pub fn line_start(&self, line: usize) -> Option<usize> {
        if line == 0 { return (!self.is_empty()).then_some(0); }
        let mut current_line = 0usize;
        let mut logical = 0usize;
        for piece in &self.pieces {
            for (offset, byte) in self.piece_text(*piece).bytes().enumerate() {
                if byte == b'\n' {
                    current_line += 1;
                    if current_line == line { return Some(logical + offset + 1); }
                }
            }
            logical += piece.len();
        }
        None
    }

    /// Rebuilds the source buffers from live text. Call only at an idle boundary.
    pub fn compact(&mut self) {
        let text = self.to_string();
        let len = text.len();
        self.original = text;
        self.add.clear();
        self.pieces.clear();
        if len > 0 { self.pieces.push(Piece { source: Source::Original, start: 0, end: len }); }
        self.len = len;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn insert_delete_round_trip() {
        let mut b = TextBuffer::new("Hello world");
        b.insert(6, "Strudel ").unwrap();
        assert_eq!(b.to_string(), "Hello Strudel world");
        b.delete(6..14).unwrap();
        assert_eq!(b.to_string(), "Hello world");
    }
    #[test] fn replace_rejects_invalid_range_without_mutation() {
        let mut b = TextBuffer::new("abcdef");
        assert_eq!(b.replace(2..99, "x"), Err(TextBufferError::InvalidRange));
        assert_eq!(b.to_string(), "abcdef");
        b.replace(1..5, "XYZ").unwrap();
        assert_eq!(b.to_string(), "aXYZf");
    }
    #[test] fn unicode_offsets_must_be_utf8_boundaries() {
        let mut b = TextBuffer::new("A🦀B");
        assert_eq!(b.insert(2, "x"), Err(TextBufferError::NotCharBoundary));
        b.insert(5, "✓").unwrap();
        assert_eq!(b.to_string(), "A🦀✓B");
        assert_eq!(b.char_count(), 4);
    }
    #[test] fn slices_cross_original_and_added_pieces() {
        let mut b = TextBuffer::new("abcdef");
        b.insert(3, "XYZ").unwrap();
        assert_eq!(b.slice(1..7).unwrap(), "bcXYZd");
    }
    #[test] fn line_index_survives_edits_and_compaction() {
        let mut b = TextBuffer::new("one\ntwo\nthree");
        b.insert(4, "inserted\n").unwrap();
        assert_eq!(b.line_count(), 4);
        assert_eq!(b.line_start(2), Some(13));
        b.delete(4..13).unwrap();
        assert_eq!(b.to_string(), "one\ntwo\nthree");
        b.compact();
        assert_eq!(b.line_count(), 3);
        assert_eq!(b.line_start(2), Some(8));
        assert_eq!(b.piece_count(), 1);
        assert_eq!(b.added_bytes(), 0);
    }
    #[test] fn compaction_reclaims_dead_append_history() {
        let mut b = TextBuffer::new("a long original document");
        for _ in 0..20 { b.insert(1, "x").unwrap(); b.delete(1..2).unwrap(); }
        let expected = b.to_string();
        assert!(b.added_bytes() > 0);
        b.compact();
        assert_eq!(b.to_string(), expected);
        assert_eq!(b.added_bytes(), 0);
        assert!(b.retained_bytes() >= b.len_bytes());
    }
    #[test] fn empty_buffer_has_no_phantom_line_or_piece() {
        let b = TextBuffer::default();
        assert!(b.is_empty());
        assert_eq!(b.line_count(), 0);
        assert_eq!(b.line_start(0), None);
        assert_eq!(b.piece_count(), 0);
    }
    #[test] fn append_and_delete_keep_adjacent_pieces_coalesced() {
        let mut b = TextBuffer::new("base");
        for _ in 0..100 { let end = b.len_bytes(); b.insert(end, "x").unwrap(); }
        assert!(b.piece_count() <= 2);
        b.delete(4..b.len_bytes()).unwrap();
        assert_eq!(b.to_string(), "base");
    }
}
