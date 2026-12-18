//! Deterministic, local spreadsheet data model and first formula engine.
use serde::{Deserialize, Serialize};
use std::{cell::{Cell as FlagCell, RefCell}, collections::{BTreeMap, BTreeSet, HashMap, HashSet}, path::Path};

pub const WORKBOOK_FORMAT_VERSION: u32 = 1;
pub const MAX_WORKBOOK_BYTES: usize = 64 * 1024 * 1024;
pub const MAX_WORKSHEETS: usize = 256;
pub const MAX_CELLS_PER_WORKSHEET: usize = 250_000;
pub const MAX_TOTAL_POPULATED_CELLS: usize = 500_000;
pub const MAX_SHEET_METADATA_ENTRIES: usize = 100_000;
pub const MAX_CELL_TEXT_BYTES: usize = 1 * 1024 * 1024;
pub const MAX_TOTAL_CELL_TEXT_BYTES: usize = 16 * 1024 * 1024;
pub const MAX_SHEET_NAME_BYTES: usize = 255;
pub const MAX_TOTAL_SHEET_METADATA_ENTRIES: usize = 250_000;
pub const MAX_WORKBOOK_NAME_BYTES: usize = 4_096;
pub const MAX_PERSISTED_VALIDATION_RULES: usize = 10_000;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "value", rename_all = "snake_case")]
pub enum CellInput {
    Blank,
    Number(f64),
    Text(String),
    Formula(String),
}

impl Default for CellInput {
    fn default() -> Self { Self::Blank }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum NumberFormat { #[default] General, Integer, Decimal2, Percent, Currency }

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct CellFormat {
    #[serde(default)] pub bold: bool,
    #[serde(default)] pub italic: bool,
    #[serde(default)] pub underline: bool,
    #[serde(default)] pub text_color: Option<String>,
    #[serde(default)] pub fill_color: Option<String>,
    #[serde(default)] pub number_format: NumberFormat,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Cell {
    pub input: CellInput,
    #[serde(default)] pub format: CellFormat,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct CellCoord {
    pub row: u32,
    pub column: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Worksheet {
    pub name: String,
    #[serde(default, with = "cell_map")] cells: BTreeMap<CellCoord, Cell>,
    #[serde(default)] row_heights: BTreeMap<u32, f32>,
    #[serde(default)] column_widths: BTreeMap<u32, f32>,
    #[serde(default)] hidden_rows: BTreeSet<u32>,
    #[serde(default)] hidden_columns: BTreeSet<u32>,
    #[serde(default)] validation_rules: BTreeMap<String, crate::validation::ValidationRule>,
    #[serde(skip)] formula_cache: RefCell<HashMap<CellCoord, f64>>,
    #[serde(skip)] dependencies: RefCell<HashMap<CellCoord, Vec<CellCoord>>>,
    #[serde(skip)] dependants: RefCell<HashMap<CellCoord, HashSet<CellCoord>>>,
    #[serde(skip, default = "default_graph_complete")] graph_complete: FlagCell<bool>,
    #[serde(skip)] dependency_edge_count: FlagCell<usize>,
}

impl Clone for Worksheet {
    fn clone(&self) -> Self {
        // Calculation results are disposable and must not be copied into undo snapshots.
        let mut cloned = Self {
            name: self.name.clone(),
            cells: self.cells.clone(),
            row_heights: self.row_heights.clone(),
            column_widths: self.column_widths.clone(),
            hidden_rows: self.hidden_rows.clone(),
            hidden_columns: self.hidden_columns.clone(),
            validation_rules: self.validation_rules.clone(),
            formula_cache: RefCell::new(HashMap::new()),
            dependencies: RefCell::new(HashMap::new()),
            dependants: RefCell::new(HashMap::new()),
            graph_complete: FlagCell::new(true),
            dependency_edge_count: FlagCell::new(0),
        };
        cloned.rebuild_dependency_graph();
        cloned
    }
}

impl PartialEq for Worksheet {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
            && self.cells == other.cells
            && self.row_heights == other.row_heights
            && self.column_widths == other.column_widths
            && self.hidden_rows == other.hidden_rows
            && self.hidden_columns == other.hidden_columns
            && self.validation_rules == other.validation_rules
    }
}

fn validate_cell_input(input: &CellInput) -> Result<(), FormulaError> {
    match input {
        CellInput::Number(value) if !value.is_finite() => Err(FormulaError::InvalidNumber),
        CellInput::Formula(formula) if formula.len() > 8_192 => Err(FormulaError::InvalidFormula),
        CellInput::Text(value) if value.len() > MAX_CELL_TEXT_BYTES => Err(FormulaError::ResourceLimit),
        _ => Ok(()),
    }
}

fn cell_input_text_bytes(input: &CellInput) -> usize {
    match input {
        CellInput::Text(value) | CellInput::Formula(value) => value.len(),
        CellInput::Blank | CellInput::Number(_) => 0,
    }
}

impl Worksheet {
    /// Estimates retained heap bytes for populated cells and sheet metadata.
    /// This is accounting for owned model data, not allocator/RSS measurement.
    pub fn estimated_heap_bytes(&self) -> usize {
        let mut bytes = std::mem::size_of::<Self>()
            .saturating_add(self.name.capacity())
            .saturating_add(self.cells.len().saturating_mul(std::mem::size_of::<(CellCoord, Cell)>() + 3 * std::mem::size_of::<usize>()))
            .saturating_add(self.row_heights.len().saturating_mul(std::mem::size_of::<(u32, f32)>() + 3 * std::mem::size_of::<usize>()))
            .saturating_add(self.column_widths.len().saturating_mul(std::mem::size_of::<(u32, f32)>() + 3 * std::mem::size_of::<usize>()))
            .saturating_add((self.hidden_rows.len() + self.hidden_columns.len()).saturating_mul(4 + 3 * std::mem::size_of::<usize>()))
            .saturating_add(self.validation_rules.len().saturating_mul(std::mem::size_of::<(String, crate::validation::ValidationRule)>() + 3 * std::mem::size_of::<usize>()));
        for (address, rule) in &self.validation_rules {
            bytes = bytes.saturating_add(address.capacity());
            if let crate::validation::ValidationRule::List { values, .. } = rule {
                bytes = bytes.saturating_add(values.iter().map(String::capacity).sum::<usize>());
            }
            if let crate::validation::ValidationRule::Text { pattern, .. } = rule {
                bytes = bytes.saturating_add(pattern.capacity());
            }
        }
        bytes = bytes.saturating_add(self.formula_cache.borrow().len().saturating_mul(std::mem::size_of::<(CellCoord, f64)>() + 3 * std::mem::size_of::<usize>()));
        let dependency_edges = self.dependencies.borrow().values().map(Vec::len).sum::<usize>();
        let reverse_edges = self.dependants.borrow().values().map(HashSet::len).sum::<usize>();
        bytes = bytes
            .saturating_add(self.dependencies.borrow().len().saturating_mul(std::mem::size_of::<(CellCoord, Vec<CellCoord>)>() + 3 * std::mem::size_of::<usize>()))
            .saturating_add(dependency_edges.saturating_mul(std::mem::size_of::<CellCoord>()))
            .saturating_add(self.dependants.borrow().len().saturating_mul(std::mem::size_of::<(CellCoord, HashSet<CellCoord>)>() + 3 * std::mem::size_of::<usize>()))
            .saturating_add(reverse_edges.saturating_mul(std::mem::size_of::<CellCoord>() + 3 * std::mem::size_of::<usize>()));
        for cell in self.cells.values() {
            bytes = bytes.saturating_add(match &cell.input {
                CellInput::Text(value) | CellInput::Formula(value) => value.capacity(),
                CellInput::Blank | CellInput::Number(_) => 0,
            });
            bytes = bytes.saturating_add(cell.format.text_color.as_ref().map_or(0, String::capacity));
            bytes = bytes.saturating_add(cell.format.fill_color.as_ref().map_or(0, String::capacity));
        }
        bytes
    }

    pub fn populated_cell_addresses(&self) -> impl Iterator<Item = String> + '_ {
        self.cells.keys().map(|coordinate| format!("{}{}", column_label(coordinate.column), coordinate.row))
    }

    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into(), cells: BTreeMap::new(), row_heights: BTreeMap::new(), column_widths: BTreeMap::new(), hidden_rows: BTreeSet::new(), hidden_columns: BTreeSet::new(), validation_rules: BTreeMap::new(), formula_cache: RefCell::new(HashMap::new()), dependencies: RefCell::new(HashMap::new()), dependants: RefCell::new(HashMap::new()), graph_complete: FlagCell::new(true), dependency_edge_count: FlagCell::new(0) }
    }

    pub fn set(&mut self, address: &str, input: CellInput) -> Result<(), FormulaError> {
        self.set_many(std::iter::once((address, input))).map(|_| ())
    }

    /// Applies a bounded batch atomically with respect to validation and performs
    /// one transitive cache invalidation for all changed cells. This is the path
    /// used by paste/import so thousands of cells do not repeatedly walk the
    /// same dependant graph.
    pub fn set_many<I, A>(&mut self, values: I) -> Result<usize, FormulaError>
    where
        I: IntoIterator<Item = (A, CellInput)>,
        A: AsRef<str>,
    {
        let mut prepared = BTreeMap::<CellCoord, CellInput>::new();
        for (address, input) in values {
            let coordinate = parse_cell_coord(address.as_ref())?;
            validate_cell_input(&input)?;
            prepared.insert(coordinate, input);
        }

        // Enforce persisted validation at the model boundary so paste, imports,
        // undo/redo and data tools cannot bypass the UI's preflight checks.
        for (coordinate, input) in &prepared {
            let key = format!("{}{}", column_label(coordinate.column), coordinate.row);
            if let Some(rule) = self.validation_rules.get(&key) {
                let value = match input {
                    CellInput::Blank => String::new(),
                    CellInput::Number(number) => number.to_string(),
                    CellInput::Text(text) | CellInput::Formula(text) => text.clone(),
                };
                if !rule.evaluate(&value).accepted {
                    return Err(FormulaError::ValidationRejected);
                }
            }
        }

        let mut new_cells = 0usize;
        let mut removed_cells = 0usize;
        for (coordinate, input) in &prepared {
            match self.cells.get(coordinate) {
                Some(existing) if &existing.input != input
                    && input == &CellInput::Blank
                    && existing.format == CellFormat::default() => {
                    removed_cells = removed_cells.saturating_add(1);
                }
                None if input != &CellInput::Blank => {
                    new_cells = new_cells.saturating_add(1);
                }
                _ => {}
            }
        }
        if self.cells.len().saturating_sub(removed_cells).saturating_add(new_cells)
            > MAX_CELLS_PER_WORKSHEET {
            return Err(FormulaError::ResourceLimit);
        }

        let mut changed = Vec::with_capacity(prepared.len());
        for (coordinate, input) in prepared {
            if self.cells.get(&coordinate).is_some_and(|cell| cell.input == input)
                || (!self.cells.contains_key(&coordinate) && input == CellInput::Blank)
            {
                continue;
            }
            let format = self.cells.get(&coordinate)
                .map(|cell| cell.format.clone()).unwrap_or_default();
            if input == CellInput::Blank && format == CellFormat::default() {
                self.cells.remove(&coordinate);
            } else {
                self.cells.insert(coordinate, Cell { input, format });
            }
            changed.push(coordinate);
        }

        if changed.is_empty() { return Ok(0); }
        for coordinate in &changed {
            self.update_formula_dependencies(*coordinate);
        }
        self.invalidate_dependants_many(&changed);
        Ok(changed.len())
    }

    pub fn input(&self, address: &str) -> Result<CellInput, FormulaError> {
        let key = parse_cell_coord(address)?;
        Ok(self.cells.get(&key).map(|cell| cell.input.clone()).unwrap_or(CellInput::Blank))
    }

    pub fn value(&self, address: &str) -> Result<CellValue, FormulaError> {
        let key = parse_cell_coord(address)?;
        self.evaluate_cell(key, &mut HashSet::new())
    }

    /// Evaluates a formula through the bounded tokenized AST. This explicit entry
    /// point allows migration and differential tests without silently changing the
    /// legacy evaluator's behavior for existing workbooks.
    pub fn value_compiled(&self, address: &str) -> Result<CellValue, FormulaError> {
        let key = parse_cell_coord(address)?;
        let Some(cell) = self.cells.get(&key) else { return Ok(CellValue::Number(0.0)); };
        match &cell.input {
            CellInput::Formula(source) => {
                let expression = crate::formula_ast::FormulaExpr::parse(source)
                    .map_err(map_ast_error)?;
                let mut resolver = AstWorksheetResolver { worksheet: self, visiting: HashSet::new() };
                expression.evaluate(&mut resolver).map(CellValue::Number).map_err(map_ast_error)
            }
            _ => self.evaluate_cell(key, &mut HashSet::new()),
        }
    }

    pub fn cells(&self) -> &BTreeMap<CellCoord, Cell> { &self.cells }

    /// Returns the persisted validation rule attached to a cell.
    pub fn validation_rule(&self, address: &str) -> Result<Option<&crate::validation::ValidationRule>, FormulaError> {
        let coordinate = parse_cell_coord(address)?;
        let key = format!("{}{}", column_label(coordinate.column), coordinate.row);
        Ok(self.validation_rules.get(&key))
    }

    /// Stores a validated cell rule in the worksheet model so it survives save/reopen.
    pub fn set_validation_rule(&mut self, address: &str, rule: crate::validation::ValidationRule) -> Result<(), FormulaError> {
        let coordinate = parse_cell_coord(address)?;
        rule.validate_definition().map_err(|_| FormulaError::InvalidValidationRule)?;
        let key = format!("{}{}", column_label(coordinate.column), coordinate.row);
        if !self.validation_rules.contains_key(&key)
            && self.validation_rules.len() >= MAX_PERSISTED_VALIDATION_RULES {
            return Err(FormulaError::ResourceLimit);
        }
        self.validation_rules.insert(key, rule);
        Ok(())
    }

    pub fn remove_validation_rule(&mut self, address: &str) -> Result<bool, FormulaError> {
        let coordinate = parse_cell_coord(address)?;
        let key = format!("{}{}", column_label(coordinate.column), coordinate.row);
        Ok(self.validation_rules.remove(&key).is_some())
    }

    pub fn validation_rule_count(&self) -> usize { self.validation_rules.len() }
    pub fn format(&self, address: &str) -> Result<CellFormat, FormulaError> {
        let key = parse_cell_coord(address)?;
        Ok(self.cells.get(&key).map(|cell| cell.format.clone()).unwrap_or_default())
    }
    pub fn set_format(&mut self, address: &str, format: CellFormat) -> Result<(), FormulaError> {
        let key = parse_cell_coord(address)?;
        for color in [&format.text_color, &format.fill_color].into_iter().flatten() {
            if color.len()!=7 || !color.starts_with('#') || !color[1..].bytes().all(|byte|byte.is_ascii_hexdigit()) {
                return Err(FormulaError::InvalidFormat);
            }
        }
        if !self.cells.contains_key(&key) && format != CellFormat::default()
            && self.cells.len() >= MAX_CELLS_PER_WORKSHEET {
            return Err(FormulaError::ResourceLimit);
        }
        if format == CellFormat::default() {
            let remove_blank = self.cells.get(&key).is_some_and(|cell| cell.input == CellInput::Blank);
            if remove_blank { self.cells.remove(&key); }
            else if let Some(cell) = self.cells.get_mut(&key) { cell.format = format; }
        } else {
            self.cells.entry(key).or_insert_with(|| Cell { input: CellInput::Blank, format: CellFormat::default() }).format = format;
        }
        Ok(())
    }
    fn metadata_entries(&self) -> usize {
        self.row_heights.len().saturating_add(self.column_widths.len())
            .saturating_add(self.hidden_rows.len()).saturating_add(self.hidden_columns.len())
    }
    pub fn set_row_height(&mut self, row: u32, points: f32) -> Result<(), FormulaError> {
        if row == 0 || row > 1_000_000 || !points.is_finite() || !(8.0..=240.0).contains(&points) { return Err(FormulaError::InvalidDimension); }
        if !self.row_heights.contains_key(&row) && self.metadata_entries() >= MAX_SHEET_METADATA_ENTRIES { return Err(FormulaError::ResourceLimit); }
        self.row_heights.insert(row, points); Ok(())
    }
    pub fn row_height(&self, row: u32) -> Option<f32> { self.row_heights.get(&row).copied() }
    pub fn set_column_width(&mut self, column: u32, points: f32) -> Result<(), FormulaError> {
        if column == 0 || column > 16_384 || !points.is_finite() || !(24.0..=600.0).contains(&points) { return Err(FormulaError::InvalidDimension); }
        if !self.column_widths.contains_key(&column) && self.metadata_entries() >= MAX_SHEET_METADATA_ENTRIES { return Err(FormulaError::ResourceLimit); }
        self.column_widths.insert(column, points); Ok(())
    }
    pub fn column_width(&self, column: u32) -> Option<f32> { self.column_widths.get(&column).copied() }
    pub fn set_row_hidden(&mut self, row: u32, hidden: bool) -> Result<(), FormulaError> {
        if row == 0 || row > 1_000_000 { return Err(FormulaError::InvalidReference); }
        if hidden && !self.hidden_rows.contains(&row) && self.metadata_entries() >= MAX_SHEET_METADATA_ENTRIES { return Err(FormulaError::ResourceLimit); }
        if hidden { self.hidden_rows.insert(row); } else { self.hidden_rows.remove(&row); } Ok(())
    }
    pub fn is_row_hidden(&self, row: u32) -> bool { self.hidden_rows.contains(&row) }
    pub fn set_column_hidden(&mut self, column: u32, hidden: bool) -> Result<(), FormulaError> {
        if column == 0 || column > 16_384 { return Err(FormulaError::InvalidReference); }
        if hidden && !self.hidden_columns.contains(&column) && self.metadata_entries() >= MAX_SHEET_METADATA_ENTRIES { return Err(FormulaError::ResourceLimit); }
        if hidden { self.hidden_columns.insert(column); } else { self.hidden_columns.remove(&column); } Ok(())
    }
    pub fn is_column_hidden(&self, column: u32) -> bool { self.hidden_columns.contains(&column) }
    pub fn clear_range(&mut self, start: &str, end: &str, clear_format: bool) -> Result<usize, FormulaError> {
        let (r1,c1)=split_address(&normalize_address(start)?)?; let (r2,c2)=split_address(&normalize_address(end)?)?;
        let (rmin,rmax)=(r1.min(r2),r1.max(r2)); let (cmin,cmax)=(c1.min(c2),c1.max(c2));
        if (rmax-rmin+1).saturating_mul(cmax-cmin+1)>10_000 { return Err(FormulaError::InvalidRange); }
        let mut changed=0;
        for row in rmin..=rmax { for col in cmin..=cmax {
            let coordinate = CellCoord { row, column: col };
            if clear_format { changed+=usize::from(self.cells.remove(&coordinate).is_some()); }
            else if let Some(cell)=self.cells.get_mut(&coordinate) { if cell.input!=CellInput::Blank { cell.input=CellInput::Blank; changed+=1; } }
        }}
        if changed > 0 {
            self.formula_cache.get_mut().clear();
            self.rebuild_dependency_graph();
        }
        Ok(changed)
    }
    pub fn sort_range(&mut self, start: &str, end: &str, key_column: u32, ascending: bool) -> Result<(), FormulaError> {
        #[derive(Clone)]
        enum SortKey { Number(f64), Text(String), Blank }
        let (r1,c1)=split_address(&normalize_address(start)?)?;
        let (r2,c2)=split_address(&normalize_address(end)?)?;
        let (first_row,last_row)=(r1.min(r2),r1.max(r2));
        let (first_col,last_col)=(c1.min(c2),c1.max(c2));
        if key_column<first_col || key_column>last_col || (last_row-first_row+1).saturating_mul(last_col-first_col+1)>10_000 { return Err(FormulaError::InvalidRange); }
        let mut rows=Vec::with_capacity((last_row-first_row+1) as usize);
        for row in first_row..=last_row {
            let address=CellCoord { row, column: key_column };
            let formula_address = format!("{}{}", column_label(key_column), row);
            let key=match self.cells.get(&address).map(|cell| cell.input.clone()).unwrap_or(CellInput::Blank) {
                CellInput::Blank=>SortKey::Blank,
                CellInput::Number(value)=>SortKey::Number(value),
                CellInput::Text(value)=>SortKey::Text(value.to_lowercase()),
                CellInput::Formula(_)=>match self.value(&formula_address)? {
                    CellValue::Number(value)=>SortKey::Number(value),
                    CellValue::Text(value)=>SortKey::Text(value.to_lowercase()),
                },
            };
            let cells=(first_col..=last_col).map(|column|self.cells.get(&CellCoord { row, column }).cloned()).collect::<Vec<_>>();
            rows.push((cells,key,row));
        }
        rows.sort_by(|(_,a,_),(_,b,_)| {
            use std::cmp::Ordering;
            let order=match (a,b) {
                (SortKey::Blank,SortKey::Blank)=>Ordering::Equal,
                (SortKey::Blank,_)=>Ordering::Greater,
                (_,SortKey::Blank)=>Ordering::Less,
                (SortKey::Number(x),SortKey::Number(y))=>x.total_cmp(y),
                (SortKey::Text(x),SortKey::Text(y))=>x.cmp(y),
                (SortKey::Number(_),SortKey::Text(_))=>Ordering::Less,
                (SortKey::Text(_),SortKey::Number(_))=>Ordering::Greater,
            };
            if ascending || matches!((a,b),(SortKey::Blank,_)|(_,SortKey::Blank)) { order } else { order.reverse() }
        });
        let mut reordered=Vec::with_capacity(rows.len());
        for (row_offset,(mut cells,_,old_row)) in rows.into_iter().enumerate() {
            let new_row=first_row+row_offset as u32;
            let delta=new_row as i64-old_row as i64;
            for cell in cells.iter_mut().flatten() {
                if let CellInput::Formula(formula)=&cell.input {
                    let shifted=shift_formula_rows(formula,delta)?;
                    cell.input=CellInput::Formula(shifted);
                }
            }
            reordered.push((new_row,cells));
        }
        for row in first_row..=last_row { for column in first_col..=last_col {
            self.cells.remove(&CellCoord { row, column });
        }}
        for (row,cells) in reordered {
            for (column_offset,cell) in cells.into_iter().enumerate() {
                if let Some(cell)=cell {
                    self.cells.insert(CellCoord { row, column: first_col + column_offset as u32 },cell);
                }
            }
        }
        self.formula_cache.get_mut().clear();
        self.rebuild_dependency_graph();
        Ok(())
    }


    fn update_formula_dependencies(&self, formula_cell: CellCoord) {
        if !self.graph_complete.get() {
            self.formula_cache.borrow_mut().clear();
            return;
        }
        let next = match self.cells.get(&formula_cell).map(|cell| &cell.input) {
            Some(CellInput::Formula(formula)) => match formula_dependencies(formula) {
                Ok(dependencies) => dependencies,
                Err(()) => {
                    self.graph_complete.set(false);
                    self.dependencies.borrow_mut().clear();
                    self.dependants.borrow_mut().clear();
                    self.dependency_edge_count.set(0);
                    self.formula_cache.borrow_mut().clear();
                    return;
                }
            },
            _ => Vec::new(),
        };
        let old = self.dependencies.borrow_mut().remove(&formula_cell).unwrap_or_default();
        let old_edge_count = old.len();
        {
            let mut dependants = self.dependants.borrow_mut();
            for dependency in old {
                let remove_entry = if let Some(users) = dependants.get_mut(&dependency) {
                    users.remove(&formula_cell);
                    users.is_empty()
                } else {
                    false
                };
                if remove_entry { dependants.remove(&dependency); }
            }
            let edge_count = self.dependency_edge_count.get().saturating_sub(old_edge_count);
            if edge_count.saturating_add(next.len()) > 250_000 {
                self.graph_complete.set(false);
                self.dependencies.borrow_mut().clear();
                dependants.clear();
                self.dependency_edge_count.set(0);
                self.formula_cache.borrow_mut().clear();
                return;
            }
            if !next.is_empty() {
                for dependency in &next {
                    dependants.entry(*dependency).or_default().insert(formula_cell);
                }
                self.dependencies.borrow_mut().insert(formula_cell, next.clone());
            }
            self.dependency_edge_count.set(edge_count.saturating_add(next.len()));
        }
    }

    fn invalidate_dependants(&self, changed: CellCoord) {
        self.invalidate_dependants_many(std::slice::from_ref(&changed));
    }

    fn invalidate_dependants_many(&self, changed: &[CellCoord]) {
        if !self.graph_complete.get() {
            self.formula_cache.borrow_mut().clear();
            return;
        }
        let mut pending = changed.to_vec();
        let mut invalidated = HashSet::with_capacity(changed.len().saturating_mul(2));
        while let Some(coordinate) = pending.pop() {
            if !invalidated.insert(coordinate) { continue; }
            if let Some(users) = self.dependants.borrow().get(&coordinate) {
                pending.extend(users.iter().copied());
            }
        }
        let mut cache = self.formula_cache.borrow_mut();
        for coordinate in invalidated { cache.remove(&coordinate); }
    }

    fn rebuild_dependency_graph(&mut self) {
        self.dependencies.get_mut().clear();
        self.dependants.get_mut().clear();
        self.dependency_edge_count.set(0);
        self.graph_complete.set(true);
        let formulas: Vec<(CellCoord, String)> = self.cells.iter().filter_map(|(coordinate, cell)| {
            if let CellInput::Formula(formula) = &cell.input { Some((*coordinate, formula.clone())) } else { None }
        }).collect();
        let mut edges = 0usize;
        for (formula_cell, formula) in formulas {
            let Ok(dependencies) = formula_dependencies(&formula) else {
                self.graph_complete.set(false);
                break;
            };
            edges = edges.saturating_add(dependencies.len());
            if edges > 250_000 {
                self.graph_complete.set(false);
                break;
            }
            if !dependencies.is_empty() {
                for dependency in &dependencies {
                    self.dependants.get_mut().entry(*dependency).or_default().insert(formula_cell);
                }
                self.dependencies.get_mut().insert(formula_cell, dependencies);
            }
        }
        if !self.graph_complete.get() {
            self.dependencies.get_mut().clear();
            self.dependants.get_mut().clear();
            self.dependency_edge_count.set(0);
        } else {
            self.dependency_edge_count.set(edges);
        }
    }

    fn evaluate_cell(&self, key: CellCoord, visiting: &mut HashSet<CellCoord>) -> Result<CellValue, FormulaError> {
        let Some(cell) = self.cells.get(&key) else { return Ok(CellValue::Number(0.0)); };
        if let Some(value) = self.formula_cache.borrow().get(&key) {
            return Ok(CellValue::Number(*value));
        }
        match &cell.input {
            CellInput::Blank => Ok(CellValue::Number(0.0)),
            CellInput::Number(value) => Ok(CellValue::Number(*value)),
            CellInput::Text(value) => Ok(CellValue::Text(value.clone())),
            CellInput::Formula(formula) => {
                if visiting.len() >= 512 { return Err(FormulaError::CalculationLimit); }
                if !visiting.insert(key) { return Err(FormulaError::CircularReference); }
                let result = Parser::new(formula, self, visiting).parse();
                visiting.remove(&key);
                let value = result?;
                // Cache numeric formula results only: this keeps every entry fixed-size.
                // Any cell input change invalidates the cache, preventing stale results.
                let mut cache = self.formula_cache.borrow_mut();
                if cache.len() >= 4_096 { cache.clear(); }
                cache.insert(key, value);
                Ok(CellValue::Number(value))
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum TableStyle {
    #[default]
    Plain,
    BandedRows,
    BandedColumns,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TableDefinition {
    pub name: String,
    pub sheet_index: usize,
    pub first_row: u32,
    pub last_row: u32,
    pub first_column: u32,
    pub last_column: u32,
    pub has_header: bool,
    #[serde(default)]
    pub style: TableStyle,
    #[serde(default)]
    pub sort_column: usize,
    #[serde(default)]
    pub sort_descending: bool,
    #[serde(default)]
    pub filter_column: usize,
    #[serde(default)]
    pub filter_text: String,
}

impl TableDefinition {
    pub fn validate(&self, sheet_count: usize) -> Result<(), String> {
        let normalized = self.name.trim();
        if normalized.is_empty() || normalized.len() > 255
            || !normalized.chars().next().is_some_and(|c| c.is_alphabetic() || c == '_')
            || normalized.chars().any(|c| !(c.is_alphanumeric() || c == '_'))
            || normalized.parse::<f64>().is_ok()
        {
            return Err("table name must start with a letter or underscore and contain only letters, numbers or underscores".into());
        }
        if self.filter_text.len() > 4096 || self.sort_column >= self.last_column.saturating_sub(self.first_column) as usize + 1 || self.filter_column >= self.last_column.saturating_sub(self.first_column) as usize + 1 {
            return Err("saved table view settings exceed supported limits".into());
        }
        if self.sheet_index >= sheet_count
            || self.first_row == 0 || self.first_column == 0
            || self.last_row < self.first_row || self.last_column < self.first_column
            || self.last_row > 1_000_000 || self.last_column > 16_384
        {
            return Err("table worksheet or range is outside supported bounds".into());
        }
        let rows = u64::from(self.last_row - self.first_row + 1);
        let columns = u64::from(self.last_column - self.first_column + 1);
        if rows > 100_000 || columns > 256 || rows.saturating_mul(columns) > 2_000_000 {
            return Err("table range exceeds the supported resource limit".into());
        }
        Ok(())
    }

    pub fn contains(&self, sheet_index: usize, row: u32, column: u32) -> bool {
        self.sheet_index == sheet_index
            && (self.first_row..=self.last_row).contains(&row)
            && (self.first_column..=self.last_column).contains(&column)
    }
}

pub const MAX_TABLE_DEFINITIONS: usize = 10_000;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Workbook {
    pub format_version: u32,
    pub name: String,
    pub sheets: Vec<Worksheet>,
    pub active_sheet: usize,
    #[serde(default)] pub protection: crate::workbook_protection::ProtectionManager,
    #[serde(default)] pub tables: Vec<TableDefinition>,
    #[serde(default)] pub conditional_formats: crate::conditional_formatting::ConditionalFormatSet,
}

impl Default for Workbook {
    fn default() -> Self {
        Self {
            format_version: WORKBOOK_FORMAT_VERSION,
            name: "Untitled workbook".to_owned(),
            sheets: vec![Worksheet::new("Sheet1")],
            active_sheet: 0,
            protection: crate::workbook_protection::ProtectionManager::default(),
            tables: Vec::new(),
            conditional_formats: crate::conditional_formatting::ConditionalFormatSet::default(),
        }
    }
}

impl Workbook {
    /// Estimates retained heap bytes across workbook and worksheet models.
    pub fn estimated_heap_bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            .saturating_add(self.name.capacity())
            .saturating_add(self.sheets.capacity().saturating_mul(std::mem::size_of::<Worksheet>()))
            .saturating_add(self.sheets.iter().map(Worksheet::estimated_heap_bytes).sum::<usize>())
            .saturating_add(self.protection.estimated_heap_bytes())
            .saturating_add(self.tables.capacity().saturating_mul(std::mem::size_of::<TableDefinition>()))
            .saturating_add(self.tables.iter().map(|table| table.name.capacity()).sum::<usize>())
            .saturating_add(self.conditional_formats.rules.capacity().saturating_mul(std::mem::size_of::<crate::conditional_formatting::ConditionalRule>()))
            .saturating_add(self.conditional_formats.rules.iter().map(|rule| {
                rule.style.text_color.as_ref().map_or(0, String::capacity)
                    .saturating_add(rule.style.fill_color.as_ref().map_or(0, String::capacity))
                    .saturating_add(match &rule.condition {
                crate::conditional_formatting::ConditionalCondition::Text { pattern, .. } => pattern.capacity(),
                _ => 0,
            })
            }).sum::<usize>())
    }


    pub fn conditional_format_rules(&self) -> &[crate::conditional_formatting::ConditionalRule] {
        &self.conditional_formats.rules
    }

    pub fn add_conditional_format_rule(
        &mut self,
        rule: crate::conditional_formatting::ConditionalRule,
    ) -> Result<u64, crate::conditional_formatting::ConditionalError> {
        if rule.sheet_index >= self.sheets.len() {
            return Err(crate::conditional_formatting::ConditionalError::InvalidRange);
        }
        self.conditional_formats.add(rule)
    }

    pub fn remove_conditional_format_rule(&mut self, id: u64) -> bool {
        self.conditional_formats.remove(id)
    }

    pub fn set_conditional_format_enabled(&mut self, id: u64, enabled: bool) -> Result<(), crate::conditional_formatting::ConditionalError> {
        self.conditional_formats.set_enabled(id, enabled)
    }

    pub fn table_definitions(&self) -> &[TableDefinition] { &self.tables }

    pub fn add_table_definition(&mut self, definition: TableDefinition) -> Result<usize, String> {
        definition.validate(self.sheets.len())?;
        if self.tables.len() >= MAX_TABLE_DEFINITIONS {
            return Err("workbook has reached the saved-table limit".into());
        }
        if self.tables.iter().any(|table| table.name.eq_ignore_ascii_case(&definition.name)) {
            return Err("a saved table with this name already exists".into());
        }
        if self.tables.iter().any(|table| {
            table.sheet_index == definition.sheet_index
                && table.first_row <= definition.last_row && definition.first_row <= table.last_row
                && table.first_column <= definition.last_column && definition.first_column <= table.last_column
        }) {
            return Err("saved table ranges on the same worksheet may not overlap".into());
        }
        self.tables.push(definition);
        self.tables.sort_by(|left, right| left.name.to_ascii_lowercase().cmp(&right.name.to_ascii_lowercase()));
        Ok(self.tables.len() - 1)
    }

    pub fn update_table_view_settings(
        &mut self,
        name: &str,
        sort_column: usize,
        sort_descending: bool,
        filter_column: usize,
        filter_text: String,
    ) -> Result<bool, String> {
        if filter_text.len() > 4096 || sort_column > 255 || filter_column > 255 {
            return Err("table view settings exceed supported limits".into());
        }
        let table = self.tables.iter_mut()
            .find(|table| table.name.eq_ignore_ascii_case(name.trim()))
            .ok_or_else(|| "saved table was not found".to_owned())?;
        let column_count = table.last_column.saturating_sub(table.first_column) as usize + 1;
        if sort_column >= column_count || filter_column >= column_count {
            return Err("sort and filter columns must exist inside the saved table".into());
        }
        let changed = table.sort_column != sort_column
            || table.sort_descending != sort_descending
            || table.filter_column != filter_column
            || table.filter_text != filter_text;
        if changed {
            table.sort_column = sort_column;
            table.sort_descending = sort_descending;
            table.filter_column = filter_column;
            table.filter_text = filter_text;
        }
        Ok(changed)
    }

    pub fn remove_table_definition(&mut self, name: &str) -> bool {
        let before = self.tables.len();
        self.tables.retain(|table| !table.name.eq_ignore_ascii_case(name.trim()));
        before != self.tables.len()
    }

    pub fn table_definition(&self, name: &str) -> Option<&TableDefinition> {
        self.tables.iter().find(|table| table.name.eq_ignore_ascii_case(name.trim()))
    }

    pub fn add_sheet(&mut self, name: impl Into<String>) -> Result<usize, FormulaError> {
        let name = name.into();
        if name.trim().is_empty() || name.len() > MAX_SHEET_NAME_BYTES || self.sheets.iter().any(|sheet| sheet.name.eq_ignore_ascii_case(&name)) {
            return Err(FormulaError::InvalidSheetName);
        }
        if self.sheets.len() >= MAX_WORKSHEETS { return Err(FormulaError::ResourceLimit); }
        self.sheets.push(Worksheet::new(name));
        Ok(self.sheets.len() - 1)
    }

    pub fn replace_sheet(&mut self, index: usize, sheet: Worksheet) -> Result<(), FormulaError> {
        if index >= self.sheets.len() { return Err(FormulaError::SheetNotFound); }
        if sheet.name.trim().is_empty() || sheet.name.len() > MAX_SHEET_NAME_BYTES
            || self.sheets.iter().enumerate()
                .any(|(sheet_index, existing)| sheet_index != index && existing.name.eq_ignore_ascii_case(&sheet.name)) {
            return Err(FormulaError::InvalidSheetName);
        }
        if sheet.cells.len() > MAX_CELLS_PER_WORKSHEET || sheet.metadata_entries() > MAX_SHEET_METADATA_ENTRIES {
            return Err(FormulaError::ResourceLimit);
        }
        let other_cells = self.sheets.iter().enumerate()
            .filter(|(sheet_index, _)| *sheet_index != index)
            .map(|(_, item)| item.cells.len()).sum::<usize>();
        if other_cells.saturating_add(sheet.cells.len()) > MAX_TOTAL_POPULATED_CELLS {
            return Err(FormulaError::ResourceLimit);
        }
        let other_metadata = self.sheets.iter().enumerate()
            .filter(|(sheet_index, _)| *sheet_index != index)
            .map(|(_, item)| item.metadata_entries()).sum::<usize>();
        if other_metadata.saturating_add(sheet.metadata_entries()) > MAX_TOTAL_SHEET_METADATA_ENTRIES {
            return Err(FormulaError::ResourceLimit);
        }
        let other_text = self.sheets.iter().enumerate()
            .filter(|(sheet_index, _)| *sheet_index != index)
            .flat_map(|(_, item)| item.cells.values())
            .map(|cell| cell_input_text_bytes(&cell.input)).sum::<usize>();
        let replacement_text = sheet.cells.values()
            .map(|cell| cell_input_text_bytes(&cell.input)).sum::<usize>();
        if other_text.saturating_add(replacement_text) > MAX_TOTAL_CELL_TEXT_BYTES
            || sheet.cells.values().any(|cell| {
                matches!(&cell.input, CellInput::Text(value) if value.len() > MAX_CELL_TEXT_BYTES)
            }) {
            return Err(FormulaError::ResourceLimit);
        }
        self.sheets[index] = sheet;
        Ok(())
    }

    pub fn rename_sheet(&mut self, index: usize, name: impl Into<String>) -> Result<(), FormulaError> {
        let name = name.into();
        if name.trim().is_empty() || name.len() > MAX_SHEET_NAME_BYTES || self.sheets.iter().enumerate()
            .any(|(other, sheet)| other != index && sheet.name.eq_ignore_ascii_case(&name)) {
            return Err(FormulaError::InvalidSheetName);
        }
        let sheet = self.sheets.get_mut(index).ok_or(FormulaError::SheetNotFound)?;
        sheet.name = name;
        Ok(())
    }

    pub fn remove_sheet(&mut self, index: usize) -> Result<(), FormulaError> {
        if index >= self.sheets.len() { return Err(FormulaError::SheetNotFound); }
        if self.sheets.len() <= 1 { return Err(FormulaError::CannotRemoveLastSheet); }
        self.sheets.remove(index);
        self.tables.retain(|table| table.sheet_index != index);
        for table in &mut self.tables { if table.sheet_index > index { table.sheet_index -= 1; } }
        if self.active_sheet == index {
            self.active_sheet = index.min(self.sheets.len() - 1);
        } else if self.active_sheet > index {
            self.active_sheet -= 1;
        }
        Ok(())
    }

    pub fn active_sheet(&self) -> &Worksheet { &self.sheets[self.active_sheet] }
    pub fn active_sheet_mut(&mut self) -> &mut Worksheet { &mut self.sheets[self.active_sheet] }

    fn total_metadata_entries(&self) -> usize {
        self.sheets.iter().map(Worksheet::metadata_entries).sum()
    }

    pub fn set_row_height(&mut self, sheet_index: usize, row: u32, points: f32) -> Result<(), FormulaError> {
        let sheet = self.sheets.get(sheet_index).ok_or(FormulaError::SheetNotFound)?;
        if !sheet.row_heights.contains_key(&row) && self.total_metadata_entries() >= MAX_TOTAL_SHEET_METADATA_ENTRIES {
            return Err(FormulaError::ResourceLimit);
        }
        self.sheets[sheet_index].set_row_height(row, points)
    }

    pub fn set_column_width(&mut self, sheet_index: usize, column: u32, points: f32) -> Result<(), FormulaError> {
        let sheet = self.sheets.get(sheet_index).ok_or(FormulaError::SheetNotFound)?;
        if !sheet.column_widths.contains_key(&column) && self.total_metadata_entries() >= MAX_TOTAL_SHEET_METADATA_ENTRIES {
            return Err(FormulaError::ResourceLimit);
        }
        self.sheets[sheet_index].set_column_width(column, points)
    }

    pub fn set_row_hidden(&mut self, sheet_index: usize, row: u32, hidden: bool) -> Result<(), FormulaError> {
        let sheet = self.sheets.get(sheet_index).ok_or(FormulaError::SheetNotFound)?;
        if hidden && !sheet.hidden_rows.contains(&row) && self.total_metadata_entries() >= MAX_TOTAL_SHEET_METADATA_ENTRIES {
            return Err(FormulaError::ResourceLimit);
        }
        self.sheets[sheet_index].set_row_hidden(row, hidden)
    }

    pub fn set_column_hidden(&mut self, sheet_index: usize, column: u32, hidden: bool) -> Result<(), FormulaError> {
        let sheet = self.sheets.get(sheet_index).ok_or(FormulaError::SheetNotFound)?;
        if hidden && !sheet.hidden_columns.contains(&column) && self.total_metadata_entries() >= MAX_TOTAL_SHEET_METADATA_ENTRIES {
            return Err(FormulaError::ResourceLimit);
        }
        self.sheets[sheet_index].set_column_hidden(column, hidden)
    }

    /// Applies a single cell mutation while enforcing the workbook-wide sparse
    /// cell ceiling, not just the active worksheet's local ceiling.
    pub fn set_cell(&mut self, sheet_index: usize, address: &str, input: CellInput) -> Result<(), FormulaError> {
        self.set_many(sheet_index, std::iter::once((address.to_owned(), input))).map(|_| ())
    }

    pub fn set_format(&mut self, sheet_index: usize, address: &str, format: CellFormat) -> Result<(), FormulaError> {
        let coordinate = parse_cell_coord(address)?;
        let sheet = self.sheets.get(sheet_index).ok_or(FormulaError::SheetNotFound)?;
        let creates_cell = !sheet.cells.contains_key(&coordinate) && format != CellFormat::default();
        let current_total = self.sheets.iter().map(|item| item.cells.len()).sum::<usize>();
        if creates_cell && current_total >= MAX_TOTAL_POPULATED_CELLS {
            return Err(FormulaError::ResourceLimit);
        }
        self.sheets[sheet_index].set_format(address, format)
    }

    /// Validates and applies a batch against the workbook-wide populated-cell
    /// budget. The worksheet still performs its own atomic validation and
    /// targeted formula-dependant invalidation.
    fn expanded_table_definitions(
        &self,
        sheet_index: usize,
        writes: &BTreeMap<CellCoord, CellInput>,
    ) -> Vec<TableDefinition> {
        let mut updated = self.tables.clone();
        for (coordinate, input) in writes {
            if matches!(input, CellInput::Blank) { continue; }
            for index in 0..updated.len() {
                let table = &updated[index];
                if table.sheet_index != sheet_index { continue; }
                let mut candidate = table.clone();
                if coordinate.row == candidate.last_row.saturating_add(1)
                    && (candidate.first_column..=candidate.last_column).contains(&coordinate.column)
                    && candidate.last_row < 1_000_000 {
                    candidate.last_row += 1;
                } else if coordinate.column == candidate.last_column.saturating_add(1)
                    && (candidate.first_row..=candidate.last_row).contains(&coordinate.row)
                    && candidate.last_column < 16_384 {
                    candidate.last_column += 1;
                } else {
                    continue;
                }
                if candidate.validate(self.sheets.len()).is_err() { continue; }
                let overlaps = updated.iter().enumerate().any(|(other_index, other)| {
                    other_index != index && other.sheet_index == candidate.sheet_index
                        && other.first_row <= candidate.last_row && candidate.first_row <= other.last_row
                        && other.first_column <= candidate.last_column && candidate.first_column <= other.last_column
                });
                if !overlaps { updated[index] = candidate; }
            }
        }
        updated
    }

    pub fn set_many<I, A>(&mut self, sheet_index: usize, values: I) -> Result<usize, FormulaError>
    where
        I: IntoIterator<Item = (A, CellInput)>,
        A: AsRef<str>,
    {
        let sheet = self.sheets.get(sheet_index).ok_or(FormulaError::SheetNotFound)?;
        let mut prepared = BTreeMap::<CellCoord, CellInput>::new();
        for (address, input) in values {
            let coordinate = parse_cell_coord(address.as_ref())?;
            validate_cell_input(&input)?;
            prepared.insert(coordinate, input);
        }
        let mut total_text_bytes = self.sheets.iter()
            .flat_map(|item| item.cells.values())
            .map(|cell| cell_input_text_bytes(&cell.input))
            .sum::<usize>();
        for (coordinate, input) in &prepared {
            if let Some(existing) = sheet.cells.get(coordinate) {
                total_text_bytes = total_text_bytes.saturating_sub(cell_input_text_bytes(&existing.input));
            }
            total_text_bytes = total_text_bytes.saturating_add(cell_input_text_bytes(input));
        }
        if total_text_bytes > MAX_TOTAL_CELL_TEXT_BYTES {
            return Err(FormulaError::ResourceLimit);
        }

        let mut additional = 0usize;
        let mut removed = 0usize;
        for (coordinate, input) in &prepared {
            match sheet.cells.get(coordinate) {
                Some(existing) if &existing.input != input
                    && input == &CellInput::Blank
                    && existing.format == CellFormat::default() => {
                    removed = removed.saturating_add(1);
                }
                None if input != &CellInput::Blank => {
                    additional = additional.saturating_add(1);
                }
                _ => {}
            }
        }
        let current_total = self.sheets.iter().map(|item| item.cells.len()).sum::<usize>();
        if current_total.saturating_sub(removed).saturating_add(additional) > MAX_TOTAL_POPULATED_CELLS {
            return Err(FormulaError::ResourceLimit);
        }
        let expanded_tables = self.expanded_table_definitions(sheet_index, &prepared);
        let writes = prepared.into_iter().map(|(coordinate, input)| {
            (format!("{}{}", column_label(coordinate.column), coordinate.row), input)
        });
        let changed = self.sheets[sheet_index].set_many(writes)?;
        if changed > 0 { self.tables = expanded_tables; }
        Ok(changed)
    }

    pub fn encode(&self) -> Result<Vec<u8>, serde_json::Error> {
        serde_json::to_vec_pretty(self)
    }

    pub fn save_atomic(&self, path: &Path) -> Result<(), WorkbookError> {
        if self.name.len() > MAX_WORKBOOK_NAME_BYTES { return Err(WorkbookError::InvalidData("workbook name exceeds the supported length".into())); }
        office_ui::files::DocumentFileService::write_atomic_with_limit(
            path,
            MAX_WORKBOOK_BYTES as u64,
            |writer| serde_json::to_writer_pretty(writer, self)
                .map_err(|error| std::io::Error::new(std::io::ErrorKind::Other, error)),
        )
        .map_err(|error| match error {
            office_ui::files::DocumentFileError::TooLarge { .. } => WorkbookError::TooLarge,
            other => WorkbookError::Io(other.to_string()),
        })
    }

    pub fn load(path: &Path) -> Result<Self, WorkbookError> {
        let bytes = office_ui::files::DocumentFileService::read_with_limit(path, MAX_WORKBOOK_BYTES as u64)
            .map_err(|error| match error {
                office_ui::files::DocumentFileError::TooLarge { .. } => WorkbookError::TooLarge,
                other => WorkbookError::Io(other.to_string()),
            })?;
        Self::decode(&bytes)
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, WorkbookError> {
        if bytes.len() > MAX_WORKBOOK_BYTES { return Err(WorkbookError::TooLarge); }
        let mut workbook: Self = serde_json::from_slice(bytes).map_err(|error| WorkbookError::InvalidData(error.to_string()))?;
        if workbook.format_version != WORKBOOK_FORMAT_VERSION {
            return Err(WorkbookError::UnsupportedVersion(workbook.format_version));
        }
        if workbook.name.len() > MAX_WORKBOOK_NAME_BYTES {
            return Err(WorkbookError::InvalidData("workbook name exceeds the supported length".into()));
        }
        if workbook.sheets.is_empty() || workbook.active_sheet >= workbook.sheets.len() {
            return Err(WorkbookError::InvalidData("workbook must contain a valid active worksheet".into()));
        }
        if workbook.sheets.len() > MAX_WORKSHEETS { return Err(WorkbookError::TooLarge); }
        workbook.protection.validate(workbook.sheets.len()).map_err(|error| WorkbookError::InvalidData(format!("workbook protection metadata is invalid: {error}")))?;
        workbook.conditional_formats.validate_all()
            .map_err(|error| WorkbookError::InvalidData(format!("conditional-format metadata is invalid: {error}")))?;
        if workbook.conditional_formats.rules.iter().any(|rule| rule.sheet_index >= workbook.sheets.len() || rule.range.last_row > 1_000_000 || rule.range.last_column > 16_384) {
            return Err(WorkbookError::InvalidData("conditional-format range exceeds worksheet bounds".into()));
        }
        if workbook.tables.len() > MAX_TABLE_DEFINITIONS {
            return Err(WorkbookError::TooLarge);
        }
        let mut table_names = HashSet::new();
        for table in &workbook.tables {
            table.validate(workbook.sheets.len()).map_err(WorkbookError::InvalidData)?;
            if !table_names.insert(table.name.to_ascii_lowercase()) {
                return Err(WorkbookError::InvalidData("saved table names must be unique".into()));
            }
        }
        for (index, table) in workbook.tables.iter().enumerate() {
            if workbook.tables.iter().skip(index + 1).any(|other| {
                table.sheet_index == other.sheet_index
                    && table.first_row <= other.last_row && other.first_row <= table.last_row
                    && table.first_column <= other.last_column && other.first_column <= table.last_column
            }) {
                return Err(WorkbookError::InvalidData("saved table ranges may not overlap".into()));
            }
        }
        let mut total_cells = 0usize;
        let mut total_text_bytes = 0usize;
        let mut total_metadata_entries = 0usize;
        let mut names = HashSet::new();
        if workbook.sheets.iter().any(|sheet| sheet.name.trim().is_empty() || sheet.name.len() > MAX_SHEET_NAME_BYTES || !names.insert(sheet.name.to_lowercase())) {
            return Err(WorkbookError::InvalidData("worksheet names must be non-empty and unique".into()));
        }
        for sheet in &workbook.sheets {
            total_cells = total_cells.saturating_add(sheet.cells.len());
            total_metadata_entries = total_metadata_entries.saturating_add(sheet.metadata_entries());
            if total_metadata_entries > MAX_TOTAL_SHEET_METADATA_ENTRIES
                || sheet.cells.len() > MAX_CELLS_PER_WORKSHEET
                || total_cells > MAX_TOTAL_POPULATED_CELLS
                || sheet.row_heights.len().saturating_add(sheet.column_widths.len())
                    .saturating_add(sheet.hidden_rows.len()).saturating_add(sheet.hidden_columns.len())
                    > MAX_SHEET_METADATA_ENTRIES {
                return Err(WorkbookError::TooLarge);
            }
            if sheet.row_heights.iter().any(|(r,h)| *r==0 || *r>1_000_000 || !h.is_finite() || !(8.0..=240.0).contains(h))
                || sheet.column_widths.iter().any(|(c,w)| *c==0 || *c>16_384 || !w.is_finite() || !(24.0..=600.0).contains(w))
                || sheet.hidden_rows.iter().any(|r| *r==0 || *r>1_000_000)
                || sheet.hidden_columns.iter().any(|c| *c==0 || *c>16_384) {
                return Err(WorkbookError::InvalidData("worksheet dimensions or hidden indices are invalid".into()));
            }
            if sheet.validation_rules.len() > MAX_PERSISTED_VALIDATION_RULES {
                return Err(WorkbookError::TooLarge);
            }
            for (address, rule) in &sheet.validation_rules {
                let coordinate = parse_cell_coord(address).map_err(|_| WorkbookError::InvalidData("worksheet contains an invalid cell validation address".into()))?;
                if address != &format!("{}{}", column_label(coordinate.column), coordinate.row)
                    || rule.validate_definition().is_err() {
                    return Err(WorkbookError::InvalidData("worksheet contains an invalid cell validation rule".into()));
                }
            }
            for (coordinate, cell) in &sheet.cells {
                total_text_bytes = total_text_bytes.saturating_add(cell_input_text_bytes(&cell.input));
                if total_text_bytes > MAX_TOTAL_CELL_TEXT_BYTES
                    || matches!(&cell.input, CellInput::Text(value) if value.len() > MAX_CELL_TEXT_BYTES) {
                    return Err(WorkbookError::TooLarge);
                }
                if coordinate.row == 0 || coordinate.row > 1_000_000
                    || coordinate.column == 0 || coordinate.column > 16_384 {
                    return Err(WorkbookError::InvalidData("cell coordinate is outside the supported worksheet bounds".into()));
                }
                match &cell.input {
                    CellInput::Number(value) if !value.is_finite() => {
                        return Err(WorkbookError::InvalidData("cell contains a non-finite number".into()));
                    }
                    CellInput::Formula(formula) if formula.len() > 8_192 => {
                        return Err(WorkbookError::InvalidData("formula exceeds the supported length".into()));
                    }
                    _ => {}
                }
                for color in [&cell.format.text_color, &cell.format.fill_color].into_iter().flatten() {
                    if color.len()!=7 || !color.starts_with('#') || !color[1..].bytes().all(|byte|byte.is_ascii_hexdigit()) {
                        return Err(WorkbookError::InvalidData("cell colour must use the #RRGGBB format".into()));
                    }
                }
            }
        }
        for sheet in &mut workbook.sheets {
            sheet.rebuild_dependency_graph();
        }
        Ok(workbook)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum CellValue {
    Number(f64),
    Text(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FormulaError {
    InvalidReference,
    InvalidFormula,
    DivisionByZero,
    CircularReference,
    InvalidNumber,
    InvalidSheetName,
    SheetNotFound,
    CannotRemoveLastSheet,
    Value,
    InvalidDimension,
    InvalidRange,
    InvalidFormat,
    ResourceLimit,
    CalculationLimit,
    ValidationRejected,
    InvalidValidationRule,
}

impl std::fmt::Display for FormulaError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let message = match self {
            Self::InvalidReference => "invalid cell reference",
            Self::InvalidFormula => "invalid formula",
            Self::DivisionByZero => "division by zero",
            Self::CircularReference => "circular reference",
            Self::InvalidNumber => "number must be finite",
            Self::InvalidSheetName => "worksheet name is empty or already exists",
            Self::SheetNotFound => "worksheet does not exist",
            Self::CannotRemoveLastSheet => "a workbook must contain at least one worksheet",
            Self::Value => "formula requires numeric cell values",
            Self::InvalidDimension => "row height or column width is outside the supported range",
            Self::InvalidRange => "range is invalid or exceeds 10,000 cells",
            Self::InvalidFormat => "cell colour must use the #RRGGBB format",
            Self::ResourceLimit => "worksheet has reached its populated-cell resource limit",
            Self::CalculationLimit => "formula exceeded the supported calculation depth or nesting limit",
            Self::ValidationRejected => "cell value does not satisfy its persisted validation rule",
            Self::InvalidValidationRule => "cell validation rule definition is invalid",
        };
        f.write_str(message)
    }
}
impl std::error::Error for FormulaError {}

#[derive(Debug)]
pub enum WorkbookError { InvalidData(String), UnsupportedVersion(u32), TooLarge, Io(String) }
impl std::fmt::Display for WorkbookError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self { Self::InvalidData(message) => write!(f, "invalid workbook: {message}"), Self::UnsupportedVersion(version) => write!(f, "unsupported workbook version {version}"), Self::TooLarge => write!(f, "workbook exceeds the supported resource limit"), Self::Io(message) => write!(f, "workbook I/O failed: {message}") }
    }
}
impl std::error::Error for WorkbookError {}

fn parse_cell_coord(address: &str) -> Result<CellCoord, FormulaError> {
    let bytes = address.as_bytes();
    let split = bytes.iter().position(|byte| byte.is_ascii_digit()).ok_or(FormulaError::InvalidReference)?;
    if split == 0 || split == bytes.len() || !bytes[..split].iter().all(u8::is_ascii_alphabetic) || !bytes[split..].iter().all(u8::is_ascii_digit) {
        return Err(FormulaError::InvalidReference);
    }
    let row: u32 = address[split..].parse().map_err(|_| FormulaError::InvalidReference)?;
    let column = address[..split].bytes().try_fold(0u32, |value, byte| {
        value.checked_mul(26)?.checked_add((byte.to_ascii_uppercase() - b'A' + 1) as u32)
    }).ok_or(FormulaError::InvalidReference)?;
    if row == 0 || row > 1_000_000 || column == 0 || column > 16_384 {
        return Err(FormulaError::InvalidReference);
    }
    Ok(CellCoord { row, column })
}

fn normalize_address(address: &str) -> Result<String, FormulaError> {
    let coordinate = parse_cell_coord(address)?;
    Ok(format!("{}{}", column_label(coordinate.column), coordinate.row))
}

mod cell_map {
    use super::{column_label, parse_cell_coord, Cell, CellCoord};
    use serde::{de::Error, ser::SerializeMap, Deserialize, Deserializer, Serialize, Serializer};
    use std::collections::BTreeMap;

    pub fn serialize<S>(cells: &BTreeMap<CellCoord, Cell>, serializer: S) -> Result<S::Ok, S::Error>
    where S: Serializer {
        let mut map = serializer.serialize_map(Some(cells.len()))?;
        for (coordinate, cell) in cells {
            let address = format!("{}{}", column_label(coordinate.column), coordinate.row);
            map.serialize_entry(&address, cell)?;
        }
        map.end()
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<BTreeMap<CellCoord, Cell>, D::Error>
    where D: Deserializer<'de> {
        let encoded = BTreeMap::<String, Cell>::deserialize(deserializer)?;
        let mut cells = BTreeMap::new();
        for (address, cell) in encoded {
            let coordinate = parse_cell_coord(&address).map_err(D::Error::custom)?;
            if cells.insert(coordinate, cell).is_some() {
                return Err(D::Error::custom("duplicate cell address after normalization"));
            }
        }
        Ok(cells)
    }
}

struct Parser<'a> {
    bytes: &'a [u8],
    position: usize,
    sheet: &'a Worksheet,
    visiting: &'a mut HashSet<CellCoord>,
    nesting_depth: usize,
}
impl<'a> Parser<'a> {
    fn new(formula: &'a str, sheet: &'a Worksheet, visiting: &'a mut HashSet<CellCoord>) -> Self {
        Self { bytes: formula.as_bytes(), position: usize::from(formula.starts_with('=')), sheet, visiting, nesting_depth: 0 }
    }

    fn parse(mut self) -> Result<f64, FormulaError> {
        let value = self.expression()?;
        self.whitespace();
        if self.position != self.bytes.len() { return Err(FormulaError::InvalidFormula); }
        if value.is_finite() { Ok(value) } else { Err(FormulaError::InvalidNumber) }
    }

    fn expression(&mut self) -> Result<f64, FormulaError> {
        let left = self.sum()?;
        self.whitespace();
        let operator = match self.peek() {
            Some(b'=') => { self.position += 1; Some(0) }
            Some(b'<') => {
                self.position += 1;
                match self.peek() {
                    Some(b'=') => { self.position += 1; Some(1) }
                    Some(b'>') => { self.position += 1; Some(2) }
                    _ => Some(3),
                }
            }
            Some(b'>') => {
                self.position += 1;
                if self.peek() == Some(b'=') { self.position += 1; Some(4) } else { Some(5) }
            }
            _ => None,
        };
        let Some(operator) = operator else { return Ok(left); };
        let right = self.sum()?;
        let result = match operator {
            0 => left == right,
            1 => left <= right,
            2 => left != right,
            3 => left < right,
            4 => left >= right,
            5 => left > right,
            _ => unreachable!(),
        };
        Ok(if result { 1.0 } else { 0.0 })
    }

    fn sum(&mut self) -> Result<f64, FormulaError> {
        let mut value = self.term()?;
        loop {
            self.whitespace();
            match self.peek() {
                Some(b'+') => { self.position += 1; value += self.term()?; }
                Some(b'-') => { self.position += 1; value -= self.term()?; }
                _ => return Ok(value),
            }
        }
    }

    fn term(&mut self) -> Result<f64, FormulaError> {
        let mut value = self.factor()?;
        loop {
            self.whitespace();
            match self.peek() {
                Some(b'*') => { self.position += 1; value *= self.factor()?; }
                Some(b'/') => {
                    self.position += 1;
                    let divisor = self.factor()?;
                    if divisor == 0.0 { return Err(FormulaError::DivisionByZero); }
                    value /= divisor;
                }
                _ => return Ok(value),
            }
        }
    }

    fn factor(&mut self) -> Result<f64, FormulaError> {
        self.nesting_depth += 1;
        if self.nesting_depth > 128 {
            self.nesting_depth -= 1;
            return Err(FormulaError::CalculationLimit);
        }
        let result = self.factor_inner();
        self.nesting_depth -= 1;
        result
    }

    fn factor_inner(&mut self) -> Result<f64, FormulaError> {
        self.whitespace();
        match self.peek() {
            Some(b'+') => { self.position += 1; self.factor() }
            Some(b'-') => { self.position += 1; Ok(-self.factor()?) }
            Some(b'(') => {
                self.position += 1;
                let value = self.expression()?;
                self.whitespace();
                if self.peek() != Some(b')') { return Err(FormulaError::InvalidFormula); }
                self.position += 1;
                Ok(value)
            }
            Some(byte) if byte.is_ascii_digit() || byte == b'.' => self.number(),
            Some(byte) if byte.is_ascii_alphabetic() => {
                let name = self.identifier()?;
                self.whitespace();
                if self.peek() == Some(b'(') {
                    self.position += 1;
                    self.function(&name)
                } else {
                    let digit_start = self.position;
                    let mut function_name = name.clone();
                    while self.peek().is_some_and(|byte| byte.is_ascii_digit()) {
                        function_name.push(self.peek().unwrap() as char);
                        self.position += 1;
                    }
                    self.whitespace();
                    if function_name.len() > name.len() && self.peek() == Some(b'(') {
                        self.position += 1;
                        self.function(&function_name)
                    } else {
                        self.position = digit_start;
                        let address = self.reference_address_after_column(&name)?;
                        self.evaluate_reference(&address)
                    }
                }
            }
            _ => Err(FormulaError::InvalidFormula),
        }
    }

    fn function(&mut self, name: &str) -> Result<f64, FormulaError> {
        let mut values = Vec::new();
        let mut argument_count = 0usize;
        self.whitespace();
        if self.peek() != Some(b')') {
            loop {
                self.whitespace();
                if self.peek().is_some_and(|byte| byte.is_ascii_alphabetic()) {
                    let saved = self.position;
                    let column = self.identifier()?;
                    self.whitespace();
                    if self.peek().is_some_and(|byte| byte.is_ascii_digit()) {
                        let address = self.reference_address_after_column(&column)?;
                        self.whitespace();
                        if self.peek() == Some(b':') {
                            self.position += 1;
                            self.whitespace();
                            let end_column = self.identifier()?;
                            let end_address = self.reference_address_after_column(&end_column)?;
                            values.extend(self.range_values(&address, &end_address)?);
                        } else if matches!(self.peek(), Some(b',') | Some(b')')) {
                            if !matches!(self.sheet.input(&address)?, CellInput::Blank | CellInput::Text(_)) {
                                values.push(self.evaluate_reference(&address)?);
                            }
                        } else {
                            self.position = saved;
                            values.push(self.expression()?);
                        }
                    } else {
                        self.position = saved;
                        values.push(self.expression()?);
                    }
                } else {
                    values.push(self.expression()?);
                }
                argument_count += 1;
                if argument_count > 256 || values.len() > 10_000 {
                    return Err(FormulaError::InvalidFormula);
                }
                self.whitespace();
                match self.peek() {
                    Some(b',') => { self.position += 1; }
                    Some(b')') => break,
                    _ => return Err(FormulaError::InvalidFormula),
                }
            }
        }
        if self.peek() != Some(b')') { return Err(FormulaError::InvalidFormula); }
        self.position += 1;
        let result = match name {
            "TRUE" if values.is_empty() => 1.0,
            "FALSE" if values.is_empty() => 0.0,
            "IF" if (2..=3).contains(&values.len()) => {
                if values[0] != 0.0 { values[1] } else { values.get(2).copied().unwrap_or(0.0) }
            }
            "AND" if !values.is_empty() => if values.iter().all(|value| *value != 0.0) { 1.0 } else { 0.0 },
            "OR" if !values.is_empty() => if values.iter().any(|value| *value != 0.0) { 1.0 } else { 0.0 },
            "XOR" if !values.is_empty() => if values.iter().filter(|value| **value != 0.0).count() % 2 == 1 { 1.0 } else { 0.0 },
            "NOT" if values.len() == 1 => if values[0] == 0.0 { 1.0 } else { 0.0 },
            "SUMSQ" => values.iter().map(|value| value * value).sum(),
            "QUOTIENT" if values.len() == 2 && values[1] != 0.0 => (values[0] / values[1]).trunc(),
            "QUOTIENT" if values.len() == 2 => return Err(FormulaError::DivisionByZero),
            "ROUNDUP" if values.len() == 1 || values.len() == 2 => {
                let digits = values.get(1).copied().unwrap_or(0.0).clamp(-12.0, 12.0);
                let factor = 10_f64.powf(digits);
                let scaled = values[0] * factor;
                if scaled >= 0.0 { scaled.ceil() / factor } else { scaled.floor() / factor }
            }
            "ROUNDDOWN" if values.len() == 1 || values.len() == 2 => {
                let digits = values.get(1).copied().unwrap_or(0.0).clamp(-12.0, 12.0);
                let factor = 10_f64.powf(digits);
                (values[0] * factor).trunc() / factor
            }
            "MROUND" if values.len() == 2 && values[1] != 0.0 => (values[0] / values[1]).round() * values[1],
            "MROUND" if values.len() == 2 => return Err(FormulaError::DivisionByZero),
            "SUM" => values.iter().sum(),
            "AVERAGE" if !values.is_empty() => values.iter().sum::<f64>() / values.len() as f64,
            "AVERAGE" => return Err(FormulaError::InvalidFormula),
            "MIN" if !values.is_empty() => values.iter().copied().fold(f64::INFINITY, f64::min),
            "MIN" => return Err(FormulaError::InvalidFormula),
            "MAX" if !values.is_empty() => values.iter().copied().fold(f64::NEG_INFINITY, f64::max),
            "MAX" => return Err(FormulaError::InvalidFormula),
            "COUNT" => values.len() as f64,
            "PRODUCT" => values.iter().product(),
            "MEDIAN" if !values.is_empty() => { values.sort_by(f64::total_cmp); let middle=values.len()/2; if values.len()%2==0 { (values[middle-1]+values[middle])/2.0 } else { values[middle] } },
            "MEDIAN" => return Err(FormulaError::InvalidFormula),
            "INT" if values.len()==1 => values[0].floor(),
            "MOD" if values.len()==2 && values[1]!=0.0 => { let remainder=values[0] % values[1]; if remainder==0.0 {0.0} else if remainder.signum()!=values[1].signum() { remainder+values[1] } else { remainder } },
            "MOD" if values.len()==2 => return Err(FormulaError::DivisionByZero),
            "ABS" if values.len() == 1 => values[0].abs(),
            "ROUND" if values.len() == 1 => values[0].round(),
            "ROUND" if values.len() == 2 => {
                let factor = 10_f64.powf(values[1].clamp(-12.0, 12.0));
                (values[0] * factor).round() / factor
            }
            "SQRT" if values.len() == 1 && values[0] >= 0.0 => values[0].sqrt(),
            "SQRT" if values.len() == 1 => return Err(FormulaError::InvalidNumber),
            "POWER" if values.len() == 2 => values[0].powf(values[1]),
            "SIGN" if values.len() == 1 => if values[0] == 0.0 { 0.0 } else { values[0].signum() },
            "TRUNC" if values.len() == 1 => values[0].trunc(),
            "TRUNC" if values.len() == 2 => {
                let factor = 10_f64.powf(values[1].clamp(-12.0, 12.0));
                (values[0] * factor).trunc() / factor
            }
            "EVEN" if values.len() == 1 => {
                let magnitude = values[0].abs().ceil();
                let rounded = if magnitude % 2.0 == 0.0 { magnitude } else { magnitude + 1.0 };
                rounded * values[0].signum()
            }
            "ODD" if values.len() == 1 => {
                let magnitude = values[0].abs().ceil();
                let rounded = if magnitude % 2.0 == 1.0 { magnitude } else { magnitude + 1.0 };
                rounded * if values[0] == 0.0 { 1.0 } else { values[0].signum() }
            }
            "EXP" if values.len() == 1 => values[0].exp(),
            "LN" if values.len() == 1 && values[0] > 0.0 => values[0].ln(),
            "LOG10" if values.len() == 1 && values[0] > 0.0 => values[0].log10(),
            "LOG" if values.len() == 1 && values[0] > 0.0 => values[0].log10(),
            "LOG" if values.len() == 2 && values[0] > 0.0 && values[1] > 0.0 && values[1] != 1.0 => values[0].log(values[1]),
            "CEILING" if values.len() == 2 && values[1] > 0.0 => (values[0] / values[1]).ceil() * values[1],
            "FLOOR" if values.len() == 2 && values[1] > 0.0 => (values[0] / values[1]).floor() * values[1],
            "VARP" if !values.is_empty() => {
                let mean = values.iter().sum::<f64>() / values.len() as f64;
                values.iter().map(|value| (value - mean).powi(2)).sum::<f64>() / values.len() as f64
            }
            "STDEVP" if !values.is_empty() => {
                let mean = values.iter().sum::<f64>() / values.len() as f64;
                (values.iter().map(|value| (value - mean).powi(2)).sum::<f64>() / values.len() as f64).sqrt()
            }
            "VAR" if values.len() >= 2 => {
                let mean = values.iter().sum::<f64>() / values.len() as f64;
                values.iter().map(|value| (value - mean).powi(2)).sum::<f64>() / (values.len() - 1) as f64
            }
            "STDEV" if values.len() >= 2 => {
                let mean = values.iter().sum::<f64>() / values.len() as f64;
                (values.iter().map(|value| (value - mean).powi(2)).sum::<f64>() / (values.len() - 1) as f64).sqrt()
            }
            "PI" if values.is_empty() => std::f64::consts::PI,
            "RADIANS" if values.len() == 1 => values[0].to_radians(),
            "DEGREES" if values.len() == 1 => values[0].to_degrees(),
            "SIN" if values.len() == 1 => values[0].sin(),
            "COS" if values.len() == 1 => values[0].cos(),
            "TAN" if values.len() == 1 => values[0].tan(),
            "ASIN" if values.len() == 1 && (-1.0..=1.0).contains(&values[0]) => values[0].asin(),
            "ACOS" if values.len() == 1 && (-1.0..=1.0).contains(&values[0]) => values[0].acos(),
            "ATAN" if values.len() == 1 => values[0].atan(),
            "ATAN2" if values.len() == 2 => values[0].atan2(values[1]),
            "SINH" if values.len() == 1 => values[0].sinh(),
            "COSH" if values.len() == 1 => values[0].cosh(),
            "TANH" if values.len() == 1 => values[0].tanh(),
            "FACT" if values.len() == 1 && values[0] >= 0.0 && values[0] <= 170.0 && values[0].fract() == 0.0 => {
                (2..=values[0] as u64).fold(1.0, |product, value| product * value as f64)
            }
            "GCD" if values.len() == 2 && values.iter().all(|value| value.is_finite() && value.fract() == 0.0 && value.abs() <= 1_000_000_000.0) => {
                let (mut a, mut b) = (values[0].abs() as u64, values[1].abs() as u64);
                while b != 0 { let remainder = a % b; a = b; b = remainder; }
                a as f64
            }
            "LCM" if values.len() == 2 && values.iter().all(|value| value.is_finite() && value.fract() == 0.0 && value.abs() <= 1_000_000_000.0) => {
                let (mut a, mut b) = (values[0].abs() as u64, values[1].abs() as u64);
                let mut left = a;
                let mut right = b;
                while right != 0 { let remainder = left % right; left = right; right = remainder; }
                if a == 0 || b == 0 { 0.0 } else { (a / left * b) as f64 }
            }
            "COMBIN" if values.len() == 2 && values[0] >= 0.0 && values[1] >= 0.0 && values[0] <= 170.0 && values[1] <= values[0] && values.iter().all(|value| value.fract() == 0.0) => {
                let n = values[0] as u64;
                let k = (values[1] as u64).min(n - values[1] as u64);
                (1..=k).fold(1.0, |result, index| result * (n - k + index) as f64 / index as f64)
            }
            "PERMUT" if values.len() == 2 && values[0] >= 0.0 && values[1] >= 0.0 && values[0] <= 170.0 && values[1] <= values[0] && values.iter().all(|value| value.fract() == 0.0) => {
                let n = values[0] as u64;
                let k = values[1] as u64;
                (0..k).fold(1.0, |result, index| result * (n - index) as f64)
            }
            _ => return Err(FormulaError::InvalidFormula),
        };
        if result.is_finite() { Ok(result) } else { Err(FormulaError::InvalidNumber) }
    }

    fn range_values(&mut self, start: &str, end: &str) -> Result<Vec<f64>, FormulaError> {
        let (start_row, start_col) = split_address(start)?;
        let (end_row, end_col) = split_address(end)?;
        let row_min = start_row.min(end_row);
        let row_max = start_row.max(end_row);
        let col_min = start_col.min(end_col);
        let col_max = start_col.max(end_col);
        let count = (row_max - row_min + 1).saturating_mul(col_max - col_min + 1) as usize;
        if count > 10_000 { return Err(FormulaError::InvalidFormula); }
        let mut values = Vec::with_capacity(count);
        for row in row_min..=row_max {
            for column in col_min..=col_max {
                let coordinate = CellCoord { row, column };
                match self.sheet.evaluate_cell(coordinate, self.visiting)? {
                    CellValue::Number(value) => {
                        if !matches!(self.sheet.cells.get(&coordinate).map(|cell| &cell.input), None | Some(CellInput::Blank)) {
                            values.push(value);
                        }
                    }
                    CellValue::Text(_) => {}
                }
            }
        }
        Ok(values)
    }

    fn number(&mut self) -> Result<f64, FormulaError> {
        let start = self.position;
        while matches!(self.peek(), Some(byte) if byte.is_ascii_digit() || byte == b'.') {
            self.position += 1;
        }
        std::str::from_utf8(&self.bytes[start..self.position])
            .map_err(|_| FormulaError::InvalidFormula)?
            .parse::<f64>().map_err(|_| FormulaError::InvalidFormula)
    }

    fn identifier(&mut self) -> Result<String, FormulaError> {
        let start = self.position;
        while matches!(self.peek(), Some(byte) if byte.is_ascii_alphabetic()) {
            self.position += 1;
        }
        if start == self.position { return Err(FormulaError::InvalidFormula); }
        Ok(std::str::from_utf8(&self.bytes[start..self.position])
            .map_err(|_| FormulaError::InvalidFormula)?.to_ascii_uppercase())
    }

    fn reference_address_after_column(&mut self, column: &str) -> Result<String, FormulaError> {
        let digits = self.position;
        while matches!(self.peek(), Some(byte) if byte.is_ascii_digit()) {
            self.position += 1;
        }
        if digits == self.position { return Err(FormulaError::InvalidReference); }
        let raw_digits = std::str::from_utf8(&self.bytes[digits..self.position])
            .map_err(|_| FormulaError::InvalidReference)?;
        normalize_address(&format!("{column}{raw_digits}"))
    }

    fn evaluate_reference(&mut self, address: &str) -> Result<f64, FormulaError> {
        let coordinate = parse_cell_coord(address)?;
        match self.sheet.evaluate_cell(coordinate, self.visiting)? {
            CellValue::Number(value) => Ok(value),
            CellValue::Text(_) => Err(FormulaError::Value),
        }
    }

    fn whitespace(&mut self) {
        while matches!(self.peek(), Some(byte) if byte.is_ascii_whitespace()) {
            self.position += 1;
        }
    }
    fn peek(&self) -> Option<u8> { self.bytes.get(self.position).copied() }
}

fn shift_formula_rows(formula: &str, delta: i64) -> Result<String, FormulaError> {
    let bytes=formula.as_bytes();
    let mut output=String::with_capacity(formula.len()+8);
    let mut index=0;
    while index<bytes.len() {
        if bytes[index].is_ascii_alphabetic() {
            let start=index;
            while index<bytes.len() && bytes[index].is_ascii_alphabetic() { index+=1; }
            let column_end=index;
            while index<bytes.len() && bytes[index].is_ascii_digit() { index+=1; }
            if index>column_end {
                let row=std::str::from_utf8(&bytes[column_end..index]).map_err(|_|FormulaError::InvalidFormula)?
                    .parse::<i64>().map_err(|_|FormulaError::InvalidReference)?;
                let shifted=row+delta;
                if !(1..=1_000_000).contains(&shifted) { return Err(FormulaError::InvalidReference); }
                output.push_str(&formula[start..column_end]);
                output.push_str(&shifted.to_string());
            } else {
                output.push_str(&formula[start..index]);
            }
        } else {
            let character=formula[index..].chars().next().ok_or(FormulaError::InvalidFormula)?;
            output.push(character);
            index+=character.len_utf8();
        }
    }
    Ok(output)
}


fn map_ast_error(error: crate::formula_ast::FormulaAstError) -> FormulaError {
    use crate::formula_ast::FormulaAstError as Ast;
    match error {
        Ast::InvalidReference => FormulaError::InvalidReference,
        Ast::DivisionByZero => FormulaError::DivisionByZero,
        Ast::InvalidNumber => FormulaError::InvalidNumber,
        Ast::CalculationLimit | Ast::TooManyTokens | Ast::TooLong => FormulaError::CalculationLimit,
        Ast::Value => FormulaError::Value,
        Ast::Empty | Ast::InvalidToken | Ast::InvalidSyntax | Ast::UnknownFunction | Ast::InvalidArgumentCount => FormulaError::InvalidFormula,
    }
}

struct AstWorksheetResolver<'a> {
    worksheet: &'a Worksheet,
    visiting: HashSet<CellCoord>,
}
impl crate::formula_ast::FormulaResolver for AstWorksheetResolver<'_> {
    fn reference(&mut self, address: &str) -> Result<f64, crate::formula_ast::FormulaAstError> {
        let key = parse_cell_coord(address).map_err(|_| crate::formula_ast::FormulaAstError::InvalidReference)?;
        match self.worksheet.evaluate_cell(key, &mut self.visiting).map_err(|error| match error {
            FormulaError::InvalidReference => crate::formula_ast::FormulaAstError::InvalidReference,
            FormulaError::DivisionByZero => crate::formula_ast::FormulaAstError::DivisionByZero,
            FormulaError::InvalidNumber => crate::formula_ast::FormulaAstError::InvalidNumber,
            FormulaError::CalculationLimit | FormulaError::CircularReference => crate::formula_ast::FormulaAstError::CalculationLimit,
            _ => crate::formula_ast::FormulaAstError::Value,
        })? {
            CellValue::Number(value) => Ok(value),
            CellValue::Text(_) => Err(crate::formula_ast::FormulaAstError::Value),
        }
    }

    fn range(&mut self, start: &str, end: &str) -> Result<Vec<f64>, crate::formula_ast::FormulaAstError> {
        let first = parse_cell_coord(start).map_err(|_| crate::formula_ast::FormulaAstError::InvalidReference)?;
        let last = parse_cell_coord(end).map_err(|_| crate::formula_ast::FormulaAstError::InvalidReference)?;
        let rows = first.row.abs_diff(last.row) as usize + 1;
        let columns = first.column.abs_diff(last.column) as usize + 1;
        let count = rows.checked_mul(columns).filter(|count| *count <= 10_000)
            .ok_or(crate::formula_ast::FormulaAstError::CalculationLimit)?;
        let mut values = Vec::with_capacity(count);
        for row in first.row.min(last.row)..=first.row.max(last.row) {
            for column in first.column.min(last.column)..=first.column.max(last.column) {
                values.push(self.reference(&format!("{}{}", column_label(column), row))?);
            }
        }
        Ok(values)
    }
}

fn default_graph_complete() -> FlagCell<bool> { FlagCell::new(true) }

/// Extracts cell dependencies from formulas; range expansion is strictly bounded.
fn formula_dependencies(formula: &str) -> Result<Vec<CellCoord>, ()> {
    let bytes = formula.as_bytes();
    let mut index = 0usize;
    let mut dependencies = HashSet::new();
    while index < bytes.len() {
        if !bytes[index].is_ascii_alphabetic() {
            index += 1;
            continue;
        }
        let start = index;
        while index < bytes.len() && bytes[index].is_ascii_alphabetic() { index += 1; }
        let column_end = index;
        while index < bytes.len() && bytes[index].is_ascii_digit() { index += 1; }
        if column_end == index {
            let mut lookahead = index;
            while lookahead < bytes.len() && bytes[lookahead].is_ascii_whitespace() { lookahead += 1; }
            if lookahead < bytes.len() && bytes[lookahead] == b'(' { continue; }
            continue;
        }
        let mut function_lookahead = index;
        while function_lookahead < bytes.len() && bytes[function_lookahead].is_ascii_whitespace() {
            function_lookahead += 1;
        }
        // Function names may contain digits (for example LOG10); do not
        // mistake the name itself for a cell address in the dependency graph.
        if function_lookahead < bytes.len() && bytes[function_lookahead] == b'(' {
            continue;
        }
        let first = std::str::from_utf8(&bytes[start..index]).map_err(|_| ())?;
        let first_coord = parse_cell_coord(first).map_err(|_| ())?;
        let mut lookahead = index;
        while lookahead < bytes.len() && bytes[lookahead].is_ascii_whitespace() { lookahead += 1; }
        if lookahead < bytes.len() && bytes[lookahead] == b':' {
            let mut end = lookahead + 1;
            while end < bytes.len() && bytes[end].is_ascii_whitespace() { end += 1; }
            let second_start = end;
            while end < bytes.len() && bytes[end].is_ascii_alphabetic() { end += 1; }
            while end < bytes.len() && bytes[end].is_ascii_digit() { end += 1; }
            let second = std::str::from_utf8(&bytes[second_start..end]).map_err(|_| ())?;
            let second_coord = parse_cell_coord(second).map_err(|_| ())?;
            let row_min = first_coord.row.min(second_coord.row);
            let row_max = first_coord.row.max(second_coord.row);
            let col_min = first_coord.column.min(second_coord.column);
            let col_max = first_coord.column.max(second_coord.column);
            let count = (row_max - row_min + 1).saturating_mul(col_max - col_min + 1);
            if count > 10_000 { return Err(()); }
            for row in row_min..=row_max {
                for column in col_min..=col_max {
                    dependencies.insert(CellCoord { row, column });
                }
            }
            index = end;
        } else {
            dependencies.insert(first_coord);
        }
        if dependencies.len() > 10_000 { return Err(()); }
    }
    Ok(dependencies.into_iter().collect())
}

fn split_address(address: &str) -> Result<(u32, u32), FormulaError> {
    let split = address.bytes().position(|byte| byte.is_ascii_digit()).ok_or(FormulaError::InvalidReference)?;
    let column = address[..split].bytes().try_fold(0u32, |value, byte| {
        value.checked_mul(26)?.checked_add((byte.to_ascii_uppercase() - b'A' + 1) as u32)
    }).ok_or(FormulaError::InvalidReference)?;
    let row = address[split..].parse::<u32>().map_err(|_| FormulaError::InvalidReference)?;
    if row == 0 || column == 0 { return Err(FormulaError::InvalidReference); }
    Ok((row, column))
}

fn column_label(mut column: u32) -> String {
    let mut label = String::new();
    while column > 0 {
        let remainder = (column - 1) % 26;
        label.insert(0, char::from(b'A' + remainder as u8));
        column = (column - 1) / 26;
    }
    label
}

#[cfg(test)]
mod protection_persistence_tests {
    use super::*;
    #[test]fn protection_metadata_round_trips_with_workbook_and_validates_sheet_indices(){
        let mut workbook=Workbook::default();
        workbook.protection.bootstrap_owner("owner").unwrap();
        workbook.protection.grant(crate::workbook_protection::PrincipalGrant{
            principal:"editor".into(),level:crate::workbook_protection::AccessLevel::Editor,
            can_export:false,can_manage_protection:false
        },"owner").unwrap();
        workbook.protection.configure_sheet(0,crate::workbook_protection::SheetProtection{
            enabled:true,..Default::default()
        },"owner").unwrap();
        workbook.protection.set_cell_locked(0,CellCoord{row:2,column:3},false,"owner").unwrap();
        let mut editors=std::collections::BTreeSet::new();
        editors.insert("editor".to_owned());
        workbook.protection.add_editable_range(0,crate::workbook_protection::CellRange{
            first:CellCoord{row:3,column:1},last:CellCoord{row:4,column:2}
        },editors,"Input cells".into(),"owner").unwrap();
        let encoded=workbook.encode().unwrap();
        let decoded=Workbook::decode(&encoded).unwrap();
        assert!(decoded.protection.sheet_policy(0).enabled);
        assert_eq!(decoded.protection.revision(),5);
        assert_eq!(decoded.protection.editable_ranges(0).count(),1);
        let mut invalid=decoded;
        invalid.protection.configure_sheet(2,crate::workbook_protection::SheetProtection::default(),"owner").unwrap();
        assert!(Workbook::decode(&invalid.encode().unwrap()).is_err());
    }
}

#[cfg(test)]
mod validation_enforcement_tests {
    use super::*;
    #[test]fn persisted_validation_is_enforced_by_atomic_model_writes(){
        let mut sheet=Worksheet::new("Sheet1");
        sheet.set_validation_rule("A1",crate::validation::ValidationRule::WholeNumber{
            constraint:crate::validation::NumberConstraint::Between,minimum:1,maximum:5,blank:crate::validation::BlankPolicy::Reject
        }).unwrap();
        assert_eq!(sheet.set("A1",CellInput::Text("8".into())),Err(FormulaError::ValidationRejected));
        assert_eq!(sheet.input("A1").unwrap(),CellInput::Blank);
        assert!(sheet.set("A1",CellInput::Number(3.0)).is_ok());
    }
}

#[cfg(test)]
mod persisted_validation_tests {
    use super::*;
    #[test]fn persisted_validation_rules_round_trip_and_reject_invalid_values(){
        let mut workbook=Workbook::default();
        workbook.active_sheet_mut().set_validation_rule("B2",crate::validation::ValidationRule::WholeNumber{
            constraint:crate::validation::NumberConstraint::Between,minimum:1,maximum:9,blank:crate::validation::BlankPolicy::Reject
        }).unwrap();
        let encoded=workbook.encode().unwrap();
        let decoded=Workbook::decode(&encoded).unwrap();
        let rule=decoded.active_sheet().validation_rule("B2").unwrap().unwrap();
        assert!(rule.evaluate("5").accepted);
        assert!(!rule.evaluate("10").accepted);
        assert_eq!(decoded.active_sheet().validation_rule_count(),1);
    }
    #[test]fn legacy_workbook_without_validation_metadata_still_loads(){
        let json=serde_json::json!({"format_version":WORKBOOK_FORMAT_VERSION,"name":"Legacy","sheets":[{"name":"Sheet1","cells":{},"row_heights":{},"column_widths":{},"hidden_rows":[],"hidden_columns":[]}],"active_sheet":0});
        let decoded=Workbook::decode(&serde_json::to_vec(&json).unwrap()).unwrap();
        assert_eq!(decoded.active_sheet().validation_rule_count(),0);
    }
}

mod tests {
    use super::*;

    #[test]
    fn rejects_direct_workbook_decode_above_byte_limit() {
        let oversized = vec![b' '; MAX_WORKBOOK_BYTES + 1];
        assert!(matches!(Workbook::decode(&oversized), Err(WorkbookError::TooLarge)));
    }

    #[test]
    fn rejects_oversized_cell_text_before_mutation() {
        let mut workbook = Workbook::default();
        let text = "x".repeat(MAX_CELL_TEXT_BYTES + 1);
        assert_eq!(
            workbook.set_cell(0, "A1", CellInput::Text(text)),
            Err(FormulaError::ResourceLimit)
        );
        assert!(workbook.active_sheet().cells().is_empty());
    }

    #[test]
    fn default_format_does_not_leave_an_allocated_blank_cell() {
        let mut sheet = Worksheet::new("Sparse formatting");
        sheet.set_format("A1", CellFormat::default()).unwrap();
        assert!(sheet.cells().is_empty());
        sheet.set_format("A1", CellFormat { bold: true, ..Default::default() }).unwrap();
        assert_eq!(sheet.cells().len(), 1);
        sheet.set_format("A1", CellFormat::default()).unwrap();
        assert!(sheet.cells().is_empty());
    }

    #[test]
    fn populated_cell_limit_is_enforced_before_mutation() {
        let mut sheet = Worksheet::new("Bounded");
        for row in 1..=MAX_CELLS_PER_WORKSHEET as u32 {
            sheet.cells.insert(
                CellCoord { row, column: 1 },
                Cell { input: CellInput::Number(1.0), format: CellFormat::default() },
            );
        }
        let before = sheet.cells.len();
        assert_eq!(sheet.set("B1", CellInput::Number(2.0)), Err(FormulaError::ResourceLimit));
        assert_eq!(sheet.cells.len(), before);
    }

    #[test]
    fn compact_coordinate_storage_preserves_address_based_file_format() {
        let mut workbook = Workbook::default();
        workbook.active_sheet_mut().set("a1", CellInput::Text("compact".into())).unwrap();
        let encoded = workbook.encode().unwrap();
        let json = String::from_utf8(encoded.clone()).unwrap();
        assert!(json.contains("\"A1\""));
        let decoded = Workbook::decode(&encoded).unwrap();
        assert_eq!(decoded.active_sheet().input("A1").unwrap(), CellInput::Text("compact".into()));
        let coordinate = decoded.active_sheet().cells().keys().next().copied().unwrap();
        assert_eq!(coordinate, CellCoord { row: 1, column: 1 });
    }

    #[test]
    fn formatting_dimensions_and_hidden_state_round_trip() {
        let mut workbook=Workbook::default(); let sheet=workbook.active_sheet_mut();
        sheet.set("B2",CellInput::Number(12.5)).unwrap();
        let style=CellFormat{bold:true,italic:true,underline:false,text_color:Some("#FFFFFF".into()),fill_color:Some("#14532D".into()),number_format:NumberFormat::Currency};
        sheet.set_format("b2",style.clone()).unwrap(); sheet.set_column_width(2,180.0).unwrap(); sheet.set_row_height(2,32.0).unwrap();
        sheet.set_row_hidden(3,true).unwrap(); sheet.set_column_hidden(4,true).unwrap();
        assert_eq!(sheet.format("B2").unwrap(),style); assert_eq!(sheet.column_width(2),Some(180.0)); assert_eq!(sheet.row_height(2),Some(32.0));
        assert!(sheet.is_row_hidden(3)); assert!(sheet.is_column_hidden(4));
        let restored=Workbook::decode(&workbook.encode().unwrap()).unwrap(); assert_eq!(restored,workbook);
    }
    #[test]
    fn sort_and_clear_ranges_keep_formatting_attached_to_rows() {
        let mut sheet=Worksheet::new("Data");
        sheet.set("A1",CellInput::Text("Header".into())).unwrap(); sheet.set("B1",CellInput::Number(2.0)).unwrap();
        sheet.set("A2",CellInput::Text("Zed".into())).unwrap(); sheet.set("B2",CellInput::Number(9.0)).unwrap();
        sheet.set("A3",CellInput::Text("Amy".into())).unwrap(); sheet.set("B3",CellInput::Number(3.0)).unwrap();
        sheet.set_format("A2",CellFormat{bold:true,..Default::default()}).unwrap();
        sheet.sort_range("A2","B3",2,true).unwrap();
        assert_eq!(sheet.input("A2").unwrap(),CellInput::Text("Amy".into())); assert_eq!(sheet.input("A3").unwrap(),CellInput::Text("Zed".into()));
        assert!(sheet.format("A3").unwrap().bold); assert_eq!(sheet.clear_range("A2","B3",false).unwrap(),4);
    }
    #[test]
    fn rejects_invalid_cell_colour_values() {
        let mut sheet=Worksheet::new("Style");
        let bad=CellFormat { fill_color: Some("not-a-colour".into()), ..Default::default() };
        assert_eq!(sheet.set_format("A1",bad),Err(FormulaError::InvalidFormat));
    }

    #[test]
    fn validates_dimension_and_range_limits() {
        let mut sheet=Worksheet::new("Limits");
        assert_eq!(sheet.set_row_height(1,f32::NAN),Err(FormulaError::InvalidDimension));
        assert_eq!(sheet.set_column_width(1,10.0),Err(FormulaError::InvalidDimension));
        assert_eq!(sheet.clear_range("A1","XFD1000000",false),Err(FormulaError::InvalidRange));
    }
    #[test]
    fn formula_result_cache_is_bounded_and_invalidated_after_edits() {
        let mut sheet = Worksheet::new("Cache");
        sheet.set("A1", CellInput::Number(2.0)).unwrap();
        sheet.set("B1", CellInput::Formula("=A1*3".into())).unwrap();
        assert_eq!(sheet.value("B1").unwrap(), CellValue::Number(6.0));
        assert_eq!(sheet.formula_cache.borrow().len(), 1);
        assert_eq!(sheet.value("B1").unwrap(), CellValue::Number(6.0));
        assert_eq!(sheet.formula_cache.borrow().len(), 1);
        sheet.set("A1", CellInput::Number(5.0)).unwrap();
        assert!(sheet.formula_cache.borrow().is_empty());
        assert_eq!(sheet.value("B1").unwrap(), CellValue::Number(15.0));
    }

    #[test]
    fn formula_cache_is_excluded_from_serialization_and_model_clones() {
        let mut workbook = Workbook::default();
        let sheet = workbook.active_sheet_mut();
        sheet.set("A1", CellInput::Number(4.0)).unwrap();
        sheet.set("B1", CellInput::Formula("=A1+1".into())).unwrap();
        assert_eq!(sheet.value("B1").unwrap(), CellValue::Number(5.0));
        assert_eq!(sheet.formula_cache.borrow().len(), 1);

        let clone = workbook.clone();
        assert!(clone.active_sheet().formula_cache.borrow().is_empty());
        assert_eq!(clone, workbook);

        let restored = Workbook::decode(&workbook.encode().unwrap()).unwrap();
        assert!(restored.active_sheet().formula_cache.borrow().is_empty());
        assert_eq!(restored, workbook);
    }

    #[test]
    fn dependency_graph_invalidates_only_transitive_formula_dependants() {
        let mut sheet = Worksheet::new("Dependencies");
        sheet.set("A1", CellInput::Number(2.0)).unwrap();
        sheet.set("Z1", CellInput::Number(9.0)).unwrap();
        sheet.set("B1", CellInput::Formula("=A1*2".into())).unwrap();
        sheet.set("C1", CellInput::Formula("=B1+1".into())).unwrap();
        sheet.set("D1", CellInput::Formula("=Z1+1".into())).unwrap();

        assert_eq!(sheet.value("C1").unwrap(), CellValue::Number(5.0));
        assert_eq!(sheet.value("D1").unwrap(), CellValue::Number(10.0));
        assert!(sheet.formula_cache.borrow().contains_key(&CellCoord { row: 1, column: 3 }));
        assert!(sheet.formula_cache.borrow().contains_key(&CellCoord { row: 1, column: 4 }));

        sheet.set("A1", CellInput::Number(5.0)).unwrap();
        assert!(!sheet.formula_cache.borrow().contains_key(&CellCoord { row: 1, column: 2 }));
        assert!(!sheet.formula_cache.borrow().contains_key(&CellCoord { row: 1, column: 3 }));
        assert!(sheet.formula_cache.borrow().contains_key(&CellCoord { row: 1, column: 4 }));
        assert_eq!(sheet.value("C1").unwrap(), CellValue::Number(11.0));
        assert_eq!(sheet.value("D1").unwrap(), CellValue::Number(10.0));
    }

    #[test]
    fn dependency_graph_expands_bounded_range_references() {
        let mut sheet = Worksheet::new("Range dependencies");
        sheet.set("A1", CellInput::Number(1.0)).unwrap();
        sheet.set("A2", CellInput::Number(2.0)).unwrap();
        sheet.set("A3", CellInput::Number(3.0)).unwrap();
        sheet.set("B1", CellInput::Formula("=SUM(A1:A3)".into())).unwrap();
        assert_eq!(sheet.value("B1").unwrap(), CellValue::Number(6.0));
        assert!(sheet.formula_cache.borrow().contains_key(&CellCoord { row: 1, column: 2 }));
        sheet.set("A2", CellInput::Number(20.0)).unwrap();
        assert!(!sheet.formula_cache.borrow().contains_key(&CellCoord { row: 1, column: 2 }));
        assert_eq!(sheet.value("B1").unwrap(), CellValue::Number(24.0));
    }

    #[test]
    fn dependency_graph_is_rebuilt_after_workbook_decode() {
        let mut workbook = Workbook::default();
        workbook.active_sheet_mut().set("A1", CellInput::Number(2.0)).unwrap();
        workbook.active_sheet_mut().set("B1", CellInput::Formula("=A1+1".into())).unwrap();
        let mut restored = Workbook::decode(&workbook.encode().unwrap()).unwrap();
        assert_eq!(restored.active_sheet().value("B1").unwrap(), CellValue::Number(3.0));
        restored.active_sheet_mut().set("A1", CellInput::Number(8.0)).unwrap();
        assert_eq!(restored.active_sheet().value("B1").unwrap(), CellValue::Number(9.0));
    }

    #[test]
    fn changing_formula_definition_rewires_dependencies() {
        let mut sheet = Worksheet::new("Rewire");
        sheet.set("A1", CellInput::Number(2.0)).unwrap();
        sheet.set("Z1", CellInput::Number(10.0)).unwrap();
        sheet.set("B1", CellInput::Formula("=A1+1".into())).unwrap();
        assert_eq!(sheet.value("B1").unwrap(), CellValue::Number(3.0));
        sheet.set("B1", CellInput::Formula("=Z1+1".into())).unwrap();
        assert_eq!(sheet.value("B1").unwrap(), CellValue::Number(11.0));

        sheet.set("A1", CellInput::Number(99.0)).unwrap();
        assert!(sheet.formula_cache.borrow().contains_key(&CellCoord { row: 1, column: 2 }));
        sheet.set("Z1", CellInput::Number(20.0)).unwrap();
        assert!(!sheet.formula_cache.borrow().contains_key(&CellCoord { row: 1, column: 2 }));
        assert_eq!(sheet.value("B1").unwrap(), CellValue::Number(21.0));
    }

    #[test]
    fn unsupported_dependency_syntax_falls_back_to_safe_full_invalidation() {
        let mut sheet = Worksheet::new("Fallback");
        sheet.set("A1", CellInput::Number(1.0)).unwrap();
        sheet.set("B1", CellInput::Formula("=A1+1".into())).unwrap();
        assert_eq!(sheet.value("B1").unwrap(), CellValue::Number(2.0));
        sheet.set("C1", CellInput::Formula("=XFE1+1".into())).unwrap();
        assert!(!sheet.graph_complete.get());
        assert!(sheet.formula_cache.borrow().is_empty());
        sheet.set("A1", CellInput::Number(5.0)).unwrap();
        assert!(sheet.formula_cache.borrow().is_empty());
    }

    #[test]
    fn dependency_graph_memory_is_included_in_model_estimate() {
        let mut sheet = Worksheet::new("Accounting");
        let without_formula = sheet.estimated_heap_bytes();
        sheet.set("A1", CellInput::Number(1.0)).unwrap();
        sheet.set("B1", CellInput::Formula("=A1+1".into())).unwrap();
        assert!(sheet.estimated_heap_bytes() > without_formula);
    }

    #[test]
    fn formula_dependency_depth_is_bounded_without_string_cycle_keys() {
        let mut sheet = Worksheet::new("Depth");
        sheet.set("A1", CellInput::Number(1.0)).unwrap();
        for row in 2..=514 {
            let formula = format!("=A{}+1", row - 1);
            sheet.set(&format!("A{row}"), CellInput::Formula(formula)).unwrap();
        }
        assert_eq!(sheet.value("A513"), Ok(CellValue::Number(513.0)));
        assert_eq!(sheet.value("A514"), Err(FormulaError::CalculationLimit));
    }

    #[test]
    fn formula_parser_bounds_nested_parentheses() {
        let mut sheet = Worksheet::new("Nesting");
        let nested = format!("={}1{}", "(".repeat(129), ")".repeat(129));
        sheet.set("A1", CellInput::Formula(nested)).unwrap();
        assert_eq!(sheet.value("A1"), Err(FormulaError::CalculationLimit));
    }

    #[test]
    fn dependency_edge_counter_tracks_incremental_formula_changes() {
        let mut sheet = Worksheet::new("Edge count");
        sheet.set("A1", CellInput::Number(1.0)).unwrap();
        sheet.set("B1", CellInput::Formula("=A1+1".into())).unwrap();
        assert_eq!(sheet.dependency_edge_count.get(), 1);
        sheet.set("B1", CellInput::Formula("=A1+A1".into())).unwrap();
        assert_eq!(sheet.dependency_edge_count.get(), 1);
        sheet.set("B1", CellInput::Number(4.0)).unwrap();
        assert_eq!(sheet.dependency_edge_count.get(), 0);
    }

    #[test]
    fn arithmetic_obeys_precedence_and_parentheses() {
        let mut sheet = Worksheet::new("Sheet1");
        sheet.set("A1", CellInput::Formula("=2+3*4".into())).unwrap();
        sheet.set("A2", CellInput::Formula("=(2+3)*4".into())).unwrap();
        assert_eq!(sheet.value("A1").unwrap(), CellValue::Number(14.0));
        assert_eq!(sheet.value("A2").unwrap(), CellValue::Number(20.0));
    }

    #[test]
    fn formulas_resolve_cell_references_and_recalculate_on_read() {
        let mut sheet = Worksheet::new("Sheet1");
        sheet.set("A1", CellInput::Number(10.0)).unwrap();
        sheet.set("B1", CellInput::Number(5.0)).unwrap();
        sheet.set("C1", CellInput::Formula("=A1+B1*2".into())).unwrap();
        assert_eq!(sheet.value("C1").unwrap(), CellValue::Number(20.0));
        sheet.set("A1", CellInput::Number(20.0)).unwrap();
        assert_eq!(sheet.value("C1").unwrap(), CellValue::Number(30.0));
    }

    #[test]
    fn circular_references_are_reported() {
        let mut sheet = Worksheet::new("Sheet1");
        sheet.set("A1", CellInput::Formula("=B1+1".into())).unwrap();
        sheet.set("B1", CellInput::Formula("=A1+1".into())).unwrap();
        assert_eq!(sheet.value("A1"), Err(FormulaError::CircularReference));
    }

    #[test]
    fn division_by_zero_and_text_arithmetic_are_errors() {
        let mut sheet = Worksheet::new("Sheet1");
        sheet.set("A1", CellInput::Formula("=1/0".into())).unwrap();
        assert_eq!(sheet.value("A1"), Err(FormulaError::DivisionByZero));
        sheet.set("A2", CellInput::Text("hello".into())).unwrap();
        sheet.set("B2", CellInput::Formula("=A2+1".into())).unwrap();
        assert_eq!(sheet.value("B2"), Err(FormulaError::Value));
    }

    #[test]
    fn common_aggregate_functions_support_ranges_and_individual_values() {
        let mut sheet = Worksheet::new("Sheet1");
        sheet.set("A1", CellInput::Number(10.0)).unwrap();
        sheet.set("A2", CellInput::Number(20.0)).unwrap();
        sheet.set("A3", CellInput::Number(30.0)).unwrap();
        sheet.set("B1", CellInput::Formula("=SUM(A1:A3)".into())).unwrap();
        sheet.set("B2", CellInput::Formula("=AVERAGE(A1:A3)".into())).unwrap();
        sheet.set("B3", CellInput::Formula("=MIN(A1:A3)".into())).unwrap();
        sheet.set("B4", CellInput::Formula("=MAX(A1:A3)".into())).unwrap();
        sheet.set("B5", CellInput::Formula("=COUNT(A1:A3)".into())).unwrap();
        assert_eq!(sheet.value("B1").unwrap(), CellValue::Number(60.0));
        assert_eq!(sheet.value("B2").unwrap(), CellValue::Number(20.0));
        assert_eq!(sheet.value("B3").unwrap(), CellValue::Number(10.0));
        assert_eq!(sheet.value("B4").unwrap(), CellValue::Number(30.0));
        assert_eq!(sheet.value("B5").unwrap(), CellValue::Number(3.0));
    }

    #[test]
    fn aggregate_functions_ignore_blank_and_text_cells() {
        let mut sheet = Worksheet::new("Sheet1");
        sheet.set("A1", CellInput::Number(7.0)).unwrap();
        sheet.set("A2", CellInput::Text("note".into())).unwrap();
        sheet.set("A3", CellInput::Formula("=COUNT(A1:A2)".into())).unwrap();
        sheet.set("B1", CellInput::Formula("=SUM(A1:A2)".into())).unwrap();
        assert_eq!(sheet.value("A3").unwrap(), CellValue::Number(1.0));
        assert_eq!(sheet.value("B1").unwrap(), CellValue::Number(7.0));
    }

    #[test]
    fn scalar_math_functions_support_rounding_power_and_square_root() {
        let mut sheet = Worksheet::new("Sheet1");
        sheet.set("A1", CellInput::Formula("=ABS(-4.5)".into())).unwrap();
        sheet.set("A2", CellInput::Formula("=ROUND(3.14159,2)".into())).unwrap();
        sheet.set("A3", CellInput::Formula("=POWER(3,2)".into())).unwrap();
        sheet.set("A4", CellInput::Formula("=SQRT(81)".into())).unwrap();
        assert_eq!(sheet.value("A1").unwrap(), CellValue::Number(4.5));
        assert_eq!(sheet.value("A2").unwrap(), CellValue::Number(3.14));
        assert_eq!(sheet.value("A3").unwrap(), CellValue::Number(9.0));
        assert_eq!(sheet.value("A4").unwrap(), CellValue::Number(9.0));
    }

    #[test]
    fn range_sort_adjusts_relative_formula_rows_with_moved_cells() {
        let mut sheet=Worksheet::new("Formula movement");
        sheet.set("A1",CellInput::Number(100.0)).unwrap();
        sheet.set("B1",CellInput::Formula("=A1+1".into())).unwrap();
        sheet.set("A2",CellInput::Number(1.0)).unwrap();
        sheet.set("B2",CellInput::Formula("=A2+1".into())).unwrap();
        sheet.sort_range("A1","B2",1,true).unwrap();
        assert_eq!(sheet.input("B1").unwrap(),CellInput::Formula("=A1+1".into()));
        assert_eq!(sheet.value("B1").unwrap(),CellValue::Number(2.0));
        assert_eq!(sheet.input("B2").unwrap(),CellInput::Formula("=A2+1".into()));
        assert_eq!(sheet.value("B2").unwrap(),CellValue::Number(101.0));
    }

    #[test]
    fn range_sort_uses_calculated_formula_values() {
        let mut sheet=Worksheet::new("Calculated sort");
        sheet.set("A1",CellInput::Text("High".into())).unwrap();
        sheet.set("B1",CellInput::Formula("=10*2".into())).unwrap();
        sheet.set("A2",CellInput::Text("Low".into())).unwrap();
        sheet.set("B2",CellInput::Formula("=2+1".into())).unwrap();
        sheet.sort_range("A1","B2",2,true).unwrap();
        assert_eq!(sheet.input("A1").unwrap(),CellInput::Text("Low".into()));
        assert_eq!(sheet.input("A2").unwrap(),CellInput::Text("High".into()));
    }

    #[test]
    fn statistical_and_integer_functions_are_deterministic() {
        let mut sheet=Worksheet::new("Stats");
        sheet.set("A1",CellInput::Number(2.0)).unwrap();
        sheet.set("A2",CellInput::Number(5.0)).unwrap();
        sheet.set("A3",CellInput::Number(9.0)).unwrap();
        sheet.set("B1",CellInput::Formula("=MEDIAN(A1:A3)".into())).unwrap();
        sheet.set("B2",CellInput::Formula("=PRODUCT(A1:A3)".into())).unwrap();
        sheet.set("B3",CellInput::Formula("=INT(4.9)".into())).unwrap();
        sheet.set("B4",CellInput::Formula("=MOD(-5,3)".into())).unwrap();
        assert_eq!(sheet.value("B1").unwrap(),CellValue::Number(5.0));
        assert_eq!(sheet.value("B2").unwrap(),CellValue::Number(90.0));
        assert_eq!(sheet.value("B3").unwrap(),CellValue::Number(4.0));
        assert_eq!(sheet.value("B4").unwrap(),CellValue::Number(1.0));
    }

    #[test]
    fn extended_math_and_statistics_functions_are_bounded_and_deterministic() {
        let mut sheet = Worksheet::new("Extended functions");
        sheet.set("A1", CellInput::Number(2.0)).unwrap();
        sheet.set("A2", CellInput::Number(4.0)).unwrap();
        sheet.set("A3", CellInput::Number(6.0)).unwrap();
        let cases = [
            ("B1", "=SIGN(-8)", -1.0),
            ("B15", "=SIGN(0)", 0.0),
            ("B2", "=TRUNC(3.149,2)", 3.14),
            ("B3", "=EVEN(3)", 4.0),
            ("B4", "=ODD(4)", 5.0),
            ("B16", "=EVEN(-3)", -4.0),
            ("B17", "=ODD(-4)", -5.0),
            ("B5", "=EXP(0)", 1.0),
            ("B6", "=LN(1)", 0.0),
            ("B7", "=LOG10(100)", 2.0),
            ("B8", "=LOG(8,2)", 3.0),
            ("B9", "=CEILING(5.1,2)", 6.0),
            ("B10", "=FLOOR(5.9,2)", 4.0),
            ("B11", "=VARP(A1:A3)", 8.0 / 3.0),
            ("B12", "=STDEVP(A1:A3)", (8.0_f64 / 3.0).sqrt()),
            ("B13", "=VAR(A1:A3)", 4.0),
            ("B14", "=STDEV(A1:A3)", 2.0),
        ];
        for (address, formula, expected) in cases {
            sheet.set(address, CellInput::Formula(formula.into())).unwrap();
            let CellValue::Number(actual) = sheet.value(address).unwrap() else { panic!("expected numeric result") };
            assert!((actual - expected).abs() < 1e-10, "{formula}: expected {expected}, got {actual}");
        }
    }

    #[test]
    fn logarithms_and_rounding_reject_invalid_domains() {
        let mut sheet = Worksheet::new("Invalid math");
        sheet.set("A1", CellInput::Formula("=LN(0)".into())).unwrap();
        sheet.set("A2", CellInput::Formula("=LOG(2,1)".into())).unwrap();
        sheet.set("A3", CellInput::Formula("=CEILING(2,0)".into())).unwrap();
        assert_eq!(sheet.value("A1"), Err(FormulaError::InvalidFormula));
        assert_eq!(sheet.value("A2"), Err(FormulaError::InvalidFormula));
        assert_eq!(sheet.value("A3"), Err(FormulaError::InvalidFormula));
    }

    #[test]
    fn trigonometry_combinatorics_and_integer_number_theory_work() {
        let mut sheet = Worksheet::new("More functions");
        let cases = [
            ("A1", "=PI()", std::f64::consts::PI),
            ("A2", "=RADIANS(180)", std::f64::consts::PI),
            ("A3", "=DEGREES(PI())", 180.0),
            ("A4", "=SIN(0)", 0.0),
            ("A5", "=COS(0)", 1.0),
            ("A6", "=TAN(0)", 0.0),
            ("A7", "=ASIN(1)", std::f64::consts::FRAC_PI_2),
            ("A8", "=ACOS(1)", 0.0),
            ("A9", "=ATAN(0)", 0.0),
            ("A10", "=FACT(5)", 120.0),
            ("A11", "=GCD(48,18)", 6.0),
            ("A12", "=LCM(12,18)", 36.0),
            ("A13", "=COMBIN(5,2)", 10.0),
            ("A14", "=PERMUT(5,2)", 20.0),
            ("A15", "=ATAN2(1,1)", std::f64::consts::FRAC_PI_4),
        ];
        for (address, formula, expected) in cases {
            sheet.set(address, CellInput::Formula(formula.into())).unwrap();
            let CellValue::Number(actual) = sheet.value(address).unwrap() else { panic!("expected numeric result") };
            assert!((actual - expected).abs() < 1e-10, "{formula}: expected {expected}, got {actual}");
        }
    }

    #[test]
    fn combinatorics_and_trigonometry_reject_invalid_domains() {
        let mut sheet = Worksheet::new("Invalid domains");
        sheet.set("A1", CellInput::Formula("=FACT(-1)".into())).unwrap();
        sheet.set("A2", CellInput::Formula("=ASIN(2)".into())).unwrap();
        sheet.set("A3", CellInput::Formula("=COMBIN(3,4)".into())).unwrap();
        sheet.set("A4", CellInput::Formula("=GCD(1.5,2)".into())).unwrap();
        for address in ["A1", "A2", "A3", "A4"] {
            assert_eq!(sheet.value(address), Err(FormulaError::InvalidFormula));
        }
    }

    #[test]
    fn formula_functions_can_be_nested() {
        let mut sheet = Worksheet::new("Sheet1");
        sheet.set("A1", CellInput::Formula("=SUM(ABS(-2),POWER(3,2))".into())).unwrap();
        sheet.set("A2", CellInput::Formula("=ROUND(AVERAGE(2,4,6),1)".into())).unwrap();
        assert_eq!(sheet.value("A1").unwrap(), CellValue::Number(11.0));
        assert_eq!(sheet.value("A2").unwrap(), CellValue::Number(4.0));
    }

    #[test]
    fn formula_functions_reject_unknown_names_and_invalid_argument_counts() {
        let mut sheet = Worksheet::new("Sheet1");
        sheet.set("A1", CellInput::Formula("=UNKNOWN(1)".into())).unwrap();
        sheet.set("A2", CellInput::Formula("=ABS(1,2)".into())).unwrap();
        sheet.set("A3", CellInput::Formula("=AVERAGE()".into())).unwrap();
        assert_eq!(sheet.value("A1"), Err(FormulaError::InvalidFormula));
        assert_eq!(sheet.value("A2"), Err(FormulaError::InvalidFormula));
        assert_eq!(sheet.value("A3"), Err(FormulaError::InvalidFormula));
    }

    #[test]
    fn worksheet_rename_and_remove_keep_active_index_valid() {
        let mut workbook = Workbook::default();
        let budget = workbook.add_sheet("Budget").unwrap();
        workbook.rename_sheet(budget, "Annual Budget").unwrap();
        assert_eq!(workbook.sheets[budget].name, "Annual Budget");
        assert_eq!(workbook.rename_sheet(budget, "sheet1"), Err(FormulaError::InvalidSheetName));
        workbook.active_sheet = budget;
        workbook.remove_sheet(0).unwrap();
        assert_eq!(workbook.active_sheet, 0);
        assert_eq!(workbook.active_sheet().name, "Annual Budget");
        assert_eq!(workbook.remove_sheet(0), Err(FormulaError::CannotRemoveLastSheet));
        assert_eq!(workbook.remove_sheet(5), Err(FormulaError::SheetNotFound));
    }

    #[test]
    fn replacing_a_sheet_rejects_case_insensitive_duplicate_names_atomically() {
        let mut workbook = Workbook::default();
        workbook.add_sheet("Summary").unwrap();
        workbook.set_cell(1, "A1", CellInput::Text("keep".into())).unwrap();
        let mut replacement = workbook.sheets[1].clone();
        replacement.name = "sHeEt1".into();

        assert_eq!(workbook.replace_sheet(1, replacement), Err(FormulaError::InvalidSheetName));
        assert_eq!(workbook.sheets[1].name, "Summary");
        assert_eq!(workbook.sheets[1].input("A1").unwrap(), CellInput::Text("keep".into()));
    }

    #[test]
    fn workbook_serialization_validates_version_and_active_sheet() {
        let workbook = Workbook::default();
        let bytes = workbook.encode().unwrap();
        assert_eq!(Workbook::decode(&bytes).unwrap(), workbook);
        let invalid = br#"{"format_version":99,"name":"x","sheets":[],"active_sheet":0}"#;
        assert!(matches!(Workbook::decode(invalid), Err(WorkbookError::UnsupportedVersion(99))));
    }

    #[test]
    fn workbook_rejects_duplicate_normalized_addresses_and_out_of_bounds_cells() {
        let duplicate = br#"{"format_version":1,"name":"x","sheets":[{"name":"Sheet1","cells":{"a1":{"input":{"kind":"number","value":1.0}},"A1":{"input":{"kind":"number","value":2.0}}}}],"active_sheet":0}"#;
        assert!(matches!(Workbook::decode(duplicate), Err(WorkbookError::InvalidData(_))));
        let mut sheet = Worksheet::new("Sheet1");
        assert_eq!(sheet.set("XFE1", CellInput::Number(1.0)), Err(FormulaError::InvalidReference));
        assert_eq!(sheet.set("A1000001", CellInput::Number(1.0)), Err(FormulaError::InvalidReference));
    }

    #[test]
    fn workbook_saves_and_reopens_through_shared_safe_file_service() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("budget.sheets");
        let mut workbook = Workbook::default();
        workbook.active_sheet_mut().set("A1", CellInput::Number(42.0)).unwrap();
        workbook.save_atomic(&path).unwrap();
        let loaded = Workbook::load(&path).unwrap();
        assert_eq!(loaded, workbook);
    }

    #[test]
    fn saved_tables_expand_when_adjacent_data_is_entered() {
        let mut workbook = Workbook::default();
        workbook.add_table_definition(TableDefinition {
            name: "Orders".into(), sheet_index: 0, first_row: 1, last_row: 3,
            first_column: 1, last_column: 2, has_header: true, style: TableStyle::BandedRows,
            sort_column: 0, sort_descending: false, filter_column: 0, filter_text: String::new(),
        }).unwrap();
        workbook.set_cell(0, "A4", CellInput::Text("New order".into())).unwrap();
        assert_eq!(workbook.table_definition("Orders").unwrap().last_row, 4);
        workbook.set_cell(0, "C2", CellInput::Number(7.0)).unwrap();
        assert_eq!(workbook.table_definition("Orders").unwrap().last_column, 3);
        let reopened = Workbook::decode(&workbook.encode().unwrap()).unwrap();
        assert_eq!(reopened.table_definition("Orders").unwrap().last_row, 4);
        assert_eq!(reopened.table_definition("Orders").unwrap().last_column, 3);
    }

    #[test]
    fn table_expansion_does_not_overlap_another_saved_table() {
        let mut workbook = Workbook::default();
        workbook.add_table_definition(TableDefinition {
            name: "Left".into(), sheet_index: 0, first_row: 1, last_row: 2,
            first_column: 1, last_column: 2, has_header: true, style: TableStyle::Plain,
            sort_column: 0, sort_descending: false, filter_column: 0, filter_text: String::new(),
        }).unwrap();
        workbook.add_table_definition(TableDefinition {
            name: "Right".into(), sheet_index: 0, first_row: 3, last_row: 5,
            first_column: 1, last_column: 2, has_header: true, style: TableStyle::Plain,
            sort_column: 0, sort_descending: false, filter_column: 0, filter_text: String::new(),
        }).unwrap();
        workbook.set_cell(0, "A3", CellInput::Text("belongs elsewhere".into())).unwrap();
        assert_eq!(workbook.table_definition("Left").unwrap().last_row, 2);
    }

    #[test]
    fn conditional_format_rules_persist_validate_and_evaluate_after_reopen() {
        use crate::conditional_formatting::*;
        let mut workbook = Workbook::default();
        workbook.add_conditional_format_rule(ConditionalRule {
            id: 0,
            sheet_index: 0,
            range: CellRange { first_row: 1, last_row: 25, first_column: 1, last_column: 4 },
            condition: ConditionalCondition::Numeric { operator: NumericOperator::GreaterOrEqual, first: 10.0, second: 10.0 },
            style: CellStyleOverlay { fill_color: Some("#D1FAE5".into()), text_color: Some("#065F46".into()), bold: Some(true), ..Default::default() },
            priority: 1, stop_if_true: false, enabled: true,
        }).unwrap();
        let decoded = Workbook::decode(&workbook.encode().unwrap()).unwrap();
        assert_eq!(decoded.conditional_format_rules().len(), 1);
        let style = decoded.conditional_formats.evaluate(
            0, CellCoord { row: 3, column: 2 },
            &CellInput::Number(12.0),
            Some(&CellValue::Number(12.0)),
            &ConditionalContext::default(),
        );
        assert_eq!(style.fill_color.as_deref(), Some("#D1FAE5"));
        assert_eq!(style.bold, Some(true));
    }

    #[test]
    fn conditional_format_rules_are_scoped_to_their_worksheet() {
        use crate::conditional_formatting::*;
        let mut workbook = Workbook::default();
        workbook.add_sheet("Second").unwrap();
        workbook.add_conditional_format_rule(ConditionalRule {
            id: 0, sheet_index: 1,
            range: CellRange { first_row: 1, last_row: 10, first_column: 1, last_column: 2 },
            condition: ConditionalCondition::Blank { is_blank: true },
            style: CellStyleOverlay { fill_color: Some("#FEE2E2".into()), ..Default::default() },
            priority: 1, stop_if_true: false, enabled: true,
        }).unwrap();
        let rule_set = &workbook.conditional_formats;
        let first = rule_set.evaluate(0, CellCoord { row: 1, column: 1 }, &CellInput::Blank, None, &ConditionalContext::default());
        let second = rule_set.evaluate(1, CellCoord { row: 1, column: 1 }, &CellInput::Blank, None, &ConditionalContext::default());
        assert_eq!(first.fill_color, None);
        assert_eq!(second.fill_color.as_deref(), Some("#FEE2E2"));
    }

    #[test]
    fn rejects_conditional_rules_for_missing_worksheets() {
        use crate::conditional_formatting::*;
        let mut workbook = Workbook::default();
        let rule = ConditionalRule {
            id: 0, sheet_index: 1,
            range: CellRange { first_row: 1, last_row: 2, first_column: 1, last_column: 2 },
            condition: ConditionalCondition::Blank { is_blank: true },
            style: CellStyleOverlay::default(), priority: 1, stop_if_true: false, enabled: true,
        };
        assert_eq!(workbook.add_conditional_format_rule(rule), Err(ConditionalError::InvalidRange));
    }

    #[test]
    fn conditional_format_metadata_rejects_duplicate_ids_and_invalid_ranges() {
        use crate::conditional_formatting::*;
        let mut workbook = Workbook::default();
        let rule = ConditionalRule {
            id: 4,
            sheet_index: 0,
            range: CellRange { first_row: 1, last_row: 2, first_column: 1, last_column: 2 },
            condition: ConditionalCondition::Blank { is_blank: true },
            style: CellStyleOverlay { fill_color: Some("#FFFF00".into()), ..Default::default() },
            priority: 1, stop_if_true: false, enabled: true,
        };
        workbook.add_conditional_format_rule(rule.clone()).unwrap();
        let mut value: serde_json::Value = serde_json::from_slice(&workbook.encode().unwrap()).unwrap();
        value["conditional_formats"]["rules"][0]["range"]["last_row"] = serde_json::json!(0);
        assert!(matches!(Workbook::decode(&serde_json::to_vec(&value).unwrap()), Err(WorkbookError::InvalidData(_))));
        assert_eq!(workbook.add_conditional_format_rule(rule), Err(ConditionalError::DuplicateId));
    }

    #[test]
    fn saved_table_definitions_roundtrip_and_reject_overlaps() {
        let mut workbook = Workbook::default();
        workbook.add_table_definition(TableDefinition {
            name: "Sales".into(), sheet_index: 0, first_row: 1, last_row: 20,
            first_column: 1, last_column: 4, has_header: true, style: TableStyle::BandedRows,
            sort_column: 0, sort_descending: false, filter_column: 0, filter_text: String::new(),
        }).unwrap();
        let overlapping = TableDefinition {
            name: "Other".into(), sheet_index: 0, first_row: 10, last_row: 30,
            first_column: 3, last_column: 5, has_header: true, style: TableStyle::Plain,
            sort_column: 0, sort_descending: false, filter_column: 0, filter_text: String::new(),
        };
        assert!(workbook.add_table_definition(overlapping).is_err());
        let decoded = Workbook::decode(&workbook.encode().unwrap()).unwrap();
        assert_eq!(decoded.table_definitions(), workbook.table_definitions());
        assert!(decoded.table_definition("sales").is_some());
    }

    #[test]
    fn saved_table_view_settings_reject_columns_outside_the_table() {
        let mut workbook = Workbook::default();
        workbook.add_table_definition(TableDefinition {
            name: "Small".into(), sheet_index: 0, first_row: 1, last_row: 5,
            first_column: 1, last_column: 2, has_header: true, style: TableStyle::Plain,
            sort_column: 0, sort_descending: false, filter_column: 0, filter_text: String::new(),
        }).unwrap();
        assert!(workbook.update_table_view_settings("Small", 2, false, 0, String::new()).is_err());
        assert!(workbook.update_table_view_settings("Small", 0, false, 2, String::new()).is_err());
    }

    #[test]
    fn saved_table_view_settings_survive_reopen_and_validate_limits() {
        let mut workbook = Workbook::default();
        workbook.add_table_definition(TableDefinition {
            name: "Metrics".into(), sheet_index: 0, first_row: 1, last_row: 10,
            first_column: 1, last_column: 4, has_header: true, style: TableStyle::BandedColumns,
            sort_column: 2, sort_descending: true, filter_column: 1, filter_text: "active".into(),
        }).unwrap();
        assert!(workbook.update_table_view_settings("metrics", 3, false, 0, "paid".into()).unwrap());
        let reopened = Workbook::decode(&workbook.encode().unwrap()).unwrap();
        let table = reopened.table_definition("Metrics").unwrap();
        assert_eq!(table.sort_column, 3);
        assert!(!table.sort_descending);
        assert_eq!(table.filter_column, 0);
        assert_eq!(table.filter_text, "paid");
        assert_eq!(table.style, TableStyle::BandedColumns);
    }

    #[test]
    fn saved_tables_follow_sheet_removal_and_validate_corrupt_metadata() {
        let mut workbook = Workbook::default();
        workbook.add_sheet("Second").unwrap();
        workbook.add_table_definition(TableDefinition {
            name: "SecondData".into(), sheet_index: 1, first_row: 1, last_row: 2,
            first_column: 1, last_column: 2, has_header: true, style: TableStyle::Plain,
            sort_column: 0, sort_descending: false, filter_column: 0, filter_text: String::new(),
        }).unwrap();
        workbook.remove_sheet(0).unwrap();
        assert_eq!(workbook.table_definition("SecondData").unwrap().sheet_index, 0);
        let mut value: serde_json::Value = serde_json::from_slice(&workbook.encode().unwrap()).unwrap();
        value["tables"][0]["sheet_index"] = serde_json::json!(99);
        assert!(matches!(Workbook::decode(&serde_json::to_vec(&value).unwrap()), Err(WorkbookError::InvalidData(_))));
    }

    #[test]
    fn sheet_names_must_be_unique() {
        let mut workbook = Workbook::default();
        assert_eq!(workbook.add_sheet("sheet1"), Err(FormulaError::InvalidSheetName));
        assert_eq!(workbook.add_sheet("Budget").unwrap(), 1);
    }

    #[test]
    fn retained_memory_estimate_grows_with_populated_cells() {
        let empty = Workbook::default().estimated_heap_bytes();
        let mut workbook = Workbook::default();
        workbook.active_sheet_mut().set("A1", CellInput::Text("x".repeat(4096))).unwrap();
        assert!(workbook.estimated_heap_bytes() >= empty + 4096);
    }

    #[test]
    fn batch_cell_updates_validate_before_mutating_and_keep_last_duplicate() {
        let mut sheet = Worksheet::new("Batch");
        let invalid = sheet.set_many(vec![
            ("A1", CellInput::Number(12.0)),
            ("XFE1", CellInput::Number(99.0)),
        ]);
        assert_eq!(invalid, Err(FormulaError::InvalidReference));
        assert_eq!(sheet.input("A1").unwrap(), CellInput::Blank);

        let changed = sheet.set_many(vec![
            ("A1", CellInput::Number(1.0)),
            ("A1", CellInput::Number(7.0)),
            ("B1", CellInput::Text("ready".into())),
        ]).unwrap();
        assert_eq!(changed, 2);
        assert_eq!(sheet.input("A1").unwrap(), CellInput::Number(7.0));
        assert_eq!(sheet.input("B1").unwrap(), CellInput::Text("ready".into()));
    }

    #[test]
    fn batch_cell_updates_invalidate_all_transitive_dependants() {
        let mut sheet = Worksheet::new("Batch dependencies");
        sheet.set("A1", CellInput::Number(1.0)).unwrap();
        sheet.set("Z1", CellInput::Number(10.0)).unwrap();
        sheet.set("B1", CellInput::Formula("=A1+1".into())).unwrap();
        sheet.set("C1", CellInput::Formula("=B1+1".into())).unwrap();
        sheet.set("D1", CellInput::Formula("=Z1+1".into())).unwrap();
        assert_eq!(sheet.value("C1").unwrap(), CellValue::Number(3.0));
        assert_eq!(sheet.value("D1").unwrap(), CellValue::Number(11.0));
        assert_eq!(sheet.formula_cache.borrow().len(), 3);

        sheet.set_many(vec![
            ("A1", CellInput::Number(5.0)),
            ("Z1", CellInput::Number(20.0)),
        ]).unwrap();
        assert!(sheet.formula_cache.borrow().is_empty());
        assert_eq!(sheet.value("C1").unwrap(), CellValue::Number(7.0));
        assert_eq!(sheet.value("D1").unwrap(), CellValue::Number(21.0));
    }

    #[test]
    fn no_op_batch_does_not_invalidate_cached_formula_results() {
        let mut sheet = Worksheet::new("No-op batch");
        sheet.set("A1", CellInput::Number(2.0)).unwrap();
        sheet.set("B1", CellInput::Formula("=A1+1".into())).unwrap();
        assert_eq!(sheet.value("B1").unwrap(), CellValue::Number(3.0));
        assert_eq!(sheet.set_many(vec![("A1", CellInput::Number(2.0))]).unwrap(), 0);
        assert!(sheet.formula_cache.borrow().contains_key(&CellCoord { row: 1, column: 2 }));
    } 
    #[test]
    fn comparison_operators_return_numeric_booleans() {
        let mut sheet = Worksheet::new("Comparisons");
        sheet.set("A1", CellInput::Formula("=2=2".into())).unwrap();
        sheet.set("A2", CellInput::Formula("=2<>3".into())).unwrap();
        sheet.set("A3", CellInput::Formula("=2<3".into())).unwrap();
        sheet.set("A4", CellInput::Formula("=3<=3".into())).unwrap();
        sheet.set("A5", CellInput::Formula("=4>3".into())).unwrap();
        sheet.set("A6", CellInput::Formula("=4>=5".into())).unwrap();
        let values = (1..=6).map(|row| sheet.value(&format!("A{row}")).unwrap()).collect::<Vec<_>>();
        assert_eq!(values, vec![
            CellValue::Number(1.0), CellValue::Number(1.0), CellValue::Number(1.0),
            CellValue::Number(1.0), CellValue::Number(1.0), CellValue::Number(0.0),
        ]);
    }

    #[test]
    fn logical_functions_and_if_compose_with_cell_references() {
        let mut sheet = Worksheet::new("Logic");
        sheet.set("A1", CellInput::Number(8.0)).unwrap();
        sheet.set("A2", CellInput::Formula("=IF(A1>5, SUM(2,3), 0)".into())).unwrap();
        sheet.set("A3", CellInput::Formula("=AND(A1>5, A2=5)".into())).unwrap();
        sheet.set("A4", CellInput::Formula("=OR(FALSE(), NOT(A3))".into())).unwrap();
        sheet.set("A5", CellInput::Formula("=XOR(TRUE(), FALSE(), TRUE())".into())).unwrap();
        assert_eq!(sheet.value("A2").unwrap(), CellValue::Number(5.0));
        assert_eq!(sheet.value("A3").unwrap(), CellValue::Number(1.0));
        assert_eq!(sheet.value("A4").unwrap(), CellValue::Number(0.0));
        assert_eq!(sheet.value("A5").unwrap(), CellValue::Number(0.0));
    }

    #[test]
    fn rounding_and_quotient_functions_cover_negative_values() {
        let mut sheet = Worksheet::new("Rounding");
        sheet.set("A1", CellInput::Formula("=ROUNDUP(-1.231,2)".into())).unwrap();
        sheet.set("A2", CellInput::Formula("=ROUNDDOWN(-1.239,2)".into())).unwrap();
        sheet.set("A3", CellInput::Formula("=QUOTIENT(-17,5)".into())).unwrap();
        sheet.set("A4", CellInput::Formula("=MROUND(17,5)".into())).unwrap();
        assert_eq!(sheet.value("A1").unwrap(), CellValue::Number(-1.24));
        assert_eq!(sheet.value("A2").unwrap(), CellValue::Number(-1.23));
        assert_eq!(sheet.value("A3").unwrap(), CellValue::Number(-3.0));
        assert_eq!(sheet.value("A4").unwrap(), CellValue::Number(15.0));
    }

    #[test]
    fn logical_functions_validate_argument_counts_and_division() {
        let mut sheet = Worksheet::new("Invalid logic");
        sheet.set("A1", CellInput::Formula("=NOT(1,2)".into())).unwrap();
        sheet.set("A2", CellInput::Formula("=QUOTIENT(3,0)".into())).unwrap();
        sheet.set("A3", CellInput::Formula("=1<2<3".into())).unwrap();
        assert_eq!(sheet.value("A1"), Err(FormulaError::InvalidFormula));
        assert_eq!(sheet.value("A2"), Err(FormulaError::DivisionByZero));
        assert_eq!(sheet.value("A3"), Err(FormulaError::InvalidFormula));
    }
 
    #[test]
    fn digit_bearing_function_names_do_not_become_cell_dependencies() {
        let mut sheet = Worksheet::new("Function names");
        sheet.set("A1", CellInput::Number(100.0)).unwrap();
        sheet.set("B1", CellInput::Formula("=LOG10(A1)".into())).unwrap();
        assert_eq!(sheet.value("B1").unwrap(), CellValue::Number(2.0));
        let key = CellCoord { row: 1, column: 2 };
        assert_eq!(sheet.dependencies.borrow().get(&key).unwrap().len(), 1);
        assert!(sheet.dependencies.borrow().get(&key).unwrap().contains(&CellCoord { row: 1, column: 1 }));
    }

}

#[cfg(test)]
mod compiled_formula_workbook_tests {
    use super::*;

    #[test]
    fn compiled_formula_evaluates_cells_ranges_and_lookup() {
        let mut sheet = Worksheet::new("Compiled");
        sheet.set("A1", CellInput::Number(1.0)).unwrap();
        sheet.set("A2", CellInput::Number(3.0)).unwrap();
        sheet.set("A3", CellInput::Number(5.0)).unwrap();
        sheet.set("B1", CellInput::Formula("=SUM(A1:A3)".into())).unwrap();
        sheet.set("B2", CellInput::Formula("=MATCH(5,A1:A3,0)".into())).unwrap();
        sheet.set("B3", CellInput::Formula("=XMATCH(3,A1:A3,0,-1)".into())).unwrap();
        assert_eq!(sheet.value_compiled("B1"), Ok(CellValue::Number(9.0)));
        assert_eq!(sheet.value_compiled("B2"), Ok(CellValue::Number(3.0)));
        assert_eq!(sheet.value_compiled("B3"), Ok(CellValue::Number(2.0)));
    }

    #[test]
    fn compiled_formula_supports_conditional_aggregates() {
        let mut sheet = Worksheet::new("Criteria");
        sheet.set("A1", CellInput::Number(1.0)).unwrap();
        sheet.set("A2", CellInput::Number(3.0)).unwrap();
        sheet.set("A3", CellInput::Number(3.0)).unwrap();
        sheet.set("B1", CellInput::Formula("=COUNTIF(A1:A3,3)".into())).unwrap();
        sheet.set("B2", CellInput::Formula("=SUMIF(A1:A3,3,A1:A3)".into())).unwrap();
        sheet.set("B3", CellInput::Formula("=COUNTIFS(A1:A3,3,A1:A3,3)".into())).unwrap();
        assert_eq!(sheet.value_compiled("B1"), Ok(CellValue::Number(2.0)));
        assert_eq!(sheet.value_compiled("B2"), Ok(CellValue::Number(6.0)));
        assert_eq!(sheet.value_compiled("B3"), Ok(CellValue::Number(2.0)));
    }

    #[test]
    fn compiled_formula_rejects_text_ranges_and_bad_syntax() {
        let mut sheet = Worksheet::new("Compiled");
        sheet.set("A1", CellInput::Text("text".into())).unwrap();
        sheet.set("B1", CellInput::Formula("=SUM(A1:A1)".into())).unwrap();
        assert_eq!(sheet.value_compiled("B1"), Err(FormulaError::Value));
        sheet.set("B2", CellInput::Formula("=UNKNOWN(1)".into())).unwrap();
        assert_eq!(sheet.value_compiled("B2"), Err(FormulaError::InvalidFormula));
    }

    #[test]
    fn compiled_formula_preserves_legacy_value_api() {
        let mut sheet = Worksheet::new("Compiled");
        sheet.set("A1", CellInput::Number(6.0)).unwrap();
        sheet.set("B1", CellInput::Formula("=A1*7".into())).unwrap();
        assert_eq!(sheet.value("B1"), Ok(CellValue::Number(42.0)));
        assert_eq!(sheet.value_compiled("B1"), Ok(CellValue::Number(42.0)));
    }
}
