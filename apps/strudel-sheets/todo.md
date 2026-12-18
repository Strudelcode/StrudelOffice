## 2026-12-15 — Worksheet model consistency
- [x] Enforce case-insensitive unique names when replacing a worksheet, not only when creating, renaming or decoding sheets.
- [ ] Add mutation-sequence/property tests across create, rename, replace and remove operations.

## 2026-12-15 — Extended scientific and number-theory formulas
- [x] Add trigonometric, inverse-trigonometric, angle conversion and hyperbolic functions.
- [x] Add bounded factorial, GCD/LCM, combinations and permutations.
- [x] Support digit-bearing function names (LOG10) without breaking A1-style references.
- [x] Correct SIGN(0) and cover negative EVEN/ODD behavior.
- [ ] Expand the formula parser into a compiled AST with typed values, comparisons, text and logical functions.

## 2026-12-15 — Formula engine expansion
- [x] Add additional scalar math, rounding and population/sample statistical functions with explicit argument/domain checks.
- [x] Remove MEDIAN's second full copy of the input vector by sorting the owned argument buffer in place.
- [ ] Replace the recursive parser with a compiled bounded formula AST and typed value system (including text and boolean values).
- [ ] Add cancellable background recalculation and calculation progress for large dependency chains.

## 2026-12-15 — Streaming persistence
- [x] Serialize workbook JSON directly into a byte-limited temporary file; enforce the 64 MiB limit during writing instead of after allocating a complete encoded buffer.
- [x] Keep the previous workbook and backups intact when the streaming writer rejects an oversized save.
- [ ] Benchmark 100k/500k-cell save peak memory, throughput and UI responsiveness on low-memory hardware.
- [ ] Add cancellable background save/export handoff so large workbooks do not block the UI thread.

# StrudelSheets TODO

## Mandatory performance and memory requirements

These requirements apply to every feature in StrudelSheets; they are not optional future polish. Follow the suite-wide budgets and rules in the root ARCHITECTURE.md. A blank app/document must remain lightweight, and a powerful feature must not require loading or recalculating the entire file.

- [ ] Measure empty-app and blank-document memory before adding more UI or default resources; keep the blank document within the shared 20 MiB incremental target.
- [ ] Keep the semantic model independent from rendering/layout caches; all caches must be disposable, revision-keyed and strictly bounded.
- [ ] Render only visible content plus small overscan; large files must not create one UI object/widget per off-screen item.
- [ ] Never deep-clone the whole document/model on a keystroke, selection change, frame or ordinary edit.
- [ ] Use incremental commands/deltas for undo; enforce byte budgets as well as item-count limits.
- [ ] Move expensive work off the UI thread with cancellation, bounded queues and progress reporting.
- [ ] Add small/medium/large fixtures, peak/idle memory benchmarks, frame-time checks and memory-release tests.
- [ ] Verify memory is released or caches are trimmed after closing a document and switching to a smaller one.
- [ ] Keep optional resources lazy-loaded; do not preload large fonts, images, previews or format adapters without need.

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
- [ ] Enforce sparse storage: empty cells and unused rows/columns must allocate no cell records; million-row empty regions remain cheap.
- [ ] Replace heap-allocated string cell keys with compact row/column coordinates where benchmarks confirm lower memory and lookup cost.
- [ ] Virtualize rows and columns: allocate widgets and formatted display values only for the visible viewport plus bounded overscan.
- [ ] Add a dependency graph and dirty-cell queue; editing one cell recalculates only affected formula dependants.
- [ ] Cache formula results by cell revision and bound/evict calculated and formatted-value caches.
- [ ] Use compact delta-based undo for edits, formatting and multi-cell operations; never clone the whole workbook per edit.
- [ ] Parse large imports in bounded batches/streams with cancellation and explicit decompressed-size limits.
- [x] Implement persistent cell formatting model (bold, italic, underline, text/fill colours and number formats) with backward-compatible decoding.
- [x] Add row height/column width metadata, hide/show rows and columns, and bounded range clearing/sorting.
- [ ] Implement row/column insertion and deletion, borders, alignment and conditional formatting.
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
- [ ] Add logical, text, date/time and lookup functions; common math/statistical functions SUM, AVERAGE, MIN, MAX, COUNT, MEDIAN, PRODUCT, ABS, INT, MOD, ROUND, SQRT and POWER are implemented with regression tests pending.
- [x] Add number formats, text/fill colours and basic font emphasis.
- [ ] Add borders, alignment and conditional formatting.
- [ ] Add row/column operations and freeze panes (multiple-sheet add, rename and removal controls are implemented; verification pending).
- [x] Add bounded stable range sorting by numeric, text or evaluated formula values; update relative row references when formulas move.
- [ ] Add filter views, tables, named ranges and data validation.
- [ ] Verify CSV import/export tests; implement XLSX/ODS support.
- [ ] Charts, print setup and PDF export.

## Phase 4 — Advanced analysis and compatibility
- [x] Add an interactive pivot-table workflow with row/column grouping, six aggregations, totals and refreshable snapshot results (verification pending).
- [ ] Add persistent pivot definitions, calculated fields, report filters and drill-through to source rows.
- [x] Expose two independently configured table filter conditions with AND/OR matching in the interactive viewer; empty OR filters correctly preserve all rows (verification pending).
- [x] Export all filtered/sorted table-view rows to a new worksheet with sparse blanks, typed values, protection checks and atomic batch writes (verification pending).
- [x] Add selectable text/numeric table filter operators, two-condition AND/OR filtering and per-column summary statistics; reject numeric summary overflow (verification pending).
- [x] Add an optional second sort key to the saved-table viewer and expose pivot source-field names beside field indices (verification pending).
- [x] Export pivot snapshots into a new worksheet with labels and totals using an atomic, protection-checked batch write (verification pending).
- [x] Export the complete filtered/sorted table-view snapshot—not only its current page—to a new worksheet with bounded, protection-checked atomic writes (verification pending).
- [x] Add source contains filtering and percentage-of-row/column/grand-total display modes to interactive pivot tables (verification pending).
- [ ] Benchmark blank workbook, million-row sparse sheet, 100k populated cells, formula-heavy workbook, large sort/filter and close/release.
- [ ] Enforce the shared RAM, recalculation-latency, scroll-frame and idle-CPU budgets on low-memory hardware.
- [ ] Ensure closing a workbook releases formula graphs, import buffers and workbook-specific caches.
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

## Additional implementation in the current development branch (verification pending)
- Cell formatting and row/column layout settings are serialized with the workbook; old workbook files default missing style/layout fields safely.
- The grid now applies hidden row/column state, custom dimensions and cell text/fill colours. Number formats affect the selected-cell value display.
- Added bounded range sorting and clearing operations; sort keys can use evaluated formula results. Full range selection, filter views and multi-cell undo remain open work.

## Latest engine implementation (verification pending)
- [x] Replace per-cell address strings with compact numeric coordinates while preserving address-keyed JSON serialization.
- [x] Add a bounded, non-serialized numeric formula-result cache (4,096 entries) with invalidation after cell edits, range clears and sorting.
- [x] Replace whole-sheet cache invalidation with a bounded dependency graph and targeted transitive dependant invalidation.
- [ ] Add cache hit/miss and recalculation timing diagnostics plus large formula-chain benchmarks.

## 2026-12-15 — Incremental formula engine progress
- [x] Add a disposable numeric formula-result cache with a 4,096-entry cap.
- [x] Build forward/reverse formula dependency maps for direct references and bounded ranges.
- [x] Invalidate only transitive formula dependants after a cell edit; preserve unrelated cached results.
- [x] Rewire dependency edges after formula edits and rebuild after sort, clear, clone and decode.
- [x] Bound dependency storage to 250,000 edges and fall back to safe whole-sheet invalidation when extraction is unsupported or too large.
- [ ] Replace synchronous recursive evaluation with a cancellable, budgeted calculation scheduler.
- [ ] Add a compiled formula AST cache and locale-aware formula syntax.
- [ ] Benchmark formula chains, large ranges, graph memory, recalculation latency and high-fan-out edits on real builds.

- [x] Maintain dependency edge counts incrementally so ordinary cell edits do not rescan the entire formula graph.
- [x] Track formula recursion with compact coordinates; avoid per-cell address string allocations during range evaluation.
- [x] Enforce 512-cell formula dependency depth and 128-level parser nesting limits.


## 2026-12-15 — Batched worksheet mutations
- [x] Add `Worksheet::set_many` with all-input validation before any workbook mutation.
- [x] Deduplicate repeated cell coordinates deterministically and skip no-op values.
- [x] Rewire formula dependency edges for changed formulas and invalidate the union of affected dependants once per batch.
- [x] Route TSV paste through the batch API, append undo entries in one pass and cap clipboard input at 4 MiB before parsing.
- [ ] Add a cancellable background calculation scheduler and benchmark 10k-cell paste/recalculation on real builds.


## Background resource policy
- [x] Use the shared foreground lifecycle gate: skip app update work while minimized, fully occluded or unfocused, without unloading the active document model.
- [ ] Add per-app cache eviction and cancellable worker pause/resume when those subsystems are introduced; keep restore immediate and preserve unsaved state.


## Workbook resource safety — 2026-12-15
- [x] Enforce a 64 MiB maximum workbook payload for direct decode, file read and save.
- [x] Limit workbooks to 256 worksheets, 250,000 populated cells per worksheet, 500,000 populated cells total and 100,000 row/column metadata entries per sheet.
- [x] Enforce populated-cell limits before single/batch mutation and formatting-only cell allocation.
- [x] Keep default formatting sparse: do not retain blank cells with default style.
- [ ] Run the new resource-limit tests and benchmark 100k populated cells on a low-memory reference machine.

- [x] Route normal edits, TSV batches, undo/redo and formatting-only cell creation through workbook-wide capacity checks; allow batches to replace cells at capacity when they also clear an equivalent number.

- [x] Bound cell text to 1 MiB per cell and 16 MiB total text/formula bytes per workbook; validate CSV replacement against the same budgets.
- [x] Bound worksheet/workbook names and row/column dimension/visibility metadata, including workbook-wide metadata count.
- [x] Route row-height, column-width, hide/show and CSV replacement through workbook-level capacity checks.


## 2026-12-15 — Logical and comparison formulas
- [x] Add numeric comparison operators (=, <>, <, <=, >, >=) with explicit precedence below arithmetic.
- [x] Add TRUE/FALSE, IF, AND, OR, XOR, NOT, SUMSQ, QUOTIENT, ROUNDUP, ROUNDDOWN and MROUND.
- [ ] Add short-circuit evaluation for IF/AND/OR so unused branches do not trigger errors or unnecessary recalculation.
- [ ] Add string/date formula values and locale-aware separators as a separate typed formula-engine milestone.
- [ ] Run formula regression tests and fuzz malformed expressions on a local Rust toolchain.


## 2026-12-16 — Spreadsheet analysis foundations
- [x] Add a bounded chart-data model for column, bar, line, area, scatter and pie charts.
- [x] Add automatic linear/logarithmic axis tick calculation, reusable scene primitives, egui painting and safe SVG output.
- [x] Add immutable table snapshots with multi-column stable sorting, filter expressions, unique-value extraction, summaries and bounded paging.
- [x] Add reusable validation rules for whole numbers, decimals, text length, list membership, literal text patterns and date serial ranges.
- [ ] Persist chart objects, table definitions and cell validation metadata in workbook format v2 and expose them in the ribbon UI.


## 2026-12-16 — Integrated worksheet data tools
- [x] Add an interactive data-tools window for search, text replacement, transpose, duplicate-row removal, fill/copy/linear-series and split-to-columns.
- [x] Keep mutating operations bounded to 10,000 undo-snapshot cells and record actual changed cells in the existing undo/redo history.
- [x] Add search-result navigation to the matching worksheet cell.
- [ ] Add persistent table/filter definitions, multi-column sort controls and full clipboard-aware range selection.


## 2026-12-16 — Table and audit workflows
- [x] Add an interactive read-only table view with bounded ranges, filtering, stable sorting and pagination.
- [x] Add a worksheet audit window for formula errors, inconsistent patterns, duplicates, blank gaps, external references, volatile functions and oversized formulas.
- [x] Allow audit issues with cell addresses to navigate directly to the affected cell.
- [ ] Persist table definitions and cell validation rules as versioned workbook metadata.


## 2026-12-16 — Cell validation workflow
- [x] Add an interactive per-cell validation editor for decimal ranges, whole numbers, allowed lists, required text and unrestricted values.
- [x] Enforce active rules for direct edits and TSV paste before workbook mutation.
- [x] Bound session-only validation definitions to 10,000 cells and validate rule definitions before applying them.
- [ ] Persist validation rules in the versioned workbook schema and enforce them in imports, fill operations and scenario changes.


## 2026-12-16 — Dependency graph correctness
- [x] Repair the dependency graph module's malformed collection import.
- [x] Replace repeated linear membership scans in transitive invalidation ordering with a bounded ordered set.
- [x] Add rollback coverage for failed dependency replacement and ordering/uniqueness coverage for multi-root invalidation.
- [ ] Execute the dependency graph suite and stress matrix with the pinned Rust toolchain; integration with workbook mutation remains open.


## 2026-12-16 — Financial formula functions
- [x] Add bounded PV, FV, PMT and NPER annuity calculations.
- [x] Add NPV, IRR, SLN, SYD and DDB investment/depreciation functions.
- [x] Expand math and logical functions with guarded rounding, combinatorics, trigonometry, IFERROR, IFNA, IFS and CHOOSE.
- [ ] Add financial function help/autocomplete to the formula editor and verify formulas against an external spreadsheet compatibility corpus.


## 2026-12-17 — Date/time calculation
- [x] Add Gregorian date arithmetic and Excel 1900 serial conversion with serial-60 handling.
- [x] Register core date/time, month-end, working-day and day-count functions in the formula AST.
- [x] Support bounded holiday ranges for WORKDAY and NETWORKDAYS.
- [ ] Add date/time cell display formats and locale-aware date parsing.
- [ ] Add WORKDAY.INTL, WEEKNUM/ISOWEEKNUM, YEARFRAC and additional calendar conventions.
- [ ] Execute formula and calendar regression tests with the pinned Rust toolchain.
