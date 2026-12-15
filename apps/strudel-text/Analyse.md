# StrudelText — Product and Engineering Analysis

**Target:** a professional Rust-native word processor with everyday workflows comparable to Microsoft Word. Offline-first, no AI, English/German/Italian.

This document defines the intended product, architecture and acceptance criteria. It distinguishes the long-term target from what currently exists.

## 1. Product vision

StrudelText is a page-oriented word processor, not a plain text editor with a Word-like toolbar. It should support letters, school work, reports, essays, manuals, forms and long documents. The page remains the primary work surface; controls are contextual and discoverable. The product has original Strudel branding and must not copy Microsoft's protected logos or assets.

Principles:
- All core editing, saving, export and printing workflows work offline.
- Documents remain local unless the user explicitly exports or shares them.
- No AI, telemetry, mandatory account, cloud storage or online activation.
- Keyboard editing, accessibility, safe saves and predictable behavior are first-class.
- Unsupported imported content is reported clearly and preserved where feasible.

## 2. Target interface

The intended window includes a title area with document name and save state; File commands; contextual ribbon tabs; central paginated document canvas; optional navigation and formatting panes; and a status bar with page, word count, language and zoom.

### Home
Clipboard, cut/copy/paste, paste-special, format painter; font family and size; bold, italic, underline, strike-through, subscript, superscript, color and highlight; paragraph alignment, line spacing, indentation, tabs, borders and shading; bullets, numbering and multilevel lists; named styles such as Normal, Title and Heading 1–9; clear formatting.

Formatting must apply to the selected range or insertion point and persist through save/reopen.

### Insert
Cover page, blank page, page break; tables with merge/split and table styles; images with crop, resize, rotation, wrapping, positioning and alt text; shapes, text boxes, hyperlinks, bookmarks, symbols and equations; headers, footers, page numbers, date fields, footnotes and endnotes.

Objects must remain semantic document objects, not flattened screenshots.

### Layout
A4, Letter, Legal and custom paper sizes; portrait/landscape; margins and gutter; columns; page, column and section breaks; section-specific headers/footers; page borders/background; paragraph pagination rules; language-aware hyphenation.

### References
Table of contents from heading styles; citations and bibliographies; captions and automatic figure/table numbering; cross-references; bookmarks; index and tables of figures/tables. Generated content should be updateable fields where practical.

### Review
Offline spelling dictionaries and deterministic grammar checks; per-document and per-range language; comments; tracked insertions/deletions/format changes; accept/reject; compare and combine documents; word count; accessibility checks.

### View
Print Layout, Draft and Read modes; zoom and multi-page view; rulers, navigation pane, formatting marks, focus/full-screen mode; show/hide comments and revisions.

### File and output
New, Open, Recent, Save, Save As, recovery, Export, Print, document properties and metadata inspection. PDF export and platform printing must work offline. Lossy conversion must be disclosed before the original is affected.

## 3. File formats

The native format should become a documented, versioned package with a manifest, semantic document tree, styles, sections, fields, comments, revisions and embedded resources. The current .stext JSON prototype is temporary and is not a stable public format.

Planned adapters: DOCX, ODT, RTF, TXT and PDF. DOCX/ODT support must cover paragraphs, runs, styles, lists, tables, images, sections, headers/footers and fields in stages. Unknown package parts should be retained as opaque data where possible.

DOCX and ODT are package formats. Importers must validate archive paths, cap entry count and decompressed size, reject unsafe expansion, and never execute macros or embedded scripts. Opening a file without an error is not proof of compatibility; maintain fixtures and round-trip tests.

## 4. Architecture

Separate layers:
1. Semantic document model.
2. Editing commands, cursor/selection, transactions and undo/redo.
3. Text shaping, line breaking, tables and pagination.
4. Page renderer, caret, selection and object handles.
5. Application UI: ribbon, panes, menus, dialogs and shortcuts.
6. Persistence, recovery and atomic saves.
7. Format adapters.
8. Platform services: fonts, clipboard, dialogs, printing and accessibility.

The UI must not own canonical document data. Commands modify the model; layout and rendering derive the visible page. The current egui multiline editor is only an interaction prototype: it does not yet support per-run rich formatting, true pagination, headers/footers, object anchoring or Word-compatible layout.

## 5. Reliability, localization and security

Required UI locales are English (en), German (de) and Italian (it). Document proofing language is independent from UI language. Dates and measurements follow locale settings.

Save through a temporary file in the destination directory; preserve the in-memory document after failed saves. Add recovery snapshots. Bound imported archive sizes and image dimensions. Never execute macros or external links automatically. Malformed files must produce typed errors, not panics. No document data is uploaded.

Performance work must cover short letters, long reports, image-heavy documents, large tables and complex imported files. Pagination should be incremental where possible and typing must remain responsive. Avoid whole-document work on every keystroke: use a rope/piece-table text buffer, incremental line layout and pagination invalidation, viewport-based rendering, cached statistics, command/delta-based undo and explicit memory budgets. Keep semantic document data independent from render caches so caches can be discarded and rebuilt.

The current editor has begun applying these principles: undo snapshots are coalesced until a 450 ms typing pause and capped by both 100 snapshots and a 32 MiB estimated history budget; word/character/line counts are recalculated after a 250 ms idle interval rather than on every frame. Recovery is now event-driven: one atomic snapshot is written after an edit burst, then no further write occurs until content changes again. Failed writes back off for 10 seconds. Undo and redo also schedule recovery. The app no longer requests periodic repaints merely because the document remains dirty. Recent documents can be reopened from the File workspace, with unsaved-change protection. This reduces some repeated work and protects against interrupted sessions, but the current egui multiline editor still owns and lays out a contiguous String; it is not yet a rope-backed virtualized editor and no measured RAM/latency claim is made.

## 6. Milestones

- M0: workspace and runnable shell.
- M1: document model, editing commands, selection, undo/redo, native save and recovery.
- M2: rich text, named styles, lists, clipboard and paragraph formatting.
- M3: real page layout, pagination, sections, headers and footers.
- M4: tables, images, shapes, text boxes and wrapping.
- M5: TXT/RTF, DOCX/ODT, PDF and compatibility corpus.
- M6: references, comments, tracked changes, spelling and accessibility.
- M7: printing, performance, security review and production packaging.

## 7. Current implementation status

Implemented so far: Rust application entry point; editable text/title surface; versioned JSON document prototype; local open/save; size-bounded TXT and Markdown import, TXT export and escaped standalone HTML export; undoable document cleanup operations; paragraph/non-whitespace character/reading-time statistics; size guard and typed errors; strict metadata/page geometry validation on load and save; temporary-file save flow; New/Open/Save/Save As/Find/Replace shortcuts; bounded 100-step snapshot history with redo-branch invalidation; unsaved-change confirmation for New/Open; A4/Letter/custom paper dimensions, orientation swapping and configurable margins; persistent document-wide proportional/monospace font and font-size defaults with backward-compatible decoding; page canvas dimensions and content margins derived from page settings; word/character/line counts; zoom, font-size control and first-pass en/de/it strings; document and history regression tests.

Still not implemented: range-based rich-text formatting and named styles; true multi-page pagination, page/section breaks, headers/footers and rulers; DOCX/ODT/RTF/PDF; tables and embedded images; references, comments and tracked changes; print preview, crash-injection recovery validation and a dedicated recent/start screen.

## 8. Definition of done

A feature is complete only when it is connected to the running app, stored in the model, survives save/reopen, supports undo/redo where relevant, has all three translations, automated tests, offline verification and documented compatibility behavior. Update README, changelog, TODO and completed TODO together.


## Mandatory low-memory implementation contract

The product must be a full word processor without Word-like idle memory overhead. The shared suite targets apply: empty app at or below 100 MiB private working set and opening a blank document at or below 20 MiB incremental allocation, subject to reproducible platform measurement.

Implementation requirements:
- Replace the prototype contiguous String editor with a rope/piece table or equivalent chunked buffer. An insertion/deletion must not copy the whole document.
- Use compact edit operations for undo/redo; never retain repeated full-document snapshots for normal typing.
- Maintain incremental paragraph, word and character counters; update only affected regions.
- Layout and paginate incrementally. A local edit invalidates only the affected paragraph/page range and downstream pages whose geometry actually changes.
- Render visible pages and a small overscan window only. Keep page layout metadata compact; do not instantiate widgets for every line/page in a long document.
- Keep document semantics separate from page/layout/render caches. Cache entries are disposable, revision-keyed and byte-bounded.
- Load fonts, proofing dictionaries, images and optional panes lazily. Decode images only at required display resolution and bound decoded pixels.
- Run import/export, pagination of large documents and spell checking off the UI thread with cancellation and bounded queues.
- Ensure closing a document releases its model and trims its caches; opening a blank page must not preload a complete font/document resource graph.

Performance release gates: benchmark empty app, blank page, 1/100/500-page files, image-heavy documents, typing, scrolling, find/replace, save and close/release. Record peak and idle RAM, allocations per edit, p95/p99 interaction latency and idle CPU. The current String + multiline TextEdit prototype does not yet meet or prove these targets.

## Implementation update — 2026-12-15 — Lower-peak-memory HTML export
- The direct `Document::decode` API now enforces the same 25 MiB byte ceiling as file loading, preventing callers from bypassing the import guard.
- HTML export writes escaped text incrementally in an 8 KiB scratch buffer to an atomic temporary file. The previous implementation materialized a complete escaped body and then a second formatted HTML string, which could multiply peak memory for large documents.
- The editor still uses a contiguous `String` with egui `TextEdit`; rope/piece-table storage, incremental statistics and page layout are not implemented yet.


## Implementation update — 2026-12-15 — Idle-work correction
- Removed the permanent 150 ms repaint loop for any dirty document. The UI schedules frames only while deferred history, statistics or recovery work is pending.
- Recovery snapshots are written once per changed edit burst after a 1.5-second idle period. An unchanged dirty document is not rewritten periodically; failed I/O attempts use a 10-second backoff.
- Undo/redo mark recovery pending, while new/open/recover/save clear or reset the pending state appropriately.
- Regression tests cover debounce, one-write-per-burst and failed-write backoff; tests have not been executed.
