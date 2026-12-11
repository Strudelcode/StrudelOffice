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
