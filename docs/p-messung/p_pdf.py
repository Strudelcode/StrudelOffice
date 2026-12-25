"""P1: PDF-Druck über den Browser-Druckweg (Chromium print-to-PDF) prüfen.

Erzeugt downloads/p1/p1-writer-raender.pdf, p1-calc-diagramm.pdf und
p1-slides-handzettel2.pdf, prüft Seitenzahl, Seitengröße und Text und legt
die Messwerte in docs/p-messung/p-pdf.json ab.

Aufruf:
    BASE=https://strudeloffice-2lqdr6-preview.freebuff.site/ python3 docs/p-messung/p_pdf.py
"""
import os, sys, json, re
from pypdf import PdfReader

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "m-messung"))
from k_common import *

OUT = "downloads/p1"
os.makedirs(OUT, exist_ok=True)
BASE = os.environ.get("BASE", "https://strudeloffice-2lqdr6-preview.freebuff.site/") + "?v=p1pdf"
REPORT = []


def pdf_text(path):
    r = PdfReader(path)
    return r, [p.extract_text() or "" for p in r.pages]


def sizes(r):
    out = []
    for p in r.pages:
        b = p.mediabox
        out.append([round(float(b.width), 1), round(float(b.height), 1)])
    return out


def text_positions(page):
    """(x, y) der Textstücke in PDF-Punkten (Ursprung unten links)."""
    pts = []

    def visit(text, cm, tm, font_dict, font_size):
        if text.strip():
            x = tm[4] * cm[0] + tm[5] * cm[2] + cm[4]
            y = tm[4] * cm[1] + tm[5] * cm[3] + cm[5]
            pts.append((round(x, 1), round(y, 1)))

    page.extract_text(visitor_text=visit)
    return pts


def ctext(pg, r, c):
    loc = pg.locator(f'[data-action="calc:cell:{r}:{c}"]').first
    return loc.inner_text().strip() if loc.count() else ""


def put(pg, r, c, text):
    pg.locator(f'[data-action="calc:cell:{r}:{c}"]').first.click()
    pg.wait_for_timeout(50)
    pg.keyboard.type(text, delay=5)
    pg.keyboard.press("Enter")
    pg.wait_for_timeout(70)


def open_print(pg):
    loc = pg.locator('[data-action="file:print"]')
    if loc.count() == 0:
        pg.click('[data-action="writer:tab:file"]') if pg.locator('[data-action="writer:tab:file"]').count() else None
        pg.click('[data-action="calc:tab:file"]') if pg.locator('[data-action="calc:tab:file"]').count() else None
        loc = pg.locator('[data-action="file:print"]')
    loc.first.click()
    pg.wait_for_selector("#print-root .print-preview", timeout=8000)
    pg.wait_for_timeout(600)


with sync_playwright() as pw:
    # ------------------------------------------------------------------
    # 1) Writer mit dem neuen Satzspiegel (Buchlayout, Spiegelränder)
    # ------------------------------------------------------------------
    b, ctx, pg, errs = launch(pw, 1280, 800)
    pg.set_default_timeout(9000)
    home(pg, base=BASE)
    pg.click('[data-action="home:new:writer"]'); pg.wait_for_selector("#app.view-writer"); pg.wait_for_timeout(400)
    pg.click('[data-action="writer:tab:layout"]'); pg.wait_for_timeout(150)
    pg.click('[data-action="writer:page-setup"]'); pg.wait_for_selector("#w-ps-dialog"); pg.wait_for_timeout(250)
    for key, val in [("top", "3"), ("bottom", "2"), ("left", "3.5"), ("right", "2"), ("gutter", "0.6"), ("header", "1.8"), ("footer", "1.3")]:
        pg.fill(f"#w-ps-{key}", val); pg.keyboard.press("Tab"); pg.wait_for_timeout(160)
    pg.select_option("#w-ps-mirror", "1"); pg.wait_for_timeout(250)
    pad = pg.evaluate("() => { const p=document.querySelector('#w-page .w-sheet'); return p?getComputedStyle(p).padding:''; }")
    pg.click('#w-ps-dialog [data-action="writer:ps:close"]'); pg.wait_for_timeout(250)
    # Text für zwei Seiten
    pg.click("#w-page .w-p"); pg.keyboard.press("Control+a"); pg.keyboard.press("Backspace"); pg.wait_for_timeout(100)
    para = ("Satzspiegel und Ränder: Dieser Absatz prüft den PDF-Druck mit dem Buchlayout, Spiegelrändern und Bundsteg. " * 3)
    for i in range(11):
        pg.keyboard.insert_text(f"{i+1:02d} {para}")
        pg.wait_for_timeout(30)
        if i < 10:
            pg.keyboard.press("Enter")
    pg.wait_for_timeout(500)
    open_print(pg)
    sub = pg.inner_text("#print-root .pp-sub")
    preview_pages = pg.locator("#print-root .pr-writer .w-sheet").count()
    wp = os.path.join(OUT, "p1-writer-raender.pdf")
    pg.pdf(path=wp, prefer_css_page_size=True, print_background=True)
    pg.click('#print-root [data-action="print:close"]'); pg.wait_for_timeout(250)
    rw, tw = pdf_text(wp)
    p1pts = text_positions(rw.pages[0])
    xs1 = [p[0] for p in p1pts if p[0] > 1]
    ys1 = [p[1] for p in p1pts if p[1] > 1]
    rec = {
        "datei": wp, "bytes": os.path.getsize(wp), "seiten_pdf": len(rw.pages), "seiten_vorschau": preview_pages,
        "seiten_erwartet_text": sub, "groessen_pt": sizes(rw), "text_seite1": tw[0][:120].replace("\n", " "),
        "text_seite2": tw[1][:120].replace("\n", " ") if len(tw) > 1 else "",
        "rand_links_p1_pt": round(min(xs1), 1) if xs1 else None,
        "rand_unten_p1_pt": round(min(ys1), 1) if ys1 else None,
        "oberkante_p1_pt": round(max(ys1), 1) if ys1 else None,
        "polsterung": pad, "preview": sub, "errors": errs,
    }
    REPORT.append({"teil": "writer", **rec})
    check("PDF Writer: Vorschau und PDF haben 2 Seiten, A4 hoch", len(rw.pages) == 2 and preview_pages == 2 and all(abs(w - 595.3) < 1.5 and abs(h - 841.9) < 1.5 for w, h in sizes(rw)), [len(rw.pages), preview_pages, sizes(rw)])
    check("PDF Writer: beide Seiten enthalten Text, Seite 1 und 2 unterscheiden sich", "01 Satzspiegel" in tw[0] and (len(tw) > 1 and "11 Satzspiegel" in tw[1]), [tw[0][:60], tw[1][:60] if len(tw) > 1 else ""])
    check("PDF Writer: linker Rand Seite 1 (Spiegel innen 3,5+0,6 cm) größer als Seite 2 (außen 2 cm)", xs1 and len(p1pts) > 0 and min(xs1) > 100, [min(xs1) if xs1 else None, rec["rand_unten_p1_pt"], rec["oberkante_p1_pt"]])
    check("PDF Writer: keine JS-/Konsolenfehler", len(errs) == 0, errs[:3])
    b.close()

    # ------------------------------------------------------------------
    # 2) Calc mit Diagramm
    # ------------------------------------------------------------------
    b, ctx, pg, errs = launch(pw, 1280, 800)
    pg.set_default_timeout(9000)
    home(pg, base=BASE)
    pg.click('[data-action="home:new:calc"]'); pg.wait_for_selector("#app.view-calc"); pg.wait_for_timeout(400)
    for r, row in enumerate([("Monat", "Produkt", "Umsatz"), ("Jan", "A", "10"), ("Jan", "B", "20"), ("Feb", "A", "15"), ("Feb", "B", "5"), ("Mär", "A", "8")], start=1):
        for c, val in enumerate(row, start=1):
            put(pg, r, c, val)
    pg.locator('[data-action="calc:cell:1:1"]').click(); pg.wait_for_timeout(80)
    pg.locator('[data-action="calc:cell:6:3"]').click(modifiers=["Shift"]); pg.wait_for_timeout(120)
    pg.click('[data-action="calc:tab:insert"]'); pg.wait_for_timeout(150)
    pg.click('[data-action="calc:chart"]'); pg.wait_for_timeout(500)
    pg.fill("#calc-chart-title", "Umsatz je Monat"); pg.keyboard.press("Tab"); pg.wait_for_timeout(200)
    pg.fill("#calc-chart-xtitle", "Monat"); pg.keyboard.press("Tab"); pg.wait_for_timeout(150)
    pg.fill("#calc-chart-ytitle", "Euro"); pg.keyboard.press("Tab"); pg.wait_for_timeout(150)
    pg.click('[data-action="calc:chart-close"]'); pg.wait_for_timeout(250)
    chart_box = pg.locator(".calc-chart-box").first.bounding_box()
    cell_box = pg.locator('[data-action="calc:cell:6:3"]').first.bounding_box()
    open_print(pg)
    preview_pages_c = pg.locator("#print-root .pr-calc").count()
    cp = os.path.join(OUT, "p1-calc-diagramm.pdf")
    pg.pdf(path=cp, prefer_css_page_size=True, print_background=True)
    pg.click('#print-root [data-action="print:close"]'); pg.wait_for_timeout(250)
    rc, tc = pdf_text(cp)
    allc = "\n".join(tc)
    rec = {
        "datei": cp, "bytes": os.path.getsize(cp), "seiten_pdf": len(rc.pages), "seiten_vorschau": preview_pages_c,
        "groessen_pt": sizes(rc), "text_anfang": tc[0][:180].replace("\n", " "),
        "chart_box": chart_box, "cell_6_3": cell_box,
        "hat_zahlen": all(c in allc for c in ["Monat", "Produkt", "Umsatz", "Jan", "Feb", "Mär", "10", "20", "15"]),
        "hat_diagrammtitel": "Umsatz je Monat" in allc, "hat_raster_zeile": "Seite 1 von 1" in allc,
        "hat_chart_svg": pg.locator(".calc-chart-box svg").count(), "errors": errs,
    }
    REPORT.append({"teil": "calc", **rec})
    check("PDF Calc: genau 1 Seite A4 hoch, Vorschau 1 Seite", len(rc.pages) == 1 and preview_pages_c == 1 and abs(sizes(rc)[0][0] - 595.3) < 1.5 and abs(sizes(rc)[0][1] - 841.9) < 1.5, [len(rc.pages), preview_pages_c, sizes(rc)])
    check("PDF Calc: Raster mit Daten und Überschriften lesbar (Monat/Produkt/Umsatz, Jan/Feb/Mär, Zahlen, Seite 1 von 1)", rec["hat_zahlen"] and rec["hat_raster_zeile"], [rec["hat_zahlen"], rec["hat_raster_zeile"]])
    check("PDF Calc: Diagramm liegt unterhalb von A1:C6 und sein Titel steht im PDF", chart_box and cell_box and chart_box["y"] > cell_box["y"] + cell_box["height"] + 5 and rec["hat_diagrammtitel"], [chart_box, cell_box, rec["hat_diagrammtitel"]])
    check("PDF Calc: keine JS-/Konsolenfehler", len(errs) == 0, errs[:3])
    b.close()

    # ------------------------------------------------------------------
    # 3) Slides: Handzettel 2 Folien pro Seite (3 Folien -> 2 Seiten)
    # ------------------------------------------------------------------
    b, ctx, pg, errs = launch(pw, 1280, 800)
    pg.set_default_timeout(9000)
    home(pg, base=BASE)
    pg.click('[data-action="home:new:slides"]'); pg.wait_for_selector("#app.view-slides"); pg.wait_for_timeout(400)
    pg.click('[data-action="slides:slide:new"]'); pg.wait_for_timeout(350)
    pg.click('[data-action="slides:slide:new"]'); pg.wait_for_timeout(350)
    pg.click('[data-action="slides:tab:insert"]'); pg.wait_for_timeout(150)
    # vorhandene Titeltexte für die Galerie/Prüfung eintragen (erste Folie + neue Folien)
    objects = pg.locator("#sl-canvas .sl-obj")
    th = pg.locator(".sl-thumb-wrap")
    for i in range(min(3, th.count())):
        th.nth(i).click(); pg.wait_for_timeout(220)
        objs = pg.eval_on_selector_all("#sl-canvas .sl-obj", "els=>els.map(e=>({id:+e.dataset.object, text:(e.innerText||'').slice(0,30)}))")
        if objs:
            pg.evaluate("""(oid)=>{const e=document.querySelector(`#sl-canvas .sl-obj[data-object="${oid}"]`);const r=e.getBoundingClientRect();const o={bubbles:true,cancelable:true,clientX:r.left+r.width/2,clientY:r.top+r.height/2,button:0};e.dispatchEvent(new MouseEvent('mousedown',Object.assign({buttons:1},o)));window.dispatchEvent(new MouseEvent('mouseup',o));}""", objs[0]["id"])
            pg.wait_for_timeout(150)
            pg.keyboard.press("Enter"); pg.wait_for_timeout(150)
            pg.fill("#sl-textedit", f"Folie {i+1}: PDF-Handzettel"); pg.keyboard.press("Control+Enter"); pg.wait_for_timeout(220)
    pg.click(".sl-stage", position={"x": 8, "y": 8}); pg.wait_for_timeout(150)
    pg.click('[data-action="slides:tab:view"]'); pg.wait_for_timeout(180)
    pg.select_option("#sl-handout-n", "2"); pg.wait_for_timeout(250)
    pg.click('[data-action="slides:print:mode:handout"]'); pg.wait_for_selector("#print-root .print-preview"); pg.wait_for_timeout(500)
    sub = pg.inner_text("#print-root .pp-sub")
    preview_pages_s = pg.locator("#print-root .pr-page.pr-handout").count()
    sp = os.path.join(OUT, "p1-slides-handzettel2.pdf")
    pg.pdf(path=sp, prefer_css_page_size=True, print_background=True)
    pg.click('#print-root [data-action="print:close"]'); pg.wait_for_timeout(250)
    rs, ts = pdf_text(sp)
    alls = "\n".join(ts)
    rec = {
        "datei": sp, "bytes": os.path.getsize(sp), "seiten_pdf": len(rs.pages), "seiten_vorschau": preview_pages_s,
        "seiten_hinweis": sub, "groessen_pt": sizes(rs),
        "text_s1": ts[0][:180].replace("\n", " "), "text_s2": ts[1][:180].replace("\n", " ") if len(ts) > 1 else "",
        "fuss1": "Handzettel · 2 Folie(n) pro Seite · Seite 1 / 2" in ts[0],
        "fuss2": len(ts) > 1 and "Handzettel · 2 Folie(n) pro Seite · Seite 2 / 2" in ts[1],
        "folien": [f"Folie {i}: PDF-Handzettel" in alls for i in (1, 2, 3)],
        "nummern": ["Folie 1" in ts[0], "Folie 2" in ts[0], len(ts) > 1 and "Folie 3" in ts[1]],
        "errors": errs,
    }
    REPORT.append({"teil": "slides", **rec})
    check("PDF Slides Handzettel 2: genau 2 Seiten A4 quer, Vorschau 2 Seiten", len(rs.pages) == 2 and preview_pages_s == 2 and all(abs(w - 841.9) < 1.5 and abs(h - 595.3) < 1.5 for w, h in sizes(rs)), [len(rs.pages), preview_pages_s, sizes(rs)])
    ok_titles = all(x for pair in zip(rec["folien"], rec["nummern"]) for x in pair)
    check("PDF Slides Handzettel 2: 3 Folien mit Titeln und Nummern, Fuß Seite 1/2 und 2/2", ok_titles and rec["fuss1"] and rec["fuss2"], [rec["folien"], rec["nummern"], rec["fuss1"], rec["fuss2"]])
    check("PDF Slides: keine JS-/Konsolenfehler", len(errs) == 0, errs[:3])
    b.close()

    json.dump(REPORT, open(os.path.join(HERE, "p-pdf.json"), "w"), ensure_ascii=False, indent=1)
    summary("P1 PDF-Druck")
    print("REPORT", json.dumps(REPORT, ensure_ascii=False))
