# StrudelSlides

StrudelSlides is the presentation application in StrudelOffice. It is a native Rust/egui desktop presentation editor designed for offline-first work.

## Current implementation

The current editor includes a slide canvas, slide navigation and management, positioned text and shape objects, object selection and inspector editing, local presentation save/open, slide metadata, speaker notes, theme and background controls, presentation geometry, undo/redo, spatial indexing, accessibility structure, quality diagnostics, transitions, animation timeline foundations and SVG export.

This is an early but interactive presentation editor, not a finished PowerPoint replacement. Media workflows, master-layout integration, presenter-mode synchronization, PPTX/ODP compatibility, printing and full accessibility verification remain open.

## Build and test

    cargo run -p strudel-slides
    cargo test -p strudel-slides

Read Analyse.md for the full target experience and architecture. The suite-wide German handbook is ../../HANDBUCH.md. Maintain todo.md, todo-completed.md and changelog.md.
