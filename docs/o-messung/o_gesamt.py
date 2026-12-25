"""Gesamtprobe O10: Writer, Calc, Slides auf der Vorschau zusammen durchspielen.

Aufruf im Projektordner:
    BASE=https://strudeloffice-2lqdr6-preview.freebuff.site/ python3 docs/o-messung/o_gesamt.py

Das Skript legt die Galeriebilder unter shots/gesamt/ ab und schreibt ein
Testbild nach .tmp/o10-bild.png (kein Produktcode, keine Testsuite).
"""
import os, sys, struct, zlib

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "m-messung"))
from k_common import *

GAL = "shots/gesamt"
os.makedirs(GAL, exist_ok=True)
os.makedirs(".tmp", exist_ok=True)
IMG = os.path.abspath(".tmp/o10-bild.png")


def write_png(path, w=320, h=200):
    rows = b""
    for y in range(h):
        row = bytearray([0])
        for x in range(w):
            row += bytes([60 + (x * 150 // w), 110 + (y * 90 // h), 190])
        rows += bytes(row)

    def chunk(tag, data):
        c = struct.pack(">I", len(data)) + tag + data
        return c + struct.pack(">I", zlib.crc32(tag + data) & 0xFFFFFFFF)

    png = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 2, 0, 0, 0)) + chunk(b"IDAT", zlib.compress(rows, 6)) + chunk(b"IEND", b"")
    with open(path, "wb") as f:
        f.write(png)


write_png(IMG)


def shot(pg, name):
    pg.screenshot(path=os.path.join(GAL, name))


def act(pg, a, wait=250):
    pg.click(f'[data-action="{a}"]')
    pg.wait_for_timeout(wait)


def rect(pg, sel):
    return pg.evaluate(
        """(sel) => { const e = document.querySelector(sel); if (!e) return null; const r = e.getBoundingClientRect();
        return {l: r.left, t: r.top, r: r.right, b: r.bottom, w: r.width, h: r.height, vis: r.width > 2 && r.height > 2}; }""",
        sel,
    )


def inside(rect, vw=1280, vh=800):
    return rect is not None and rect["vis"] and rect["l"] >= -1 and rect["t"] >= -1 and rect["r"] <= vw + 1 and rect["b"] <= vh + 1


def modals_open(pg):
    return pg.evaluate("() => [...document.querySelectorAll('.modal-backdrop')].filter(e => e.getBoundingClientRect().width > 2).length")


def set_field(pg, sel, val, wait=250):
    pg.fill(sel, str(val))
    pg.keyboard.press("Tab")
    pg.wait_for_timeout(wait)


def cell(pg, r, c):
    return pg.locator(f'[data-action="calc:cell:{r}:{c}"]').first


def ctext(pg, r, c):
    try:
        return cell(pg, r, c).inner_text().strip()
    except Exception:
        return "<missing>"


def put(pg, r, c, text):
    cell(pg, r, c).click()
    pg.wait_for_timeout(60)
    pg.keyboard.type(text, delay=8)
    pg.keyboard.press("Enter")
    pg.wait_for_timeout(90)


def sl_objs(pg):
    return pg.evaluate("() => [...document.querySelectorAll('#sl-canvas .sl-obj')].map(e => ({id: +e.dataset.object, text: (e.innerText||'').slice(0,60)}))")


def sl_select(pg, oid):
    pg.evaluate(
        """(oid) => {
          const e = document.querySelector(`#sl-canvas .sl-obj[data-object="${oid}"]`);
          const r = e.getBoundingClientRect();
          const o = {bubbles: true, cancelable: true, clientX: r.left + r.width / 2, clientY: r.top + r.height / 2, button: 0};
          e.dispatchEvent(new MouseEvent('mousedown', Object.assign({buttons: 1}, o)));
          window.dispatchEvent(new MouseEvent('mouseup', o));
        }""",
        oid,
    )
    pg.wait_for_timeout(180)


def sl_edit(pg, oid, text):
    sl_select(pg, oid)
    pg.keyboard.press("Enter")
    pg.wait_for_timeout(200)
    pg.fill("#sl-textedit", text)
    pg.keyboard.press("Control+Enter")
    pg.wait_for_timeout(250)


def reload_view(pg, view):
    pg.reload()
    pg.wait_for_timeout(900)
    if pg.query_selector(f"#app.view-{view}") is None:
        try:
            pg.click(f'[data-action="home:open:{view}"]')
            pg.wait_for_selector(f"#app.view-{view}", timeout=8000)
            pg.wait_for_timeout(450)
        except Exception:
            pass


with sync_playwright() as pw:
    # =====================================================================
    # WRITER
    # =====================================================================
    b, ctx, pg, errs = launch(pw, 1280, 800)
    pg.set_default_timeout(9000)
    home(pg, base=os.environ.get("BASE", "http://localhost:3000/") + "?v=o10probe")
    pg.click('[data-action="home:new:writer"]')
    pg.wait_for_selector("#app.view-writer", timeout=10000)
    pg.wait_for_timeout(450)

    # --- Satzspiegel ---
    act(pg, "writer:tab:layout")
    act(pg, "writer:page-setup", 350)
    dlg = rect(pg, "#w-ps-dialog")
    check("W-Satzspiegel: Fenster öffnet, ein Dialog, ganz im Fenster", dlg is not None and inside(dlg) and modals_open(pg) == 1, [dlg, modals_open(pg)])
    check("W-Satzspiegel: Felder vorhanden (Format, Ausrichtung, Ränder, Bundsteg, Spiegel, Kopf/Fuß)", pg.locator("#w-ps-format").count() == 1 and pg.locator("#w-ps-orient").count() == 1 and pg.locator("#w-ps-mirror").count() == 1 and pg.locator("#w-ps-gutter").count() == 1 and pg.locator("#w-ps-header").count() == 1)
    # Standard wiederherstellen und prüfen
    act(pg, "writer:ps:default", 350)
    std_vals = {k: pg.input_value(f"#w-ps-{k}") for k in ["top", "bottom", "left", "right", "gutter", "header", "footer"]}
    check("W-Satzspiegel: „Standard wiederherstellen“ setzt 2,5 cm rundum, Bundsteg 0, Kopf/Fuß 1,27", all(float(std_vals[k]) == v for k, v in {"top": 2.5, "bottom": 2.5, "left": 2.5, "right": 2.5, "gutter": 0.0, "header": 1.27, "footer": 1.27}.items()), std_vals)
    # Buchlayout einstellen
    set_field(pg, "#w-ps-top", "3")
    set_field(pg, "#w-ps-bottom", "2")
    set_field(pg, "#w-ps-left", "3.5")
    set_field(pg, "#w-ps-right", "2")
    set_field(pg, "#w-ps-gutter", "0.6")
    pg.select_option("#w-ps-mirror", "1"); pg.wait_for_timeout(300)
    set_field(pg, "#w-ps-header", "1.8")
    set_field(pg, "#w-ps-footer", "1.3")
    pad = pg.evaluate("() => { const p = document.querySelector('#w-page .w-page') || document.querySelector('#w-page .w-sheet') || document.querySelector('#w-page'); return p ? getComputedStyle(p).padding : ''; }")
    check("W-Satzspiegel: Buchlayout wird sofort übernommen (Polsterung links 3,5 cm + 0,6 cm Bundsteg)", "154.93px" in pad or "154.9" in pad, pad)
    shot(pg, "01-writer-satzspiegel.png")
    act(pg, "writer:ps:close", 300)
    check("W-Satzspiegel: Schließen entfernt Dialog und Überlagerung", modals_open(pg) == 0 and pg.query_selector("#w-ps-dialog") is None, modals_open(pg))

    # --- Serienbrief: Empfängerliste mit 3 Empfängern ---
    act(pg, "writer:tab:sendungen")
    act(pg, "writer:rc:list", 350)
    rc = rect(pg, "#w-rc-dialog")
    check("W-Serienbrief: Empfängerliste öffnet, ein Dialog im Fenster", rc is not None and inside(rc) and modals_open(pg) == 1, [rc, modals_open(pg)])
    # genau 3 Zeilen herstellen
    for _ in range(10):
        n = pg.locator("#w-rc-dialog tbody tr input.rc-in").count() // 5
        if n >= 3:
            break
        act(pg, "writer:rc:add", 250)
    rows = pg.evaluate("() => [...document.querySelectorAll('#w-rc-dialog tbody tr')].map(tr => tr.querySelectorAll('input.rc-in').length)")
    recips = [
        ("Frau", "Erika Mustermann", "Hauptstraße 1", "10115", "Berlin"),
        ("Familie", "Petra Ohne-PLZ", "", "", "Köln"),
        ("Herr", "Max Beispiel", "Am Anger 7", "20095", "Hamburg"),
    ]
    for i, vals in enumerate(recips):
        for key, val in zip(["salutation", "name", "street", "plz", "city"], vals):
            pg.fill(f"#w-rc-{i}-{key}", val)
            pg.keyboard.press("Tab")
            pg.wait_for_timeout(60)
    pg.click('#w-rc-dialog [data-action="writer:rc:close"]'); pg.wait_for_timeout(350)
    check("W-Serienbrief: 3 Empfänger gespeichert, Dialog geschlossen", len(rows) == 3 and modals_open(pg) == 0, rows)

    # --- Vorlage mit Platzhaltern ---
    pg.click("#w-page .w-p"); pg.wait_for_timeout(150)
    pg.keyboard.press("Control+a"); pg.wait_for_timeout(100)
    pg.keyboard.press("Backspace"); pg.wait_for_timeout(150)
    for line in ["«Anrede»", "«Name»", "«Straße»", "«PLZ» «Ort»"]:
        pg.keyboard.insert_text(line)
        pg.keyboard.press("Enter")
        pg.wait_for_timeout(80)
    tpl = pg.inner_text("#w-page")
    check("W-Serienbrief: Vorlage enthält Platzhalter", all(x in tpl for x in ["«Anrede»", "«Name»", "«Straße»", "«PLZ» «Ort»"]), tpl[:120])

    # --- Fertig stellen ---
    act(pg, "writer:rc:finish", 450)
    bar = pg.inner_text(".w-merge-bar") if pg.query_selector(".w-merge-bar") else ""
    p1 = pg.inner_text("#w-page")
    check("W-Serienbrief: fertig gestellt, Empfänger 1 von 3, Werte ersetzt", "Empfänger 1 von 3" in bar and "Erika Mustermann" in bar and "Frau" in p1 and "Hauptstraße 1" in p1 and "10115 Berlin" in p1 and "«" not in p1, [bar, p1[:160]])
    shot(pg, "02-writer-serienbrief-fertig.png")
    pg.click('.w-merge-bar [data-action="writer:rc:next"]'); pg.wait_for_timeout(350)
    bar2 = pg.inner_text(".w-merge-bar") if pg.query_selector(".w-merge-bar") else ""
    p2 = pg.inner_text("#w-page")
    check("W-Serienbrief: Weiter ▶ zeigt Empfänger 2 von 3, leere Felder bleiben leer (kein undefined)", "Empfänger 2 von 3" in bar2 and "Petra Ohne-PLZ" in bar2 and "Familie" in p2 and "Köln" in p2 and "undefined" not in p2 and "«" not in p2, [bar2, p2[:160]])
    pg.click('.w-merge-bar [data-action="writer:rc:next"]'); pg.wait_for_timeout(350)
    bar3 = pg.inner_text(".w-merge-bar") if pg.query_selector(".w-merge-bar") else ""
    p3 = pg.inner_text("#w-page")
    check("W-Serienbrief: Weiter ▶ zeigt Empfänger 3 von 3, Max Beispiel", "Empfänger 3 von 3" in bar3 and "Max Beispiel" in bar3 and "Am Anger 7" in p3 and "20095 Hamburg" in p3, [bar3, p3[:160]])

    # --- Drucken (Serienbrief) ---
    pg.evaluate("() => { window.__prints = 0; window.print = () => { window.__prints += 1; }; }")
    act(pg, "writer:rc:print", 450)
    heads = pg.eval_on_selector_all("#print-root .pr-merge-head", "els => els.map(e => e.textContent.trim())")
    pp = rect(pg, "#print-root .print-preview")
    check("W-Serienbrief Drucken: Vorschau mit 3 Empfängerdokumenten, je eigener Kopf", len(heads) == 3 and "Empfänger 1 von 3: Erika Mustermann" in heads[0] and "Empfänger 2 von 3: Petra Ohne-PLZ" in heads[1] and "Empfänger 3 von 3: Max Beispiel" in heads[2] and pp is not None and inside(pp), heads)
    shot(pg, "03-writer-serienbrief-druck.png")
    pg.click('#print-root [data-action="print:go"]'); pg.wait_for_timeout(250)
    check("W-Serienbrief Drucken: Druckaufruf genau 1x", pg.evaluate("() => window.__prints") == 1, pg.evaluate("() => window.__prints"))
    pg.keyboard.press("Escape"); pg.wait_for_timeout(300)
    check("W-Serienbrief Drucken: Esc schließt Vorschau", pg.query_selector("#print-root .print-preview") is None)
    # zurück zur Vorlage
    act(pg, "writer:rc:exit", 350)
    back = pg.inner_text("#w-page")
    check("W-Serienbrief: „Zur Vorlage“ zeigt wieder Platzhalter, bearbeitbar", "«Anrede»" in back and "«Name»" in back and pg.get_attribute("#w-page", "contenteditable") == "true", back[:80])

    # --- Tabelle ---
    pg.click("#w-page .w-p"); pg.keyboard.press("Control+End"); pg.wait_for_timeout(120)
    pg.keyboard.press("Enter")
    act(pg, "writer:tab:insert")
    act(pg, "writer:table", 350)
    check("W-Tabelle: Dialog „Tabelle einfügen“ mit Vorgabe 3 x 3", pg.input_value("#modal-input") == "3 x 3" and modals_open(pg) >= 1, pg.input_value("#modal-input") if pg.query_selector("#modal-input") else None)
    pg.click('[data-action="modal:confirm"]'); pg.wait_for_timeout(500)
    tbl = pg.locator("#w-page table.w-table").first
    nrows0 = pg.locator("#w-page table.w-table").first.locator("tr").count()
    tbl.locator("td,th").first.click(); pg.wait_for_timeout(300)
    pg.keyboard.type("Artikel"); pg.wait_for_timeout(200)
    ctx_tab = pg.locator(".rtab.ctx")
    check("W-Tabelle: eingefügt (3 Zeilen), Kontextregister „Tabelle“ erscheint", pg.locator("#w-page table.w-table").count() >= 1 and nrows0 == 3 and ctx_tab.count() == 1 and ctx_tab.inner_text().strip() == "Tabelle", [nrows0, ctx_tab.inner_text() if ctx_tab.count() else "kein Tab"])
    ctx_tab.click(); pg.wait_for_timeout(300)
    act(pg, "writer:tbl:row-below", 350)
    nrows1 = pg.locator("#w-page table.w-table").first.locator("tr").count()
    check("W-Tabelle: „Zeile unten“ fügt eine Zeile ein (3 → 4)", nrows1 == 4, nrows1)
    shot(pg, "04-writer-tabelle.png")

    # --- Bild mit Umbruch: Bild an den Anfang eines neuen Absatzes setzen, Text folgt dahinter ---
    pg.click("#w-page .w-p"); pg.keyboard.press("Control+End"); pg.wait_for_timeout(150)
    pg.keyboard.press("Enter")
    pg.set_input_files("#image-input", IMG)
    pg.wait_for_timeout(1000)
    ib = pg.locator("#w-page .w-imgwrap").bounding_box()
    pg.mouse.click(ib["x"] + ib["width"] + 40, ib["y"] + 30); pg.wait_for_timeout(200)
    pg.keyboard.insert_text("Text neben dem Bild: Dieser Absatz läuft um das Bild herum und zeigt den Umbruch im Satzspiegel. " * 3)
    pg.wait_for_timeout(300)
    has_img = pg.locator("#w-page .w-img").count() == 1
    pg.mouse.click(ib["x"] + ib["width"] / 2, ib["y"] + ib["height"] / 2); pg.wait_for_timeout(300)
    pg.click('[data-action="writer:tab:insert"]'); pg.wait_for_timeout(200)
    tab_bild = pg.locator(".rtab.ctx")
    if tab_bild.count() == 1 and tab_bild.inner_text().strip() == "Bild":
        tab_bild.click(); pg.wait_for_timeout(350)
    pg.select_option("#w-img-wrap", "squareLeft"); pg.wait_for_timeout(400)
    wcls = pg.evaluate("() => { const w = document.querySelector('#w-page .w-imgwrap'); return w ? {cls: w.className, float: getComputedStyle(w).float, wrap: (w.querySelector('img.w-img')||{}).getAttribute ? w.querySelector('img.w-img').getAttribute('data-wrap') : ''} : null; }")
    check("W-Bild: eingefügt, „Quadrat links“ gesetzt, Text läuft neben dem Bild", has_img and wcls is not None and "wrap-left" in wcls["cls"] and wcls["float"] == "left" and wcls["wrap"] == "squareLeft" and "läuft um das Bild herum" in pg.inner_text("#w-page"), wcls)
    pg.wait_for_timeout(4200)
    shot(pg, "05-writer-bild-umbruch.png")
    pg.keyboard.press("Escape"); pg.wait_for_timeout(250)

    # --- Neuladen Writer ---
    reload_view(pg, "writer")
    page_txt = pg.inner_text("#w-page")
    has_tbl = pg.locator("#w-page table.w-table").count() >= 1
    has_img2 = pg.locator("#w-page .w-img").count() == 1
    pad2 = pg.evaluate("() => { const p = document.querySelector('#w-page .w-page') || document.querySelector('#w-page .w-sheet') || document.querySelector('#w-page'); return p ? getComputedStyle(p).padding : ''; }")
    check("W-Neuladen: Text, Tabelle, Bild und Satzspiegel kommen aus dem Entwurf zurück", "«Anrede»" in page_txt and has_tbl and has_img2 and ("154.93px" in pad2 or "154.9" in pad2), [has_tbl, has_img2, pad2])
    check("W keine JS-/Konsolenfehler", len(errs) == 0, errs[:3])
    summary("Gesamtprobe Writer"); RESULTS.clear(); b.close()

    # =====================================================================
    # CALC
    # =====================================================================
    b, ctx, pg, errs = launch(pw, 1280, 800)
    pg.set_default_timeout(9000)
    home(pg, base=os.environ.get("BASE", "http://localhost:3000/") + "?v=o10probe")
    pg.click('[data-action="home:new:calc"]')
    pg.wait_for_selector("#app.view-calc", timeout=10000)
    pg.wait_for_timeout(450)
    data = [
        ("Monat", "Produkt", "Umsatz"),
        ("Jan", "A", "10"), ("Jan", "B", "20"),
        ("Feb", "A", "15"), ("Feb", "B", "5"),
        ("Mär", "A", "8"),
    ]
    for r, row in enumerate(data, start=1):
        for c, val in enumerate(row, start=1):
            put(pg, r, c, val)

    # --- Diagramm erzeugen und bearbeiten ---
    cell(pg, 1, 1).click(); pg.wait_for_timeout(100)
    cell(pg, 6, 3).click(modifiers=["Shift"]); pg.wait_for_timeout(150)
    act(pg, "calc:tab:insert")
    act(pg, "calc:chart", 500)
    chart0 = pg.locator(".calc-chart-box").count()
    panel = pg.locator("#calc-chart-panel")
    check("C-Diagramm: aus A1:C6 erzeugt, Panel „Diagramm bearbeiten“ offen", chart0 == 1 and panel.count() == 1 and panel.is_visible(), [chart0, panel.count()])
    set_field(pg, "#calc-chart-title", "Umsatz je Monat")
    pg.select_option("#calc-chart-kind", "line"); pg.wait_for_timeout(400)
    kind_txt = pg.inner_text(".calc-chart-box") if pg.query_selector(".calc-chart-box") else ""
    svg_line = pg.locator(".calc-chart-box svg polyline, .calc-chart-box svg path").count()
    set_field(pg, "#calc-chart-xtitle", "Monat")
    set_field(pg, "#calc-chart-ytitle", "Euro")
    pg.select_option('[data-field="calc-chart:labels"]', "1"); pg.wait_for_timeout(350)
    chart_state = pg.evaluate("() => { const b = document.querySelector('.calc-chart-box'); if (!b) return null; const svg = b.querySelector('svg'); return {txt: b.innerText + ' ' + (svg ? svg.textContent : ''), svg: !!svg}; }")
    check("C-Diagramm: Titel, Art „Linien“, Achsentitel und Datenbeschriftungen wirken", "Linien" in kind_txt and "Liniendiagramm" not in kind_txt and svg_line >= 1 and "Monat" in chart_state["txt"] and "Euro" in chart_state["txt"] and "10" in chart_state["txt"] and pg.input_value("#calc-chart-title") == "Umsatz je Monat", [kind_txt[:65], svg_line, chart_state and chart_state["txt"][-100:]])
    shot(pg, "06-calc-diagramm.png")
    # Diagramm zur Seite ziehen, damit die Zellen A1:C6 wieder frei sind.
    hb = pg.locator(".calc-chart-box .calc-chart-head").bounding_box()
    pg.mouse.move(hb["x"] + 30, hb["y"] + hb["height"] / 2)
    pg.mouse.down()
    pg.mouse.move(hb["x"] + 30 + 480, hb["y"] + hb["height"] / 2 + 50, steps=8)
    pg.mouse.up()
    pg.wait_for_timeout(350)

    # --- Pivot erzeugen ---
    cell(pg, 1, 1).click(); pg.wait_for_timeout(100)
    cell(pg, 6, 3).click(modifiers=["Shift"]); pg.wait_for_timeout(150)
    act(pg, "calc:tab:data")
    act(pg, "calc:pivot", 400)
    pv = rect(pg, "#pv-dialog")
    check("C-Pivot: Dialog öffnet, ein Dialog im Fenster", pv is not None and inside(pv) and modals_open(pg) == 1, [pv, modals_open(pg)])
    set_field(pg, "#pv-range", "A1:C6")
    sel = {k: pg.input_value(f"#pv-{k}") for k in ["row", "col", "val", "agg"]}
    opts = pg.eval_on_selector_all("#pv-row option", "els => els.map(e => e.textContent.trim())")
    check("C-Pivot: Kopfzeile erkannt, Vorauswahl Monat/Produkt/Umsatz/Summe", sel == {"row": "Monat", "col": "Produkt", "val": "Umsatz", "agg": "sum"} and opts == ["Monat", "Produkt", "Umsatz"], [sel, opts])
    shot(pg, "07-calc-pivot-dialog.png")
    pg.click('#pv-dialog [data-action="calc:pivot:ok"]'); pg.wait_for_timeout(550)
    sc = pg.query_selector("#calc-scroll")
    if sc:
        sc.evaluate("e => { e.scrollTop = 0; e.scrollLeft = 0; e.dispatchEvent(new Event('scroll')); }")
    pg.wait_for_timeout(250)
    tabs = pg.eval_on_selector_all(".sheet-tab", "els => els.map(e => e.textContent.trim())")
    active = pg.evaluate("() => { const e = document.querySelector('.sheet-tab.active'); return e ? e.textContent.trim() : null; }")
    pv_cells = {(r, c): ctext(pg, r, c) for r in range(2, 7) for c in range(1, 5)}
    pv_ok = tabs == ["Tabelle1", "Pivot"] and active == "Pivot" and pv_cells[(2, 1)] == "Monat \\ Produkt" and pv_cells[(3, 1)] == "Jan" and pv_cells[(3, 2)] == "10" and pv_cells[(3, 3)] == "20" and pv_cells[(3, 4)] == "30" and pv_cells[(4, 2)] == "15" and pv_cells[(4, 4)] == "20" and pv_cells[(5, 2)] == "8" and pv_cells[(5, 3)] == "" and pv_cells[(5, 4)] == "8" and pv_cells[(6, 1)] == "Summe" and pv_cells[(6, 2)] == "33" and pv_cells[(6, 3)] == "25" and pv_cells[(6, 4)] == "58"
    check("C-Pivot: Blatt „Pivot“ aktiv mit Werten, Summenspalte/-zeile und Gesamt 58", pv_ok, [tabs, active, pv_cells])
    check("C-Pivot: Leiste mit Quelle/Bereich und Knöpfen Aktualisieren/Zurück zur Quelle", pg.locator("#calc-pivot-bar").count() == 1 and pg.locator('#calc-pivot-bar [data-action="calc:pivot:refresh"]').count() == 1 and pg.locator('#calc-pivot-bar [data-action="calc:pivot:source"]').count() == 1)
    shot(pg, "08-calc-pivot.png")

    # --- Pivot aktualisieren ---
    act(pg, "calc:pivot:source", 450)
    active_src = pg.evaluate("() => { const e = document.querySelector('.sheet-tab.active'); return e ? e.textContent.trim() : null; }")
    nb = pg.input_value("#calc-namebox") if pg.query_selector("#calc-namebox") else ""
    check("C-Pivot: „Zurück zur Quelle“ wechselt zu Tabelle1 und markiert A1:C6", active_src == "Tabelle1" and nb == "A1:C6", [active_src, nb])
    put(pg, 3, 3, "30")
    pg.evaluate("() => { const t = [...document.querySelectorAll('.sheet-tab')].find(e => e.textContent.trim() === 'Pivot'); if (t) t.click(); }")
    pg.wait_for_timeout(350)
    act(pg, "calc:pivot:refresh", 500)
    if sc:
        sc.evaluate("e => { e.scrollTop = 0; e.scrollLeft = 0; e.dispatchEvent(new Event('scroll')); }")
    pg.wait_for_timeout(220)
    jb = ctext(pg, 3, 3)
    jt = ctext(pg, 3, 4)
    bt = ctext(pg, 6, 3)
    gt = ctext(pg, 6, 4)
    check("C-Pivot: Aktualisieren rechnet neu (Jan/B 30, Zeile 40, Spalte B 35, Gesamt 68)", (jb, jt, bt, gt) == ("30", "40", "35", "68"), [jb, jt, bt, gt])
    toast_txt = toast(pg)
    check("C-Pivot: Toast meldet Aktualisierung mit 5 Datensätzen und Gesamt 68", "aktualisiert" in toast_txt and "5 Datensätze" in toast_txt and "Gesamt 68" in toast_txt and "Datensatz/Datensätze" not in toast_txt, toast_txt)

    # --- Text in Spalten ---
    pg.evaluate("() => { const t = [...document.querySelectorAll('.sheet-tab')].find(e => e.textContent.trim() === 'Tabelle1'); if (t) t.click(); }")
    pg.wait_for_timeout(350)
    put(pg, 2, 5, "Rot;Blau;Grün")
    cell(pg, 2, 5).click(); pg.wait_for_timeout(150)
    act(pg, "calc:tab:data")
    act(pg, "calc:textcols", 400)
    tc = rect(pg, "#tc-dialog")
    check("C-Text in Spalten: Dialog öffnet mit Vorschau, ein Dialog im Fenster", tc is not None and inside(tc) and modals_open(pg) == 1 and pg.locator("#tc-preview").count() == 1, [tc, modals_open(pg)])
    pg.click('#tc-dialog [data-action="calc:tc:ok"]'); pg.wait_for_timeout(450)
    split = (ctext(pg, 2, 5), ctext(pg, 2, 6), ctext(pg, 2, 7))
    check("C-Text in Spalten: Zelle E2 in drei Spalten aufgeteilt, Dialog schließt", split == ("Rot", "Blau", "Grün") and pg.query_selector("#tc-dialog") is None and modals_open(pg) == 0, split)

    # --- Datenbalken ---
    cell(pg, 2, 3).click(); pg.wait_for_timeout(100)
    cell(pg, 6, 3).click(modifiers=["Shift"]); pg.wait_for_timeout(150)
    act(pg, "calc:tab:start")
    act(pg, "calc:cf", 400)
    pg.select_option("#cf-kind", "dataBar"); pg.wait_for_timeout(250)
    cf_rect = rect(pg, "#cf-dialog")
    add_btn = '[data-action="calc:cf:add"]'
    if pg.locator(add_btn).count():
        pg.click(add_btn); pg.wait_for_timeout(400)
    bars = pg.locator("#calc-content .cf-bar").count()
    check("C-Datenbalken: Regel über Dialog angelegt, Balken in den Zellen sichtbar", cf_rect is not None and inside(cf_rect) and bars >= 1, [cf_rect, bars, toast(pg)])
    shot(pg, "09-calc-datenbalken.png")
    close_btn = '#cf-dialog [data-action="calc:cf:close"]'
    if pg.locator(close_btn).count():
        pg.click(close_btn); pg.wait_for_timeout(300)

    # --- Neuladen Calc ---
    reload_view(pg, "calc")
    tabs2 = pg.eval_on_selector_all(".sheet-tab", "els => els.map(e => e.textContent.trim())")
    # ggf. wieder auf Pivot wechseln und Werte prüfen, sonst Tabelle1
    pg.evaluate("() => { const t = [...document.querySelectorAll('.sheet-tab')].find(e => e.textContent.trim() === 'Pivot'); if (t) t.click(); }")
    pg.wait_for_timeout(350)
    if pg.query_selector("#calc-scroll"):
        pg.query_selector("#calc-scroll").evaluate("e => { e.scrollTop = 0; e.scrollLeft = 0; e.dispatchEvent(new Event('scroll')); }")
    pg.wait_for_timeout(220)
    g_after = ctext(pg, 6, 4)
    chart_after = pg.locator(".calc-chart-box").count() if pg.evaluate("() => { const e = document.querySelector('.sheet-tab.active'); return e ? e.textContent.trim() : ''; }") == "Tabelle1" else -1
    if chart_after < 0:
        pg.evaluate("() => { const t = [...document.querySelectorAll('.sheet-tab')].find(e => e.textContent.trim() === 'Tabelle1'); if (t) t.click(); }")
        pg.wait_for_timeout(350)
        chart_after = pg.locator(".calc-chart-box").count()
    bars_after = pg.evaluate("async () => { const t = [...document.querySelectorAll('.sheet-tab')].find(e => e.textContent.trim() === 'Tabelle1'); if (t) t.click(); return true; }")
    pg.wait_for_timeout(350)
    bars_after = pg.locator("#calc-content .cf-bar").count()
    split_after = (ctext(pg, 2, 5), ctext(pg, 2, 6), ctext(pg, 2, 7))
    check("C-Neuladen: Blätter (Pivot), Diagramm, Datenbalken, Text in Spalten und Pivot-Werte 68 zurück", tabs2 == ["Tabelle1", "Pivot"] and g_after == "68" and chart_after == 1 and bars_after >= 1 and split_after == ("Rot", "Blau", "Grün"), [tabs2, g_after, chart_after, bars_after, split_after])
    check("C keine JS-/Konsolenfehler", len(errs) == 0, errs[:3])
    summary("Gesamtprobe Calc"); RESULTS.clear(); b.close()

    # =====================================================================
    # SLIDES
    # =====================================================================
    b, ctx, pg, errs = launch(pw, 1280, 800)
    pg.set_default_timeout(9000)
    home(pg, base=os.environ.get("BASE", "http://localhost:3000/") + "?v=o10probe")
    pg.click('[data-action="home:new:slides"]')
    pg.wait_for_selector("#app.view-slides", timeout=10000)
    pg.wait_for_timeout(450)
    o = sl_objs(pg)
    sl_edit(pg, o[0]["id"], "Gesamtprobe O10")
    if len(o) > 1:
        sl_edit(pg, o[1]["id"], "Writer, Calc, Slides im Zusammenhang")
    pg.click(".sl-stage", position={"x": 8, "y": 8}); pg.wait_for_timeout(150)
    notes = ["Begrüßung: Thema und Ablauf nennen.", "Zwei Beispiele zeigen; Publikum fragen.", "Abschluss: Danke sagen, nächste Schritte nennen."]
    pg.fill("#sl-notes", notes[0]); pg.wait_for_timeout(150); pg.keyboard.press("Tab"); pg.wait_for_timeout(220)
    for i in (1, 2):
        act(pg, "slides:slide:new", 400)
        o2 = sl_objs(pg)
        if o2:
            sl_edit(pg, o2[0]["id"], ("Zweite Folie: Beispiele" if i == 1 else "Dritte Folie: Abschluss"))
        pg.click(".sl-stage", position={"x": 8, "y": 8}); pg.wait_for_timeout(150)
        pg.fill("#sl-notes", notes[i]); pg.wait_for_timeout(150); pg.keyboard.press("Tab"); pg.wait_for_timeout(220)
    thumbs = pg.locator(".sl-thumb-wrap").count()
    check("S-Anlegen: 3 Folien mit Notizen angelegt", thumbs == 3 and "Begrüßung" in (pg.evaluate("() => Object.values(localStorage).join(' ')")), thumbs)
    shot(pg, "10-slides-notizen.png")

    # --- Folienmaster ändern ---
    act(pg, "slides:tab:view")
    act(pg, "slides:master:open", 400)
    md = rect(pg, "#sl-master-dialog")
    check("S-Master: Fenster „Folienmaster“ öffnet, ein Dialog im Fenster", md is not None and inside(md) and modals_open(pg) == 1, [md, modals_open(pg)])
    set_field(pg, "#sl-master-bg-color", "#eef2ff")
    pg.select_option("#sl-master-title-font", "Georgia"); pg.wait_for_timeout(300)
    set_field(pg, "#sl-master-title-color", "#112233")
    set_field(pg, "#sl-master-title-x", "120")
    set_field(pg, "#sl-master-title-y", "40")
    set_field(pg, "#sl-master-title-w", "720")
    set_field(pg, "#sl-master-title-h", "100")
    pg.select_option("#sl-master-body-font", "Verdana"); pg.wait_for_timeout(300)
    set_field(pg, "#sl-master-body-color", "#334455")
    set_field(pg, "#sl-master-body-x", "120")
    set_field(pg, "#sl-master-body-y", "180")
    set_field(pg, "#sl-master-body-w", "720")
    set_field(pg, "#sl-master-body-h", "300")
    mvals = {k: pg.input_value(f"#sl-master-{k}") for k in ["bg-color", "title-font", "title-color", "title-x", "title-y", "title-w", "title-h", "body-font", "body-color", "body-x", "body-y", "body-w", "body-h"]}
    canvas = pg.evaluate("""() => { const c = document.querySelector('#sl-canvas'); const objs = c ? [...c.querySelectorAll('.sl-obj')] : []; const cs = c ? getComputedStyle(c) : null; return {bg: cs ? (cs.backgroundColor || cs.background) : '', html: objs.map(o => o.innerHTML).join(' '), count: objs.length}; }""")
    ok_m = mvals["title-font"] == "Georgia" and mvals["body-font"] == "Verdana" and mvals["title-x"] == "120" and mvals["title-w"] == "720" and mvals["body-h"] == "300" and ("238, 242, 255" in canvas["bg"] or "rgb(238, 242, 255)" in canvas["bg"]) and ("font-family:Georgia" in canvas["html"] or "Georgia" in canvas["html"]) and ("font-family:Verdana" in canvas["html"] or "Verdana" in canvas["html"])
    check("S-Master: Werte geändert und sofort auf der Folie sichtbar (Hintergrund, Georgia/Verdana, Platzhalter)", ok_m, [mvals, canvas["bg"], ("Georgia" in canvas["html"]), ("Verdana" in canvas["html"])])
    shot(pg, "11-slides-master.png")
    pg.click('#sl-master-dialog [data-action="slides:master:close"]'); pg.wait_for_timeout(350)
    check("S-Master: Schließen entfernt Fenster und Überlagerung", modals_open(pg) == 0 and pg.query_selector("#sl-master-dialog") is None, modals_open(pg))

    # --- Zeitachse setzen und abspielen ---
    pg.locator(".sl-thumb-wrap").first.click(); pg.wait_for_timeout(350)
    act(pg, "slides:anim:panel", 400)
    tl = pg.locator("#sl-timeline")
    check("S-Zeitachse: Bereich „Animation“ öffnet mit Zeilen je Objekt", tl.count() == 1 and tl.is_visible() and pg.locator(".sl-tl-row").count() >= 1, pg.locator(".sl-tl-row").count())
    empty_adds = pg.eval_on_selector_all('.sl-tl-row.sl-tl-empty select', "els => els.map(e => e.getAttribute('data-field'))")
    # Effekte über die leeren Zeilen anlegen: Objekt 1 Einblenden, Objekt 2 Von links hereingleiten.
    for add_field, effect in zip(empty_adds[:2], ["fade-in", "fly-left"]):
        pg.select_option(f'[data-field="{add_field}"]', effect); pg.wait_for_timeout(400)
    rows_n = pg.locator(".sl-tl-row:not(.sl-tl-empty)").count()
    if rows_n >= 1:
        pg.select_option('[data-field="sl-tl:trigger:0"]', "click"); pg.wait_for_timeout(250)
        set_field(pg, '[data-field="sl-tl:dur:0"]', "2.5")
        set_field(pg, '[data-field="sl-tl:delay:0"]', "0.5")
    if rows_n >= 2:
        pg.select_option('[data-field="sl-tl:trigger:1"]', "after"); pg.wait_for_timeout(250)
        set_field(pg, '[data-field="sl-tl:dur:1"]', "1.5")
        set_field(pg, '[data-field="sl-tl:delay:1"]', "0.2")
    tl_txt = pg.inner_text("#sl-timeline") if pg.query_selector("#sl-timeline") else ""
    bars_info = pg.evaluate("() => [...document.querySelectorAll('.sl-tl-bar')].map(e => ({style: e.getAttribute('style'), label: e.textContent.trim()}))")
    stored = pg.evaluate("() => localStorage.getItem('strudel.slides.draft') || Object.values(localStorage).join(' ')")
    dur0 = pg.input_value('[data-field="sl-tl:dur:0"]') if pg.locator('[data-field="sl-tl:dur:0"]').count() else ""
    check("S-Zeitachse: 2 Animationen angelegt, Effekt, Startart, Dauer und Verzögerung gesetzt, Balken und Entwurf folgen", rows_n == 2 and "Einblenden" in tl_txt and "Von links hereingleiten" in tl_txt and "Nach vorheriger" in tl_txt and len(bars_info) >= 2 and dur0 == "2.5" and "fade-in" in stored and "fly-left" in stored and "2500" in stored and "500" in stored, [rows_n, tl_txt[:180], bars_info[:2], stored[:200]])
    act(pg, "slides:anim:play", 500)
    play_state = pg.evaluate("() => { const b = document.querySelector('#sl-canvas')?.innerText || ''; const tl = document.querySelector('#sl-timeline')?.innerText || ''; return {badge: /Animationsvorschau läuft/.test(b), running: /Vorschau läuft/.test(tl), canvasCls: (document.querySelector('#sl-canvas')?.className||'')}; }")
    shot(pg, "12-slides-zeitachse.png")
    check("S-Zeitachse: „Abspielen“ startet die Vorschau (Hinweis sichtbar)", play_state["badge"] and play_state["running"], play_state)
    pg.wait_for_timeout(300)
    act(pg, "slides:anim:stop", 400)
    stop_state = pg.evaluate("() => { const b = document.querySelector('#sl-canvas')?.innerText || ''; const tl = document.querySelector('#sl-timeline')?.innerText || ''; return {badge: /Animationsvorschau läuft/.test(b), running: /Vorschau läuft/.test(tl)}; }")
    check("S-Zeitachse: „Stopp“ beendet die Vorschau", not stop_state["badge"] and not stop_state["running"], stop_state)

    # --- Handzettel 2 und 6, Notizen ---
    pg.select_option("#sl-handout-n", "2"); pg.wait_for_timeout(300)
    act(pg, "slides:print:mode:handout", 450)
    pp2 = pg.query_selector("#print-root .print-preview")
    pages2 = pg.locator("#print-root .pr-page.pr-handout").count()
    cells2 = pg.locator("#print-root .pr-ho-cell").count()
    nums2 = pg.eval_on_selector_all("#print-root .pr-ho-num", "els => els.map(e => e.textContent.trim())")
    foot2 = pg.inner_text("#print-root .pp-doc") if pp2 else ""
    check("S-Handzettel 2: Vorschau mit 2 Seiten (2+1), Foliennummern, Fuß „2 Folie(n) pro Seite“", pp2 is not None and pages2 == 2 and cells2 == 4 and nums2 == ["Folie 1", "Folie 2", "Folie 3"] and "Handzettel · 2 Folie(n) pro Seite" in foot2, [pages2, cells2, nums2, foot2[-120:]])
    shot(pg, "13-slides-handzettel-2.png")
    # in der Vorschau auf 6 umstellen
    pg.select_option("#pp-handout-n", "6"); pg.wait_for_timeout(450)
    pages6 = pg.locator("#print-root .pr-page.pr-handout").count()
    cells6 = pg.locator("#print-root .pr-ho-cell").count()
    filled6 = pg.locator("#print-root .pr-ho-cell .pr-slide, #print-root .pr-ho-cell .pr-ho-cell").count()
    nums6 = pg.eval_on_selector_all("#print-root .pr-ho-num", "els => els.map(e => e.textContent.trim())")
    foot6 = pg.inner_text("#print-root .pp-doc") if pg.query_selector("#print-root .pp-doc") else ""
    check("S-Handzettel 6: in der Vorschau umgestellt auf 1 Seite mit 6 Plätzen, 3 Folien, Fuß „6 Folie(n) pro Seite“", pages6 == 1 and cells6 == 6 and nums6 == ["Folie 1", "Folie 2", "Folie 3"] and "Handzettel · 6 Folie(n) pro Seite" in foot6, [pages6, cells6, nums6, foot6[-120:]])
    shot(pg, "14-slides-handzettel-6.png")
    pg.click('#print-root [data-action="print:slides:mode:notes"]'); pg.wait_for_timeout(450)
    pagesn = pg.locator("#print-root .pr-notes-page").count()
    nt = pg.inner_text("#print-root .pp-doc") if pg.query_selector("#print-root .pp-doc") else ""
    check("S-Notizen: Druckvorschau mit 3 Hochformat-Seiten und allen Notiztexten", pagesn == 3 and pg.locator("#print-root .pr-page.pr-portrait").count() == 3 and "Begrüßung: Thema und Ablauf nennen." in nt and "Zwei Beispiele zeigen; Publikum fragen." in nt and "Abschluss: Danke sagen, nächste Schritte nennen." in nt and "Folie 1 / 3" in nt, [pagesn, nt[:120]])
    shot(pg, "15-slides-notizen-druck.png")
    pg.click('#print-root [data-action="print:close"]'); pg.wait_for_timeout(350)
    check("S-Druckvorschau: Schließen entfernt Vorschau", pg.query_selector("#print-root .print-preview") is None)

    # --- Neuladen Slides ---
    reload_view(pg, "slides")
    th2 = pg.locator(".sl-thumb-wrap").count()
    bg2 = pg.evaluate("() => { const c = document.querySelector('#sl-canvas'); return c ? getComputedStyle(c).backgroundColor : ''; }")
    notes_ok = True
    # Folie 1 auswählen und Notiz prüfen
    if pg.locator(".sl-thumb-wrap").count():
        pg.locator(".sl-thumb-wrap").first.click(); pg.wait_for_timeout(300)
    note_after = pg.input_value("#sl-notes") if pg.query_selector("#sl-notes") else ""
    check("S-Neuladen: 3 Folien, Master-Hintergrund und Notizen zurück", th2 == 3 and ("238, 242, 255" in bg2 or "rgb(238, 242, 255)" in bg2) and "Begrüßung" in note_after, [th2, bg2, note_after[:50]])
    check("S keine JS-/Konsolenfehler", len(errs) == 0, errs[:3])
    summary("Gesamtprobe Slides"); RESULTS.clear(); b.close()

    fails = [r for r in RESULTS if not r[1]]
    print("GESAMTPROBE FERTIG", flush=True)
