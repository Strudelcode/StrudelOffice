# StrudelOffice — Product Specification

## 1. Vision

StrudelOffice is a native desktop office suite built in Rust. It brings together three independent but consistent applications:

- **StrudelText:** professional word processing.
- **StrudelSheets:** spreadsheet editing, formulas and data analysis.
- **StrudelSlides:** slide authoring and presenting.

The suite should be familiar to people who use mainstream office software while remaining original in branding, implementation and interaction design.

## 2. Product boundaries

### Included

- Local document creation, editing, saving, recovery, printing and export.
- Offline-first native desktop applications for Windows, macOS and Linux from the outset. Platform-specific release readiness is gated by CI and real-device validation.
- English, German and Italian localization.
- Common Microsoft Office and OpenDocument import/export.
- Shared settings, themes, recent files, dialogs, keyboard conventions and accessibility.
- A unified launcher and independent app entry points.
- Local templates, fonts and reusable assets with documented licenses.

### Explicitly excluded

- AI writing, formula, design or presentation assistance.
- Required cloud storage, online accounts or collaboration servers.
- Mandatory telemetry, advertising, subscriptions or activation.
- Execution of VBA macros, Office Scripts or embedded executable content.
- A web-based editor or a browser wrapper.

## 3. Applications and scope

### StrudelText

A full word processor, not a plain text editor.

Core scope:
- Rich text editing with paragraphs, character formatting, styles and themes.
- Page layout, margins, orientation, columns, page and section breaks.
- Headers, footers, page numbering, footnotes and endnotes.
- Tables, images, shapes, text boxes, hyperlinks and captions.
- Lists, numbering, indentation, tabs and alignment.
- Find/replace, spell-check integration where available, word count and navigation.
- Tables of contents, indexes, citations and cross-references as later milestones.
- Comments, tracked changes and document comparison as advanced milestones.
- Print preview, PDF export and print support.
- DOCX, ODT, RTF and TXT import/export.

### StrudelSheets

A spreadsheet application with a real calculation engine.

Core scope:
- Multi-sheet workbooks, cells, ranges, rows, columns and selections.
- Cell formatting, number formats, borders, fills, alignment and conditional formatting.
- Formula parser, dependency graph, recalculation and error values.
- Common mathematical, statistical, logical, text, date/time and lookup functions.
- Relative, absolute and mixed references.
- Sorting, filtering, tables, freeze panes, data validation and named ranges.
- Charts, pivot-style summaries and print/page setup as staged features.
- Find/replace, formula bar, cell navigation and keyboard workflows.
- CSV import/export plus XLSX and ODS import/export.

### StrudelSlides

A complete presentation authoring and playback application.

Core scope:
- Slides, layouts, themes, masters and reusable templates.
- Text boxes, shapes, images, tables, charts and media placeholders.
- Object selection, alignment, distribution, grouping, ordering and transforms.
- Typography, fills, outlines, effects and object formatting.
- Transitions and animation timelines as staged features.
- Speaker notes, presenter view, slide sorter and full-screen presentation.
- Guides, grids, snapping, zoom, thumbnails and selection pane.
- PPTX and ODP import/export plus PDF export.

## 4. Shared experience

All applications should share:
- A consistent title bar, menus, command search and settings experience.
- Common file operations: New, Open, Save, Save As, Export, Print and Recent.
- Unified keyboard shortcut conventions.
- Light, dark and system themes.
- Locale selector: English, Deutsch, Italiano.
- Accessible controls, focus indicators and scalable UI.
- Local recovery and safe-save behavior.
- A consistent status bar and contextual help.

Each app may use its own accent color, but the suite should remain visually coherent.

## 5. File compatibility strategy

Compatibility is a first-class product feature, not a final export checkbox.

Priority:
1. Correctly create, open, edit and save the app's native internal model.
2. Reliable round-trip for common DOCX/XLSX/PPTX and ODT/ODS/ODP documents.
3. PDF export and printing.
4. Broader feature coverage and fidelity for complex documents.

Import/export must use dedicated adapters. Maintain a compatibility matrix and real-world fixtures. When unsupported content is encountered, show a clear warning and preserve opaque package parts when feasible.

Do not claim full Microsoft Office compatibility until a documented test corpus demonstrates it. Complex layouts, formulas, charts, fonts, animations and advanced document features require explicit tests.

## 6. Technical direction

- Rust stable and Cargo workspace.
- Native desktop UI using a Rust-native immediate-mode UI foundation (initial evaluation: egui/eframe).
- A shared UI component and theme layer.
- A shared document model foundation, with separate semantic models for text, spreadsheets and slides.
- GPU-accelerated rendering where it provides measurable value; graceful CPU fallback.
- Local filesystem storage with atomic writes and recovery.
- Format adapters isolated from the core model.
- Offline test fixtures and deterministic tests.

The initial UI stack is a decision to validate with a small technical prototype before broad feature implementation. Record any replacement in an architecture decision record.

## 7. Localization requirements

Supported locales:
- `en` — English (default/fallback)
- `de` — German
- `it` — Italian

Locale selection must be available during first launch and later in Settings. All application strings must use translation keys. Missing translations must fall back to English and be caught by CI.

## 8. Quality attributes

- No data loss on normal shutdown, crash recovery or failed save.
- Predictable performance on large documents and workbooks.
- Clear feedback for long operations.
- Keyboard-first editing and navigation.
- Accessible color contrast and focus visibility.
- Robust parsing of untrusted files.
- Reproducible builds and dependency/license tracking.
- No network requirement for core features.

## 9. Delivery philosophy

Build vertical slices rather than empty feature checklists. A slice includes the data model, UI, persistence, localization, tests and documentation needed for a real workflow. Prioritize a small number of complete workflows over dozens of non-functional controls.
