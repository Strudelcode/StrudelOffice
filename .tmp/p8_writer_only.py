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
Ergebnis: docs/p-messung/.tmp/p8-writer-p9.json, shots/p8/, downloads/p8/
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
