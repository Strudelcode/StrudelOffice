# StrudelText

**StrudelText is the word processor in StrudelOffice.**

The goal is a professional, offline-first Rust word processor with deep everyday workflow compatibility with Microsoft Word, its own identity and English/German/Italian localization.

## Current implementation

The first native editor slice includes an editable document title and text surface, versioned .stext JSON prototype, local open/save with strict document validation, TXT import/export, file-size validation, temporary-file save flow, New/Open/Save/Save As/Undo/Redo shortcuts, bounded undo history, unsaved-change confirmation, A4/Letter page setup with editable margins and page-size-aware content geometry, word/character/line counters, zoom, font-size controls and first-pass translations.

This is an early editing baseline, not a full Word replacement. Per-run rich formatting, real page layout, tables, images, DOCX/ODT/RTF, PDF and printing remain planned.

## Build and test

    cargo run -p strudel-text
    cargo test -p strudel-text

Read Analyse.md for the full target experience, feature inventory, format strategy, architecture, security and milestones. The suite-wide German user guide is in ../../HANDBUCH.md; platform build requirements are in ../../docs/PLATTFORMEN.md. Track work in todo.md and todo-completed.md. See changelog.md and the repository instruction.md.
