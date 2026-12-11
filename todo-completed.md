# Completed Project Tasks

- [2026-12-11] Defined the product vision and the three application names.
- [2026-12-11] Established mandatory Rust-only, offline-first and no-AI project rules.
- [2026-12-11] Documented initial architecture, application scopes and delivery roadmap.

## 2026-12-11 — Cross-platform CI and user documentation
- Expanded the Rust quality matrix to Windows, macOS and Linux native runners.
- Added a native-runner release-build workflow for all three desktop applications.
- Added platform build requirements, native Linux dependencies, current support status and remaining packaging/QA work in docs/PLATTFORMEN.md.
- Added the suite-wide German HANDBUCH.md with separate implemented/planned feature sections for StrudelText, StrudelSheets and StrudelSlides.

## 2026-12-11 — StrudelSheets and StrudelSlides editing expansion
- Added common spreadsheet aggregate/math formula functions and bounded range evaluation.
- Added formula bar, address navigation, basic keyboard/clipboard workflow, worksheet rename/removal and recent workbook actions.
- Added slide ellipse shape, z-order actions, slide metadata and speaker notes, plus recent presentation actions.
- Authored regression tests; not marked as verified because no Rust compiler or manual Actions run was available.
