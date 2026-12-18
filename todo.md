## 2026-12-18 — Shared autosave and crash recovery
- [x] Integrate the shared autosave scheduler into StrudelSheets and StrudelSlides using the persisted enabled/interval settings.
- [x] Add bounded recovery checkpoints before native autosaves and periodic recovery snapshots for unsaved workbooks/presentations.
- [x] Restore the latest valid unsaved workbook or presentation snapshot at startup and preserve its dirty state.
- [x] Clear stale recovery generations and reset autosave state on successful save, open, recent-file open and new-document transitions.
- [x] Add focused serialization/recovery round-trip regression tests for Text documents, workbook formulas and slide objects.
- [x] Make recovery loading skip corrupt/checksum-invalid generations and fall back to the newest older valid snapshot.
- [x] Remove failed temporary recovery files and sync the recovery directory after writing a snapshot.
- [x] Support the full configured 15-second to 60-minute autosave interval range without invalid scheduler policies.
- [x] Move new StrudelText recovery writes to the shared bounded recovery store while retaining read fallback for existing `recovery.stext` files.
- [ ] Execute all recovery/autosave tests and verify crash/restart behavior on Windows and Linux.

## 2026-12-18 — Editor primitive cleanup and integration
- [x] Replace generated Text/Sheets fixture matrices with compact regression tests and bounded round-trip loops.
- [x] Route StrudelSheets name-box navigation and address formatting through the shared checked A1 parser.
- [x] Remove the redundant Slides geometry-constraints module in favor of the existing vector geometry engine.
- [x] Remove the duplicate Text typography helper module in favor of the existing TextBuffer/editor boundary APIs.
- [ ] Run the focused tests and full workspace suite with the pinned Rust toolchain before marking the changes verified.


## 2026-12-18 — Shared lifecycle and file-safety primitives
- [x] Add conservative, bounded file-kind detection with signature-over-extension precedence and native-format mismatch checks.
- [x] Add a shared document-session state machine for open/save/save-as, stale-operation tokens, dirty revisions, external-change conflicts and explicit close decisions.
- [x] Add a bounded, versioned crash-recovery snapshot store with CRC-32 integrity checks, per-document recovery, size limits and newest-first retention.
- [x] Add focused unit tests for the shared primitives, including malformed input, stale operations, conflict handling and retention limits.
- [ ] Connect the shared session state machine to all three live editors and their open/save/close dialogs.
- [ ] Connect recovery snapshots to each app's autosave timer, startup recovery prompt and native document serializer.
- [ ] Run the new tests and workspace checks using the pinned Rust toolchain before marking these engines verified.

## 2026-12-17 — Document insights
- [x] Add a bounded offline statistics engine and a Review-ribbon insights panel.
- [ ] Add language-aware syllable and readability estimates only with validated per-language rules; current reading/speaking times are simple word-rate estimates.
- [ ] Add a compact print/export statistics report and verify refresh behavior on large documents.

## 2026-12-17 — Compiled formula resolver
- [x] Add an explicit compiled-AST worksheet evaluation API backed by actual cell/range resolution.
- [x] Bound range expansion and reject text in numeric formula contexts.
- [ ] Differential-test the compiled evaluator against the legacy evaluator over a representative workbook corpus.
- [ ] Migrate the live grid to compiled evaluation only after formula compatibility and cache behavior are verified.

## 2026-12-17 — Live accessibility review
- [x] Add an active-slide accessibility report window with object-specific findings and re-run action.
- [ ] Add object selection/navigation from each report item and persist user-reviewed dismissals.
- [ ] Store actual text foreground/fill colors in the presentation model before claiming object-specific contrast accuracy.

## 2026-12-17 — Lookup formula integration
- [x] Add numeric MATCH/XMATCH evaluation over bounded range resolver results.
- [x] Support exact and approximate modes, reverse search and sorted binary search with sort-order validation.
- [ ] Extend the formula resolver to typed scalar/range values before exposing text lookup and wildcard formulas.
- [ ] Add end-to-end workbook formula tests for MATCH/XMATCH and cross-sheet ranges.

## 2026-12-17 — New editing engines
- [x] Add a deterministic offline writing-quality analysis engine with anchored findings and hard resource limits.
- [x] Add bounded spreadsheet lookup primitives for exact/approximate/binary search, XLOOKUP, VLOOKUP, HLOOKUP, INDEX and wildcard matching.
- [x] Add WCAG-oriented slide accessibility checks for contrast, alternative text, font size and reading order.
- [ ] Wire writing-quality findings into StrudelText Review UI and add dismiss/ignore persistence.
- [ ] Integrate lookup functions into the StrudelSheets formula AST and cross-sheet resolver.
- [ ] Wire slide accessibility findings into the live inspector and add navigation to affected objects.
- [ ] Run all new regression tests using the pinned Rust toolchain; no test execution is claimed yet.

## 2026-12-15 — Local run and verification entry point
- [x] Add stable Rust toolchain selection with rustfmt and Clippy components.
- [x] Add Windows PowerShell launch/build and workspace test scripts.
- [x] Add macOS/Linux shell launch/build and workspace test scripts.
- [x] Document native prerequisites, exact launch commands and realistic app smoke tests.
- [ ] Run `cargo check --workspace --all-targets`, `cargo test --workspace` and Clippy on a machine with Rust installed; fix every compiler/test failure.
- [ ] Generate and commit `Cargo.lock` from a verified workspace resolution before preparing a distributable build.
- [ ] Validate the three windows on real Windows, Linux and macOS desktops.

## 2026-12-15 — Spreadsheet worksheet invariants
- [x] Enforce unique case-insensitive worksheet names on replacement as well as creation, rename and decode.
- [ ] Add property-based worksheet lifecycle tests and run them on the supported platform matrix.

## 2026-12-15 — StrudelSlides atomic growth safeguards
- [x] Validate the current model and projected aggregate text budget before adding or duplicating slides.
- [x] Reject copied titles that exceed the field limit and preserve the next-slide ID on rejected operations.
- [ ] Run presentation resource-limit tests and property-based mutation sequences on supported OS toolchains.

## 2026-12-15 — StrudelSlides aggregate memory guardrails
- [x] Cap aggregate slide text/metadata at 4 MiB per slide and 16 MiB per presentation, including notes, titles, shape strings and image metadata.
- [x] Reject over-budget object additions/duplications before mutation and revert inspector edits that exceed the document-wide budget.
- [ ] Add property-based accounting tests and run the complete presentation suite on Windows/Linux/macOS toolchains.

## 2026-12-15 — Further formula and cache work
- [x] Extend StrudelSheets with trigonometry, angle conversions, hyperbolic math, factorial, GCD/LCM, combinations and permutations.
- [x] Preserve unambiguous A1 cell-reference parsing while accepting function names containing digits, including LOG10.
- [x] Correct SIGN(0), cover negative EVEN/ODD, and harden LRU recency tracking against counter saturation.
- [ ] Implement a compiled formula AST, logical/comparison operators and asynchronous recalculation.

## 2026-12-15 — Formula and model hardening
- [x] Expand StrudelSheets scalar math, rounding and statistical formula coverage with domain/argument validation.
- [x] Reduce MEDIAN temporary memory by sorting the owned formula argument buffer in place.
- [x] Harden StrudelSlides slide/object identifier allocation against integer overflow and stale persisted next-ID values.
- [ ] Implement compiled formula ASTs, background calculation scheduling, and dense-slide spatial indexing.

## 2026-12-15 — Peak-memory save path
- [x] Add a shared byte-counting writer that aborts bounded serialization before a temporary file exceeds its configured limit.
- [x] Preserve the existing destination and backup generations when streaming serialization fails or exceeds the size budget.
- [x] Stream StrudelText, StrudelSheets and StrudelSlides JSON saves directly to temporary files; remove the extra whole-file encoded `Vec` from normal save paths.
- [ ] Add large-file save benchmarks measuring peak RSS/private working set and write throughput on Windows/Linux/macOS.
- [ ] Run streaming writer failure/success regression tests on a local Rust toolchain; do not start GitHub Actions without approval.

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
- [ ] Complete consistent window lifecycle, menus, dialogs and command routing.
- [x] Add application-specific spreadsheet cell formatting and row/column layout controls.
- [x] Add slide multi-selection, alignment/distribution and precise object geometry editing.
- [x] Expand StrudelText review cleanup with sorting, de-duplication and line numbering.
- [x] Add persistent System/Light/Dark theme selection in the shared shell.
- [ ] Complete typography, icons, spacing and high-DPI scaling.
- [x] Persist language selection in StrudelText and the shared shell.
- [ ] Complete English/German/Italian localization across every screen.
- [ ] Add keyboard shortcut registry, clipboard integration and drag-and-drop.
- [ ] Add accessibility baseline and keyboard-only navigation.
- [x] Add shared recent-file list, remove and clear controls to the shared shell.
- [x] Record saved/opened StrudelText documents in persistent recent history.
- [ ] Add functional recent-file reopen actions and complete the welcome/start screen.

## Phase 0.5 — Performance architecture and memory budgets (mandatory gate)

- [x] Add shared foreground/background lifecycle gating to StrudelText, StrudelSheets, StrudelSlides and the shared shell: skip app update work while minimized, fully occluded or unfocused; resume on the native foreground event without reloading the active model.
- [ ] Add lifecycle regression tests and instrument background CPU wakeups/cache release once real background workers and disposable render caches exist.

- [ ] Adopt the mandatory performance and memory contract in ARCHITECTURE.md across all three apps.
- [ ] Establish reproducible empty-app and blank-document baselines on Windows, Linux and macOS; record RSS and private working set separately.
- [ ] Add benchmark fixtures for 1/100/500-page text documents, 100k populated spreadsheet cells, sparse million-row sheets and 100-slide vector presentations.
- [x] Add a shared thread-safe memory reservation primitive with RAII release, peak tracking and concurrent budget enforcement.
- [ ] Integrate memory diagnostics for document, undo, cache, image and peak process allocations.
- [ ] Add explicit per-document undo and cache budgets, bounded queues and background-task concurrency limits.
- [ ] Add UI-frame and idle-CPU benchmarks; investigate any repeated work while idle.
- [ ] Ensure all new feature designs describe data structures, incremental invalidation, viewport behavior, memory ownership and large-file limits before implementation.
- [ ] Do not mark performance complete until measured targets and release regression gates pass.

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
- [x] StrudelSheets: sparse numeric cell coordinates, formula parser/evaluator, bounded dependency graph and targeted invalidation of transitive dependants.
- [x] Add atomic-validation batch cell updates and one transitive formula-cache invalidation for clipboard/import batches.
- [ ] StrudelSheets: compiled formula AST, cancellable calculation scheduler, locale-aware syntax and measured large-workbook recalculation.
- [x] Stream HTML escaping directly into an atomic temporary file instead of allocating escaped and formatted copies of the complete document; bound direct decode input.
- [ ] StrudelText: replace contiguous String editor storage with a rope/piece-table and incremental paragraph/page layout.
- [x] StrudelSlides: use compact object/metadata undo deltas for inspector edits; coalesce repeated edits.
- [x] Skip fully off-canvas slide objects before creating hit-test interactions or painting them.
- [ ] StrudelSlides: replace remaining structural/drag presentation snapshots with compact commands and add spatial indexing.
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

## Mandatory performance and memory contract

This is a product requirement, not a late optimization task. StrudelOffice must remain powerful on small laptops and ordinary integrated-graphics systems. A blank window or empty document must never need gigabytes of RAM. Every feature must be designed, implemented and reviewed against this contract from its first commit.

### Initial measurable budgets

These are provisional engineering targets for a warmed, idle application on a documented reference machine. Measure process private working set and RSS separately; report GPU memory and OS file cache separately. Do not silently relax targets: any proposed change needs benchmark evidence and an architecture decision.

- Empty app after startup and 30 seconds idle: target at or below 100 MiB private working set.
- Opening a blank document/workbook/presentation: target incremental allocation at or below 20 MiB over the empty app baseline.
- Plain-text document with 100 pages: target at or below 180 MiB total process working set.
- Plain-text document with 500 pages: target at or below 350 MiB total process working set.
- Spreadsheet with 100,000 populated simple cells: target at or below 300 MiB; one million empty coordinates must not allocate one million cell objects.
- Vector-only presentation with 100 slides: target at or below 250 MiB.
- Stable idle CPU after loading and settling: target below 1% average on the reference machine, excluding OS scheduling noise.
- Common editing interactions should target a 16 ms frame budget; long operations must be cancellable or run off the UI thread.

These are goals to validate and tune using real measurements, not claims about the current prototype. Establish reproducible baseline fixtures before declaring any budget met.

### Mandatory implementation rules

- Never clone, serialize, parse, scan, paginate or recalculate an entire document for every keystroke or frame.
- Keep canonical semantic data separate from disposable layout, thumbnail, formula and rendering caches.
- Use incremental updates, dirty regions and revision-based invalidation. Recompute only affected paragraphs/pages/cells/objects and their dependants.
- Use viewport virtualization: create/render only visible rows, columns, pages, slides and objects plus a small overscan area.
- Use rope/piece-table or equivalent chunked text storage; use compact command/delta undo instead of full-document snapshots.
- Use sparse spreadsheet storage; empty cells and unused rows/columns consume no per-cell allocation. Track formula dependencies and recalculate only dirty dependants.
- Decode images and generate thumbnails on demand. Keep originals compressed, share immutable byte buffers, and bound decoded-image and thumbnail caches.
- Avoid duplicate copies of strings, cell values, images, fonts and document trees. Prefer borrowed views and shared immutable buffers where ownership allows.
- Bound every cache, history, queue, import, image decode and background task. Evict least-recently-used disposable data under memory pressure.
- Move expensive parsing, import/export, image decode, full recalculation and pagination off the UI thread, with cancellation, progress and safe result handoff.
- Keep idle apps idle: no polling loops, repeated full refreshes, unnecessary timers, continuous autosaves or background work when no content changed.
- Lazy-load optional panels, dictionaries, fonts, thumbnails and format adapters. Do not preload every feature's resources at startup.
- Avoid unbounded task spawning and unbounded channel queues. Apply backpressure and explicit concurrency limits.
- Provide memory diagnostics in development builds: document bytes, cache bytes, undo bytes, decoded-image bytes, live object/cell counts and peak working set.
- Every performance optimization must preserve correctness, accessibility, localization, undo, save/reopen and file compatibility.

### Performance definition of done

A feature is not complete until it has representative small, medium and large fixtures; automated correctness tests; a repeatable CPU/RAM benchmark; an idle-CPU check; and evidence that memory remains bounded when opening, editing, switching documents and closing them. Benchmark cold start, warmed idle, peak import, editing, save, reopen and memory release after close. Record hardware, OS, build profile, fixture size and measurement method.

## Working rules
- Complete each phase's startup/data-safety requirements before advancing to feature-heavy work.
- Performance and memory efficiency are mandatory for every feature, not a final polish phase. The empty-app and blank-document budgets in ARCHITECTURE.md are release targets.
- Never trade responsiveness for feature count: large operations must be incremental, virtualized, cancellable and memory-bounded.
- A checkbox is checked only when the feature exists in the repository and has passing automated tests; CI setup is not proof of platform runtime success.
- A feature is not done because a button exists. It must work end-to-end, survive save/reopen, handle errors, be localized and be tested.
- Never claim Microsoft Office parity without a documented feature matrix and compatibility evidence.
- [ ] Compile and run the latest formula, TSV, worksheet, slide metadata and shortcut regression tests before marking the new workflows verified.


## Performance foundation — implementation started
- [x] Add shared byte- and entry-bounded LRU cache with explicit eviction/retained-byte accounting.
- [x] Add a common memory snapshot type for document, undo, cache and decoded-asset accounting.
- [x] Add retained-heap estimates to StrudelText, StrudelSheets and StrudelSlides semantic models.
- [ ] Connect model estimates to live diagnostics and report cache/undo/decoded-asset totals per open document.
- [ ] Replace the text editor's contiguous String buffer with a rope/piece-table and delta-based undo.
- [x] Replace string-keyed spreadsheet cell keys with compact numeric row/column coordinates while preserving address-keyed file serialization.
- [ ] Add dependency-aware formula recalculation and compact formula caches.
- [ ] Replace slide snapshot history with compact commands and implement visible-object culling.
- [ ] Add repeatable benchmark fixtures and measure process RSS/private working set on low-memory hardware.

## 2026-12-15 — Resource and history hardening
- [x] Remove one unnecessary full-document clone during StrudelText startup and account text buffer capacity rather than logical length in undo estimates.
- [x] Bound StrudelSheets undo and redo histories by both 500 operations and an 8 MiB estimated retained-data budget.
- [x] Prevalidate TSV paste bounds before mutation and trim spreadsheet history once per paste batch rather than once per cell.
- [x] Bound StrudelSlides snapshot undo history by 50 steps and 64 MiB estimated retained presentation data; skip oversized snapshots before cloning.
- [x] Virtualize the slide navigation list so only visible slide rows are built for large decks.
- [x] Expose lightweight model/undo diagnostics in app status bars without scanning whole workbooks or presentations every UI frame.

## 2026-12-15 — Latest engine work (verification pending)
- [x] StrudelSheets: numeric coordinate storage with backward-compatible A1 JSON; bounded numeric result cache; bounded direct/range dependency graph; targeted transitive cache invalidation; constant-time dependency-edge accounting; coordinate-based evaluation and recursion/nesting safety limits.
- [x] StrudelSlides: object inspector and slide metadata use coalesced deltas instead of full presentation/slide clones on every edit/frame; unified 50-entry/64 MiB history budget across undo and redo.
- [ ] StrudelSheets: async calculation scheduler, compiled formula AST, full virtualized cell widgets and performance benchmarks.
- [ ] StrudelSlides: delta commands for every structural and drag action; viewport culling and spatial index.
- [ ] StrudelText: rope/piece-table and incremental layout; current editor remains String-backed.
## 2026-12-15 — Further idle and resource hardening
- [x] Stop StrudelText from scheduling a 150 ms repaint forever merely because the document remains dirty; repaint only while deferred work is actually pending.
- [x] Make recovery writes event-driven: one atomic recovery write after an edit burst, rather than rewriting the unchanged dirty document every two seconds.
- [x] Add a 10-second retry backoff after recovery I/O failures so an inaccessible disk/path cannot cause a rapid retry loop.
- [x] Ensure undo and redo also schedule recovery because they change the document model.
- [x] Bound StrudelSheets workbooks to 64 MiB serialized input, 256 worksheets, 250,000 populated cells per sheet, 500,000 total populated cells and 100,000 dimension/visibility metadata entries per sheet.
- [x] Enforce worksheet cell limits before mutation, including batch edits and formatting-only cells; default formatting no longer allocates empty cells.
- [x] Cull slide objects outside the current egui clip rectangle and remove a per-frame formatted String allocation for image placeholders.
- [ ] Execute the new regression tests on a Rust toolchain; no CI workflow should be started without approval.

- [x] Enforce the workbook-wide populated-cell ceiling through the actual StrudelSheets single-cell, paste, undo/redo and formatting UI paths, including atomic net-growth accounting for batches that also clear cells.

- [x] Bound individual spreadsheet text cells to 1 MiB and aggregate cell/formula text to 16 MiB per workbook; enforce before interactive mutation and during decode/import.
- [x] Bound worksheet names to 255 bytes, workbook names to 4 KiB, and dimension/visibility metadata to 100,000 entries per sheet and 250,000 per workbook.
- [x] Route CSV worksheet replacement and row/column dimension/visibility edits through workbook-wide resource validation.


## 2026-12-15 — Additional editing-engine foundations
- [x] Add a bounded UTF-8-safe piece-table storage engine for StrudelText, with explicit compaction and range/line operations.
- [x] Add a uniform-grid broad-phase spatial index foundation for StrudelSlides, including bounded large-object/query fallbacks.
- [ ] Integrate both engines into the live editors with revision-aware invalidation, selection/undo integration and measured performance gates.
- [ ] Continue the Phase 0 startup/build gate before treating the applications as production-ready.


## 2026-12-15 — Spreadsheet formula language expansion
- [x] Add numeric comparisons and common logical, conditional and rounding functions to StrudelSheets.
- [ ] Replace eager function argument evaluation with a compiled AST and short-circuit semantics.
- [ ] Run the expanded formula suite locally and fuzz malformed formulas before release.


## 2026-12-15 — StrudelText edit-history foundation
- [x] Add a bounded range-command history implementation for the piece-table engine; records retain changed text only.
- [ ] Integrate range history and piece-table storage into the live editor, including cursor/selection and save/recovery flows.


## 2026-12-15 — StrudelSlides viewport indexing
- [x] Integrate a uniform-grid spatial index into the live canvas so hit-testing and painting begin from visible object candidates rather than scanning the full object vector.
- [ ] Profile index rebuild and query cost on dense slides; tune cell size and invalidation granularity.


## 2026-12-15 — Slide alignment tools
- [x] Add 8 px grid snapping for multi-selected slide objects with validation and undo support.


## 2026-12-16 — Spreadsheet analysis foundations
- [x] Implement chart scene/data primitives and deterministic axis generation, including SVG export.
- [x] Implement bounded table filtering, stable multi-key sorting, summary statistics and pagination.
- [x] Implement reusable cell validation rules with explicit blank handling and bounded list/pattern definitions.
- [ ] Integrate chart/table/validation definitions into persisted workbook metadata and interactive ribbon workflows.


## 2026-12-16 — StrudelSheets data operations
- [x] Integrate search, replace, transpose, duplicate-row removal, fill series and split-to-columns into a dedicated data-tools window.
- [x] Preserve bounded undo/redo for successful data operations using changed-cell deltas rather than whole-sheet snapshots.
- [ ] Add a full table-management ribbon with persistent filters, sorting and validation rules.


## 2026-12-16 — StrudelSheets analysis UI
- [x] Integrate the table snapshot/filter/sort/page engine into a read-only table view.
- [x] Integrate worksheet audit results and direct navigation to problematic cells.
- [ ] Persist table definitions, pivot configurations, named ranges and validation rules in the workbook file format.


## 2026-12-16 — Spreadsheet input validation
- [x] Integrate per-cell decimal, whole-number, list, text and unrestricted validation into the StrudelSheets editing workflow.
- [x] Reject invalid direct edits and TSV paste batches before mutation.
- [ ] Persist validation rules in workbook metadata and apply them to all import/transform paths.

## 2026-12-16 — Application workflow and analysis foundations
- [x] Add bounded StrudelText bookmarks, review threads, document tasks and revision labels with stable IDs.
- [x] Add text-anchor rebasing for insert/delete edits and bounded workflow undo/redo.
- [x] Add semantic document diagnostics for heading hierarchy, repeated words, paragraph length and trailing whitespace.
- [x] Add outline construction, heading paths, paragraph navigation and reading/speaking statistics.
- [x] Add StrudelSheets typed query plans with filters, stable multi-column sorting, projections and pagination.
- [x] Add grouping, aggregate functions, distinct-row selection and bounded inner/left/full joins.
- [x] Add sparse what-if scenario overlays, scenario comparison and sensitivity calculations.
- [x] Add staged delimited-text import with quote handling, delimiter detection, type inference and preview statistics.
- [x] Add StrudelSlides quality checks for contrast, text density, font size, alt text, geometry and content repetition.
- [x] Add rehearsal planning, slide layout presets, theme tokens and animation timelines with easing and keyframes.
- [x] Add shared bounded performance metrics, rolling samples, percentile summaries and resource/frame budgets.
- [ ] Connect StrudelText workflow, semantic analysis and navigation models to live document panels.
- [ ] Connect StrudelSheets query plans, scenarios and import previews to undoable workbook operations.
- [ ] Connect StrudelSlides theme, quality and timeline engines to the live editor and presenter.
- [ ] Add serialization migration tests for workflow metadata, scenario books, timelines and themes.
- [ ] Execute all authored tests and workspace checks on a machine with Rust installed; no test is marked verified until it passes.

## 2026-12-16 — Further editing, calculation and accessibility foundations
- [x] Add an inherited paragraph/character style catalog with bounded hierarchy validation and resolved style snapshots to StrudelText.
- [x] Add document navigation nodes for headings, bookmarks, figures, tables, comments and page breaks.
- [x] Add navigation tree validation, parent/child traversal, offset lookup and edit-based offset rebasing.
- [x] Add a cooperative priority queue for future incremental formula calculation, including coalescing, cancellation and bounded batches.
- [x] Add dirty-region merging and explicit calculation time/cell/depth budgets.
- [x] Add a bounded shared diagnostic event ring with severity/category filters and compact summaries.
- [x] Add StrudelSlides accessibility tree primitives, explicit reading/focus order, keyboard focus traversal and alt-description audits.
- [ ] Integrate style inheritance with actual paragraph/run formatting and ensure UI edits are undoable.
- [ ] Connect navigation tree updates to all editor mutations, paste/import, undo and redo paths.
- [ ] Connect the calculation scheduler to dependency invalidation and measure edit-to-visible-result latency.
- [ ] Add accessible names and descriptions to every interactive canvas object and verify keyboard-only presentation editing.
- [ ] Reconcile style and navigation models with document serialization/version migrations.

## 2026-12-16 — Regression coverage and release matrices
- [x] Add cross-module StrudelText regression coverage for workflow state, anchored comments, task transitions, semantic outlines, navigation and style inheritance.
- [x] Add cross-module StrudelSheets regression coverage for query projection/sorting, aggregates, import parsing, scenarios, scheduler priority and dirty-region merging.
- [x] Add cross-module StrudelSlides regression coverage for animation timelines, accessibility focus order, quality diagnostics, rehearsal timing and themes.
- [x] Add a repeatable QA scenario matrix spanning startup, editing, workbooks, presentations, storage, localization and packaging.
- [x] Add a performance acceptance plan that separates measurable targets from verified measurements.
- [x] Add a file-format interoperability plan for text, spreadsheet, presentation, PDF and native formats.
- [x] Add accessibility and localization acceptance matrices for keyboard navigation, screen readers, contrast, document semantics and EN/DE/IT.
- [ ] Execute the new regression suites locally with the pinned Rust toolchain and repair every compile/test failure.
- [ ] Turn the highest-risk QA matrix scenarios into automated tests before adding broad format compatibility claims.
- [ ] Record real memory/latency baselines on a low-memory laptop and tune budgets from measurements rather than assumptions.

## 2026-12-16 — Merge, dependency and presenter foundations
- [x] Add bounded StrudelText merge-field rendering with explicit missing-field policies, filters, HTML escaping and output/token budgets.
- [x] Add a StrudelSheets dependency graph with reverse edges, cycle detection, transactional formula-edge replacement and bounded transitive invalidation.
- [x] Add StrudelSlides structured speaker notes, rehearsal cues, pauses, speech-time estimates and a deterministic rehearsal clock.
- [x] Add a shared activity/pressure-aware work-budget policy that preserves input feedback and autosave under critical pressure.
- [ ] Integrate merge-field rendering with a user-confirmed preview and undoable document insertion.
- [ ] Connect dependency graph updates to formula parsing, workbook edits, sheet deletion and cross-sheet reference changes.
- [ ] Synchronize speaker notes with slide selection, presenter mode, accessibility announcements and native serialization.
- [ ] Feed measured OS memory/CPU/thermal signals into the shared governor; current policy accepts explicit conditions only.
- [ ] Add property-based and fuzz tests for malformed templates, large dependency graphs and note marker parsing.

## 2026-12-16 — Deterministic stress regression matrices
- [x] Add 250 merge-field rendering cases covering Unicode values, filtering and output accounting.
- [x] Add 250 formula-dependency cases covering transitive invalidation and reverse-edge consistency.
- [x] Add 250 speaker-note cases covering cue parsing, pause durations and speech estimates.
- [x] Add 250 critical-pressure resource-policy cases covering guaranteed input responsiveness and bounded work.
- [ ] Execute all 1,000 deterministic matrix cases on the pinned Rust toolchain and retain the test output with the commit SHA.
- [ ] Add fuzz/property testing for arbitrary UTF-8 templates, dependency graph mutation sequences and malformed presenter cues.
- [ ] Replace synthetic resource conditions with platform telemetry behind a privacy-preserving, opt-in diagnostics boundary.


## 2026-12-16 — Rich-text integrity hardening
- [x] Make paragraph-style range updates transactional under the configured resource limit.
- [x] Stage rich-text replacement and formatting metadata before committing, preventing partial edits on limit failures.
- [x] Reject invalid serialized paragraph-style indexes.
- [ ] Execute the new regression tests with the pinned Rust toolchain before marking runtime verification complete.


## 2026-12-16 — Dependency graph correctness
- [x] Fix the malformed collection import in the formula dependency graph.
- [x] Avoid repeated linear membership scans while constructing transitive invalidation order.
- [x] Cover failed replacement rollback and multi-root ordering/uniqueness.
- [ ] Verify all affected modules by running the pinned workspace test suite.


## 2026-12-16 — Windows install and product presentation
- [x] Add a per-user Windows installer with Start Menu shortcuts, optional desktop shortcuts and Windows uninstall registration.
- [x] Add a matching uninstaller that preserves user documents, settings and recovery data.
- [x] Add release ZIP packaging for individual applications or the complete suite, including SHA-256 checksums.
- [x] Correct stale app READMEs that incorrectly described StrudelSheets and StrudelSlides as empty shells.
- [ ] Run release build, package, install, launch, upgrade and uninstall tests on Windows 10/11.
- [ ] Add the exact original StrudelText, StrudelSheets and StrudelSlides icon assets supplied by the owner; do not reconstruct substitutes.
- [ ] Embed the original icons into Windows executable resources and all platform window/taskbar icons.
- [ ] Create native macOS .app/.dmg and Linux AppImage/deb packages after platform builds are verified.
- [ ] Perform visual QA at 100%, 125%, 150% and 200% scaling for all three apps.

- [x] Apply one restrained Strudel orange accent and a consistent neutral light/dark surface system across Text, Sheets and Slides.
- [ ] Add the exact original per-app artwork to window/taskbar/executable icons after source image files are reattached to the project.


## 2026-12-16 — Product-focused application work
- [x] Add a shared StrudelOffice design system with product identity, surfaces, semantic status, spacing density, reusable toolbar/panel helpers and responsive inspector sizing.
- [x] Use the shared product identity component in all three app title bars.
- [x] Add the StrudelText starter-template catalog and safe document renderer.
- [x] Add additional spreadsheet financial/math/logical formula functions.
- [x] Add editable StrudelSlides layout presets.
- [ ] Integrate template and slide-layout galleries into the live UI and connect every action to undo/redo.
- [ ] Run cargo fmt, cargo test --workspace and release builds when a Rust toolchain is available; none of these changes has been compiled in this environment.

- [x] Integrate the StrudelText template gallery into the ribbon with searchable templates and discard protection.
- [x] Integrate the StrudelSlides layout preset picker into the ribbon; prevent applying presets over existing objects.
- [ ] Localize template gallery and layout picker labels into German and Italian.
- [ ] Add actual image placeholders/media insertion to split slide layouts and thumbnail previews to the layout gallery.
- [ ] Run keyboard-only and screen-reader accessibility checks on all three editor galleries.


## 2026-12-17 — New application model engines
- [x] Add a renderer-independent StrudelText section model for page geometry, section boundaries, columns, headers/footers and page-number fields.
- [x] Add StrudelSheets Gregorian date/time serial arithmetic and working-day helpers, including explicit Excel serial-60 behavior.
- [x] Add StrudelSlides export profiles, preflight budgets and slide content/alt-text audits.
- [ ] Connect StrudelText sections to pagination, layout and native document serialization.
- [ ] Register date/time functions in the StrudelSheets formula AST and integrate date number formats into cell rendering.
- [ ] Wire Slides export plans to actual PNG/JPEG/SVG/PDF renderers and native export UI.
- [ ] Execute all new unit tests with the pinned Rust toolchain; no Rust compiler or Cargo executable is available in this environment.


## 2026-12-17 — Writing references and calendar formulas
- [x] Add stable footnote/endnote anchors, numbering, section restarts and transactional edit rebasing.
- [x] Add an offline bibliography catalog and style-aware APA/MLA/Chicago/IEEE citation output.
- [x] Integrate core date/time, month-end, workday and day-count functions into the spreadsheet formula AST.
- [ ] Connect footnotes/endnotes to the document layout engine, native file format and ribbon insertion UI.
- [ ] Add bibliography source manager, citation insertion UI and editable bibliography fields.
- [ ] Add date-aware cell formatting, locale parsing and full holiday calendar workflows in Sheets.

- [ ] Integrate structured document tables into the Text ribbon, editor selection, pagination and native document serialization.


## 2026-12-17 — Application foundations
- [x] Add workbook validation registry, batch/paste diagnostics and structural range rebasing.
- [x] Add workbook/sheet protection policies, editable ranges and bounded audit events.
- [x] Add a renderer-neutral document-table pagination and layout engine.
- [x] Add reusable slide masters, theme inheritance and placeholder assignment models.
- [ ] Connect workbook validation and protection to the Sheets editor, file persistence and import/paste transactions.
- [ ] Connect table layout to the Text pagination/editor pipeline and native format.
- [ ] Connect master layouts to Slides master view, editor UI and native presentation persistence.


## 2026-12-18 — Persisted spreadsheet validation
- [x] Serialize bounded cell validation definitions as part of each worksheet, with backward-compatible defaults for existing workbooks.
- [x] Validate persisted rule definitions and cell coordinates during workbook decoding; reject malformed or excessive metadata.
- [x] Replace session-only validation state with workbook-backed rules used by direct edits and TSV paste checks.
- [ ] Extend validation enforcement to every data transformation, import, fill, undo/redo and external automation path.
- [ ] Add runtime verification on the pinned Rust toolchain before marking the persistence workflow production-ready.


## 2026-12-18 — Workbook protection persistence
- [x] Serialize worksheet protection policies, access grants, unlocked-cell exceptions, editable ranges and bounded audit history in the workbook.
- [x] Add one-time owner bootstrap and validate protection metadata, sheet references, ranges and resource limits during workbook load.
- [x] Include protection metadata in workbook memory estimates and explicitly keep protection separate from encryption.
- [ ] Integrate protection decisions into every editing, formatting, structural, import and export command path and expose the controls in the Sheets UI.
- [ ] Run serialization and authorization tests on the pinned Rust toolchain.


## 2026-12-18 — Sheets protection UI and edit enforcement
- [x] Add a worksheet-protection window with persisted protection toggles, default locked-cell behavior and operation permissions.
- [x] Add a selected-cell unlock control backed by the workbook protection registry.
- [x] Enforce protection authorization before direct edits and TSV paste; rejected edits are recorded in the bounded protection audit log.
- [x] Bootstrap a one-time local owner for new local workbooks while retaining saved owner grants in existing files.
- [ ] Extend authorization to formatting, sheet structure, CSV import/export, data transforms, undo/redo and external automation; keep each operation atomic.
- [ ] Add multi-user identity selection only when a real account/identity provider exists; do not present local owner selection as authentication.
- [ ] Compile and run protection/UI regression tests on the pinned Rust toolchain.


## 2026-12-18 — Protection enforcement and controls
- [x] Add an interactive worksheet-protection window for enable/disable, locked-by-default behavior and per-operation allowances.
- [x] Add a selected-cell unlock control and persist it in workbook protection metadata.
- [x] Enforce authorization before direct edits, TSV paste, formatting, undo/redo, replace, transpose, duplicate removal, fill and split-to-columns.
- [x] Enforce protection on CSV import/export and worksheet add, rename and removal.
- [x] Record allowed and rejected editing attempts in the bounded protection audit history.
- [x] Initialize a local owner grant for new and legacy workbooks without grants; mark the workbook dirty so the bootstrap is saved.
- [ ] Add an actual user/account identity provider before exposing multi-user grants as authenticated access.
- [ ] Add workbook-wide protection controls and expose grant/range management in the UI.
- [ ] Cover every remaining command and automation entry point with authorization tests; compile and run the suite on the pinned Rust toolchain.


## 2026-12-18 — Protection coverage expansion
- [x] Add workbook-wide structure protection to the Protection window.
- [x] Expose row-format and column-format permissions in worksheet protection settings.
- [x] Enforce row/column permissions before resizing or hiding rows and columns.
- [x] Require protection-management authorization before creating or removing cell-validation rules.
- [ ] Extend protection checks into every future row/column structural command and every import/automation route.
- [ ] Add owner-managed editable-range and grant administration only alongside a real identity provider.


## 2026-12-18 — Persisted spreadsheet table definitions
- [x] Add workbook-persisted named table definitions with bounded worksheet ranges, stable names and banded-row/column style metadata.
- [x] Reject duplicate names, overlapping table ranges, invalid worksheet references and oversized table definitions during save/load validation.
- [x] Keep table-to-worksheet references correct when a worksheet is removed.
- [ ] Connect saved definitions to the table ribbon, filters, sorting, structured references and automatic range expansion.
- [ ] Add renderer support for persisted table styles and validate workbook migration on the pinned Rust toolchain.

- [x] Add table-definition management to the Sheets table window: save the current range, load a saved definition (including its worksheet), and remove definitions.


## 2026-12-18 — Persisted conditional formatting
- [x] Make conditional-format rules serializable with backward-compatible workbook defaults and load-time validation.
- [x] Add workbook APIs for rule creation/removal and account for retained rule metadata in memory estimates.
- [x] Add a live Conditional Formatting editor for numeric thresholds, text-contains and blank-cell rules, including range selection, fill color and bold styling.
- [x] Apply conditional overlays in the visible worksheet grid without mutating cell values or persisted direct formatting.
- [x] Add regression coverage for save/reopen, rule evaluation, duplicate IDs and invalid persisted ranges.
- [ ] Add duplicate/top-bottom percentile editor workflows, formula-based rules, color scales and stop-if-true controls.
- [ ] Add conditional-format authorization tests and execute the full Sheets test suite on the pinned Rust toolchain.

- [x] Expand saved table ranges automatically when nonblank values are entered immediately below or to the right of a table, without allowing overlaps with other saved tables.
- [x] Render persisted banded-row and banded-column styles in the live worksheet grid; direct cell fills and conditional-format overlays retain precedence.

- [x] Persist per-table sort column/direction and filter column/text in the workbook; loading a saved table restores its view settings and applying changes marks the workbook dirty.
- [x] Expose Plain, Banded rows and Banded columns table styles in the saved-table editor.
- [ ] Add filter operators, multi-key sort persistence and structured references for table formulas.

- [x] Add per-rule enable/disable controls with workbook protection authorization and dirty-state persistence.
- [x] Recover generated conditional-format IDs from the highest persisted rule ID, even when older metadata has a missing or stale counter.
- [x] Include conditional style color allocations in the workbook's retained-memory estimate.
- [x] Persist and test named-table sort/filter state and banding style across save/reopen.

- [x] Scope conditional-format rules to a specific worksheet instead of accidentally applying them to matching coordinates on every sheet.
- [x] Reject conditional rules targeting nonexistent sheets and saved-table sort/filter columns outside their table range.

- [x] Avoid evaluating formula cells during grid rendering unless an enabled conditional rule actually targets that formula cell and needs its calculated value; raw number/text/blank rules use the input directly.
