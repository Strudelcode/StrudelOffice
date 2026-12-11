use eframe::egui;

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

    fn accent(self) -> egui::Color32 {
        match self {
            Self::Text => egui::Color32::from_rgb(55, 125, 220),
            Self::Sheets => egui::Color32::from_rgb(35, 155, 95),
            Self::Slides => egui::Color32::from_rgb(220, 115, 45),
        }
    }

    fn tabs(self, locale: Locale) -> &'static [&'static str] {
        match (self, locale) {
            (Self::Text, Locale::English) => &["File", "Home", "Insert", "Layout", "References", "Review", "View"],
            (Self::Text, Locale::German) => &["Datei", "Start", "Einfügen", "Layout", "Referenzen", "Überprüfen", "Ansicht"],
            (Self::Text, Locale::Italian) => &["File", "Home", "Inserisci", "Layout", "Riferimenti", "Revisione", "Visualizza"],
            (Self::Sheets, Locale::English) => &["File", "Home", "Insert", "Formulas", "Data", "Review", "View"],
            (Self::Sheets, Locale::German) => &["Datei", "Start", "Einfügen", "Formeln", "Daten", "Überprüfen", "Ansicht"],
            (Self::Sheets, Locale::Italian) => &["File", "Home", "Inserisci", "Formule", "Dati", "Revisione", "Visualizza"],
            (Self::Slides, Locale::English) => &["File", "Home", "Insert", "Design", "Transitions", "Animations", "Slide Show", "View"],
            (Self::Slides, Locale::German) => &["Datei", "Start", "Einfügen", "Entwurf", "Übergänge", "Animationen", "Bildschirmpräsentation", "Ansicht"],
            (Self::Slides, Locale::Italian) => &["File", "Home", "Inserisci", "Progettazione", "Transizioni", "Animazioni", "Presentazione", "Visualizza"],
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
    new_document: &'static str,
    open: &'static str,
    save: &'static str,
    empty_title: &'static str,
    empty_hint: &'static str,
    prototype: &'static str,
    local: &'static str,
    ready: &'static str,
}

impl Copy {
    fn for_locale(locale: Locale) -> Self {
        match locale {
            Locale::English => Self {
                new_document: "New",
                open: "Open",
                save: "Save",
                empty_title: "Your workspace",
                empty_hint: "The editing surface is being built. Your documents will stay on this device.",
                prototype: "Foundation preview",
                local: "Offline · Local files",
                ready: "Ready",
            },
            Locale::German => Self {
                new_document: "Neu",
                open: "Öffnen",
                save: "Speichern",
                empty_title: "Dein Arbeitsbereich",
                empty_hint: "Die Bearbeitungsfläche wird entwickelt. Deine Dokumente bleiben auf diesem Gerät.",
                prototype: "Grundlagen-Vorschau",
                local: "Offline · Lokale Dateien",
                ready: "Bereit",
            },
            Locale::Italian => Self {
                new_document: "Nuovo",
                open: "Apri",
                save: "Salva",
                empty_title: "Il tuo spazio di lavoro",
                empty_hint: "L'area di modifica è in fase di sviluppo. I documenti resteranno su questo dispositivo.",
                prototype: "Anteprima iniziale",
                local: "Offline · File locali",
                ready: "Pronto",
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
    pub fn new(_creation_context: &eframe::CreationContext<'_>, kind: AppKind) -> Self {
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
        let accent = self.kind.accent();
        let tabs = self.kind.tabs(self.locale);

        egui::TopBottomPanel::top("title_bar").show(ctx, |ui| {
            ui.horizontal_centered(|ui| {
                ui.label(egui::RichText::new(self.kind.title()).strong().size(17.0));
                ui.separator();
                ui.label("Document1");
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

        egui::TopBottomPanel::top("quick_access").show(ctx, |ui| {
            ui.horizontal(|ui| {
                if ui.button(copy.new_document).clicked() {}
                if ui.button(copy.open).clicked() {}
                if ui.button(copy.save).clicked() {}
                ui.separator();
                ui.label(egui::RichText::new(copy.prototype).color(accent).small());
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
                            egui::Stroke::new(2.0, accent),
                        );
                    }
                }
            });
            ui.separator();
            ui.add_space(7.0);
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(copy.new_document).strong());
                ui.separator();
                ui.label(" ");
                ui.label(" ");
                ui.label(" ");
            });
            ui.add_space(7.0);
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.centered_and_justified(|ui| {
                ui.vertical_centered(|ui| {
                    ui.label(egui::RichText::new(copy.empty_title).size(25.0).strong());
                    ui.add_space(10.0);
                    ui.label(egui::RichText::new(copy.empty_hint).weak());
                    ui.add_space(18.0);
                    ui.label(egui::RichText::new(copy.prototype).color(accent).small());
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
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 820.0])
            .with_min_inner_size([900.0, 600.0)),
        ..Default::default()
    };

    eframe::run_native(
        title,
        options,
        Box::new(|creation_context| Ok(Box::new(OfficeShell::new(creation_context, kind)))),
    )
}
