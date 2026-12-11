# Roadmap

This roadmap is ordered by dependency. Dates are intentionally not promised.

## Phase 0 — Repository foundation
- [x] Define product vision, app names and project rules.
- [x] Define Rust-only, offline-first and no-AI requirements.
- [x] Define workspace boundaries and application scopes.
- [x] Create Cargo workspace and three runnable app shells.
- [x] Add CI for formatting, workspace checks, tests and Clippy.
- [ ] Add localization validation, dependency/license audit and security scanning.
- [x] Validate UI framework with a Rust-native eframe prototype.
- [x] Add Windows, macOS and Linux CI matrix for formatting, workspace checks, tests and Clippy.
- [x] Add native-runner portable binary build workflow for all three desktop OS families.
- [ ] Add real-device GUI smoke tests and platform-specific packaging/signing.

## Phase 1 — Shared desktop foundation
- [ ] Window lifecycle, menus, dialogs and command routing.
- [x] Initial shared product-accent theme tokens and interaction styling.
- [ ] Complete shared design system, icons, typography and light/dark theme QA.
- [ ] English/German/Italian locale switching.
- [ ] Open/save/save-as, recent files and safe atomic writes.
- [ ] Crash recovery and unsaved-change protection.
- [ ] Keyboard shortcuts, clipboard, drag-and-drop and accessibility baseline.
- [ ] Native Windows, macOS and Linux packaging (MSI/MSIX or installer, signed/notarized DMG/PKG, DEB/RPM/AppImage/Flatpak).

## Phase 2 — First useful vertical slices
- [ ] StrudelText: create, edit, format, save and reopen a multi-page document.
- [ ] StrudelSheets: create a workbook, edit cells, calculate basic formulas and save.
- [ ] StrudelSlides: create slides, add text/shapes, save and run a slideshow.
- [ ] PDF export for all three apps.
- [ ] Initial DOCX/XLSX/PPTX and ODT/ODS/ODP import/export prototypes.

## Phase 3 — Core productivity
- [ ] Text styles, page layout, tables, images, headers and footers.
- [ ] Spreadsheet formula engine, references, common functions, formatting, filters and charts.
- [ ] Slide masters/layouts, object alignment, images, tables, themes and notes.
- [ ] Reliable round-trip tests for common file formats.

## Phase 4 — Advanced workflows
- [ ] Track changes, comments, references and long-document tools.
- [ ] Advanced formulas, conditional formatting, validation, pivot-style analysis and charts.
- [ ] Transitions, animation timelines, presenter view and media workflows.
- [ ] Printing, accessibility and performance for large files.

## Phase 5 — Compatibility and polish
- [ ] Expand compatibility corpus and close documented gaps.
- [ ] Cross-platform QA and packaging.
- [ ] Localization review by fluent speakers.
- [ ] Accessibility audit and performance benchmarks.
- [ ] Stable release criteria and user documentation.

## Prioritization

P0 = data safety, buildability and core workflows.
P1 = daily-use editing and interoperability.
P2 = advanced authoring and productivity.
P3 = specialist features and polish.

A feature is not complete until it works end-to-end, is localized, tested and documented.
