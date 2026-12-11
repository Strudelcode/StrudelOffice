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
- [ ] Add reopen-last-session and test recent-workbook recovery (recent-file reopen and clear-history controls are implemented; execution is pending).
- [ ] Add file validation, size limits and useful error messages.
- [ ] Test corrupted, read-only, interrupted and large workbook files.

## Phase 2 — Core spreadsheet engine
- [ ] Implement cells, ranges, rows, columns and styles.
- [x] Add initial editable grid, cell selection and 12-column/40-row viewport.
- [ ] Add range selection and robust multi-cell clipboard integration (single-cell copy, TSV paste and basic navigation are implemented; verification pending).
- [x] Add cell-level undo/redo command history to the grid editor.
- [ ] Add bounded/coalesced undo history for multi-cell operations and formatting.
- [x] Implement arithmetic formula parser with precedence, parentheses, unary operators and cell references.
- [x] Detect circular references, division by zero, invalid references and text arithmetic.
- [ ] Verify formula bar, range references and common formula functions with passing tests (implementation and regression tests are present).
- [ ] Implement arithmetic, cell references and dependency graph.
- [ ] Implement deterministic recalculation and common error values.
- [ ] Add formula engine unit and property tests.

## Phase 3 — Everyday spreadsheet workflows
- [ ] Relative, absolute and mixed references.
- [ ] Add logical, text, date/time and lookup functions; common math/statistical functions SUM, AVERAGE, MIN, MAX, COUNT, ABS, ROUND, SQRT and POWER are implemented with tests pending.
- [ ] Number formats, borders, fills, alignment and conditional formatting.
- [ ] Add row/column operations and freeze panes (multiple-sheet add, rename and removal controls are implemented; verification pending).
- [ ] Sorting, filtering, tables, named ranges and data validation.
- [ ] Verify CSV import/export tests; implement XLSX/ODS support.
- [ ] Charts, print setup and PDF export.

## Phase 4 — Advanced analysis and compatibility
- [ ] Pivot-style summaries and advanced chart editing.
- [ ] External data import from local files.
- [ ] Advanced formula compatibility and calculation performance.
- [ ] Expanded XLSX/ODS round-trip corpus and compatibility reports.
- [ ] Add malformed-file, large-file and regression tests.

## Acceptance rule
Formula results must be deterministic and tested. Never display a successful calculation for an unsupported or invalid formula. A feature must save and reopen correctly.

## Implemented in the current development branch (verification pending)
- Formula bar with cell-address jump box and direct value/formula editing.
- Common aggregate and scalar math functions, including bounded cell-range evaluation.
- Basic arrow/Tab/Enter navigation, single-cell copy and bounded TSV paste; edit history is capped at 500 cell changes.
- Worksheet rename/removal with a one-sheet minimum and active-index correction.
- Recent-workbook menu with reopen and clear-history actions.
- CSV import/export toolbar actions for the active worksheet; importing is blocked while unsaved workbook changes exist.
- [ ] Verify keyboard shortcuts, formula bar, range functions, TSV clipboard, recent-file actions and worksheet lifecycle on a compiled build.
- [ ] Verify selected-cell block viewport, formula/name-box focus commits and formula refresh when switching worksheets.
