## 2026-12-15 — Atomic slide insertion limits
- [x] Validate the existing presentation before slide insertion/duplication.
- [x] Check projected per-slide and presentation-wide text budgets before cloning/inserting a slide.
- [x] Keep slide-ID allocation unchanged when an insertion is rejected.
- [ ] Execute the new regression tests and add randomized aggregate-budget coverage.

## 2026-12-15 — Aggregate memory guardrails
- [x] Enforce a 4 MiB per-slide aggregate text/metadata budget before adding or duplicating objects.
- [x] Enforce a 16 MiB presentation-wide text/metadata budget during validation and interactive inspector/metadata edits.
- [x] Bound text entry by UTF-8 byte limits without truncating inside a multibyte character.
- [ ] Add property-based tests for aggregate accounting and edit/revert behavior; execute on a Rust toolchain.

## 2026-12-15 — Model integrity
- [x] Prevent slide/object ID wraparound and duplicate allocation at integer limits.
- [x] Validate the persisted next-slide identifier against all existing slide IDs.
- [ ] Add stable object lookup indexes for large slides and invalidate them only on structural edits.
- [ ] Add a true spatial index and selection acceleration for dense slide canvases.

## 2026-12-15 — Streaming persistence
- [x] Serialize presentation JSON directly into a bounded temporary file; enforce the 50 MiB output ceiling during writing.
- [x] Avoid a second full serialized presentation buffer during normal saves.
- [ ] Benchmark large-deck save peak memory and UI responsiveness.
- [ ] Add cancellable background save/export handoff for large presentations.

# StrudelSlides TODO

## Mandatory performance and memory requirements

These requirements apply to every feature in StrudelSlides; they are not optional future polish. Follow the suite-wide budgets and rules in the root ARCHITECTURE.md. A blank app/document must remain lightweight, and a powerful feature must not require loading or recalculating the entire file.

- [ ] Measure empty-app and blank-document memory before adding more UI or default resources; keep the blank document within the shared 20 MiB incremental target.
- [ ] Keep the semantic model independent from rendering/layout caches; all caches must be disposable, revision-keyed and strictly bounded.
- [ ] Render only visible content plus small overscan; large files must not create one UI object/widget per off-screen item.
- [ ] Never deep-clone the whole document/model on a keystroke, selection change, frame or ordinary edit.
- [ ] Use incremental commands/deltas for undo; enforce byte budgets as well as item-count limits.
- [ ] Move expensive work off the UI thread with cancellation, bounded queues and progress reporting.
- [ ] Add small/medium/large fixtures, peak/idle memory benchmarks, frame-time checks and memory-release tests.
- [ ] Verify memory is released or caches are trimmed after closing a document and switching to a smaller one.
- [ ] Keep optional resources lazy-loaded; do not preload large fonts, images, previews or format adapters without need.

Follow this order: first make the application start and load correctly, then protect presentation files, then implement the slide engine and authoring workflows.

## Phase 0 — App startup and loading
- [x] Add initial Rust binary/shell.
- [ ] Verify startup on Windows, macOS and Linux.
- [ ] Integrate shared startup/runtime initialization: logging, settings, paths, localization, theme and presentation services.
- [ ] Load original StrudelSlides logo, app icon and bundled resources; handle missing/corrupt resources.
- [ ] Add first-run welcome screen, recent presentations and About/version information.
- [ ] Add GUI smoke test for the main window.

## Phase 1 — Presentation lifecycle and safety
- [x] Apply the 50 MiB presentation cap during file reading, before allocating the serialized payload; retain the decoder guard for direct callers.

- [x] Enforce the 1,000-slide ceiling on the interactive Add Slide command and report a typed resource-limit error instead of growing the model without bound.

- [x] Implement versioned presentation and slide data models with validated serialization.
- [x] Add shape objects, bounds validation, object movement/removal and z-order operations.
- [x] Add slide duplication and safe removal with a one-slide minimum.
- [x] Implement versioned create/open/save primitives using shared bounded atomic file storage.
- [ ] Connect save/open to the presentation window and add Save As dialogs.
- [ ] Add autosave, recovery snapshots and unsaved-change protection.
- [ ] Add reopen-last-session and test recent presentation recovery (recent-file reopen and clear-history controls are implemented; execution is pending).
- [x] Add serialized input, slide-count, object-count and text/metadata size limits with typed resource-limit errors.
- [ ] Add additional file validation, cross-platform size tests and useful localized error messages.
- [ ] Test corrupted, read-only, interrupted and large presentation files.

## Phase 2 — Core slide editor
- [ ] Use a compact semantic slide/object model; do not retain duplicate renderer trees or full-presentation clones.
- [ ] Add viewport culling and spatial indexing so only visible objects are laid out, painted and hit-tested.
- [ ] Keep thumbnail generation lazy and retain only a bounded window around the current slide.
- [ ] Replace per-drag/per-frame undo snapshots with one compact geometry command committed when the interaction ends.
- [x] Add first slide canvas, thumbnail navigation and fit-to-window zoom.
- [ ] Add zoom controls, guides and rulers.
- [x] Add text boxes and basic shapes with selection, drag movement and z-order.
- [x] Add multi-select with Ctrl/Shift-click, horizontal/vertical alignment, distribution and object duplication.
- [x] Add precise X/Y/width/height geometry controls in the inspector.
- [ ] Add canvas resize handles, guides and snap-to-grid.
- [x] Add bounded presentation snapshot undo/redo for slide and object actions.
- [x] Use compact before/after deltas for object-inspector and slide-metadata/page-size edits; coalesce repeated edits and enforce the shared byte budget.
- [ ] Replace remaining full snapshots for structural operations and canvas drags with compact commands; store changed properties/objects only and enforce a byte budget.
- [x] Add an object properties panel for text content, font size, bold/italic flags, shape fills and outlines.
- [ ] Complete typography rendering, theme presets and advanced object styling.
- [ ] Add keyboard navigation, clipboard, duplicate and multi-select.

## Phase 3 — Everyday presentation workflows
- [ ] Add slide layouts, masters and themes.
- [ ] Add image insertion, crop and object formatting with lazy decode, shared immutable source bytes, downsampled previews and strict decoded-pixel limits.
- [x] Add object alignment, distribution and duplicate actions; z-order controls and ellipse shape are implemented.
- [ ] Add grouping, ungrouping, guides and snap-to-grid.
- [ ] Add tables and charts; speaker notes, editable slide title and background controls are implemented (verification pending).
- [ ] Add slide sorter and full-screen slideshow; load/render visible slides and bounded thumbnail windows only.
- [ ] Add PDF export and initial PPTX/ODP import/export.

- [x] Skip objects fully outside the slide canvas before creating hit-test widgets or painting.
- [ ] Add spatial indexing so large object collections do not require a full per-frame scan.
- [ ] Add bounded thumbnail/decoded-image caches with memory-pressure eviction and release on presentation close.
- [ ] Benchmark empty presentation, 100-slide vector deck, 1,000-object slide and image-heavy deck.

## Phase 4 — Advanced presentation workflows
- [ ] Benchmark blank deck, 100-slide vector deck, 1,000 objects on one slide, image-heavy deck, slide switching and close/release.
- [ ] Enforce shared RAM, frame-time, decode-peak and idle-CPU budgets on low-memory hardware.
- [ ] Ensure closing a presentation releases decoded images, thumbnails and presentation-specific layout caches.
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

## Additional implementation in the current development branch (verification pending)
- Ctrl/Shift-click supports multi-selection; align left/center/right/top/middle/bottom and distribute horizontally/vertically operate on the selected objects.
- Object inspector supports direct geometry editing; duplicate object creates an offset copy.
- Image import/rendering and full-screen slideshow are still not implemented.

## Latest history implementation (verification pending)
- [x] Inspector edits store object deltas rather than full presentation snapshots.
- [x] Slide title/background/speaker notes/page-size edits store metadata deltas rather than full slide snapshots.
- [x] Keep selection/slide baselines between frames; avoid cloning full objects/slides on unchanged frames.
- [x] Coalesce repeated edits to the same object or metadata into one undo step.
- [ ] Convert add/delete/duplicate/reorder/drag actions to compact commands; the remaining structural operations still use snapshots.


## 2026-12-15 — Resource and viewport safeguards
- [x] Reject serialized presentations larger than 50 MiB before deserialization.
- [x] Bound presentations to 1,000 slides, 10,000 objects per slide, 1 MiB text/notes, and bounded title/image metadata.
- [x] Prevent object creation/duplication and slide duplication from exceeding configured limits.
- [x] Cull fully off-canvas objects before interaction and painting.
- [x] Add a uniform-grid spatial index; the canvas queries visible objects in stable paint order and rebuilds after document mutations or slide switches.


## Background resource policy
- [x] Use the shared foreground lifecycle gate: skip app update work while minimized, fully occluded or unfocused, without unloading the active document model.
- [ ] Add per-app cache eviction and cancellable worker pause/resume when those subsystems are introduced; keep restore immediate and preserve unsaved state.


## Canvas frame-cost follow-up — 2026-12-15
- [x] Skip slide objects that do not intersect the current UI clip rectangle before creating interactions or painting.
- [x] Avoid formatting/allocating a new image placeholder String on each render frame.
- [ ] Add a persistent spatial index and benchmark large slides; clip culling still scans the active slide object list.


## 2026-12-15 — Spatial-index foundation
- [x] Add a bounded uniform-grid broad-phase index that stores object indices, preserves paint order and handles very large objects and viewports safely.
- [x] Add stale-index object-count fallback and deterministic query tests.
- [ ] Integrate a revision-invalidated index into the live slide editor; current rendering still uses its existing clip scan until all object mutations invalidate the cache.
- [ ] Benchmark 1,000 / 5,000 / 10,000 objects per slide and compare query time and retained index memory.


## 2026-12-15 — Live spatial-index integration
- [x] Integrate the uniform-grid index into the slide canvas visible-object query.
- [x] Rebuild the index after edits, slide switches, document open and new presentation; guard against stale indices from another slide.
- [ ] Benchmark dense slides and tune cell size against real frame-time and memory measurements.


## 2026-12-15 — Alignment and grid authoring
- [x] Add bounded 8 px grid snapping for selected objects with idempotent model behavior and undo checkpoint integration.
- [ ] Add configurable grid spacing, guides and snap-to-guide behavior.


## 2026-12-16 — Editable slide layouts
- [x] Add nine deterministic slide layout presets with validated geometry and bounded text.
- [x] Generate normal editable text objects rather than introducing a proprietary locked layout renderer.
- [x] Preserve existing slide content by rejecting layout application on non-empty slides.
- [ ] Add a visual layout gallery to the ribbon and support image placeholders with real media insertion.


## 2026-12-17 — Export preflight
- [x] Add validated output profiles, page-range planning and export resource budgets.
- [x] Add per-slide object inventory, missing-alt-text and out-of-bounds preflight audits.
- [ ] Connect export profiles to native export dialogs and real renderers.
- [ ] Implement and verify PNG/JPEG/SVG/PDF/web export pipelines and notes inclusion.
- [ ] Add visual regression tests for export scale, clipping, fonts and transparent backgrounds.

- [x] Add an interactive export preflight panel for format, quality, scale, notes, transparency and slide-range settings.
- [ ] Connect the preflight profile to real export renderers and save dialogs; current panel estimates only.
