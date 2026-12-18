use crate::document::{BodyFont, Document};
use crate::templates::{TemplateCatalog, TemplateId};
use office_ui::runtime::{AppSettings, Language, StartupReport, ThemeMode};
use office_ui::recent::RecentFiles;
use eframe::egui;
use std::{collections::HashSet, path::{Path, PathBuf}};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Locale {
    English,
    German,
    Italian,
}

struct Labels {
    file: &'static str,
    new: &'static str,
    open: &'static str,
    save: &'static str,
    save_as: &'static str,
    export_txt: &'static str,
    home: &'static str,
    insert: &'static str,
    layout: &'static str,
    review: &'static str,
    view: &'static str,
    font_size: &'static str,
    zoom: &'static str,
    words: &'static str,
    characters: &'static str,
    lines: &'static str,
    page: &'static str,
    unsaved: &'static str,
    saved: &'static str,
    offline: &'static str,
    welcome: &'static str,
    save_error: &'static str,
    open_error: &'static str,
    discard_title: &'static str,
    discard_message: &'static str,
    cancel: &'static str,
    discard: &'static str,
    undo: &'static str,
    redo: &'static str,
    paper_size: &'static str,
    coming_soon: &'static str,
    find_replace: &'static str,
    find: &'static str,
    replace: &'static str,
    replace_all: &'static str,
    close: &'static str,
}

impl Labels {
    fn for_locale(locale: Locale) -> Self {
        match locale {
            Locale::English => Self {
                file: "File",
                new: "New",
                open: "Open…",
                save: "Save",
                save_as: "Save as…",
                export_txt: "Export as TXT…",
                home: "Home",
                insert: "Insert",
                layout: "Layout",
                review: "Review",
                view: "View",
                font_size: "Font size",
                zoom: "Zoom",
                words: "Words",
                characters: "Characters",
                lines: "Lines",
                page: "Page 1 of 1",
                unsaved: "Unsaved changes",
                saved: "All changes saved",
                offline: "Offline · Stored locally",
                welcome: "Start writing",
                save_error: "Could not save the document",
                open_error: "Could not open the document",
                discard_title: "Unsaved changes",
                discard_message: "Your document has unsaved changes. Discard them?",
                cancel: "Cancel",
                discard: "Discard",
                undo: "Undo",
                redo: "Redo",
                paper_size: "Paper size",
                coming_soon: "This workspace is planned for a later milestone.",
                find_replace: "Find and replace",
                find: "Find",
                replace: "Replace with",
                replace_all: "Replace all",
                close: "Close",
            },
            Locale::German => Self {
                file: "Datei",
                new: "Neu",
                open: "Öffnen…",
                save: "Speichern",
                save_as: "Speichern unter…",
                export_txt: "Als TXT exportieren…",
                home: "Start",
                insert: "Einfügen",
                layout: "Layout",
                review: "Überprüfen",
                view: "Ansicht",
                font_size: "Schriftgröße",
                zoom: "Zoom",
                words: "Wörter",
                characters: "Zeichen",
                lines: "Zeilen",
                page: "Seite 1 von 1",
                unsaved: "Nicht gespeicherte Änderungen",
                saved: "Alle Änderungen gespeichert",
                offline: "Offline · Lokal gespeichert",
                welcome: "Schreib etwas",
                save_error: "Dokument konnte nicht gespeichert werden",
                open_error: "Dokument konnte nicht geöffnet werden",
                discard_title: "Ungespeicherte Änderungen",
                discard_message: "Dein Dokument enthält ungespeicherte Änderungen. Verwerfen?",
                cancel: "Abbrechen",
                discard: "Verwerfen",
                undo: "Rückgängig",
                redo: "Wiederholen",
                paper_size: "Papierformat",
                coming_soon: "Dieser Bereich ist für einen späteren Meilenstein vorgesehen.",
                find_replace: "Suchen und ersetzen",
                find: "Suchen",
                replace: "Ersetzen durch",
                replace_all: "Alle ersetzen",
                close: "Schließen",
            },
            Locale::Italian => Self {
                file: "File",
                new: "Nuovo",
                open: "Apri…",
                save: "Salva",
                save_as: "Salva con nome…",
                export_txt: "Esporta come TXT…",
                home: "Home",
                insert: "Inserisci",
                layout: "Layout",
                review: "Revisione",
                view: "Visualizza",
                font_size: "Dimensione carattere",
                zoom: "Zoom",
                words: "Parole",
                characters: "Caratteri",
                lines: "Righe",
                page: "Pagina 1 di 1",
                unsaved: "Modifiche non salvate",
                saved: "Tutte le modifiche salvate",
                offline: "Offline · Salvato in locale",
                welcome: "Inizia a scrivere",
                save_error: "Impossibile salvare il documento",
                open_error: "Impossibile aprire il documento",
                discard_title: "Modifiche non salvate",
                discard_message: "Il documento contiene modifiche non salvate. Eliminarle?",
                cancel: "Annulla",
                discard: "Elimina",
                undo: "Annulla",
                redo: "Ripeti",
                paper_size: "Formato carta",
                coming_soon: "Questa area è prevista per una fase successiva.",
                find_replace: "Trova e sostituisci",
                find: "Trova",
                replace: "Sostituisci con",
                replace_all: "Sostituisci tutto",
                close: "Chiudi",
            },
        }
    }
}

struct DocumentCounts {
    words: usize,
    characters: usize,
    characters_without_spaces: usize,
    paragraphs: usize,
    lines: usize,
    reading_minutes: usize,
}

#[derive(Clone, Copy)]
enum TextCleanup {
    Uppercase,
    Lowercase,
    TitleCase,
    TrimLineWhitespace,
    CollapseBlankLines,
    SortLines,
    RemoveDuplicateLines,
    NumberLines,
    TrimDocument,
}

impl DocumentCounts {
    fn from_document(document: &Document) -> Self {
        Self {
            words: document.body.split_whitespace().count(),
            characters: document.body.chars().count(),
            characters_without_spaces: document.body.chars().filter(|ch| !ch.is_whitespace()).count(),
            paragraphs: if document.body.trim().is_empty() { 0 } else {
                document.body.split("\n\n").filter(|part| !part.trim().is_empty()).count()
            },
            lines: if document.body.is_empty() { 0 } else { document.body.lines().count() },
            reading_minutes: document.body.split_whitespace().count().div_ceil(200),
        }
    }
}

struct StrudelTextApp {
    document: Document,
    current_path: Option<PathBuf>,
    dirty: bool,
    locale: Locale,
    zoom: f32,
    status: String,
    show_file_menu: bool,
    show_discard_dialog: bool,
    pending_action: PendingAction,
    pending_recent_path: Option<PathBuf>,
    history: Vec<Document>,
    history_index: usize,
    history_bytes: usize,
    history_pending: bool,
    last_edit_time: f64,
    counts: DocumentCounts,
    counts_dirty: bool,
    active_tab: usize,
    show_find_replace: bool,
    find_query: String,
    replace_query: String,
    settings: AppSettings,
    settings_path: PathBuf,
    recent_files: RecentFiles,
    recent_path: PathBuf,
    recovery_path: PathBuf,
    recovery_store: office_ui::recovery::RecoveryStore,
    last_recovery_save: f64,
    recovery_pending: bool,
    last_recovery_failure: Option<f64>,
    show_recovery_dialog: bool,
    show_template_gallery: bool,
    template_search: String,
    pending_template: Option<TemplateId>,
    show_quality_report: bool,
    quality_findings: Vec<crate::writing_quality::Finding>,
    quality_error: Option<String>,
    show_insights: bool,
    insights: Option<crate::document_insights::DocumentInsights>,
    insights_error: Option<String>,
    persisted_locale: Locale,
    persisted_theme: ThemeMode,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PendingAction {
    None,
    New,
    Open,
}

impl Default for StrudelTextApp {
    fn default() -> Self {
        let document = Document::default();
        Self {
            document: document.clone(),
            current_path: None,
            dirty: false,
            locale: Locale::English,
            zoom: 1.0,
            status: String::new(),
            show_file_menu: false,
            show_discard_dialog: false,
            pending_action: PendingAction::None,
            pending_recent_path: None,
            history: vec![document],
            history_index: 0,
            history_bytes: Self::document_cost(&document),
            history_pending: false,
            last_edit_time: 0.0,
            counts: DocumentCounts::from_document(&document),
            counts_dirty: false,
            active_tab: 0,
            show_find_replace: false,
            find_query: String::new(),
            replace_query: String::new(),
            settings: AppSettings::default(),
            settings_path: PathBuf::new(),
            recent_files: RecentFiles::default(),
            recent_path: PathBuf::new(),
            recovery_path: PathBuf::new(),
            recovery_store: office_ui::recovery::RecoveryStore::new(
                PathBuf::new(),
                office_ui::recovery::RecoveryPolicy { max_snapshot_bytes: 32 * 1024 * 1024, ..Default::default() },
            ).expect("default recovery policy is valid"),
            last_recovery_save: 0.0,
            recovery_pending: false,
            last_recovery_failure: None,
            show_recovery_dialog: false,
            show_template_gallery: false,
            template_search: String::new(),
            pending_template: None,
            show_quality_report: false,
            quality_findings: Vec::new(),
            quality_error: None,
            show_insights: false,
            insights: None,
            insights_error: None,
            persisted_locale: Locale::English,
            persisted_theme: ThemeMode::System,
        }
    }
}

impl StrudelTextApp {
    fn from_startup(report: StartupReport) -> Self {
        let locale = match report.settings.language {
            Language::English => Locale::English,
            Language::German => Locale::German,
            Language::Italian => Locale::Italian,
        };
        let recent_path = report.paths.data.join("recent.json");
        let recovery_path = report.paths.data.join("recovery.stext");
        let recovery_store = office_ui::recovery::RecoveryStore::new(
            report.paths.data.join("recovery"),
            office_ui::recovery::RecoveryPolicy { max_snapshot_bytes: 32 * 1024 * 1024, ..Default::default() },
        ).expect("default recovery policy is valid");
        let shared_recovery_available = recovery_store.list().map(|entries| !entries.is_empty()).unwrap_or(false);
        let show_recovery_dialog = recovery_path.is_file() || shared_recovery_available;
        let recent_files = RecentFiles::load(&recent_path).unwrap_or_default();
        Self {
            locale,
            persisted_locale: locale,
            persisted_theme: report.settings.theme,
            settings: report.settings,
            settings_path: report.paths.settings_file,
            recent_files,
            recent_path,
            recovery_path,
            recovery_store,
            show_recovery_dialog,
            ..Self::default()
        }
    }

    fn record_recent_file(&mut self, path: &Path) {
        self.recent_files.record_open(path);
        if let Err(error) = self.recent_files.save_atomic(&self.recent_path) {
            self.status = format!("Could not update recent files: {error}");
        }
    }

    const HISTORY_BUDGET_BYTES: usize = 32 * 1024 * 1024;
    const HISTORY_MAX_SNAPSHOTS: usize = 100;

    fn document_cost(document: &Document) -> usize {
        document.body.capacity() + document.title.capacity() + std::mem::size_of::<Document>()
    }

    // Full-document snapshots are deferred until typing pauses; never clone the
    // complete text buffer for every keystroke.
    fn mark_changed(&mut self, now: f64) {
        self.dirty = true;
        self.history_pending = true;
        self.counts_dirty = true;
        self.last_edit_time = now;
        self.recovery_pending = true;
    }

    fn push_history_snapshot(&mut self) {
        if !self.history_pending {
            return;
        }
        self.history.truncate(self.history_index + 1);
        self.history_bytes = self.history.iter().map(Self::document_cost).fold(0usize, usize::saturating_add);
        let snapshot_cost = Self::document_cost(&self.document);
        if snapshot_cost > Self::HISTORY_BUDGET_BYTES {
            self.history_pending = false;
            self.status = "Undo snapshot skipped: document exceeds the history memory budget".into();
            return;
        }
        let snapshot = self.document.clone();
        self.history_bytes = self.history_bytes.saturating_add(snapshot_cost);
        self.history.push(snapshot);
        while self.history.len() > 1
            && (self.history.len() > Self::HISTORY_MAX_SNAPSHOTS
                || self.history_bytes > Self::HISTORY_BUDGET_BYTES)
        {
            let removed = self.history.remove(0);
            self.history_bytes = self.history_bytes.saturating_sub(Self::document_cost(&removed));
        }
        self.history_index = self.history.len() - 1;
        self.history_pending = false;
    }

    fn flush_history_after_pause(&mut self, now: f64) {
        if self.history_pending && now - self.last_edit_time >= 0.45 {
            self.push_history_snapshot();
        }
        if self.counts_dirty && now - self.last_edit_time >= 0.25 {
            self.counts = DocumentCounts::from_document(&self.document);
            self.counts_dirty = false;
        }
    }

    fn reset_history(&mut self) {
        self.history.clear();
        self.history.push(self.document.clone());
        self.history_index = 0;
        self.history_bytes = Self::document_cost(&self.document);
        self.history_pending = false;
        self.counts = DocumentCounts::from_document(&self.document);
        self.counts_dirty = false;
    }

    fn undo(&mut self) {
        self.push_history_snapshot();
        if self.history_index > 0 {
            self.history_index -= 1;
            self.document = self.history[self.history_index].clone();
            self.counts = DocumentCounts::from_document(&self.document);
            self.counts_dirty = false;
            self.dirty = true;
            self.recovery_pending = true;
        }
    }

    fn redo(&mut self) {
        self.push_history_snapshot();
        if self.history_index + 1 < self.history.len() {
            self.history_index += 1;
            self.document = self.history[self.history_index].clone();
            self.counts = DocumentCounts::from_document(&self.document);
            self.counts_dirty = false;
            self.dirty = true;
            self.recovery_pending = true;
        }
    }

    fn apply_text_cleanup(&mut self, cleanup: TextCleanup, now: f64) -> bool {
        let transformed = match cleanup {
            TextCleanup::Uppercase => self.document.body.to_uppercase(),
            TextCleanup::Lowercase => self.document.body.to_lowercase(),
            TextCleanup::TitleCase => {
                let mut capitalize_next = true;
                self.document.body.chars().map(|character| {
                    if character.is_alphanumeric() {
                        let output = if capitalize_next {
                            capitalize_next = false;
                            character.to_uppercase().collect::<String>()
                        } else {
                            character.to_lowercase().collect::<String>()
                        };
                        output
                    } else {
                        capitalize_next = character.is_whitespace();
                        character.to_string()
                    }
                }).collect()
            }
            TextCleanup::TrimLineWhitespace => self.document.body.split('\n')
                .map(str::trim_end).collect::<Vec<_>>().join("\n"),
            TextCleanup::CollapseBlankLines => {
                let mut output = Vec::new();
                let mut previous_blank = false;
                for line in self.document.body.split('\n') {
                    let blank = line.trim().is_empty();
                    if !blank || !previous_blank {
                        output.push(line);
                    }
                    previous_blank = blank;
                }
                output.join("\n")
            }
            TextCleanup::SortLines => {
                let trailing_newline = self.document.body.ends_with('\n');
                let mut lines: Vec<String> = self.document.body.split('\n').map(str::to_owned).collect();
                if trailing_newline { lines.pop(); }
                lines.sort_by_key(|line| line.to_lowercase());
                let mut result = lines.join("\n");
                if trailing_newline { result.push('\n'); }
                result
            }
            TextCleanup::RemoveDuplicateLines => {
                let trailing_newline = self.document.body.ends_with('\n');
                let mut source: Vec<&str> = self.document.body.split('\n').collect();
                if trailing_newline { source.pop(); }
                let mut seen = HashSet::new();
                let mut lines = Vec::new();
                for line in source {
                    if seen.insert(line.to_owned()) { lines.push(line); }
                }
                if trailing_newline { lines.push(""); }
                lines.join("\n")
            }
            TextCleanup::NumberLines => {
                let trailing_newline = self.document.body.ends_with('\n');
                let mut lines: Vec<&str> = self.document.body.split('\n').collect();
                if trailing_newline { lines.pop(); }
                let mut result = lines.iter().enumerate().map(|(index,line)|format!("{}. {}",index+1,line)).collect::<Vec<_>>().join("\n");
                if trailing_newline { result.push('\n'); }
                result
            }
            TextCleanup::TrimDocument => self.document.body.trim().to_owned(),
        };
        if transformed == self.document.body {
            return false;
        }
        self.push_history_snapshot();
        self.document.body = transformed;
        self.mark_changed(now);
        true
    }

    fn replace_all(&mut self, now: f64) -> usize {
        if self.find_query.is_empty() {
            return 0;
        }
        let count = self.document.body.matches(&self.find_query).count();
        if count > 0 {
            self.push_history_snapshot();
            self.document.body = self.document.body.replace(&self.find_query, &self.replace_query);
            self.mark_changed(now);
        }
        count
    }

    fn remove_recovery_file(&mut self) {
        if !self.recovery_path.as_os_str().is_empty() {
            if let Err(error) = std::fs::remove_file(&self.recovery_path) {
                if error.kind() != std::io::ErrorKind::NotFound {
                    self.status = format!("Could not remove legacy recovery file: {error}");
                }
            }
        }
        if let Err(error) = self.recovery_store.remove_document("text-active") {
            self.status = format!("Could not remove recovery snapshots: {error}");
        }
    }

    fn autosave_recovery(&mut self, now: f64) {
        // Recovery is event-driven: one write per edit burst, not a periodic
        // rewrite of the same dirty document every two seconds.
        if !self.recovery_pending
            || self.recovery_store.directory().as_os_str().is_empty()
            || now - self.last_edit_time < 1.5
            || now - self.last_recovery_save < 2.0
            || self.last_recovery_failure.is_some_and(|failed_at| now - failed_at < 10.0)
        {
            return;
        }
        match self.recovery_store.write("text-active", &self.document) {
            Ok(()) => {
                self.last_recovery_save = now;
                self.recovery_pending = false;
                self.last_recovery_failure = None;
                self.status = "Recovery copy saved locally".to_owned();
            }
            Err(error) => {
                self.last_recovery_failure = Some(now);
                self.status = format!("Recovery save failed: {error}");
            }
        }
    }

    fn recover_document(&mut self) {
        let recovered = self.recovery_store.load_latest::<Document>(Some("text-active"))
            .map(|(_, document)| document)
            .or_else(|_| Document::load(&self.recovery_path));
        match recovered {
            Ok(document) => {
                self.document = document;
                self.current_path = None;
                self.reset_history();
                self.recovery_pending = false;
                self.last_recovery_failure = None;
                self.dirty = true;
                self.status = "Recovered unsaved document. Save it to keep your changes.".to_owned();
            }
            Err(error) => self.status = format!("Recovery file could not be opened: {error}"),
        }
        self.show_recovery_dialog = false;
    }

    fn new_document(&mut self) {
        self.remove_recovery_file();
        self.document = Document::default();
        self.reset_history();
        self.recovery_pending = false;
        self.last_recovery_failure = None;
        self.current_path = None;
        self.dirty = false;
        self.status.clear();
    }

    fn save(&mut self, save_as: bool, labels: &Labels) {
        let selected = if save_as {
            None
        } else {
            self.current_path.clone()
        };
        let path = selected.or_else(|| {
            rfd::FileDialog::new()
                .add_filter("StrudelText document", &["stext"])
                .set_file_name("Document.stext")
                .save_file()
        });
        let Some(path) = path else {
            return;
        };
        match self.document.save_atomic(&path) {
            Ok(()) => {
                self.current_path = Some(path.clone());
                self.dirty = false;
                self.recovery_pending = false;
                self.last_recovery_failure = None;
                self.status = labels.saved.to_owned();
                self.record_recent_file(&path);
                self.remove_recovery_file();
            }
            Err(error) => self.status = format!("{}: {error}", labels.save_error),
        }
    }

    fn open(&mut self, labels: &Labels) {
        let path = rfd::FileDialog::new()
            .add_filter("StrudelText document", &["stext"])
            .add_filter("Text file", &["txt", "md", "markdown"])
            .pick_file();
        let Some(path) = path else {
            return;
        };
        self.open_path(&path, labels);
    }

    fn open_path(&mut self, path: &Path, labels: &Labels) {
        let is_plain_text = path.extension().and_then(|ext| ext.to_str()).is_some_and(|ext| {
            ext.eq_ignore_ascii_case("txt")
                || ext.eq_ignore_ascii_case("md")
                || ext.eq_ignore_ascii_case("markdown")
        });
        let loaded = if is_plain_text {
            Document::import_text(path)
        } else {
            Document::load(path)
        };
        match loaded {
            Ok(document) => {
                self.document = document;
                self.reset_history();
                self.recovery_pending = false;
                self.last_recovery_failure = None;
                self.current_path = if is_plain_text {
                    None
                } else {
                    Some(path.to_path_buf())
                };
                self.dirty = false;
                self.recovery_pending = false;
                self.last_recovery_failure = None;
                self.status = labels.saved.to_owned();
                self.remove_recovery_file();
                self.record_recent_file(path);
            }
            Err(error) => self.status = format!("{}: {error}", labels.open_error),
        }
    }

    fn export_text(&mut self) {
        let path = rfd::FileDialog::new()
            .add_filter("Plain text", &["txt"])
            .set_file_name(format!("{}.txt", self.document.title))
            .save_file();
        if let Some(path) = path {
            match self.document.export_text(&path) {
                Ok(()) => self.status = format!("Exported {}", path.display()),
                Err(error) => self.status = error.to_string(),
            }
        }
    }

    fn export_html(&mut self) {
        let path = rfd::FileDialog::new()
            .add_filter("HTML document", &["html", "htm"])
            .set_file_name(format!("{}.html", self.document.title))
            .save_file();
        if let Some(path) = path {
            match self.document.export_html(&path) {
                Ok(()) => self.status = format!("Exported HTML: {}", path.display()),
                Err(error) => self.status = format!("HTML export failed: {error}"),
            }
        }
    }

    fn request_recent_open(&mut self, path: PathBuf) {
        if self.dirty {
            self.pending_action = PendingAction::None;
            self.pending_recent_path = Some(path);
            self.show_discard_dialog = true;
        } else {
            let labels = Labels::for_locale(self.locale);
            self.open_path(&path, &labels);
        }
    }

    fn request_action(&mut self, action: PendingAction) {
        if self.dirty {
            self.pending_action = action;
            self.show_discard_dialog = true;
        } else {
            self.perform_action(action);
        }
    }

    fn perform_action(&mut self, action: PendingAction) {
        match action {
            PendingAction::New => self.new_document(),
            PendingAction::Open => {
                let labels = Labels::for_locale(self.locale);
                self.open(&labels);
            }
            PendingAction::None => {}
        }
        self.pending_action = PendingAction::None;
        if let Some(template) = self.pending_template.take() {
            self.apply_template_now(template);
        }
        if let Some(path) = self.pending_recent_path.take() {
            let labels = Labels::for_locale(self.locale);
            self.open_path(&path, &labels);
        }
    }
}

impl eframe::App for StrudelTextApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if office_ui::should_suspend_background_work(ctx) {
            return;
        }
        if self.persisted_locale != self.locale {
            self.settings.language = match self.locale {
                Locale::English => Language::English,
                Locale::German => Language::German,
                Locale::Italian => Language::Italian,
            };
            if !self.settings_path.as_os_str().is_empty() {
                if let Err(error) = office_ui::runtime::save_settings(&self.settings_path, &self.settings) {
                    self.status = format!("Could not save settings: {error}");
                }
            }
            self.persisted_locale = self.locale;
        }
        if self.persisted_theme != self.settings.theme {
            if !self.settings_path.as_os_str().is_empty() {
                if let Err(error) = office_ui::runtime::save_settings(&self.settings_path, &self.settings) {
                    self.status = format!("Could not save settings: {error}");
                }
            }
            self.persisted_theme = self.settings.theme;
            office_ui::apply_theme_mode(ctx, self.settings.theme);
            office_ui::apply_theme(ctx, office_ui::AppKind::Text);
        }
        let labels = Labels::for_locale(self.locale);
        let now = ctx.input(|input| input.time);
        let command = egui::Modifiers::COMMAND;
        if ctx.input_mut(|input| input.consume_key(command | egui::Modifiers::SHIFT, egui::Key::S)) {
            self.save(true, &labels);
        } else if ctx.input_mut(|input| input.consume_key(command, egui::Key::S)) {
            self.save(false, &labels);
        } else if ctx.input_mut(|input| input.consume_key(command, egui::Key::N)) {
            self.request_action(PendingAction::New);
        } else if ctx.input_mut(|input| input.consume_key(command, egui::Key::O)) {
            self.request_action(PendingAction::Open);
        } else if ctx.input_mut(|input| input.consume_key(command, egui::Key::F))
            || ctx.input_mut(|input| input.consume_key(command, egui::Key::H)) {
            self.show_find_replace = true;
            self.active_tab = 1;
            self.show_file_menu = false;
        }
        self.flush_history_after_pause(now);
        self.autosave_recovery(now);
        if self.history_pending || self.counts_dirty {
            ctx.request_repaint_after(std::time::Duration::from_millis(150));
        } else if self.recovery_pending {
            let delay = self.last_recovery_failure
                .map(|failed_at| (10.0 - (now - failed_at)).max(0.15))
                .unwrap_or(0.15);
            ctx.request_repaint_after(std::time::Duration::from_secs_f64(delay));
        }
        let accent = office_ui::AppKind::Text.accent_color();
        let file_name = self
            .current_path
            .as_ref()
            .and_then(|path| path.file_name())
            .and_then(|name| name.to_str())
            .unwrap_or("Untitled document")
            .to_owned();

        egui::TopBottomPanel::top("strudeltext_title").show(ctx, |ui| {
            ui.horizontal_centered(|ui| {
                office_ui::design_system::product_identity(
                    ui,
                    office_ui::design_system::Product::Text,
                    &file_name,
                    self.dirty,
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    egui::ComboBox::from_id_salt("strudeltext_theme")
                        .selected_text(match self.settings.theme {
                            ThemeMode::System => "System theme",
                            ThemeMode::Light => "Light",
                            ThemeMode::Dark => "Dark",
                        })
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.settings.theme, ThemeMode::System, "System");
                            ui.selectable_value(&mut self.settings.theme, ThemeMode::Light, "Light");
                            ui.selectable_value(&mut self.settings.theme, ThemeMode::Dark, "Dark");
                        });
                    egui::ComboBox::from_id_salt("strudeltext_locale")
                        .selected_text(match self.locale {
                            Locale::English => "English",
                            Locale::German => "Deutsch",
                            Locale::Italian => "Italiano",
                        })
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.locale, Locale::English, "English");
                            ui.selectable_value(&mut self.locale, Locale::German, "Deutsch");
                            ui.selectable_value(&mut self.locale, Locale::Italian, "Italiano");
                        });
                });
            });
        });

        egui::TopBottomPanel::top("strudeltext_ribbon").show(ctx, |ui| {
            ui.horizontal(|ui| {
                if ui.button("Templates").clicked() {
                    self.show_template_gallery = true;
                    self.template_search.clear();
                    self.show_file_menu = false;
                }
                if ui
                    .selectable_label(self.show_file_menu, labels.file)
                    .clicked()
                {
                    self.show_file_menu = !self.show_file_menu;
                }
                for (index, tab) in [
                    labels.home,
                    labels.insert,
                    labels.layout,
                    labels.review,
                    labels.view,
                ]
                .into_iter()
                .enumerate()
                {
                    if ui.selectable_label(self.active_tab == index, tab).clicked() {
                        self.active_tab = index;
                    }
                }
            });
            ui.separator();
            if self.show_file_menu {
                ui.horizontal_wrapped(|ui| {
                    if ui.button(labels.new).clicked() {
                        self.request_action(PendingAction::New);
                        self.show_file_menu = false;
                    }
                    if ui.button(labels.open).clicked() {
                        self.request_action(PendingAction::Open);
                        self.show_file_menu = false;
                    }
                    if ui.button(labels.save).clicked() {
                        self.save(false, &labels);
                    }
                    if ui.button(labels.save_as).clicked() {
                        self.save(true, &labels);
                    }
                    if ui.button(labels.export_txt).clicked() {
                        self.export_text();
                    }
                    if ui.button("Export HTML…").clicked() {
                        self.export_html();
                    }
                    ui.separator();
                    ui.label("Recent documents");
                    let recent = self.recent_files.entries.iter().take(8).cloned().collect::<Vec<_>>();
                    for entry in recent {
                        let name = entry.display_name();
                        if ui.small_button(name).on_hover_text(entry.path.display().to_string()).clicked() {
                            self.request_recent_open(entry.path.clone());
                            self.show_file_menu = false;
                        }
                    }
                    if !self.recent_files.entries.is_empty() && ui.small_button("Clear recent list").clicked() {
                        self.recent_files.clear();
                        if let Err(error) = self.recent_files.save_atomic(&self.recent_path) {
                            self.status = format!("Could not clear recent files: {error}");
                        }
                    }
                });
            } else if self.active_tab == 0 {
                ui.horizontal_wrapped(|ui| {
                    if ui
                        .add_enabled(self.history_index > 0, egui::Button::new(labels.undo))
                        .clicked()
                    {
                        self.undo();
                    }
                    if ui
                        .add_enabled(
                            self.history_index + 1 < self.history.len(),
                            egui::Button::new(labels.redo),
                        )
                        .clicked()
                    {
                        self.redo();
                    }
                    ui.separator();
                    let mut typography_changed = false;
                    ui.label(labels.font_size);
                    egui::ComboBox::from_id_salt("font_size")
                        .selected_text(format!("{:.0} pt", self.document.font_size_pt))
                        .width(76.0)
                        .show_ui(ui, |ui| {
                            for size in [
                                9.0, 10.0, 11.0, 12.0, 14.0, 16.0, 18.0, 20.0, 24.0, 28.0, 36.0,
                            ] {
                                typography_changed |= ui.selectable_value(
                                    &mut self.document.font_size_pt,
                                    size,
                                    format!("{size:.0} pt"),
                                ).changed();
                            }
                        });
                    egui::ComboBox::from_id_salt("body_font")
                        .selected_text(match self.document.body_font {
                            BodyFont::Proportional => "Sans serif",
                            BodyFont::Monospace => "Monospace",
                        })
                        .width(112.0)
                        .show_ui(ui, |ui| {
                            typography_changed |= ui.selectable_value(
                                &mut self.document.body_font, BodyFont::Proportional, "Sans serif"
                            ).changed();
                            typography_changed |= ui.selectable_value(
                                &mut self.document.body_font, BodyFont::Monospace, "Monospace"
                            ).changed();
                        });
                    if typography_changed {
                        self.mark_changed(now);
                    }
                    ui.separator();
                    ui.label(labels.zoom);
                    if ui.small_button("−").clicked() {
                        self.zoom = (self.zoom - 0.1).clamp(0.6, 1.8);
                    }
                    ui.label(format!("{:.0}%", self.zoom * 100.0));
                    if ui.small_button("+").clicked() {
                        self.zoom = (self.zoom + 0.1).clamp(0.6, 1.8);
                    }
                    if ui.button(labels.save).clicked() {
                        self.save(false, &labels);
                    }
                });
            } else if self.active_tab == 1 {
                if ui.button(labels.find_replace).clicked() {
                    self.show_find_replace = true;
                }
            } else if self.active_tab == 3 {
                ui.horizontal_wrapped(|ui| {
                    if ui.button("Writing quality").clicked() {
                        match crate::writing_quality::analyze(&self.document.body, crate::writing_quality::AnalysisOptions::default()) {
                            Ok(findings) => { self.quality_findings = findings; self.quality_error = None; }
                            Err(error) => { self.quality_findings.clear(); self.quality_error = Some(error.to_string()); }
                        }
                        self.show_quality_report = true;
                    }
                    if ui.button("Document insights").clicked() {
                        match crate::document_insights::analyze(&self.document.body) {
                            Ok(insights) => { self.insights = Some(insights); self.insights_error = None; }
                            Err(error) => { self.insights = None; self.insights_error = Some(error.to_string()); }
                        }
                        self.show_insights = true;
                    }
                    ui.label("Text cleanup");
                    if ui.button("UPPERCASE").clicked() {
                        self.apply_text_cleanup(TextCleanup::Uppercase, now);
                    }
                    if ui.button("lowercase").clicked() {
                        self.apply_text_cleanup(TextCleanup::Lowercase, now);
                    }
                    if ui.button("Title Case").clicked() {
                        self.apply_text_cleanup(TextCleanup::TitleCase, now);
                    }
                    ui.separator();
                    if ui.button("Trim line endings").clicked() {
                        self.apply_text_cleanup(TextCleanup::TrimLineWhitespace, now);
                    }
                    if ui.button("Collapse blank lines").clicked() {
                        self.apply_text_cleanup(TextCleanup::CollapseBlankLines, now);
                    }
                    if ui.button("Sort lines A–Z").clicked() {
                        self.apply_text_cleanup(TextCleanup::SortLines, now);
                    }
                    if ui.button("Remove duplicate lines").clicked() {
                        self.apply_text_cleanup(TextCleanup::RemoveDuplicateLines, now);
                    }
                    if ui.button("Number lines").clicked() {
                        self.apply_text_cleanup(TextCleanup::NumberLines, now);
                    }
                    if ui.button("Trim document").clicked() {
                        self.apply_text_cleanup(TextCleanup::TrimDocument, now);
                    }
                });
            } else if self.active_tab == 2 {
                ui.horizontal_wrapped(|ui| {
                    ui.label(labels.paper_size);
                    let is_a4 = (self.document.page.width_mm - 210.0).abs() < 0.5
                        && (self.document.page.height_mm - 297.0).abs() < 0.5;
                    let is_letter = (self.document.page.width_mm - 215.9).abs() < 0.5
                        && (self.document.page.height_mm - 279.4).abs() < 0.5;
                    let mut page_size_changed = false;
                    egui::ComboBox::from_id_salt("paper_size")
                        .selected_text(if is_a4 { "A4" } else if is_letter { "Letter" } else { "Custom" })
                        .show_ui(ui, |ui| {
                            if ui.selectable_label(is_a4, "A4").clicked() {
                                self.document.page.width_mm = 210.0;
                                self.document.page.height_mm = 297.0;
                                page_size_changed = true;
                            }
                            if ui.selectable_label(is_letter, "Letter").clicked() {
                                self.document.page.width_mm = 215.9;
                                self.document.page.height_mm = 279.4;
                                page_size_changed = true;
                            }
                        });
                    ui.separator();
                    ui.label("Width");
                    page_size_changed |= ui.add(
                        egui::DragValue::new(&mut self.document.page.width_mm)
                            .range(50.0..=2_000.0).speed(1.0).suffix(" mm")
                    ).changed();
                    ui.label("Height");
                    page_size_changed |= ui.add(
                        egui::DragValue::new(&mut self.document.page.height_mm)
                            .range(50.0..=2_000.0).speed(1.0).suffix(" mm")
                    ).changed();
                    if ui.small_button("↔ Swap orientation").clicked() {
                        std::mem::swap(&mut self.document.page.width_mm, &mut self.document.page.height_mm);
                        page_size_changed = true;
                    }
                    let mut margins_changed = false;
                    ui.separator();
                    ui.label("Top");
                    margins_changed |= ui
                        .add(
                            egui::DragValue::new(&mut self.document.page.margin_top_mm)
                                .range(5.0..=50.0)
                                .speed(0.5)
                                .suffix(" mm"),
                        )
                        .changed();
                    ui.label("Right");
                    margins_changed |= ui
                        .add(
                            egui::DragValue::new(&mut self.document.page.margin_right_mm)
                                .range(5.0..=50.0)
                                .speed(0.5)
                                .suffix(" mm"),
                        )
                        .changed();
                    ui.label("Bottom");
                    margins_changed |= ui
                        .add(
                            egui::DragValue::new(&mut self.document.page.margin_bottom_mm)
                                .range(5.0..=50.0)
                                .speed(0.5)
                                .suffix(" mm"),
                        )
                        .changed();
                    ui.label("Left");
                    margins_changed |= ui
                        .add(
                            egui::DragValue::new(&mut self.document.page.margin_left_mm)
                                .range(5.0..=50.0)
                                .speed(0.5)
                                .suffix(" mm"),
                        )
                        .changed();
                    if page_size_changed || margins_changed {
                        self.mark_changed(now);
                    }
                });
            } else {
                ui.label(egui::RichText::new(labels.coming_soon).weak().small());
            }
        });

        egui::CentralPanel::default()
            .frame(egui::Frame::default().fill(egui::Color32::from_rgb(238, 240, 243)))
            .show(ctx, |ui| {
                egui::ScrollArea::both()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.add_space(28.0);
                        ui.horizontal_centered(|ui| {
                            ui.add_space(30.0);
                            let page_width =
                                (self.document.page.width_mm * 96.0 / 25.4 * self.zoom).max(420.0);
                            let page_height =
                                (self.document.page.height_mm * 96.0 / 25.4 * self.zoom).max(600.0);
                            let mm_to_points = 96.0 / 25.4 * self.zoom;
                            egui::Frame::new()
                                .fill(egui::Color32::WHITE)
                                .stroke(egui::Stroke::new(
                                    1.0_f32,
                                    egui::Color32::from_rgb(218, 220, 224),
                                ))
                                .inner_margin(egui::Margin {
                                    left: (self.document.page.margin_left_mm * mm_to_points) as i8,
                                    right: (self.document.page.margin_right_mm * mm_to_points)
                                        as i8,
                                    top: (self.document.page.margin_top_mm * mm_to_points) as i8,
                                    bottom: (self.document.page.margin_bottom_mm * mm_to_points)
                                        as i8,
                                })
                                .show(ui, |ui| {
                                    let horizontal_margins = (self.document.page.margin_left_mm
                                        + self.document.page.margin_right_mm)
                                        * mm_to_points;
                                    let vertical_margins = (self.document.page.margin_top_mm
                                        + self.document.page.margin_bottom_mm)
                                        * mm_to_points;
                                    ui.set_min_size(egui::vec2(
                                        (page_width - horizontal_margins).max(100.0),
                                        (page_height - vertical_margins).max(100.0),
                                    ));
                                    let title_response = ui.add(
                                        egui::TextEdit::singleline(&mut self.document.title)
                                            .font(egui::FontId::proportional(24.0 * self.zoom))
                                            .desired_width(f32::INFINITY)
                                            .hint_text("Document title"),
                                    );
                                    if title_response.changed() {
                                        self.mark_changed(now);
                                    }
                                    ui.add_space(22.0 * self.zoom);
                                    let body_is_empty = self.document.body.is_empty();
                                    let body_font = egui::FontId::new(
                                        self.document.font_size_pt * 96.0 / 72.0 * self.zoom,
                                        match self.document.body_font {
                                            BodyFont::Proportional => egui::FontFamily::Proportional,
                                            BodyFont::Monospace => egui::FontFamily::Monospace,
                                        },
                                    );
                                    let response = ui.add_sized(
                                        egui::vec2(ui.available_width(), ui.available_height()),
                                        egui::TextEdit::multiline(&mut self.document.body)
                                            .font(body_font)
                                            .desired_width(f32::INFINITY)
                                            .frame(false)
                                            .hint_text(if body_is_empty {
                                                labels.welcome
                                            } else {
                                                ""
                                            }),
                                    );
                                    if response.changed() {
                                        self.mark_changed(now);
                                    }
                                });
                        });
                        ui.add_space(28.0);
                    });
            });

        egui::TopBottomPanel::bottom("strudeltext_status").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(format!("{}: {}", labels.words, self.counts.words));
                ui.separator();
                ui.label(format!(
                    "{}: {}",
                    labels.characters,
                    self.counts.characters
                ));
                ui.separator();
                ui.label(format!("{}: {}", labels.lines, self.counts.lines));
                ui.separator();
                ui.label(format!("{} paragraphs", self.counts.paragraphs));
                ui.separator();
                ui.label(format!("{} chars (no spaces)", self.counts.characters_without_spaces));
                ui.separator();
                ui.label(format!("~{} min read", self.counts.reading_minutes));
                ui.separator();
                ui.label(format!("Model ~{} KiB", self.document.estimated_heap_bytes() / 1024));
                ui.separator();
                ui.label(labels.page);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        egui::RichText::new(if self.dirty {
                            labels.unsaved
                        } else {
                            labels.saved
                        })
                        .small(),
                    );
                    ui.separator();
                    ui.label(egui::RichText::new(labels.offline).small().weak());
                });
            });
            if !self.status.is_empty() {
                ui.label(egui::RichText::new(&self.status).small());
            }
        });

        if self.show_find_replace {
            egui::Window::new(labels.find_replace)
                .collapsible(false)
                .resizable(false)
                .default_width(360.0)
                .show(ctx, |ui| {
                    ui.label(labels.find);
                    ui.add(egui::TextEdit::singleline(&mut self.find_query).desired_width(f32::INFINITY));
                    ui.label(labels.replace);
                    ui.add(egui::TextEdit::singleline(&mut self.replace_query).desired_width(f32::INFINITY));
                    let matches = if self.find_query.is_empty() { 0 } else { self.document.body.matches(&self.find_query).count() };
                    ui.label(format!("{matches} match(es)"));
                    ui.horizontal(|ui| {
                        if ui.button(labels.replace_all).clicked() {
                            let count = self.replace_all(now);
                            self.status = format!("{count} replacement(s)");
                        }
                        if ui.button(labels.close).clicked() {
                            self.show_find_replace = false;
                        }
                    });
                });
        }

        if self.show_quality_report {
            let mut quality_open = self.show_quality_report;
            egui::Window::new("Writing quality")
                .open(&mut quality_open)
                .default_width(620.0)
                .resizable(true)
                .show(ctx, |ui| {
                    ui.label(format!("{} findings · analysis is offline and does not change your text", self.quality_findings.len()));
                    ui.separator();
                    if let Some(error) = &self.quality_error {
                        ui.colored_label(egui::Color32::YELLOW, error);
                    } else if self.quality_findings.is_empty() {
                        ui.label("No issues found with the selected checks.");
                    } else {
                        egui::ScrollArea::vertical().max_height(420.0).show(ui, |ui| {
                            for finding in &self.quality_findings {
                                ui.horizontal(|ui| {
                                    ui.label(egui::RichText::new(format!("{:?}", finding.severity)).strong());
                                    ui.label(&finding.message);
                                });
                                if let Some(suggestion) = &finding.suggestion {
                                    ui.label(egui::RichText::new(format!("Suggestion: {suggestion}")).weak().small());
                                }
                                ui.label(egui::RichText::new(format!("UTF-8 bytes {}–{}", finding.range.start, finding.range.end)).weak().small());
                                ui.separator();
                            }
                        });
                    }
                    if ui.button("Re-analyze").clicked() {
                        match crate::writing_quality::analyze(&self.document.body, crate::writing_quality::AnalysisOptions::default()) {
                            Ok(findings) => { self.quality_findings = findings; self.quality_error = None; }
                            Err(error) => { self.quality_findings.clear(); self.quality_error = Some(error.to_string()); }
                        }
                    }
                });
            self.show_quality_report = quality_open;
        }

        if self.show_insights {
            let mut open = self.show_insights;
            egui::Window::new("Document insights")
                .open(&mut open)
                .default_width(520.0)
                .resizable(true)
                .show(ctx, |ui| {
                    if let Some(error) = &self.insights_error {
                        ui.colored_label(egui::Color32::YELLOW, error);
                    } else if let Some(insights) = &self.insights {
                        egui::Grid::new("document_insights_grid").num_columns(2).striped(true).show(ui, |ui| {
                            for (label, value) in [
                                ("Words", insights.words.to_string()),
                                ("Unique words", insights.unique_words.to_string()),
                                ("Characters", insights.characters.to_string()),
                                ("Characters without spaces", insights.characters_without_whitespace.to_string()),
                                ("Paragraphs", insights.paragraphs.to_string()),
                                ("Sentences", insights.sentences.to_string()),
                                ("Average words per sentence", format!("{:.1}", insights.average_words_per_sentence)),
                                ("Longest sentence (words)", insights.longest_sentence_words.to_string()),
                                ("Reading estimate", format!("{} min", insights.reading_minutes)),
                                ("Speaking estimate", format!("{} min", insights.speaking_minutes)),
                                ("Headings", insights.heading_count.to_string()),
                                ("List items", insights.list_item_count.to_string()),
                                ("Links", insights.link_count.to_string()),
                            ] {
                                ui.label(label); ui.label(value); ui.end_row();
                            }
                        });
                        ui.separator();
                        ui.label(egui::RichText::new("Frequent words").strong());
                        for (word, count) in &insights.top_words {
                            ui.horizontal(|ui| { ui.label(word); ui.label(egui::RichText::new(count.to_string()).weak()); });
                        }
                    } else {
                        ui.label("No document statistics are available.");
                    }
                    if ui.button("Refresh").clicked() {
                        match crate::document_insights::analyze(&self.document.body) {
                            Ok(insights) => { self.insights = Some(insights); self.insights_error = None; }
                            Err(error) => { self.insights = None; self.insights_error = Some(error.to_string()); }
                        }
                    }
                });
            self.show_insights = open;
        }

        if self.show_recovery_dialog {
            egui::Window::new("Recover previous session?")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
                .show(ctx, |ui| {
                    ui.label("StrudelText found an automatic recovery copy from an earlier session.");
                    ui.horizontal(|ui| {
                        if ui.button("Recover document").clicked() { self.recover_document(); }
                        if ui.button("Discard recovery").clicked() {
                            self.remove_recovery_file();
                            self.show_recovery_dialog = false;
                        }
                    });
                });
        }

        if self.show_discard_dialog {
            egui::Window::new(labels.discard_title)
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
                .show(ctx, |ui| {
                    ui.label(labels.discard_message);
                    ui.horizontal(|ui| {
                        if ui.button(labels.cancel).clicked() {
                            self.show_discard_dialog = false;
                            self.pending_action = PendingAction::None;
                            self.pending_recent_path = None;
                            self.pending_template = None;
                        }
                        if ui.button(labels.discard).clicked() {
                            let action = self.pending_action;
                            self.show_discard_dialog = false;
                            self.perform_action(action);
                        }
                    });
                });
        }

        if self.show_template_gallery {
            let mut selected_template: Option<TemplateId> = None;
            egui::Window::new("Document templates")
                .open(&mut self.show_template_gallery)
                .default_width(560.0)
                .resizable(true)
                .show(ctx, |ui| {
                    ui.label(egui::RichText::new("Choose a starting point").strong().size(16.0));
                    ui.label(egui::RichText::new("Templates open as ordinary editable documents. Replace the bracketed prompts with your own content.").weak().small());
                    ui.add_space(6.0);
                    ui.add_sized([ui.available_width(), 28.0], egui::TextEdit::singleline(&mut self.template_search).hint_text("Search templates…"));
                    ui.separator();
                    egui::ScrollArea::vertical().max_height(380.0).show(ui, |ui| {
                        for template in TemplateCatalog::search(&self.template_search) {
                            ui.horizontal(|ui| {
                                ui.vertical(|ui| {
                                    ui.label(egui::RichText::new(template.name).strong());
                                    ui.label(egui::RichText::new(template.description).small().weak());
                                });
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if ui.button("Use").clicked() { selected_template = Some(template.id); }
                                });
                            });
                            ui.separator();
                        }
                    });
                });
            if let Some(template) = selected_template {
                self.show_template_gallery = false;
                if self.dirty {
                    self.pending_action = PendingAction::New;
                    self.pending_template = Some(template);
                    self.show_discard_dialog = true;
                } else {
                    self.apply_template_now(template);
                }
            }
        }

        if ctx.input(|input| input.modifiers.command && input.key_pressed(egui::Key::H)) {
            self.show_find_replace = true;
        }
        if ctx.input(|input| {
            input.modifiers.command && input.key_pressed(egui::Key::Z) && !input.modifiers.shift
        }) {
            self.undo();
        }
        if ctx.input(|input| {
            input.modifiers.command
                && (input.key_pressed(egui::Key::Y)
                    || (input.key_pressed(egui::Key::Z) && input.modifiers.shift))
        }) {
            self.redo();
        }
        if ctx.input(|input| {
            input.modifiers.command && input.modifiers.shift && input.key_pressed(egui::Key::S)
        }) {
            self.save(true, &labels);
        } else if ctx.input(|input| input.modifiers.command && input.key_pressed(egui::Key::S)) {
            self.save(false, &labels);
        }
        if ctx.input(|input| input.modifiers.command && input.key_pressed(egui::Key::N)) {
            self.request_action(PendingAction::New);
        }
        if ctx.input(|input| input.modifiers.command && input.key_pressed(egui::Key::O)) {
            self.request_action(PendingAction::Open);
        }
    }
}

pub fn launch() -> eframe::Result<()> {
    let report = office_ui::runtime::StartupReport::initialize("StrudelText")
        .unwrap_or_else(|error| panic!("[StrudelText] could not initialize application storage: {error}"));
    for notice in &report.notices { eprintln!("[StrudelText] {notice}"); }
    eprintln!("[StrudelText] config: {}", report.paths.config.display());
    eprintln!("[StrudelText] data: {}", report.paths.data.display());
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("StrudelText")
            .with_inner_size([1280.0, 860.0])
            .with_min_inner_size([900.0, 650.0]),
        ..Default::default()
    };
    eframe::run_native(
        "StrudelText",
        options,
        Box::new(|context| {
            office_ui::apply_theme_mode(&context.egui_ctx, report.settings.theme);
            office_ui::apply_theme(&context.egui_ctx, office_ui::AppKind::Text);
            Ok(Box::new(StrudelTextApp::from_startup(report)))
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn line_tools_sort_deduplicate_and_number_without_losing_final_newline() {
        let mut app = StrudelTextApp::default();
        app.document.body = "pear\\napple\\nPear\\n".into();
        assert!(app.apply_text_cleanup(TextCleanup::SortLines, 1.0));
        assert_eq!(app.document.body, "apple\\nPear\\npear\\n");
        app.document.body = "one\\ntwo\\none\\n".into();
        assert!(app.apply_text_cleanup(TextCleanup::RemoveDuplicateLines, 2.0));
        assert_eq!(app.document.body, "one\\ntwo\\n");
        assert!(app.apply_text_cleanup(TextCleanup::NumberLines, 3.0));
        assert_eq!(app.document.body, "1. one\\n2. two\\n");
    }

    #[test]
    fn recovery_autosave_round_trips_and_can_be_discarded() {
        let directory = tempfile::tempdir().expect("temporary directory");
        let recovery = directory.path().join("recovery.stext");
        let mut app = StrudelTextApp::default();
        app.recovery_path = recovery.clone();
        app.document.body = "Important unsaved work".to_owned();
        app.dirty = true;
        app.mark_changed(0.0);

        app.autosave_recovery(3.0);
        let stored = Document::load(&recovery).expect("recovery copy should be readable");
        assert_eq!(stored.body, "Important unsaved work");

        app.remove_recovery_file();
        assert!(!recovery.exists());
    }

    #[test]
    fn recovery_autosave_waits_until_typing_pauses() {
        let directory = tempfile::tempdir().expect("temporary directory");
        let recovery = directory.path().join("recovery.stext");
        let mut app = StrudelTextApp::default();
        app.recovery_path = recovery.clone();
        app.document.body = "Typing".to_owned();
        app.mark_changed(10.0);

        app.autosave_recovery(11.0);
        assert!(!recovery.exists());

        app.autosave_recovery(11.6);
        assert!(recovery.exists());
    }

    #[test]
    fn recovery_copy_is_written_once_per_edit_burst() {
        let directory = tempfile::tempdir().expect("temporary directory");
        let recovery = directory.path().join("recovery.stext");
        let mut app = StrudelTextApp::default();
        app.recovery_path = recovery.clone();
        app.document.body = "First edit".into();
        app.mark_changed(0.0);

        app.autosave_recovery(1.0);
        assert!(!recovery.exists());
        app.autosave_recovery(2.0);
        assert!(recovery.exists());
        assert!(!app.recovery_pending);

        app.document.body.push_str(" and second edit");
        app.mark_changed(3.0);
        app.autosave_recovery(4.6);
        assert!(!app.recovery_pending);
        assert_eq!(app.last_recovery_save, 4.6);
    }

    #[test]
    fn recovery_failure_uses_backoff_instead_of_repeated_disk_attempts() {
        let directory = tempfile::tempdir().expect("temporary directory");
        let recovery = directory.path().join("missing").join("recovery.stext");
        let mut app = StrudelTextApp::default();
        app.recovery_path = recovery;
        app.document.body = "Unsaved content".into();
        app.mark_changed(0.0);

        app.autosave_recovery(2.0);
        assert_eq!(app.last_recovery_failure, Some(2.0));
        app.autosave_recovery(3.0);
        assert_eq!(app.last_recovery_failure, Some(2.0));
        assert!(app.recovery_pending);
        app.autosave_recovery(12.1);
        assert_eq!(app.last_recovery_failure, Some(12.1));
    }

    #[test]
    fn autosave_does_not_write_clean_documents() {
        let directory = tempfile::tempdir().expect("temporary directory");
        let recovery = directory.path().join("recovery.stext");
        let mut app = StrudelTextApp::default();
        app.recovery_path = recovery.clone();

        app.autosave_recovery(10.0);
        assert!(!recovery.exists());
    }

    #[test]
    fn markdown_import_is_plain_text_and_not_a_native_save_target() {
        let directory = tempfile::tempdir().expect("temporary directory");
        let path = directory.path().join("notes.md");
        std::fs::write(&path, "# Heading\n\nMarkdown **text**").expect("fixture should be written");
        let mut app = StrudelTextApp::default();
        let labels = Labels::for_locale(Locale::English);

        app.open_path(&path, &labels);

        assert_eq!(app.document.body, "# Heading\n\nMarkdown **text**");
        assert!(app.current_path.is_none());
        assert!(!app.dirty);
    }

    #[test]
    fn reopening_a_recent_file_waits_for_unsaved_change_confirmation() {
        let mut app = StrudelTextApp::default();
        app.dirty = true;
        let target = PathBuf::from("a-recent-document.stext");

        app.request_recent_open(target.clone());

        assert!(app.show_discard_dialog);
        assert_eq!(app.pending_recent_path.as_deref(), Some(target.as_path()));
    }

    #[test]
    fn undo_and_redo_restore_document_snapshots() {
        let mut app = StrudelTextApp::default();
        app.document.body = "First version".to_owned();
        app.mark_changed(1.0);
        app.push_history_snapshot();
        app.document.body = "Second version".to_owned();
        app.mark_changed(2.0);
        app.push_history_snapshot();

        app.undo();
        assert_eq!(app.document.body, "First version");
        assert!(app.recovery_pending, "undo must schedule a recovery copy");
        app.redo();
        assert_eq!(app.document.body, "Second version");
        assert!(app.recovery_pending, "redo must schedule a recovery copy");
    }

    #[test]
    fn typing_coalesces_history_until_user_pauses() {
        let mut app = StrudelTextApp::default();
        app.document.body = "H".to_owned();
        app.mark_changed(1.0);
        app.document.body = "Hello".to_owned();
        app.mark_changed(1.1);

        assert_eq!(app.history.len(), 1);
        app.flush_history_after_pause(1.4);
        assert_eq!(app.history.len(), 1);
        app.flush_history_after_pause(1.6);
        assert_eq!(app.history.len(), 2);
        assert_eq!(app.history[1].body, "Hello");
    }

    #[test]
    fn editing_after_undo_discards_redo_branch() {
        let mut app = StrudelTextApp::default();
        app.document.body = "First".to_owned();
        app.mark_changed(1.0);
        app.push_history_snapshot();
        app.document.body = "Second".to_owned();
        app.mark_changed(2.0);
        app.push_history_snapshot();

        app.undo();
        app.document.body = "Replacement".to_owned();
        app.mark_changed(3.0);
        app.push_history_snapshot();

        assert_eq!(app.document.body, "Replacement");
        assert_eq!(app.history_index + 1, app.history.len());
        app.redo();
        assert_eq!(app.document.body, "Replacement");
    }

    #[test]
    fn history_is_bounded_by_snapshot_count() {
        let mut app = StrudelTextApp::default();
        for index in 0..150 {
            app.document.body = format!("Revision {index}");
            app.mark_changed(index as f64);
            app.push_history_snapshot();
        }
        assert!(app.history.len() <= StrudelTextApp::HISTORY_MAX_SNAPSHOTS);
        assert_eq!(app.document.body, "Revision 149");
    }

    #[test]
    fn history_memory_budget_is_enforced_for_large_documents() {
        let mut app = StrudelTextApp::default();
        for index in 0..5 {
            app.document.body = format!("{index}:{}", "x".repeat(10 * 1024 * 1024));
            app.mark_changed(index as f64);
            app.push_history_snapshot();
        }
        assert!(app.history_bytes <= StrudelTextApp::HISTORY_BUDGET_BYTES + app.document.body.len() + 128);
        assert!(app.history.len() < 5);
    }

    #[test]
    fn replace_all_is_literal_and_undoable() {
        let mut app = StrudelTextApp::default();
        app.document.body = "cat scatter cat".to_owned();
        app.reset_history();
        app.find_query = "cat".to_owned();
        app.replace_query = "dog".to_owned();

        assert_eq!(app.replace_all(1.0), 3);
        assert_eq!(app.document.body, "dog sdogter dog");
        app.push_history_snapshot();
        app.undo();
        assert_eq!(app.document.body, "cat scatter cat");
    }

    #[test]
    fn text_cleanup_operations_are_undoable_and_noop_when_unchanged() {
        let mut app = StrudelTextApp::default();
        app.document.body = "  hello   world  \n\n\n next line  ".to_owned();
        app.reset_history();

        assert!(app.apply_text_cleanup(TextCleanup::TrimLineWhitespace, 1.0));
        assert_eq!(app.document.body, "  hello   world\n\n\n next line");
        app.push_history_snapshot();
        app.undo();
        assert_eq!(app.document.body, "  hello   world  \n\n\n next line  ");

        assert!(app.apply_text_cleanup(TextCleanup::CollapseBlankLines, 2.0));
        assert_eq!(app.document.body, "  hello   world  \n\n next line  ");
        assert!(!app.apply_text_cleanup(TextCleanup::CollapseBlankLines, 3.0));
    }

    #[test]
    fn trimming_line_whitespace_preserves_final_newline() {
        let mut app = StrudelTextApp::default();
        app.document.body = "line with spaces  \nlast line  \n".to_owned();
        assert!(app.apply_text_cleanup(TextCleanup::TrimLineWhitespace, 1.0));
        assert_eq!(app.document.body, "line with spaces\nlast line\n");
    }

    #[test]
    fn title_case_handles_unicode_and_word_boundaries() {
        let mut app = StrudelTextApp::default();
        app.document.body = "hELLO strudel öFFICE".to_owned();
        assert!(app.apply_text_cleanup(TextCleanup::TitleCase, 1.0));
        assert_eq!(app.document.body, "Hello Strudel Öffice");
    }

    #[test]
    fn document_counts_include_paragraphs_and_reading_time() {
        let document = Document {
            body: format!("{} words\n\nsecond paragraph", vec!["word"; 400].join(" ")),
            ..Document::default()
        };
        let counts = DocumentCounts::from_document(&document);
        assert_eq!(counts.paragraphs, 2);
        assert_eq!(counts.reading_minutes, 3);
        assert_eq!(counts.characters_without_spaces, document.body.chars().filter(|c| !c.is_whitespace()).count());
    }

    #[test]
    fn replace_all_with_empty_query_is_safe_noop() {
        let mut app = StrudelTextApp::default();
        app.document.body = "keep this".to_owned();
        app.find_query.clear();
        app.replace_query = "anything".to_owned();

        assert_eq!(app.replace_all(1.0), 0);
        assert_eq!(app.document.body, "keep this");
        assert!(!app.dirty);
    }
}

#[cfg(test)]
mod shared_recovery_tests {
    use super::*;

    #[test]
    fn text_recovery_store_round_trip_preserves_document_metadata_and_body() {
        let directory = tempfile::tempdir().unwrap();
        let store = office_ui::recovery::RecoveryStore::new(
            directory.path(),
            office_ui::recovery::RecoveryPolicy { max_snapshot_bytes: 32 * 1024 * 1024, ..Default::default() },
        ).unwrap();
        let document = Document {
            title: "Recovered report".into(),
            body: "A recovered paragraph with UTF-8: Grüße.".into(),
            ..Document::default()
        };
        store.write("text-active", &document).unwrap();
        let (_, restored) = store.load_latest::<Document>(Some("text-active")).unwrap();
        assert_eq!(restored, document);
    }
}
