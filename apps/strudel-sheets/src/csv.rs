//! Bounded CSV import/export for the active worksheet.
use crate::workbook::{CellInput, CellValue, FormulaError, Workbook, Worksheet};
use std::path::Path;

pub const MAX_CSV_BYTES: usize = 25 * 1024 * 1024;
pub const MAX_CSV_CELLS: usize = 250_000;
pub const MAX_CSV_ROWS: usize = 100_000;
pub const MAX_CSV_COLUMNS: usize = 16_384;

#[derive(Debug)]
pub enum CsvError {
    Io(String),
    Invalid(String),
    TooLarge,
    Formula(FormulaError),
}
impl std::fmt::Display for CsvError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(message) => write!(f, "CSV I/O failed: {message}"),
            Self::Invalid(message) => write!(f, "invalid CSV: {message}"),
            Self::TooLarge => f.write_str("CSV exceeds the supported size or cell limit"),
            Self::Formula(error) => write!(f, "CSV formula evaluation failed: {error}"),
        }
    }
}
impl std::error::Error for CsvError {}

pub fn import_csv(path: &Path, sheet_name: &str) -> Result<Worksheet, CsvError> {
    let bytes = office_ui::files::DocumentFileService::read(path)
        .map_err(|error| CsvError::Io(error.to_string()))?;
    if bytes.len() > MAX_CSV_BYTES { return Err(CsvError::TooLarge); }
    let source = std::str::from_utf8(&bytes)
        .map_err(|_| CsvError::Invalid("file is not valid UTF-8".into()))?;
    let rows = parse_records(source)?;
    let mut sheet = Worksheet::new(sheet_name);
    let mut cells = 0usize;
    for (row_index, row) in rows.iter().enumerate() {
        if row_index >= MAX_CSV_ROWS { return Err(CsvError::TooLarge); }
        if row.len() > MAX_CSV_COLUMNS { return Err(CsvError::TooLarge); }
        cells = cells.saturating_add(row.len());
        if cells > MAX_CSV_CELLS { return Err(CsvError::TooLarge); }
        for (column_index, value) in row.iter().enumerate() {
            if value.is_empty() { continue; }
            let address = format!("{}{}", column_name(column_index + 1), row_index + 1);
            let input = if value.starts_with('=') {
                CellInput::Formula(value.clone())
            } else if let Ok(number) = value.parse::<f64>() {
                if !number.is_finite() { return Err(CsvError::Invalid(format!("non-finite number in {address}"))); }
                CellInput::Number(number)
            } else {
                CellInput::Text(value.clone())
            };
            sheet.set(&address, input).map_err(CsvError::Formula)?;
        }
    }
    Ok(sheet)
}

pub fn export_csv(workbook: &Workbook, path: &Path) -> Result<(), CsvError> {
    let sheet = workbook.active_sheet();
    let mut max_row = 0usize;
    let mut max_column = 0usize;
    for address in sheet.cells().keys() {
        let (row, column) = parse_address(address)?;
        max_row = max_row.max(row);
        max_column = max_column.max(column);
    }
    let cell_count = max_row.saturating_mul(max_column);
    if cell_count > MAX_CSV_CELLS || max_row > MAX_CSV_ROWS || max_column > MAX_CSV_COLUMNS {
        return Err(CsvError::TooLarge);
    }
    let mut output = String::new();
    for row in 1..=max_row {
        for column in 1..=max_column {
            if column > 1 { output.push(','); }
            let address = format!("{}{}", column_name(column), row);
            let value = match sheet.value(&address).map_err(CsvError::Formula)? {
                CellValue::Number(number) => if number.fract() == 0.0 { format!("{number:.0}") } else { number.to_string() },
                CellValue::Text(text) => text,
            };
            write_field(&mut output, &value);
        }
        output.push('\n');
        if output.len() > MAX_CSV_BYTES { return Err(CsvError::TooLarge); }
    }
    office_ui::files::DocumentFileService::write_atomic(path, output.as_bytes())
        .map_err(|error| CsvError::Io(error.to_string()))
}

fn parse_records(source: &str) -> Result<Vec<Vec<String>>, CsvError> {
    let mut records = Vec::new();
    let mut row = Vec::new();
    let mut field = String::new();
    let mut chars = source.chars().peekable();
    let mut quoted = false;
    let mut after_quote = false;
    while let Some(ch) = chars.next() {
        if quoted {
            match ch {
                '"' if chars.peek() == Some(&'"') => { chars.next(); field.push('"'); }
                '"' => { quoted = false; after_quote = true; }
                other => field.push(other),
            }
            continue;
        }
        if after_quote && !matches!(ch, ',' | '\r' | '\n') {
            return Err(CsvError::Invalid("unexpected character after closing quote".into()));
        }
        match ch {
            '"' if field.is_empty() && !after_quote => quoted = true,
            ',' => { row.push(std::mem::take(&mut field)); after_quote = false; }
            '\n' => { row.push(std::mem::take(&mut field)); records.push(std::mem::take(&mut row)); after_quote = false; }
            '\r' => {
                if chars.peek() == Some(&'\n') { chars.next(); }
                row.push(std::mem::take(&mut field)); records.push(std::mem::take(&mut row)); after_quote = false;
            }
            other if after_quote => return Err(CsvError::Invalid("unexpected character after closing quote".into())),
            other => field.push(other),
        }
        if records.len() > MAX_CSV_ROWS { return Err(CsvError::TooLarge); }
    }
    if quoted { return Err(CsvError::Invalid("unterminated quoted field".into())); }
    if !field.is_empty() || !row.is_empty() || after_quote {
        row.push(field);
        records.push(row);
    }
    Ok(records)
}

fn write_field(output: &mut String, value: &str) {
    if value.chars().any(|ch| matches!(ch, ',' | '"' | '\r' | '\n')) {
        output.push('"');
        for ch in value.chars() {
            if ch == '"' { output.push('"'); }
            output.push(ch);
        }
        output.push('"');
    } else {
        output.push_str(value);
    }
}

fn column_name(mut column: usize) -> String {
    let mut name = String::new();
    while column > 0 {
        let remainder = (column - 1) % 26;
        name.insert(0, char::from(b'A' + remainder as u8));
        column = (column - 1) / 26;
    }
    name
}

fn parse_address(address: &str) -> Result<(usize, usize), CsvError> {
    let split = address.bytes().position(|byte| byte.is_ascii_digit())
        .ok_or_else(|| CsvError::Invalid(format!("invalid cell address {address}")))?;
    let column = address[..split].bytes().try_fold(0usize, |value, byte| {
        if !byte.is_ascii_alphabetic() { return None; }
        value.checked_mul(26)?.checked_add((byte.to_ascii_uppercase() - b'A' + 1) as usize)
    }).ok_or_else(|| CsvError::Invalid(format!("invalid cell address {address}")))?;
    let row = address[split..].parse::<usize>()
        .map_err(|_| CsvError::Invalid(format!("invalid cell address {address}")))?;
    if row == 0 || column == 0 { return Err(CsvError::Invalid(format!("invalid cell address {address}"))); }
    Ok((row, column))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::workbook::CellInput;

    #[test]
    fn parser_handles_quotes_commas_crlf_and_embedded_newlines() {
        let records = parse_records("Name,Note\r\nJuri,\"hello, \"\"world\"\"\nagain\"\r\n").unwrap();
        assert_eq!(records, vec![
            vec!["Name".to_owned(), "Note".to_owned()],
            vec!["Juri".to_owned(), "hello, \"world\"\nagain".to_owned()],
        ]);
    }

    #[test]
    fn parser_rejects_unterminated_quotes_and_trailing_garbage() {
        assert!(parse_records("\"unfinished").is_err());
        assert!(parse_records("\"quoted\"x").is_err());
    }

    #[test]
    fn import_preserves_text_numbers_and_formulas() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("input.csv");
        std::fs::write(&path, "10,hello,=A1*2\n").unwrap();
        let sheet = import_csv(&path, "Imported").unwrap();
        assert_eq!(sheet.input("A1").unwrap(), CellInput::Number(10.0));
        assert_eq!(sheet.input("B1").unwrap(), CellInput::Text("hello".into()));
        assert_eq!(sheet.value("C1").unwrap(), CellValue::Number(20.0));
    }

    #[test]
    fn export_uses_calculated_formula_values_and_quotes_text() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("output.csv");
        let mut workbook = Workbook::default();
        workbook.active_sheet_mut().set("A1", CellInput::Text("hello, \"world\"".into())).unwrap();
        workbook.active_sheet_mut().set("B1", CellInput::Formula("=2+3".into())).unwrap();
        export_csv(&workbook, &path).unwrap();
        assert_eq!(std::fs::read_to_string(path).unwrap(), "\"hello, \"\"world\"\"",5\n");
    }
}
