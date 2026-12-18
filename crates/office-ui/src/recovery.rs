//! Bounded crash-recovery snapshots for local documents.
//!
//! Recovery files are independent of the native document format. They are
//! versioned, checksummed, size-limited and retained newest-first.
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::{
    fs::{self, File},
    io::{self, Write},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

pub const RECOVERY_SCHEMA_VERSION: u32 = 1;
pub const DEFAULT_MAX_SNAPSHOTS: usize = 8;
pub const DEFAULT_MAX_TOTAL_BYTES: u64 = 64 * 1024 * 1024;
pub const DEFAULT_MAX_SNAPSHOT_BYTES: usize = 16 * 1024 * 1024;
const FILE_PREFIX: &str = "recovery-";
const FILE_SUFFIX: &str = ".json";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecoveryPolicy {
    pub max_snapshots: usize,
    pub max_total_bytes: u64,
    pub max_snapshot_bytes: usize,
}

impl Default for RecoveryPolicy {
    fn default() -> Self {
        Self {
            max_snapshots: DEFAULT_MAX_SNAPSHOTS,
            max_total_bytes: DEFAULT_MAX_TOTAL_BYTES,
            max_snapshot_bytes: DEFAULT_MAX_SNAPSHOT_BYTES,
        }
    }
}

impl RecoveryPolicy {
    pub fn validate(self) -> Result<Self, RecoveryError> {
        if self.max_snapshots == 0
            || self.max_snapshots > 128
            || self.max_total_bytes == 0
            || self.max_snapshot_bytes == 0
            || self.max_snapshot_bytes as u64 > self.max_total_bytes
        {
            return Err(RecoveryError::InvalidPolicy);
        }
        Ok(self)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecoveryError {
    Io(String),
    InvalidPolicy,
    SnapshotTooLarge { actual: usize, limit: usize },
    CorruptEnvelope,
    UnsupportedVersion(u32),
    ChecksumMismatch,
    Serialization(String),
    NoSnapshots,
}

impl std::fmt::Display for RecoveryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(message) => write!(f, "recovery storage I/O failed: {message}"),
            Self::InvalidPolicy => f.write_str("recovery retention policy is invalid"),
            Self::SnapshotTooLarge { actual, limit } => {
                write!(f, "recovery snapshot is {actual} bytes; limit is {limit}")
            }
            Self::CorruptEnvelope => f.write_str("recovery snapshot envelope is malformed"),
            Self::UnsupportedVersion(version) => {
                write!(f, "recovery snapshot schema {version} is not supported")
            }
            Self::ChecksumMismatch => f.write_str("recovery snapshot checksum does not match"),
            Self::Serialization(message) => write!(f, "recovery serialization failed: {message}"),
            Self::NoSnapshots => f.write_str("no valid recovery snapshots are available"),
        }
    }
}
impl std::error::Error for RecoveryError {}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct RecoveryEnvelope {
    schema_version: u32,
    sequence: u64,
    created_unix_seconds: u64,
    document_id: String,
    checksum: u32,
    payload: serde_json::Value,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecoveryEntry {
    pub sequence: u64,
    pub created_unix_seconds: u64,
    pub document_id: String,
    pub path: PathBuf,
    pub bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecoveryReport {
    pub retained: usize,
    pub removed: usize,
    pub retained_bytes: u64,
}

#[derive(Debug, Clone)]
pub struct RecoveryStore {
    directory: PathBuf,
    policy: RecoveryPolicy,
}

impl RecoveryStore {
    pub fn new(directory: impl Into<PathBuf>, policy: RecoveryPolicy) -> Result<Self, RecoveryError> {
        let policy = policy.validate()?;
        Ok(Self {
            directory: directory.into(),
            policy,
        })
    }

    pub fn directory(&self) -> &Path {
        &self.directory
    }

    pub fn policy(&self) -> RecoveryPolicy {
        self.policy
    }

    /// Writes a complete snapshot before pruning older generations. If the
    /// write fails, the previous recovery generations remain untouched.
    pub fn write<T: Serialize>(
        &self,
        document_id: &str,
        payload: &T,
    ) -> Result<RecoveryEntry, RecoveryError> {
        validate_document_id(document_id)?;
        fs::create_dir_all(&self.directory).map_err(io_error)?;
        let sequence = self.next_sequence()?;
        let payload_value = serde_json::to_value(payload)
            .map_err(|error| RecoveryError::Serialization(error.to_string()))?;
        let payload_bytes = serde_json::to_vec(&payload_value)
            .map_err(|error| RecoveryError::Serialization(error.to_string()))?;
        if payload_bytes.len() > self.policy.max_snapshot_bytes {
            return Err(RecoveryError::SnapshotTooLarge {
                actual: payload_bytes.len(),
                limit: self.policy.max_snapshot_bytes,
            });
        }
        let created_unix_seconds = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        let envelope = RecoveryEnvelope {
            schema_version: RECOVERY_SCHEMA_VERSION,
            sequence,
            created_unix_seconds,
            document_id: document_id.to_owned(),
            checksum: crc32(&payload_bytes),
            payload: payload_value,
        };
        let encoded = serde_json::to_vec(&envelope)
            .map_err(|error| RecoveryError::Serialization(error.to_string()))?;
        if encoded.len() > self.policy.max_snapshot_bytes {
            return Err(RecoveryError::SnapshotTooLarge {
                actual: encoded.len(),
                limit: self.policy.max_snapshot_bytes,
            });
        }
        let destination = self.directory.join(snapshot_name(sequence));
        let temporary = self.directory.join(format!(".{FILE_PREFIX}{sequence}.tmp"));
        let write_result = (|| -> io::Result<()> {
            let mut file = File::create(&temporary)?;
            file.write_all(&encoded)?;
            file.sync_all()?;
            Ok(())
        })();
        if let Err(error) = write_result {
            let _ = fs::remove_file(&temporary);
            return Err(io_error(error));
        }
        if let Err(error) = replace_file(&temporary, &destination) {
            let _ = fs::remove_file(&temporary);
            return Err(io_error(error));
        }
        if let Ok(directory) = File::open(&self.directory) {
            let _ = directory.sync_all();
        }
        let entry = RecoveryEntry {
            sequence,
            created_unix_seconds,
            document_id: document_id.to_owned(),
            path: destination,
            bytes: encoded.len() as u64,
        };
        self.prune()?;
        Ok(entry)
    }

    pub fn list(&self) -> Result<Vec<RecoveryEntry>, RecoveryError> {
        if !self.directory.exists() {
            return Ok(Vec::new());
        }
        let mut entries = Vec::new();
        for item in fs::read_dir(&self.directory).map_err(io_error)? {
            let item = item.map_err(io_error)?;
            let path = item.path();
            let Some(sequence) = parse_sequence(&path) else {
                continue;
            };
            let metadata = item.metadata().map_err(io_error)?;
            if !metadata.is_file() || metadata.len() > self.policy.max_snapshot_bytes as u64 {
                continue;
            }
            let bytes = fs::read(&path).map_err(io_error)?;
            let Ok(envelope) = serde_json::from_slice::<RecoveryEnvelope>(&bytes) else {
                continue;
            };
            if envelope.schema_version != RECOVERY_SCHEMA_VERSION || envelope.sequence != sequence {
                continue;
            }
            entries.push(RecoveryEntry {
                sequence,
                created_unix_seconds: envelope.created_unix_seconds,
                document_id: envelope.document_id,
                path,
                bytes: metadata.len(),
            });
        }
        entries.sort_by(|left, right| right.sequence.cmp(&left.sequence));
        Ok(entries)
    }

    pub fn load_latest<T: DeserializeOwned>(
        &self,
        document_id: Option<&str>,
    ) -> Result<(RecoveryEntry, T), RecoveryError> {
        let entries = self.list()?;
        let mut last_error = None;
        for entry in entries {
            if document_id.is_some_and(|expected| expected != entry.document_id) {
                continue;
            }
            let bytes = match fs::read(&entry.path) {
                Ok(bytes) => bytes,
                Err(error) => {
                    last_error = Some(io_error(error));
                    continue;
                }
            };
            let envelope: RecoveryEnvelope = match serde_json::from_slice(&bytes) {
                Ok(envelope) => envelope,
                Err(_) => {
                    last_error = Some(RecoveryError::CorruptEnvelope);
                    continue;
                }
            };
            if envelope.schema_version != RECOVERY_SCHEMA_VERSION {
                last_error = Some(RecoveryError::UnsupportedVersion(envelope.schema_version));
                continue;
            }
            let payload_bytes = match serde_json::to_vec(&envelope.payload) {
                Ok(bytes) => bytes,
                Err(error) => {
                    last_error = Some(RecoveryError::Serialization(error.to_string()));
                    continue;
                }
            };
            if crc32(&payload_bytes) != envelope.checksum {
                last_error = Some(RecoveryError::ChecksumMismatch);
                continue;
            }
            let payload = match serde_json::from_value(envelope.payload) {
                Ok(payload) => payload,
                Err(error) => {
                    last_error = Some(RecoveryError::Serialization(error.to_string()));
                    continue;
                }
            };
            return Ok((entry, payload));
        }
        Err(last_error.unwrap_or(RecoveryError::NoSnapshots))
    }

    pub fn remove_document(&self, document_id: &str) -> Result<usize, RecoveryError> {
        validate_document_id(document_id)?;
        let mut removed = 0;
        for entry in self.list()? {
            if entry.document_id == document_id {
                fs::remove_file(entry.path).map_err(io_error)?;
                removed += 1;
            }
        }
        Ok(removed)
    }

    pub fn prune(&self) -> Result<RecoveryReport, RecoveryError> {
        let mut entries = self.list()?;
        let mut total_bytes = entries.iter().map(|entry| entry.bytes).sum::<u64>();
        let mut removed = 0;
        while entries.len() > self.policy.max_snapshots || total_bytes > self.policy.max_total_bytes {
            let Some(oldest) = entries.pop() else {
                break;
            };
            fs::remove_file(&oldest.path).map_err(io_error)?;
            total_bytes = total_bytes.saturating_sub(oldest.bytes);
            removed += 1;
        }
        Ok(RecoveryReport {
            retained: entries.len(),
            removed,
            retained_bytes: total_bytes,
        })
    }

    fn next_sequence(&self) -> Result<u64, RecoveryError> {
        let highest = self
            .list()?
            .iter()
            .map(|entry| entry.sequence)
            .max()
            .unwrap_or(0);
        highest.checked_add(1).ok_or(RecoveryError::InvalidPolicy)
    }
}

fn validate_document_id(value: &str) -> Result<(), RecoveryError> {
    if value.is_empty()
        || value.len() > 128
        || !value.bytes().all(|byte| {
            byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.')
        })
    {
        return Err(RecoveryError::InvalidPolicy);
    }
    Ok(())
}

fn snapshot_name(sequence: u64) -> String {
    format!("{FILE_PREFIX}{sequence:020}{FILE_SUFFIX}")
}

fn parse_sequence(path: &Path) -> Option<u64> {
    let name = path.file_name()?.to_str()?;
    let number = name.strip_prefix(FILE_PREFIX)?.strip_suffix(FILE_SUFFIX)?;
    number.parse().ok()
}

fn replace_file(temporary: &Path, destination: &Path) -> io::Result<()> {
    #[cfg(windows)]
    if destination.exists() {
        fs::remove_file(destination)?;
    }
    fs::rename(temporary, destination)
}

fn io_error(error: io::Error) -> RecoveryError {
    RecoveryError::Io(error.to_string())
}

/// Small table-free CRC-32 implementation (IEEE polynomial). Recovery data is
/// local integrity checking, not cryptographic authentication.
fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = !0_u32;
    for byte in bytes {
        crc ^= u32::from(*byte);
        for _ in 0..8 {
            let mask = 0_u32.wrapping_sub(crc & 1);
            crc = (crc >> 1) ^ (0xedb8_8320 & mask);
        }
    }
    !crc
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::{Deserialize, Serialize};

    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    struct Snapshot {
        title: String,
        body: String,
        revision: u64,
    }

    fn store(directory: &Path, max_snapshots: usize) -> RecoveryStore {
        RecoveryStore::new(
            directory,
            RecoveryPolicy {
                max_snapshots,
                max_total_bytes: 1024 * 1024,
                max_snapshot_bytes: 128 * 1024,
            },
        )
        .unwrap()
    }

    #[test]
    fn writes_and_loads_a_typed_snapshot() {
        let directory = tempfile::tempdir().unwrap();
        let store = store(directory.path(), 4);
        let expected = Snapshot {
            title: "Plan".into(),
            body: "Keep it local".into(),
            revision: 7,
        };
        let written = store.write("document-1", &expected).unwrap();
        let (loaded_entry, loaded): (_, Snapshot) = store.load_latest(Some("document-1")).unwrap();
        assert_eq!(loaded, expected);
        assert_eq!(loaded_entry.sequence, written.sequence);
    }

    #[test]
    fn newest_snapshot_is_selected_first() {
        let directory = tempfile::tempdir().unwrap();
        let store = store(directory.path(), 4);
        store.write("doc", &Snapshot { title: "old".into(), body: String::new(), revision: 1 }).unwrap();
        store.write("doc", &Snapshot { title: "new".into(), body: String::new(), revision: 2 }).unwrap();
        let (_, latest): (_, Snapshot) = store.load_latest(Some("doc")).unwrap();
        assert_eq!(latest.revision, 2);
    }

    #[test]
    fn snapshots_are_isolated_by_document_identity() {
        let directory = tempfile::tempdir().unwrap();
        let store = store(directory.path(), 4);
        store.write("first", &Snapshot { title: "one".into(), body: String::new(), revision: 1 }).unwrap();
        store.write("second", &Snapshot { title: "two".into(), body: String::new(), revision: 2 }).unwrap();
        let (_, latest): (_, Snapshot) = store.load_latest(Some("first")).unwrap();
        assert_eq!(latest.title, "one");
    }

    #[test]
    fn retention_removes_oldest_generations() {
        let directory = tempfile::tempdir().unwrap();
        let store = store(directory.path(), 2);
        for revision in 0..5 {
            store.write("doc", &Snapshot { title: revision.to_string(), body: String::new(), revision }).unwrap();
        }
        let entries = store.list().unwrap();
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].sequence, 5);
        assert_eq!(entries[1].sequence, 4);
    }

    #[test]
    fn remove_document_keeps_other_documents() {
        let directory = tempfile::tempdir().unwrap();
        let store = store(directory.path(), 8);
        store.write("first", &Snapshot { title: "a".into(), body: String::new(), revision: 1 }).unwrap();
        store.write("second", &Snapshot { title: "b".into(), body: String::new(), revision: 1 }).unwrap();
        assert_eq!(store.remove_document("first").unwrap(), 1);
        assert_eq!(store.list().unwrap().len(), 1);
    }

    #[test]
    fn rejects_invalid_document_ids_and_policies() {
        assert_eq!(
            RecoveryStore::new("unused", RecoveryPolicy { max_snapshots: 0, ..RecoveryPolicy::default() }).err(),
            Some(RecoveryError::InvalidPolicy)
        );
        let directory = tempfile::tempdir().unwrap();
        assert_eq!(
            store(directory.path(), 4).write("../outside", &"payload"),
            Err(RecoveryError::InvalidPolicy)
        );
    }

    #[test]
    fn rejects_snapshots_over_the_configured_limit_before_writing() {
        let directory = tempfile::tempdir().unwrap();
        let store = store(directory.path(), 4);
        let result = store.write("doc", &"x".repeat(200_000));
        assert!(matches!(result, Err(RecoveryError::SnapshotTooLarge { .. })));
        assert!(store.list().unwrap().is_empty());
    }

    #[test]
    fn corrupt_snapshots_are_not_returned_as_valid_recovery_entries() {
        let directory = tempfile::tempdir().unwrap();
        let store = store(directory.path(), 4);
        let entry = store.write("doc", &"valid").unwrap();
        fs::write(entry.path, b"{broken").unwrap();
        assert!(store.list().unwrap().is_empty());
        assert_eq!(
            store.load_latest::<String>(Some("doc")).err(),
            Some(RecoveryError::NoSnapshots)
        );
    }

    #[test]
    fn crc32_matches_the_standard_check_vector() {
        assert_eq!(crc32(b"123456789"), 0xcbf4_3926);
    }
    #[test]
    fn corrupted_newest_snapshot_falls_back_to_the_previous_valid_generation() {
        let directory = tempfile::tempdir().unwrap();
        let store = RecoveryStore::new(directory.path(), RecoveryPolicy::default()).unwrap();
        let older = store.write("document", &vec![1_u8, 2, 3]).unwrap();
        let newest = store.write("document", &vec![9_u8, 8, 7]).unwrap();

        let mut envelope: serde_json::Value =
            serde_json::from_slice(&fs::read(&newest.path).unwrap()).unwrap();
        envelope["checksum"] = serde_json::json!(0);
        fs::write(&newest.path, serde_json::to_vec(&envelope).unwrap()).unwrap();

        let (entry, recovered): (RecoveryEntry, Vec<u8>) =
            store.load_latest(Some("document")).unwrap();
        assert_eq!(entry.sequence, older.sequence);
        assert_eq!(recovered, vec![1, 2, 3]);
    }

}
