pub mod autosave;
pub mod cache;
pub mod commands;
pub mod files;
pub mod memory;
pub mod performance;
pub mod resource_governor;
pub mod diagnostics;
pub mod recent;
pub mod runtime;
pub mod task_queue;
pub mod workspace;
pub mod design_system;
pub mod file_types;
pub mod document_session;
pub mod recovery;

use eframe::egui;
use std::path::PathBuf;
use crate::runtime::{AppPaths, AppSettings, Language, StartupReport, ThemeMode};
use crate::recent::RecentFiles;


/// Returns true when the native window is not in the foreground.
///
/// The document model remains resident so restoring the window is immediate,
/// but app update logic (render preparation, deferred statistics, autosave
/// timers and future background jobs) must stop for this frame. egui/eframe
/// already skips painting minimized viewports; this also stops our app logic.
pub fn should_suspend_background_work(context: &egui::Context) -> bool {
    context.input(|input| {
        let viewport = input.viewport();
        viewport.minimized == Some(true) || viewport.occluded == Some(true)
            || viewport.focused == Some(false)
    })
}

pub fn apply_theme_mode(context: &egui::Context, mode: ThemeMode) {
    let visuals = match mode {
        ThemeMode::System => egui::Visuals::default(),
        ThemeMode::Light => egui::Visuals::light(),
        ThemeMode::Dark => egui::Visuals::dark(),
    };
    context.set_visuals(visuals);
}

/// Applies the suite-wide interaction theme while keeping each product's logo
/// color as its restrained accent rather than tinting the whole interface.
pub fn apply_theme(context: &egui::Context, kind: AppKind) {
    let accent = kind.accent_color();
    let mut style = (*context.style()).clone();
    let dark = style.visuals.dark_mode;
    let visuals = &mut style.visuals;

    // Keep the suite visually coherent: the product identity is expressed
    // through restrained Strudel orange accents, not three unrelated themes.
    visuals.panel_fill = if dark {
        egui::Color32::from_rgb(25, 26, 30)
    } else {
        egui::Color32::from_rgb(247, 248, 250)
    };
    visuals.window_fill = if dark {
        egui::Color32::from_rgb(31, 32, 37)
    } else {
        egui::Color32::from_rgb(255, 255, 255)
    };
    visuals.extreme_bg_color = if dark {
        egui::Color32::from_rgb(17, 18, 21)
    } else {
        egui::Color32::from_rgb(255, 255, 255)
    };
    visuals.faint_bg_color = if dark {
        egui::Color32::from_rgb(39, 40, 45)
    } else {
        egui::Color32::from_rgb(241, 243, 246)
    };
    visuals.code_bg_color = if dark {
        egui::Color32::from_rgb(20, 21, 25)
    } else {
        egui::Color32::from_rgb(238, 240, 243)
    };
    let border = if dark {
        egui::Color32::from_rgb(61, 63, 69)
    } else {
        egui::Color32::from_rgb(222, 225, 230)
    };
    visuals.widgets.noninteractive.bg_fill = visuals.panel_fill;
    visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0, border);
    visuals.widgets.inactive.bg_fill = if dark {
        egui::Color32::from_rgb(43, 45, 51)
    } else {
        egui::Color32::from_rgb(255, 255, 255)
    };
    visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, border);
    visuals.selection.bg_fill = accent.gamma_multiply(0.20);
    visuals.selection.stroke = egui::Stroke::new(1.0, accent);
    visuals.widgets.hovered.bg_fill = accent.gamma_multiply(if dark { 0.19 } else { 0.10 });
    visuals.widgets.hovered.fg_stroke = egui::Stroke::new(1.0, accent);
    visuals.widgets.active.bg_fill = accent.gamma_multiply(0.24);
    visuals.widgets.active.fg_stroke = egui::Stroke::new(1.0, accent);
    visuals.widgets.open.bg_fill = accent.gamma_multiply(0.14);
    visuals.hyperlink_color = accent;

    // Slightly roomier controls and consistent rhythm make the dense ribbon
    // feel closer to a desktop productivity suite without oversized chrome.
    style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    style.spacing.button_padding = egui::vec2(10.0, 6.0);
    style.spacing.interact_size.y = 30.0;
    context.set_style(style);
}

#[derive(Clone, Copy)]
/// Builds a small, crisp product icon without shipping three copies of a
/// raster asset. The silhouettes remain recognizable at Windows taskbar sizes.
fn product_icon(kind: AppKind) -> egui::IconData {
    const SIZE: usize = 64;
    let mut rgba = vec![0_u8; SIZE * SIZE * 4];
    let orange = [238_u8, 105, 35, 255];
    let white = [255_u8, 255, 255, 255];
    let mut paint = |x: usize, y: usize, color: [u8; 4]| {
        let offset = (y * SIZE + x) * 4;
        rgba[offset..offset + 4].copy_from_slice(&color);
    };
    // Rounded orange tile, with a transparent outside corner.
    for y in 0..SIZE {
        for x in 0..SIZE {
            let dx = if x < 12 { 12.0 - x as f32 } else if x >= 52 { x as f32 - 51.0 } else { 0.0 };
            let dy = if y < 12 { 12.0 - y as f32 } else if y >= 52 { y as f32 - 51.0 } else { 0.0 };
            if dx * dx + dy * dy <= 144.0 || (dx == 0.0 || dy == 0.0) {
                paint(x, y, orange);
            }
        }
    }
    // Draw the three product-specific white glyphs using bounded line strokes.
    let mut line = |x0: f32, y0: f32, x1: f32, y1: f32, width: f32| {
        let min_x = (x0.min(x1) - width - 1.0).floor().max(0.0) as usize;
        let max_x = (x0.max(x1) + width + 1.0).ceil().min(63.0) as usize;
        let min_y = (y0.min(y1) - width - 1.0).floor().max(0.0) as usize;
        let max_y = (y0.max(y1) + width + 1.0).ceil().min(63.0) as usize;
        let vx = x1 - x0;
        let vy = y1 - y0;
        let length_sq = vx * vx + vy * vy;
        for y in min_y..=max_y {
            for x in min_x..=max_x {
                let px = x as f32 - x0;
                let py = y as f32 - y0;
                let t = if length_sq == 0.0 { 0.0 } else { ((px * vx + py * vy) / length_sq).clamp(0.0, 1.0) };
                let dx = x0 + t * vx - x as f32;
                let dy = y0 + t * vy - y as f32;
                if dx * dx + dy * dy <= width * width { paint(x, y, white); }
            }
        }
    };
    match kind {
        AppKind::Text => {
            line(21.0, 14.0, 43.0, 14.0, 2.8);
            line(21.0, 14.0, 21.0, 50.0, 2.8);
            line(43.0, 14.0, 43.0, 50.0, 2.8);
            line(21.0, 50.0, 43.0, 50.0, 2.8);
            line(27.0, 25.0, 38.0, 25.0, 2.0);
            line(27.0, 33.0, 38.0, 33.0, 2.0);
            line(27.0, 41.0, 35.0, 41.0, 2.0);
        }
        AppKind::Sheets => {
            line(16.0, 17.0, 48.0, 17.0, 2.8);
            line(16.0, 17.0, 16.0, 47.0, 2.8);
            line(48.0, 17.0, 48.0, 47.0, 2.8);
            line(16.0, 47.0, 48.0, 47.0, 2.8);
            line(16.0, 27.0, 48.0, 27.0, 2.0);
            line(16.0, 37.0, 48.0, 37.0, 2.0);
            line(27.0, 17.0, 27.0, 47.0, 2.0);
            line(38.0, 17.0, 38.0, 47.0, 2.0);
        }
        AppKind::Slides => {
            line(14.0, 16.0, 50.0, 16.0, 2.8);
            line(14.0, 16.0, 14.0, 42.0, 2.8);
            line(50.0, 16.0, 50.0, 42.0, 2.8);
            line(14.0, 42.0, 50.0, 42.0, 2.8);
            line(32.0, 42.0, 32.0, 50.0, 2.8);
            line(23.0, 50.0, 41.0, 50.0, 2.8);
            line(23.0, 29.0, 41.0, 29.0, 2.0);
        }
    }
    egui::IconData { rgba, width: SIZE as u32, height: SIZE as u32 }
}

pub enum AppKind {
    Text,
    Sheets,
    Slides,
}

impl AppKind {
    fn title(self) -> &'static str {
        match self {
            Self::Text => "StrudelText",
            Self::Sheets => "StrudelSheets",
            Self::Slides => "StrudelSlides",
        }
    }

    pub fn accent_color(self) -> egui::Color32 {
        // One recognizable StrudelOffice identity across all three products.
        let _ = self;
        egui::Color32::from_rgb(238, 105, 35)
    }

    fn tabs(self, locale: Locale) -> &'static [&'static str] {
        match (self, locale) {
            (Self::Text, Locale::English) => &[
                "File",
                "Home",
                "Insert",
                "Layout",
                "References",
                "Review",
                "View",
            ],
            (Self::Text, Locale::German) => &[
                "Datei",
                "Start",
                "Einfügen",
                "Layout",
                "Referenzen",
                "Überprüfen",
                "Ansicht",
            ],
            (Self::Text, Locale::Italian) => &[
                "File",
                "Home",
                "Inserisci",
                "Layout",
                "Riferimenti",
                "Revisione",
                "Visualizza",
            ],
            (Self::Sheets, Locale::English) => &[
                "File", "Home", "Insert", "Formulas", "Data", "Review", "View",
            ],
            (Self::Sheets, Locale::German) => &[
                "Datei",
                "Start",
                "Einfügen",
                "Formeln",
                "Daten",
                "Überprüfen",
                "Ansicht",
            ],
            (Self::Sheets, Locale::Italian) => &[
                "File",
                "Home",
                "Inserisci",
                "Formule",
                "Dati",
                "Revisione",
                "Visualizza",
            ],
            (Self::Slides, Locale::English) => &[
                "File",
                "Home",
                "Insert",
                "Design",
                "Transitions",
                "Animations",
                "Slide Show",
                "View",
            ],
            (Self::Slides, Locale::German) => &[
                "Datei",
                "Start",
                "Einfügen",
                "Entwurf",
                "Übergänge",
                "Animationen",
                "Bildschirmpräsentation",
                "Ansicht",
            ],
            (Self::Slides, Locale::Italian) => &[
                "File",
                "Home",
                "Inserisci",
                "Progettazione",
                "Transizioni",
                "Animazioni",
                "Presentazione",
                "Visualizza",
            ],
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Locale {
    English,
    German,
    Italian,
}

impl Locale {
    fn code(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::German => "de",
            Self::Italian => "it",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::English => "English",
            Self::German => "Deutsch",
            Self::Italian => "Italiano",
        }
    }
}

struct Copy {
    preview: &'static str,
    empty_title: &'static str,
    empty_hint: &'static str,
    local: &'static str,
    ready: &'static str,
}

impl Copy {
    fn for_locale(locale: Locale) -> Self {
        match locale {
            Locale::English => Self {
                preview: "Foundation preview · Editing features are not implemented yet",
                empty_title: "Your workspace",
                empty_hint: "The editing surface is being built. Your documents will stay on this device.",
                local: "Offline · Local-first",
                ready: "Foundation preview",
            },
            Locale::German => Self {
                preview: "Grundlagen-Vorschau · Bearbeitungsfunktionen sind noch nicht implementiert",
                empty_title: "Dein Arbeitsbereich",
                empty_hint: "Die Bearbeitungsfläche wird entwickelt. Deine Dokumente bleiben auf diesem Gerät.",
                local: "Offline · Lokal",
                ready: "Grundlagen-Vorschau",
            },
            Locale::Italian => Self {
                preview: "Anteprima iniziale · Le funzioni di modifica non sono ancora implementate",
                empty_title: "Il tuo spazio di lavoro",
                empty_hint: "L'area di modifica è in fase di sviluppo. I documenti resteranno su questo dispositivo.",
                local: "Offline · Locale",
                ready: "Anteprima iniziale",
            },
        }
    }
}

pub struct OfficeShell {
    kind: AppKind,
    locale: Locale,
    selected_tab: usize,
    settings: AppSettings,
    paths: AppPaths,
    recent: RecentFiles,
    show_settings: bool,
    startup_notices: Vec<String>,
}

impl OfficeShell {
    pub fn new(creation_context: &eframe::CreationContext<'_>, kind: AppKind, report: StartupReport) -> Self {
        // Apply the persisted light/dark mode first. `apply_theme` then layers
        // the suite palette on top while preserving the selected mode. Reversing
        // this order resets the custom palette to egui defaults at every launch.
        apply_theme_mode(&creation_context.egui_ctx, report.settings.theme);
        apply_theme(&creation_context.egui_ctx, kind);
        let locale = match report.settings.language {
            Language::English => Locale::English,
            Language::German => Locale::German,
            Language::Italian => Locale::Italian,
        };
        let recent_path = report.paths.data.join("recent.json");
        let (recent, recent_notice) = match RecentFiles::load(&recent_path) {
            Ok(history) => (history, None),
            Err(error) => (RecentFiles::default(), Some(format!("Recent files could not be loaded: {error}"))),
        };
        let mut startup_notices = report.notices;
        if let Some(notice) = recent_notice { startup_notices.push(notice); }
        Self {
            kind, locale, selected_tab: 1, settings: report.settings,
            paths: report.paths, recent, show_settings: false, startup_notices,
        }
    }
}

impl eframe::App for OfficeShell {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if should_suspend_background_work(ctx) {
            return;
        }
        let copy = Copy::for_locale(self.locale);
        let accent = self.kind.accent_color();
        let old_settings = self.settings.clone();
        let tabs = self.kind.tabs(self.locale);

        egui::TopBottomPanel::top("title_bar").show(ctx, |ui| {
            ui.horizontal_centered(|ui| {
                ui.label(egui::RichText::new(self.kind.title()).strong().size(17.0).color(accent));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    egui::ComboBox::from_id_salt("language")
                        .selected_text(self.locale.label())
                        .width(112.0)
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.locale, Locale::English, "English");
                            ui.selectable_value(&mut self.locale, Locale::German, "Deutsch");
                            ui.selectable_value(&mut self.locale, Locale::Italian, "Italiano");
                        });
                    if ui.button("⚙").on_hover_text("Settings").clicked() {
                        self.show_settings = !self.show_settings;
                    }
                    ui.label(egui::RichText::new(self.locale.code()).weak().small());
                });
            });
        });

        egui::TopBottomPanel::top("ribbon_tabs").show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                for (index, tab) in tabs.iter().enumerate() {
                    let selected = self.selected_tab == index;
                    let response = ui.selectable_label(selected, *tab);
                    if response.clicked() {
                        self.selected_tab = index;
                    }
                    if selected {
                        ui.painter().line_segment(
                            [response.rect.left_bottom(), response.rect.right_bottom()],
                            egui::Stroke::new(2.0_f32, accent),
                        );
                    }
                }
            });
            ui.separator();
            ui.add_space(5.0);
            ui.label(egui::RichText::new(copy.preview).weak().small());
            ui.add_space(5.0);
        });

        if self.show_settings {
            egui::Window::new("Settings").open(&mut self.show_settings).default_width(430.0).show(ctx, |ui| {
                ui.heading("Appearance");
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut self.settings.theme, ThemeMode::System, "System");
                    ui.selectable_value(&mut self.settings.theme, ThemeMode::Light, "Light");
                    ui.selectable_value(&mut self.settings.theme, ThemeMode::Dark, "Dark");
                });
                ui.separator();
                ui.heading("Startup");
                ui.checkbox(&mut self.settings.restore_last_session, "Restore last session");
                ui.checkbox(&mut self.settings.show_recent_files, "Show recent files");
                ui.checkbox(&mut self.settings.autosave_enabled, "Enable autosave");
                ui.add_enabled_ui(self.settings.autosave_enabled, |ui| {
                    ui.horizontal(|ui| {
                        ui.label("Autosave interval");
                        ui.add(egui::Slider::new(&mut self.settings.autosave_interval_seconds, 15..=600).suffix(" sec"));
                    });
                });
                ui.separator();
                ui.label(egui::RichText::new(format!("Configuration: {}", self.paths.config.display())).small().weak());
                ui.label(egui::RichText::new(format!("Data: {}", self.paths.data.display())).small().weak());
                for notice in &self.startup_notices {
                    ui.colored_label(egui::Color32::YELLOW, notice);
                }
            });
        }

        self.settings.language = match self.locale {
            Locale::English => Language::English,
            Locale::German => Language::German,
            Locale::Italian => Language::Italian,
        };
        if old_settings != self.settings {
            let _ = runtime::save_settings(&self.paths.settings_file, &self.settings);
            apply_theme_mode(ctx, self.settings.theme);
            apply_theme(ctx, self.kind);
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.centered_and_justified(|ui| {
                ui.vertical_centered(|ui| {
                    ui.label(egui::RichText::new(copy.empty_title).size(25.0).strong());
                    ui.add_space(10.0);
                    ui.label(egui::RichText::new(copy.empty_hint).weak());
                    ui.add_space(18.0);
                    ui.label(egui::RichText::new(self.kind.title()).color(accent).small());
                    if self.settings.show_recent_files {
                        ui.add_space(28.0);
                        ui.separator();
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("Recent files").strong());
                            if ui.small_button("Clear").clicked() {
                                self.recent.clear();
                                let _ = self.recent.save_atomic(&self.paths.data.join("recent.json"));
                            }
                        });
                        if self.recent.entries.is_empty() {
                            ui.label(egui::RichText::new("No recently opened files yet.").weak().small());
                        } else {
                            let mut remove_path: Option<PathBuf> = None;
                            for entry in &self.recent.entries {
                                ui.horizontal(|ui| {
                                    ui.label(entry.display_name());
                                    ui.label(egui::RichText::new(entry.path.display().to_string()).weak().small());
                                    if ui.small_button("×").clicked() { remove_path = Some(entry.path.clone()); }
                                });
                            }
                            if let Some(path) = remove_path {
                                self.recent.remove(&path);
                                let _ = self.recent.save_atomic(&self.paths.data.join("recent.json"));
                            }
                        }
                    }
                });
            });
        });

        egui::TopBottomPanel::bottom("status_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(copy.ready).small());
                ui.separator();
                ui.label(egui::RichText::new(copy.local).small().weak());
            });
        });
    }
}

pub fn launch(kind: AppKind) -> eframe::Result<()> {
    let title = kind.title();
    let report = runtime::StartupReport::initialize(title)
        .unwrap_or_else(|error| panic!("[{title}] could not initialize application storage: {error}"));
    for notice in &report.notices { eprintln!("[{title}] {notice}"); }
    eprintln!("[{title}] config: {}", report.paths.config.display());
    eprintln!("[{title}] data: {}", report.paths.data.display());
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_icon(std::sync::Arc::new(product_icon(kind)))
            .with_inner_size([1280.0, 820.0])
            .with_min_inner_size([900.0, 600.0]),
        ..Default::default()
    };

    eframe::run_native(
        title,
        options,
        Box::new(move |creation_context| Ok(Box::new(OfficeShell::new(creation_context, kind, report)))),
    )
}


#[cfg(test)]
mod resource_governor_matrix;
mod tests {
    use super::*;

    #[test]
    fn all_apps_share_the_strudel_office_orange_accent() {
        let expected = egui::Color32::from_rgb(238, 105, 35);
        assert_eq!(AppKind::Text.accent_color(), expected);
        assert_eq!(AppKind::Sheets.accent_color(), expected);
        assert_eq!(AppKind::Slides.accent_color(), expected);
    }
}

#[cfg(test)]
mod product_icon_tests {
    use super::{product_icon, AppKind};

    #[test]
    fn product_icons_are_valid_distinct_rgba_images() {
        let text = product_icon(AppKind::Text);
        let sheets = product_icon(AppKind::Sheets);
        let slides = product_icon(AppKind::Slides);
        for icon in [&text, &sheets, &slides] {
            assert_eq!((icon.width, icon.height), (64, 64));
            assert_eq!(icon.rgba.len(), 64 * 64 * 4);
            assert_eq!(icon.rgba[3], 0, "rounded corner must stay transparent");
        }
        assert_ne!(text.rgba, sheets.rgba);
        assert_ne!(sheets.rgba, slides.rgba);
        assert_ne!(text.rgba, slides.rgba);
    }
}
