## 2026-12-15 — Streaming persistence
- [x] Serialize native documents directly into a byte-limited temporary file rather than allocating a second complete JSON byte vector.
- [x] Preserve the existing document when serialization fails or the 25 MiB output budget is exceeded.
- [ ] Replace the remaining contiguous `String` editing buffer with a rope/piece-table and incremental paragraph layout.
- [ ] Benchmark save peak memory and typing latency on 100-page and 500-page fixtures.

# StrudelText TODO

## Mandatory performance and memory requirements

These requirements apply to every feature in StrudelText; they are not optional future polish. Follow the suite-wide budgets and rules in the root ARCHITECTURE.md. A blank app/document must remain lightweight, and a powerful feature must not require loading or recalculating the entire file.

- [ ] Measure empty-app and blank-document memory before adding more UI or default resources; keep the blank document within the shared 20 MiB incremental target.
- [ ] Keep the semantic model independent from rendering/layout caches; all caches must be disposable, revision-keyed and strictly bounded.
- [ ] Render only visible content plus small overscan; large files must not create one UI object/widget per off-screen item.
- [ ] Never deep-clone the whole document/model on a keystroke, selection change, frame or ordinary edit.
- [ ] Use incremental commands/deltas for undo; enforce byte budgets as well as item-count limits.
- [ ] Move expensive work off the UI thread with cancellation, bounded queues and progress reporting.
- [ ] Add small/medium/large fixtures, peak/idle memory benchmarks, frame-time checks and memory-release tests.
- [ ] Verify memory is released or caches are trimmed after closing a document and switching to a smaller one.
- [ ] Keep optional resources lazy-loaded; do not preload large fonts, images, previews or format adapters without need.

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
- [x] Add undoable whole-document case conversion and whitespace cleanup tools.
- [x] Add alphabetical line sorting, duplicate-line removal and line numbering with final-newline preservation.
- [x] Add paragraph, non-whitespace character and estimated reading-time statistics.
- [ ] Add independent cursor and selection model.
- [ ] Add keyboard navigation, selection, clipboard and multi-cursor-safe editing commands.
- [ ] Add command-based undo/redo independent of UI widget state.
- [x] Enforce the document byte limit on direct decode, not only file-based loading.
- [x] Stream escaped HTML output through a bounded chunk buffer and atomic temporary file.
- [ ] Add robust large-document tests and performance baselines.

## Phase 3 — Word document engine
- [ ] Replace contiguous text buffer with rope/piece-table storage; edits must touch only affected chunks and must not allocate/copy the full document.
- [ ] Replace full-document undo snapshots with compact edit transactions/deltas and a strict byte budget.
- [ ] Add incremental word/character/paragraph statistics rather than rescanning the entire document after edits.
- [ ] Add structured paragraphs, text runs and character/paragraph styles.
- [ ] Add selection-aware bold, italic, underline, color and font-family commands.
- [ ] Add named styles, style inheritance, headings and theme fonts.
- [ ] Add bullets, numbering, indentation, tabs and paragraph spacing.
- [ ] Add incremental line layout and viewport-based rendering; retain layout only for visible pages plus bounded overscan.
- [ ] Invalidate only affected paragraphs/pages after a local edit; avoid repaginating the entire document while typing.
- [ ] Add lazy image decode, bounded font/layout caches and memory-pressure eviction.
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
- [ ] Benchmark empty app, blank document, 1-page, 100-page and 500-page documents; enforce the shared memory budgets.
- [ ] Benchmark typing, scrolling, selection, find/replace, open/save and close/release on low-memory hardware.
- [ ] Add a regression test proving typing in a large document does not clone or traverse the full document.
- [ ] Complete en/de/it localization and feature documentation.

## Acceptance rule
A task is complete only when it works in the running app, persists through save/reopen, has en/de/it strings where user-facing, handles errors and has automated regression coverage.

## Additional implementation in the current development branch (verification pending)
- Added A–Z line sorting, duplicate-line removal and line numbering to the Review cleanup tools. These operations use the existing bounded undo/history path.


## Background resource policy
- [x] Use the shared foreground lifecycle gate: skip app update work while minimized, fully occluded or unfocused, without unloading the active document model.
- [ ] Add per-app cache eviction and cancellable worker pause/resume when those subsystems are introduced; keep restore immediate and preserve unsaved state.


## Idle CPU and recovery follow-up — 2026-12-15
- [x] Remove the permanent 150 ms repaint loop for any dirty document.
- [x] Write recovery only once after a changed edit burst; do not periodically rewrite an unchanged recovery file.
- [x] Back off failed recovery writes for 10 seconds instead of retrying every repaint.
- [x] Schedule recovery after undo/redo as well as direct edits.
- [ ] Run recovery lifecycle tests and profile idle CPU on Windows/Linux/macOS.


## 2026-12-15 — Chunked text storage foundation
- [x] Add a bounded append-only piece-table engine with UTF-8-safe byte ranges, insert/delete/replace/slice, line indexing and explicit compaction.
- [x] Bound document bytes, append-buffer bytes and piece count; avoid implicit full-document compaction during typing.
- [ ] Integrate the piece table with the editor cursor/selection and command-based undo model; do not mark the editor migration complete until the UI no longer owns a duplicate String.
- [ ] Add typing/selection latency and memory benchmarks against 100-page and 500-page fixtures.


## 2026-12-15 — Range-based undo foundation
- [x] Add byte-bounded edit records that store only removed/inserted ranges instead of full-document snapshots.
- [x] Coalesce contiguous typing, discard redo after branch edits and enforce both byte and entry budgets.
- [ ] Connect TextHistory to the live editor and replace its snapshot history before marking command-based undo complete.
- [ ] Add randomized edit/undo/redo property tests and long-document latency benchmarks.


## 2026-12-15 — Text navigation primitives
- [x] Add UTF-8-safe previous/next character boundary helpers and logical line ranges to the piece-table engine.
- [ ] Connect navigation primitives to a real cursor/selection model in the live editor.


## 2026-12-16 — Rich-text integrity hardening
- [x] Make paragraph-style range updates transactional: resource-limit failures leave the original style map unchanged.
- [x] Stage replacement text and formatting spans before mutating the document; reject style-span or paragraph-span overflow without partial edits.
- [x] Reject serialized paragraph styles whose paragraph index is outside the document.
- [ ] Connect the sparse rich-text model to the live editor and native document serialization; this hardening does not complete UI integration.


## 2026-12-16 — Document starter templates
- [x] Add a bounded catalog of 15 editable business, academic, planning and personal document templates.
- [x] Add template search/category filters and required/optional field validation.
- [x] Render templates into the existing native Document model with output and input limits.
- [ ] Add a localized template gallery and field-entry dialog to the live editor; wire template application through unsaved-change protection and undo history.


## 2026-12-17 — Document structure and references
- [x] Add bounded section/page configuration with columns, margins, headers/footers and page-number fields.
- [x] Add stable footnote/endnote anchors with edit rebasing and independent numbering.
- [x] Add bibliography source management and style-aware citation/bibliography rendering models.
- [ ] Connect sections, notes and citations to the live ribbon and document editor.
- [ ] Persist section, footnote, endnote and bibliography metadata in the native document format.
- [ ] Verify pagination, footnote placement, bibliography sorting and citation rendering with executable tests.

- [x] Add a bounded structured table model with cell styles, row/column editing, merges, splits and TSV interchange.
- [ ] Integrate tables into the StrudelText insertion ribbon, selection model, pagination and native file format.
- [ ] Add table layout/rendering, repeated header rows, cell navigation and accessibility announcements.
