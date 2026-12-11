use crate::workbook::{CellInput, CellValue, FormulaError, Workbook};
use eframe::egui;
use std::path::PathBuf;

pub struct SheetsApp {
    workbook: Workbook,
    current_path: Option<PathBuf>,
    selected_cell: (u32, u32),
    dirty: bool,
    status: String,
    locale: office_ui::runtime::Language,
    recent_path: PathBuf,
    recent: office_ui::recent::RecentFiles,
}

impl SheetsApp {
    fn new(report: office_ui::runtime::StartupReport) -> Self {
        let recent_path = report.paths.data.join("recent.json");
        let recent = office_ui::recent::RecentFiles::load(&recent_path).unwrap_or_default();
        Self {
            workbook: Workbook::default(),
            current_path: None,
            selected_cell: (1, 1),
            dirty: false,
            status: "Ready · Stored locally".into(),
            locale: report.settings.language,
            recent_path,
            recent,
        }
    }

    fn address(&self) -> String { cell_address(self.selected_cell.0, self.selected_cell.1) }

    fn save(&mut self, save_as: bool) {
        let path = if save_as { None } else { self.current_path.clone() }.or_else(|| {
            rfd::FileDialog::new().add_filter("StrudelSheets workbook", &["sheets"])
                .set_file_name("Workbook.sheets").save_file()
        });
        let Some(path) = path else { return; };
        match self.workbook.save_atomic(&path) {
            Ok(()) => {
                self.current_path = Some(path.clone());
                self.dirty = false;
                self.status = format!("Saved {}", path.display());
                self.record_recent(&path);
            }
            Err(error) => self.status = format!("Save failed: {error}"),
        }
    }

    fn open(&mut self) {
        let Some(path) = rfd::FileDialog::new().add_filter("StrudelSheets workbook", &["sheets"]).pick_file() else { return; };
        match Workbook::load(&path) {
            Ok(workbook) => {
                self.workbook = workbook;
                self.current_path = Some(path.clone());
                self.selected_cell = (1, 1);
                self.dirty = false;
                self.status = format!("Opened {}", path.display());
                self.record_recent(&path);
            }
            Err(error) => self.status = format!("Open failed: {error}"),
        }
    }

    fn record_recent(&mut self, path: &std::path::Path) {
        self.recent.record_open(path);
        if let Err(error) = self.recent.save_atomic(&self.recent_path) {
            self.status = format!("Could not update recent files: {error}");
        }
    }

    fn input_text(&self, row: u32, column: u32) -> String {
        match self.workbook.active_sheet().input(&cell_address(row, column)) {
            Ok(CellInput::Blank) => String::new(),
            Ok(CellInput::Number(value)) => value.to_string(),
            Ok(CellInput::Text(value)) | Ok(CellInput::Formula(value)) => value,
            Err(_) => String::new(),
        }
    }

    fn set_input(&mut self, row: u32, column: u32, text: String) {
        let input = if text.is_empty() {
            CellInput::Blank
        } else if text.starts_with('=') {
            CellInput::Formula(text)
        } else if let Ok(number) = text.parse::<f64>() {
            CellInput::Number(number)
        } else {
            CellInput::Text(text)
        };
        match self.workbook.active_sheet_mut().set(&cell_address(row, column), input) {
            Ok(()) => self.dirty = true,
            Err(error) => self.status = error.to_string(),
        }
    }

    fn cell_value_label(&self) -> String {
        match self.workbook.active_sheet().value(&self.address()) {
            Ok(CellValue::Number(value)) => format_number(value),
            Ok(CellValue::Text(value)) => value,
            Err(FormulaError::DivisionByZero) => "#DIV/0!".into(),
            Err(FormulaError::CircularReference) => "#CIRCULAR!".into(),
            Err(FormulaError::InvalidReference) => "#REF!".into(),
            Err(error) => format!("#ERROR: {error}"),
        }
    }
}

impl eframe::App for SheetsApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let accent = office_ui::AppKind::Sheets.accent_color();
        let title = self.current_path.as_ref().and_then(|path| path.file_name()).and_then(|name| name.to_str()).unwrap_or("Untitled workbook");
        egui::TopBottomPanel::top("sheets_title").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("StrudelSheets").strong().size(18.0).color(accent));
                ui.separator();
                ui.label(title);
                if self.dirty { ui.label(egui::RichText::new("●").color(accent)); }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    egui::ComboBox::from_id_salt("sheets_language")
                        .selected_text(match self.locale { office_ui::runtime::Language::English => "English", office_ui::runtime::Language::German => "Deutsch", office_ui::runtime::Language::Italian => "Italiano" })
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.locale, office_ui::runtime::Language::English, "English");
                            ui.selectable_value(&mut self.locale, office_ui::runtime::Language::German, "Deutsch");
                            ui.selectable_value(&mut self.locale, office_ui::runtime::Language::Italian, "Italiano");
                        });
                });
            });
        });

        egui::TopBottomPanel::top("sheets_toolbar").show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                if ui.button("Open").clicked() { self.open(); }
                if ui.button("Save").clicked() { self.save(false); }
                if ui.button("Save as").clicked() { self.save(true); }
                if ui.button("Add sheet").clicked() {
                    let name = format!("Sheet{}", self.workbook.sheets.len() + 1);
                    match self.workbook.add_sheet(name) {
                        Ok(index) => { self.workbook.active_sheet = index; self.dirty = true; }
                        Err(error) => self.status = error.to_string(),
                    }
                }
                egui::ComboBox::from_id_salt("active_sheet")
                    .selected_text(&self.workbook.active_sheet().name)
                    .show_ui(ui, |ui| {
                        for (index, sheet) in self.workbook.sheets.iter().enumerate() {
                            ui.selectable_value(&mut self.workbook.active_sheet, index, &sheet.name);
                        }
                    });
            });
            ui.separator();
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(self.address()).strong());
                ui.separator();
                ui.label("fx");
                ui.label(self.input_text(self.selected_cell.0, self.selected_cell.1));
                ui.separator();
                ui.label(egui::RichText::new(self.cell_value_label()).color(accent).strong());
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("Workbook").strong());
                ui.label(egui::RichText::new("· Select a cell and type to edit. Formulas begin with =").weak().small());
            });
            egui::ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| {
                egui::Grid::new("spreadsheet_grid").striped(true).min_col_width(92.0).show(ui, |ui| {
                    ui.label("");
                    for column in 1..=12 {
                        ui.label(egui::RichText::new(column_name(column)).strong().color(accent));
                    }
                    ui.end_row();
                    for row in 1..=40 {
                        ui.label(egui::RichText::new(row.to_string()).weak());
                        for column in 1..=12 {
                            let mut value = self.input_text(row, column);
                            let response = ui.add_sized([92.0, 25.0], egui::TextEdit::singleline(&mut value).margin(egui::Margin::symmetric(4, 2)));
                            if response.has_focus() || response.clicked() {
                                self.selected_cell = (row, column);
                            }
                            if response.changed() { self.set_input(row, column, value); }
                        }
                        ui.end_row();
                    }
                });
            });
        });

        egui::TopBottomPanel::bottom("sheets_status").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(&self.status);
                ui.separator();
                ui.label(if self.dirty { "Unsaved changes" } else { "All changes saved" });
                ui.separator();
                ui.label("Offline · Local file");
            });
        });
    }
}

fn column_name(mut column: u32) -> String {
    let mut name = String::new();
    while column > 0 {
        let remainder = (column - 1) % 26;
        name.insert(0, char::from(b'A' + remainder as u8));
        column = (column - 1) / 26;
    }
    name
}
fn cell_address(row: u32, column: u32) -> String { format!("{}{}", column_name(column), row) }
fn format_number(value: f64) -> String {
    if value.fract() == 0.0 { format!("{value:.0}") } else { value.to_string() }
}

pub fn launch() -> eframe::Result<()> {
    let report = office_ui::runtime::StartupReport::initialize("StrudelSheets")
        .unwrap_or_else(|error| panic!("[StrudelSheets] startup failed: {error}"));
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1280.0, 820.0]).with_min_inner_size([900.0, 600.0]),
        ..Default::default()
    };
    eframe::run_native("StrudelSheets", options, Box::new(move |context| {
        office_ui::apply_theme_mode(&context.egui_ctx, report.settings.theme);
        office_ui::apply_theme(&context.egui_ctx, office_ui::AppKind::Sheets);
        Ok(Box::new(SheetsApp::new(report)))
    }))
}
