# StrudelText TODO

Follow this order. StrudelText must first start reliably, load its resources and protect files before advanced Word-style editing is added.

## Phase 0 — App startup and loading
- [x] Add Rust application entry point.
- [ ] Verify startup on Windows, macOS and Linux.
- [ ] Use shared startup/runtime initialization for logging, settings, paths, localization, theme and document services.
- [ ] Load original StrudelText logo, app icon and bundled resources; show a useful error if a required resource is missing.
- [ ] Add first-run welcome screen.
- [x] Show recent documents in the File workspace and reopen them with unsaved-change protection.
- [ ] Add About/version information and startup diagnostics.
- [ ] Add GUI smoke test that launches StrudelText and checks the main window.

## Phase 1 — Reliable document lifecycle
- [x] Add versioned document data and serialization tests.
- [x] Add local open/save, size-bounded TXT/Markdown import, TXT export and escaped standalone HTML export prototype.
- [x] Add size guard, typed errors and temporary-file save flow.
- [x] Add Save As and Ctrl/Cmd+Shift+S.
- [ ] Integrate with shared file service and platform-specific document paths.
- [x] Persist recent files and reopen selected entries from the File workspace.
- [ ] Add reopen-last-document and a dedicated start screen.
- [x] Write bounded-format recovery copies after edits and offer recovery/discard on next launch.
- [ ] Add recovery retention, crash-injection and interrupted-write tests.
- [x] Protect unsaved edits when creating a new document, opening a file or reopening a recent document.
- [ ] Add unsaved-change protection on application close.
- [ ] Test read-only files, invalid files, interrupted writes, disk-full and permissions.

## Phase 2 — Basic editing reliability
- [x] Add word, character and line counters, zoom and font-size display.
- [x] Persist document-wide default font family and size; retain defaults when reading earlier .stext files.
- [x] Add bounded undo/redo history with typing coalescing and memory budget.
- [x] Add literal find/replace with undo support.
- [x] Add platform-aware save/open/new/find keyboard shortcuts.
- [x] Add undoable whole-document case conversion and whitespace cleanup tools.\n- [x] Add alphabetical line sorting, duplicate-line removal and line numbering with final-newline preservation.
- [x] Add paragraph, non-whitespace character and estimated reading-time statistics.
- [ ] Add independent cursor and selection model.
- [ ] Add keyboard navigation, selection, clipboard and multi-cursor-safe editing commands.
- [ ] Add command-based undo/redo independent of UI widget state.
- [ ] Add robust large-document tests and performance baselines.

## Phase 3 — Word document engine
- [ ] Replace contiguous text buffer with rope/piece-table storage.
- [ ] Add structured paragraphs, text runs and character/paragraph styles.
- [ ] Add selection-aware bold, italic, underline, color and font-family commands.
- [ ] Add named styles, style inheritance, headings and theme fonts.
- [ ] Add bullets, numbering, indentation, tabs and paragraph spacing.
- [ ] Add incremental line layout and viewport-based rendering.
- [ ] Add real pagination, page breaks, rulers and multi-page navigation.
- [ ] Add headers, footers and page numbering.

## Phase 4 — Document objects and authoring
- [ ] Add tables with row/column/cell editing and styles.
- [ ] Add images with crop, anchor, wrap, alt text and captions.
- [ ] Add shapes, text boxes, hyperlinks, bookmarks and fields.
- [ ] Add footnotes, endnotes, equations and symbols.
- [ ] Add table of contents, index, citations and cross-references.
- [ ] Add comments, tracked changes and document comparison.

## Phase 5 — Formats and output
- [ ] Add robust TXT/RTF compatibility fixtures.
- [ ] Add DOCX import/export and unknown-part preservation.
- [ ] Add ODT import/export.
- [ ] Add PDF export, print preview and platform printing.
- [ ] Add document metadata inspection and compatibility reports.
- [ ] Add round-trip and malformed-file regression corpus.

## Phase 6 — Professional polish
- [ ] Add offline spell-check dictionaries.
- [ ] Add templates, themes and document inspector.
- [ ] Complete accessibility and keyboard-only audit.
- [ ] Benchmark 1-page, 100-page and 500-page documents.
- [ ] Complete en/de/it localization and feature documentation.

## Acceptance rule
A task is complete only when it works in the running app, persists through save/reopen, has en/de/it strings where user-facing, handles errors and has automated regression coverage.
\n## Additional implementation in the current development branch (verification pending)\n- Added A–Z line sorting, duplicate-line removal and line numbering to the Review cleanup tools. These operations use the existing bounded undo/history path.\n