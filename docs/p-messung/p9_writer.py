"""P9: Writer Rechtschreibprüfung im Browser, DOCX/XLSX-Rundlauf, Druck ohne Wellenlinien.

Aufruf:
    BASE=https://strudeloffice-2lqdr6-preview.freebuff.site/ python3 docs/p-messung/p9_writer.py
Ergebnis: docs/p-messung/p9-writer.json, downloads/p9/, shots/p9/
"""
import os, sys, json, re, zipfile, shutil
from pypdf import PdfReader

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "m-messung"))
from k_common import *

BASE = os.environ.get("BASE", "https://strudeloffice-2lqdr6-preview.freebuff.site/") + "?v=p9w"
OUT = "downloads/p9"
SHOTS = "shots/p9"
os.makedirs(OUT, exist_ok=True)
os.makedirs(SHOTS, exist_ok=True)
REPORT = {}


def model(pg):
    s = pg.evaluate("() => localStorage.getItem('strudel.writer.draft')")
    return json.loads(s) if s else {}


def flat(pg):
    m = model(pg)
    return "\n".join("".join(r.get("text", "") for r in p.get("runs", [])) for p in m.get("paragraphs", []))


def hl(pg):
    return pg.evaluate("() => (window.CSS && CSS.highlights && CSS.highlights.has('wspell')) ? Array.from(CSS.highlights.get('wspell')).map(r => r.toString()) : []")


def hl_count(pg):
    return pg.evaluate("() => (window.CSS && CSS.highlights && CSS.highlights.has('wspell')) ? CSS.highlights.get('wspell').size : 0")


def dict_store(pg):
    s = pg.evaluate("() => localStorage.getItem('strudel.writer.dictionary')")
    return json.loads(s) if s else []


def clear_doc(pg):
    pg.evaluate("""() => {
  const p = document.querySelector('#w-page');
  if (!p) return;
  p.focus();
  const nodes = [];
  const w = document.createTreeWalker(p, NodeFilter.SHOW_TEXT);
  let n;
  while ((n = w.nextNode())) { if (n.nodeValue && n.nodeValue.length) nodes.push(n); }
  if (!nodes.length) return;
  const r = document.createRange();
  r.setStart(nodes[0], 0);
  r.setEnd(nodes[nodes.length - 1], nodes[nodes.length - 1].nodeValue.length);
  const s = getSelection(); s.removeAllRanges(); s.addRange(r);
}""")
    pg.wait_for_timeout(160)
    pg.keyboard.press("Backspace")
    pg.wait_for_timeout(300)


def store_text(pg, text):
    """Setzt den Dokumenttext über ein .docx (python-docx) und öffnet es im Writer."""
    from docx import Document as Docx
    d = Docx()
    for line in text.split("\n"):
        d.add_paragraph(line)
    path = os.path.join(OUT, "_tmp_input.docx")
    d.save(path)
    pg.set_input_files("#file-input", os.path.abspath(path))
    pg.wait_for_timeout(900)


def type_text(pg, text, wait=500):
    pg.click("#w-page")
    pg.keyboard.insert_text(text)
    pg.wait_for_timeout(wait)


def rect_of(pg, needle, nth=0):
    return pg.evaluate("""([needle, nth]) => {
  const page = document.querySelector('#w-page');
  if (!page) return null;
  const text = page.innerText;
  let from = 0, idx = -1;
  for (let k = 0; k <= nth; k++) {
    idx = text.indexOf(needle, from);
    if (idx < 0) return null;
    from = idx + needle.length;
  }
  const w = document.createTreeWalker(page, NodeFilter.SHOW_TEXT);
  let n, pos = 0;
  while ((n = w.nextNode())) {
    const val = n.nodeValue || '';
    if (idx >= pos && idx + needle.length <= pos + val.length) {
      const r = document.createRange();
      const s = idx - pos;
      r.setStart(n, s); r.setEnd(n, s + needle.length);
      const rc = r.getBoundingClientRect();
      return [rc.left + rc.width / 2, rc.top + rc.height / 2];
    }
    pos += val.length;
  }
  return null;
}""", [needle, nth])


def right_click(pg, needle, nth=0):
    pos = rect_of(pg, needle, nth)
    pg.mouse.click(pos[0], pos[1], button="right")
    pg.wait_for_timeout(300)
    return pos


def open_print(pg):
    loc = pg.locator('[data-action="file:print"]')
    if loc.count() == 0 or not loc.first.is_visible():
        pg.click('[data-action="writer:tab:file"]')
        loc = pg.locator('[data-action="file:print"]')
    loc.first.click()
    pg.wait_for_selector("#print-root .print-preview", timeout=8000)
    pg.wait_for_timeout(600)


def save_download(pg, path):
    with pg.expect_download(timeout=25000) as dl:
        pg.keyboard.press("Control+s")
    d = dl.value
    d.save_as(path)
    pg.wait_for_timeout(400)
    return d.suggested_filename


def open_spell(pg):
    pg.click('[data-action="writer:tab:review"]')
    pg.wait_for_timeout(220)
    pg.click('[data-action="writer:spell-open"]')
    pg.wait_for_selector("#w-spell-dialog", timeout=6000)
    pg.wait_for_timeout(350)


with sync_playwright() as p:
    b, ctx, pg, errs = launch(p, 1280, 800)
    pg.set_default_timeout(10000)
    home(pg, base=BASE)
    pg.click('[data-action="home:new:writer"]')
    pg.wait_for_selector("#app.view-writer")
    pg.wait_for_timeout(400)

    # ------------------------------------------------------------------
    # 1) Tippen, Wellenlinien, kein Cursor-Sprung, keine Fehlmarken
    # ------------------------------------------------------------------
    pg.click("#w-page")
    pg.keyboard.insert_text("Das ist ein falschh ")
    pg.wait_for_timeout(520)
    hl_after_pause = hl(pg)
    # Weiter tippen: der Schreibzeiger muss am Ende geblieben sein.
    pg.keyboard.insert_text("Wort und ein Berln.")
    pg.wait_for_timeout(520)
    doc_text = pg.inner_text("#w-page")
    cur_at_end = pg.evaluate("""() => {
  const s = getSelection();
  if (!s.rangeCount) return false;
  const r = s.getRangeAt(0);
  if (!r.collapsed) return false;
  const p = document.querySelector('#w-page .w-p');
  if (!p) return false;
  const rr = document.createRange();
  rr.selectNodeContents(p);
  rr.setEnd(r.endContainer, r.endOffset);
  return rr.toString() === p.innerText;
}""")
    check("P9 Tippen: Wellenlinie erscheint schon nach der Schreibpause (falschh)", hl_after_pause == ["falschh"], hl_after_pause)
    check("P9 Tippen: Weitertippen ohne Cursor-Sprung, Text vollständig", doc_text.strip() == "Das ist ein falschh Wort und ein Berln." and cur_at_end, [doc_text, cur_at_end])
    check("P9 Tippen: beide falschen Wörter markiert, richtige Wörter nicht", hl(pg) == ["falschh", "Berln"], hl(pg))
    REPORT["tippen"] = {"text": doc_text.strip(), "highlights": hl(pg), "cursor_am_ende": cur_at_end, "highlights_nach_pause": hl_after_pause}
    pg.screenshot(path=os.path.join(SHOTS, "p9-wellenlinie.png"))

    # Keine falschen Markierungen: Zahlen, Datum, Abkürzungen, Eigennamen, Umlaute, ß, Kompositum
    clear_doc(pg)
    valid = "Am 25.12.2026 zahlt Dr. Erika Mustermann z.B. 1.234,56 € an der Straße in Berlin. Die Haustür ist groß, die Gartentür auch."
    type_text(pg, valid, 600)
    check("P9 Keine Fehlmarken: Datum, Zahl, Abkürzung, Eigennamen, Umlaute, ß, Kompositum", hl(pg) == [], [hl(pg), pg.inner_text('#w-page')])
    REPORT["keine_fehlmarken"] = {"text": pg.inner_text("#w-page").strip(), "highlights": hl(pg)}

    # Fehlerdokument für Rechtsklick und Fenster
    clear_doc(pg)
    base_err = "Das ist falschh und auch falschh. Ein Berln und Fluxelwutz."
    type_text(pg, base_err, 600)
    check("P9 Fehlerdokument: 4 Fehler markiert (falschh x2, Berln, Fluxelwutz)", hl(pg) == ["falschh", "falschh", "Berln", "Fluxelwutz"], hl(pg))

    # Wellenlinien ein-/ausschalten
    pg.click('[data-action="writer:tab:review"]'); pg.wait_for_timeout(220)
    pg.click('[data-action="writer:spellcheck"]'); pg.wait_for_timeout(350)
    off_ok = hl_count(pg) == 0
    pg.click('[data-action="writer:spellcheck"]'); pg.wait_for_timeout(450)
    on_ok = hl(pg) == ["falschh", "falschh", "Berln", "Fluxelwutz"]
    check("P9 Schalter: Wellenlinien aus -> 0, wieder an -> 4", off_ok and on_ok, [hl_count(pg), hl(pg)])

    # ------------------------------------------------------------------
    # 2) Rechtsklick: Vorschläge, Ersetzen, Rückgängig, Alle ersetzen, Wörterbuch, Ignorieren
    # ------------------------------------------------------------------
    right_click(pg, "falschh", 0)
    menu_txt = pg.inner_text("#ctx-menu")
    sugs = pg.eval_on_selector_all("#ctx-menu .ctx-sug", "els => els.map(e => e.innerText.trim())")
    menu_html = pg.inner_html("#ctx-menu")
    check("P9 Rechtsklick: 3 Vorschläge, ähnlichster zuerst (falsch, falsche, falschen)", sugs == ["falsch", "falsche", "falschen"], sugs)
    check("P9 Rechtsklick: Menü enthält Alle ersetzen, Zum Wörterbuch hinzufügen, Ignorieren", all(x in menu_txt for x in ["Alle ersetzen", "Zum Wörterbuch hinzufügen", "Ignorieren"]) and "ctx-sug" in menu_html, menu_txt)
    REPORT["rechtsklick"] = {"vorschlaege": sugs, "menue": menu_txt}
    pg.screenshot(path=os.path.join(SHOTS, "p9-rechtsklick-vorschlaege.png"))
    pg.locator("#ctx-menu .ctx-sug").first.click(); pg.wait_for_timeout(500)
    after_one = pg.inner_text("#w-page")
    check("P9 Vorschlag anklicken: erstes falschh -> falsch, zweites bleibt markiert", after_one.strip() == "Das ist falsch und auch falschh. Ein Berln und Fluxelwutz." and hl(pg) == ["falschh", "Berln", "Fluxelwutz"], [after_one, hl(pg)])
    pg.keyboard.press("Control+z"); pg.wait_for_timeout(600)
    after_undo = pg.inner_text("#w-page")
    check("P9 Rückgängig: Ersetzen zurückgenommen, 4 Fehler wieder markiert", after_undo.strip() == base_err and hl(pg) == ["falschh", "falschh", "Berln", "Fluxelwutz"], [after_undo, hl(pg)])

    right_click(pg, "falschh", 0)
    pg.locator('#ctx-menu [data-action="writer:spell:ctx:all"]').click(); pg.wait_for_timeout(600)
    after_all = pg.inner_text("#w-page")
    check("P9 Alle ersetzen: beide falschh -> falsch", "falschh" not in after_all and after_all.strip() == "Das ist falsch und auch falsch. Ein Berln und Fluxelwutz." and hl(pg) == ["Berln", "Fluxelwutz"], [after_all, hl(pg)])
    pg.keyboard.press("Control+z"); pg.wait_for_timeout(600)
    check("P9 Rückgängig: Alle ersetzen zurückgenommen", pg.inner_text("#w-page").strip() == base_err and hl(pg) == ["falschh", "falschh", "Berln", "Fluxelwutz"], hl(pg))

    # Zum Wörterbuch hinzufügen (Fluxelwutz)
    right_click(pg, "Fluxelwutz", 0)
    pg.locator('#ctx-menu [data-action="writer:spell:ctx:add"]').click(); pg.wait_for_timeout(500)
    check("P9 Wörterbuch hinzufügen: Fluxelwutz gespeichert und nicht mehr markiert",
          "Fluxelwutz" in dict_store(pg) and hl(pg) == ["falschh", "falschh", "Berln"],
          [dict_store(pg), hl(pg)])

    # Ignorieren (Berln) im Kontextmenü
    right_click(pg, "Berln", 0)
    pg.locator('#ctx-menu [data-action="writer:spell:ctx:ignore"]').click(); pg.wait_for_timeout(500)
    check("P9 Ignorieren (Rechtsklick): Berln nicht mehr markiert, Text bleibt", hl(pg) == ["falschh", "falschh"] and "Berln" in pg.inner_text("#w-page"), [hl(pg), pg.inner_text('#w-page')])

    # ------------------------------------------------------------------
    # 3) Rechtschreibfenster: durch alle Fehler, Ändern/Alle/Ignorieren/Hinzufügen, Sprache
    # ------------------------------------------------------------------
    clear_doc(pg)
    win_text = "Das ist falschh und auch falschh. Ein Berln und ein Quuxel. Noch ein Quuxel."
    type_text(pg, win_text, 600)
    check("P9 Fenster-Vorbereitung: 5 Fehler (falschh x2, Berln, Quuxel x2)", hl(pg) == ["falschh", "falschh", "Berln", "Quuxel", "Quuxel"], hl(pg))
    open_spell(pg)
    check("P9 Rechtschreibfenster: öffnet aus Register Überprüfen mit Fehler 1 von 5", pg.inner_text("#w-sp-count").strip() == "Fehler 1 von 5" and pg.input_value("#w-sp-word") == "falsch", [pg.inner_text('#w-sp-count'), pg.input_value('#w-sp-word')])
    check("P9 Rechtschreibfenster: Schaltflächen Ändern, Ändern alle, Ignorieren, Ignorieren alle, Hinzufügen", all(pg.locator(f'#w-spell-dialog [data-action="writer:spell:{a}"]').count() == 1 for a in ["change", "change-all", "ignore", "ignore-all", "add"]))
    pg.screenshot(path=os.path.join(SHOTS, "p9-rechtschreibfenster.png"))
    # Navigation
    pg.click('#w-spell-dialog [data-action="writer:spell:next"]'); pg.wait_for_timeout(250)
    nav_next = pg.inner_text("#w-sp-count").strip()
    pg.click('#w-spell-dialog [data-action="writer:spell:prev"]'); pg.wait_for_timeout(250)
    nav_prev = pg.inner_text("#w-sp-count").strip()
    check("P9 Rechtschreibfenster: Weiter/Zurück zählt Fehler 2 von 5 und zurück 1 von 5", nav_next == "Fehler 2 von 5" and nav_prev == "Fehler 1 von 5", [nav_next, nav_prev])
    # Eigene Sprache
    pg.select_option("#w-sp-lang", "Deutsch (Österreich)"); pg.wait_for_timeout(220)
    pg.click('#w-spell-dialog [data-action="writer:spell:next"]'); pg.wait_for_timeout(250)
    lang_ok = pg.input_value("#w-sp-lang") == "Deutsch (Österreich)"
    pg.click('#w-spell-dialog [data-action="writer:spell:prev"]'); pg.wait_for_timeout(250)
    pg.select_option("#w-sp-lang", "Deutsch (Deutschland)"); pg.wait_for_timeout(220)
    check("P9 Rechtschreibfenster: Feld für eigene Sprache (Wörterbuchsprache) wirkt", lang_ok, pg.input_value("#w-sp-lang"))
    # Ändern (erster Fehler)
    pg.click('#w-spell-dialog [data-action="writer:spell:change"]'); pg.wait_for_timeout(550)
    after_change = pg.inner_text("#w-page")
    check("P9 Fenster Ändern: erstes falschh -> falsch, Fehler 1 von 4", after_change.strip() == "Das ist falsch und auch falschh. Ein Berln und ein Quuxel. Noch ein Quuxel." and pg.inner_text("#w-sp-count").strip() == "Fehler 1 von 4", [after_change, pg.inner_text('#w-sp-count')])
    # Ändern alle (zweites falschh)
    pg.click('#w-spell-dialog [data-action="writer:spell:change-all"]'); pg.wait_for_timeout(600)
    after_all2 = pg.inner_text("#w-page")
    check("P9 Fenster Ändern alle: restliches falschh -> falsch, Fehler 1 von 3", "falschh" not in after_all2 and pg.inner_text("#w-sp-count").strip() == "Fehler 1 von 3", [after_all2, pg.inner_text('#w-sp-count')])
    # Ignorieren (Berln)
    pg.click('#w-spell-dialog [data-action="writer:spell:ignore"]'); pg.wait_for_timeout(500)
    ignored_ok = pg.inner_text("#w-sp-count").strip() == "Fehler 1 von 2" and hl(pg) == ["Quuxel", "Quuxel"]
    check("P9 Fenster Ignorieren: Berln übersprungen, Fehler 1 von 2, nur Quuxel markiert", ignored_ok, [pg.inner_text('#w-sp-count'), hl(pg)])
    # Hinzufügen (Quuxel) -> beide Vorkommen weg
    pg.click('#w-spell-dialog [data-action="writer:spell:add"]'); pg.wait_for_timeout(550)
    add_ok = pg.inner_text("#w-sp-count").strip() == "Fehler 0 von 0" and "Keine Rechtschreibfehler gefunden." in pg.inner_text("#w-spell-dialog") and "Quuxel" in dict_store(pg) and "Fluxelwutz" in dict_store(pg)
    check("P9 Fenster Hinzufügen: Quuxel im Wörterbuch, beide Vorkommen weg, Fehler 0 von 0", add_ok, [pg.inner_text('#w-sp-count'), dict_store(pg), hl(pg)])
    chips = pg.eval_on_selector_all(".w-sp-chip", "els => els.map(e => e.getAttribute('data-word'))")
    check("P9 Wörterbuch anzeigen: eigene Wörter Fluxelwutz und Quuxel im Fenster", set(chips) >= {"Fluxelwutz", "Quuxel"}, chips)
    pg.screenshot(path=os.path.join(SHOTS, "p9-woerterbuch.png"))
    # Wörterbuch löschen (Fluxelwutz)
    pg.locator('.w-sp-chip[data-word="Fluxelwutz"] .w-sp-chip-del').click(); pg.wait_for_timeout(400)
    chips2 = pg.eval_on_selector_all(".w-sp-chip", "els => els.map(e => e.getAttribute('data-word'))")
    check("P9 Wörterbuch löschen: Fluxelwutz entfernt, Quuxel bleibt", "Fluxelwutz" not in dict_store(pg) and "Quuxel" in dict_store(pg) and "Fluxelwutz" not in chips2 and "Quuxel" in chips2, [dict_store(pg), chips2])
    pg.click('#w-spell-dialog [data-action="writer:spell:close"]'); pg.wait_for_timeout(350)
    check("P9 Fenster Schließen: Dialog weg", pg.locator("#w-spell-dialog").count() == 0)

    # Neuladen: Wörterbuch bleibt, Text bleibt
    pg.reload(); pg.wait_for_timeout(1000)
    if pg.locator('[data-action="home:open:writer"]').count():
        pg.click('[data-action="home:open:writer"]'); pg.wait_for_timeout(900)
    reload_dict = dict_store(pg)
    reload_text = pg.inner_text("#w-page")
    reload_hl = hl(pg)
    check("P9 Neuladen: Wörterbuch (Quuxel) bleibt erhalten", reload_dict == ["Quuxel"], reload_dict)
    check("P9 Neuladen: Text bleibt, Quuxel nicht markiert, Berln wieder markiert", reload_text.strip() == "Das ist falsch und auch falsch. Ein Berln und ein Quuxel. Noch ein Quuxel." and "Quuxel" not in reload_hl and "Berln" in reload_hl, [reload_text, reload_hl])
    REPORT["worterbuch"] = {"nach_neuladen": reload_dict, "highlights": reload_hl}

    # ------------------------------------------------------------------
    # 4) Datei mit Fehlern öffnen, Anzeige 480/800/1280, Druck/PDF ohne Wellenlinien
    # ------------------------------------------------------------------
    from docx import Document as Docx
    src_docx = os.path.join(OUT, "p9-fehler.docx")
    d = Docx()
    d.add_paragraph("Am 25.12.2026 schreibt Dr. Erika Mustermann einen falschh Brief.")
    d.add_paragraph("Die Straße in Berlin hat eine Haustür und ein Berln.")
    d.save(src_docx)
    pg.set_input_files("#file-input", os.path.abspath(src_docx))
    pg.wait_for_timeout(1000)
    file_text = pg.inner_text("#w-page")
    file_hl = hl(pg)
    check("P9 Datei öffnen: falschh und Berln markiert, Datum/Name/Straße/Haustür nicht", file_hl == ["falschh", "Berln"] and "falschh" in file_text and "Haustür" in file_text, [file_hl, file_text])

    display = {}
    for w in (480, 800, 1280):
        pg.set_viewport_size({"width": w, "height": 800})
        pg.wait_for_timeout(350)
        info = pg.evaluate("""() => {
  const de = document.documentElement;
  const main = document.querySelector('.writer-main');
  const r = main ? main.getBoundingClientRect() : null;
  return {overflow: de.scrollWidth > window.innerWidth + 1, sw: de.scrollWidth, iw: window.innerWidth,
          main: r ? {l: r.left, r: r.right, w: r.width, h: r.height} : null,
          pageVisible: !!(document.querySelector('#w-page') && document.querySelector('#w-page').getBoundingClientRect().width > 0),
          hl: (window.CSS && CSS.highlights && CSS.highlights.has('wspell')) ? CSS.highlights.get('wspell').size : 0};
}""")
        display[str(w)] = info
        check(f"P9 Anzeige {w}px: kein Überlauf, Seite sichtbar, Markierungen bleiben", (not info["overflow"]) and info["main"] and info["main"]["w"] > 0 and info["pageVisible"] and info["hl"] == 2, info)
        if w == 480:
            pg.screenshot(path=os.path.join(SHOTS, "p9-480.png"))
    pg.set_viewport_size({"width": 1280, "height": 800}); pg.wait_for_timeout(350)
    REPORT["anzeige"] = display

    # Druck/PDF ohne Wellenlinien
    open_print(pg)
    print_info = pg.evaluate("""() => {
  const pr = document.querySelector('#print-root');
  const html = pr ? pr.innerHTML : '';
  let hlInPrint = 0;
  if (window.CSS && CSS.highlights && CSS.highlights.has('wspell')) {
    for (const r of CSS.highlights.get('wspell')) {
      if (pr && (pr.contains(r.startContainer) || pr.contains(r.endContainer))) hlInPrint++;
    }
  }
  return {hasWspellClass: html.includes('wspell'), hasWavy: /wavy|wspell|underline\\s+wavy/i.test(html),
          hlInPrint, text: pr ? pr.innerText : '', pages: pr ? pr.querySelectorAll('.pr-writer .w-sheet').length : 0};
}""")
    pdf_path = os.path.join(OUT, "p9-writer.pdf")
    pg.pdf(path=pdf_path, prefer_css_page_size=True, print_background=True)
    rd = PdfReader(pdf_path)
    pdf_text = "\n".join((pgx.extract_text() or "") for pgx in rd.pages)
    check("P9 Druck: Vorschau zeigt Text ohne wavy/wspell und ohne Highlight-Bereiche im Druck", (not print_info["hasWspellClass"]) and (not print_info["hasWavy"]) and print_info["hlInPrint"] == 0 and "falschh" in print_info["text"] and "Berln" in print_info["text"], print_info)
    check("P9 PDF: Text der Fehler steht im PDF, keine Markierungs-Klassen", "falschh" in pdf_text and "Berln" in pdf_text and len(rd.pages) >= 1, [len(rd.pages), pdf_text[:160]])
    pg.screenshot(path=os.path.join(SHOTS, "p9-druck-ohne-wellenlinien.png"))
    pg.click('#print-root [data-action="print:close"]'); pg.wait_for_timeout(350)

    # ------------------------------------------------------------------
    # 5) Fehler im Fenster korrigieren, DOCX speichern und neu öffnen
    # ------------------------------------------------------------------
    open_spell(pg)
    check("P9 Datei: Fenster beginnt bei Fehler 1 von 2", pg.inner_text("#w-sp-count").strip() == "Fehler 1 von 2", pg.inner_text('#w-sp-count'))
    pg.click('#w-spell-dialog [data-action="writer:spell:change"]'); pg.wait_for_timeout(450)
    # Nach der ersten Korrektur ist Berln der aktuelle Fehler; Vorschlag Berlin.
    pg.click('#w-spell-dialog [data-action="writer:spell:change"]'); pg.wait_for_timeout(500)
    corrected = pg.inner_text("#w-page")
    check("P9 Datei ändern: falschh -> falsch, Berln -> Berlin, keine Fehler mehr", "falschh" not in corrected and "Berln" not in corrected and "falsch Brief" in corrected and "Berlin" in corrected and hl(pg) == [], [corrected, hl(pg)])
    pg.click('#w-spell-dialog [data-action="writer:spell:close"]'); pg.wait_for_timeout(300)
    fixed_docx = os.path.join(OUT, "p9-korrigiert.docx")
    sugg_name = save_download(pg, fixed_docx)
    with zipfile.ZipFile(fixed_docx) as z:
        xml = z.read("word/document.xml").decode("utf-8")
    docx_text = re.sub(r"<[^>]+>", "", xml)
    docx_ok = ("falsch Brief" in docx_text and "Berlin" in docx_text and "falschh" not in docx_text and "Berln" not in docx_text
               and "w:highlight" not in xml and "wspell" not in xml and "wavy" not in xml)
    check("P9 DOCX: korrigierter Text, keine Wellenlinien-/Highlight-Auszeichnung in document.xml", docx_ok, docx_text[:200])
    REPORT["docx"] = {"datei": fixed_docx, "bytes": os.path.getsize(fixed_docx), "vorgabe": sugg_name, "xml_wspell": "wspell" in xml, "text": docx_text[:300]}
    # Wieder öffnen, Text stimmt, Wörterbuch bleibt
    pg.set_input_files("#file-input", os.path.abspath(fixed_docx))
    pg.wait_for_timeout(1000)
    reopen_text = pg.inner_text("#w-page")
    reopen_hl = hl(pg)
    reopen_dict = dict_store(pg)
    check("P9 DOCX wieder öffnen: Text korrigiert, 0 Fehler, Wörterbuch bleibt", "falsch Brief" in reopen_text and "Berlin" in reopen_text and "falschh" not in reopen_text and reopen_hl == [] and reopen_dict == ["Quuxel"], [reopen_text, reopen_hl, reopen_dict])

    # Wörterbuch im Fenster noch da und löschbar
    open_spell(pg)
    dict_after_reopen = pg.eval_on_selector_all(".w-sp-chip", "els => els.map(e => e.getAttribute('data-word'))")
    pg.locator('.w-sp-chip[data-word="Quuxel"] .w-sp-chip-del').click(); pg.wait_for_timeout(400)
    check("P9 Wörterbuch nach Datei-Rundlauf: Quuxel sichtbar und löschbar", "Quuxel" in dict_after_reopen and dict_store(pg) == [], [dict_after_reopen, dict_store(pg)])
    pg.click('#w-spell-dialog [data-action="writer:spell:close"]'); pg.wait_for_timeout(300)
    check("P9 Writer: keine JS-/Konsolenfehler im ganzen Lauf", len(errs) == 0, errs[:3])
    b.close()

    # ------------------------------------------------------------------
    # 6) XLSX-Rundlauf: Text mit Rechtschreibfehlern bleibt unverändert
    # ------------------------------------------------------------------
    from openpyxl import Workbook, load_workbook
    src_xlsx = os.path.join(OUT, "p9-text.xlsx")
    wb = Workbook(); ws = wb.active
    ws["A1"] = "falschh"; ws["B1"] = "Berln"; ws["C1"] = "Berlin"
    ws["A2"] = 5; ws["B2"] = "=A2*2"; wb.save(src_xlsx)
    b, ctx, pg, errs = launch(p, 1280, 800); pg.set_default_timeout(10000)
    home(pg, base=BASE)
    pg.click('[data-action="home:open:calc"]'); pg.wait_for_selector("#app.view-calc"); pg.wait_for_timeout(400)
    pg.set_input_files("#file-input", os.path.abspath(src_xlsx)); pg.wait_for_timeout(900)
    before = [pg.inner_text(f'[data-action="calc:cell:{r}:{c}"]').strip() for r, c in ((1,1),(1,2),(1,3),(2,2))]
    had_hl = pg.evaluate("() => !!(window.CSS && CSS.highlights && CSS.highlights.has('wspell'))")
    fixed_xlsx = os.path.join(OUT, "p9-text-rundlauf.xlsx")
    with pg.expect_download(timeout=25000) as dl:
        pg.keyboard.press("Control+s")
    dl.value.save_as(fixed_xlsx); pg.wait_for_timeout(400)
    b.close()
    wb2 = load_workbook(fixed_xlsx)
    ws2 = wb2.active
    after = [ws2["A1"].value, ws2["B1"].value, ws2["C1"].value, ws2["B2"].value]
    check("P9 XLSX: Datei mit Textfehlern geöffnet, keine Rechtschreibmarken in Calc, Werte stimmen", before[:3] == ["falschh", "Berln", "Berlin"] and before[3] == "10" and not had_hl, [before, had_hl])
    check("P9 XLSX Rundlauf: gespeichert und wieder gelesen, Text und Formel unverändert", after == ["falschh", "Berln", "Berlin", "=A2*2"], after)
    REPORT["xlsx"] = {"datei": fixed_xlsx, "bytes": os.path.getsize(fixed_xlsx), "werte": after}

summary("P9 Writer")
fails = [r for r in RESULTS if not r[1]]
REPORT["checks"] = {"ok": len(RESULTS) - len(fails), "fails": len(fails), "details": [{"name": n, "ok": ok} for n, ok, _ in RESULTS]}
json.dump(REPORT, open(os.path.join(HERE, "p9-writer.json"), "w"), ensure_ascii=False, indent=1)
if fails:
    raise SystemExit(1)
