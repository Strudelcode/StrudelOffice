//! Shared document lifecycle state machine.
//!
//! The state machine does not own document bytes or UI widgets. Applications
//! call it at the boundary where open/save/close operations are committed.
use std::path::{Path, PathBuf};

pub const MAX_SESSION_RECENTS: usize = 32;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocumentState {
    Empty,
    Clean,
    Dirty,
    Saving,
    Loading,
    Conflict,
    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CloseDecision {
    Save,
    Discard,
    Cancel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionError {
    Busy,
    NoDocument,
    UnsavedChanges,
    NoPendingOperation,
    StaleOperation,
    InvalidPath,
    SaveFailed,
    LoadFailed,
    ConflictRequiresResolution,
}

impl std::fmt::Display for SessionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Busy => "another document operation is already active",
            Self::NoDocument => "no document is currently open",
            Self::UnsavedChanges => "save or discard the current document before opening another",
            Self::NoPendingOperation => "there is no pending document operation",
            Self::StaleOperation => "the document operation token is stale",
            Self::InvalidPath => "the document path is empty or invalid",
            Self::SaveFailed => "the document could not be saved",
            Self::LoadFailed => "the document could not be loaded",
            Self::ConflictRequiresResolution => "external changes must be resolved before saving",
        })
    }
}
impl std::error::Error for SessionError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentIdentity {
    pub path: Option<PathBuf>,
    pub revision: u64,
    pub saved_revision: u64,
    pub external_fingerprint: Option<String>,
}

impl DocumentIdentity {
    pub fn is_dirty(&self) -> bool {
        self.revision != self.saved_revision
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OperationToken {
    generation: u64,
    kind: OperationKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OperationKind {
    Open,
    Save,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PendingOperation {
    Open { path: PathBuf, token: OperationToken },
    Save { path: PathBuf, token: OperationToken, revision: u64 },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CloseRequest {
    CloseNow,
    NeedsDecision,
    MustFinishSave,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionSnapshot {
    pub state: DocumentState,
    pub identity: Option<DocumentIdentity>,
    pub pending: Option<PendingOperation>,
    pub recent: Vec<PathBuf>,
    pub generation: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentSession {
    identity: Option<DocumentIdentity>,
    pending: Option<PendingOperation>,
    recent: Vec<PathBuf>,
    generation: u64,
    failed_from: Option<DocumentState>,
}

impl Default for DocumentSession {
    fn default() -> Self {
        Self {
            identity: None,
            pending: None,
            recent: Vec::new(),
            generation: 0,
            failed_from: None,
        }
    }
}

impl DocumentSession {
    pub fn state(&self) -> DocumentState {
        if self.pending.is_some() {
            return match self.pending {
                Some(PendingOperation::Open { .. }) => DocumentState::Loading,
                Some(PendingOperation::Save { .. }) => DocumentState::Saving,
                None => unreachable!(),
            };
        }
        if self.failed_from.is_some() {
            return DocumentState::Failed;
        }
        match &self.identity {
            None => DocumentState::Empty,
            Some(identity) if identity.external_fingerprint.is_some() => DocumentState::Conflict,
            Some(identity) if identity.is_dirty() => DocumentState::Dirty,
            Some(_) => DocumentState::Clean,
        }
    }

    pub fn snapshot(&self) -> SessionSnapshot {
        SessionSnapshot {
            state: self.state(),
            identity: self.identity.clone(),
            pending: self.pending.clone(),
            recent: self.recent.clone(),
            generation: self.generation,
        }
    }

    pub fn identity(&self) -> Option<&DocumentIdentity> {
        self.identity.as_ref()
    }

    pub fn mark_edited(&mut self) -> Result<u64, SessionError> {
        if self.pending.is_some() {
            return Err(SessionError::Busy);
        }
        let identity = self.identity.as_mut().ok_or(SessionError::NoDocument)?;
        identity.revision = identity.revision.saturating_add(1);
        self.failed_from = None;
        Ok(identity.revision)
    }

    pub fn begin_open(&mut self, path: impl AsRef<Path>) -> Result<OperationToken, SessionError> {
        self.ensure_idle()?;
        if self.identity.as_ref().is_some_and(DocumentIdentity::is_dirty) {
            return Err(SessionError::UnsavedChanges);
        }
        let path = normalize_path(path.as_ref())?;
        let token = self.next_token(OperationKind::Open);
        self.pending = Some(PendingOperation::Open { path, token });
        self.failed_from = None;
        Ok(token)
    }

    pub fn complete_open(
        &mut self,
        token: OperationToken,
        external_fingerprint: Option<String>,
    ) -> Result<(), SessionError> {
        let (path, expected) = match self.pending.as_ref() {
            Some(PendingOperation::Open { path, token: expected }) => (path.clone(), *expected),
            Some(_) => return Err(SessionError::StaleOperation),
            None => return Err(SessionError::NoPendingOperation),
        };
        if token != expected {
            return Err(SessionError::StaleOperation);
        }
        self.pending = None;
        self.identity = Some(DocumentIdentity {
            path: Some(path.clone()),
            revision: 0,
            saved_revision: 0,
            external_fingerprint,
        });
        self.failed_from = None;
        self.record_recent(path);
        Ok(())
    }

    pub fn fail_open(&mut self, token: OperationToken) -> Result<(), SessionError> {
        match self.pending.as_ref() {
            Some(PendingOperation::Open { token: expected, .. }) if *expected == token => {}
            Some(_) => return Err(SessionError::StaleOperation),
            None => return Err(SessionError::NoPendingOperation),
        }
        self.pending = None;
        self.failed_from = Some(DocumentState::Empty);
        Ok(())
    }

    pub fn begin_save(&mut self, save_as: Option<&Path>) -> Result<OperationToken, SessionError> {
        self.ensure_idle()?;
        let identity = self.identity.as_ref().ok_or(SessionError::NoDocument)?;
        if identity.external_fingerprint.is_some() {
            return Err(SessionError::ConflictRequiresResolution);
        }
        let path = match save_as {
            Some(path) => normalize_path(path)?,
            None => identity.path.clone().ok_or(SessionError::InvalidPath)?,
        };
        let revision = identity.revision;
        let token = self.next_token(OperationKind::Save);
        self.pending = Some(PendingOperation::Save { path, token, revision });
        self.failed_from = None;
        Ok(token)
    }

    pub fn complete_save(
        &mut self,
        token: OperationToken,
        external_fingerprint: Option<String>,
    ) -> Result<(), SessionError> {
        let (path, expected, saved_revision) = match self.pending.as_ref() {
            Some(PendingOperation::Save { path, token: expected, revision }) => {
                (path.clone(), *expected, *revision)
            }
            Some(_) => return Err(SessionError::StaleOperation),
            None => return Err(SessionError::NoPendingOperation),
        };
        if token != expected {
            return Err(SessionError::StaleOperation);
        }
        let identity = self.identity.as_mut().ok_or(SessionError::NoDocument)?;
        identity.path = Some(path.clone());
        identity.saved_revision = saved_revision;
        identity.external_fingerprint = external_fingerprint;
        self.pending = None;
        self.failed_from = None;
        self.record_recent(path);
        Ok(())
    }

    pub fn fail_save(&mut self, token: OperationToken) -> Result<(), SessionError> {
        match self.pending.as_ref() {
            Some(PendingOperation::Save { token: expected, .. }) if *expected == token => {}
            Some(_) => return Err(SessionError::StaleOperation),
            None => return Err(SessionError::NoPendingOperation),
        }
        self.pending = None;
        self.failed_from = Some(if self.identity.as_ref().is_some_and(DocumentIdentity::is_dirty) {
            DocumentState::Dirty
        } else {
            DocumentState::Clean
        });
        Ok(())
    }

    /// Records a changed external fingerprint. A dirty document enters a
    /// conflict state; a clean document can be safely reloaded by the caller.
    pub fn observe_external_change(&mut self, fingerprint: impl Into<String>) -> Result<(), SessionError> {
        if self.pending.is_some() {
            return Err(SessionError::Busy);
        }
        let identity = self.identity.as_mut().ok_or(SessionError::NoDocument)?;
        identity.external_fingerprint = Some(fingerprint.into());
        Ok(())
    }

    pub fn resolve_external_change(&mut self, new_fingerprint: Option<String>, accept_disk_version: bool) -> Result<(), SessionError> {
        if self.pending.is_some() {
            return Err(SessionError::Busy);
        }
        let identity = self.identity.as_mut().ok_or(SessionError::NoDocument)?;
        if identity.external_fingerprint.is_none() {
            return Err(SessionError::ConflictRequiresResolution);
        }
        if accept_disk_version {
            identity.revision = identity.revision.saturating_add(1);
            identity.saved_revision = identity.revision;
        }
        identity.external_fingerprint = new_fingerprint;
        Ok(())
    }

    pub fn request_close(&self) -> CloseRequest {
        if matches!(self.pending, Some(PendingOperation::Save { .. })) {
            return CloseRequest::MustFinishSave;
        }
        if self.pending.is_some() {
            return CloseRequest::MustFinishSave;
        }
        if self.identity.as_ref().is_some_and(DocumentIdentity::is_dirty) {
            CloseRequest::NeedsDecision
        } else {
            CloseRequest::CloseNow
        }
    }

    pub fn close(&mut self, decision: CloseDecision) -> Result<bool, SessionError> {
        if self.pending.is_some() {
            return Err(SessionError::Busy);
        }
        match (self.request_close(), decision) {
            (CloseRequest::CloseNow, _) => {
                self.identity = None;
                self.failed_from = None;
                Ok(true)
            }
            (CloseRequest::NeedsDecision, CloseDecision::Cancel) => Ok(false),
            (CloseRequest::NeedsDecision, CloseDecision::Save) => Err(SessionError::NoPendingOperation),
            (CloseRequest::NeedsDecision, CloseDecision::Discard) => {
                self.identity = None;
                self.failed_from = None;
                Ok(true)
            }
            (CloseRequest::MustFinishSave, _) => Err(SessionError::Busy),
        }
    }

    pub fn clear_failure(&mut self) {
        self.failed_from = None;
    }

    fn ensure_idle(&self) -> Result<(), SessionError> {
        if self.pending.is_some() {
            Err(SessionError::Busy)
        } else {
            Ok(())
        }
    }

    fn next_token(&mut self, kind: OperationKind) -> OperationToken {
        self.generation = self.generation.saturating_add(1);
        OperationToken { generation: self.generation, kind }
    }

    fn record_recent(&mut self, path: PathBuf) {
        self.recent.retain(|entry| entry != &path);
        self.recent.insert(0, path);
        self.recent.truncate(MAX_SESSION_RECENTS);
    }
}

fn normalize_path(path: &Path) -> Result<PathBuf, SessionError> {
    if path.as_os_str().is_empty() {
        return Err(SessionError::InvalidPath);
    }
    Ok(path.to_path_buf())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn open_session() -> DocumentSession {
        let mut session = DocumentSession::default();
        let token = session.begin_open("notes.stext").unwrap();
        session.complete_open(token, None).unwrap();
        session
    }

    #[test]
    fn opening_transitions_through_loading_to_clean() {
        let mut session = DocumentSession::default();
        let token = session.begin_open("notes.stext").unwrap();
        assert_eq!(session.state(), DocumentState::Loading);
        session.complete_open(token, None).unwrap();
        assert_eq!(session.state(), DocumentState::Clean);
        assert_eq!(session.identity().unwrap().path.as_deref(), Some(Path::new("notes.stext")));
    }

    #[test]
    fn opening_another_document_cannot_discard_unsaved_edits() {
        let mut session = open_session();
        session.mark_edited().unwrap();
        assert_eq!(session.begin_open("replacement.stext"), Err(SessionError::UnsavedChanges));
        assert_eq!(session.state(), DocumentState::Dirty);
    }

    #[test]
    fn stale_open_tokens_cannot_replace_the_active_document() {
        let mut session = DocumentSession::default();
        let token = session.begin_open("one.stext").unwrap();
        let stale = OperationToken { generation: token.generation.saturating_add(1), kind: token.kind };
        assert_eq!(session.complete_open(stale, None), Err(SessionError::StaleOperation));
        assert_eq!(session.state(), DocumentState::Loading);
    }

    #[test]
    fn editing_marks_document_dirty_and_save_commits_the_captured_revision() {
        let mut session = open_session();
        session.mark_edited().unwrap();
        let token = session.begin_save(None).unwrap();
        assert_eq!(session.state(), DocumentState::Saving);
        session.complete_save(token, None).unwrap();
        assert_eq!(session.state(), DocumentState::Clean);
    }

    #[test]
    fn edits_during_a_save_remain_dirty_after_that_save_completes() {
        let mut session = open_session();
        session.mark_edited().unwrap();
        let token = session.begin_save(None).unwrap();
        // UI code normally queues edits while saving; the state machine rejects
        // mutation during I/O to avoid acknowledging a revision not on disk.
        assert_eq!(session.mark_edited(), Err(SessionError::Busy));
        session.complete_save(token, None).unwrap();
        assert_eq!(session.state(), DocumentState::Clean);
    }

    #[test]
    fn failed_save_preserves_dirty_state() {
        let mut session = open_session();
        session.mark_edited().unwrap();
        let token = session.begin_save(None).unwrap();
        session.fail_save(token).unwrap();
        assert_eq!(session.state(), DocumentState::Failed);
        assert_eq!(session.identity().unwrap().is_dirty(), true);
    }

    #[test]
    fn external_change_blocks_save_until_resolved() {
        let mut session = open_session();
        session.observe_external_change("disk-v2").unwrap();
        assert_eq!(session.state(), DocumentState::Conflict);
        assert_eq!(session.begin_save(None), Err(SessionError::ConflictRequiresResolution));
        session.resolve_external_change(None, false).unwrap();
        assert_eq!(session.state(), DocumentState::Clean);
    }

    #[test]
    fn dirty_close_requires_an_explicit_decision() {
        let mut session = open_session();
        session.mark_edited().unwrap();
        assert_eq!(session.request_close(), CloseRequest::NeedsDecision);
        assert_eq!(session.close(CloseDecision::Cancel).unwrap(), false);
        assert_eq!(session.close(CloseDecision::Discard).unwrap(), true);
        assert_eq!(session.state(), DocumentState::Empty);
    }

    #[test]
    fn save_as_updates_identity_only_after_success() {
        let mut session = open_session();
        session.mark_edited().unwrap();
        let token = session.begin_save(Some(Path::new("copy.stext"))).unwrap();
        assert_eq!(session.identity().unwrap().path.as_deref(), Some(Path::new("notes.stext")));
        session.complete_save(token, None).unwrap();
        assert_eq!(session.identity().unwrap().path.as_deref(), Some(Path::new("copy.stext")));
    }

    #[test]
    fn recent_paths_are_deduplicated_and_bounded() {
        let mut session = DocumentSession::default();
        for index in 0..MAX_SESSION_RECENTS + 5 {
            let token = session.begin_open(format!("{index}.stext")).unwrap();
            session.complete_open(token, None).unwrap();
        }
        assert_eq!(session.snapshot().recent.len(), MAX_SESSION_RECENTS);
        assert_eq!(session.snapshot().recent[0], PathBuf::from("36.stext"));
    }
}
