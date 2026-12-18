use crate::workbook::{CellFormat, CellInput, CellValue, FormulaError, NumberFormat, Workbook};
use crate::chart::{ChartData, ChartKind, ChartRange, ChartScene, ChartStyle};
use eframe::egui;
use std::path::PathBuf;

#[derive(Clone)]
struct CellEdit {
    sheet: usize,
    address: String,
    before: CellInput,
    after: CellInput,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ConditionalEditorKind { GreaterOrEqual, LessThan, Equal, TextContains, Blank }

pub struct SheetsApp {
    workbook: Workbook,
    current_path: Option<PathBuf>,
    selected_cell: (u32, u32),
    formula_edit: String,
    formula_edit_address: String,
    formula_edit_sheet: usize,
    name_box: String,
    sheet_name_edit: String,
    sheet_name_edit_index: usize,
    dirty: bool,
    status: String,
    locale: office_ui::runtime::Language,
    settings: office_ui::runtime::AppSettings,
    settings_path: PathBuf,
    persisted_language: office_ui::runtime::Language,
    persisted_theme: office_ui::runtime::ThemeMode,
    recent_path: PathBuf,
    recent: office_ui::recent::RecentFiles,
    undo: Vec<CellEdit>,
    redo: Vec<CellEdit>,
    chart_open: bool,
    chart_title: String,
    chart_first_row: u32,
    chart_last_row: u32,
    chart_category_column: u32,
    chart_value_column: u32,
    chart_has_header: bool,
    chart_kind: ChartKind,
    chart_scene: Option<ChartScene>,
    chart_data: Option<ChartData>,
    chart_status: String,
    data_tools_open: bool,
    data_tool_action: DataToolAction,
    data_start: String,
    data_end: String,
    data_query: String,
    data_replacement: String,
    data_delimiter: String,
    data_source_column: u32,
    data_destination_column: u32,
    data_fill_direction: crate::data_tools::FillDirection,
    data_fill_mode: crate::data_tools::FillMode,
    data_hits: Vec<crate::data_tools::SearchHit>,
    data_status: String,
    table_open: bool,
    table_first_row: u32,
    table_last_row: u32,
    table_first_column: u32,
    table_last_column: u32,
    table_has_header: bool,
    table_filter_column: usize,
    table_filter_text: String,
    table_filter_comparison: crate::table::Comparison,
    table_second_filter_enabled: bool,
    table_second_filter_column: usize,
    table_second_filter_text: String,
    table_second_filter_comparison: crate::table::Comparison,
    table_filter_join: crate::table::FilterJoin,
    table_summary_column: usize,
    table_sort_column: usize,
    table_sort_descending: bool,
    table_secondary_sort_enabled: bool,
    table_secondary_sort_column: usize,
    table_secondary_sort_descending: bool,
    table_snapshot: Option<crate::table::TableSnapshot>,
    table_view: Option<crate::table::TableView>,
    table_status: String,
    table_name_edit: String,
    table_selected_name: String,
    table_style: crate::workbook::TableStyle,
    pivot_open: bool,
    pivot_first_row: u32,
    pivot_last_row: u32,
    pivot_first_column: u32,
    pivot_last_column: u32,
    pivot_has_header: bool,
    pivot_row_field: usize,
    pivot_column_field: usize,
    pivot_use_columns: bool,
    pivot_value_field: usize,
    pivot_aggregation: crate::pivot::PivotAggregation,
    pivot_result: Option<crate::pivot::PivotTable>,
    pivot_status: String,
    pivot_headers: Vec<String>,
    pivot_filter_column: usize,
    pivot_filter_text: String,
    pivot_value_display: crate::pivot::PivotValueDisplay,
    conditional_open: bool,
    conditional_kind: ConditionalEditorKind,
    conditional_start: String,
    conditional_end: String,
    conditional_threshold: String,
    conditional_pattern: String,
    conditional_fill: String,
    conditional_bold: bool,
    conditional_status: String,
    conditional_selected_rule: Option<u64>,
    audit_open: bool,
    audit_options: crate::audit::AuditOptions,
    audit_report: Option<crate::audit::AuditReport>,
    validation_open: bool,
    protection_open: bool,
    protection_status: String,
    validation_kind: ValidationEditorKind,
    validation_minimum: String,
    validation_maximum: String,
    validation_list: String,
    validation_pattern: String,
    validation_status: String,
    autosave: office_ui::autosave::AutosaveScheduler,
    recovery: office_ui::recovery::RecoveryStore,
    autosave_seen_dirty: bool,
    last_recovery_fingerprint: Option<u64>,
}

impl SheetsApp {
    fn new(report: office_ui::runtime::StartupReport) -> Self {
        let recent_path = report.paths.data.join("recent.json");
        let recent = office_ui::recent::RecentFiles::load(&recent_path).unwrap_or_default();
        let recovery = office_ui::recovery::RecoveryStore::new(
            report.paths.data.join("recovery"),
            office_ui::recovery::RecoveryPolicy::default(),
        ).expect("default recovery policy is valid");
        let (mut workbook, recovered) = recovery
            .load_latest::<Workbook>(Some("sheets-active"))
            .map(|(_, workbook)| (workbook, true))
            .unwrap_or_else(|_| (Workbook::default(), false));
        // A newly created local workbook gets a one-time owner identity. Existing
        // workbooks retain their saved owner/grants; this is not an account system.
        let owner_added = workbook.protection.grants().next().is_none();
        if owner_added { let _ = workbook.protection.bootstrap_owner("local-owner"); }
        let interval_ms = u64::from(report.settings.autosave_interval_seconds.clamp(15, 3600)) * 1000;
        let autosave = office_ui::autosave::AutosaveScheduler::new(
            office_ui::autosave::AutosavePolicy {
                enabled: report.settings.autosave_enabled,
                debounce_ms: 1_500,
                max_delay_ms: 15_000,
                minimum_interval_ms: interval_ms,
                ..Default::default()
            },
        ).expect("settings-derived autosave policy is valid");
        Self {
            workbook,
            current_path: None,
            selected_cell: (1, 1),
            formula_edit: String::new(),
            formula_edit_address: "A1".into(),
            formula_edit_sheet: 0,
            name_box: "A1".into(),
            sheet_name_edit: "Sheet1".into(),
            sheet_name_edit_index: 0,
            dirty: recovered || owner_added,
            status: if recovered { "Recovered an unsaved workbook".into() } else { "Ready · Stored locally".into() },
            autosave,
            recovery,
            autosave_seen_dirty: false,
            last_recovery_fingerprint: None,
            locale: report.settings.language,
            settings: report.settings.clone(),
            settings_path: report.paths.settings_file,
            persisted_language: report.settings.language,
            persisted_theme: report.settings.theme,
            recent_path,
            recent,
            undo: Vec::new(),
            redo: Vec::new(),
            chart_open: false,
            chart_title: "Chart".into(),
            chart_first_row: 1,
            chart_last_row: 40,
            chart_category_column: 1,
            chart_value_column: 2,
            chart_has_header: true,
            chart_kind: ChartKind::Column,
            chart_scene: None,
            chart_data: None,
            chart_status: "Choose a range and generate a chart.".into(),
            data_tools_open: false,
            data_tool_action: DataToolAction::Find,
            data_start: "A1".into(),
            data_end: "B40".into(),
            data_query: String::new(),
            data_replacement: String::new(),
            data_delimiter: ",".into(),
            data_source_column: 1,
            data_destination_column: 3,
            data_fill_direction: crate::data_tools::FillDirection::Down,
            data_fill_mode: crate::data_tools::FillMode::Copy,
            data_hits: Vec::new(),
            data_status: "Choose a bounded operation.".into(),
            table_open: false,
            table_first_row: 1,
            table_last_row: 40,
            table_first_column: 1,
            table_last_column: 3,
            table_has_header: true,
            table_filter_column: 0,
            table_filter_text: String::new(),
            table_filter_comparison: crate::table::Comparison::Contains,
            table_second_filter_enabled: false,
            table_second_filter_column: 1,
            table_second_filter_text: String::new(),
            table_second_filter_comparison: crate::table::Comparison::Contains,
            table_filter_join: crate::table::FilterJoin::All,
            table_summary_column: 0,
            table_sort_column: 0,
            table_sort_descending: false,
            table_secondary_sort_enabled: false,
            table_secondary_sort_column: 1,
            table_secondary_sort_descending: false,
            table_snapshot: None,
            table_view: None,
            table_status: "Choose a range and build a table view.".into(),
            table_name_edit: "Table1".into(),
            table_selected_name: String::new(),
            table_style: crate::workbook::TableStyle::BandedRows,
            pivot_open: false,
            pivot_first_row: 1,
            pivot_last_row: 40,
            pivot_first_column: 1,
            pivot_last_column: 3,
            pivot_has_header: true,
            pivot_row_field: 0,
            pivot_column_field: 1,
            pivot_use_columns: true,
            pivot_value_field: 2,
            pivot_aggregation: crate::pivot::PivotAggregation::Sum,
            pivot_result: None,
            pivot_status: "Choose a source range and build a pivot summary.".into(),
            pivot_headers: Vec::new(),
            pivot_filter_column: 0,
            pivot_filter_text: String::new(),
            pivot_value_display: crate::pivot::PivotValueDisplay::Raw,
            conditional_open: false,
            conditional_kind: ConditionalEditorKind::GreaterOrEqual,
            conditional_start: "A1".into(),
            conditional_end: "D40".into(),
            conditional_threshold: "0".into(),
            conditional_pattern: String::new(),
            conditional_fill: "#D1FAE5".into(),
            conditional_bold: false,
            conditional_status: "Rules are stored in the workbook and applied to visible cells.".into(),
            conditional_selected_rule: None,
            audit_open: false,
            audit_options: crate::audit::AuditOptions::default(),
            audit_report: None,
            validation_open: false,
            protection_open: false,
            protection_status: "Protection is an editing guard, not encryption.".into(),
            validation_kind: ValidationEditorKind::Decimal,
            validation_minimum: "0".into(),
            validation_maximum: "100".into(),
            validation_list: "Yes,No".into(),
            validation_pattern: String::new(),
            validation_status: "Validation rules are stored in the workbook.".into(),
        }
    }

    fn address(&self) -> String { cell_address(self.selected_cell.0, self.selected_cell.1) }

    fn protection_actor(&self) -> Option<String> {
        self.workbook.protection.grants()
            .find(|grant| grant.level == crate::workbook_protection::AccessLevel::Owner)
            .map(|grant| grant.principal.clone())
    }

    fn authorize_cells_action(&mut self, sheet: usize, action: crate::workbook_protection::WorkbookAction, addresses: &[String]) -> bool {
        use crate::workbook_protection::ProtectionRequest;
        let Some(principal) = self.protection_actor() else {
            self.status = "Workbook protection has no owner identity; editing is blocked until an owner is configured.".into();
            return false;
        };
        let cells = addresses.iter().filter_map(|address| parse_cell_address(address))
            .map(|(row, column)| crate::workbook::CellCoord { row, column }).collect();
        let request = ProtectionRequest { principal, sheet_index: sheet, action, cells };
        let decision = self.workbook.protection.authorize(&request);
        if !decision.allowed {
            self.dirty = true;
            self.status = decision.reason.unwrap_or_else(|| "Workbook protection denied this operation.".into());
            return false;
        }
        true
    }

    fn authorize_cell_edit(&mut self, sheet: usize, addresses: &[String]) -> bool {
        self.authorize_cells_action(sheet, crate::workbook_protection::WorkbookAction::EditValues, addresses)
    }

    fn apply_cell_validation(&mut self) {
        let address = self.address();
        if !self.authorize_cells_action(self.workbook.active_sheet, crate::workbook_protection::WorkbookAction::ManageProtection, std::slice::from_ref(&address)) {
            self.validation_status = self.status.clone();
            return;
        }
        let rule = match make_validation_rule(
            self.validation_kind,
            &self.validation_minimum,
            &self.validation_maximum,
            &self.validation_list,
            &self.validation_pattern,
        ) {
            Ok(rule) => rule,
            Err(error) => { self.validation_status = error; return; }
        };
        if let Err(error) = rule.validate_definition() {
            self.validation_status = error.to_string();
            return;
        }
        let existing = self.input_text(self.selected_cell.0, self.selected_cell.1);
        // An empty cell is a valid place to define a rule whose blank policy
        // rejects future empty input. Do not confuse initial emptiness with
        // an invalid value being entered after the rule is active.
        if !existing.trim().is_empty() && !rule.evaluate(&existing).accepted {
            self.validation_status = "The current cell value does not satisfy this rule; correct it before applying validation.".into();
            return;
        }
        match self.workbook.sheets[self.workbook.active_sheet].set_validation_rule(&address, rule) {
            Ok(()) => {
                self.dirty = true;
                self.validation_status = format!("Validation applied to {address} and saved with the workbook.");
            }
            Err(error) => self.validation_status = error.to_string(),
        }
    }

    fn clear_cell_validation(&mut self) {
        let address = self.address();
        if !self.authorize_cells_action(self.workbook.active_sheet, crate::workbook_protection::WorkbookAction::ManageProtection, std::slice::from_ref(&address)) {
            self.validation_status = self.status.clone();
            return;
        }
        match self.workbook.sheets[self.workbook.active_sheet].remove_validation_rule(&address) {
            Ok(true) => {
                self.dirty = true;
                self.validation_status = "Validation removed from the selected cell.".into();
            }
            Ok(false) => self.validation_status = "The selected cell has no validation rule.".into(),
            Err(error) => self.validation_status = error.to_string(),
        }
    }




    fn add_conditional_rule(&mut self) {
        use crate::conditional_formatting::*;
        let Some((first_row, first_column)) = parse_cell_address(&self.conditional_start) else {
            self.conditional_status = "Invalid start cell address.".into(); return;
        };
        let Some((last_row, last_column)) = parse_cell_address(&self.conditional_end) else {
            self.conditional_status = "Invalid end cell address.".into(); return;
        };
        let range = CellRange {
            first_row: first_row.min(last_row), last_row: first_row.max(last_row),
            first_column: first_column.min(last_column), last_column: first_column.max(last_column),
        };
        let condition = match self.conditional_kind {
            ConditionalEditorKind::GreaterOrEqual | ConditionalEditorKind::LessThan | ConditionalEditorKind::Equal => {
                let Ok(number) = self.conditional_threshold.trim().parse::<f64>() else {
                    self.conditional_status = "Enter a valid finite number for the condition.".into(); return;
                };
                if !number.is_finite() { self.conditional_status = "Condition number must be finite.".into(); return; }
                let operator = match self.conditional_kind {
                    ConditionalEditorKind::GreaterOrEqual => NumericOperator::GreaterOrEqual,
                    ConditionalEditorKind::LessThan => NumericOperator::Less,
                    _ => NumericOperator::Equal,
                };
                ConditionalCondition::Numeric { operator, first: number, second: number }
            }
            ConditionalEditorKind::TextContains => {
                if self.conditional_pattern.len() > 4096 || self.conditional_pattern.is_empty() {
                    self.conditional_status = "Enter text to match (up to 4096 bytes).".into(); return;
                }
                ConditionalCondition::Text { operator: TextOperator::Contains, pattern: self.conditional_pattern.clone(), case_sensitive: false }
            }
            ConditionalEditorKind::Blank => ConditionalCondition::Blank { is_blank: true },
        };
        if !self.authorize_cells_action(self.workbook.active_sheet, crate::workbook_protection::WorkbookAction::ManageProtection, &[]) {
            self.conditional_status = self.status.clone(); return;
        }
        let rule = ConditionalRule {
            id: 0, sheet_index: self.workbook.active_sheet, range, condition,
            style: CellStyleOverlay {
                text_color: None,
                fill_color: Some(self.conditional_fill.clone()),
                bold: Some(self.conditional_bold),
                italic: None, underline: None,
            },
            priority: (self.workbook.conditional_format_rules().len() + 1).min(u16::MAX as usize) as u16,
            stop_if_true: false, enabled: true,
        };
        match self.workbook.add_conditional_format_rule(rule) {
            Ok(id) => {
                self.conditional_selected_rule = Some(id);
                self.dirty = true;
                self.conditional_status = format!("Conditional rule #{id} added and saved with this workbook.");
            }
            Err(error) => self.conditional_status = error.to_string(),
        }
    }

    fn remove_conditional_rule(&mut self, id: u64) {
        if !self.authorize_cells_action(self.workbook.active_sheet, crate::workbook_protection::WorkbookAction::ManageProtection, &[]) {
            self.conditional_status = self.status.clone(); return;
        }
        if self.workbook.remove_conditional_format_rule(id) {
            self.dirty = true;
            self.conditional_status = format!("Conditional rule #{id} removed.");
            if self.conditional_selected_rule == Some(id) { self.conditional_selected_rule = None; }
        } else {
            self.conditional_status = "Conditional rule no longer exists.".into();
        }
    }

    fn save_table_definition(&mut self) {
        let definition = crate::workbook::TableDefinition {
            name: self.table_name_edit.trim().to_owned(),
            sheet_index: self.workbook.active_sheet,
            first_row: self.table_first_row,
            last_row: self.table_last_row,
            first_column: self.table_first_column,
            last_column: self.table_last_column,
            has_header: self.table_has_header,
            style: self.table_style,
            sort_column: self.table_sort_column,
            sort_descending: self.table_sort_descending,
            filter_column: self.table_filter_column,
            filter_text: self.table_filter_text.clone(),
        };
        match self.workbook.add_table_definition(definition) {
            Ok(_) => {
                self.table_selected_name = self.table_name_edit.trim().to_owned();
                self.dirty = true;
                self.table_status = format!("Saved table '{}' in this workbook.", self.table_selected_name);
            }
            Err(error) => self.table_status = error,
        }
    }

    fn load_table_definition(&mut self) {
        let Some(definition) = self.workbook.table_definition(&self.table_selected_name).cloned() else {
            self.table_status = "Choose a saved table first.".into();
            return;
        };
        self.workbook.active_sheet = definition.sheet_index;
        self.table_first_row = definition.first_row;
        self.table_last_row = definition.last_row;
        self.table_first_column = definition.first_column;
        self.table_last_column = definition.last_column;
        self.table_has_header = definition.has_header;
        self.table_style = definition.style;
        self.table_sort_column = definition.sort_column;
        self.table_sort_descending = definition.sort_descending;
        self.table_filter_column = definition.filter_column;
        self.table_filter_text = definition.filter_text.clone();
        self.table_name_edit = definition.name.clone();
        self.build_table_view();
        self.table_status = format!("Loaded saved table '{}'.", definition.name);
    }

    fn remove_table_definition(&mut self) {
        if self.table_selected_name.trim().is_empty() {
            self.table_status = "Choose a saved table first.".into();
            return;
        }
        if self.workbook.remove_table_definition(&self.table_selected_name) {
            self.dirty = true;
            self.table_status = format!("Removed saved table '{}'.", self.table_selected_name);
            self.table_selected_name.clear();
        } else {
            self.table_status = "Saved table was not found.".into();
        }
    }

    fn build_pivot_table(&mut self) {
        use crate::pivot::{PivotConfig, PivotTable};
        use crate::table::{TableRange, TableSnapshot};
        let range = TableRange {
            first_row: self.pivot_first_row,
            last_row: self.pivot_last_row,
            first_column: self.pivot_first_column,
            last_column: self.pivot_last_column,
            header_row: self.pivot_has_header.then_some(self.pivot_first_row),
        };
        let result = TableSnapshot::from_worksheet(self.workbook.active_sheet(), &range)
            .and_then(|mut snapshot| {
                let source_rows = snapshot.rows.len();
                self.pivot_headers = snapshot.headers.clone();
                if !self.pivot_filter_text.trim().is_empty() {
                    if self.pivot_filter_column >= snapshot.headers.len() {
                        return Err(crate::table::TableError::InvalidFilter);
                    }
                    let filtered = snapshot.apply_filter(&crate::table::TableFilter {
                        terms: vec![crate::table::FilterTerm {
                            column: self.pivot_filter_column,
                            comparison: crate::table::Comparison::Contains,
                            value: crate::table::FilterValue::Text(self.pivot_filter_text.clone()),
                            case_sensitive: false,
                        }],
                        join: crate::table::FilterJoin::All,
                    })?;
                    snapshot.rows = filtered.visible_rows.into_iter().filter_map(|index| snapshot.rows.get(index).cloned()).collect();
                }
                let filtered_rows = snapshot.rows.len();
                let field_count = snapshot.headers.len();
                if field_count == 0 || self.pivot_row_field >= field_count
                    || self.pivot_value_field >= field_count
                    || (self.pivot_use_columns && self.pivot_column_field >= field_count) {
                    return Err(crate::table::TableError::InvalidRange);
                }
                PivotTable::build(&snapshot, &PivotConfig {
                    row_field: self.pivot_row_field,
                    column_field: self.pivot_use_columns.then_some(self.pivot_column_field),
                    value_field: self.pivot_value_field,
                    aggregation: self.pivot_aggregation,
                    row_totals: true,
                    column_totals: true,
                }).map_err(|error| crate::table::TableError::Formula(error.to_string()))
            });
        match result {
            Ok(pivot) => {
                self.pivot_status = format!("{} source rows · {} filtered rows · {} row groups × {} column groups · {:?}", source_rows, filtered_rows, pivot.row_count(), pivot.column_count(), self.pivot_aggregation);
                self.pivot_result = Some(pivot);
            }
            Err(error) => {
                self.pivot_result = None;
                self.pivot_status = format!("Could not build pivot table: {error}");
            }
        }
    }

    fn export_pivot_to_sheet(&mut self) {
        let Some(pivot) = self.pivot_result.clone() else {
            self.pivot_status = "Build a pivot table before exporting.".into();
            return;
        };
        let source_sheet = self.workbook.active_sheet;
        if !self.authorize_cells_action(source_sheet, crate::workbook_protection::WorkbookAction::InsertSheets, &[]) {
            self.pivot_status = self.status.clone();
            return;
        }
        let mut suffix = 1usize;
        let name = loop {
            let candidate = if suffix == 1 { "Pivot".to_owned() } else { format!("Pivot {suffix}") };
            if !self.workbook.sheets.iter().any(|sheet| sheet.name.eq_ignore_ascii_case(&candidate)) {
                break candidate;
            }
            suffix += 1;
        };
        let sheet_index = match self.workbook.add_sheet(name.clone()) {
            Ok(index) => index,
            Err(error) => { self.pivot_status = error.to_string(); return; }
        };
        let mut writes = Vec::<(String, CellInput)>::new();
        let mut headers = vec!["Group".to_owned()];
        headers.extend(pivot.column_labels.iter().cloned());
        headers.push("Row total".into());
        for (column, header) in headers.into_iter().enumerate() {
            writes.push((cell_address(1, column as u32 + 1), CellInput::Text(header)));
        }
        for (row_index, row_label) in pivot.row_labels.iter().enumerate() {
            let row = row_index as u32 + 2;
            writes.push((cell_address(row, 1), CellInput::Text(row_label.clone())));
            for column in 0..pivot.column_count() {
                if let Some(value) = pivot.value(row_index, column) {
                    writes.push((cell_address(row, column as u32 + 2), CellInput::Number(value)));
                }
            }
            if let Some(value) = pivot.row_totals.get(row_index).and_then(|cell| cell.value) {
                writes.push((cell_address(row, pivot.column_count() as u32 + 2), CellInput::Number(value)));
            }
        }
        let total_row = pivot.row_count() as u32 + 2;
        writes.push((cell_address(total_row, 1), CellInput::Text("Column total".into())));
        for column in 0..pivot.column_count() {
            if let Some(value) = pivot.column_totals.get(column).and_then(|cell| cell.value) {
                writes.push((cell_address(total_row, column as u32 + 2), CellInput::Number(value)));
            }
        }
        if let Some(value) = pivot.grand_total.value {
            writes.push((cell_address(total_row, pivot.column_count() as u32 + 2), CellInput::Number(value)));
        }
        let addresses = writes.iter().map(|(address, _)| address.clone()).collect::<Vec<_>>();
        if !self.authorize_cells_action(sheet_index, crate::workbook_protection::WorkbookAction::EditValues, &addresses) {
            let _ = self.workbook.remove_sheet(sheet_index);
            self.pivot_status = self.status.clone();
            return;
        }
        match self.workbook.set_many(sheet_index, writes) {
            Ok(count) => {
                self.workbook.active_sheet = sheet_index;
                self.selected_cell = (1, 1);
                self.name_box = "A1".into();
                self.formula_edit_address = "A1".into();
                self.formula_edit_sheet = sheet_index;
                self.formula_edit = self.input_text(1, 1);
                self.sheet_name_edit_index = sheet_index;
                self.sheet_name_edit = name.clone();
                self.dirty = true;
                self.pivot_status = format!("Exported {count} pivot cells to the new '{name}' worksheet. Values are exported as raw aggregates.");
                self.status = format!("Pivot results exported to {name}");
            }
            Err(error) => {
                let _ = self.workbook.remove_sheet(sheet_index);
                self.pivot_status = format!("Export failed; the temporary worksheet was removed: {error}");
            }
        }
    }

    fn export_table_view_to_sheet(&mut self) {
        use crate::table::FilterValue;

        let rows = match (&self.table_snapshot, &self.table_view) {
            (Some(snapshot), Some(view)) => {
                let cell_count = snapshot.headers.len().saturating_mul(view.visible_rows.len().saturating_add(1));
                if snapshot.headers.is_empty() || cell_count > 250_000 {
                    self.table_status = "Export exceeds the 250,000-cell worksheet limit.".into();
                    return;
                }
                let mut writes = Vec::<(String, CellInput)>::with_capacity(cell_count.min(250_000));
                for (column, header) in snapshot.headers.iter().enumerate() {
                    writes.push((cell_address(1, column as u32 + 1), CellInput::Text(header.clone())));
                }
                for (output_index, source_index) in view.visible_rows.iter().enumerate() {
                    let Some(row) = snapshot.rows.get(*source_index) else {
                        self.table_status = "The filtered table snapshot is inconsistent; rebuild the view before exporting.".into();
                        return;
                    };
                    if row.values.len() != snapshot.headers.len() {
                        self.table_status = "A table row does not match the header width; rebuild the view before exporting.".into();
                        return;
                    }
                    let output_row = output_index as u32 + 2;
                    for (column, value) in row.values.iter().enumerate() {
                        let input = match value {
                            FilterValue::Blank => continue,
                            FilterValue::Number(number) => CellInput::Number(*number),
                            FilterValue::Text(text) => CellInput::Text(text.clone()),
                        };
                        writes.push((cell_address(output_row, column as u32 + 1), input));
                    }
                }
                writes
            }
            _ => {
                self.table_status = "Build a table view before exporting.".into();
                return;
            }
        };
        if !self.authorize_cells_action(self.workbook.active_sheet, crate::workbook_protection::WorkbookAction::InsertSheets, &[]) {
            self.table_status = self.status.clone();
            return;
        }
        let mut suffix = 1usize;
        let name = loop {
            let candidate = if suffix == 1 { "Table View".to_owned() } else { format!("Table View {suffix}") };
            if !self.workbook.sheets.iter().any(|sheet| sheet.name.eq_ignore_ascii_case(&candidate)) {
                break candidate;
            }
            suffix += 1;
        };
        let sheet_index = match self.workbook.add_sheet(name.clone()) {
            Ok(index) => index,
            Err(error) => { self.table_status = error.to_string(); return; }
        };
        let addresses = rows.iter().map(|(address, _)| address.clone()).collect::<Vec<_>>();
        if !self.authorize_cells_action(sheet_index, crate::workbook_protection::WorkbookAction::EditValues, &addresses) {
            let _ = self.workbook.remove_sheet(sheet_index);
            self.table_status = self.status.clone();
            return;
        }
        match self.workbook.set_many(sheet_index, rows) {
            Ok(count) => {
                self.workbook.active_sheet = sheet_index;
                self.selected_cell = (1, 1);
                self.name_box = "A1".into();
                self.formula_edit_address = "A1".into();
                self.formula_edit_sheet = sheet_index;
                self.formula_edit = self.input_text(1, 1);
                self.sheet_name_edit_index = sheet_index;
                self.sheet_name_edit = name.clone();
                self.dirty = true;
                self.table_status = format!("Exported {count} cells from all {} filtered row(s) to '{name}'. Source cells were not changed.", self.table_view.as_ref().map_or(0, |view| view.visible_rows.len()));
                self.status = format!("Filtered table exported to {name}");
            }
            Err(error) => {
                let _ = self.workbook.remove_sheet(sheet_index);
                self.table_status = format!("Export failed; the temporary worksheet was removed: {error}");
            }
        }
    }

    fn build_table_view(&mut self) {
        use crate::table::{Comparison, FilterJoin, FilterValue, FilterTerm, SortDirection, SortRule, SortType, TableFilter, TableRange, TableSnapshot};
        let range = TableRange {
            first_row: self.table_first_row,
            last_row: self.table_last_row,
            first_column: self.table_first_column,
            last_column: self.table_last_column,
            header_row: self.table_has_header.then_some(self.table_first_row),
        };
        let result = TableSnapshot::from_worksheet(self.workbook.active_sheet(), &range)
            .and_then(|mut snapshot| {
                if !snapshot.headers.is_empty() {
                    let sort_column = self.table_sort_column.min(snapshot.headers.len() - 1);
                    let mut sort_rules = vec![SortRule {
                        column: sort_column,
                        direction: if self.table_sort_descending { SortDirection::Descending } else { SortDirection::Ascending },
                        kind: SortType::Automatic,
                    }];
                    if self.table_secondary_sort_enabled {
                        let secondary = self.table_secondary_sort_column.min(snapshot.headers.len() - 1);
                        if secondary != sort_column {
                            sort_rules.push(SortRule {
                                column: secondary,
                                direction: if self.table_secondary_sort_descending { SortDirection::Descending } else { SortDirection::Ascending },
                                kind: SortType::Automatic,
                            });
                        }
                    }
                    snapshot.sort(&sort_rules)?;
                }
                let mut terms = Vec::<FilterTerm>::with_capacity(2);
                if !self.table_filter_text.trim().is_empty() {
                    if self.table_filter_column >= snapshot.headers.len() {
                        return Err(crate::table::TableError::InvalidFilter);
                    }
                    let value = match self.table_filter_comparison {
                        Comparison::Less | Comparison::LessOrEqual | Comparison::Greater | Comparison::GreaterOrEqual => {
                            let number = self.table_filter_text.trim().parse::<f64>().map_err(|_| crate::table::TableError::InvalidFilter)?;
                            if !number.is_finite() { return Err(crate::table::TableError::InvalidFilter); }
                            FilterValue::Number(number)
                        }
                        _ => FilterValue::Text(self.table_filter_text.clone()),
                    };
                    terms.push(FilterTerm { column: self.table_filter_column, comparison: self.table_filter_comparison, value, case_sensitive: false });
                }
                if self.table_second_filter_enabled && !self.table_second_filter_text.trim().is_empty() {
                    if self.table_second_filter_column >= snapshot.headers.len() {
                        return Err(crate::table::TableError::InvalidFilter);
                    }
                    let value = match self.table_second_filter_comparison {
                        Comparison::Less | Comparison::LessOrEqual | Comparison::Greater | Comparison::GreaterOrEqual => {
                            let number = self.table_second_filter_text.trim().parse::<f64>().map_err(|_| crate::table::TableError::InvalidFilter)?;
                            if !number.is_finite() { return Err(crate::table::TableError::InvalidFilter); }
                            FilterValue::Number(number)
                        }
                        _ => FilterValue::Text(self.table_second_filter_text.clone()),
                    };
                    terms.push(FilterTerm { column: self.table_second_filter_column, comparison: self.table_second_filter_comparison, value, case_sensitive: false });
                }
                let filter = TableFilter { terms, join: self.table_filter_join };
                let mut view = snapshot.apply_filter(&filter)?;
                view.set_page_size(25).map_err(|_| crate::table::TableError::ResourceLimit)?;
                Ok((snapshot, view))
            });
        match result {
            Ok((snapshot, view)) => {
                self.table_status = format!(
                    "{} rows · {} columns · {} visible rows · {} pages",
                    snapshot.rows.len(), snapshot.headers.len(), view.visible_rows.len(), view.total_pages,
                );
                self.table_snapshot = Some(snapshot);
                self.table_view = Some(view);
                if !self.table_selected_name.is_empty() {
                    match self.workbook.update_table_view_settings(
                        &self.table_selected_name,
                        self.table_sort_column,
                        self.table_sort_descending,
                        self.table_filter_column,
                        self.table_filter_text.clone(),
                    ) {
                        Ok(changed) => self.dirty |= changed,
                        Err(error) => self.table_status = error,
                    }
                }
            }
            Err(error) => {
                self.table_snapshot = None;
                self.table_view = None;
                self.table_status = format!("Could not build table: {error}");
            }
        }
    }

    fn run_worksheet_audit(&mut self) {
        self.audit_report = Some(crate::audit::audit_worksheet(
            self.workbook.active_sheet(), self.audit_options,
        ));
    }




    fn snapshot_range(&self, start: &str, end: &str) -> Result<Vec<(String, CellInput)>, String> {
        bounded_range_addresses(start, end)?.into_iter().map(|address| {
            let value = self.workbook.active_sheet().input(&address)
                .map_err(|error| error.to_string())?;
            Ok((address, value))
        }).collect()
    }

    fn record_data_snapshot(&mut self, sheet: usize, before: Vec<(String, CellInput)>) -> usize {
        let mut edits = Vec::new();
        for (address, previous) in before {
            let current = self.workbook.sheets[sheet].input(&address).unwrap_or(CellInput::Blank);
            if current != previous {
                edits.push(CellEdit { sheet, address, before: previous, after: current });
            }
        }
        let changed = edits.len();
        if changed > 0 {
            self.undo.extend(edits);
            self.redo.clear();
            self.trim_history();
            self.dirty = true;
        }
        changed
    }

    fn run_data_tool(&mut self) {
        use crate::data_tools::{self, SearchMode};
        let sheet = self.workbook.active_sheet;
        match self.data_tool_action {
            DataToolAction::Find => match data_tools::find_cells(
                self.workbook.active_sheet(), &self.data_query, SearchMode::Both, false,
            ) {
                Ok(hits) => {
                    self.data_status = format!("Found {} matching cells.", hits.len());
                    self.data_hits = hits;
                }
                Err(error) => self.data_status = error.to_string(),
            },
            DataToolAction::ReplaceText => {
                let before = match data_tools::find_cells(
                    self.workbook.active_sheet(), &self.data_query, SearchMode::Values, false,
                ) {
                    Ok(hits) => hits.into_iter().map(|hit| (hit.address, hit.input)).collect(),
                    Err(error) => { self.data_status = error.to_string(); return; }
                };
                let addresses: Vec<String> = before.iter().map(|(address, _)| address.clone()).collect();
                if !self.authorize_cell_edit(sheet, &addresses) { return; }
                match data_tools::replace_text(
                    &mut self.workbook.sheets[sheet], &self.data_query, &self.data_replacement, false,
                ) {
                    Ok(count) => {
                        let changed = self.record_data_snapshot(sheet, before);
                        self.data_status = format!("Replaced text in {count} cells ({changed} undoable changes).");
                        self.data_hits.clear();
                    }
                    Err(error) => self.data_status = format!("Replace rejected: {error}"),
                }
            }
            DataToolAction::Transpose | DataToolAction::RemoveDuplicates | DataToolAction::Fill => {
                let before = match self.snapshot_range(&self.data_start, &self.data_end) {
                    Ok(snapshot) => snapshot,
                    Err(error) => { self.data_status = error; return; }
                };
                let addresses: Vec<String> = before.iter().map(|(address, _)| address.clone()).collect();
                if !self.authorize_cell_edit(sheet, &addresses) { return; }
                let result = match self.data_tool_action {
                    DataToolAction::Transpose => data_tools::transpose(&mut self.workbook.sheets[sheet], &self.data_start, &self.data_end),
                    DataToolAction::RemoveDuplicates => data_tools::remove_duplicate_rows(&mut self.workbook.sheets[sheet], &self.data_start, &self.data_end),
                    DataToolAction::Fill => data_tools::fill_range(
                        &mut self.workbook.sheets[sheet], &self.data_start, &self.data_end,
                        self.data_fill_direction, self.data_fill_mode,
                    ),
                    _ => unreachable!(),
                };
                match result {
                    Ok(count) => {
                        let changed = self.record_data_snapshot(sheet, before);
                        self.data_status = format!("Operation processed {count} items; {changed} cells changed.");
                        self.data_hits.clear();
                    }
                    Err(error) => self.data_status = format!("Operation rejected: {error}"),
                }
            }
            DataToolAction::SplitColumns => {
                let (first_row, _) = match parse_cell_address(&self.data_start) {
                    Some(value) => value,
                    None => { self.data_status = "Invalid source range start".into(); return; }
                };
                let (last_row, _) = match parse_cell_address(&self.data_end) {
                    Some(value) => value,
                    None => { self.data_status = "Invalid source range end".into(); return; }
                };
                if self.data_delimiter.is_empty() || self.data_delimiter.len() > 64 {
                    self.data_status = "Delimiter must contain between 1 and 64 bytes.".into();
                    return;
                }
                let first = first_row.min(last_row);
                let last = first_row.max(last_row);
                if last.saturating_sub(first) as usize + 1 > crate::data_tools::MAX_DATA_OPERATION_CELLS {
                    self.data_status = "Split range exceeds the 10,000-row limit.".into();
                    return;
                }
                let mut max_parts = 0usize;
                for row in first..=last {
                    let source = cell_address(row, self.data_source_column);
                    if let Ok(CellInput::Text(value)) = self.workbook.sheets[sheet].input(&source) {
                        max_parts = max_parts.max(value.split(&self.data_delimiter).count());
                    }
                }
                if max_parts == 0 {
                    self.data_status = "No delimited text was found in the source column.".into();
                    return;
                }
                let last_column = match self.data_destination_column.checked_add(max_parts as u32 - 1) {
                    Some(value) if value <= 16_384 => value,
                    _ => { self.data_status = "Split destination exceeds worksheet bounds".into(); return; }
                };
                let before = match self.snapshot_range(
                    &cell_address(first, self.data_destination_column.min(self.data_source_column)),
                    &cell_address(last, last_column.max(self.data_source_column)),
                ) {
                    Ok(snapshot) => snapshot,
                    Err(error) => { self.data_status = error; return; }
                };
                let addresses: Vec<String> = before.iter().map(|(address, _)| address.clone()).collect();
                if !self.authorize_cell_edit(sheet, &addresses) { return; }
                match data_tools::split_text_to_columns(
                    &mut self.workbook.sheets[sheet], self.data_source_column, first, last,
                    &self.data_delimiter, self.data_destination_column,
                ) {
                    Ok(count) => {
                        let changed = self.record_data_snapshot(sheet, before);
                        self.data_status = format!("Split {count} values into columns; {changed} cells changed.");
                        self.data_hits.clear();
                    }
                    Err(error) => self.data_status = format!("Split rejected: {error}"),
                }
            }
        }
    }



    fn import_csv(&mut self) {
        if self.dirty {
            self.status = "Save the workbook before replacing a worksheet with CSV data".into();
            return;
        }
        let Some(path) = rfd::FileDialog::new().add_filter("CSV files", &["csv"]).pick_file() else { return; };
        let name = self.workbook.active_sheet().name.clone();
        match crate::csv::import_csv(&path, &name) {
            Ok(sheet) => {
                let active = self.workbook.active_sheet;
                let imported_addresses: Vec<String> = sheet.populated_cell_addresses().collect();
                if !self.authorize_cell_edit(active, &imported_addresses) { return; }
                match self.workbook.replace_sheet(active, sheet) {
                    Ok(()) => {
                        self.undo.clear();
                        self.redo.clear();
                        self.formula_edit = self.input_text(self.selected_cell.0, self.selected_cell.1);
                        self.dirty = true;
                        self.status = format!("Imported {}", path.display());
                    }
                    Err(error) => self.status = format!("CSV import rejected: {error}"),
                }
            }
            Err(error) => self.status = format!("CSV import failed: {error}"),
        }
    }

    fn export_csv(&mut self) {
        if !self.authorize_cells_action(self.workbook.active_sheet, crate::workbook_protection::WorkbookAction::Export, &[]) { return; }
        let Some(path) = rfd::FileDialog::new().add_filter("CSV files", &["csv"])
            .set_file_name("Sheet.csv").save_file() else { return; };
        match crate::csv::export_csv(&self.workbook, &path) {
            Ok(()) => self.status = format!("Exported {}", path.display()),
            Err(error) => self.status = format!("CSV export failed: {error}"),
        }
    }

    fn process_autosave(&mut self, now_ms: u64) {
        let interval_ms = u64::from(self.settings.autosave_interval_seconds.clamp(15, 3600)) * 1000;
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
        match serde_json::to_vec(&self.workbook) {
            Ok(encoded) => {
                use std::hash::{Hash, Hasher};
                let mut hasher = std::collections::hash_map::DefaultHasher::new();
                encoded.hash(&mut hasher);
                let fingerprint = hasher.finish();
                if let Some(path) = self.current_path.clone() {
                    match self.recovery.write("sheets-active", &self.workbook) {
                        Ok(_) => match self.workbook.save_atomic(&path) {
                            Ok(()) => {
                                let _ = self.recovery.remove_document("sheets-active");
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
                    match self.recovery.write("sheets-active", &self.workbook) {
                        Ok(_) => {
                            self.last_recovery_fingerprint = Some(fingerprint);
                            self.status = "Recovery checkpoint saved · Use Save as to create a workbook file".into();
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
            rfd::FileDialog::new().add_filter("StrudelSheets workbook", &["sheets"])
                .set_file_name("Workbook.sheets").save_file()
        });
        let Some(path) = path else { return; };
        match self.workbook.save_atomic(&path) {
            Ok(()) => {
                self.current_path = Some(path.clone());
                self.dirty = owner_added;
                self.autosave.mark_clean();
                self.autosave_seen_dirty = false;
                let _ = self.recovery.remove_document("sheets-active");
                self.status = format!("Saved {}", path.display());
                self.record_recent(&path);
            }
            Err(error) => self.status = format!("Save failed: {error}"),
        }
    }

    fn open(&mut self) {
        if self.dirty {
            self.status = "Save the current workbook before opening another file".into();
            return;
        }
        let Some(path) = rfd::FileDialog::new().add_filter("StrudelSheets workbook", &["sheets"]).pick_file() else { return; };
        match Workbook::load(&path) {
            Ok(workbook) => {
                self.workbook = workbook;
                let owner_added = self.workbook.protection.grants().next().is_none();
                if owner_added { let _ = self.workbook.protection.bootstrap_owner("local-owner"); }
                self.undo.clear();
                self.redo.clear();
                self.current_path = Some(path.clone());
                self.selected_cell = (1, 1);
                self.formula_edit_address = "A1".into();
                self.formula_edit_sheet = self.workbook.active_sheet;
                self.formula_edit.clear();
                self.name_box = "A1".into();
                self.sheet_name_edit_index = self.workbook.active_sheet;
                self.sheet_name_edit = self.workbook.active_sheet().name.clone();
                self.dirty = owner_added;
                self.autosave.mark_clean();
                self.autosave_seen_dirty = false;
                self.last_recovery_fingerprint = None;
                let _ = self.recovery.remove_document("sheets-active");
                self.status = format!("Opened {}", path.display());
                self.record_recent(&path);
            }
            Err(error) => self.status = format!("Open failed: {error}"),
        }
    }

    fn open_recent(&mut self, path: PathBuf) {
        if self.dirty {
            self.status = "Save the current workbook before opening a recent file".into();
            return;
        }
        match Workbook::load(&path) {
            Ok(workbook) => {
                self.workbook = workbook;
                let owner_added = self.workbook.protection.grants().next().is_none();
                if owner_added { let _ = self.workbook.protection.bootstrap_owner("local-owner"); }
                self.undo.clear();
                self.redo.clear();
                self.current_path = Some(path.clone());
                self.selected_cell = (1, 1);
                self.formula_edit_address = "A1".into();
                self.formula_edit_sheet = self.workbook.active_sheet;
                self.formula_edit.clear();
                self.name_box = "A1".into();
                self.sheet_name_edit_index = self.workbook.active_sheet;
                self.sheet_name_edit = self.workbook.active_sheet().name.clone();
                self.dirty = false;
                self.autosave.mark_clean();
                self.autosave_seen_dirty = false;
                self.last_recovery_fingerprint = None;
                let _ = self.recovery.remove_document("sheets-active");
                self.status = format!("Opened {}", path.display());
                self.record_recent(&path);
            }
            Err(error) => self.status = format!("Could not open recent workbook: {error}"),
        }
    }

    fn clear_recent(&mut self) {
        self.recent.clear();
        if let Err(error) = self.recent.save_atomic(&self.recent_path) {
            self.status = format!("Could not clear recent files: {error}");
        } else {
            self.status = "Recent workbook history cleared".into();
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

    fn edit_cost(edit: &CellEdit) -> usize {
        fn input_cost(input: &CellInput) -> usize {
            std::mem::size_of::<CellInput>() + match input { CellInput::Text(value) | CellInput::Formula(value) => value.capacity(), _ => 0 }
        }
        edit.address.capacity() + input_cost(&edit.before) + input_cost(&edit.after) + std::mem::size_of::<CellEdit>()
    }

    const HISTORY_MAX_BYTES: usize = 8 * 1024 * 1024;

    fn trim_history(&mut self) {
        let mut bytes = self.undo.iter().map(Self::edit_cost).fold(0usize, usize::saturating_add);
        while !self.undo.is_empty() && (self.undo.len() > 500 || bytes > Self::HISTORY_MAX_BYTES) {
            let removed = self.undo.remove(0);
            bytes = bytes.saturating_sub(Self::edit_cost(&removed));
        }
        let mut redo_bytes = self.redo.iter().map(Self::edit_cost).fold(0usize, usize::saturating_add);
        while !self.redo.is_empty() && (self.redo.len() > 500 || redo_bytes > Self::HISTORY_MAX_BYTES) {
            let removed = self.redo.remove(0);
            redo_bytes = redo_bytes.saturating_sub(Self::edit_cost(&removed));
        }
    }

    fn set_input_inner(&mut self, row: u32, column: u32, text: String, trim: bool) {
        let address = cell_address(row, column);
        let sheet = self.workbook.active_sheet;
        if let Some(rule) = self.workbook.sheets[sheet].validation_rule(&address).ok().flatten() {
            let outcome = rule.evaluate(&text);
            if !outcome.accepted {
                self.status = outcome.message.map(|message| message.message)
                    .unwrap_or_else(|| "Value rejected by cell validation.".into());
                return;
            }
        }
        if !self.authorize_cell_edit(sheet, std::slice::from_ref(&address)) { return; }
        let input = parse_input(text);
        let before = self.workbook.sheets[sheet].input(&address).unwrap_or(CellInput::Blank);
        if before == input { return; }
        match self.workbook.set_cell(sheet, &address, input.clone()) {
            Ok(()) => {
                self.undo.push(CellEdit { sheet, address, before, after: input });
                self.redo.clear();
                if trim { self.trim_history(); }
                self.dirty = true;
            }
            Err(error) => self.status = error.to_string(),
        }
    }

    fn set_input(&mut self, row: u32, column: u32, text: String) {
        self.set_input_inner(row, column, text, true);
    }

    fn paste_tsv(&mut self, text: &str) {
        const MAX_PASTE_BYTES: usize = 4 * 1024 * 1024;
        if text.len() > MAX_PASTE_BYTES {
            self.status = "Paste rejected: clipboard data exceeds the 4 MiB safety limit".into();
            return;
        }
        let rows = parse_tsv(text);
        let cell_count: usize = rows.iter().map(Vec::len).sum();
        if cell_count == 0 { return; }
        let max_columns = rows.iter().map(Vec::len).max().unwrap_or(0);
        if cell_count > 10_000
            || self.selected_cell.0 as usize + rows.len().saturating_sub(1) > 1_000_000
            || self.selected_cell.1 as usize + max_columns.saturating_sub(1) > 16_384
        {
            self.status = "Paste rejected: clipboard range is outside the worksheet limits".into();
            return;
        }

        // Parse and validate the whole clipboard batch before mutating the
        // workbook. Formula dependants are invalidated once for the complete
        // range, and undo entries are appended in one bounded pass.
        let start_row = self.selected_cell.0;
        let start_column = self.selected_cell.1;
        let sheet_index = self.workbook.active_sheet;
        let mut writes = Vec::with_capacity(cell_count);
        let mut edits = Vec::with_capacity(cell_count);
        for (row_offset, row) in rows.into_iter().enumerate() {
            for (column_offset, value) in row.into_iter().enumerate() {
                let address = cell_address(
                    start_row + row_offset as u32,
                    start_column + column_offset as u32,
                );
                if let Some(rule) = self.workbook.sheets[sheet_index].validation_rule(&address).ok().flatten() {
                    if !rule.evaluate(&value).accepted {
                        self.status = format!("Paste rejected: {address} does not satisfy its validation rule.");
                        return;
                    }
                }
                let after = parse_input(value);
                let before = self.workbook.sheets[sheet_index]
                    .input(&address).unwrap_or(CellInput::Blank);
                if before != after {
                    writes.push((address.clone(), after.clone()));
                    edits.push(CellEdit { sheet: sheet_index, address, before, after });
                }
            }
        }
        let addresses: Vec<String> = writes.iter().map(|(address, _)| address.clone()).collect();
        if !self.authorize_cell_edit(sheet_index, &addresses) { return; }
        match self.workbook.set_many(sheet_index, writes) {
            Ok(changed) => {
                self.undo.extend(edits);
                self.redo.clear();
                self.trim_history();
                self.dirty |= changed > 0;
                self.status = format!("Pasted {changed} changed cells");
            }
            Err(error) => self.status = format!("Paste rejected: {error}"),
        }
    }

    fn undo_edit(&mut self) {
        if let Some(edit) = self.undo.pop() {
            if !self.authorize_cell_edit(edit.sheet, std::slice::from_ref(&edit.address)) {
                self.undo.push(edit);
                return;
            }
            if self.workbook.set_cell(edit.sheet, &edit.address, edit.before.clone()).is_ok() {
                self.redo.push(edit);
                self.dirty = true;
            }
        }
    }

    fn redo_edit(&mut self) {
        if let Some(edit) = self.redo.pop() {
            if !self.authorize_cell_edit(edit.sheet, std::slice::from_ref(&edit.address)) {
                self.redo.push(edit);
                return;
            }
            if self.workbook.set_cell(edit.sheet, &edit.address, edit.after.clone()).is_ok() {
                self.undo.push(edit);
                self.dirty = true;
            }
        }
    }

    fn cell_value_label(&self) -> String {
        match self.workbook.active_sheet().value(&self.address()) {
            Ok(CellValue::Number(value)) => {
                let format = self.workbook.active_sheet().format(&self.address()).unwrap_or_default().number_format;
                format_cell_number(value, format)
            },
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
        if office_ui::should_suspend_background_work(ctx) {
            return;
        }
        let accent = office_ui::AppKind::Sheets.accent_color();
        let title = self.current_path.as_ref().and_then(|path| path.file_name()).and_then(|name| name.to_str()).unwrap_or("Untitled workbook");
        egui::TopBottomPanel::top("sheets_title").show(ctx, |ui| {
            ui.horizontal(|ui| {
                office_ui::design_system::product_identity(
                    ui,
                    office_ui::design_system::Product::Sheets,
                    title,
                    self.dirty,
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    egui::ComboBox::from_id_salt("sheets_theme")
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

        self.settings.language = self.locale;
        if self.settings.language != self.persisted_language || self.settings.theme != self.persisted_theme {
            if let Err(error) = office_ui::runtime::save_settings(&self.settings_path, &self.settings) {
                self.status = format!("Could not save settings: {error}");
            }
            self.persisted_language = self.settings.language;
            self.persisted_theme = self.settings.theme;
            office_ui::apply_theme_mode(ctx, self.settings.theme);
            office_ui::apply_theme(ctx, office_ui::AppKind::Sheets);
        }

        egui::TopBottomPanel::top("sheets_toolbar").show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                if ui.button("Open").clicked() { self.open(); }
                egui::ComboBox::from_id_salt("recent_workbooks").selected_text("Recent")
                    .show_ui(ui, |ui| {
                        for entry in self.recent.entries.clone() {
                            if ui.selectable_label(false, entry.display_name()).clicked() {
                                self.open_recent(entry.path);
                            }
                        }
                        if self.recent.entries.is_empty() { ui.label("No recent workbooks"); }
                        if ui.button("Clear history").clicked() { self.clear_recent(); }
                    });
                if ui.button("Import CSV").clicked() { self.import_csv(); }
                if ui.button("Export CSV").clicked() { self.export_csv(); }
                if ui.button("Chart builder").clicked() { self.chart_open = true; }
                if ui.button("Data tools").clicked() { self.data_tools_open = true; }
                if ui.button("Table view").clicked() { self.table_open = true; self.build_table_view(); }
                if ui.button("Pivot table").clicked() { self.pivot_open = true; self.build_pivot_table(); }
                if ui.button("Conditional formatting").clicked() { self.conditional_open = true; }
                if ui.button("Audit").clicked() { self.audit_open = true; }
                if ui.button("Validation").clicked() { self.validation_open = true; }
                if ui.button("Protection").clicked() { self.protection_open = true; }
                if ui.button("Save").clicked() { self.save(false); }
                if ui.button("Save as").clicked() { self.save(true); }
                if ui.add_enabled(!self.undo.is_empty(), egui::Button::new("Undo")).clicked() { self.undo_edit(); }
                if ui.add_enabled(!self.redo.is_empty(), egui::Button::new("Redo")).clicked() { self.redo_edit(); }
                if ui.button("Add sheet").clicked() {
                    if !self.authorize_cells_action(self.workbook.active_sheet, crate::workbook_protection::WorkbookAction::InsertSheets, &[]) { return; }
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
                if self.sheet_name_edit_index != self.workbook.active_sheet {
                    self.sheet_name_edit_index = self.workbook.active_sheet;
                    self.sheet_name_edit = self.workbook.active_sheet().name.clone();
                }
                ui.add_sized([130.0, 24.0], egui::TextEdit::singleline(&mut self.sheet_name_edit).hint_text("Sheet name"));
                if ui.button("Rename").clicked() {
                    let active_index = self.workbook.active_sheet;
                    if !self.authorize_cells_action(active_index, crate::workbook_protection::WorkbookAction::RenameSheets, &[]) { return; }
                    match self.workbook.rename_sheet(active_index, self.sheet_name_edit.clone()) {
                        Ok(()) => { self.dirty = true; self.status = "Worksheet renamed".into(); }
                        Err(error) => self.status = error.to_string(),
                    }
                }
                if ui.button("Remove sheet").clicked() {
                    let active_index = self.workbook.active_sheet;
                    if !self.authorize_cells_action(active_index, crate::workbook_protection::WorkbookAction::DeleteSheets, &[]) { return; }
                    match self.workbook.remove_sheet(active_index) {
                        Ok(()) => {
                            self.undo.clear();
                            self.redo.clear();
                            self.sheet_name_edit_index = self.workbook.active_sheet;
                            self.sheet_name_edit = self.workbook.active_sheet().name.clone();
                            self.dirty = true;
                            self.status = "Worksheet removed".into();
                        }
                        Err(error) => self.status = error.to_string(),
                    }
                }
            });
            ui.separator();
            ui.horizontal(|ui| {
                let name_response = ui.add_sized([72.0, 26.0], egui::TextEdit::singleline(&mut self.name_box).hint_text("A1"));
                if name_response.lost_focus() {
                    match parse_cell_address(&self.name_box) {
                        Some((row, column)) => {
                            self.selected_cell = (row, column);
                            self.formula_edit_address = self.address();
                            self.formula_edit_sheet = self.workbook.active_sheet;
                            self.formula_edit = self.input_text(row, column);
                            self.name_box = self.address();
                        }
                        None => self.status = "Invalid cell address".into(),
                    }
                }
                ui.separator();
                ui.label("fx");
                let formula_response = ui.add_sized([360.0, 26.0], egui::TextEdit::singleline(&mut self.formula_edit).hint_text("Enter a value or formula…"));
                if formula_response.changed() || formula_response.lost_focus() {
                    self.set_input(self.selected_cell.0, self.selected_cell.1, self.formula_edit.clone());
                    self.formula_edit = self.input_text(self.selected_cell.0, self.selected_cell.1);
                }
                ui.separator();
                ui.label(egui::RichText::new(self.cell_value_label()).color(accent).strong());
            });
            ui.label(egui::RichText::new("Functions: SUM · AVERAGE · MIN · MAX · COUNT · MEDIAN · PRODUCT · ABS · INT · MOD · ROUND · SQRT · POWER").weak().small());
            let selected_address = self.address();
            let mut cell_format = self.workbook.active_sheet().format(&selected_address).unwrap_or_default();
            let mut style_changed = false;
            ui.horizontal_wrapped(|ui| {
                ui.label(egui::RichText::new("Cell format").strong().small());
                style_changed |= ui.checkbox(&mut cell_format.bold, "Bold").changed();
                style_changed |= ui.checkbox(&mut cell_format.italic, "Italic").changed();
                style_changed |= ui.checkbox(&mut cell_format.underline, "Underline").changed();
                egui::ComboBox::from_id_salt("cell_number_format")
                    .selected_text(match cell_format.number_format {
                        NumberFormat::General => "General", NumberFormat::Integer => "Integer",
                        NumberFormat::Decimal2 => "2 decimals", NumberFormat::Percent => "Percent",
                        NumberFormat::Currency => "Currency",
                    })
                    .show_ui(ui, |ui| {
                        style_changed |= ui.selectable_value(&mut cell_format.number_format, NumberFormat::General, "General").changed();
                        style_changed |= ui.selectable_value(&mut cell_format.number_format, NumberFormat::Integer, "Integer").changed();
                        style_changed |= ui.selectable_value(&mut cell_format.number_format, NumberFormat::Decimal2, "2 decimals").changed();
                        style_changed |= ui.selectable_value(&mut cell_format.number_format, NumberFormat::Percent, "Percent").changed();
                        style_changed |= ui.selectable_value(&mut cell_format.number_format, NumberFormat::Currency, "Currency").changed();
                    });
                let mut text_color = cell_format.text_color.clone().unwrap_or_else(|| "#202020".into());
                let mut fill_color = cell_format.fill_color.clone().unwrap_or_else(|| "#FFFFFF".into());
                ui.label("Text");
                style_changed |= ui.add_sized([82.0, 22.0], egui::TextEdit::singleline(&mut text_color)).changed();
                ui.label("Fill");
                style_changed |= ui.add_sized([82.0, 22.0], egui::TextEdit::singleline(&mut fill_color)).changed();
                if style_changed {
                    cell_format.text_color = (!text_color.is_empty() && text_color != "#202020").then_some(text_color);
                    cell_format.fill_color = (!fill_color.is_empty() && fill_color != "#FFFFFF").then_some(fill_color);
                    let active_sheet = self.workbook.active_sheet;
                    if !self.authorize_cells_action(active_sheet, crate::workbook_protection::WorkbookAction::FormatCells, std::slice::from_ref(&selected_address)) {
                        return;
                    }
                    if let Err(error) = self.workbook.set_format(active_sheet, &selected_address, cell_format) {
                        self.status = error.to_string();
                    } else { self.dirty = true; self.status = format!("Formatting applied to {selected_address}"); }
                }
            });
            ui.horizontal_wrapped(|ui| {
                let row = self.selected_cell.0;
                let column = self.selected_cell.1;
                let mut row_height = self.workbook.active_sheet().row_height(row).unwrap_or(24.0);
                let mut column_width = self.workbook.active_sheet().column_width(column).unwrap_or(92.0);
                let mut row_hidden = self.workbook.active_sheet().is_row_hidden(row);
                let mut column_hidden = self.workbook.active_sheet().is_column_hidden(column);
                if ui.add(egui::Slider::new(&mut row_height, 8.0..=80.0).text(format!("Row {row} height"))).changed() {
                    let active_sheet = self.workbook.active_sheet;
                    if self.authorize_cells_action(active_sheet, crate::workbook_protection::WorkbookAction::FormatRows, &[]) {
                        if let Err(error) = self.workbook.set_row_height(active_sheet, row, row_height) { self.status = error.to_string(); } else { self.dirty = true; }
                    }
                }
                if ui.add(egui::Slider::new(&mut column_width, 40.0..=260.0).text(format!("Column {} width", column_name(column)))).changed() {
                    let active_sheet = self.workbook.active_sheet;
                    if self.authorize_cells_action(active_sheet, crate::workbook_protection::WorkbookAction::FormatColumns, &[]) {
                        if let Err(error) = self.workbook.set_column_width(active_sheet, column, column_width) { self.status = error.to_string(); } else { self.dirty = true; }
                    }
                }
                if ui.checkbox(&mut row_hidden, "Hide row").changed() {
                    let active_sheet = self.workbook.active_sheet;
                    if self.authorize_cells_action(active_sheet, crate::workbook_protection::WorkbookAction::FormatRows, &[]) {
                        if let Err(error) = self.workbook.set_row_hidden(active_sheet, row, row_hidden) { self.status = error.to_string(); } else { self.dirty = true; }
                    } else { row_hidden = !row_hidden; }
                }
                if ui.checkbox(&mut column_hidden, "Hide column").changed() {
                    let active_sheet = self.workbook.active_sheet;
                    if self.authorize_cells_action(active_sheet, crate::workbook_protection::WorkbookAction::FormatColumns, &[]) {
                        if let Err(error) = self.workbook.set_column_hidden(active_sheet, column, column_hidden) { self.status = error.to_string(); } else { self.dirty = true; }
                    } else { column_hidden = !column_hidden; }
                }
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("Workbook").strong());
                ui.label(egui::RichText::new("· Select a cell and type to edit. Formulas begin with =").weak().small());
            });
            let first_row = ((self.selected_cell.0 - 1) / 40) * 40 + 1;
            let last_row = first_row + 39;
            let first_column = ((self.selected_cell.1 - 1) / 12) * 12 + 1;
            let last_column = first_column + 11;
            ui.label(egui::RichText::new(format!("Rows {first_row}–{last_row} · Columns {}–{}", column_name(first_column), column_name(last_column))).weak().small());
            egui::ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| {
                egui::Grid::new("spreadsheet_grid").striped(true).min_col_width(92.0).show(ui, |ui| {
                    ui.label("");
                    for column in first_column..=last_column {
                        if !self.workbook.active_sheet().is_column_hidden(column) {
                            ui.label(egui::RichText::new(column_name(column)).strong().color(accent));
                        }
                    }
                    ui.end_row();
                    for row in first_row..=last_row {
                        if self.workbook.active_sheet().is_row_hidden(row) { continue; }
                        ui.label(egui::RichText::new(row.to_string()).weak());
                        let row_height = self.workbook.active_sheet().row_height(row).unwrap_or(25.0);
                        for column in first_column..=last_column {
                            if self.workbook.active_sheet().is_column_hidden(column) { continue; }
                            let mut value = self.input_text(row, column);
                            let address = cell_address(row, column);
                            let mut format = self.workbook.active_sheet().format(&address).unwrap_or_default();
                            let coordinate = crate::workbook::CellCoord { row, column };
                            if format.fill_color.is_none() {
                                if let Some(table) = self.workbook.table_definitions().iter().find(|table| table.contains(self.workbook.active_sheet, row, column)) {
                                    let banded = match table.style {
                                        crate::workbook::TableStyle::Plain => false,
                                        crate::workbook::TableStyle::BandedRows => (row - table.first_row) % 2 == 1,
                                        crate::workbook::TableStyle::BandedColumns => (column - table.first_column) % 2 == 1,
                                    };
                                    if banded { format.fill_color = Some(match table.style {
                                        crate::workbook::TableStyle::BandedRows => "#EEF4FF".into(),
                                        crate::workbook::TableStyle::BandedColumns => "#F2F6F8".into(),
                                        crate::workbook::TableStyle::Plain => unreachable!(),
                                    }); }
                                }
                            }
                            let input = self.workbook.active_sheet().input(&address).unwrap_or(CellInput::Blank);
                            // Avoid formula evaluation for ordinary cells and for rules that
                            // can decide from the raw input alone. This keeps the visible grid
                            // cheap when workbooks contain many formulas but few conditional rules.
                            let needs_formula_value = self.workbook.conditional_formats.rules.iter().any(|rule| {
                                rule.enabled
                                    && rule.sheet_index == self.workbook.active_sheet
                                    && rule.range.contains(coordinate)
                                    && matches!(&rule.condition,
                                        crate::conditional_formatting::ConditionalCondition::Numeric { .. }
                                        | crate::conditional_formatting::ConditionalCondition::Text { .. })
                                    && matches!(&input, CellInput::Formula(_))
                            });
                            let calculated = if needs_formula_value {
                                self.workbook.active_sheet().value(&address).ok()
                            } else {
                                None
                            };
                            let overlay = self.workbook.conditional_formats.evaluate(
                                self.workbook.active_sheet, coordinate, &input, calculated.as_ref(),
                                &crate::conditional_formatting::ConditionalContext::default(),
                            );
                            if overlay.text_color.is_some() { format.text_color = overlay.text_color; }
                            if overlay.fill_color.is_some() { format.fill_color = overlay.fill_color; }
                            if overlay.bold == Some(true) { format.bold = true; }
                            if overlay.italic == Some(true) { format.italic = true; }
                            if overlay.underline == Some(true) { format.underline = true; }
                            let mut editor = egui::TextEdit::singleline(&mut value);
                            if let Some(color) = format.text_color.as_deref() { editor = editor.text_color(parse_hex_color(color).unwrap_or(egui::Color32::DARK_GRAY)); }
                            if let Some(color) = format.fill_color.as_deref() { editor = editor.background_color(parse_hex_color(color).unwrap_or(egui::Color32::WHITE)); }
                            let width = self.workbook.active_sheet().column_width(column).unwrap_or(92.0);
                            let response = ui.add_sized([width, row_height], editor);
                            if response.has_focus() || response.clicked() { self.selected_cell = (row, column); }
                            if response.changed() { self.set_input(row, column, value); }
                        }
                        ui.end_row();
                    }
                });
            });
        });



        if self.chart_open {
            let mut chart_open = self.chart_open;
            egui::Window::new("Chart builder")
                .open(&mut chart_open)
                .default_width(820.0)
                .resizable(true)
                .show(ctx, |ui| {
                    ui.label("Create a chart from the active worksheet. Source cells remain unchanged.");
                    ui.horizontal_wrapped(|ui| {
                        ui.label("Title");
                        ui.add_sized([180.0, 24.0], egui::TextEdit::singleline(&mut self.chart_title));
                        ui.label("Type");
                        egui::ComboBox::from_id_salt("chart_kind")
                            .selected_text(match self.chart_kind {
                                ChartKind::Column => "Column",
                                ChartKind::Bar => "Bar",
                                ChartKind::Line => "Line",
                                ChartKind::Area => "Area",
                                ChartKind::Scatter => "Scatter",
                                ChartKind::Pie => "Pie",
                            })
                            .show_ui(ui, |ui| {
                                ui.selectable_value(&mut self.chart_kind, ChartKind::Column, "Column");
                                ui.selectable_value(&mut self.chart_kind, ChartKind::Bar, "Bar");
                                ui.selectable_value(&mut self.chart_kind, ChartKind::Line, "Line");
                                ui.selectable_value(&mut self.chart_kind, ChartKind::Area, "Area");
                                ui.selectable_value(&mut self.chart_kind, ChartKind::Scatter, "Scatter");
                                ui.selectable_value(&mut self.chart_kind, ChartKind::Pie, "Pie");
                            });
                    });
                    ui.horizontal_wrapped(|ui| {
                        ui.add(egui::DragValue::new(&mut self.chart_first_row).range(1..=1_000_000).prefix("First row "));
                        ui.add(egui::DragValue::new(&mut self.chart_last_row).range(1..=1_000_000).prefix("Last row "));
                        ui.add(egui::DragValue::new(&mut self.chart_category_column).range(1..=16_384).prefix("Category column "));
                        ui.add(egui::DragValue::new(&mut self.chart_value_column).range(1..=16_384).prefix("Value column "));
                        ui.checkbox(&mut self.chart_has_header, "First row contains headers");
                    });
                    ui.horizontal(|ui| {
                        if ui.button("Generate chart").clicked() {
                            let range = ChartRange {
                                category_column: self.chart_category_column,
                                value_columns: vec![self.chart_value_column],
                                first_row: self.chart_first_row,
                                last_row: self.chart_last_row,
                                header_row: self.chart_has_header.then_some(self.chart_first_row),
                                x_value_column: None,
                            };
                            let result = ChartData::from_worksheet(
                                self.workbook.active_sheet(),
                                &range,
                                self.chart_kind,
                                self.chart_title.clone(),
                            ).and_then(|data| {
                                ChartScene::build(&data, ChartStyle::default())
                                    .map(|scene| (data, scene))
                            });
                            match result {
                                Ok((data, scene)) => {
                                    self.chart_data = Some(data);
                                    self.chart_scene = Some(scene);
                                    self.chart_status = "Chart generated from the current worksheet values.".into();
                                }
                                Err(error) => {
                                    self.chart_scene = None;
                                    self.chart_data = None;
                                    self.chart_status = format!("Could not generate chart: {error}");
                                }
                            }
                        }
                        if ui.button("Clear chart").clicked() {
                            self.chart_data = None;
                            self.chart_scene = None;
                            self.chart_status = "Chart cleared.".into();
                        }
                    });
                    ui.label(egui::RichText::new(&self.chart_status).weak());
                    if let Some(data) = &self.chart_data {
                        ui.separator();
                        for series in &data.series {
                            let values = series.points.iter().map(|point| point.y).collect::<Vec<_>>();
                            if let Ok(stats) = crate::statistics::analyze(&values) {
                                ui.label(format!(
                                    "{} · {} points · mean {} · median {} · min {} · max {} · σ {}",
                                    series.name, stats.count, format_number(stats.mean),
                                    format_number(stats.median), format_number(stats.minimum),
                                    format_number(stats.maximum), format_number(stats.standard_deviation),
                                ));
                            }
                        }
                    }
                    if let Some(scene) = &self.chart_scene {
                        ui.separator();
                        egui::ScrollArea::both().max_height(520.0).show(ui, |ui| {
                            let (rect, _) = ui.allocate_exact_size(
                                egui::vec2(scene.width, scene.height),
                                egui::Sense::hover(),
                            );
                            scene.paint(ui.painter(), rect.min);
                        });
                    }
                });
            self.chart_open = chart_open;
        }


        if self.data_tools_open {
            let mut data_tools_open = self.data_tools_open;
            egui::Window::new("Data tools")
                .open(&mut data_tools_open)
                .default_width(620.0)
                .resizable(true)
                .show(ctx, |ui| {
                    ui.label("Bounded worksheet operations. Successful changes are added to the cell undo history.");
                    egui::ComboBox::from_id_salt("data_tool_action")
                        .selected_text(match self.data_tool_action {
                            DataToolAction::Find => "Find cells",
                            DataToolAction::ReplaceText => "Replace text",
                            DataToolAction::Transpose => "Transpose range",
                            DataToolAction::RemoveDuplicates => "Remove duplicate rows",
                            DataToolAction::Fill => "Fill range",
                            DataToolAction::SplitColumns => "Split text to columns",
                        })
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.data_tool_action, DataToolAction::Find, "Find cells");
                            ui.selectable_value(&mut self.data_tool_action, DataToolAction::ReplaceText, "Replace text");
                            ui.selectable_value(&mut self.data_tool_action, DataToolAction::Transpose, "Transpose range");
                            ui.selectable_value(&mut self.data_tool_action, DataToolAction::RemoveDuplicates, "Remove duplicate rows");
                            ui.selectable_value(&mut self.data_tool_action, DataToolAction::Fill, "Fill range");
                            ui.selectable_value(&mut self.data_tool_action, DataToolAction::SplitColumns, "Split text to columns");
                        });
                    match self.data_tool_action {
                        DataToolAction::Find | DataToolAction::ReplaceText => {
                            ui.horizontal(|ui| {
                                ui.label("Find");
                                ui.add_sized([180.0, 24.0], egui::TextEdit::singleline(&mut self.data_query));
                                if self.data_tool_action == DataToolAction::ReplaceText {
                                    ui.label("Replace");
                                    ui.add_sized([180.0, 24.0], egui::TextEdit::singleline(&mut self.data_replacement));
                                }
                            });
                        }
                        DataToolAction::SplitColumns => {
                            ui.horizontal(|ui| {
                                ui.add(egui::DragValue::new(&mut self.data_source_column).range(1..=16_384).prefix("Source column "));
                                ui.add(egui::DragValue::new(&mut self.data_destination_column).range(1..=16_384).prefix("Destination column "));
                                ui.label("Delimiter");
                                ui.add_sized([72.0, 24.0], egui::TextEdit::singleline(&mut self.data_delimiter));
                            });
                            ui.horizontal(|ui| {
                                ui.label("Rows");
                                ui.add_sized([80.0, 24.0], egui::TextEdit::singleline(&mut self.data_start));
                                ui.label("to");
                                ui.add_sized([80.0, 24.0], egui::TextEdit::singleline(&mut self.data_end));
                            });
                        }
                        _ => {
                            ui.horizontal(|ui| {
                                ui.label("Range");
                                ui.add_sized([100.0, 24.0], egui::TextEdit::singleline(&mut self.data_start));
                                ui.label("to");
                                ui.add_sized([100.0, 24.0], egui::TextEdit::singleline(&mut self.data_end));
                            });
                            if self.data_tool_action == DataToolAction::Fill {
                                ui.horizontal(|ui| {
                                    egui::ComboBox::from_id_salt("fill_direction")
                                        .selected_text(match self.data_fill_direction { crate::data_tools::FillDirection::Down => "Down", crate::data_tools::FillDirection::Right => "Right" })
                                        .show_ui(ui, |ui| {
                                            ui.selectable_value(&mut self.data_fill_direction, crate::data_tools::FillDirection::Down, "Down");
                                            ui.selectable_value(&mut self.data_fill_direction, crate::data_tools::FillDirection::Right, "Right");
                                        });
                                    egui::ComboBox::from_id_salt("fill_mode")
                                        .selected_text(match self.data_fill_mode { crate::data_tools::FillMode::Copy => "Copy", crate::data_tools::FillMode::LinearSeries => "Linear series" })
                                        .show_ui(ui, |ui| {
                                            ui.selectable_value(&mut self.data_fill_mode, crate::data_tools::FillMode::Copy, "Copy");
                                            ui.selectable_value(&mut self.data_fill_mode, crate::data_tools::FillMode::LinearSeries, "Linear series");
                                        });
                                });
                            }
                        }
                    }
                    ui.horizontal(|ui| {
                        if ui.button("Run operation").clicked() { self.run_data_tool(); }
                        if ui.button("Clear results").clicked() { self.data_hits.clear(); self.data_status = "Results cleared.".into(); }
                    });
                    ui.label(egui::RichText::new(&self.data_status).weak());
                    if !self.data_hits.is_empty() {
                        ui.separator();
                        ui.label(format!("{} matching cells (showing at most 50):", self.data_hits.len()));
                        egui::ScrollArea::vertical().max_height(240.0).show(ui, |ui| {
                            for hit in self.data_hits.iter().take(50) {
                                if ui.selectable_label(false, format!("{}  ·  {}", hit.address, hit.display)).clicked() {
                                    if let Some((row, column)) = parse_cell_address(&hit.address) {
                                        self.selected_cell = (row, column);
                                        self.formula_edit = self.input_text(row, column);
                                        self.name_box = hit.address.clone();
                                    }
                                }
                            }
                        });
                    }
                });
            self.data_tools_open = data_tools_open;
        }


        if self.conditional_open {
            let mut open = self.conditional_open;
            egui::Window::new("Conditional formatting")
                .open(&mut open)
                .default_width(760.0)
                .resizable(true)
                .show(ctx, |ui| {
                    ui.label("Rules are evaluated in priority order and change cell appearance without modifying source values.");
                    ui.horizontal_wrapped(|ui| {
                        ui.label("Range");
                        ui.add_sized([85.0, 24.0], egui::TextEdit::singleline(&mut self.conditional_start));
                        ui.label("to");
                        ui.add_sized([85.0, 24.0], egui::TextEdit::singleline(&mut self.conditional_end));
                        ui.label("Condition");
                        egui::ComboBox::from_id_salt("conditional_rule_kind")
                            .selected_text(match self.conditional_kind {
                                ConditionalEditorKind::GreaterOrEqual => "Number ≥",
                                ConditionalEditorKind::LessThan => "Number <",
                                ConditionalEditorKind::Equal => "Number =",
                                ConditionalEditorKind::TextContains => "Text contains",
                                ConditionalEditorKind::Blank => "Is blank",
                            })
                            .show_ui(ui, |ui| {
                                ui.selectable_value(&mut self.conditional_kind, ConditionalEditorKind::GreaterOrEqual, "Number ≥");
                                ui.selectable_value(&mut self.conditional_kind, ConditionalEditorKind::LessThan, "Number <");
                                ui.selectable_value(&mut self.conditional_kind, ConditionalEditorKind::Equal, "Number =");
                                ui.selectable_value(&mut self.conditional_kind, ConditionalEditorKind::TextContains, "Text contains");
                                ui.selectable_value(&mut self.conditional_kind, ConditionalEditorKind::Blank, "Is blank");
                            });
                    });
                    ui.horizontal_wrapped(|ui| {
                        match self.conditional_kind {
                            ConditionalEditorKind::GreaterOrEqual | ConditionalEditorKind::LessThan | ConditionalEditorKind::Equal => {
                                ui.label("Value");
                                ui.add_sized([90.0, 24.0], egui::TextEdit::singleline(&mut self.conditional_threshold));
                            }
                            ConditionalEditorKind::TextContains => {
                                ui.label("Text");
                                ui.add_sized([160.0, 24.0], egui::TextEdit::singleline(&mut self.conditional_pattern));
                            }
                            ConditionalEditorKind::Blank => { ui.label("Matches empty cells"); }
                        }
                        ui.label("Fill");
                        ui.add_sized([90.0, 24.0], egui::TextEdit::singleline(&mut self.conditional_fill));
                        ui.checkbox(&mut self.conditional_bold, "Bold");
                        if ui.button("Add rule").clicked() { self.add_conditional_rule(); }
                    });
                    ui.separator();
                    ui.label(format!("{} saved rule(s)", self.workbook.conditional_format_rules().len()));
                    let rules = self.workbook.conditional_format_rules().to_vec();
                    egui::ScrollArea::vertical().max_height(280.0).show(ui, |ui| {
                        for rule in rules {
                            ui.horizontal_wrapped(|ui| {
                                let range = format!("{}{}:{}{}", column_name(rule.range.first_column), rule.range.first_row, column_name(rule.range.last_column), rule.range.last_row);
                                ui.label(format!("#{}/P{} · {}", rule.id, rule.priority, range));
                                ui.label(match &rule.condition {
                                    crate::conditional_formatting::ConditionalCondition::Numeric { operator, first, .. } => format!("{operator:?} {first}"),
                                    crate::conditional_formatting::ConditionalCondition::Text { pattern, .. } => format!("Contains “{pattern}”"),
                                    crate::conditional_formatting::ConditionalCondition::Blank { is_blank: true } => "Is blank".into(),
                                    crate::conditional_formatting::ConditionalCondition::Blank { is_blank: false } => "Is not blank".into(),
                                    crate::conditional_formatting::ConditionalCondition::Duplicate => "Duplicate".into(),
                                    crate::conditional_formatting::ConditionalCondition::TopPercent { percent, highest } => format!("{} {percent}%", if *highest { "Top" } else { "Bottom" }),
                                });
                                if let Some(fill) = &rule.style.fill_color { ui.colored_label(parse_hex_color(fill).unwrap_or(egui::Color32::WHITE), fill); }
                                let mut enabled = rule.enabled;
                                if ui.checkbox(&mut enabled, "Enabled").changed() {
                                    if self.authorize_cells_action(self.workbook.active_sheet, crate::workbook_protection::WorkbookAction::ManageProtection, &[]) {
                                        match self.workbook.set_conditional_format_enabled(rule.id, enabled) {
                                            Ok(()) => self.dirty = true,
                                            Err(error) => self.conditional_status = error.to_string(),
                                        }
                                    }
                                }
                                if ui.button("Remove").clicked() { self.remove_conditional_rule(rule.id); }
                            });
                        }
                    });
                    ui.label(egui::RichText::new(&self.conditional_status).weak());
                    ui.label(egui::RichText::new("Rules are workbook-persisted. Duplicate and top/bottom-percent rules are supported by the model but are not yet exposed in this editor.").weak().small());
                });
            self.conditional_open = open;
        }

        if self.table_open {
            let mut table_open = self.table_open;
            egui::Window::new("Table view")
                .open(&mut table_open)
                .default_width(900.0)
                .resizable(true)
                .show(ctx, |ui| {
                    ui.label("A bounded, read-only view over the active worksheet. Sorting and filtering never rewrite source cells.");
                    ui.horizontal_wrapped(|ui| {
                        ui.label("Saved table");
                        let names: Vec<String> = self.workbook.table_definitions().iter().map(|table| table.name.clone()).collect();
                        egui::ComboBox::from_id_salt("saved_table_selector")
                            .selected_text(if self.table_selected_name.is_empty() { "Select…" } else { &self.table_selected_name })
                            .show_ui(ui, |ui| {
                                for name in &names {
                                    ui.selectable_value(&mut self.table_selected_name, name.clone(), name);
                                }
                            });
                        ui.add_sized([140.0, 24.0], egui::TextEdit::singleline(&mut self.table_name_edit).hint_text("Table name"));
                        egui::ComboBox::from_id_salt("saved_table_style")
                            .selected_text(match self.table_style {
                                crate::workbook::TableStyle::Plain => "Plain",
                                crate::workbook::TableStyle::BandedRows => "Banded rows",
                                crate::workbook::TableStyle::BandedColumns => "Banded columns",
                            })
                            .show_ui(ui, |ui| {
                                ui.selectable_value(&mut self.table_style, crate::workbook::TableStyle::Plain, "Plain");
                                ui.selectable_value(&mut self.table_style, crate::workbook::TableStyle::BandedRows, "Banded rows");
                                ui.selectable_value(&mut self.table_style, crate::workbook::TableStyle::BandedColumns, "Banded columns");
                            });
                        if ui.button("Save definition").clicked() { self.save_table_definition(); }
                        if ui.button("Load").clicked() { self.load_table_definition(); }
                        if ui.button("Remove").clicked() { self.remove_table_definition(); }
                    });
                    ui.label(format!("{} saved table definition(s) in this workbook.", self.workbook.table_definitions().len()));
                    ui.horizontal_wrapped(|ui| {
                        ui.add(egui::DragValue::new(&mut self.table_first_row).range(1..=1_000_000).prefix("First row "));
                        ui.add(egui::DragValue::new(&mut self.table_last_row).range(1..=1_000_000).prefix("Last row "));
                        ui.add(egui::DragValue::new(&mut self.table_first_column).range(1..=16_384).prefix("First column "));
                        ui.add(egui::DragValue::new(&mut self.table_last_column).range(1..=16_384).prefix("Last column "));
                        ui.checkbox(&mut self.table_has_header, "Header row");
                    });
                    ui.horizontal_wrapped(|ui| {
                        ui.add(egui::DragValue::new(&mut self.table_sort_column).range(0..=255).prefix("Sort column index "));
                        ui.checkbox(&mut self.table_sort_descending, "Descending");
                        ui.checkbox(&mut self.table_secondary_sort_enabled, "Then sort by");
                        ui.add(egui::DragValue::new(&mut self.table_secondary_sort_column).range(0..=255).prefix("Second column "));
                        ui.checkbox(&mut self.table_secondary_sort_descending, "Second descending");
                        ui.add(egui::DragValue::new(&mut self.table_filter_column).range(0..=255).prefix("Filter column index "));
                        ui.add_sized([180.0, 24.0], egui::TextEdit::singleline(&mut self.table_filter_text).hint_text("Contains…"));
                        egui::ComboBox::from_id_salt("table_filter_comparison")
                            .selected_text(match self.table_filter_comparison {
                                crate::table::Comparison::Contains => "Contains",
                                crate::table::Comparison::Equal => "Equals",
                                crate::table::Comparison::NotEqual => "Does not equal",
                                crate::table::Comparison::StartsWith => "Starts with",
                                crate::table::Comparison::EndsWith => "Ends with",
                                crate::table::Comparison::Less => "Less than",
                                crate::table::Comparison::LessOrEqual => "At most",
                                crate::table::Comparison::Greater => "Greater than",
                                crate::table::Comparison::GreaterOrEqual => "At least",
                            }).show_ui(ui, |ui| {
                                ui.selectable_value(&mut self.table_filter_comparison, crate::table::Comparison::Contains, "Contains");
                                ui.selectable_value(&mut self.table_filter_comparison, crate::table::Comparison::Equal, "Equals");
                                ui.selectable_value(&mut self.table_filter_comparison, crate::table::Comparison::NotEqual, "Does not equal");
                                ui.selectable_value(&mut self.table_filter_comparison, crate::table::Comparison::StartsWith, "Starts with");
                                ui.selectable_value(&mut self.table_filter_comparison, crate::table::Comparison::EndsWith, "Ends with");
                                ui.selectable_value(&mut self.table_filter_comparison, crate::table::Comparison::Less, "Less than");
                                ui.selectable_value(&mut self.table_filter_comparison, crate::table::Comparison::LessOrEqual, "At most");
                                ui.selectable_value(&mut self.table_filter_comparison, crate::table::Comparison::Greater, "Greater than");
                                ui.selectable_value(&mut self.table_filter_comparison, crate::table::Comparison::GreaterOrEqual, "At least");
                            });
                        if ui.button("Apply").clicked() { self.build_table_view(); }
                        if ui.button("Clear filter").clicked() { self.table_filter_text.clear(); self.table_second_filter_text.clear(); self.table_second_filter_enabled = false; self.build_table_view(); }
                    });
                    ui.horizontal_wrapped(|ui| {
                        ui.checkbox(&mut self.table_second_filter_enabled, "Add second condition");
                        ui.add(egui::DragValue::new(&mut self.table_second_filter_column).range(0..=255).prefix("Second filter column "));
                        ui.add_sized([150.0, 24.0], egui::TextEdit::singleline(&mut self.table_second_filter_text).hint_text("Second condition…"));
                        egui::ComboBox::from_id_salt("table_second_filter_comparison")
                            .selected_text(comparison_label(self.table_second_filter_comparison))
                            .show_ui(ui, |ui| {
                                for (comparison, label) in comparison_options() {
                                    ui.selectable_value(&mut self.table_second_filter_comparison, comparison, label);
                                }
                            });
                        egui::ComboBox::from_id_salt("table_filter_join")
                            .selected_text(if self.table_filter_join == crate::table::FilterJoin::All { "Match all (AND)" } else { "Match any (OR)" })
                            .show_ui(ui, |ui| {
                                ui.selectable_value(&mut self.table_filter_join, crate::table::FilterJoin::All, "Match all (AND)");
                                ui.selectable_value(&mut self.table_filter_join, crate::table::FilterJoin::Any, "Match any (OR)");
                            });
                        if ui.button("Apply conditions").clicked() { self.build_table_view(); }
                    });
                    ui.label(egui::RichText::new(&self.table_status).weak());
                    if let Some(snapshot) = &self.table_snapshot {
                        if !snapshot.headers.is_empty() {
                            ui.horizontal_wrapped(|ui| {
                                ui.label("Column summary");
                                ui.add(egui::DragValue::new(&mut self.table_summary_column).range(0..=snapshot.headers.len()-1));
                                ui.label(snapshot.headers.get(self.table_summary_column).map(String::as_str).unwrap_or("—"));
                                if let Ok(summary) = snapshot.summary(self.table_summary_column.min(snapshot.headers.len()-1)) {
                                    ui.label(format!("{} numbers · {} text · {} blank", summary.numeric, summary.text, summary.blank));
                                    ui.label(format!("Sum {}", format_number(summary.sum)));
                                    ui.label(format!("Average {}", summary.mean.map(format_number).unwrap_or_else(|| "—".into())));
                                    ui.label(format!("Min {}", summary.minimum.map(format_number).unwrap_or_else(|| "—".into())));
                                    ui.label(format!("Max {}", summary.maximum.map(format_number).unwrap_or_else(|| "—".into())));
                                }
                            });
                        }
                    }
                    if self.table_snapshot.is_some() && self.table_view.is_some() {
                        if ui.button("Export all filtered rows to new worksheet").clicked() {
                            self.export_table_view_to_sheet();
                        }
                    }
                    if let (Some(snapshot), Some(view)) = (&self.table_snapshot, &mut self.table_view) {
                        ui.horizontal(|ui| {
                            if ui.add_enabled(view.page > 0, egui::Button::new("Previous")).clicked() { view.previous_page(); }
                            ui.label(format!("Page {} of {}", view.page + 1, view.total_pages.max(1)));
                            if ui.add_enabled(view.page + 1 < view.total_pages, egui::Button::new("Next")).clicked() { view.next_page(); }
                        });
                        egui::ScrollArea::both().max_height(420.0).show(ui, |ui| {
                            egui::Grid::new("analysis_table_grid").striped(true).show(ui, |ui| {
                                for header in &snapshot.headers {
                                    ui.label(egui::RichText::new(header).strong());
                                }
                                ui.end_row();
                                for row_index in view.current_rows() {
                                    if let Some(row) = snapshot.rows.get(*row_index) {
                                        for value in &row.values {
                                            let display = match value {
                                                crate::table::FilterValue::Blank => String::new(),
                                                crate::table::FilterValue::Number(number) => format_number(*number),
                                                crate::table::FilterValue::Text(text) => text.clone(),
                                            };
                                            ui.label(display);
                                        }
                                        ui.end_row();
                                    }
                                }
                            });
                        });
                    }
                });
            self.table_open = table_open;
        }

        if self.pivot_open {
            let mut pivot_open = self.pivot_open;
            egui::Window::new("Pivot table").open(&mut pivot_open).default_width(760.0).resizable(true).show(ctx, |ui| {
                ui.label("Create a read-only grouped summary from a worksheet range. Source cells are never modified.");
                if !self.pivot_headers.is_empty() {
                    ui.label(egui::RichText::new("Field index mapping").strong().small());
                    ui.horizontal_wrapped(|ui| { for (index, header) in self.pivot_headers.iter().enumerate() { ui.label(format!("{index}: {header}")); } });
                }
                ui.horizontal_wrapped(|ui| {
                    ui.add(egui::DragValue::new(&mut self.pivot_first_row).range(1..=1_000_000).prefix("First row "));
                    ui.add(egui::DragValue::new(&mut self.pivot_last_row).range(1..=1_000_000).prefix("Last row "));
                    ui.add(egui::DragValue::new(&mut self.pivot_first_column).range(1..=16_384).prefix("First column "));
                    ui.add(egui::DragValue::new(&mut self.pivot_last_column).range(1..=16_384).prefix("Last column "));
                    ui.checkbox(&mut self.pivot_has_header, "Header row");
                });
                ui.horizontal_wrapped(|ui| {
                    ui.add(egui::DragValue::new(&mut self.pivot_row_field).range(0..=255).prefix("Row field index "));
                    ui.checkbox(&mut self.pivot_use_columns, "Group by column");
                    if self.pivot_use_columns { ui.add(egui::DragValue::new(&mut self.pivot_column_field).range(0..=255).prefix("Column field index ")); }
                });
                ui.horizontal_wrapped(|ui| {
                    ui.add(egui::DragValue::new(&mut self.pivot_value_field).range(0..=255).prefix("Value field index "));
                    ui.add(egui::DragValue::new(&mut self.pivot_filter_column).range(0..=255).prefix("Filter field index "));
                    ui.add_sized([140.0, 22.0], egui::TextEdit::singleline(&mut self.pivot_filter_text).hint_text("Contains filter"));
                    egui::ComboBox::from_id_salt("pivot_aggregation")
                        .selected_text(match self.pivot_aggregation {
                            crate::pivot::PivotAggregation::Sum => "Sum",
                            crate::pivot::PivotAggregation::Count => "Count",
                            crate::pivot::PivotAggregation::Average => "Average",
                            crate::pivot::PivotAggregation::Minimum => "Minimum",
                            crate::pivot::PivotAggregation::Maximum => "Maximum",
                            crate::pivot::PivotAggregation::Product => "Product",
                        }).show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.pivot_aggregation, crate::pivot::PivotAggregation::Sum, "Sum");
                            ui.selectable_value(&mut self.pivot_aggregation, crate::pivot::PivotAggregation::Count, "Count");
                            ui.selectable_value(&mut self.pivot_aggregation, crate::pivot::PivotAggregation::Average, "Average");
                            ui.selectable_value(&mut self.pivot_aggregation, crate::pivot::PivotAggregation::Minimum, "Minimum");
                            ui.selectable_value(&mut self.pivot_aggregation, crate::pivot::PivotAggregation::Maximum, "Maximum");
                            ui.selectable_value(&mut self.pivot_aggregation, crate::pivot::PivotAggregation::Product, "Product");
                        });
                    egui::ComboBox::from_id_salt("pivot_value_display")
                        .selected_text(match self.pivot_value_display {
                            crate::pivot::PivotValueDisplay::Raw => "Values",
                            crate::pivot::PivotValueDisplay::PercentOfRow => "% of row",
                            crate::pivot::PivotValueDisplay::PercentOfColumn => "% of column",
                            crate::pivot::PivotValueDisplay::PercentOfGrandTotal => "% of grand total",
                        }).show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.pivot_value_display, crate::pivot::PivotValueDisplay::Raw, "Values");
                            ui.selectable_value(&mut self.pivot_value_display, crate::pivot::PivotValueDisplay::PercentOfRow, "% of row");
                            ui.selectable_value(&mut self.pivot_value_display, crate::pivot::PivotValueDisplay::PercentOfColumn, "% of column");
                            ui.selectable_value(&mut self.pivot_value_display, crate::pivot::PivotValueDisplay::PercentOfGrandTotal, "% of grand total");
                        });
                    if ui.button("Build / refresh").clicked() { self.build_pivot_table(); }
                    if ui.button("Export raw results to new sheet").clicked() { self.export_pivot_to_sheet(); }
                });
                ui.label(egui::RichText::new(&self.pivot_status).weak());
                if let Some(pivot) = &self.pivot_result {
                    egui::ScrollArea::both().max_height(420.0).show(ui, |ui| {
                        egui::Grid::new("pivot_result_grid").striped(true).show(ui, |ui| {
                            ui.label(egui::RichText::new("Group").strong());
                            for label in &pivot.column_labels { ui.label(egui::RichText::new(label).strong()); }
                            ui.label(egui::RichText::new("Row total").strong());
                            ui.end_row();
                            for (row_index, row_label) in pivot.row_labels.iter().enumerate() {
                                ui.label(egui::RichText::new(row_label).strong());
                                for column_index in 0..pivot.column_count() {
                                    let value = pivot.displayed_value(row_index, column_index, self.pivot_value_display);
                                    let label = if self.pivot_value_display == crate::pivot::PivotValueDisplay::Raw {
                                        value.map(format_number)
                                    } else {
                                        value.map(|number| format!("{:.1}%", number * 100.0))
                                    };
                                    ui.label(label.unwrap_or_else(|| "—".into()));
                                }
                                ui.label(pivot.row_totals.get(row_index).and_then(|cell| cell.value).map(format_number).unwrap_or_else(|| "—".into()));
                                ui.end_row();
                            }
                            ui.label(egui::RichText::new("Column total").strong());
                            for index in 0..pivot.column_labels.len() {
                                ui.label(pivot.column_totals.get(index).and_then(|cell| cell.value).map(format_number).unwrap_or_else(|| "—".into()));
                            }
                            ui.label(pivot.grand_total.value.map(format_number).unwrap_or_else(|| "—".into()));
                            ui.end_row();
                        });
                    });
                    ui.label("Pivot results are a snapshot. Rebuild after changing source cells.");
                }
            });
            self.pivot_open = pivot_open;
        }

        if self.audit_open {
            let mut audit_open = self.audit_open;
            egui::Window::new("Workbook audit")
                .open(&mut audit_open)
                .default_width(760.0)
                .resizable(true)
                .show(ctx, |ui| {
                    ui.label("Inspect formulas and worksheet structure without changing workbook data.");
                    ui.horizontal_wrapped(|ui| {
                        ui.checkbox(&mut self.audit_options.check_formula_errors, "Formula errors");
                        ui.checkbox(&mut self.audit_options.check_inconsistent_formulas, "Inconsistent formulas");
                        ui.checkbox(&mut self.audit_options.check_duplicate_values, "Duplicate text");
                        ui.checkbox(&mut self.audit_options.check_blank_gaps, "Blank row gaps");
                    });
                    ui.horizontal_wrapped(|ui| {
                        ui.checkbox(&mut self.audit_options.check_external_references, "External references");
                        ui.checkbox(&mut self.audit_options.check_volatile_functions, "Volatile functions");
                        ui.checkbox(&mut self.audit_options.check_large_formulas, "Large formulas");
                        if ui.button("Run audit").clicked() { self.run_worksheet_audit(); }
                    });
                    if let Some(report) = &self.audit_report {
                        ui.separator();
                        ui.horizontal(|ui| {
                            ui.label(format!("{} cells checked", report.cells_checked));
                            ui.label(format!("{} formulas", report.formulas_checked));
                            ui.label(format!("{} errors", report.errors()));
                            ui.label(format!("{} warnings", report.warnings()));
                        });
                        egui::ScrollArea::vertical().max_height(440.0).show(ui, |ui| {
                            for issue in report.issues.iter().take(500) {
                                let color = match issue.severity {
                                    crate::audit::AuditSeverity::Error => egui::Color32::from_rgb(210, 65, 65),
                                    crate::audit::AuditSeverity::Warning => egui::Color32::from_rgb(190, 130, 35),
                                    crate::audit::AuditSeverity::Info => ui.visuals().text_color(),
                                };
                                ui.group(|ui| {
                                    ui.horizontal(|ui| {
                                        ui.label(egui::RichText::new(&issue.code).strong().color(color));
                                        if let Some(address) = &issue.address {
                                            if ui.link(address).clicked() {
                                                if let Some((row, column)) = parse_cell_address(address) {
                                                    self.selected_cell = (row, column);
                                                    self.formula_edit = self.input_text(row, column);
                                                    self.name_box = address.clone();
                                                }
                                            }
                                        }
                                    });
                                    ui.label(&issue.message);
                                    ui.label(egui::RichText::new(&issue.recommendation).weak().small());
                                });
                            }
                            if report.issues.len() > 500 {
                                ui.label(format!("Showing the first 500 of {} issues.", report.issues.len()));
                            }
                        });
                    } else {
                        ui.label("Run the audit to inspect this worksheet.");
                    }
                });
            self.audit_open = audit_open;
        }


        if self.protection_open {
            let mut protection_open = self.protection_open;
            egui::Window::new("Worksheet protection")
                .open(&mut protection_open)
                .default_width(480.0)
                .resizable(true)
                .show(ctx, |ui| {
                    let sheet_index = self.workbook.active_sheet;
                    let actor = self.protection_actor();
                    ui.label(format!("Worksheet: {}", self.workbook.active_sheet().name));
                    ui.label("Protection blocks edits in locked cells. It does not encrypt the workbook file.");
                    if let Some(principal) = actor {
                        let mut workbook_protected = self.workbook.protection.is_workbook_protected();
                        if ui.checkbox(&mut workbook_protected, "Protect workbook structure").changed() {
                            match self.workbook.protection.set_workbook_protected(workbook_protected, &principal) {
                                Ok(()) => {
                                    self.dirty = true;
                                    self.protection_status = if workbook_protected { "Workbook structure is protected.".into() } else { "Workbook structure protection disabled.".into() };
                                }
                                Err(error) => self.protection_status = error.to_string(),
                            }
                        }
                        ui.label("Workbook structure protection prevents non-owners from adding, removing or renaming worksheets.");
                        ui.separator();
                        let mut policy = self.workbook.protection.sheet_policy(sheet_index);
                        let mut changed = false;
                        changed |= ui.checkbox(&mut policy.enabled, "Protect this worksheet").changed();
                        changed |= ui.checkbox(&mut policy.locked_by_default, "Lock cells by default").changed();
                        ui.separator();
                        ui.label("Allowed operations while protected");
                        changed |= ui.checkbox(&mut policy.flags.format_cells, "Format cells").changed();
                        changed |= ui.checkbox(&mut policy.flags.format_rows, "Format rows (height / visibility)").changed();
                        changed |= ui.checkbox(&mut policy.flags.format_columns, "Format columns (width / visibility)").changed();
                        changed |= ui.checkbox(&mut policy.flags.insert_rows, "Insert rows").changed();
                        changed |= ui.checkbox(&mut policy.flags.delete_rows, "Delete rows").changed();
                        changed |= ui.checkbox(&mut policy.flags.insert_columns, "Insert columns").changed();
                        changed |= ui.checkbox(&mut policy.flags.delete_columns, "Delete columns").changed();
                        changed |= ui.checkbox(&mut policy.flags.sort, "Sort").changed();
                        changed |= ui.checkbox(&mut policy.flags.filter, "Filter").changed();
                        if changed {
                            match self.workbook.protection.configure_sheet(sheet_index, policy, &principal) {
                                Ok(()) => {
                                    self.dirty = true;
                                    self.protection_status = "Worksheet protection settings updated.".into();
                                }
                                Err(error) => self.protection_status = error.to_string(),
                            }
                        }
                        ui.separator();
                        let cell = crate::workbook::CellCoord {
                            row: self.selected_cell.0,
                            column: self.selected_cell.1,
                        };
                        let mut unlocked = self.workbook.protection.is_cell_unlocked(sheet_index, cell);
                        if ui.checkbox(&mut unlocked, format!("Allow edits in {}", self.address())).changed() {
                            match self.workbook.protection.set_cell_locked(sheet_index, cell, !unlocked, &principal) {
                                Ok(()) => {
                                    self.dirty = true;
                                    self.protection_status = format!("{} is now {}.", self.address(), if unlocked { "unlocked" } else { "locked" });
                                }
                                Err(error) => self.protection_status = error.to_string(),
                            }
                        }
                        ui.label(format!("Recorded protection events: {}", self.workbook.protection.audit_events().len()));
                    } else {
                        ui.colored_label(egui::Color32::RED, "No owner grant exists in this workbook. Protection controls are unavailable.");
                    }
                    ui.label(egui::RichText::new(&self.protection_status).weak());
                });
            self.protection_open = protection_open;
        }

        if self.validation_open {
            let mut validation_open = self.validation_open;
            egui::Window::new("Cell validation")
                .open(&mut validation_open)
                .default_width(560.0)
                .resizable(true)
                .show(ctx, |ui| {
                    ui.label(format!("Selected cell: {}", self.address()));
                    ui.label("Rules are stored in the workbook and enforced for direct edits and TSV paste.");
                    egui::ComboBox::from_id_salt("validation_kind")
                        .selected_text(match self.validation_kind {
                            ValidationEditorKind::Decimal => "Decimal range",
                            ValidationEditorKind::WholeNumber => "Whole number range",
                            ValidationEditorKind::List => "Allowed list",
                            ValidationEditorKind::TextContains => "Text must contain",
                            ValidationEditorKind::Any => "Allow any value",
                        })
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.validation_kind, ValidationEditorKind::Decimal, "Decimal range");
                            ui.selectable_value(&mut self.validation_kind, ValidationEditorKind::WholeNumber, "Whole number range");
                            ui.selectable_value(&mut self.validation_kind, ValidationEditorKind::List, "Allowed list");
                            ui.selectable_value(&mut self.validation_kind, ValidationEditorKind::TextContains, "Text must contain");
                            ui.selectable_value(&mut self.validation_kind, ValidationEditorKind::Any, "Allow any value");
                        });
                    match self.validation_kind {
                        ValidationEditorKind::Decimal | ValidationEditorKind::WholeNumber => {
                            ui.horizontal(|ui| {
                                ui.label("Minimum");
                                ui.add_sized([100.0, 24.0], egui::TextEdit::singleline(&mut self.validation_minimum));
                                ui.label("Maximum");
                                ui.add_sized([100.0, 24.0], egui::TextEdit::singleline(&mut self.validation_maximum));
                            });
                        }
                        ValidationEditorKind::List => {
                            ui.label("Comma-separated allowed values");
                            ui.add_sized([420.0, 24.0], egui::TextEdit::singleline(&mut self.validation_list));
                        }
                        ValidationEditorKind::TextContains => {
                            ui.label("Required text");
                            ui.add_sized([420.0, 24.0], egui::TextEdit::singleline(&mut self.validation_pattern));
                        }
                        ValidationEditorKind::Any => {
                            ui.label("Any non-empty or empty value is accepted.");
                        }
                    }
                    ui.horizontal(|ui| {
                        if ui.button("Apply to selected cell").clicked() { self.apply_cell_validation(); }
                        if ui.button("Clear rule").clicked() { self.clear_cell_validation(); }
                    });
                    if self.workbook.active_sheet().validation_rule(&self.address()).ok().flatten().is_some() {
                        ui.label(egui::RichText::new("A validation rule is active for this cell.").strong());
                    }
                    ui.label(egui::RichText::new(&self.validation_status).weak());
                });
            self.validation_open = validation_open;
        }

        let selected_address = self.address();
        if self.formula_edit_address != selected_address || self.formula_edit_sheet != self.workbook.active_sheet {
            self.formula_edit_address = selected_address.clone();
            self.formula_edit_sheet = self.workbook.active_sheet;
            self.name_box = selected_address;
            self.formula_edit = self.input_text(self.selected_cell.0, self.selected_cell.1);
        }

        if !ctx.wants_keyboard_input() {
            ctx.input(|input| {
                if input.key_pressed(egui::Key::ArrowUp) { self.selected_cell.0 = self.selected_cell.0.saturating_sub(1).max(1); }
                if input.key_pressed(egui::Key::ArrowDown) { self.selected_cell.0 = self.selected_cell.0.saturating_add(1).min(1_000_000); }
                if input.key_pressed(egui::Key::ArrowLeft) { self.selected_cell.1 = self.selected_cell.1.saturating_sub(1).max(1); }
                if input.key_pressed(egui::Key::ArrowRight) { self.selected_cell.1 = self.selected_cell.1.saturating_add(1).min(16_384); }
                if input.key_pressed(egui::Key::Tab) { self.selected_cell.1 = self.selected_cell.1.saturating_add(1).min(16_384); }
                if input.key_pressed(egui::Key::Enter) { self.selected_cell.0 = self.selected_cell.0.saturating_add(1).min(1_000_000); }
            });
        }

        if !ctx.wants_keyboard_input() {
            let events = ctx.input(|input| input.events.clone());
            for event in events {
                match event {
                    egui::Event::Copy => ctx.copy_text(self.input_text(self.selected_cell.0, self.selected_cell.1)),
                    egui::Event::Paste(text) => self.paste_tsv(&text),
                    _ => {}
                }
            }
        }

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
                self.status = "Save the current workbook before creating a new one".into();
            } else {
                self.workbook = Workbook::default();
                self.current_path = None;
                self.selected_cell = (1, 1);
                self.formula_edit.clear();
                self.formula_edit_address = "A1".into();
                self.formula_edit_sheet = 0;
                self.name_box = "A1".into();
                self.sheet_name_edit_index = 0;
                self.sheet_name_edit = "Sheet1".into();
                self.undo.clear();
                self.redo.clear();
                self.dirty = false;
                self.autosave.mark_clean();
                self.autosave_seen_dirty = false;
                self.last_recovery_fingerprint = None;
                let _ = self.recovery.remove_document("sheets-active");
                self.status = "New workbook".into();
            }
        }
        if undo_shortcut { self.undo_edit(); }
        if redo_shortcut { self.redo_edit(); }

        let now_ms = (ctx.input(|input| input.time).max(0.0) * 1000.0) as u64;
        self.process_autosave(now_ms);

        egui::TopBottomPanel::bottom("sheets_status").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(&self.status);
                ui.separator();
                ui.label(if self.dirty { "Unsaved changes" } else { "All changes saved" });
                ui.separator();
                ui.label(if self.settings.autosave_enabled { "Autosave on" } else { "Autosave off" });
                ui.separator();
                ui.label("Offline · Local file");
                ui.separator();
                ui.label(format!("Model ~{} KiB", self.workbook.estimated_heap_bytes() / 1024));
                ui.separator();
                ui.label(format!("Undo {} / 500", self.undo.len()));
            });
        });
    }
}


#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DataToolAction {
    Find,
    ReplaceText,
    Transpose,
    RemoveDuplicates,
    Fill,
    SplitColumns,
}


#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ValidationEditorKind {
    Decimal,
    WholeNumber,
    List,
    TextContains,
    Any,
}

fn make_validation_rule(
    kind: ValidationEditorKind,
    minimum: &str,
    maximum: &str,
    list: &str,
    pattern: &str,
) -> Result<crate::validation::ValidationRule, String> {
    use crate::validation::{BlankPolicy, NumberConstraint, TextConstraint as TextRule, ValidationRule};
    let blank = BlankPolicy::Reject;
    match kind {
        ValidationEditorKind::Decimal => {
            let minimum = minimum.trim().parse::<f64>().map_err(|_| "Minimum must be a finite number".to_owned())?;
            let maximum = maximum.trim().parse::<f64>().map_err(|_| "Maximum must be a finite number".to_owned())?;
            Ok(ValidationRule::Decimal { constraint: NumberConstraint::Between, minimum, maximum, blank })
        }
        ValidationEditorKind::WholeNumber => {
            let minimum = minimum.trim().parse::<i64>().map_err(|_| "Minimum must be a whole number".to_owned())?;
            let maximum = maximum.trim().parse::<i64>().map_err(|_| "Maximum must be a whole number".to_owned())?;
            Ok(ValidationRule::WholeNumber { constraint: NumberConstraint::Between, minimum, maximum, blank })
        }
        ValidationEditorKind::List => {
            let values = list.split(',').map(str::trim).filter(|value| !value.is_empty()).map(str::to_owned).collect::<Vec<_>>();
            Ok(ValidationRule::List { values, case_sensitive: false, allow_custom: false, blank })
        }
        ValidationEditorKind::TextContains => Ok(ValidationRule::Text {
            constraint: TextRule::Contains, pattern: pattern.to_owned(), case_sensitive: false, blank,
        }),
        ValidationEditorKind::Any => Ok(ValidationRule::Any { blank }),
    }
}

fn bounded_range_addresses(start: &str, end: &str) -> Result<Vec<String>, String> {
    let (first_row, first_column) = parse_cell_address(start).ok_or_else(|| "Invalid start address".to_owned())?;
    let (last_row, last_column) = parse_cell_address(end).ok_or_else(|| "Invalid end address".to_owned())?;
    let rows = first_row.abs_diff(last_row) as usize + 1;
    let columns = first_column.abs_diff(last_column) as usize + 1;
    let count = rows.checked_mul(columns).ok_or_else(|| "Range size overflow".to_owned())?;
    if count > crate::data_tools::MAX_DATA_OPERATION_CELLS {
        return Err("Operation exceeds the 10,000-cell undo snapshot limit".into());
    }
    let mut addresses = Vec::with_capacity(count);
    for row in first_row.min(last_row)..=first_row.max(last_row) {
        for column in first_column.min(last_column)..=first_column.max(last_column) {
            addresses.push(cell_address(row, column));
        }
    }
    Ok(addresses)
}

fn parse_cell_address(address: &str) -> Option<(u32, u32)> {
    crate::cell_address::parse_a1(address)
        .ok()
        .map(|(column, row)| (row, column))
}

fn parse_tsv(text: &str) -> Vec<Vec<String>> {
    text.trim_end_matches(|ch| ch == '\r' || ch == '\n')
        .split(|ch| ch == '\r' || ch == '\n')
        .filter(|line| !line.is_empty())
        .map(|line| line.split('\t').map(str::to_owned).collect())
        .collect()
}

fn parse_input(text: String) -> CellInput {
    if text.is_empty() { CellInput::Blank }
    else if text.starts_with('=') { CellInput::Formula(text) }
    else if let Ok(number) = text.parse::<f64>() { CellInput::Number(number) }
    else { CellInput::Text(text) }
}

fn column_name(column: u32) -> String {
    crate::cell_address::column_label(column)
        .expect("worksheet column is within supported A1 limits")
}
fn comparison_label(comparison: crate::table::Comparison) -> &'static str {
    match comparison {
        crate::table::Comparison::Contains => "Contains",
        crate::table::Comparison::Equal => "Equals",
        crate::table::Comparison::NotEqual => "Does not equal",
        crate::table::Comparison::StartsWith => "Starts with",
        crate::table::Comparison::EndsWith => "Ends with",
        crate::table::Comparison::Less => "Less than",
        crate::table::Comparison::LessOrEqual => "At most",
        crate::table::Comparison::Greater => "Greater than",
        crate::table::Comparison::GreaterOrEqual => "At least",
    }
}

fn comparison_options() -> [(crate::table::Comparison, &'static str); 9] {
    use crate::table::Comparison::*;
    [(Contains,"Contains"),(Equal,"Equals"),(NotEqual,"Does not equal"),(StartsWith,"Starts with"),(EndsWith,"Ends with"),(Less,"Less than"),(LessOrEqual,"At most"),(Greater,"Greater than"),(GreaterOrEqual,"At least")]
}

fn cell_address(row: u32, column: u32) -> String {
    crate::cell_address::format_a1(column, row)
        .expect("internal worksheet coordinates must stay within A1 limits")
}

fn parse_hex_color(value: &str) -> Option<egui::Color32> {
    let raw = value.strip_prefix("#")?;
    if raw.len() != 6 { return None; }
    let red = u8::from_str_radix(&raw[0..2], 16).ok()?;
    let green = u8::from_str_radix(&raw[2..4], 16).ok()?;
    let blue = u8::from_str_radix(&raw[4..6], 16).ok()?;
    Some(egui::Color32::from_rgb(red, green, blue))
}

fn format_cell_number(value: f64, format: NumberFormat) -> String {
    match format {
        NumberFormat::General => format_number(value),
        NumberFormat::Integer => format!("{value:.0}"),
        NumberFormat::Decimal2 => format!("{value:.2}"),
        NumberFormat::Percent => format!("{:.2}%", value * 100.0),
        NumberFormat::Currency => format!("€{value:.2}"),
    }
}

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_cell_addresses_case_insensitively_and_rejects_invalid_values() {
        assert_eq!(parse_cell_address("a1"), Some((1, 1)));
        assert_eq!(parse_cell_address("AA42"), Some((42, 27)));
        assert_eq!(parse_cell_address("XFD1048576"), None);
        assert_eq!(parse_cell_address("A0"), None);
        assert_eq!(parse_cell_address("1A"), None);
        assert_eq!(parse_cell_address("A"), None);
    }

    #[test]
    fn parses_tsv_clipboard_rows_and_columns() {
        assert_eq!(parse_tsv("one\ttwo\nthree\tfour\n"), vec![
            vec!["one".to_owned(), "two".to_owned()],
            vec!["three".to_owned(), "four".to_owned()],
        ]);
        assert_eq!(parse_tsv("single"), vec![vec!["single".to_owned()]]);
        assert!(parse_tsv("").is_empty());
    }
    #[test]
    fn chart_range_defaults_to_a_valid_bounded_worksheet_selection() {
        let range = ChartRange {
            category_column: 1,
            value_columns: vec![2],
            first_row: 1,
            last_row: 40,
            header_row: Some(1),
            x_value_column: None,
        };
        assert_eq!(range.validate(), Ok(()));
        assert_eq!(range.row_count(), 39);
    }

    #[test]
    fn chart_builder_rejects_reversed_or_out_of_bounds_ranges() {
        let reversed = ChartRange {
            category_column: 1, value_columns: vec![2], first_row: 40,
            last_row: 1, header_row: None, x_value_column: None,
        };
        assert!(reversed.validate().is_err());
        let invalid_column = ChartRange {
            category_column: 16_385, value_columns: vec![2], first_row: 1,
            last_row: 10, header_row: None, x_value_column: None,
        };
        assert!(invalid_column.validate().is_err());
    }

    #[test]
    fn generated_chart_data_can_be_analyzed_without_mutating_the_sheet() {
        let mut sheet = crate::workbook::Worksheet::new("Sales");
        for (row, label, value) in [(1, "Month", 0.0), (2, "Jan", 10.0), (3, "Feb", 20.0), (4, "Mar", 30.0)] {
            sheet.set(&format!("A{row}"), CellInput::Text(label.into())).unwrap();
            if row > 1 { sheet.set(&format!("B{row}"), CellInput::Number(value)).unwrap(); }
        }
        let before = sheet.input("B3").unwrap();
        let data = ChartData::from_worksheet(
            &sheet,
            &ChartRange { category_column: 1, value_columns: vec![2], first_row: 1, last_row: 4, header_row: Some(1), x_value_column: None },
            ChartKind::Line,
            "Sales trend",
        ).unwrap();
        assert_eq!(data.point_count(), 3);
        assert_eq!(sheet.input("B3").unwrap(), before);
        let values = data.series[0].points.iter().map(|point| point.y).collect::<Vec<_>>();
        let stats = crate::statistics::analyze(&values).unwrap();
        assert_eq!(stats.mean, 20.0);
    }

    #[test]
    fn bounded_range_addresses_normalize_reversed_coordinates() {
        assert_eq!(bounded_range_addresses("B2", "A1").unwrap(), vec!["A1", "B1", "A2", "B2"]);
    }

    #[test]
    fn bounded_range_addresses_reject_large_or_invalid_ranges() {
        assert!(bounded_range_addresses("A1", "XFD1000").is_err());
        assert!(bounded_range_addresses("A0", "B2").is_err());
    }

    #[test]
    fn data_tool_action_is_a_stable_copyable_ui_state() {
        let action = DataToolAction::SplitColumns;
        assert_eq!(action, action);
        assert_ne!(action, DataToolAction::Find);
    }

    #[test]
    fn table_range_and_filter_pipeline_keeps_source_rows_read_only() {
        let mut sheet = crate::workbook::Worksheet::new("Sales");
        for (row, region, value) in [(1, "Region", 0.0), (2, "North", 10.0), (3, "South", 20.0), (4, "North", 30.0)] {
            sheet.set(&format!("A{row}"), CellInput::Text(region.into())).unwrap();
            if row > 1 { sheet.set(&format!("B{row}"), CellInput::Number(value)).unwrap(); }
        }
        let before = sheet.input("B2").unwrap();
        let range = crate::table::TableRange { first_row: 1, last_row: 4, first_column: 1, last_column: 2, header_row: Some(1) };
        let snapshot = crate::table::TableSnapshot::from_worksheet(&sheet, &range).unwrap();
        let filter = crate::table::TableFilter {
            terms: vec![crate::table::FilterTerm {
                column: 0,
                comparison: crate::table::Comparison::Contains,
                value: crate::table::FilterValue::Text("north".into()),
                case_sensitive: false,
            }],
            join: crate::table::FilterJoin::All,
        };
        let view = snapshot.apply_filter(&filter).unwrap();
        assert_eq!(view.visible_rows.len(), 2);
        assert_eq!(sheet.input("B2").unwrap(), before);
    }

    #[test]
    fn audit_reports_formula_errors_without_mutating_cells() {
        let mut sheet = crate::workbook::Worksheet::new("Audit");
        sheet.set("A1", CellInput::Formula("=1/0".into())).unwrap();
        let before = sheet.input("A1").unwrap();
        let report = crate::audit::audit_worksheet(&sheet, crate::audit::AuditOptions::default());
        assert!(report.has_errors());
        assert_eq!(sheet.input("A1").unwrap(), before);
    }

    #[test]
    fn validation_rule_builder_creates_bounded_numeric_rules() {
        let rule = make_validation_rule(ValidationEditorKind::Decimal, "1.5", "9.5", "", "").unwrap();
        assert!(rule.evaluate("5").accepted);
        assert!(!rule.evaluate("10").accepted);
        assert!(make_validation_rule(ValidationEditorKind::WholeNumber, "1.2", "5", "", "").is_err());
    }

    #[test]
    fn validation_rule_builder_supports_lists_and_text_constraints() {
        let list = make_validation_rule(ValidationEditorKind::List, "", "", "Red, Green, Blue", "").unwrap();
        assert!(list.evaluate("green").accepted);
        assert!(!list.evaluate("Yellow").accepted);
        let text = make_validation_rule(ValidationEditorKind::TextContains, "", "", "", "office").unwrap();
        assert!(text.evaluate("StrudelOffice").accepted);
        assert!(!text.evaluate("StrudelSheets").accepted);
    }

    #[test]
    fn validation_rule_builder_rejects_empty_lists_and_invalid_ranges() {
        let empty = make_validation_rule(ValidationEditorKind::List, "", "", " , ", "");
        assert_eq!(empty.unwrap().validate_definition(), Err(crate::validation::ValidationError::EmptyList));
        let reversed = make_validation_rule(ValidationEditorKind::Decimal, "10", "1", "", "").unwrap();
        assert_eq!(reversed.validate_definition(), Err(crate::validation::ValidationError::InvalidBounds));
    }

}

#[cfg(test)]
mod autosave_recovery_tests {
    use super::*;

    #[test]
    fn workbook_recovery_round_trip_preserves_values_and_formulas() {
        let directory = tempfile::tempdir().unwrap();
        let store = office_ui::recovery::RecoveryStore::new(
            directory.path(),
            office_ui::recovery::RecoveryPolicy::default(),
        ).unwrap();
        let mut workbook = Workbook::default();
        workbook.sheets[0].set("A1", CellInput::Number(42.0)).unwrap();
        workbook.sheets[0].set("A2", CellInput::Formula("=A1*2".into())).unwrap();

        store.write("sheets-active", &workbook).unwrap();
        let (_, restored) = store.load_latest::<Workbook>(Some("sheets-active")).unwrap();
        assert_eq!(restored, workbook);
        assert_eq!(restored.sheets[0].value("A2").unwrap(), CellValue::Number(84.0));
    }
}
