//! Calc front end: formula bar, virtualised grid (only visible cells exist in
//! the DOM), in-cell editing, formatting and sheet management.

use crate::dom;
use crate::icons::icon;
use crate::{backstage_html, push_modal, tabs_html, topbar_html, App, View, STORE_CALC};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use strudel_core::i18n::Lang;
use strudel_core::calc::{address, adjust_range_op, column_name, dv_list_input_text, dv_list_values, parse_address, parse_range_text, pivot_agg_label, pivot_compute, pivot_headers, pivot_write_sheet, Cell, CellFormat, Chart, Conditional, DataValidation, Engine, HAlign, NumberFormat, PivotSpec, Shape, Sheet, SheetOp, Value, Workbook, DEFAULT_COL_WIDTH, DEFAULT_ROW_HEIGHT, MAX_CHART_CELLS, MAX_CHARTS_PER_SHEET, MAX_COLS, MAX_ROWS, PIVOT_AGGS};
use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{ClipboardEvent, Element, HtmlElement, HtmlInputElement, HtmlSelectElement, KeyboardEvent, MouseEvent};

const TABS: &[(&str, &str)] = &[("file", "Datei"), ("start", "Start"), ("insert", "Einfügen"), ("draw", "Zeichnen"), ("layout", "Seitenlayout"), ("formulas", "Formeln"), ("data", "Daten"), ("review", "Überprüfen"), ("view", "Ansicht")];
const FONTS: &[&str] = &["Calibri", "Arial", "Georgia", "Times New Roman", "Verdana", "Segoe UI", "Courier New"];
const SIZES: &[f32] = &[9.0, 10.0, 11.0, 12.0, 14.0, 16.0, 18.0, 20.0, 22.0, 24.0, 28.0];
const HEADER_W: f64 = 46.0;
const HEADER_H: f64 = 24.0;

#[derive(Clone, Debug)]
pub struct CalcEdit {
    pub row: u32,
    pub col: u32,
    pub text: String,
    pub caret: usize,
}

#[derive(Clone)]
pub enum CalcChange {
    Input { sheet: usize, row: u32, col: u32, before: String, after: String },
    Format { sheet: usize, row: u32, col: u32, before: CellFormat, after: CellFormat },
    ColWidth { sheet: usize, col: u32, before: f32, after: f32 },
    RowHeight { sheet: usize, row: u32, before: f32, after: f32 },
    Bulk { sheet: usize, before: BTreeMap<(u32, u32), Cell>, after: BTreeMap<(u32, u32), Cell> },
    Shapes { sheet: usize, before: Vec<Shape>, after: Vec<Shape> },
    Conditionals { sheet: usize, before: Vec<Conditional>, after: Vec<Conditional> },
    Validations { sheet: usize, before: Vec<DataValidation>, after: Vec<DataValidation> },
    /// Zeilen/Spalten eingefügt oder gelöscht: alle Blätter (wegen Formeln und
    /// Pivot-Quellen auf anderen Blättern) plus Auswahl und Filter.
    Structure {
        sheets_before: Vec<Sheet>,
        sheets_after: Vec<Sheet>,
        filter_before: Option<AutoFilter>,
        filter_after: Option<AutoFilter>,
        sel_before: (u32, u32),
        anchor_before: (u32, u32),
        sel_after: (u32, u32),
        anchor_after: (u32, u32),
    },
}

/// Formen unterscheiden sich in Kennung oder Lage/Größe?
fn shapes_differ(a: &[Shape], b: &[Shape]) -> bool {
    if a.len() != b.len() {
        return true;
    }
    a.iter().zip(b.iter()).any(|(x, y)| {
        x.id != y.id
            || (x.x - y.x).abs() > 0.01
            || (x.y - y.y).abs() > 0.01
            || (x.w - y.w).abs() > 0.01
            || (x.h - y.h).abs() > 0.01
            || x.fill != y.fill
            || x.line != y.line
    })
}

/// Formänderung für Rückgängig merken, wenn sich wirklich etwas geändert hat.
fn record_shape_change(st: &mut CalcState, sheet: usize, before: Vec<Shape>) {
    let Some(sh) = st.wb.sheets.get(sheet) else { return };
    let after = sh.shapes.clone();
    if !shapes_differ(&before, &after) {
        return;
    }
    st.undo.push(CalcChange::Shapes { sheet, before, after });
    st.redo.clear();
    trim_history(st);
}

#[derive(Clone, Copy)]
pub struct ResizeDrag {
    pub is_col: bool,
    pub index: u32,
    pub start_pos: f64,
    pub start_size: f64,
    pub size: f64,
}

#[derive(Clone, Copy)]
pub struct FillDrag {
    /// Cell under the pointer while dragging the fill handle.
    pub cur: (u32, u32),
}

/// Drag state for a shape on the sheet. `handle` is "move" or a corner
/// ("nw", "ne", "sw", "se"). Coordinates are sheet pixels.
#[derive(Clone, Debug)]
pub struct ShapeDrag {
    pub id: u32,
    pub handle: &'static str,
    pub start_x: f64,
    pub start_y: f64,
    pub orig: (f32, f32, f32, f32),
    pub cur: (f32, f32, f32, f32),
    pub moved: bool,
}

/// Geöffnete Diagramm-Bearbeitung: Blatt und Diagramm-ID.
#[derive(Clone)]
pub struct ChartState {
    pub sheet: usize,
    pub id: u32,
}

/// Ziehen eines Diagramms (verschieben) oder seiner Größen-Ecke.
#[derive(Clone)]
pub struct ChartDrag {
    pub id: u32,
    pub resize: bool,
    pub start_x: f64,
    pub start_y: f64,
    pub orig: (f32, f32, f32, f32),
    pub cur: (f32, f32, f32, f32),
    pub moved: bool,
}

/// Aktiver Autofilter: Bereich mit Kopfzeile und je Spalte erlaubte Werte.
#[derive(Clone)]
pub struct AutoFilter {
    pub sheet: usize,
    pub range: [u32; 4],
    /// Spalte → erlaubte Anzeigewerte (leere Menge = alle Werte erlaubt).
    pub allowed: BTreeMap<u32, BTreeSet<String>>,
}

/// Offene Häkchen-Liste einer Filterspalte.
#[derive(Clone)]
pub struct FilterPanel {
    pub col: u32,
    pub values: Vec<(String, bool)>,
}

pub struct CalcState {
    pub wb: Workbook,
    pub engine: Engine,
    /// Active cell (row, col), 1-based.
    pub sel: (u32, u32),
    pub editing: Option<CalcEdit>,
    pub tab: String,
    pub undo: Vec<CalcChange>,
    pub redo: Vec<CalcChange>,
    pub show_formulas: bool,
    pub show_grid: bool,
    pub vis: (u32, u32, u32, u32),
    pub mode_text: String,
    pub saved_label: String,
    pub resize: Option<ResizeDrag>,
    /// Anchor of the selected range; the active cell is `sel`.
    pub anchor: (u32, u32),
    /// True while the mouse drags a range selection.
    pub drag_sel: bool,
    /// Ignore the click that follows a selection made on mousedown.
    pub skip_click: bool,
    pub fill: Option<FillDrag>,
    pub chart: Option<ChartState>,
    pub chart_drag: Option<ChartDrag>,
    pub zoom: f32,
    /// Selected shape on the active sheet.
    pub shape_sel: Option<u32>,
    pub shape_drag: Option<ShapeDrag>,
    /// Dialog „Bedingte Formatierung“ ist offen.
    pub cf_open: bool,
    /// Regelart, die im Dialog gerade gewählt ist.
    pub cf_kind: String,
    /// Index der Regel, die im Dialog gerade bearbeitet wird.
    pub cf_edit: Option<usize>,
    /// Dialog „Text in Spalten“ ist offen.
    pub tc_open: bool,
    /// Gewähltes Trennzeichen: `semicolon`, `comma`, `space`, `tab`, `custom`.
    pub tc_delim: String,
    /// Eigenes Trennzeichen (bei `custom`).
    pub tc_custom: String,
    /// Dialog „Pivot-Tabelle“ ist offen.
    pub pivot_open: bool,
    /// Bereich im Dialog „Pivot-Tabelle“ (Text, z. B. A1:C7).
    pub pivot_range: String,
    /// Gewähltes Zeilenfeld.
    pub pivot_row: String,
    /// Gewähltes Spaltenfeld (darf leer sein).
    pub pivot_col: String,
    /// Gewähltes Wertefeld.
    pub pivot_val: String,
    /// Rechenart: sum, count, avg, min, max.
    pub pivot_agg: String,
    /// Feldnamen aus der Kopfzeile des aktuellen Bereichs.
    pub pivot_fields: Vec<String>,
    /// Format übertragen: gemerktes Quellformat (aktiv, solange `Some`).
    pub painter: Option<CellFormat>,
    /// Autofilter auf dem aktiven Blatt.
    pub filter: Option<AutoFilter>,
    /// Offene Häkchen-Liste (Spalte + Werte mit Häkchen).
    pub filter_panel: Option<FilterPanel>,
    /// „Format übertragen“ bleibt nach Doppelklick aktiv, bis Esc gedrückt wird.
    pub painter_sticky: bool,
    /// Suchen-und-Ersetzen-Leiste ist offen.
    pub find_open: bool,
    pub find_query: String,
    pub replace_query: String,
    /// Treffer der laufenden Suche (Blatt, Zeile, Spalte) und aktueller Treffer.
    pub find_hits: Vec<(usize, u32, u32)>,
    pub find_cur: Option<usize>,
    pub find_case: bool,
    /// Dialog „Datenüberprüfung“ ist offen.
    pub dv_open: bool,
    /// Index der Regel, die im Dialog bearbeitet wird.
    pub dv_edit: Option<usize>,
    /// Regelart im Dialog: list, whole, decimal, textLength, date, custom.
    pub dv_kind: String,
    /// Geöffnete Auswahlliste einer Zelle (Zeile, Spalte).
    pub dv_panel: Option<(u32, u32)>,
    /// Ergebnis von „Regeln prüfen“: Blatt und fehlerhafte Zellen.
    pub dv_check: Option<(usize, BTreeSet<(u32, u32)>)>,
    /// Wartende Eingabe bei Fehlerstil „Warnung“.
    pub dv_pending: Option<(u32, u32, String)>,
}

impl CalcState {
    pub fn load() -> Self {
        let mut wb = dom::storage_get(STORE_CALC).and_then(|json| Workbook::from_json(&json).ok()).unwrap_or_else(seed_workbook);
        if crate::i18n::sync_calc_sample(&mut wb) {
            dom::storage_set(STORE_CALC, &wb.to_json());
        }
        Self {
            wb,
            engine: Engine::new(),
            sel: (1, 1),
            editing: None,
            tab: "start".to_string(),
            undo: Vec::new(),
            redo: Vec::new(),
            show_formulas: false,
            show_grid: true,
            vis: (0, 0, 0, 0),
            mode_text: "Bereit".to_string(),
            saved_label: "Lokal gespeichert".to_string(),
            resize: None,
            anchor: (1, 1),
            drag_sel: false,
            skip_click: false,
            fill: None,
            chart: None,
            chart_drag: None,
            zoom: 1.0,
            shape_sel: None,
            shape_drag: None,
            cf_open: false,
            cf_kind: "greaterThan".to_string(),
            cf_edit: None,
            tc_open: false,
            tc_delim: "semicolon".to_string(),
            tc_custom: String::new(),
            pivot_open: false,
            pivot_range: String::new(),
            pivot_row: String::new(),
            pivot_col: String::new(),
            pivot_val: String::new(),
            pivot_agg: "sum".to_string(),
            pivot_fields: Vec::new(),
            painter: None,
            filter: None,
            filter_panel: None,
            painter_sticky: false,
            find_open: false,
            find_query: String::new(),
            replace_query: String::new(),
            find_hits: Vec::new(),
            find_cur: None,
            find_case: false,
            dv_open: false,
            dv_edit: None,
            dv_kind: "list".to_string(),
            dv_panel: None,
            dv_check: None,
            dv_pending: None,
        }
    }

    /// Re-localize untouched generated content after a language change.
    /// Returns true when the workbook was replaced.
    pub fn refresh_generated(&mut self) -> bool {
        let synced = crate::i18n::sync_calc_sample(&mut self.wb);
        // Recompute pivot result sheets in the new language; the source link
        // and the header fields were already remapped by `sync_calc_sample`.
        let mut pivots_changed = false;
        if self.wb.sheets.iter().any(|s| s.pivot.is_some()) {
            self.engine.invalidate();
            let n = self.wb.sheets.len();
            for si in 0..n {
                let Some(spec) = self.wb.sheets[si].pivot.clone() else { continue };
                let res = {
                    let CalcState { wb, engine, .. } = self;
                    pivot_compute(engine, wb, &spec.source_sheet, &spec)
                };
                match res {
                    Ok(res) => {
                        let before = self.wb.sheets[si].cells.clone();
                        pivot_write_sheet(&mut self.wb.sheets[si], &res);
                        if self.wb.sheets[si].cells != before {
                            pivots_changed = true;
                        }
                        self.wb.sheets[si].pivot_stale = false;
                    }
                    Err(_) => {
                        if !self.wb.sheets[si].pivot_stale {
                            self.wb.sheets[si].pivot_stale = true;
                            pivots_changed = true;
                        }
                    }
                }
            }
        }
        if !synced && !pivots_changed {
            return false;
        }
        self.engine.invalidate();
        let n = self.wb.sheets.len();
        if n > 0 && self.wb.active >= n {
            self.wb.active = n - 1;
        }
        self.sel = (self.sel.0.clamp(1, MAX_ROWS), self.sel.1.clamp(1, MAX_COLS));
        self.anchor = (self.anchor.0.clamp(1, MAX_ROWS), self.anchor.1.clamp(1, MAX_COLS));
        self.editing = None;
        self.undo.clear();
        self.redo.clear();
        let chart = self.chart.take();
        self.chart = chart.filter(|ch| {
            self.wb.sheets.get(ch.sheet).map(|s| s.charts.iter().any(|c| c.id == ch.id)).unwrap_or(false)
        });
        self.chart_drag = None;
        let shape_sel = self.shape_sel.take();
        let active = self.wb.sheet_index();
        self.shape_sel = shape_sel.filter(|id| {
            self.wb.sheets.get(active).map(|s| s.shapes.iter().any(|sh| sh.id == *id)).unwrap_or(false)
        });
        self.shape_drag = None;
        if synced {
            self.filter = None;
            self.filter_panel = None;
        }
        self.find_hits.clear();
        self.find_cur = None;
        true
    }

    pub fn blank() -> Self {
        let mut st = Self::load();
        st.wb = Workbook::default();
        st.engine.invalidate();
        st.sel = (1, 1);
        st.anchor = (1, 1);
        st.chart = None;
        st.chart_drag = None;
        st.shape_sel = None;
        st.shape_drag = None;
        st.cf_open = false;
        st.cf_edit = None;
        st.dv_open = false;
        st.dv_edit = None;
        st.dv_kind = "list".to_string();
        st.dv_panel = None;
        st.dv_check = None;
        st.dv_pending = None;
        st.tc_open = false;
        st.tc_delim = "semicolon".to_string();
        st.tc_custom.clear();
        st.pivot_open = false;
        st.pivot_range.clear();
        st.pivot_row.clear();
        st.pivot_col.clear();
        st.pivot_val.clear();
        st.pivot_agg = "sum".to_string();
        st.pivot_fields.clear();
        st.painter = None;
        st.painter_sticky = false;
        st.filter = None;
        st.filter_panel = None;
        st.find_open = false;
        st.find_query.clear();
        st.replace_query.clear();
        st.find_hits.clear();
        st.find_cur = None;
        st.editing = None;
        st.undo.clear();
        st.redo.clear();
        st.mode_text = "Bereit".into();
        st
    }
}

pub fn seed_workbook() -> Workbook {
    seed_workbook_in(crate::i18n::current())
}

/// Build the sample workbook in `lang` and mark it as generated content.
pub fn seed_workbook_in(lang: crate::i18n::Language) -> Workbook {
    let mut wb = Workbook::default();
    let t = |text: &str| crate::i18n::tr_in(lang, text);
    wb.name = t("Umsatzübersicht");
    wb.sheets[0].name = t("Übersicht");
    {
        let sh = &mut wb.sheets[0];
        let set = |sh: &mut Sheet, a: &str, v: &str| {
            let (r, c) = parse_address(a).unwrap();
            sh.cells.entry((r, c)).or_default().input = v.to_string();
        };
        set(sh, "A1", &t("Umsatzübersicht Q4"));
        set(sh, "A3", &t("Monat"));
        set(sh, "B3", &t("Umsatz"));
        set(sh, "C3", &t("Kosten"));
        set(sh, "D3", &t("Gewinn"));
        set(sh, "E3", &t("Marge"));
        let rows = [(t("Okt"), "12450", "8100"), (t("Nov"), "15230", "9200"), (t("Dez"), "18640", "10450")];
        for (i, (m, u, k)) in rows.iter().enumerate() {
            let r = 4 + i;
            set(sh, &format!("A{r}"), &m);
            set(sh, &format!("B{r}"), u);
            set(sh, &format!("C{r}"), k);
            set(sh, &format!("D{r}"), &format!("=B{r}-C{r}"));
            set(sh, &format!("E{r}"), &format!("=D{r}/B{r}"));
        }
        set(sh, "A8", &t("Gesamt"));
        set(sh, "B8", &t("=SUMME(B4:B7)"));
        set(sh, "C8", &t("=SUMME(C4:C7)"));
        set(sh, "D8", &t("=SUMME(D4:D7)"));
        set(sh, "E8", "=D8/B8");
        set(sh, "A10", &t("Bester Monat (Gewinn)"));
        set(sh, "B10", &t("=INDEX(A4:A7;VERGLEICH(MAX(D4:D7);D4:D7;0))"));
        set(sh, "A11", &t("Durchschnittlicher Gewinn"));
        set(sh, "B11", &t("=MITTELWERT(D4:D7)"));
        set(sh, "A12", &t("Ziel erreicht (Gewinn > 40.000 €)?"));
        set(sh, "B12", &t("=WENN(D8>40000;\"Ja\";\"Nein\")"));
        set(sh, "A14", &t("Tipp"));
        set(sh, "B14", &t("Zelle anklicken und tippen – Formeln beginnen mit ="));

        for col in 1..=5u32 {
            sh.cells.entry((3, col)).or_default().format = CellFormat { bold: true, fill: Some("#d9eadf".into()), align: if col == 1 { HAlign::Left } else { HAlign::Right }, ..Default::default() };
        }
        // Title
        if let Some(c) = sh.cells.get_mut(&(1, 1)) {
            c.format = CellFormat { bold: true, font_size: Some(16.0), color: Some("#107c41".into()), ..Default::default() };
        }
        for r in 4..=8u32 {
            for col in 2..=4u32 {
                sh.cells.entry((r, col)).or_default().format.number = NumberFormat::Currency;
            }
            sh.cells.entry((r, 5)).or_default().format.number = NumberFormat::Percent;
        }
        for col in 1..=5u32 {
            sh.cells.entry((8, col)).or_default().format.bold = true;
            sh.cells.entry((8, col)).or_default().format.border = true;
        }
        sh.cells.entry((11, 2)).or_default().format.number = NumberFormat::Currency;
        sh.cells.entry((12, 2)).or_default().format.bold = true;
        sh.cells.entry((14, 1)).or_default().format = CellFormat { bold: true, color: Some("#107c41".into()), ..Default::default() };
        if let Some(c) = sh.cells.get_mut(&(14, 2)) {
            c.format.color = Some("#595959".into());
            c.format.italic = true;
        }
        sh.col_widths.insert(1, 210.0);
        sh.col_widths.insert(2, 112.0);
        sh.col_widths.insert(3, 112.0);
        sh.col_widths.insert(4, 112.0);
        sh.col_widths.insert(5, 96.0);
    }
    // A second sheet so the tabs are visible.
    wb.sheets.push(Sheet::new(&t("Notizen")));
    wb.active = 0;
    wb.i18n_sample = Some(crate::i18n::CALC_SAMPLE_TAG.to_string());
    wb
}

// ---------------------------------------------------------------------------
// Geometry
// ---------------------------------------------------------------------------

fn col_x(sh: &Sheet, col: u32) -> f64 {
    let mut x = (col as f64 - 1.0) * DEFAULT_COL_WIDTH as f64;
    for (&c, &w) in &sh.col_widths {
        if c < col {
            x += w as f64 - DEFAULT_COL_WIDTH as f64;
        }
    }
    x
}

fn row_y(sh: &Sheet, row: u32) -> f64 {
    let mut y = (row as f64 - 1.0) * DEFAULT_ROW_HEIGHT as f64;
    for (&r, &h) in &sh.row_heights {
        if r < row {
            y += h as f64 - DEFAULT_ROW_HEIGHT as f64;
        }
    }
    // Ausgeblendete Zeilen (Autofilter) nehmen keinen Platz ein.
    for &r in &sh.hidden_rows {
        if r < row {
            y -= sh.row_heights.get(&r).copied().unwrap_or(DEFAULT_ROW_HEIGHT) as f64;
        }
    }
    y.max(0.0)
}

fn col_at_x(sh: &Sheet, x: f64) -> u32 {
    let mut col = ((x / DEFAULT_COL_WIDTH as f64).floor() as i64 + 1).clamp(1, MAX_COLS as i64) as u32;
    for _ in 0..64 {
        let left = col_x(sh, col);
        let w = sh.column_width(col) as f64;
        if x < left && col > 1 {
            col -= 1;
        } else if x >= left + w && col < MAX_COLS {
            col += 1;
        } else {
            break;
        }
    }
    col
}

fn row_at_y(sh: &Sheet, y: f64) -> u32 {
    let mut row = ((y / DEFAULT_ROW_HEIGHT as f64).floor() as i64 + 1).clamp(1, MAX_ROWS as i64) as u32;
    for _ in 0..512 {
        let top = row_y(sh, row);
        let h = sh.row_height(row) as f64;
        if y < top && row > 1 {
            row -= 1;
        } else if y >= top + h && row < MAX_ROWS {
            row += 1;
        } else {
            break;
        }
    }
    row
}

fn total_width(sh: &Sheet) -> f64 {
    col_x(sh, MAX_COLS + 1)
}

fn total_height(sh: &Sheet) -> f64 {
    row_y(sh, MAX_ROWS + 1)
}

fn norm_hex(value: &str, fallback: &str) -> String {
    let v = value.trim();
    if v.len() == 7 && v.starts_with('#') && v[1..].chars().all(|c| c.is_ascii_hexdigit()) {
        v.to_ascii_lowercase()
    } else {
        fallback.to_string()
    }
}

// ---------------------------------------------------------------------------
// Rendering
// ---------------------------------------------------------------------------

fn ribbon_panel(st: &CalcState) -> String {
    match st.tab.as_str() {
        "start" => start_panel(st),
        "insert" => insert_panel(),
        "draw" => draw_panel(st),
        "layout" => layout_panel(),
        "formulas" => formulas_panel(st),
        "data" => data_panel(),
        "review" => review_panel(),
        "view" => view_panel(st),
        _ => String::new(),
    }
}

fn draw_panel(st: &CalcState) -> String {
    format!(
        r##"<div class="ribbon-panel">
  <div class="rgroup"><div class="rgroup-body">
    <button class="rbtn keep-focus" data-action="calc:shape:rect" title="Rechteck auf dem Blatt einfügen">{rect}<span class="lbl">Rechteck</span></button>
    <button class="rbtn keep-focus" data-action="calc:shape:ellipse" title="Ellipse auf dem Blatt einfügen">{ell}<span class="lbl">Ellipse</span></button>
    <button class="rbtn keep-focus" data-action="calc:shape:line" title="Linie auf dem Blatt einfügen">{line}<span class="lbl">Linie</span></button>
    <button class="rbtn keep-focus" data-action="calc:shape:arrow" title="Pfeil auf dem Blatt einfügen">{arrow}<span class="lbl">Pfeil</span></button>
  </div><div class="rgroup-label">Formen</div></div>
  <div class="rgroup"><div class="rgroup-body">
    <button class="rbtn keep-focus" data-action="calc:shape:front" title="Gewählte Form in den Vordergrund holen">{front}<span class="lbl">Nach vorne</span></button>
    <button class="rbtn keep-focus" data-action="calc:shape:back" title="Gewählte Form in den Hintergrund schicken">{back}<span class="lbl">Nach hinten</span></button>
    <button class="rbtn keep-focus" data-action="calc:shape:del" title="Gewählte Form löschen (Entf)">{trash}<span class="lbl">Löschen</span></button>
  </div><div class="rgroup-label">Anordnen</div></div>
  <div class="rgroup low"><div class="rgroup-body"><div class="hint">{hint}</div></div><div class="rgroup-label">Hinweis</div></div>
</div>"##,
        hint = if st.shape_sel.is_some() {
            "Form mit der Maus ziehen zum Verschieben.<br>An den vier Punkten ziehen zum Ändern der Größe. Entf löscht die gewählte Form."
        } else {
            "Eine neue Form erscheint in der Mitte des sichtbaren Bereichs und ist danach ausgewählt.<br>Formen werden mitgespeichert und mitgedruckt."
        },
        rect = icon("shape-rect"),
        ell = icon("shape-ellipse"),
        line = icon("shape-line"),
        arrow = icon("shape-arrow"),
        front = icon("front"),
        back = icon("back"),
        trash = icon("trash"),
    )
}

fn layout_panel() -> String {
    format!(
        r##"<div class="ribbon-panel">
  <div class="rgroup"><div class="rgroup-body">
    <button class="rbtn keep-focus" data-action="file:print" title="Druckvorschau öffnen und drucken (Strg+P)">{print}<span class="lbl">Drucken</span></button>
    <button class="rbtn keep-focus" data-action="file:pdf" title="Druckvorschau öffnen und als PDF speichern">{pdf}<span class="lbl">Als PDF</span></button>
  </div><div class="rgroup-label">Seite einrichten</div></div>
  <div class="rgroup"><div class="rgroup-body"><div class="hint">Papier: A4 Hochformat, Ränder 12 mm.<br>Beim Drucken wird das Blatt auf Seiten verteilt: 38 Zeilen pro Seite, Spalten bis 700 px Breite. Spalten- und Zeilenköpfe werden mitgedruckt.</div></div><div class="rgroup-label">Seitenumbruch</div></div>
</div>"##,
        print = icon("print"),
        pdf = icon("pdf"),
    )
}

fn review_panel() -> String {
    format!(
        r##"<div class="ribbon-panel">
  <div class="rgroup"><div class="rgroup-body">
    <button class="rbtn keep-focus" data-action="calc:check" title="Blatt auf Formelfehler prüfen und zur ersten fehlerhaften Zelle springen"><span class="glyph">⚠</span><span class="lbl">Fehler prüfen</span></button>
    <button class="rbtn keep-focus" data-action="calc:recalc" title="Alle Formeln neu berechnen">{redo}<span class="lbl">Neu berechnen</span></button>
    <button class="rbtn keep-focus" data-action="calc:toggle-formulas" title="Formeln statt Ergebnisse anzeigen">{fx}<span class="lbl">Formeln anzeigen</span></button>
  </div><div class="rgroup-label">Prüfen</div></div>
  <div class="rgroup"><div class="rgroup-body"><div class="hint">Fehler wie #DIV/0!, #BEZUG!, #WERT!, #NAME? oder #ZAHL! werden direkt in der Zelle angezeigt. „Fehler prüfen“ springt zur ersten betroffenen Zelle.</div></div><div class="rgroup-label">Hinweis</div></div>
  {collab}
</div>"##,
        redo = icon("redo"),
        fx = icon("fx"),
        collab = crate::collab::ribbon_group("calc"),
    )
}

fn start_panel(st: &CalcState) -> String {
    let mut font_opts = String::new();
    for f in FONTS {
        font_opts.push_str(&format!("<option value=\"{f}\">{f}</option>"));
    }
    let mut size_opts = String::new();
    for s in SIZES {
        size_opts.push_str(&format!("<option value=\"{s}\">{s}</option>"));
    }
    format!(
        r##"<div class="ribbon-panel">
  <div class="rgroup low"><div class="rgroup-body">
    <button class="rbtn keep-focus" data-action="calc:paste" title="Einfügen (Strg+V)">{paste}<span class="lbl">Einfügen</span></button>
    <div class="rstack">
      <button class="rbtn icon keep-focus" data-action="calc:cut" title="Ausschneiden (Strg+X)">{cut}</button>
      <button class="rbtn icon keep-focus" data-action="calc:copy" title="Kopieren (Strg+C)">{copy}</button>
    </div>
    <button class="rbtn sm keep-focus {act_painter}" id="calc-painter-btn" data-action="calc:painter" title="Format übertragen: Format der aktiven Zelle auf Zielzellen übertragen – erst Quellzelle wählen, Knopf klicken, dann Zielzellen anklicken oder markieren (Esc bricht ab)">{brush}<span class="lbl">Format übertragen</span></button>
  </div><div class="rgroup-label">Zwischenablage</div></div>

  <div class="rgroup"><div class="rgroup-body">
    <div class="rrow">
      <div class="rrow h">
        <select id="calc-font" class="rsel w-font" data-field="calc-font" title="Schriftart">{font_opts}</select>
        <select id="calc-size" class="rsel w-size" data-field="calc-size" title="Schriftgrad">{size_opts}</select>
      </div>
      <div class="rrow h">
        <button class="rbtn icon keep-focus" data-action="calc:bold" title="Fett (Strg+B)"><span class="glyph b">B</span></button>
        <button class="rbtn icon keep-focus" data-action="calc:italic" title="Kursiv (Strg+I)"><span class="glyph i">I</span></button>
        <button class="rbtn icon keep-focus" data-action="calc:underline" title="Unterstrichen (Strg+U)"><span class="glyph u">U</span></button>
        <span class="rsep"></span>
        <label class="colorbtn" title="Schriftfarbe"><span class="glyph a">A</span><input type="color" id="calc-color" data-field="calc-color" value="#000000"><span class="colorbar"></span></label>
        <label class="colorbtn" title="Füllfarbe"><span class="glyph fill-ic">{paint}</span><input type="color" id="calc-fill" data-field="calc-fill" value="#ffffff"><span class="colorbar"></span></label>
      </div>
    </div>
  </div><div class="rgroup-label">Schriftart</div></div>

  <div class="rgroup"><div class="rgroup-body">
    <div class="rrow h">
      <button class="rbtn icon keep-focus" data-action="calc:align:left" title="Linksbündig">{al}</button>
      <button class="rbtn icon keep-focus" data-action="calc:align:center" title="Zentriert">{ac}</button>
      <button class="rbtn icon keep-focus" data-action="calc:align:right" title="Rechtsbündig">{ar}</button>
    </div>
    <div class="rrow h">
      <button class="rbtn icon keep-focus" data-action="calc:wrap" title="Zeilenumbruch">{wrap}</button>
      <button class="rbtn icon keep-focus" data-action="calc:border" title="Rahmen (Unterkante) für die Auswahl">{border}</button>
    </div>
  </div><div class="rgroup-label">Textausrichtung</div></div>

  <div class="rgroup"><div class="rgroup-body"><div class="rrow">
    <div class="rrow">
      <select id="calc-numfmt" class="rsel" data-field="calc-numfmt" title="Zahlenformat">
        <option value="general">Allgemein</option>
        <option value="integer">Zahl (ganzzahlig)</option>
        <option value="decimal2">Zahl (2 Dezimalstellen)</option>
        <option value="percent">Prozent</option>
        <option value="currency">Währung (€)</option>
        <option value="date">Datum</option>
        <option value="datetime">Datum mit Uhrzeit</option>
        <option value="time">Uhrzeit</option>
      </select>
    </div>
    <div class="rrow h">
      <button class="rbtn icon wide keep-focus" data-action="calc:numfmt:currency" title="Währung (€)">€</button>
      <button class="rbtn icon wide keep-focus" data-action="calc:numfmt:percent" title="Prozent">%</button>
      <button class="rbtn icon wide keep-focus" data-action="calc:numfmt:decimal2" title="2 Dezimalstellen">0,00</button>
      <button class="rbtn icon wide keep-focus" data-action="calc:numfmt:integer" title="Ganzzahlig">123</button>
    </div>
  </div></div><div class="rgroup-label">Zahl</div></div>

  <div class="rgroup"><div class="rgroup-body"><div class="rrow">
    <div class="rrow h">
      <button class="rbtn sm keep-focus" data-action="calc:colwidth" title="Breite der ausgewählten Spalte ändern">{colw}<span class="lbl">Spaltenbreite</span></button>
      <button class="rbtn sm keep-focus" data-action="calc:rowheight" title="Höhe der ausgewählten Zeile ändern">{rowh}<span class="lbl">Zeilenhöhe</span></button>
    </div>
    <div class="rrow h">
      <button class="rbtn sm keep-focus" data-action="calc:sheet:add" title="Neues Blatt hinzufügen">{plus}<span class="lbl">Blatt +</span></button>
      <button class="rbtn sm keep-focus" data-action="calc:sheet:rename" title="Aktuelles Blatt umbenennen">{pencil}<span class="lbl">Umbenennen</span></button>
      <button class="rbtn sm keep-focus" data-action="calc:sheet:delete" title="Aktuelles Blatt löschen">{trash}<span class="lbl">Löschen</span></button>
    </div>
  </div></div><div class="rgroup-label">Zellen</div></div>

  <div class="rgroup"><div class="rgroup-body">
    <div class="rrow">
      <button class="rbtn sm keep-focus" data-action="calc:insert:row" title="Ganze Zeilen oberhalb der Auswahl einfügen (so viele, wie markiert sind)">{plus}<span class="lbl">Zeilen einfügen</span></button>
      <button class="rbtn sm keep-focus" data-action="calc:delete:row" title="Ganze Zeilen der Auswahl löschen">{trash}<span class="lbl">Zeilen löschen</span></button>
    </div>
    <div class="rrow">
      <button class="rbtn sm keep-focus" data-action="calc:insert:col" title="Ganze Spalten links der Auswahl einfügen (so viele, wie markiert sind)">{plus}<span class="lbl">Spalten einfügen</span></button>
      <button class="rbtn sm keep-focus" data-action="calc:delete:col" title="Ganze Spalten der Auswahl löschen">{trash}<span class="lbl">Spalten löschen</span></button>
    </div>
  </div><div class="rgroup-label">Zeilen &amp; Spalten</div></div>

  <div class="rgroup"><div class="rgroup-body">
    <button class="rbtn icon wide keep-focus" data-action="calc:sort:asc" title="Aufsteigend sortieren: Werte der aktiven Spalte von klein nach groß (A → Z)"><span class="glyph sort-ic">A↓Z</span></button>
    <button class="rbtn icon wide keep-focus" data-action="calc:sort:desc" title="Absteigend sortieren: Werte der aktiven Spalte von groß nach klein (Z → A)"><span class="glyph sort-ic">Z↓A</span></button>
    <button class="rbtn sm keep-focus {act_filter}" id="calc-filter-btn" data-action="calc:autofilter" title="Autofilter ein-/ausschalten: In der Kopfzeile jeder Spalte erscheint ein Häkchen-Knopf mit den Werten dieser Spalte">{filteric}<span class="lbl">Autofilter</span></button>
  </div><div class="rgroup-label">Sortieren und Filtern</div></div>

  <div class="rgroup"><div class="rgroup-body">
    <button class="rbtn keep-focus" data-action="calc:cf" title="Bedingte Formatierung: Regeln für die markierten Zellen anlegen, bearbeiten oder löschen (Zellwert größer/kleiner/gleich, Text enthält, Farbskala)">{cond}<span class="lbl">Bedingte Formatierung</span></button>
  </div><div class="rgroup-label">Formatvorlagen</div></div>

  <div class="rgroup low"><div class="rgroup-body"><div class="rrow">
            <div class="rrow h">
      <button class="rbtn sm keep-focus {act_find}" id="calc-find-btn" data-action="calc:find" title="Suchen und Ersetzen über alle Blätter (Strg+H)">{findic}<span class="lbl">Suchen &amp; Ersetzen</span></button>
      <button class="rbtn sm keep-focus" data-action="calc:autosum" title="AutoSumme: SUMME über die Zahlen oberhalb">{sigma}<span class="lbl">AutoSumme</span></button>
      <button class="rbtn sm keep-focus" data-action="calc:clear" title="Inhalt der Zelle löschen">{trash}<span class="lbl">Löschen</span></button>
    </div>
    <div class="rrow h">
      <button class="rbtn sm keep-focus" data-action="calc:undo" title="Rückgängig (Strg+Z)">{undo}<span class="lbl">Rückgängig</span></button>
      <button class="rbtn sm keep-focus" data-action="calc:redo" title="Wiederholen (Strg+Y)">{redo}<span class="lbl">Wiederholen</span></button>
    </div>
  </div></div><div class="rgroup-label">Bearbeiten</div></div>
</div>"##,
        paste = icon("paste"),
        cut = icon("cut"),
        copy = icon("copy"),
        paint = icon("paint"),
        al = icon("align-left"),
        ac = icon("align-center"),
        ar = icon("align-right"),
        wrap = icon("wrap"),
        border = icon("border"),
        colw = icon("col-width"),
        rowh = icon("row-height"),
        plus = icon("plus"),
        pencil = icon("pencil"),
        trash = icon("trash"),
        sigma = "<span class=\"glyph sigma\">Σ</span>",
        undo = icon("undo"),
        redo = icon("redo"),
        cond = icon("cond"),
        brush = icon("brush"),
        filteric = icon("filter"),
        act_painter = if st.painter.is_some() { "active" } else { "" },
        act_filter = if st.filter.as_ref().map(|f| f.sheet == st.wb.sheet_index()).unwrap_or(false) { "active" } else { "" },
        findic = icon("search"),
        act_find = if st.find_open { "active" } else { "" },
    )
}

fn insert_panel() -> String {
    let fns = [
        ("sum", "SUMME", "=SUMME()", "Summiert Zahlen oder Bereiche"),
        ("average", "MITTELWERT", "=MITTELWERT()", "Arithmetischer Mittelwert"),
        ("if", "WENN", "=WENN(;\"\";\"\")", "Bedingte Auswertung"),
        ("count", "ANZAHL", "=ANZAHL()", "Zählt Zahlen"),
        ("min", "MIN", "=MIN()", "Kleinster Wert"),
        ("max", "MAX", "=MAX()", "Größter Wert"),
        ("vlookup", "SVERWEIS", "=SVERWEIS(;;;FALSCH)", "Vertikaler Nachschlag"),
        ("xlookup", "XVERWEIS", "=XVERWEIS(;;)", "Bedingter Nachschlag: sucht in der ersten Spalte und liefert den Wert aus einer anderen Spalte"),
        ("sumifs", "SUMMEWENNS", "=SUMMEWENNS(;;)", "Summiert Zellen, die mehrere Bedingungen erfüllen"),
        ("ifs", "WENNS", "=WENNS(;;)", "Mehrere Bedingungen der Reihe nach prüfen"),
        ("round", "RUNDEN", "=RUNDEN(;)", "Rundet eine Zahl"),
        ("iferror", "WENNFEHLER", "=WENNFEHLER(;\"\")", "Ersatzwert bei Fehler"),
        ("len", "LÄNGE", "=LÄNGE()", "Textlänge"),
    ];
    let mut btns = String::new();
    for (id, label, _, title) in fns {
        btns.push_str(&format!(
            "<button class=\"rbtn keep-focus\" data-action=\"calc:fn:{id}\" title=\"{title}\"><span class=\"glyph fx-ic\">ƒx</span><span class=\"lbl\">{label}</span></button>"
        ));
    }
    format!(
        r##"<div class="ribbon-panel">
  <div class="rgroup"><div class="rgroup-body">
    <button class="rbtn keep-focus" data-action="calc:chart" title="Säulendiagramm aus dem markierten Bereich erstellen">{chart}<span class="lbl">Diagramm</span></button>
    <button class="rbtn keep-focus" data-action="calc:sheet:add" title="Neues Blatt">{plus}<span class="lbl">Blatt +</span></button>
  </div><div class="rgroup-label">Diagramme &amp; Blätter</div></div>
  <div class="rgroup"><div class="rgroup-body">{btns}</div><div class="rgroup-label">Funktionen</div></div>
  <div class="rgroup low"><div class="rgroup-body">
    <div class="hint">Eine Funktion einfügen: Sie startet die Eingabe in der aktiven Zelle. Argumente trennen Sie mit Semikolon (;) oder Komma (,).</div>
  </div><div class="rgroup-label">Hinweis</div></div>
</div>"##,
        btns = btns,
        chart = icon("chart"),
        plus = icon("plus"),
    )
}

fn formulas_panel(st: &CalcState) -> String {
    format!(
        r##"<div class="ribbon-panel">
  <div class="rgroup"><div class="rgroup-body">
    <button class="rbtn keep-focus {act_formulas}" data-action="calc:toggle-formulas" title="Formeln statt Ergebnisse anzeigen">{fx}<span class="lbl">Formeln anzeigen</span></button>
    <button class="rbtn keep-focus" data-action="calc:recalc" title="Alle Formeln neu berechnen">{redo}<span class="lbl">Neu berechnen</span></button>
    <button class="rbtn keep-focus" data-action="calc:autosum" title="AutoSumme einfügen">{sigma}<span class="lbl">AutoSumme</span></button>
  </div><div class="rgroup-label">Formelüberwachung</div></div>
  <div class="rgroup"><div class="rgroup-body"><div class="hint fn-list">
    <b>Unterstützte Funktionen:</b> WENN · WENNS · WENNFEHLER · WENNNV · SUMME · MITTELWERT · MIN · MAX · ANZAHL · ANZAHL2 · PRODUKT · MEDIAN · SUMMENPRODUKT · RUNDEN · AUFRUNDEN · ABRUNDEN · KÜRZEN · ABS · GANZZAHL · REST · WURZEL · POTENZ · VORZEICHEN · EXP · LN · LOG · PI · QUOTIENT · OGRAD · GERADE · ZUFALLSZAHL · ZUFALLSBEREICH · RANG · KGRÖSST · KKLEINSTE · VARIANZ · VARIANZEN · STABW · STABWN · UND · ODER · NICHT · LÄNGE · LINKS · RECHTS · TEIL · GROSS · KLEIN · GLÄTTEN · VERKETTEN · TEXTVERKETTEN · WERT · FINDEN · SUCHEN · WECHSELN · ERSETZEN · WIEDERHOLEN · ZEICHEN · CODE · TEXT · TEXTNACH · TEXTVOR · ZÄHLENWENN · SUMMEWENN · MITTELWERTWENN · ZÄHLENWENNS · SUMMEWENNS · MITTELWERTWENNS · SVERWEIS · WVERWEIS · XVERWEIS · VERWEIS · INDEX · VERGLEICH · WAHL · ADRESSE · INDIREKT · BEREICH.VERSCHIEBEN · HEUTE · DATUM · JAHR · MONAT · TAG · STUNDE · MINUTE · SEKUNDE · WOCHENTAG · TAGE · NETTOARBEITSTAGE · ARBEITSTAG · ZEILE · SPALTE · ZEILEN · SPALTEN · ISTFEHLER · ISTNV · ISTZAHL · ISTTEXT · ISTLEER · ISTLOG · ISTKTEXT · TYP · FEHLER.TYP · ROMAN · ARABISCH · DBSUMME · DBANZAHL · DBANZAHL2 · DBMITTELWERT · DBMAX · DBMIN · DBAUSZUG · DBPRODUKT · DBSTDABW · DBSTDABWN · DBVARIANZ · DBVARIANZEN · RMZ · BW · ZW · ZZR · ZINS · NBW · IKV · ZINSZ · KAPZ · KUMZINSZ · KUMKAPITAL · LIA · DIA · GDA · GDA2 · EFFEKTIV · NOMINAL · MAXWENNS · MINWENNS · OBERGRENZE · UNTERGRENZE · VRUNDEN · FAKULTÄT · KOMBINATIONEN · GGT · KGV · SIN · COS · TAN · ARCSIN · ARCCOS · ARCTAN · ARCTAN2 · SINHYP · COSHYP · TANHYP · ARCSINHYP · ARCCOSHYP · ARCTANHYP · GRAD · BOGENMASS · IDENTISCH · SÄUBERN · FEST · GROSS2 · EDATUM · MONATSENDE · ZEIT · ZEITWERT · DATWERT · BLATT · BLÄTTER · ISTFORMEL · ISTBEZUG · FORMELTEXT · ZELLE · INFO · NV · T · N · ISTFEHL<br>
    <b>Operatoren:</b> + − * / ^ &amp; = &lt;&gt; &lt; &gt; &lt;= &gt;= % · Bezüge wie A1, $B$2, Bereich A1:B10
  </div></div><div class="rgroup-label">Funktionsreferenz</div></div>
</div>"##,
        act_formulas = if st.show_formulas { "active" } else { "" },
        fx = icon("fx"),
        redo = icon("redo"),
        sigma = "<span class=\"glyph sigma\">Σ</span>",
    )
}

fn data_panel() -> String {
    format!(
        r##"<div class="ribbon-panel">
  <div class="rgroup"><div class="rgroup-body">
    <button class="rbtn keep-focus" data-action="calc:sort:asc" title="Werte der aktiven Spalte aufsteigend sortieren">{az}<span class="lbl">A → Z</span></button>
    <button class="rbtn keep-focus" data-action="calc:sort:desc" title="Werte der aktiven Spalte absteigend sortieren">{za}<span class="lbl">Z → A</span></button>
    <button class="rbtn keep-focus" data-action="calc:autofilter" title="Autofilter ein-/ausschalten: Häkchen-Liste je Spalte in der Kopfzeile">{filteric}<span class="lbl">Autofilter</span></button>
    <button class="rbtn keep-focus" data-action="calc:filter:clear" title="Autofilter entfernen und alle Zeilen wieder anzeigen">{clearic}<span class="lbl">Filter löschen</span></button>
    <button class="rbtn keep-focus" data-action="calc:textcols" title="Markierte Spalte an einem Trennzeichen in mehrere Spalten aufteilen (mit Vorschau)">{textcols}<span class="lbl">Text in Spalten</span></button>
    <button class="rbtn keep-focus" data-action="calc:pivot" title="Pivot-Tabelle aus dem markierten Bereich erstellen (neues Blatt „Pivot“)">{pivotic}<span class="lbl">Pivot-Tabelle</span></button>
  </div><div class="rgroup-label">Sortieren, Filtern &amp; Auswerten</div></div>
  <div class="rgroup"><div class="rgroup-body">
    <button class="rbtn keep-focus" data-action="calc:datavalid" title="Datenüberprüfung: Regel für die markierten Zellen anlegen, ändern oder löschen"><span class="glyph">☑</span><span class="lbl">Datenüberprüfung</span></button>
  </div><div class="rgroup-label">Datenwerkzeuge</div></div>
  <div class="rgroup"><div class="rgroup-body"><div class="hint">Sortiert die belegten Zellen der aktiven Spalte (inklusive Formatierung).<br>Der Autofilter bekommt in der Kopfzeile jeder Spalte einen Knopf ▾ mit einer Häkchen-Liste der Werte; nicht gewählte Zeilen werden ausgeblendet.<br>Die Datenüberprüfung sperrt oder warnt bei ungültigen Eingaben (Auswahlliste, Zahl, Textlänge, Datum, Formel).</div></div><div class="rgroup-label">Hinweis</div></div>
</div>"##,
        az = "<span class=\"glyph sort-ic\">A↓Z</span>",
        za = "<span class=\"glyph sort-ic\">Z↓A</span>",
        filteric = icon("filter"),
        clearic = icon("trash"),
        textcols = icon("table"),
        pivotic = icon("table"),
    )
}

fn view_panel(st: &CalcState) -> String {
    format!(
        r##"<div class="ribbon-panel">
  <div class="rgroup"><div class="rgroup-body">
    <button class="rbtn keep-focus {act_grid}" data-action="calc:toggle-grid" title="Gitternetzlinien ein-/ausblenden">{grid}<span class="lbl">Gitternetzlinien</span></button>
  </div><div class="rgroup-label">Anzeigen</div></div>
  <div class="rgroup"><div class="rgroup-body"><div class="hint">Virtuelles Raster: Das Blatt hat {rows} Zeilen × {cols} Spalten.<br>Nur die sichtbaren Zellen werden berechnet und dargestellt.</div></div><div class="rgroup-label">Leistung</div></div>
</div>"##,
        act_grid = if st.show_grid { "active" } else { "" },
        grid = icon("grid"),
        rows = MAX_ROWS,
        cols = MAX_COLS,
    )
}

fn status_bar(st: &CalcState) -> String {
    let z = (st.zoom * 100.0).round() as i32;
    format!(
        r##"<div class="statusbar"><div class="sb-left"><span id="sb-calc-mode" class="sb-item">Bereit</span><span class="sb-sep"></span><span id="sb-calc-saved" class="sb-item">Lokal gespeichert</span></div><div class="sb-spacer"></div><div class="sb-right"><span id="sb-calc-stats" class="sb-item"></span><span class="sb-sep"></span><button class="sb-btn {act_norm}" data-action="calc:toggle-formulas" title="Normale Ansicht (Ergebnisse)">Normal</button><button class="sb-btn" data-action="calc:toggle-grid" title="Gitternetzlinien ein-/ausblenden">Gitternetz</button><span class="sb-sep"></span><button class="sb-btn" data-action="calc:zoom-out" title="Verkleinern">−</button><input type="range" id="sb-zoom" class="sb-zoom" data-field="sb-zoom" min="60" max="160" step="10" value="{z}" title="Zoom" aria-label="Zoom"><button class="sb-btn" data-action="calc:zoom-in" title="Vergrößern">+</button><span id="sb-zoom-val" class="sb-item sb-zoomval">{z} %</span></div></div>"##,
        act_norm = if st.show_formulas { "" } else { "active" },
        z = z,
    )
}

/// Inner content of the sheet tab bar (tabs + plus button). The bar itself
/// (`#calc-sheetbar`) is never re-created, only this content is replaced.
fn sheet_bar_html(st: &CalcState) -> String {
    let active = st.wb.sheet_index();
    let hidden = st.wb.sheets.iter().filter(|s| s.hidden).count();
    let nav = |act: &str, label: &str, title: &str| {
        format!("<button class=\"sheet-nav\" data-action=\"calc:{act}\" title=\"{title}\" aria-label=\"{title}\">{label}</button>")
    };
    let mut tabs = String::new();
    tabs.push_str(&nav("sheet:first", "◀◀", "Erstes Blatt"));
    tabs.push_str(&nav("sheet:prev", "◀", "Vorheriges Blatt"));
    for (i, s) in st.wb.sheets.iter().enumerate() {
        if s.hidden {
            continue;
        }
        let tab_title = dom::esc(&strudel_core::i18n::format_template(
            crate::i18n::current(),
            "Blatt „{}“ – Doppelklick zum Umbenennen, Rechtsklick für Menü",
            &[&s.name],
        ));
        tabs.push_str(&format!(
            "<div class=\"sheet-tab{}\" data-sheet=\"{i}\" data-action=\"calc:sheet:{i}\" title=\"{title}\"><span data-i18n=\"off\">{}</span></div>",
            if i == active { " active" } else { "" },
            dom::esc(&s.name),
            title = tab_title
        ));
    }
    tabs.push_str(&nav("sheet:next", "▶", "Nächstes Blatt"));
    tabs.push_str(&nav("sheet:last", "▶▶", "Letztes Blatt"));
    let hidden_note = if hidden > 0 {
        format!(
            "<div class=\"sheet-hidden\" data-action=\"calc:sheet:unhide-all\" title=\"Ausgeblendete Blätter wieder einblenden ({} ausgeblendet)\">… {}</div>",
            hidden, hidden
        )
    } else {
        String::new()
    };
    format!("{tabs}<div class=\"sheet-add\" data-action=\"calc:sheet:add\" title=\"Neues Blatt\">+</div>{hidden_note}")
}

pub fn render(app: &mut App) {
    app.calc.filter_panel = None;
    let topbar = topbar_html("Calc", &app.calc.wb.name, &app.calc.saved_label, "calc");
    let tabs = tabs_html("calc", TABS, &app.calc.tab);
    let (ribbon_body, body) = if app.calc.tab == "file" {
        let info = format!("{} Blatt/Blätter · {} belegte Zellen · automatisch lokal gespeichert", app.calc.wb.sheets.len(), used_cell_count(&app.calc.wb));
        (String::new(), backstage_html("calc", &app.calc.wb.name, &info, "Arbeitsmappe"))
    } else {
        let chart = chart_panel_html(&app.calc);
        (format!("<div class=\"ribbon-body\">{}</div>", ribbon_panel(&app.calc)), main_html(app, &chart))
    };
    dom::root().set_class_name("view-calc");
    dom::set_root_html(&format!("{topbar}<div class=\"ribbon\">{tabs}{ribbon_body}</div>{body}"));
    crate::fit_ribbon();
    after_render(app, false);
}

fn main_html(app: &App, chart: &str) -> String {
    let st = &app.calc;
    let findbar = if st.find_open { find_bar_html(st) } else { String::new() };
    format!(
        r##"<div class="app-body">
  <div class="calc-main">
    <div class="calc-formula-bar">
      <input id="calc-namebox" class="calc-namebox" value="{addr}" title="Namefeld: Zellbezug eingeben und Enter drücken" spellcheck="false" autocomplete="off">
      <span class="calc-fx" title="fx">{fx}</span>
      <input id="calc-formula" class="calc-formula-input" value="" placeholder="Wert oder Formel eingeben (z. B. =SUMME(B4:B7))" spellcheck="false" autocomplete="off">
    </div>
    <div id="calc-dv-prompt" class="calc-dv-prompt" hidden></div>
    {findbar}
    {pivotbar}
    <div class="calc-grid{grid_cls}" id="calc-grid">
      <div class="calc-corner"></div>
      <div class="calc-colheads" id="calc-colheads"></div>
      <div class="calc-rowheads" id="calc-rowheads"></div>
      <div class="calc-scroll" id="calc-scroll" tabindex="0"><div id="calc-content"></div></div>
    </div>
    <div class="calc-sheetbar" id="calc-sheetbar">{sheetbar}</div>
    {chart}
  </div>
  {status}
  <div id="calc-filter-panel-root"></div>
</div>
"##,
        addr = range_address(st),
        fx = icon("fx"),
        findbar = findbar,
        pivotbar = pivot_bar_html(st),
        grid_cls = if st.show_grid { "" } else { " no-grid" },
        sheetbar = sheet_bar_html(st),
        status = status_bar(st),
        chart = chart,
    )
}

/// Leiste über dem Raster, wenn das aktive Blatt eine Pivot-Auswertung ist.
fn pivot_bar_html(st: &CalcState) -> String {
    let sheet = &st.wb.sheets[st.wb.sheet_index()];
    let Some(p) = &sheet.pivot else { return String::new(); };
    let range = format!("{}:{}", address(p.r0.min(p.r1), p.c0.min(p.c1)), address(p.r0.max(p.r1), p.c0.max(p.c1)));
    let cols = if p.col_field.trim().is_empty() { "ohne Spaltenfeld".to_string() } else { format!("Spalten: {}", dom::esc(&p.col_field)) };
    let stale = if sheet.pivot_stale {
        r##"<span class="pv-stale" id="pv-stale" role="status">Pivot veraltet, bitte aktualisieren</span>"##
    } else {
        ""
    };
    format!(
        r##"<div class="calc-pivot-bar" id="calc-pivot-bar"><span class="pv-badge">Pivot</span><span class="pv-info">Quelle: Blatt „{src}“ · Bereich {range} · Zeilen: {row} · {cols} · Werte: {agg} von {val}</span>{stale}<span class="pv-sp"></span><button class="pv-btn" data-action="calc:pivot:refresh" title="Auswertung aus den aktuellen Quelldaten neu berechnen">Aktualisieren</button><button class="pv-btn" data-action="calc:pivot:source" title="Zum Quellblatt wechseln">Zurück zur Quelle</button></div>"##,
        src = dom::esc(&p.source_sheet),
        range = range,
        row = dom::esc(&p.row_field),
        cols = cols,
        stale = stale,
        agg = dom::esc(pivot_agg_label(&p.agg)),
        val = dom::esc(&p.val_field),
    )
}

fn used_cell_count(wb: &Workbook) -> usize {
    wb.sheets.iter().map(|s| s.cells.values().filter(|c| !c.input.trim().is_empty()).count()).sum()
}

fn after_render(app: &mut App, keep_scroll: bool) {
    let (sl, stp) = if keep_scroll {
        dom::el_by_id::<HtmlElement>("calc-scroll").map(|s| (s.scroll_left() as f64, s.scroll_top() as f64)).unwrap_or((0.0, 0.0))
    } else {
        (0.0, 0.0)
    };
    app.calc.vis = (0, 0, 0, 0);
    if let Some(sc) = dom::el_by_id::<HtmlElement>("calc-scroll") {
        if keep_scroll {
            sc.set_scroll_left(sl as i32);
            sc.set_scroll_top(stp as i32);
        }
        let _ = sc.focus();
    }
    apply_zoom_style(&app.calc);
    update_bars(app);
    render_sheetbar(app);
    render_viewport(app, true);
    sync_toolbar(app);
    if app.calc.editing.is_some() {
        mount_editor(app);
    }
}

fn apply_zoom_style(st: &CalcState) {
    let z = st.zoom.clamp(0.6, 1.6);
    if let Some(g) = dom::qs("#calc-grid") {
        let _ = g.set_attribute("style", &format!("zoom:{z}"));
    }
    let pct = (z * 100.0).round() as i32;
    if let Some(inp) = dom::el_by_id::<HtmlInputElement>("sb-zoom") {
        inp.set_value(&format!("{pct}"));
    }
    dom::set_text("sb-zoom-val", &format!("{pct} %"));
}

fn apply_zoom(app: &mut App) {
    apply_zoom_style(&app.calc);
    app.calc.vis = (0, 0, 0, 0);
    render_viewport(app, true);
}

/// Live zoom while the status-bar slider is dragged.
pub fn set_zoom_live(app: &mut App, value: &str) {
    if let Ok(v) = value.trim().parse::<f32>() {
        app.calc.zoom = (v / 100.0).clamp(0.6, 1.6);
        apply_zoom(app);
    }
}

fn cell_display_and_numeric(st: &mut CalcState, r: u32, c: u32) -> (String, bool) {
    let CalcState { wb, engine, show_formulas, .. } = st;
    let sheet = wb.sheet_index();
    if *show_formulas {
        let raw = wb.sheets[sheet].input(r, c).to_string();
        let numeric = matches!(engine.cell_value(wb, sheet, r, c), Ok(Value::Number(_)));
        return (raw, numeric);
    }
    let numeric = matches!(engine.cell_value(wb, sheet, r, c), Ok(Value::Number(_)));
    let mut text = engine.display(wb, sheet, r, c);
    if text.chars().count() > 300 {
        text = text.chars().take(300).collect::<String>() + "…";
    }
    (text, numeric)
}

fn fmt_css(fmt: &CellFormat) -> String {
    let mut s = String::new();
    if fmt.bold {
        s.push_str("font-weight:700;");
    }
    if fmt.italic {
        s.push_str("font-style:italic;");
    }
    if fmt.underline {
        s.push_str("text-decoration:underline;");
    }
    if let Some(c) = &fmt.color {
        if let Some(c) = strudel_core::safety::hex_color(c) {
            s.push_str("color:");
            s.push_str(&c);
            s.push(';');
        }
    }
    if let Some(f) = &fmt.fill {
        if let Some(f) = strudel_core::safety::hex_color(f) {
            s.push_str("background:");
            s.push_str(&f);
            s.push(';');
        }
    }
    if let Some(f) = &fmt.font {
        s.push_str("font-family:");
        s.push_str(&crate::writer_ui::font_stack(f));
        s.push(';');
    }
    if let Some(sz) = fmt.font_size {
        s.push_str(&format!("font-size:{}px;", sz * 4.0 / 3.0));
    }
    if fmt.border {
        s.push_str("border-bottom:1.5px solid #8a8886;");
    }
    s
}

fn render_viewport(app: &mut App, force_cells: bool) {
    let Some(sc) = dom::el_by_id::<HtmlElement>("calc-scroll") else { return };
    let z = app.calc.zoom.clamp(0.6, 1.6) as f64;
    let sl = sc.scroll_left() as f64 / z;
    let stp = sc.scroll_top() as f64 / z;
    let vw = (sc.client_width().max(1) as f64 / z) + 2.0;
    let vh = (sc.client_height().max(1) as f64 / z) + 2.0;
    let st = &mut app.calc;
    let sheet = st.wb.sheet_index();
    let (c0, c1, r0, r1) = {
        let sh = &st.wb.sheets[sheet];
        (col_at_x(sh, sl), col_at_x(sh, sl + vw), row_at_y(sh, stp), row_at_y(sh, stp + vh))
    };
    let new_vis = (r0, r1, c0, c1);
    let range_changed = st.vis != new_vis;
    st.vis = new_vis;
    render_headers(st, sl, stp, vw, vh);
    if force_cells || range_changed {
        render_cells_at(st);
    }
}

fn render_headers(st: &CalcState, sl: f64, stp: f64, vw: f64, vh: f64) {
    let sheet = st.wb.sheet_index();
    let sh = &st.wb.sheets[sheet];
    let (r0, r1, c0, c1) = st.vis;
    let mut colhtml = String::new();
    for c in c0.saturating_sub(1).max(1)..=(c1 + 1).min(MAX_COLS) {
        let left = col_x(sh, c) - sl;
        let w = sh.column_width(c) as f64;
        if left + w < 0.0 || left > vw {
            continue;
        }
        let active = st.sel.1 == c;
        colhtml.push_str(&format!(
            "<div class=\"calc-colhead{}\" data-col=\"{c}\" style=\"left:{left:.1}px;width:{w:.1}px\" data-action=\"calc:col:{c}\">{}</div><div class=\"calc-resize\" data-col=\"{c}\" style=\"left:{:.1}px\" title=\"{resize_title}\"></div>",
            if active { " active" } else { "" },
            column_name(c),
            left + w - 4.0,
            resize_title = crate::i18n::tr("Ziehen: Spaltenbreite ändern"),
        ));
    }
    dom::set_html("calc-colheads", &colhtml);
    let mut rowhtml = String::new();
    for r in r0.saturating_sub(1).max(1)..=(r1 + 1).min(MAX_ROWS) {
        let top = row_y(sh, r) - stp;
        let h = sh.row_height(r) as f64;
        if top + h < 0.0 || top > vh {
            continue;
        }
        let active = st.sel.0 == r;
        rowhtml.push_str(&format!(
            "<div class=\"calc-rowhead{}\" data-row=\"{r}\" style=\"top:{top:.1}px;height:{h:.1}px\" data-action=\"calc:row:{r}\">{r}</div><div class=\"calc-rowsize\" data-row=\"{r}\" style=\"top:{:.1}px\" title=\"{resize_title}\"></div>",
            if active { " active" } else { "" },
            top + h - 3.0,
            resize_title = crate::i18n::tr("Ziehen: Zeilenhöhe ändern"),
        ));
    }
    dom::set_html("calc-rowheads", &rowhtml);
}

fn shape_inner_html(sh: &Shape) -> String {
    let fill = if sh.fill.is_empty() { "transparent".to_string() } else { sh.fill.clone() };
    let line = if sh.line.is_empty() { "#2b579a".to_string() } else { sh.line.clone() };
    let w = sh.w.max(8.0);
    let h = sh.h.max(8.0);
    let color = dom::esc(&line);
    match sh.kind.as_str() {
        "ellipse" => format!(
            "<div style=\"width:100%;height:100%;box-sizing:border-box;border-radius:50%;background:{};border:2px solid {};\"></div>",
            dom::esc(&fill),
            color
        ),
        "line" | "arrow" => {
            let cy = h / 2.0;
            let head = if sh.kind == "arrow" {
                format!(
                    "<polygon points=\"{:.1},{:.1} {:.1},{:.1} {:.1},{:.1}\" fill=\"{}\"/>",
                    w,
                    cy,
                    w - 13.0,
                    cy - 7.5,
                    w - 13.0,
                    cy + 7.5,
                    color
                )
            } else {
                String::new()
            };
            let x2 = if sh.kind == "arrow" { (w - 10.0).max(1.0) } else { w };
            format!(
                "<svg width=\"100%\" height=\"100%\" viewBox=\"0 0 {w:.1} {h:.1}\" preserveAspectRatio=\"none\" style=\"display:block;overflow:visible\"><line x1=\"0\" y1=\"{cy:.1}\" x2=\"{x2:.1}\" y2=\"{cy:.1}\" stroke=\"{color}\" stroke-width=\"3\" stroke-linecap=\"round\"/>{head}</svg>"
            )
        }
        _ => format!(
            "<div style=\"width:100%;height:100%;box-sizing:border-box;background:{};border:2px solid {};\"></div>",
            dom::esc(&fill),
            color
        ),
    }
}

fn shape_style(sh: &Shape) -> String {
    format!("left:{:.1}px;top:{:.1}px;width:{:.1}px;height:{:.1}px", sh.x, sh.y, sh.w.max(8.0), sh.h.max(8.0))
}

/// Shapes of a sheet in z-order. The selected shape gets four resize handles.
fn shapes_html(sh: &Sheet, selected: Option<u32>) -> String {
    let mut out = String::new();
    for s in &sh.shapes {
        let sel = selected == Some(s.id);
        let mut handles = String::new();
        if sel {
            for h in ["nw", "ne", "sw", "se"] {
                handles.push_str(&format!(
                    "<div class=\"calc-shape-h {h}\" data-shape=\"{}\" data-handle=\"{h}\" title=\"Ziehen: Größe ändern\"></div>",
                    s.id
                ));
            }
        }
        out.push_str(&format!(
            "<div class=\"calc-shape{}\" data-shape=\"{}\" style=\"{}\" title=\"Form: ziehen zum Verschieben\">{}{}</div>",
            if sel { " selected" } else { "" },
            s.id,
            shape_style(s),
            shape_inner_html(s),
            handles
        ));
    }
    out
}

/// Hellt eine Farbe `#rrggbb` um `t` (0..1) in Richtung Weiß auf (für den Farbverlauf der Datenbalken).
fn lighten_hex(hex: &str, t: f32) -> String {
    let h = hex.trim().trim_start_matches('#');
    if h.len() < 6 {
        return "#ffffff".to_string();
    }
    let ch = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).ok();
    match (ch(0), ch(2), ch(4)) {
        (Some(r), Some(g), Some(b)) => {
            let m = |v: u8| ((v as f32) + (255.0 - v as f32) * t.clamp(0.0, 1.0)).round().clamp(0.0, 255.0) as u8;
            format!("#{:02x}{:02x}{:02x}", m(r), m(g), m(b))
        }
        _ => "#ffffff".to_string(),
    }
}

fn render_cells_at(st: &mut CalcState) {
    let sheet = st.wb.sheet_index();
    let (r0, r1, c0, c1) = st.vis;
    let mut html = String::with_capacity(24 * 1024);
    {
        let sh = &st.wb.sheets[sheet];
        let cw = total_width(sh);
        let ch = total_height(sh);
        html.push_str(&format!("<div class=\"calc-canvas\" style=\"width:{cw:.0}px;height:{ch:.0}px\"></div>"));
    }
    let editing_key = st.editing.as_ref().map(|e| (e.row, e.col));
    // Farbskalen, Datenbalken und Symbolsätze brauchen den kleinsten und größten
    // Zahlenwert ihres Bereichs (einmal je Neuzeichnen berechnet, nicht je Zelle).
    let scale_bounds: Vec<Option<(f64, f64)>> = {
        let conds = st.wb.sheets[sheet].conditionals.clone();
        let CalcState { wb, engine, .. } = st;
        let cells = &wb.sheets[sheet].cells;
        // Many rules can share one range (for example full-sheet rules), so
        // compute each range once. A fixed scan budget bounds the total work of
        // rules with different ranges. The result is indexed by rule number so
        // the per-cell loop does not search the list for every rule.
        let mut cache: HashMap<[u32; 4], Option<(f64, f64)>> = HashMap::new();
        let mut budget: usize = 200_000;
        let mut out: Vec<Option<(f64, f64)>> = vec![None; conds.len()];
        for (i, cd) in conds.iter().enumerate() {
            if !((cd.is_color_scale() && cd.colors.len() >= 2) || cd.is_data_bar() || cd.is_icon_set()) {
                continue;
            }
            let r1 = cd.range[0].max(1);
            let r2 = cd.range[2].min(MAX_ROWS);
            let c1 = cd.range[1].max(1);
            let c2 = cd.range[3].min(MAX_COLS);
            if r1 > r2 || c1 > c2 {
                continue;
            }
            let key = [r1, c1, r2, c2];
            let bounds = match cache.get(&key) {
                Some(b) => *b,
                None => {
                    let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
                    let mut aborted = false;
                    // Only stored cells can hold numbers. Iterating the sparse sheet
                    // instead of every coordinate keeps a full-sheet rule fast.
                    for (&(rr, cc), _) in cells.range((r1, c1)..=(r2, c2)) {
                        if rr > r2 {
                            break;
                        }
                        if rr < r1 || cc < c1 || cc > c2 {
                            continue;
                        }
                        if budget == 0 {
                            aborted = true;
                            break;
                        }
                        budget -= 1;
                        if let Ok(Value::Number(n)) = engine.cell_value(wb, sheet, rr, cc) {
                            lo = lo.min(n);
                            hi = hi.max(n);
                        }
                    }
                    let b = if !aborted && lo.is_finite() && hi.is_finite() { Some((lo, hi)) } else { None };
                    cache.insert(key, b);
                    b
                }
            };
            out[i] = bounds;
        }
        out
    };
    let (r0, r1, c0, c1) = if r0 == 0 { (1, 1, 1, 1) } else { (r0, r1, c0, c1) };
    for r in r0..=r1 {
        if st.wb.sheets[sheet].hidden_rows.contains(&r) {
            continue;
        }
        for c in c0..=c1 {
            let (x, y, w, h, mut fmt) = {
                let sh = &st.wb.sheets[sheet];
                // Verbundene Zellen: nur die linke obere Zelle wird gezeichnet, mit der
                // Größe des ganzen Bereichs; die übrigen Zellen bleiben leer.
                match sh.merge_containing(r, c) {
                    Some(m) if (m[0], m[1]) != (r, c) => continue,
                    Some(m) => (
                        col_x(sh, m[1]),
                        row_y(sh, m[0]),
                        col_x(sh, m[3] + 1) - col_x(sh, m[1]),
                        row_y(sh, m[2] + 1) - row_y(sh, m[0]),
                        sh.cells.get(&(r, c)).map(|cell| cell.format.clone()).unwrap_or_default(),
                    ),
                    None => (
                        col_x(sh, c),
                        row_y(sh, r),
                        sh.column_width(c) as f64,
                        sh.row_height(r) as f64,
                        sh.cells.get(&(r, c)).map(|cell| cell.format.clone()).unwrap_or_default(),
                    ),
                }
            };
            let (text, numeric) = cell_display_and_numeric(st, r, c);
            let mut extra = String::new();
            // Formel-Regeln dieser Zelle vorab auswerten (Engine braucht Zugriff auf die Arbeitsmappe).
            let expr_results: Vec<(usize, bool)> = {
                let rules: Vec<(usize, [u32; 4], String)> = st.wb.sheets[sheet]
                    .conditionals
                    .iter()
                    .enumerate()
                    .filter(|(_, cd)| cd.is_expression() && r >= cd.range[0] && r <= cd.range[2] && c >= cd.range[1] && c <= cd.range[3])
                    .map(|(i, cd)| (i, cd.range, cd.formulas.first().cloned().unwrap_or_default()))
                    .collect();
                let CalcState { wb, engine, .. } = st;
                rules.into_iter().map(|(i, range, f)| (i, !f.is_empty() && engine.eval_condition(wb, sheet, r, c, range, &f))).collect()
            };
            // Bedingte Formatierung: Regel auf den Zellwert anwenden.
            if !st.wb.sheets[sheet].conditionals.is_empty() {
                let val = {
                    let CalcState { wb, engine, .. } = st;
                    engine.cell_value(wb, sheet, r, c).unwrap_or(Value::Empty)
                };
                let mut bar_done = false;
                let mut icon_done = false;
                for (ci, cd) in st.wb.sheets[sheet].conditionals.iter().enumerate() {
                    if r < cd.range[0] || r > cd.range[2] || c < cd.range[1] || c > cd.range[3] {
                        continue;
                    }
                    let bounds = scale_bounds.get(ci).copied().flatten();
                    if cd.is_color_scale() {
                        if let (Value::Number(n), Some((lo, hi))) = (&val, bounds) {
                            if let Some(bg) = cd.scale_color(*n, lo, hi) {
                                fmt.fill = Some(bg);
                            }
                        }
                        continue;
                    }
                    if cd.is_data_bar() {
                        // Only one data bar per cell: stacking many rules would add
                        // hundreds of DOM nodes per cell and freeze the grid.
                        if bar_done {
                            continue;
                        }
                        if let (Value::Number(n), Some((lo0, hi0))) = (&val, bounds) {
                            bar_done = true;
                            let (bmin, bmax) = cd.bar_bounds();
                            let lo = bmin.unwrap_or(lo0);
                            let hi = bmax.unwrap_or(hi0);
                            let pct = if hi - lo <= 1e-12 { 100.0 } else { (((n - lo) / (hi - lo)) * 100.0).clamp(4.0, 100.0) };
                            let bar = cd.bar_color();
                            let bar_light = lighten_hex(&bar, 0.62);
                            extra.push_str(&format!(
                                "<span class=\"cf-bar\" title=\"Datenbalken\"><i style=\"width:{pct:.0}%;background:linear-gradient(90deg,{} 0%,{} 100%)\"></i></span>",
                                dom::esc(&bar),
                                dom::esc(&bar_light)
                            ));
                        }
                        continue;
                    }
                    if cd.is_icon_set() {
                        if icon_done {
                            continue;
                        }
                        if let (Value::Number(n), Some((lo, hi))) = (&val, bounds) {
                            icon_done = true;
                            let [_, yellow, green] = cd.icon_thresholds();
                            let t = if hi - lo <= 1e-12 { 100.0 } else { (((n - lo) / (hi - lo)) * 100.0).clamp(0.0, 100.0) };
                            let (cls, glyph) = if t >= green { ("up", "▲") } else if t >= yellow { ("mid", "●") } else { ("low", "▼") };
                            extra.push_str(&format!("<span class=\"cf-icon {cls}\" title=\"Symbolsatz\">{glyph}</span>"));
                        }
                        continue;
                    }
                    if cd.is_expression() {
                        if expr_results.iter().any(|(i, ok)| *i == ci && *ok) {
                            if cd.fill.is_some() {
                                fmt.fill = cd.fill.clone();
                            }
                            if cd.color.is_some() {
                                fmt.color = cd.color.clone();
                            }
                            if cd.bold {
                                fmt.bold = true;
                            }
                        }
                        continue;
                    }
                    if cd.matches(&val) {
                        if cd.fill.is_some() {
                            fmt.fill = cd.fill.clone();
                        }
                        if cd.color.is_some() {
                            fmt.color = cd.color.clone();
                        }
                        if cd.bold {
                            fmt.bold = true;
                        }
                    }
                }
            }
            let align = match fmt.align {
                HAlign::General => {
                    if numeric {
                        "flex-end"
                    } else {
                        "flex-start"
                    }
                }
                HAlign::Left => "flex-start",
                HAlign::Center => "center",
                HAlign::Right => "flex-end",
            };
            let dv_rule = st.wb.sheets[sheet].validation_at(r, c).map(|(_, v)| v.clone());
            let dv_invalid = {
                let active_bad = (r, c) == st.sel
                    && dv_rule.as_ref().map(|rule| {
                        let CalcState { wb, engine, .. } = st;
                        !engine.validation_ok(wb, sheet, r, c, rule)
                    }).unwrap_or(false);
                let checked = st.dv_check.as_ref().map(|(sh, set)| *sh == sheet && set.contains(&(r, c))).unwrap_or(false);
                active_bad || checked
            };
            let mut class = String::from("calc-cell");
            if fmt.wrap {
                class.push_str(" wrap");
            }
            if dv_invalid {
                class.push_str(" dv-invalid");
            }
            if editing_key == Some((r, c)) {
                class.push_str(" editing");
            }
            if st.find_open && !st.find_hits.is_empty() {
                if let Some(hi) = st.find_hits.iter().position(|h| *h == (sheet, r, c)) {
                    class.push_str(if st.find_cur == Some(hi) { " find-cur" } else { " find-hit" });
                }
            }
            let content = if extra.is_empty() { dom::esc(&text) } else { format!("{extra}<span class=\"cf-txt\">{}</span>", dom::esc(&text)) };
            let dv_btn = if (r, c) == st.sel && dv_rule.as_ref().map(|v| v.kind == "list" && v.show_dropdown).unwrap_or(false) {
                format!("<button class=\"calc-dv-btn\" data-action=\"calc:dv:drop:{r}:{c}\" title=\"Auswahlliste öffnen\">▾</button>")
            } else {
                String::new()
            };
            let flt_btn = if let Some(af) = st.filter.as_ref().filter(|af| af.sheet == sheet) {
                if r == af.range[0] && c >= af.range[1] && c <= af.range[3] {
                    let active = if af.allowed.get(&c).map(|s| !s.is_empty()).unwrap_or(false) { " filtered" } else { "" };
                    format!("<button class=\"calc-flt-btn{active}\" data-action=\"calc:filter:open:{c}\" title=\"Autofilter Spalte {}: Werte auswählen\">▾</button>", column_name(c))
                } else {
                    String::new()
                }
            } else {
                String::new()
            };
            html.push_str(&format!(
                "<div class=\"{class}\" data-action=\"calc:cell:{r}:{c}\" style=\"left:{x:.1}px;top:{y:.1}px;width:{w:.1}px;height:{h:.1}px;justify-content:{align};{}\">{content}{dv_btn}{flt_btn}</div>",
                fmt_css(&fmt),
            ));
        }
    }
    // Auswahlliste der Datenüberprüfung (über den Zellen, schließt beim Auswählen).
    if let Some((pr, pc)) = st.dv_panel {
        let rule = st.wb.sheets[sheet].validation_at(pr, pc).map(|(_, v)| v.clone());
        if let Some(rule) = rule.filter(|v| v.kind == "list") {
            let vals = {
                let CalcState { wb, engine, .. } = st;
                dv_list_values(wb, engine, sheet, &rule)
            };
            let sh = &st.wb.sheets[sheet];
            let px = col_x(sh, pc);
            let py = row_y(sh, pr) + sh.row_height(pr) as f64;
            let pw = (sh.column_width(pc) as f64).max(140.0);
            let mut items = String::new();
            for (i, v) in vals.iter().enumerate() {
                items.push_str(&format!("<button class=\"calc-dv-item\" data-action=\"calc:dv:pick:{i}\">{}</button>", dom::esc(v)));
            }
            if items.is_empty() {
                items.push_str("<div class=\"calc-dv-empty\">Keine Werte</div>");
            }
            html.push_str(&format!("<div class=\"calc-dv-panel\" style=\"left:{px:.1}px;top:{py:.1}px;min-width:{pw:.1}px\">{items}</div>"));
        }
    }
    // Selection box (range from anchor to active cell), fill handle and fill preview
    {
        let sh = &st.wb.sheets[sheet];
        let (r0, r1, c0, c1) = range_sorted(st);
        let (x, y, w, h) = range_rect(sh, r0, r1, c0, c1);
        html.push_str(&format!(
            "<div class=\"calc-selbox\" style=\"left:{x:.1}px;top:{y:.1}px;width:{w:.1}px;height:{h:.1}px\"><div class=\"calc-fillhandle\" title=\"Ziehen: Werte und Formeln nach unten oder rechts füllen\"></div></div>"
        ));
        if let Some(fill) = &st.fill {
            let (tr, tc) = fill.cur;
            let (fr0, fr1, fc0, fc1) = if tr > r1 {
                (r1 + 1, tr, c0, c1)
            } else if tr + 1 < r0 {
                (tr + 1, r0 - 1, c0, c1)
            } else if tc > c1 {
                (r0, r1, c1 + 1, tc)
            } else if tc + 1 < c0 {
                (r0, r1, tc + 1, c0 - 1)
            } else {
                (0, 0, 0, 0)
            };
            if fr1 >= fr0 && fc1 >= fc0 && fr0 >= 1 && fc0 >= 1 {
                let (fx, fy, fw, fh) = range_rect(sh, fr0, fr1, fc0, fc1);
                html.push_str(&format!(
                    "<div class=\"calc-fillarea\" style=\"left:{fx:.1}px;top:{fy:.1}px;width:{fw:.1}px;height:{fh:.1}px\"></div>"
                ));
            }
        }
        if let Some(ed) = &st.editing {
            let ex = col_x(sh, ed.col);
            let ey = row_y(sh, ed.row);
            let ew = (sh.column_width(ed.col) as f64).max(70.0);
            let eh = sh.row_height(ed.row) as f64;
            html.push_str(&format!(
                "<input id=\"calc-editor\" class=\"calc-editor\" style=\"left:{:.1}px;top:{:.1}px;width:{:.1}px;height:{:.1}px\" value=\"{}\" spellcheck=\"false\" autocomplete=\"off\">",
                ex - 1.0,
                ey - 1.0,
                ew + 2.0,
                eh + 2.0,
                dom::esc(&ed.text)
            ));
        }
    }
    // Shapes sit above the cells (z-order = order in the sheet).
    {
        let sh = &st.wb.sheets[sheet];
        html.push_str(&shapes_html(sh, st.shape_sel));
    }
    // Diagramme liegen über den Zellen und scrollen mit dem Blattinhalt.
    html.push_str(&charts_html(st));
    dom::set_html("calc-content", &html);
    if st.editing.is_some() {
        mount_editor_no_render(st);
    }
}

fn editor_caret_utf16(text: &str, caret_chars: usize) -> u32 {
    text.chars().take(caret_chars).map(|c| c.len_utf16() as u32).sum()
}

fn mount_editor_no_render(st: &CalcState) {
    if let Some(ed) = &st.editing {
        if let Some(input) = dom::el_by_id::<HtmlInputElement>("calc-editor") {
            let _ = input.focus();
            let pos = editor_caret_utf16(&ed.text, ed.caret);
            let _ = input.set_selection_range(pos, pos);
            // Kein scroll_into_view(): der Browser würde die Bearbeitungszelle an den
            // oberen Rand des sichtbaren Bereichs ziehen. Die Zelle ist bereits
            // sichtbar (Auswahl wurde mit ensure_visible verschoben).
        }
        let _ = st;
    }
}

fn mount_editor(app: &mut App) {
    let Some(ed) = app.calc.editing.clone() else { return };
    // Make sure the edited cell is inside the viewport.
    ensure_visible(app, ed.row, ed.col);
    render_viewport(app, true);
    let _ = dom::el_by_id::<HtmlInputElement>("calc-editor").map(|input| {
        let _ = input.focus();
        let pos = editor_caret_utf16(&ed.text, ed.caret);
        let _ = input.set_selection_range(pos, pos);
    });
    dom::set_text("sb-calc-mode", "Eingeben");
}

fn ensure_visible(app: &mut App, row: u32, col: u32) {
    let Some(sc) = dom::el_by_id::<HtmlElement>("calc-scroll") else { return };
    let sh = &app.calc.wb.sheets[app.calc.wb.sheet_index()];
    let x = col_x(sh, col);
    let y = row_y(sh, row);
    let w = sh.column_width(col) as f64;
    let h = sh.row_height(row) as f64;
    let z = app.calc.zoom.clamp(0.6, 1.6) as f64;
    let sl = sc.scroll_left() as f64 / z;
    let stp = sc.scroll_top() as f64 / z;
    let vw = sc.client_width() as f64 / z;
    let vh = sc.client_height() as f64 / z;
    let mut nsl = sl;
    let mut nstp = stp;
    if x < sl {
        nsl = x;
    } else if x + w > sl + vw {
        nsl = x + w - vw;
    }
    if y < stp {
        nstp = y;
    } else if y + h > stp + vh {
        nstp = y + h - vh + 4.0;
    }
    if nsl != sl {
        sc.set_scroll_left((nsl * z).max(0.0) as i32);
    }
    if nstp != stp {
        sc.set_scroll_top((nstp * z).max(0.0) as i32);
    }
}

fn render_sheetbar(app: &mut App) {
    dom::set_html("calc-sheetbar", &sheet_bar_html(&app.calc));
}

fn range_sorted(st: &CalcState) -> (u32, u32, u32, u32) {
    let (ar, ac) = st.anchor;
    let (br, bc) = st.sel;
    (ar.min(br), ar.max(br), ac.min(bc), ac.max(bc))
}

fn range_address(st: &CalcState) -> String {
    let (r0, r1, c0, c1) = range_sorted(st);
    if r0 == r1 && c0 == c1 {
        address(r0, c0)
    } else {
        format!("{}:{}", address(r0, c0), address(r1, c1))
    }
}

fn range_rect(sh: &Sheet, r0: u32, r1: u32, c0: u32, c1: u32) -> (f64, f64, f64, f64) {
    let x = col_x(sh, c0);
    let y = row_y(sh, r0);
    let w: f64 = (c0..=c1).map(|c| sh.column_width(c) as f64).sum();
    let h: f64 = (r0..=r1).map(|r| sh.row_height(r) as f64).sum();
    (x, y, w, h)
}

fn range_stats(st: &mut CalcState, r0: u32, r1: u32, c0: u32, c1: u32) -> String {
    let CalcState { wb, engine, .. } = st;
    let sheet = wb.sheet_index();
    let total = (r1 - r0 + 1) as u64 * (c1 - c0 + 1) as u64;
    if total > 200_000 {
        return String::new();
    }
    let mut count = 0usize;
    let mut sum = 0.0f64;
    for r in r0..=r1 {
        for c in c0..=c1 {
            let empty = wb.sheets[sheet].cells.get(&(r, c)).map(|cell| cell.input.trim().is_empty()).unwrap_or(true);
            if empty {
                continue;
            }
            if let Ok(Value::Number(n)) = engine.cell_value(wb, sheet, r, c) {
                count += 1;
                sum += n;
            }
        }
    }
    let label = format!("{}{}:{}{}", &column_name(c0), r0, &column_name(c1), r1);
    if count == 0 {
        return format!("Auswahl {label} · {total} Zellen");
    }
    format!(
        "Auswahl {label} · Summe: {} · Mittelwert: {} · Anzahl: {} · {total} Zellen",
        strudel_core::calc::format_number(sum, NumberFormat::General),
        strudel_core::calc::format_number(sum / count as f64, NumberFormat::Decimal2),
        count
    )
}

/// Enter in der Formelzeile: Eingabe übernehmen, Auswahl eine Zeile nach unten
/// (wie bei der Zellbearbeitung) und Fokus zurück aufs Blatt.
pub fn formula_bar_enter(app: &mut App) {
    formula_bar_commit(app, 1, 0);
}

/// Tab in der Formelzeile: Eingabe übernehmen und eine Spalte nach rechts
/// (Umschalt+Tab: nach links), wie bei der Zellbearbeitung.
pub fn formula_bar_tab(app: &mut App, back: bool) {
    formula_bar_commit(app, 0, if back { -1 } else { 1 });
}

fn formula_bar_commit(app: &mut App, dr: i32, dc: i32) {
    let text = dom::input_value("calc-formula");
    on_change(app, "calc-formula", &text);
    // Fokus zuerst zurück aufs Blatt, damit die Formelzeile danach den Inhalt
    // der neuen Zelle anzeigt und nicht die alte Eingabe stehen bleibt.
    dom::focus_id("calc-scroll");
    move_sel(app, dr, dc);
}

/// Escape in Formelzeile oder Namefeld: Eingabe verwerfen, Anzeige zurücksetzen.
pub fn cancel_bar_input(app: &mut App) {
    let st = &app.calc;
    let sheet = st.wb.sheet_index();
    let (r, c) = st.sel;
    let input = st.wb.sheets[sheet].input(r, c).to_string();
    if let Some(fb) = dom::el_by_id::<HtmlInputElement>("calc-formula") {
        fb.set_value(&input);
    }
    if let Some(nb) = dom::el_by_id::<HtmlInputElement>("calc-namebox") {
        nb.set_value(&address(r, c));
    }
    update_bars(app);
}

fn update_bars(app: &mut App) {
    let st = &mut app.calc;
    let sheet = st.wb.sheet_index();
    let (r0, r1, c0, c1) = range_sorted(st);
    let multi = r0 != r1 || c0 != c1;
    let (r, c) = st.sel;
    let addr = range_address(st);
    let input = st.wb.sheets[sheet].input(r, c).to_string();
    if let Some(nb) = dom::el_by_id::<HtmlInputElement>("calc-namebox") {
        if dom::active_element_id() != "calc-namebox" {
            nb.set_value(&addr);
        }
    }
    if let Some(fb) = dom::el_by_id::<HtmlInputElement>("calc-formula") {
        if dom::active_element_id() != "calc-formula" {
            fb.set_value(&input);
        }
    }
    let stats = if multi { range_stats(st, r0, r1, c0, c1) } else { column_stats(st, sheet, c) };
    dom::set_text("sb-calc-stats", &stats);
    dom::set_text("sb-calc-saved", &st.saved_label);
    let cycle = !multi && {
        let CalcState { wb, engine, .. } = st;
        is_cycle(&engine.display(wb, sheet, r, c))
    };
    let unknown = {
        let CalcState { wb, engine, .. } = st;
        engine.unknown_functions(wb, sheet)
    };
    if st.editing.is_none() {
        if cycle {
            dom::set_text("sb-calc-mode", "Zirkelbezug: Diese Zelle verweist über Formeln auf sich selbst. Bitte die Formel prüfen.");
        } else if !unknown.is_empty() {
            let names = format!(
                "{}{}",
                unknown.iter().take(4).cloned().collect::<Vec<_>>().join(", "),
                if unknown.len() > 4 { " …" } else { "" }
            );
            dom::set_text(
                "sb-calc-mode",
                &format!("Nicht unterstützte Funktion: {names}. Die Zelle zeigt den Namen in #NAME?(…). Bitte Schreibweise prüfen oder die Funktion meiden."),
            );
        } else {
            dom::set_text("sb-calc-mode", &st.mode_text);
        }
    }
    update_dv_prompt(app);
}

fn column_stats(st: &mut CalcState, sheet: usize, col: u32) -> String {
    let CalcState { wb, engine, .. } = st;
    let max_r = wb.sheets[sheet].cells.keys().filter(|(_, c)| *c == col).map(|(r, _)| *r).max().unwrap_or(0).min(5000);
    let mut count = 0usize;
    let mut sum = 0.0f64;
    let mut pct = 0usize;
    let mut cur = 0usize;
    if max_r > 0 {
        for r in 1..=max_r {
            let Some(cell) = wb.sheets[sheet].cells.get(&(r, col)) else { continue };
            if cell.input.trim().is_empty() {
                continue;
            }
            if let Ok(Value::Number(n)) = engine.cell_value(wb, sheet, r, col) {
                count += 1;
                sum += n;
                match cell.format.number {
                    NumberFormat::Percent => pct += 1,
                    NumberFormat::Currency => cur += 1,
                    _ => {}
                }
            }
        }
    }
    if count == 0 {
        return String::new();
    }
    // Show the column totals in the format the column actually uses.
    let num_fmt = if pct == count {
        NumberFormat::Percent
    } else if cur * 2 > count {
        NumberFormat::Currency
    } else {
        NumberFormat::General
    };
    let avg_fmt = if num_fmt == NumberFormat::Percent { NumberFormat::Percent } else if num_fmt == NumberFormat::Currency { NumberFormat::Currency } else { NumberFormat::Decimal2 };
    format!(
        "Spalte {} · Summe: {} · Mittelwert: {} · Anzahl: {}",
        column_name(col),
        strudel_core::calc::format_number(sum, num_fmt),
        strudel_core::calc::format_number(sum / count as f64, avg_fmt),
        count
    )
}

fn sync_toolbar(app: &mut App) {
    let st = &app.calc;
    let sheet = st.wb.sheet_index();
    let (r, c) = st.sel;
    let fmt = st.wb.sheets[sheet].cells.get(&(r, c)).map(|cell| cell.format.clone()).unwrap_or_default();
    let toggle = |action: &str, on: bool| {
        if let Some(el) = dom::qs(&format!("#app [data-action=\"{action}\"]")) {
            let _ = if on { el.class_list().add_1("active") } else { el.class_list().remove_1("active") };
        }
    };
    toggle("calc:bold", fmt.bold);
    toggle("calc:italic", fmt.italic);
    toggle("calc:underline", fmt.underline);
    toggle("calc:wrap", fmt.wrap);
    toggle("calc:border", fmt.border);
    toggle("calc:align:left", fmt.align == HAlign::Left);
    toggle("calc:align:center", fmt.align == HAlign::Center);
    toggle("calc:align:right", fmt.align == HAlign::Right);
    toggle("calc:numfmt:currency", fmt.number == NumberFormat::Currency);
    toggle("calc:numfmt:percent", fmt.number == NumberFormat::Percent);
    toggle("calc:numfmt:decimal2", fmt.number == NumberFormat::Decimal2);
    toggle("calc:numfmt:integer", fmt.number == NumberFormat::Integer);
    toggle("calc:toggle-formulas", st.show_formulas);
    toggle("calc:toggle-grid", st.show_grid);
    if let Some(sel) = dom::el_by_id::<HtmlSelectElement>("calc-font") {
        sel.set_value(fmt.font.as_deref().unwrap_or("Calibri"));
    }
    if let Some(sel) = dom::el_by_id::<HtmlSelectElement>("calc-size") {
        let v = format!("{}", fmt.font_size.unwrap_or(11.0));
        sel.set_value(&v);
        if sel.value() != v {
            sel.set_value("11");
        }
    }
    if let Some(sel) = dom::el_by_id::<HtmlSelectElement>("calc-numfmt") {
        sel.set_value(match fmt.number {
            NumberFormat::General => "general",
            NumberFormat::Integer => "integer",
            NumberFormat::Decimal2 => "decimal2",
            NumberFormat::Percent => "percent",
            NumberFormat::Currency => "currency",
            NumberFormat::Date => "date",
            NumberFormat::DateTime => "datetime",
            NumberFormat::Time => "time",
        });
    }
    if let Some(inp) = dom::el_by_id::<HtmlInputElement>("calc-color") {
        inp.set_value(&norm_hex(fmt.color.as_deref().unwrap_or("#000000"), "#000000"));
    }
    if let Some(inp) = dom::el_by_id::<HtmlInputElement>("calc-fill") {
        inp.set_value(&norm_hex(fmt.fill.as_deref().unwrap_or("#ffffff"), "#ffffff"));
    }
}

static AUTOSAVE_GEN: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// Große Arbeitsmappen werden kurz verzögert lokal gespeichert, damit das
/// Öffnen nicht auf das Serialisieren warten muss.
fn schedule_autosave_large() {
    let gen = AUTOSAVE_GEN.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1;
    let cb = Closure::once_into_js(move || {
        if AUTOSAVE_GEN.load(std::sync::atomic::Ordering::SeqCst) == gen {
            crate::with_app(|app| autosave(app));
        }
    });
    let _ = dom::win().set_timeout_with_callback_and_timeout_and_arguments_0(cb.unchecked_ref(), 140);
}

/// Diagnose für die P10-Messung: rechnet alle Formeln des aktiven Blatts
/// einmal komplett durch und leert danach den Zwischenspeicher wieder.
pub fn bench_recalc_all() -> JsValue {
    let mut ms = 0.0f64;
    let mut count = 0usize;
    let mut sum = 0.0f64;
    crate::with_app(|app| {
        let st = &mut app.calc;
        if st.wb.sheets.is_empty() {
            return;
        }
        let sheet = st.wb.sheet_index();
        let t0 = dom::now_ms();
        st.engine.invalidate();
        {
            let CalcState { wb, engine, .. } = st;
            for ((r, c), cell) in wb.sheets[sheet].cells.iter() {
                if cell.input.starts_with('=') {
                    count += 1;
                    if let Ok(Value::Number(n)) = engine.cell_value(wb, sheet, *r, *c) {
                        sum += n;
                    }
                }
            }
        }
        ms = dom::now_ms() - t0;
        st.engine.invalidate();
    });
    let arr = js_sys::Array::new();
    arr.push(&JsValue::from_f64(ms));
    arr.push(&JsValue::from_f64(count as f64));
    arr.push(&JsValue::from_f64(sum));
    arr.into()
}

pub fn autosave(app: &App) {
    dom::storage_set(STORE_CALC, &app.calc.wb.to_json());
    crate::collab::touch();
}

fn refresh_all(app: &mut App) {
    update_bars(app);
    render_viewport(app, true);
    sync_toolbar(app);
    render_sheetbar(app);
}

// ---------------------------------------------------------------------------
// Model edits
// ---------------------------------------------------------------------------

fn trim_history(st: &mut CalcState) {
    if st.undo.len() > 200 {
        let drop = st.undo.len() - 200;
        st.undo.drain(0..drop);
    }
    if st.redo.len() > 200 {
        let drop = st.redo.len() - 200;
        st.redo.drain(0..drop);
    }
}

fn set_cell_input(app: &mut App, row: u32, col: u32, text: &str) -> bool {
    set_cell_input_ex(app, row, col, text, false)
}

enum DvDecision {
    Allow,
    Stop(String, String),
    Warn(String, String),
    Info(String, String),
}

/// Messages for a rejected entry, already in the current language. Custom
/// user titles/texts stay verbatim; the default message embeds the raw value.
fn dv_rule_messages(rule: &DataValidation, text: &str) -> (String, String) {
    let title = if rule.error_title.trim().is_empty() { crate::i18n::tr("Ungültige Eingabe") } else { rule.error_title.clone() };
    let msg = if rule.error.trim().is_empty() {
        strudel_core::i18n::format_template(crate::i18n::current(), "Der Wert „{}“ ist für diese Zelle nicht erlaubt.", &[text])
    } else {
        rule.error.clone()
    };
    (title, msg)
}

fn dv_decide(app: &mut App, row: u32, col: u32, text: &str) -> DvDecision {
    let st = &mut app.calc;
    let sheet = st.wb.sheet_index();
    let Some(rule) = st.wb.sheets[sheet].validation_at(row, col).map(|(_, v)| v.clone()) else { return DvDecision::Allow };
    if !rule.show_error || text.trim().is_empty() {
        return DvDecision::Allow;
    }
    let ok = if rule.kind == "custom" {
        let before = st.wb.sheets[sheet].input(row, col).to_string();
        st.wb.set_input(sheet, row, col, text);
        st.engine.invalidate();
        let ok = {
            let CalcState { wb, engine, .. } = st;
            engine.validation_text_ok(wb, sheet, row, col, &rule, text)
        };
        st.wb.set_input(sheet, row, col, &before);
        st.engine.invalidate();
        ok
    } else {
        let CalcState { wb, engine, .. } = st;
        engine.validation_text_ok(wb, sheet, row, col, &rule, text)
    };
    if ok {
        return DvDecision::Allow;
    }
    let (title, msg) = dv_rule_messages(&rule, text);
    match rule.error_style.as_str() {
        "warning" => DvDecision::Warn(title, msg),
        "information" => DvDecision::Info(title, msg),
        _ => DvDecision::Stop(title, msg),
    }
}

fn set_cell_input_ex(app: &mut App, row: u32, col: u32, text: &str, force: bool) -> bool {
    app.calc.dv_pending = None;
    app.calc.dv_check = None;
    let before_now = {
        let st = &app.calc;
        st.wb.sheets[st.wb.sheet_index()].input(row, col).to_string()
    };
    if before_now == text {
        return true;
    }
    let mut info_msg: Option<(String, String)> = None;
    if !force {
        match dv_decide(app, row, col, text) {
            DvDecision::Allow => {}
            DvDecision::Stop(title, msg) => {
                app.calc.mode_text = "Bereit".into();
                crate::error_modal_raw(app, &title, &msg);
                return false;
            }
            DvDecision::Warn(title, msg) => {
                app.calc.dv_pending = Some((row, col, text.to_string()));
                crate::push_modal(app, crate::Modal {
                    title: format!("{}{}", crate::RAW_MODAL, title),
                    message: format!("{}{}", crate::RAW_MODAL, msg),
                    input: None,
                    formats: Vec::new(),
                    placeholder: String::new(),
                    confirm_label: "Ja".to_string(),
                    action: "calc:dv:accept".to_string(),
                    cancel: true,
                    danger: false,
                });
                return false;
            }
            DvDecision::Info(title, msg) => {
                info_msg = Some((title, msg));
            }
        }
    }
    let st = &mut app.calc;
    let sheet = st.wb.sheet_index();
    let before = st.wb.sheets[sheet].input(row, col).to_string();
    if before == text {
        return true;
    }
    st.wb.set_input(sheet, row, col, text);
    st.engine.invalidate();
    // Datum oder Uhrzeit getippt: das passende Zahlenformat gleich mitsetzen,
    // damit die Eingabe als Datum/Uhrzeit erscheint und weiterrechnet.
    let trimmed = text.trim();
    if !trimmed.is_empty() && !trimmed.starts_with('=') {
        if let Some((_, nf)) = strudel_core::calc::parse_datetime_literal(trimmed) {
            let cur = st.wb.sheets[sheet].format(row, col);
            if cur.number != nf && matches!(cur.number, NumberFormat::General | NumberFormat::Date | NumberFormat::Time | NumberFormat::DateTime) {
                let mut next_fmt = cur.clone();
                next_fmt.number = nf;
                st.wb.set_format(sheet, row, col, next_fmt.clone());
                st.undo.push(CalcChange::Format { sheet, row, col, before: cur, after: next_fmt });
            }
        }
    }
    let cycle = {
        let CalcState { wb, engine, .. } = st;
        let _ = wb;
        is_cycle(&engine.display(&st.wb, sheet, row, col))
    };
    st.undo.push(CalcChange::Input { sheet, row, col, before, after: text.to_string() });
    st.redo.clear();
    trim_history(st);
    st.saved_label = "Ungespeicherte Änderung".into();
    autosave(app);
    if cycle {
        dom::toast("Zirkelbezug: Die Formel verweist auf sich selbst. Ergebnis: #ZKREIS!. Bitte die Formel prüfen.");
    }
    if let Some((title, msg)) = info_msg {
        crate::error_modal_raw(app, &title, &msg);
    }
    true
}

/// Übernimmt die bei Fehlerstil „Warnung“ wartende Eingabe (Knopf „Ja“).
pub fn dv_accept_pending(app: &mut App) {
    if let Some((row, col, text)) = app.calc.dv_pending.take() {
        set_cell_input_ex(app, row, col, &text, true);
        refresh_all(app);
        dom::focus_id("calc-scroll");
    }
}

fn chart_edit_mutate(app: &mut App, f: impl FnOnce(&mut Chart)) {
    let Some(ch) = app.calc.chart.clone() else { return };
    let mut changed = false;
    if let Some(c) = app.calc.wb.sheets.get_mut(ch.sheet).and_then(|s| s.charts.iter_mut().find(|c| c.id == ch.id)) {
        f(c);
        changed = true;
    }
    if changed {
        app.calc.saved_label = "Ungespeicherte Änderung".into();
        autosave(app);
        render(app);
    }
}

fn chart_range_from_text(text: &str) -> Option<(u32, u32, u32, u32)> {
    let txt = text.trim().replace(' ', "");
    let parsed = if let Some((a, b)) = txt.split_once(':') {
        parse_address(a).zip(parse_address(b))
    } else {
        parse_address(&txt).map(|p| (p, p))
    }?;
    let ((r1, c1), (r2, c2)) = parsed;
    Some((r1.min(r2), r1.max(r2), c1.min(c2), c1.max(c2)))
}

pub fn on_change(app: &mut App, field: &str, value: &str) {
    if let Some(key) = field.strip_prefix("calc-pivot:") {
        match key {
            "range" => {
                app.calc.pivot_range = value.trim().to_string();
                pivot_refresh_fields(app, false);
                if app.calc.pivot_open {
                    render_pivot_ui(app);
                }
            }
            "row" => app.calc.pivot_row = value.to_string(),
            "col" => app.calc.pivot_col = value.to_string(),
            "val" => app.calc.pivot_val = value.to_string(),
            "agg" => {
                if PIVOT_AGGS.iter().any(|(id, _)| *id == value) {
                    app.calc.pivot_agg = value.to_string();
                }
            }
            _ => {}
        }
        return;
    }
    if let Some(key) = field.strip_prefix("calc-chart:") {
        match key {
            "kind" => {
                let k = value.to_string();
                if strudel_core::calc::CHART_KINDS.iter().any(|(id, _)| *id == k) {
                    chart_edit_mutate(app, |c| c.kind = k);
                } else {
                    render(app);
                }
            }
            "range" => match chart_range_from_text(value) {
                Some((r0, r1, c0, c1)) => chart_edit_mutate(app, |c| {
                    c.r0 = r0 - 1;
                    c.r1 = r1 - 1;
                    c.c0 = c0 - 1;
                    c.c1 = c1 - 1;
                }),
                None => {
                    render(app);
                    dom::toast("Ungültiger Datenbereich. Beispiel: A1:B5");
                }
            },
            "title" => {
                let v = value.trim().to_string();
                chart_edit_mutate(app, |c| c.title = v);
            }
            "xtitle" => {
                let v = value.trim().to_string();
                chart_edit_mutate(app, |c| c.x_title = v);
            }
            "ytitle" => {
                let v = value.trim().to_string();
                chart_edit_mutate(app, |c| c.y_title = v);
            }
            "legend" => {
                let v = value == "1" || value == "on";
                chart_edit_mutate(app, |c| c.show_legend = v);
            }
            "labels" => {
                let v = value == "1" || value == "on";
                chart_edit_mutate(app, |c| c.show_labels = v);
            }
            _ => {}
        }
        return;
    }
    match field {
        "calc-formula" => {
            let (r, c) = app.calc.sel;
            set_cell_input(app, r, c, value);
            refresh_all(app);
        }
        "calc-namebox" => {
            if let Some((r, c)) = parse_address(value) {
                select_cell(app, r, c);
            } else {
                update_bars(app);
                dom::toast("Ungültiger Zellbezug. Beispiel: B12");
            }
        }
        "calc-font" => {
            let v = value.trim().to_string();
            update_sel_format(app, |f| f.font = if v == "Calibri" { None } else { Some(v.clone()) });
        }
        "calc-size" => {
            if let Ok(v) = value.trim().parse::<f32>() {
                update_sel_format(app, |f| f.font_size = if (v - 11.0).abs() < 0.01 { None } else { Some(v) });
            }
        }
        "cf-kind" => {
            app.calc.cf_kind = value.to_string();
            apply_cf_mode(app);
        }
        "tc-delim" => {
            app.calc.tc_delim = value.to_string();
            render_tc_ui(app);
            if let Some(el) = dom::el_by_id::<HtmlSelectElement>("tc-delim") {
                let _ = el.focus();
            }
        }
        "tc-custom" => {
            app.calc.tc_custom = value.to_string();
            if let Some(el) = dom::el_by_id::<HtmlElement>("tc-preview") {
                let kind = app.calc.tc_delim.clone();
                let custom = app.calc.tc_custom.clone();
                el.set_inner_html(&tc_preview_inner(&app.calc, &kind, &custom));
            }
        }
        "calc-numfmt" => {
            let nf = match value {
                "integer" => NumberFormat::Integer,
                "decimal2" => NumberFormat::Decimal2,
                "percent" => NumberFormat::Percent,
                "currency" => NumberFormat::Currency,
                "date" => NumberFormat::Date,
                "datetime" => NumberFormat::DateTime,
                "time" => NumberFormat::Time,
                _ => NumberFormat::General,
            };
            update_sel_format(app, |f| f.number = nf);
        }
        "calc-color" => {
            let v = norm_hex(value, "#000000");
            update_sel_format(app, |f| f.color = if v == "#000000" { None } else { Some(v.clone()) });
        }
        "calc-fill" => {
            let v = norm_hex(value, "#ffffff");
            update_sel_format(app, |f| f.fill = if v == "#ffffff" { None } else { Some(v.clone()) });
        }
        _ => {}
    }
}

fn update_sel_format<F: Fn(&mut CellFormat)>(app: &mut App, f: F) {
    let st = &mut app.calc;
    let sheet = st.wb.sheet_index();
    let (r0, r1, c0, c1) = range_sorted(st);
    if (r1 - r0 + 1) as u64 * (c1 - c0 + 1) as u64 > 50_000 {
        dom::toast("Die Auswahl ist zu groß für eine Formatierung (höchstens 50.000 Zellen).");
        return;
    }
    let before = st.wb.sheets[sheet].cells.clone();
    let mut any = false;
    for r in r0..=r1 {
        for c in c0..=c1 {
            let cur = st.wb.sheets[sheet].format(r, c);
            let mut next = cur.clone();
            f(&mut next);
            if next != cur {
                st.wb.set_format(sheet, r, c, next);
                any = true;
            }
        }
    }
    if !any {
        return;
    }
    let after = st.wb.sheets[sheet].cells.clone();
    st.undo.push(CalcChange::Bulk { sheet, before, after });
    st.redo.clear();
    trim_history(st);
    st.engine.invalidate();
    st.saved_label = "Ungespeicherte Änderung".into();
    autosave(app);
    refresh_all(app);
}

fn select_cell(app: &mut App, r: u32, c: u32) {
    let (nr, nc) = {
        let st = &mut app.calc;
        st.sel = (r.clamp(1, MAX_ROWS), c.clamp(1, MAX_COLS));
        st.anchor = st.sel;
        st.editing = None;
        st.shape_sel = None;
        st.mode_text = "Bereit".into();
        st.sel
    };
    ensure_visible(app, nr, nc);
    update_bars(app);
    render_viewport(app, true);
    sync_toolbar(app);
}

fn move_sel(app: &mut App, dr: i32, dc: i32) {
    // Ausgeblendete Zeilen (Autofilter) werden beim Navigieren übersprungen.
    let (nr, nc) = {
        let st = &app.calc;
        let sh = &st.wb.sheets[st.wb.sheet_index()];
        let mut r = st.sel.0 as i64;
        let c = (st.sel.1 as i64 + dc as i64).clamp(1, MAX_COLS as i64);
        if dr != 0 {
            let mut guard = 0;
            loop {
                r = (r + dr.signum() as i64).clamp(1, MAX_ROWS as i64);
                guard += 1;
                if !sh.hidden_rows.contains(&(r as u32)) || guard > 1024 || (r == 1 && dr < 0) || (r == MAX_ROWS as i64 && dr > 0) {
                    break;
                }
            }
        }
        (r as u32, c as u32)
    };
    select_cell(app, nr, nc);
}

/// Extend the range selection to (r, c); the anchor stays where it is.
fn extend_cell(app: &mut App, r: u32, c: u32) {
    {
        let st = &mut app.calc;
        st.sel = (r.clamp(1, MAX_ROWS), c.clamp(1, MAX_COLS));
        st.editing = None;
        st.shape_sel = None;
        st.mode_text = "Bereit".into();
    }
    update_bars(app);
    render_viewport(app, true);
    sync_toolbar(app);
    dom::set_text("sb-calc-mode", "Bereit");
}

/// Cell under the mouse pointer (in sheet coordinates).
fn pointer_cell(app: &App, client_x: f64, client_y: f64) -> Option<(u32, u32)> {
    let sc = dom::el_by_id::<HtmlElement>("calc-scroll")?;
    let rect = sc.get_bounding_client_rect();
    let z = app.calc.zoom.clamp(0.6, 1.6) as f64;
    let x = (client_x - rect.left() + sc.scroll_left() as f64) / z;
    let y = (client_y - rect.top() + sc.scroll_top() as f64) / z;
    if x < 0.0 || y < 0.0 {
        return None;
    }
    let sh = &app.calc.wb.sheets[app.calc.wb.sheet_index()];
    Some((row_at_y(sh, y).clamp(1, MAX_ROWS), col_at_x(sh, x).clamp(1, MAX_COLS)))
}

/// Sheet coordinates of the middle of the visible scroll area.
fn visible_center(app: &App) -> (f32, f32) {
    match dom::el_by_id::<HtmlElement>("calc-scroll") {
        Some(sc) => {
            let z = app.calc.zoom.clamp(0.6, 1.6) as f64;
            let vx = sc.scroll_left() as f64 / z + sc.client_width() as f64 / z / 2.0;
            let vy = sc.scroll_top() as f64 / z + sc.client_height() as f64 / z / 2.0;
            (vx.max(0.0) as f32, vy.max(0.0) as f32)
        }
        None => (300.0, 200.0),
    }
}

fn add_shape_center(app: &mut App, kind: &str) {
    if app.calc.editing.is_some() {
        on_editor_blur(app);
    }
    let (cx, cy) = visible_center(app);
    let sheet = app.calc.wb.sheet_index();
    let (w, h) = match kind {
        "ellipse" => (140.0, 100.0),
        "line" | "arrow" => (170.0, 44.0),
        _ => (180.0, 100.0),
    };
    // Later shapes start a little further right and down so they do not hide each other.
    let n = app.calc.wb.sheets[sheet].shapes.len() as f32;
    let ox = (n * 24.0) % 120.0;
    let oy = (n * 20.0) % 100.0;
    let before = app.calc.wb.sheets[sheet].shapes.clone();
    let id = app.calc.wb.sheets[sheet].add_shape(kind, (cx - w / 2.0 + ox).max(0.0), (cy - h / 2.0 + oy).max(0.0));
    if id == 0 {
        return;
    }
    record_shape_change(&mut app.calc, sheet, before);
    app.calc.shape_sel = Some(id);
    autosave(app);
    render(app);
    dom::toast("Form eingefügt – ziehen zum Verschieben, an den Punkten ziehen zum Ändern der Größe.");
}

fn delete_selected_shape(app: &mut App) {
    let Some(id) = app.calc.shape_sel.take() else { return };
    let sheet = app.calc.wb.sheet_index();
    let before = app.calc.wb.sheets[sheet].shapes.clone();
    if app.calc.wb.sheets[sheet].remove_shape(id) {
        record_shape_change(&mut app.calc, sheet, before);
        autosave(app);
        render_viewport(app, true);
        dom::toast("Form gelöscht.");
    }
}

/// Mouse down on a shape or one of its resize handles. Returns true when handled.
pub fn on_shape_mousedown(app: &mut App, target: &Element, ev: &MouseEvent) -> bool {
    let Some(el) = target.closest(".calc-shape, .calc-shape-h").ok().flatten() else { return false };
    let Some(id) = el.get_attribute("data-shape").and_then(|v| v.parse::<u32>().ok()) else { return false };
    let handle: &'static str = match el.get_attribute("data-handle").as_deref() {
        Some("nw") => "nw",
        Some("ne") => "ne",
        Some("sw") => "sw",
        Some("se") => "se",
        _ => "move",
    };
    let sheet = app.calc.wb.sheet_index();
    let Some(shape) = app.calc.wb.sheets[sheet].shape(id).cloned() else { return false };
    if app.calc.editing.is_some() {
        on_editor_blur(app);
    }
    app.calc.shape_sel = Some(id);
    app.calc.shape_drag = Some(ShapeDrag {
        id,
        handle,
        start_x: ev.client_x() as f64,
        start_y: ev.client_y() as f64,
        orig: (shape.x, shape.y, shape.w, shape.h),
        cur: (shape.x, shape.y, shape.w, shape.h),
        moved: false,
    });
    render_viewport(app, true);
    ev.prevent_default();
    ev.stop_propagation();
    true
}

/// Mouse move while a shape is dragged or resized. Updates the DOM live.
pub fn on_shape_move(app: &mut App, client_x: f64, client_y: f64) {
    let Some(drag) = app.calc.shape_drag.as_ref() else { return };
    let z = app.calc.zoom.clamp(0.6, 1.6) as f64;
    let dx = (client_x - drag.start_x) / z;
    let dy = (client_y - drag.start_y) / z;
    let (ox, oy, ow, oh) = drag.orig;
    let (min_w, min_h) = (24.0f32, 16.0f32);
    let (rx, by) = (ox + ow, oy + oh);
    let mut nx = ox;
    let mut ny = oy;
    let mut nw = ow;
    let mut nh = oh;
    match drag.handle {
        "move" => {
            nx = (ox + dx as f32).max(0.0);
            ny = (oy + dy as f32).max(0.0);
        }
        "se" => {
            nw = (ow + dx as f32).max(min_w);
            nh = (oh + dy as f32).max(min_h);
        }
        "ne" => {
            nw = (ow + dx as f32).max(min_w);
            ny = (oy + dy as f32).min(by - min_h).max(0.0);
            nh = by - ny;
        }
        "sw" => {
            nx = (ox + dx as f32).min(rx - min_w).max(0.0);
            nw = rx - nx;
            nh = (oh + dy as f32).max(min_h);
        }
        _ => {
            // "nw"
            nx = (ox + dx as f32).min(rx - min_w).max(0.0);
            nw = rx - nx;
            ny = (oy + dy as f32).min(by - min_h).max(0.0);
            nh = by - ny;
        }
    }
    let id = drag.id;
    if let Some(d) = app.calc.shape_drag.as_mut() {
        d.cur = (nx, ny, nw, nh);
        if dx != 0.0 || dy != 0.0 {
            d.moved = true;
        }
    }
    if let Some(el) = dom::qs(&format!(".calc-shape[data-shape=\"{id}\"]")) {
        let _ = el.set_attribute("style", &format!("left:{nx:.1}px;top:{ny:.1}px;width:{nw:.1}px;height:{nh:.1}px"));
    }
}

/// Mouse up after a shape drag: keep the new position or size.
pub fn on_shape_end(app: &mut App) {
    let Some(drag) = app.calc.shape_drag.take() else { return };
    if !drag.moved {
        return;
    }
    let sheet = app.calc.wb.sheet_index();
    // Vorher-Zustand: die Form an ihrer alten Stelle, wie sie vor dem Ziehen war.
    let mut before = app.calc.wb.sheets[sheet].shapes.clone();
    if let Some(b) = before.iter_mut().find(|s| s.id == drag.id) {
        b.x = drag.orig.0;
        b.y = drag.orig.1;
        b.w = drag.orig.2;
        b.h = drag.orig.3;
    }
    if let Some(sh) = app.calc.wb.sheets[sheet].shape_mut(drag.id) {
        sh.x = drag.cur.0;
        sh.y = drag.cur.1;
        sh.w = drag.cur.2;
        sh.h = drag.cur.3;
    }
    record_shape_change(&mut app.calc, sheet, before);
    autosave(app);
    render_viewport(app, true);
}

/// Mouse down on a cell or the fill handle. Returns true when handled.
/// Mouse down on a chart: drag to move, or drag the bottom-right corner to resize.
pub fn on_chart_mousedown(app: &mut App, target: &Element, ev: &MouseEvent) -> bool {
    let Some(boxel) = target.closest(".calc-chart-box").ok().flatten() else { return false };
    if target.closest("button").ok().flatten().is_some() {
        return false;
    }
    let Some(id) = boxel.get_attribute("data-chart").and_then(|v| v.parse::<u32>().ok()) else { return false };
    let resize = target.closest(".calc-chart-resize").ok().flatten().is_some();
    let sheet = app.calc.wb.sheet_index();
    let Some(c) = app.calc.wb.sheets[sheet].charts.iter().find(|c| c.id == id).cloned() else { return false };
    if app.calc.editing.is_some() {
        on_editor_blur(app);
    }
    app.calc.chart_drag = Some(ChartDrag {
        id,
        resize,
        start_x: ev.client_x() as f64,
        start_y: ev.client_y() as f64,
        orig: (c.x, c.y, c.w, c.h),
        cur: (c.x, c.y, c.w, c.h),
        moved: false,
    });
    ev.prevent_default();
    ev.stop_propagation();
    true
}

/// Mouse move while a chart is dragged or resized. Updates the DOM live.
pub fn on_chart_move(app: &mut App, client_x: f64, client_y: f64) {
    let Some(drag) = app.calc.chart_drag.clone() else { return };
    let z = app.calc.zoom.clamp(0.6, 1.6) as f64;
    let dx = (client_x - drag.start_x) / z;
    let dy = (client_y - drag.start_y) / z;
    let (ox, oy, ow, oh) = drag.orig;
    let (nx, ny, nw, nh) = if drag.resize {
        (ox, oy, (ow + dx as f32).max(180.0), (oh + dy as f32).max(130.0))
    } else {
        ((ox + dx as f32).max(0.0), (oy + dy as f32).max(0.0), ow, oh)
    };
    if let Some(d) = app.calc.chart_drag.as_mut() {
        d.cur = (nx, ny, nw, nh);
        if dx != 0.0 || dy != 0.0 {
            d.moved = true;
        }
    }
    if let Some(el) = dom::qs(&format!(".calc-chart-box[data-chart=\"{}\"]", drag.id)) {
        let _ = el.set_attribute("style", &format!("left:{nx:.1}px;top:{ny:.1}px;width:{nw:.1}px;height:{nh:.1}px;"));
    }
}

/// Mouse up after a chart drag: keep the new position or size.
pub fn on_chart_end(app: &mut App) {
    let Some(drag) = app.calc.chart_drag.take() else { return };
    if !drag.moved {
        return;
    }
    let sheet = app.calc.wb.sheet_index();
    if let Some(c) = app.calc.wb.sheets[sheet].charts.iter_mut().find(|c| c.id == drag.id) {
        c.x = drag.cur.0;
        c.y = drag.cur.1;
        c.w = drag.cur.2;
        c.h = drag.cur.3;
    }
    app.calc.saved_label = "Ungespeicherte Änderung".into();
    autosave(app);
    render_viewport(app, true);
}

pub fn on_cell_mousedown(app: &mut App, target: &Element, ev: &MouseEvent) -> bool {
    if target.closest(".calc-fillhandle").ok().flatten().is_some() {
        if let Some((r, c)) = pointer_cell(app, ev.client_x() as f64, ev.client_y() as f64) {
            app.calc.fill = Some(FillDrag { cur: (r, c) });
            render_viewport(app, true);
        }
        return true;
    }
    // Klick auf den Autofilter-Knopf in der Kopfzelle: nicht als Zellauswahl
    // behandeln, sonst verschwindet der Knopf vor dem Klick und das Menü öffnet nie.
    if target.closest(".calc-flt-btn").ok().flatten().is_some() {
        return true;
    }
    // Gleiches für den Pfeil der Auswahlliste: erst der Klick öffnet die Liste,
    // ein Mousedown darf die Zelle nicht neu wählen (sonst verschwindet der Knopf).
    if target.closest(".calc-dv-btn").ok().flatten().is_some() {
        return true;
    }
    let Some(cell) = target.closest(".calc-cell").ok().flatten() else { return false };
    let Some(act) = cell.get_attribute("data-action") else { return false };
    let Some(rest) = act.strip_prefix("calc:cell:") else { return false };
    let mut parts = rest.split(':');
    let (Some(r), Some(c)) = (parts.next().and_then(|v| v.parse::<u32>().ok()), parts.next().and_then(|v| v.parse::<u32>().ok())) else {
        return false;
    };
    if app.calc.editing.is_some() {
        on_editor_blur(app);
    }
    app.calc.skip_click = true;
    if ev.shift_key() {
        extend_cell(app, r, c);
    } else {
        select_cell(app, r, c);
        app.calc.drag_sel = true;
    }
    true
}

/// Select the cell under the pointer for the context menu if it is outside
/// the current range.
pub fn ctx_select(app: &mut App, target: &Element) {
    let Some(cell) = target.closest(".calc-cell").ok().flatten() else { return };
    let Some(act) = cell.get_attribute("data-action") else { return };
    let Some(rest) = act.strip_prefix("calc:cell:") else { return };
    let mut parts = rest.split(':');
    let (Some(r), Some(c)) = (parts.next().and_then(|v| v.parse::<u32>().ok()), parts.next().and_then(|v| v.parse::<u32>().ok())) else {
        return;
    };
    let (r0, r1, c0, c1) = range_sorted(&app.calc);
    if r < r0 || r > r1 || c < c0 || c > c1 {
        if app.calc.editing.is_some() {
            on_editor_blur(app);
        }
        select_cell(app, r, c);
    }
}

/// Mouse move while a cell drag, range drag or fill-handle drag is active.
pub fn on_sel_move(app: &mut App, client_x: f64, client_y: f64) {
    if app.calc.fill.is_some() {
        if let Some((r, c)) = pointer_cell(app, client_x, client_y) {
            let cur = app.calc.fill.as_ref().map(|f| f.cur);
            if cur != Some((r, c)) {
                if let Some(f) = app.calc.fill.as_mut() {
                    f.cur = (r, c);
                }
                if app.calc.editing.is_none() {
                    render_cells_at(&mut app.calc);
                }
            }
        }
        return;
    }
    if app.calc.drag_sel {
        if let Some((r, c)) = pointer_cell(app, client_x, client_y) {
            if app.calc.sel != (r, c) {
                extend_cell(app, r, c);
            }
        }
    }
}

/// Mouse up: finish range drag or fill-handle drag.
pub fn on_sel_end(app: &mut App) {
    if let Some(f) = app.calc.fill.take() {
        apply_fill(app, f.cur);
        render_viewport(app, true);
    }
    if app.calc.drag_sel {
        app.calc.drag_sel = false;
        dom::focus_id("calc-scroll");
        // „Format übertragen“: Nach dem Markieren der Zielzellen Format anwenden.
        if app.calc.painter.is_some() {
            apply_painter(app);
        }
    }
}

/// Fill from the selection into the cells up to `cur` (down, up, right or left).
fn apply_fill(app: &mut App, cur: (u32, u32)) {
    let st = &mut app.calc;
    let sheet = st.wb.sheet_index();
    let (r0, r1, c0, c1) = range_sorted(st);
    let (tr, tc) = cur;
    if tr >= r0 && tr <= r1 && tc >= c0 && tc <= c1 {
        return;
    }
    let down = tr.saturating_sub(r1);
    let up = r0.saturating_sub(tr);
    let right = tc.saturating_sub(c1);
    let left = c0.saturating_sub(tc);
    let maxv = down.max(up).max(right).max(left);
    if maxv == 0 {
        return;
    }
    let h = r1 - r0 + 1;
    let w = c1 - c0 + 1;
    let mut targets: Vec<(u32, u32, u32, u32)> = Vec::new();
    if down >= up && down >= right && down >= left {
        for r in r1 + 1..=tr.min(MAX_ROWS) {
            for c in c0..=c1 {
                targets.push((r, c, r0 + (r - r0) % h, c));
            }
        }
    } else if up >= right && up >= left {
        for r in tr.max(1)..r0 {
            for c in c0..=c1 {
                targets.push((r, c, r1 - (r1 - r) % h, c));
            }
        }
    } else if right >= left {
        for c in c1 + 1..=tc.min(MAX_COLS) {
            for r in r0..=r1 {
                targets.push((r, c, r, c0 + (c - c0) % w));
            }
        }
    } else {
        for c in tc.max(1)..c0 {
            for r in r0..=r1 {
                targets.push((r, c, r, c1 - (c1 - c) % w));
            }
        }
    }
    if targets.is_empty() || targets.len() > 50_000 {
        return;
    }
    let before = st.wb.sheets[sheet].cells.clone();
    let mut count = 0usize;
    for (r, c, sr, sc) in targets {
        let src_input = st.wb.sheets[sheet].input(sr, sc).to_string();
        let new_input = strudel_core::calc::fill_value(&src_input, r as i32 - sr as i32, c as i32 - sc as i32);
        let old = st.wb.sheets[sheet].input(r, c).to_string();
        let fmt_src = st.wb.sheets[sheet].format(sr, sc);
        let fmt_old = st.wb.sheets[sheet].format(r, c);
        if old == new_input && fmt_old == fmt_src {
            continue;
        }
        st.wb.set_input(sheet, r, c, &new_input);
        if fmt_src != CellFormat::default() {
            st.wb.set_format(sheet, r, c, fmt_src);
        } else if fmt_old != CellFormat::default() {
            st.wb.set_format(sheet, r, c, CellFormat::default());
        }
        count += 1;
    }
    if count > 0 {
        let after = st.wb.sheets[sheet].cells.clone();
        st.undo.push(CalcChange::Bulk { sheet, before, after });
        st.redo.clear();
        trim_history(st);
        st.engine.invalidate();
        st.dv_check = None;
        st.saved_label = "Ungespeicherte Änderung".into();
        autosave(app);
        let st = &mut app.calc;
        st.anchor = (r0, c0);
        st.sel = if down >= up && down >= right && down >= left {
            (tr, c1)
        } else if up >= right && up >= left {
            (tr, c1)
        } else {
            (r1, tc)
        };
        refresh_all(app);
        dom::toast(&format!("{count} Zelle(n) gefüllt."));
    }
}

fn start_edit(app: &mut App, text: String, caret: usize) {
    {
        let st = &mut app.calc;
        let (r, c) = st.sel;
        let caret = caret.min(text.chars().count());
        st.editing = Some(CalcEdit { row: r, col: c, text, caret });
        st.mode_text = "Eingeben".into();
    }
    dom::set_text("sb-calc-mode", "Eingeben");
    mount_editor(app);
}

fn commit_editor(app: &mut App, text: &str) -> bool {
    let Some(ed) = app.calc.editing.take() else { return false };
    app.calc.mode_text = "Bereit".into();
    set_cell_input(app, ed.row, ed.col, text)
}

fn cancel_edit(app: &mut App) {
    if app.calc.editing.take().is_some() {
        app.calc.mode_text = "Bereit".into();
        dom::set_text("sb-calc-mode", "Bereit");
        render_viewport(app, true);
        dom::focus_id("calc-scroll");
    }
}

pub fn editor_keydown(app: &mut App, ev: &KeyboardEvent) {
    match ev.key().as_str() {
        "Enter" => {
            ev.prevent_default();
            let text = dom::input_value("calc-editor");
            let accepted = commit_editor(app, &text);
            if accepted {
                let dr = if ev.shift_key() { -1 } else { 1 };
                move_sel(app, dr, 0);
            } else {
                render_viewport(app, true);
            }
            dom::focus_id("calc-scroll");
        }
        "Tab" => {
            ev.prevent_default();
            let text = dom::input_value("calc-editor");
            let accepted = commit_editor(app, &text);
            if accepted {
                let dc = if ev.shift_key() { -1 } else { 1 };
                move_sel(app, 0, dc);
            } else {
                render_viewport(app, true);
            }
            dom::focus_id("calc-scroll");
        }
        "Escape" => {
            ev.prevent_default();
            cancel_edit(app);
        }
        _ => {}
    }
}

/// Editor lost focus (e.g. click on the ribbon): commit its value.
pub fn on_editor_blur(app: &mut App) {
    let Some(ed) = app.calc.editing.clone() else { return };
    let value = dom::el_by_id::<HtmlInputElement>("calc-editor").map(|i| i.value()).unwrap_or(ed.text);
    app.calc.editing = None;
    app.calc.mode_text = "Bereit".into();
    set_cell_input(app, ed.row, ed.col, &value);
    update_bars(app);
    render_viewport(app, true);
    sync_toolbar(app);
}

pub fn on_editor_input(app: &mut App, value: &str) {
    if let Some(ed) = app.calc.editing.as_mut() {
        ed.text = value.to_string();
        ed.caret = value.chars().count();
    }
}

// ---------------------------------------------------------------------------
// Actions
// ---------------------------------------------------------------------------

/// Kontextmenü für eine Zeilen-Kopfzelle: Auswahl merken und Menüpunkte liefern.
pub fn row_header_context(app: &mut App, r: u32) -> Vec<(&'static str, &'static str, &'static str)> {
    if app.calc.editing.is_some() {
        on_editor_blur(app);
    }
    let (r0, r1, _, _) = range_sorted(&app.calc);
    if !(r >= r0 && r <= r1 && r0 != r1) {
        select_cell(app, r, 1);
    }
    vec![
        ("plus", "Zeilen einfügen", "calc:insert:row"),
        ("trash", "Zeilen löschen", "calc:delete:row"),
        ("", "-", ""),
        ("", "Zeilenhöhe …", "calc:rowheight"),
    ]
}

/// Kontextmenü für eine Spalten-Kopfzelle.
pub fn col_header_context(app: &mut App, c: u32) -> Vec<(&'static str, &'static str, &'static str)> {
    if app.calc.editing.is_some() {
        on_editor_blur(app);
    }
    let (_, _, c0, c1) = range_sorted(&app.calc);
    if !(c >= c0 && c <= c1 && c0 != c1) {
        select_cell(app, 1, c);
    }
    vec![
        ("plus", "Spalten einfügen", "calc:insert:col"),
        ("trash", "Spalten löschen", "calc:delete:col"),
        ("", "-", ""),
        ("", "Spaltenbreite …", "calc:colwidth"),
    ]
}

fn map_sel_point(p: (u32, u32), op: SheetOp) -> (u32, u32) {
    let (pos, count) = op.pos_count();
    let map_axis = |v: u32, max: u32, insert: bool| -> u32 {
        if insert {
            if v >= pos { v.saturating_add(count).min(max) } else { v }
        } else {
            let end = pos.saturating_add(count).saturating_sub(1);
            if v < pos {
                v
            } else if v <= end {
                pos.min(max.saturating_sub(count)).max(1)
            } else {
                v - count
            }
        }
    };
    match op {
        SheetOp::InsertRows { .. } => (map_axis(p.0, MAX_ROWS, true), p.1),
        SheetOp::DeleteRows { .. } => (map_axis(p.0, MAX_ROWS, false), p.1),
        SheetOp::InsertCols { .. } => (p.0, map_axis(p.1, MAX_COLS, true)),
        SheetOp::DeleteCols { .. } => (p.0, map_axis(p.1, MAX_COLS, false)),
    }
}

fn structure_action(app: &mut App, rest: &str) {
    if app.calc.editing.is_some() {
        on_editor_blur(app);
    }
    let insert = rest.starts_with("insert:");
    let rows = rest.ends_with(":row");
    let sheet = app.calc.wb.sheet_index();
    let (r0, r1, c0, c1) = range_sorted(&app.calc);
    let (pos, mut count) = if rows { (r0, r1 - r0 + 1) } else { (c0, c1 - c0 + 1) };
    let max = if rows { MAX_ROWS } else { MAX_COLS };
    if pos == 0 {
        return;
    }
    if insert {
        count = count.min(max.saturating_sub(pos).saturating_add(1));
    } else {
        count = count.min(max.saturating_sub(pos).saturating_add(1));
    }
    if count == 0 {
        return;
    }
    let op = match (insert, rows) {
        (true, true) => SheetOp::InsertRows { pos, count },
        (false, true) => SheetOp::DeleteRows { pos, count },
        (true, false) => SheetOp::InsertCols { pos, count },
        (false, false) => SheetOp::DeleteCols { pos, count },
    };
    let sel_before = app.calc.sel;
    let anchor_before = app.calc.anchor;
    let filter_before = app.calc.filter.clone();
    let before = app.calc.wb.sheets.clone();
    app.calc.wb.apply_sheet_op(sheet, op);
    // Autofilter-Bereich und erlaubte Spalten mitführen; Zeilen neu filtern.
    let mut drop_filter = false;
    if let Some(af) = app.calc.filter.as_mut() {
        if af.sheet == sheet {
            match adjust_range_op(af.range, op) {
                Some(nr) => {
                    af.range = nr;
                    if !op.is_row() {
                        let mut nallowed: BTreeMap<u32, BTreeSet<String>> = BTreeMap::new();
                        for (col, vals) in af.allowed.iter() {
                            if let Some(nc) = match op {
                                SheetOp::InsertCols { .. } => {
                                    if *col >= pos { Some(col.saturating_add(count).min(MAX_COLS)) } else { Some(*col) }
                                }
                                SheetOp::DeleteCols { .. } => {
                                    let end = pos + count - 1;
                                    if *col < pos { Some(*col) } else if *col <= end { None } else { Some(*col - count) }
                                }
                                _ => Some(*col),
                            } {
                                nallowed.insert(nc, vals.clone());
                            }
                        }
                        af.allowed = nallowed;
                    }
                }
                None => drop_filter = true,
            }
        }
    }
    if drop_filter {
        app.calc.filter = None;
        app.calc.wb.sheets[sheet].hidden_rows.clear();
    } else if app.calc.filter.as_ref().map(|f| f.sheet == sheet).unwrap_or(false) {
        apply_filter_rows(&mut app.calc);
    }
    let sel_after = map_sel_point(sel_before, op);
    let anchor_after = map_sel_point(anchor_before, op);
    app.calc.sel = sel_after;
    app.calc.anchor = anchor_after;
    let stale_pivot = app.calc.wb.sheets.iter().any(|s| s.pivot_stale);
    let after = app.calc.wb.sheets.clone();
    let filter_after = app.calc.filter.clone();
    app.calc.undo.push(CalcChange::Structure {
        sheets_before: before,
        sheets_after: after,
        filter_before,
        filter_after,
        sel_before,
        anchor_before,
        sel_after,
        anchor_after,
    });
    app.calc.redo.clear();
    trim_history(&mut app.calc);
    app.calc.fill = None;
    app.calc.drag_sel = false;
    app.calc.filter_panel = None;
    app.calc.dv_panel = None;
    app.calc.dv_check = None;
    app.calc.dv_pending = None;
    app.calc.chart = None;
    app.calc.chart_drag = None;
    app.calc.shape_sel = None;
    app.calc.shape_drag = None;
    app.calc.mode_text = "Bereit".into();
    app.calc.saved_label = "Ungespeicherte Änderung".into();
    app.calc.engine.invalidate();
    autosave(app);
    refresh_all(app);
    render_filter_panel(app);
    let what = match (insert, rows) {
        (true, true) => if count == 1 { "1 Zeile eingefügt".to_string() } else { format!("{count} Zeilen eingefügt") },
        (false, true) => if count == 1 { "1 Zeile gelöscht".to_string() } else { format!("{count} Zeilen gelöscht") },
        (true, false) => if count == 1 { "1 Spalte eingefügt".to_string() } else { format!("{count} Spalten eingefügt") },
        (false, false) => if count == 1 { "1 Spalte gelöscht".to_string() } else { format!("{count} Spalten gelöscht") },
    };
    if stale_pivot {
        dom::toast(&format!("{what}. Pivot veraltet, bitte aktualisieren."));
    } else {
        dom::toast(&format!("{what}."));
    }
}

pub fn action(app: &mut App, rest: &str) {
    if let Some(tab) = rest.strip_prefix("tab:") {
        if app.calc.editing.is_some() {
            on_editor_blur(app);
        }
        app.calc.tab = tab.to_string();
        render(app);
        return;
    }
    if let Some(rest) = rest.strip_prefix("cell:") {
        if app.calc.skip_click {
            app.calc.skip_click = false;
            if app.calc.painter.is_some() {
                apply_painter(app);
            }
            return;
        }
        let mut parts = rest.split(':');
        if let (Some(r), Some(c)) = (parts.next().and_then(|v| v.parse::<u32>().ok()), parts.next().and_then(|v| v.parse::<u32>().ok())) {
            if app.calc.editing.is_some() {
                on_editor_blur(app);
            }
            select_cell(app, r, c);
            let _ = dom::el_by_id::<HtmlElement>("calc-scroll").map(|sc| sc.focus());
        }
        return;
    }
    if let Some(c) = rest.strip_prefix("col:") {
        if let Ok(c) = c.parse::<u32>() {
            select_cell(app, 1, c);
            dom::focus_id("calc-scroll");
            dom::toast(&format!("Spalte {} ausgewählt – Spaltenbreite über „Start → Spaltenbreite“ ändern.", column_name(c)));
        }
        return;
    }
    if let Some(r) = rest.strip_prefix("row:") {
        if let Ok(r) = r.parse::<u32>() {
            select_cell(app, r, 1);
            dom::focus_id("calc-scroll");
            dom::toast(&format!("Zeile {r} ausgewählt – Zeilenhöhe über „Start → Zeilenhöhe“ ändern."));
        }
        return;
    }
    if let Some(i) = rest.strip_prefix("sheet:") {
        if let Ok(i) = i.parse::<usize>() {
            if i < app.calc.wb.sheets.len() {
                let st = &mut app.calc;
                st.wb.active = i;
                st.sel = (1, 1);
                st.anchor = (1, 1);
                st.chart = None;
                st.editing = None;
                st.engine.invalidate();
                st.vis = (0, 0, 0, 0);
                render(app);
            }
            return;
        }
    }
    match rest {
        "insert:row" | "delete:row" | "insert:col" | "delete:col" => {
            structure_action(app, rest);
            dom::focus_id("calc-scroll");
        }
        "datavalid" => dv_open_dialog(app),
        "new" => {
            app.calc = CalcState::blank();
            autosave(app);
            render(app);
            dom::toast("Neue, leere Arbeitsmappe.");
        }
        "save" => save_file(app),
        "save-as" => ask_save_as(app),
        "open" => dom::pick_file(".json,.strudel,.csv,.tsv,.ods,application/json,text/csv,application/vnd.oasis.opendocument.spreadsheet"),
        "bold" => update_sel_format(app, |f| f.bold = !f.bold),
        "italic" => update_sel_format(app, |f| f.italic = !f.italic),
        "underline" => update_sel_format(app, |f| f.underline = !f.underline),
        "wrap" => update_sel_format(app, |f| f.wrap = !f.wrap),
        "border" => update_sel_format(app, |f| f.border = !f.border),
        "clear" => {
            clear_range(app);
            dom::focus_id("calc-scroll");
        }
        "chart" => {
            let (r0, r1, c0, c1) = range_sorted(&app.calc);
            if r0 == r1 && c0 == c1 {
                dom::toast("Bitte zuerst einen Bereich mit Daten markieren (z. B. A1:B5), dann „Diagramm“.");
                return;
            }
            let si = app.calc.wb.sheet_index();
            let (px, py) = {
                let sh = &app.calc.wb.sheets[si];
                // Unterhalb des markierten Bereichs, damit die Zellen sichtbar bleiben.
                (col_x(sh, c0), row_y(sh, r1 + 1) + 8.0)
            };
            let sh = &mut app.calc.wb.sheets[si];
            let id = sh.charts.iter().map(|c| c.id).max().unwrap_or(0) + 1;
            sh.charts.push(Chart {
                id,
                kind: "bar".into(),
                r0: r0 - 1,
                c0: c0 - 1,
                r1: r1 - 1,
                c1: c1 - 1,
                x: px as f32,
                y: py as f32,
                w: 460.0,
                h: 280.0,
                title: String::new(),
                x_title: String::new(),
                y_title: String::new(),
                show_legend: true,
                show_labels: false,
            });
            app.calc.chart = Some(ChartState { sheet: si, id });
            app.calc.saved_label = "Ungespeicherte Änderung".into();
            autosave(app);
            render(app);
            dom::toast("Diagramm aus dem markierten Bereich erstellt. Doppelklick öffnet die Bearbeitung.");
        }
        "chart-noop" => {}
        "chart-close" => {
            app.calc.chart = None;
            render(app);
        }
        "chart-use-sel" => {
            let (r0, r1, c0, c1) = range_sorted(&app.calc);
            let Some(ch) = app.calc.chart.clone() else { return };
            if let Some(c) = app.calc.wb.sheets.get_mut(ch.sheet).and_then(|s| s.charts.iter_mut().find(|c| c.id == ch.id)) {
                c.r0 = r0 - 1;
                c.r1 = r1 - 1;
                c.c0 = c0 - 1;
                c.c1 = c1 - 1;
                app.calc.saved_label = "Ungespeicherte Änderung".into();
                autosave(app);
                render(app);
                dom::toast("Markierter Bereich als Datenbereich übernommen.");
            }
        }
        other if other.starts_with("chart-edit:") => {
            if let Ok(id) = other.trim_start_matches("chart-edit:").parse::<u32>() {
                chart_edit_open(app, id);
            }
        }
        other if other.starts_with("chart-del:") || other == "chart-del" => {
            let id = other.trim_start_matches("chart-del:").parse::<u32>().ok().or_else(|| app.calc.chart.as_ref().map(|c| c.id));
            if let Some(id) = id {
                chart_delete(app, id);
            }
        }
        "zoom-in" => {
            app.calc.zoom = (app.calc.zoom + 0.1).min(1.6);
            apply_zoom(app);
        }
        "zoom-out" => {
            app.calc.zoom = (app.calc.zoom - 0.1).max(0.6);
            apply_zoom(app);
        }
        "autosum" => autosum(app),
        "cf" => cf_open_dialog(app),
        "textcols" => tc_open_dialog(app),
        "pivot" => pivot_open_dialog(app),
        "pivot:refresh" => pivot_refresh(app),
        "pivot:source" => pivot_source(app),
        "painter" => toggle_painter(app),
        "painter:lock" => lock_painter(app),
        "find" => find_open(app),
        "find-next" => find_next(app, false),
        "find-prev" => find_next(app, true),
        "find-close" => find_close(app),
        "replace-one" => replace_one(app),
        "replace-all" => replace_all(app),
        "sheet:first" => sheet_goto(app, "first"),
        "sheet:prev" => sheet_goto(app, "prev"),
        "sheet:next" => sheet_goto(app, "next"),
        "sheet:last" => sheet_goto(app, "last"),
        "sheet:dup" => sheet_duplicate(app),
        "sheet:hide" => sheet_hide(app),
        "sheet:unhide-all" => sheet_unhide_all(app),
        "autofilter" => toggle_autofilter(app),
        "undo" => undo(app),
        "redo" => redo(app),
        "recalc" => {
            app.calc.engine.invalidate();
            refresh_all(app);
            dom::toast("Alle Formeln wurden neu berechnet.");
        }
        "shape:rect" | "shape:ellipse" | "shape:line" | "shape:arrow" => {
            add_shape_center(app, rest.strip_prefix("shape:").unwrap_or("rect"));
        }
        "shape:front" | "shape:back" => {
            let Some(id) = app.calc.shape_sel else {
                dom::toast("Bitte zuerst eine Form anklicken.");
                return;
            };
            let front = rest.ends_with("front");
            let sheet = app.calc.wb.sheet_index();
            let before = app.calc.wb.sheets[sheet].shapes.clone();
            if app.calc.wb.sheets[sheet].reorder_shape(id, front) {
                record_shape_change(&mut app.calc, sheet, before);
                autosave(app);
                render_viewport(app, true);
            }
        }
        "shape:del" => delete_selected_shape(app),
        "check" => {
            let sheet = app.calc.wb.sheet_index();
            let mut keys: Vec<(u32, u32)> = app.calc.wb.sheets[sheet].cells.keys().copied().collect();
            keys.sort();
            let mut errors: Vec<(u32, u32, String)> = Vec::new();
            for (r, c) in keys {
                let text = app.calc.engine.display(&app.calc.wb, sheet, r, c);
                if text.starts_with('#') {
                    errors.push((r, c, text));
                }
            }
            if let Some((r, c, text)) = errors.first().cloned() {
                dom::toast(&format!(
                    "{} Formelfehler gefunden – erster in {}: {}",
                    errors.len(),
                    format!("{}{}", column_name(c), r),
                    text
                ));
                select_cell(app, r, c);
            } else {
                dom::toast("Prüfung abgeschlossen: keine Formelfehler gefunden.");
            }
        }
        "toggle-formulas" => {
            app.calc.show_formulas = !app.calc.show_formulas;
            refresh_all(app);
        }
        "toggle-grid" => {
            app.calc.show_grid = !app.calc.show_grid;
            if let Some(grid) = dom::qs("#calc-grid") {
                let _ = if app.calc.show_grid { grid.class_list().remove_1("no-grid") } else { grid.class_list().add_1("no-grid") };
            }
            sync_toolbar(app);
        }
        "copy" => {
            dom::focus_id("calc-scroll");
            let ok = dom::exec_command("copy", "");
            if ok {
                dom::toast("In die Zwischenablage kopiert.");
            } else {
                dom::toast("Kopieren nicht möglich – bitte Strg+C drücken.");
            }
        }
        "cut" => {
            dom::focus_id("calc-scroll");
            let ok = dom::exec_command("copy", "");
            if ok {
                clear_range(app);
                dom::focus_id("calc-scroll");
                dom::toast("Ausgeschnitten.");
            } else {
                dom::toast("Ausschneiden nicht möglich – bitte Strg+X drücken.");
            }
        }
        "paste" => {
            dom::focus_id("calc-scroll");
            dom::toast("Bitte mit Strg+V einfügen – der Browser erlaubt das Einfügen nur über die Tastatur.");
        }
        "colwidth" => {
            let c = app.calc.sel.1;
            let sh = &app.calc.wb.sheets[app.calc.wb.sheet_index()];
            let cur = sh.column_width(c).round() as i32;
            push_modal(app, crate::Modal {
                title: format!("Spaltenbreite für Spalte {}", column_name(c)),
                message: "Breite in Pixeln (24 – 600).".into(),
                input: Some(cur.to_string()),
                placeholder: "z. B. 120".into(),
                confirm_label: "Übernehmen".into(),
                action: "do:colwidth".into(),
                formats: Vec::new(),
                cancel: true,
                danger: false,
            });
        }
        "rowheight" => {
            let r = app.calc.sel.0;
            let sh = &app.calc.wb.sheets[app.calc.wb.sheet_index()];
            let cur = sh.row_height(r).round() as i32;
            push_modal(app, crate::Modal {
                title: format!("Zeilenhöhe für Zeile {r}"),
                message: "Höhe in Pixeln (12 – 400).".into(),
                input: Some(cur.to_string()),
                placeholder: "z. B. 24".into(),
                confirm_label: "Übernehmen".into(),
                action: "do:rowheight".into(),
                formats: Vec::new(),
                cancel: true,
                danger: false,
            });
        }
        "sheet:add" => {
            let name = crate::i18n::tr(&format!("Tabelle{}", app.calc.wb.sheets.len() + 1));
            push_modal(app, crate::Modal {
                title: "Neues Blatt".into(),
                message: "Name des neuen Blatts (höchstens 31 Zeichen).".into(),
                input: Some(name),
                placeholder: "Blattname".into(),
                confirm_label: "Hinzufügen".into(),
                action: "do:sheet-add".into(),
                formats: Vec::new(),
                cancel: true,
                danger: false,
            });
        }
        "sheet:rename" => {
            let name = app.calc.wb.sheet().name.clone();
            push_modal(app, crate::Modal {
                title: "Blatt umbenennen".into(),
                message: "Neuer Name des Blatts (höchstens 31 Zeichen).".into(),
                input: Some(name),
                placeholder: "Blattname".into(),
                confirm_label: "Umbenennen".into(),
                action: "do:sheet-rename".into(),
                formats: Vec::new(),
                cancel: true,
                danger: false,
            });
        }
        "sheet:delete" => {
            let name = app.calc.wb.sheet().name.clone();
            if app.calc.wb.sheets.len() <= 1 {
                dom::toast("Die Arbeitsmappe muss mindestens ein Blatt enthalten.");
                return;
            }
            push_modal(app, crate::Modal {
                title: format!("{}{}", crate::RAW_MODAL, crate::i18n::tr("Blatt löschen")),
                message: format!(
                    "{}{}",
                    crate::RAW_MODAL,
                    strudel_core::i18n::format_template(crate::i18n::current(), "Das Blatt „{}“ mit allen Inhalten wird gelöscht.", &[&name])
                ),
                input: None,
                placeholder: String::new(),
                confirm_label: "Löschen".into(),
                action: "do:sheet-delete".into(),
                formats: Vec::new(),
                cancel: true,
                danger: true,
            });
        }
        "close" => {}
        _ => {
            if let Some(a) = rest.strip_prefix("align:") {
                let al = match a {
                    "center" => HAlign::Center,
                    "right" => HAlign::Right,
                    _ => HAlign::Left,
                };
                update_sel_format(app, |f| f.align = if f.align == al { HAlign::General } else { al });
            } else if let Some(n) = rest.strip_prefix("numfmt:") {
                let nf = match n {
                    "integer" => NumberFormat::Integer,
                    "decimal2" => NumberFormat::Decimal2,
                    "percent" => NumberFormat::Percent,
                    "currency" => NumberFormat::Currency,
                    _ => NumberFormat::General,
                };
                update_sel_format(app, |f| f.number = if f.number == nf { NumberFormat::General } else { nf });
            } else if let Some(id) = rest.strip_prefix("fn:") {
                let Some((text, caret)) = fx_template(id) else { return; };
                start_edit(app, text, caret);
            } else if let Some(dir) = rest.strip_prefix("sort:") {
                sort_column(app, dir == "desc");
            } else if let Some(sub) = rest.strip_prefix("dv:") {
                dv_action(app, sub);
            } else if let Some(sub) = rest.strip_prefix("cf:") {
                cf_action(app, sub);
            } else if let Some(sub) = rest.strip_prefix("tc:") {
                tc_action(app, sub);
            } else if let Some(sub) = rest.strip_prefix("pivot:") {
                pivot_action(app, sub);
            } else if let Some(sub) = rest.strip_prefix("filter:") {
                filter_action(app, sub);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Bedingte Formatierung: Dialog zum Anlegen, Bearbeiten und Löschen von Regeln
// ---------------------------------------------------------------------------

/// Öffnet den Dialog „Bedingte Formatierung“ für die aktuelle Auswahl.
pub fn cf_open_dialog(app: &mut App) {
    if app.calc.editing.is_some() {
        on_editor_blur(app);
    }
    app.calc.tc_open = false;
    app.calc.cf_open = true;
    app.calc.cf_edit = None;
    app.calc.cf_kind = "greaterThan".to_string();
    render_cf_ui(app);
}

fn num_text(v: f64) -> String {
    if v.fract().abs() < 1e-9 {
        format!("{}", v as i64)
    } else {
        format!("{v}")
    }
}

fn cf_mode(kind: &str) -> &'static str {
    match kind {
        "colorScale" => "scale",
        "containsText" => "text",
        "between" | "notBetween" => "between",
        "expression" => "formula",
        "dataBar" => "bar",
        "iconSet" => "icons",
        _ => "value",
    }
}

/// Zeigt die Felder passend zur gewählten Regelart (ohne Neuzeichnen).
fn apply_cf_mode(app: &App) {
    if let Some(d) = dom::el_by_id::<HtmlElement>("cf-dialog") {
        let _ = d.set_class_name(&format!("modal cf-dialog mode-{}", cf_mode(&app.calc.cf_kind)));
    }
}

fn cf_hex_or(value: &str, fallback: &str) -> String {
    norm_hex(value, fallback)
}

/// Beschreibt eine Regel in einem Satz für die Liste im Dialog.
fn cf_describe(c: &Conditional) -> String {
    let r = c.range;
    let range = if r[0] == r[2] && r[1] == r[3] {
        format!("{}{}", column_name(r[1]), r[0])
    } else {
        format!("{}{}:{}{}", column_name(r[1]), r[0], column_name(r[3]), r[2])
    };
    let plain = |s: &str| s.trim().trim_matches('"').to_string();
    if c.is_color_scale() {
        return format!("{}: Farbskala ({} Farben: {})", range, c.colors.len(), c.colors.join(" → "));
    }
    if c.is_data_bar() {
        let (mn, mx) = c.bar_bounds();
        let mut extra = String::new();
        if let Some(v) = mn {
            extra.push_str(&crate::i18n::tr(&format!(", Mindestwert {}", num_text(v))));
        }
        if let Some(v) = mx {
            extra.push_str(&crate::i18n::tr(&format!(", Höchstwert {}", num_text(v))));
        }
        return format!("{}: Datenbalken (Farbe {})", range, format!("{}{}", c.bar_color(), extra));
    }
    if c.is_icon_set() {
        let [_, y, g] = c.icon_thresholds();
        return format!("{}: Symbolsatz ▲ ● ▼ (gelb ab {:.0} %, grün ab {:.0} %)", range, y, g);
    }
    if c.is_expression() {
        let f = plain(c.formulas.first().map(|s| s.as_str()).unwrap_or(""));
        let mut parts = Vec::new();
        if let Some(fill) = &c.fill {
            parts.push(crate::i18n::tr(&format!("Füllung {fill}")));
        }
        if let Some(col) = &c.color {
            parts.push(crate::i18n::tr(&format!("Schrift {col}")));
        }
        if c.bold {
            parts.push(crate::i18n::tr("fett"));
        }
        let desc = format!("{}{}", f, if parts.is_empty() { String::new() } else { format!(" · {}", parts.join(", ")) });
        return format!("{}: Formel = {}", range, desc);
    }
    let what = if c.is_text_rule() {
        format!("Text enthält „{}“", plain(c.formulas.first().map(|s| s.as_str()).unwrap_or("")))
    } else {
        let op = match c.operator() {
            "greaterThan" => "größer als",
            "greaterThanOrEqual" => "größer oder gleich",
            "lessThan" => "kleiner als",
            "lessThanOrEqual" => "kleiner oder gleich",
            "equal" => "gleich",
            "notEqual" => "ungleich",
            "between" => "zwischen",
            _ => "nicht zwischen",
        };
        let vals: Vec<String> = c.formulas.iter().map(|s| plain(s)).collect();
        format!("Zellwert {} {}", op, vals.join(" und "))
    };
    let mut parts = Vec::new();
    if let Some(f) = &c.fill {
        parts.push(format!("Füllung {f}"));
    }
    if let Some(col) = &c.color {
        parts.push(format!("Schrift {col}"));
    }
    if c.bold {
        parts.push("fett".to_string());
    }
    format!("{}: {}{}", range, what, if parts.is_empty() { String::new() } else { format!(" · {}", parts.join(", ")) })
}

/// HTML des Dialogs „Bedingte Formatierung“ (Liste + Formular).
fn cf_dialog_html(app: &App) -> String {
    let st = &app.calc;
    let sheet = st.wb.sheet_index();
    let sh = &st.wb.sheets[sheet];
    let (r0, r1, c0, c1) = range_sorted(st);
    let sel_text = if r0 == r1 && c0 == c1 {
        format!("{}{}", column_name(c0), r0)
    } else {
        format!("{}{}:{}{}", column_name(c0), r0, column_name(c1), r1)
    };
    let editing = st.cf_edit.and_then(|i| sh.conditionals.get(i).map(|c| (i, c)));
    // Formularwerte: beim Bearbeiten aus der Regel, sonst Vorgaben.
    let (kind, val, val2, fill, color, bold, low, mid, high) = match editing {
        Some((_, c)) => {
            let v1 = c.formulas.first().map(|s| s.trim().trim_matches('"').to_string()).unwrap_or_default();
            let v2 = c.formulas.get(1).map(|s| s.trim().trim_matches('"').to_string()).unwrap_or_default();
            let colors = |i: usize, def: &str| c.colors.get(i).cloned().unwrap_or_else(|| def.to_string());
            (
                c.op.clone(),
                v1,
                v2,
                c.fill.clone().unwrap_or_else(|| "#ffe699".into()),
                c.color.clone().unwrap_or_else(|| "#9c0006".into()),
                c.bold,
                colors(0, "#f8696b"),
                colors(1, "#ffeb84"),
                colors(2, "#63be7b"),
            )
        }
        None => (
            st.cf_kind.clone(),
            String::new(),
            String::new(),
            "#ffe699".to_string(),
            "#9c0006".to_string(),
            false,
            "#f8696b".to_string(),
            "#ffeb84".to_string(),
            "#63be7b".to_string(),
        ),
    };
    let formula = match editing {
        Some((_, c)) if c.is_expression() => c.formulas.first().cloned().unwrap_or_default(),
        _ => String::new(),
    };
    let bar = match editing {
        Some((_, c)) if c.is_data_bar() => c.bar_color(),
        _ => "#638ec6".to_string(),
    };
    let (bar_min_mode, bar_min, bar_max_mode, bar_max) = match editing {
        Some((_, c)) if c.is_data_bar() => {
            let (mn, mx) = c.bar_bounds();
            (
                if mn.is_some() { "value".to_string() } else { "auto".to_string() },
                mn.map(num_text).unwrap_or_default(),
                if mx.is_some() { "value".to_string() } else { "auto".to_string() },
                mx.map(num_text).unwrap_or_default(),
            )
        }
        _ => ("auto".to_string(), String::new(), "auto".to_string(), String::new()),
    };
    let mode_opts = |cur: &str| -> String {
        format!(
            "<option value=\"auto\"{}>Automatisch</option><option value=\"value\"{}>Wert</option>",
            if cur == "auto" { " selected" } else { "" },
            if cur == "value" { " selected" } else { "" }
        )
    };
    let kinds = [
        ("greaterThan", "Zellwert ist größer als"),
        ("greaterThanOrEqual", "Zellwert ist größer oder gleich"),
        ("lessThan", "Zellwert ist kleiner als"),
        ("lessThanOrEqual", "Zellwert ist kleiner oder gleich"),
        ("equal", "Zellwert ist gleich"),
        ("notEqual", "Zellwert ist ungleich"),
        ("between", "Zellwert liegt zwischen … und …"),
        ("containsText", "Text enthält …"),
        ("colorScale", "Farbskala (3 Farben: klein – Mitte – groß)"),
        ("expression", "Formel: Regel gilt, wenn die Formel WAHR ergibt"),
        ("dataBar", "Datenbalken (Balkenlänge nach Wert)"),
        ("iconSet", "Symbolsatz (▲ grün, ● gelb, ▼ rot nach Wert)"),
    ];
    let kinds: String = kinds
        .iter()
        .map(|(v, l)| format!("<option value=\"{v}\"{sel}>{l}</option>", sel = if *v == kind { " selected" } else { "" }))
        .collect();
    let mut list = String::new();
    for (i, c) in sh.conditionals.iter().enumerate() {
        let swatch = if c.is_data_bar() {
            format!("<span class=\"cf-swatch\" style=\"background:linear-gradient(90deg,{} 62%,#fff 62%)\">▮</span>", cf_hex_or(&c.bar_color(), "#638ec6"))
        } else if c.is_icon_set() {
            "<span class=\"cf-swatch cf-swatch-icons\">▲●▼</span>".to_string()
        } else if c.is_color_scale() && c.colors.len() >= 2 {
            let stops: Vec<String> = c.colors.iter().map(|h| cf_hex_or(h, "#ffffff")).collect();
            format!("<span class=\"cf-swatch\" style=\"background:linear-gradient(90deg,{})\"></span>", stops.join(","))
        } else {
            format!(
                "<span class=\"cf-swatch\" style=\"background:{};color:{}\">A</span>",
                cf_hex_or(c.fill.as_deref().unwrap_or("#ffffff"), "#ffffff"),
                cf_hex_or(c.color.as_deref().unwrap_or("#000000"), "#000000")
            )
        };
        let active = if st.cf_edit == Some(i) { " active" } else { "" };
        list.push_str(&format!(
            "<div class=\"cf-item{active}\">{swatch}<span class=\"cf-desc\">{desc}</span><button class=\"cf-mini keep-focus\" data-action=\"calc:cf:edit:{i}\" title=\"Regel bearbeiten\">Bearbeiten…</button><button class=\"cf-mini danger keep-focus\" data-action=\"calc:cf:del:{i}\" title=\"Regel löschen\">Löschen</button></div>",
            active = active,
            desc = dom::esc(&cf_describe(c)),
        ));
    }
    if list.is_empty() {
        list = "<div class=\"cf-empty\">Noch keine Regeln auf diesem Blatt. Markieren Sie Zellen, wählen Sie unten eine Regel und klicken Sie auf „Regel hinzufügen“.<br>Beim Öffnen einer .xlsx- oder .ods-Datei werden Regeln übernommen und hier angezeigt.</div>".to_string();
    }
    let primary = match editing {
        Some(_) => "<button class=\"btn primary keep-focus\" data-action=\"calc:cf:save\">Änderung übernehmen</button><button class=\"btn keep-focus\" data-action=\"calc:cf:cancel-edit\">Abbrechen</button>".to_string(),
        None => "<button class=\"btn primary keep-focus\" data-action=\"calc:cf:add\">Regel hinzufügen</button>".to_string(),
    };
    format!(
        r##"<div class="modal-backdrop">
  <div id="cf-dialog" class="modal cf-dialog mode-{mode}" data-action="modal:noop" role="dialog" aria-label="Bedingte Formatierung">
    <h3>Bedingte Formatierung</h3>
    <p class="cf-sub" data-i18n="off">{sub}</p>
    <div class="cf-list">{list}</div>
    <div class="cf-form">
      <div class="cf-field"><label for="cf-kind">Regel</label><select id="cf-kind" class="modal-select" data-field="cf-kind">{kinds}</select></div>
      <div class="cf-field cf-for" data-for="value text"><label for="cf-val">Vergleichswert / Text</label><input id="cf-val" type="text" value="{val}" placeholder="Zahl oder Text, z. B. 10000 oder Dez" spellcheck="false" autocomplete="off"></div>
      <div class="cf-field cf-for" data-for="between"><label for="cf-val2">und (bis)</label><input id="cf-val2" type="text" value="{val2}" placeholder="Obergrenze, z. B. 20000" spellcheck="false" autocomplete="off"></div>
      <div class="cf-field cf-for" data-for="formula"><label for="cf-formula">Formel</label><input id="cf-formula" type="text" value="{formula}" placeholder="z. B. =B4&gt;15000 (gilt für die 1. Zelle des Bereichs)" spellcheck="false" autocomplete="off"></div>
      <div class="cf-colors cf-for" data-for="value text between expression">
        <label>Füllfarbe <input type="color" id="cf-fill" value="{fill}"></label>
        <label>Schriftfarbe <input type="color" id="cf-color" value="{color}"></label>
        <label class="cf-check"><input type="checkbox" id="cf-bold"{bold_chk}> fett</label>
      </div>
      <div class="cf-colors cf-for" data-for="scale">
        <label>Klein <input type="color" id="cf-low" value="{low}"></label>
        <label>Mitte <input type="color" id="cf-mid" value="{mid}"></label>
        <label>Groß <input type="color" id="cf-high" value="{high}"></label>
      </div>
      <div class="cf-colors cf-for" data-for="bar">
        <label>Balkenfarbe <input type="color" id="cf-bar" value="{bar}"></label>
      </div>
      <div class="cf-field cf-barbounds cf-for" data-for="bar">
        <div class="cf-barrow"><label for="cf-bar-min-mode">Minimum</label><select id="cf-bar-min-mode" class="modal-select" data-field="cf-bar-min-mode">{min_opts}</select><input id="cf-bar-min" class="cf-barval" type="text" value="{min_val}" placeholder="z. B. 0 (bei Wert)" spellcheck="false" autocomplete="off"></div>
        <div class="cf-barrow"><label for="cf-bar-max-mode">Maximum</label><select id="cf-bar-max-mode" class="modal-select" data-field="cf-bar-max-mode">{max_opts}</select><input id="cf-bar-max" class="cf-barval" type="text" value="{max_val}" placeholder="z. B. 100 (bei Wert)" spellcheck="false" autocomplete="off"></div>
        <div class="cf-hint">Automatisch: kleinster bzw. größter Wert im Bereich. „Wert“: fester Mindest- bzw. Höchstwert für die Balkenlänge (Zahlenfeld daneben).</div>
      </div>
      <div class="cf-field cf-for" data-for="icons"><div class="cf-hint">Drei Zeichen nach dem Wert im markierten Bereich: ▲ grün ab 67 %, ● gelb ab 33 %, ▼ rot darunter (Anteil am kleinsten bis größten Wert).</div></div>
      <div class="cf-actions">{primary}<button class="btn keep-focus" data-action="calc:cf:close">Schließen</button></div>
    </div>
  </div>
</div>"##,
        mode = cf_mode(&kind),
        sub = dom::esc(&strudel_core::i18n::format_template(crate::i18n::current(), "Blatt „{}“ · Auswahl: <b>{}</b>", &[&sh.name, &sel_text])),
        list = list,
        kinds = kinds,
        val = dom::esc(&val),
        val2 = dom::esc(&val2),
        fill = cf_hex_or(&fill, "#ffe699"),
        color = cf_hex_or(&color, "#9c0006"),
        bold_chk = if bold { " checked" } else { "" },
        low = cf_hex_or(&low, "#f8696b"),
        mid = cf_hex_or(&mid, "#ffeb84"),
        high = cf_hex_or(&high, "#63be7b"),
        formula = dom::esc(&formula),
        bar = cf_hex_or(&bar, "#638ec6"),
        min_opts = mode_opts(&bar_min_mode),
        max_opts = mode_opts(&bar_max_mode),
        min_val = dom::esc(&bar_min),
        max_val = dom::esc(&bar_max),
        primary = primary,
    )
}

/// Zeichnet den Dialog in `#modal-root` (leert ihn, wenn er zu ist).
pub fn render_cf_ui(app: &App) {
    if app.calc.cf_open {
        dom::set_html("modal-root", &cf_dialog_html(app));
    } else {
        dom::set_html("modal-root", "");
    }
}

/// Liest das Formular und baut daraus eine Regel für den Bereich `range`.
fn cf_rule_from_form(range: [u32; 4]) -> Result<Conditional, String> {
    let kind = dom::input_value("cf-kind");
    let mut c = Conditional { range, op: kind.clone(), formulas: Vec::new(), fill: None, color: None, bold: false, colors: Vec::new() };
    let val = dom::input_value("cf-val").trim().to_string();
    // Füll-, Schriftfarbe und „fett“ gelten für Zellwert-, Text- und Formel-Regeln.
    let set_styles = |c: &mut Conditional| {
        c.fill = Some(norm_hex(&dom::input_value("cf-fill"), "#ffe699"));
        c.color = Some(norm_hex(&dom::input_value("cf-color"), "#9c0006"));
        c.bold = dom::el_by_id::<HtmlInputElement>("cf-bold").map(|i| i.checked()).unwrap_or(false);
    };
    match kind.as_str() {
        "dataBar" => {
            c.colors = vec![norm_hex(&dom::input_value("cf-bar"), "#638ec6")];
            let mut bounds = [String::new(), String::new()];
            for (i, (mid, vid, what)) in [
                ("cf-bar-min-mode", "cf-bar-min", "Mindestwert"),
                ("cf-bar-max-mode", "cf-bar-max", "Höchstwert"),
            ]
            .iter()
            .enumerate()
            {
                if dom::input_value(mid) == "value" {
                    let t = dom::input_value(vid).trim().replace(',', ".");
                    if t.is_empty() {
                        return Err(format!("Bitte für den {what} eine Zahl eingeben (z. B. 0)."));
                    }
                    if t.parse::<f64>().is_err() {
                        return Err(format!("Bitte für den {what} eine Zahl eingeben (z. B. 0)."));
                    }
                    bounds[i] = t;
                }
            }
            if !bounds[0].is_empty() && !bounds[1].is_empty() {
                if let (Ok(mn), Ok(mx)) = (bounds[0].parse::<f64>(), bounds[1].parse::<f64>()) {
                    if mx <= mn {
                        return Err("Der Höchstwert muss größer als der Mindestwert sein.".into());
                    }
                }
            }
            if !bounds[0].is_empty() || !bounds[1].is_empty() {
                c.formulas = bounds.to_vec();
            }
            return Ok(c);
        }
        "iconSet" => {
            return Ok(c);
        }
        "expression" => {
            let formula = dom::input_value("cf-formula").trim().trim_start_matches('=').trim().to_string();
            if formula.is_empty() {
                return Err("Bitte eine Formel eingeben, z. B. =B4>15000.".into());
            }
            c.formulas.push(formula);
            set_styles(&mut c);
            return Ok(c);
        }
        "containsText" => {
            if val.is_empty() {
                return Err("Bitte den Text eingeben, der in der Zelle vorkommen soll.".into());
            }
            set_styles(&mut c);
            c.formulas.push(val.trim_matches('"').to_string());
        }
        "colorScale" => {
            c.colors = vec![
                norm_hex(&dom::input_value("cf-low"), "#f8696b"),
                norm_hex(&dom::input_value("cf-mid"), "#ffeb84"),
                norm_hex(&dom::input_value("cf-high"), "#63be7b"),
            ];
        }
        op => {
            set_styles(&mut c);
            let num = |raw: &str, what: &str| -> Result<String, String> {
                let t = raw.trim().replace(',', ".");
                if t.parse::<f64>().is_ok() {
                    Ok(t)
                } else {
                    Err(format!("Bitte für {what} eine Zahl eingeben (z. B. 10000)."))
                }
            };
            if !val.is_empty() && val.parse::<f64>().is_err() && (op == "equal" || op == "notEqual") {
                // Textvergleich: in Anführungszeichen, wie in der Datei.
                c.formulas.push(format!("\"{}\"", val.trim_matches('"')));
            } else {
                if val.is_empty() {
                    return Err("Bitte einen Vergleichswert eingeben (z. B. 10000).".into());
                }
                c.formulas.push(num(&val, "den Vergleichswert")?);
                if op == "between" || op == "notBetween" {
                    let v2 = dom::input_value("cf-val2");
                    if v2.trim().is_empty() {
                        return Err("Bitte die Obergrenze eingeben (Feld „und (bis)“).".into());
                    }
                    c.formulas.push(num(&v2, "die Obergrenze")?);
                }
            }
        }
    }
    Ok(c)
}

/// Übernimmt eine geänderte Regelliste: merkt sie für Rückgängig, speichert lokal und zeichnet neu.
fn apply_cf_change(app: &mut App, sheet: usize, before: Vec<Conditional>, after: Vec<Conditional>) {
    if before == after {
        return;
    }
    {
        let st = &mut app.calc;
        st.wb.sheets[sheet].conditionals = after.clone();
        st.undo.push(CalcChange::Conditionals { sheet, before, after });
        st.redo.clear();
        trim_history(st);
        st.saved_label = "Ungespeicherte Änderung".into();
    }
    autosave(app);
    refresh_all(app);
}

/// Aktionen des Dialogs (`cf:add`, `cf:save`, `cf:edit:N`, `cf:del:N`, …).
pub fn cf_action(app: &mut App, sub: &str) {
    if !app.calc.cf_open {
        return;
    }
    match sub {
        "add" | "save" => {
            let sheet = app.calc.wb.sheet_index();
            let before = app.calc.wb.sheets[sheet].conditionals.clone();
            let range = if sub == "save" {
                match app.calc.cf_edit.and_then(|i| before.get(i)) {
                    Some(c) => c.range,
                    None => return,
                }
            } else {
                let (r0, r1, c0, c1) = range_sorted(&app.calc);
                [r0, c0, r1, c1]
            };
            let rule = match cf_rule_from_form(range) {
                Ok(r) => r,
                Err(msg) => {
                    dom::toast(&msg);
                    return;
                }
            };
            let mut after = before.clone();
            if sub == "save" {
                if let Some(i) = app.calc.cf_edit {
                    if i < after.len() {
                        after[i] = rule;
                    }
                }
            } else {
                after.push(rule);
            }
            apply_cf_change(app, sheet, before, after);
            app.calc.cf_edit = None;
            dom::toast(if sub == "save" { "Regel geändert." } else { "Regel hinzugefügt." });
            render_cf_ui(app);
        }
        "close" => {
            app.calc.cf_open = false;
            app.calc.cf_edit = None;
            render_cf_ui(app);
        }
        "cancel-edit" => {
            app.calc.cf_edit = None;
            render_cf_ui(app);
        }
        other => {
            if let Some(i) = other.strip_prefix("edit:").and_then(|v| v.parse::<usize>().ok()) {
                let sheet = app.calc.wb.sheet_index();
                if let Some(c) = app.calc.wb.sheets[sheet].conditionals.get(i) {
                    app.calc.cf_edit = Some(i);
                    app.calc.cf_kind = c.op.clone();
                    render_cf_ui(app);
                }
            } else if let Some(i) = other.strip_prefix("del:").and_then(|v| v.parse::<usize>().ok()) {
                let sheet = app.calc.wb.sheet_index();
                let before = app.calc.wb.sheets[sheet].conditionals.clone();
                if i < before.len() {
                    let mut after = before.clone();
                    after.remove(i);
                    apply_cf_change(app, sheet, before, after);
                    app.calc.cf_edit = match app.calc.cf_edit {
                        Some(e) if e == i => None,
                        Some(e) if e > i => Some(e - 1),
                        keep => keep,
                    };
                    dom::toast("Regel gelöscht.");
                    render_cf_ui(app);
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Datenüberprüfung: Regeln, Dialog, Prüfung und Auswahlliste
// ---------------------------------------------------------------------------

fn dv_range_text(r: [u32; 4]) -> String {
    if r[0] == r[2] && r[1] == r[3] {
        address(r[0], r[1])
    } else {
        format!("{}:{}", address(r[0], r[1]), address(r[2], r[3]))
    }
}

fn dv_kind_label(kind: &str) -> &'static str {
    match kind {
        "list" => "Auswahlliste",
        "whole" => "Ganze Zahl",
        "decimal" => "Dezimalzahl",
        "textLength" => "Textlänge",
        "date" => "Datum",
        "custom" => "Eigene Formel",
        _ => "Regel",
    }
}

fn dv_op_label(op: &str) -> &'static str {
    match op {
        "between" => "zwischen",
        "greaterThan" => "größer als",
        "lessThan" => "kleiner als",
        "equal" => "gleich",
        "notEqual" => "ungleich",
        "greaterThanOrEqual" => "größer oder gleich",
        "lessThanOrEqual" => "kleiner oder gleich",
        "notBetween" => "nicht zwischen",
        _ => "zwischen",
    }
}

fn dv_rule_desc(v: &DataValidation) -> String {
    let kind = crate::i18n::tr(dv_kind_label(&v.kind));
    let mut s = format!("{kind} · {}", dv_range_text(v.range));
    if v.kind == "list" {
        s.push_str(&format!(" · {}", dv_list_input_text(&v.formula1)));
    } else if v.kind == "custom" {
        s.push_str(&format!(" · ={}", v.formula1.trim_start_matches('=')));
    } else if !v.formula1.is_empty() {
        let op = crate::i18n::tr(dv_op_label(&v.operator));
        if v.formula2.is_empty() {
            s.push_str(&format!(" · {op} {}", v.formula1));
        } else {
            let key = match v.operator.as_str() {
                "notBetween" => "nicht zwischen {} bis {}",
                _ => "zwischen {} bis {}",
            };
            let phrase = strudel_core::i18n::format_template(crate::i18n::current(), key, &[&v.formula1, &v.formula2]);
            s.push_str(&format!(" · {phrase}"));
        }
    }
    let style = crate::i18n::tr(match v.error_style.as_str() { "warning" => "Warnung", "information" => "Information", _ => "Stopp" });
    s.push_str(&format!(" · {style}"));
    s
}

/// Öffnet den Dialog „Datenüberprüfung“ für die aktuelle Auswahl bzw. zeigt eine bestehende Regel.
pub fn dv_open_dialog(app: &mut App) {
    if app.calc.editing.is_some() {
        on_editor_blur(app);
    }
    app.calc.cf_open = false;
    app.calc.tc_open = false;
    app.calc.pivot_open = false;
    app.calc.dv_open = true;
    app.calc.dv_panel = None;
    let sheet = app.calc.wb.sheet_index();
    let (r, c) = app.calc.sel;
    let existing = app.calc.wb.sheets[sheet].validations.iter().position(|v| v.contains(r, c));
    app.calc.dv_edit = existing;
    app.calc.dv_kind = existing.and_then(|i| app.calc.wb.sheets[sheet].validations.get(i)).map(|v| v.kind.clone()).unwrap_or_else(|| "list".to_string());
    render_dv_ui(app);
}

fn dv_dialog_html(app: &App) -> String {
    let st = &app.calc;
    let sheet = st.wb.sheet_index();
    let sh = &st.wb.sheets[sheet];
    let (r0, r1, c0, c1) = range_sorted(st);
    let sel_range = [r0, c0, r1, c1];
    let editing = st.dv_edit.and_then(|i| sh.validations.get(i));
    let rule = editing.cloned().unwrap_or_else(|| DataValidation { range: sel_range, ..Default::default() });
    let range_val = if editing.is_some() { rule.range } else { sel_range };
    let kind = if editing.is_some() { rule.kind.clone() } else if st.dv_kind.is_empty() { "list".to_string() } else { st.dv_kind.clone() };
    let mut kind_opts = String::new();
    for (id, label) in [("list", "Auswahlliste"), ("whole", "Ganze Zahl"), ("decimal", "Dezimalzahl"), ("textLength", "Textlänge"), ("date", "Datum"), ("custom", "Eigene Formel")] {
        kind_opts.push_str(&format!("<option value=\"{id}\"{}>{label}</option>", if kind == id { " selected" } else { "" }));
    }
    let mut op_opts = String::new();
    for (id, label) in [("between", "zwischen"), ("greaterThan", "größer als"), ("lessThan", "kleiner als"), ("equal", "gleich"), ("notEqual", "ungleich"), ("greaterThanOrEqual", "größer oder gleich"), ("lessThanOrEqual", "kleiner oder gleich"), ("notBetween", "nicht zwischen")] {
        let sel = if rule.operator == id || (rule.operator.is_empty() && id == "between") { " selected" } else { "" };
        op_opts.push_str(&format!("<option value=\"{id}\"{sel}>{label}</option>"));
    }
    let mut style_opts = String::new();
    for (id, label) in [("stop", "Stopp (Eingabe nicht annehmen)"), ("warning", "Warnung (fragen)"), ("information", "Information (nur Hinweis)")] {
        let sel = if rule.error_style == id { " selected" } else { "" };
        style_opts.push_str(&format!("<option value=\"{id}\"{sel}>{label}</option>"));
    }
    let list_val = if rule.kind == "list" { dv_list_input_text(&rule.formula1) } else { String::new() };
    let val1 = if rule.kind == "list" || rule.kind == "custom" { String::new() } else { rule.formula1.clone() };
    let val2 = if rule.kind == "list" || rule.kind == "custom" { String::new() } else { rule.formula2.clone() };
    let formula = if rule.kind == "custom" { rule.formula1.clone() } else { String::new() };
    let mut list = String::new();
    for (i, v) in sh.validations.iter().enumerate() {
        let active = if st.dv_edit == Some(i) { " active" } else { "" };
        list.push_str(&format!(            "<div class=\"cf-item{active}\"><span class=\"cf-desc\" data-i18n=\"off\">{}</span><button class=\"cf-mini keep-focus\" data-action=\"calc:dv:edit:{i}\" title=\"Regel bearbeiten\">Bearbeiten…</button><button class=\"cf-mini danger keep-focus\" data-action=\"calc:dv:del:{i}\" title=\"Regel löschen\">Löschen</button></div>", dom::esc(&dv_rule_desc(v))));
    }
    let primary = match st.dv_edit {
        Some(_) => "<button class=\"btn primary keep-focus\" data-action=\"calc:dv:save\">Änderung übernehmen</button><button class=\"btn keep-focus\" data-action=\"calc:dv:cancel-edit\">Abbrechen</button>".to_string(),
        None => "<button class=\"btn primary keep-focus\" data-action=\"calc:dv:add\">Regel hinzufügen</button>".to_string(),
    };
    let sub = dom::esc(&strudel_core::i18n::format_template(
        crate::i18n::current(),
        "Blatt „{}“ · Bereich <b>{}</b>. Eine bestehende Regel wird beim Öffnen angezeigt und kann geändert oder gelöscht werden.",
        &[&sh.name, &dv_range_text(sel_range)],
    ));
    format!(
        r##"<div class="modal-backdrop">
  <div id="dv-dialog" class="modal cf-dialog dv-dialog" data-action="modal:noop" role="dialog" aria-label="Datenüberprüfung">
    <h3>Datenüberprüfung</h3>
    <p class="cf-sub" data-i18n="off">{sub}</p>
    <div class="cf-field"><label for="dv-range">Bereich</label><input id="dv-range" type="text" value="{range}" placeholder="z. B. B2:B10" spellcheck="false" autocomplete="off"></div>
    <div class="cf-field"><label for="dv-kind">Regelart</label><select id="dv-kind" class="modal-select">{kinds}</select></div>
    <div class="dv-section"><div class="dv-sec-title">Auswahlliste</div>
      <div class="cf-field"><label for="dv-list">Werte</label><input id="dv-list" type="text" value="{list_val}" placeholder="z. B. Offen;In Arbeit;Fertig oder A1:A5" spellcheck="false" autocomplete="off"></div>
      <label class="dv-check"><input type="checkbox" id="dv-arrow"{arrow}> Pfeil anzeigen</label>
    </div>
    <div class="dv-section"><div class="dv-sec-title">Zahl, Textlänge oder Datum</div>
      <div class="cf-field"><label for="dv-op">Bedingung</label><select id="dv-op" class="modal-select">{ops}</select></div>
      <div class="cf-field"><label for="dv-val1">Grenze 1</label><input id="dv-val1" type="text" value="{val1}" placeholder="z. B. 0 oder 01.01.2025" spellcheck="false" autocomplete="off"></div>
      <div class="cf-field"><label for="dv-val2">Grenze 2</label><input id="dv-val2" type="text" value="{val2}" placeholder="nur bei „zwischen“" spellcheck="false" autocomplete="off"></div>
    </div>
    <div class="dv-section"><div class="dv-sec-title">Eigene Formel</div>
      <div class="cf-field"><label for="dv-formula">Formel</label><input id="dv-formula" type="text" value="{formula}" placeholder="z. B. =LÄNGE(B2)&lt;=10" spellcheck="false" autocomplete="off"></div>
    </div>
    <div class="dv-section"><div class="dv-sec-title">Eingabemeldung</div>
      <div class="cf-field"><label for="dv-prompt-title">Titel</label><input id="dv-prompt-title" type="text" value="{pt}" placeholder="z. B. Status wählen" spellcheck="false" autocomplete="off"></div>
      <div class="cf-field"><label for="dv-prompt-text">Text</label><input id="dv-prompt-text" type="text" value="{pm}" placeholder="erscheint beim Anklicken der Zelle" spellcheck="false" autocomplete="off"></div>
    </div>
    <div class="dv-section"><div class="dv-sec-title">Fehlermeldung</div>
      <div class="cf-field"><label for="dv-error-title">Titel</label><input id="dv-error-title" type="text" value="{et}" placeholder="z. B. Ungültiger Wert" spellcheck="false" autocomplete="off"></div>
      <div class="cf-field"><label for="dv-error-text">Text</label><input id="dv-error-text" type="text" value="{em}" placeholder="erscheint bei ungültiger Eingabe" spellcheck="false" autocomplete="off"></div>
      <div class="cf-field"><label for="dv-error-style">Stil</label><select id="dv-error-style" class="modal-select">{styles}</select></div>
      <label class="dv-check"><input type="checkbox" id="dv-show-error"{show_error}> Fehlerhinweis nach Eingabe anzeigen</label>
    </div>
    {rules}
    <div class="cf-actions"><button class="btn keep-focus" data-action="calc:dv:check">Regeln prüfen</button>{primary}<button class="btn keep-focus" data-action="calc:dv:close">Schließen</button></div>
  </div>
</div>"##,
        sub = sub,
        range = dom::esc(&dv_range_text(range_val)),
        kinds = kind_opts,
        list_val = dom::esc(&list_val),
        arrow = if rule.show_dropdown { " checked" } else { "" },
        ops = op_opts,
        val1 = dom::esc(&val1),
        val2 = dom::esc(&val2),
        formula = dom::esc(&formula),
        pt = dom::esc(&rule.prompt_title),
        pm = dom::esc(&rule.prompt),
        et = dom::esc(&rule.error_title),
        em = dom::esc(&rule.error),
        styles = style_opts,
        show_error = if rule.show_error { " checked" } else { "" },
        rules = if list.is_empty() { "<div class=\"cf-empty\">Noch keine Regeln auf diesem Blatt.</div>".to_string() } else { format!("<div class=\"cf-list\"><div class=\"cf-list-title\">Regeln auf diesem Blatt</div>{list}</div>") },
        primary = primary,
    )
}

/// Zeichnet den Dialog „Datenüberprüfung“ in `#modal-root`.
pub fn render_dv_ui(app: &App) {
    if app.calc.dv_open {
        dom::set_html("modal-root", &dv_dialog_html(app));
    } else if !app.calc.cf_open && !app.calc.tc_open && !app.calc.pivot_open {
        dom::set_html("modal-root", "");
    }
}

fn dv_is_number_text(t: &str) -> bool {
    let s = t.trim().replace(',', ".");
    s.parse::<f64>().is_ok() || strudel_core::calc::parse_datetime_literal(t.trim()).is_some()
}

fn dv_rule_from_form(default_range: [u32; 4]) -> Result<DataValidation, String> {
    let range_text = dom::input_value("dv-range");
    let range = parse_range_text(&range_text).unwrap_or(default_range);
    if range_text.trim().is_empty() {
        return Err("Bitte einen Bereich angeben, z. B. B2:B10.".into());
    }
    let kind = dom::input_value("dv-kind");
    if !matches!(kind.as_str(), "list" | "whole" | "decimal" | "textLength" | "date" | "custom") {
        return Err("Bitte eine Regelart wählen.".into());
    }
    let op = dom::input_value("dv-op");
    let mut rule = DataValidation {
        range,
        kind: kind.clone(),
        operator: op,
        show_dropdown: dom::el_by_id::<HtmlInputElement>("dv-arrow").map(|i| i.checked()).unwrap_or(true),
        show_error: dom::el_by_id::<HtmlInputElement>("dv-show-error").map(|i| i.checked()).unwrap_or(true),
        prompt_title: dom::input_value("dv-prompt-title").trim().to_string(),
        prompt: dom::input_value("dv-prompt-text").trim().to_string(),
        error_title: dom::input_value("dv-error-title").trim().to_string(),
        error: dom::input_value("dv-error-text").trim().to_string(),
        error_style: dom::input_value("dv-error-style"),
        ..Default::default()
    };
    if !matches!(rule.error_style.as_str(), "stop" | "warning" | "information") {
        rule.error_style = "stop".into();
    }
    match kind.as_str() {
        "list" => {
            let raw = dom::input_value("dv-list").trim().to_string();
            if raw.is_empty() {
                return Err("Bitte Werte für die Auswahlliste eingeben (durch Semikolon oder Komma getrennt) oder einen Bereich wie A1:A5.".into());
            }
            if parse_range_text(&raw).is_some() {
                rule.formula1 = raw;
            } else {
                let vals: Vec<String> = raw.split(|c| c == ';' || c == ',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
                if vals.is_empty() {
                    return Err("Bitte mindestens einen Wert für die Auswahlliste eingeben.".into());
                }
                rule.formula1 = vals.join(";");
            }
        }
        "custom" => {
            let f = dom::input_value("dv-formula").trim().trim_start_matches('=').trim().to_string();
            if f.is_empty() {
                return Err("Bitte eine Formel eingeben, die WAHR ergeben muss (z. B. =LÄNGE(B2)<=10).".into());
            }
            rule.formula1 = f;
        }
        _ => {
            let v1 = dom::input_value("dv-val1").trim().to_string();
            if v1.is_empty() || !dv_is_number_text(&v1) {
                return Err(if kind == "date" { "Bitte eine Grenze als Datum eingeben (z. B. 01.01.2025).".into() } else { "Bitte eine gültige Zahl als Grenze 1 eingeben.".into() });
            }
            rule.formula1 = v1.replace(',', ".");
            if rule.operator == "between" || rule.operator == "notBetween" {
                let v2 = dom::input_value("dv-val2").trim().to_string();
                if v2.is_empty() || !dv_is_number_text(&v2) {
                    return Err("Bitte eine gültige Zahl als Grenze 2 eingeben (für „zwischen“).".into());
                }
                rule.formula2 = v2.replace(',', ".");
            }
        }
    }
    Ok(rule)
}

fn apply_dv_change(app: &mut App, sheet: usize, before: Vec<DataValidation>, after: Vec<DataValidation>) {
    if before == after {
        return;
    }
    let st = &mut app.calc;
    st.wb.sheets[sheet].validations = after.clone();
    st.undo.push(CalcChange::Validations { sheet, before, after });
    st.redo.clear();
    trim_history(st);
    st.dv_check = None;
    st.dv_panel = None;
    st.saved_label = "Ungespeicherte Änderung".into();
    autosave(app);
    refresh_all(app);
}

fn dv_action(app: &mut App, sub: &str) {
    if sub.starts_with("drop:") {
        let parts: Vec<&str> = sub.split(':').collect();
        if parts.len() == 3 {
            if let (Ok(r), Ok(c)) = (parts[1].parse::<u32>(), parts[2].parse::<u32>()) {
                let cur = app.calc.dv_panel;
                app.calc.dv_panel = if cur == Some((r, c)) { None } else { Some((r, c)) };
                render_viewport(app, true);
            }
        }
        return;
    }
    if let Some(idx) = sub.strip_prefix("pick:").and_then(|v| v.parse::<usize>().ok()) {
        let Some((r, c)) = app.calc.dv_panel else { return };
        let sheet = app.calc.wb.sheet_index();
        let vals = if let Some(rule) = app.calc.wb.sheets[sheet].validation_at(r, c).map(|(_, v)| v.clone()) {
            let CalcState { wb, engine, .. } = &mut app.calc;
            dv_list_values(wb, engine, sheet, &rule)
        } else {
            Vec::new()
        };
        if let Some(v) = vals.get(idx).cloned() {
            app.calc.dv_panel = None;
            set_cell_input(app, r, c, &v);
            refresh_all(app);
            dom::focus_id("calc-scroll");
            dom::toast_template("„{}“ gewählt.", &[&v]);
        }
        return;
    }
    if !app.calc.dv_open {
        return;
    }
    match sub {
        "add" | "save" => {
            let sheet = app.calc.wb.sheet_index();
            let before = app.calc.wb.sheets[sheet].validations.clone();
            let (r0, r1, c0, c1) = range_sorted(&app.calc);
            let range = if sub == "save" {
                match app.calc.dv_edit.and_then(|i| before.get(i)) {
                    Some(v) => v.range,
                    None => return,
                }
            } else {
                [r0, c0, r1, c1]
            };
            let rule = match dv_rule_from_form(range) {
                Ok(r) => r,
                Err(msg) => {
                    dom::toast(&msg);
                    return;
                }
            };
            let mut after = before.clone();
            if sub == "save" {
                if let Some(i) = app.calc.dv_edit {
                    if i < after.len() {
                        after[i] = rule;
                    }
                }
            } else {
                after.push(rule);
            }
            apply_dv_change(app, sheet, before, after);
            app.calc.dv_edit = None;
            dom::toast(if sub == "save" { "Regel geändert." } else { "Regel hinzugefügt." });
            render_dv_ui(app);
        }
        "close" => {
            app.calc.dv_open = false;
            app.calc.dv_edit = None;
            render_dv_ui(app);
        }
        "cancel-edit" => {
            app.calc.dv_edit = None;
            render_dv_ui(app);
        }
        "check" => {
            let sheet = app.calc.wb.sheet_index();
            let rules = app.calc.wb.sheets[sheet].validations.clone();
            let mut bad: BTreeSet<(u32, u32)> = BTreeSet::new();
            for rule in &rules {
                // Wie in Excel: Regeln mit ausgeschaltetem Fehlerhinweis nicht anmahnen.
                if !rule.show_error {
                    continue;
                }
                let mut n = 0usize;
                for r in rule.range[0].max(1)..=rule.range[2].min(MAX_ROWS) {
                    for c in rule.range[1].max(1)..=rule.range[3].min(MAX_COLS) {
                        n += 1;
                        if n > 20_000 {
                            break;
                        }
                        let raw = app.calc.wb.sheets[sheet].input(r, c);
                        if raw.trim().is_empty() {
                            continue;
                        }
                        let ok = {
                            let CalcState { wb, engine, .. } = &mut app.calc;
                            engine.validation_ok(wb, sheet, r, c, rule)
                        };
                        if !ok {
                            bad.insert((r, c));
                        }
                    }
                    if n > 20_000 {
                        break;
                    }
                }
            }
            let count = bad.len();
            app.calc.dv_check = Some((sheet, bad));
            refresh_all(app);
            let msg = if count == 0 { "Alle Zellen sind gültig.".to_string() } else { format!("{count} Zelle(n) verstoßen gegen eine Regel und sind rot markiert.") };
            dom::toast(&msg);
            render_dv_ui(app);
        }
        other => {
            if let Some(i) = other.strip_prefix("edit:").and_then(|v| v.parse::<usize>().ok()) {
                let sheet = app.calc.wb.sheet_index();
                if let Some(v) = app.calc.wb.sheets[sheet].validations.get(i) {
                    app.calc.dv_edit = Some(i);
                    app.calc.dv_kind = v.kind.clone();
                    render_dv_ui(app);
                }
            } else if let Some(i) = other.strip_prefix("del:").and_then(|v| v.parse::<usize>().ok()) {
                let sheet = app.calc.wb.sheet_index();
                let before = app.calc.wb.sheets[sheet].validations.clone();
                if i < before.len() {
                    let mut after = before.clone();
                    after.remove(i);
                    apply_dv_change(app, sheet, before, after);
                    app.calc.dv_edit = match app.calc.dv_edit {
                        Some(e) if e == i => None,
                        Some(e) if e > i => Some(e - 1),
                        keep => keep,
                    };
                    dom::toast("Regel gelöscht.");
                    render_dv_ui(app);
                }
            }
        }
    }
}

fn update_dv_prompt(app: &mut App) {
    let st = &app.calc;
    let sheet = st.wb.sheet_index();
    let (r, c) = st.sel;
    let Some(el) = dom::el_by_id::<HtmlElement>("calc-dv-prompt") else { return };
    let rule = if st.editing.is_none() { st.wb.sheets[sheet].validation_at(r, c).map(|(_, v)| v) } else { None };
    let (title, text) = match rule {
        Some(v) if !v.prompt_title.trim().is_empty() || !v.prompt.trim().is_empty() => (v.prompt_title.trim().to_string(), v.prompt.trim().to_string()),
        _ => {
            let _ = el.set_attribute("hidden", "");
            el.set_inner_html("");
            return;
        }
    };
    let _ = el.remove_attribute("hidden");
    el.set_inner_html(&format!("<b>{}</b><span>{}</span>", dom::esc(&title), dom::esc(&text)));
}

/// "Speichern" (Strg+S): schreibt die Arbeitsmappe als .xlsx.
fn save_file(app: &mut App) {
    save_with(app, "xlsx");
}

/// Schreibt die Arbeitsmappe im gewählten Format: "xlsx" (für andere
/// Büroprogramme), "ods" (OpenDocument-Tabelle für LibreOffice und andere),
/// "csv" (CSV-Tabelle, nur das aktuelle Blatt, Werte statt Formeln) oder
/// "json" (StrudelOffice-Datei .strudel.json).
fn save_with(app: &mut App, format: &str) {
    autosave(app);
    let base = crate::writer_ui::sanitize_filename(&app.calc.wb.name);
    app.calc.saved_label = "Lokal gespeichert".into();
    update_bars(app);
    if format == "json" {
        let name = format!("{base}.strudel.json");
        dom::download(&name, "application/json", &app.calc.wb.to_json());
        dom::toast(&format!("„{name}“ wurde als StrudelOffice-Datei (.strudel.json) in den Download-Ordner gespeichert."));
    } else if format == "csv" {
        let text = strudel_core::csv::export_csv(&app.calc.wb);
        let name = format!("{base}.csv");
        dom::download(&name, "text/csv;charset=utf-8", &text);
        dom::toast(&format!("„{name}“ wurde als CSV-Tabelle (.csv) in den Download-Ordner gespeichert."));
    } else if format == "ods" {
        let bytes = strudel_core::ods::export_ods(&app.calc.wb);
        let name = format!("{base}.ods");
        dom::download_bytes(&name, strudel_core::MIME_ODS, &bytes);
        let notes = strudel_core::ods::export_notes(&app.calc.wb);
        let extra = if notes.is_empty() {
            String::new()
        } else {
            format!(" Nicht exportiert: {}.", notes.join("; "))
        };
        dom::toast(&format!("„{name}“ wurde als OpenDocument-Tabelle (.ods) in den Download-Ordner gespeichert.{extra}"));
    } else {
        let bytes = strudel_core::xlsx::export_xlsx(&app.calc.wb);
        let name = format!("{base}.xlsx");
        dom::download_bytes(&name, strudel_core::MIME_XLSX, &bytes);
        let notes = strudel_core::xlsx::export_notes(&app.calc.wb);
        let extra = if notes.is_empty() {
            String::new()
        } else {
            format!(" Nicht exportiert: {}.", notes.join("; "))
        };
        dom::toast(&format!("„{name}“ wurde als Calc-Arbeitsmappe (.xlsx) in den Download-Ordner gespeichert.{extra}"));
    }
}

/// "Speichern unter": Dateiname und Format wählen, dann herunterladen.
pub fn ask_save_as(app: &mut App) {
    let name = app.calc.wb.name.clone();
    crate::push_modal(app, crate::Modal {
        title: "Speichern unter".into(),
        message: "Wählen Sie Namen und Format. Als Calc-Arbeitsmappe (.xlsx) oder OpenDocument-Tabelle (.ods) können Sie die Datei in anderen Büroprogrammen öffnen; als CSV-Tabelle (.csv) nur das aktuelle Blatt (Werte statt Formeln); als StrudelOffice-Datei (.strudel.json) nur in StrudelOffice.".into(),
        input: Some(name),
        formats: vec![
            ("xlsx".into(), "Calc-Arbeitsmappe (.xlsx) – für andere Büroprogramme".into()),
            ("ods".into(), "OpenDocument-Tabelle (.ods) – für LibreOffice, OpenOffice und andere".into()),
            ("csv".into(), "CSV-Tabelle (.csv) – nur das aktuelle Blatt, Werte statt Formeln".into()),
            ("json".into(), "StrudelOffice-Datei (.strudel.json) – nur für StrudelOffice".into()),
        ],
        placeholder: "Dateiname".into(),
        confirm_label: "Speichern".into(),
        action: "do:save-as".into(),
        cancel: true,
        danger: false,
    });
}

pub fn do_save_as(app: &mut App, value: &str, format: &str) {
    let base = value.trim().trim_end_matches(".xlsx").trim_end_matches(".ods").trim_end_matches(".csv").trim_end_matches(".strudel.json").trim_end_matches(".json").trim();
    if base.is_empty() {
        return;
    }
    app.calc.wb.name = base.chars().take(80).collect();
    app.calc.tab = "start".into();
    save_with(app, format);
    render(app);
}

/// An Office file (.xlsx or .ods) was imported: take over the workbook and say what was simplified.
pub fn on_imported(app: &mut App, name: &str, mut wb: Workbook, note: &str) {
    wb.i18n_sample = Some(crate::i18n::USER_CONTENT_TAG.to_string());
    let st = &mut app.calc;
    st.wb = wb;
    st.engine.invalidate();
    st.sel = (1, 1);
    st.anchor = (1, 1);
    st.chart = None;
    st.editing = None;
    st.undo.clear();
    st.redo.clear();
    st.vis = (0, 0, 0, 0);
    st.tab = "start".into();
    st.saved_label = "Lokal gespeichert".into();
    let winv = JsValue::from(dom::win());
    let t0 = dom::now_ms();
    let used = used_cell_count(&st.wb);
    if used > 20_000 {
        schedule_autosave_large();
    } else {
        autosave(app);
    }
    let _ = js_sys::Reflect::set(&winv, &JsValue::from_str("__strudelCalcSaveMs"), &JsValue::from_f64(dom::now_ms() - t0));
    let tr = dom::now_ms();
    render(app);
    let _ = js_sys::Reflect::set(&winv, &JsValue::from_str("__strudelCalcRenderMs"), &JsValue::from_f64(dom::now_ms() - tr));
    dom::toast(&format!("„{name}“ importiert. {note}"));
}

pub fn on_file_loaded(app: &mut App, name: &str, content: &str) {
    match Workbook::from_json(content) {
        Ok(wb) => {
            let st = &mut app.calc;
            st.wb = wb;
            st.engine.invalidate();
            st.sel = (1, 1);
            st.anchor = (1, 1);
            st.chart = None;
            st.editing = None;
            st.undo.clear();
            st.redo.clear();
            st.vis = (0, 0, 0, 0);
            st.tab = "start".into();
            st.saved_label = "Lokal gespeichert".into();
            autosave(app);
            render(app);
            dom::toast(&format!("„{name}“ wurde geöffnet."));
        }
        Err(e) => crate::error_modal(app, "Datei konnte nicht geöffnet werden", &format!("„{name}“ konnte nicht geöffnet werden.\n\n{e}")),
    }
}

fn undo(app: &mut App) {
    if crate::collab::intercept_undo(app, false) {
        return;
    }
    let Some(change) = app.calc.undo.pop() else { return };
    apply_change(&mut app.calc, &change, false);
    app.calc.redo.push(change);
    app.calc.mode_text = "Bereit".into();
    app.calc.editing = None;
    app.calc.saved_label = "Ungespeicherte Änderung".into();
    autosave(app);
    refresh_all(app);
    if app.calc.cf_open {
        render_cf_ui(app);
    }
    if app.calc.dv_open {
        render_dv_ui(app);
    }
}

fn redo(app: &mut App) {
    if crate::collab::intercept_undo(app, true) {
        return;
    }
    let Some(change) = app.calc.redo.pop() else { return };
    apply_change(&mut app.calc, &change, true);
    app.calc.undo.push(change);
    app.calc.editing = None;
    app.calc.saved_label = "Ungespeicherte Änderung".into();
    autosave(app);
    refresh_all(app);
    if app.calc.cf_open {
        render_cf_ui(app);
    }
    if app.calc.dv_open {
        render_dv_ui(app);
    }
}

fn apply_change(st: &mut CalcState, change: &CalcChange, forward: bool) {
    match change {
        CalcChange::Input { sheet, row, col, before, after } => {
            st.wb.set_input(*sheet, *row, *col, if forward { after } else { before });
        }
        CalcChange::Format { sheet, row, col, before, after } => {
            st.wb.set_format(*sheet, *row, *col, if forward { after.clone() } else { before.clone() });
        }
        CalcChange::ColWidth { sheet, col, before, after } => {
            st.wb.set_column_width(*sheet, *col, if forward { *after } else { *before });
        }
        CalcChange::RowHeight { sheet, row, before, after } => {
            st.wb.set_row_height(*sheet, *row, if forward { *after } else { *before });
        }
        CalcChange::Bulk { sheet, before, after } => {
            if let Some(sh) = st.wb.sheets.get_mut(*sheet) {
                sh.cells = if forward { after.clone() } else { before.clone() };
            }
        }
        CalcChange::Shapes { sheet, before, after } => {
            if let Some(sh) = st.wb.sheets.get_mut(*sheet) {
                sh.shapes = if forward { after.clone() } else { before.clone() };
            }
            st.shape_sel = None;
            st.shape_drag = None;
        }
        CalcChange::Conditionals { sheet, before, after } => {
            if let Some(sh) = st.wb.sheets.get_mut(*sheet) {
                sh.conditionals = if forward { after.clone() } else { before.clone() };
            }
        }
        CalcChange::Validations { sheet, before, after } => {
            if let Some(sh) = st.wb.sheets.get_mut(*sheet) {
                sh.validations = if forward { after.clone() } else { before.clone() };
            }
            st.dv_check = None;
            st.dv_panel = None;
        }
        CalcChange::Structure { sheets_before, sheets_after, filter_before, filter_after, sel_before, anchor_before, sel_after, anchor_after } => {
            st.wb.sheets = if forward { sheets_after.clone() } else { sheets_before.clone() };
            if st.wb.active >= st.wb.sheets.len() {
                st.wb.active = 0;
            }
            st.filter = if forward { filter_after.clone() } else { filter_before.clone() };
            if forward {
                st.sel = *sel_after;
                st.anchor = *anchor_after;
            } else {
                st.sel = *sel_before;
                st.anchor = *anchor_before;
            }
            st.filter_panel = None;
            st.dv_panel = None;
            st.dv_check = None;
            st.dv_pending = None;
            st.fill = None;
            st.drag_sel = false;
            st.shape_sel = None;
            st.shape_drag = None;
            st.chart_drag = None;
        }
    }
    st.engine.invalidate();
}

/// Function name of the AutoSum formula in the active UI language.
fn sum_name() -> &'static str {
    match crate::i18n::current() {
        Lang::De => "SUMME",
        Lang::En => "SUM",
        Lang::Ru => "СУММ",
    }
}

/// Localized formula skeleton (text and caret position) for a function button.
fn fx_template(id: &str) -> Option<(String, usize)> {
    let lang = crate::i18n::current();
    let pick = |de: &'static str, en: &'static str, ru: &'static str| match lang {
        Lang::De => de,
        Lang::En => en,
        Lang::Ru => ru,
    };
    let (name, tail) = match id {
        "sum" => (pick("SUMME", "SUM", "СУММ"), "()"),
        "average" => (pick("MITTELWERT", "AVERAGE", "СРЗНАЧ"), "()"),
        "if" => (pick("WENN", "IF", "ЕСЛИ"), "(;\"\";\"\")"),
        "count" => (pick("ANZAHL", "COUNT", "СЧЁТ"), "()"),
        "min" => (pick("MIN", "MIN", "МИН"), "()"),
        "max" => (pick("MAX", "MAX", "МАКС"), "()"),
        "vlookup" => (pick("SVERWEIS", "VLOOKUP", "ВПР"), pick("(;;;FALSCH)", "(;;;FALSE)", "(;;;ЛОЖЬ)")),
        "xlookup" => (pick("XVERWEIS", "XLOOKUP", "ПРОСМОТРX"), "(;;)"),
        "sumifs" => (pick("SUMMEWENNS", "SUMIFS", "СУММЕСЛИМН"), "(;;)"),
        "ifs" => (pick("WENNS", "IFS", "ЕСЛИМН"), "(;;)"),
        "round" => (pick("RUNDEN", "ROUND", "ОКРУГЛ"), "(;)"),
        "iferror" => (pick("WENNFEHLER", "IFERROR", "ЕСЛИОШИБКА"), "(;\"\")"),
        "len" => (pick("LÄNGE", "LEN", "ДЛСТР"), "()"),
        _ => return None,
    };
    let text = format!("={name}{tail}");
    // Caret directly after the opening parenthesis (inside the argument list).
    let caret = 1 + name.chars().count() + 1;
    Some((text, caret))
}

fn autosum(app: &mut App) {
    let st = &mut app.calc;
    let sheet = st.wb.sheet_index();
    let (r, c) = st.sel;
    let mut formula: Option<String> = None;
    // Numbers directly above?
    let mut top = r;
    while top > 1 {
        let rr = top - 1;
        let has_input = !st.wb.sheets[sheet].input(rr, c).trim().is_empty();
        let is_num = matches!(st.engine.cell_value(&st.wb, sheet, rr, c), Ok(Value::Number(_)));
        if has_input && is_num {
            top = rr;
        } else {
            break;
        }
    }
    if top < r {
        formula = Some(format!("={}({}:{})", sum_name(), address(top, c), address(r - 1, c)));
    } else {
        // Numbers directly to the left?
        let mut left = c;
        while left > 1 {
            let cc = left - 1;
            let has_input = !st.wb.sheets[sheet].input(r, cc).trim().is_empty();
            let is_num = matches!(st.engine.cell_value(&st.wb, sheet, r, cc), Ok(Value::Number(_)));
            if has_input && is_num {
                left = cc;
            } else {
                break;
            }
        }
        if left < c {
            formula = Some(format!("={}({}:{})", sum_name(), address(r, left), address(r, c - 1)));
        }
    }
    let formula = formula.unwrap_or_else(|| format!("={}()", sum_name()));
    let len = formula.chars().count();
    let caret = len.saturating_sub(1);
    start_edit(app, formula, caret);
}

fn sort_column(app: &mut App, desc: bool) {
    let st = &mut app.calc;
    let sheet = st.wb.sheet_index();
    let col = st.sel.1;
    let sheet_ref = &st.wb.sheets[sheet];
    let rows: Vec<u32> = sheet_ref.cells.keys().filter(|(r, c)| *c == col && *r >= 2 && !sheet_ref.input(*r, col).trim().is_empty()).map(|(r, _)| *r).collect();
    if rows.len() < 2 {
        // Include row 1 as well when it is the only data row.
        let rows_all: Vec<u32> = sheet_ref.cells.keys().filter(|(r0, c)| *c == col && !sheet_ref.input(*r0, col).trim().is_empty()).map(|(r, _)| *r).collect();
        if rows_all.len() < 2 {
            dom::toast("Zum Sortieren werden mindestens zwei belegte Zellen in der Spalte benötigt.");
            return;
        }
        return sort_rows(st, sheet, col, rows_all, desc);
    }
    sort_rows(st, sheet, col, rows, desc);
    if desc {
        dom::toast(&format!("Spalte {} wurde absteigend sortiert.", column_name(col)));
    } else {
        dom::toast(&format!("Spalte {} wurde aufsteigend sortiert.", column_name(col)));
    }
}

fn sort_rows(st: &mut CalcState, sheet: usize, col: u32, rows: Vec<u32>, desc: bool) {
    let before = st.wb.sheets[sheet].cells.clone();
    let mut entries: Vec<(u32, Cell, f64, String)> = Vec::new();
    for &r in &rows {
        let cell = st.wb.sheets[sheet].cells.get(&(r, col)).cloned().unwrap_or_default();
        let val = st.engine.cell_value(&st.wb, sheet, r, col).unwrap_or(Value::Empty);
        let (num, text) = match val {
            Value::Number(n) => (n, String::new()),
            Value::Text(t) => (f64::NAN, t.to_lowercase()),
            Value::Bool(b) => (if b { 1.0 } else { 0.0 }, String::new()),
            Value::Empty => (f64::NAN, String::new()),
        };
        entries.push((r, cell, num, text));
    }
    entries.sort_by(|a, b| {
        let a_num = !a.2.is_nan();
        let b_num = !b.2.is_nan();
        let ord = match (a_num, b_num) {
            (true, true) => a.2.partial_cmp(&b.2).unwrap_or(std::cmp::Ordering::Equal),
            (true, false) => std::cmp::Ordering::Less,
            (false, true) => std::cmp::Ordering::Greater,
            (false, false) => a.3.cmp(&b.3),
        };
        if desc {
            ord.reverse()
        } else {
            ord
        }
    });
    let mut sorted_rows: Vec<u32> = rows.clone();
    sorted_rows.sort_unstable();
    // Sort values into ascending row numbers so formats that travel with the cell stay together.
    for (target_row, (_, cell, _, _)) in sorted_rows.into_iter().zip(entries.into_iter()) {
        let mut c = cell;
        if c.input.is_empty() && c.format.is_default() {
            st.wb.sheets[sheet].cells.remove(&(target_row, col));
        } else {
            st.wb.sheets[sheet].cells.insert((target_row, col), c);
        }
    }
    let _ = before;
    let after = st.wb.sheets[sheet].cells.clone();
    let _ = after;
    let _ = &mut st.engine;
    st.engine.invalidate();
    st.undo.push(CalcChange::Bulk { sheet, before, after });
    st.redo.clear();
    trim_history(st);
    st.saved_label = "Ungespeicherte Änderung".into();
}

// ---------------------------------------------------------------------------
// Format übertragen
// ---------------------------------------------------------------------------

fn set_painter_button(on: bool) {
    if let Some(btn) = dom::el_by_id::<HtmlElement>("calc-painter-btn") {
        let _ = btn.set_class_name(&format!("rbtn sm keep-focus{}", if on { " active" } else { "" }));
    }
}

/// Schaltet „Format übertragen“ um: Quellformat der aktiven Zelle merken oder abbrechen.
/// True when a displayed cell text is the circular-reference error in any UI language.
fn is_cycle(text: &str) -> bool {
    matches!(text, "#ZKREIS!" | "#CYCLE!" | "#ЦИКЛ!")
}

fn toggle_painter(app: &mut App) {
    if app.calc.painter.is_some() {
        app.calc.painter = None;
        app.calc.painter_sticky = false;
        app.calc.mode_text = "Bereit".into();
        set_painter_button(false);
        dom::set_text("sb-calc-mode", "Bereit");
        dom::toast("Format übertragen beendet.");
        return;
    }
    let sheet = app.calc.wb.sheet_index();
    let (r, c) = app.calc.sel;
    let fmt = app.calc.wb.sheets[sheet].format(r, c);
    app.calc.painter_sticky = false;
    app.calc.painter = Some(fmt);
    let cell = format!("{}{}", column_name(c), r);
    app.calc.mode_text = format!("Format übertragen: Quellzelle {} – jetzt Zielzellen anklicken oder markieren (Esc bricht ab)", cell);
    set_painter_button(true);
    dom::set_text("sb-calc-mode", &app.calc.mode_text);
    dom::toast(&format!("Format von {} übernommen – jetzt Zielzellen anklicken oder markieren (Esc bricht ab).", cell));
}

/// Doppelklick auf „Format übertragen“: bleibt aktiv, bis Esc gedrückt wird.
fn lock_painter(app: &mut App) {
    if app.calc.painter.is_none() {
        toggle_painter(app);
    }
    if app.calc.painter.is_none() {
        return;
    }
    app.calc.painter_sticky = true;
    let msg = "Format übertragen bleibt aktiv – weitere Zielzellen anklicken oder markieren, bis Sie Esc drücken.";
    app.calc.mode_text = msg.to_string();
    dom::set_text("sb-calc-mode", msg);
    dom::toast(msg);
}

/// Überträgt das gemerkte Format auf die aktuelle Auswahl; ohne Doppelklick endet der Modus danach.
fn apply_painter(app: &mut App) {
    let Some(fmt) = app.calc.painter.clone() else { return };
    let sticky = app.calc.painter_sticky;
    let sheet = app.calc.wb.sheet_index();
    let (r0, r1, c0, c1) = range_sorted(&app.calc);
    if (r1 - r0 + 1) as u64 * (c1 - c0 + 1) as u64 > 50_000 {
        dom::toast("Die Auswahl ist zu groß für „Format übertragen“ (höchstens 50.000 Zellen).");
        return;
    }
    let area = if r0 == r1 && c0 == c1 {
        format!("{}{}", column_name(c0), r0)
    } else {
        format!("{}{}:{}{}", column_name(c0), r0, column_name(c1), r1)
    };
    let st = &mut app.calc;
    let before = st.wb.sheets[sheet].cells.clone();
    let mut any = false;
    for r in r0..=r1 {
        for c in c0..=c1 {
            if st.wb.sheets[sheet].format(r, c) != fmt {
                st.wb.set_format(sheet, r, c, fmt.clone());
                any = true;
            }
        }
    }
    if !sticky {
        st.painter = None;
        st.mode_text = "Bereit".into();
    } else {
        st.mode_text = "Format übertragen (aktiv – Esc beendet)".into();
    }
    if any {
        let after = st.wb.sheets[sheet].cells.clone();
        st.undo.push(CalcChange::Bulk { sheet, before, after });
        st.redo.clear();
        trim_history(st);
        st.saved_label = "Ungespeicherte Änderung".into();
        autosave(app);
        dom::toast(&format!("Format auf {area} übertragen.{}", if sticky { " Bleibt aktiv – Esc beendet." } else { "" }));
    } else {
        dom::toast(if sticky { "Format übertragen bleibt aktiv (keine Änderung an der Auswahl)." } else { "Format übertragen beendet." });
    }
    set_painter_button(sticky);
    refresh_all(app);
    if sticky {
        dom::set_text("sb-calc-mode", "Format übertragen (aktiv – Esc beendet)");
    } else {
        dom::set_text("sb-calc-mode", "Bereit");
    }
}

// ---------------------------------------------------------------------------
// Suchen und Ersetzen über alle Blätter
// ---------------------------------------------------------------------------

fn find_bar_html(st: &CalcState) -> String {
    format!(
        r##"<div class="w-find calc-find" id="calc-find" role="search" aria-label="Suchen und Ersetzen">
  <div class="w-find-row">
    <label class="w-find-lbl" for="calc-find-input">Suchen</label>
    <input id="calc-find-input" class="w-find-in" type="text" value="{q}" placeholder="Text in Zellinhalten und Formeln suchen (alle Blätter)" spellcheck="false" autocomplete="off">
    <button class="w-find-btn keep-focus" data-action="calc:find-next" title="Nächster Treffer (Enter im Suchfeld)">Weitersuchen</button>
    <button class="w-find-btn keep-focus" data-action="calc:find-prev" title="Vorheriger Treffer (Umschalt+Enter)">Zurück</button>
    <button class="w-find-x keep-focus" data-action="calc:find-close" title="Leiste schließen (Esc)">✕</button>
  </div>
  <div class="w-find-row">
    <label class="w-find-lbl" for="calc-replace-input">Ersetzen</label>
    <input id="calc-replace-input" class="w-find-in" type="text" value="{r}" placeholder="Neuer Text (leer = löschen)" spellcheck="false" autocomplete="off">
    <button class="w-find-btn keep-focus" data-action="calc:replace-one" title="Aktuellen Treffer ersetzen und zum nächsten springen">Ersetzen</button>
    <button class="w-find-btn keep-focus" data-action="calc:replace-all" title="Alle Treffer auf allen Blättern ersetzen (mit Strg+Z rückgängig)">Alle ersetzen</button>
    <label class="w-find-chk" title="Groß- und Kleinschreibung beachten"><input type="checkbox" id="calc-find-case"{checked}> Groß/Klein</label>
    <span id="calc-find-info" class="w-find-info" aria-live="polite"></span>
  </div>
  <div class="w-find-hint">Kürzel: <b>Strg+H</b> öffnet Suchen und Ersetzen · <b>Enter</b> sucht weiter · <b>Umschalt+Enter</b> zurück · <b>Esc</b> schließt. Gesucht wird auf allen Blättern in Zellinhalten und Formeln; Treffer werden in der Zelle gelb umrandet.</div>
</div>"##,
        q = dom::esc(&st.find_query),
        r = dom::esc(&st.replace_query),
        checked = if st.find_case { " checked" } else { "" },
    )
}

fn fold_find(s: &str, case: bool) -> Vec<char> {
    s.chars().map(|c| if case { c } else { c.to_lowercase().next().unwrap_or(c) }).collect()
}

/// Enthält `hay` den Suchtext (Groß/Klein je nach Schalter)?
fn find_has(hay: &str, needle_fold: &[char], case: bool) -> bool {
    if needle_fold.is_empty() {
        return false;
    }
    let h = fold_find(hay, case);
    h.len() >= needle_fold.len() && h.windows(needle_fold.len()).any(|w| w == needle_fold)
}

/// Ersetzt das erste Vorkommen; `None`, wenn nichts passt.
fn replace_first_fold(hay: &str, needle: &str, repl: &str, case: bool) -> Option<String> {
    let nd = fold_find(needle, case);
    if nd.is_empty() {
        return None;
    }
    let chars: Vec<char> = hay.chars().collect();
    let fold: Vec<char> = chars.iter().map(|c| if case { *c } else { c.to_lowercase().next().unwrap_or(*c) }).collect();
    if fold.len() < nd.len() {
        return None;
    }
    for i in 0..=fold.len() - nd.len() {
        if fold[i..i + nd.len()] == nd[..] {
            let mut out: String = chars[..i].iter().collect();
            out.push_str(repl);
            out.extend(&chars[i + nd.len()..]);
            return Some(out);
        }
    }
    None
}

/// Ersetzt alle Vorkommen; liefert den neuen Text und die Zahl der Ersetzungen.
fn replace_all_fold(hay: &str, needle: &str, repl: &str, case: bool) -> Option<(String, usize)> {
    let nd = fold_find(needle, case);
    if nd.is_empty() {
        return None;
    }
    let chars: Vec<char> = hay.chars().collect();
    let fold: Vec<char> = chars.iter().map(|c| if case { *c } else { c.to_lowercase().next().unwrap_or(*c) }).collect();
    if fold.len() < nd.len() {
        return None;
    }
    let mut out = String::new();
    let mut i = 0usize;
    let mut count = 0usize;
    while i < chars.len() {
        if i + nd.len() <= fold.len() && fold[i..i + nd.len()] == nd[..] {
            out.push_str(repl);
            count += 1;
            i += nd.len();
        } else {
            out.push(chars[i]);
            i += 1;
        }
    }
    if count == 0 {
        None
    } else {
        Some((out, count))
    }
}

fn find_needle_calc(st: &mut CalcState) -> String {
    if dom::qs("#calc-find-input").is_some() {
        let v = dom::input_value("calc-find-input");
        st.find_query = v.clone();
        v
    } else {
        st.find_query.clone()
    }
}

fn find_repl_calc(st: &mut CalcState) -> String {
    if dom::qs("#calc-replace-input").is_some() {
        let v = dom::input_value("calc-replace-input");
        st.replace_query = v.clone();
        v
    } else {
        st.replace_query.clone()
    }
}

fn find_case_calc(st: &mut CalcState) -> bool {
    if let Some(i) = dom::el_by_id::<HtmlInputElement>("calc-find-case") {
        st.find_case = i.checked();
    }
    st.find_case
}

/// Alle Zellen aller Blätter, deren Inhalt (oder Formeltext) den Suchtext enthält.
fn find_compute(st: &mut CalcState, needle: &str, case: bool) -> Vec<(usize, u32, u32)> {
    let mut out = Vec::new();
    let nd = fold_find(needle, case);
    if nd.is_empty() {
        return out;
    }
    for (si, sh) in st.wb.sheets.iter().enumerate() {
        for ((r, c), cell) in &sh.cells {
            if !cell.input.is_empty() && find_has(&cell.input, &nd, case) {
                out.push((si, *r, *c));
            }
        }
    }
    out
}

/// Öffnet die Leiste „Suchen und Ersetzen“ und setzt den Schreibzeiger ins Suchfeld.
pub fn find_open(app: &mut App) {
    if app.view != View::Calc {
        return;
    }
    if app.calc.tab == "file" {
        app.calc.tab = "start".to_string();
    }
    let was_open = app.calc.find_open;
    app.calc.find_open = true;
    if !was_open || dom::qs("#calc-find").is_none() {
        render(app);
    }
    dom::focus_id("calc-find-input");
    if let Some(inp) = dom::el_by_id::<HtmlInputElement>("calc-find-input") {
        let _ = inp.select();
    }
    let info = if app.calc.find_query.is_empty() {
        "Suchbegriff eingeben".to_string()
    } else if app.calc.find_hits.is_empty() {
        "Keine Treffer".to_string()
    } else {
        format!("{} Treffer", app.calc.find_hits.len())
    };
    dom::set_text("calc-find-info", &info);
}

/// Schließt die Leiste und entfernt die Treffer-Umrandung.
pub fn find_close(app: &mut App) {
    if app.view != View::Calc || !app.calc.find_open {
        return;
    }
    if dom::qs("#calc-find-input").is_some() {
        let q = dom::input_value("calc-find-input");
        let r = dom::input_value("calc-replace-input");
        app.calc.find_query = q;
        app.calc.replace_query = r;
        let _ = find_case_calc(&mut app.calc);
    }
    app.calc.find_open = false;
    app.calc.find_hits.clear();
    app.calc.find_cur = None;
    render(app);
    dom::focus_id("calc-scroll");
}

/// Eingabe im Such- oder Ersatzfeld: Treffer sofort zählen und gelb umranden.
pub fn on_find_input(app: &mut App) {
    if app.view != View::Calc || !app.calc.find_open {
        return;
    }
    let q = dom::input_value("calc-find-input");
    let r = dom::input_value("calc-replace-input");
    app.calc.find_query = q.clone();
    app.calc.replace_query = r;
    let case = find_case_calc(&mut app.calc);
    let hits = find_compute(&mut app.calc, &q, case);
    let n = hits.len();
    app.calc.find_hits = hits;
    app.calc.find_cur = None;
    render_viewport(app, true);
    let msg = if q.is_empty() {
        "Suchbegriff eingeben".to_string()
    } else if n == 0 {
        "Keine Treffer".to_string()
    } else if n == 1 {
        "1 Treffer".to_string()
    } else {
        format!("{n} Treffer")
    };
    dom::set_text("calc-find-info", &msg);
}

/// Springt zum Treffer `idx`: ggf. Blatt wechseln, Zelle markieren, sichtbar scrollen.
fn find_jump(app: &mut App, idx: usize) {
    let Some(&(sheet, row, col)) = app.calc.find_hits.get(idx) else { return };
    if sheet >= app.calc.wb.sheets.len() {
        return;
    }
    app.calc.find_cur = Some(idx);
    app.calc.editing = None;
    app.calc.shape_sel = None;
    let active_id = dom::doc().active_element().map(|e| e.id()).unwrap_or_default();
    let sheet_changed = app.calc.wb.sheet_index() != sheet;
    if sheet_changed {
        let st = &mut app.calc;
        st.wb.active = sheet;
        st.chart = None;
        st.filter = None;
        st.filter_panel = None;
        st.engine.invalidate();
        st.vis = (0, 0, 0, 0);
        st.sel = (row, col);
        st.anchor = (row, col);
        render(app);
        if active_id == "calc-replace-input" {
            dom::focus_id("calc-replace-input");
        } else {
            dom::focus_id("calc-find-input");
        }
    }
    app.calc.sel = (row, col);
    app.calc.anchor = (row, col);
    ensure_visible(app, row, col);
    update_bars(app);
    render_viewport(app, true);
    sync_toolbar(app);
    let sheet_name = app.calc.wb.sheets[sheet].name.clone();
    let n = app.calc.find_hits.len();
    let info = format!("Treffer {} von {} – Blatt „{}“ · {}", idx + 1, n, sheet_name, format!("{}{}", column_name(col), row));
    dom::set_text("calc-find-info", &info);
}

pub fn find_next(app: &mut App, back: bool) {
    if app.view != View::Calc {
        return;
    }
    let needle = find_needle_calc(&mut app.calc);
    let case = find_case_calc(&mut app.calc);
    let hits = find_compute(&mut app.calc, &needle, case);
    let n = hits.len();
    app.calc.find_hits = hits;
    if n == 0 {
        app.calc.find_cur = None;
        render_viewport(app, true);
        dom::set_text("calc-find-info", if needle.is_empty() { "Suchbegriff eingeben" } else { "Keine Treffer" });
        if !needle.is_empty() {
            dom::toast("Keine Treffer in Zellinhalten oder Formeln.");
        }
        return;
    }
    let cur = match app.calc.find_cur {
        Some(i) if i < n => {
            if back {
                if i == 0 { n - 1 } else { i - 1 }
            } else {
                (i + 1) % n
            }
        }
        _ => {
            if back { n - 1 } else { 0 }
        }
    };
    find_jump(app, cur);
}

pub fn replace_one(app: &mut App) {
    if app.view != View::Calc {
        return;
    }
    let needle = find_needle_calc(&mut app.calc);
    let repl = find_repl_calc(&mut app.calc);
    let case = find_case_calc(&mut app.calc);
    if needle.is_empty() {
        dom::set_text("calc-find-info", "Suchbegriff eingeben");
        return;
    }
    let hits = find_compute(&mut app.calc, &needle, case);
    let Some(&(sheet, row, col)) = hits.get(app.calc.find_cur.unwrap_or(0).min(hits.len().saturating_sub(1))) else {
        app.calc.find_hits.clear();
        app.calc.find_cur = None;
        render_viewport(app, true);
        dom::set_text("calc-find-info", "Keine Treffer");
        dom::toast("Keine Treffer zum Ersetzen.");
        return;
    };
    let old = app.calc.wb.sheets[sheet].input(row, col).to_string();
    let Some(new_input) = replace_first_fold(&old, &needle, &repl, case) else { return };
    let before = app.calc.wb.sheets[sheet].cells.clone();
    app.calc.wb.set_input(sheet, row, col, &new_input);
    let after = app.calc.wb.sheets[sheet].cells.clone();
    {
        let st = &mut app.calc;
        st.undo.push(CalcChange::Bulk { sheet, before, after });
        st.redo.clear();
        trim_history(st);
        st.engine.invalidate();
        st.saved_label = "Ungespeicherte Änderung".into();
    }
    autosave(app);
    let hits2 = find_compute(&mut app.calc, &needle, case);
    let n = hits2.len();
    app.calc.find_hits = hits2;
    if n == 0 {
        app.calc.find_cur = None;
        render_sheetbar(app);
        render_viewport(app, true);
        dom::set_text("calc-find-info", "Ersetzt – keine weiteren Treffer");
        dom::toast("1 Treffer ersetzt (Strg+Z macht es rückgängig).");
        return;
    }
    let idx = app.calc.find_cur.unwrap_or(0).min(n - 1);
    let same_cell = app.calc.find_hits.get(idx).map(|h| *h == (sheet, row, col)).unwrap_or(false);
    let target = if same_cell && n > 1 { (idx + 1) % n } else { idx };
    find_jump(app, target);
    dom::toast("1 Treffer ersetzt (Strg+Z macht es rückgängig).");
}

pub fn replace_all(app: &mut App) {
    if app.view != View::Calc {
        return;
    }
    let needle = find_needle_calc(&mut app.calc);
    let repl = find_repl_calc(&mut app.calc);
    let case = find_case_calc(&mut app.calc);
    if needle.is_empty() {
        dom::set_text("calc-find-info", "Suchbegriff eingeben");
        return;
    }
    let mut total = 0usize;
    let mut sheets_changed = 0usize;
    let sheet_count = app.calc.wb.sheets.len();
    for si in 0..sheet_count {
        let before = app.calc.wb.sheets[si].cells.clone();
        let mut updates: Vec<((u32, u32), String)> = Vec::new();
        let mut cnt_total = 0usize;
        for (k, cell) in &app.calc.wb.sheets[si].cells {
            if cell.input.is_empty() {
                continue;
            }
            if let Some((new, cnt)) = replace_all_fold(&cell.input, &needle, &repl, case) {
                if new != cell.input {
                    updates.push((*k, new));
                    cnt_total += cnt;
                }
            }
        }
        if updates.is_empty() {
            continue;
        }
        for (k, val) in updates {
            app.calc.wb.set_input(si, k.0, k.1, &val);
        }
        let after = app.calc.wb.sheets[si].cells.clone();
        {
            let st = &mut app.calc;
            st.undo.push(CalcChange::Bulk { sheet: si, before, after });
            st.redo.clear();
            trim_history(st);
        }
        total += cnt_total;
        sheets_changed += 1;
    }
    if total == 0 {
        dom::set_text("calc-find-info", "Keine Treffer");
        dom::toast("Keine Treffer zum Ersetzen.");
        return;
    }
    {
        let st = &mut app.calc;
        st.engine.invalidate();
        st.saved_label = "Ungespeicherte Änderung".into();
    }
    autosave(app);
    let hits = find_compute(&mut app.calc, &needle, case);
    app.calc.find_hits = hits;
    app.calc.find_cur = None;
    render_sheetbar(app);
    render_viewport(app, true);
    let info = format!("{} Ersetzungen auf {} Blatt/Blättern", total, sheets_changed);
    dom::set_text("calc-find-info", &info);
    dom::toast(&format!("{info} (Strg+Z macht es rückgängig)."));
}

// ---------------------------------------------------------------------------
// Blatt-Navigation, Kontextmenü der Blattregister, Duplizieren und Ausblenden
// ---------------------------------------------------------------------------

fn visible_sheets(wb: &Workbook) -> Vec<usize> {
    wb.sheets.iter().enumerate().filter(|(_, s)| !s.hidden).map(|(i, _)| i).collect()
}

/// Wechselt das aktive Blatt und zeichnet neu (Fokus im Suchfeld bleibt erhalten).
fn switch_sheet_to(app: &mut App, i: usize) {
    let Some(sh) = app.calc.wb.sheets.get(i) else { return };
    if sh.hidden && app.calc.wb.sheets.iter().any(|s| !s.hidden) {
        return;
    }
    if app.calc.wb.sheet_index() == i {
        return;
    }
    let active_id = dom::doc().active_element().map(|e| e.id()).unwrap_or_default();
    {
        let st = &mut app.calc;
        st.wb.active = i;
        st.sel = (1, 1);
        st.anchor = (1, 1);
        st.chart = None;
        st.editing = None;
        st.shape_sel = None;
        st.filter = None;
        st.filter_panel = None;
        st.mode_text = "Bereit".into();
        st.engine.invalidate();
        st.vis = (0, 0, 0, 0);
    }
    render(app);
    if active_id == "calc-find-input" || active_id == "calc-replace-input" {
        dom::focus_id(&active_id);
    }
}

fn sheet_goto(app: &mut App, which: &str) {
    let vis = visible_sheets(&app.calc.wb);
    if vis.is_empty() {
        return;
    }
    let cur = app.calc.wb.sheet_index();
    let pos = vis.iter().position(|i| *i == cur).unwrap_or(0);
    let target = match which {
        "first" => vis[0],
        "last" => vis[vis.len() - 1],
        "prev" => vis[(pos + vis.len() - 1) % vis.len()],
        "next" => vis[(pos + 1) % vis.len()],
        _ => cur,
    };
    switch_sheet_to(app, target);
}

/// Rechtsklick auf ein Blattregister: dieses Blatt aktiv machen.
pub fn sheet_ctx_activate(app: &mut App, idx: usize) {
    if app.view == View::Calc {
        switch_sheet_to(app, idx);
    }
}

/// Menüpunkte für das Kontextmenü eines Blattregisters.
pub fn sheet_context_items(app: &App) -> Vec<(&'static str, &'static str, &'static str)> {
    let any_hidden = app.calc.wb.sheets.iter().any(|s| s.hidden);
    let mut v = vec![
        ("pencil", "Blatt umbenennen", "calc:sheet:rename"),
        ("copy", "Blatt duplizieren", "calc:sheet:dup"),
        ("trash", "Blatt löschen", "calc:sheet:delete"),
        ("", "Blatt ausblenden", "calc:sheet:hide"),
    ];
    if any_hidden {
        v.push(("", "Ausgeblendete Blätter einblenden", "calc:sheet:unhide-all"));
    }
    v.push(("", "-", ""));
    v.push(("plus", "Neues Blatt", "calc:sheet:add"));
    v
}

fn sheet_duplicate(app: &mut App) {
    let cur = app.calc.wb.sheet_index();
    let mut neu = app.calc.wb.sheets[cur].clone();
    let short: String = neu.name.chars().take(24).collect();
    let mut k = 2usize;
    let name = loop {
        let cand: String = format!("{short} ({k})").chars().take(31).collect();
        if !app.calc.wb.sheets.iter().any(|s| s.name.eq_ignore_ascii_case(&cand)) {
            break cand;
        }
        k += 1;
        if k > 999 {
            break format!("{short} Kopie").chars().take(31).collect();
        }
    };
    neu.name = name.clone();
    neu.hidden = false;
    neu.hidden_rows.clear();
    let insert_at = cur + 1;
    app.calc.wb.sheets.insert(insert_at, neu);
    autosave(app);
    switch_sheet_to(app, insert_at);
    dom::toast_template("Blatt „{}“ dupliziert.", &[&name]);
}

fn sheet_hide(app: &mut App) {
    let cur = app.calc.wb.sheet_index();
    let vis = visible_sheets(&app.calc.wb);
    if vis.len() <= 1 {
        dom::toast("Mindestens ein Blatt muss sichtbar bleiben.");
        return;
    }
    let name = app.calc.wb.sheets[cur].name.clone();
    app.calc.wb.sheets[cur].hidden = true;
    let pos = vis.iter().position(|i| *i == cur).unwrap_or(0);
    let next = vis[(pos + 1) % vis.len()];
    autosave(app);
    switch_sheet_to(app, next);
    dom::toast_template("Blatt „{}“ ausgeblendet. Über „…“ in der Blattleiste oder per Rechtsklick wieder einblenden.", &[&name]);
}

fn sheet_unhide_all(app: &mut App) {
    let mut any = false;
    for s in app.calc.wb.sheets.iter_mut() {
        if s.hidden {
            s.hidden = false;
            any = true;
        }
    }
    if !any {
        return;
    }
    autosave(app);
    render(app);
    dom::toast("Alle ausgeblendeten Blätter werden wieder angezeigt.");
}

// ---------------------------------------------------------------------------
// Autofilter: Kopfzeile mit Häkchen-Liste je Spalte, nicht gewählte Zeilen ausblenden
// ---------------------------------------------------------------------------

/// Anzeigetext eines Zellwerts für die Häkchen-Liste des Autofilters.
fn filter_value_text(st: &mut CalcState, sheet: usize, r: u32, c: u32) -> String {
    let CalcState { wb, engine, .. } = st;
    match engine.cell_value(wb, sheet, r, c).unwrap_or(Value::Empty) {
        Value::Empty => String::new(),
        Value::Text(t) => t,
        Value::Bool(b) => strudel_core::calc::bool_text(b),
        Value::Number(n) => {
            if (n - n.round()).abs() < 1e-9 {
                format!("{}", n.round() as i64)
            } else {
                format!("{n}")
            }
        }
    }
}

/// Unterschiedliche Werte einer Filterspalte, Zahlen zuerst, dann Texte.
fn filter_values(st: &mut CalcState, sheet: usize, range: [u32; 4], col: u32) -> Vec<String> {
    let mut vals: Vec<String> = Vec::new();
    for r in range[0] + 1..=range[2] {
        let v = filter_value_text(st, sheet, r, col);
        if !vals.contains(&v) {
            vals.push(v);
        }
    }
    vals.sort_by(|a, b| match (a.parse::<f64>(), b.parse::<f64>()) {
        (Ok(x), Ok(y)) => x.partial_cmp(&y).unwrap_or(std::cmp::Ordering::Equal),
        (Ok(_), Err(_)) => std::cmp::Ordering::Less,
        (Err(_), Ok(_)) => std::cmp::Ordering::Greater,
        (Err(_), Err(_)) => a.to_lowercase().cmp(&b.to_lowercase()),
    });
    vals
}

/// Blendet alle Datenzeilen aus, die in einer gefilterten Spalte keinen erlaubten Wert haben.
fn apply_filter_rows(st: &mut CalcState) {
    let Some(af) = st.filter.clone() else { return };
    let sheet = af.sheet;
    if sheet >= st.wb.sheets.len() {
        return;
    }
    let mut hidden: Vec<u32> = Vec::new();
    for r in af.range[0] + 1..=af.range[2] {
        let mut show = true;
        for (col, allowed) in &af.allowed {
            if allowed.is_empty() {
                continue;
            }
            let v = filter_value_text(st, sheet, r, *col);
            if !allowed.contains(&v) {
                show = false;
                break;
            }
        }
        if !show {
            hidden.push(r);
        }
    }
    st.wb.sheets[sheet].set_hidden_rows(&hidden);
}

/// Zeichnet die offene Häkchen-Liste in `#calc-filter-panel-root` (leert sie, wenn zu).
fn render_filter_panel(app: &App) {
    match &app.calc.filter_panel {
        Some(fp) => {
            let mut rows = String::new();
            for (v, on) in &fp.values {
                let label = if v.is_empty() { crate::i18n::tr("(Leer)") } else { v.clone() };
                rows.push_str(&format!(
                    "<label class=\"flt-row\"><input type=\"checkbox\" class=\"flt-val\" value=\"{}\"{}><span data-i18n=\"off\">{}</span></label>",
                    dom::esc(v),
                    if *on { " checked" } else { "" },
                    dom::esc(&label)
                ));
            }
            if rows.is_empty() {
                rows = "<div class=\"flt-empty\">Keine Werte in dieser Spalte.</div>".to_string();
            }
            let html = format!(
                "<div id=\"calc-filter-panel\" class=\"calc-filter-panel\" role=\"dialog\" aria-label=\"Autofilter Spalte {col}\"><div class=\"flt-head\">Spalte {col}: Werte anzeigen</div><div class=\"flt-list\">{rows}</div><div class=\"flt-actions\"><button class=\"btn keep-focus\" data-action=\"calc:filter:all\" title=\"Alle Werte anhaken\">Alle auswählen</button><button class=\"btn keep-focus\" data-action=\"calc:filter:none\" title=\"Keinen Wert anhaken\">Alle abwählen</button><button class=\"btn primary keep-focus\" data-action=\"calc:filter:ok\">OK</button><button class=\"btn keep-focus\" data-action=\"calc:filter:remove\" title=\"Autofilter entfernen und alle Zeilen anzeigen\">Filter entfernen</button><button class=\"btn keep-focus\" data-action=\"calc:filter:cancel\">Abbrechen</button></div></div>",
                col = column_name(fp.col),
                rows = rows
            );
            dom::set_html("calc-filter-panel-root", &html);
        }
        None => dom::set_html("calc-filter-panel-root", ""),
    }
}

/// Öffnet die Häkchen-Liste einer Spalte mit allen Werten und dem aktuellen Filter.
fn open_filter_panel(app: &mut App, col: u32) {
    let sheet = app.calc.wb.sheet_index();
    let Some(af) = app.calc.filter.clone().filter(|f| f.sheet == sheet) else { return };
    if col < af.range[1] || col > af.range[3] {
        return;
    }
    let vals = filter_values(&mut app.calc, sheet, af.range, col);
    let allowed = af.allowed.get(&col);
    let values: Vec<(String, bool)> = vals
        .into_iter()
        .map(|v| {
            let on = match allowed {
                Some(set) if !set.is_empty() => set.contains(&v),
                _ => true,
            };
            (v, on)
        })
        .collect();
    app.calc.filter_panel = Some(FilterPanel { col, values });
    render_filter_panel(app);
}

/// „OK“ in der Häkchen-Liste: Auswahl übernehmen, Zeilen aus-/einblenden.
fn filter_panel_ok(app: &mut App) {
    let Some(fp) = app.calc.filter_panel.clone() else { return };
    let sheet = app.calc.wb.sheet_index();
    let mut allowed: BTreeSet<String> = BTreeSet::new();
    let mut any_unchecked = false;
    let mut total = 0usize;
    if let Some(list) = dom::doc().query_selector_all("#calc-filter-panel .flt-val").ok() {
        for i in 0..list.length() {
            if let Some(node) = list.item(i) {
                if let Ok(inp) = node.dyn_into::<HtmlInputElement>() {
                    total += 1;
                    if inp.checked() {
                        allowed.insert(inp.value());
                    } else {
                        any_unchecked = true;
                    }
                }
            }
        }
    }
    if total == 0 || !any_unchecked {
        allowed.clear();
    }
    app.calc.filter_panel = None;
    if let Some(af) = app.calc.filter.as_mut() {
        if af.sheet == sheet {
            af.allowed.insert(fp.col, allowed);
        }
    }
    apply_filter_rows(&mut app.calc);
    render_filter_panel(app);
    refresh_all(app);
    let hidden = app.calc.wb.sheets[sheet].hidden_rows.len();
    let rows = app.calc.filter.as_ref().map(|f| (f.range[2] - f.range[0]) as usize).unwrap_or(0);
    if rows == 0 {
        return;
    }
    if hidden == 0 {
        dom::toast(&format!("Spalte {}: alle {} Zeilen werden angezeigt.", column_name(fp.col), rows));
    } else {
        dom::toast(&format!(
            "Spalte {} gefiltert: {} von {} Zeilen werden angezeigt ({} ausgeblendet).",
            column_name(fp.col),
            rows.saturating_sub(hidden),
            rows,
            hidden
        ));
    }
}

fn toggle_autofilter(app: &mut App) {
    if app.calc.editing.is_some() {
        on_editor_blur(app);
    }
    let sheet = app.calc.wb.sheet_index();
    if app.calc.filter.as_ref().map(|f| f.sheet == sheet).unwrap_or(false) {
        clear_filter(app, true);
        return;
    }
    let (mr, mc) = app.calc.wb.used_bounds(sheet);
    if mr < 2 || mc < 1 {
        dom::toast("Für den Autofilter werden eine Kopfzeile und mindestens eine Datenzeile benötigt.");
        return;
    }
    let range = [1, 1, mr, mc];
    app.calc.filter = Some(AutoFilter { sheet, range, allowed: BTreeMap::new() });
    app.calc.filter_panel = None;
    app.calc.wb.sheets[sheet].hidden_rows.clear();
    dom::toast(&format!(
        "Autofilter für A1:{} aktiv. In der Kopfzeile auf ▾ klicken, um Werte aus- oder einzublenden.",
        format!("{}{}", column_name(mc), mr)
    ));
    render(app);
}

fn clear_filter(app: &mut App, say: bool) {
    let sheet = app.calc.wb.sheet_index();
    let had = app.calc.filter.as_ref().map(|f| f.sheet == sheet).unwrap_or(false);
    app.calc.wb.sheets[sheet].hidden_rows.clear();
    app.calc.filter = None;
    app.calc.filter_panel = None;
    if !say {
        return;
    }
    if had {
        dom::toast("Autofilter entfernt – alle Zeilen sind wieder sichtbar.");
        render(app);
    } else {
        render_filter_panel(app);
        refresh_all(app);
        dom::toast("Es ist kein Autofilter aktiv.");
    }
}

fn filter_action(app: &mut App, sub: &str) {
    match sub {
        "clear" => clear_filter(app, true),
        "all" => {
            if let Some(fp) = app.calc.filter_panel.as_mut() {
                for (_, on) in fp.values.iter_mut() {
                    *on = true;
                }
            }
            render_filter_panel(app);
        }
        "none" => {
            if let Some(fp) = app.calc.filter_panel.as_mut() {
                for (_, on) in fp.values.iter_mut() {
                    *on = false;
                }
            }
            render_filter_panel(app);
        }
        "cancel" => {
            app.calc.filter_panel = None;
            render_filter_panel(app);
        }
        "remove" => clear_filter(app, true),
        "ok" => filter_panel_ok(app),
        other => {
            if let Some(col) = other.strip_prefix("open:").and_then(|v| v.parse::<u32>().ok()) {
                open_filter_panel(app, col);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// „Daten → Text in Spalten“: markierte Spalte an Trennzeichen aufteilen
// ---------------------------------------------------------------------------

/// Zeilenbereich und Spalte, der aufgeteilt wird: bei einer Einzelzelle die
/// belegte Spalte ab dieser Zeile, sonst die markierten Zeilen der linken Spalte.
fn tc_span(st: &CalcState) -> (u32, u32, u32) {
    let (r0, r1, c0, _) = range_sorted(st);
    let sheet = st.wb.sheet_index();
    let col = c0;
    let mut r1 = r1;
    if r0 == r1 {
        let sh = &st.wb.sheets[sheet];
        let mut last = r0;
        for r in r0..=MAX_ROWS {
            if !sh.input(r, col).trim().is_empty() {
                last = last.max(r);
            }
        }
        r1 = last.max(r0);
    }
    (r0, r1.min(MAX_ROWS), col)
}

fn tc_delim_of(kind: &str, custom: &str) -> String {
    match kind {
        "comma" => ",".to_string(),
        "space" => " ".to_string(),
        "tab" => "\t".to_string(),
        "custom" => custom.to_string(),
        _ => ";".to_string(),
    }
}

fn tc_split_parts(text: &str, kind: &str, delim: &str) -> Vec<String> {
    if text.trim().is_empty() {
        return Vec::new();
    }
    if kind == "space" {
        return text.split_whitespace().map(|s| s.to_string()).collect();
    }
    if delim.is_empty() {
        return vec![text.to_string()];
    }
    text.split(delim).map(|p| p.trim().to_string()).collect()
}

/// Berechnet die Aufteilung für die Vorschau: (Blatt, erste Zeile, letzte Zeile,
/// Spalte, nicht leere Zeilen mit ihren Teilen).
fn tc_plan(st: &CalcState, kind: &str, custom: &str) -> (usize, u32, u32, u32, Vec<(u32, Vec<String>)>) {
    let sheet = st.wb.sheet_index();
    let (r0, r1, col) = tc_span(st);
    let delim = tc_delim_of(kind, custom);
    let mut rows: Vec<(u32, Vec<String>)> = Vec::new();
    for r in r0..=r1 {
        let raw = st.wb.sheets[sheet].input(r, col).to_string();
        let parts = tc_split_parts(&raw, kind, &delim);
        if !parts.is_empty() {
            rows.push((r, parts));
        }
    }
    (sheet, r0, r1, col, rows)
}

fn tc_preview_inner(st: &CalcState, kind: &str, custom: &str) -> String {
    let (_, r0, r1, col, rows) = tc_plan(st, kind, custom);
    if rows.is_empty() {
        return format!(
            "<div class=\"tc-empty\">Keine Texte in Spalte {} (Zeilen {}–{}) zum Aufteilen.</div>",
            column_name(col),
            r0,
            r1
        );
    }
    let max_cols = rows.iter().map(|(_, p)| p.len()).max().unwrap_or(1);
    let show_cols = max_cols.min(8);
    let show_rows = rows.len().min(6);
    let mut head = String::from("<tr><th>Zeile</th>");
    for i in 0..show_cols {
        head.push_str(&format!("<th>Spalte {}</th>", column_name(col + i as u32)));
    }
    head.push_str("</tr>");
    let mut body = String::new();
    for (r, parts) in rows.iter().take(show_rows) {
        body.push_str(&format!("<tr><td class=\"tc-rownr\">{}</td>", r + 1));
        for i in 0..show_cols {
            let val = parts.get(i).map(|s| s.as_str()).unwrap_or("");
            body.push_str(&format!("<td>{}</td>", if val.is_empty() { "&nbsp;".to_string() } else { dom::esc(val) }));
        }
        body.push_str("</tr>");
    }
    let mut extra = String::new();
    if max_cols > show_cols {
        extra.push_str(&format!(" · {}", crate::i18n::tr(&format!("nur die ersten {} von {} Spalten werden angezeigt", show_cols, max_cols))));
    }
    if rows.len() > show_rows {
        extra.push_str(&format!(" · {}", crate::i18n::tr(&format!("{} weitere Zeilen", rows.len() - show_rows))));
    }
    let title = crate::i18n::tr(&format!(
        "Vorschau: {} Zeile(n) → {} Spalte(n) ab Spalte {}{}",
        rows.len(),
        max_cols,
        column_name(col),
        extra
    ));
    format!(
        "<div class=\"tc-prev-title\">{title}</div><table class=\"tc-table\"><thead>{head}</thead><tbody>{body}</tbody></table>",
        title = title,
        head = head,
        body = body
    )
}

/// Öffnet den Dialog „Text in Spalten“ für die markierte Spalte.
pub fn tc_open_dialog(app: &mut App) {
    if app.calc.editing.is_some() {
        on_editor_blur(app);
    }
    app.calc.cf_open = false;
    app.calc.tc_open = true;
    if app.calc.tc_delim.is_empty() {
        app.calc.tc_delim = "semicolon".to_string();
    }
    render_tc_ui(app);
}

fn tc_dialog_html(app: &App) -> String {
    let st = &app.calc;
    let sheet = st.wb.sheet_index();
    let (r0, r1, col) = tc_span(st);
    let name = st.wb.sheets[sheet].name.clone();
    let kind = st.tc_delim.as_str();
    let custom = st.tc_custom.as_str();
    let opts: String = [
        ("semicolon", "Semikolon ( ; )"),
        ("comma", "Komma ( , )"),
        ("space", "Leerzeichen"),
        ("tab", "Tabulator (Tab)"),
        ("custom", "Eigenes Zeichen"),
    ]
    .iter()
    .map(|(v, l)| format!("<option value=\"{v}\"{}>{l}</option>", if *v == kind { " selected" } else { "" }))
    .collect();
    let dis = if kind == "custom" { "" } else { " disabled" };
    format!(
        r##"<div class="modal-backdrop">
  <div id="tc-dialog" class="modal tc-dialog" data-action="modal:noop" role="dialog" aria-label="Text in Spalten">
    <h3>Text in Spalten</h3>
    <p class="cf-sub" data-i18n="off">{sub}</p>
    <div class="tc-field">
      <label for="tc-delim">Trennzeichen</label>
      <select id="tc-delim" class="modal-select" data-field="tc-delim">{opts}</select>
      <input id="tc-custom" class="tc-custom" type="text" maxlength="4" data-field="tc-custom" value="{custom}" placeholder="eigenes Zeichen" spellcheck="false" autocomplete="off"{dis}>
    </div>
    <div id="tc-preview" class="tc-preview">{preview}</div>
    <div class="cf-actions"><button class="btn primary keep-focus" data-action="calc:tc:ok">Aufteilen</button><button class="btn keep-focus" data-action="calc:tc:cancel">Abbrechen</button></div>
  </div>
</div>"##,
        sub = dom::esc(&strudel_core::i18n::format_template(
            crate::i18n::current(),
            "Blatt „{}“ · Spalte <b>{}</b>, Zeilen {}–{}. Die Spalte wird am Trennzeichen in mehrere Spalten aufgeteilt; vorhandene Werte rechts daneben werden überschrieben.",
            &[&name, &column_name(col), &r0.to_string(), &r1.to_string()],
        )),
        opts = opts,
        custom = dom::esc(custom),
        dis = dis,
        preview = tc_preview_inner(st, kind, custom),
    )
}

/// Zeichnet den Dialog „Text in Spalten“ in `#modal-root` (leert ihn, wenn zu).
pub fn render_tc_ui(app: &App) {
    if app.calc.tc_open {
        dom::set_html("modal-root", &tc_dialog_html(app));
    } else if !app.calc.cf_open {
        dom::set_html("modal-root", "");
    }
}

fn tc_action(app: &mut App, sub: &str) {
    match sub {
        "ok" => tc_apply(app),
        "cancel" | "close" => {
            app.calc.tc_open = false;
            render_tc_ui(app);
        }
        _ => {}
    }
}

fn tc_apply(app: &mut App) {
    let sheet = app.calc.wb.sheet_index();
    let kind = app.calc.tc_delim.clone();
    let custom = app.calc.tc_custom.clone();
    let (_, r0, r1, col, rows) = tc_plan(&app.calc, &kind, &custom);
    let mut split_rows = 0usize;
    let mut max_parts = 1usize;
    for (_, parts) in &rows {
        if parts.len() > 1 {
            split_rows += 1;
            max_parts = max_parts.max(parts.len());
        }
    }
    if split_rows == 0 {
        dom::toast("Keine Trennzeichen gefunden – bitte ein anderes Trennzeichen wählen.");
        return;
    }
    if col as usize + max_parts > MAX_COLS as usize {
        dom::toast("Nicht genug Spalten auf dem Blatt für die Aufteilung.");
        return;
    }
    let before = app.calc.wb.sheets[sheet].cells.clone();
    let delim = tc_delim_of(&kind, &custom);
    for r in r0..=r1 {
        let raw = app.calc.wb.sheets[sheet].input(r, col).to_string();
        let parts = tc_split_parts(&raw, &kind, &delim);
        if parts.len() <= 1 {
            continue;
        }
        for (i, part) in parts.iter().enumerate() {
            app.calc.wb.set_input(sheet, r, col + i as u32, part.as_str());
        }
    }
    let after = app.calc.wb.sheets[sheet].cells.clone();
    if before == after {
        app.calc.tc_open = false;
        render_tc_ui(app);
        dom::toast("Die Spalte ist bereits aufgeteilt – keine Änderung.");
        return;
    }
    let st = &mut app.calc;
    st.undo.push(CalcChange::Bulk { sheet, before, after });
    st.redo.clear();
    trim_history(st);
    st.engine.invalidate();
    st.tc_open = false;
    st.saved_label = "Ungespeicherte Änderung".into();
    autosave(app);
    render(app);
    // Dialog schließen: `render` zeichnet nur die Calc-Ansicht, nicht `#modal-root`.
    render_tc_ui(app);
    dom::toast(&format!(
        "Spalte {} aufgeteilt: {} Zeile(n) in {} Spalten (Spalte {} bis {}). Strg+Z macht es rückgängig.",
        column_name(col),
        split_rows,
        max_parts,
        column_name(col),
        column_name(col + max_parts as u32 - 1)
    ));
}

fn paste_tsv(app: &mut App, text: &str) {
    let normalized = text.replace("\r\n", "\n").replace('\r', "\n");
    let rows: Vec<Vec<&str>> = normalized.split('\n').map(|line| line.split('\t').collect()).collect();
    let cell_count: usize = rows.iter().map(|r| r.len()).sum();
    if cell_count == 0 || text.is_empty() {
        return;
    }
    if cell_count > 20_000 {
        dom::toast("Einfügen abgelehnt: Die Auswahl ist zu groß.");
        return;
    }
    let st = &mut app.calc;
    let sheet = st.wb.sheet_index();
    let (sr, sc) = st.sel;
    if cell_count > 1 || rows.len() > 1 || rows[0].len() > 1 {
        let before = st.wb.sheets[sheet].cells.clone();
        for (ri, row) in rows.iter().enumerate() {
            for (ci, value) in row.iter().enumerate() {
                let r = sr as usize + ri;
                let c = sc as usize + ci;
                if r > MAX_ROWS as usize || c > MAX_COLS as usize {
                    continue;
                }
                st.wb.set_input(sheet, r as u32, c as u32, value);
            }
        }
        let after = st.wb.sheets[sheet].cells.clone();
        st.undo.push(CalcChange::Bulk { sheet, before, after });
        st.redo.clear();
        trim_history(st);
    } else {
        let value = rows[0][0];
        let before = st.wb.sheets[sheet].input(sr, sc).to_string();
        if before != value {
            st.wb.set_input(sheet, sr, sc, value);
            st.undo.push(CalcChange::Input { sheet, row: sr, col: sc, before, after: value.to_string() });
            st.redo.clear();
            trim_history(st);
        }
    }
    st.engine.invalidate();
    st.dv_check = None;
    st.saved_label = "Ungespeicherte Änderung".into();
    autosave(app);
    refresh_all(app);
    dom::toast(&format!("{cell_count} Zelle(n) eingefügt."));
}

fn selected_tsv(app: &App) -> String {
    let st = &app.calc;
    let sheet = st.wb.sheet_index();
    let (r0, r1, c0, c1) = range_sorted(st);
    let mut out = String::new();
    for r in r0..=r1 {
        if r > r0 {
            out.push('\n');
        }
        for c in c0..=c1 {
            if c > c0 {
                out.push('\t');
            }
            out.push_str(st.wb.sheets[sheet].input(r, c));
        }
    }
    out
}

/// Clear every cell in the selected range (content only, formats stay).
fn clear_range(app: &mut App) {
    let st = &mut app.calc;
    let sheet = st.wb.sheet_index();
    let (r0, r1, c0, c1) = range_sorted(st);
    if (r1 - r0 + 1) as u64 * (c1 - c0 + 1) as u64 > 50_000 {
        dom::toast("Die Auswahl ist zu groß (höchstens 50.000 Zellen).");
        return;
    }
    let before = st.wb.sheets[sheet].cells.clone();
    let mut changed = false;
    for r in r0..=r1 {
        for c in c0..=c1 {
            if !st.wb.sheets[sheet].input(r, c).is_empty() {
                st.wb.set_input(sheet, r, c, "");
                changed = true;
            }
        }
    }
    if changed {
        let after = st.wb.sheets[sheet].cells.clone();
        st.undo.push(CalcChange::Bulk { sheet, before, after });
        st.redo.clear();
        trim_history(st);
        st.engine.invalidate();
        st.dv_check = None;
        st.saved_label = "Ungespeicherte Änderung".into();
        autosave(app);
    }
    refresh_all(app);
}

pub fn on_copy(app: &App, ev: &ClipboardEvent) -> bool {
    if app.calc.editing.is_some() {
        return false;
    }
    let Some(clip) = ev.clipboard_data() else { return false };
    let _ = clip.set_data("text/plain", &selected_tsv(app));
    ev.prevent_default();
    true
}

pub fn on_paste_event(app: &mut App, ev: &ClipboardEvent) -> bool {
    if app.calc.editing.is_some() {
        return false;
    }
    let Some(clip) = ev.clipboard_data() else { return false };
    let Ok(text) = clip.get_data("text/plain") else { return false };
    ev.prevent_default();
    paste_tsv(app, &text);
    true
}

// ---------------------------------------------------------------------------
// Scroll, double click, resize, keyboard
// ---------------------------------------------------------------------------

pub fn on_scroll(app: &mut App) {
    let Some(sc) = dom::el_by_id::<HtmlElement>("calc-scroll") else { return };
    let z = app.calc.zoom.clamp(0.6, 1.6) as f64;
    let vw = (sc.client_width().max(1) as f64 / z) + 2.0;
    let vh = (sc.client_height().max(1) as f64 / z) + 2.0;
    let sl = sc.scroll_left() as f64 / z;
    let stp = sc.scroll_top() as f64 / z;
    let st = &mut app.calc;
    let sheet = st.wb.sheet_index();
    let (c0, c1, r0, r1) = {
        let sh = &st.wb.sheets[sheet];
        (col_at_x(sh, sl), col_at_x(sh, sl + vw), row_at_y(sh, stp), row_at_y(sh, stp + vh))
    };
    let new_vis = (r0, r1, c0, c1);
    let changed = st.vis != new_vis;
    st.vis = new_vis;
    render_headers(st, sl, stp, vw, vh);
    if changed && st.editing.is_none() {
        // While a cell is being edited the scroll only moves the headers; the
        // editor keeps its DOM node and is not disturbed by a re-render.
        render_cells_at(st);
    }
}

pub fn on_dblclick(app: &mut App, target: &Element) {
    if app.view != View::Calc {
        return;
    }
    // Doppelklick auf „Format übertragen“: Pinsel bleibt aktiv, bis Esc gedrückt wird.
    if target.closest("#calc-painter-btn").ok().flatten().is_some() {
        action(app, "painter:lock");
        return;
    }
    if target.closest(".sheet-tab").ok().flatten().is_some() {
        action(app, "sheet:rename");
        return;
    }
    if let Some(boxel) = target.closest(".calc-chart-box").ok().flatten() {
        if target.closest("button").ok().flatten().is_none() {
            if let Some(id) = boxel.get_attribute("data-chart").and_then(|v| v.parse::<u32>().ok()) {
                chart_edit_open(app, id);
            }
        }
        return;
    }
    if let Some(cell) = target.closest("[data-action^=\"calc:cell:\"]").ok().flatten() {
        if let Some(rest) = cell.get_attribute("data-action").and_then(|a| a.strip_prefix("calc:cell:").map(|s| s.to_string())) {
            let mut parts = rest.split(':');
            if let (Some(r), Some(c)) = (parts.next().and_then(|v| v.parse::<u32>().ok()), parts.next().and_then(|v| v.parse::<u32>().ok())) {
                app.calc.sel = (r, c);
                app.calc.anchor = (r, c);
                update_bars(app);
                render_cells_at(&mut app.calc);
                let text = app.calc.wb.sheets[app.calc.wb.sheet_index()].input(r, c).to_string();
                let len = text.chars().count();
                start_edit(app, text, len);
            }
        }
    }
}

pub fn begin_resize(app: &mut App, target: &Element, client_x: f64, client_y: f64) -> bool {
    if let Some(handle) = target.closest(".calc-resize").ok().flatten() {
        let col: u32 = handle.get_attribute("data-col").and_then(|v| v.parse().ok()).unwrap_or(0);
        if col == 0 {
            return false;
        }
        let sh = &app.calc.wb.sheets[app.calc.wb.sheet_index()];
        app.calc.resize = Some(ResizeDrag { is_col: true, index: col, start_pos: client_x, start_size: sh.column_width(col) as f64, size: sh.column_width(col) as f64 });
        return true;
    }
    if let Some(handle) = target.closest(".calc-rowsize").ok().flatten() {
        let row: u32 = handle.get_attribute("data-row").and_then(|v| v.parse().ok()).unwrap_or(0);
        if row == 0 {
            return false;
        }
        let sh = &app.calc.wb.sheets[app.calc.wb.sheet_index()];
        app.calc.resize = Some(ResizeDrag { is_col: false, index: row, start_pos: client_y, start_size: sh.row_height(row) as f64, size: sh.row_height(row) as f64 });
        return true;
    }
    false
}

pub fn on_resize_move(app: &mut App, client_x: f64, client_y: f64) {
    let Some(mut d) = app.calc.resize else { return };
    let pos = if d.is_col { client_x } else { client_y };
    d.size = (d.start_size + (pos - d.start_pos)).clamp(if d.is_col { 24.0 } else { 12.0 }, if d.is_col { 600.0 } else { 400.0 });
    app.calc.resize = Some(d);
    // Live preview on the header element.
    if d.is_col {
        if let Some(el) = dom::qs(&format!("#calc-colheads .calc-colhead[data-col=\"{}\"]", d.index)) {
            if let Some(el) = el.dyn_ref::<HtmlElement>() {
                let _ = el.style().set_property("width", &format!("{:.1}px", d.size));
            }
        }
        if let Some(el) = dom::qs(&format!("#calc-colheads .calc-resize[data-col=\"{}\"]", d.index)) {
            if let Some(el) = el.dyn_ref::<HtmlElement>() {
                let _ = el.style().set_property("left", &format!("{:.1}px", d.size - 4.0));
            }
        }
    } else if let Some(el) = dom::qs(&format!("#calc-rowheads .calc-rowhead[data-row=\"{}\"]", d.index)) {
        if let Some(el) = el.dyn_ref::<HtmlElement>() {
            let _ = el.style().set_property("height", &format!("{:.1}px", d.size));
        }
    }
}

pub fn on_resize_end(app: &mut App) {
    let Some(d) = app.calc.resize.take() else { return };
    let st = &mut app.calc;
    let sheet = st.wb.sheet_index();
    if d.is_col {
        let before = st.wb.sheets[sheet].column_width(d.index);
        let after = d.size as f32;
        if (before - after).abs() > 0.2 {
            st.wb.set_column_width(sheet, d.index, after);
            let actual = st.wb.sheets[sheet].column_width(d.index);
            st.undo.push(CalcChange::ColWidth { sheet, col: d.index, before, after: actual });
            st.redo.clear();
            trim_history(st);
            st.saved_label = "Ungespeicherte Änderung".into();
            autosave(app);
        }
    } else {
        let before = st.wb.sheets[sheet].row_height(d.index);
        let after = d.size as f32;
        if (before - after).abs() > 0.2 {
            st.wb.set_row_height(sheet, d.index, after);
            let actual = st.wb.sheets[sheet].row_height(d.index);
            st.undo.push(CalcChange::RowHeight { sheet, row: d.index, before, after: actual });
            st.redo.clear();
            trim_history(st);
            st.saved_label = "Ungespeicherte Änderung".into();
            autosave(app);
        }
    }
    refresh_all(app);
}

/// Keyboard handling when the grid (not an editor) has focus.
pub fn on_keydown(app: &mut App, ev: &KeyboardEvent) -> bool {
    let ctrl = ev.ctrl_key() || ev.meta_key();
    let key = ev.key();
    let k = key.to_ascii_lowercase();
    if ctrl && !ev.alt_key() {
        match k.as_str() {
            "s" => {
                ev.prevent_default();
                if ev.shift_key() {
                    ask_save_as(app);
                } else {
                    save_file(app);
                }
                return true;
            }
            "o" => {
                ev.prevent_default();
                dom::pick_file(".json,.strudel,.csv,.tsv,.ods,application/json,text/csv,application/vnd.oasis.opendocument.spreadsheet");
                return true;
            }
            "z" => {
                if !app.calc.undo.is_empty() {
                    ev.prevent_default();
                    if ev.shift_key() {
                        redo(app);
                    } else {
                        undo(app);
                    }
                    return true;
                }
            }
            "y" => {
                if !app.calc.redo.is_empty() {
                    ev.prevent_default();
                    redo(app);
                    return true;
                }
            }
            "b" => {
                ev.prevent_default();
                action(app, "bold");
                return true;
            }
            "i" => {
                ev.prevent_default();
                action(app, "italic");
                return true;
            }
            "u" => {
                ev.prevent_default();
                action(app, "underline");
                return true;
            }
            "home" => {
                ev.prevent_default();
                select_cell(app, 1, 1);
                return true;
            }
            "h" | "f" => {
                ev.prevent_default();
                find_open(app);
                return true;
            }
            "p" => {
                ev.prevent_default();
                crate::print_ui::open(app);
                return true;
            }
            "a" if !app.calc.wb.sheets[app.calc.wb.sheet_index()].cells.is_empty() => {
                ev.prevent_default();
                let (r1, c1) = app.calc.wb.sheets[app.calc.wb.sheet_index()].cells.keys().fold((1u32, 1u32), |(mr, mc), (r, c)| (mr.max(*r), mc.max(*c)));
                app.calc.anchor = (1, 1);
                extend_cell(app, r1, c1);
                return true;
            }
            _ => {}
        }
    }
    if ev.alt_key() {
        return false;
    }
    if k == "f12" {
        ev.prevent_default();
        ask_save_as(app);
        return true;
    }
    let shift = ev.shift_key();
    match key.as_str() {
        "ArrowUp" => {
            ev.prevent_default();
            if shift {
                let (r, c) = app.calc.sel;
                extend_cell(app, r.saturating_sub(1).max(1), c);
            } else {
                move_sel(app, -1, 0);
            }
            true
        }
        "ArrowDown" => {
            ev.prevent_default();
            if shift {
                let (r, c) = app.calc.sel;
                extend_cell(app, (r + 1).min(MAX_ROWS), c);
            } else {
                move_sel(app, 1, 0);
            }
            true
        }
        "ArrowLeft" => {
            ev.prevent_default();
            if shift {
                let (r, c) = app.calc.sel;
                extend_cell(app, r, c.saturating_sub(1).max(1));
            } else {
                move_sel(app, 0, -1);
            }
            true
        }
        "ArrowRight" => {
            ev.prevent_default();
            if shift {
                let (r, c) = app.calc.sel;
                extend_cell(app, r, (c + 1).min(MAX_COLS));
            } else {
                move_sel(app, 0, 1);
            }
            true
        }
        "Tab" => {
            ev.prevent_default();
            move_sel(app, 0, if ev.shift_key() { -1 } else { 1 });
            true
        }
        "Enter" => {
            ev.prevent_default();
            move_sel(app, if ev.shift_key() { -1 } else { 1 }, 0);
            true
        }
        "PageDown" => {
            ev.prevent_default();
            move_sel(app, 24, 0);
            true
        }
        "PageUp" => {
            ev.prevent_default();
            move_sel(app, -24, 0);
            true
        }
        "Home" => {
            ev.prevent_default();
            let (r, _) = app.calc.sel;
            select_cell(app, r, 1);
            true
        }
        "Delete" | "Backspace" => {
            ev.prevent_default();
            if app.calc.shape_sel.is_some() {
                delete_selected_shape(app);
            } else {
                clear_range(app);
            }
            true
        }
        "F2" => {
            ev.prevent_default();
            let (r, c) = app.calc.sel;
            let text = app.calc.wb.sheets[app.calc.wb.sheet_index()].input(r, c).to_string();
            let len = text.chars().count();
            start_edit(app, text, len);
            true
        }
        "Escape" => {
            if app.calc.editing.is_some() {
                ev.prevent_default();
                cancel_edit(app);
                return true;
            }
            if app.calc.find_open {
                ev.prevent_default();
                find_close(app);
                return true;
            }
            if app.calc.filter_panel.is_some() {
                ev.prevent_default();
                app.calc.filter_panel = None;
                render_filter_panel(app);
                return true;
            }
            if app.calc.painter.is_some() {
                ev.prevent_default();
                let was_sticky = app.calc.painter_sticky;
                app.calc.painter = None;
                app.calc.painter_sticky = false;
                app.calc.mode_text = "Bereit".into();
                set_painter_button(false);
                dom::set_text("sb-calc-mode", "Bereit");
                dom::toast(if was_sticky {
                    "Format übertragen beendet – die dauerhafte Aktivierung ist mit Esc aufgehoben."
                } else {
                    "Format übertragen abgebrochen."
                });
                return true;
            }
            if app.calc.shape_sel.is_some() {
                ev.prevent_default();
                app.calc.shape_sel = None;
                render_viewport(app, true);
                return true;
            }
            if app.calc.tab == "file" {
                app.calc.tab = "start".into();
                render(app);
                return true;
            }
            false
        }
        _ => {
            if key.chars().count() == 1 && !ctrl && !ev.alt_key() {
                // Printable character without modifiers starts an in-cell edit.
                ev.prevent_default();
                start_edit(app, key, 1);
                true
            } else {
                false
            }
        }
    }
}

pub fn ask_rename(app: &mut App) {
    let name = app.calc.wb.name.clone();
    push_modal(app, crate::Modal {
        title: "Arbeitsmappe umbenennen".into(),
        message: "Geben Sie einen neuen Namen für die Arbeitsmappe ein.".into(),
        input: Some(name),
        placeholder: "Arbeitsmappenname".into(),
        confirm_label: "Umbenennen".into(),
        action: "do:rename".into(),
        formats: Vec::new(),
        cancel: true,
        danger: false,
    });
}

pub fn do_rename(app: &mut App, value: &str) {
    let name = value.trim();
    if name.is_empty() {
        return;
    }
    app.calc.wb.name = name.chars().take(80).collect();
    app.calc.tab = "start".into();
    render(app);
    autosave(app);
}

pub fn do_modal(app: &mut App, action: &str, value: &str) {
    match action {
        "calc:dv:accept" => dv_accept_pending(app),
        "do:colwidth" => {
            if let Ok(w) = value.trim().replace(',', ".").parse::<f32>() {
                let st = &mut app.calc;
                let sheet = st.wb.sheet_index();
                let col = st.sel.1;
                let before = st.wb.sheets[sheet].column_width(col);
                st.wb.set_column_width(sheet, col, w);
                let after = st.wb.sheets[sheet].column_width(col);
                if (before - after).abs() > 0.2 {
                    st.undo.push(CalcChange::ColWidth { sheet, col, before, after });
                    st.redo.clear();
                    trim_history(st);
                    st.saved_label = "Ungespeicherte Änderung".into();
                    autosave(app);
                    refresh_all(app);
                }
            } else {
                dom::toast("Bitte eine Zahl eingeben.");
            }
        }
        "do:rowheight" => {
            if let Ok(h) = value.trim().replace(',', ".").parse::<f32>() {
                let st = &mut app.calc;
                let sheet = st.wb.sheet_index();
                let row = st.sel.0;
                let before = st.wb.sheets[sheet].row_height(row);
                st.wb.set_row_height(sheet, row, h);
                let after = st.wb.sheets[sheet].row_height(row);
                if (before - after).abs() > 0.2 {
                    st.undo.push(CalcChange::RowHeight { sheet, row, before, after });
                    st.redo.clear();
                    trim_history(st);
                    st.saved_label = "Ungespeicherte Änderung".into();
                    autosave(app);
                    refresh_all(app);
                }
            } else {
                dom::toast("Bitte eine Zahl eingeben.");
            }
        }
        "do:sheet-add" => {
            let st = &mut app.calc;
            match st.wb.add_sheet(value) {
                Ok(i) => {
                    st.wb.active = i;
                    st.sel = (1, 1);
                    st.engine.invalidate();
                    st.vis = (0, 0, 0, 0);
                    st.saved_label = "Ungespeicherte Änderung".into();
                    autosave(app);
                    render(app);
                    dom::toast_template("Blatt „{}“ hinzugefügt.", &[value.trim()]);
                }
                Err(e) => {
                    if e.starts_with("Ein Blatt mit dem Namen") {
                        dom::toast_template("Ein Blatt mit dem Namen „{}“ existiert bereits.", &[value.trim()]);
                    } else {
                        dom::toast(&e);
                    }
                }
            }
        }
        "do:sheet-rename" => {
            let st = &mut app.calc;
            let i = st.wb.sheet_index();
            match st.wb.rename_sheet(i, value) {
                Ok(()) => {
                    st.saved_label = "Ungespeicherte Änderung".into();
                    autosave(app);
                    refresh_all(app);
                }
                Err(e) => {
                    if e.starts_with("Ein Blatt mit dem Namen") {
                        dom::toast_template("Ein Blatt mit dem Namen „{}“ existiert bereits.", &[value.trim()]);
                    } else {
                        dom::toast(&e);
                    }
                }
            }
        }
        "do:sheet-delete" => {
            let st = &mut app.calc;
            let i = st.wb.sheet_index();
            match st.wb.remove_sheet(i) {
                Ok(()) => {
                    st.sel = (1, 1);
                    st.engine.invalidate();
                    st.vis = (0, 0, 0, 0);
                    st.undo.clear();
                    st.redo.clear();
                    st.saved_label = "Ungespeicherte Änderung".into();
                    autosave(app);
                    render(app);
                    dom::toast("Blatt gelöscht.");
                }
                Err(e) => dom::toast(&e),
            }
        }
        _ => {}
    }
}

// ---------------------------------------------------------------------------
// Chart and print
// ---------------------------------------------------------------------------

fn number_at(engine: &mut Engine, wb: &Workbook, sheet: usize, r: u32, c: u32) -> Option<f64> {
    match engine.cell_value(wb, sheet, r, c) {
        Ok(Value::Number(n)) => Some(n),
        _ => None,
    }
}

fn chart_edit_open(app: &mut App, id: u32) {
    let sheet = app.calc.wb.sheet_index();
    if app.calc.wb.sheets[sheet].charts.iter().any(|c| c.id == id) {
        app.calc.chart = Some(ChartState { sheet, id });
        render(app);
    }
}

fn chart_delete(app: &mut App, id: u32) {
    let sheet = app.calc.wb.sheet_index();
    let before = app.calc.wb.sheets[sheet].charts.len();
    app.calc.wb.sheets[sheet].charts.retain(|c| c.id != id);
    if app.calc.wb.sheets[sheet].charts.len() != before {
        if app.calc.chart.as_ref().map(|c| c.id == id).unwrap_or(false) {
            app.calc.chart = None;
        }
        app.calc.saved_label = "Ungespeicherte Änderung".into();
        autosave(app);
        render(app);
        dom::toast("Diagramm gelöscht.");
    }
}

const CHART_PALETTE: [&str; 6] = ["#2b579a", "#70ad47", "#ed7d31", "#ffc000", "#7030a0", "#5b9bd5"];

/// Daten aus dem Diagrammbereich: (Kategorien, Serien mit Name und Werten).
fn chart_data_on(st: &mut CalcState, sheet: usize, c: &Chart) -> (Vec<String>, Vec<(String, Vec<Option<f64>>)>) {
    let CalcState { wb, engine, .. } = st;
    let sheet = sheet.min(wb.sheets.len().saturating_sub(1));
    let r0 = (c.r0 + 1).clamp(1, MAX_ROWS);
    let mut r1 = (c.r1.max(c.r0) + 1).clamp(r0, MAX_ROWS);
    let c0 = (c.c0 + 1).clamp(1, MAX_COLS);
    let mut c1 = (c.c1.max(c.c0) + 1).clamp(c0, MAX_COLS);
    if c1 - c0 >= 64 {
        c1 = c0 + 63;
    }
    let cols = (c1 - c0 + 1) as u64;
    let max_rows = (MAX_CHART_CELLS / cols.max(1)).max(1) as u32;
    if r1 - r0 + 1 > max_rows {
        r1 = r0.saturating_add(max_rows - 1);
    }
    let sheet_name = wb.sheets[sheet].name.clone();
    let mut cats: Vec<String> = Vec::new();
    let mut series: Vec<(String, Vec<Option<f64>>)> = Vec::new();
    if r0 == r1 {
        let mut vals = Vec::new();
        for col in c0..=c1 {
            cats.push(column_name(col));
            vals.push(number_at(engine, wb, sheet, r0, col));
        }
        series.push((sheet_name, vals));
    } else {
        for r in r0..=r1 {
            let label = if c1 > c0 { engine.display(wb, sheet, r, c0) } else { r.to_string() };
            let label = if label.chars().count() > 12 { label.chars().take(11).collect::<String>() + "…" } else { label };
            cats.push(label);
        }
        let first_val_col = if c1 > c0 { c0 + 1 } else { c0 };
        for col in first_val_col..=c1 {
            let mut vals = Vec::new();
            for r in r0..=r1 {
                vals.push(number_at(engine, wb, sheet, r, col));
            }
            series.push((column_name(col), vals));
        }
    }
    (cats, series)
}

fn chart_legend_svg(items: &[(String, String)], w: f64, y: f64) -> String {
    let mut total = 0.0;
    for (label, _) in items {
        total += 16.0 + label.chars().count() as f64 * 5.6;
    }
    let mut x = ((w - total) / 2.0).max(6.0);
    let mut out = String::new();
    for (label, color) in items {
        out.push_str(&format!(
            "<rect x=\"{x:.1}\" y=\"{:.1}\" width=\"9\" height=\"9\" rx=\"1\" fill=\"{color}\"/><text x=\"{:.1}\" y=\"{:.1}\" font-size=\"9.5\" fill=\"#333\">{}</text>",
            y - 8.0,
            x + 12.0,
            y,
            dom::esc(label)
        ));
        x += 16.0 + label.chars().count() as f64 * 5.6;
    }
    out
}

fn chart_pie_svg(c: &Chart, cats: &[String], vals: &[Option<f64>]) -> String {
    let w = 480.0f64;
    let h = 260.0f64;
    let has_title = !c.title.trim().is_empty();
    let mt = if has_title { 28.0 } else { 10.0 };
    let mb = 26.0 + if c.show_legend { 18.0 } else { 0.0 };
    let vals: Vec<f64> = vals.iter().map(|v| v.unwrap_or(0.0).abs()).collect();
    let total: f64 = vals.iter().sum();
    if total <= 1e-9 {
        return "<div class=\"calc-chart-empty\">Keine Zahlen im Datenbereich gefunden. Das Diagramm nutzt die erste Spalte als Beschriftung und die weiteren Spalten als Werte.</div>".to_string();
    }
    let cx = w / 2.0;
    let cy = mt + (h - mt - mb) / 2.0;
    let r = ((h - mt - mb).min(w * 0.6) / 2.0 * 0.88).max(20.0);
    let mut svg = format!("<svg viewBox=\"0 0 {w} {h}\" width=\"100%\" height=\"100%\" preserveAspectRatio=\"xMidYMid meet\" role=\"img\" aria-label=\"Kreisdiagramm\">");
    if has_title {
        svg.push_str(&format!("<text x=\"{:.1}\" y=\"16\" font-size=\"12\" font-weight=\"600\" fill=\"#222\" text-anchor=\"middle\">{}</text>", w / 2.0, dom::esc(c.title.trim())));
    }
    let mut a0 = -std::f64::consts::FRAC_PI_2;
    if vals.iter().filter(|v| **v > 1e-9).count() == 1 {
        let i = vals.iter().position(|v| *v > 1e-9).unwrap_or(0);
        svg.push_str(&format!("<circle cx=\"{cx:.1}\" cy=\"{cy:.1}\" r=\"{r:.1}\" fill=\"{}\"><title>{}: {}</title></circle>", CHART_PALETTE[i % 6], dom::esc(cats.get(i).map(|s| s.as_str()).unwrap_or("")), strudel_core::calc::format_number(vals[i], NumberFormat::General)));
    } else {
        for (i, v) in vals.iter().enumerate() {
            if *v <= 1e-9 {
                continue;
            }
            let frac = v / total;
            let a1 = a0 + frac * std::f64::consts::TAU;
            let x0 = cx + r * a0.cos();
            let y0 = cy + r * a0.sin();
            let x1 = cx + r * a1.cos();
            let y1 = cy + r * a1.sin();
            let large = if frac > 0.5 { 1 } else { 0 };
            let color = CHART_PALETTE[i % 6];
            svg.push_str(&format!(
                "<path d=\"M {cx:.1} {cy:.1} L {x0:.1} {y0:.1} A {r:.1} {r:.1} 0 {large} 1 {x1:.1} {y1:.1} Z\" fill=\"{color}\" stroke=\"#fff\" stroke-width=\"1\"><title>{}: {} ({:.0} %)</title></path>",
                dom::esc(cats.get(i).map(|s| s.as_str()).unwrap_or("")),
                strudel_core::calc::format_number(*v, NumberFormat::General),
                frac * 100.0
            ));
            if c.show_labels && frac >= 0.05 {
                let am = (a0 + a1) / 2.0;
                let lx = cx + r * 0.62 * am.cos();
                let ly = cy + r * 0.62 * am.sin();
                svg.push_str(&format!("<text x=\"{lx:.1}\" y=\"{ly:.1}\" font-size=\"9\" fill=\"#fff\" font-weight=\"600\" text-anchor=\"middle\" dominant-baseline=\"middle\">{:.0} %</text>", frac * 100.0));
            }
            a0 = a1;
        }
    }
    if c.show_legend {
        let items: Vec<(String, String)> = cats.iter().enumerate().map(|(i, cat)| (cat.clone(), CHART_PALETTE[i % 6].to_string())).collect();
        svg.push_str(&chart_legend_svg(&items, w, h - 8.0));
    }
    svg.push_str("</svg>");
    svg
}

/// Zeichnet das Diagramm (Säulen, Linien oder Kreis) als SVG aus dem aktuellen Bereich.
fn chart_svg_on(st: &mut CalcState, sheet: usize, c: &Chart) -> String {
    let (cats, series) = chart_data_on(st, sheet, c);
    let has_numbers = series.iter().any(|(_, v)| v.iter().any(|x| x.is_some()));
    if !has_numbers {
        return "<div class=\"calc-chart-empty\">Keine Zahlen im Datenbereich gefunden. Das Diagramm nutzt die erste Spalte als Beschriftung und die weiteren Spalten als Werte.</div>".to_string();
    }
    let kind = match c.kind.as_str() {
        "line" => "line",
        "pie" => "pie",
        _ => "bar",
    };
    if kind == "pie" {
        return chart_pie_svg(c, &cats, &series[0].1);
    }
    let w = 480.0f64;
    let h = 260.0f64;
    let has_title = !c.title.trim().is_empty();
    let has_xt = !c.x_title.trim().is_empty();
    let has_yt = !c.y_title.trim().is_empty();
    let mt = if has_title { 28.0 } else { 12.0 };
    let mb = 28.0 + if has_xt { 14.0 } else { 0.0 } + if c.show_legend { 18.0 } else { 0.0 };
    let ml = 42.0 + if has_yt { 14.0 } else { 0.0 };
    let mr = 12.0;
    let pw = w - ml - mr;
    let ph = h - mt - mb;
    let max_v = series.iter().flat_map(|(_, v)| v.iter().filter_map(|x| *x)).fold(0.0f64, f64::max).max(1e-9);
    let min_v = series.iter().flat_map(|(_, v)| v.iter().filter_map(|x| *x)).fold(0.0f64, f64::min).min(0.0);
    let span = (max_v - min_v).max(1e-9);
    let zero_y = mt + ph * (max_v / span);
    let n = cats.len().max(1);
    let group_w = pw / n as f64;
    let ns = series.len().max(1);
    let label = if kind == "line" { "Liniendiagramm" } else { "Säulendiagramm" };
    let mut svg = format!("<svg viewBox=\"0 0 {w} {h}\" width=\"100%\" height=\"100%\" preserveAspectRatio=\"xMidYMid meet\" role=\"img\" aria-label=\"{label}\">");
    if has_title {
        svg.push_str(&format!("<text x=\"{:.1}\" y=\"16\" font-size=\"12\" font-weight=\"600\" fill=\"#222\" text-anchor=\"middle\">{}</text>", w / 2.0, dom::esc(c.title.trim())));
    }
    for i in 0..=4 {
        let v = min_v + span * i as f64 / 4.0;
        let y = mt + ph - ph * (i as f64 / 4.0);
        svg.push_str(&format!(
            "<line x1=\"{ml:.1}\" y1=\"{y:.1}\" x2=\"{:.1}\" y2=\"{y:.1}\" stroke=\"#e3e3e3\" stroke-width=\"1\"/><text x=\"{:.1}\" y=\"{:.1}\" font-size=\"9\" fill=\"#666\" text-anchor=\"end\">{}</text>",
            w - mr,
            ml - 5.0,
            y + 3.0,
            strudel_core::calc::format_number(v, if span < 10.0 { NumberFormat::Decimal2 } else { NumberFormat::General })
        ));
    }
    if kind == "line" {
        for (si, (_, vals)) in series.iter().enumerate() {
            let color = CHART_PALETTE[si % CHART_PALETTE.len()];
            let mut pts: Vec<(f64, f64, f64)> = Vec::new();
            for (ci, v) in vals.iter().enumerate() {
                let Some(v) = v else { continue };
                let x = ml + group_w * (ci as f64 + 0.5);
                let y = mt + ph * (max_v - v) / span;
                pts.push((x, y, *v));
            }
            if pts.len() >= 2 {
                let poly: String = pts.iter().map(|(x, y, _)| format!("{x:.1},{y:.1}")).collect::<Vec<_>>().join(" ");
                svg.push_str(&format!("<polyline fill=\"none\" stroke=\"{color}\" stroke-width=\"2\" points=\"{poly}\"/>"));
            }
            for (x, y, v) in &pts {
                svg.push_str(&format!("<circle cx=\"{x:.1}\" cy=\"{y:.1}\" r=\"2.6\" fill=\"#fff\" stroke=\"{color}\" stroke-width=\"1.8\"><title>{}</title></circle>", strudel_core::calc::format_number(*v, NumberFormat::General)));
                if c.show_labels {
                    svg.push_str(&format!("<text x=\"{x:.1}\" y=\"{:.1}\" font-size=\"8.5\" fill=\"#333\" text-anchor=\"middle\">{}</text>", y - 6.0, strudel_core::calc::format_number(*v, NumberFormat::General)));
                }
            }
        }
    } else {
        let bar_w = (group_w * 0.7 / ns as f64).max(2.0);
        for (ci, cat) in cats.iter().enumerate() {
            let gx = ml + group_w * ci as f64 + group_w * 0.15;
            for (si, (_, vals)) in series.iter().enumerate() {
                let Some(Some(v)) = vals.get(ci) else { continue };
                let y_v = mt + ph * (max_v - v) / span;
                let y0 = y_v.min(zero_y);
                let bh = (y_v - zero_y).abs().max(1.0);
                let x = gx + bar_w * si as f64;
                let color = CHART_PALETTE[si % CHART_PALETTE.len()];
                svg.push_str(&format!(
                    "<rect x=\"{x:.1}\" y=\"{y0:.1}\" width=\"{bar_w:.1}\" height=\"{bh:.1}\" fill=\"{color}\" rx=\"1\"><title>{}: {}</title></rect>",
                    dom::esc(cat),
                    strudel_core::calc::format_number(*v, NumberFormat::General)
                ));
                if c.show_labels {
                    svg.push_str(&format!(
                        "<text x=\"{:.1}\" y=\"{:.1}\" font-size=\"8.5\" fill=\"#333\" text-anchor=\"middle\">{}</text>",
                        x + bar_w / 2.0,
                        if *v >= 0.0 { y_v - 3.0 } else { y_v + bh + 9.0 },
                        strudel_core::calc::format_number(*v, NumberFormat::General)
                    ));
                }
            }
            let every = if n > 14 { (n / 10).max(1) } else { 1 };
            if ci % every == 0 {
                svg.push_str(&format!(
                    "<text x=\"{:.1}\" y=\"{:.1}\" font-size=\"9\" fill=\"#444\" text-anchor=\"middle\">{}</text>",
                    ml + group_w * (ci as f64 + 0.5),
                    mt + ph + 13.0,
                    dom::esc(cat)
                ));
            }
        }
        if min_v < 0.0 {
            svg.push_str(&format!("<line x1=\"{ml:.1}\" y1=\"{zero_y:.1}\" x2=\"{:.1}\" y2=\"{zero_y:.1}\" stroke=\"#999\" stroke-width=\"1\"/>", w - mr));
        }
    }
    if has_xt {
        svg.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{:.1}\" font-size=\"10\" fill=\"#333\" text-anchor=\"middle\">{}</text>",
            ml + pw / 2.0,
            mt + ph + 27.0,
            dom::esc(c.x_title.trim())
        ));
    }
    if has_yt {
        let cy = mt + ph / 2.0;
        svg.push_str(&format!(
            "<text x=\"12\" y=\"{cy:.1}\" font-size=\"10\" fill=\"#333\" text-anchor=\"middle\" transform=\"rotate(-90 12 {cy:.1})\">{}</text>",
            dom::esc(c.y_title.trim())
        ));
    }
    if c.show_legend {
        let items: Vec<(String, String)> = series.iter().enumerate().map(|(i, (name, _))| (name.clone(), CHART_PALETTE[i % CHART_PALETTE.len()].to_string())).collect();
        svg.push_str(&chart_legend_svg(&items, w, h - 8.0));
    }
    svg.push_str("</svg>");
    svg
}

fn chart_data(st: &mut CalcState, c: &Chart) -> (Vec<String>, Vec<(String, Vec<Option<f64>>)>) {
    let sheet = st.wb.sheet_index();
    chart_data_on(st, sheet, c)
}

fn chart_svg(st: &mut CalcState, c: &Chart) -> String {
    let sheet = st.wb.sheet_index();
    chart_svg_on(st, sheet, c)
}

/// Ein Diagramm als verschiebbares Feld über den Zellen (im Blattinhalt, scrollt mit).
fn chart_box_html(st: &mut CalcState, c: &Chart) -> String {
    let body = chart_svg(st, c);
    let klabel = strudel_core::calc::CHART_KINDS.iter().find(|(id, _)| *id == c.kind).map(|(_, l)| *l).unwrap_or("Säulen");
    let title = if c.title.trim().is_empty() {
        format!("{} · {}", crate::i18n::tr("Diagramm"), crate::i18n::tr(klabel))
    } else {
        c.title.trim().to_string()
    };
    let selected = st.chart.as_ref().map(|s| s.id == c.id).unwrap_or(false);
    format!(
        "<div class=\"calc-chart-box{sel}\" data-chart=\"{id}\" style=\"left:{x:.1}px;top:{y:.1}px;width:{w:.1}px;height:{h:.1}px;\" title=\"Doppelklick: bearbeiten · ziehen: verschieben\"><div class=\"calc-chart-head\"><span class=\"calc-chart-ttl\">{title}</span><span class=\"calc-chart-kind\">{klabel}</span><button class=\"calc-chart-edit\" data-action=\"calc:chart-edit:{id}\" title=\"Diagramm bearbeiten\">Bearbeiten…</button><button class=\"calc-chart-del\" data-action=\"calc:chart-del:{id}\" title=\"Diagramm löschen\">×</button></div><div class=\"calc-chart-body\">{body}</div><div class=\"calc-chart-resize\" title=\"Ziehen: Größe ändern\"></div></div>",
        sel = if selected { " selected" } else { "" },
        id = c.id,
        x = c.x,
        y = c.y,
        w = c.w.max(180.0),
        h = c.h.max(130.0),
        title = dom::esc(&title),
        klabel = klabel,
        body = body,
    )
}

/// Alle Diagramme des aktiven Blatts, gezeichnet im Blattinhalt über den Zellen.
fn charts_html(st: &mut CalcState) -> String {
    let sheet = st.wb.sheet_index();
    let charts = st.wb.sheets[sheet].charts.clone();
    let mut out = String::new();
    for c in charts.iter().take(MAX_CHARTS_PER_SHEET) {
        out.push_str(&chart_box_html(st, c));
    }
    out
}

/// Bearbeitungsfenster „Diagramm bearbeiten“ (schwebt über dem Blatt, damit
/// Zellen weiter markiert werden können).
fn chart_panel_html(st: &CalcState) -> String {
    let Some(open) = &st.chart else { return String::new() };
    let Some(c) = st.wb.sheets.get(open.sheet).and_then(|s| s.charts.iter().find(|c| c.id == open.id)) else { return String::new() };
    let mut kind_opts = String::new();
    for (id, label) in strudel_core::calc::CHART_KINDS {
        kind_opts.push_str(&format!("<option value=\"{id}\"{}>{label}</option>", if c.kind == *id { " selected" } else { "" }));
    }
    let yn = |v: bool| -> String {
        if v {
            "<option value=\"1\" selected>Ja</option><option value=\"0\">Nein</option>".to_string()
        } else {
            "<option value=\"1\">Ja</option><option value=\"0\" selected>Nein</option>".to_string()
        }
    };
    let range = format!("{}:{}", address(c.r0 + 1, c.c0 + 1), address(c.r1 + 1, c.c1 + 1));
    format!(
        r##"<div class="calc-chart-panel" id="calc-chart-panel">
  <div class="calc-cp-head"><b>Diagramm bearbeiten</b><button class="calc-chart-close" data-action="calc:chart-close" title="Fenster schließen">×</button></div>
  <div class="calc-cp-row"><label for="calc-chart-kind">Diagrammart</label><select id="calc-chart-kind" class="rsel" data-field="calc-chart:kind">{kind_opts}</select></div>
  <div class="calc-cp-row"><label for="calc-chart-range">Datenbereich</label><div class="calc-cp-inline"><input id="calc-chart-range" class="calc-cp-in" data-field="calc-chart:range" value="{range}" placeholder="z. B. A1:B5" spellcheck="false" autocomplete="off"><button class="btn calc-cp-btn" data-action="calc:chart-use-sel" title="Markierte Zellen als Datenbereich übernehmen">Aktuelle Markierung</button></div></div>
  <div class="calc-cp-row"><label for="calc-chart-title">Titel</label><input id="calc-chart-title" class="calc-cp-in" data-field="calc-chart:title" value="{title}" placeholder="Diagrammtitel" spellcheck="false" autocomplete="off"></div>
  <div class="calc-cp-row"><label for="calc-chart-xtitle">X-Achse</label><input id="calc-chart-xtitle" class="calc-cp-in" data-field="calc-chart:xtitle" value="{xt}" placeholder="Beschriftung der X-Achse" spellcheck="false" autocomplete="off"></div>
  <div class="calc-cp-row"><label for="calc-chart-ytitle">Y-Achse</label><input id="calc-chart-ytitle" class="calc-cp-in" data-field="calc-chart:ytitle" value="{yt}" placeholder="Beschriftung der Y-Achse" spellcheck="false" autocomplete="off"></div>
  <div class="calc-cp-row calc-cp-two"><label>Legende <select class="rsel" data-field="calc-chart:legend">{legend}</select></label><label>Datenbeschriftungen <select class="rsel" data-field="calc-chart:labels">{labels}</select></label></div>
  <div class="calc-cp-hint">Bereich eintippen (z. B. A1:B5) oder Zellen markieren und „Aktuelle Markierung“ klicken. Doppelklick auf das Diagramm öffnet dieses Fenster; am Diagramm ziehen verschiebt es, die Ecke unten rechts ändert die Größe.</div>
  <div class="calc-cp-actions"><button class="btn" data-action="calc:chart-del" title="Diagramm vom Blatt entfernen">Löschen</button><button class="btn primary" data-action="calc:chart-close">Fertig</button></div>
</div>"##,
        kind_opts = kind_opts,
        range = dom::esc(&range),
        title = dom::esc(c.title.trim()),
        xt = dom::esc(c.x_title.trim()),
        yt = dom::esc(c.y_title.trim()),
        legend = yn(c.show_legend),
        labels = yn(c.show_labels),
    )
}

fn used_bounds(sh: &Sheet) -> Option<(u32, u32, u32, u32)> {
    let mut b: Option<(u32, u32, u32, u32)> = None;
    for ((r, c), cell) in &sh.cells {
        if *r == 0 || *c == 0 || *r > MAX_ROWS || *c > MAX_COLS {
            continue;
        }
        if cell.input.trim().is_empty() {
            continue;
        }
        b = Some(match b {
            None => (*r, *r, *c, *c),
            Some((r0, r1, c0, c1)) => (r0.min(*r), r1.max(*r), c0.min(*c), c1.max(*c)),
        });
    }
    // Numbers and dates can be formatted without input; include formatted cells too.
    for ((r, c), cell) in &sh.cells {
        if *r == 0 || *c == 0 || *r > MAX_ROWS || *c > MAX_COLS {
            continue;
        }
        if cell.format == CellFormat::default() {
            continue;
        }
        b = Some(match b {
            None => (*r, *r, *c, *c),
            Some((r0, r1, c0, c1)) => (r0.min(*r), r1.max(*r), c0.min(*c), c1.max(*c)),
        });
    }
    b
}

/// Printable pages for the print preview: every sheet with data, split into
/// A4 pages by rows and columns. Headers repeat on every page.
/// Abstand des Zeilen- bzw. Spaltenanfangs `upto` (1-basiert) vom Blattanfang in Pixeln.
fn sheet_offset(sh: &strudel_core::calc::Sheet, upto: u32, horizontal: bool) -> f64 {
    let mut sum = 0.0f64;
    let last = upto.saturating_sub(1).min(5000);
    for i in 1..=last {
        sum += if horizontal { sh.column_width(i) as f64 } else { sh.row_height(i) as f64 };
    }
    sum
}

/// Zelle (Zeile, Spalte), in der ein Punkt (Blatt-Pixel) liegt.
fn sheet_cell_at(sh: &strudel_core::calc::Sheet, y: f64, x: f64) -> (u32, u32) {
    let mut acc = 0.0f64;
    let mut r = 1u32;
    while r < 5000 {
        let h = sh.row_height(r) as f64;
        if acc + h > y {
            break;
        }
        acc += h;
        r += 1;
    }
    let mut acc = 0.0f64;
    let mut c = 1u32;
    while c < 500 {
        let w = sh.column_width(c) as f64;
        if acc + w > x {
            break;
        }
        acc += w;
        c += 1;
    }
    (r, c)
}

pub fn print_pages(st: &mut CalcState) -> String {
    const ROWS_PER_PAGE: u32 = 38;
    const MAX_PAGE_W: f64 = 700.0;
    let sheets: Vec<(String, Option<(u32, u32, u32, u32)>)> = st
        .wb
        .sheets
        .iter()
        .map(|sh| {
            if sh.hidden {
                return (sh.name.clone(), None);
            }
            // Gedruckt wird der genutzte Bereich; Formen erweitern ihn, damit sie
            // auch unterhalb oder rechts der Daten auf einer Seite erscheinen.
            let mut b = used_bounds(sh);
            if !sh.shapes.is_empty() {
                let (mut r0, mut r1, mut c0, mut c1) = b.unwrap_or((1, 1, 1, 1));
                for s in &sh.shapes {
                    let (sr, sc) = sheet_cell_at(sh, s.y as f64 + s.h.max(8.0) as f64, s.x as f64 + s.w.max(8.0) as f64);
                    let (tr, tc) = sheet_cell_at(sh, s.y as f64, s.x as f64);
                    r0 = r0.min(tr);
                    c0 = c0.min(tc);
                    r1 = r1.max(sr);
                    c1 = c1.max(sc);
                }
                b = Some((r0, r1, c0, c1));
            }
            if !sh.charts.is_empty() {
                let (mut r0, mut r1, mut c0, mut c1) = b.unwrap_or((1, 1, 1, 1));
                for c in &sh.charts {
                    let cw = c.w.max(180.0) as f64;
                    let ch = c.h.max(130.0) as f64;
                    let (sr, sc) = sheet_cell_at(sh, c.y as f64 + ch, c.x as f64 + cw);
                    let (tr, tc) = sheet_cell_at(sh, c.y as f64, c.x as f64);
                    r0 = r0.min(tr);
                    c0 = c0.min(tc);
                    r1 = r1.max(sr);
                    c1 = c1.max(sc);
                }
                b = Some((r0, r1, c0, c1));
            }
            (sh.name.clone(), b)
        })
        .collect();
    let with_data: Vec<usize> = sheets.iter().enumerate().filter(|(_, (_, b))| b.is_some()).map(|(i, _)| i).collect();
    let targets: Vec<usize> = if with_data.is_empty() {
        st.wb.sheets.iter().position(|s| !s.hidden).into_iter().collect()
    } else {
        with_data
    };
    // Build page descriptors first so every page can show "Seite x von y".
    let mut pages: Vec<(usize, u32, u32, u32, u32)> = Vec::new();
    for &si in &targets {
        let (r0, r1, c0, c1) = match sheets[si].1 {
            Some(b) => b,
            None => (1, 10, 1, 6),
        };
        let sh = &st.wb.sheets[si];
        // Column chunks by printed width.
        let mut c_chunks: Vec<(u32, u32)> = Vec::new();
        let mut start = c0;
        let mut width = 0.0f64;
        for c in c0..=c1 {
            let w = (sh.column_width(c) as f64 * 0.78).clamp(56.0, 150.0);
            if width + w > MAX_PAGE_W && c > start {
                c_chunks.push((start, c - 1));
                start = c;
                width = 0.0;
            }
            width += w;
        }
        c_chunks.push((start, c1));
        let mut r = r0;
        while r <= r1 {
            let re = (r + ROWS_PER_PAGE - 1).min(r1);
            for &(cs, ce) in &c_chunks {
                pages.push((si, r, re, cs, ce));
            }
            r = re + 1;
        }
    }
    let total = pages.len().max(1);
    // Diagramme einmal je Blatt als SVG vorbereiten (das aktive Blatt kann ein anderes sein).
    let n_sheets = st.wb.sheets.len();
    let chart_svgs: Vec<Vec<(u32, String)>> = (0..n_sheets)
        .map(|si| {
            let charts = st.wb.sheets[si].charts.clone();
            charts.iter().take(MAX_CHARTS_PER_SHEET).map(|c| (c.id, chart_svg_on(st, si, c))).collect()
        })
        .collect();
    let CalcState { wb, engine, .. } = st;
    let title = dom::esc(&wb.name);
    let mut html = String::new();
    for (pi, &(si, r0, r1, c0, c1)) in pages.iter().enumerate() {
        let sh = &wb.sheets[si];
        let mut cols_html = String::new();
        for c in c0..=c1 {
            cols_html.push_str(&format!("<col style=\"width:{:.0}px\">", (sh.column_width(c) as f64 * 0.78).clamp(56.0, 150.0)));
        }
        html.push_str(&format!(
            "<div class=\"pr-page pr-portrait pr-calc\"><div class=\"pr-head\"><span class=\"pr-doc\">{title}</span><span>{sheet}</span></div><table class=\"pr-table\"><colgroup><col style=\"width:30px\">{cols_html}</colgroup><thead><tr><th class=\"pr-rn\"></th>",
            sheet = dom::esc(&sh.name)
        ));
        for c in c0..=c1 {
            html.push_str(&format!("<th>{}</th>", column_name(c)));
        }
        html.push_str("</tr></thead><tbody>");
        // Verbundene Zellen: rowspan/colspan innerhalb der Druckseite, bedeckte Zellen auslassen.
        let mut covered: std::collections::HashSet<(u32, u32)> = std::collections::HashSet::new();
        for r in r0..=r1 {
            html.push_str(&format!("<tr><th class=\"pr-rn\">{r}</th>"));
            for c in c0..=c1 {
                if covered.contains(&(r, c)) {
                    continue;
                }
                let mut span_attr = String::new();
                if let Some(m) = sh.merge_containing(r, c) {
                    if (m[0], m[1]) != (r, c) {
                        // Bereich beginnt außerhalb dieser Seite: Zelle leer lassen.
                        continue;
                    }
                    let rs = m[2].min(r1) - r + 1;
                    let cs = m[3].min(c1) - c + 1;
                    if rs > 1 {
                        span_attr.push_str(&format!(" rowspan=\"{rs}\""));
                    }
                    if cs > 1 {
                        span_attr.push_str(&format!(" colspan=\"{cs}\""));
                    }
                    for rr in r..=m[2].min(r1) {
                        for cc in c + 1..=m[3].min(c1) {
                            covered.insert((rr, cc));
                        }
                    }
                }
                let cell_fmt = sh.cells.get(&(r, c)).map(|cell| cell.format.clone()).unwrap_or_default();
                let mut text = engine.display(wb, si, r, c);
                if text.chars().count() > 60 {
                    text = text.chars().take(59).collect::<String>() + "…";
                }
                let align = match cell_fmt.align {
                    HAlign::Center => "center",
                    HAlign::Right => "right",
                    HAlign::Left => "left",
                    HAlign::General => {
                        if matches!(engine.cell_value(wb, si, r, c), Ok(Value::Number(_))) {
                            "right"
                        } else {
                            "left"
                        }
                    }
                };
                let mut style = fmt_css(&cell_fmt);
                style.push_str(&format!("text-align:{align};"));
                if cell_fmt.font_size.is_none() && cell_fmt.font.is_none() {
                    // keep print compact
                }
                html.push_str(&format!("<td{span_attr} style=\"{}\">{}</td>", style, dom::esc(&text)));
            }
            html.push_str("</tr>");
        }
        html.push_str("</tbody></table>");
        // Formen: auf jeder Druckseite, auf der sie liegen. Die Seite deckt in
        // Blattkoordinaten die Zeilen r0..=r1 und Spalten c0..=c1 ab; eine Form
        // gehört zu der Seite, auf der ihr Mittelpunkt liegt. Gezeichnet wird
        // sie relativ zum Seitenanfang, skaliert wie die Tabelle (x = 0,78, y = 0,75).
        if !sh.shapes.is_empty() || !sh.charts.is_empty() {
            let px0 = sheet_offset(sh, c0, true);
            let py0 = sheet_offset(sh, r0, false);
            let mut px1 = px0;
            for c in c0..=c1 {
                px1 += sh.column_width(c) as f64;
            }
            let mut py1 = py0;
            for r in r0..=r1 {
                py1 += sh.row_height(r) as f64;
            }
            // Die Drucktabelle streckt ihre Spalten auf die Inhaltsbreite (794 - 88 = 706 px),
            // und jede Zeile ist 22 px hoch. Formen und Diagramme werden mit denselben
            // Faktoren umgerechnet, damit sie auf den richtigen Zellen liegen.
            let mut col_w_sum = 30.0f64;
            for c in c0..=c1 {
                col_w_sum += (sh.column_width(c) as f64 * 0.78).clamp(56.0, 150.0);
            }
            let col_scale = 706.0 / col_w_sum;
            let row_scale = 22.0 / strudel_core::calc::DEFAULT_ROW_HEIGHT as f64;
            let table_left = 44.0f64;
            let row1_top = 95.0f64;
            let mut shapes_html = String::new();
            for s in &sh.shapes {
                // Eine Form erscheint auf jeder Seite, die sie berührt
                // (nicht nur auf der Seite ihres Mittelpunkts).
                let sx0 = s.x as f64;
                let sy0 = s.y as f64;
                let sx1 = sx0 + s.w.max(8.0) as f64;
                let sy1 = sy0 + s.h.max(8.0) as f64;
                if sx1 <= px0 || sx0 >= px1 || sy1 <= py0 || sy0 >= py1 {
                    continue;
                }
                let left = table_left + (30.0 + (s.x as f64 - px0) * 0.78) * col_scale;
                let top = row1_top + (s.y as f64 - py0) * row_scale;
                let w = (s.w.max(8.0) as f64) * 0.78 * col_scale;
                let h = (s.h.max(8.0) as f64) * row_scale;
                let scaled = Shape { id: s.id, kind: s.kind.clone(), x: 0.0, y: 0.0, w: w as f32, h: h as f32, fill: s.fill.clone(), line: s.line.clone() };
                shapes_html.push_str(&format!(
                    "<div class=\"pr-shape\" style=\"left:{left:.1}px;top:{top:.1}px;width:{w:.1}px;height:{h:.1}px\">{}</div>",
                    shape_inner_html(&scaled)
                ));
            }
            if !shapes_html.is_empty() {
                html.push_str("<div class=\"pr-shapes\">");
                html.push_str(&shapes_html);
                html.push_str("</div>");
            }
        }
        // Diagramme: wie Formen auf der Seite, auf der sie liegen, relativ zum
        // Seitenanfang skaliert (x = 0,78, y = 0,75).
        if !sh.charts.is_empty() {
            let px0 = sheet_offset(sh, c0, true);
            let py0 = sheet_offset(sh, r0, false);
            let mut px1 = px0;
            for c in c0..=c1 {
                px1 += sh.column_width(c) as f64;
            }
            let mut py1 = py0;
            for r in r0..=r1 {
                py1 += sh.row_height(r) as f64;
            }
            let mut col_w_sum = 30.0f64;
            for c in c0..=c1 {
                col_w_sum += (sh.column_width(c) as f64 * 0.78).clamp(56.0, 150.0);
            }
            let col_scale = 706.0 / col_w_sum;
            let row_scale = 22.0 / strudel_core::calc::DEFAULT_ROW_HEIGHT as f64;
            let table_left = 44.0f64;
            let row1_top = 95.0f64;
            let mut charts_html = String::new();
            for c in &sh.charts {
                let cw = c.w.max(180.0) as f64;
                let ch = c.h.max(130.0) as f64;
                let sx0 = c.x as f64;
                let sy0 = c.y as f64;
                let sx1 = sx0 + cw;
                let sy1 = sy0 + ch;
                if sx1 <= px0 || sx0 >= px1 || sy1 <= py0 || sy0 >= py1 {
                    continue;
                }
                let Some(svg) = chart_svgs.get(si).and_then(|v| v.iter().find(|(id, _)| *id == c.id)).map(|(_, s)| s) else {
                    continue;
                };
                let left = table_left + (30.0 + (sx0 - px0) * 0.78) * col_scale;
                let top = row1_top + (sy0 - py0) * row_scale;
                let w = cw * 0.78 * col_scale;
                let h = ch * row_scale;
                charts_html.push_str(&format!(
                    "<div class=\"pr-shape pr-chart\" style=\"left:{left:.1}px;top:{top:.1}px;width:{w:.1}px;height:{h:.1}px;\">{svg}</div>"
                ));
            }
            if !charts_html.is_empty() {
                html.push_str("<div class=\"pr-shapes\">");
                html.push_str(&charts_html);
                html.push_str("</div>");
            }
        }
        let page_lbl = dom::esc(&crate::i18n::tr(&format!("Seite {} von {}", pi + 1, total)));
        html.push_str(&format!("<div class=\"pr-foot\"><span>{sheet}</span><span>{page_lbl}</span></div></div>", sheet = dom::esc(&sh.name)));
    }
    html
}

// ---------------------------------------------------------------------------
// Pivot-Tabelle: Dialog, Auswertung in neuem Blatt „Pivot“, Aktualisieren
// ---------------------------------------------------------------------------

/// Liest „A1:C7“ (oder „A1“) als Bereich; Blatt-Präfix vor „!“ wird ignoriert.
fn pivot_parse_range(text: &str) -> Option<(u32, u32, u32, u32)> {
    let t = text.trim().trim_start_matches('=');
    let t = t.rsplit('!').next().unwrap_or(t);
    let parts: Vec<&str> = t.split(':').collect();
    match parts.len() {
        1 => {
            let (r, c) = parse_address(parts[0].trim())?;
            Some((r, c, r, c))
        }
        2 => {
            let (r0, c0) = parse_address(parts[0].trim())?;
            let (r1, c1) = parse_address(parts[1].trim())?;
            Some((r0.min(r1), c0.min(c1), r0.max(r1), c1.max(c1)))
        }
        _ => None,
    }
}

/// Sucht den zusammenhängenden belegten Block um eine Zelle (für die Vorauswahl).
fn pivot_auto_block(st: &CalcState, r: u32, c: u32) -> (u32, u32, u32, u32) {
    let sh = &st.wb.sheets[st.wb.sheet_index()];
    let filled = |rr: u32, cc: u32| rr >= 1 && cc >= 1 && rr <= MAX_ROWS && cc <= MAX_COLS && !sh.input(rr, cc).trim().is_empty();
    if !filled(r, c) {
        return (r, r, c, c);
    }
    let mut top = r;
    while top > 1 && filled(top - 1, c) {
        top -= 1;
    }
    let mut left = c;
    while left > 1 && filled(top, left - 1) {
        left -= 1;
    }
    let mut right = left;
    while right < MAX_COLS && filled(top, right + 1) {
        right += 1;
    }
    let mut bottom = top;
    while bottom < MAX_ROWS && filled(bottom + 1, left) {
        bottom += 1;
    }
    (top, left, bottom, right)
}

/// Aktualisiert die Feldnamen aus der Kopfzeile und gibt den Bereich zurück.
fn pivot_range_sync(st: &mut CalcState) -> Option<(u32, u32, u32, u32)> {
    let sheet = st.wb.sheet_index();
    let rect = pivot_parse_range(&st.pivot_range)?;
    let (r0, c0, r1, c1) = rect;
    st.engine.invalidate();
    let hs = pivot_headers(&mut st.engine, &st.wb, sheet, r0, c0, r1, c1);
    st.pivot_fields = hs;
    Some(rect)
}

/// Setzt die Felder neu (keep = true: gültige Auswahl behalten).
fn pivot_set_defaults(st: &mut CalcState, keep: bool) {
    let hs = st.pivot_fields.clone();
    let has = |n: &str| hs.iter().any(|h| h == n);
    if !keep || st.pivot_row.is_empty() || !has(&st.pivot_row) {
        st.pivot_row = hs.first().cloned().unwrap_or_default();
    }
    let default_col = if hs.len() >= 3 { hs[1].clone() } else { String::new() };
    if !keep || (!st.pivot_col.is_empty() && !has(&st.pivot_col)) {
        st.pivot_col = default_col;
    }
    if !keep || st.pivot_val.is_empty() || !has(&st.pivot_val) || (st.pivot_val == st.pivot_col && hs.len() >= 2) {
        st.pivot_val = if hs.len() >= 2 { hs[hs.len() - 1].clone() } else { hs.first().cloned().unwrap_or_default() };
    }
    if st.pivot_val == st.pivot_col && !st.pivot_col.is_empty() {
        st.pivot_col.clear();
    }
    if !PIVOT_AGGS.iter().any(|(id, _)| *id == st.pivot_agg) {
        st.pivot_agg = "sum".to_string();
    }
}

fn pivot_refresh_fields(app: &mut App, keep: bool) {
    let _ = pivot_range_sync(&mut app.calc);
    pivot_set_defaults(&mut app.calc, keep);
}

fn pivot_field_options(fields: &[String], selected: &str, empty_label: Option<&str>) -> String {
    let mut out = String::new();
    if let Some(lbl) = empty_label {
        out.push_str(&format!("<option value=\"\"{}>{}</option>", if selected.is_empty() { " selected" } else { "" }, lbl));
    }
    for f in fields {
        out.push_str(&format!("<option value=\"{}\"{}>{}</option>", dom::esc(f), if f == selected { " selected" } else { "" }, dom::esc(f)));
    }
    out
}

/// Öffnet den Dialog „Pivot-Tabelle“ (Register „Daten“).
pub fn pivot_open_dialog(app: &mut App) {
    if app.calc.editing.is_some() {
        on_editor_blur(app);
    }
    app.calc.cf_open = false;
    app.calc.tc_open = false;
    app.calc.pivot_open = true;
    // Auf einem Pivot-Blatt: auf die Quelle wechseln und deren Bereich vorschlagen.
    let active = app.calc.wb.sheet_index();
    if let Some(p) = app.calc.wb.sheets[active].pivot.clone() {
        if let Some(si) = app.calc.wb.sheets.iter().position(|s| s.name == p.source_sheet) {
            app.calc.wb.active = si;
            app.calc.anchor = (p.r0.max(1), p.c0.max(1));
            app.calc.sel = (p.r1.max(p.r0).min(MAX_ROWS), p.c1.max(p.c0).min(MAX_COLS));
            app.calc.chart = None;
        }
    }
    let (r0, r1, c0, c1) = range_sorted(&app.calc);
    let (tr0, tc0, tr1, tc1) = if r0 == r1 && c0 == c1 { pivot_auto_block(&app.calc, r0, c0) } else { (r0, c0, r1, c1) };
    app.calc.pivot_range = if tr0 == tr1 && tc0 == tc1 {
        address(tr0, tc0)
    } else {
        format!("{}:{}", address(tr0, tc0), address(tr1, tc1))
    };
    app.calc.pivot_agg = "sum".to_string();
    pivot_refresh_fields(app, false);
    render_pivot_ui(app);
}

fn pivot_dialog_html(app: &App) -> String {
    let st = &app.calc;
    let sheet = st.wb.sheets[st.wb.sheet_index()].name.clone();
    let fields = &st.pivot_fields;
    let has = fields.len() >= 2 && pivot_parse_range(&st.pivot_range).is_some();
    let dis = if has { "" } else { " disabled" };
    let row_opts = pivot_field_options(fields, &st.pivot_row, None);
    let col_opts = pivot_field_options(fields, &st.pivot_col, Some("(kein Spaltenfeld)"));
    let val_opts = pivot_field_options(fields, &st.pivot_val, None);
    let agg_opts: String = PIVOT_AGGS
        .iter()
        .map(|(id, label)| format!("<option value=\"{}\"{}>{}</option>", id, if *id == st.pivot_agg { " selected" } else { "" }, label))
        .collect();
    let head = if has {
        format!("Kopfzeile erkannt: <b>{}</b>", dom::esc(&fields.join(" · ")))
    } else {
        "Bitte einen gültigen Bereich mit Kopfzeile und mindestens einer Datenzeile eingeben (z. B. A1:C7).".to_string()
    };
    format!(
        r##"<div class="modal-backdrop">
  <div id="pv-dialog" class="modal pv-dialog" data-action="modal:noop" role="dialog" aria-label="Pivot-Tabelle">
    <h3>Pivot-Tabelle</h3>
    <p class="cf-sub" data-i18n="off">{sub}</p>
    <div class="pv-grid">
      <label for="pv-range">Quelldaten (Bereich)</label>
      <input id="pv-range" class="pv-input" type="text" data-field="calc-pivot:range" value="{range}" placeholder="z. B. A1:C7" spellcheck="false" autocomplete="off">
      <label for="pv-row">Zeilen (Beschriftung)</label>
      <select id="pv-row" class="modal-select" data-field="calc-pivot:row"{dis}>{row_opts}</select>
      <label for="pv-col">Spalten (optional)</label>
      <select id="pv-col" class="modal-select" data-field="calc-pivot:col"{dis}>{col_opts}</select>
      <label for="pv-val">Werte</label>
      <select id="pv-val" class="modal-select" data-field="calc-pivot:val"{dis}>{val_opts}</select>
      <label for="pv-agg">Rechenart</label>
      <select id="pv-agg" class="modal-select" data-field="calc-pivot:agg"{dis}>{agg_opts}</select>
    </div>
    <p class="pv-head">{head}</p>
    <div class="cf-actions"><button class="btn primary keep-focus" data-action="calc:pivot:ok">Pivot-Tabelle erstellen</button><button class="btn keep-focus" data-action="calc:pivot:cancel">Abbrechen</button></div>
  </div>
</div>"##,
        sub = dom::esc(&strudel_core::i18n::format_template(
            crate::i18n::current(),
            "Blatt „{}“. Die erste Zeile des Bereichs ist die Kopfzeile, die Felder darunter werden ausgewertet. Das Ergebnis kommt als Werte auf ein eigenes Blatt „Pivot“.",
            &[&sheet],
        )),
        range = dom::esc(&st.pivot_range),
        dis = dis,
        row_opts = row_opts,
        col_opts = col_opts,
        val_opts = val_opts,
        agg_opts = agg_opts,
        head = head,
    )
}

/// Zeichnet den Dialog „Pivot-Tabelle“ in `#modal-root` (leert ihn, wenn zu).
pub fn render_pivot_ui(app: &App) {
    if app.calc.pivot_open {
        dom::set_html("modal-root", &pivot_dialog_html(app));
    } else if !app.calc.cf_open && !app.calc.tc_open {
        dom::set_html("modal-root", "");
    }
}

fn pivot_action(app: &mut App, sub: &str) {
    match sub {
        "ok" => pivot_apply(app),
        "cancel" | "close" => {
            app.calc.pivot_open = false;
            render_pivot_ui(app);
        }
        _ => {}
    }
}

fn pivot_find_or_create_sheet(wb: &mut Workbook, src_idx: usize) -> (usize, bool) {
    let base = crate::i18n::tr("Pivot");
    let is_default = |name: &str| {
        name == base
            || Lang::ALL.iter().any(|&l| {
                let b = strudel_core::i18n::translate(l, "Pivot");
                name == b
                    || name
                        .strip_prefix(&format!("{b} "))
                        .map(|r| !r.is_empty() && r.chars().all(|c| c.is_ascii_digit()))
                        .unwrap_or(false)
            })
    };
    if let Some(i) = wb
        .sheets
        .iter()
        .enumerate()
        .position(|(i, s)| i != src_idx && is_default(&s.name) && (s.pivot.is_some() || s.cells.is_empty()))
    {
        return (i, true);
    }
    let mut name = base.clone();
    let mut n = 2;
    while wb.sheets.iter().any(|s| s.name == name) {
        name = crate::i18n::tr(&format!("Pivot {n}"));
        n += 1;
    }
    wb.sheets.push(Sheet::new(&name));
    (wb.sheets.len() - 1, false)
}

/// Zahl mit Einzahl/Mehrzahl für Hinweistexte (z. B. „1 Datensatz“, „5 Datensätze“).
fn pivot_count(n: usize, one: &str, many: &str) -> String {
    if n == 1 {
        format!("1 {one}")
    } else {
        format!("{n} {many}")
    }
}

fn pivot_apply(app: &mut App) {
    let Some((r0, c0, r1, c1)) = pivot_parse_range(&app.calc.pivot_range) else {
        dom::toast("Ungültiger Bereich. Beispiel: A1:C7");
        return;
    };
    if r1 <= r0 || c1 < c0 {
        dom::toast("Der Bereich braucht eine Kopfzeile und mindestens eine Datenzeile.");
        return;
    }
    if app.calc.pivot_row.trim().is_empty() || app.calc.pivot_val.trim().is_empty() {
        dom::toast("Bitte ein Zeilenfeld und ein Wertefeld wählen.");
        return;
    }
    let src_idx = app.calc.wb.sheet_index();
    let src_name = app.calc.wb.sheets[src_idx].name.clone();
    let spec = PivotSpec {
        source_sheet: src_name,
        r0,
        c0,
        r1,
        c1,
        row_field: app.calc.pivot_row.clone(),
        col_field: app.calc.pivot_col.clone(),
        val_field: app.calc.pivot_val.clone(),
        agg: if app.calc.pivot_agg.is_empty() { "sum".to_string() } else { app.calc.pivot_agg.clone() },
    };
    app.calc.engine.invalidate();
    let res = match pivot_compute(&mut app.calc.engine, &app.calc.wb, &spec.source_sheet, &spec) {
        Ok(r) => r,
        Err(e) => {
            dom::toast(&e);
            return;
        }
    };
    let (pi, _existed) = pivot_find_or_create_sheet(&mut app.calc.wb, src_idx);
    let before = app.calc.wb.sheets[pi].cells.clone();
    pivot_write_sheet(&mut app.calc.wb.sheets[pi], &res);
    app.calc.wb.sheets[pi].pivot = Some(spec);
    let after = app.calc.wb.sheets[pi].cells.clone();
    let st = &mut app.calc;
    if before != after {
        st.undo.push(CalcChange::Bulk { sheet: pi, before, after });
        st.redo.clear();
        trim_history(st);
    }
    st.wb.active = pi;
    st.sel = (1, 1);
    st.anchor = (1, 1);
    st.chart = None;
    st.editing = None;
    st.engine.invalidate();
    st.pivot_open = false;
    st.saved_label = "Ungespeicherte Änderung".into();
    autosave(app);
    let total = res.grand_total.map(|v| format!("{v}")).unwrap_or_default();
    let n_rows = res.rows.len();
    let n_cols = res.cols.len();
    render(app);
    // `render` zeichnet nur die Calc-Ansicht, nicht `#modal-root`.
    render_pivot_ui(app);
    dom::toast(&format!(
        "Pivot-Tabelle erstellt: {} × {}, {}, Gesamt {} ({}). Blatt „{}“.",
        pivot_count(n_rows, "Zeile", "Zeilen"),
        pivot_count(n_cols, "Spalte", "Spalten"),
        pivot_count(res.record_count, "Datensatz", "Datensätze"),
        total, pivot_agg_label(&res.agg), app.calc.wb.sheets[pi].name
    ));
}

/// „Aktualisieren“: Pivot-Auswertung aus den aktuellen Quelldaten neu berechnen.
fn pivot_refresh(app: &mut App) {
    if app.calc.editing.is_some() {
        on_editor_blur(app);
    }
    let active = app.calc.wb.sheet_index();
    let pi = if app.calc.wb.sheets[active].pivot.is_some() {
        active
    } else {
        match app.calc.wb.sheets.iter().position(|s| s.pivot.is_some()) {
            Some(i) => i,
            None => {
                dom::toast("Kein Pivot-Blatt vorhanden. Bitte zuerst über „Daten → Pivot-Tabelle“ eine Auswertung erstellen.");
                return;
            }
        }
    };
    let Some(spec) = app.calc.wb.sheets[pi].pivot.clone() else { return; };
    app.calc.engine.invalidate();
    let res = match pivot_compute(&mut app.calc.engine, &app.calc.wb, &spec.source_sheet, &spec) {
        Ok(r) => r,
        Err(e) => {
            dom::toast(&format!("Aktualisieren nicht möglich: {e}"));
            return;
        }
    };
    let before = app.calc.wb.sheets[pi].cells.clone();
    pivot_write_sheet(&mut app.calc.wb.sheets[pi], &res);
    app.calc.wb.sheets[pi].pivot_stale = false;
    let after = app.calc.wb.sheets[pi].cells.clone();
    let changed = before != after;
    let st = &mut app.calc;
    if changed {
        st.undo.push(CalcChange::Bulk { sheet: pi, before, after });
        st.redo.clear();
        trim_history(st);
    }
    st.wb.active = pi;
    st.sel = (1, 1);
    st.anchor = (1, 1);
    st.chart = None;
    st.editing = None;
    st.engine.invalidate();
    if changed {
        st.saved_label = "Ungespeicherte Änderung".into();
    }
    autosave(app);
    render(app);
    let total = res.grand_total.map(|v| format!("{v}")).unwrap_or_default();
    if changed {
        dom::toast(&format!(
            "Pivot-Tabelle aktualisiert: {} aus Blatt „{}“, Gesamt {} ({}).",
            pivot_count(res.record_count, "Datensatz", "Datensätze"),
            spec.source_sheet, total, pivot_agg_label(&res.agg)
        ));
    } else {
        dom::toast("Pivot-Tabelle ist bereits aktuell – keine Änderung an den Werten.");
    }
}

/// „Zurück zur Quelle“: zum Quellblatt der Pivot-Auswertung wechseln.
fn pivot_source(app: &mut App) {
    let active = app.calc.wb.sheet_index();
    let spec = app.calc.wb.sheets[active].pivot.clone().or_else(|| app.calc.wb.sheets.iter().find_map(|s| s.pivot.clone()));
    let Some(spec) = spec else {
        dom::toast("Kein Pivot-Blatt mit Quelle vorhanden.");
        return;
    };
    let Some(si) = app.calc.wb.sheets.iter().position(|s| s.name == spec.source_sheet) else {
        dom::toast(&format!("Quellblatt „{}“ wurde nicht gefunden.", spec.source_sheet));
        return;
    };
    let st = &mut app.calc;
    st.wb.active = si;
    st.anchor = (spec.r0.max(1).min(MAX_ROWS), spec.c0.max(1).min(MAX_COLS));
    st.sel = (spec.r1.max(1).min(MAX_ROWS), spec.c1.max(1).min(MAX_COLS));
    st.chart = None;
    st.editing = None;
    st.engine.invalidate();
    st.vis = (0, 0, 0, 0);
    render(app);
    dom::toast(&format!("Zum Quellblatt „{}“ gewechselt (Bereich markiert).", spec.source_sheet));
}
