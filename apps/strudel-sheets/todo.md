# StrudelSheets TODO

## P0 — First usable spreadsheet
- [ ] Create Rust application entry point and shared shell integration.
- [ ] Implement workbook, worksheet, cell, range and style models.
- [ ] Implement grid navigation, selection, editing and clipboard operations.
- [ ] Implement undo/redo and safe local save/reopen.
- [ ] Implement formula bar and formula tokenizer/parser.
- [ ] Implement arithmetic expressions, cell references and dependency recalculation.
- [ ] Add common formula error values and tests.
- [ ] Add en/de/it translations and keyboard shortcuts.

## P1 — Daily spreadsheet workflows
- [ ] Relative, absolute and mixed references.
- [ ] Common math, logical, text, date/time, statistical and lookup functions.
- [ ] Number formats, borders, fills, alignment and conditional formatting.
- [ ] Multiple sheets, row/column operations and freeze panes.
- [ ] Sorting, filtering, tables, named ranges and data validation.
- [ ] CSV import/export and initial XLSX/ODS support.
- [ ] Charts, print setup and PDF export.

## P2 — Advanced analysis
- [ ] Pivot-style summaries and advanced chart editing.
- [ ] External data import from local files.
- [ ] Advanced formula compatibility and calculation performance.
- [ ] Expanded XLSX/ODS round-trip compatibility.

## Acceptance rule
Formula results must be deterministic and tested. Never display a successful calculation for an unsupported or invalid formula.
