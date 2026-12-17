## 2026-12-17 — Live slide accessibility review
- Added an Accessibility action to the presentation toolbar and a resizable report window for the active slide.
- The report maps current slide titles, text boxes and image alternative text into the WCAG-oriented audit; re-run refreshes findings after edits.
- Color checks currently use the schema's default dark text color because per-object text color is not yet stored in the presentation model.

## 2026-12-17 — WCAG-oriented slide accessibility audit
- Added relative-luminance and contrast-ratio calculations with WCAG AA/AAA threshold results.
- Added bounded checks for missing image alternative text, empty text, small type, low contrast, duplicate reading order and missing slide titles.
- The audit consumes lightweight descriptors and does not clone presentation models. Live editor wiring remains a follow-up; tests are authored, not executed.

## 2026-12-15 — Atomic slide duplication and aggregate-budget checks
- Slide insertion now validates the current model and checks the projected presentation-wide text/metadata budget before mutation.
- Slide duplication now checks the copied slide against both the 4 MiB per-slide and 16 MiB presentation-wide ceilings, including the copied title suffix.
- Slide IDs are advanced only after a successful insertion; rejected operations leave slide count and ID state unchanged. Added regression tests for aggregate overflow and title-limit boundaries (not executed).

## 2026-12-15 — Presentation memory ceilings
- Added a 4 MiB per-slide and 16 MiB presentation-wide aggregate text/metadata budget, counting shape strings and image references as well as slide titles and speaker notes.
- Object creation/duplication now checks the per-slide budget before allocation; inspector text fields are byte-truncated safely at their individual limits, and edits that exceed the presentation-wide budget are reverted.
- Added regression coverage for per-slide and aggregate limits. Tests are authored, not executed.

## 2026-12-15 — Presentation identifier safety
- Slide and object ID allocation now uses checked arithmetic and returns a resource-limit error rather than saturating and accidentally reusing an existing ID.
- Presentation validation rejects stale/invalid next-slide identifiers so a loaded file cannot silently create duplicate slide IDs on the next insertion.
- Added regression coverage for identifier overflow and invalid next-ID state. Tests are authored but not executed.

## 2026-12-15 — Lower-peak-memory presentation saves
- Presentation JSON now streams directly into the shared bounded temporary-file writer. The 50 MiB cap is enforced during serialization without allocating a second complete output buffer.
- Failed/oversized saves leave the previous presentation file untouched. Runtime tests remain unexecuted pending Rust/Cargo availability.

- Presentation file loading now passes the 50 MiB limit into the shared bounded reader, rejecting oversized files before allocating their contents; added a sparse-file regression test.

- The interactive Add Slide action now handles the 1,000-slide resource ceiling and records undo state before mutating the presentation.

## 2026-12-15 — Presentation resource limits and canvas culling
- Presentation decoding rejects payloads above 50 MiB before JSON deserialization. Validation also bounds slide count, objects per slide, text/notes, titles and image metadata; object/slide duplication paths enforce relevant limits.
- Added `ResourceLimit` errors and regression tests for oversized payloads, notes/object counts and slide duplication limits.
- Fully off-canvas objects are skipped before egui hit-test interaction creation and painting. This reduces UI work for off-slide content, but a spatial index is still required to avoid scanning every object.

- Repeated inspector edits to the same object and repeated metadata edits to the same slide are coalesced, so long typing sessions do not retain one full object copy per keystroke.
## 2026-12-15 — Compact editing history
- Replaced presentation-wide snapshots for object-inspector and slide-metadata edits with compact object/metadata deltas. Full snapshots remain for structural operations and canvas drag start.
- Inspector and metadata baselines are captured only when the selected object/slide changes, rather than cloning the selected object or complete slide on every rendered frame.
- Consecutive edits to the same object or slide metadata are coalesced into one undo step. History is capped at 50 combined undo/redo entries and 64 MiB estimated retained data.
- Added regression tests for delta undo/redo, metadata/page-size restoration, snapshot swapping and the memory difference between a single-object delta and a large presentation snapshot.

## 2026-12-15 — Editing workflow expansion
- Added Ctrl/Shift multi-selection, object duplication, precise geometry controls, six alignment modes and horizontal/vertical distribution.

# StrudelSlides Changelog

## [Unreleased]
- Virtualized the slide navigation list with egui visible-row rendering; only visible slide entries are built for large presentations.
- Oversized presentations now skip full snapshot creation when the configured undo memory budget would be exceeded.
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


## 2026-12-15 — Canvas frame-cost reduction
- The active slide renderer now skips objects outside both the slide canvas and the current UI clip rectangle before hit testing/painting.
- Image placeholders now borrow their alt-text instead of allocating a formatted label on every frame.
- Spatial indexing is still required to avoid scanning every active-slide object; no large-slide performance claim is made.

## 2026-12-16 — Presenter notes and rehearsal cues
- Added structured note paragraphs, explicit pause markers, presenter cues and estimated speaking duration.
- Added a deterministic rehearsal clock that advances only while running.
- Added 250 note parsing and timing regression cases.
- The new cue model still needs integration with presenter mode, slide navigation and native serialization.


## 2026-12-16 — Editable slide layout presets
- Added nine slide layout presets (title, title/body, two-column, three-card, quote, section divider, image/text split and closing) with finite in-bounds placement.
- Layout application creates ordinary editable slide objects, validates resource limits and never overwrites existing slide content.
- Added geometry and non-destructive application tests; tests are authored but not executed.


## 2026-12-17 — Export profiles and preflight audit
- Added validated PNG/JPEG/SVG/PDF/web-presentation export profiles, page-range planning, output dimension calculation and pixel/estimated-byte budgets.
- Added per-slide export audits for text/vector/raster counts, missing image alt text and objects extending far beyond slide bounds.
- The preflight engine is registered but not yet wired to native export dialogs or renderers. Tests are authored, not executed.

- Integrated the export preflight panel into the Slides toolbar with format, quality, scale, background, notes and slide-range controls plus pixel/size estimates. It intentionally does not claim to render or write export files.


## 2026-12-17 — Reusable slide masters
- Added reusable master definitions, theme colors/fonts, placeholder styles, parent inheritance, slide assignments and placeholder compatibility checks.
- Master replacement validates inheritance transactionally so a failed cycle update cannot corrupt the registry.
- The master model is not yet connected to the live slide editor's master-view UI or native presentation persistence.
