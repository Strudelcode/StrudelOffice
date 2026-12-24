import sys, os, re, json, zipfile
sys.path.insert(0, ".tmp")
from k_common import *
import docx as pydocx
import openpyxl
from pptx import Presentation as PptxPresentation
from pypdf import PdfReader

SHOTS = "shots"
PROBE = ".tmp/k-probe"
os.makedirs(PROBE, exist_ok=True)
os.makedirs(SHOTS, exist_ok=True)

def shot(pg, name):
    pg.screenshot(path=os.path.join(SHOTS, name))

def act(pg, a, wait=200):
    pg.click(f'[data-action="{a}"]')
    pg.wait_for_timeout(wait)

def pdf_text(pg, path, **kw):
    pg.emulate_media(media="print")
    pg.pdf(path=path, print_background=True, **kw)
    pg.emulate_media(media="screen")
    rd = PdfReader(path)
    txt = "\n".join((x.extract_text() or "") for x in rd.pages)
    return len(rd.pages), txt

with sync_playwright() as pw:
    # ======================================================== Writer (A–M)
    b, ctx, pg, errs = launch(pw, 1280, 800)
    home(pg); open_view(pg, "writer")
    pg.click(".w-p"); pg.keyboard.press("Control+End"); pg.wait_for_timeout(150)
    pg.keyboard.press("Enter"); pg.keyboard.insert_text("Gesamtprobe M: Writer legt an, speichert, öffnet, druckt.")
    pg.wait_for_timeout(300)
    pg.click('[data-action="writer:tab:draw"]'); pg.wait_for_timeout(250)
    act(pg, "writer:shape:rect", 350)
    # Suchen/Ersetzen aus Runde L weiterhin da
    pg.keyboard.press("Control+h"); pg.wait_for_timeout(300)
    pg.keyboard.type("Gesamtprobe"); pg.keyboard.press("Enter"); pg.wait_for_timeout(350)
    f_info = pg.inner_text("#w-find-info")
    pg.keyboard.press("Escape"); pg.wait_for_timeout(250)
    check("G-W Anlegen: Text + Form + Suche funktionieren", "Treffer 1 von" in f_info and pg.locator("#w-page .w-shape").count() == 1, [f_info, pg.locator("#w-page .w-shape").count()])
    saved_w = save_download(pg)
    d = pydocx.Document(saved_w)
    alltext = "\n".join(p.text for p in d.paragraphs)
    zx = "".join(zipfile.ZipFile(saved_w).read(n).decode() for n in zipfile.ZipFile(saved_w).namelist() if n.startswith("word/") and n.endswith(".xml"))
    check("G-W Export: .docx mit Text und Form", saved_w.endswith(".docx") and "Gesamtprobe M: Writer" in alltext and ("prst=" in zx or "wps:" in zx), [saved_w, "Gesamtprobe M: Writer" in alltext, "prst=" in zx])
    # Neu anlegen über die Startseite
    act(pg, "nav:home", 400)
    pg.wait_for_selector('[data-action="home:new:writer"]', timeout=5000)
    pg.click('[data-action="home:new:writer"]'); pg.wait_for_selector("#app.view-writer", timeout=8000); pg.wait_for_timeout(350)
    blank_ok = "Gesamtprobe M: Writer" not in pg.inner_text("#w-page")
    # Neu öffnen
    pg.set_input_files("#file-input", saved_w); pg.wait_for_timeout(1300)
    txt = pg.inner_text("#w-page")
    check("G-W Neu anlegen + Neu öffnen: leeres Dokument, dann Datei mit Text und Form", blank_ok and "Gesamtprobe M: Writer" in txt and pg.locator("#w-page .w-shape").count() >= 1 and pg.query_selector(".modal") is None, [blank_ok, pg.locator("#w-page .w-shape").count()])
    # Drucken
    pg.evaluate("() => { window.__prints = 0; window.print = () => { window.__prints += 1; }; }")
    pg.keyboard.press("Control+p"); pg.wait_for_selector("#print-root .print-preview", timeout=6000); pg.wait_for_timeout(250)
    pv = pg.locator("#print-root .pr-page, #print-root .pr-writer .w-sheet").count()
    psub = pg.inner_text("#print-root .pp-sub")
    pg.click('#print-root [data-action="print:go"]'); pg.wait_for_timeout(250)
    printed = pg.evaluate("() => window.__prints")
    n_pdf, ptxt = pdf_text(pg, os.path.join(PROBE, "m-gesamt-writer.pdf"), format="A4", prefer_css_page_size=True)
    shot(pg, "m-gesamt-writer-print.png")
    pg.keyboard.press("Escape"); pg.wait_for_timeout(300)
    check("G-W Drucken: Vorschau, Druckaufruf 1x, PDF mit Text, schließt", pv >= 1 and printed == 1 and n_pdf == pv and "Gesamtprobe M: Writer" in ptxt and pg.query_selector("#print-root .print-preview") is None, [pv, printed, n_pdf, "Gesamtprobe M: Writer" in ptxt, psub[:60]])
    # Startseite nach der Arbeit: 3 Karten, kein Überlauf, keine fremden Marken
    act(pg, "nav:home", 400)
    cards = pg.locator('[data-action^="home:open:"]').count()
    hm = pg.evaluate("() => ({sw: document.documentElement.scrollWidth, iw: innerWidth, txt: document.body.innerText.toLowerCase()})")
    check("G-Home: 3 Programme, kein Überlauf, keine Microsoft-Namen", cards == 3 and hm["sw"] <= hm["iw"] and "microsoft" not in hm["txt"] and "office 365" not in hm["txt"], [cards, hm["sw"], hm["iw"]])
    check("G-W keine JS-Fehler", len(errs) == 0, errs[:2])
    summary("Gesamtprobe Writer"); RESULTS.clear(); b.close()

    # ======================================================== Calc (A–M)
    b, ctx, pg, errs = launch(pw, 1280, 800)
    home(pg)
    pg.click('[data-action="home:new:calc"]'); pg.wait_for_selector("#app.view-calc", timeout=8000); pg.wait_for_timeout(400)
    def cell(pg, r, c):
        return pg.locator(f'[data-action="calc:cell:{r}:{c}"]').first
    def put(r, c, text):
        cell(pg, r, c).click(); pg.wait_for_timeout(80)
        pg.keyboard.type(text, delay=10); pg.keyboard.press("Enter"); pg.wait_for_timeout(100)
    put(1, 1, "Gesamtprobe"); put(2, 1, "10"); put(3, 1, "20"); put(4, 1, "=SUMME(A2:A3)")
    cell(pg, 1, 1).click(); pg.wait_for_timeout(120)
    act(pg, "calc:bold", 200)
    # Bedingte Formatierung (Zellwert) auf A2:A3, Datenbalken auf A2:A3
    cell(pg, 2, 1).click(); pg.wait_for_timeout(100); cell(pg, 3, 1).click(modifiers=["Shift"]); pg.wait_for_timeout(120)
    act(pg, "calc:cf", 350)
    pg.select_option("#cf-kind", "greaterThan"); pg.wait_for_timeout(120)
    pg.fill("#cf-val", "15"); pg.click('[data-action="calc:cf:add"]'); pg.wait_for_timeout(350)
    pg.select_option("#cf-kind", "dataBar"); pg.wait_for_timeout(150)
    pg.click('[data-action="calc:cf:add"]'); pg.wait_for_timeout(350)
    pg.click('[data-action="calc:cf:close"]'); pg.wait_for_timeout(300)
    a4 = cell(pg, 4, 1).inner_text().strip()
    a1_bold = pg.evaluate("() => getComputedStyle(document.querySelector('[data-action=\"calc:cell:1:1\"]')).fontWeight")
    a3_bg = pg.evaluate("() => getComputedStyle(document.querySelector('[data-action=\"calc:cell:3:1\"]')).backgroundColor")
    bars = pg.locator(".cf-bar i").count()
    check("G-C Anlegen: Werte, Formel (SUMME=30), Format, CF (Zellwert + Datenbalken)", a4 == "30" and a1_bold == "700" and a3_bg == "rgb(255, 230, 153)" and bars == 2, [a4, a1_bold, a3_bg, bars])
    saved_c = save_download(pg)
    wb = openpyxl.load_workbook(saved_c)
    ws = wb.active
    cf_types = []
    for rng in ws.conditional_formatting:
        for rule in rng.rules:
            cf_types.append(rule.type)
    vals = [ws["A1"].value, ws["A2"].value, ws["A3"].value, ws["A4"].value]
    check("G-C Export: .xlsx mit Werten, Formel und CF-Regeln (cellIs + dataBar)", saved_c.endswith(".xlsx") and vals == ["Gesamtprobe", 10, 20, "=SUMME(A2:A3)"] and "cellIs" in cf_types and "dataBar" in cf_types, [vals, cf_types])
    act(pg, "nav:home", 400)
    pg.click('[data-action="home:new:calc"]'); pg.wait_for_selector("#app.view-calc", timeout=8000); pg.wait_for_timeout(400)
    blank_ok = cell(pg, 1, 1).inner_text().strip() != "Gesamtprobe"
    pg.set_input_files("#file-input", saved_c); pg.wait_for_timeout(1300)
    a4b = cell(pg, 4, 1).inner_text().strip()
    a1b = pg.evaluate("() => getComputedStyle(document.querySelector('[data-action=\"calc:cell:1:1\"]')).fontWeight")
    a3bg = pg.evaluate("() => getComputedStyle(document.querySelector('[data-action=\"calc:cell:3:1\"]')).backgroundColor")
    barsb = pg.locator(".cf-bar i").count()
    check("G-C Neu anlegen + Neu öffnen: leere Mappe, dann Werte/Formel/CF wieder da", blank_ok and a4b == "30" and a1b == "700" and a3bg == "rgb(255, 230, 153)" and barsb == 2 and pg.query_selector(".modal") is None, [blank_ok, a4b, a1b, a3bg, barsb])
    shot(pg, "m-gesamt-calc-reopen.png")
    pg.evaluate("() => { window.__prints = 0; window.print = () => { window.__prints += 1; }; }")
    pg.keyboard.press("Control+p"); pg.wait_for_selector("#print-root .print-preview", timeout=6000); pg.wait_for_timeout(300)
    pv = pg.locator("#print-root .pr-page.pr-calc").count()
    pg.click('#print-root [data-action="print:go"]'); pg.wait_for_timeout(250)
    printed = pg.evaluate("() => window.__prints")
    n_pdf, ptxt = pdf_text(pg, os.path.join(PROBE, "m-gesamt-calc.pdf"), format="A4", prefer_css_page_size=True)
    shot(pg, "m-gesamt-calc-print.png")
    pg.keyboard.press("Escape"); pg.wait_for_timeout(300)
    check("G-C Drucken: Vorschau, Druckaufruf 1x, PDF mit Blattinhalt, schließt", pv >= 1 and printed == 1 and n_pdf == pv and "Gesamtprobe" in ptxt and "30" in ptxt and pg.query_selector("#print-root .print-preview") is None, [pv, printed, n_pdf, "Gesamtprobe" in ptxt, "30" in ptxt])
    check("G-C keine JS-Fehler", len(errs) == 0, errs[:2])
    summary("Gesamtprobe Calc"); RESULTS.clear(); b.close()

    # ======================================================== Slides (A–M)
    b, ctx, pg, errs = launch(pw, 1280, 800)
    home(pg)
    pg.click('[data-action="home:new:slides"]'); pg.wait_for_selector("#app.view-slides", timeout=8000); pg.wait_for_timeout(450)
    def sl_objs(pg):
        return pg.evaluate("() => [...document.querySelectorAll('#sl-canvas .sl-obj')].map(e => ({id: +e.dataset.object, text: (e.innerText||'').slice(0,60)}))")
    def sl_select(pg, oid):
        pg.evaluate("""(oid) => {
          const e = document.querySelector(`#sl-canvas .sl-obj[data-object="${oid}"]`);
          const r = e.getBoundingClientRect();
          const o = {bubbles: true, cancelable: true, clientX: r.left + r.width / 2, clientY: r.top + r.height / 2, button: 0};
          e.dispatchEvent(new MouseEvent('mousedown', Object.assign({buttons: 1}, o)));
          window.dispatchEvent(new MouseEvent('mouseup', o));
        }""", oid)
        pg.wait_for_timeout(180)
    def sl_edit(pg, oid, text):
        sl_select(pg, oid)
        pg.keyboard.press("Enter"); pg.wait_for_timeout(200)
        pg.fill("#sl-textedit", text)
        pg.keyboard.press("Control+Enter"); pg.wait_for_timeout(250)
    o = sl_objs(pg)
    sl_edit(pg, o[0]["id"], "Gesamtprobe M Folien")
    if len(o) > 1:
        sl_edit(pg, o[1]["id"], "Anlegen, exportieren, öffnen, drucken, präsentieren")
    act(pg, "slides:shape:rect", 250)
    act(pg, "slides:slide:new", 400)
    o2 = sl_objs(pg)
    if o2:
        sl_edit(pg, o2[0]["id"], "Zweite Folie: Ausblick")
    pg.click(".sl-stage", position={"x": 8, "y": 8}); pg.wait_for_timeout(150)
    n_thumbs = pg.locator(".sl-thumb-wrap").count()
    check("G-S Anlegen: 2 Folien mit Text und Form", n_thumbs == 2 and len(sl_objs(pg)) >= 1, [n_thumbs, sl_objs(pg)])
    # Präsentieren (F5)
    pg.keyboard.press("F5"); pg.wait_for_timeout(650)
    st1 = pg.evaluate("() => { const r = document.querySelector('#present-root .sl-present'); return r ? {hint: (r.querySelector('.sl-present-hint')||{}).textContent||'', txt: r.innerText} : null; }")
    pg.keyboard.press("ArrowRight"); pg.wait_for_timeout(550)
    st2 = pg.evaluate("() => { const r = document.querySelector('#present-root .sl-present'); return r ? {hint: (r.querySelector('.sl-present-hint')||{}).textContent||'', txt: r.innerText} : null; }")
    shot(pg, "m-gesamt-slides-present.png")
    pg.keyboard.press("Escape"); pg.wait_for_timeout(400)
    check("G-S Präsentieren: F5 startet, Pfeil blättert, Esc beendet", st1 is not None and "Gesamtprobe M Folien" in st1["txt"] and "Folie 1 / 2" in st1["hint"] and st2 is not None and "Zweite Folie: Ausblick" in st2["txt"] and "Folie 2 / 2" in st2["hint"] and pg.locator("#present-root .sl-present").count() == 0, [st1 and st1["hint"], st2 and st2["hint"]])
    # Export .pptx
    saved_s = save_download(pg)
    pp = PptxPresentation(saved_s)
    ptxt_all = "\n".join(sh.text_frame.text for sl in pp.slides for sh in sl.shapes if sh.has_text_frame)
    sz = zipfile.ZipFile(saved_s)
    slide_xml = "".join(sz.read(n).decode() for n in sz.namelist() if n.startswith("ppt/slides/slide") and n.endswith(".xml"))
    check("G-S Export: .pptx mit 2 Folien, Text und Form", saved_s.endswith(".pptx") and len(pp.slides) == 2 and "Gesamtprobe M Folien" in ptxt_all and "Zweite Folie: Ausblick" in ptxt_all and 'prst="rect"' in slide_xml, [saved_s, len(pp.slides), 'prst="rect"' in slide_xml])
    # Drucken
    pg.evaluate("() => { window.__prints = 0; window.print = () => { window.__prints += 1; }; }")
    pg.keyboard.press("Control+p"); pg.wait_for_selector("#print-root .print-preview", timeout=6000); pg.wait_for_timeout(300)
    pv = pg.locator("#print-root .pr-page.pr-slides").count()
    pg.click('#print-root [data-action="print:go"]'); pg.wait_for_timeout(250)
    printed = pg.evaluate("() => window.__prints")
    n_pdf, ptxt = pdf_text(pg, os.path.join(PROBE, "m-gesamt-slides.pdf"), prefer_css_page_size=True)
    shot(pg, "m-gesamt-slides-print.png")
    pg.keyboard.press("Escape"); pg.wait_for_timeout(300)
    check("G-S Drucken: Vorschau mit 2 Folien, Druckaufruf 1x, PDF mit Text, schließt", pv == 2 and printed == 1 and n_pdf == 2 and "Gesamtprobe M Folien" in ptxt and "Zweite Folie: Ausblick" in ptxt and pg.query_selector("#print-root .print-preview") is None, [pv, printed, n_pdf, "Gesamtprobe M Folien" in ptxt, "Zweite Folie: Ausblick" in ptxt])
    # Neu anlegen + Neu öffnen
    act(pg, "nav:home", 400)
    pg.click('[data-action="home:new:slides"]'); pg.wait_for_selector("#app.view-slides", timeout=8000); pg.wait_for_timeout(450)
    blank_ok = "Gesamtprobe M Folien" not in pg.inner_text("#sl-canvas") and pg.locator(".sl-thumb-wrap").count() == 1
    pg.set_input_files("#file-input", saved_s); pg.wait_for_timeout(1400)
    th = pg.locator(".sl-thumb-wrap").count()
    ct = pg.inner_text("#sl-canvas")
    thumbtxt = pg.evaluate("() => [...document.querySelectorAll('.sl-thumb-wrap')].map(e => e.innerText).join(' | ')")
    check("G-S Neu anlegen + Neu öffnen: leere Präsentation, dann 2 Folien mit Text", blank_ok and th == 2 and "Zweite Folie: Ausblick" in thumbtxt and "Gesamtprobe M Folien" in ct and pg.query_selector(".modal") is None, [blank_ok, th, thumbtxt[:120]])
    shot(pg, "m-gesamt-slides-reopen.png")
    pg.click(".sl-stage", position={"x": 8, "y": 8}); pg.wait_for_timeout(150)
    pg.keyboard.press("F5"); pg.wait_for_timeout(650)
    st3 = pg.evaluate("() => { const r = document.querySelector('#present-root .sl-present'); return r ? {hint: (r.querySelector('.sl-present-hint')||{}).textContent||'', txt: r.innerText} : null; }")
    pg.keyboard.press("Escape"); pg.wait_for_timeout(350)
    check("G-S Neu öffnen: Präsentation startet wieder bei Folie 1", st3 is not None and "Folie 1 / 2" in st3["hint"] and "Gesamtprobe M Folien" in st3["txt"], st3 and st3["hint"])
    check("G-S keine JS-Fehler", len(errs) == 0, errs[:2])
    summary("Gesamtprobe Slides"); RESULTS.clear(); b.close()
