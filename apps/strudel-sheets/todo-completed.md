
## 2026-12-15 — Incremental formula calculation safeguards
- Added direct and bounded-range dependency extraction with forward/reverse worksheet maps.
- Cell edits invalidate only transitive formula dependants; unrelated cached results remain retained.
- Formula edits rewire edges; sort, clear, clone and decode rebuild graph state.
- Added constant-time dependency-edge accounting and a safe full-invalidation fallback beyond 250,000 edges or for unsupported references.
- Formula evaluation uses numeric coordinates, avoids per-cell address formatting/input cloning in ranges, and limits formula depth to 512 and parser nesting to 128.
- Added regression tests for dependency rewiring, range invalidation, unrelated cache retention, decode rebuild, fallback and calculation limits.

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

## 2026-12-15 — Batch mutation path
- [x] Add validation-atomic `Worksheet::set_many` with deterministic duplicate-coordinate handling and no-op suppression.
- [x] Invalidate the union of transitive formula dependants once per batch.
- [x] Route TSV paste through batch writes and enforce a 4 MiB clipboard-input cap before parsing.

## 2026-12-15 — Workbook resource safety
- Added a 64 MiB workbook input/output limit and bounded file reads before payload allocation.
- Bounded worksheet count, populated cells per sheet and workbook-wide, plus row/column metadata.
- Routed single-cell edits, TSV paste, undo/redo and formatting through workbook-wide capacity checks.
- Default formatting no longer retains blank cells; batch capacity accounts for cells removed in the same operation.
- Tests are authored but not executed.

- Fixed literal escaped newline sequences in two StrudelSheets Rust code blocks discovered during source review; compile verification is still pending.

- Bounded cell text to 1 MiB per cell and 16 MiB aggregate text/formula bytes per workbook; CSV replacement validates against the same limits.
- Bounded worksheet/workbook names and per-sheet/workbook-wide row/column metadata; UI edits route through guarded workbook methods.
