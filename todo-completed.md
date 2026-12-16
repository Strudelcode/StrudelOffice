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

## 2026-12-11 — Further Sheets and Slides authoring workflows (implementation only; verification pending)
- Added common spreadsheet aggregate and math functions: SUM, AVERAGE, MIN, MAX, COUNT, ABS, ROUND, SQRT and POWER, including bounded cell ranges and nested functions.
- Added formula-bar editing, cell-address navigation, basic keyboard movement, single-cell copy, bounded TSV paste and a 500-entry cell-edit history cap.
- Added worksheet rename/removal, precise worksheet errors, recent workbook reopening and clear-history controls, native new/open/save/save-as shortcuts and unsaved-change guards.
- Hardened workbook decoding with cell-coordinate limits, normalized-address duplicate detection and formula-size validation.
- Expanded StrudelSlides with ellipse shapes, z-order controls, editable slide title/background/speaker notes, recent presentation reopening, keyboard shortcuts and unsaved-change guards.
- Added undo snapshots for slide metadata and object-inspector edits.
- Added regression tests for formulas/ranges/nested functions, address and TSV parsing, worksheet lifecycle and slide metadata persistence. No tests are marked verified because the environment has no Rust toolchain and Actions were not started.

- Added a bounded selected-cell grid window and distant cell-address navigation in StrudelSheets.
- Added slide dimension editing and undo support in StrudelSlides.
- Follow-up verification remains pending; no build or test run was started.

## 2026-12-15 — Shared memory reservations and multi-app safeguards
- [x] Add shared thread-safe memory reservations with RAII release, peak accounting, resize and concurrency coverage.
- [x] Add atomic-validation worksheet batch updates and single-pass transitive cache invalidation for paste.
- [x] Bound TSV clipboard bytes before parsing.
- [x] Stream StrudelText HTML escaping and enforce direct decode limits.
- [x] Bound StrudelSlides input/model resources and cull off-canvas objects before UI interaction/painting.
- [x] Enforce slide count limits in the interactive Add Slide workflow and reject oversized presentation files before payload allocation.


## 2026-12-15 — Foreground suspension and idle/resource hardening
- Added shared foreground lifecycle gating for all three apps and the shared shell.
- Removed StrudelText's permanent dirty-document repaint loop; recovery writes now happen once per edit burst with failure backoff and undo/redo coverage.
- Added workbook input/output, worksheet, populated-cell and metadata limits; routed UI edits, batch paste, undo/redo and formatting through workbook-wide capacity checks.
- Preserved sparse spreadsheet storage by avoiding empty default-format cells.
- Reduced slide canvas frame work by culling clipped objects and avoiding per-frame image placeholder string allocation.
- Regression tests are authored but not executed; no Actions workflow was triggered.


## 2026-12-16 — Product visual identity and Windows packaging
- [x] Apply a consistent restrained Strudel orange accent and neutral light/dark surfaces across all three desktop applications.
- [x] Add per-user Windows install/uninstall scripts, Start Menu and optional desktop shortcuts, and uninstall registration.
- [x] Add Windows ZIP packaging for individual apps or the complete suite with SHA-256 checksums.
- [x] Validate installer script syntax through the PowerShell parser before packaging.
- [x] Correct outdated StrudelSheets and StrudelSlides product status documentation.
- Verification remains pending: scripts and release binaries have not yet been executed on a Windows machine. Exact original application icons are not present in the repository branch and remain a blocker for branded executable/window icons.


## 2026-12-16 — Interactive editor galleries and shared product design
- [x] Add a shared StrudelOffice design system and use it in all three app title bars.
- [x] Add the searchable StrudelText template gallery with 15 editable starter templates and unsaved-change protection.
- [x] Add nine StrudelSlides layout presets to the ribbon; apply only to empty slides and generate editable objects.
- [x] Add financial spreadsheet functions and guarded math/logical functions to the formula evaluator.
- [x] Add regression coverage for template rendering, layout bounds, financial calculations and formula edge cases.
- Verification remains pending: Rust tests/build and Windows GUI interaction have not been run in this environment.
