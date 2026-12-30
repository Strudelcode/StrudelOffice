"""Browser checks for Calc ODS (OpenDocument Spreadsheet) import and export."""

import html
import io
import json
import re
import sys
import tempfile
import zipfile
from pathlib import Path
from playwright.sync_api import sync_playwright
from common import URL, launch_args

fails = []
passed = 0
errors = []

MIME_ODS = "application/vnd.oasis.opendocument.spreadsheet"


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


def input_at(d, r, c, sheet=0):
    for key, cell in d["sheets"][sheet]["cells"]:
        if key == [r, c]:
            return cell.get("input", "")
    return None


def number_format_at(d, r, c, sheet=0):
    for key, cell in d["sheets"][sheet]["cells"]:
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


CONTENT = """<?xml version="1.0" encoding="UTF-8"?>
<office:document-content xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0" xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0" xmlns:number="urn:oasis:names:tc:opendocument:xmlns:datastyle:1.0" office:version="1.2">
<office:automatic-styles>
<number:date-style style:name="Ndate"><number:year number:style="long"/><text>-</text><number:month number:style="long"/><text>-</text><number:day number:style="long"/></number:date-style>
<style:style style:name="ceH" style:family="table-cell"><style:text-properties fo:font-weight="bold"/></style:style>
<style:style style:name="ceDate" style:family="table-cell" style:data-style-name="Ndate"/>
</office:automatic-styles>
<office:body><office:spreadsheet>
<table:table table:name="Daten">
<table:table-row>
<table:table-cell table:style-name="ceH" office:value-type="string"><text:p>Name</text:p></table:table-cell>
<table:table-cell table:style-name="ceH" office:value-type="string"><text:p>Betrag</text:p></table:table-cell>
<table:table-cell table:style-name="ceH" office:value-type="string"><text:p>Datum</text:p></table:table-cell>
</table:table-row>
<table:table-row>
<table:table-cell office:value-type="string"><text:p>Müller</text:p></table:table-cell>
<table:table-cell office:value-type="float" office:value="12.5"><text:p>12.5</text:p></table:table-cell>
<table:table-cell table:style-name="ceDate" office:value-type="date" office:date-value="2026-12-23"><text:p>23.12.2026</text:p></table:table-cell>
</table:table-row>
<table:table-row>
<table:table-cell office:value-type="string"><text:p>Summe</text:p></table:table-cell>
<table:table-cell table:formula="of:=SUM([.B2:.B2])*2" office:value-type="float" office:value="25"><text:p>25</text:p></table:table-cell>
<table:table-cell table:formula="of:=[$'Mein Blatt'.A1]+1" office:value-type="float" office:value="8"><text:p>8</text:p></table:table-cell>
</table:table-row>
<table:table-row>
<table:table-cell table:number-columns-spanned="2" table:number-rows-spanned="1" office:value-type="string"><text:p>Verbunden</text:p></table:table-cell>
<table:covered-table-cell/>
<table:table-cell/>
</table:table-row>
<table:content-validation table:name="Check"/>
</table:table>
<table:table table:name="Mein Blatt"><table:table-row><table:table-cell office:value-type="float" office:value="7"/></table:table-row></table:table>
</office:spreadsheet></office:body></office:document-content>"""

META = """<?xml version="1.0" encoding="UTF-8"?>
<office:document-meta xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:meta="urn:oasis:names:tc:opendocument:xmlns:meta:1.0" xmlns:dc="http://purl.org/dc/elements/1.1/" office:version="1.2"><office:meta><dc:title>ODS Daten</dc:title></office:meta></office:document-meta>"""

SETTINGS = """<?xml version="1.0" encoding="UTF-8"?>
<office:document-settings xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:config="urn:oasis:names:tc:opendocument:xmlns:config:1.0" office:version="1.2"><office:settings><config:config-item-set config:name="ooo:configuration-settings"><config:config-item config:name="ActiveTable" config:type="string">Daten</config:config-item></config:config-item-set></office:settings></office:document-settings>"""


def build_ods():
    buf = io.BytesIO()
    with zipfile.ZipFile(buf, "w", zipfile.ZIP_STORED) as z:
        z.writestr("mimetype", MIME_ODS)
        z.writestr("meta.xml", META)
        z.writestr("settings.xml", SETTINGS)
        z.writestr("content.xml", CONTENT)
    return buf.getvalue()


try:
    with sync_playwright() as pw:
        browser = pw.chromium.launch(**launch_args())
        with tempfile.TemporaryDirectory() as tmpdir:
            tmp = Path(tmpdir)
            ods_bytes = build_ods()

            # ---- German: import a foreign ODS ----
            ctx, p = open_page(browser, "de")
            p.locator("#file-input").set_input_files(
                {"name": "daten.ods", "mimeType": MIME_ODS, "buffer": ods_bytes}
            )
            p.wait_for_selector("#calc-grid", timeout=10000)
            wait(p, 900)
            d = draft(p)
            check("DE ODS import: workbook name from meta.xml", d.get("name") == "ODS Daten", d.get("name"))
            check("DE ODS import: two sheets", [s["name"] for s in d["sheets"]] == ["Daten", "Mein Blatt"], [s["name"] for s in d["sheets"]])
            check("DE ODS import: header text and bold", input_at(d, 1, 1) == "Name" and input_at(d, 1, 2) == "Betrag", input_at(d, 1, 1))
            check("DE ODS import: umlaut text", input_at(d, 2, 1) == "Müller", input_at(d, 2, 1))
            check("DE ODS import: float value", input_at(d, 2, 2) == "12.5", input_at(d, 2, 2))
            check("DE ODS import: date serial and format", input_at(d, 2, 3) == "46379" and number_format_at(d, 2, 3) == "date", (input_at(d, 2, 3), number_format_at(d, 2, 3)))
            check("DE ODS import: formula converted", input_at(d, 3, 2) == "=SUM(B2:B2)*2", input_at(d, 3, 2))
            check("DE ODS import: cross-sheet formula converted", input_at(d, 3, 3) == "='Mein Blatt'!A1+1", input_at(d, 3, 3))
            check("DE ODS import: formula result shown", cell_text(p, 3, 2) == "25", cell_text(p, 3, 2))
            check("DE ODS import: date shown German", cell_text(p, 2, 3) == "23.12.2026", cell_text(p, 2, 3))
            check("DE ODS import: second sheet value", input_at(d, 1, 1, 1) == "7", input_at(d, 1, 1, 1))
            check("DE ODS import: merged cells", d["sheets"][0].get("merges") == [[4, 1, 4, 2]], d["sheets"][0].get("merges"))
            toast = toast_text(p)
            check("DE ODS import: toast names file and notes", "daten.ods" in toast and "importiert" in toast and "Datenüberprüfungen" in toast, toast)

            # ---- German: save as ODS ----
            p.locator('[data-action="calc:tab:file"]').click()
            wait(p, 400)
            p.locator('[data-action="calc:save-as"]').first.click()
            p.wait_for_selector("#modal-root .modal", timeout=5000)
            modal = p.locator("#modal-root").inner_text()
            check("DE save-as: modal offers ODS", "OpenDocument-Tabelle (.ods)" in modal and "OpenDocument" in modal, modal[:500])
            opts = p.evaluate("Array.from(document.querySelectorAll('#modal-format option')).map(o => o.value)")
            check("DE save-as: format options include ODS", opts == ["xlsx", "ods", "csv", "json"], opts)
            p.fill("#modal-input", "Export")
            p.select_option("#modal-format", "ods")
            with p.expect_download(timeout=15000) as dl:
                p.locator('#modal-root [data-action="modal:confirm"]').click()
            download = dl.value
            check("DE ODS export: filename", download.suggested_filename == "Export.ods", download.suggested_filename)
            path = tmp / "Export.ods"
            download.save_as(str(path))
            wait(p, 300)
            toast = toast_text(p)
            check("DE ODS export: toast localized and names ODS", "Export.ods" in toast and "gespeichert" in toast and "OpenDocument-Tabelle (.ods)" in toast, toast)
            check("DE ODS export: notes mention skipped features", "Nicht exportiert" in toast and "Datenüberprüfungen" in toast, toast)
            with zipfile.ZipFile(path) as z:
                names = z.namelist()
                check("DE ODS export: ODF package parts", names[0] == "mimetype" and "content.xml" in names and "styles.xml" in names and "META-INF/manifest.xml" in names, names)
                check("DE ODS export: mimetype", z.read("mimetype").decode("utf-8") == MIME_ODS, z.read("mimetype"))
                content = z.read("content.xml").decode("utf-8")
                formulas = re.findall(r'table:formula="([^"]*)"', content)
                check("DE ODS export: formula OpenFormula", 'of:=SUM([.B2:.B2])*2' in formulas, formulas)
                check("DE ODS export: cross-sheet OpenFormula", "of:=[$'Mein Blatt'.A1]+1" in [html.unescape(f) for f in formulas], formulas)
                check("DE ODS export: date value", 'office:value-type="date" office:date-value="2026-12-23"' in content, content[:400])
                check("DE ODS export: merged cells", 'table:number-columns-spanned="2"' in content and "<table:covered-table-cell/>" in content, content[:600])
                check("DE ODS export: no validation exported", "content-validation" not in content)
            ctx.close()

            # ---- German: roundtrip the exported ODS into a fresh app ----
            ctx2, p2 = open_page(browser, "de")
            p2.locator("#file-input").set_input_files(str(path))
            p2.wait_for_selector("#calc-grid", timeout=10000)
            wait(p2, 900)
            d2 = draft(p2)
            check("DE ODS roundtrip: name and sheets", d2.get("name") == "Export" and [s["name"] for s in d2["sheets"]] == ["Daten", "Mein Blatt"], (d2.get("name"), [s["name"] for s in d2["sheets"]]))
            check("DE ODS roundtrip: formula kept", input_at(d2, 3, 2) == "=SUM(B2:B2)*2", input_at(d2, 3, 2))
            check("DE ODS roundtrip: cross-sheet formula kept", input_at(d2, 3, 3) == "='Mein Blatt'!A1+1", input_at(d2, 3, 3))
            check("DE ODS roundtrip: date format kept", number_format_at(d2, 2, 3) == "date" and cell_text(p2, 2, 3) == "23.12.2026", (input_at(d2, 2, 3), cell_text(p2, 2, 3)))
            check("DE ODS roundtrip: value kept", input_at(d2, 2, 2) == "12.5" and input_at(d2, 2, 1) == "Müller", input_at(d2, 2, 1))
            check("DE ODS roundtrip: merged cells kept", d2["sheets"][0].get("merges") == [[4, 1, 4, 2]], d2["sheets"][0].get("merges"))
            ctx2.close()

            # ---- English: ODS labels, open dialog, bad ODS error ----
            ctx3, p3 = open_page(browser, "en")
            p3.locator("#file-input").set_input_files(
                {"name": "english.ods", "mimeType": MIME_ODS, "buffer": ods_bytes}
            )
            p3.wait_for_selector("#calc-grid", timeout=10000)
            wait(p3, 900)
            toast = toast_text(p3)
            check("EN ODS import: toast localized", "english.ods" in toast and "imported" in toast and "importiert" not in toast, toast)
            p3.locator('[data-action="calc:tab:file"]').click()
            wait(p3, 350)
            p3.locator('[data-action="calc:save-as"]').first.click()
            p3.wait_for_selector("#modal-root .modal", timeout=5000)
            modal = p3.locator("#modal-root").inner_text()
            check("EN save-as: ODS label localized", "OpenDocument spreadsheet (.ods)" in modal and "OpenDocument-Tabelle" not in modal, modal[:500])
            check("EN save-as: message localized", "OpenDocument spreadsheet (.ods)" in modal and "Choose a name and format" in modal, modal[:600])
            p3.locator('#modal-root button[data-action="modal:cancel"]').click()
            wait(p3, 300)
            p3.locator('[data-action="file:open"]').first.click()
            p3.wait_for_selector("#modal-root .modal", timeout=5000)
            modal = p3.locator("#modal-root").inner_text()
            check("EN open dialog: ODS listed", ".ods" in modal and "Office document (.docx, .xlsx, .ods, .pptx)" in modal, modal[:600])
            p3.locator('#modal-root button[data-action="modal:cancel"]').click()
            wait(p3, 300)
            p3.locator("#file-input").set_input_files(
                {"name": "kaputt.ods", "mimeType": MIME_ODS, "buffer": b"not a zip file"}
            )
            p3.wait_for_selector("#modal-root .modal", timeout=5000)
            wait(p3, 300)
            modal = p3.locator("#modal-root").inner_text()
            check("EN bad ODS: localized error", "kaputt.ods" in modal and "could not be opened" in modal and "konnte nicht" not in modal and ".ods" in modal, modal[:400])
            ctx3.close()
            browser.close()

        check("no page errors", not errors, errors[-3:])
except Exception:
    import traceback
    traceback.print_exc()
    fails.append("exception")

print(f"TOTAL {passed} PASSED {len(fails)} FAILED")
sys.exit(1 if fails else 0)
