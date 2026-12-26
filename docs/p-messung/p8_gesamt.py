"""P8: Gesamtprobe über Writer, Calc und Slides auf der Vorschau.

Writer: schreiben, Satzspiegel, Fußnoten, Inhaltsverzeichnis, Kommentare,
Änderungen verfolgen, Serienbrief, PDF-Druck.
Calc: Formeln, Bereiche, Diagramm, Pivot (Auto-Neuberechnung nach Quelländerung),
Datenüberprüfung, Zeilen/Spalten einfügen, Druck.
Slides: Master, Übergänge, Animations-Zeitachse, Handzettel/Notizen,
Präsentation, PPTX-Rundlauf.
Dazu je Programm 480/800/1280 px ohne Überlauf und 0 JS-Fehler.

Aufruf:
    BASE=https://strudeloffice-2lqdr6-preview.freebuff.site/ python3 docs/p-messung/p8_gesamt.py
Ergebnis: docs/p-messung/p8-gesamt.json, shots/p8/, downloads/p8/
"""
import os, sys, json, zipfile
from pypdf import PdfReader

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "m-messung"))
from k_common import *

BASE = os.environ.get("BASE", "https://strudeloffice-2lqdr6-preview.freebuff.site/") + "?v=p8gesamt"
SHOTS = "shots/p8"
OUT = "downloads/p8"
PROBE = ".tmp/k-probe"
for d in (SHOTS, OUT, PROBE):
    os.makedirs(d, exist_ok=True)
REPORT = {"writer": {}, "calc": {}, "slides": {}}


def shot(pg, name):
    pg.screenshot(path=os.path.join(SHOTS, name))


def act(pg, a, wait=200):
    pg.click(f'[data-action="{a}"]'); pg.wait_for_timeout(wait)


def rect(pg, sel):
    return pg.evaluate("""(sel) => { const e = document.querySelector(sel); if (!e) return null; const r = e.getBoundingClientRect();
        return {l: r.left, t: r.top, r: r.right, b: r.bottom, w: r.width, h: r.height, vis: r.width > 2 && r.height > 2}; }""", sel)


def modals(pg):
    return pg.evaluate("() => [...document.querySelectorAll('.modal-backdrop')].filter(e => e.getBoundingClientRect().width > 2).length")


def pdf_text(pg, path, **kw):
    pg.emulate_media(media="print")
    pg.pdf(path=path, print_background=True, **kw)
    pg.emulate_media(media="screen")
    rd = PdfReader(path)
    txt = "\n".join((x.extract_text() or "") for x in rd.pages)
    return len(rd.pages), txt


def w_model(pg):
    s = pg.evaluate("() => localStorage.getItem('strudel.writer.draft')")
    return json.loads(s) if s else {}


def c_draft(pg):
    return pg.evaluate("() => { const s = localStorage.getItem('strudel.calc.draft'); return s ? JSON.parse(s) : null; }")


def c_sheet(pg, name):
    for sh in (c_draft(pg) or {}).get("sheets") or []:
        if sh.get("name") == name:
            return sh
    return {}


def cput(pg, r, c, text):
    pg.locator(f'[data-action="calc:cell:{r}:{c}"]').first.click(); pg.wait_for_timeout(45)
    pg.keyboard.type(text, delay=5); pg.keyboard.press("Enter"); pg.wait_for_timeout(95)


def cval(pg, r, c):
    loc = pg.locator(f'[data-action="calc:cell:{r}:{c}"]').first
    return loc.inner_text().strip() if loc.count() else ""


def csel(pg, r, c):
    pg.fill("#calc-namebox", f"{chr(64 + c)}{r}"); pg.keyboard.press("Enter"); pg.wait_for_timeout(180)


def ctab(pg, name):
    pg.click(f'[data-action="calc:tab:{name}"]'); pg.wait_for_timeout(110)


def csheet(pg, name):
    pg.evaluate("(n) => { [...document.querySelectorAll('.sheet-tab')].find(e => e.textContent.trim() === n)?.click(); }", name)
    pg.wait_for_timeout(360)


def reset_calc_scroll(pg):
    pg.evaluate("() => { const e = document.querySelector('#calc-scroll'); if (e) { e.scrollTop = 0; e.scrollLeft = 0; e.dispatchEvent(new Event('scroll')); } }")
    pg.wait_for_timeout(200)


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


def present_state(pg):
    return pg.evaluate("""() => { const r = document.querySelector('#present-root'); if (!r || !r.querySelector('.sl-present')) return null;
      const hint = r.querySelector('.sl-present-hint'); const slide = r.querySelector('.sl-present-slide');
      const objs = slide ? [...slide.querySelectorAll('.sl-obj')] : [];
      return {hint: hint ? hint.textContent : '', cls: slide ? slide.className : '', n: objs.length, txt: r.innerText}; }""")


def check_display(pg, tag, main_sel, extra_sel=None):
    out = {}
    for w, h in [(480, 820), (800, 820), (1280, 900)]:
        pg.set_viewport_size({"width": w, "height": h}); pg.wait_for_timeout(420)
        r = rect(pg, main_sel)
        ov = pg.evaluate("() => document.documentElement.scrollWidth > innerWidth + 1")
        vis = r is not None and r["vis"] and r["l"] >= -1 and r["r"] <= w + 1
        extra_ok = True
        if extra_sel:
            er = rect(pg, extra_sel)
            extra_ok = er is not None and er["vis"] and er["l"] >= -1 and er["r"] <= w + 1
        out[str(w)] = {"overflow": ov, "main": r, "visible": vis, "extra": extra_ok}
        check(f"{tag} Anzeige {w}px: kein Überlauf, Hauptbereich sichtbar", not ov and vis and extra_ok, out[str(w)])
    pg.set_viewport_size({"width": 1280, "height": 900}); pg.wait_for_timeout(350)
    return out


# ======================================================================
# WRITER
# ======================================================================
with sync_playwright() as pw:
    b, ctx, pg, errs = launch(pw, 1280, 900); pg.set_default_timeout(9000)
    home(pg, base=BASE)
    pg.click('[data-action="home:new:writer"]'); pg.wait_for_selector("#app.view-writer"); pg.wait_for_timeout(450)
    pg.click("#w-page .w-p"); pg.keyboard.press("Control+a"); pg.keyboard.press("Backspace"); pg.wait_for_timeout(150)
    for i, line in enumerate(["Kapitel Eins", "Absatz mit Fußnote.", "Kapitel Zwei", "Mehr Text."]):
        pg.keyboard.insert_text(line)
        if i < 3:
            pg.keyboard.press("Enter"); pg.wait_for_timeout(70)
    pg.wait_for_timeout(300)
    pg.locator("#w-page .w-p").nth(0).click(); pg.wait_for_timeout(100)
    act(pg, "writer:tab:start", 120); act(pg, "writer:style:h1", 260)
    pg.locator("#w-page .w-p").nth(2).click(); pg.wait_for_timeout(100)
    act(pg, "writer:style:h1", 260)
    pg.locator("#w-page .w-p").nth(2).click(); pg.wait_for_timeout(120)
    pg.keyboard.press("Home"); pg.wait_for_timeout(80)
    act(pg, "writer:tab:layout", 150); act(pg, "writer:page-break", 420)
    check("W Schreiben: 4 Absätze, 2 Überschriften, Seitenumbruch -> 2 Seiten",
          pg.locator("#w-page .w-sheet").count() == 2 and pg.locator('#w-page .w-p[data-style="h1"]').count() == 2,
          [pg.locator("#w-page .w-sheet").count(), pg.locator('#w-page .w-p[data-style="h1"]').count()])

    # Satzspiegel
    act(pg, "writer:tab:layout", 150); act(pg, "writer:page-setup", 350)
    dlg = rect(pg, "#w-ps-dialog")
    check("W Satzspiegel: Dialog öffnet, ein Dialog ganz im Fenster, Felder da",
          dlg is not None and dlg["l"] >= -1 and dlg["r"] <= 1281 and modals(pg) == 1 and pg.locator("#w-ps-format").count() == 1 and pg.locator("#w-ps-mirror").count() == 1,
          [dlg, modals(pg)])
    pg.fill("#w-ps-left", "3"); pg.keyboard.press("Tab"); pg.wait_for_timeout(250)
    if pg.locator('#w-ps-dialog [data-action="writer:ps:close"]').count():
        pg.click('#w-ps-dialog [data-action="writer:ps:close"]')
    else:
        pg.keyboard.press("Escape")
    pg.wait_for_timeout(320)
    check("W Satzspiegel: Wert übernommen, Dialog geschlossen", pg.query_selector("#w-ps-dialog") is None and modals(pg) == 0, modals(pg))

    # Fußnoten
    def add_footnote(para, text):
        para.click(); pg.wait_for_timeout(140); pg.keyboard.press("End"); pg.wait_for_timeout(90)
        act(pg, "writer:tab:references", 140); pg.click('[data-action="writer:footnote"]'); pg.wait_for_timeout(340)
        pg.keyboard.insert_text(text); pg.wait_for_timeout(280)
    add_footnote(pg.locator("#w-page .w-p").nth(0), "Erste Fußnote")
    add_footnote(pg.locator("#w-page .w-p", has_text="Mehr Text."), "Zweite Fußnote")
    refs = pg.locator("#w-page .w-fnref").all_inner_texts(); fnt = pg.locator("#w-page .w-fn-text").all_inner_texts()
    per_page = pg.eval_on_selector_all("#w-page .w-sheet", "els => els.map(s => [...s.querySelectorAll('.w-fn')].map(f => f.textContent.trim()))")
    check("W Fußnoten: 2 Fußnoten fortlaufend, auf Seite 1 und 2 verteilt",
          refs == ["1", "2"] and fnt == ["Erste Fußnote", "Zweite Fußnote"] and per_page == [["1Erste Fußnote"], ["2Zweite Fußnote"]],
          [refs, fnt, per_page])

    # Inhaltsverzeichnis
    act(pg, "writer:tab:references", 140); pg.click('[data-action="writer:toc"]'); pg.wait_for_timeout(450)
    toc = pg.eval_on_selector_all("#w-page .w-toc-entry", "els => els.map(e => ({t:e.querySelector('.w-toc-text')?.textContent||'', p:e.querySelector('.w-toc-page')?.textContent||'', dots:!!e.querySelector('.w-toc-dots'), link:!!e.querySelector('a.w-toc-link')}))")
    check("W Inhaltsverzeichnis: 2 Einträge mit Seitenzahl, Füllpunkten und Link",
          [(t["t"], t["p"]) for t in toc] == [("Kapitel Eins", "1"), ("Kapitel Zwei", "2")] and all(t["dots"] and t["link"] for t in toc), toc)

    # Kommentar
    def select_text_any(needle):
        return pg.evaluate("""(needle) => {
          for (const p of document.querySelectorAll('#w-page .w-p')) {
            if (!p.textContent.includes(needle)) continue;
            const w = document.createTreeWalker(p, NodeFilter.SHOW_TEXT); const nodes = []; let full = ''; let n;
            while ((n = w.nextNode())) { nodes.push([n, full.length]); full += n.nodeValue; }
            const i = full.indexOf(needle); if (i < 0) continue;
            let sn = null, so = 0, en = null, eo = 0;
            for (const [node, start] of nodes) { const end = start + node.nodeValue.length;
              if (!sn && i >= start && i <= end) { sn = node; so = i - start; }
              if (i + needle.length >= start && i + needle.length <= end) { en = node; eo = i + needle.length - start; break; } }
            const r = document.createRange(); r.setStart(sn, so); r.setEnd(en, eo);
            const s = getSelection(); s.removeAllRanges(); s.addRange(r); p.focus(); return true;
          } return false; }""", needle)
    act(pg, "writer:tab:review", 180)
    ok_sel = select_text_any("Absatz mit Fußnote")
    pg.fill("#w-cmt-author", "StrudelOffice"); pg.wait_for_timeout(100)
    act(pg, "writer:comment-new", 200); pg.wait_for_selector("#w-cmt-draft"); pg.fill("#w-cmt-draft", "Bitte prüfen."); act(pg, "writer:comment-save", 420)
    cards = pg.locator(".w-comments .w-cmt-card").count()
    cmts = w_model(pg).get("comments", [])
    check("W Kommentare: Kommentar auf markiertem Text angelegt (Autor StrudelOffice, Text)",
          ok_sel and cards == 1 and len(cmts) == 1 and cmts[0].get("author") == "StrudelOffice" and cmts[0].get("text") == "Bitte prüfen.",
          [ok_sel, cards, cmts])

    # Änderungen verfolgen
    pg.fill("#w-track-author", "Anna Prüfer"); pg.wait_for_timeout(120)
    act(pg, "writer:track-toggle", 160)
    tr_on = "active" in (pg.get_attribute('[data-action="writer:track-toggle"]', "class") or "")
    pg.locator("#w-page").click(); pg.keyboard.press("Control+End"); pg.wait_for_timeout(120)
    pg.keyboard.press("Enter"); pg.keyboard.type(" Neuer Satz mit Verfolgung.", delay=10); pg.wait_for_timeout(280)
    ins_txt = " ".join(pg.locator("#w-page .w-ins").all_inner_texts())
    ins_author = pg.locator("#w-page .w-ins").first.get_attribute("data-rev-author") if pg.locator("#w-page .w-ins").count() else ""
    check("W Änderungen verfolgen: Schalter aktiv, Einfügung markiert und mit Autor Anna Prüfer",
          tr_on and "Neuer Satz mit Verfolgung." in ins_txt and ins_author == "Anna Prüfer",
          [tr_on, ins_txt[:80], ins_author])
    pg.screenshot(path=os.path.join(SHOTS, "p8-gesamt-writer.png"))
    act(pg, "writer:track-accept-all", 260)
    check("W Änderungen verfolgen: Alle übernehmen -> Markierung weg, Text bleibt",
          pg.locator("#w-page .w-ins").count() == 0 and "Neuer Satz mit Verfolgung." in pg.inner_text("#w-page"),
          pg.locator("#w-page .w-ins").count())

    # PDF-Druck des Dokuments (mit Fußnoten/TOC)
    pg.evaluate("() => { window.__prints = 0; window.print = () => { window.__prints += 1; }; }")
    pg.keyboard.press("Control+p"); pg.wait_for_selector("#print-root .print-preview", timeout=8000); pg.wait_for_timeout(650)
    pv = pg.locator("#print-root .pr-page, #print-root .pr-writer .w-sheet").count()
    pg.click('#print-root [data-action="print:go"]'); pg.wait_for_timeout(300)
    printed = pg.evaluate("() => window.__prints")
    n_pdf, ptxt = pdf_text(pg, os.path.join(PROBE, "p8-gesamt-writer.pdf"), format="A4", prefer_css_page_size=True)
    pg.keyboard.press("Escape"); pg.wait_for_timeout(300)
    check("W PDF-Druck: Vorschau, Druckaufruf 1x, PDF enthält Überschriften, Fußnoten, TOC und Tracking-Text",
          pv >= 2 and printed == 1 and n_pdf == pv and all(x in ptxt for x in ["Kapitel Eins", "Kapitel Zwei", "Erste Fußnote", "Zweite Fußnote", "Inhaltsverzeichnis", "Neuer Satz mit Verfolgung."]),
          [pv, printed, n_pdf, [x in ptxt for x in ["Kapitel Eins", "Erste Fußnote", "Inhaltsverzeichnis", "Neuer Satz mit Verfolgung."]]])

    REPORT["writer"]["display"] = check_display(pg, "W", "#w-page", "#w-scroll")
    REPORT["writer"]["errors_rich"] = list(errs)
    b.close()

    # Serienbrief in frischem Dokument (eigener Durchlauf)
    b, ctx, pg, errs = launch(pw, 1280, 900); pg.set_default_timeout(9000)
    home(pg, base=BASE)
    pg.click('[data-action="home:new:writer"]'); pg.wait_for_selector("#app.view-writer"); pg.wait_for_timeout(450)
    act(pg, "writer:tab:sendungen", 160); act(pg, "writer:rc:list", 350)
    for _ in range(10):
        if pg.locator("#w-rc-dialog tbody tr input.rc-in").count() // 5 >= 3:
            break
        act(pg, "writer:rc:add", 240)
    recips = [("Frau", "Erika Mustermann", "Hauptstraße 1", "10115", "Berlin"),
              ("Familie", "Petra Ohne-PLZ", "", "", "Köln"),
              ("Herr", "Max Beispiel", "Am Anger 7", "20095", "Hamburg")]
    for i, vals in enumerate(recips):
        for key, val in zip(["salutation", "name", "street", "plz", "city"], vals):
            pg.fill(f"#w-rc-{i}-{key}", val); pg.keyboard.press("Tab"); pg.wait_for_timeout(50)
    pg.click('#w-rc-dialog [data-action="writer:rc:close"]'); pg.wait_for_timeout(300)
    pg.click("#w-page .w-p"); pg.keyboard.press("Control+a"); pg.keyboard.press("Backspace"); pg.wait_for_timeout(120)
    for line in ["«Anrede»", "«Name»", "«Straße»", "«PLZ» «Ort»"]:
        pg.keyboard.insert_text(line); pg.keyboard.press("Enter"); pg.wait_for_timeout(70)
    act(pg, "writer:rc:finish", 450)
    bar = pg.inner_text(".w-merge-bar") if pg.query_selector(".w-merge-bar") else ""
    text1 = pg.inner_text("#w-page")
    check("W Serienbrief: 3 Empfänger, fertig gestellt -> Empfänger 1 von 3 mit Erika Mustermann, Platzhalter ersetzt",
          "Empfänger 1 von 3" in bar and "Erika Mustermann" in bar and all(x in text1 for x in ["Frau", "Hauptstraße 1", "10115 Berlin"]) and "«" not in text1,
          [bar, text1[:140]])
    pg.evaluate("() => { window.__prints = 0; window.print = () => { window.__prints += 1; }; }")
    act(pg, "writer:rc:print", 450)
    heads = pg.eval_on_selector_all("#print-root .pr-merge-head", "els => els.map(e => e.textContent.trim())")
    check("W Serienbrief Druck: Vorschau mit 3 Empfängerdokumenten, je eigener Kopf",
          len(heads) == 3 and "Empfänger 1 von 3: Erika Mustermann" in heads[0] and "Empfänger 2 von 3: Petra Ohne-PLZ" in heads[1] and "Empfänger 3 von 3: Max Beispiel" in heads[2], heads)
    pg.click('#print-root [data-action="print:go"]'); pg.wait_for_timeout(250)
    check("W Serienbrief Druck: Druckaufruf genau 1x", pg.evaluate("() => window.__prints") == 1, pg.evaluate("() => window.__prints"))
    pg.keyboard.press("Escape"); pg.wait_for_timeout(300)
    act(pg, "writer:rc:exit", 350)
    back = pg.inner_text("#w-page")
    check("W Serienbrief: Zurück zur Vorlage mit Platzhaltern", "«Anrede»" in back and "«Name»" in back, back[:80])
    REPORT["writer"]["errors"] = list(errs)
    check("W keine JS-/Konsolenfehler (Haupt- und Serienbrieflauf)", len(errs) == 0, errs[:3])
    summary("Gesamtprobe P8 Writer"); RESULTS.clear(); b.close()

    # ==================================================================
    # CALC
    # ==================================================================
    b, ctx, pg, errs = launch(pw, 1280, 900); pg.set_default_timeout(9000)
    home(pg, base=BASE)
    pg.click('[data-action="home:new:calc"]'); pg.wait_for_selector("#app.view-calc"); pg.wait_for_timeout(450)
    data = [("Monat", "Produkt", "Umsatz"), ("Jan", "A", "10"), ("Jan", "B", "20"), ("Feb", "A", "15"), ("Feb", "B", "5"), ("Mär", "A", "8")]
    for r, row in enumerate(data, 1):
        for c, v in enumerate(row, 1):
            cput(pg, r, c, v)
    cput(pg, 1, 4, "Doppelt"); cput(pg, 2, 4, "=C2*2"); cput(pg, 3, 4, "=SUMME(C2:C6)")
    check("C Formeln und Bereiche: D2 =C2*2 -> 20, D3 =SUMME(C2:C6) -> 58",
          cval(pg, 2, 4) == "20" and cval(pg, 3, 4) == "58", [cval(pg, 2, 4), cval(pg, 3, 4)])

    # Diagramm
    csel(pg, 1, 1); pg.locator('[data-action="calc:cell:6:3"]').first.click(modifiers=["Shift"]); pg.wait_for_timeout(150)
    ctab(pg, "insert"); pg.click('[data-action="calc:chart"]'); pg.wait_for_timeout(500)
    pg.fill("#calc-chart-title", "Umsatz je Monat"); pg.keyboard.press("Tab"); pg.wait_for_timeout(220)
    pg.select_option("#calc-chart-kind", "line"); pg.wait_for_timeout(320)
    chart_txt = pg.evaluate("() => { const b = document.querySelector('.calc-chart-box'); return b ? (b.innerText + ' ' + (b.querySelector('svg')?.textContent || '')) : ''; }")
    check("C Diagramm: 1 Diagramm aus A1:C6, Titel und Linienart wirken",
          pg.locator(".calc-chart-box").count() == 1 and "Umsatz je Monat" in chart_txt and pg.locator(".calc-chart-box svg polyline, .calc-chart-box svg path").count() >= 1,
          chart_txt[:160])
    pg.click('[data-action="calc:chart-close"]'); pg.wait_for_timeout(220)

    # Pivot
    csel(pg, 1, 1); pg.locator('[data-action="calc:cell:6:3"]').first.click(modifiers=["Shift"]); pg.wait_for_timeout(140)
    ctab(pg, "data"); pg.click('[data-action="calc:pivot"]'); pg.wait_for_selector("#pv-dialog"); pg.wait_for_timeout(240)
    opts = pg.eval_on_selector_all("#pv-row option", "els => els.map(e => e.textContent.trim())")
    pg.click('#pv-dialog [data-action="calc:pivot:ok"]'); pg.wait_for_timeout(550); reset_calc_scroll(pg)
    check("C Pivot: Kopfzeile erkannt, Blatt Pivot mit Gesamt 58",
          opts == ["Monat", "Produkt", "Umsatz"] and cval(pg, 2, 1) == "Monat \\ Produkt" and cval(pg, 6, 4) == "58",
          [opts, cval(pg, 2, 1), cval(pg, 6, 4)])

    # Zeile einfügen im Quellblatt -> Pivot rechnet selbst neu; Spalte einfügen + Undo
    pg.click('#calc-pivot-bar [data-action="calc:pivot:source"]'); pg.wait_for_timeout(420)
    csel(pg, 2, 1); ctab(pg, "start"); pg.click('[data-action="calc:insert:row"]'); pg.wait_for_timeout(550)
    row_shift_ok = cval(pg, 3, 1) == "Jan" and cval(pg, 3, 3) == "10"
    csheet(pg, "Pivot"); reset_calc_scroll(pg)
    check("C Zeile einfügen + Pivot: Jan rutscht nach Zeile 3, Pivot rechnet selbst neu (Gesamt 58, kein Stale-Hinweis)",
          row_shift_ok and cval(pg, 6, 4) == "58" and pg.locator("#pv-stale").count() == 0 and not c_sheet(pg, "Pivot").get("pivot_stale", False),
          [row_shift_ok, cval(pg, 6, 4), pg.locator("#pv-stale").count()])
    csheet(pg, "Tabelle1"); reset_calc_scroll(pg)
    csel(pg, 1, 1); ctab(pg, "start"); pg.click('[data-action="calc:insert:col"]'); pg.wait_for_timeout(550)
    col_shift_ok = cval(pg, 1, 2) == "Monat" and cval(pg, 3, 2) == "Jan" and cval(pg, 3, 5) == "20"
    pg.keyboard.press("Control+z"); pg.wait_for_timeout(500)
    check("C Spalte einfügen + Undo: Monat/Jan wandern nach B, Formel E3 bleibt 20; Undo stellt Spalte A wieder her (eingefügte Zeile bleibt)",
          col_shift_ok and cval(pg, 1, 1) == "Monat" and cval(pg, 3, 1) == "Jan" and cval(pg, 3, 4) == "20",
          [col_shift_ok, cval(pg, 1, 1), cval(pg, 3, 1), cval(pg, 3, 4)])
    pg.keyboard.press("Control+z"); pg.wait_for_timeout(500)
    check("C Zeile einfügen Undo: Quelle und Pivot zurück, Jan wieder in Zeile 2", cval(pg, 2, 1) == "Jan" and cval(pg, 2, 3) == "10", [cval(pg, 2, 1), cval(pg, 2, 3)])

    # Datenüberprüfung
    csel(pg, 2, 5); ctab(pg, "data"); pg.click('[data-action="calc:datavalid"]'); pg.wait_for_selector("#dv-dialog"); pg.wait_for_timeout(220)
    pg.fill("#dv-range", "E2:E6"); pg.select_option("#dv-kind", "list"); pg.wait_for_timeout(100)
    pg.fill("#dv-list", "Offen;In Arbeit;Fertig"); pg.wait_for_timeout(100)
    pg.click('#dv-dialog [data-action="calc:dv:add"]'); pg.wait_for_timeout(320)
    pg.click('#dv-dialog [data-action="calc:dv:close"]'); pg.wait_for_timeout(200)
    vals = c_sheet(pg, "Tabelle1").get("validations") or []
    dv_ok = any(v.get("range") == [2, 5, 6, 5] and v.get("kind") == "list" for v in vals)
    pg.locator('[data-action="calc:cell:2:5"]').first.click(); pg.wait_for_timeout(180)
    pg.click(".calc-dv-btn"); pg.wait_for_timeout(240)
    items = pg.locator(".calc-dv-panel .calc-dv-item").all_inner_texts()
    pg.keyboard.press("Escape"); pg.wait_for_timeout(160)
    check("C Datenüberprüfung: Regel E2:E6 Auswahlliste, Liste öffnet mit Offen/In Arbeit/Fertig",
          dv_ok and items == ["Offen", "In Arbeit", "Fertig"], [dv_ok, items, vals])

    # Druck
    pg.evaluate("() => { window.__prints = 0; window.print = () => { window.__prints += 1; }; }")
    pg.keyboard.press("Control+p"); pg.wait_for_selector("#print-root .print-preview", timeout=8000); pg.wait_for_timeout(550)
    cpv = pg.locator("#print-root .pr-page.pr-calc").count()
    pg.click('#print-root [data-action="print:go"]'); pg.wait_for_timeout(280)
    cprinted = pg.evaluate("() => window.__prints")
    cn, ctxt = pdf_text(pg, os.path.join(PROBE, "p8-gesamt-calc.pdf"), format="A4", prefer_css_page_size=True)
    pg.keyboard.press("Escape"); pg.wait_for_timeout(300)
    check("C Druck: Calc-Vorschau, Druckaufruf 1x, PDF mit Tabelleninhalt",
          cpv >= 1 and cprinted == 1 and cn == cpv and "Monat" in ctxt and "Jan" in ctxt and "58" in ctxt,
          [cpv, cprinted, cn, [x in ctxt for x in ("Monat", "Jan", "58")]])
    shot(pg, "p8-gesamt-calc.png")
    REPORT["calc"]["display"] = check_display(pg, "C", "#calc-scroll", ".calc-sheetbar")
    REPORT["calc"]["errors"] = list(errs)
    check("C keine JS-/Konsolenfehler", len(errs) == 0, errs[:3])
    summary("Gesamtprobe P8 Calc"); RESULTS.clear(); b.close()

    # ==================================================================
    # SLIDES
    # ==================================================================
    b, ctx, pg, errs = launch(pw, 1280, 900); pg.set_default_timeout(9000)
    home(pg, base=BASE)
    pg.click('[data-action="home:new:slides"]'); pg.wait_for_selector("#app.view-slides"); pg.wait_for_timeout(450)
    o = sl_objs(pg)
    sl_edit(pg, o[0]["id"], "Gesamtprobe P8")
    if len(o) > 1:
        sl_edit(pg, o[1]["id"], "Writer, Calc, Slides im Zusammenhang")
    pg.click(".sl-stage", position={"x": 8, "y": 8}); pg.wait_for_timeout(140)
    notes = ["Begrüßung: Thema und Ablauf nennen.", "Zwei Beispiele zeigen; Publikum fragen.", "Abschluss: Danke sagen, nächste Schritte nennen."]
    pg.fill("#sl-notes", notes[0]); pg.wait_for_timeout(130); pg.keyboard.press("Tab"); pg.wait_for_timeout(200)
    for i in (1, 2):
        act(pg, "slides:slide:new", 400)
        o2 = sl_objs(pg)
        if o2:
            sl_edit(pg, o2[0]["id"], ("Zweite Folie: Beispiele" if i == 1 else "Dritte Folie: Abschluss"))
        pg.click(".sl-stage", position={"x": 8, "y": 8}); pg.wait_for_timeout(140)
        pg.fill("#sl-notes", notes[i]); pg.wait_for_timeout(130); pg.keyboard.press("Tab"); pg.wait_for_timeout(200)
    check("S Anlegen: 3 Folien mit Titeln und Notizen", pg.locator(".sl-thumb-wrap").count() == 3 and "Begrüßung" in (pg.evaluate("() => Object.values(localStorage).join(' ')")), pg.locator(".sl-thumb-wrap").count())
    pg.locator(".sl-thumb-wrap").first.click(); pg.wait_for_timeout(260)
    # Form für Animation
    act(pg, "slides:shape:rect", 320)
    rect_id = pg.evaluate("() => { const e = document.querySelector('#sl-canvas .sl-obj.selected'); return e ? +e.dataset.object : null; }")

    # Master
    act(pg, "slides:tab:view", 140); act(pg, "slides:master:open", 400)
    md = rect(pg, "#sl-master-dialog")
    pg.fill("#sl-master-bg-color", "#eef2ff"); pg.keyboard.press("Tab"); pg.wait_for_timeout(220)
    pg.select_option("#sl-master-title-font", "Georgia"); pg.wait_for_timeout(250)
    pg.select_option("#sl-master-body-font", "Verdana"); pg.wait_for_timeout(250)
    canvas = pg.evaluate("() => { const c = document.querySelector('#sl-canvas'); return {bg: getComputedStyle(c).backgroundColor, html: c.innerHTML}; }")
    mcount = modals(pg)
    pg.click('#sl-master-dialog [data-action="slides:master:close"]'); pg.wait_for_timeout(280)
    check("S Master: Dialog, Hintergrund #eef2ff und Schriften Georgia/Verdana wirken sofort",
          md is not None and md["l"] >= -1 and md["r"] <= 1281 and mcount == 1 and ("238, 242, 255" in canvas["bg"] or "rgb(238, 242, 255)" in canvas["bg"]) and "Georgia" in canvas["html"] and "Verdana" in canvas["html"],
          [md, mcount, canvas["bg"], "Georgia" in canvas["html"], "Verdana" in canvas["html"]])

    # Übergang
    act(pg, "slides:tab:transitions", 160); act(pg, "slides:transition:push-left", 300)
    tr_active = pg.evaluate("() => document.querySelector('[data-action=\"slides:transition:push-left\"]')?.classList.contains('active')")
    check("S Übergänge: „Schieben von links“ gesetzt und aktiv", tr_active, [tr_active, toast(pg)])

    # Animation + Zeitachse
    if rect_id:
        sl_select(pg, rect_id)
    act(pg, "slides:tab:animations", 220)
    pg.select_option("#sl-anim-dur", "500"); pg.wait_for_timeout(120)
    act(pg, "slides:anim:fade-in", 320)
    act(pg, "slides:tab:view", 160)
    if pg.locator("#sl-timeline").count() == 0 or not pg.locator("#sl-timeline").is_visible():
        act(pg, "slides:anim:panel", 320)
    tl_rows = pg.eval_on_selector_all(".sl-tl-row:not(.sl-tl-empty)", "els => els.map(r => ({eff:r.querySelector('[data-field^=\\\"sl-tl:effect\\\"]')?.value, dur:r.querySelector('[data-field^=\\\"sl-tl:dur\\\"]')?.value, bar:!!r.querySelector('.sl-tl-bar')}))")
    check("S Animations-Zeitachse: Bereich sichtbar, 1 Animation mit Effekt, Dauer und Balken",
          pg.locator("#sl-timeline").count() == 1 and len(tl_rows) == 1 and tl_rows[0]["eff"] == "fade-in" and tl_rows[0]["dur"] == "0.5" and tl_rows[0]["bar"],
          tl_rows)

    # Handzettel und Notizen
    pg.keyboard.press("Control+p"); pg.wait_for_selector("#print-root .print-preview", timeout=8000); pg.wait_for_timeout(450)
    act(pg, "print:slides:mode:handout", 450)
    hp = pg.locator("#print-root .pr-page.pr-handout").count(); hc = pg.locator("#print-root .pr-ho-cell").count()
    hn = pg.eval_on_selector_all("#print-root .pr-ho-num", "els => els.map(e => e.textContent.trim())")
    check("S Handzettel: 3 Folien, Vorschau mit Foliennummern und Handzettel-Fuß",
          hp >= 1 and hc >= 4 and hn == ["Folie 1", "Folie 2", "Folie 3"] and "Handzettel" in pg.inner_text("#print-root .pp-doc"), [hp, hc, hn])
    act(pg, "print:slides:mode:notes", 450)
    npg = pg.locator("#print-root .pr-notes-page").count(); ntxt = pg.inner_text("#print-root .pp-doc")
    check("S Notizen: 3 Hochformat-Seiten mit allen Notiztexten",
          npg == 3 and all(x in ntxt for x in notes) and "Folie 1 / 3" in ntxt, [npg, [x in ntxt for x in notes]])
    pg.click('#print-root [data-action="print:close"]'); pg.wait_for_timeout(320)
    check("S Druckvorschau: geschlossen", pg.query_selector("#print-root .print-preview") is None)

    # Präsentation
    pg.locator(".sl-thumb-wrap").first.click(); pg.wait_for_timeout(260)
    pg.keyboard.press("F5"); pg.wait_for_timeout(650)
    st1 = present_state(pg)
    pg.keyboard.press("ArrowRight"); pg.wait_for_timeout(450)
    pg.keyboard.press("ArrowRight"); pg.wait_for_timeout(650)
    st2 = present_state(pg)
    shot(pg, "p8-gesamt-slides-present.png")
    pg.keyboard.press("Escape"); pg.wait_for_timeout(350)
    check("S Präsentation: F5 startet bei Folie 1 mit Übergangsklasse, Pfeil blättert zu Folie 2, Esc beendet",
          st1 is not None and "Folie 1 / 3" in st1["hint"] and "Gesamtprobe P8" in st1["txt"] and "sl-tr-push-left" in st1["cls"] and st2 is not None and "Folie 2 / 3" in st2["hint"] and "Zweite Folie" in st2["txt"] and pg.locator("#present-root .sl-present").count() == 0,
          [st1 and st1["hint"], st1 and st1["cls"], st2 and st2["hint"]])
    pg.locator(".sl-thumb-wrap").first.click(); pg.wait_for_timeout(250)
    shot(pg, "p8-gesamt-slides.png")

    # PPTX speichern und in frischem Profil öffnen
    pptx_path = os.path.join(OUT, "p8-gesamt-slides.pptx")
    with pg.expect_download(timeout=25000) as dl:
        pg.keyboard.press("Control+s")
    dl.value.save_as(pptx_path); pg.wait_for_timeout(400)
    z = zipfile.ZipFile(pptx_path)
    slide_xml = "".join(z.read(n).decode() for n in z.namelist() if n.startswith("ppt/slides/slide") and n.endswith(".xml"))
    check("S PPTX-Export: Datei mit 3 Folien, Text und Übergang vorhanden",
          pptx_path.endswith(".pptx") and os.path.getsize(pptx_path) > 10000 and sum(1 for n in z.namelist() if n.startswith("ppt/slides/slide") and n.endswith(".xml")) == 3 and "Gesamtprobe P8" in slide_xml and "push" in slide_xml,
          [os.path.getsize(pptx_path), "push" in slide_xml])
    b.close()
    b2, ctx2, pg2, errs2 = launch(pw, 1280, 900); pg2.set_default_timeout(9000)
    home(pg2, base=BASE)
    pg2.wait_for_selector("#file-input", state="attached")
    pg2.set_input_files("#file-input", os.path.abspath(pptx_path)); pg2.wait_for_selector("#app.view-slides", timeout=12000); pg2.wait_for_timeout(1000)
    th2 = pg2.locator(".sl-thumb-wrap").count()
    bg2 = pg2.evaluate("() => getComputedStyle(document.querySelector('#sl-canvas')).backgroundColor")
    html2 = pg2.evaluate("() => document.querySelector('#sl-canvas').innerHTML")
    act(pg2, "slides:tab:transitions", 180)
    tr2 = pg2.evaluate("() => document.querySelector('[data-action=\"slides:transition:push-left\"]')?.classList.contains('active')")
    note2 = pg2.input_value("#sl-notes") if pg2.query_selector("#sl-notes") else ""
    check("S PPTX-Rundlauf: frisch geöffnet 3 Folien, Master (Hintergrund/Fonts), Übergang und Notiz wieder da",
          th2 == 3 and ("238, 242, 255" in bg2 or "rgb(238, 242, 255)" in bg2) and "Georgia" in html2 and "Verdana" in html2 and tr2 and "Begrüßung" in note2,
          [th2, bg2, "Georgia" in html2, "Verdana" in html2, tr2, note2[:40]])
    REPORT["slides"]["display"] = check_display(pg2, "S", ".sl-stage", None)
    REPORT["slides"]["pptx"] = {"datei": pptx_path, "bytes": os.path.getsize(pptx_path)}
    REPORT["slides"]["errors"] = list(errs) + list(errs2)
    check("S keine JS-/Konsolenfehler (Hauptlauf und Rundlauf)", len(errs) == 0 and len(errs2) == 0, (errs + errs2)[:3])
    summary("Gesamtprobe P8 Slides"); RESULTS.clear(); b2.close()

    json.dump(REPORT, open(os.path.join(HERE, "p8-gesamt.json"), "w"), ensure_ascii=False, indent=1)
    print("GESAMTPROBE P8 FERTIG", flush=True)
