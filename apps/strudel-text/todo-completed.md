
## 2026-12-15 — Atomic plain-text export
- Routed TXT export through the shared atomic file service and document validation.
- Added regression coverage for replacing an existing TXT destination safely.
# StrudelText — Completed TODO

## 2026-12-11
- Added a dedicated Rust-native StrudelText application entry point.
- Added a versioned document model with serialization/deserialization tests.
- Added local .stext load/save and TXT import/export workflows.
- Added file-size validation and typed errors.
- Added temporary-file-based save flow.
- Added basic editing surface, document title, zoom and font-size controls.
- Added word, character and line counters.
- Added initial en/de/it strings and New/Open/Save keyboard shortcuts.
- Added detailed product and engineering analysis.

## 2026-12-11 — Editor milestone 2
- Added bounded (100-step) document snapshot undo/redo history.
- Added Ctrl/Cmd+Z, Ctrl/Cmd+Y and Shift+Ctrl/Cmd+Z shortcuts plus toolbar controls.
- Added regression tests for undo/redo, redo-branch invalidation and history bounds.
- Added interactive A4/Letter page size and four configurable margins.
- Connected saved page geometry to the page canvas dimensions and content margins.

## 2026-12-11 — Native document validation
- Added centralized document validation for supported format version, title length/control characters, body size, finite page dimensions and safe margins.
- Applied validation on native document load and before atomic save.
- Added regression tests for invalid geometry, invalid title metadata and supported A4/Letter sizes.

## 2026-12-11 — Save and page geometry polish
- Added Save As via the File menu and Ctrl/Cmd+Shift+S.
- Corrected the page canvas content area so the selected paper dimensions and configured margins determine the usable editor area.

## 2026-12-11 — Cross-platform file safety
- Added regression coverage for atomic replacement of an existing native document.
- Added regression coverage proving invalid documents cannot replace an existing saved file.
- These tests now run in the Windows, macOS and Linux CI matrix.

## 2026-12-11 — Typing performance and bounded memory
- Added shared app accent theme tokens: orange for StrudelText, green for StrudelSheets and violet for StrudelSlides.
- Applied restrained accent styling to selection, hover, active controls and hyperlinks across the shared app shell.
- Replaced per-change full-document history cloning with snapshots coalesced after a 450 ms typing pause.
- Added a 32 MiB estimated undo-history memory budget and 100-snapshot upper bound.
- Cached document word, character and line counts and refresh them after a 250 ms idle interval rather than traversing the full text on every frame.
- Added regression tests for history coalescing and memory-budget enforcement.

## 2026-12-11 — Find and replace
- Added an English/German/Italian find-and-replace dialog.
- Added literal replace-all with match count and undo integration.
- Added regression tests for replacements and empty search queries.

## 2026-12-15 — Memory accounting foundation
- Added model-level retained-heap estimates for document/workbook/presentation data.
- Added regression coverage that verifies estimates grow when substantial text is retained.

## 2026-12-15 — Startup and history accounting
- Removed one unnecessary initial document clone by moving the document into the live editor and retaining only the baseline undo snapshot.
- Undo history estimates now use owned string capacities rather than string lengths.
- Added a lightweight model-memory estimate to the status bar; this estimate is not process RSS.

## 2026-12-15 — Streaming export and decode safety
- [x] Enforce the 25 MiB document limit in direct decode calls.
- [x] Stream escaped HTML to an atomic temporary file using an 8 KiB buffer.

## 2026-12-15 — Event-driven recovery and idle CPU
- Removed the permanent repaint timer for dirty documents; only pending history/statistics/recovery work schedules another frame.
- Recovery writes now occur once after an edit burst, with a 10-second retry backoff after I/O failure.
- Undo and redo schedule recovery; new/open/recover/save reset the pending state correctly.
- Added regression tests for one-write-per-burst and failure backoff (not executed).
