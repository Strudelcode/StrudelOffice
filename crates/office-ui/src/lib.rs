pub mod files;
pub mod recent;
pub mod runtime;

use eframe::egui;


/// Applies the suite-wide interaction theme while keeping each product's logo
/// color as its restrained accent rather than tinting the whole interface.
pub fn apply_theme(context: &egui::Context, kind: AppKind) {
    let accent = kind.accent_color();
    let mut visuals = context.style().visuals.clone();
    visuals.selection.bg_fill = accent.gamma_multiply(0.22);
    visuals.selection.stroke = egui::Stroke::new(1.0, accent);
    visuals.widgets.hovered.bg_fill = accent.gamma_multiply(0.12);
    visuals.widgets.hovered.fg_stroke = egui::Stroke::new(1.0, accent);
    visuals.widgets.active.bg_fill = accent.gamma_multiply(0.22);
    visuals.widgets.open.bg_fill = accent.gamma_multiply(0.16);
    visuals.hyperlink_color = accent;
    context.set_visuals(visuals);
}

#[derive(Clone, Copy)]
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
        match self {
            Self::Text => egui::Color32::from_rgb(238, 105, 35),
            Self::Sheets => egui::Color32::from_rgb(32, 180, 95),
            Self::Slides => egui::Color32::from_rgb(112, 78, 225),
        }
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
}

impl OfficeShell {
    pub fn new(creation_context: &eframe::CreationContext<'_>, kind: AppKind) -> Self {
        apply_theme(&creation_context.egui_ctx, kind);
        Self {
            kind,
            locale: Locale::English,
            selected_tab: 1,
        }
    }
}

impl eframe::App for OfficeShell {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let copy = Copy::for_locale(self.locale);
        let accent = self.kind.accent_color();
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

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.centered_and_justified(|ui| {
                ui.vertical_centered(|ui| {
                    ui.label(egui::RichText::new(copy.empty_title).size(25.0).strong());
                    ui.add_space(10.0);
                    ui.label(egui::RichText::new(copy.empty_hint).weak());
                    ui.add_space(18.0);
                    ui.label(egui::RichText::new(self.kind.title()).color(accent).small());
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
    match runtime::StartupReport::initialize(title) {
        Ok(report) => {
            for notice in report.notices {
                eprintln!("[{title}] {notice}");
            }
            eprintln!("[{title}] config: {}", report.paths.config.display());
            eprintln!("[{title}] data: {}", report.paths.data.display());
        }
        Err(error) => {
            eprintln!("[{title}] startup initialization warning: {error}");
        }
    }
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 820.0])
            .with_min_inner_size([900.0, 600.0]),
        ..Default::default()
    };

    eframe::run_native(
        title,
        options,
        Box::new(|creation_context| Ok(Box::new(OfficeShell::new(creation_context, kind)))),
    )
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_app_keeps_its_own_brand_accent() {
        assert_eq!(AppKind::Text.accent_color(), egui::Color32::from_rgb(238, 105, 35));
        assert_eq!(AppKind::Sheets.accent_color(), egui::Color32::from_rgb(32, 180, 95));
        assert_eq!(AppKind::Slides.accent_color(), egui::Color32::from_rgb(112, 78, 225));
    }
}
