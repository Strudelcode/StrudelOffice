# StrudelOffice — project assessment

Date: 2026-12-28. Basis: source inspection of `crates/strudel-core` and
`crates/strudel-web`, build scripts, browser test suite, and earlier reports
(`README.md`, `docs/OPTIK.md`, `docs/LEISTUNG.md`, git history).

## 1. What already exists

The project is a working three-program office suite, not a prototype:

- About 55,000 lines of Rust (core ~30,400; web UI ~24,900), plus CSS and HTML.
- `strudel-core` is pure Rust and natively testable: 233 tests pass (227 unit tests plus 6 ODS integration tests).
- `strudel-web` builds the whole DOM in Rust with `wasm-bindgen`/`web-sys`.
  No JavaScript framework, no backend, no account, no network calls.
- Office Open XML import **and** export for Writer (`.docx`), Calc (`.xlsx`)
  and Slides (`.pptx`), ODS import/export for Calc, plus the internal
  `.strudel.json` format. Round-trip tests compare import -> export -> import
  for all files in `testdata/`; ODS has its own round-trip tests.
- 12 Playwright browser test files cover UI flows, i18n, security, user data,
  print/import/export, Calc CSV/ODS, collaboration and regressions.
- Three UI languages (DE, EN, RU) with a catalog of 1,649 keys per language.

## 2. Per-application status

### StrudelText (Writer)

Implemented: multiple formatting controls (font, size, bold/italic/underline/
strikethrough, colors, highlight, alignment, spacing, indent, bullets/numbers,
style gallery), pages with estimated automatic page breaks, page setup
(A4/A5/Letter, margins, orientation), headers/footers, page numbers, page
breaks, TOC, tables with a context tab, images with crop/position/wrap and a
context tab, text boxes, simple shapes, two columns, footnotes, comments,
track changes, spell checking with DE/EN dictionaries, find/replace, mail
merge ("Sendungen"), format painter, drawing tab, help tab, zoom, narrow
window fit, print/PDF, DOCX import/export.

Partial / missing:
- Page layout is estimated from paragraph heights (no real line/page
  composition), table text is not part of pagination.
- ODT (OpenDocument Text) is not supported.
- PDF export is only the browser print dialog.
- Some DOCX features are imported as plain text or noted as not imported
  (complex shapes, embedded fonts, TOC fields, endnotes).

### StrudelSheets (Calc)

Implemented: 50,000 x 256 sparse grid with virtual scrolling, multi-sheet
workbook (add, rename, duplicate, delete, hide, reorder via navigation),
cell/range editing and selection, clipboard, fill handle, row/column resize,
insert/delete rows and columns, number formats (currency, percent, decimals,
date, datetime, time), fonts/colors/borders/alignment/wrap, conditional
formatting (cell value, text, color scale, formula, data bar, icon set),
data validation (list, whole, decimal, text length, date, custom), sorting,
autofilter, find/replace over all sheets, format painter, charts (bar, line,
pie; editable, XLSX round-trip), shapes, text to columns, pivot tables with
refresh, print preview, XLSX and ODS import/export, autosave.

Formula engine: recursive-descent parser with limits, dependency-safe
evaluation with cache and cycle detection (`#ZKREIS!`), localized error codes,
and over 175 functions with German, English and Russian names.

Partial / missing:
- ODS import/export is implemented (`ods.rs`: ODF 1.2 package, OpenFormula
  formulas, number formats, styles, widths/heights, merges, hidden/active
  sheet, limits and notes). ODS export leaves out charts, shapes, conditional
  formatting, validation, pivot links, print area, images, comments and
  autofilter; import notes unsupported content. CSV/TSV import and CSV export
  are implemented (`csv.rs`, one sheet, values only; see STRUDELSHEETS.md).
  ODT and ODP are not supported.
- Images inside sheets are not supported.
- Autofilter is display-only (not saved or exported).
- "Remove duplicates" is not implemented.
- Charts: only bar/line/pie; no chart editing beyond type/source/title/axes.

### StrudelSlides (Slides)

Implemented: presentations with multiple slides, 6 layouts, themes (6 designs),
slide master, duplicate/delete/reorder/navigation, text boxes, images,
shapes (rect, rounded, ellipse, triangle, arrow, line), alignment, z-order,
slide background, notes, notes pane, transitions (7), per-object animations
with triggers (click/with/after) and preview, presenter/slideshow mode in
fullscreen (keyboard, notes with N), find/replace across slides, zoom,
collapsible sidebar (overlay under 820 px), print modes slides/handout/notes,
PPTX import/export, autosave.

Partial / missing:
- ODP (OpenDocument Presentation) is not supported.
- No object grouping.
- No tables or charts inside slides.
- PPTX export/import covers all seven transitions and object animations with
  trigger, duration and delay; other transitions/effects are reported on
  import.

## 3. Gaps against the new brief

| Requirement | State |
|---|---|
| Rust logic, no Electron, no cloud, no AI, offline static app | Met (Rust + WASM in browser) |
| Native desktop app for Windows/Linux/macOS | Not met; suite is a browser app. A native shell would be a new architecture, not a small change. |
| Light and dark themes | Light theme only |
| Orange Strudel accent | Only Slides uses warm orange; Writer is blue, Calc green, Home blue (Office-like tabs). Brand identity is the logo. |
| Customizable workspaces | Not implemented |
| Settings (theme, recent files, recovery) | No settings dialog (removed with the language picker on purpose); drafts restore automatically |
| Interface languages EN, DE, IT | DE, EN, RU implemented. IT is missing; RU must not be dropped without a product decision. |
| StrudelText: ODT, true layout, endnotes | Missing / partial |
| StrudelSheets: ODS, CSV | ODS and CSV import/export done; ODS export omits charts/shapes/conditional formatting/validation/pivot links/print area (noted) |
| StrudelSlides: ODP, grouping, slide tables/charts | Missing |
| Per-app docs (README, architecture, changelog, TODO, analysis, known issues, tests) | Added in this round under `docs/` |
| Documentation matches code | Updated in P1 (README feature/limits tables, docs/OPTIK.md statuses, app docs); performance numbers remain from an earlier run (new measurement pending) |

## 4. Defects and risks found in this round

Fixed now (both were open security findings from an earlier review):

1. **Calc data-validation DoS.** `sanitize_loaded` did not limit
   `Sheet.validations`: a crafted `.xlsx` or JSON could add unlimited rules
   with unbounded formula/prompt strings and huge ranges. The list dropdown
   (`dv_list_values`) walked up to 50,000 x 256 = 12.8 million cells. Fix:
   limits in `calc.rs` (`MAX_VALIDATIONS_PER_SHEET = 256`,
   `MAX_VALIDATION_FORMULA_BYTES = 4096`, `MAX_VALIDATION_TEXT_BYTES = 256`,
   `MAX_DV_LIST_SCAN_CELLS = 10_000`), range clamping, kind/operator/
   error-style normalization, truncation, and an import cap in `xlsx.rs`
   with notes.
2. **Calc pivot DoS.** `pivot_compute` accepted a full-sheet range for manual
   refresh (`refresh_generated`, pivot dialog, refresh button) and built an
   unbounded result grid with O(n^2) label lookup. Fix: hard limits
   (`PIVOT_MAX_ROWS = 20_000`, `PIVOT_MAX_RANGE_CELLS = 200_000`,
   `PIVOT_MAX_ROW_LABELS = 5_000`, `PIVOT_MAX_COL_LABELS = 256`,
   `PIVOT_MAX_OUTPUT_CELLS = 50_000`) checked inside `pivot_compute`, label
   lookup via hash maps, and the result sheet is kept within the 50,000-cell
   reload budget.

Tests added for both fixes. Error and note texts were added to the EN and RU
catalogs.

## 5. Technical debt

- `README.md` and `docs/OPTIK.md` were synced in P1 (2026-12-28); performance
  numbers in `README.md`/`docs/LEISTUNG.md` are from an earlier measurement
  run and need a fresh run. In-app help should be checked for stale format
  lists when ODT/ODP are added.
- Very large UI modules: `calc_ui.rs` (~7,600 lines), `writer_ui.rs`
  (~7,400 lines), `slides_ui.rs` (~3,800 lines). Logic is separated in core,
  but UI changes are harder to review.
- Localization is applied by walking the DOM after rendering German
  templates. New English/Russian strings are easy to miss; the i18n browser
  tests and the catalog test are the safeguard.
- The wasm build is committed (`web/pkg/`), and `target/` is tracked in this
  checkout; only `web/pkg/` belongs in commits.
- PDF is browser print only; there is no PDF writer in Rust.
- No service worker; the app works offline only while the tab stays loaded.

## 6. Requirement conflicts and decisions

1. **Native vs browser.** The brief asks for a Rust-only native application
   and no web foundation. The existing suite is Rust logic + Rust UI compiled
   to WebAssembly with plain DOM, no JavaScript framework or Electron. A
   native rewrite (e.g. egui/winit shell) would discard 55k working lines and
   all browser tests. Decision: keep the current architecture and record this
   as an open product decision; do not start a rewrite without approval.
2. **Languages.** The brief names EN/DE/IT; the project currently ships
   DE/EN/RU, built in earlier rounds by request. Decision: keep RU. Adding IT
   as a fourth language is a separate milestone (~1,650 strings).
3. **Settings dialog.** The previous request removed the Settings dialog and
   moved language selection to the top bar. Decision: do not re-add a
   Settings dialog with a language picker. A future theme/settings dialog
   must not duplicate the language picker.
4. **No AI, no cloud, no accounts** — already true; keep it that way.

## 7. Verification in this round

- `cargo test -p strudel-core` (233 tests; see `CHECKPOINT.md` for the final
  result).
- `./scripts/build.sh`.
- Selected browser suites; exact results are in `CHECKPOINT.md`.
- Not verified: opening exports in Microsoft Office, LibreOffice or Google
  Docs (unavailable here); real screen-reader testing; performance
  measurements were not repeated.
