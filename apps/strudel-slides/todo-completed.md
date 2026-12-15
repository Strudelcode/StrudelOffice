# StrudelSlides Completed Tasks

- [2026-12-11] Defined product purpose, initial scope and target formats.

## 2026-12-15 — Memory accounting foundation
- Added model-level retained-heap estimates for document/workbook/presentation data.
- Added regression coverage that verifies estimates grow when substantial text is retained.

## 2026-12-15 — Bounded presentation history
- Added a 64 MiB estimated retained-presentation budget alongside the 50-snapshot history limit.
- Added visible undo-depth diagnostics to the status bar.

- Virtualized slide navigation rows to avoid constructing UI widgets for every slide in large presentations.
- Prevented oversized presentation snapshots from being cloned into undo history when they exceed the 64 MiB budget.
