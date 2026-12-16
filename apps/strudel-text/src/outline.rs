//! Markdown heading extraction and hierarchical document navigation.
use std::ops::Range;
pub const MAX_OUTLINE_ENTRIES: usize = 20_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum HeadingLevel { One, Two, Three, Four, Five, Six }
impl HeadingLevel {
    pub fn number(self) -> u8 {
        match self { Self::One => 1, Self::Two => 2, Self::Three => 3, Self::Four => 4, Self::Five => 5, Self::Six => 6 }
    }
    pub fn from_number(value: u8) -> Option<Self> {
        match value { 1 => Some(Self::One), 2 => Some(Self::Two), 3 => Some(Self::Three), 4 => Some(Self::Four), 5 => Some(Self::Five), 6 => Some(Self::Six), _ => None }
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Heading { pub title: String, pub level: HeadingLevel, pub range: Range<usize>, pub paragraph_index: usize, pub explicit_id: Option<String> }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutlineNode { pub heading: Heading, pub children: Vec<OutlineNode> }
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DocumentOutline { pub headings: Vec<Heading>, pub roots: Vec<OutlineNode> }
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OutlineError { TooManyEntries }
impl std::fmt::Display for OutlineError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str("document contains too many headings") }
}
impl std::error::Error for OutlineError {}

fn parse_atx(line: &str) -> Option<(HeadingLevel, &str)> {
    let trimmed = line.trim_start();
    let count = trimmed.bytes().take_while(|byte| *byte == b'#').count();
    if count == 0 || count > 6 { return None; }
    let rest = trimmed.get(count..)?;
    if !rest.chars().next().is_some_and(char::is_whitespace) { return None; }
    let title = rest.trim().trim_end_matches('#').trim_end();
    if title.is_empty() { return None; }
    Some((HeadingLevel::from_number(count as u8)?, title))
}
fn setext_level(line: &str) -> Option<HeadingLevel> {
    let trimmed = line.trim();
    if trimmed.is_empty() { return None; }
    if trimmed.bytes().all(|byte| byte == b'=') { Some(HeadingLevel::One) }
    else if trimmed.bytes().all(|byte| byte == b'-') { Some(HeadingLevel::Two) }
    else { None }
}
fn extract_id(title: &str) -> (&str, Option<String>) {
    if let Some(start) = title.rfind(" {#") {
        if title.ends_with('}') && start + 3 < title.len() - 1 {
            let id = &title[start + 3..title.len() - 1];
            if id.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_') {
                return (title[..start].trim_end(), Some(id.to_owned()));
            }
        }
    }
    (title, None)
}
impl DocumentOutline {
    pub fn from_markdown(source: &str) -> Result<Self, OutlineError> {
        let mut headings = Vec::new();
        let mut offset = 0usize;
        let mut paragraph_index = 0usize;
        let mut in_fence = false;
        let mut previous: Option<(usize, String, usize)> = None;
        for line_with_ending in source.split_inclusive('\n') {
            let line = line_with_ending.trim_end_matches(&['\r', '\n'][..]);
            let bytes = line.as_bytes();
            if bytes.starts_with(&[96, 96, 96]) || line.trim_start().starts_with("~~~") {
                in_fence = !in_fence;
                previous = None;
                offset += line_with_ending.len();
                paragraph_index += 1;
                continue;
            }
            if !in_fence {
                if let Some((level, title)) = parse_atx(line) {
                    let (title, explicit_id) = extract_id(title);
                    headings.push(Heading { title: title.to_owned(), level, range: offset..offset + line.len(), paragraph_index, explicit_id });
                    previous = None;
                } else if let Some(level) = setext_level(line) {
                    if let Some((start, title, index)) = previous.take() {
                        headings.push(Heading { title, level, range: start..offset + line.len(), paragraph_index: index, explicit_id: None });
                    }
                } else if !line.trim().is_empty() {
                    previous = Some((offset, line.trim().to_owned(), paragraph_index));
                } else { previous = None; }
            } else { previous = None; }
            offset += line_with_ending.len();
            paragraph_index += 1;
            if headings.len() > MAX_OUTLINE_ENTRIES { return Err(OutlineError::TooManyEntries); }
        }
        let roots = build_tree(&headings);
        Ok(Self { headings, roots })
    }
    pub fn heading_at(&self, offset: usize) -> Option<&Heading> {
        self.headings.iter().find(|heading| offset >= heading.range.start && offset <= heading.range.end)
    }
    pub fn previous(&self, offset: usize) -> Option<&Heading> {
        self.headings.iter().rev().find(|heading| heading.range.start < offset)
    }
    pub fn next(&self, offset: usize) -> Option<&Heading> {
        self.headings.iter().find(|heading| heading.range.start > offset)
    }
    pub fn find(&self, query: &str, case_sensitive: bool) -> Vec<&Heading> {
        self.headings.iter().filter(|heading| {
            if case_sensitive { heading.title.contains(query) }
            else { heading.title.to_lowercase().contains(&query.to_lowercase()) }
        }).collect()
    }
    pub fn to_markdown_toc(&self) -> String {
        let mut output = String::new();
        for heading in &self.headings {
            let indent = "  ".repeat(heading.level.number().saturating_sub(1) as usize);
            let slug = heading.explicit_id.clone().unwrap_or_else(|| slugify(&heading.title));
            output.push_str(&format!("{indent}- [{}](#{slug})\n", heading.title));
        }
        output
    }
    pub fn flat_count(&self) -> usize { self.headings.len() }
}
fn build_tree(headings: &[Heading]) -> Vec<OutlineNode> {
    let mut roots = Vec::new();
    let mut stack: Vec<OutlineNode> = Vec::new();
    for heading in headings {
        let level = heading.level.number();
        while stack.last().is_some_and(|node| node.heading.level.number() >= level) {
            let node = stack.pop().unwrap();
            if let Some(parent) = stack.last_mut() { parent.children.push(node); }
            else { roots.push(node); }
        }
        stack.push(OutlineNode { heading: heading.clone(), children: Vec::new() });
    }
    while let Some(node) = stack.pop() {
        if let Some(parent) = stack.last_mut() { parent.children.push(node); }
        else { roots.push(node); }
    }
    roots
}
fn slugify(value: &str) -> String {
    let mut output = String::new();
    let mut separator = false;
    for character in value.chars().flat_map(char::to_lowercase) {
        if character.is_alphanumeric() {
            if separator && !output.is_empty() { output.push('-'); }
            output.push(character);
            separator = false;
        } else { separator = true; }
    }
    output
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn extracts_atx_heading_levels() {
        let outline = DocumentOutline::from_markdown("# Title\n## Section\n### Detail\n").unwrap();
        assert_eq!(outline.headings.len(), 3);
        assert_eq!(outline.headings[2].level, HeadingLevel::Three);
    }
    #[test] fn extracts_setext_headings() {
        let outline = DocumentOutline::from_markdown("Main title\n==========\nSub title\n----------\n").unwrap();
        assert_eq!(outline.headings.len(), 2);
        assert_eq!(outline.headings[0].level, HeadingLevel::One);
        assert_eq!(outline.headings[1].level, HeadingLevel::Two);
    }
    #[test] fn ignores_headings_inside_fenced_code() {
        let source = format!("# Real\n{}md\n# Example\n{}\n## Also real\n", "\x60\x60\x60", "\x60\x60\x60");
        let outline = DocumentOutline::from_markdown(&source).unwrap();
        assert_eq!(outline.headings.len(), 2);
    }
    #[test] fn parses_explicit_heading_ids() {
        let outline = DocumentOutline::from_markdown("# Custom title {#intro}\n").unwrap();
        assert_eq!(outline.headings[0].explicit_id.as_deref(), Some("intro"));
    }
    #[test] fn builds_nested_heading_hierarchy() {
        let outline = DocumentOutline::from_markdown("# One\n## Two\n### Three\n## Four\n# Five\n").unwrap();
        assert_eq!(outline.roots.len(), 2);
        assert_eq!(outline.roots[0].children.len(), 2);
        assert_eq!(outline.roots[0].children[0].children.len(), 1);
    }
    #[test] fn navigation_finds_previous_next_and_current_headings() {
        let outline = DocumentOutline::from_markdown("# One\n## Two\n# Three\n").unwrap();
        assert_eq!(outline.heading_at(2).unwrap().title, "One");
        assert_eq!(outline.next(0).unwrap().title, "Two");
        assert_eq!(outline.previous(20).unwrap().title, "Three");
    }
    #[test] fn heading_search_can_ignore_case() {
        let outline = DocumentOutline::from_markdown("# StrudelText\n").unwrap();
        assert_eq!(outline.find("strudel", false).len(), 1);
        assert!(outline.find("strudel", true).is_empty());
    }
    #[test] fn creates_nested_markdown_table_of_contents() {
        let outline = DocumentOutline::from_markdown("# Intro\n## Getting Started\n").unwrap();
        let toc = outline.to_markdown_toc();
        assert!(toc.contains("[Intro](#intro)"));
        assert!(toc.contains("  - [Getting Started](#getting-started)"));
    }
    #[test] fn heading_ranges_use_utf8_byte_offsets() {
        let source = "# Überschrift\n";
        let outline = DocumentOutline::from_markdown(source).unwrap();
        assert_eq!(&source[outline.headings[0].range.clone()], "# Überschrift");
    }
}