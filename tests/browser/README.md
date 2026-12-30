# Browser regression tests

These tests start headless Chrome/Chromium and check the built app in `web/`.

## Requirements

- Python 3 with Playwright installed:

  ```sh
  python3 -m pip install playwright
  ```

- Google Chrome or Chromium. The tests use `CHROME` if set, then common
  Chrome/Chromium paths, then Playwright's own Chromium if installed.

## Run

From the repository root:

```sh
scripts/test-browser.sh
```

The runner serves `web/` on a free local port, runs every `test_*.py` file,
and exits non-zero if any file fails. To run single files:

```sh
scripts/test-browser.sh test_print_import_export.py
```

To test an already running server instead, set `STRUDEL_URL`:

```sh
STRUDEL_URL=http://127.0.0.1:3000/ python3 tests/browser/run_all.py
```

A single file can also run directly when the app is served at port 3000.

Each test file has a 900-second timeout. Set `BROWSER_TEST_TIMEOUT` to change it.

## Files

- `test_i18n.py`: base DE/EN/RU UI, welcome and sample checks.
- `test_i18n_v2.py`: language switch, samples, user data and page checks.
- `test_language_storage.py`: language saving (localStorage with cookie
  fallback), reload persistence, top-bar-only language switching and chooser
  texts in DE/EN/RU.
- `test_regressions.py`: Writer/Calc/Slides regression checks.
- `test_security.py`: stored XSS and injection checks.
- `test_user_data.py`: sheet names, merge names and recipient storage checks.
- `test_sheet_names.py`: user sheet named like a sample sheet stays unchanged.
- `test_calc_functions.py`: Calc functions in DE/EN/RU and the function reference list.
- `test_print_import_export.py`: Calc/Slides print preview and
  DOCX/XLSX/PPTX import/export checks.
- `test_csv.py`: Calc CSV import (dates, formulas, umlauts, delimiter and
  encoding detection), save-as CSV, round trip, English labels and bad-file
  error.
- `test_ods.py`: Calc ODS import (styles, dates, formulas, cross-sheet
  references, merges, notes), save-as ODS, package and OpenFormula checks,
  round trip, English labels, open dialog and bad-file error.
