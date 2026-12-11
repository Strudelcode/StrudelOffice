//! Shared bounded file I/O primitives for local Office documents.
use std::{
    fs::{self, File},
    io::{self, Read, Write},
    path::{Path, PathBuf},
};

pub const DEFAULT_MAX_DOCUMENT_BYTES: u64 = 128 * 1024 * 1024;
pub const BACKUP_COUNT: usize = 3;

#[derive(Debug)]
pub enum DocumentFileError {
    Io(io::Error),
    TooLarge { actual: u64, limit: u64 },
    EmptyPath,
}

impl std::fmt::Display for DocumentFileError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(error) => write!(formatter, "{error}"),
            Self::TooLarge { actual, limit } => write!(formatter, "document is {actual} bytes; the limit is {limit} bytes"),
            Self::EmptyPath => write!(formatter, "document path is empty"),
        }
    }
}

impl std::error::Error for DocumentFileError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self { Self::Io(error) => Some(error), _ => None }
    }
}

impl From<io::Error> for DocumentFileError {
    fn from(error: io::Error) -> Self { Self::Io(error) }
}

pub struct DocumentFileService;

impl DocumentFileService {
    pub fn read(path: &Path) -> Result<Vec<u8>, DocumentFileError> {
        Self::read_with_limit(path, DEFAULT_MAX_DOCUMENT_BYTES)
    }

    pub fn read_with_limit(path: &Path, limit: u64) -> Result<Vec<u8>, DocumentFileError> {
        if path.as_os_str().is_empty() { return Err(DocumentFileError::EmptyPath); }
        let metadata = fs::metadata(path)?;
        if metadata.len() > limit {
            return Err(DocumentFileError::TooLarge { actual: metadata.len(), limit });
        }
        let mut file = File::open(path)?;
        let mut bytes = Vec::with_capacity(metadata.len() as usize);
        file.take(limit.saturating_add(1)).read_to_end(&mut bytes)?;
        if bytes.len() as u64 > limit {
            return Err(DocumentFileError::TooLarge { actual: bytes.len() as u64, limit });
        }
        Ok(bytes)
    }

    /// Writes through a sibling temporary file, syncs it, then replaces the target.
    /// Existing content is copied to a bounded rotating backup set before replacement.
    pub fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), DocumentFileError> {
        if path.as_os_str().is_empty() { return Err(DocumentFileError::EmptyPath); }
        if bytes.len() as u64 > DEFAULT_MAX_DOCUMENT_BYTES {
            return Err(DocumentFileError::TooLarge { actual: bytes.len() as u64, limit: DEFAULT_MAX_DOCUMENT_BYTES });
        }
        let parent = path.parent().filter(|parent| !parent.as_os_str().is_empty()).unwrap_or(Path::new("."));
        fs::create_dir_all(parent)?;
        let temporary = temporary_path(path);
        let write_result = (|| -> io::Result<()> {
            let mut file = File::create(&temporary)?;
            file.write_all(bytes)?;
            file.sync_all()?;
            Ok(())
        })();
        if let Err(error) = write_result {
            let _ = fs::remove_file(&temporary);
            return Err(error.into());
        }

        if path.exists() {
            rotate_backups(path)?;
        }
        replace_file(&temporary, path)?;
        if let Ok(directory) = File::open(parent) {
            let _ = directory.sync_all();
        }
        Ok(())
    }

    pub fn backup_path(path: &Path, generation: usize) -> PathBuf {
        let mut name = path.file_name().unwrap_or_default().to_os_string();
        name.push(format!(".bak.{generation}"));
        path.with_file_name(name)
    }
}

fn temporary_path(path: &Path) -> PathBuf {
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(".strudel-tmp");
    path.with_file_name(name)
}

fn rotate_backups(path: &Path) -> io::Result<()> {
    for generation in (1..BACKUP_COUNT).rev() {
        let old = DocumentFileService::backup_path(path, generation);
        let new = DocumentFileService::backup_path(path, generation + 1);
        if old.exists() {
            if new.exists() { fs::remove_file(&new)?; }
            fs::rename(old, new)?;
        }
    }
    let first = DocumentFileService::backup_path(path, 1);
    if first.exists() { fs::remove_file(&first)?; }
    fs::copy(path, first)?;
    Ok(())
}

fn replace_file(temporary: &Path, destination: &Path) -> io::Result<()> {
    #[cfg(windows)]
    if destination.exists() {
        fs::remove_file(destination)?;
    }
    fs::rename(temporary, destination)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn atomic_write_and_read_round_trip() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("notes.strudel");
        DocumentFileService::write_atomic(&path, b"first version").unwrap();
        assert_eq!(DocumentFileService::read(&path).unwrap(), b"first version");
    }

    #[test]
    fn replacing_a_file_preserves_previous_version() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("book.strudel");
        DocumentFileService::write_atomic(&path, b"v1").unwrap();
        DocumentFileService::write_atomic(&path, b"v2").unwrap();
        assert_eq!(fs::read(DocumentFileService::backup_path(&path, 1)).unwrap(), b"v1");
        assert_eq!(fs::read(&path).unwrap(), b"v2");
    }

    #[test]
    fn read_rejects_files_over_the_requested_limit() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("large.bin");
        fs::write(&path, b"12345").unwrap();
        assert!(matches!(DocumentFileService::read_with_limit(&path, 4), Err(DocumentFileError::TooLarge { .. })));
    }

    #[test]
    fn backup_rotation_is_bounded() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("history.strudel");
        for version in 0..7 {
            DocumentFileService::write_atomic(&path, version.to_string().as_bytes()).unwrap();
        }
        assert!(DocumentFileService::backup_path(&path, BACKUP_COUNT + 1).exists() == false);
        assert_eq!(fs::read(DocumentFileService::backup_path(&path, 1)).unwrap(), b"5");
    }
}
