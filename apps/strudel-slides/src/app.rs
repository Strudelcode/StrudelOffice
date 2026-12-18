use crate::spatial_index::SpatialIndex;
use crate::presentation::{ObjectAlignment, PositionedObject, Presentation, Rect, Size, SlideObject, MAX_OBJECT_TEXT_BYTES};
use eframe::egui;
use std::path::PathBuf;

#[derive(Clone)]
struct SlideMetadata {
    title: String,
    notes: String,
    background: String,
}

impl SlideMetadata {
    fn from_slide(slide: &crate::presentation::Slide) -> Self {
        Self { title: slide.title.clone(), notes: slide.notes.clone(), background: slide.background.clone() }
    }

    fn estimated_bytes(&self) -> usize {
        self.title.capacity().saturating_add(self.notes.capacity()).saturating_add(self.background.capacity())
    }

    fn apply(&self, slide: &mut crate::presentation::Slide) {
        slide.title.clone_from(&self.title);
        slide.notes.clone_from(&self.notes);
        slide.background.clone_from(&self.background);
    }
}

#[derive(Clone)]
enum HistoryEntry {
    Snapshot(Presentation),
    Object {
        slide_id: u64,
        object_id: u64,
        before: PositionedObject,
        after: PositionedObject,
    },
    Metadata {
        slide_id: u64,
        before: SlideMetadata,
        after: SlideMetadata,
        before_size: Size,
        after_size: Size,
    },
}

impl HistoryEntry {
    fn estimated_bytes(&self) -> usize {
        match self {
            Self::Snapshot(presentation) => presentation.estimated_heap_bytes(),
            Self::Object { before, after, .. } => object_history_bytes(before).saturating_add(object_history_bytes(after)),
            Self::Metadata { before, after, .. } => before.estimated_bytes().saturating_add(after.estimated_bytes()).saturating_add(2 * std::mem::size_of::<Size>()),
        }
    }

    fn apply(&mut self, presentation: &mut Presentation, undo: bool) {
        match self {
            Self::Snapshot(previous) => std::mem::swap(presentation, previous),
            Self::Object { slide_id, object_id, before, after } => {
                if let Some(object) = presentation.slides.iter_mut()
                    .find(|slide| slide.id == *slide_id)
                    .and_then(|slide| slide.objects.iter_mut().find(|object| object.id == *object_id)) {
                    *object = if undo { before.clone() } else { after.clone() };
                }
            }
            Self::Metadata { slide_id, before, after, before_size, after_size } => {
                if let Some(slide) = presentation.slides.iter_mut().find(|slide| slide.id == *slide_id) {
                    if undo { before.apply(slide); } else { after.apply(slide); }
                    presentation.page_size = if undo { *before_size } else { *after_size };
                }
            }
        }
    }
}

fn object_history_bytes(object: &PositionedObject) -> usize {
    std::mem::size_of::<PositionedObject>() + match &object.object {
        SlideObject::TextBox { text, .. } => text.capacity(),
        SlideObject::Rectangle { fill, outline, .. } | SlideObject::Ellipse { fill, outline, .. } => fill.capacity().saturating_add(outline.capacity()),
        SlideObject::Image { source, alt_text } => source.capacity().saturating_add(alt_text.capacity()),
    }
}

pub struct SlidesApp {
    presentation: Presentation,
    current_path: Option<PathBuf>,
    selected_object: Option<u64>,
    selected_objects: Vec<u64>,
    dirty: bool,
    status: String,
    recent_path: PathBuf,
    recent: office_ui::recent::RecentFiles,
    settings: office_ui::runtime::AppSettings,
    settings_path: PathBuf,
    locale: office_ui::runtime::Language,
    persisted_language: office_ui::runtime::Language,
    persisted_theme: office_ui::runtime::ThemeMode,
    undo: Vec<HistoryEntry>,
    redo: Vec<HistoryEntry>,
    inspector_baseline: Option<(u64, u64, PositionedObject)>,
    metadata_baseline: Option<(u64, SlideMetadata, Size)>,
    spatial_index: SpatialIndex,
    spatial_index_dirty: bool,
    accessibility_open: bool,
    accessibility_issues: Vec<crate::accessibility_audit::AccessibilityIssue>,
    export_open: bool,
    export_profile: crate::export_profiles::ExportProfile,
    export_plan: Option<crate::export_profiles::ExportPlan>,
    export_error: Option<String>,
    autosave: office_ui::autosave::AutosaveScheduler,
    recovery: office_ui::recovery::RecoveryStore,
    autosave_seen_dirty: bool,
    last_recovery_fingerprint: Option<u64>,
}

impl SlidesApp {
    fn new(report: office_ui::runtime::StartupReport) -> Self {
        let recent_path = report.paths.data.join("recent.json");
        let recent = office_ui::recent::RecentFiles::load(&recent_path).unwrap_or_default();
        let recovery = office_ui::recovery::RecoveryStore::new(
            report.paths.data.join("recovery"),
            office_ui::recovery::RecoveryPolicy::default(),
        ).expect("default recovery policy is valid");
        let (presentation, recovered) = recovery
            .load_latest::<Presentation>(Some("slides-active"))
            .map(|(_, presentation)| (presentation, true))
            .unwrap_or_else(|_| (Presentation::default(), false));
        let interval_ms = u64::from(report.settings.autosave_interval_seconds.clamp(15, 3600)) * 1000;
        let autosave = office_ui::autosave::AutosaveScheduler::new(
            office_ui::autosave::AutosavePolicy {
                enabled: report.settings.autosave_enabled,
                debounce_ms: interval_ms,
                max_delay_ms: interval_ms,
                minimum_interval_ms: interval_ms,
                ..Default::default()
            },
        ).expect("settings-derived autosave policy is valid");
        Self { presentation, current_path: None, selected_object: None, selected_objects: Vec::new(), dirty: recovered,
            status: if recovered { "Recovered an unsaved presentation".into() } else { "Ready · Stored locally".into() }, recent_path, recent, autosave, recovery, autosave_seen_dirty: false, last_recovery_fingerprint: None, undo: Vec::new(), redo: Vec::new(), inspector_baseline: None, metadata_baseline: None, spatial_index: SpatialIndex::default(), spatial_index_dirty: true, accessibility_open: false, accessibility_issues: Vec::new(), export_open: false, export_profile: crate::export_profiles::ExportProfile::default(), export_plan: None, export_error: None, settings: report.settings.clone(), settings_path: report.paths.settings_file, locale: report.settings.language, persisted_language: report.settings.language, persisted_theme: report.settings.theme }
    }

    fn process_autosave(&mut self, now_ms: u64) {
        let interval_ms = u64::from(self.settings.autosave_interval_seconds.clamp(15, 3600)) * 1000;
        self.autosave.policy.debounce_ms = interval_ms;
        self.autosave.policy.max_delay_ms = interval_ms;
        self.autosave.policy.minimum_interval_ms = interval_ms;
        self.autosave.set_enabled(self.settings.autosave_enabled);

        if !self.dirty {
            self.autosave.mark_clean();
            self.autosave_seen_dirty = false;
            return;
        }
        if !self.autosave_seen_dirty {
            if let Err(error) = self.autosave.mark_dirty(now_ms, office_ui::autosave::DirtyReason::UserEdit) {
                self.status = format!("Autosave scheduling failed: {error}");
                return;
            }
            self.autosave_seen_dirty = true;
        }
        let Some(ticket) = self.autosave.begin_if_due(now_ms) else { return; };
        let mut success = false;
        match serde_json::to_vec(&self.presentation) {
            Ok(encoded) => {
                use std::hash::{Hash, Hasher};
                let mut hasher = std::collections::hash_map::DefaultHasher::new();
                encoded.hash(&mut hasher);
                let fingerprint = hasher.finish();
                if let Some(path) = self.current_path.clone() {
                    match self.recovery.write("slides-active", &self.presentation) {
                        Ok(_) => match self.presentation.save_atomic(&path) {
                            Ok(()) => {
                                let _ = self.recovery.remove_document("slides-active");
                                self.dirty = false;
                                self.last_recovery_fingerprint = Some(fingerprint);
                                self.status = format!("Autosaved {}", path.display());
                                self.record_recent(&path);
                                success = true;
                            }
                            Err(error) => {
                                self.status = format!("Autosave failed; recovery checkpoint retained: {error}");
                            }
                        },
                        Err(error) => self.status = format!("Recovery checkpoint failed: {error}"),
                    }
                } else if self.last_recovery_fingerprint != Some(fingerprint) {
                    match self.recovery.write("slides-active", &self.presentation) {
                        Ok(_) => {
                            self.last_recovery_fingerprint = Some(fingerprint);
                            self.status = "Recovery checkpoint saved · Use Save as to create a presentation file".into();
                            success = true;
                            self.autosave_seen_dirty = false;
                        }
                        Err(error) => self.status = format!("Recovery checkpoint failed: {error}"),
                    }
                } else {
                    success = true;
                    self.autosave_seen_dirty = false;
                }
            }
            Err(error) => self.status = format!("Autosave serialization failed: {error}"),
        }
        if let Err(error) = self.autosave.complete(ticket, success, now_ms) {
            self.status = format!("Autosave state error: {error}");
        }
    }

    fn save(&mut self, save_as: bool) {
        let path = if save_as { None } else { self.current_path.clone() }.or_else(|| {
            rfd::FileDialog::new().add_filter("StrudelSlides presentation", &["slides"])
                .set_file_name("Presentation.slides").save_file()
        });
        let Some(path) = path else { return; };
        match self.presentation.save_atomic(&path) {
            Ok(()) => {
                self.current_path = Some(path.clone());
                self.dirty = false;
                self.autosave.mark_clean();
                self.autosave_seen_dirty = false;
                let _ = self.recovery.remove_document("slides-active");
                self.status = format!("Saved {}", path.display());
                self.record_recent(&path);
            }
            Err(error) => self.status = format!("Save failed: {error}"),
        }
    }

    fn open(&mut self) {
        if self.dirty {
            self.status = "Save the current presentation before opening another file".into();
            return;
        }
        let Some(path) = rfd::FileDialog::new().add_filter("StrudelSlides presentation", &["slides"]).pick_file() else { return; };
        match Presentation::load(&path) {
            Ok(presentation) => {
                self.presentation = presentation;
                self.spatial_index_dirty = true;
                self.undo.clear();
                self.redo.clear();
                self.inspector_baseline = None;
                self.metadata_baseline = None;
                self.current_path = Some(path.clone());
                self.selected_object = None; self.selected_objects.clear();
                self.dirty = false;
                self.autosave.mark_clean();
                self.autosave_seen_dirty = false;
                self.last_recovery_fingerprint = None;
                let _ = self.recovery.remove_document("slides-active");
                self.status = format!("Opened {}", path.display());
                self.record_recent(&path);
            }
            Err(error) => self.status = format!("Open failed: {error}"),
        }
    }

    fn open_recent(&mut self, path: PathBuf) {
        if self.dirty {
            self.status = "Save the current presentation before opening a recent file".into();
            return;
        }
        match Presentation::load(&path) {
            Ok(presentation) => {
                self.presentation = presentation;
                self.undo.clear();
                self.redo.clear();
                self.current_path = Some(path.clone());
                self.selected_object = None;
                self.selected_objects.clear();
                self.dirty = false;
                self.autosave.mark_clean();
                self.autosave_seen_dirty = false;
                self.last_recovery_fingerprint = None;
                let _ = self.recovery.remove_document("slides-active");
                self.status = format!("Opened {}", path.display());
                self.record_recent(&path);
            }
            Err(error) => self.status = format!("Could not open recent presentation: {error}"),
        }
    }

    fn clear_recent(&mut self) {
        self.recent.clear();
        if let Err(error) = self.recent.save_atomic(&self.recent_path) {
            self.status = format!("Could not clear recent files: {error}");
        } else {
            self.status = "Recent presentation history cleared".into();
        }
    }

    fn record_recent(&mut self, path: &std::path::Path) {
        self.recent.record_open(path);
        if let Err(error) = self.recent.save_atomic(&self.recent_path) {
            self.status = format!("Could not update recent files: {error}");
        }
    }

    const HISTORY_MAX_BYTES: usize = 64 * 1024 * 1024;
    const HISTORY_MAX_STEPS: usize = 50;

    fn push_history(&mut self, entry: HistoryEntry) {
        if entry.estimated_bytes() > Self::HISTORY_MAX_BYTES {
            self.redo.clear();
            self.status = "Undo entry skipped: change exceeds the history memory budget".into();
            return;
        }
        let mut coalesced = false;
        if let Some(previous) = self.undo.last_mut() {
            match (previous, &entry) {
                (
                    HistoryEntry::Object { slide_id: old_slide, object_id: old_object, after: old_after, .. },
                    HistoryEntry::Object { slide_id, object_id, after, .. },
                ) if *old_slide == *slide_id && *old_object == *object_id => {
                    *old_after = after.clone();
                    coalesced = true;
                }
                (
                    HistoryEntry::Metadata { slide_id: old_slide, after: old_after, after_size: old_size, .. },
                    HistoryEntry::Metadata { slide_id, after, after_size, .. },
                ) if *old_slide == *slide_id => {
                    *old_after = after.clone();
                    *old_size = *after_size;
                    coalesced = true;
                }
                _ => {}
            }
        }
        if !coalesced { self.undo.push(entry); }
        self.redo.clear();
        self.trim_history();
    }

    fn trim_history(&mut self) {
        let mut retained = self.undo.iter().chain(self.redo.iter())
            .map(HistoryEntry::estimated_bytes).fold(0usize, usize::saturating_add);
        while self.undo.len() + self.redo.len() > Self::HISTORY_MAX_STEPS || retained > Self::HISTORY_MAX_BYTES {
            let removed = if !self.undo.is_empty() {
                self.undo.remove(0)
            } else if !self.redo.is_empty() {
                self.redo.remove(0)
            } else { break; };
            retained = retained.saturating_sub(removed.estimated_bytes());
        }
    }

    fn checkpoint(&mut self) {
        if self.presentation.estimated_heap_bytes() > Self::HISTORY_MAX_BYTES {
            self.redo.clear();
            self.status = "Undo snapshot skipped: presentation exceeds the history memory budget".into();
            self.inspector_baseline = None;
            self.metadata_baseline = None;
            return;
        }
        self.push_history(HistoryEntry::Snapshot(self.presentation.clone()));
        self.inspector_baseline = None;
        self.metadata_baseline = None;
    }

    fn undo_edit(&mut self) {
        if let Some(mut entry) = self.undo.pop() {
            entry.apply(&mut self.presentation, true);
            self.redo.push(entry);
            self.inspector_baseline = None;
            self.metadata_baseline = None;
            self.selected_object = None;
            self.selected_objects.clear();
            self.dirty = true; self.spatial_index_dirty = true;
        }
    }

    fn redo_edit(&mut self) {
        if let Some(mut entry) = self.redo.pop() {
            entry.apply(&mut self.presentation, false);
            self.undo.push(entry);
            self.inspector_baseline = None;
            self.metadata_baseline = None;
            self.selected_object = None;
            self.selected_objects.clear();
            self.dirty = true; self.spatial_index_dirty = true;
        }
    }

    fn add_text(&mut self) {
        self.checkpoint();
        let slide = &mut self.presentation.slides[self.presentation.active_slide];
        match slide.add_object(Rect { x: 100.0, y: 100.0, width: 600.0, height: 110.0 },
            SlideObject::TextBox { text: "Click to edit this text".into(), font_size: 42.0, bold: true, italic: false }) {
            Ok(id) => { self.selected_object = Some(id); self.selected_objects = vec![id]; self.dirty = true; self.spatial_index_dirty = true; }
            Err(error) => self.status = error.to_string(),
        }
    }

    fn add_ellipse(&mut self) {
        self.checkpoint();
        let slide = &mut self.presentation.slides[self.presentation.active_slide];
        match slide.add_object(Rect { x: 240.0, y: 220.0, width: 220.0, height: 160.0 },
            SlideObject::Ellipse { fill: "#EDE9FE".into(), outline: "#704EE1".into(), outline_width: 3.0 }) {
            Ok(id) => { self.selected_object = Some(id); self.dirty = true; self.spatial_index_dirty = true; }
            Err(error) => self.status = error.to_string(),
        }
    }

    fn add_rectangle(&mut self) {
        self.checkpoint();
        let slide = &mut self.presentation.slides[self.presentation.active_slide];
        match slide.add_object(Rect { x: 180.0, y: 180.0, width: 320.0, height: 180.0 },
            SlideObject::Rectangle { fill: "#E8E8EF".into(), outline: "#704EE1".into(), outline_width: 3.0 }) {
            Ok(id) => { self.selected_object = Some(id); self.dirty = true; self.spatial_index_dirty = true; }
            Err(error) => self.status = error.to_string(),
        }
    }
    fn refresh_export_plan(&mut self) {
        match self.export_profile.plan(&self.presentation, self.presentation.active_slide, None) {
            Ok(plan) => { self.export_plan = Some(plan); self.export_error = None; }
            Err(error) => { self.export_plan = None; self.export_error = Some(error.to_string()); }
        }
    }

}

impl eframe::App for SlidesApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if office_ui::should_suspend_background_work(ctx) {
            return;
        }
        if self.spatial_index_dirty {
            if let Some(slide) = self.presentation.slides.get(self.presentation.active_slide) {
                self.spatial_index.rebuild(slide);
            }
            self.spatial_index_dirty = false;
        }
        let accent = office_ui::AppKind::Slides.accent_color();
        let title = self.current_path.as_ref().and_then(|path| path.file_name()).and_then(|name| name.to_str()).unwrap_or("Untitled presentation");

        egui::TopBottomPanel::top("slides_title").show(ctx, |ui| {
            ui.horizontal(|ui| {
                office_ui::design_system::product_identity(
                    ui,
                    office_ui::design_system::Product::Slides,
                    title,
                    self.dirty,
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    egui::ComboBox::from_id_salt("slides_language")
                        .selected_text(match self.locale {
                            office_ui::runtime::Language::English => "English",
                            office_ui::runtime::Language::German => "Deutsch",
                            office_ui::runtime::Language::Italian => "Italiano",
                        })
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.locale, office_ui::runtime::Language::English, "English");
                            ui.selectable_value(&mut self.locale, office_ui::runtime::Language::German, "Deutsch");
                            ui.selectable_value(&mut self.locale, office_ui::runtime::Language::Italian, "Italiano");
                        });
                    egui::ComboBox::from_id_salt("slides_theme")
                        .selected_text(match self.settings.theme {
                            office_ui::runtime::ThemeMode::System => "System",
                            office_ui::runtime::ThemeMode::Light => "Light",
                            office_ui::runtime::ThemeMode::Dark => "Dark",
                        })
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.settings.theme, office_ui::runtime::ThemeMode::System, "System");
                            ui.selectable_value(&mut self.settings.theme, office_ui::runtime::ThemeMode::Light, "Light");
                            ui.selectable_value(&mut self.settings.theme, office_ui::runtime::ThemeMode::Dark, "Dark");
                        });
                });
            });
        });

        self.settings.language = self.locale;
        if self.settings.language != self.persisted_language || self.settings.theme != self.persisted_theme {
            if let Err(error) = office_ui::runtime::save_settings(&self.settings_path, &self.settings) {
                self.status = format!("Could not save settings: {error}");
            }
            self.persisted_language = self.settings.language;
            self.persisted_theme = self.settings.theme;
            office_ui::apply_theme_mode(ctx, self.settings.theme);
            office_ui::apply_theme(ctx, office_ui::AppKind::Slides);
        }

        egui::TopBottomPanel::top("slides_toolbar").show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                if ui.button("Open").clicked() { self.open(); }
                egui::ComboBox::from_id_salt("recent_presentations").selected_text("Recent")
                    .show_ui(ui, |ui| {
                        for entry in self.recent.entries.clone() {
                            if ui.selectable_label(false, entry.display_name()).clicked() {
                                self.open_recent(entry.path);
                            }
                        }
                        if self.recent.entries.is_empty() { ui.label("No recent presentations"); }
                        if ui.button("Clear history").clicked() { self.clear_recent(); }
                    });
                if ui.button("Save").clicked() { self.save(false); }
                if ui.button("Save as").clicked() { self.save(true); }
                if ui.button("Export preflight").clicked() {
                    self.refresh_export_plan();
                    self.export_open = true;
                }
                if ui.button("Accessibility").clicked() {
                    self.accessibility_issues = self.presentation.slides.get(self.presentation.active_slide)
                        .and_then(|slide| crate::accessibility_audit::audit_slide(slide).ok())
                        .unwrap_or_default();
                    self.accessibility_open = true;
                }
                if ui.add_enabled(!self.undo.is_empty(), egui::Button::new("Undo")).clicked() { self.undo_edit(); }
                if ui.add_enabled(!self.redo.is_empty(), egui::Button::new("Redo")).clicked() { self.redo_edit(); }
                ui.separator();
                if ui.button("Add slide").clicked() {
                    self.checkpoint();
                    match self.presentation.add_slide() {
                        Ok(index) => {
                            self.presentation.active_slide = index;
                            self.spatial_index_dirty = true;
                            self.selected_object = None;
                            self.selected_objects.clear();
                            self.inspector_baseline = None;
                            self.metadata_baseline = None;
                            self.dirty = true; self.spatial_index_dirty = true;
                        }
                        Err(error) => self.status = error.to_string(),
                    }
                }
                let layout_available = self.presentation.slides.get(self.presentation.active_slide)
                    .is_some_and(|slide| slide.objects.is_empty());
                let mut selected_layout = None;
                ui.add_enabled_ui(layout_available, |ui| {
                    egui::ComboBox::from_id_salt("slide_layout_presets")
                        .selected_text("Layouts")
                        .show_ui(ui, |ui| {
                            use crate::layout_engine::LayoutPreset as Preset;
                            for (label, preset) in [
                                ("Title", Preset::Title),
                                ("Title and body", Preset::TitleAndBody),
                                ("Two columns", Preset::TwoColumns),
                                ("Three cards", Preset::ThreeCards),
                                ("Quote", Preset::Quote),
                                ("Section divider", Preset::SectionDivider),
                                ("Split left", Preset::ImageLeft),
                                ("Split right", Preset::ImageRight),
                                ("Closing", Preset::Closing),
                            ] {
                                if ui.selectable_label(false, label).clicked() { selected_layout = Some(preset); }
                            }
                        });
                });
                if let Some(preset) = selected_layout {
                    self.checkpoint();
                    let page = self.presentation.page_size;
                    let content = crate::layout_engine::LayoutContent {
                        title: "Add a title".into(),
                        subtitle: "Add a subtitle".into(),
                        body: "Add your content here".into(),
                        secondary: "Add supporting content".into(),
                        tertiary: "Add a third point".into(),
                        quote: "Add a quote".into(),
                        attribution: "Add attribution".into(),
                        footer: String::new(),
                    };
                    let result = crate::layout_engine::apply(
                        &mut self.presentation.slides[self.presentation.active_slide],
                        page,
                        preset,
                        &content,
                    );
                    match result {
                        Ok(count) => {
                            self.dirty = true;
                            self.spatial_index_dirty = true;
                            self.selected_object = None;
                            self.selected_objects.clear();
                            self.status = format!("Applied slide layout with {count} editable objects");
                        }
                        Err(error) => self.status = error.to_string(),
                    }
                }
                if ui.button("Duplicate slide").clicked() {
                    self.checkpoint();
                    match self.presentation.duplicate_slide(self.presentation.active_slide) {
                        Ok(index) => { self.presentation.active_slide = index; self.selected_object = None; self.dirty = true; self.spatial_index_dirty = true; }
                        Err(error) => self.status = error.to_string(),
                    }
                }
                if ui.button("Delete slide").clicked() {
                    self.checkpoint();
                    match self.presentation.remove_slide(self.presentation.active_slide) {
                        Ok(()) => { self.selected_object = None; self.dirty = true; self.spatial_index_dirty = true; }
                        Err(error) => self.status = error.to_string(),
                    }
                }
                ui.separator();
                if ui.button("Text box").clicked() { self.add_text(); }
                if ui.button("Rectangle").clicked() { self.add_rectangle(); }
                if ui.button("Ellipse").clicked() { self.add_ellipse(); }
                if ui.button("Bring to front").clicked() {
                    if let Some(id) = self.selected_object {
                        self.checkpoint();
                        match self.presentation.slides[self.presentation.active_slide].bring_to_front(id) {
                            Ok(()) => { self.dirty = true; self.spatial_index_dirty = true; },
                            Err(error) => self.status = error.to_string(),
                        }
                    }
                }
                if ui.button("Send to back").clicked() {
                    if let Some(id) = self.selected_object {
                        self.checkpoint();
                        match self.presentation.slides[self.presentation.active_slide].send_to_back(id) {
                            Ok(()) => { self.dirty = true; self.spatial_index_dirty = true; },
                            Err(error) => self.status = error.to_string(),
                        }
                    }
                }
                ui.separator();
                let can_snap = !self.selected_objects.is_empty();
                if ui.add_enabled(can_snap, egui::Button::new("Snap to 8 px grid")).clicked() {
                    self.checkpoint();
                    let ids = self.selected_objects.clone();
                    match self.presentation.slides[self.presentation.active_slide].snap_objects_to_grid(&ids, 8.0) {
                        Ok(changed) => {
                            if changed > 0 { self.dirty = true; self.spatial_index_dirty = true; }
                            self.status = format!("Snapped {changed} objects to the 8 px grid");
                        }
                        Err(error) => self.status = error.to_string(),
                    }
                }
                let can_align = self.selected_objects.len() >= 2;
                if ui.add_enabled(can_align, egui::Button::new("Align left")).clicked() {
                    self.checkpoint();
                    let ids = self.selected_objects.clone();
                    match self.presentation.slides[self.presentation.active_slide].align_objects(&ids, ObjectAlignment::Left) {
                        Ok(()) => { self.dirty = true; self.spatial_index_dirty = true; }, Err(error) => self.status = error.to_string(),
                    }
                }
                if ui.add_enabled(can_align, egui::Button::new("Center")).clicked() {
                    self.checkpoint();
                    let ids = self.selected_objects.clone();
                    match self.presentation.slides[self.presentation.active_slide].align_objects(&ids, ObjectAlignment::HorizontalCenter) {
                        Ok(()) => { self.dirty = true; self.spatial_index_dirty = true; }, Err(error) => self.status = error.to_string(),
                    }
                }
                if ui.add_enabled(can_align, egui::Button::new("Align right")).clicked() {
                    self.checkpoint();
                    let ids = self.selected_objects.clone();
                    match self.presentation.slides[self.presentation.active_slide].align_objects(&ids, ObjectAlignment::Right) {
                        Ok(()) => { self.dirty = true; self.spatial_index_dirty = true; }, Err(error) => self.status = error.to_string(),
                    }
                }
                if ui.add_enabled(can_align, egui::Button::new("Align top")).clicked() {
                    self.checkpoint(); let ids=self.selected_objects.clone();
                    match self.presentation.slides[self.presentation.active_slide].align_objects(&ids,ObjectAlignment::Top) {
                        Ok(())=>self.dirty=true,Err(error)=>self.status=error.to_string(),
                    }
                }
                if ui.add_enabled(can_align, egui::Button::new("Align middle")).clicked() {
                    self.checkpoint(); let ids=self.selected_objects.clone();
                    match self.presentation.slides[self.presentation.active_slide].align_objects(&ids,ObjectAlignment::VerticalCenter) {
                        Ok(())=>self.dirty=true,Err(error)=>self.status=error.to_string(),
                    }
                }
                if ui.add_enabled(can_align, egui::Button::new("Align bottom")).clicked() {
                    self.checkpoint(); let ids=self.selected_objects.clone();
                    match self.presentation.slides[self.presentation.active_slide].align_objects(&ids,ObjectAlignment::Bottom) {
                        Ok(())=>self.dirty=true,Err(error)=>self.status=error.to_string(),
                    }
                }
                if ui.add_enabled(self.selected_objects.len() >= 3, egui::Button::new("Distribute")).clicked() {
                    self.checkpoint();
                    let ids = self.selected_objects.clone();
                    match self.presentation.slides[self.presentation.active_slide].distribute_objects(&ids, true) {
                        Ok(()) => { self.dirty = true; self.spatial_index_dirty = true; }, Err(error) => self.status = error.to_string(),
                    }
                }
                if ui.add_enabled(self.selected_objects.len() >= 3, egui::Button::new("Distribute vertically")).clicked() {
                    self.checkpoint(); let ids=self.selected_objects.clone();
                    match self.presentation.slides[self.presentation.active_slide].distribute_objects(&ids,false) {
                        Ok(())=>self.dirty=true,Err(error)=>self.status=error.to_string(),
                    }
                }
                if ui.button("Duplicate object").clicked() {
                    if let Some(id) = self.selected_object {
                        self.checkpoint();
                        match self.presentation.slides[self.presentation.active_slide].duplicate_object(id) {
                            Ok(new_id) => { self.selected_object = Some(new_id); self.selected_objects = vec![new_id]; self.dirty = true; self.spatial_index_dirty = true; }
                            Err(error) => self.status = error.to_string(),
                        }
                    }
                }
                if ui.button("Delete object").clicked() {
                    if let Some(id) = self.selected_object.take() {
                        self.checkpoint();
                        self.presentation.slides[self.presentation.active_slide].remove_object(id);
                        self.selected_objects.retain(|selected| *selected != id);
                        self.selected_object = self.selected_objects.last().copied();
                        self.dirty = true; self.spatial_index_dirty = true;
                    }
                }
            });
        });

        egui::SidePanel::left("slide_thumbnails").default_width(170.0).resizable(true).show(ctx, |ui| {
            ui.heading("Slides");
            ui.separator();
            egui::ScrollArea::vertical().auto_shrink([false, false]).show_rows(
                ui,
                28.0,
                self.presentation.slides.len(),
                |ui, visible_rows| {
                    for index in visible_rows {
                        let slide = &self.presentation.slides[index];
                        let selected = self.presentation.active_slide == index;
                        if ui.selectable_label(selected, format!("{:02}  {}", index + 1, slide.title)).clicked() {
                            self.presentation.active_slide = index;
                            self.spatial_index_dirty = true;
                            self.selected_object = None;
                        }
                    }
                },
            );
        });

        if let Some(selected_id) = self.selected_object {
            let slide_index = self.presentation.active_slide;
            let slide_id = self.presentation.slides[slide_index].id;
            let baseline_matches = self.inspector_baseline.as_ref()
                .is_some_and(|(saved_slide, saved_object, _)| *saved_slide == slide_id && *saved_object == selected_id);
            if !baseline_matches {
                self.inspector_baseline = self.presentation.slides[slide_index].objects.iter()
                    .find(|object| object.id == selected_id)
                    .cloned()
                    .map(|object| (slide_id, selected_id, object));
            }
            let mut property_changed = false;
            egui::SidePanel::right("object_properties").default_width(250.0).resizable(true).show(ctx, |ui| {
                ui.heading("Object properties");
                if let Some(object) = self.presentation.slides[slide_index].objects.iter_mut().find(|object| object.id == selected_id) {
                    let mut changed = false;
                    ui.label(format!("Object #{}", object.id));
                    ui.separator();
                    ui.label("Position and size");
                    ui.horizontal(|ui| {
                        changed |= ui.add(egui::DragValue::new(&mut object.bounds.x).range(0.0..=3840.0).speed(1.0).prefix("X ")).changed();
                        changed |= ui.add(egui::DragValue::new(&mut object.bounds.y).range(0.0..=2160.0).speed(1.0).prefix("Y ")).changed();
                    });
                    ui.horizontal(|ui| {
                        changed |= ui.add(egui::DragValue::new(&mut object.bounds.width).range(1.0..=3840.0).speed(1.0).prefix("W ")).changed();
                        changed |= ui.add(egui::DragValue::new(&mut object.bounds.height).range(1.0..=2160.0).speed(1.0).prefix("H ")).changed();
                    });
                    ui.separator();
                    match &mut object.object {
                        SlideObject::TextBox { text, font_size, bold, italic } => {
                            ui.label("Text");
                            let text_changed = ui.text_edit_multiline(text).changed();
                            if text.len() > MAX_OBJECT_TEXT_BYTES {
                                truncate_to_byte_limit(text, MAX_OBJECT_TEXT_BYTES);
                                self.status = "Text object reached the 1 MiB safety limit".into();
                            }
                            changed |= text_changed;
                            ui.horizontal(|ui| {
                                ui.label("Font size");
                                changed |= ui.add(egui::Slider::new(font_size, 8.0..=120.0)).changed();
                            });
                            changed |= ui.checkbox(bold, "Bold").changed();
                            changed |= ui.checkbox(italic, "Italic").changed();
                        }
                        SlideObject::Rectangle { fill, outline, outline_width }
                        | SlideObject::Ellipse { fill, outline, outline_width } => {
                            ui.label("Fill colour");
                            changed |= ui.text_edit_singleline(fill).changed();
                            ui.label("Outline colour");
                            changed |= ui.text_edit_singleline(outline).changed();
                            ui.label("Outline width");
                            changed |= ui.add(egui::Slider::new(outline_width, 0.0..=20.0)).changed();
                        }
                        SlideObject::Image { source, alt_text } => {
                            ui.label("Image source");
                            changed |= ui.text_edit_singleline(source).changed();
                            if source.len() > 16_384 {
                                truncate_to_byte_limit(source, 16_384);
                                self.status = "Image source reached the 16 KiB safety limit".into();
                            }
                            ui.label("Alternative text");
                            changed |= ui.text_edit_singleline(alt_text).changed();
                            if alt_text.len() > 4_096 {
                                truncate_to_byte_limit(alt_text, 4_096);
                                self.status = "Alternative text reached the 4 KiB safety limit".into();
                            }
                        }
                    }
                    property_changed = changed;
                } else {
                    ui.label("Select an object on the slide to edit its properties.");
                }
            });
            if property_changed {
                if let Some((baseline_slide, baseline_object, before)) = self.inspector_baseline.take() {
                    if baseline_slide == slide_id && baseline_object == selected_id {
                        if self.presentation.text_bytes() > crate::presentation::MAX_TOTAL_PRESENTATION_TEXT_BYTES
                            || self.presentation.slides[slide_index].text_bytes() > crate::presentation::MAX_SLIDE_TEXT_BYTES {
                            if let Some(object) = self.presentation.slides[slide_index].objects.iter_mut()
                                .find(|object| object.id == selected_id) {
                                *object = before.clone();
                            }
                            self.inspector_baseline = Some((slide_id, selected_id, before));
                            self.status = "Presentation reached the 16 MiB text budget; the last edit was reverted".into();
                        } else if let Some(after) = self.presentation.slides[slide_index].objects.iter()
                            .find(|object| object.id == selected_id).cloned() {
                            self.push_history(HistoryEntry::Object {
                                slide_id,
                                object_id: selected_id,
                                before,
                                after: after.clone(),
                            });
                            self.inspector_baseline = Some((slide_id, selected_id, after));
                            self.dirty = true; self.spatial_index_dirty = true;
                        }
                    }
                }
            }
        } else {
            self.inspector_baseline = None;
        }

        let metadata_slide_index = self.presentation.active_slide;
        let metadata_slide_id = self.presentation.slides[metadata_slide_index].id;
        let baseline_matches = self.metadata_baseline.as_ref()
            .is_some_and(|(saved_slide, _, _)| *saved_slide == metadata_slide_id);
        if !baseline_matches {
            self.metadata_baseline = Some((
                metadata_slide_id,
                SlideMetadata::from_slide(&self.presentation.slides[metadata_slide_index]),
                self.presentation.page_size,
            ));
        }
        let mut metadata_changed = false;
        egui::TopBottomPanel::bottom("slide_metadata").resizable(true).default_height(155.0).show(ctx, |ui| {
            let slide = &mut self.presentation.slides[metadata_slide_index];
            let page_size = &mut self.presentation.page_size;
            let mut changed = false;
            ui.horizontal(|ui| {
                ui.label("Slide title");
                changed |= ui.text_edit_singleline(&mut slide.title).changed();
            if slide.title.len() > 4_096 {
                truncate_to_byte_limit(&mut slide.title, 4_096);
                self.status = "Slide title reached the 4 KiB safety limit".into();
            }
                ui.separator();
                ui.label("Background");
                changed |= ui.add_sized([100.0, 24.0], egui::TextEdit::singleline(&mut slide.background).hint_text("#FFFFFF")).changed();
            });
            ui.horizontal(|ui| {
                ui.label("Slide size");
                changed |= ui.add(egui::Slider::new(&mut page_size.width, 640.0..=3840.0).text("Width")).changed();
                changed |= ui.add(egui::Slider::new(&mut page_size.height, 360.0..=2160.0).text("Height")).changed();
            });
            ui.label("Speaker notes");
            changed |= ui.add(egui::TextEdit::multiline(&mut slide.notes).desired_rows(3).hint_text("Notes for the presenter…")).changed();
            if slide.notes.len() > MAX_OBJECT_TEXT_BYTES {
                truncate_to_byte_limit(&mut slide.notes, MAX_OBJECT_TEXT_BYTES);
                self.status = "Speaker notes reached the 1 MiB safety limit".into();
            }
            metadata_changed = changed;
        });
        if metadata_changed {
            if let Some((baseline_slide, before, before_size)) = self.metadata_baseline.take() {
                if baseline_slide == metadata_slide_id {
                    let after = SlideMetadata::from_slide(&self.presentation.slides[metadata_slide_index]);
                    let after_size = self.presentation.page_size;
                    if self.presentation.text_bytes() > crate::presentation::MAX_TOTAL_PRESENTATION_TEXT_BYTES
                        || self.presentation.slides[metadata_slide_index].text_bytes() > crate::presentation::MAX_SLIDE_TEXT_BYTES {
                        before.apply(&mut self.presentation.slides[metadata_slide_index]);
                        self.presentation.page_size = before_size;
                        self.metadata_baseline = Some((metadata_slide_id, before, before_size));
                        self.status = "Presentation reached the 16 MiB text budget; the last edit was reverted".into();
                    } else {
                        self.push_history(HistoryEntry::Metadata {
                            slide_id: metadata_slide_id,
                            before,
                            after: after.clone(),
                            before_size,
                            after_size,
                        });
                        self.metadata_baseline = Some((metadata_slide_id, after, after_size));
                        self.dirty = true; self.spatial_index_dirty = true;
                    }
                }
            }
        }


        if self.export_open {
            let mut open = self.export_open;
            let mut recalculate = false;
            egui::Window::new("Export preflight")
                .open(&mut open)
                .default_width(360.0)
                .show(ctx, |ui| {
                    ui.label("Review export settings and resource estimates before rendering.");
                    egui::ComboBox::from_id_salt("slides_export_format")
                        .selected_text(format!("{:?}", self.export_profile.format))
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.export_profile.format, crate::export_profiles::ExportFormat::Png, "PNG");
                            ui.selectable_value(&mut self.export_profile.format, crate::export_profiles::ExportFormat::Jpeg, "JPEG");
                            ui.selectable_value(&mut self.export_profile.format, crate::export_profiles::ExportFormat::Svg, "SVG");
                            ui.selectable_value(&mut self.export_profile.format, crate::export_profiles::ExportFormat::Pdf, "PDF");
                            ui.selectable_value(&mut self.export_profile.format, crate::export_profiles::ExportFormat::WebPresentation, "Web presentation");
                        });
                    egui::ComboBox::from_id_salt("slides_export_quality")
                        .selected_text(format!("{:?}", self.export_profile.quality))
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.export_profile.quality, crate::export_profiles::ExportQuality::Draft, "Draft");
                            ui.selectable_value(&mut self.export_profile.quality, crate::export_profiles::ExportQuality::Standard, "Standard");
                            ui.selectable_value(&mut self.export_profile.quality, crate::export_profiles::ExportQuality::High, "High");
                            ui.selectable_value(&mut self.export_profile.quality, crate::export_profiles::ExportQuality::Print, "Print");
                        });
                    ui.add(egui::Slider::new(&mut self.export_profile.scale, 0.5..=4.0).text("Scale"));
                    ui.checkbox(&mut self.export_profile.transparent_background, "Transparent background");
                    ui.checkbox(&mut self.export_profile.include_notes, "Include speaker notes (PDF/web only)");
                    egui::ComboBox::from_id_salt("slides_export_range")
                        .selected_text(match self.export_profile.range {
                            crate::export_profiles::PageRange::All => "All slides",
                            crate::export_profiles::PageRange::Current => "Current slide",
                            crate::export_profiles::PageRange::Selection { .. } => "Slide range",
                        })
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.export_profile.range, crate::export_profiles::PageRange::All, "All slides");
                            ui.selectable_value(&mut self.export_profile.range, crate::export_profiles::PageRange::Current, "Current slide");
                        });
                    if ui.button("Recalculate estimate").clicked() { recalculate = true; }
                    if let Some(error) = &self.export_error {
                        ui.colored_label(egui::Color32::from_rgb(190, 65, 65), error);
                    }
                    if let Some(plan) = &self.export_plan {
                        ui.separator();
                        ui.label(format!("Slides: {}", plan.pages.len()));
                        ui.label(format!("Output: {} × {} px per slide", plan.pages.first().map(|p|p.width).unwrap_or(0), plan.pages.first().map(|p|p.height).unwrap_or(0)));
                        ui.label(format!("Pixel budget: {}", plan.estimated_pixels));
                        ui.label(format!("Estimated uncompressed size: {:.1} MiB", plan.estimated_bytes as f64 / (1024.0 * 1024.0)));
                        for warning in &plan.warnings { ui.label(warning); }
                        ui.small("Preflight only — a file renderer/export action is not yet connected.");
                    }
                });
            self.export_open = open;
            if recalculate { self.refresh_export_plan(); }
        }

        if self.accessibility_open {
            let mut open = self.accessibility_open;
            egui::Window::new("Slide accessibility")
                .open(&mut open)
                .default_width(560.0)
                .resizable(true)
                .show(ctx, |ui| {
                    ui.label(format!("{} issue(s) on the current slide", self.accessibility_issues.len()));
                    ui.separator();
                    if self.accessibility_issues.is_empty() {
                        ui.label("No issues found by the current accessibility checks.");
                    } else {
                        egui::ScrollArea::vertical().max_height(380.0).show(ui, |ui| {
                            for issue in &self.accessibility_issues {
                                ui.horizontal(|ui| {
                                    ui.label(egui::RichText::new(format!("{:?}", issue.severity)).strong());
                                    ui.label(format!("Object {} · {:?}", issue.item_id, issue.kind));
                                });
                                ui.label(&issue.message);
                                ui.label(egui::RichText::new(&issue.recommendation).weak().small());
                                ui.separator();
                            }
                        });
                    }
                    if ui.button("Re-run audit").clicked() {
                        self.accessibility_issues = self.presentation.slides.get(self.presentation.active_slide)
                            .and_then(|slide| crate::accessibility_audit::audit_slide(slide).ok())
                            .unwrap_or_default();
                    }
                });
            self.accessibility_open = open;
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            let available = ui.available_size();
            let scale = (available.x / self.presentation.page_size.width)
                .min(available.y / self.presentation.page_size.height).max(0.1);
            let canvas_size = egui::vec2(self.presentation.page_size.width * scale, self.presentation.page_size.height * scale);
            ui.vertical_centered(|ui| {
                let (canvas, _) = ui.allocate_exact_size(canvas_size, egui::Sense::hover());
                let painter = ui.painter_at(canvas);
                painter.rect_filled(canvas, egui::CornerRadius::same(2), parse_color(&self.presentation.slides[self.presentation.active_slide].background));
                painter.rect_stroke(canvas, egui::CornerRadius::same(2), egui::Stroke::new(1.0, egui::Color32::from_gray(190)), egui::StrokeKind::Inside);

                let slide_index = self.presentation.active_slide;
                let slide = &self.presentation.slides[slide_index];
                let visible_clip = ui.clip_rect().intersect(canvas);
                let query_bounds = Rect {
                    x: ((visible_clip.min.x - canvas.min.x) / scale).max(0.0),
                    y: ((visible_clip.min.y - canvas.min.y) / scale).max(0.0),
                    width: visible_clip.width() / scale,
                    height: visible_clip.height() / scale,
                };
                let visible_objects = self.spatial_index.query(slide, query_bounds);
                let mut moves = Vec::new();
                for object_index in visible_objects {
                    let object = &slide.objects[object_index];
                    let bounds = object.bounds;
                    let rect = egui::Rect::from_min_size(
                        canvas.min + egui::vec2(bounds.x * scale, bounds.y * scale),
                        egui::vec2(bounds.width * scale, bounds.height * scale),
                    );
                    let id = egui::Id::new(("slide_object", slide.id, object.id));
                    // Objects fully outside the slide canvas are not interactive
                    // or painted. The semantic object remains in the model and can
                    // be moved back onto the slide through the inspector.
                    if !rect.intersects(canvas) || !rect.intersects(ui.clip_rect()) {
                        continue;
                    }
                    let response = ui.interact(rect, id, egui::Sense::click_and_drag());
                    if response.clicked() {
                        let extend = ui.input(|input| input.modifiers.command || input.modifiers.shift);
                        if extend {
                            if self.selected_objects.contains(&object.id) {
                                self.selected_objects.retain(|id| *id != object.id);
                            } else { self.selected_objects.push(object.id); }
                        } else { self.selected_objects = vec![object.id]; }
                        self.selected_object = self.selected_objects.last().copied();
                    }
                    if response.drag_started() {
                        self.checkpoint();
                    }
                    if response.dragged() {
                        moves.push((object.id, Rect {
                            x: (bounds.x + response.drag_delta().x / scale).max(0.0),
                            y: (bounds.y + response.drag_delta().y / scale).max(0.0),
                            width: bounds.width, height: bounds.height,
                        }));
                    }
                    match &object.object {
                        SlideObject::TextBox { text, font_size, bold, italic } => {
                            let font = egui::FontId::new(font_size * scale, egui::FontFamily::Proportional);
                            painter.text(rect.left_top(), egui::Align2::LEFT_TOP, text, font, egui::Color32::from_rgb(25, 25, 35));
                            let _ = (bold, italic);
                        }
                        SlideObject::Rectangle { fill, outline, outline_width } => {
                            painter.rect_filled(rect, egui::CornerRadius::same(0), parse_color(fill));
                            painter.rect_stroke(rect, egui::CornerRadius::same(0), egui::Stroke::new(outline_width * scale, parse_color(outline)), egui::StrokeKind::Inside);
                        }
                        SlideObject::Ellipse { fill, outline, outline_width } => {
                            painter.circle_filled(rect.center(), rect.width().min(rect.height()) / 2.0, parse_color(fill));
                            painter.circle_stroke(rect.center(), rect.width().min(rect.height()) / 2.0, egui::Stroke::new(outline_width * scale, parse_color(outline)));
                        }
                        SlideObject::Image { alt_text, .. } => {
                            painter.text(rect.center(), egui::Align2::CENTER_CENTER, alt_text, egui::FontId::proportional(16.0), egui::Color32::DARK_GRAY);
                        }
                    }
                    if self.selected_objects.contains(&object.id) || self.selected_object == Some(object.id) {
                        painter.rect_stroke(rect.expand(2.0), egui::CornerRadius::same(0), egui::Stroke::new(2.0, accent), egui::StrokeKind::Inside);
                    }
                }
                for (id, bounds) in moves {
                    if let Err(error) = self.presentation.slides[slide_index].move_object(id, bounds) {
                        self.status = error.to_string();
                    } else { self.dirty = true; self.spatial_index_dirty = true; }
                }
            });
        });

        let wants_keyboard_input = ctx.wants_keyboard_input();
        let (save_as_shortcut, save_shortcut, open_shortcut, new_shortcut, undo_shortcut, redo_shortcut) = ctx.input(|input| (
            input.modifiers.command && input.modifiers.shift && input.key_pressed(egui::Key::S),
            input.modifiers.command && !input.modifiers.shift && input.key_pressed(egui::Key::S),
            input.modifiers.command && input.key_pressed(egui::Key::O),
            input.modifiers.command && input.key_pressed(egui::Key::N),
            !wants_keyboard_input && input.modifiers.command && input.key_pressed(egui::Key::Z),
            !wants_keyboard_input && input.modifiers.command && (input.key_pressed(egui::Key::Y) || (input.modifiers.shift && input.key_pressed(egui::Key::Z))),
        ));
        if save_as_shortcut { self.save(true); }
        else if save_shortcut { self.save(false); }
        if open_shortcut { self.open(); }
        if new_shortcut {
            if self.dirty {
                self.status = "Save the current presentation before creating a new one".into();
            } else {
                self.presentation = Presentation::default();
                self.spatial_index_dirty = true;
                self.current_path = None;
                self.selected_object = None;
                self.selected_objects.clear();
                self.undo.clear();
                self.redo.clear();
                self.inspector_baseline = None;
                self.metadata_baseline = None;
                self.dirty = false;
                self.autosave.mark_clean();
                self.autosave_seen_dirty = false;
                self.last_recovery_fingerprint = None;
                let _ = self.recovery.remove_document("slides-active");
                self.status = "New presentation".into();
            }
        }
        if undo_shortcut { self.undo_edit(); }
        if redo_shortcut { self.redo_edit(); }

        let now_ms = (ctx.input(|input| input.time).max(0.0) * 1000.0) as u64;
        self.process_autosave(now_ms);

        egui::TopBottomPanel::bottom("slides_status").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(&self.status);
                ui.separator();
                ui.label(if self.dirty { "Unsaved changes" } else { "All changes saved" });
                ui.separator();
                ui.label(if self.settings.autosave_enabled { "Autosave on" } else { "Autosave off" });
                ui.separator();
                ui.label("Offline · Local file");
                ui.separator();
                ui.label(format!("Model ~{} KiB", self.presentation.estimated_heap_bytes() / 1024));
                ui.separator();
                ui.label(format!("Undo {} / 50", self.undo.len()));
            });
        });
    }
}


fn truncate_to_byte_limit(value: &mut String, limit: usize) {
    if value.len() <= limit { return; }
    let mut boundary = limit;
    while !value.is_char_boundary(boundary) { boundary -= 1; }
    value.truncate(boundary);
}

fn parse_color(value: &str) -> egui::Color32 {
    let hex = value.trim_start_matches('#');
    if hex.len() == 6 {
        if let Ok(rgb) = u32::from_str_radix(hex, 16) {
            return egui::Color32::from_rgb((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8);
        }
    }
    egui::Color32::LIGHT_GRAY
}

pub fn launch() -> eframe::Result<()> {
    let report = office_ui::runtime::StartupReport::initialize("StrudelSlides")
        .unwrap_or_else(|error| panic!("[StrudelSlides] startup failed: {error}"));
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1280.0, 820.0]).with_min_inner_size([900.0, 600.0]),
        ..Default::default()
    };
    eframe::run_native("StrudelSlides", options, Box::new(move |context| {
        office_ui::apply_theme_mode(&context.egui_ctx, report.settings.theme);
        office_ui::apply_theme(&context.egui_ctx, office_ui::AppKind::Slides);
        Ok(Box::new(SlidesApp::new(report)))
    }))
}

#[cfg(test)]
mod history_tests {
    use super::*;
    use crate::presentation::SlideObject;

    #[test]
    fn object_delta_undo_and_redo_restore_only_the_target_object() {
        let mut presentation = Presentation::default();
        let slide_id = presentation.slides[0].id;
        let object_id = presentation.slides[0].add_object(
            Rect { x: 10.0, y: 20.0, width: 100.0, height: 50.0 },
            SlideObject::TextBox { text: "Before".into(), font_size: 20.0, bold: false, italic: false },
        ).unwrap();
        let before = presentation.slides[0].objects[0].clone();
        presentation.slides[0].move_object(object_id, Rect { x: 90.0, y: 80.0, width: 100.0, height: 50.0 }).unwrap();
        let after = presentation.slides[0].objects[0].clone();
        let mut entry = HistoryEntry::Object { slide_id, object_id, before: before.clone(), after: after.clone() };

        entry.apply(&mut presentation, true);
        assert_eq!(presentation.slides[0].objects[0], before);
        entry.apply(&mut presentation, false);
        assert_eq!(presentation.slides[0].objects[0], after);
    }

    #[test]
    fn metadata_delta_restores_slide_fields_and_page_size() {
        let mut presentation = Presentation::default();
        let slide_id = presentation.slides[0].id;
        let before = SlideMetadata::from_slide(&presentation.slides[0]);
        let before_size = presentation.page_size;
        presentation.slides[0].title = "Updated".into();
        presentation.slides[0].notes = "New speaker notes".into();
        presentation.page_size = Size { width: 1920.0, height: 1080.0 };
        let after = SlideMetadata::from_slide(&presentation.slides[0]);
        let after_size = presentation.page_size;
        let mut entry = HistoryEntry::Metadata { slide_id, before: before.clone(), after: after.clone(), before_size, after_size };

        entry.apply(&mut presentation, true);
        assert_eq!(presentation.slides[0].title, "Slide 1");
        assert_eq!(presentation.slides[0].notes, "");
        assert_eq!(presentation.page_size, before_size);
        entry.apply(&mut presentation, false);
        assert_eq!(presentation.slides[0].title, "Updated");
        assert_eq!(presentation.slides[0].notes, "New speaker notes");
        assert_eq!(presentation.page_size, after_size);
    }

    #[test]
    fn snapshot_history_swaps_state_for_undo_and_redo() {
        let mut presentation = Presentation::default();
        let mut entry = HistoryEntry::Snapshot(presentation.clone());
        presentation.title = "Changed".into();
        entry.apply(&mut presentation, true);
        assert_eq!(presentation.title, "Untitled presentation");
        entry.apply(&mut presentation, false);
        assert_eq!(presentation.title, "Changed");
    }

    #[test]
    fn object_delta_retains_less_than_a_full_presentation_snapshot() {
        let mut presentation = Presentation::default();
        presentation.slides[0].add_object(
            Rect { x: 0.0, y: 0.0, width: 80.0, height: 40.0 },
            SlideObject::TextBox { text: "Delta".into(), font_size: 18.0, bold: false, italic: false },
        ).unwrap();
        let object = presentation.slides[0].objects[0].clone();
        for index in 0..20 {
            let slide_index = presentation.add_slide().unwrap();
            presentation.slides[slide_index].title = format!("Slide {index}");
            for _ in 0..20 {
                presentation.slides[slide_index].add_object(
                    Rect { x: 10.0, y: 10.0, width: 80.0, height: 40.0 },
                    SlideObject::TextBox { text: "A reasonably sized text object".repeat(4), font_size: 18.0, bold: false, italic: false },
                ).unwrap();
            }
        }
        let delta_bytes = object_history_bytes(&object).saturating_mul(2);
        assert!(delta_bytes < presentation.estimated_heap_bytes());
    }
}


#[cfg(test)]
mod autosave_recovery_tests {
    use super::*;

    #[test]
    fn slide_recovery_round_trip_preserves_the_editable_presentation() {
        let directory = tempfile::tempdir().unwrap();
        let store = office_ui::recovery::RecoveryStore::new(
            directory.path(),
            office_ui::recovery::RecoveryPolicy::default(),
        ).unwrap();
        let mut presentation = Presentation::default();
        presentation.title = "Crash recovery".into();
        presentation.slides[0].add_object(
            Rect { x: 24.0, y: 32.0, width: 240.0, height: 80.0 },
            SlideObject::TextBox {
                text: "Recovered text".into(),
                font_size: 24.0,
                bold: true,
                italic: false,
            },
        ).unwrap();

        store.write("slides-active", &presentation).unwrap();
        let (_, restored) = store.load_latest::<Presentation>(Some("slides-active")).unwrap();
        assert_eq!(restored, presentation);
    }
}
