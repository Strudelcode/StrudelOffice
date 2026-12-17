## 2026-12-17 — Document insights panel
- Added bounded offline document analytics for word/character counts, unique terms, paragraphs, sentences, sentence length, reading/speaking estimates, headings, lists, links and frequent words.
- Integrated the statistics report into the Review ribbon with refresh support and explicit size-limit errors. Analysis never changes document text.

## 2026-12-17 — Offline writing-quality diagnostics
- Added deterministic, non-destructive writing checks for repeated words, long sentences, punctuation, heading conventions, spacing and common passive-voice hints.
- Findings carry UTF-8 byte ranges for editor selection; analysis has strict document, finding and sentence limits and never rewrites content.

## 2026-12-15 — Lower-peak-memory native saves
- Native `.stext` saves now stream JSON directly into a bounded temporary file. The 25 MiB document cap is enforced while bytes are written, avoiding a second full-document serialization buffer.
- Save failures leave the previous document untouched. Runtime tests remain unexecuted pending Rust/Cargo availability.

## 2026-12-15 — Bounded decoding and streaming HTML export
- Direct document decoding now rejects inputs above the 25 MiB safety limit before JSON deserialization.
- HTML export now escapes and writes the title/body in bounded 8 KiB chunks into an atomic temporary file; it no longer allocates full escaped-body and formatted-HTML copies simultaneously.

## 2026-12-15 — Safer text export
- Plain-text export now validates the document and uses the shared atomic file service, preventing a failed export from leaving a partially written destination.

## 2026-12-15 — Editing workflow expansion
- Added alphabetical line sorting, duplicate-line removal and line numbering to Review cleanup tools, preserving final newline and undo history.

# StrudelText Changelog

## [Unreleased]
- Removed one redundant startup document clone and improved undo-history cost estimates to use owned string capacities; added lightweight model-memory status information.
- Added a retained-heap estimate for the document model, excluding UI, undo and renderer memory.
- Replaced the generic preview shell with a native Rust editor application.
- Added a versioned .stext JSON prototype document format.
- Added local .stext open/save and TXT import/export.
- Added guarded document loading, typed errors, strict metadata/page geometry validation and temporary-file safe saves.
- Added New/Open/Save/Save As/Undo/Redo shortcuts and unsaved-change confirmation for New/Open.
- Added bounded undo/redo history with keyboard and toolbar controls.
- Added A4/Letter paper selection and persistent configurable page margins; page canvas geometry now follows the page setup.
- Added word, character and line counts, zoom and font-size controls.
- Added first-pass English, German and Italian UI strings.
- Added document-model and history regression tests.
- Added detailed product and engineering analysis.

- Added cross-platform regression tests for replacing existing files safely and preserving files after rejected saves.

## Compatibility note
This is an early plain-text editing slice. Rich-text formatting, true multi-page layout and Microsoft Office file compatibility are not implemented yet.

- Added deferred/coalesced undo snapshots and a bounded history memory budget to avoid cloning the full document for every keystroke.
- Cached word, character and line counts and refresh them after typing pauses instead of recalculating every frame.
- Integrated the shared StrudelText orange accent theme.

- Added localized literal find/replace with replace-all and undo support.
- Connected the selected language and theme to shared persistent settings.
- Added local recovery autosaves after editing pauses, a startup recovery/discard prompt and cleanup after successful saves or new documents.
- Added a recent-document list to the File workspace; reopening a recent file now respects unsaved-change protection.
- Added custom page width/height controls and portrait/landscape swapping; custom dimensions are no longer mislabeled as Letter.
- Added persistent document-wide Sans serif/Monospace and font-size defaults, with backward-compatible defaults for existing .stext documents.
- Added recording of saved and opened documents to the shared recent-file history.

- Added Ctrl/Cmd+S, Save As, New, Open, Find and Replace shortcuts.
- Added undoable uppercase, lowercase, title case, trailing-whitespace cleanup, blank-line cleanup and document trimming tools in Review.
- Added paragraph count, non-whitespace character count and estimated reading time to the status bar.
- Added size-bounded TXT/Markdown import and a self-contained HTML export with escaped content and document typography.
- Kept imported Markdown as an unsaved text document instead of treating its source path as a native .stext file.


## 2026-12-15 — Event-driven recovery and idle repaint
- Recovery snapshots are now pending-work driven: after typing/edits pause, write one atomic copy and clear the pending flag. No repeated disk writes occur until the next edit.
- Failed recovery writes back off for 10 seconds; undo and redo also schedule a recovery snapshot.
- Removed the continuous 150 ms repaint loop caused by the persistent dirty flag. Repaints are requested only while history, statistics or recovery work is pending.
- Added regression coverage for one-write-per-edit-burst and failed-write backoff. Tests are authored, not executed.

## 2026-12-16 — Merge-field engine
- Added bounded merge-field rendering with configurable missing-field handling, Unicode case filters, title formatting and HTML escaping.
- Added deterministic stress coverage for 250 merge rendering inputs.
- The engine is not yet connected to a document insertion UI or persisted merge-data source.


## 2026-12-16 — Rich-text integrity
- Made paragraph-style range updates transactional under configured span limits.
- Staged text replacement and formatting metadata before committing edits, preventing partially mutated documents on resource-limit errors.
- Added validation for paragraph-style indexes outside the document. Regression tests are authored but not executed.


## 2026-12-16 — Document starter templates
- Added a reusable catalog of 15 document templates (letters, minutes, proposals, project plans, reports, research papers, study notes, CVs, invoices, agendas, chapters, event plans and weekly reviews).
- Added bounded field values, required-field checks, category filtering, search and safe rendering into the existing document model.
- The catalog is registered in the app; the interactive template gallery remains a follow-up.


## 2026-12-17 — Section and page layout model
- Added document section boundaries with continuous/next/odd/even page starts, portrait/landscape geometry, bounded columns, margins, header/footer metadata and section page-number settings.
- Added section split/merge operations, byte-range rebasing and decimal/Roman/alphabetic page-field formatting.
- The model is registered but not yet connected to the live layout renderer or native document serialization. Tests are authored, not executed.


## 2026-12-17 — Notes and bibliography foundations
- Added stable footnote/endnote anchors with independent numbering, Roman/alphabetic formats, section restarts and safe edit rebasing.
- Added an offline bibliography source catalog with validation, in-text citations and APA 7, MLA 9, Chicago author-date and IEEE output.
- These models are registered but not yet connected to the ribbon, native document serialization or automatic page layout. Tests are authored, not executed.


## 2026-12-17 — Structured document tables
- Added bounded editable document tables with cell formatting, header rows, column widths, safe row/column insertion and removal, merge/split operations, validation and TSV import/export.
- Merge operations preserve cell text and validate merged-cell coverage; TSV parsing supports quoted tabs, quotes and line breaks. Tests are authored but not executed, and the model is not yet connected to the live editor or native serialization.


## 2026-12-17 — Paginated table layout
- Added renderer-neutral table layout with bounded text measurement, column width distribution, row-height calculation, page fragmentation, repeated header rows, merged-cell geometry and overflow diagnostics.
- Added layout regression tests. The engine is not yet connected to the live editor's pagination or native document serializer.
