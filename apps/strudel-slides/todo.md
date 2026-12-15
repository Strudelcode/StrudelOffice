# StrudelSlides TODO

Follow this order: first make the application start and load correctly, then protect presentation files, then implement the slide engine and authoring workflows.

## Phase 0 — App startup and loading
- [x] Add initial Rust binary/shell.
- [ ] Verify startup on Windows, macOS and Linux.
- [ ] Integrate shared startup/runtime initialization: logging, settings, paths, localization, theme and presentation services.
- [ ] Load original StrudelSlides logo, app icon and bundled resources; handle missing/corrupt resources.
- [ ] Add first-run welcome screen, recent presentations and About/version information.
- [ ] Add GUI smoke test for the main window.

## Phase 1 — Presentation lifecycle and safety
- [x] Implement versioned presentation and slide data models with validated serialization.
- [x] Add shape objects, bounds validation, object movement/removal and z-order operations.
- [x] Add slide duplication and safe removal with a one-slide minimum.
- [x] Implement versioned create/open/save primitives using shared bounded atomic file storage.
- [ ] Connect save/open to the presentation window and add Save As dialogs.
- [ ] Add autosave, recovery snapshots and unsaved-change protection.
- [ ] Add reopen-last-session and test recent presentation recovery (recent-file reopen and clear-history controls are implemented; execution is pending).
- [ ] Add file validation, size limits and useful error messages.
- [ ] Test corrupted, read-only, interrupted and large presentation files.

## Phase 2 — Core slide editor
- [x] Add first slide canvas, thumbnail navigation and fit-to-window zoom.
- [ ] Add zoom controls, guides and rulers.
- [x] Add text boxes and basic shapes with selection, drag movement and z-order.
- [x] Add multi-select with Ctrl/Shift-click, horizontal/vertical alignment, distribution and object duplication.\n- [x] Add precise X/Y/width/height geometry controls in the inspector.\n- [ ] Add canvas resize handles, guides and snap-to-grid.
- [x] Add bounded presentation snapshot undo/redo for slide and object actions.
- [ ] Replace snapshots with compact command-based history for large presentations.
- [x] Add an object properties panel for text content, font size, bold/italic flags, shape fills and outlines.
- [ ] Complete typography rendering, theme presets and advanced object styling.
- [ ] Add keyboard navigation, clipboard, duplicate and multi-select.

## Phase 3 — Everyday presentation workflows
- [ ] Add slide layouts, masters and themes.
- [ ] Add image insertion, crop and object formatting.
- [x] Add object alignment, distribution and duplicate actions; z-order controls and ellipse shape are implemented.\n- [ ] Add grouping, ungrouping, guides and snap-to-grid.
- [ ] Add tables and charts; speaker notes, editable slide title and background controls are implemented (verification pending).
- [ ] Add slide sorter and full-screen slideshow.
- [ ] Add PDF export and initial PPTX/ODP import/export.

## Phase 4 — Advanced presentation workflows
- [ ] Add transitions and animation timeline.
- [ ] Add presenter view and multi-display support.
- [ ] Add media playback and timing controls.
- [ ] Expand PPTX/ODP compatibility and round-trip fixtures.
- [ ] Add accessibility, performance and malformed-file tests.

## Acceptance rule
The same presentation must render consistently in edit mode, slideshow mode and exported output for supported features. A feature must survive save/reopen.

## Implemented in the current development branch (verification pending)
- Add ellipse shapes and change object stacking order with Bring forward / Send backward controls.
- Edit slide title, background colour and persistent speaker notes in the slide metadata panel.
- Reopen recent presentations and clear recent history.
- Protect unsaved presentation changes when opening another file.
- [ ] Verify keyboard shortcuts, recent-file actions, metadata editing and undo snapshots on a compiled build.
- [ ] Verify custom slide dimensions and metadata undo on a compiled build.
\n## Additional implementation in the current development branch (verification pending)\n- Ctrl/Shift-click supports multi-selection; align left/center/right/top/middle/bottom and distribute horizontally/vertically operate on the selected objects.\n- Object inspector supports direct geometry editing; duplicate object creates an offset copy.\n- Image import/rendering and full-screen slideshow are still not implemented.\n