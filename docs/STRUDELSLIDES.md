# StrudelSlides (Slides) — application documentation

## Overview

StrudelSlides is the presentation program of StrudelOffice. UI:
`crates/strudel-web/src/slides_ui.rs` (editor, notes, slideshow mode, print
modes). Model: `crates/strudel-core/src/slides.rs`. PPTX import/export:
`crates/strudel-core/src/pptx.rs`.

## Architecture and data model

- `Presentation` holds slide size, theme id, `SlideMaster`, slides and
  transitions. Each `Slide` has objects (`ShapeKind`: text, image, shapes,
  line, ...), notes, transition, animations and background.
- The editor, slide preview and slideshow mode render from the same
  `Presentation` data (`objects_at` / animation schedule in core).
- Themes (6 designs) set background, fonts and colors; the master supplies
  defaults for new slides.
- Undo/redo in the UI; autosave key `localStorage["strudel.slides.draft"]`.

## Implemented features

- Presentation: create, open, save (PPTX and `.strudel.json`), duplicate,
  delete, reorder slides, sidebar thumbnails, collapsible sidebar (overlay
  under 820 px), zoom 50–200 %.
- Editing: text boxes with inline edit, images (file picker), shapes
  (rectangle, rounded rectangle, ellipse, triangle, arrow, line), move and
  resize, alignment (6 directions), z-order (front/back), duplicate, delete,
  copy/cut/paste, slide background, theme selection.
- Text: font size, bold/italic/underline, color, alignment, vertical align,
  bullets, title/body roles.
- Presentation: 6 slide layouts, 6 themes, slide master dialog (title/body
  styles, background image), 7 transitions (none, fade, push left/right/up/
  down, wipe, dissolve), per-object animations (appear, fly in from
  left/right/bottom, fade out, disappear; duration; triggers click/with
  previous/after), animation panel with order and preview.
- Slideshow: fullscreen mode from first or current slide (F5 / Shift+F5),
  keyboard navigation, animation steps, notes with N, exit with Esc.
- Review: find/replace across all slides with highlighted matches.
- Print: preview with slide/handout/notes modes; print/PDF via browser.
- PPTX: import/export of slides, text, images, shapes, notes, size, theme
  colors, transition "fade", animations with triggers.

## Known limitations

- ODP is not supported.
- No object grouping; no tables or charts on slides.
- PPTX export writes only the fade transition and the supported animation
  effects; other transitions/effects are reported as notes on import.
- Speaker notes appear in the slideshow via N; there is no separate
  presenter view with a second screen.
- SmartArt, WordArt and other advanced PPTX effects are simplified or
  reported as not imported.

## TODO (open)

- ODP import/export.
- Object grouping.
- Tables and charts on slides.
- PPTX export of all transitions and animation effects.
- Fuzz PPTX import; cap remaining unbounded collections if needed.

## Completed TODO

- Slide master, handout/notes print modes, search/replace, animation preview
  and rich transitions were added in earlier rounds (P1–P15).

## Testing

- Core: 18 tests in `slides.rs`, 8 in `pptx.rs`, round-trip in
  `roundtrip.rs` for `testdata/*.pptx`.
- Browser: `test_regressions.py`, `test_print_import_export.py`,
  `test_i18n.py`, `test_i18n_v2.py`.

## Changelog

- 2026-12-28: documentation added; no Slides code changes in this round.
- Earlier: see `git log -- crates/strudel-core/src/slides.rs`.
