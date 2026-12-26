"""P2: Writer-Fußnoten und Inhaltsverzeichnis im Browser, PDF und .docx-Rundlauf.

Prüft auf der Vorschau (oder lokal mit BASE):
  * zwei Fußnoten auf verschiedenen Seiten, Seitenzuordnung, Nummerierung
  * Löschen mit Neunummerierung, Rückgängig/Wiederholen (Löschen und Einfügen)
  * Inhaltsverzeichnis aus Überschrift 1/2/3, Füllpunkte, Seitenzahlen, Klick-Sprung
  * Aktualisieren nach Textänderung, Verzeichnis zählt nicht als Überschrift
  * PDF-Druck mit Marken, Fußnotentext und passenden Verzeichnis-Seitenzahlen
  * .docx-Export als echte Word-Fußnoten (footnotes.xml) und echtes TOC-Feld
  * unabhängige Gegenprüfung mit zipfile/ElementTree und python-docx
  * Wiedereinlesen der .docx in frischem Browserprofil

Aufruf:
    BASE=https://strudeloffice-2lqdr6-preview.freebuff.site/ python3 docs/p-messung/p2_writer.py
Ergebnis: docs/p-messung/p2-writer.json, downloads/p2/, shots/p2/
"""
import os, sys, json, re, zipfile, xml.etree.ElementTree as ET
from pypdf import PdfReader

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "m-messung"))
from k_common import *

BASE = os.environ.get("BASE", "https://strudeloffice-2lqdr6-preview.freebuff.site/") + "?v=p2writer"
OUT = "downloads/p2"
SHOTS = "shots/p2"
os.makedirs(OUT, exist_ok=True)
os.makedirs(SHOTS, exist_ok=True)
REPORT = {}

W = "{http://schemas.openxmlformats.org/wordprocessingml/2006/main}"


def model(pg):
    s = pg.evaluate("() => localStorage.getItem('strudel.writer.draft')")
    return json.loads(s) if s else {}


def save_dl(pg, path):
    with pg.expect_download(timeout=25000) as dl:
        pg.keyboard.press("Control+s")
    d = dl.value
    d.save_as(path)
    pg.wait_for_timeout(400)
    return d.suggested_filename


def open_print(pg):
    loc = pg.locator('[data-action="file:print"]')
    if loc.count() == 0:
        pg.click('[data-action="writer:tab:file"]')
        loc = pg.locator('[data-action="file:print"]')
    loc.first.click()
    pg.wait_for_selector("#print-root .print-preview", timeout=8000)
    pg.wait_for_timeout(600)


def refs(pg):
    return pg.locator("#w-page .w-fnref").all_inner_texts()


def fn_texts(pg):
    return pg.locator("#w-page .w-fn-text").all_inner_texts()


def fn_per_page(pg):
    return pg.eval_on_selector_all(
        "#w-page .w-sheet",
        "els => els.map(s => [...s.querySelectorAll('.w-fn')].map(f => f.textContent.trim()))",
    )


def toc_entries(pg):
    return pg.eval_on_selector_all(
        "#w-page .w-toc-entry",
        "els => els.map(e => ({text: e.querySelector('.w-toc-text')?.textContent || '', page: e.querySelector('.w-toc-page')?.textContent || '', target: e.dataset.tocTarget || '', level: e.dataset.tocLevel || '', dots: !!e.querySelector('.w-toc-dots'), link: !!e.querySelector('a.w-toc-link')}))",
    )


def add_footnote(pg, para, text):
    para.click()
    pg.wait_for_timeout(140)
    pg.keyboard.press("End")
    pg.wait_for_timeout(90)
    pg.click('[data-action="writer:tab:references"]')
    pg.wait_for_timeout(140)
    pg.click('[data-action="writer:footnote"]')
    pg.wait_for_timeout(340)
    pg.keyboard.insert_text(text)
    pg.wait_for_timeout(300)


def selection_para(pg):
    return pg.evaluate(
        "() => { const s=window.getSelection(); const n=s.anchorNode; if(!n) return null; const e=n.nodeType===1?n:n.parentElement; const p=e.closest('.w-p'); return p ? {style:p.getAttribute('data-style')||'', text:p.textContent.slice(0,60), pi:p.getAttribute('data-pi')||''} : null; }"
    )


def norm(s):
    return re.sub(r"\s+", " ", s).strip()


def pdf_runs(path):
    """Textstücke je PDF-Seite mit Größe und Position (für den Markennachweis)."""
    rd = PdfReader(path)
    pages = []
    for page in rd.pages:
        runs = []

        def visit(text, cm, tm, font_dict, font_size):
            t = text.strip()
            if t:
                x = tm[4] * cm[0] + tm[5] * cm[2] + cm[4]
                y = tm[4] * cm[1] + tm[5] * cm[3] + cm[5]
                runs.append({"t": t, "size": round(float(font_size), 1), "x": round(x, 1), "y": round(y, 1)})

        page.extract_text(visitor_text=visit)
        pages.append(runs)
    return pages


def has_marker(runs, needle, digit, min_size=0.0, max_size=99.0):
    """Kleine hochgestellte Ziffer nahe der Zeile mit `needle`."""
    line = next((r for r in runs if needle in r["t"] and min_size <= r["size"] <= max_size), None)
    if not line:
        return False
    return any(r["t"] == digit and r["size"] < 12.0 and abs(r["y"] - line["y"]) < 10.0 for r in runs)


with sync_playwright() as pw:
    # ------------------------------------------------------------------
    # 1) Dokument mit zwei Überschriften, Seitenumbruch und zwei Fußnoten
    # ------------------------------------------------------------------
    b, ctx, pg, errs = launch(pw, 1400, 900)
    pg.set_default_timeout(9000)
    home(pg, base=BASE)
    pg.click('[data-action="home:new:writer"]')
    pg.wait_for_selector("#app.view-writer")
    pg.wait_for_timeout(400)
    pg.click("#w-page .w-p")
    pg.keyboard.press("Control+a")
    pg.keyboard.press("Backspace")
    pg.wait_for_timeout(150)
    for i, line in enumerate(["Kapitel Eins", "Absatz mit Fußnote.", "Kapitel Zwei", "Mehr Text."]):
        pg.keyboard.insert_text(line)
        if i < 3:
            pg.keyboard.press("Enter")
            pg.wait_for_timeout(70)
    pg.wait_for_timeout(350)

    # Überschrift 1 für Kapitel Eins und Kapitel Zwei; Seitenumbruch vor Kapitel Zwei.
    pg.locator("#w-page .w-p").nth(0).click(); pg.wait_for_timeout(100)
    pg.click('[data-action="writer:tab:start"]')
    pg.click('[data-action="writer:style:h1"]'); pg.wait_for_timeout(260)
    pg.locator("#w-page .w-p").nth(2).click(); pg.wait_for_timeout(100)
    pg.click('[data-action="writer:style:h1"]'); pg.wait_for_timeout(260)
    pg.locator("#w-page .w-p").nth(2).click(); pg.wait_for_timeout(100)
    pg.keyboard.press("Home")
    pg.click('[data-action="writer:tab:layout"]'); pg.wait_for_timeout(140)
    pg.click('[data-action="writer:page-break"]'); pg.wait_for_timeout(420)
    check("P2 Fußnoten: Dokument hat 2 Seiten nach Seitenumbruch", pg.locator("#w-page .w-sheet").count() == 2, pg.locator("#w-page .w-sheet").count())

    # Fußnote 1 auf Seite 1 (Kapitel Eins), Fußnote 2 auf Seite 2 (Mehr Text.).
    add_footnote(pg, pg.locator("#w-page .w-p").nth(0), "Erste Fußnote")
    check("P2 Fußnoten: Einfügen setzt Marke und Text (erste Fußnote)", refs(pg) == ["1"] and fn_texts(pg) == ["Erste Fußnote"], [refs(pg), fn_texts(pg)])
    add_footnote(pg, pg.locator("#w-page .w-p", has_text="Mehr Text."), "Zweite Fußnote")
    per_page = fn_per_page(pg)
    m = model(pg)
    REPORT["fussnoten"] = {"refs": refs(pg), "texte": fn_texts(pg), "pro_seite": per_page, "modell_footnotes": m.get("footnotes")}
    check("P2 Fußnoten: zwei Fußnoten fortlaufend nummeriert (1, 2)", refs(pg) == ["1", "2"] and len(m.get("footnotes", [])) == 2, [refs(pg), m.get("footnotes")])
    check("P2 Fußnoten: Seitenzuordnung – Seite 1 nur erste, Seite 2 nur zweite Fußnote", len(per_page) == 2 and per_page[0] == ["1Erste Fußnote"] and per_page[1] == ["2Zweite Fußnote"], per_page)
    pg.screenshot(path=os.path.join(SHOTS, "p2-writer-fussnoten-fenster.png"))
    pg.eval_on_selector("#w-scroll", "(el)=>{el.scrollTop=430}"); pg.wait_for_timeout(280)
    pg.screenshot(path=os.path.join(SHOTS, "p2-writer-fussnoten-seite1.png"))
    pg.eval_on_selector("#w-scroll", "(el)=>{el.scrollTop=1640}"); pg.wait_for_timeout(280)
    pg.screenshot(path=os.path.join(SHOTS, "p2-writer-fussnoten-seite2.png"))
    pg.eval_on_selector("#w-scroll", "(el)=>{el.scrollTop=0}"); pg.wait_for_timeout(220)

    # ------------------------------------------------------------------
    # 2) Löschen neu nummerieren, Rückgängig/Wiederholen (Löschen + Einfügen)
    # ------------------------------------------------------------------
    pg.locator("#w-page .w-fnref").first.click(); pg.wait_for_timeout(160)
    pg.click('[data-action="writer:footnote-del"]'); pg.wait_for_timeout(380)
    per_del = fn_per_page(pg)
    check("P2 Fußnoten: Löschen der ersten Fußnote nummeriert die zweite auf 1 neu", refs(pg) == ["1"] and fn_texts(pg) == ["Zweite Fußnote"] and per_del[0] == [] and per_del[1] == ["1Zweite Fußnote"], [refs(pg), fn_texts(pg), per_del])
    pg.keyboard.press("Control+z"); pg.wait_for_timeout(360)
    per_undo = fn_per_page(pg)
    check("P2 Fußnoten: Rückgängig stellt beide Fußnoten und Nummern 1, 2 wieder her", refs(pg) == ["1", "2"] and fn_texts(pg) == ["Erste Fußnote", "Zweite Fußnote"] and per_undo == [["1Erste Fußnote"], ["2Zweite Fußnote"]], [refs(pg), fn_texts(pg), per_undo])
    pg.keyboard.press("Control+y"); pg.wait_for_timeout(360)
    check("P2 Fußnoten: Wiederholen löscht erneut und nummeriert neu", refs(pg) == ["1"] and fn_texts(pg) == ["Zweite Fußnote"], [refs(pg), fn_texts(pg)])
    pg.keyboard.press("Control+z"); pg.wait_for_timeout(360)
    # Einfügen rückgängig/wiederholen: dritte Fußnote, dann Strg+Z / Strg+Y / Strg+Z.
    pg.locator("#w-page .w-p", has_text="Kapitel Eins").click(); pg.wait_for_timeout(140)
    pg.keyboard.press("End"); pg.wait_for_timeout(80)
    pg.click('[data-action="writer:tab:references"]'); pg.wait_for_timeout(130)
    pg.click('[data-action="writer:footnote"]'); pg.wait_for_timeout(340)
    refs3 = refs(pg)
    pg.locator("#w-page .w-p", has_text="Kapitel Eins").click(); pg.wait_for_timeout(140)
    pg.keyboard.press("Control+z"); pg.wait_for_timeout(360)
    after_undo_ins = refs(pg)
    pg.keyboard.press("Control+y"); pg.wait_for_timeout(360)
    after_redo_ins = refs(pg)
    pg.keyboard.press("Control+z"); pg.wait_for_timeout(360)
    after_undo2 = refs(pg)
    check("P2 Fußnoten: Rückgängig/Wiederholen funktioniert auch für das Einfügen", refs3 == ["1", "2", "3"] and after_undo_ins == ["1", "2"] and after_redo_ins == ["1", "2", "3"] and after_undo2 == ["1", "2"], [refs3, after_undo_ins, after_redo_ins, after_undo2])

    # ------------------------------------------------------------------
    # 3) Inhaltsverzeichnis einfügen, Füllpunkte, Klick-Sprung
    # ------------------------------------------------------------------
    pg.click('[data-action="writer:tab:references"]'); pg.wait_for_timeout(140)
    pg.click('[data-action="writer:toc"]'); pg.wait_for_timeout(430)
    toc0 = toc_entries(pg)
    hint = pg.locator("#app .hint", has_text="Überschrift").first.inner_text() if pg.locator("#app .hint", has_text="Überschrift").count() else ""
    REPORT["toc"] = {"vor_update": toc0, "hint": hint}
    check("P2 Verzeichnis: Einträge für Überschrift 1 und 2 mit Text, Seite und Füllpunkten", [t["text"] for t in toc0] == ["Kapitel Eins", "Kapitel Zwei"] and [t["page"] for t in toc0] == ["1", "2"] and all(t["dots"] and t["link"] for t in toc0), toc0)
    check("P2 Verzeichnis: Verzeichnis zählt nicht als Überschrift (Hinweis 2 Überschriften, 2 Fußnoten)", "2 Überschrift(en)" in hint and "2 Fußnote(n)" in hint, hint)
    pg.locator("#w-page .w-toc-entry").nth(1).locator("a").click(); pg.wait_for_timeout(320)
    jump = selection_para(pg)
    pg.screenshot(path=os.path.join(SHOTS, "p2-writer-verzeichnis-sprung.png"))
    check("P2 Verzeichnis: Klick auf Eintrag springt zur Überschrift (Kapitel Zwei)", jump and jump.get("style") == "h1" and "Kapitel Zwei" in jump.get("text", ""), jump)

    # Textänderung an Überschrift 1, danach Verzeichnis aktualisieren.
    # Am rechten Textende der Überschrift klicken (dort steht die Fußnotenmarke).
    hspan = pg.locator('#w-page .w-p[data-style="h1"]').first.locator("span").first
    hbox = hspan.bounding_box()
    hspan.click(position={"x": max(2.0, hbox["width"] - 2.0), "y": hbox["height"] / 2.0}); pg.wait_for_timeout(160)
    pg.keyboard.insert_text(" Neu"); pg.wait_for_timeout(340)
    pg.click('[data-action="writer:tab:references"]'); pg.wait_for_timeout(140)
    pg.click('[data-action="writer:toc-update"]'); pg.wait_for_timeout(430)
    toc1 = toc_entries(pg)
    m = model(pg)
    styles = [p.get("style") for p in m.get("paragraphs", [])]
    headings = sum(1 for s in styles if s in ("title", "h1", "h2", "h3"))
    toc_paras = sum(1 for s in styles if s == "toc")
    REPORT["toc"].update({"nach_update": toc1, "ueberschriften_modell": headings, "toc_absaetze_modell": toc_paras})
    check("P2 Verzeichnis: Aktualisieren übernimmt geänderten Überschrifttext und Seitenzahlen", [t["text"] for t in toc1] == ["Kapitel Eins Neu", "Kapitel Zwei"] and [t["page"] for t in toc1] == ["1", "2"], toc1)
    check("P2 Verzeichnis: Verzeichnis selbst wird nicht als Überschrift gezählt (2 Überschriften, 3 TOC-Absätze)", headings == 2 and toc_paras == 3, [headings, toc_paras, styles])
    check("P2 Verzeichnis: nach Seitenumbruch/Verzeichnis weiterhin 2 Seiten", pg.locator("#w-page .w-sheet").count() == 2, pg.locator("#w-page .w-sheet").count())
    pg.eval_on_selector("#w-scroll", "(el)=>{el.scrollTop=0}"); pg.wait_for_timeout(250)
    pg.screenshot(path=os.path.join(SHOTS, "p2-writer-verzeichnis-fenster.png"))

    # ------------------------------------------------------------------
    # 4) PDF-Druck: Seiten, Fußnoten, Verzeichnis-Seitenzahlen
    # ------------------------------------------------------------------
    open_print(pg)
    preview_pages = pg.locator("#print-root .pr-writer .w-sheet").count()
    preview_fn = pg.eval_on_selector_all("#print-root .pr-writer .w-sheet", "els => els.map(s => [...s.querySelectorAll('.w-fn')].map(f => f.textContent.trim()))")
    preview_toc = pg.eval_on_selector_all("#print-root .w-toc-entry", "els => els.map(e => ({text:e.querySelector('.w-toc-text')?.textContent||'', page:e.querySelector('.w-toc-page')?.textContent||''}))")
    pdf_path = os.path.join(OUT, "p2-writer.pdf")
    pg.pdf(path=pdf_path, prefer_css_page_size=True, print_background=True)
    pg.click('#print-root [data-action="print:close"]'); pg.wait_for_timeout(300)
    rd = PdfReader(pdf_path)
    texts = [p.extract_text() or "" for p in rd.pages]
    sizes = [[round(float(p.mediabox.width), 1), round(float(p.mediabox.height), 1)] for p in rd.pages]
    n1 = norm(texts[0]) if texts else ""
    n2 = norm(texts[1]) if len(texts) > 1 else ""
    runs = pdf_runs(pdf_path)
    REPORT["pdf"] = {"datei": pdf_path, "bytes": os.path.getsize(pdf_path), "seiten_pdf": len(rd.pages), "seiten_vorschau": preview_pages, "groessen_pt": sizes, "text_seite1": n1[:500], "text_seite2": n2[:500], "marken": runs, "preview_fn": preview_fn, "preview_toc": preview_toc}
    check("P2 PDF: Vorschau und PDF haben 2 Seiten A4 hoch", len(rd.pages) == 2 and preview_pages == 2 and all(abs(w - 595.3) < 1.5 and abs(h - 841.9) < 1.5 for w, h in sizes), [len(rd.pages), preview_pages, sizes])
    fn_ok = len(texts) >= 2 and "Erste Fußnote" in texts[0] and "Zweite Fußnote" in texts[1] and "Zweite Fußnote" not in texts[0] and "Erste Fußnote" not in texts[1]
    check("P2 PDF: Fußnotentext steht auf der richtigen Seite (Erste auf Seite 1, Zweite auf Seite 2)", fn_ok, [n1[-160:], n2[-160:]])
    # Marken: kleine hochgestellte Ziffer auf der Zeile der Fußnotenstelle.
    mark1 = has_marker(runs[0], "Kapitel Eins", "1", min_size=20.0) if runs else False
    mark2 = has_marker(runs[1], "Mehr Text.", "2") if len(runs) > 1 else False
    check("P2 PDF: Fußnotenmarken (hochgestellte Zahlen) stehen am Text", mark1 and mark2, [runs[0] if runs else [], runs[1] if len(runs) > 1 else []])
    toc_ok = "Inhaltsverzeichnis" in n1 and "Kapitel Eins Neu" in n1 and "Kapitel Zwei" in n1 and "Kapitel Zwei" in n2
    check("P2 PDF: Verzeichnis steht auf Seite 1, Eintrag Kapitel Zwei zeigt Seite 2 und Überschrift steht auf Seite 2", toc_ok and preview_toc == [{"text": "Kapitel Eins Neu", "page": "1"}, {"text": "Kapitel Zwei", "page": "2"}], [n1[:300], preview_toc])
    check("P2 PDF: Vorschau-Fußnoten je Seite wie im Dokument", preview_fn == [["1Erste Fußnote"], ["2Zweite Fußnote"]], preview_fn)

    # ------------------------------------------------------------------
    # 5) .docx speichern
    # ------------------------------------------------------------------
    pg.locator("#w-page .w-p").first.click(); pg.wait_for_timeout(140)
    docx_path = os.path.join(OUT, "p2-writer.docx")
    suggested = save_dl(pg, docx_path)
    save_errs = list(errs)
    REPORT["docx"] = {"datei": docx_path, "bytes": os.path.getsize(docx_path), "vorgabe": suggested, "errors": save_errs}
    check("P2 docx: Speichern als .docx ohne JS-/Konsolenfehler", os.path.exists(docx_path) and os.path.getsize(docx_path) > 2000 and len(save_errs) == 0, [os.path.getsize(docx_path) if os.path.exists(docx_path) else 0, save_errs[:2]])
    b.close()

    # ------------------------------------------------------------------
    # 6) Unabhängige Gegenprüfung: ZIP/XML und python-docx
    # ------------------------------------------------------------------
    zf = zipfile.ZipFile(docx_path)
    names = zf.namelist()
    FN = W + "footnote"
    ID = W + "id"
    root_fn = ET.fromstring(zf.read("word/footnotes.xml"))
    notes = [f for f in root_fn.findall(FN) if int(f.attrib.get(ID, "0")) > 0]
    note_texts = ["".join(t.text or "" for t in f.iter(W + "t")).strip() for f in notes]
    doc_xml = zf.read("word/document.xml").decode("utf-8")
    styles_xml = zf.read("word/styles.xml").decode("utf-8")
    rels_xml = zf.read("word/_rels/document.xml.rels").decode("utf-8")
    ct_xml = zf.read("[Content_Types].xml").decode("utf-8")
    instr = [t.text or "" for t in ET.fromstring(doc_xml).iter(W + "instrText")]
    report_zip = {
        "parts": [n for n in names if "footnote" in n or "document.xml" in n or "styles.xml" in n],
        "footnotes_nummern": [f.attrib.get(ID) for f in notes],
        "footnotes_texte": note_texts,
        "footnoteReference_im_dokument": doc_xml.count("<w:footnoteReference"),
        "toc_instr": [i.strip() for i in instr if "TOC" in i.upper()],
        "pageref_anzahl": sum(1 for i in instr if "PAGEREF" in i.upper()),
        "hyperlink_anzahl": doc_xml.count("<w:hyperlink"),
        "bookmark_anzahl": doc_xml.count("<w:bookmarkStart"),
        "leader_dot": 'w:leader="dot"' in doc_xml,
        "styles": {s: (f'w:styleId="{s}"' in styles_xml) for s in ["Heading3", "TOC1", "TOC2", "TOCHeading", "FootnoteText", "FootnoteReference"]},
        "rels_footnotes": "footnotes.xml" in rels_xml,
        "content_type_footnotes": "footnotes+xml" in ct_xml,
    }
    import docx as pydocx
    pdoc = pydocx.Document(docx_path)
    part_names = [str(p.partname) for p in pdoc.part.package.parts]
    py_headings = [(p.style.name, p.text) for p in pdoc.paragraphs if p.style.name in ("Heading 1", "Heading 2", "Heading 3")]
    py_texts = [p.text for p in pdoc.paragraphs if p.text.strip()]
    report_zip.update({
        "python_docx_teile": [n for n in part_names if "footnote" in n or "document" in n],
        "python_docx_ueberschriften": py_headings,
        "python_docx_absaetze": py_texts[:10],
    })
    REPORT["gegenpruefung"] = report_zip
    check("P2 Gegenprüfung: word/footnotes.xml mit 2 echten Word-Fußnoten (footnoteRef, Texte)", "word/footnotes.xml" in names and len(notes) == 2 and note_texts[0] == "Erste Fußnote" and note_texts[1] == "Zweite Fußnote" and "footnoteRef" in zf.read("word/footnotes.xml").decode("utf-8"), report_zip["footnotes_texte"])
    check("P2 Gegenprüfung: document.xml hat 2 footnoteReference und echtes TOC-Feld mit PAGEREF/Hyperlinks/Textmarken", doc_xml.count("<w:footnoteReference") == 2 and any("TOC" in i.upper() for i in instr) and report_zip["pageref_anzahl"] == 2 and report_zip["hyperlink_anzahl"] >= 2 and report_zip["bookmark_anzahl"] >= 2, {k: report_zip[k] for k in ["footnoteReference_im_dokument", "toc_instr", "pageref_anzahl", "hyperlink_anzahl", "bookmark_anzahl"]})
    check("P2 Gegenprüfung: passende Word-Styles (Heading3, TOC1/2, TOCHeading, FootnoteText, FootnoteReference), Rel/ContentType", all(report_zip["styles"].values()) and report_zip["rels_footnotes"] and report_zip["content_type_footnotes"], [report_zip["styles"], report_zip["rels_footnotes"], report_zip["content_type_footnotes"]])
    check("P2 Gegenprüfung: python-docx öffnet die Datei, Überschriften 1 und Fußnoten-Teil vorhanden", len(py_headings) == 2 and ("Kapitel Eins Neu", "Kapitel Zwei") == (py_headings[0][1], py_headings[1][1]) and all(s == "Heading 1" for s, _ in py_headings) and "/word/footnotes.xml" in part_names, [py_headings, [n for n in part_names if "footnote" in n]])

    # ------------------------------------------------------------------
    # 7) Rundlauf: .docx in frischem Browserprofil öffnen
    # ------------------------------------------------------------------
    b2, ctx2, pg2, errs2 = launch(pw, 1400, 900)
    pg2.set_default_timeout(10000)
    home(pg2, base=BASE + "rt")
    pg2.wait_for_selector("#file-input", state="attached")
    pg2.set_input_files("#file-input", os.path.abspath(docx_path))
    pg2.wait_for_selector("#app.view-writer", timeout=14000)
    pg2.wait_for_timeout(1100)
    rt_refs = refs(pg2)
    rt_texts = fn_texts(pg2)
    rt_per = fn_per_page(pg2)
    rt_toc = toc_entries(pg2)
    rt_headings = pg2.eval_on_selector_all('#w-page .w-p[data-style="h1"], #w-page .w-p[data-style="h2"], #w-page .w-p[data-style="h3"]', "els => els.map(e => { const c=e.cloneNode(true); c.querySelectorAll('.w-fnref').forEach(x=>x.remove()); return {style:e.dataset.style, text:c.textContent.trim()}; })")
    rt_pages = pg2.locator("#w-page .w-sheet").count()
    rt_model = model(pg2)
    pg2.locator("#w-page .w-toc-entry").nth(1).locator("a").click(); pg2.wait_for_timeout(320)
    rt_jump = selection_para(pg2)
    # Druckvorschau der wiedereingelesenen Datei
    open_print(pg2)
    rt_preview_pages = pg2.locator("#print-root .pr-writer .w-sheet").count()
    rt_preview_fn = pg2.eval_on_selector_all("#print-root .pr-writer .w-sheet", "els => els.map(s => [...s.querySelectorAll('.w-fn')].map(f => f.textContent.trim()))")
    rt_preview_text = pg2.inner_text("#print-root")
    pg2.click('#print-root [data-action="print:close"]'); pg2.wait_for_timeout(280)
    pg2.screenshot(path=os.path.join(SHOTS, "p2-writer-wieder-geoeffnet.png"))
    REPORT["rundlauf"] = {
        "datei": docx_path, "seiten": rt_pages, "refs": rt_refs, "texte": rt_texts, "pro_seite": rt_per,
        "toc": rt_toc, "ueberschriften": rt_headings, "sprung": rt_jump,
        "vorschau_seiten": rt_preview_pages, "vorschau_fn": rt_preview_fn,
        "modell_footnotes": rt_model.get("footnotes"), "errors": list(errs2),
    }
    check("P2 Rundlauf: .docx in frischem Profil geöffnet – 2 Seiten, Fußnoten 1/2 mit Texten und richtiger Seite", rt_pages == 2 and rt_refs == ["1", "2"] and rt_texts == ["Erste Fußnote", "Zweite Fußnote"] and rt_per == [["1Erste Fußnote"], ["2Zweite Fußnote"]], [rt_pages, rt_refs, rt_texts, rt_per])
    check("P2 Rundlauf: Verzeichnis als interne TOC-Einträge erhalten (Texte, Seiten 1/2, keine Dublette)", [t["text"] for t in rt_toc] == ["Kapitel Eins Neu", "Kapitel Zwei"] and [t["page"] for t in rt_toc] == ["1", "2"] and len(rt_toc) == 2 and len([h for h in rt_headings if "Kapitel" in h["text"]]) == 2, [rt_toc, rt_headings])
    check("P2 Rundlauf: Klick auf Verzeichnis-Eintrag springt auch nach Reimport zur Überschrift", rt_jump and rt_jump.get("style") == "h1" and "Kapitel Zwei" in rt_jump.get("text", ""), rt_jump)
    check("P2 Rundlauf: Druckvorschau der wiedereingelesenen Datei zeigt 2 Seiten mit Fußnoten", rt_preview_pages == 2 and rt_preview_fn == [["1Erste Fußnote"], ["2Zweite Fußnote"]] and "Inhaltsverzeichnis" in rt_preview_text, [rt_preview_pages, rt_preview_fn])
    check("P2 Rundlauf: keine JS-/Konsolenfehler", len(errs2) == 0, errs2[:3])
    b2.close()

    REPORT["results"] = [{"name": n, "ok": ok, "detail": str(d)[:300]} for n, ok, d in RESULTS]
    with open(os.path.join(HERE, "p2-writer.json"), "w") as f:
        json.dump(REPORT, f, ensure_ascii=False, indent=1)
    summary("P2 Writer")
