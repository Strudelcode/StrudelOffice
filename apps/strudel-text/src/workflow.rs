//! Offline document workflow primitives.
//!
//! The module deliberately stores stable identifiers and compact metadata.
//! It does not own the editor's text buffer and never duplicates document text.
//! The live UI can resolve anchors against the current document revision.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

pub const MAX_BOOKMARKS: usize = 10_000;
pub const MAX_COMMENTS: usize = 20_000;
pub const MAX_COMMENT_BYTES: usize = 8 * 1024;
pub const MAX_TASKS: usize = 10_000;
pub const MAX_REVISION_LABEL_BYTES: usize = 256;
pub const MAX_HISTORY: usize = 256;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct WorkflowId(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TextAnchor {
    pub start: usize,
    pub end: usize,
    pub revision: u64,
}

impl TextAnchor {
    pub fn new(start: usize, end: usize, revision: u64) -> Result<Self, WorkflowError> {
        if start > end { return Err(WorkflowError::InvalidRange); }
        Ok(Self { start, end, revision })
    }
    pub fn is_empty(&self) -> bool { self.start == self.end }
    pub fn len(&self) -> usize { self.end.saturating_sub(self.start) }
    pub fn intersects(&self, other: &Self) -> bool {
        self.start < other.end && other.start < self.end
    }
    pub fn contains(&self, offset: usize) -> bool {
        self.start <= offset && offset < self.end
    }
    pub fn clamp_to(&self, len: usize) -> Self {
        let start = self.start.min(len);
        let end = self.end.min(len).max(start);
        Self { start, end, revision: self.revision }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum BookmarkKind {
    Generic,
    Heading,
    Figure,
    Table,
    Citation,
    Review,
    Custom(String),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bookmark {
    pub id: WorkflowId,
    pub name: String,
    pub kind: BookmarkKind,
    pub anchor: TextAnchor,
    pub color: Option<[u8; 4]>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CommentStatus { Open, Resolved, Reopened }

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommentReply {
    pub author: String,
    pub body: String,
    pub created_at: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewComment {
    pub id: WorkflowId,
    pub author: String,
    pub body: String,
    pub anchor: TextAnchor,
    pub status: CommentStatus,
    pub created_at: u64,
    pub updated_at: u64,
    pub replies: Vec<CommentReply>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TaskState { Open, InProgress, Done, Cancelled }

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DocumentTask {
    pub id: WorkflowId,
    pub title: String,
    pub details: String,
    pub state: TaskState,
    pub assignee: Option<String>,
    pub due_at: Option<u64>,
    pub anchor: Option<TextAnchor>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RevisionLabel {
    pub revision: u64,
    pub label: String,
    pub created_at: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkflowSnapshot {
    pub next_id: u64,
    pub bookmarks: Vec<Bookmark>,
    pub comments: Vec<ReviewComment>,
    pub tasks: Vec<DocumentTask>,
    pub labels: Vec<RevisionLabel>,
}

impl Default for WorkflowSnapshot {
    fn default() -> Self {
        Self { next_id: 1, bookmarks: Vec::new(), comments: Vec::new(), tasks: Vec::new(), labels: Vec::new() }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WorkflowError {
    InvalidRange,
    EmptyName,
    DuplicateName,
    MissingItem,
    ResourceLimit,
    TextTooLarge,
    InvalidTransition,
    StaleAnchor,
    InvalidRevision,
}

impl WorkflowSnapshot {
    fn allocate(&mut self) -> Result<WorkflowId, WorkflowError> {
        let id = WorkflowId(self.next_id.max(1));
        self.next_id = self.next_id.checked_add(1).ok_or(WorkflowError::ResourceLimit)?;
        Ok(id)
    }

    pub fn validate(&self) -> Result<(), WorkflowError> {
        if self.bookmarks.len() > MAX_BOOKMARKS || self.comments.len() > MAX_COMMENTS || self.tasks.len() > MAX_TASKS {
            return Err(WorkflowError::ResourceLimit);
        }
        let mut ids = BTreeSet::new();
        for item in &self.bookmarks {
            if item.name.trim().is_empty() { return Err(WorkflowError::EmptyName); }
            if !ids.insert(item.id) { return Err(WorkflowError::DuplicateName); }
            if item.anchor.start > item.anchor.end { return Err(WorkflowError::InvalidRange); }
        }
        for item in &self.comments {
            if !ids.insert(item.id) { return Err(WorkflowError::DuplicateName); }
            if item.body.len() > MAX_COMMENT_BYTES || item.anchor.start > item.anchor.end { return Err(WorkflowError::TextTooLarge); }
            if item.replies.iter().any(|reply| reply.body.len() > MAX_COMMENT_BYTES) { return Err(WorkflowError::TextTooLarge); }
        }
        for item in &self.tasks {
            if !ids.insert(item.id) { return Err(WorkflowError::DuplicateName); }
            if item.title.trim().is_empty() || item.title.len() > MAX_COMMENT_BYTES || item.details.len() > MAX_COMMENT_BYTES {
                return Err(WorkflowError::TextTooLarge);
            }
        }
        if self.labels.iter().any(|label| label.label.len() > MAX_REVISION_LABEL_BYTES) {
            return Err(WorkflowError::TextTooLarge);
        }
        Ok(())
    }

    pub fn add_bookmark(&mut self, name: String, kind: BookmarkKind, anchor: TextAnchor) -> Result<WorkflowId, WorkflowError> {
        if self.bookmarks.len() >= MAX_BOOKMARKS { return Err(WorkflowError::ResourceLimit); }
        let normalized = name.trim();
        if normalized.is_empty() { return Err(WorkflowError::EmptyName); }
        if self.bookmarks.iter().any(|item| item.name.eq_ignore_ascii_case(normalized)) { return Err(WorkflowError::DuplicateName); }
        let id = self.allocate()?;
        self.bookmarks.push(Bookmark { id, name: normalized.to_owned(), kind, anchor, color: None });
        Ok(id)
    }

    pub fn rename_bookmark(&mut self, id: WorkflowId, name: &str) -> Result<(), WorkflowError> {
        let name = name.trim();
        if name.is_empty() { return Err(WorkflowError::EmptyName); }
        if self.bookmarks.iter().any(|item| item.id != id && item.name.eq_ignore_ascii_case(name)) { return Err(WorkflowError::DuplicateName); }
        let item = self.bookmarks.iter_mut().find(|item| item.id == id).ok_or(WorkflowError::MissingItem)?;
        item.name = name.to_owned();
        Ok(())
    }

    pub fn remove_bookmark(&mut self, id: WorkflowId) -> Result<Bookmark, WorkflowError> {
        let index = self.bookmarks.iter().position(|item| item.id == id).ok_or(WorkflowError::MissingItem)?;
        Ok(self.bookmarks.remove(index))
    }

    pub fn add_comment(&mut self, author: String, body: String, anchor: TextAnchor, now: u64) -> Result<WorkflowId, WorkflowError> {
        if self.comments.len() >= MAX_COMMENTS { return Err(WorkflowError::ResourceLimit); }
        if body.len() > MAX_COMMENT_BYTES || author.len() > 256 { return Err(WorkflowError::TextTooLarge); }
        let id = self.allocate()?;
        self.comments.push(ReviewComment { id, author, body, anchor, status: CommentStatus::Open, created_at: now, updated_at: now, replies: Vec::new() });
        Ok(id)
    }

    pub fn reply(&mut self, id: WorkflowId, author: String, body: String, now: u64) -> Result<(), WorkflowError> {
        if body.len() > MAX_COMMENT_BYTES || author.len() > 256 { return Err(WorkflowError::TextTooLarge); }
        let comment = self.comments.iter_mut().find(|item| item.id == id).ok_or(WorkflowError::MissingItem)?;
        if comment.replies.len() >= 1_000 { return Err(WorkflowError::ResourceLimit); }
        comment.replies.push(CommentReply { author, body, created_at: now });
        comment.updated_at = now;
        Ok(())
    }

    pub fn set_comment_status(&mut self, id: WorkflowId, status: CommentStatus, now: u64) -> Result<(), WorkflowError> {
        let comment = self.comments.iter_mut().find(|item| item.id == id).ok_or(WorkflowError::MissingItem)?;
        match (&comment.status, &status) {
            (CommentStatus::Resolved, CommentStatus::Open) => return Err(WorkflowError::InvalidTransition),
            (CommentStatus::Resolved, CommentStatus::Reopened) => {}
            _ => {}
        }
        comment.status = status;
        comment.updated_at = now;
        Ok(())
    }

    pub fn add_task(&mut self, title: String, details: String, anchor: Option<TextAnchor>) -> Result<WorkflowId, WorkflowError> {
        if self.tasks.len() >= MAX_TASKS { return Err(WorkflowError::ResourceLimit); }
        if title.trim().is_empty() { return Err(WorkflowError::EmptyName); }
        if title.len() > MAX_COMMENT_BYTES || details.len() > MAX_COMMENT_BYTES { return Err(WorkflowError::TextTooLarge); }
        let id = self.allocate()?;
        self.tasks.push(DocumentTask { id, title, details, state: TaskState::Open, assignee: None, due_at: None, anchor });
        Ok(id)
    }

    pub fn transition_task(&mut self, id: WorkflowId, next: TaskState) -> Result<(), WorkflowError> {
        let task = self.tasks.iter_mut().find(|item| item.id == id).ok_or(WorkflowError::MissingItem)?;
        let valid = matches!((&task.state, &next),
            (TaskState::Open, TaskState::InProgress | TaskState::Cancelled) |
            (TaskState::InProgress, TaskState::Done | TaskState::Open | TaskState::Cancelled) |
            (TaskState::Done, TaskState::Open) |
            (TaskState::Cancelled, TaskState::Open));
        if !valid && task.state != next { return Err(WorkflowError::InvalidTransition); }
        task.state = next;
        Ok(())
    }

    pub fn label_revision(&mut self, revision: u64, label: String, now: u64) -> Result<(), WorkflowError> {
        if label.trim().is_empty() { return Err(WorkflowError::EmptyName); }
        if label.len() > MAX_REVISION_LABEL_BYTES { return Err(WorkflowError::TextTooLarge); }
        if self.labels.iter().any(|item| item.revision == revision) { return Err(WorkflowError::DuplicateName); }
        self.labels.push(RevisionLabel { revision, label, created_at: now });
        self.labels.sort_by_key(|item| item.revision);
        if self.labels.len() > MAX_HISTORY { self.labels.remove(0); }
        Ok(())
    }

    pub fn comments_in_range(&self, range: TextAnchor) -> Vec<&ReviewComment> {
        self.comments.iter().filter(|item| item.anchor.intersects(&range) || (range.is_empty() && item.anchor.contains(range.start))).collect()
    }

    pub fn unresolved_comments(&self) -> impl Iterator<Item = &ReviewComment> {
        self.comments.iter().filter(|item| item.status != CommentStatus::Resolved)
    }

    pub fn tasks_by_state(&self, state: TaskState) -> impl Iterator<Item = &DocumentTask> {
        self.tasks.iter().filter(move |item| item.state == state)
    }

    pub fn rebase_anchors(&mut self, from_revision: u64, to_revision: u64, edits: &[TextEdit]) -> Result<(), WorkflowError> {
        if to_revision <= from_revision { return Err(WorkflowError::InvalidRevision); }
        for bookmark in &mut self.bookmarks {
            if bookmark.anchor.revision == from_revision { bookmark.anchor = rebase_anchor(bookmark.anchor, edits, to_revision)?; }
        }
        for comment in &mut self.comments {
            if comment.anchor.revision == from_revision { comment.anchor = rebase_anchor(comment.anchor, edits, to_revision)?; }
        }
        for task in &mut self.tasks {
            if let Some(anchor) = task.anchor {
                if anchor.revision == from_revision { task.anchor = Some(rebase_anchor(anchor, edits, to_revision)?); }
            }
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextEdit { pub start: usize, pub deleted: usize, pub inserted: usize }

pub fn rebase_anchor(mut anchor: TextAnchor, edits: &[TextEdit], revision: u64) -> Result<TextAnchor, WorkflowError> {
    let mut ordered = edits.to_vec();
    ordered.sort_by_key(|edit| edit.start);
    let mut previous_end = 0usize;
    for edit in &ordered {
        if edit.start < previous_end { return Err(WorkflowError::InvalidRange); }
        previous_end = edit.start.saturating_add(edit.deleted);
    }
    for edit in ordered {
        let deleted_end = edit.start.saturating_add(edit.deleted);
        let delta_positive = edit.inserted as i128 - edit.deleted as i128;
        if deleted_end <= anchor.start {
            anchor.start = shift(anchor.start, delta_positive)?;
            anchor.end = shift(anchor.end, delta_positive)?;
        } else if edit.start < anchor.end && deleted_end > anchor.start {
            anchor.start = anchor.start.min(edit.start);
            anchor.end = shift(anchor.end.max(deleted_end), delta_positive)?.max(anchor.start);
        } else if edit.start == anchor.start && edit.deleted == 0 {
            anchor.end = anchor.end.saturating_add(edit.inserted);
        }
    }
    anchor.revision = revision;
    Ok(anchor)
}

fn shift(value: usize, delta: i128) -> Result<usize, WorkflowError> {
    let result = value as i128 + delta;
    if result < 0 || result > usize::MAX as i128 { return Err(WorkflowError::InvalidRange); }
    Ok(result as usize)
}

#[derive(Clone, Debug, Default)]
pub struct WorkflowIndex {
    by_id: BTreeMap<WorkflowId, usize>,
    by_name: BTreeMap<String, WorkflowId>,
}

impl WorkflowIndex {
    pub fn rebuild(snapshot: &WorkflowSnapshot) -> Self {
        let mut index = Self::default();
        for (position, item) in snapshot.bookmarks.iter().enumerate() {
            index.by_id.insert(item.id, position);
            index.by_name.insert(item.name.to_lowercase(), item.id);
        }
        index
    }
    pub fn bookmark_position(&self, id: WorkflowId) -> Option<usize> { self.by_id.get(&id).copied() }
    pub fn bookmark_by_name(&self, name: &str) -> Option<WorkflowId> { self.by_name.get(&name.to_lowercase()).copied() }
}

#[derive(Clone, Debug)]
pub struct WorkflowHistory {
    undo: VecDeque<WorkflowSnapshot>,
    redo: Vec<WorkflowSnapshot>,
    max_entries: usize,
}

impl Default for WorkflowHistory {
    fn default() -> Self { Self::new(32) }
}

impl WorkflowHistory {
    pub fn new(max_entries: usize) -> Self { Self { undo: VecDeque::new(), redo: Vec::new(), max_entries: max_entries.clamp(1, 256) } }
    pub fn checkpoint(&mut self, current: &WorkflowSnapshot) {
        self.undo.push_back(current.clone());
        while self.undo.len() > self.max_entries { self.undo.pop_front(); }
        self.redo.clear();
    }
    pub fn undo(&mut self, current: &mut WorkflowSnapshot) -> bool {
        let Some(previous) = self.undo.pop_back() else { return false; };
        self.redo.push(std::mem::replace(current, previous));
        true
    }
    pub fn redo(&mut self, current: &mut WorkflowSnapshot) -> bool {
        let Some(next) = self.redo.pop() else { return false; };
        self.undo.push_back(std::mem::replace(current, next));
        while self.undo.len() > self.max_entries { self.undo.pop_front(); }
        true
    }
    pub fn clear(&mut self) { self.undo.clear(); self.redo.clear(); }
    pub fn undo_depth(&self) -> usize { self.undo.len() }
    pub fn redo_depth(&self) -> usize { self.redo.len() }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn anchors_reject_inverted_ranges() { assert_eq!(TextAnchor::new(9, 2, 1), Err(WorkflowError::InvalidRange)); }
    #[test] fn bookmarks_are_case_insensitively_unique() {
        let mut state = WorkflowSnapshot::default();
        state.add_bookmark("Intro".into(), BookmarkKind::Heading, TextAnchor::new(0, 4, 1).unwrap()).unwrap();
        assert_eq!(state.add_bookmark("intro".into(), BookmarkKind::Generic, TextAnchor::new(4, 5, 1).unwrap()), Err(WorkflowError::DuplicateName));
    }
    #[test] fn comment_reply_is_bounded_and_timestamped() {
        let mut state = WorkflowSnapshot::default();
        let id = state.add_comment("A".into(), "Review".into(), TextAnchor::new(1, 3, 1).unwrap(), 10).unwrap();
        state.reply(id, "B".into(), "Looks good".into(), 12).unwrap();
        assert_eq!(state.comments[0].updated_at, 12);
        assert_eq!(state.comments[0].replies.len(), 1);
    }
    #[test] fn task_state_machine_rejects_skipping_in_progress() {
        let mut state = WorkflowSnapshot::default();
        let id = state.add_task("Check citations".into(), String::new(), None).unwrap();
        assert_eq!(state.transition_task(id, TaskState::Done), Err(WorkflowError::InvalidTransition));
    }
    #[test] fn completed_task_can_be_reopened() {
        let mut state = WorkflowSnapshot::default();
        let id = state.add_task("Proofread".into(), String::new(), None).unwrap();
        state.transition_task(id, TaskState::InProgress).unwrap();
        state.transition_task(id, TaskState::Done).unwrap();
        state.transition_task(id, TaskState::Open).unwrap();
    }
    #[test] fn anchor_moves_after_insertion_before_it() {
        let anchor = TextAnchor::new(10, 15, 1).unwrap();
        let rebased = rebase_anchor(anchor, &[TextEdit { start: 2, deleted: 0, inserted: 3 }], 2).unwrap();
        assert_eq!((rebased.start, rebased.end, rebased.revision), (13, 18, 2));
    }
    #[test] fn anchor_expands_for_insertion_inside_it() {
        let anchor = TextAnchor::new(5, 10, 1).unwrap();
        let rebased = rebase_anchor(anchor, &[TextEdit { start: 7, deleted: 0, inserted: 2 }], 2).unwrap();
        assert_eq!((rebased.start, rebased.end), (5, 12));
    }
    #[test] fn history_clears_redo_after_new_checkpoint() {
        let mut state = WorkflowSnapshot::default();
        let mut history = WorkflowHistory::default();
        history.checkpoint(&state);
        state.add_task("One".into(), String::new(), None).unwrap();
        assert!(history.undo(&mut state));
        state.add_task("Two".into(), String::new(), None).unwrap();
        history.checkpoint(&state);
        assert_eq!(history.redo_depth(), 0);
    }
}
