"""P8: Calc – Formen/Diagramme wandern mit, Pivot rechnet nach Quelländerung selbst neu.

Aufruf:
    BASE=https://strudeloffice-2lqdr6-preview.freebuff.site/ python3 docs/p-messung/p8_calc.py
Ergebnis: docs/p-messung/p8-calc.json, shots/p8/
"""
import os, sys, json

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "m-messung"))
from k_common import *

BASE = os.environ.get("BASE", "https://strudeloffice-2lqdr6-preview.freebuff.site/") + "?v=p8calc"
SHOTS = "shots/p8"
os.makedirs(SHOTS, exist_ok=True)
REPORT = {}


def put(pg, r, c, text):
    pg.locator(f'[data-action="calc:cell:{r}:{c}"]').first.click(); pg.wait_for_timeout(45)
    pg.keyboard.type(text, delay=5); pg.keyboard.press("Enter"); pg.wait_for_timeout(100)


def ctext(pg, r, c):
    loc = pg.locator(f'[data-action="calc:cell:{r}:{c}"]').first
    return loc.inner_text().strip() if loc.count() else ""


def draft(pg):
    return pg.evaluate("() => { const s = localStorage.getItem('strudel.calc.draft'); return s ? JSON.parse(s) : null; }")


def sheet_of(pg, name):
    d = draft(pg) or {}
    for sh in d.get("sheets") or []:
        if sh.get("name") == name:
            return sh
    return {}


def select_cell(pg, r, c):
    addr = f"{chr(64 + c)}{r}"
    pg.fill("#calc-namebox", addr); pg.keyboard.press("Enter"); pg.wait_for_timeout(180)


def tab(pg, name):
    pg.click(f'[data-action="calc:tab:{name}"]'); pg.wait_for_timeout(110)


def switch_sheet(pg, name):
    pg.evaluate("(n) => { [...document.querySelectorAll('.sheet-tab')].find(e => e.textContent.trim() === n)?.click(); }", name)
    pg.wait_for_timeout(360)


def reset_scroll(pg):
    pg.evaluate("() => { const e = document.querySelector('#calc-scroll'); if (e) { e.scrollTop = 0; e.scrollLeft = 0; e.dispatchEvent(new Event('scroll')); } }")
    pg.wait_for_timeout(220)


DATA = [("Monat", "Produkt", "Umsatz"), ("Jan", "A", "10"), ("Jan", "B", "20"), ("Feb", "A", "15"), ("Feb", "B", "5"), ("Mär", "A", "8")]


def fill_data(pg):
    for r, row in enumerate(DATA, 1):
        for c, v in enumerate(row, 1):
            put(pg, r, c, v)


with sync_playwright() as pw:
    # ==================================================================
    # 1) Diagramm und Form wandern mit; gelöschte Ankerzeile räumt auf
    # ==================================================================
    b, ctx, pg, errs = launch(pw, 1280, 900); pg.set_default_timeout(9000)
    home(pg, base=BASE)
    pg.click('[data-action="home:new:calc"]'); pg.wait_for_selector("#app.view-calc"); pg.wait_for_timeout(450)
    fill_data(pg)
    # Diagramm aus A1:C6
    select_cell(pg, 1, 1)
    pg.locator('[data-action="calc:cell:6:3"]').first.click(modifiers=["Shift"]); pg.wait_for_timeout(150)
    tab(pg, "insert")
    pg.click('[data-action="calc:chart"]'); pg.wait_for_timeout(500)
    pg.click('[data-action="calc:chart-close"]'); pg.wait_for_timeout(250)
    ch0 = (sheet_of(pg, "Tabelle1").get("charts") or [{}])[0]
    check("P8 Diagramm: aus A1:C6 erzeugt, 0-basierter Bereich 0..5 / 0..2, Position unter den Daten",
          pg.locator(".calc-chart-box").count() == 1 and [ch0.get(k) for k in ("r0", "c0", "r1", "c1")] == [0, 0, 5, 2] and float(ch0.get("y", 0)) > 144, ch0)
    # Zeile 2 einfügen -> Diagramm rutscht mit Ankerzeile nach unten, Datenbereich wächst mit
    select_cell(pg, 2, 1)
    tab(pg, "start")
    pg.click('[data-action="calc:insert:row"]'); pg.wait_for_timeout(450)
    ch1 = (sheet_of(pg, "Tabelle1").get("charts") or [{}])[0]
    dy = round(float(ch1.get("y", 0)) - float(ch0.get("y", 0)), 1)
    check("P8 Diagramm nach Zeileneinfügen: Position +24 px (Anker wandert mit), Datenbereich A1:C7",
          dy == 24.0 and [ch1.get(k) for k in ("r0", "c0", "r1", "c1")] == [0, 0, 6, 2] and ctext(pg, 1, 1) == "Monat" and ctext(pg, 3, 1) == "Jan" and ctext(pg, 7, 3) == "8",
          [dy, ch1, ctext(pg, 3, 1), ctext(pg, 7, 3)])
    reset_scroll(pg)
    pg.screenshot(path=os.path.join(SHOTS, "p8-diagramm-nach-zeile-eingefuegt.png"))
    # Ankerzeile des Diagramms (Zeile 8) löschen -> Diagramm verschwindet
    anchor_row = int(float(ch1["y"]) // 24) + 1
    select_cell(pg, anchor_row, 1)
    tab(pg, "start")
    pg.click('[data-action="calc:delete:row"]'); pg.wait_for_timeout(450)
    left_ch = sheet_of(pg, "Tabelle1").get("charts") or []
    check(f"P8 Diagramm: Löschen der Ankerzeile {anchor_row} entfernt das Diagramm restlos",
          left_ch == [] and pg.locator(".calc-chart-box").count() == 0, left_ch)

    # Form einfügen, Ankerzeile einfügen -> Form wandert mit; Ankerzeile löschen -> Form weg
    tab(pg, "draw")
    pg.click('[data-action="calc:shape:rect"]'); pg.wait_for_timeout(450)
    sh0 = (sheet_of(pg, "Tabelle1").get("shapes") or [{}])[0]
    check("P8 Form: Rechteck eingefügt", pg.locator(".calc-shape").count() == 1 and sh0.get("id"), sh0)
    select_cell(pg, 1, 1)
    tab(pg, "start")
    pg.click('[data-action="calc:insert:row"]'); pg.wait_for_timeout(450)
    sh1 = (sheet_of(pg, "Tabelle1").get("shapes") or [{}])[0]
    dy_s = round(float(sh1.get("y", 0)) - float(sh0.get("y", 0)), 1)
    check("P8 Form mitverschoben: Zeile 1 eingefügt -> y +24 px, x unverändert",
          dy_s == 24.0 and abs(float(sh1.get("x", 0)) - float(sh0.get("x", 0))) < 0.1 and pg.locator(".calc-shape").count() == 1,
          [sh0, sh1, dy_s])
    reset_scroll(pg)
    pg.screenshot(path=os.path.join(SHOTS, "p8-form-mitverschoben.png"))
    anchor_row_s = int(float(sh1["y"]) // 24) + 1
    select_cell(pg, anchor_row_s, 1)
    tab(pg, "start")
    pg.click('[data-action="calc:delete:row"]'); pg.wait_for_timeout(450)
    left_sh = sheet_of(pg, "Tabelle1").get("shapes") or []
    check(f"P8 Form: Löschen der Ankerzeile {anchor_row_s} entfernt die Form restlos",
          left_sh == [] and pg.locator(".calc-shape").count() == 0, left_sh)
    # Spalten einfügen: Form und Diagramm wandern in x
    select_cell(pg, 1, 1)
    pg.locator('[data-action="calc:cell:6:3"]').first.click(modifiers=["Shift"]); pg.wait_for_timeout(150)
    tab(pg, "insert")
    pg.click('[data-action="calc:chart"]'); pg.wait_for_timeout(400)
    pg.click('[data-action="calc:chart-close"]'); pg.wait_for_timeout(200)
    tab(pg, "draw")
    pg.click('[data-action="calc:shape:ellipse"]'); pg.wait_for_timeout(400)
    shc0 = (sheet_of(pg, "Tabelle1").get("shapes") or [{}])[0]
    chc0 = (sheet_of(pg, "Tabelle1").get("charts") or [{}])[0]
    # Spalte 1 einfügen (Anker beider Objekte liegt in Spalte >= 1)
    select_cell(pg, 1, 1)
    tab(pg, "start")
    pg.click('[data-action="calc:insert:col"]'); pg.wait_for_timeout(450)
    shc1 = (sheet_of(pg, "Tabelle1").get("shapes") or [{}])[0]
    chc1 = (sheet_of(pg, "Tabelle1").get("charts") or [{}])[0]
    dx_s = round(float(shc1.get("x", 0)) - float(shc0.get("x", 0)), 1)
    dx_c = round(float(chc1.get("x", 0)) - float(chc0.get("x", 0)), 1)
    check("P8 Spalte einfügen: Form und Diagramm wandern in x um +96 px, Chart-Bereich +1 Spalte",
          dx_s == 96.0 and dx_c == 96.0 and [chc1.get("c0"), chc1.get("c1")] == [1, 3],
          [shc0, shc1, chc0, chc1, dx_s, dx_c])
    check("P8 keine JS-/Konsolenfehler (Formen/Diagramme)", len(errs) == 0, errs[:3])
    b.close()

    # ==================================================================
    # 2) Pivot rechnet nach Quelländerung selbst neu
    # ==================================================================
    b, ctx, pg, errs = launch(pw, 1280, 900); pg.set_default_timeout(9000)
    home(pg, base=BASE)
    pg.click('[data-action="home:new:calc"]'); pg.wait_for_selector("#app.view-calc"); pg.wait_for_timeout(450)
    fill_data(pg)
    select_cell(pg, 1, 1)
    pg.locator('[data-action="calc:cell:6:3"]').first.click(modifiers=["Shift"]); pg.wait_for_timeout(140)
    tab(pg, "data")
    pg.click('[data-action="calc:pivot"]'); pg.wait_for_selector("#pv-dialog"); pg.wait_for_timeout(250)
    pg.click('#pv-dialog [data-action="calc:pivot:ok"]'); pg.wait_for_timeout(550)
    reset_scroll(pg)
    check("P8 Pivot Ausgangslage: Blatt Pivot, Gesamt 58", ctext(pg, 6, 4) == "58", ctext(pg, 6, 4))
    pg.click('#calc-pivot-bar [data-action="calc:pivot:source"]'); pg.wait_for_timeout(450)
    select_cell(pg, 2, 1)
    tab(pg, "start")
    pg.click('[data-action="calc:insert:row"]'); pg.wait_for_timeout(550)
    piv = sheet_of(pg, "Pivot")
    pspec = piv.get("pivot") or {}
    g_insert = None
    switch_sheet(pg, "Pivot"); reset_scroll(pg)
    g_insert = ctext(pg, 6, 4)
    check("P8 Pivot nach Zeileneinfügen: Quelle A1:C7, selbst neu gerechnet, Gesamt weiter 58, kein Stale-Hinweis",
          [pspec.get(k) for k in ("r0", "c0", "r1", "c1")] == [1, 1, 7, 3] and g_insert == "58" and not piv.get("pivot_stale", False) and pg.locator("#pv-stale").count() == 0,
          [pspec, g_insert, piv.get("pivot_stale")])
    # Neue Daten in die eingefügte Zeile, dann alte Jan/A-Zeile löschen -> Pivot zieht selbst nach
    switch_sheet(pg, "Tabelle1"); reset_scroll(pg)
    put(pg, 2, 1, "Jan"); put(pg, 2, 2, "A"); put(pg, 2, 3, "40")
    select_cell(pg, 3, 1)
    tab(pg, "start")
    pg.click('[data-action="calc:delete:row"]'); pg.wait_for_timeout(600)
    piv2 = sheet_of(pg, "Pivot"); ps2 = piv2.get("pivot") or {}
    switch_sheet(pg, "Pivot"); reset_scroll(pg)
    vals2 = {f"{r},{c}": ctext(pg, r, c) for r in range(2, 7) for c in range(1, 5)}
    check("P8 Pivot nach Quelländerung: Quelle wieder A1:C6, Jan/A 40, Spalte A 63, Gesamt 88, automatisch ohne Knopfdruck",
          [ps2.get(k) for k in ("r0", "c0", "r1", "c1")] == [1, 1, 6, 3] and vals2.get("3,2") == "40" and vals2.get("6,2") == "63" and vals2.get("6,4") == "88" and not piv2.get("pivot_stale", False),
          [ps2, vals2])
    toast_txt = toast(pg)
    check("P8 Pivot: Toast nach der Quelländerung ohne Stale-Warnung", "Pivot veraltet" not in toast_txt, toast_txt)
    pg.screenshot(path=os.path.join(SHOTS, "p8-pivot-nach-quellaenderung.png"))
    check("P8 keine JS-/Konsolenfehler (Pivot klein)", len(errs) == 0, errs[:3])
    b.close()

    # ==================================================================
    # 3) Sehr große Quelle: sichtbarer Hinweis statt still falscher Zahlen
    # ==================================================================
    b, ctx, pg, errs = launch(pw, 1280, 900); pg.set_default_timeout(9000)
    home(pg, base=BASE)
    pg.click('[data-action="home:new:calc"]'); pg.wait_for_selector("#app.view-calc"); pg.wait_for_timeout(450)
    fill_data(pg)
    select_cell(pg, 1, 1)
    pg.locator('[data-action="calc:cell:6:3"]').first.click(modifiers=["Shift"]); pg.wait_for_timeout(140)
    tab(pg, "data")
    pg.click('[data-action="calc:pivot"]'); pg.wait_for_selector("#pv-dialog"); pg.wait_for_timeout(250)
    pg.fill("#pv-range", "A1:C6002"); pg.keyboard.press("Tab"); pg.wait_for_timeout(450)
    for sel_id, val in [("#pv-row", "Monat"), ("#pv-col", "Produkt"), ("#pv-val", "Umsatz"), ("#pv-agg", "sum")]:
        if pg.locator(sel_id).count():
            try:
                pg.select_option(sel_id, val); pg.wait_for_timeout(180)
            except Exception:
                pass
    pg.click('#pv-dialog [data-action="calc:pivot:ok"]'); pg.wait_for_timeout(700)
    reset_scroll(pg)
    pv_big = sheet_of(pg, "Pivot")
    check("P8 große Pivot-Quelle angelegt: Bereich A1:C6002, Gesamt 58", [pv_big.get("pivot", {}).get(k) for k in ("r0", "c0", "r1", "c1")] == [1, 1, 6002, 3] and ctext(pg, 6, 4) == "58", [pv_big.get("pivot"), ctext(pg, 6, 4)])
    pg.click('#calc-pivot-bar [data-action="calc:pivot:source"]'); pg.wait_for_timeout(450)
    select_cell(pg, 2, 1)
    tab(pg, "start")
    pg.click('[data-action="calc:insert:row"]'); pg.wait_for_timeout(650)
    piv3 = sheet_of(pg, "Pivot")
    toast3 = toast(pg)
    switch_sheet(pg, "Pivot"); reset_scroll(pg)
    stale_el = pg.locator("#pv-stale")
    stale_txt = stale_el.inner_text().strip() if stale_el.count() else ""
    check("P8 Pivot veraltet: Flag gesetzt, Hinweis exakt „Pivot veraltet, bitte aktualisieren“ sichtbar, alte Werte bleiben stehen",
          piv3.get("pivot_stale") is True and stale_el.count() == 1 and stale_el.is_visible() and stale_txt == "Pivot veraltet, bitte aktualisieren" and ctext(pg, 6, 4) == "58" and "Pivot veraltet, bitte aktualisieren" in toast3,
          [piv3.get("pivot_stale"), stale_txt, ctext(pg, 6, 4), toast3])
    pg.screenshot(path=os.path.join(SHOTS, "p8-pivot-veraltet.png"))
    # Manuell aktualisieren: Hinweis verschwindet, Werte aktuell
    pg.click('#calc-pivot-bar [data-action="calc:pivot:refresh"]'); pg.wait_for_timeout(1200)
    reset_scroll(pg)
    piv4 = sheet_of(pg, "Pivot")
    check("P8 Pivot aktualisieren: Hinweis weg, Flag gelöscht, Gesamt 58",
          pg.locator("#pv-stale").count() == 0 and not piv4.get("pivot_stale", False) and ctext(pg, 6, 4) == "58",
          [piv4.get("pivot_stale"), ctext(pg, 6, 4), toast(pg)])
    check("P8 keine JS-/Konsolenfehler (Pivot groß)", len(errs) == 0, errs[:3])
    REPORT["errors"] = list(errs)
    b.close()

    json.dump(REPORT, open(os.path.join(HERE, "p8-calc.json"), "w"), ensure_ascii=False, indent=1)
    summary("P8 Calc")
