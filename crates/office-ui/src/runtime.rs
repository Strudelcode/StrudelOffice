//! Shared, offline-first application startup and settings infrastructure.
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File},
    io::{self, Write},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

pub const SETTINGS_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone)]
pub struct AppPaths {
    pub config: PathBuf,
    pub data: PathBuf,
    pub cache: PathBuf,
    pub logs: PathBuf,
    pub settings_file: PathBuf,
    pub startup_log: PathBuf,
}

impl AppPaths {
    pub fn for_app(app_name: &str) -> io::Result<Self> {
        let project = directories::ProjectDirs::from("pro", "Strudelcode", app_name)
            .ok_or_else(|| io::Error::other("The operating system did not provide application directories"))?;
        let config = project.config_dir().to_path_buf();
        let data = project.data_dir().to_path_buf();
        let cache = project.cache_dir().to_path_buf();
        let logs = data.join("logs");
        for directory in [&config, &data, &cache, &logs] {
            fs::create_dir_all(directory)?;
        }
        let settings_file = config.join("settings.json");
        let startup_log = logs.join("startup.log");
        Ok(Self { config, data, cache, logs, settings_file, startup_log })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Language {
    English,
    German,
    Italian,
}

impl Default for Language {
    fn default() -> Self { Self::English }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ThemeMode {
    System,
    Light,
    Dark,
}

impl Default for ThemeMode {
    fn default() -> Self { Self::System }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSettings {
    pub schema_version: u32,
    pub language: Language,
    pub theme: ThemeMode,
    pub restore_last_session: bool,
    pub autosave_enabled: bool,
    pub autosave_interval_seconds: u32,
    pub show_recent_files: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            schema_version: SETTINGS_SCHEMA_VERSION,
            language: Language::English,
            theme: ThemeMode::System,
            restore_last_session: true,
            autosave_enabled: true,
            autosave_interval_seconds: 60,
            show_recent_files: true,
        }
    }
}

#[derive(Debug)]
pub struct StartupReport {
    pub paths: AppPaths,
    pub settings: AppSettings,
    pub notices: Vec<String>,
}

impl StartupReport {
    pub fn initialize(app_name: &str) -> io::Result<Self> {
        let paths = AppPaths::for_app(app_name)?;
        append_startup_diagnostic(&paths.startup_log, &format!("Starting {app_name} v{}", env!("CARGO_PKG_VERSION")))?;
        let mut notices = Vec::new();
        let settings = if paths.settings_file.exists() {
            match load_settings(&paths.settings_file) {
                Ok(settings) => settings,
                Err(error) => {
                    notices.push(format!("Settings could not be loaded; defaults were restored: {error}"));
                    preserve_corrupt_file(&paths.settings_file);
                    AppSettings::default()
                }
            }
        } else {
            AppSettings::default()
        };
        if !paths.settings_file.exists() || !notices.is_empty() {
            save_settings(&paths.settings_file, &settings)?;
        }
        append_startup_diagnostic(&paths.startup_log, "Startup initialization completed")?;
        Ok(Self { paths, settings, notices })
    }

    pub fn save_settings(&self, settings: &AppSettings) -> io::Result<()> {
        save_settings(&self.paths.settings_file, settings)
    }
}

fn load_settings(path: &Path) -> io::Result<AppSettings> {
    let bytes = fs::read(path)?;
    let mut settings: AppSettings = serde_json::from_slice(&bytes)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    if settings.schema_version > SETTINGS_SCHEMA_VERSION {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "settings were created by a newer StrudelOffice version"));
    }
    // Older schemas are upgraded in memory. Add explicit migrations here as fields evolve.
    settings.schema_version = SETTINGS_SCHEMA_VERSION;
    settings.autosave_interval_seconds = settings.autosave_interval_seconds.clamp(15, 3600);
    Ok(settings)
}

pub fn save_settings(path: &Path, settings: &AppSettings) -> io::Result<()> {
    let mut normalized = settings.clone();
    normalized.schema_version = SETTINGS_SCHEMA_VERSION;
    normalized.autosave_interval_seconds = normalized.autosave_interval_seconds.clamp(15, 3600);
    let bytes = serde_json::to_vec_pretty(&normalized)
        .map_err(|error| io::Error::other(error.to_string()))?;
    let temporary = path.with_extension("json.tmp");
    let mut file = File::create(&temporary)?;
    file.write_all(&bytes)?;
    file.sync_all()?;
    drop(file);
    replace_file(&temporary, path)
}

fn replace_file(temporary: &Path, destination: &Path) -> io::Result<()> {
    #[cfg(windows)]
    if destination.exists() {
        fs::remove_file(destination)?;
    }
    fs::rename(temporary, destination)
}

fn append_startup_diagnostic(path: &Path, message: &str) -> io::Result<()> {
    const MAX_LOG_BYTES: u64 = 1024 * 1024;
    if fs::metadata(path).is_ok_and(|metadata| metadata.len() >= MAX_LOG_BYTES) {
        let previous = path.with_extension("log.1");
        if previous.exists() { fs::remove_file(&previous)?; }
        fs::rename(path, previous)?;
    }
    let timestamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
    let mut file = fs::OpenOptions::new().create(true).append(true).open(path)?;
    writeln!(file, "{timestamp} {message}")?;
    file.flush()
}

fn preserve_corrupt_file(path: &Path) {
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
    let backup = path.with_file_name(format!("settings.corrupt-{stamp}.json"));
    let _ = fs::rename(path, backup);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn startup_diagnostics_append_to_a_bounded_log() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("startup.log");
        append_startup_diagnostic(&path, "first").unwrap();
        append_startup_diagnostic(&path, "second").unwrap();
        let log = fs::read_to_string(path).unwrap();
        assert!(log.contains("first"));
        assert!(log.contains("second"));
    }

    #[test]
    fn defaults_are_valid_and_local_first() {
        let settings = AppSettings::default();
        assert_eq!(settings.schema_version, SETTINGS_SCHEMA_VERSION);
        assert!(settings.autosave_enabled);
        assert!(settings.restore_last_session);
    }

    #[test]
    fn settings_round_trip_and_clamp_autosave_interval() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("settings.json");
        let mut settings = AppSettings::default();
        settings.language = Language::German;
        settings.autosave_interval_seconds = 1;
        save_settings(&path, &settings).unwrap();
        let loaded = load_settings(&path).unwrap();
        assert_eq!(loaded.language, Language::German);
        assert_eq!(loaded.autosave_interval_seconds, 15);
    }

    #[test]
    fn malformed_settings_are_rejected() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("settings.json");
        fs::write(&path, "{ definitely not json").unwrap();
        assert!(load_settings(&path).is_err());
    }

    #[test]
    fn newer_schema_is_not_silently_overwritten() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("settings.json");
        fs::write(&path, r#"{"schema_version":999}"#).unwrap();
        assert!(load_settings(&path).is_err());
    }
}
