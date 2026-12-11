# StrudelSheets TODO

Follow this order: first make the application start and load correctly, then protect workbook data, then implement the spreadsheet engine and user features.

## Phase 0 — App startup and loading
- [x] Add initial Rust binary/shell.
- [ ] Verify startup on Windows, macOS and Linux.
- [ ] Integrate shared startup/runtime initialization: logging, settings, paths, localization, theme and workbook services.
- [ ] Load original StrudelSheets logo, app icon and bundled resources; handle missing/corrupt resources.
- [ ] Add first-run welcome screen, recent workbooks and About/version information.
- [ ] Add GUI smoke test for the main window.

## Phase 1 — Workbook lifecycle and safety
- [x] Implement versioned workbook/worksheet/cell data model with validated serialization.
- [x] Implement versioned create/open/save primitives using shared bounded atomic file storage.
- [ ] Connect save/open to the spreadsheet window and add Save As dialogs.
- [ ] Add autosave, recovery snapshots and unsaved-change protection.
- [ ] Add recent workbooks and reopen-last-session.
- [ ] Add file validation, size limits and useful error messages.
- [ ] Test corrupted, read-only, interrupted and large workbook files.

## Phase 2 — Core spreadsheet engine
- [ ] Implement cells, ranges, rows, columns and styles.
- [x] Add initial editable grid, cell selection and 12-column/40-row viewport.
- [ ] Add keyboard navigation, selection ranges and clipboard.
- [x] Add cell-level undo/redo command history to the grid editor.
- [ ] Add bounded/coalesced undo history for multi-cell operations and formatting.
- [x] Implement arithmetic formula parser with precedence, parentheses, unary operators and cell references.
- [x] Detect circular references, division by zero, invalid references and text arithmetic.
- [ ] Add formula bar and expand tokenizer/parser for ranges and functions.
- [ ] Implement arithmetic, cell references and dependency graph.
- [ ] Implement deterministic recalculation and common error values.
- [ ] Add formula engine unit and property tests.

## Phase 3 — Everyday spreadsheet workflows
- [ ] Relative, absolute and mixed references.
- [ ] Common math, logical, text, date/time, statistical and lookup functions.
- [ ] Number formats, borders, fills, alignment and conditional formatting.
- [ ] Multiple sheets, row/column operations and freeze panes.
- [ ] Sorting, filtering, tables, named ranges and data validation.
- [ ] CSV import/export and initial XLSX/ODS support.
- [ ] Charts, print setup and PDF export.

## Phase 4 — Advanced analysis and compatibility
- [ ] Pivot-style summaries and advanced chart editing.
- [ ] External data import from local files.
- [ ] Advanced formula compatibility and calculation performance.
- [ ] Expanded XLSX/ODS round-trip corpus and compatibility reports.
- [ ] Add malformed-file, large-file and regression tests.

## Acceptance rule
Formula results must be deterministic and tested. Never display a successful calculation for an unsupported or invalid formula. A feature must save and reopen correctly.
