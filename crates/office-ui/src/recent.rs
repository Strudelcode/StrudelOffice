//! Persistent, bounded recent-document history shared by all three apps.
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File},
    io::{self, Write},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

pub const MAX_RECENT_FILES: usize = 15;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecentFile {
    pub path: PathBuf,
    pub last_opened_unix: u64,
}

impl RecentFile {
    pub fn display_name(&self) -> String {
        self.path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or_else(|| self.path.to_str().unwrap_or("Unknown document"))
            .to_owned()
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct RecentFiles {
    pub entries: Vec<RecentFile>,
}

impl RecentFiles {
    pub fn load(path: &Path) -> io::Result<Self> {
        if !path.exists() {
            return Ok(Self::default());
        }
        let bytes = fs::read(path)?;
        let mut history: Self = serde_json::from_slice(&bytes)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        history.normalize();
        Ok(history)
    }

    pub fn record_open(&mut self, document_path: &Path) {
        let path = document_path
            .canonicalize()
            .unwrap_or_else(|_| document_path.to_path_buf());
        let key = path_key(&path);
        self.entries.retain(|entry| path_key(&entry.path) != key);
        self.entries.insert(0, RecentFile {
            path,
            last_opened_unix: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs(),
        });
        self.normalize();
    }

    pub fn remove(&mut self, document_path: &Path) {
        let key = path_key(document_path);
        self.entries.retain(|entry| path_key(&entry.path) != key);
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }

    pub fn save_atomic(&self, path: &Path) -> io::Result<()> {
        let parent = path.parent().filter(|value| !value.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        fs::create_dir_all(parent)?;
        let mut normalized = self.clone();
        normalized.normalize();
        let bytes = serde_json::to_vec_pretty(&normalized)
            .map_err(|error| io::Error::other(error.to_string()))?;
        let temporary = path.with_extension("json.tmp");
        let mut file = File::create(&temporary)?;
        file.write_all(&bytes)?;
        file.sync_all()?;
        drop(file);
        replace_file(&temporary, path)
    }

    fn normalize(&mut self) {
        let mut seen = std::collections::HashSet::new();
        self.entries.retain(|entry| {
            !entry.path.as_os_str().is_empty() && seen.insert(path_key(&entry.path))
        });
        self.entries.sort_by(|left, right| right.last_opened_unix.cmp(&left.last_opened_unix));
        self.entries.truncate(MAX_RECENT_FILES);
    }
}

fn path_key(path: &Path) -> String {
    let value = path.to_string_lossy().replace('\\', "/");
    if cfg!(windows) { value.to_lowercase() } else { value }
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
    fn records_most_recent_first_and_deduplicates_paths() {
        let directory = tempfile::tempdir().unwrap();
        let first = directory.path().join("first.stext");
        let second = directory.path().join("second.stext");
        fs::write(&first, "one").unwrap();
        fs::write(&second, "two").unwrap();

        let mut recent = RecentFiles::default();
        recent.record_open(&first);
        recent.record_open(&second);
        recent.record_open(&first);

        assert_eq!(recent.entries.len(), 2);
        assert_eq!(recent.entries[0].path, first.canonicalize().unwrap());
    }

    #[test]
    fn history_is_bounded_to_fifteen_entries() {
        let directory = tempfile::tempdir().unwrap();
        let mut recent = RecentFiles::default();
        for index in 0..(MAX_RECENT_FILES + 5) {
            let path = directory.path().join(format!("{index}.file"));
            fs::write(&path, "x").unwrap();
            recent.record_open(&path);
        }
        assert_eq!(recent.entries.len(), MAX_RECENT_FILES);
    }

    #[test]
    fn history_round_trips_and_can_remove_or_clear_entries() {
        let directory = tempfile::tempdir().unwrap();
        let first = directory.path().join("one.file");
        fs::write(&first, "x").unwrap();
        let history_path = directory.path().join("recent.json");
        let mut recent = RecentFiles::default();
        recent.record_open(&first);
        recent.save_atomic(&history_path).unwrap();

        let mut loaded = RecentFiles::load(&history_path).unwrap();
        assert_eq!(loaded.entries.len(), 1);
        loaded.remove(&first);
        assert!(loaded.entries.is_empty());
        loaded.record_open(&first);
        loaded.clear();
        assert!(loaded.entries.is_empty());
    }

    #[test]
    fn malformed_history_is_reported_instead_of_silently_discarded() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("recent.json");
        fs::write(&path, "{broken").unwrap();
        assert_eq!(RecentFiles::load(&path).unwrap_err().kind(), io::ErrorKind::InvalidData);
    }
}
