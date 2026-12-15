# Performance and memory engineering

## Product goal

StrudelOffice should feel immediate while using memory in proportion to the actual document and visible work. It must not trade away correctness, formatting fidelity, accessibility or crash safety merely to produce a low memory number.

## Rules

1. Never serialize, paginate, spell-check or recalculate an entire document synchronously for every keystroke.
2. Keep the semantic document model separate from disposable layout/render caches.
3. Track document revisions and invalidate only affected paragraphs, pages, cells or slide objects.
4. Render visible content first; virtualize long documents, large worksheets and slide lists.
5. Prefer rope or piece-table text storage for large editable buffers once the editor engine is separated from egui.
6. Use command/delta-based undo where possible. Any snapshot fallback must have a documented count and memory budget.
7. Cache expensive counts, formula results and measurements; invalidate them by dependency/revision rather than by every UI frame.
8. Keep background work cancellable and publish results only if the document revision still matches.
9. Avoid unbounded caches and duplicate full-size buffers. Make caches measurable and evictable.
10. Benchmark on representative low-memory devices as well as modern desktops.

## Current StrudelText optimizations

- Undo snapshots are coalesced until 450 ms after the last edit.
- History is bounded to 100 snapshots and an estimated 32 MiB.
- Word, character and line counts are refreshed after 250 ms of inactivity instead of being traversed every frame.
- The current editor still uses one contiguous Rust String and egui's multiline TextEdit; it is not yet a rope-backed virtualized text renderer.

## Target benchmark corpus

- 1-page plain-text letter.
- 100-page text report.
- 500-page long document with headings, tables and images.
- Large spreadsheet with formula dependency chains and filtered ranges.
- Presentation with many slides and large images.
- Complex imported DOCX/XLSX/PPTX files and malformed-file fixtures.

## Metrics

Measure cold start, warm start, keystroke-to-visible-update latency, scroll frame time, layout invalidation time, save time, peak resident memory, undo memory, import/export time and cache hit rates.

Record hardware, OS, build profile, document fixture and test procedure. Do not publish performance claims without reproducible measurements.


## Spreadsheet and presentation engines

- Spreadsheet formulas are evaluated from the current cell model on demand; no stale cached result may be shown. Formula evaluation must be deterministic and explicitly report unsupported operations, invalid references, division by zero and circular dependencies.
- Cell input and computed value are separate concepts. Future calculation caches must be disposable and keyed by workbook revision/dependency state.
- Presentation geometry is stored in document coordinates, never in screen pixels. UI zoom and pan must not mutate slide object bounds.
- Slide object order is the z-order. Reordering objects must be a model command so it can later participate in undo/redo.
- Both engines must validate input before mutating persisted documents and must round-trip through versioned serialization tests.


## Shared bounded-cache primitives

The shared `office-ui::cache` module provides a byte- and entry-bounded LRU cache for disposable layout, formula, thumbnail and preview data. Callers must provide a realistic retained-heap estimate; the cache exposes retained estimated bytes, limits and eviction counts. Oversized entries are returned to the caller rather than retained. `MemorySnapshot` provides a common point-in-time breakdown for document, undo, cache and decoded-asset estimates.

These counters are engine-level accounting, not operating-system memory measurements. Every app must keep process RSS/private working set benchmarks separate, and must clear document-scoped caches when a file closes. The primitive is available to engines now; adoption must happen at each cache owner so limits are specific to the resource and workload.
