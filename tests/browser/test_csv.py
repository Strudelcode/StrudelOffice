"""Browser checks for Calc CSV import and export."""

import json
import sys
import tempfile
from pathlib import Path
from playwright.sync_api import sync_playwright
from common import URL, launch_args

fails = []
passed = 0
errors = []


def check(name, cond, detail=""):
    global passed
    if cond:
        passed += 1
        print("PASS " + name)
    else:
        fails.append(name)
        print(f"FAIL {name} | {str(detail)[:300]}")


def wait(p, ms=500):
    p.wait_for_timeout(ms)


def open_page(browser, lang):
    ctx = browser.new_context(
        locale="de-DE" if lang == "de" else "en-US",
        viewport={"width": 1440, "height": 1000},
        accept_downloads=True,
    )
    ctx.add_init_script(f"if (location.protocol.startsWith('http')) localStorage.setItem('strudel.lang','{lang}');")
    p = ctx.new_page()
    p.on("pageerror", lambda e: errors.append(str(e)) if "not granted" not in str(e) else None)
    p.goto(URL)
    p.wait_for_selector(".home", timeout=20000)
    return ctx, p


def draft(p):
    return json.loads(p.evaluate("localStorage.getItem('strudel.calc.draft')"))


def input_at(d, r, c):
    for key, cell in d["sheets"][0]["cells"]:
        if key == [r, c]:
            return cell.get("input", "")
    return None


def number_format_at(d, r, c):
    for key, cell in d["sheets"][0]["cells"]:
        if key == [r, c]:
            return cell.get("format", {}).get("number", "general")
    return "general"


def cell_text(p, r, c):
    loc = p.locator(f'[data-action="calc:cell:{r}:{c}"]')
    return loc.first.inner_text() if loc.count() else ""


def toast_text(p):
    try:
        return p.locator("#toast").inner_text(timeout=3000)
    except Exception:
        return ""


try:
    with sync_playwright() as pw:
        browser = pw.chromium.launch(**launch_args())
        with tempfile.TemporaryDirectory() as tmpdir:
            tmp = Path(tmpdir)

            # ---- German: import a semicolon CSV with dates and a formula ----
            ctx, p = open_page(browser, "de")
            csv_bytes = "Name;Betrag;Datum\nMüller;12,5;23.12.2026\nSumme;=B2*2;\n".encode("utf-8")
            p.locator("#file-input").set_input_files(
                {"name": "daten.csv", "mimeType": "text/csv", "buffer": csv_bytes}
            )
            p.wait_for_selector("#calc-grid", timeout=10000)
            wait(p, 900)
            d = draft(p)
            check("DE CSV import: workbook name from file", d.get("name") == "daten", d.get("name"))
            check("DE CSV import: header text", input_at(d, 1, 1) == "Name" and input_at(d, 1, 3) == "Datum", input_at(d, 1, 1))
            check("DE CSV import: umlaut text", input_at(d, 2, 1) == "Müller", input_at(d, 2, 1))
            check("DE CSV import: decimal comma value", input_at(d, 2, 2) == "12,5", input_at(d, 2, 2))
            check("DE CSV import: formula kept", input_at(d, 3, 2) == "=B2*2", input_at(d, 3, 2))
            check("DE CSV import: date format set", number_format_at(d, 2, 3) == "date", number_format_at(d, 2, 3))
            check("DE CSV import: cell shows text", cell_text(p, 2, 1) == "Müller", cell_text(p, 2, 1))
            check("DE CSV import: formula result shown", cell_text(p, 3, 2) == "25", cell_text(p, 3, 2))
            check("DE CSV import: date shown German", cell_text(p, 2, 3) == "23.12.2026", cell_text(p, 2, 3))
            toast = toast_text(p)
            check("DE CSV import: toast names file and CSV", "daten.csv" in toast and "importiert" in toast and "CSV" in toast, toast)

            # ---- German: save as CSV ----
            p.locator('[data-action="calc:tab:file"]').click()
            wait(p, 400)
            p.locator('[data-action="calc:save-as"]').first.click()
            p.wait_for_selector("#modal-root .modal", timeout=5000)
            modal = p.locator("#modal-root").inner_text()
            check("DE save-as: modal offers CSV", "CSV-Tabelle (.csv)" in modal, modal[:400])
            opts = p.evaluate("Array.from(document.querySelectorAll('#modal-format option')).map(o => o.value)")
            check("DE save-as: format options", opts == ["xlsx", "ods", "csv", "json"], opts)
            p.fill("#modal-input", "Export")
            p.select_option("#modal-format", "csv")
            with p.expect_download(timeout=15000) as dl:
                p.locator('#modal-root [data-action="modal:confirm"]').click()
            download = dl.value
            check("DE CSV export: filename", download.suggested_filename == "Export.csv", download.suggested_filename)
            path = tmp / "Export.csv"
            download.save_as(str(path))
            wait(p, 300)
            toast = toast_text(p)
            check("DE CSV export: toast localized and names CSV", "Export.csv" in toast and "gespeichert" in toast and "CSV-Tabelle" in toast, toast)
            raw = path.read_bytes()
            check("DE CSV export: UTF-8 BOM", raw.startswith(b"\xef\xbb\xbf"))
            text = raw.decode("utf-8-sig")
            check("DE CSV export: text, decimal comma and date", "Müller;12,5;23.12.2026" in text, text[:200])
            check("DE CSV export: formula saved as value", "Summe;25" in text, text[:200])
            check("DE CSV export: CRLF line ends", "\r\n" in text, repr(text[:80]))
            ctx.close()

            # ---- German: re-import the exported CSV into a fresh app ----
            ctx2, p2 = open_page(browser, "de")
            p2.locator("#file-input").set_input_files(str(path))
            p2.wait_for_selector("#calc-grid", timeout=10000)
            wait(p2, 900)
            d2 = draft(p2)
            check("DE CSV roundtrip: text kept", input_at(d2, 2, 1) == "Müller", input_at(d2, 2, 1))
            check("DE CSV roundtrip: date recognized again", number_format_at(d2, 2, 3) == "date" and input_at(d2, 2, 3) == "23.12.2026", input_at(d2, 2, 3))
            check("DE CSV roundtrip: value equal", input_at(d2, 2, 2) == "12,5", input_at(d2, 2, 2))
            ctx2.close()

            # ---- English: English CSV import, English labels, bad CSV error ----
            ctx3, p3 = open_page(browser, "en")
            p3.locator("#file-input").set_input_files(
                {"name": "english.csv", "mimeType": "text/csv", "buffer": b"Name,Amount\nApple,3.5\n"}
            )
            p3.wait_for_selector("#calc-grid", timeout=10000)
            wait(p3, 900)
            d3 = draft(p3)
            check("EN CSV import: comma separated values", input_at(d3, 2, 1) == "Apple" and input_at(d3, 2, 2) == "3.5", input_at(d3, 2, 1))
            check("EN CSV import: displayed number", cell_text(p3, 2, 2) == "3.5", cell_text(p3, 2, 2))
            toast = toast_text(p3)
            check("EN CSV import: toast localized", "english.csv" in toast and "imported" in toast and "importiert" not in toast, toast)
            p3.locator('[data-action="calc:tab:file"]').click()
            wait(p3, 350)
            p3.locator('[data-action="calc:save-as"]').first.click()
            p3.wait_for_selector("#modal-root .modal", timeout=5000)
            modal = p3.locator("#modal-root").inner_text()
            check("EN save-as: CSV label localized", "CSV table (.csv)" in modal and "CSV-Tabelle" not in modal, modal[:400])
            check("EN save-as: message localized", "CSV table (.csv)" in modal and "Choose a name and format" in modal, modal[:500])
            p3.locator('#modal-root button[data-action="modal:cancel"]').click()
            wait(p3, 300)
            # English export: comma delimiter, point decimal
            p3.locator('[data-action="calc:save-as"]').first.click()
            p3.wait_for_selector("#modal-root .modal", timeout=5000)
            p3.fill("#modal-input", "English Export")
            p3.select_option("#modal-format", "csv")
            with p3.expect_download(timeout=15000) as dl3:
                p3.locator('#modal-root [data-action="modal:confirm"]').click()
            dl3.value.save_as(str(tmp / "en.csv"))
            en_text = (tmp / "en.csv").read_text(encoding="utf-8-sig")
            check("EN CSV export: comma delimiter and point decimal", "Apple,3.5" in en_text, en_text[:200])
            wait(p3, 300)
            p3.locator("#file-input").set_input_files(
                {"name": "kaputt.csv", "mimeType": "text/csv", "buffer": b"a\x00b\n"}
            )
            p3.wait_for_selector("#modal-root .modal", timeout=5000)
            wait(p3, 300)
            modal = p3.locator("#modal-root").inner_text()
            check("EN bad CSV: localized error", "kaputt.csv" in modal and "could not be opened" in modal and "konnte nicht" not in modal, modal[:300])
            ctx3.close()
            browser.close()

        check("no page errors", not errors, errors[-3:])
except Exception:
    import traceback
    traceback.print_exc()
    fails.append("exception")

print(f"TOTAL {passed} PASSED {len(fails)} FAILED")
sys.exit(1 if fails else 0)
