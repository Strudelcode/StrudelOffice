# StrudelText TODO

## P0 — First reliable editor
- [x] Add a Rust-native application entry point separate from the generic shell.
- [x] Add versioned document data and serialization tests.
- [x] Add local open/save and plain-text import/export.
- [x] Add size guard, typed errors and temporary-file save flow.
- [x] Add first-pass English, German and Italian strings.
- [x] Add word, character and line counters, zoom and font-size display.
- [x] Add Save As and Ctrl/Cmd+Shift+S.
- [x] Derive page content dimensions from the selected paper size and configured margins.
- [x] Add cross-platform regression tests for replacing an existing file and preserving it after invalid save attempts.
- [x] Add bounded document snapshot history with undo/redo and redo-branch invalidation.
- [x] Coalesce undo snapshots during continuous typing and enforce a 32 MiB history budget.
- [x] Cache word/character/line counts and refresh after an idle interval instead of recalculating every frame.
- [x] Add regression tests for undo, redo, branch invalidation and history bounds.
- [ ] Add recovery snapshots and recent documents.
- [ ] Add cursor/selection model independent from egui TextEdit.

## P1 — Rich text and layout
- [ ] Replace the contiguous text buffer with a rope or piece-table model and incremental editing commands.
- [ ] Add viewport-based line rendering and incremental page-layout invalidation.
- [ ] Structured paragraphs/runs with character and paragraph styles.
- [ ] Selection-aware bold, italic, underline, color and font-family commands.
- [ ] Named styles and style inheritance.
- [ ] Bullets, numbering, indentation, tabs and paragraph spacing.
- [ ] Real page geometry, page breaks, pagination and rulers.
- [ ] Headers, footers and page numbering.
- [x] Literal find/replace dialog with Ctrl/Cmd+H and replace-all undo support.
- [ ] Selection-aware next/previous match navigation and navigation pane.

## P2 — Document objects
- [ ] Tables with row/column/cell editing and styles.
- [ ] Images with crop, anchor, wrap, alt text and captions.
- [ ] Shapes, text boxes, hyperlinks, bookmarks and fields.
- [ ] Footnotes, endnotes, equations and symbols.

## P3 — Interoperability and output
- [ ] TXT/RTF compatibility fixtures.
- [ ] DOCX import/export and unknown-part preservation.
- [ ] ODT import/export.
- [ ] PDF export and print preview.
- [ ] Platform printing and document metadata inspection.

## P4 — Professional authoring
- [ ] Table of contents, index, citations and cross-references.
- [ ] Comments, tracked changes and document comparison.
- [ ] Offline spell-check dictionaries and accessibility audit.
- [ ] Templates, themes and document inspector.

## Acceptance rule
A task is complete only when it works in the running app, persists through save/reopen, has en/de/it strings and automated regression tests. The analysis file defines the target; this checklist tracks actual implementation.
