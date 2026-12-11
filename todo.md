# Project TODO

## P0 — Foundation
- [x] Create the Cargo workspace and workspace-level dependency policy.
- [x] Prototype the Rust-native UI framework with eframe.
- [x] Add formatting, workspace, test and Clippy CI on Windows, macOS and Linux.
- [x] Add native-runner portable binary build workflow for all three desktop OS families.
- [x] Add suite-wide German user handbook and platform build guide.
- [ ] Add localization validation and dependency/license audit.
- [x] Add shared product accent themes for Text (orange), Sheets (green) and Slides (violet).
- [x] Add deferred, memory-budgeted text undo history and idle-time document counters.
- [ ] Replace the text buffer with a rope/piece table and add incremental, viewport-based rendering.
- [ ] Create the shared app shell and launchable binaries.
- [ ] Implement locale selection and complete en/de/it resource bundles.
- [ ] Implement safe local file open/save and crash recovery.

## P1 — Product slices
- [ ] Complete the first end-to-end document workflow in StrudelText.
- [ ] Complete the first end-to-end workbook workflow in StrudelSheets.
- [ ] Complete the first end-to-end presentation workflow in StrudelSlides.
- [ ] Add initial PDF export.

## P2 — Compatibility
- [ ] Build a documented DOCX/XLSX/PPTX and ODT/ODS/ODP compatibility test corpus.
- [ ] Implement import/export adapters incrementally.
- [ ] Add round-trip and malformed-file tests.

## P3 — Release readiness
- [ ] Windows, macOS and Linux installer packaging, signing and notarization.
- [ ] Accessibility and performance audits.
- [x] Initial user and developer documentation.
- [ ] Expand the handbook as each app gains working features.
