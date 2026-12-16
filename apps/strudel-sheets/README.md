# StrudelSheets

StrudelSheets is the spreadsheet application in StrudelOffice. It is a native Rust/egui desktop application designed for offline-first workbook editing.

## Current implementation

The current editor includes an interactive cell grid, formula bar and cell navigation, workbook and sheet operations, local save/open, CSV import/export, clipboard TSV handling, bounded cell undo/redo, formula evaluation, formatting, charts, data tools, table filtering/sorting, validation rules, worksheet audits, statistics, what-if scenarios, query plans and a cooperative calculation scheduler.

This is an actively evolving spreadsheet editor, not a finished Excel replacement. Formula dependency graph integration with every workbook mutation, complete XLSX/ODS compatibility, printing, advanced chart editing and full accessibility verification remain open.

## Build and test

    cargo run -p strudel-sheets
    cargo test -p strudel-sheets

Read Analyse.md for the full target experience and architecture. The suite-wide German handbook is ../../HANDBUCH.md. Maintain todo.md, todo-completed.md and changelog.md.
