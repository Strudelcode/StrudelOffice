# StrudelSlides

**StrudelSlides is the presentation application in StrudelOffice.**

It aims to provide a professional slide-authoring and presentation workflow with a clear canvas, precise object controls and dependable offline playback.

## Scope

Slides, layouts, themes, masters, text, shapes, images, tables, charts, alignment, grouping, notes, transitions, animation timelines, slide sorter and presenter view.

## Formats

PPTX and ODP import/export; PDF export. Complex formatting, media and animation compatibility must be tested with representative fixtures.

## Engineering

The presentation model and editing/layout operations belong in domain crates (`slides-model`, `slides-engine`); this app owns composition and UI.

See `todo.md`, `todo-completed.md` and `changelog.md`. Follow the repository's `instruction.md`.
