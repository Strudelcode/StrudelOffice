# StrudelOffice — central documentation

Last updated: 2026-12-28

StrudelOffice is an office suite with three programs: **StrudelText (Writer)**,
**StrudelSheets (Calc)** and **StrudelSlides (Slides)**. All logic and all UI
code are written in Rust and compiled to WebAssembly. There is no JavaScript
framework and no server component.

## Architecture

```
crates/strudel-core/   pure Rust, no browser, native tests
  writer.rs            document model, formatting, TOC, footnotes, comments, revisions, pagination
  calc.rs              workbook model, formula parser, engine, functions, number formats, pivot, validation
  slides.rs            presentation, slides, objects, themes, master, transitions, animations
  docx.rs / xlsx.rs / pptx.rs   import and export of Office Open XML
  ods.rs, ods_names.rs  ODS import/export and OpenFormula conversion for Calc
  csv.rs               CSV/TSV import and CSV export for Calc
  ooxml.rs             ZIP reader/writer (miniz_oxide), XML tree/writer (quick-xml), base64
  roundtrip.rs         import -> export -> import comparison
  i18n.rs, i18n_data.rs  localization catalog (DE keys, EN/RU values)
  spell.rs, collab.rs, safety.rs  spell dictionaries, collaboration, input validation
crates/strudel-web/    UI in Rust (wasm-bindgen + web-sys), DOM built in Rust
  lib.rs               app shell, start page, title bar, file I/O, autosave, help
  writer_ui.rs         Writer UI
  calc_ui.rs           Calc UI (virtual grid)
  slides_ui.rs         Slides UI and presentation mode
  print_ui.rs          print preview and print for all three programs
  i18n.rs, dom.rs, icons.rs, collab.rs
web/                   built app: index.html, styles.css, assets/, pkg/
worker/index.js        static file worker
scripts/build.sh       Rust -> wasm -> web/pkg
```

Dependencies: `serde`, `serde_json`, `miniz_oxide`, `quick-xml` (core);
`wasm-bindgen`, `js-sys`, `web-sys`, `console_error_panic_hook` (web). There is
no network dependency and no telemetry.

## Shared features

| Feature | State |
|---|---|
| Unified file open/save (content detection, `.strudel.json`, `.docx`, `.xlsx`, `.pptx`, Calc `.ods`, `.csv`/`.tsv`) | Implemented |
| Autosave drafts in `localStorage` per program, restored on next start | Implemented |
| Language DE / EN / RU, saved in `localStorage` with cookie fallback | Implemented |
| Top-bar language picker and first-launch chooser | Implemented |
| Undo/redo, search and replace, print preview, print/PDF (browser print) | Implemented in all three programs |
| Title bar with quick access (save, undo, redo, print), narrow-window ribbon folding | Implemented |
| Collaboration (`collab.rs` in core and web) | Present; browser tests exist |
| Recent documents list, named settings dialog, light/dark theme switch | Not implemented (see roadmap) |
| Update mechanism | Not applicable: static app, reload gets the current build |

Note: the Settings dialog was removed on purpose because the language is
chosen in the top bar (explicit user request, commit `e9be1c4`). Do not
describe a Settings language picker in UI text.

## Build, run, test

```sh
./scripts/build.sh                                  # rebuild web/pkg
python3 -m http.server 3000 --directory web         # local preview
cargo test -p strudel-core                          # core tests (233, including tests/ods.rs)
scripts/test-browser.sh                             # browser regression tests (12 files)
```

## Localization

- German message text is the key. English and Russian are in
  `crates/strudel-core/src/i18n_data.rs` (exact table and template table,
  sorted by key; test `catalogs_are_sorted_and_placeholders_match`).
- The web UI renders German templates and localizes the DOM in place. User
  content (document text, cell values, slide objects) is skipped.
- Current languages: DE, EN, RU. Italian is not implemented (see roadmap).

## Security

- Office archives: max 64 MB unpacked per entry, 128 MB total, 4096 entries;
  encrypted files are rejected with a message.
- Workbook limits in `calc.rs` (`sanitize_loaded`): sheets, cells, merges,
  charts, shapes, row heights, conditional formatting, data validation rules
  (new limits), formula size/token limits, range cell limits.
- Pivot evaluation limits (new): source range and result size.
- ODS import/export uses `ooxml::Zip` (same archive limits) and the workbook
  limits in `calc.rs`; repeated rows/cells are clamped, unsupported ODS
  content is named in the import note.
- Colors must be strict hex, images must be embedded raster data URLs
  (`safety.rs`).

## Documentation index

- [ANALYSE.md](ANALYSE.md) — assessment of the existing foundation
- [ROADMAP.md](ROADMAP.md) — prioritized implementation roadmap
- [STRUDELTEXT.md](STRUDELTEXT.md) — Writer documentation
- [STRUDELSHEETS.md](STRUDELSHEETS.md) — Calc documentation
- [STRUDELSLIDES.md](STRUDELSLIDES.md) — Slides documentation
- [CHECKPOINT.md](CHECKPOINT.md) — current project checkpoint
- `LEISTUNG.md`, `OPTIK.md` — earlier performance and visual comparison reports (German)
