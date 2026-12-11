# Project TODO

## P0 — Foundation
- [ ] Create the Cargo workspace and workspace-level dependency policy.
- [ ] Prototype and validate the Rust-native UI framework.
- [ ] Add CI: fmt, clippy, tests, localization validation and dependency/license audit.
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
- [ ] Windows and Linux packaging.
- [ ] Accessibility and performance audits.
- [ ] User and developer documentation.
