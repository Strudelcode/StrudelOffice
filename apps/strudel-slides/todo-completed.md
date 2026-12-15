
## 2026-12-15 — Compact object and metadata undo
- Added delta-based history entries for object inspector edits and slide metadata/page-size edits; structural operations and canvas drags retain bounded full snapshots.
- Removed full presentation cloning from every object inspector edit and full slide cloning from every metadata-panel frame.
- Added stable per-selection/per-slide baselines and coalescing for consecutive edits to the same object or metadata.
- Unified history budgeting across undo and redo with 50 steps and 64 MiB estimated retained memory.
- Added undo/redo and relative memory-footprint regression tests for delta entries.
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

## 2026-12-15 — Resource limits and visibility culling
- [x] Reject presentation payloads above 50 MiB before deserialization and before file allocation.
- [x] Bound slides, objects, text, notes, titles and image metadata; enforce slide/object duplication and Add Slide limits.
- [x] Skip fully off-canvas objects before creating hit-test interactions or painting.

## 2026-12-15 — Canvas frame-cost reduction
- Skip objects outside the active UI clip rectangle before hit testing and painting.
- Render image placeholder alt text by reference instead of allocating a formatted String on every frame.
- Spatial indexing remains open; current culling still scans the active slide's object list.
