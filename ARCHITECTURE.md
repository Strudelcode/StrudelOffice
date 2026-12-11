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

Rendering should separate document semantics from screen coordinates. Text layout, page layout, spreadsheet grid layout and slide object layout must be independently testable. Rendering caches must be disposable and keyed by document revision plus layout inputs. Large documents should use a rope/piece-table buffer, incremental layout invalidation and viewport-based rendering; avoid cloning or traversing the full document on each keystroke. Undo history must be bounded by both operation count and memory budget. Performance targets are enforced with reproducible benchmarks, not intuition.\n\nThe current StrudelText prototype coalesces full-document undo snapshots after a typing pause, caps history at 100 snapshots and an estimated 32 MiB, and refreshes word/character/line counters after an idle interval. This is an intermediate optimization only; a rope-backed model and virtualized line/page rendering remain required before large-document performance can be considered complete.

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
