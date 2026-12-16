//! Bounded line-oriented document comparison.
pub const MAX_DIFF_LINES: usize = 20_000;
pub const MAX_DIFF_MATRIX_CELLS: usize = 4_000_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiffKind { Equal, Insert, Delete }

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiffOperation {
    pub kind: DiffKind,
    pub left_line: Option<usize>,
    pub right_line: Option<usize>,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiffHunk {
    pub left_range: std::ops::Range<usize>,
    pub right_range: std::ops::Range<usize>,
    pub operations: Vec<DiffOperation>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentDiff {
    pub operations: Vec<DiffOperation>,
    pub hunks: Vec<DiffHunk>,
    pub unchanged_lines: usize,
    pub inserted_lines: usize,
    pub deleted_lines: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CompareError { TooManyLines, TooComplex, InvalidContext }

impl std::fmt::Display for CompareError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::TooManyLines => "document exceeds the comparison line limit",
            Self::TooComplex => "document comparison exceeds the dynamic-programming budget",
            Self::InvalidContext => "comparison context is invalid",
        })
    }
}
impl std::error::Error for CompareError {}

fn lines(text: &str) -> Vec<String> {
    if text.is_empty() { Vec::new() } else { text.split_inclusive('\n').map(str::to_owned).collect() }
}

pub fn compare(left: &str, right: &str, context: usize) -> Result<DocumentDiff, CompareError> {
    if context > 100 { return Err(CompareError::InvalidContext); }
    let left = lines(left);
    let right = lines(right);
    if left.len() > MAX_DIFF_LINES || right.len() > MAX_DIFF_LINES {
        return Err(CompareError::TooManyLines);
    }
    let rows = left.len() + 1;
    let columns = right.len() + 1;
    if rows.saturating_mul(columns) > MAX_DIFF_MATRIX_CELLS {
        return Err(CompareError::TooComplex);
    }
    let mut lcs = vec![0u32; rows * columns];
    for i in (0..left.len()).rev() {
        for j in (0..right.len()).rev() {
            let index = i * columns + j;
            lcs[index] = if left[i] == right[j] {
                1 + lcs[(i + 1) * columns + j + 1]
            } else {
                lcs[(i + 1) * columns + j].max(lcs[i * columns + j + 1])
            };
        }
    }
    let mut operations = Vec::new();
    let (mut i, mut j) = (0usize, 0usize);
    while i < left.len() || j < right.len() {
        if i < left.len() && j < right.len() && left[i] == right[j] {
            operations.push(DiffOperation { kind: DiffKind::Equal, left_line: Some(i), right_line: Some(j), text: left[i].clone() });
            i += 1; j += 1;
        } else if j < right.len() && (i == left.len() || lcs[i * columns + j + 1] >= lcs[(i + 1) * columns + j]) {
            operations.push(DiffOperation { kind: DiffKind::Insert, left_line: None, right_line: Some(j), text: right[j].clone() });
            j += 1;
        } else {
            operations.push(DiffOperation { kind: DiffKind::Delete, left_line: Some(i), right_line: None, text: left[i].clone() });
            i += 1;
        }
    }
    Ok(summarize(operations, context))
}

fn summarize(operations: Vec<DiffOperation>, context: usize) -> DocumentDiff {
    let unchanged_lines = operations.iter().filter(|op| op.kind == DiffKind::Equal).count();
    let inserted_lines = operations.iter().filter(|op| op.kind == DiffKind::Insert).count();
    let deleted_lines = operations.iter().filter(|op| op.kind == DiffKind::Delete).count();
    let changed = operations.iter().enumerate().filter(|(_, op)| op.kind != DiffKind::Equal).map(|(i, _)| i).collect::<Vec<_>>();
    let mut ranges: Vec<std::ops::Range<usize>> = Vec::new();
    for index in changed {
        let start = index.saturating_sub(context);
        let end = (index + context + 1).min(operations.len());
        if let Some(last) = ranges.last_mut() {
            if start <= last.end { last.end = last.end.max(end); continue; }
        }
        ranges.push(start..end);
    }
    let hunks = ranges.into_iter().map(|range| {
        let chunk = operations[range].to_vec();
        let left_start = chunk.iter().filter_map(|op| op.left_line).min().unwrap_or(0);
        let right_start = chunk.iter().filter_map(|op| op.right_line).min().unwrap_or(0);
        let left_end = chunk.iter().filter_map(|op| op.left_line).max().map_or(left_start, |n| n + 1);
        let right_end = chunk.iter().filter_map(|op| op.right_line).max().map_or(right_start, |n| n + 1);
        DiffHunk { left_range: left_start..left_end, right_range: right_start..right_end, operations: chunk }
    }).collect();
    DocumentDiff { operations, hunks, unchanged_lines, inserted_lines, deleted_lines }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MergeResult { Merged(String), Conflict { base: String, ours: String, theirs: String } }

pub fn merge_three_way(base: &str, ours: &str, theirs: &str) -> MergeResult {
    if ours == theirs { MergeResult::Merged(ours.to_owned()) }
    else if ours == base { MergeResult::Merged(theirs.to_owned()) }
    else if theirs == base { MergeResult::Merged(ours.to_owned()) }
    else { MergeResult::Conflict { base: base.to_owned(), ours: ours.to_owned(), theirs: theirs.to_owned() } }
}

impl DocumentDiff {
    pub fn is_identical(&self) -> bool { self.inserted_lines == 0 && self.deleted_lines == 0 }
    pub fn changed_line_count(&self) -> usize { self.inserted_lines + self.deleted_lines }
    pub fn unified_text(&self) -> String {
        let mut output = String::new();
        for hunk in &self.hunks {
            output.push_str(&format!("@@ -{},{} +{},{} @@\n", hunk.left_range.start + 1, hunk.left_range.len(), hunk.right_range.start + 1, hunk.right_range.len()));
            for operation in &hunk.operations {
                output.push(match operation.kind { DiffKind::Equal => ' ', DiffKind::Insert => '+', DiffKind::Delete => '-' });
                output.push_str(&operation.text);
                if !operation.text.ends_with('\n') { output.push('\n'); }
            }
        }
        output
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn identical_documents_have_no_hunks() {
        let diff = compare("one\ntwo", "one\ntwo", 3).unwrap();
        assert!(diff.is_identical()); assert!(diff.hunks.is_empty()); assert_eq!(diff.unchanged_lines, 2);
    }
    #[test] fn detects_insertions_and_deletions() {
        let diff = compare("one\ntwo\n", "one\nthree\n", 0).unwrap();
        assert_eq!(diff.deleted_lines, 1); assert_eq!(diff.inserted_lines, 1);
    }
    #[test] fn context_expands_change_hunks() {
        let diff = compare("a\nb\nc\nd\n", "a\nx\nc\nd\n", 1).unwrap();
        assert!(diff.hunks[0].operations.len() >= 3);
    }
    #[test] fn unified_output_marks_changes() {
        let output = compare("before\n", "after\n", 0).unwrap().unified_text();
        assert!(output.contains("-before")); assert!(output.contains("+after"));
    }
    #[test] fn empty_documents_are_supported() {
        assert!(compare("", "", 0).unwrap().is_identical());
        assert_eq!(compare("", "new", 0).unwrap().inserted_lines, 1);
    }
    #[test] fn rejects_excessive_context() { assert_eq!(compare("a", "b", 101), Err(CompareError::InvalidContext)); }
    #[test] fn three_way_merge_accepts_single_side_changes() {
        assert_eq!(merge_three_way("base", "base", "theirs"), MergeResult::Merged("theirs".into()));
        assert_eq!(merge_three_way("base", "ours", "base"), MergeResult::Merged("ours".into()));
    }
    #[test] fn three_way_merge_reports_conflicts() {
        assert!(matches!(merge_three_way("base", "ours", "theirs"), MergeResult::Conflict { .. }));
    }
    #[test] fn diff_summary_counts_multiple_changes() {
        let diff = compare("a\nb\nc\n", "x\nb\ny\n", 0).unwrap();
        assert_eq!(diff.changed_line_count(), 4); assert_eq!(diff.unchanged_lines, 1);
    }
}