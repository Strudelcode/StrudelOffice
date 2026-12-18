## 2026-12-18 — Suite-wide shared autosave and crash recovery integration
- Connected all three applications to the shared bounded recovery store; Sheets and Slides also use the shared autosave scheduler, while Text keeps its event-driven edit-burst recovery cadence.
- StrudelSheets and StrudelSlides automatically load their latest valid unsaved recovery snapshot at startup and preserve dirty state. StrudelText presents a recovery prompt and loads the snapshot only after the user confirms; it also retains read compatibility with existing `recovery.stext` files while writing new checksummed, bounded snapshots.
- When a document already has a path, autosave checkpoints the document first and then uses the app's atomic native save; successful manual saves, opens and new-document transitions clear the app's stale recovery snapshots and reset the scheduler.
- Autosave cadence follows the persisted per-app interval and enabled setting. Checkpoint payloads are fingerprinted to avoid rewriting identical unsaved recovery snapshots.
- Hardened the shared recovery store to skip corrupt/checksum-invalid newest generations and fall back to an older valid snapshot; failed temporary writes are cleaned up and the recovery directory is synced after commit.
- Corrected the autosave scheduler policy so the user-configured 15-second to 60-minute minimum save interval does not exceed its debounce/max-delay limits or cause app startup panics.
- Added focused recovery round-trip and corrupt-newest fallback tests. Tests remain authored but unexecuted because no Rust toolchain is available here.

## 2026-12-18 — Editor primitive cleanup and integration
- Replaced large mechanically generated test-fixture tables in Text and Sheets with compact boundary/invariant tests; the Sheets tests exercise the complete supported column range in a loop.
- Integrated the shared checked A1 parser and formatter into StrudelSheets' name box so cell navigation and address formatting use one implementation.
- Removed the redundant Slides geometry-constraints module; the existing vector geometry engine already owns bounds validation and geometry operations.
- Removed the redundant Text typography helper module: the existing TextBuffer and editor navigation APIs already enforce UTF-8 character boundaries.
- Tests remain authored but unexecuted; no build or test success is claimed.


## 2026-12-18 — Shared document lifecycle and file safety
- Added a shared file-kind detector that uses bounded content sniffing, prioritizes recognized signatures over extensions and flags misleading native-file extensions.
- Added a reusable document-session state machine for open/save/save-as operations, revision tracking, stale async-operation rejection, external-change conflicts and explicit close decisions.
- Added a bounded recovery snapshot store with versioned envelopes, CRC-32 integrity validation, per-document recovery, byte/count retention and typed failure reporting.
- Added focused Rust unit tests for detection, lifecycle transitions, conflict resolution, save failure, snapshot integrity and retention.
- These are shared Rust foundations; app-level wiring, native serialization integration and execution of the test suite remain open.

## 2026-12-17
- Added StrudelText's bounded offline writing-quality diagnostics with UTF-8 anchored findings.
- Added StrudelSheets lookup primitives (XLOOKUP/VLOOKUP/HLOOKUP/INDEX, approximate and binary search, bounded wildcard matching); formula parser integration remains open.
- Added StrudelSlides WCAG contrast and accessibility audit primitives; live editor integration remains open.

## 2026-12-16
- Added a per-cell validation editor to StrudelSheets and enforce its active session rules for direct edits and TSV paste.
## 2026-12-16
- Added a paginated, read-only table view with filtering and sorting to StrudelSheets.
- Added interactive worksheet auditing with issue severity, recommendations and cell navigation.
## 2026-12-16
- Integrated the StrudelSheets data-tools module into the desktop UI, including search result navigation and bounded undoable batch mutations.
## 2026-12-16
- Added StrudelSheets chart, table-view and validation foundations with bounded input models and regression tests.

## 2026-12-15
- Added StrudelSlides 8 px snap-to-grid action for selected objects.
- Extended the StrudelText piece-table engine with UTF-8-safe character navigation and line-range primitives.

## 2026-12-15
- Integrated the StrudelSlides spatial index into the live canvas render and hit-test candidate loop, with rebuilds on edits, slide changes, open and reset.
- Added a slide-identity fallback so same-sized decks cannot accidentally reuse another slide's index.

## 2026-12-15
- Added range-based, byte-bounded undo/redo history to the StrudelText piece-table engine, including typing coalescing and redo-branch invalidation.
- History tests are authored but not executed; the current UI snapshot history remains until integration is complete.

## 2026-12-15
- StrudelSheets now supports numeric comparison operators, logical functions, conditional IF and additional rounding/aggregation functions.
- Regression tests cover boolean composition, negative rounding and invalid formula inputs; execution is pending.

## 2026-12-15
- Added a bounded piece-table text storage engine foundation for StrudelText with UTF-8-safe editing ranges and explicit compaction.
- Added a uniform-grid spatial-index foundation for StrudelSlides with stable paint-order query results and bounded fallbacks.
- Regression tests are authored but not executed; live-editor integration and profiling remain open.

## 2026-12-15 — Local application test readiness
- Added a repository-pinned stable Rust toolchain profile with rustfmt and Clippy components.
- Added PowerShell launch/build and full local validation scripts, plus POSIX shell equivalents.
- Added platform prerequisites and practical smoke-test scenarios for all three apps in `docs/LOCAL_TESTING.md`; linked the guide from the README and German handbook.
- Scripts run Cargo locally and do not invoke GitHub Actions. No build or test has been executed in this environment.

## 2026-12-15 — StrudelSheets worksheet integrity
- Fixed a model-level gap where replacing a worksheet could introduce a case-insensitive duplicate name. Rejected replacements are atomic; regression coverage added but not executed.

## 2026-12-15 — Atomic presentation growth limits
- StrudelSlides now rejects slide insertion/duplication before mutation when the projected 4 MiB per-slide or 16 MiB presentation-wide text/metadata budget would be exceeded.
- Slide duplication includes the copied title suffix in accounting and does not consume an ID when rejected. Regression tests were added but not executed.

## 2026-12-15 — Presentation aggregate memory hardening
- StrudelSlides now enforces per-slide and presentation-wide aggregate text/metadata budgets, not only individual field limits. The limits include speaker notes, titles, shape strings and image source/alt metadata.
- Interactive object creation and inspector editing reject or revert over-budget changes; UTF-8 byte truncation preserves valid character boundaries.
- Regression tests were added but remain unexecuted because Rust/Cargo is unavailable. No GitHub Actions workflow was started.

## 2026-12-15 — More spreadsheet capabilities and shared cache safety
- StrudelSheets gained trigonometric, angle conversion, hyperbolic, factorial, number-theory, combination and permutation formulas; formula identifiers now support standard digit-bearing names such as LOG10 while preserving A1 references.
- Corrected SIGN(0), added negative rounding tests, and reduced risk of stale LRU ordering when the shared cache clock reaches its integer limit.
- Regression tests added; no local Rust toolchain is available, so they have not been executed.

## 2026-12-15 — Additional model and calculation work
- StrudelSheets gained additional bounded math/rounding/statistics functions and lower-allocation MEDIAN evaluation.
- StrudelSlides now validates persisted slide-ID allocation state and rejects ID overflow instead of risking duplicate IDs.
- Regression tests were added for new formula behavior and presentation identifier boundaries; no tests/build have been run in this environment.

## 2026-12-15 — Bounded streaming saves
- Shared file service now writes through a byte-counting writer into a sibling temporary file and aborts as soon as the declared output budget would be exceeded. Existing destination and rotating backups remain untouched on serialization/size failure.
- StrudelText, StrudelSheets and StrudelSlides now serialize JSON directly to the bounded temporary file instead of first allocating a second full-size `Vec<u8>`; workbook (64 MiB), presentation (50 MiB) and document (25 MiB) output limits are enforced during serialization.
- Added shared regression coverage for streaming success, size rejection, temporary-file cleanup, and preserving the previous destination/backup state. Tests remain unexecuted because Rust/Cargo is unavailable; no Actions workflow was triggered.

## 2026-12-15 — Batched editing, memory reservations and bounded presentation input
- Shared `office-ui`: added a thread-safe byte reservation budget with RAII release, resize support, peak accounting, rejected-reservation counts and concurrency tests. This is a reservation primitive, not process-RSS telemetry and is not yet wired into every cache/import path.
- StrudelSheets: added `Worksheet::set_many`, which validates the entire batch before mutation, deduplicates coordinates deterministically, rewires changed formula dependencies, and invalidates the combined transitive dependant set once. TSV paste now uses that path, records history in one batch, and rejects clipboard payloads above 4 MiB before parsing.
- StrudelSlides: added 50 MiB serialized-input, 1,000-slide, 10,000-object-per-slide and bounded text/metadata limits. Fully off-canvas objects are skipped before hit testing and painting; spatial indexing and structural delta history remain open.
- StrudelText: direct decode now enforces the 25 MiB input cap. HTML export streams escaped title/body chunks into an atomic temporary file instead of creating multiple whole-document copies.
- Added regression tests for batch validation/invalidation, presentation resource limits and concurrent memory reservations. Tests remain unexecuted because this environment has no Rust/Cargo toolchain.

## 2026-12-15 — Atomic text export\n- StrudelText TXT export now validates the document and uses the shared atomic file service, so an interrupted export cannot leave a partially written destination. Added replacement regression coverage.\n\n## 2026-12-15 — Incremental calculation and compact slide history
- StrudelSheets: added bounded formula dependency tracking for direct and range references; cell edits now invalidate only cached formulas in the transitive dependency chain. Unrelated cached results remain available. Formula edits rewire graph edges; sort, clear, clone and decode rebuild disposable graph state.
- StrudelSheets: bounded graph to 250,000 edges and range expansion to 10,000 cells, with safe full-invalidation fallback. Dependency-edge counts are maintained incrementally. Formula recursion uses compact coordinates, range evaluation avoids address-string allocation, and formula depth/parser nesting are bounded.
- StrudelSlides: object inspector and slide metadata/page-size edits now use compact undo deltas rather than cloning the entire presentation or slide. Baselines are captured only on selection/slide changes, repeated edits are coalesced, and undo/redo share a 50-entry/64 MiB budget.
- Regression tests were authored for dependency invalidation, range dependencies, formula rewiring, graph rebuild/fallback, formula recursion limits and slide delta undo/redo. They remain unexecuted pending Rust/Cargo availability.

## 2026-12-15 — Mandatory performance-first architecture
- Added a suite-wide low-memory contract to the master TODO, roadmap and architecture: provisional RAM/CPU budgets, viewport virtualization, incremental work, compact undo, bounded caches/queues and lazy resource loading.
- Added app-specific performance requirements and benchmark gates for StrudelText, StrudelSheets and StrudelSlides. These are requirements, not claims that current prototypes already meet the targets.
- Corrected accidentally literal \n sequences in Markdown task lists so TODO checkboxes render as proper separate lines.

## 2026-12-15 — Spreadsheet, slide and text editing expansion
- StrudelSheets: added persistent cell styles (bold/italic/underline, text/fill colours and number formats), row heights, column widths, hidden rows/columns, bounded range clearing/sorting and numeric/text/formula-evaluated sort keys. The grid applies custom dimensions, hidden state and colours.
- StrudelSheets: expanded formulas with MEDIAN, PRODUCT, INT and MOD, alongside the existing arithmetic and aggregate functions; added regression tests for formatting, dimensions, sorting and validation.
- StrudelSlides: added Ctrl/Shift multi-selection, object duplication, precise X/Y/width/height controls, six alignment modes and horizontal/vertical distribution.
- StrudelText: added alphabetical line sorting, duplicate-line removal and line numbering while preserving a final newline; operations remain undoable.
- Rust compilation and tests have not been run in this environment; GitHub Actions remain manual-only and no workflow was triggered.

## 2026-12-11 — Further navigation and presentation controls
- Made the StrudelSheets grid render a bounded 12 × 40 window around the selected cell block; the address box can jump to distant rows/columns without rendering an unbounded worksheet.
- Ensured formula-bar/name-box edits commit on focus changes and refresh when the active worksheet changes.
- Added adjustable StrudelSlides canvas width/height controls and included metadata changes in undo history.

## 2026-12-11 — Spreadsheet and presentation editing expansion
- Expanded StrudelSheets with SUM, AVERAGE, MIN, MAX, COUNT, ABS, ROUND, SQRT and POWER functions, including bounded range references.
- Added formula bar editing, cell-address navigation, basic keyboard movement, single-cell copy, bounded TSV paste and capped cell edit history.
- Added worksheet rename/removal, recent workbook reopening and clear-history controls, and unsaved-change protection around open/CSV replacement.
- Expanded StrudelSlides with ellipse shapes, object z-order controls, editable slide title/background/speaker notes, recent presentation reopening and unsaved-change protection.
- Added regression tests for formula functions/ranges, cell-address parsing, TSV parsing, worksheet operations and speaker-note persistence. Tests remain unexecuted pending a local Rust toolchain or an explicitly requested manual Actions run.

## 2026-12-11
- Added bounded UTF-8 CSV import/export to StrudelSheets for the active worksheet.
- CSV import handles quoted fields, escaped quotes, CRLF and embedded line breaks; numeric values and supported arithmetic formulas are parsed into cells.
- CSV export writes calculated formula values, quotes text safely and uses the shared atomic file service.
- Added CSV parser/import/export regression tests; execution remains pending because the local Rust toolchain is unavailable and Actions are intentionally manual-only.

# Changelog

## 2026-12-15 — Performance implementation
- Added bounded, byte-accounted shared caches and memory-estimation primitives.
- Added byte-bounded edit history and oversized-snapshot guards across the three applications.
- Added virtualized slide navigation and compact numeric spreadsheet cell coordinates while preserving address-based workbook files.

## Unreleased
- Added a shared byte- and entry-bounded LRU cache with eviction accounting and a common document/undo/cache/decoded-asset memory snapshot for the three apps.


All notable repository-wide changes are recorded here. Application-specific changes belong in each app's changelog.

## [Unreleased]
- Established the StrudelOffice product vision and Rust-only, offline-first, no-AI rules.
- Defined StrudelText, StrudelSheets and StrudelSlides.
- Added architecture, roadmap, contributor and security documentation.
- Added independent task tracking for each application.
- Removed incorrectly reconstructed app artwork; the original supplied logo files still need to be added unchanged.
- Added detailed app-level analysis documents and began the first StrudelText editor implementation.

- Added Windows/macOS/Linux CI and native-runner portable build workflows.
- Added a German suite-wide user handbook and platform support/build guide.

- Added shared app accent themes and a low-memory performance engineering plan.
- Added persistent shared settings for language, theme, startup behavior and autosave preferences; added bounded startup diagnostics and recent-file persistence.
- Added first interactive StrudelSheets grid, versioned workbook persistence, arithmetic formula evaluation, cell references, circular-reference detection and cell-level undo/redo.
- Added first interactive StrudelSlides canvas, versioned presentation persistence, slide/object editing, movement, duplication/deletion and bounded undo/redo.
- Connected StrudelText language/theme preferences and recent-file recording to shared local settings.
- Automated tests were added for recent history, workbook formulas/serialization/persistence and presentation model/persistence; CI execution is currently not providing usable runner results.
- Added native workbook and presentation shortcuts (Ctrl/Cmd+N, O, S, Shift+S); added undo coverage for slide inspector and metadata edits.
- Hardened workbook decoding against out-of-range/duplicate normalized cell addresses and oversized formulas.


## 2026-12-15 — Foreground/background resource governance
- Added one shared Rust lifecycle gate for all three apps and the shared shell.
- Minimized, fully occluded or unfocused windows now return before document statistics, recovery scheduling, UI construction or other app update work.
- No periodic repaint is requested while backgrounded; native restore/focus input wakes the app and the already-resident document model is rendered immediately.
- Kept canonical document state and unsaved edits resident to avoid reload delays and data loss. Disposable cache eviction and pausing future worker queues remain integration points for when those systems exist.


## 2026-12-15 — Idle-loop and workbook resource hardening
- StrudelText no longer requests periodic repaints just because a document is dirty. It repaints only while history/statistics/recovery work is pending.
- Recovery writes now happen once per edit burst after the typing debounce. Unchanged dirty documents are not rewritten on a timer; failed writes use a 10-second retry backoff. Undo/redo correctly schedule a new recovery copy.
- StrudelSheets now rejects oversized workbooks before JSON decode and during bounded file reads (64 MiB). Worksheet count, populated-cell counts and row/column metadata are bounded; cell mutations and formatting enforce the limits before changing the model.
- Default formatting no longer leaves an otherwise empty cell allocated, preserving sparse storage.
- StrudelSlides now skips objects outside the current clip rectangle and avoids allocating a formatted image placeholder String on every frame.
- Regression tests were added but not executed; no GitHub Actions workflow was triggered.

- Follow-up: routed StrudelSheets single-cell edits, TSV paste, undo/redo and style-only cell creation through workbook-level resource checks, so the 500,000-cell cap applies across sheets during interactive use as well as file loading.

- Final source review also corrected literal escaped newline sequences in StrudelSheets Rust code that would otherwise prevent compilation; no build was run to verify the whole workspace.

- Further StrudelSheets hardening: text cells are limited to 1 MiB each and 16 MiB aggregate text/formula payload per workbook. Worksheet/workbook names and row/column metadata also have explicit limits, enforced on interactive changes, CSV replacement and decode.

## 2026-12-16 — Further application engines
- Added StrudelText bookmark/review/task workflow metadata, stable text anchors, edit rebasing and semantic document analysis.
- Added document outline construction, navigation helpers and reading/speaking statistics.
- Added a StrudelSheets read-only query engine with typed predicates, stable sorting, projection, pagination, grouping, aggregates and joins.
- Added sparse what-if scenario overlays, scenario comparison, sensitivity calculations and staged delimited-text import with preview/type inference.
- Added StrudelSlides quality diagnostics, rehearsal timing, layout presets, theme tokens and animation timeline tracks.
- Added shared bounded performance instrumentation, rolling metrics, scoped timers and resource/frame budget helpers.
- Regression tests are authored but have not been executed.

## 2026-12-16 — Further editor and runtime foundations
- Added StrudelText style inheritance, resolved paragraph/character styles and a validated navigation tree with offset rebasing.
- Added a StrudelSheets cooperative priority calculation queue, dirty-region coalescing and calculation budgets.
- Added shared bounded diagnostics with sequence numbers, severity/category queries and event summaries.
- Added StrudelSlides accessibility reading order, focus traversal, descriptive-text audits and slide announcements.
- Regression tests are authored but have not been executed.

## 2026-12-16 — Regression coverage and engineering matrices
- Added cross-module regression suites for StrudelText, StrudelSheets and StrudelSlides model engines.
- Added a repeatable QA scenario matrix covering the full desktop suite and platform lifecycle.
- Added explicit performance acceptance targets, file-format interoperability contracts and accessibility/localization release checks.
- All new tests remain authored but unexecuted pending a local Rust toolchain.

## 2026-12-16 — Merge, dependency and presenter foundations
- Added bounded merge-field rendering and safe text filters for StrudelText.
- Added deterministic formula dependency graph, cycle rollback and transitive invalidation for StrudelSheets.
- Added structured speaker notes and rehearsal cue timing for StrudelSlides.
- Added a shared deterministic resource governor for activity, pressure, battery and thermal conditions.
- Exported all four modules from their owning crates. Runtime integration and execution tests remain pending.

## 2026-12-16 — Deterministic stress regression matrices
- Added 1,000 deterministic test cases across merge rendering, formula dependency invalidation, presenter note parsing and critical-pressure work budgeting.
- Kept the matrix modules behind test configuration so they do not increase normal application startup or runtime memory.
- Tests are authored but not executed; no passing-build claim is made.


## 2026-12-16 — Rich-text integrity hardening
- Hardened sparse rich-text formatting against partial mutation when paragraph/style resource limits are exceeded.
- Validated serialized paragraph indexes against the document's actual paragraph count.
- Added regression coverage; tests remain authored but unexecuted.


## 2026-12-16 — Dependency graph correctness
- Fixed the dependency graph collection import and improved invalidation result construction to avoid quadratic membership checks.
- Added rollback and ordering regression coverage; tests remain authored but unexecuted.


## 2026-12-16 — Windows packaging and app documentation
- Added per-user Windows installation and clean uninstallation scripts for the three desktop applications.
- Added release ZIP packaging for individual apps or the complete suite, with SHA-256 checksums.
- Added Windows installation documentation and corrected stale application README status descriptions.
- Windows packaging is authored but not yet executed or verified on a Windows machine. Original application icon assets are still missing from the branch and have not been replaced with reconstructed artwork.

- Refined the shared desktop visual system with a consistent Strudel orange accent, neutral light/dark surfaces, quieter borders and more consistent control spacing across all three applications.


## 2026-12-16 — Product design and editor foundations
- Added a shared StrudelOffice visual system and integrated consistent product identity into the three application title bars.
- Added the StrudelText template catalog, a larger StrudelSheets formula library including financial functions, and editable StrudelSlides layout presets.
- Tests were added alongside the new engines but have not been executed. Interactive galleries and final packaging verification remain open.


## 2026-12-17 — Document structure, date/time formulas and export planning
- Added a renderer-independent StrudelText section model with page geometry, orientation, columns, headers/footers, page numbering, section splitting/removal and transactional byte-range rebasing.
- Added a bounded StrudelSheets Gregorian date/time engine with Excel 1900 serial semantics, ISO date parsing, date/time components, month arithmetic, workday/network-day and 30/360 helpers.
- Added StrudelSlides export profiles, validated page-range planning, pixel/byte budgets and per-slide content/alt-text export audits.
- New model tests are authored but not executed. The engines are registered in their applications; live ribbon integration and native serialization remain follow-up work.


## 2026-12-17 — Writing references and calendar formula integration
- Added bounded StrudelText footnote/endnote storage with stable IDs, independent numbering, section restarts and transactional anchor rebasing.
- Added an offline bibliography catalog with source validation, APA/MLA/Chicago/IEEE bibliography output, style-aware in-text citations and deterministic IEEE citation order.
- Integrated DATE, TIME, YEAR, MONTH, DAY, HOUR, MINUTE, SECOND, EDATE, EOMONTH, WORKDAY, NETWORKDAYS, DAYS and DAYS360 into the StrudelSheets formula AST, including bounded holiday ranges for working-day calculations.
- Added focused regression tests; none have been executed in this environment.

- Integrated the StrudelSlides export preflight panel into the toolbar; it previews output settings and resource estimates without claiming to write files.

- Added a structured StrudelText table model with bounded row/column operations, merged cells, formatting metadata and TSV interchange; live editor and native-format integration remain open.


## 2026-12-17 — Validation, protection, tables and masters
- Added a workbook validation registry with non-overlapping cell ranges, reject/warn/allow decisions, batch diagnostics, bounded paste checks and row/column range rebasing.
- Added workbook protection policies, access levels, editable cell ranges, locked-cell exceptions and a bounded audit log. Protection is an editing guard, not encryption.
- Added renderer-neutral StrudelText table pagination with width distribution, wrapped-cell measurement, repeated headers and row fragmentation.
- Added reusable StrudelSlides master layouts with theme tokens, placeholder assignments, inheritance resolution and cycle-safe transactional replacement.
- Reformatted newly added engines and tests for maintainability. No Rust toolchain was available to compile or run tests.


## 2026-12-18 — Workbook-backed cell validation
- Persisted per-cell validation rules in worksheet JSON with defaults for legacy workbooks.
- Added strict load-time validation for rule definitions, canonical A1 addresses and metadata limits.
- Replaced transient UI-only rules with workbook-backed definitions and enforced them in the worksheet batch-write boundary, covering direct edits and model-level paste/import/transform callers.
- Added round-trip, legacy-file and atomic-write rejection regression tests; execution remains pending a Rust toolchain.


## 2026-12-18 — Persisted workbook protection
- Persisted worksheet protection policies, grants, unlocked cells, editable ranges and bounded audit history in the native workbook model.
- Added first-owner bootstrap, strict metadata validation on load and explicit documentation that protection is an editing guard, not encryption.
- Added bounded unlocked-cell storage, memory accounting and workbook round-trip coverage for protected sheets and editable ranges.
