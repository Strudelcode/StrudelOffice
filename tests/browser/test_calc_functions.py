"""Calc: new spreadsheet functions work in German, English and Russian.

Checks the function reference list in the Formulas tab and enters formulas in
the real UI: lookup, conditional sums, statistics, date/time, text, info and
volatile random functions, plus the unknown-function hint for unsupported ones.
"""

import sys
import traceback

from playwright.sync_api import sync_playwright
from common import URL, launch_args

results = []
failures = []
errors = []


def check(name, cond, detail=""):
    results.append((name, bool(cond), detail))
    if not cond:
        failures.append(f"{name}: {detail}")


def wait(p, ms=300):
    p.wait_for_timeout(ms)


def click(p, sel, ms=300, **kw):
    p.locator(sel).first.click(**kw)
    wait(p, ms)


def text(p, sel):
    try:
        return p.locator(sel).first.inner_text(timeout=4000)
    except Exception as e:
        return f"<MISSING {sel}: {e}>"


def choose(p, code):
    p.wait_for_selector("#lang-chooser", timeout=20000)
    wait(p, 250)
    p.locator(f'[data-action="lang:choose:{code}"]').click()
    wait(p, 200)
    p.locator('[data-action="lang:confirm"]').click()
    wait(p, 900)
    p.wait_for_selector(".home", timeout=10000)


def new_sheet(browser, lang):
    ctx = browser.new_context(locale="en-US", viewport={"width": 1440, "height": 1000})
    p = ctx.new_page()
    p.on("pageerror", lambda e: errors.append(str(e)) if "not granted" not in str(e) else None)
    p.goto(URL)
    choose(p, lang)
    click(p, '[data-action="home:open:calc"]', 900)
    p.wait_for_selector("#calc-grid", timeout=10000)
    wait(p, 400)
    click(p, '[data-action="calc:sheet:add"]', 350)
    click(p, '[data-action="modal:confirm"]', 500)
    p.locator(".sheet-tab").last.click()
    wait(p, 300)
    return ctx, p


def cell(p, r, c):
    return p.evaluate(
        "([r, c]) => { const e = document.querySelector('.calc-cell[data-action=\"calc:cell:' + r + ':' + c + '\"]'); return e ? e.innerText.trim() : '<missing>'; }",
        [r, c],
    )


def put(p, r, c, value):
    click(p, f'[data-action="calc:cell:{r}:{c}"]', 130)
    p.keyboard.type(value)
    wait(p, 150)
    p.keyboard.press("Enter")
    wait(p, 260)


def editor_value(p):
    return p.evaluate("(() => { const e = document.querySelector('#calc-editor'); return e ? e.value : '<missing>'; })()")


def insert_label(p, action):
    return p.evaluate("(sel) => { const b = document.querySelector(sel); if (!b) return '<missing>'; const l = b.querySelector('.lbl'); return l ? l.textContent.trim() : '<no-lbl>'; }", action)


def ribbon_class(p):
    return p.evaluate("(() => { const r = document.querySelector('.ribbon'); return r ? r.className : '<none>'; })()")


def put_data(p):
    for r, row in enumerate([("1", "10", "4"), ("2", "20", "5"), ("3", "30", "6")], start=5):
        for c, value in enumerate(row, start=1):
            put(p, r, c, value)


def expect(p, name, r, c, want):
    got = cell(p, r, c)
    check(name, got == want, f"got {got!r}, want {want!r}")


def run():
    with sync_playwright() as pw:
        browser = pw.chromium.launch(**launch_args())

        # ---------------- German ----------------
        ctx, p = new_sheet(browser, "de")
        put_data(p)
        put(p, 1, 1, '=XVERWEIS(2;A5:A7;B5:B7;"-")')
        put(p, 2, 1, '=SUMMEWENNS(B5:B7;C5:C7;">4")')
        put(p, 3, 1, "=KGRÖSST(B5:B7;2)")
        put(p, 4, 1, "=JAHR(DATUM(2026;12;27))")
        put(p, 1, 2, '=SUCHEN("an*e";"Banane")')
        put(p, 2, 2, '=WENNS(1>2;"a";3;"b")')
        put(p, 3, 2, '=WAHL(2;"a";"b")')
        put(p, 4, 2, "=STUNDE(0,5)")
        put(p, 1, 3, '=TEXTNACH("a-b";"-")')
        put(p, 2, 3, "=RANG(20;B5:B7)")
        put(p, 3, 3, "=ROMAN(2026)")
        put(p, 4, 3, "=WENNNV(#NV!;7)")
        expect(p, "DE XVERWEIS", 1, 1, "20")
        expect(p, "DE SUMMEWENNS", 2, 1, "50")
        expect(p, "DE KGRÖSST", 3, 1, "20")
        expect(p, "DE JAHR", 4, 1, "2026")
        expect(p, "DE SUCHEN wildcard", 1, 2, "2")
        expect(p, "DE WENNS", 2, 2, "b")
        expect(p, "DE WAHL", 3, 2, "b")
        expect(p, "DE STUNDE decimal comma", 4, 2, "12")
        expect(p, "DE TEXTNACH", 1, 3, "b")
        expect(p, "DE RANG", 2, 3, "2")
        expect(p, "DE ROMAN", 3, 3, "MMXXVI")
        expect(p, "DE WENNNV", 4, 3, "7")
        put(p, 9, 1, "=FEST(RMZ(0,05;10;1000);2)")
        put(p, 9, 2, "=BLATT()")
        put(p, 9, 3, '=MAXWENNS(B5:B7;C5:C7;">4")')
        put(p, 10, 1, "=VRUNDEN(10;3)")
        put(p, 10, 2, '=BEREINIGEN("a"&ZEICHEN(9)&"b")')
        put(p, 10, 3, '=IDENTISCH("a";"A")')
        expect(p, "DE FEST(RMZ)", 9, 1, "-129,50")
        expect(p, "DE BLATT", 9, 2, str(p.locator(".sheet-tab").count()))
        expect(p, "DE MAXWENNS", 9, 3, "30")
        expect(p, "DE VRUNDEN", 10, 1, "9")
        expect(p, "DE BEREINIGEN", 10, 2, "ab")
        expect(p, "DE IDENTISCH", 10, 3, "FALSCH")
        put(p, 1, 4, "=SEQUENZ(3)")
        expect(p, "DE unknown function cell", 1, 4, "#NAME?(SEQUENZ)")
        mode = text(p, "#sb-calc-mode")
        check("DE unsupported hint", "Nicht unterstützte Funktion: SEQUENZ" in mode, mode[:200])
        click(p, '[data-action="calc:tab:formulas"]', 350)
        ref = text(p, ".hint.fn-list")
        check("DE reference lists new functions", all(w in ref for w in ["XVERWEIS", "SUMMEWENNS", "BEREICH.VERSCHIEBEN", "NETTOARBEITSTAGE", "ISTFEHLER", "DBSUMME", "RMZ", "MAXWENNS", "OBERGRENZE", "IDENTISCH", "BLATT"]), ref[:300])
        click(p, '[data-action="calc:tab:insert"]', 350)
        xb = p.locator('[data-action="calc:fn:xlookup"]')
        lbl = insert_label(p, '[data-action="calc:fn:xlookup"]')
        check("DE insert button XVERWEIS", xb.count() == 1 and lbl == "XVERWEIS", f"{lbl} class={ribbon_class(p)}")
        check("DE insert tooltip German", "Bedingter Nachschlag" in (xb.get_attribute("title") or ""), (xb.get_attribute("title") or ""))
        click(p, '[data-action="calc:fn:sumifs"]', 350)
        check("DE insert SUMIFS skeleton", editor_value(p) == "=SUMMEWENNS(;;)", editor_value(p))
        p.keyboard.press("Escape"); wait(p, 300)
        ctx.close()

        # ---------------- Russian ----------------
        ctx, p = new_sheet(browser, "ru")
        put_data(p)
        put(p, 1, 1, '=XVERWEIS(2;A5:A7;B5:B7;"-")')
        put(p, 2, 1, '=СУММЕСЛИМН(B5:B7;C5:C7;">4")')
        put(p, 3, 1, '=ЕСЛИМН(1>2;"a";ИСТИНА;"b")')
        put(p, 4, 1, "=ГОД(ДАТА(2026;12;27))")
        put(p, 1, 2, '=НАЙТИ("a";"Banane")')
        put(p, 2, 2, '=СЧЁТЕСЛИМН(C5:C7;">3")')
        put(p, 3, 2, "=РИМСКОЕ(42)")
        put(p, 4, 2, "=СЛУЧМЕЖДУ(5;5)")
        expect(p, "RU XVERWEIS", 1, 1, "20")
        expect(p, "RU СУММЕСЛИМН", 2, 1, "50")
        expect(p, "RU ЕСЛИМН", 3, 1, "b")
        expect(p, "RU ГОД/ДАТА", 4, 1, "2026")
        expect(p, "RU НАЙТИ", 1, 2, "2")
        expect(p, "RU СЧЁТЕСЛИМН", 2, 2, "3")
        expect(p, "RU РИМСКОЕ", 3, 2, "XLII")
        expect(p, "RU СЛУЧМЕЖДУ", 4, 2, "5")
        put(p, 9, 1, "=ФИКСИРОВАННЫЙ(ПЛТ(0,05;10;1000);2)")
        put(p, 9, 2, "=ЛИСТ()")
        put(p, 9, 3, '=МАКСЕСЛИ(B5:B7;C5:C7;">4")')
        put(p, 10, 1, "=ОКРВВЕРХ(2,1;1)")
        put(p, 10, 2, '=СОВПАД("a";"a")')
        put(p, 10, 3, "=НОД(24;36)")
        expect(p, "RU ФИКСИРОВАННЫЙ(ПЛТ)", 9, 1, "-129,50")
        expect(p, "RU ЛИСТ", 9, 2, str(p.locator(".sheet-tab").count()))
        expect(p, "RU МАКСЕСЛИ", 9, 3, "30")
        expect(p, "RU ОКРВВЕРХ", 10, 1, "3")
        expect(p, "RU СОВПАД", 10, 2, "ИСТИНА")
        expect(p, "RU НОД", 10, 3, "12")
        put(p, 1, 4, "=ФИЛЬТР(A5:C7;1)")
        expect(p, "RU unknown function cell", 1, 4, "#ИМЯ?(ФИЛЬТР)")
        mode = text(p, "#sb-calc-mode")
        check("RU unsupported hint", "Неподдерживаемая функция: ФИЛЬТР" in mode, mode[:200])
        click(p, '[data-action="calc:tab:formulas"]', 350)
        ref = text(p, ".hint.fn-list")
        check("RU reference lists new functions", all(w in ref for w in ["ПРОСМОТРX", "СУММЕСЛИМН", "СМЕЩ", "ЧИСТРАБДНИ", "ТИП.ОШИБКИ", "БДСУММ", "ПЛТ", "МАКСЕСЛИ", "ОКРВВЕРХ", "СОВПАД", "ЛИСТ"]), ref[:300])
        click(p, '[data-action="calc:tab:insert"]', 350)
        xb = p.locator('[data-action="calc:fn:xlookup"]')
        lbl = insert_label(p, '[data-action="calc:fn:xlookup"]')
        check("RU insert button label", xb.count() == 1 and lbl == "ПРОСМОТРX", f"{lbl} class={ribbon_class(p)}")
        check("RU insert tooltip Russian", "Условный поиск" in (xb.get_attribute("title") or ""), (xb.get_attribute("title") or ""))
        click(p, '[data-action="calc:fn:ifs"]', 350)
        check("RU insert IFS skeleton", editor_value(p) == "=ЕСЛИМН(;;)", editor_value(p))
        p.keyboard.press("Escape"); wait(p, 300)
        ctx.close()

        # ---------------- English ----------------
        ctx, p = new_sheet(browser, "en")
        put_data(p)
        put(p, 1, 1, "=XLOOKUP(2,A5:A7,B5:B7)")
        put(p, 2, 1, '=SUMIFS(B5:B7,C5:C7,">4")')
        put(p, 3, 1, "=YEAR(DATE(2026,12,27))")
        put(p, 4, 1, '=TEXTAFTER("a-b","-")')
        put(p, 1, 2, "=RANDBETWEEN(5,5)")
        put(p, 2, 2, "=ISERROR(1/0)")
        put(p, 3, 2, "=TRUNC(3.7)")
        put(p, 4, 2, "=NETWORKDAYS(DATE(2026,12,21),DATE(2026,12,27))")
        expect(p, "EN XLOOKUP", 1, 1, "20")
        expect(p, "EN SUMIFS", 2, 1, "50")
        expect(p, "EN YEAR(DATE) commas", 3, 1, "2026")
        expect(p, "EN TEXTAFTER", 4, 1, "b")
        expect(p, "EN RANDBETWEEN", 1, 2, "5")
        expect(p, "EN ISERROR", 2, 2, "TRUE")
        expect(p, "EN TRUNC", 3, 2, "3")
        expect(p, "EN NETWORKDAYS", 4, 2, "5")
        put(p, 9, 1, "=FIXED(PMT(0.05,10,1000),2)")
        put(p, 9, 2, "=SHEET()")
        put(p, 9, 3, '=MAXIFS(B5:B7,C5:C7,">4")')
        put(p, 10, 1, "=CEILING(2.1,1)")
        put(p, 10, 2, '=EXACT("a","a")')
        put(p, 10, 3, "=GCD(24,36)")
        expect(p, "EN FIXED(PMT)", 9, 1, "-129.50")
        expect(p, "EN SHEET", 9, 2, str(p.locator(".sheet-tab").count()))
        expect(p, "EN MAXIFS", 9, 3, "30")
        expect(p, "EN CEILING", 10, 1, "3")
        expect(p, "EN EXACT", 10, 2, "TRUE")
        expect(p, "EN GCD", 10, 3, "12")
        put(p, 1, 4, "=SEQUENCE(3)")
        expect(p, "EN unknown function cell", 1, 4, "#NAME?(SEQUENCE)")
        mode = text(p, "#sb-calc-mode")
        check("EN unsupported hint", "Unsupported function: SEQUENCE" in mode, mode[:200])
        click(p, '[data-action="calc:tab:formulas"]', 350)
        ref = text(p, ".hint.fn-list")
        check("EN reference lists new functions", all(w in ref for w in ["XLOOKUP", "SUMIFS", "OFFSET", "NETWORKDAYS", "ERROR.TYPE", "DSUM", "PMT", "MAXIFS", "CEILING", "EXACT", "SHEET"]), ref[:300])
        check("EN reference has no German function names", "SVERWEIS" not in ref and "SUMMEWENNS" not in ref and "DBSUMME" not in ref and "OBERGRENZE" not in ref, ref[:300])
        click(p, '[data-action="calc:tab:insert"]', 350)
        xb = p.locator('[data-action="calc:fn:xlookup"]')
        lbl = insert_label(p, '[data-action="calc:fn:xlookup"]')
        check("EN insert button label", xb.count() == 1 and lbl == "XLOOKUP", f"{lbl} class={ribbon_class(p)}")
        check("EN insert tooltip English", "Conditional lookup" in (xb.get_attribute("title") or ""), (xb.get_attribute("title") or ""))
        click(p, '[data-action="calc:fn:xlookup"]', 350)
        check("EN insert XLOOKUP skeleton", editor_value(p) == "=XLOOKUP(;;)", editor_value(p))
        p.keyboard.press("Escape"); wait(p, 300)
        ctx.close()

        browser.close()
    print(f"\nTOTAL {len(results)} PASS {sum(1 for _, ok, _ in results if ok)} FAIL {len(failures)} ERRORS {len(errors)}")
    for name, ok, detail in results:
        if not ok:
            print(f"FAIL: {name}: {detail[:400]}")
    if errors:
        print("PAGE ERRORS:", errors[:10])
    sys.exit(1 if failures or errors else 0)


try:
    run()
except Exception:
    traceback.print_exc()
    print(f"\nTOTAL {len(results)} PASS {sum(1 for _, ok, _ in results if ok)} FAIL {len(failures)} ERRORS {len(errors)}")
    for name, ok, detail in results:
        if not ok:
            print(f"FAIL: {name}: {detail[:400]}")
    sys.exit(2)
