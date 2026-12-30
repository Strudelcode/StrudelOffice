# StrudelSheets (Calc) — application documentation

## Overview

StrudelSheets is the spreadsheet of StrudelOffice. UI:
`crates/strudel-web/src/calc_ui.rs`. Model and formula engine:
`crates/strudel-core/src/calc.rs`. XLSX import/export:
`crates/strudel-core/src/xlsx.rs`. ODS import/export: `crates/strudel-core/src/ods.rs` (function-name table in `ods_names.rs`). CSV import/export: `crates/strudel-core/src/csv.rs`.

## Architecture and data model

- `Workbook` -> `Sheet`s -> sparse `BTreeMap<(row, col), Cell>` with
  `col_widths`, `row_heights`, `merges`, `charts`, `shapes`, `conditionals`,
  `validations`, `print_area`, `pivot` (`PivotSpec`), `pivot_stale`.
- `Engine`: tokenizer, recursive-descent parser (depth/node limits), AST,
  evaluator with result cache, cycle detection, dependency-safe recursion
  limit, unknown-function tracking, conditional-rule cache. 175+ functions
  with German, English and Russian names.
- `shift_formula` and `transform_refs` adjust relative/absolute references for
  fill, paste and row/column insert/delete; sheet-qualified references are
  supported.
- `sanitize_loaded` / `sanitize_untrusted` clean untrusted workbooks from
  JSON, XLSX import and collaboration snapshots.
- Autosave key: `localStorage["strudel.calc.draft"]`.

## Implemented features

- Grid: 50,000 x 256, virtual scrolling, selection (drag, Shift+click,
  Shift+arrows), editor (Enter/Tab/Esc navigation), fill handle, clipboard
  for ranges, undo/redo, zoom, grid/formula display toggles.
- Sheets: add, rename, duplicate, delete, hide/unhide, navigation buttons,
  context menu on sheet tabs, sheet references in formulas.
- Formatting: fonts, size, bold/italic/underline, text and fill color,
  borders, alignment, wrap, column width, row height, number formats
  (general, integer, decimal, currency, percent, date, datetime, time),
  format painter (sticky on double click).
- Formulas: cell/range refs, absolute refs, cross-sheet refs, arithmetic,
  comparisons, strings, errors (`#ZKREIS!`, `#NAME?(NAME)`, `#BEZUG!` …),
  full recalculation on change with cache, formula bar, bar with `fx`.
- Data: sort A-Z/Z-A, autofilter with value checklist (display only),
  find/replace over all sheets, text to columns, data validation (list,
  whole, decimal, text length, date, custom) with input messages and error
  alerts, pivot tables (row/column/value fields, sum/count/avg/min/max) on
  their own sheet with refresh and stale marker.
- Visuals: conditional formatting (cell value rules, text contains, color
  scale, formula, data bar with gradient and min/max, icon set 3 symbols);
  charts (bar, line, pie; floating, movable/resizable, editable title/axes/
  legend/labels/source; XLSX round-trip); shapes (rectangle, ellipse, line,
  arrow) with fill/line colors, z-order, delete, print preview.
- File: XLSX open/save, ODS open/save-as (ODF 1.2 package with `mimetype`,
  `content.xml`, `styles.xml`, `meta.xml`, `settings.xml`,
  `META-INF/manifest.xml`; all sheets incl. hidden, values, OpenFormula
  formulas with English function names and `[.A1]`/`[$Sheet.A1]` refs,
  number formats, borders, fills, font, alignment, wrap, column widths, row
  heights, merges, active sheet; charts, shapes, conditional formatting,
  data validation, pivot links and print areas are not exported and are
  named in the save note; import reads foreign ODS incl. style inheritance,
  repeated rows/cells, merges, hidden sheets and notes unsupported
  features), CSV/TSV open (delimiter detection, UTF-8/UTF-16/
  Windows-1252, RFC 4180 quoting, dates/times/formulas recognized), CSV save
  (active sheet, displayed values instead of formulas, language-dependent
  separator: `;` for DE/RU, `,` for EN, UTF-8 with BOM), `.strudel.json`,
  print preview and print/PDF, autosave. CSV import cuts at 50,000 rows,
  256 columns, 50,000 filled cells and 32,767 characters per cell and names
  each cut in the import note.
- Formula reference list in the UI (see README section "Excel-Funktionen").

## Security limits (updated 2026-12-28)

`MAX_SHEETS = 100`, `MAX_CELLS_PER_SHEET = 50_000`,
`MAX_CELLS_PER_WORKBOOK = 100_000`, `MAX_CHARTS_PER_SHEET = 20`,
`MAX_CHART_CELLS = 1_000`, `MAX_CONDITIONALS_PER_SHEET = 128`,
`MAX_EXPRESSION_CONDITIONALS_PER_SHEET = 16`, `MAX_MERGES_PER_SHEET = 5_000`,
`MAX_SHAPES_PER_SHEET = 1_000`, `MAX_ROW_HEIGHTS = 4_096`,
formula/token/parse-node limits, range cell limit 500,000.

New: `MAX_VALIDATIONS_PER_SHEET = 256`,
`MAX_VALIDATION_FORMULA_BYTES = 4_096`, `MAX_VALIDATION_TEXT_BYTES = 256`,
`MAX_DV_LIST_SCAN_CELLS = 10_000`; pivot: `PIVOT_MAX_ROWS = 20_000`,
`PIVOT_MAX_RANGE_CELLS = 200_000`, `PIVOT_MAX_ROW_LABELS = 5_000`,
`PIVOT_MAX_COL_LABELS = 256`, `PIVOT_MAX_OUTPUT_CELLS = 50_000`.

ODS import uses the same workbook limits (`MAX_SHEETS`, `MAX_ROWS`,
`MAX_COLS`, cell budget); repeated rows/cells are clamped and every cut is
named in `Sheet::unsupported`. ODF packages go through the same
`ooxml::Zip` archive limits as Office files.

## Known limitations

- ODS export leaves out charts, shapes, conditional formatting, data
  validation, pivot links (values only), print area, images, comments and
  autofilter; the save-as toast names them. ODS import notes charts and
  drawings, conditional formatting, data validation, pivot tables, comments
  and print area instead of importing them; `.odt` and `.odp` are rejected
  with a clear message. ODS uses its own simple number styles, so
  percent/currency/date display may differ slightly in other programs;
  formulas are written with English OpenFormula names and read back as
  internal formulas.
- CSV has one sheet only and no formatting, formulas, column widths or
  merged cells. Export writes the active sheet and values, not formulas.
  English dates (`MM/DD/YYYY`) are exported as displayed and are not
  recognized as dates on import; German dates (`TT.MM.JJJJ`) are.
- Images on sheets are not supported; autofilter is not saved/exported.
- Charts are limited to bar/line/pie; no chart templates.
- Forms on sheets are limited to rectangle, ellipse, line, arrow.
- Pivot evaluation refuses ranges over 20,000 rows / 200,000 cells and
  results over 5,000 row labels, 256 column labels or 50,000 output cells;
  the auto-refresh threshold is lower (5,000 rows / 50,000 cells).
- Number display uses German decimal comma; formula separators accept `;`
  and `,` with a heuristic for decimal commas.

## TODO (open)

- ODT for Writer and ODP for Slides (OpenDocument packages, same approach as
  `ods.rs`).
- Persist autofilter; remove duplicates; images in sheets.
- More icon-set variants; more chart types.
- Fuzz XLSX import.

## Completed TODO

- 2026-12-28: ODS import/export (ODF 1.2 package, OpenFormula conversion,
  styles, widths/heights, merges, hidden/active sheets, limits and notes;
  6 core tests in `tests/ods.rs`, browser test `test_ods.py`).
- 2026-12-28: CSV import (.csv/.tsv) and CSV export (save-as entry, open
  dialog entry, core tests, browser test `test_csv.py`).
- 2026-12-28: validation and pivot resource limits, hash-map pivot lookup.
- Earlier: pivot tables, data validation, charts, conditional formatting
  extras, text to columns, validation export/import, 175+ functions.

## Testing

- Core: 58+ tests in `calc.rs`, 15 in `xlsx.rs`, 2 round-trip tests in
  `roundtrip.rs`, 6 in `csv.rs` (`parses_quotes_newlines_and_detects_delimiter`,
  `imports_values_formulas_dates_and_latin1`, `exports_with_quotes_and_round_trips`,
  `export_uses_english_conventions_and_handles_empty_sheets`,
  `import_enforces_limits_and_reports_truncation`,
  `rejects_empty_binary_and_detects_names`); 6 ODS integration tests in
  `tests/ods.rs` (`ods_roundtrip_preserves_cells_formulas_formats_and_layout`,
  `openformula_conversion_handles_refs_functions_and_errors`,
  `imports_foreign_ods_with_styles_repeats_dates_and_notes`,
  `imported_xlsx_basis_survives_ods_roundtrip_and_reports_missing_features`,
  `huge_repeats_are_clamped_to_the_calc_limits`,
  `bad_or_foreign_ods_files_are_rejected_with_clear_errors`); new tests
  `json_limits_validation_rules_formula_size_and_list_scan`,
  `pivot_compute_refuses_huge_ranges_and_too_many_labels`.
- Browser: `test_calc_functions.py`, `test_print_import_export.py`,
  `test_regressions.py`, `test_sheet_names.py`, `test_user_data.py`, `test_csv.py`,
  `test_ods.py`.

## Changelog

- 2026-12-28: ODS import and export; OpenFormula conversion; new EN/RU
  strings; 6 core tests and browser test `test_ods.py`.
- 2026-12-28: CSV/TSV import and CSV export; new strings in EN/RU catalogs.
- 2026-12-28: hard caps for data validation rules and pivot evaluation;
  linear-time pivot label lookup; new EN/RU messages; tests.
- Earlier: see `git log -- crates/strudel-core/src/calc.rs`.
