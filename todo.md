# StrudelOffice — Master TODO

This is the single source of truth for project order. Work strictly from top to bottom unless a dependency requires otherwise. Do not start advanced Word/Excel/PowerPoint features while the applications cannot reliably build, launch, initialize and load their resources.

## Phase 0 — Repository builds and starts

### 0.1 Build foundation
- [x] Create the Rust workspace and shared dependency policy.
- [x] Add the three application binaries and shared UI crate.
- [x] Add formatting, check, test and Clippy CI jobs.
- [x] Add Windows, macOS and Linux CI matrix.
- [x] Add native-runner portable binary build workflows for the three desktop OS families.
- [ ] Make every CI job green on the latest branch commit; fix all compiler, test, lint and packaging warnings.
- [ ] Pin and audit dependencies; add license, vulnerability and supply-chain checks.
- [ ] Add reproducible release builds and artifact verification.

### 0.2 Application startup and runtime
- [x] Confirm all three binary entry points exist.
- [ ] Verify each app launches on Windows, macOS and Linux on real runners.
- [ ] Add a consistent startup sequence: initialize logging, paths, settings, localization, theme, resources and document services.
- [ ] Add startup diagnostics and a useful error screen instead of silently exiting.
- [ ] Add graceful shutdown and save/unsaved-changes coordination.
- [ ] Add automated GUI smoke tests that launch each app and verify its main window.
- [ ] Add app version/build metadata and an About dialog.

### 0.3 Resource and configuration loading
- [ ] Define a versioned settings schema and migration mechanism.
- [ ] Load default settings safely when no user settings exist.
- [ ] Load and validate en/de/it translation resources at startup.
- [ ] Load original app logos, icons, fonts and other bundled resources; verify missing/corrupt resource handling.
- [ ] Define platform-specific config, data, cache, documents and log directories.
- [ ] Add first-run initialization and reset-to-defaults.
- [ ] Test startup with missing, malformed, old and read-only configuration/resource directories.

### 0.4 Shared desktop shell
- [x] Add initial shared app shell and app-specific accent tokens.
- [ ] Complete consistent window lifecycle, menus, dialogs and command routing.\n- [x] Add application-specific spreadsheet cell formatting and row/column layout controls.\n- [x] Add slide multi-selection, alignment/distribution and precise object geometry editing.\n- [x] Expand StrudelText review cleanup with sorting, de-duplication and line numbering.
- [x] Add persistent System/Light/Dark theme selection in the shared shell.
- [ ] Complete typography, icons, spacing and high-DPI scaling.
- [x] Persist language selection in StrudelText and the shared shell.
- [ ] Complete English/German/Italian localization across every screen.
- [ ] Add keyboard shortcut registry, clipboard integration and drag-and-drop.
- [ ] Add accessibility baseline and keyboard-only navigation.
- [x] Add shared recent-file list, remove and clear controls to the shared shell.
- [x] Record saved/opened StrudelText documents in persistent recent history.
- [ ] Add functional recent-file reopen actions and complete the welcome/start screen.

## Phase 1 — Safe document lifecycle (before advanced editing)
- [ ] Implement shared file open/save/save-as service with explicit error reporting.
- [ ] Implement safe atomic writes, backups and recovery after interrupted saves.
- [ ] Implement unsaved-change prompts and close/reopen behavior.
- [ ] Implement autosave/recovery snapshots with retention limits.
- [ ] Implement file type detection, extension validation and size limits.
- [ ] Add cross-platform tests for open, save, overwrite, permissions, disk-full and corrupted files.
- [x] Add shared bounded recent-file history service (15 entries, deduplication, remove/clear, atomic persistence and corruption reporting).
- [x] Integrate recent-file persistence into StrudelText save/open flows.
- [ ] Integrate recent documents into Sheets/Slides start screens and implement reopen-last-session.

## Phase 2 — First complete workflow in each app
- [ ] StrudelText: create, edit, save, close and reopen a basic document.
- [x] Add versioned StrudelSheets workbook/worksheet/cell data model and deterministic arithmetic formula evaluator with references, precedence, division-by-zero and circular-reference errors.
- [x] Add safe versioned workbook save/load through the shared bounded atomic file service.
- [x] Add first functional StrudelSheets grid with editable cells, 12 columns × 40 rows, sheet switching, add sheet, formula display, open/save/save-as, cell-level undo/redo and local recent history.
- [ ] Add unsaved-change prompts and robust recent-file reopen to Sheets.
- [x] Add versioned StrudelSlides presentation/slide/object model with geometry validation, slide duplication/removal and object z-order operations.
- [x] Add safe versioned presentation save/load through the shared bounded atomic file service.
- [x] Add first functional StrudelSlides canvas with slide navigation, add/duplicate/delete slide, text/rectangle objects, object selection/dragging, editable object properties, bounded undo/redo and open/save/save-as.
- [ ] Add text editing handles, image insertion, unsaved-change prompts and slideshow mode.
- [ ] Add end-to-end UI tests for all three workflows.
- [ ] Run and verify the bounded UTF-8 CSV import/export tests on the StrudelSheets workflow.
- [ ] Add export to PDF for each app.

## Phase 3 — Core editing engines
- [ ] StrudelText: independent text model, cursor/selection, undo commands and incremental layout.
- [ ] StrudelSheets: grid model, formula parser, dependency graph and deterministic calculation engine.
- [ ] StrudelSlides: slide/object model, canvas renderer, selection and transforms.
- [ ] Add performance benchmarks and memory budgets for representative large files.
- [ ] Keep semantic document models separate from disposable rendering caches.

## Phase 4 — Everyday productivity features
- [ ] StrudelText: rich text, styles, paragraphs, page layout, tables, images, headers and footers.
- [ ] StrudelSheets: logical/text/date/lookup formulas, formatting, row/column operations, sorting, filters and charts (common math/statistical functions and sheet rename/removal are implemented; verification pending).
- [ ] StrudelSlides: layouts, masters, themes, real image insertion, tables, charts and slideshow (speaker notes, slide backgrounds, ellipse shapes and z-order controls are implemented; verification pending).
- [ ] Add complete localization and keyboard shortcuts for every shipped feature.

## Phase 5 — File compatibility
- [ ] Build documented DOCX/XLSX/PPTX and ODT/ODS/ODP compatibility corpus.
- [ ] Verify CSV import/export for StrudelSheets with passing tests; TXT import/export exists in StrudelText.
- [ ] Add RTF import/export where applicable.
- [ ] Implement import/export incrementally, preserving unsupported source content where possible.
- [ ] Add round-trip, malformed-file, large-file and regression tests.
- [ ] Document compatibility gaps honestly in the handbook.

## Phase 6 — Advanced features
- [ ] StrudelText: comments, tracked changes, references, citations, index and document comparison.
- [ ] StrudelSheets: advanced formulas, conditional formatting, validation and pivot-style analysis.
- [ ] StrudelSlides: transitions, animation timeline, presenter view and media workflows.
- [ ] Add printing, accessibility and advanced offline tools.

## Phase 7 — Release readiness
- [ ] Build native Windows installers and signing pipeline.
- [ ] Build signed/notarized macOS packages.
- [ ] Build Linux packages (AppImage, Flatpak, DEB/RPM as appropriate).
- [ ] Test upgrades, uninstall, data preservation and rollback.
- [ ] Run cross-platform GUI, accessibility, security, performance and compatibility audits.
- [ ] Complete English, German and Italian handbook/release documentation.

## Working rules
- Complete each phase's startup/data-safety requirements before advancing to feature-heavy work.
- A checkbox is checked only when the feature exists in the repository and has passing automated tests; CI setup is not proof of platform runtime success.
- A feature is not done because a button exists. It must work end-to-end, survive save/reopen, handle errors, be localized and be tested.
- Never claim Microsoft Office parity without a documented feature matrix and compatibility evidence.
- [ ] Compile and run the latest formula, TSV, worksheet, slide metadata and shortcut regression tests before marking the new workflows verified.
