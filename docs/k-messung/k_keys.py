import sys, os, re
sys.path.insert(0, ".tmp")
from k_common import *

PROBE = ".tmp/k-probe"
def words(pg):
    m = re.search(r"(\d+)\s+Wörter", pg.inner_text("#sb-writer-left"))
    return int(m.group(1)) if m else -1
def n_objs(pg):
    return pg.locator("#sl-canvas .sl-obj").count()
def sel_len(pg):
    return pg.evaluate("() => window.getSelection().toString().length")

with sync_playwright() as p:
    # ------------------------------------------------------------------ Writer
    b, ctx, pg, errs = launch(p)
    home(pg); open_view(pg, "writer")
    pg.click(".w-p"); pg.wait_for_timeout(150)
    w0 = words(pg)
    # Strg+A / Strg+C / Strg+V
    pg.keyboard.press("Control+a"); pg.wait_for_timeout(150)
    l = sel_len(pg)
    check("W-Strg+A markiert den ganzen Text", l > 200, l)
    pg.keyboard.press("Control+c"); pg.wait_for_timeout(200)
    pg.keyboard.press("Control+End"); pg.wait_for_timeout(150)
    pg.keyboard.press("Enter"); pg.keyboard.press("Control+v"); pg.wait_for_timeout(400)
    w1 = words(pg)
    check("W-Strg+C / Strg+V fügt kopierten Text ein", w1 > w0 + 50, [w0, w1, toast(pg)])
    pg.keyboard.press("Control+z"); pg.wait_for_timeout(300)
    w2 = words(pg)
    check("W-Strg+Z nimmt das Einfügen zurück", w2 == w0, [w0, w2])
    # Strg+X
    pg.click(".w-p"); pg.keyboard.press("Control+a"); pg.wait_for_timeout(150)
    pg.keyboard.press("Control+x"); pg.wait_for_timeout(350)
    w3 = words(pg)
    pg.keyboard.press("Control+z"); pg.wait_for_timeout(350)
    w4 = words(pg)
    check("W-Strg+X schneidet aus, Strg+Z stellt wieder her", w3 <= 1 and w4 == w0, [w0, w3, w4])
    # Strg+B / I / U auf Auswahl
    pg.click(".w-p"); pg.keyboard.press("Control+a"); pg.wait_for_timeout(150)
    def styles():
        return pg.evaluate("() => { const h = document.querySelector('#w-page').innerHTML; return {b: (h.match(/font-weight:\\s*700/g) || []).length, i: (h.match(/font-style:\\s*italic/g) || []).length, u: (h.match(/text-decoration:\\s*underline/g) || []).length}; }")
    pg.keyboard.press("Control+b"); pg.wait_for_timeout(250); s_b = styles()
    pg.keyboard.press("Control+b"); pg.wait_for_timeout(250); s_b2 = styles()
    pg.keyboard.press("Control+i"); pg.wait_for_timeout(250); s_i = styles()
    pg.keyboard.press("Control+i"); pg.wait_for_timeout(250)
    pg.keyboard.press("Control+u"); pg.wait_for_timeout(250); s_u = styles()
    check("W-Strg+B / I / U (an/aus)", s_b["b"] > 0 and s_b2["b"] == 0 and s_i["i"] > 0 and s_u["u"] > 0, [s_b, s_b2, s_i, s_u])
    pg.keyboard.press("Control+u"); pg.wait_for_timeout(200)
    # Strg+S / Strg+O / Strg+P
    pg.click(".w-p"); pg.keyboard.press("Control+End"); pg.wait_for_timeout(100)
    try:
        path = save_download(pg, "Control+s"); ok_save = os.path.exists(path) and os.path.getsize(path) > 1000
    except Exception as e:
        ok_save = False; path = str(e)[:60]
    check("W-Strg+S speichert (Download)", ok_save, [path, toast(pg)])
    try:
        with pg.expect_file_chooser(timeout=4000) as fc:
            pg.keyboard.press("Control+o")
        check("W-Strg+O öffnet Dateiauswahl", True, "")
    except Exception as e:
        check("W-Strg+O öffnet Dateiauswahl", False, str(e)[:60])
    pg.keyboard.press("Control+p"); pg.wait_for_timeout(400)
    ok_p = pg.locator("#print-root .print-preview").count() == 1
    pg.keyboard.press("Escape"); pg.wait_for_timeout(200)
    check("W-Strg+P öffnet Druckvorschau, Esc schließt", ok_p and pg.locator("#print-root .print-preview").count() == 0, ok_p)
    # Strg+F / Strg+N: vom Browser belegt – Seite darf nicht abstürzen
    pg.evaluate("() => { window.__keys = []; window.addEventListener('keydown', (e) => { window.__keys.push([e.key, e.ctrlKey, e.defaultPrevented]); }); }")
    pg.keyboard.press("Control+n"); pg.wait_for_timeout(250)
    pg.keyboard.press("Control+f"); pg.wait_for_timeout(250)
    keys = pg.evaluate("() => window.__keys")
    check("W-Strg+N / Strg+F: Browser belegt, App bleibt bedienbar", pg.locator("#w-page").count() == 1, keys)
    print("W info Strg+N/F an Browser:", keys, "| tabs:", len(ctx.pages))
    # In-App-Ersatz: Datei → Neu
    print("errors writer:", errs)
    summary("Tastatur Writer"); RESULTS.clear(); b.close()

    # ------------------------------------------------------------------ Calc
    b, ctx, pg, errs = launch(p)
    home(pg); open_view(pg, "calc")
    ctx.grant_permissions(["clipboard-read", "clipboard-write"])
    # Leeres Blatt anlegen, damit die Vorlage (Umsatzübersicht) nicht stört.
    pg.click(".sheet-add"); pg.wait_for_timeout(300); pg.fill("#modal-input", "Tasten"); pg.click('[data-action="modal:confirm"]'); pg.wait_for_timeout(400)
    def cell(r, c): return pg.locator(f'[data-action="calc:cell:{r}:{c}"]').first
    def ctext(r, c):
        try: return cell(r, c).inner_text().strip()
        except Exception: return "<missing>"
    def nb(): return pg.input_value("#calc-namebox")
    def typ(r, c, text, key="Enter"):
        cell(r, c).click(); pg.keyboard.type(text, delay=8); pg.keyboard.press(key); pg.wait_for_timeout(90)
    def cstyle(r, c):
        return cell(r, c).evaluate("e => { const s = getComputedStyle(e); return [s.fontWeight, s.fontStyle, s.textDecorationLine]; }")
    typ(1, 1, "Fett text")
    cell(1, 1).click(); pg.wait_for_timeout(80)
    pg.keyboard.press("Control+b"); pg.wait_for_timeout(200); sb = cstyle(1, 1)
    pg.keyboard.press("Control+i"); pg.wait_for_timeout(200); si = cstyle(1, 1)
    pg.keyboard.press("Control+u"); pg.wait_for_timeout(200); su = cstyle(1, 1)
    check("C-Strg+B / I / U", sb[0] in ("700", "bold") and si[1] == "italic" and "underline" in su[2], [sb, si, su])
    # Strg+C / V / X
    typ(3, 1, "Kopie")
    cell(3, 1).click(); pg.wait_for_timeout(80); pg.keyboard.press("Control+c"); pg.wait_for_timeout(200)
    cell(3, 3).click(); pg.keyboard.press("Control+v"); pg.wait_for_timeout(250)
    ok_cv = ctext(3, 3) == "Kopie"
    cell(3, 3).click(); pg.keyboard.press("Control+x"); pg.wait_for_timeout(200)
    cell(3, 4).click(); pg.keyboard.press("Control+v"); pg.wait_for_timeout(250)
    ok_cx = ctext(3, 3) == "" and ctext(3, 4) == "Kopie"
    check("C-Strg+C / Strg+V / Strg+X", ok_cv and ok_cx, [ok_cv, ok_cx, ctext(3, 3), ctext(3, 4)])
    # Formelzeile: Enter (runter), Tab (rechts), Umschalt+Tab (links), Esc
    pg.fill("#calc-namebox", "G1"); pg.keyboard.press("Enter"); pg.wait_for_timeout(150)
    pg.click("#calc-formula"); pg.fill("#calc-formula", "=2+3"); pg.keyboard.press("Enter"); pg.wait_for_timeout(200)
    r1 = (ctext(1, 7), nb())
    pg.click("#calc-formula"); pg.fill("#calc-formula", "=4*5"); pg.keyboard.press("Tab"); pg.wait_for_timeout(200)
    r2 = (ctext(2, 7), nb())
    pg.click("#calc-formula"); pg.fill("#calc-formula", "=6*7"); pg.keyboard.press("Shift+Tab"); pg.wait_for_timeout(200)
    r3 = (ctext(2, 8), nb())
    pg.click("#calc-formula"); pg.fill("#calc-formula", "=9*9"); pg.keyboard.press("Escape"); pg.wait_for_timeout(150)
    r4 = ctext(2, 8)
    check("C-Formelzeile: Enter (runter), Tab (rechts), Umschalt+Tab (links), Esc", r1 == ("5", "G2") and r2 == ("20", "H2") and r3 == ("42", "G2") and r4 == "42", [r1, r2, r3, r4])
    # Zelleneditor: Enter / Tab / Umschalt+Tab / Umschalt+Enter
    cell(4, 7).click(); pg.keyboard.type("=1+1"); pg.keyboard.press("Tab"); pg.wait_for_timeout(150)
    e1 = (ctext(4, 7), nb())
    cell(4, 8).click(); pg.keyboard.type("=2+2"); pg.keyboard.press("Shift+Enter"); pg.wait_for_timeout(150)
    e2 = (ctext(4, 8), nb())
    cell(5, 7).click(); pg.keyboard.type("=3+3"); pg.keyboard.press("Enter"); pg.wait_for_timeout(150)
    e3 = (ctext(5, 7), nb())
    check("C-Editor: Tab → rechts, Umschalt+Enter → hoch, Enter → runter", e1 == ("2", "H4") and e2 == ("4", "H3") and e3 == ("6", "G6"), [e1, e2, e3])
    # Pfeile
    cell(1, 7).click(); pg.keyboard.press("ArrowRight"); pg.keyboard.press("ArrowDown"); pg.keyboard.press("ArrowLeft"); pg.keyboard.press("ArrowUp"); pg.wait_for_timeout(150)
    check("C-Pfeiltasten (rechts, runter, links, hoch)", nb() == "G1", nb())
    # Strg+S / O / P
    cell(1, 7).click(); path = save_download(pg, "Control+s")
    check("C-Strg+S speichert (Download)", os.path.exists(path) and os.path.getsize(path) > 1000, path)
    try:
        with pg.expect_file_chooser(timeout=4000) as fc:
            pg.keyboard.press("Control+o")
        check("C-Strg+O öffnet Dateiauswahl", True, "")
    except Exception as e:
        check("C-Strg+O öffnet Dateiauswahl", False, str(e)[:60])
    pg.keyboard.press("Control+p"); pg.wait_for_timeout(400)
    ok_p = pg.locator("#print-root .print-preview").count() == 1
    pg.keyboard.press("Escape"); pg.wait_for_timeout(200)
    check("C-Strg+P öffnet Druckvorschau, Esc schließt", ok_p and pg.locator("#print-root .print-preview").count() == 0, ok_p)
    print("errors calc:", errs)
    summary("Tastatur Calc"); RESULTS.clear(); b.close()

    # ------------------------------------------------------------------ Slides
    b, ctx, pg, errs = launch(p)
    home(pg); open_view(pg, "slides")
    n0 = n_objs(pg)
    pg.locator("#sl-canvas .sl-obj").first.click(); pg.wait_for_timeout(150)
    pg.keyboard.press("Control+c"); pg.wait_for_timeout(200)
    t_copy = toast(pg)
    pg.keyboard.press("Control+v"); pg.wait_for_timeout(250)
    n1 = n_objs(pg)
    check("S-Strg+C / Strg+V (Objekt kopieren/einfügen)", "kopiert" in t_copy and n1 == n0 + 1, [t_copy, n0, n1])
    pg.keyboard.press("Control+x"); pg.wait_for_timeout(250)
    n2 = n_objs(pg)
    pg.keyboard.press("Control+v"); pg.wait_for_timeout(250)
    n3 = n_objs(pg)
    check("S-Strg+X / Strg+V (ausschneiden/einfügen)", n2 == n0 and n3 == n0 + 1, [n0, n2, n3])
    pg.keyboard.press("Delete"); pg.wait_for_timeout(200)
    n4 = n_objs(pg)
    pg.keyboard.press("Control+z"); pg.wait_for_timeout(250)
    n5 = n_objs(pg)
    pg.keyboard.press("Control+y"); pg.wait_for_timeout(250)
    n6 = n_objs(pg)
    check("S-Entf / Strg+Z / Strg+Y", (n4, n5, n6) == (n0, n0 + 1, n0), [n4, n5, n6])
    # Objekt mit Pfeiltasten verschieben
    pg.locator("#sl-canvas .sl-obj").first.click(); pg.wait_for_timeout(150)
    p0 = pg.evaluate("() => { const e = document.querySelector('#sl-canvas .sl-obj.selected'); return [parseFloat(e.style.left), parseFloat(e.style.top)]; }")
    pg.keyboard.press("ArrowRight"); pg.keyboard.press("Shift+ArrowRight"); pg.wait_for_timeout(150)
    p1 = pg.evaluate("() => { const e = document.querySelector('#sl-canvas .sl-obj.selected'); return [parseFloat(e.style.left), parseFloat(e.style.top)]; }")
    d = round(p1[0] - p0[0], 2)
    check("S-Pfeil / Umschalt+Pfeil verschiebt (1 px / 10 px skaliert)", 0.3 <= d <= 11.0 and abs((p1[1] - p0[1])) < 0.01, [p0, p1, d])
    # Strg+B / I / U
    pg.keyboard.press("Control+b"); pg.wait_for_timeout(150)
    h = pg.evaluate("() => document.querySelector('#sl-canvas .sl-obj.selected').innerHTML")
    pg.keyboard.press("Control+b"); pg.wait_for_timeout(150)
    pg.keyboard.press("Control+i"); pg.wait_for_timeout(150); hi = pg.evaluate("() => document.querySelector('#sl-canvas .sl-obj.selected').innerHTML")
    pg.keyboard.press("Control+u"); pg.wait_for_timeout(150); hu = pg.evaluate("() => document.querySelector('#sl-canvas .sl-obj.selected').innerHTML")
    check("S-Strg+B / I / U", "font-weight:700" in h.replace(" ", "") and "font-style:italic" in hi.replace(" ", "") and "text-decoration:underline" in hu.replace(" ", ""), [h[:40], "italic" in hi, "underline" in hu])
    # F5 / Esc
    pg.locator(".sl-thumb-wrap").first.click(); pg.wait_for_timeout(200)
    pg.keyboard.press("F5"); pg.wait_for_timeout(600)
    ok_f5 = pg.locator("#present-root .sl-present").count() == 1
    pg.keyboard.press("Escape"); pg.wait_for_timeout(250)
    check("S-F5 startet Präsentation, Esc beendet", ok_f5 and pg.locator("#present-root .sl-present").count() == 0, ok_f5)
    # Strg+S / O / P
    pg.locator(".sl-thumb-wrap").first.click(); pg.wait_for_timeout(200)
    path = save_download(pg, "Control+s")
    check("S-Strg+S speichert (Download .pptx)", os.path.exists(path) and os.path.getsize(path) > 5000, path)
    try:
        with pg.expect_file_chooser(timeout=4000) as fc:
            pg.keyboard.press("Control+o")
        check("S-Strg+O öffnet Dateiauswahl", True, "")
    except Exception as e:
        check("S-Strg+O öffnet Dateiauswahl", False, str(e)[:60])
    pg.keyboard.press("Control+p"); pg.wait_for_timeout(400)
    ok_p = pg.locator("#print-root .print-preview").count() == 1
    pg.keyboard.press("Escape"); pg.wait_for_timeout(200)
    check("S-Strg+P öffnet Druckvorschau, Esc schließt", ok_p and pg.locator("#print-root .print-preview").count() == 0, ok_p)
    print("errors slides:", errs)
    summary("Tastatur Slides"); RESULTS.clear(); b.close()
