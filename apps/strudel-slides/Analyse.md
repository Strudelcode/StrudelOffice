
- Repeated edits to the same object/slide metadata are coalesced in place; the first before-state is retained while only the latest after-state is replaced. This bounds history growth during typing and slider drags.

## Implementation update — 2026-12-15 — Compact history deltas
- Object inspector edits now store only before/after state for the edited object instead of cloning the entire presentation. Slide title/background/speaker-note/page-size edits store a small metadata delta instead of cloning a full slide (including all its objects).
- The UI keeps one baseline for the currently selected object and slide. It refreshes that baseline only when selection changes or an edit is committed, avoiding large object/slide clones on every frame.
- Consecutive edits to the same object or slide metadata coalesce into one history step. Structural changes and canvas drag operations still use full presentation snapshots, with the 64 MiB/50-entry shared history budget.
- This materially reduces retained undo data for inspector edits, but does not yet eliminate full snapshots for all structural operations; command-based add/delete/reorder/drag history remains future work.
# StrudelSlides — Product and Engineering Analysis

**Target:** a professional offline-first Rust presentation application with workflows comparable to Microsoft PowerPoint. This document defines the target scope, not the current implementation.

## Product experience

The presentation is the primary document. The workspace should contain a slide thumbnail rail, central canvas, contextual ribbon, formatting/selection pane, speaker notes area and status bar. Users must be able to select, align, resize, group, layer and format objects precisely. Full-screen presenting is a core workflow.

## Presentation structure
- New/open/save, recent presentations, templates and themes.
- Slides, sections, reorder, duplicate, hide and delete.
- Slide layouts, master slides and reusable placeholders.
- Speaker notes, slide numbers, headers/footers and metadata.
- Outline view, slide sorter and thumbnail navigation.

## Canvas and objects
- Text boxes, paragraphs, typography, bullets and numbering.
- Shapes, connectors, lines, arrows and SVG assets.
- Images with crop, mask, transparency, rotation and alt text.
- Tables, charts and media placeholders.
- Selection handles, snapping, guides, grids and rulers.
- Alignment, distribution, grouping, ordering, locking and transforms.
- Object pane for complex slides and keyboard-first selection.

## Design system
Themes with colors, fonts, effects and backgrounds; master layouts and templates; slide size; fill, gradient, transparency, outline, shadow and effects; paragraph spacing and text fitting; reset-to-layout behavior.

## Motion and presenting
Slide transitions and timing; object animation timelines and triggers; speaker notes; presenter view with next-slide preview and timer; full-screen show with keyboard/remote navigation and loop mode; rehearse timings; PDF export.

## Review and accessibility
Comments, notes, spell checking, language settings, reading order, alt text, contrast and accessibility checks. Presentation comparison can be a later milestone.

## Formats

PPTX import/export, ODP import/export and PDF export. Compatibility tests must cover object geometry, fonts, text fitting, images, tables, charts, masters and transitions. Unsupported content must be reported, not silently discarded. Embedded macros and executable content are never run.

## Architecture

Separate presentation model, object geometry, layout/master resolution, text layout, rendering, editing commands, selection/transform engine, animation timeline, presenter runtime, persistence and format adapters. UI state must not own canonical slide content. Geometry operations should be deterministic and undoable. Editing and presenter playback should share a tested scene representation.

## Offline, localization and quality

All authoring, presenting, save and export workflows work offline. Support English, German and Italian, including proofing language per text range. Keyboard accessibility, screen-reader labels, high-DPI rendering and visible focus are required. No AI, telemetry, mandatory account or cloud dependency.

## Delivery sequence

1. Presentation model, slide canvas, native persistence and undo/redo.
2. Text boxes and shapes with robust selection/transforms.
3. Themes, masters, layouts and reusable templates.
4. Images, tables, charts, guides and snapping.
5. Speaker notes, presenter view and slide show.
6. PPTX/ODP adapters and PDF export.
7. Transitions, animations, accessibility and production hardening.

## Current status

Only the initial app shell exists. No slide editor, presentation object model, renderer, animation engine or PPTX/ODP adapter is implemented. Do not describe target functions as available until implemented.


## Mandatory low-memory implementation contract

A blank presentation must stay lightweight; the shared suite target is at or below 20 MiB incremental memory over the empty app baseline. Feature richness must not mean eagerly decoding every image or rendering every slide.

Implementation requirements:
- Keep slide/object semantic data compact and independent from renderer state.
- Render only the active slide viewport and nearby thumbnails. Generate slide-sorter thumbnails lazily and retain only a bounded working set.
- Use spatial indexing/visibility culling so off-screen objects are not repeatedly laid out, painted or hit-tested.
- Store imported image bytes once in shared immutable buffers; decode only when visible and at a resolution appropriate for the display scale.
- Enforce maximum decoded image dimensions/pixels, total embedded media size and concurrent decode count. Use downsampled previews and bounded LRU caches.
- Use compact command/delta undo for object/slide changes rather than cloning the whole presentation on each drag or property edit.
- During dragging/resizing, update transient geometry and commit one undoable operation at interaction end; avoid allocations per pointer frame.
- Run image decoding, thumbnail generation, imports and exports off the UI thread with cancellation and bounded queues.
- Release presentation-specific thumbnails, decoded images and layout caches on close or memory pressure.

Performance release gates: benchmark empty app, blank deck, 100-slide vector deck, 1,000 objects on one slide, image-heavy deck, slide switching, dragging, slideshow startup and close/release. Record RAM, cache bytes, frame time, decode peaks and idle CPU. Current prototypes are not considered compliant until measured.

## Implementation update — 2026-12-15 — Resource limits and canvas culling
- The presentation model now rejects input payloads above 50 MiB before deserialization and validates a maximum of 1,000 slides and 10,000 objects per slide. Text/notes and title/image metadata have explicit byte ceilings; object/slide duplication also checks capacity.
- The active canvas skips fully off-canvas objects before building egui hit-test interactions or painting. This is visibility culling, not spatial indexing: the current implementation still iterates the active slide's object vector and must be replaced with a measured spatial index for very large slides.
- These safeguards reduce unbounded-input and off-canvas UI work but do not prove the process-level RAM targets; native benchmarks remain required.


## Implementation update — 2026-12-15 — Canvas clipping
- Active-slide objects are skipped before egui hit testing/painting when they fall outside the current clip rectangle or slide canvas.
- Image placeholder text is borrowed directly from model alt text, avoiding a formatted String allocation on each frame.
- This reduces work for clipped content but does not yet provide a spatial index: the object vector is still scanned. Large-slide benchmarks remain required.
