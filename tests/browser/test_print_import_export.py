"""Browser checks for Calc/Slides print preview and DOCX/XLSX/PPTX import/export."""

import html
import json
import re
import sys
import tempfile
import traceback
import zipfile
from pathlib import Path

from playwright.sync_api import sync_playwright
from common import ROOT, URL, launch_args

TESTDATA = ROOT / "testdata"
results = []
failures = []
errors = []


def check(name, cond, detail=""):
    results.append((name, bool(cond), detail))
    if not cond:
        failures.append(f"{name}: {detail}")
    print(("PASS " if cond else "FAIL ") + name + ("" if cond else f" | {str(detail)[:300]}"))


def wait(p, ms=400):
    p.wait_for_timeout(ms)


def open_page(browser, lang, app=None):
    ctx = browser.new_context(locale="en-US", viewport={"width": 1440, "height": 1000}, accept_downloads=True)
    p = ctx.new_page()
    p.on("pageerror", lambda e: errors.append(str(e)) if "not granted" not in str(e) else None)
    p.goto(URL)
    p.wait_for_selector("#lang-chooser", timeout=20000)
    wait(p, 250)
    p.locator(f'[data-action="lang:choose:{lang}"]').click()
    wait(p, 200)
    p.locator('[data-action="lang:confirm"]').click()
    p.wait_for_selector(".home", timeout=10000)
    wait(p, 700)
    if app:
        open_app(p, app)
    return ctx, p


def open_app(p, app):
    sel = {"writer": "#w-page", "calc": "#calc-grid", "slides": "#sl-stage"}[app]
    p.locator(f'[data-action="home:open:{app}"]').click()
    p.wait_for_selector(sel, timeout=10000)
    wait(p, 700)


def switch_lang(p, code):
    p.locator(".tb-langbtn").click()
    wait(p, 220)
    p.locator(f'[data-action="lang:set:{code}"]').click()
    wait(p, 900)


def toast_text(p):
    try:
        return p.locator("#toast").inner_text(timeout=3000)
    except Exception:
        return ""


def preview_chrome(p):
    bar = p.locator("#print-root .pp-bar").inner_text() if p.locator("#print-root .pp-bar").count() else ""
    foot = p.locator("#print-root .pp-foot").inner_text() if p.locator("#print-root .pp-foot").count() else ""
    attrs = p.evaluate(
        "Array.from(document.querySelectorAll('#print-root [title], #print-root [aria-label]'))"
        ".map(e => [e.getAttribute('title') || '', e.getAttribute('aria-label') || '']).flat().join(' | ')"
    )
    return bar + "\n" + foot + "\n" + attrs


def check_lang_clean(name, text, lang):
    if lang in ("en", "ru"):
        for bad in ["Druckvorschau", "Drucken / Als PDF", "Schließen", "Handzettel", "Alle Blätter", "Seite 1 von", "Tipp:", "Notiztext", "Folien pro Seite"]:
            check(f"{name}: no German '{bad}'", bad not in text, text)
    if lang in ("en", "de"):
        check(f"{name}: no Cyrillic", not re.search(r"[А-Яа-яЁё]", text), text)
    if lang == "ru":
        for bad in ["Print preview", "Print / Save as", "Close", "Handouts", "All sheets with data", "One slide per page", "slides per page"]:
            check(f"{name}: no English '{bad}'", bad not in text, text)
    if lang == "de":
        for bad in ["Print preview", "Print / Save as", "All sheets with data", "Save as PDF", "slides per page", "Handouts", "One slide per page"]:
            check(f"{name}: no English '{bad}'", bad not in text, text)


PRINT = {
    "en": {
        "preview": "Print preview",
        "calc_title": "Sales overview",
        "calc_sub": "All sheets with data",
        "print_btn": "Print / Save as PDF",
        "close": "Close",
        "tip": "Tip:",
        "page": "Page 1 of",
        "slides_title": "Presentation1",
        "slides_sub": "3 slides · landscape · one slide per page",
        "slides_mode": "Slides",
        "handout_mode": "Handouts",
        "notes_mode": "Notes",
        "opt2": "2 slides per page",
        "opt4": "4 slides per page",
        "slide_page": "Slide 1 / 3",
        "handout_sub": "3 slides · handout with 4 slides per page",
        "handout_num": "Slide 1",
        "handout_foot": "Handout · 4 slides per page · page 1 / 1",
        "handout2_sub": "3 slides · handout with 2 slides per page",
        "handout2_foot": "Handout · 2 slides per page · page 2 / 2",
        "notes_sub": "3 slides · notes · one slide with its notes text per page",
        "notes_lbl": "notes",
    },
    "ru": {
        "preview": "Предпросмотр печати",
        "calc_title": "Обзор продаж",
        "calc_sub": "Все листы с данными",
        "print_btn": "Печать / Сохранить как PDF",
        "close": "Закрыть",
        "tip": "Совет:",
        "page": "Страница 1 из",
        "slides_title": "Презентация1",
        "slides_sub": "3 слайда · альбомная ориентация · один слайд на страницу",
        "slides_mode": "Слайды",
        "handout_mode": "Раздаточные материалы",
        "notes_mode": "Заметки",
        "opt2": "2 слайда на страницу",
        "opt4": "4 слайда на страницу",
        "slide_page": "Слайд 1 / 3",
        "handout_sub": "3 слайда · раздаточные материалы с 4 слайда на страницу",
        "handout_num": "Слайд 1",
        "handout_foot": "Раздаточные материалы · 4 слайда на страницу · страница 1 / 1",
        "handout2_sub": "3 слайда · раздаточные материалы с 2 слайда на страницу",
        "handout2_foot": "Раздаточные материалы · 2 слайда на страницу · страница 2 / 2",
        "notes_sub": "3 слайда · заметки · один слайд с текстом заметок на страницу",
        "notes_lbl": "заметки",
    },
    "de": {
        "preview": "Druckvorschau",
        "calc_title": "Umsatzübersicht",
        "calc_sub": "Alle Blätter mit Daten",
        "print_btn": "Drucken / Als PDF speichern",
        "close": "Schließen",
        "tip": "Tipp:",
        "page": "Seite 1 von",
        "slides_title": "Präsentation1",
        "slides_sub": "3 Folie(n) · Querformat · eine Folie pro Seite",
        "slides_mode": "Folien",
        "handout_mode": "Handzettel",
        "notes_mode": "Notizen",
        "opt2": "2 Folie(n) pro Seite",
        "opt4": "4 Folie(n) pro Seite",
        "slide_page": "Folie 1 / 3",
        "handout_sub": "3 Folie(n) · Handzettel mit 4 Folie(n) pro Seite",
        "handout_num": "Folie 1",
        "handout_foot": "Handzettel · 4 Folie(n) pro Seite · Seite 1 / 1",
        "handout2_sub": "3 Folie(n) · Handzettel mit 2 Folie(n) pro Seite",
        "handout2_foot": "Handzettel · 2 Folie(n) pro Seite · Seite 2 / 2",
        "notes_sub": "3 Folie(n) · Notizen · eine Folie mit ihrem Notiztext pro Seite",
        "notes_lbl": "notizen",
    },
}


def test_calc_print(browser, lang):
    exp = PRINT[lang]
    ctx, p = open_page(browser, lang, "calc")
    p.locator('[data-action="file:print"]').first.click()
    p.wait_for_selector("#print-root .print-preview", timeout=5000)
    wait(p, 350)
    title = p.locator("#print-root .pp-title").inner_text()
    sub = p.locator("#print-root .pp-sub").inner_text()
    buttons = [b.inner_text() for b in p.locator("#print-root .pp-actions button").all()]
    foot = p.locator("#print-root .pp-foot").inner_text()
    chrome = preview_chrome(p)
    check(f"calc print {lang}: title localized", exp["preview"] in title and exp["calc_title"] in title, title)
    check(f"calc print {lang}: subtitle localized", exp["calc_sub"] in sub, sub)
    check(f"calc print {lang}: buttons localized", exp["print_btn"] in buttons and exp["close"] in buttons, buttons)
    check(f"calc print {lang}: footer tip localized", exp["tip"] in foot, foot)
    check_lang_clean(f"calc print {lang}", chrome, lang)

    pages = p.locator("#print-root .pr-page.pr-calc").count()
    check(f"calc print {lang}: has print pages", pages >= 1, pages)
    check(f"calc print {lang}: page table has rows", p.locator("#print-root .pr-table tr").count() >= 10, p.locator("#print-root .pr-table tr").count())
    check(f"calc print {lang}: page header localized sheet", exp["calc_title"] in p.locator("#print-root .pr-head").first.inner_text(), p.locator("#print-root .pr-head").first.inner_text())
    check(f"calc print {lang}: page footer localized", exp["page"] in p.locator("#print-root .pr-foot").first.inner_text(), p.locator("#print-root .pr-foot").first.inner_text())

    # Print button calls window.print once and keeps the preview open.
    p.evaluate("() => { window.__printCalls = 0; window.print = () => { window.__printCalls++; }; }")
    p.locator('#print-root [data-action="print:go"]').click()
    wait(p, 200)
    check(f"calc print {lang}: print button calls window.print once", p.evaluate("window.__printCalls") == 1, p.evaluate("window.__printCalls"))
    check(f"calc print {lang}: preview stays open after print", p.locator("#print-root .print-preview").count() == 1)

    p.locator('#print-root [data-action="print:close"]').click()
    wait(p, 250)
    check(f"calc print {lang}: close button closes preview", p.locator("#print-root .print-preview").count() == 0)
    # Export backstage entry opens the same preview; Escape closes it.
    p.locator('[data-action="calc:tab:file"]').click()
    wait(p, 350)
    p.locator('[data-action="file:pdf"]').first.click()
    p.wait_for_selector("#print-root .print-preview", timeout=5000)
    check(f"calc print {lang}: backstage Export opens preview", p.locator("#print-root .print-preview").count() == 1)
    p.keyboard.press("Escape")
    wait(p, 300)
    check(f"calc print {lang}: Escape closes preview", p.locator("#print-root .print-preview").count() == 0)
    ctx.close()


def test_slides_print(browser, lang):
    exp = PRINT[lang]
    ctx, p = open_page(browser, lang, "slides")
    p.locator('[data-action="slides:slide:dup"]').first.click()
    wait(p, 350)
    p.locator('[data-action="slides:slide:dup"]').first.click()
    wait(p, 350)
    check(f"slides print {lang}: three slides prepared", p.locator(".sl-thumb").count() == 3, p.locator(".sl-thumb").count())
    p.locator('[data-action="file:print"]').first.click()
    p.wait_for_selector("#print-root .print-preview", timeout=5000)
    wait(p, 400)

    title = p.locator("#print-root .pp-title").inner_text()
    sub = p.locator("#print-root .pp-sub").inner_text()
    modes = [b.inner_text() for b in p.locator("#print-root .pp-mode").all()]
    active = p.locator("#print-root .pp-mode.active").inner_text()
    opts = [o.inner_text() for o in p.locator("#print-root #pp-handout-n option").all()]
    chrome = preview_chrome(p)
    check(f"slides print {lang}: title localized", exp["preview"] in title and exp["slides_title"] in title, title)
    check(f"slides print {lang}: slides subtitle localized", exp["slides_sub"] in sub, sub)
    check(f"slides print {lang}: mode buttons localized", modes == [exp["slides_mode"], exp["handout_mode"], exp["notes_mode"]], modes)
    check(f"slides print {lang}: active mode is slides", active == exp["slides_mode"], active)
    check(f"slides print {lang}: handout options localized", len(opts) == 4 and exp["opt2"] in opts and exp["opt4"] in opts, opts)
    check_lang_clean(f"slides print {lang}", chrome, lang)

    check(f"slides print {lang}: one page per slide", p.locator("#print-root .pr-page.pr-slides").count() == 3, p.locator("#print-root .pr-page.pr-slides").count())
    foot = p.locator("#print-root .pr-foot").first.inner_text()
    check(f"slides print {lang}: slide footer localized", exp["slide_page"] in foot, foot)

    p.locator('#print-root [data-action="print:slides:mode:handout"]').click()
    wait(p, 400)
    sub = p.locator("#print-root .pp-sub").inner_text()
    foot = p.locator("#print-root .pr-foot").first.inner_text()
    check(f"slides print {lang}: handout subtitle localized", exp["handout_sub"] in sub, sub)
    check(f"slides print {lang}: handout 4 per page gives 1 page", p.locator("#print-root .pr-page.pr-handout").count() == 1, p.locator("#print-root .pr-page.pr-handout").count())
    check(f"slides print {lang}: handout slide number localized", p.locator("#print-root .pr-ho-num").first.inner_text() == exp["handout_num"], p.locator("#print-root .pr-ho-num").first.inner_text())
    check(f"slides print {lang}: handout footer localized", exp["handout_foot"] in foot, foot)
    check_lang_clean(f"slides print {lang} handout", preview_chrome(p), lang)

    p.select_option("#pp-handout-n", "2")
    wait(p, 400)
    sub = p.locator("#print-root .pp-sub").inner_text()
    foot = p.locator("#print-root .pr-foot").last.inner_text()
    check(f"slides print {lang}: handout 2 per page gives 2 pages", p.locator("#print-root .pr-page.pr-handout").count() == 2, p.locator("#print-root .pr-page.pr-handout").count())
    check(f"slides print {lang}: handout 2 subtitle localized", exp["handout2_sub"] in sub, sub)
    check(f"slides print {lang}: handout page 2 footer localized", exp["handout2_foot"] in foot, foot)

    p.locator('#print-root [data-action="print:slides:mode:notes"]').click()
    wait(p, 400)
    sub = p.locator("#print-root .pp-sub").inner_text()
    head = p.locator("#print-root .pr-notes-head").first.inner_text()
    lbl = p.locator("#print-root .pr-notes-lbl").first.inner_text().casefold()
    check(f"slides print {lang}: notes subtitle localized", exp["notes_sub"] in sub, sub)
    check(f"slides print {lang}: notes has one page per slide", p.locator("#print-root .pr-page.pr-notes-page").count() == 3, p.locator("#print-root .pr-page.pr-notes-page").count())
    check(f"slides print {lang}: notes label localized", lbl == exp["notes_lbl"], lbl)
    check(f"slides print {lang}: notes header localized", exp["slide_page"] in head, head)
    check_lang_clean(f"slides print {lang} notes", preview_chrome(p), lang)

    p.evaluate("() => { window.__printCalls = 0; window.print = () => { window.__printCalls++; }; }")
    p.locator('#print-root [data-action="print:go"]').click()
    wait(p, 200)
    check(f"slides print {lang}: print button calls window.print once", p.evaluate("window.__printCalls") == 1, p.evaluate("window.__printCalls"))
    p.locator('#print-root [data-action="print:close"]').click()
    wait(p, 250)
    check(f"slides print {lang}: close button closes preview", p.locator("#print-root .print-preview").count() == 0)
    check(f"slides print {lang}: deck still has three slides", p.locator(".sl-thumb").count() == 3, p.locator(".sl-thumb").count())

    # Backstage Export opens the preview; Escape closes it.
    p.locator('[data-action="slides:tab:file"]').click()
    wait(p, 350)
    p.locator('[data-action="file:pdf"]').first.click()
    p.wait_for_selector("#print-root .print-preview", timeout=5000)
    check(f"slides print {lang}: backstage Export opens preview", p.locator("#print-root .print-preview").count() == 1)
    p.keyboard.press("Escape")
    wait(p, 300)
    check(f"slides print {lang}: Escape closes preview", p.locator("#print-root .print-preview").count() == 0)
    ctx.close()


IMPORT = [
    {"kind": "writer", "file": "import-basis.docx", "sel": "#w-page", "words": ["Import-Basis", "Fett und kursiv", "Abschnitt zwei"]},
    {"kind": "calc", "file": "import-basis.xlsx", "sel": "#calc-grid", "words": ["Umsatzübersicht", "Monat", "Gesamt", "Notiz: Zahlen aus dem Testsatz."], "tabs": ["Umsatz", "Notizen"]},
    {"kind": "slides", "file": "import-basis.pptx", "sel": "#sl-stage", "words": ["Import-Basis", "Folien aus einer fremden Datei"], "thumbs": 3},
]


def wait_for_import(p, cfg):
    p.locator("#file-input").set_input_files(str(TESTDATA / cfg["file"]))
    p.wait_for_selector(cfg["sel"], timeout=10000)
    wait(p, 1200)


def view_text(p, cfg):
    return p.locator(cfg["sel"]).inner_text(timeout=5000)


def check_import_words(name, text, cfg):
    for word in cfg["words"]:
        check(f"{name}: shows '{word}'", word in text, text[:260])


def sheet_tabs(p):
    return p.evaluate("Array.from(document.querySelectorAll('.sheet-tab')).map(e => e.innerText)")


def writer_user_body(p):
    return p.evaluate("""() => {
      const page = document.querySelector('#w-page');
      if (!page) return '';
      const clone = page.cloneNode(true);
      clone.querySelectorAll('.w-pg').forEach(e => e.remove());
      return clone.innerText + '\\nIMAGES:' + page.querySelectorAll('img').length;
    }""")


def test_calc_multipage_print(browser):
    ctx, p = open_page(browser, "en")
    open_app(p, "calc")
    wait(p, 500)
    p.locator('[data-action="nav:home"]').click()
    wait(p, 400)
    draft = json.loads(p.evaluate("localStorage.getItem('strudel.calc.draft')"))
    cells = draft["sheets"][0]["cells"]
    existing = {tuple(entry[0]) for entry in cells}
    for row in range(39, 46):
        for col, value in ((1, f"Row {row}"), (2, str(row))):
            if (row, col) not in existing:
                cells.append([[row, col], {"input": value}])
    p.evaluate("([k, v]) => localStorage.setItem(k, JSON.stringify(v))", ["strudel.calc.draft", draft])
    p.reload()
    p.wait_for_selector(".home", timeout=10000)
    open_app(p, "calc")
    p.locator('[data-action="file:print"]').first.click()
    p.wait_for_selector("#print-root .print-preview", timeout=5000)
    wait(p, 400)
    pages = p.locator("#print-root .pr-page.pr-calc").count()
    check("calc multipage print: splits into 2 pages", pages == 2, pages)
    first = p.locator("#print-root .pr-foot").first.inner_text()
    last = p.locator("#print-root .pr-foot").last.inner_text()
    check("calc multipage print: page 1 footer", "Page 1 of 2" in first, first)
    check("calc multipage print: page 2 footer", "Page 2 of 2" in last, last)
    check("calc multipage print: both pages keep header", p.locator("#print-root .pr-head").count() == 2, p.locator("#print-root .pr-head").count())
    check("calc multipage print: second page has row 45", "45" in p.locator("#print-root .pr-page").last.inner_text(), p.locator("#print-root .pr-page").last.inner_text()[:200])
    ctx.close()


def strip_xml_text(xml):
    return re.sub(r"\s+", " ", html.unescape(re.sub(r"<[^>]+>", " ", xml))).strip()


def zip_text(z, names):
    parts = []
    for name in z.namelist():
        if any(re.fullmatch(pattern, name) for pattern in names):
            parts.append(strip_xml_text(z.read(name).decode("utf-8", "ignore")))
    return " ".join(parts)


def test_imports(browser):
    for cfg in IMPORT:
        kind = cfg["kind"]
        ctx, p = open_page(browser, "en")
        wait_for_import(p, cfg)
        toast = toast_text(p)
        check(f"import {kind} EN: toast mentions imported file", "imported" in toast and cfg["file"] in toast, toast)
        check(f"import {kind} EN: toast has no German", "importiert" not in toast and "Übernommen" not in toast, toast)
        text = view_text(p, cfg)
        user_before = writer_user_body(p) if kind == "writer" else text
        check_import_words(f"import {kind} EN", text, cfg)
        if "tabs" in cfg:
            tabs = sheet_tabs(p)
            check(f"import {kind} EN: sheet names kept", all(t in tabs for t in cfg["tabs"]), tabs)
        if "thumbs" in cfg:
            check(f"import {kind} EN: slide thumbnails", p.locator(".sl-thumb").count() == cfg["thumbs"], p.locator(".sl-thumb").count())

        for code in ("ru", "de", "en"):
            switch_lang(p, code)
            text = view_text(p, cfg)
            if "tabs" in cfg:
                tabs = sheet_tabs(p)
                check(f"import {kind} {code.upper()}: user sheet names kept", all(t in tabs for t in cfg["tabs"]) and "Заметки" not in tabs, tabs)
                for word in cfg["words"]:
                    check(f"import {kind} {code.upper()}: user text '{word}' kept", word in text, text[:260])
            elif kind == "writer":
                body = writer_user_body(p)
                check(f"import {kind} {code.upper()}: imported content unchanged", body == user_before, body[:220])
            else:
                check(f"import {kind} {code.upper()}: imported content unchanged", text == user_before, text[:220])
        ctx.close()

    # Import toast in Russian.
    ctx, p = open_page(browser, "ru")
    cfg = IMPORT[0]
    wait_for_import(p, cfg)
    toast = toast_text(p)
    check("import writer RU: toast localized", "импортирован" in toast and "imported" not in toast, toast)
    check_import_words("import writer RU", view_text(p, cfg), cfg)
    ctx.close()


def test_exports_roundtrip(browser):
    names = {"writer": "Writer", "calc": "Calc", "slides": "Slides"}
    exts = {"writer": "docx", "calc": "xlsx", "slides": "pptx"}
    format_labels = {
        "en": {"writer": "Writer document (.docx)", "calc": "Calc workbook (.xlsx)", "slides": "Slides presentation (.pptx)"},
    }
    with tempfile.TemporaryDirectory() as tmpdir:
        tmp = Path(tmpdir)
        for cfg in IMPORT:
            kind = cfg["kind"]
            ext = exts[kind]
            base = f"Roundtrip {names[kind]}"
            ctx, p = open_page(browser, "en")
            wait_for_import(p, cfg)
            p.locator(f'[data-action="{kind}:tab:file"]').click()
            wait(p, 400)
            p.locator(f'[data-action="{kind}:save-as"]').first.click()
            p.wait_for_selector("#modal-root .modal", timeout=5000)
            modal = p.locator("#modal-root").inner_text()
            check(f"export {kind} EN: modal localized title", "Save As" in modal, modal[:300])
            check(f"export {kind} EN: modal format label", format_labels["en"][kind] in modal, modal[:400])
            opt = p.locator("#modal-format").input_value()
            check(f"export {kind} EN: native format selected", opt == ext, opt)
            p.fill("#modal-input", base)
            with p.expect_download(timeout=15000) as dl:
                p.locator('#modal-root [data-action="modal:confirm"]').click()
            download = dl.value
            filename = f"{base}.{ext}"
            check(f"export {kind} EN: download filename", download.suggested_filename == filename, download.suggested_filename)
            path = tmp / filename
            download.save_as(str(path))
            wait(p, 250)
            toast = toast_text(p)
            check(f"export {kind} EN: toast mentions saved file", filename in toast and "saved" in toast, toast)
            check(f"export {kind} EN: toast has no German", "gespeichert" not in toast and "wurde" not in toast, toast)
            check(f"export {kind} EN: file exists", path.exists() and path.stat().st_size > 500, path.stat().st_size if path.exists() else -1)

            check(f"export {kind} EN: valid zip package", zipfile.is_zipfile(path))
            if zipfile.is_zipfile(path):
                with zipfile.ZipFile(path) as z:
                    names_in_zip = z.namelist()
                    check(f"export {kind} EN: content types part", "[Content_Types].xml" in names_in_zip, names_in_zip[:8])
                    if kind == "writer":
                        check("export writer EN: word/document.xml", "word/document.xml" in names_in_zip, names_in_zip[:12])
                        text = zip_text(z, [r"word/document\.xml"])
                        for word in ("Import-Basis", "Fett", "kursiv", "Abschnitt"):
                            check(f"export writer EN: document has '{word}'", word in text, text[:300])
                    elif kind == "calc":
                        check("export calc EN: xl/workbook.xml", "xl/workbook.xml" in names_in_zip, names_in_zip[:12])
                        wb_xml = z.read("xl/workbook.xml").decode("utf-8", "ignore") if "xl/workbook.xml" in names_in_zip else ""
                        sheet_names = re.findall(r'<sheet[^>]*name="([^"]+)"', wb_xml)
                        check("export calc EN: workbook has both sheets", "Umsatz" in sheet_names and "Notizen" in sheet_names, sheet_names)
                        text = zip_text(z, [r"xl/sharedStrings\.xml", r"xl/worksheets/sheet\d+\.xml"])
                        for word in ("Umsatzübersicht", "Gesamt", "Notiz"):
                            check(f"export calc EN: workbook has '{word}'", word in text, text[:300])
                    else:
                        check("export slides EN: ppt/presentation.xml", "ppt/presentation.xml" in names_in_zip, names_in_zip[:12])
                        slides_parts = [n for n in names_in_zip if re.fullmatch(r"ppt/slides/slide\d+\.xml", n)]
                        check("export slides EN: slide parts", len(slides_parts) == 3, slides_parts)
                        text = zip_text(z, [r"ppt/slides/slide\d+\.xml"])
                        for word in ("Import-Basis", "fremden"):
                            check(f"export slides EN: slides have '{word}'", word in text, text[:300])

            # Re-import the exported file into a fresh app context.
            ctx2, p2 = open_page(browser, "en")
            p2.locator("#file-input").set_input_files(str(path))
            p2.wait_for_selector(cfg["sel"], timeout=10000)
            wait(p2, 1200)
            toast2 = toast_text(p2)
            check(f"roundtrip {kind}: re-import toast localized", "imported" in toast2 and filename in toast2, toast2)
            check_import_words(f"roundtrip {kind}", view_text(p2, cfg), cfg)
            ctx2.close()
            ctx.close()

        # Russian export dialog and toast.
        ctx, p = open_page(browser, "ru", "calc")
        p.locator('[data-action="calc:tab:file"]').click()
        wait(p, 350)
        p.locator('[data-action="calc:save-as"]').first.click()
        p.wait_for_selector("#modal-root .modal", timeout=5000)
        modal = p.locator("#modal-root").inner_text()
        check("export calc RU: modal localized", "Сохранить как" in modal and "Speichern unter" not in modal, modal[:300])
        check("export calc RU: format label localized", "Книга Calc (.xlsx)" in modal, modal[:400])
        p.fill("#modal-input", "RU Export")
        with p.expect_download(timeout=15000) as dl:
            p.locator('#modal-root [data-action="modal:confirm"]').click()
        check("export calc RU: download filename", dl.value.suggested_filename == "RU Export.xlsx", dl.value.suggested_filename)
        wait(p, 250)
        toast = toast_text(p)
        check("export calc RU: toast localized", "RU Export.xlsx" in toast and "сохранён" in toast and "gespeichert" not in toast, toast)
        ctx.close()


def test_bad_files(browser):
    bad = ["falsch.docx", "falsch.xlsx", "falsch.pptx", "leer.docx"]
    ctx, p = open_page(browser, "en")
    for name in bad:
        p.locator("#file-input").set_input_files(str(TESTDATA / name))
        p.wait_for_selector("#modal-root .modal", timeout=5000)
        wait(p, 300)
        modal = p.locator("#modal-root").inner_text()
        check(f"bad file EN {name}: localized title", "File could not be opened" in modal and "Datei konnte nicht" not in modal, modal[:280])
        check(f"bad file EN {name}: localized message", name in modal and "could not be opened" in modal, modal[:400])
        if name == "leer.docx":
            check("bad file EN leer.docx: empty reason", "empty" in modal, modal[:400])
        check(f"bad file EN {name}: no German message", "konnte nicht geöffnet" not in modal and "Datei" not in modal, modal[:400])
        p.locator('#modal-root [data-action="modal:confirm"]').click()
        wait(p, 250)
        check(f"bad file EN {name}: OK closes dialog", p.locator("#modal-root .modal").count() == 0)
        check(f"bad file EN {name}: stays on home", p.locator(".home").count() == 1)
    ctx.close()

    ctx, p = open_page(browser, "ru")
    p.locator("#file-input").set_input_files(str(TESTDATA / "falsch.xlsx"))
    p.wait_for_selector("#modal-root .modal", timeout=5000)
    wait(p, 300)
    modal = p.locator("#modal-root").inner_text()
    check("bad file RU falsch.xlsx: localized title", "Не удалось открыть файл" in modal and "File could not be opened" not in modal, modal[:280])
    check("bad file RU falsch.xlsx: localized message", "falsch.xlsx" in modal and "Не удалось открыть" in modal, modal[:400])
    check("bad file RU falsch.xlsx: no German", "konnte nicht geöffnet" not in modal and "Datei" not in modal, modal[:400])
    ctx.close()


def test_cross_app_import(browser):
    # Import a Calc workbook while Writer is open: the app must switch to Calc.
    ctx, p = open_page(browser, "en", "writer")
    p.locator("#file-input").set_input_files(str(TESTDATA / "import-basis.xlsx"))
    p.wait_for_selector("#calc-grid", timeout=10000)
    wait(p, 1200)
    check("cross import writer->calc: switched view", p.locator("#calc-grid").count() == 1 and p.locator("#w-page").count() == 0)
    check("cross import writer->calc: workbook content present", "Umsatzübersicht" in view_text(p, IMPORT[1]), view_text(p, IMPORT[1])[:200])
    ctx.close()

    # Import a Writer document while Slides is open: the app must switch to Writer.
    ctx, p = open_page(browser, "en", "slides")
    p.locator("#file-input").set_input_files(str(TESTDATA / "import-basis.docx"))
    p.wait_for_selector("#w-page", timeout=10000)
    wait(p, 1200)
    check("cross import slides->writer: switched view", p.locator("#w-page").count() == 1 and p.locator("#sl-stage").count() == 0)
    check("cross import slides->writer: document content present", "Import-Basis" in view_text(p, IMPORT[0]), view_text(p, IMPORT[0])[:200])
    ctx.close()


def run():
    with sync_playwright() as pw:
        browser = pw.chromium.launch(**launch_args())
        for lang in ("en", "ru", "de"):
            test_calc_print(browser, lang)
        test_calc_multipage_print(browser)
        for lang in ("en", "ru", "de"):
            test_slides_print(browser, lang)
        test_imports(browser)
        test_exports_roundtrip(browser)
        test_bad_files(browser)
        test_cross_app_import(browser)
        browser.close()
    print(f"\nTOTAL {len(results)} PASS {sum(1 for _, ok, _ in results if ok)} FAIL {len(failures)} ERRORS {len(errors)}")
    for name, ok, detail in results:
        if not ok:
            print(f"FAIL: {name}: {str(detail)[:400]}")
    if errors:
        print("PAGE ERRORS:", errors[:10])
    sys.exit(1 if failures or errors else 0)


try:
    run()
except SystemExit:
    raise
except Exception:
    traceback.print_exc()
    print(f"\nTOTAL {len(results)} PASS {sum(1 for _, ok, _ in results if ok)} FAIL {len(failures)} ERRORS {len(errors)}")
    sys.exit(2)
