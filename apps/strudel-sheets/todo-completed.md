
## 2026-12-15 — Incremental formula dependency graph
- Added per-worksheet forward/reverse dependency maps for supported cell and range references.
- Cell edits invalidate only the edited formula and its transitive dependants; unrelated formula results remain cached.
- Formula edits rewire dependency edges; sort/clear/load/clone rebuild graph state.
- Enforced a 250,000-edge graph ceiling and safe full-invalidation fallback for unsupported or oversized dependency extraction.
- Added tests for transitive invalidation, range expansion, formula rewiring, deserialization rebuild and fallback behavior.

## 2026-12-15 — Bounded formula result cache
- Added a per-worksheet cache for numeric formula results, capped at 4,096 entries with fixed-size values.
- Invalidates cached results after cell edits, range clearing and sorting; cache is disposable and excluded from workbook serialization.
- Added regression coverage for repeated reads and recalculation after an input edit.
# StrudelSheets Completed Tasks

- [2026-12-11] Defined product purpose, initial scope and target formats.

## 2026-12-15 — Memory accounting foundation
- Added model-level retained-heap estimates for document/workbook/presentation data.
- Added regression coverage that verifies estimates grow when substantial text is retained.

## 2026-12-15 — Bounded editing history and paste
- Added an 8 MiB estimated retained-data budget to the existing 500-operation undo/redo history.
- TSV paste validates the entire destination rectangle before changing any cells.
- TSV paste now trims history once per batch instead of rescanning history for each pasted cell.

## 2026-12-15 — Compact worksheet storage
- Replaced in-memory string cell keys with compact `(row, column)` coordinates, reducing per-cell key allocation and comparison overhead.
- Preserved the existing address-based JSON representation and duplicate-address validation during deserialization.
- Added regression coverage for address-format compatibility and coordinate round trips.
