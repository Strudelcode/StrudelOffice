
- Dependency edge counts are maintained incrementally; ordinary cell edits do not scan all formulas just to enforce the graph-size ceiling. Graph construction/rebuild remains a bounded bulk operation.

## Implementation update — 2026-12-15 — Bounded formula evaluation
- Recursive evaluation now tracks `CellCoord` values instead of allocating canonical address strings for every visited formula. Range evaluation uses compact coordinate lookups and no longer formats an address or clones each cell input for every member.
- Formula chains are capped at 512 nested formula cells and parser nesting at 128 levels. Exceeding either limit returns a typed calculation-limit error instead of risking stack exhaustion.
- Range size remains capped at 10,000 cells. These limits are defensive ceilings, not performance benchmarks; large formula workbooks still need a cancellable calculation scheduler and measured latency tests.

## Implementation update — 2026-12-15 — Incremental formula dependencies
- Added an in-memory reverse dependency graph per worksheet. Direct references and bounded range references are expanded into dependency edges; editing a source cell walks only its dependent formula chain and removes those formula results from the cache.
- Unrelated cached formula results remain intact. Formula edits remove old edges and install new edges. Sort and range-clear operations rebuild the graph after their bulk mutations; decode and clone rebuild disposable graph state rather than serializing it.
- The graph is limited to 250,000 edges and each expanded range to 10,000 cells. If extraction is unsupported or limits are exceeded, the graph is discarded and the engine deliberately falls back to full cache invalidation. This prioritizes correctness over partial dependency tracking.
- This is targeted cache invalidation, not yet a full spreadsheet calculation scheduler: formula parsing still occurs on cache misses, recalculation is synchronous, and formula dependency graph memory/latency still needs benchmarking.

## Implementation update — 2026-12-15 — Formula result cache
- Formula results are cached per worksheet in a disposable, non-serialized cache capped at 4,096 numeric entries.
- Cell input edits, range clearing and sorting invalidate the cache; formatting changes do not trigger unnecessary recalculation.
- Cache storage is included in the model's retained-heap estimate. This is a bounded whole-sheet invalidation strategy, not yet dependency-aware dirty propagation.
# StrudelSheets — Product and Engineering Analysis

**Target:** a professional offline-first Rust spreadsheet application with workflows comparable to Microsoft Excel. This document describes the target, not completed features.

## Product experience

A workbook contains worksheets; each sheet contains a sparse grid of cells, row/column metadata, tables, drawings and named ranges. The interface should include a title/file area, contextual ribbon, name box, formula bar, virtualized grid, worksheet tabs and status bar. Keyboard navigation, selection, copy/paste and fill operations are essential.

## Workbook and grid
- Multiple worksheets: add, rename, duplicate, move, hide/show, protect and reorder.
- Sparse cell storage for large sheets; row/column insertion, deletion, resize and hide/show.
- Multi-cell and range selection, fill handle, freeze/split panes, name box and Go To.
- Find/replace, formula bar, multiple workbooks, safe save and recovery.

## Values and formatting
- Distinct text, numeric, boolean, date/time, formula and error value types.
- General, decimal, currency, accounting, percentage, date/time, scientific and custom number formats.
- Font, size, bold, italic, underline, borders, fill, alignment, wrapping, rotation and merge.
- Conditional formatting, cell styles, themes, format painter and protection.

## Formula engine
A dedicated Rust parser and typed formula AST; cell/range references; relative, absolute and mixed references; dependency graph; dirty propagation and deterministic recalculation; cycle detection and typed formula errors. Function families should include math, logic, statistics, text, date/time, lookup/reference and financial functions. Array formulas can follow later. Formula evaluation must be testable without the UI.

## Data tools
Sorting, multi-column sort, filters, tables, structured references, validation/dropdowns, remove duplicates, text-to-columns, grouping, subtotals and named ranges. Pivot-style aggregation can be staged later. CSV import/export needs delimiter and encoding controls.

## Charts, review and output
Column, bar, line, area, pie, scatter and combo charts with titles, axes, legends and labels. Later: sparklines and pivot charts. Comments/notes, workbook protection, gridlines, headings, zoom, freeze panes, formula display, print areas, repeated headers, page setup, print preview and PDF export. Accessibility requires keyboard cell navigation, semantic table headers and chart descriptions.

## File formats

XLSX and ODS import/export; CSV import/export; PDF export. Compatibility tests must cover formulas, formatting, merged cells, names, charts, relationships and external references. Macros and executable content must never run. Unknown package parts should be preserved when feasible and unsupported content clearly reported.

## Architecture

Separate workbook model, formula parser, evaluator, dependency graph, calculation scheduler, grid virtualization, renderer, command/undo layer, persistence and format adapters. UI state must not be the canonical cell store. Recalculation must be incremental and never freeze the UI.

## Localization, offline and security

Support English, German and Italian, with locale-aware date/number display and careful formula syntax handling. All editing, calculation, save and export operations work offline. No AI, cloud account or telemetry. Imported archives and formulas are untrusted; bound archive sizes and formula recursion, and never execute macros or external data connections.

## Delivery sequence

1. Workbook/cell model and native persistence.
2. Grid navigation, selection, editing and undo/redo.
3. Formula parser, typed values, evaluator and dependency graph.
4. Formatting, styles, rows/columns and multiple sheets.
5. Sorting, filters, tables, validation and named ranges.
6. Charts, print/PDF and XLSX/ODS compatibility.
7. Security, performance and cross-platform hardening.

## Current status

Only the initial shared application shell exists. No real spreadsheet grid, workbook model, formula engine or file-format adapter is implemented. Do not mark target features complete until they work end-to-end and are tested.


## Mandatory low-memory implementation contract

A spreadsheet must scale by populated data, not by the theoretical size of its grid. The suite-wide target for a blank workbook is at or below 20 MiB incremental memory over the empty app baseline.

Implementation requirements:
- Use sparse storage: empty cells, unused rows and unused columns must not allocate cell objects.
- Use compact numeric coordinates and intern/share repeated style data where measurements justify it; avoid per-cell heap strings for addresses and duplicate style objects.
- Virtualize the grid: create widgets and calculate display values only for visible rows/columns plus bounded overscan.
- Maintain a dependency graph and dirty-cell queue. Editing one input must recalculate only affected formulas, not the entire workbook.
- Cache formula results and formatted display values by cell revision; bound caches and invalidate only changed dependants.
- Keep recalculation deterministic, cancellable and scheduled in bounded background batches for large workbooks.
- Use compact range/row/column operations and delta-based undo; do not clone entire workbooks for each edit.
- Parse/import large CSV/XLSX/ODS data in streaming or bounded batches; never load unbounded decompressed content.
- Release workbook caches, formula graph memory and temporary import buffers when a workbook closes.

Performance release gates: benchmark blank workbook, million-row sparse sheet, 100k populated cells, formula-heavy workbook, large sort/filter, scrolling, recalculation, save and close. Record RAM, allocations, recalculation time, p95 frame time and idle CPU. Current prototypes are not considered compliant until measured.

## Implementation update — 2026-12-15
- In-memory cell keys now use compact numeric row/column coordinates instead of one heap-allocated address string per populated cell.
- The on-disk JSON remains address-keyed (`A1`, `B2`, …), so the storage change does not require a workbook format-version bump.
- Deserialization normalizes addresses into compact coordinates and rejects duplicate addresses that normalize to the same cell.
- Range clearing, sorting, lookup and memory estimates now operate on compact coordinates.
- Remaining high-priority engine work: dependency graph/dirty formula recalculation, bounded value caches, compact range undo and true viewport-widget virtualization. The current 12×40 visible block is a bounded navigation/rendering prototype, not a complete virtualized grid.


## Implementation update — 2026-12-15 — Batch mutation path
- Spreadsheet clipboard paste no longer calls the single-cell setter repeatedly. `Worksheet::set_many` first parses/validates every target and input, then applies changed cells, updates dependency edges and invalidates the union of transitive dependants in one graph walk.
- This avoids repeated graph traversal when a pasted range contains many upstream inputs. TSV payloads are capped at 4 MiB before parsing, and the existing 10,000-cell range cap still applies.
- The operation is validation-atomic: invalid input leaves the worksheet unchanged. Undo remains cell-delta based, with a single bounded history-trim pass after paste.


## Implementation update — 2026-12-15 — Workbook resource limits
- Workbook reads use the shared bounded reader with a 64 MiB ceiling; direct decode and save enforce the same payload cap.
- Validation bounds worksheets to 256, populated cells to 250,000 per sheet and 500,000 per workbook, and row/column dimension/visibility metadata to 100,000 entries per sheet.
- Interactive single-cell writes, TSV batches, undo/redo and formatting-only cells use workbook-level capacity checks; the worksheet retains its own local limit as a second guard.
- Default formatting does not allocate empty cells. Batch capacity accounting includes cells removed by the same batch.
- These are resource ceilings, not proof of the RAM target. Large-workbook benchmarks and compiled test runs remain required.


## Implementation update — 2026-12-15 — Cell payload and metadata ceilings
- Text cells are limited to 1 MiB each and all text/formula payloads together to 16 MiB per workbook. These checks happen before interactive writes and during decode.
- Workbook and worksheet names are bounded; row/column size and hidden-state metadata are capped at 100,000 entries per sheet and 250,000 across the workbook.
- Row/column controls and CSV sheet replacement now use workbook-level guarded APIs, so imports cannot silently bypass the workbook-wide budgets.
- The 64 MiB serialized workbook cap remains the final persistence boundary. These limits reduce unbounded growth but do not replace large-workbook memory benchmarks.
