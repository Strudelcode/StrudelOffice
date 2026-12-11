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
