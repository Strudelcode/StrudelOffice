# StrudelOffice — implementation roadmap

Date: 2026-12-28. Status values: done, in progress, open, blocked.
The order reflects priority and risk, not only effort.

## Milestones

| # | Milestone | State |
|---|---|---|
| 1 | Architecture, foundation, shared infrastructure | Done (Rust core + Rust/WASM UI, file I/O, drafts, i18n, title bar, print) |
| 2 | StrudelText core editing | Done for text, formatting, tables, images, comments, revisions, mail merge; layout is estimated |
| 3 | StrudelSheets foundation and formula engine | Done (175+ functions, refs, ranges, recalc, errors, cache) |
| 4 | StrudelSlides foundation | Done (slides, objects, themes, master, transitions, animations, show mode) |
| 5 | File compatibility and import/export | Mostly done: DOCX/XLSX/PPTX + ODS + JSON + CSV (Calc); ODT/ODP open |
| 6 | Advanced features | Mostly done: pivot, validation, conditional formatting, charts, comments, track changes, mail merge, collaboration |
| 7 | Performance, accessibility, localization | Partly done; dark theme, Italian, a11y review open |
| 8 | Complete testing, security review, release | Security fixes applied this round; release checklist open |

## Priority backlog

### P0 — Security and robustness (this round)

- **Calc validation limits** — done: caps in `sanitize_loaded`, import cap in
  `xlsx.rs`, list scan cap, tests.
- **Calc pivot limits** — done: hard range/result limits, hash-map lookup,
  tests.
- **Next security review items (open):**
  - Fuzz `.xlsx`/`.docx`/`.pptx` import with random and mutated archives and
    record panics or hangs.
  - Check remaining unbounded collections (slides objects/animations, writer
    paragraphs/tables) against the same caps used for Calc.
  - Add a combined hostile-archive test file set under `testdata/`.

### P1 — Documentation sync (small effort, high value) — done

- `README.md` feature rows, limits and error/import/export tables updated to
  match the code (footnotes, text boxes, columns, table context tab, comments,
  track changes, mail merge, spell check, validation, pivot, charts,
  collaboration, ODS) — done 2026-12-28.
- `docs/OPTIK.md` "Was noch fehlt" statuses updated — done 2026-12-28.
- Replace outdated performance numbers only after a new measurement run —
  still open; the README marks the numbers as an earlier measurement.

### P2 — File compatibility gaps (medium to large)

1. **CSV import/export for Calc** — done: `crates/strudel-core/src/csv.rs`
   (RFC 4180 quoting, `;`/`,`/tab/`|` detection, UTF-8/UTF-16/Windows-1252,
   dates/times/formulas recognized, limits), `.csv`/`.tsv` open via file
   dialog and Calc Ctrl+O, save-as entry, 6 core tests, browser test
   `test_csv.py`, EN/RU strings. Limitation: English dates export as
   displayed text.
2. **ODS import/export for Calc** — done: `crates/strudel-core/src/ods.rs`
   and `ods_names.rs` (ODF 1.2 package, OpenFormula formulas, number
   formats, styles, column widths/row heights, merges, hidden/active sheet,
   limits and notes), 6 tests in `tests/ods.rs`, browser test `test_ods.py`,
   EN/RU strings. Limits: charts, shapes, conditional formatting, validation,
   pivot links, print area, images and comments are not exported (noted);
   import notes unsupported content. **ODT for Writer and ODP for Slides are
   still open**: OpenDocument is a ZIP with `content.xml`/`styles.xml`; reuse
   `ooxml.rs` and the `ods.rs` pattern (paragraphs, headings, lists, tables
   for ODT; slides, text, images for ODP). Document limits where mapping is
   lossy.
3. **PDF writer in Rust** (large): optional, replaces browser print when
   wanted; keep print dialog as fallback.

### P3 — Writer layout (large)

- Real line breaking and pagination using measured font metrics.
- Table rows participate in page breaks; keep-with-next for headings.
- Endnotes, TOC fields in DOCX export, footnotes in DOCX export/import.

### P4 — Calc advanced features (medium)

- Remove duplicates; persist autofilter in `.xlsx`; images in sheets.
- More chart options (stacked, axis titles already present, edit source
  range from UI is available; add chart style presets).
- 4/5-step icon sets and more icon shapes.

### P5 — Slides advanced features (medium)

- Object grouping (core model + PPTX export/import).
- Tables and charts on slides.
- PPTX export for all seven transitions and remaining animation effects.

### P6 — Shared features (medium)

- Recent documents list on the start page (localStorage metadata only, no
  file contents).
- Theme selection: light/dark via CSS variables; default light; do not add a
  language picker to any new dialog.
- Crash recovery: keep autosave drafts and add a "restore last draft"
  prompt after an unclean shutdown marker.
- Accessibility pass: focus order, ARIA labels, keyboard access to ribbon.

### P7 — Localization (large if Italian is added)

- Decide: add Italian as a fourth language or replace Russian. Recommended:
  add Italian (`it`), keep DE/EN/RU, extend `Lang`, the top-bar picker, the
  chooser, and add ~1,650 sorted catalog entries; add browser tests for IT.

### P8 — Release readiness

- Run all browser tests on the final build.
- Refresh performance and idle measurements; store results under `docs/`.
- Write release notes and check the clean-clone build.

## Rules for every change

- Keep core logic free of browser APIs and add core tests for logic.
- Add new visible strings to the EN and RU catalogs (and keep tables sorted).
- Do not touch user data; keep imported content untranslated.
- Never mark a feature complete without a test or a manual check.
- Do not commit `target/` changes.
