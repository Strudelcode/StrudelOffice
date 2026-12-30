# Project checkpoint

Date: 2026-12-28
Branch: `feature/multilingual-ui-p4-p10`
Base commit: `c1995a5` (CSV import and export for Calc)

## Finished in this round

1. **P1: documentation sync**
   - `README.md`: Calc feature row, shared save/open line, save/open tables
     and section headings (`.ods`), export table (Calc `.ods` row), import
     table (Calc `.ods` row), error table (old format, wrong type, foreign
     file, `.odt`/`.odp` message), Calc limits (ODS limits, ODT/ODP open),
     project structure (`ods.rs`, `ods_names.rs`) and test list (233 tests,
     `tests/ods.rs`, `test_ods.py`). Performance numbers were **not**
     changed; the WebAssembly row marks them as an earlier measurement with
     a new run pending.
   - `docs/OPTIK.md`: evaluation note rounds K–N/O/P, statuses updated to
     the code (spell check, table/image tabs, track changes/comments,
     layout, validation, rows/columns, pivot, etc.), "Was noch fehlt"
     (Stand 28.12.2026) and "Offen gesagt" rewritten.
   - Related docs synced: `docs/ROADMAP.md` (P1 done, P2 item 1 done,
     item 2 ODS done/ODT+ODP open), `docs/STRUDELSHEETS.md`,
     `docs/STRUDELOFFICE.md`, `docs/STRUDELTEXT.md` (stale DOCX limits
     corrected), `docs/ANALYSE.md`.
2. **ODS import and export for Calc** (roadmap P2 item 2, first part):
   - New core module `crates/strudel-core/src/ods.rs` (registered in
     `lib.rs`, `MIME_ODS` exported) and generated
     `crates/strudel-core/src/ods_names.rs` (341 localized aliases mapped
     to English OpenFormula function names).
   - Export: ODF 1.2 package (`mimetype` first, `META-INF/manifest.xml`,
     `content.xml`, `styles.xml`, `meta.xml`, `settings.xml`), all sheets
     incl. hidden, values, formulas as OpenFormula (`of:=`, `[.A1]`,
     `[.$A$1]`, `[.A1:.B2]`, `[$Sheet.A1]`, `[$'Mein Blatt'.$A$1:.B2]`,
     `;` separators, `TRUE()`/`FALSE()`, error codes), number/date/time/
     date-time formats (styles N1–N7), borders/fills/fonts/alignment/wrap,
     column widths and row heights, merged cells with covered cells, active
     sheet, title; charts, shapes, conditional formatting, validation,
     pivot links (values only), print area, images, comments and autofilter
     are not exported and are named by `ods::export_notes`; cuts at 50,000
     rows / 256 columns are reported.
   - Import: values, formulas (`of:`/`oooc:` back to internal notation,
     error codes mapped to `#BEZUG!`/`#WERT!`/`#ZAHL!`/`#NV!`, `TRUE()`/
     `FALSE()` to `WAHR`/`FALSCH`, whole-column/row ranges expanded with
     the workbook limits), number/date/time formats from `data-style-name`,
     cell styles with `parent-style-name` inheritance, fonts, column widths,
     row heights, merges, repeated rows/cells clamped, hidden sheets, active
     sheet, title from `meta.xml`; unsupported content (charts/drawings,
     conditional formatting, validation, pivot tables, comments, print area)
     is named in the import note; `.odt`/`.odp` are rejected with clear
     messages; `import_office` routes ODF packages (`content.xml` plus
     mimetype/manifest) to `ods::import_ods`.
   - `calc.rs`: `Tok`, `tokenize`, `date_parts`, `time_parts` are
     `pub(crate)` for the ODS formula converter.
   - Web UI: Calc Save As offers `OpenDocument-Tabelle (.ods)` (option list
     `xlsx`, `ods`, `csv`, `json`), downloads `.ods` with ODS MIME type and
     shows export notes in the toast; Ctrl+O/open picker accept `.ods`;
     open dialog/error texts list `.ods`; EN/RU catalogs updated (sorted).
3. **Tests**:
   - `crates/strudel-core/tests/ods.rs`: 6 integration tests (roundtrip of
     values/formulas/formats/styles/merges/widths/heights/hidden/active
     sheets; OpenFormula conversion incl. errors and whole-column/row
     ranges; foreign hand-built ODS with parent styles, fonts, maps,
     repeats, covered cells, hidden sheet and feature notes; `alltag-calc`
     XLSX → ODS roundtrip with export notes; huge repeats clamped; bad and
     foreign files plus `import_office` routing).
   - `tests/browser/test_ods.py`: 37 checks (DE foreign ODS import, save-as
     ODS package/formulas/date/merge/no validation, roundtrip, EN labels/
     open dialog/bad ODS error, no page errors).
   - `tests/browser/test_csv.py`: save-as option list updated to
     `["xlsx", "ods", "csv", "json"]`.

## Verification

- `cargo test -p strudel-core` — PASS (exit 0): 227 unit tests + 6 ODS
  integration tests + doc-tests 0 = 233; catalog sort test passes.
- `./scripts/build.sh` — PASS (exit 0); `web/pkg/strudel_web_bg.wasm` =
  3,771,940 bytes (was 3,657,613), `strudel_web.js` = 55,489 bytes,
  `build-info.js` updated (wasmBytes 3771940, jsBytes 55489, cssBytes
  112665).
- Preview on `http://127.0.0.1:3000/` serves the new `build-info.js`.
- Browser tests against the local preview:
  - `test_ods.py`: 37 passed, 0 failed (exit 0)
  - `test_csv.py`: 29 passed, 0 failed (exit 0)
  - `test_print_import_export.py`: 379 passed, 0 failed, 0 errors (exit 0)
- Not run this round: `test_security.py`, `test_calc_functions.py`,
  `test_regressions.py`, `test_i18n.py`, `test_i18n_v2.py`,
  `test_language_storage.py`, `test_collab.py`, `test_sheet_names.py`,
  `test_user_data.py`.
- Not verified: opening exports in Microsoft Office, LibreOffice or Google
  Docs (unavailable here); no new performance measurements.

## Remaining tasks and exact next steps

1. Commit the changed files (not `target/`) and push; check PR #5.
2. P2 next: ODT for Writer and ODP for Slides (same OpenDocument ZIP +
   `content.xml`/`styles.xml` pattern as `ods.rs`), then document limits.
3. P0 follow-up: hostile-archive fuzz pass for DOCX/XLSX/ODS/PPTX import;
   add caps for remaining unbounded collections if found.
4. P6: recent documents list and light/dark theme (without a language
   picker).
5. P7: product decision on Italian.
6. P1 follow-up: new performance measurement run, then replace the
   outdated numbers in `README.md` / `docs/LEISTUNG.md`.

## Known issues

- Performance numbers in `README.md` are from an earlier measurement run;
  a new run is pending (numbers unchanged by P1).
- ODT and ODP are not supported (clear error); ODS export omits charts,
  shapes, conditional formatting, validation, pivot links, print area,
  images, comments and autofilter (noted on save); ODS import notes
  unsupported content.
- CSV: one sheet only, no formatting/column widths/merged cells; export
  writes values, not formulas; English dates (`MM/DD/YYYY`) are exported as
  displayed text and are not recognized as dates on import (German
  `TT.MM.JJJJ` and ISO dates are).
- Writer pagination is estimated, not a real layout engine.
- Autofilter is display-only; no sheet images; no slide grouping/tables.
- No dark theme; no recent-files list; no Settings dialog by design.
- Italian is not implemented; UI languages are DE/EN/RU.
- Windows/Linux/macOS native builds do not exist (browser app).
- `target/` is tracked in this clone and shows as dirty after builds; never
  stage it.
