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
\n## 2026-12-11 — Cross-platform file safety\n- Added regression coverage for atomic replacement of an existing native document.\n- Added regression coverage proving invalid documents cannot replace an existing saved file.\n- These tests now run in the Windows, macOS and Linux CI matrix.\n