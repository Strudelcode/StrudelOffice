# StrudelText

**StrudelText is the word processor in StrudelOffice.**

A native Rust/egui word processor with an offline-first workflow and a restrained Strudel orange accent. The goal is deep everyday workflow compatibility with familiar word processors while retaining its own identity.

## Current implementation

The first native editor includes an editable document surface, versioned .stext JSON storage, local open/save, TXT and Markdown import, TXT and self-contained HTML export, keyboard shortcuts, bounded undo/redo, unsaved-change protection, recovery autosaves, recent documents, page setup, zoom, font-size controls, writing statistics, find/replace, review cleanup tools and first-pass EN/DE/IT localization.

The repository also contains separate foundations for rich-text spans, piece-table storage, range-based history, pagination, navigation, references, spellcheck, semantic analysis, merge fields and review workflows. These foundations are not all connected to the live editor yet.

This is not yet a full Word replacement. Per-run formatting, stable cursor/selection integration, real multi-page layout, tables, images, DOCX/ODT/RTF, PDF and printing remain in progress.

## Build and test

    cargo run -p strudel-text
    cargo test -p strudel-text

Read Analyse.md for the full target experience, format strategy and architecture. The suite-wide German user guide is ../../HANDBUCH.md. Track work in todo.md and todo-completed.md; see changelog.md.


## Document template gallery
The editor now includes a searchable template gallery. Choose **Templates** in the ribbon to start from a business letter, meeting minutes, project proposal/plan, status report, research paper, study notes, CV, cover letter, invoice, agenda, book chapter, event plan or weekly review. Required values begin as bracketed prompts so the result remains directly editable; selecting a template while a document has unsaved changes uses the normal discard confirmation.
