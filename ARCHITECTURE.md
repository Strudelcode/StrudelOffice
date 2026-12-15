# Architecture

## 1. Workspace layout

The planned Cargo workspace separates the three products from shared infrastructure:

```text
apps/
  office-hub/             # Unified launcher and recent documents
  strudel-text/            # StrudelText executable and app composition
  strudel-sheets/          # StrudelSheets executable and app composition
  strudel-slides/          # StrudelSlides executable and app composition
crates/
  office-core/             # Shared application lifecycle, commands and errors
  office-ui/               # Shared Rust UI components, theme and interactions
  office-i18n/             # en/de/it translation loading and formatting
  office-storage/          # Atomic saves, recovery, recent files and settings
  office-render/            # Shared rendering primitives and text measurement
  office-import-export/     # Shared package/container and export utilities
  office-search/            # Shared find/search primitives
  office-accessibility/     # Accessibility helpers and keyboard navigation
  text-model/               # Rich text semantic model and layout rules
  text-engine/              # Editing, pagination and document operations
  text-formats/             # DOCX/ODT/RTF/TXT/PDF adapters
  sheets-model/             # Workbook, worksheet, cell and style model
  sheets-formula/           # Formula parser, evaluator and dependency graph
  sheets-engine/            # Workbook operations, sorting, filtering and charts
  sheets-formats/           # XLSX/ODS/CSV/PDF adapters
  slides-model/             # Presentation, slide and object model
  slides-engine/            # Layout, transforms, animation and playback
  slides-formats/           # PPTX/ODP/PDF adapters
assets/
  icons/
  fonts/
  themes/
  templates/
docs/
  adr/                      # Architecture decision records
  formats/                  # Compatibility matrix and format notes
  design/                   # Design system and interaction guidelines
tests/
  fixtures/
  compatibility/
```

A crate is created when there is real code to own; do not create dozens of empty crates just to match this diagram.

## 2. Dependency direction

- App crates may depend on shared crates and their own domain crates.
- Domain/model crates must not depend on UI crates.
- Format adapters translate between external packages and internal semantic models.
- Storage persists internal models and recovery data; it does not own UI state.
- Shared crates must not depend on any of the three application crates.
- Avoid cyclic dependencies.

## 3. Application composition

Each executable composes the same shell and shared services with its own editor surface. The Hub is optional for users: all three apps can launch directly and open files independently.

The app shell owns menus, title bar, settings, theme, localization, recent documents and command routing. The editor owns document-specific interaction and state. Domain engines own editing and calculations.

## 4. Document lifecycle

```text
Open file
  -> detect format safely
  -> parse through format adapter
  -> validate and normalize
  -> build internal semantic model
  -> edit through domain commands
  -> mark document dirty
  -> save to temporary file
  -> flush and atomically replace destination
  -> update recovery and recent-file metadata
```

Import must not mutate the source file. Export should write to a new destination unless the user explicitly chooses otherwise.

## 5. UI and rendering

Initial candidate: egui/eframe for native Rust UI. Validate editor text layout, accessibility, large-document performance, native menus, IME input, clipboard, drag-and-drop, printing and multi-window behavior before committing to the stack.

Use a shared design system for spacing, typography, color tokens, icons, menus, dialogs, toolbars, tabs and status bars. The three apps may specialize their ribbon/toolbars but should share interaction rules.

Rendering should separate document semantics from screen coordinates. Text layout, page layout, spreadsheet grid layout and slide object layout must be independently testable. Rendering caches must be disposable and keyed by document revision plus layout inputs. Large documents should use a rope/piece-table buffer, incremental layout invalidation and viewport-based rendering; avoid cloning or traversing the full document on each keystroke. Undo history must be bounded by both operation count and memory budget. Performance targets are enforced with reproducible benchmarks, not intuition.

The current StrudelText prototype coalesces full-document undo snapshots after a typing pause, caps history at 100 snapshots and an estimated 32 MiB, and refreshes word/character/line counters after an idle interval. This is an intermediate optimization only; a rope-backed model and virtualized line/page rendering remain required before large-document performance can be considered complete.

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

## 6. Storage and recovery

- Store user settings in the platform-appropriate per-user application data directory.
- Store documents only where the user chooses.
- Use atomic save operations and explicit error reporting.
- Maintain recoverable snapshots for unsaved changes.
- Avoid a custom binary document format as the only supported format. If an internal cache format is introduced, it must be versioned and disposable.
- Recent-file metadata must tolerate missing, moved and inaccessible files.

## 7. Localization

Use stable keys and locale bundles. Keep translations separate from Rust view code. Add a CI check that detects missing keys and malformed bundles. English is fallback; German and Italian must be complete for every shipped workflow.

## 8. Testing layers

- Unit tests for models, formulas, layout and transformations.
- Integration tests for save/open/recovery and command workflows.
- Format tests with representative and malformed fixtures.
- Round-trip tests for supported formats.
- UI interaction tests for critical flows.
- Offline tests that run with networking unavailable.
- Performance benchmarks for large text documents, workbooks and presentations.

## 9. Architecture decisions

Record major decisions under `docs/adr/` with context, decision, alternatives, consequences and date. The UI framework and file-format libraries must be validated for licensing, maintenance and real feature coverage before adoption.


## 10. Foreground and background resource policy

All three desktop applications use the same foreground lifecycle policy through the shared Rust UI crate.

- Treat a window as backgrounded when its native viewport is invisible (minimized or fully occluded) or has lost focus.
- At the first background frame, stop application update work immediately. Do not build UI trees, prepare render data, run deferred document statistics, schedule autosave/recovery timers, prefetch resources, or start optional background jobs while backgrounded.
- Do not request periodic repaint timers while backgrounded. The native window/input event that restores focus or visibility wakes the application; the next foreground frame renders from the retained document model.
- Keep the canonical document/workbook/presentation model and essential unsaved state resident. Do not unload or serialize/reload the active document merely because the window is minimized; that would create restore latency and risk data loss.
- Release only disposable caches and cancellable work when those systems are introduced. Such caches must be reconstructible and bounded; background suspension must never discard user data, undo state, or unsaved edits.
- Resume synchronously on the first foreground frame. Rebuild only invalidated/visible UI and render resources, not the whole document. No artificial resume delay or loading screen is permitted for an already-open document.
- Background workers must observe a shared cancellation/pause signal and use bounded queues. Work that is required for data integrity (for example, an already-started atomic save) must finish safely; optional work must pause.
- Tests must cover minimize, full occlusion, focus loss, restore, repeated transitions, dirty documents, and the absence of recurring background repaint requests.
