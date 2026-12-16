# StrudelOffice engineering index

This index separates implemented foundations, integration work and unverified plans. A checkbox in a source TODO file means the implementation or artifact exists; it does not mean tests passed.

## Application source

- `apps/strudel-text/src/workflow.rs`: bookmarks, anchored review threads, tasks, revision labels and bounded workflow history.
- `apps/strudel-text/src/semantic.rs`: paragraph semantics, heading outline, document diagnostics and reading statistics.
- `apps/strudel-text/src/navigation_model.rs`: stable navigation nodes, hierarchy validation and offset rebasing.
- `apps/strudel-text/src/style_system.rs`: inherited paragraph and character style definitions.
- `apps/strudel-sheets/src/query_engine.rs`: read-only query plans, filtering, stable sorting, grouping, aggregates and joins.
- `apps/strudel-sheets/src/scenario_engine.rs`: sparse what-if overlays, scenario comparison and sensitivity calculations.
- `apps/strudel-sheets/src/import_pipeline.rs`: staged delimited-text parsing, preview and type inference.
- `apps/strudel-sheets/src/calc_scheduler.rs`: priority calculation queue, cancellation, dirty regions and cooperative budgets.
- `apps/strudel-slides/src/quality.rs`: presentation quality diagnostics and rehearsal estimates.
- `apps/strudel-slides/src/timeline.rs`: animation tracks, keyframes, easing and playback markers.
- `apps/strudel-slides/src/theme_engine.rs`: theme tokens, typography tokens and reusable layout constraints.
- `apps/strudel-slides/src/accessibility.rs`: reading order, focus order and descriptive alternatives.
- `crates/office-ui/src/performance.rs`: bounded performance metrics and resource budgets.
- `crates/office-ui/src/diagnostics.rs`: bounded diagnostic event history.

## Engineering matrices

- [QA scenario matrix](QA_SCENARIO_MATRIX.md): repeatable cases and resource-boundary checks.
- [Performance acceptance](PERFORMANCE_ACCEPTANCE.md): profiling protocol and provisional budgets.
- [File-format interoperability](FILE_FORMAT_INTEROPERABILITY.md): defensive import/export contracts and format release gates.
- [Accessibility and localization](ACCESSIBILITY_LOCALIZATION_MATRIX.md): keyboard, screen-reader, visual and EN/DE/IT acceptance.

## Integration status

The new engines are compiled as application modules and have model-level regression tests. Most are not yet wired into the visible ribbon/dialog workflows. In particular:

1. StrudelText style resolution, workflow metadata and navigation offsets still need to be updated from every editor mutation, undo, redo, paste and import operation.
2. StrudelSheets query plans and scenario overlays are read-only model foundations; applying a scenario must become a bounded, undoable workbook transaction.
3. StrudelSheets import parsing stages content but does not yet create a workbook until the UI confirms the preview.
4. The cooperative calculation queue is a scheduling primitive; it is not yet the live formula evaluator.
5. StrudelSlides timeline and accessibility trees are separate semantic models; canvas object edits must synchronize them transactionally.
6. Theme tokens and quality diagnostics need visible editor panels and migration rules before user-facing release.
7. Native format serialization must include the new models only after explicit schema-version migration tests.

## Verification truth

- Test source has been authored.
- The current editing environment does not have Cargo/rustc available.
- No build, test or Clippy result is claimed.
- GitHub Actions remain manual-only to preserve the configured Actions quota.
- Performance figures remain targets until measured on representative hardware.
- DOCX, XLSX, PPTX, ODF and PDF compatibility must not be advertised as complete until the corresponding import/export implementations pass their fixture suites.
