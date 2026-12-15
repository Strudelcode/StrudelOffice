## 2026-12-15 — Editing workflow expansion
- Added Ctrl/Shift multi-selection, object duplication, precise geometry controls, six alignment modes and horizontal/vertical distribution.

# StrudelSlides Changelog

## [Unreleased]
- Bounded presentation snapshot history by both 50 steps and 64 MiB estimated retained model data; added undo-depth status information.
- Added retained-heap estimates for slide/object models and owned text/shape/image-reference strings.
- Created the application specification and initial scope.
- Added initial slide canvas, slide navigation, add/duplicate/delete slide, text and shape objects, selection and object dragging.
- Added versioned presentation serialization and safe shared file persistence.
- Added bounded undo/redo snapshots for slide and object actions.
- Added a right-side object inspector for editing text, font size, bold/italic flags, shape fills, outlines and image metadata.

- Added ellipse shapes and object z-order controls.
- Added editable slide titles, background colours and speaker notes.
- Added recent presentation reopening and clear-history controls.
- Blocked opening another presentation while the current presentation has unsaved changes.
- Added Ctrl/Cmd+N, O, S and Shift+S presentation shortcuts, with unsaved-change protection.
- Added undo snapshots for object inspector changes and slide title/background/speaker-note edits.
- Added adjustable slide width and height controls with undo support.
