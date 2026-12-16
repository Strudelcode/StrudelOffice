# StrudelSlides

StrudelSlides is the presentation application in StrudelOffice. It is a native Rust/egui desktop presentation editor designed for offline-first work.

## Current implementation

The current editor includes a slide canvas, slide navigation and management, positioned text and shape objects, object selection and inspector editing, local presentation save/open, slide metadata, speaker notes, theme and background controls, presentation geometry, undo/redo, spatial indexing, accessibility structure, quality diagnostics, transitions, animation timeline foundations and SVG export.

This is an early but interactive presentation editor, not a finished PowerPoint replacement. Media workflows, master-layout integration, presenter-mode synchronization, PPTX/ODP compatibility, printing and full accessibility verification remain open.

## Build and test

    cargo run -p strudel-slides
    cargo test -p strudel-slides

Read Analyse.md for the full target experience and architecture. The suite-wide German handbook is ../../HANDBUCH.md. Maintain todo.md, todo-completed.md and changelog.md.


## Slide layout presets
The ribbon's **Layouts** picker offers title, title/body, two-column, three-card, quote, section divider, split-left, split-right and closing layouts. Presets create ordinary editable text objects on an empty slide. They never overwrite existing slide objects. Real image placeholders/media insertion and a thumbnail-based layout gallery remain future work.
