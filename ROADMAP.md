# Roadmap

The roadmap is dependency-first. Do not build advanced document features before the applications start reliably, load their configuration/resources and protect user files.

## Phase 0 — Build, launch and load
- [x] Define product vision, Rust-only/offline/no-AI rules and workspace boundaries.
- [x] Create three Rust app binaries and shared UI crate.
- [x] Add Windows, macOS and Linux CI/build workflows.
- [ ] Get every latest CI workflow green and verify native binaries on real OS runners.
- [ ] Add shared startup sequence, diagnostics, graceful shutdown and GUI smoke tests.
- [ ] Add settings schema, migrations, platform data/config/cache paths and first-run defaults.
- [ ] Load and validate translations, original logos, icons, fonts and bundled resources.
- [ ] Complete shared menus, dialogs, command routing, themes, accessibility and language switching.

## Phase 0.5 — Performance-first engineering (mandatory before advanced features)
- [ ] Measure empty-app and blank-document memory on all desktop platforms.
- [ ] Establish large-document, sparse-sheet and vector-presentation benchmark fixtures.
- [ ] Add bounded memory diagnostics, cache budgets and background-task backpressure.
- [ ] Implement and validate virtualized rendering and incremental update architecture in each app.
- [ ] Enforce the memory/CPU budgets in ARCHITECTURE.md as release gates.

## Phase 1 — Data safety and document lifecycle
- [ ] Shared open/save/save-as service, atomic writes and clear error handling.
- [ ] Autosave, recovery snapshots, backups and unsaved-change protection.
- [ ] Recent files, reopen-last-session, file validation and size limits.
- [ ] Cross-platform tests for permissions, read-only files, interrupted writes, disk-full and corrupt files.

## Phase 2 — First end-to-end app workflows
- [ ] StrudelText: create/edit/save/close/reopen a basic document.
- [ ] StrudelSheets: create/edit/save/close/reopen a basic workbook.
- [ ] StrudelSlides: create/edit/save/close/reopen a basic presentation.
- [ ] End-to-end GUI smoke tests for all three apps.
- [ ] PDF export for all three apps.

## Phase 3 — Editing engines and everyday productivity
- [ ] StrudelText: independent text/cursor/selection model, rich text, styles and pagination.
- [ ] StrudelSheets: grid, formulas, dependency graph, formatting, filters and charts.
- [ ] StrudelSlides: slide canvas, objects, layouts, themes, notes and slideshow.
- [ ] Incremental rendering, memory budgets and reproducible performance benchmarks.
- [ ] Require every feature to pass small/medium/large RAM and latency regression tests.

## Phase 4 — File compatibility
- [ ] Build DOCX/XLSX/PPTX and ODT/ODS/ODP compatibility corpus.
- [ ] Implement import/export incrementally and preserve unsupported content where possible.
- [ ] Add round-trip, malformed-file, large-file and regression tests.

## Phase 5 — Advanced workflows
- [ ] Text: comments, tracked changes, references, citations and document comparison.
- [ ] Sheets: advanced formulas, conditional formatting, validation and pivot-style analysis.
- [ ] Slides: transitions, animation timeline, presenter view and media workflows.
- [ ] Printing, accessibility and advanced offline tools.

## Phase 6 — Release readiness
- [ ] Windows installers and signing.
- [ ] Signed/notarized macOS packages.
- [ ] Linux packages (AppImage, Flatpak, DEB/RPM as appropriate).
- [ ] Upgrade/uninstall/data-preservation tests.
- [ ] Cross-platform GUI, accessibility, security, performance and compatibility audits.
- [ ] Complete English/German/Italian handbook and release documentation.

## Definition of done

A checkbox is complete only when the feature works end-to-end, is tested, handles errors and is documented. UI placeholders and CI configuration alone do not prove runtime support or feature parity.
