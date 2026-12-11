# StrudelSheets

**StrudelSheets is the spreadsheet application in StrudelOffice.**

It aims to provide reliable spreadsheet editing and calculation with a real formula engine, multi-sheet workbooks and offline-first file handling.

## Scope

Workbook and worksheet management, cell editing, formulas, formatting, references, sorting, filtering, validation, charts, print setup and staged data-analysis workflows.

## Formats

XLSX, ODS and CSV import/export; PDF export. Formula and formatting compatibility must be measured with real workbook fixtures.

## Engineering

The workbook model, formula parser/evaluator and spreadsheet operations belong in domain crates (`sheets-model`, `sheets-formula`, `sheets-engine`); this app owns composition and UI.

See `todo.md`, `todo-completed.md` and `changelog.md`. Follow the repository's `instruction.md`.
