"""P1: Calc-Pivot im Browser prüfen: Anzahl, Mittelwert, Min, Max und ohne Spaltenfeld.

Quelldaten A1:C6: Monat/Produkt/Umsatz mit Jan A 10, Jan B 20, Feb A 15,
Feb B 5, Mär A 8. Für jede Rechenart wird die Pivot-Tabelle neu erzeugt und
die Zellen im aktiven Blatt „Pivot“ gelesen. Der Fall ohne Spaltenfeld
(Zeilen: Monat, Werte: Summe von Umsatz) muss genau eine Wertspalte ohne
doppelte Summenspalte zeigen.

Aufruf:
    BASE=https://strudeloffice-2lqdr6-preview.freebuff.site/ python3 docs/p-messung/p_pivot.py
Ergebnis: docs/p-messung/p-pivot.json, shots/p1/p1-pivot-ohne-spaltenfeld.png
"""
import os, sys, json

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "m-messung"))
from k_common import *

BASE = os.environ.get("BASE", "https://strudeloffice-2lqdr6-preview.freebuff.site/") + "?v=p1pivot"
SHOTS = "shots/p1"
os.makedirs(SHOTS, exist_ok=True)
REPORT = {}


def ctext(pg, r, c):
    loc = pg.locator(f'[data-action="calc:cell:{r}:{c}"]').first
    return loc.inner_text().strip() if loc.count() else ""


def put(pg, r, c, text):
    pg.locator(f'[data-action="calc:cell:{r}:{c}"]').first.click(); pg.wait_for_timeout(40)
    pg.keyboard.type(text, delay=5); pg.keyboard.press("Enter"); pg.wait_for_timeout(55)


def grid(pg, rows=6, cols=4):
    out = {}
    for r in range(1, rows + 1):
        for c in range(1, cols + 1):
            v = ctext(pg, r, c)
            if v:
                out[f"{r},{c}"] = v
    return out


with sync_playwright() as pw:
    b, ctx, pg, errs = launch(pw, 1280, 800)
    pg.set_default_timeout(9000)
    home(pg, base=BASE)
    pg.click('[data-action="home:new:calc"]'); pg.wait_for_selector("#app.view-calc"); pg.wait_for_timeout(400)
    for r, row in enumerate([("Monat", "Produkt", "Umsatz"), ("Jan", "A", "10"), ("Jan", "B", "20"), ("Feb", "A", "15"), ("Feb", "B", "5"), ("Mär", "A", "8")], 1):
        for c, v in enumerate(row, 1):
            put(pg, r, c, v)

    def pivot(agg, col=None):
        pg.locator('[data-action="calc:cell:1:1"]').click(); pg.wait_for_timeout(70)
        pg.locator('[data-action="calc:cell:6:3"]').click(modifiers=["Shift"]); pg.wait_for_timeout(100)
        pg.click('[data-action="calc:tab:data"]'); pg.wait_for_timeout(100)
        pg.click('[data-action="calc:pivot"]'); pg.wait_for_selector("#pv-dialog"); pg.wait_for_timeout(220)
        pg.select_option("#pv-agg", agg); pg.wait_for_timeout(120)
        if col is not None:
            pg.select_option("#pv-col", col); pg.wait_for_timeout(180)
        pg.click('#pv-dialog [data-action="calc:pivot:ok"]'); pg.wait_for_timeout(450)
        tabs = pg.eval_on_selector_all(".sheet-tab", "els => els.map(e => e.textContent.trim())")
        act = pg.evaluate("() => document.querySelector('.sheet-tab.active')?.textContent.trim()")
        g = grid(pg)
        bar = pg.inner_text("#calc-pivot-bar") if pg.query_selector("#calc-pivot-bar") else ""
        return {"tabs": tabs, "active": act, "grid": g, "bar": bar, "toast": toast(pg), "errors": list(errs)}

    def back():
        pg.evaluate("() => { [...document.querySelectorAll('.sheet-tab')].find(e => e.textContent.trim() === 'Tabelle1')?.click(); }")
        pg.wait_for_timeout(300)

    expected = {
        "count": {"titel": "Pivot-Tabelle: Anzahl von Umsatz", "2,1": "Monat \\ Produkt", "2,2": "A", "2,3": "B", "2,4": "Gesamt",
                  "3,1": "Jan", "3,2": "1", "3,3": "1", "3,4": "2", "4,1": "Feb", "4,2": "1", "4,3": "1", "4,4": "2",
                  "5,1": "Mär", "5,2": "1", "5,4": "1", "6,1": "Gesamt", "6,2": "3", "6,3": "2", "6,4": "5"},
        "avg": {"titel": "Pivot-Tabelle: Mittelwert von Umsatz", "2,4": "Gesamt", "3,1": "Jan", "3,2": "10", "3,3": "20", "3,4": "15",
                "4,1": "Feb", "4,2": "15", "4,3": "5", "4,4": "10", "5,1": "Mär", "5,2": "8", "5,4": "8",
                "6,1": "Gesamt", "6,2": "11", "6,3": "12,5", "6,4": "11,6"},
        "min": {"titel": "Pivot-Tabelle: Min von Umsatz", "2,4": "Gesamt", "3,1": "Jan", "3,2": "10", "3,3": "20", "3,4": "10",
                "4,1": "Feb", "4,2": "15", "4,3": "5", "4,4": "5", "5,1": "Mär", "5,2": "8", "5,4": "8",
                "6,1": "Gesamt", "6,2": "8", "6,3": "5", "6,4": "5"},
        "max": {"titel": "Pivot-Tabelle: Max von Umsatz", "2,4": "Gesamt", "3,1": "Jan", "3,2": "10", "3,3": "20", "3,4": "20",
                "4,1": "Feb", "4,2": "15", "4,3": "5", "4,4": "15", "5,1": "Mär", "5,2": "8", "5,4": "8",
                "6,1": "Gesamt", "6,2": "15", "6,3": "20", "6,4": "20"},
    }
    for agg, exp in expected.items():
        res = pivot(agg)
        REPORT[agg] = res
        g = res["grid"]
        ok = res["tabs"] == ["Tabelle1", "Pivot"] and res["active"] == "Pivot" and g.get("1,1") == exp["titel"]
        for k, v in exp.items():
            if k == "titel":
                continue
            ok = ok and g.get(k, "") == v
        check(f"Pivot {agg}: Blatt Pivot, Werte und Summen korrekt ({exp['titel']})", ok, {k: g.get(k, "") for k in exp if k != "titel"})
        back()

    # Ohne Spaltenfeld: Zeilen Monat, Werte Umsatz, Summe
    res = pivot("sum", "")
    REPORT["ohne_spaltenfeld"] = res
    g = res["grid"]
    exp = {"1,1": "Pivot-Tabelle: Summe von Umsatz", "2,1": "Monat", "2,2": "Summe von Umsatz", "2,3": "",
           "3,1": "Jan", "3,2": "30", "3,3": "", "4,1": "Feb", "4,2": "20", "4,3": "", "5,1": "Mär", "5,2": "8", "5,3": "",
           "6,1": "Summe", "6,2": "58", "6,3": ""}
    ok = res["active"] == "Pivot" and all(g.get(k, "") == v for k, v in exp.items()) and "ohne Spaltenfeld" in res["bar"] and "Gesamt 58" in res["toast"]
    check("Pivot ohne Spaltenfeld: genau eine Wertspalte „Summe von Umsatz“ (30/20/8), Summe 58, keine doppelte Spalte", ok, {k: g.get(k, "") for k in exp})
    pg.screenshot(path=os.path.join(SHOTS, "p1-pivot-ohne-spaltenfeld.png"))
    check("Pivot: keine JS-/Konsolenfehler", len(errs) == 0, errs[:3])
    b.close()
    json.dump(REPORT, open(os.path.join(HERE, "p-pivot.json"), "w"), ensure_ascii=False, indent=1)
    summary("P1 Pivot")
