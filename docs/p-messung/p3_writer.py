"""P3: Writer-Kommentare (Randnotizen) im Browser, PDF, .docx und Rundlauf.

Aufruf:
    BASE=https://strudeloffice-2lqdr6-preview.freebuff.site/ python3 docs/p-messung/p3_writer.py
Ergebnis: docs/p-messung/p3-writer.json, downloads/p3/, shots/p3/
"""
import os, sys, json, zipfile, xml.etree.ElementTree as ET
from pypdf import PdfReader

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "m-messung"))
from k_common import *

BASE = os.environ.get("BASE", "https://strudeloffice-2lqdr6-preview.freebuff.site/") + "?v=p3writer"
OUT = "downloads/p3"
SHOTS = "shots/p3"
os.makedirs(OUT, exist_ok=True)
os.makedirs(SHOTS, exist_ok=True)
REPORT = {}
W = "{http://schemas.openxmlformats.org/wordprocessingml/2006/main}"
W15 = "{http://schemas.microsoft.com/office/word/2012/wordml}"
W14 = "{http://schemas.microsoft.com/office/word/2010/wordml}"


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


def norm(s):
    import re
    return re.sub(r"\s+", " ", s).strip()


def select_text(pg, needle, para_index=0, collapse=False):
    """Markiert `needle` im Absatz (oder setzt den Cursor an den Anfang)."""
    ok = pg.evaluate(
        """([needle, idx, collapse]) => {
  const p = document.querySelectorAll('#w-page .w-p')[idx];
  if (!p) return false;
  const w = document.createTreeWalker(p, NodeFilter.SHOW_TEXT);
  const nodes = []; let full = ''; let n;
  while ((n = w.nextNode())) { nodes.push([n, full.length]); full += n.nodeValue; }
  const i = full.indexOf(needle);
  if (i < 0) return false;
  let sn = null, so = 0, en = null, eo = 0;
  for (const [node, start] of nodes) {
    const end = start + node.nodeValue.length;
    if (!sn && i >= start && i <= end) { sn = node; so = i - start; }
    if (i + needle.length >= start && i + needle.length <= end) { en = node; eo = i + needle.length - start; break; }
  }
  const r = document.createRange();
  if (collapse) { r.setStart(sn, so); r.collapse(true); }
  else { r.setStart(sn, so); r.setEnd(en, eo); }
  const s = getSelection(); s.removeAllRanges(); s.addRange(r);
  p.focus();
  return true;
}""",
        [needle, para_index, collapse],
    )
    pg.wait_for_timeout(220)
    return ok


def cards(pg):
    return pg.eval_on_selector_all(
        ".w-comments .w-cmt-card",
        """els => els.map(e => ({
  id: e.dataset.cmt || '',
  cls: e.className,
  text: e.querySelector('.w-cmt-text')?.textContent || '',
  author: e.querySelector('.w-cmt-author')?.textContent || '',
  num: e.querySelector('.w-cmt-num')?.textContent || '',
  replies: [...e.querySelectorAll('.w-cmt-reply')].map(r => ({author: r.querySelector('b')?.textContent || '', text: r.querySelector('.w-cmt-rtext')?.textContent || ''})),
  top: e.getBoundingClientRect().top, left: e.getBoundingClientRect().left,
  right: e.getBoundingClientRect().right, bottom: e.getBoundingClientRect().bottom,
  pos: getComputedStyle(e).position
}))""",
    )


def overlap_pairs(cs, tol=1.5):
    bad = []
    for i in range(len(cs)):
        for j in range(i + 1, len(cs)):
            a, b = cs[i], cs[j]
            if min(a["right"], b["right"]) - max(a["left"], b["left"]) > tol and min(a["bottom"], b["bottom"]) - max(a["top"], b["top"]) > tol:
                bad.append((a["id"], b["id"]))
    return bad


def add_comment(pg, text, author=None):
    if author is not None:
        pg.fill("#w-cmt-author", author)
        pg.wait_for_timeout(120)
    pg.click('[data-action="writer:comment-new"]')
    pg.wait_for_selector("#w-cmt-draft", timeout=4000)
    pg.fill("#w-cmt-draft", text)
    pg.click('[data-action="writer:comment-save"]')
    pg.wait_for_timeout(450)


with sync_playwright() as pw:
    # ------------------------------------------------------------------
    # 1) Kommentare anlegen, Autor, Antwort, Erledigt, Rückgängig/Wiederholen
    # ------------------------------------------------------------------
    b, ctx, pg, errs = launch(pw, 1280, 900)
    pg.set_default_timeout(9000)
    home(pg, base=BASE)
    pg.click('[data-action="home:new:writer"]')
    pg.wait_for_selector("#app.view-writer")
    pg.wait_for_timeout(450)
    pg.click("#w-page .w-p")
    pg.keyboard.press("Control+a")
    pg.keyboard.press("Backspace")
    pg.keyboard.insert_text("Erster Satz mit Hinweis. Zweiter Satz. Dritter Satz.")
    pg.wait_for_timeout(350)
    pg.click('[data-action="writer:tab:review"]')
    pg.wait_for_timeout(280)
    default_author = pg.input_value("#w-cmt-author")
    pg.screenshot(path=os.path.join(SHOTS, "p3-writer-review-leer.png"))

    # Kommentar 1 auf markiertem Text, Standardautor StrudelOffice.
    assert select_text(pg, "Erster Satz")
    pg.click('[data-action="writer:comment-new"]')
    pg.wait_for_selector("#w-cmt-draft")
    pg.fill("#w-cmt-draft", "Bitte prüfen.")
    pg.click('[data-action="writer:comment-save"]')
    pg.wait_for_timeout(480)
    c0 = cards(pg)
    m1 = model(pg)
    REPORT["anlegen"] = {"default_autor": default_author, "karten": c0, "modell": m1.get("comments")}
    check("P3 Standard-Autor ist StrudelOffice", default_author == "StrudelOffice", default_author)
    check("P3 Kommentar 1 auf markiertem Text angelegt (Nummer 1, Autor StrudelOffice, Text, Kästchen)", len(c0) == 1 and c0[0]["num"] == "1" and c0[0]["author"] == "StrudelOffice" and c0[0]["text"] == "Bitte prüfen." and pg.locator(".w-cmt-mark").count() == 1, c0)
    check("P3 Kommentar 1 im Modell an der richtigen Stelle (Lauf 'Erster Satz' mit comments=[1])", len(m1.get("comments", [])) == 1 and m1["comments"][0].get("author") == "StrudelOffice" and any(r.get("comments") == [1] for p in m1.get("paragraphs", []) for r in p.get("runs", []) if "Erster Satz" in r.get("text", "")), m1.get("comments"))

    # Kommentar 2 als Punkt-Anker an der Cursorstelle, Autor geändert.
    assert select_text(pg, "Zweiter Satz", collapse=True)
    add_comment(pg, "Am Cursor.", author="Anna Prüfer")
    c1 = cards(pg)
    m2 = model(pg)
    anchors = pg.eval_on_selector_all("#w-page [data-comments]", "els => els.map(e => ({cls:e.className, ids:e.dataset.comments, text:e.textContent}))")
    REPORT["punkt"] = {"karten": c1, "anker": anchors, "modell": m2.get("comments")}
    check("P3 Kommentar 2 als Punkt-Anker an der Cursorstelle (Nummer 2, Autor Anna Prüfer)", len(c1) == 2 and c1[1]["num"] == "2" and c1[1]["author"] == "Anna Prüfer" and c1[1]["text"] == "Am Cursor." and pg.locator(".w-cmt-point[data-comments~='2']").count() == 1, [c1, anchors])
    check("P3 Autor änderbar (Einstellung im Register Überprüfen)", any(c.get("author") == "Anna Prüfer" for c in m2.get("comments", [])), m2.get("comments"))

    # Antwort auf Kommentar 1 (eine Ebene, mit Autor und Text).
    pg.click('[data-action="writer:comment-reply-open:1"]')
    pg.wait_for_selector("#w-cmt-reply-input")
    pg.fill("#w-cmt-author", "Bert")
    pg.wait_for_timeout(120)
    pg.fill("#w-cmt-reply-input", "Antwort eins.")
    pg.click('[data-action="writer:comment-reply-save"]')
    pg.wait_for_timeout(450)
    c2 = cards(pg)
    m3 = model(pg)
    rep = [c for c in m3.get("comments", []) if c.get("parent") == 1]
    REPORT["antwort"] = {"karten": c2, "modell": m3.get("comments")}
    check("P3 Antwort auf Kommentar 1 (Autor Bert, Text, genau eine Ebene)", len(rep) == 1 and rep[0].get("author") == "Bert" and rep[0].get("text") == "Antwort eins." and c2[0]["replies"] == [{"author": "Bert", "text": "Antwort eins."}] and len(cards(pg)) == 2, [rep, c2])

    # Erledigt markieren: bleibt sichtbar; Rückgängig/Wiederholen.
    pg.click('[data-action="writer:comment-done:1"]')
    pg.wait_for_timeout(380)
    done1 = cards(pg)
    check("P3 Erledigt markiert Kommentar 1, bleibt sichtbar", len(done1) == 2 and "done" in done1[0]["cls"] and done1[0]["text"] == "Bitte prüfen.", done1)
    pg.screenshot(path=os.path.join(SHOTS, "p3-writer-kommentare-1280.png"))
    pg.keyboard.press("Control+z"); pg.wait_for_timeout(380)
    undo_done = cards(pg)
    pg.keyboard.press("Control+y"); pg.wait_for_timeout(380)
    redo_done = cards(pg)
    check("P3 Rückgängig/Wiederholen für Erledigt-Markieren", "done" not in undo_done[0]["cls"] and "done" in redo_done[0]["cls"] and len(undo_done) == 2 and len(redo_done) == 2, [undo_done, redo_done])

    # Löschen mit Neunummerierung und Rückgängig/Wiederholen.
    pg.click('#w-cmt-card-2 .w-cmt-text')
    pg.wait_for_timeout(220)
    pg.click('[data-action="writer:comment-del"]')
    pg.wait_for_timeout(420)
    del1 = cards(pg)
    del_model = model(pg)
    check("P3 Kommentar löschen entfernt Kommentar 2, Nummern bleiben fortlaufend", len(del1) == 1 and del1[0]["num"] == "1" and len(del_model.get("comments", [])) == 2, [del1, del_model.get("comments")])
    pg.keyboard.press("Control+z"); pg.wait_for_timeout(420)
    del_undo = cards(pg)
    pg.keyboard.press("Control+y"); pg.wait_for_timeout(420)
    del_redo = cards(pg)
    pg.keyboard.press("Control+z"); pg.wait_for_timeout(420)
    del_undo2 = cards(pg)
    check("P3 Rückgängig/Wiederholen für Löschen stellt Kommentar 2 samt Nummer wieder her", len(del_undo) == 2 and del_undo[1]["num"] == "2" and len(del_redo) == 1 and len(del_undo2) == 2 and del_undo2[1]["text"] == "Am Cursor.", [del_undo, del_redo, del_undo2])

    # Anlegen rückgängig/wiederholen (Kommentar 3), danach wieder löschen.
    assert select_text(pg, "Dritter Satz")
    add_comment(pg, "Kurz.")
    c3 = cards(pg)
    pg.keyboard.press("Control+z"); pg.wait_for_timeout(400)
    c3_undo = cards(pg)
    pg.keyboard.press("Control+y"); pg.wait_for_timeout(400)
    c3_redo = cards(pg)
    pg.keyboard.press("Control+z"); pg.wait_for_timeout(400)
    # c3 ist nach dem Rückgängigmachen weg; c1/c2 bleiben wie gewünscht.
    REPORT["undo_anlegen"] = {"nach_anlegen": c3, "undo": c3_undo, "redo": c3_redo}
    check("P3 Rückgängig/Wiederholen für Anlegen", len(c3) == 3 and c3[2]["num"] == "3" and len(c3_undo) == 2 and len(c3_redo) == 3 and len(cards(pg)) == 2, [c3, c3_undo, c3_redo])
    # Autor für die weitere Prüfung wieder auf Anna Prüfer (nur Einstellung).
    pg.fill("#w-cmt-author", "Anna Prüfer")
    pg.wait_for_timeout(160)

    # ------------------------------------------------------------------
    # 2) Anzeige 1280 / 800 / 480 px ohne Überlappung
    # ------------------------------------------------------------------
    display = {}
    for w, h in [(1280, 900), (800, 900), (480, 900)]:
        pg.set_viewport_size({"width": w, "height": h})
        pg.wait_for_timeout(520)
        cs = cards(pg)
        work_cls = pg.get_attribute("#w-work", "class")
        page = pg.locator(".w-page-wrap").bounding_box()
        aside = pg.locator("#w-comments").bounding_box()
        bad = overlap_pairs(cs)
        svg_paths = pg.locator("#w-cmt-svg path").count()
        below = all(c["top"] >= page["y"] + page["height"] - 2 for c in cs) if page else False
        right = all(c["left"] >= page["x"] + page["width"] - 2 for c in cs) if page else False
        display[str(w)] = {"work_klasse": work_cls, "karten": cs, "ueberlappung": bad, "seite": page, "randspalte": aside, "svg_linien": svg_paths, "unter_seite": below, "rechts_der_seite": right}
        check(f"P3 Anzeige {w}px: keine Überlappung der Kommentarkästchen", len(cs) == 2 and not bad, [cs, bad])
        if w == 1280:
            check("P3 Anzeige 1280px: Kästchen am rechten Rand, Verbindungslinien vorhanden", "narrow" not in work_cls and right and svg_paths >= 2, [work_cls, right, svg_paths, cs])
        else:
            check(f"P3 Anzeige {w}px: schmales Fenster – Liste unter der Seite", "narrow" in work_cls and below and svg_paths == 0, [work_cls, below, svg_paths, cs])
        pg.eval_on_selector("#w-scroll", "(el)=>{el.scrollTop=0}")
        pg.wait_for_timeout(200)
        pg.screenshot(path=os.path.join(SHOTS, f"p3-writer-{w}.png"))
    REPORT["anzeige"] = display
    pg.set_viewport_size({"width": 1280, "height": 900})
    pg.wait_for_timeout(500)
    pg.eval_on_selector("#w-scroll", "(el)=>{el.scrollTop=0}")
    pg.wait_for_timeout(200)

    # ------------------------------------------------------------------
    # 3) Ein-/Ausschalten, Klick auf Kästchen/Stelle, Sprung zur Stelle
    # ------------------------------------------------------------------
    pg.click('[data-action="writer:comment-show"]'); pg.wait_for_timeout(300)
    hidden_disp = pg.eval_on_selector("#w-comments", "e => getComputedStyle(e).display")
    hidden_svg = pg.eval_on_selector("#w-cmt-svg", "e => getComputedStyle(e).display")
    pg.click('[data-action="writer:comment-show"]'); pg.wait_for_timeout(300)
    shown_disp = pg.eval_on_selector("#w-comments", "e => getComputedStyle(e).display")
    check("P3 Schalter „Kommentare anzeigen“ blendet Kästchen und Linien aus/ein", hidden_disp == "none" and hidden_svg == "none" and shown_disp != "none", [hidden_disp, hidden_svg, shown_disp])

    pg.click('[data-action="writer:comment-markup"]'); pg.wait_for_timeout(300)
    mark_off = pg.eval_on_selector(".w-cmt-mark", "e => ({bg: getComputedStyle(e).backgroundColor, cls: document.querySelector('#w-work').className})")
    pg.click('[data-action="writer:comment-markup"]'); pg.wait_for_timeout(300)
    mark_on = pg.eval_on_selector(".w-cmt-mark", "e => ({bg: getComputedStyle(e).backgroundColor, cls: document.querySelector('#w-work').className})")
    check("P3 Schalter „Markup anzeigen“ schaltet die farbige Markierung im Text", "no-markup" in mark_off["cls"] and "rgba(0, 0, 0, 0)" in mark_off["bg"] and "no-markup" not in mark_on["cls"] and "rgba(0, 0, 0, 0)" not in mark_on["bg"], [mark_off, mark_on])

    # Klick auf Kästchen 2 hebt es hervor; Klick auf Markierung 1 hebt Kästchen 1 hervor.
    pg.click("#w-cmt-card-2 .w-cmt-text"); pg.wait_for_timeout(260)
    active_card2 = pg.eval_on_selector("#w-cmt-card-2", "e => e.classList.contains('active')")
    pg.click("#w-page .w-cmt-mark[data-comments~='1']"); pg.wait_for_timeout(320)
    active_card1 = pg.eval_on_selector("#w-cmt-card-1", "e => e.classList.contains('active')")
    active_card2_after = pg.eval_on_selector("#w-cmt-card-2", "e => e.classList.contains('active')")
    check("P3 Klick auf Kästchen hebt es hervor, Klick auf die Stelle hebt das Kästchen hervor", active_card2 and active_card1 and not active_card2_after, [active_card2, active_card1, active_card2_after])

    # Sprung: Seite nach unten scrollen, dann „Zur Stelle“ bei Kommentar 2.
    pg.eval_on_selector("#w-scroll", "(el)=>{el.scrollTop=el.scrollHeight}")
    pg.wait_for_timeout(300)
    before_scroll = pg.eval_on_selector("#w-scroll", "el => el.scrollTop")
    pg.click('#w-cmt-card-2 [data-action="writer:comment-jump:2"]')
    pg.wait_for_timeout(550)
    after_scroll = pg.eval_on_selector("#w-scroll", "el => el.scrollTop")
    anchor_rect = pg.eval_on_selector("#w-page .w-cmt-point[data-comments~='2']", "e => {const r=e.getBoundingClientRect(); return {top:r.top,bottom:r.bottom,vh:innerHeight};}")
    active_jump = pg.eval_on_selector("#w-cmt-card-2", "e => e.classList.contains('active')")
    check("P3 Klick auf „Zur Stelle“ springt zur markierten Stelle und hebt das Kästchen hervor", after_scroll < before_scroll and anchor_rect["top"] >= -5 and anchor_rect["bottom"] <= anchor_rect["vh"] and active_jump, [before_scroll, after_scroll, anchor_rect, active_jump])

    # ------------------------------------------------------------------
    # 4) Druck/PDF ohne Kommentare (nur reiner Text)
    # ------------------------------------------------------------------
    open_print(pg)
    preview_cards = pg.locator("#print-root .w-cmt-card").count()
    preview_marks = pg.locator("#print-root .w-cmt-mark, #print-root .w-cmt-point").count()
    preview_text = pg.inner_text("#print-root")
    pdf_path = os.path.join(OUT, "p3-writer.pdf")
    pg.pdf(path=pdf_path, prefer_css_page_size=True, print_background=True)
    pg.screenshot(path=os.path.join(SHOTS, "p3-writer-druck.png"))
    pg.click('#print-root [data-action="print:close"]'); pg.wait_for_timeout(320)
    rd = PdfReader(pdf_path)
    pdf_text = "\n".join((p.extract_text() or "") for p in rd.pages)
    pdf_norm = norm(pdf_text)
    leaks = [s for s in ["Bitte prüfen.", "Am Cursor.", "Antwort eins.", "StrudelOffice", "Anna Prüfer", "Bert"] if s in pdf_norm]
    REPORT["pdf"] = {"datei": pdf_path, "bytes": os.path.getsize(pdf_path), "seiten": len(rd.pages), "text": pdf_norm[:600], "leaks": leaks, "preview_cards": preview_cards, "preview_marks": preview_marks}
    check("P3 Druck/PDF: keine Kommentarkästchen, keine Markierungen, keine Kommentartexte/Autoren", preview_cards == 0 and preview_marks == 0 and not leaks and "Erster Satz mit Hinweis." in pdf_norm and "Zweiter Satz." in pdf_norm and "Bitte prüfen" not in preview_text, REPORT["pdf"])

    # ------------------------------------------------------------------
    # 5) .docx speichern und per XML + python-docx gegenprüfen
    # ------------------------------------------------------------------
    pg.locator("#w-page .w-p").first.click(); pg.wait_for_timeout(180)
    docx_path = os.path.join(OUT, "p3-writer.docx")
    suggested = save_dl(pg, docx_path)
    REPORT["docx"] = {"datei": docx_path, "bytes": os.path.getsize(docx_path), "name": suggested}
    check("P3 docx: Speichern als .docx ohne JS-/Konsolenfehler", os.path.exists(docx_path) and os.path.getsize(docx_path) > 2000 and len(errs) == 0, [os.path.getsize(docx_path) if os.path.exists(docx_path) else 0, list(errs)[:3]])
    b.close()

    zf = zipfile.ZipFile(docx_path)
    names = zf.namelist()
    doc_xml = zf.read("word/document.xml").decode("utf-8")
    comments_xml = zf.read("word/comments.xml").decode("utf-8")
    ext_xml = zf.read("word/commentsExtended.xml").decode("utf-8") if "word/commentsExtended.xml" in names else ""
    styles_xml = zf.read("word/styles.xml").decode("utf-8")
    rels_xml = zf.read("word/_rels/document.xml.rels").decode("utf-8")
    ct_xml = zf.read("[Content_Types].xml").decode("utf-8")
    croot = ET.fromstring(comments_xml)
    cs_el = croot.findall(W + "comment")
    c_info = []
    for c in cs_el:
        c_info.append({
            "id": c.attrib.get(W + "id"),
            "author": c.attrib.get(W + "author"),
            "date": c.attrib.get(W + "date"),
            "text": "".join(t.text or "" for t in c.iter(W + "t")),
            "paras": [p.attrib.get(W14 + "paraId") for p in c.findall(W + "p")],
        })
    eroot = ET.fromstring(ext_xml) if ext_xml else None
    ex = []
    if eroot is not None:
        for e in eroot.findall(W15 + "commentEx"):
            ex.append({"paraId": e.attrib.get(W15 + "paraId"), "parent": e.attrib.get(W15 + "paraIdParent"), "done": e.attrib.get(W15 + "done")})
    range_starts = doc_xml.count("<w:commentRangeStart ")
    range_ends = doc_xml.count("<w:commentRangeEnd ")
    refs = doc_xml.count("<w:commentReference ")
    ids_start = sorted(set(__import__("re").findall(r'<w:commentRangeStart w:id="(\d+)"', doc_xml)))
    ids_ref = sorted(set(__import__("re").findall(r'<w:commentReference w:id="(\d+)"', doc_xml)))
    by_para = {}
    for c in c_info:
        if c["paras"]:
            by_para[c["paras"][-1]] = c["id"]
    reply_el = next((e for e in ex if e["parent"] is not None), None)
    done_map = {by_para.get(e["paraId"]): e["done"] for e in ex if e["paraId"] in by_para}
    check("P3 docx: echtes word/comments.xml mit 3 Kommentaren (2 Wurzeln + Antwort), Autoren, Datum, Texten", "word/comments.xml" in names and len(cs_el) == 3 and sorted(c["text"] for c in c_info) == sorted(["Bitte prüfen.", "Am Cursor.", "Antwort eins."]) and all(c["date"] for c in c_info) and {c["author"] for c in c_info} == {"StrudelOffice", "Anna Prüfer", "Bert"}, c_info)
    check("P3 docx: commentRangeStart/End/commentReference im Dokument (Bereich + Punkt-Anker, Antwort am selben Anker)", range_starts >= 2 and range_ends >= 2 and refs >= 3 and {"1", "2"}.issubset(set(ids_start)) and {"1", "2", "3"}.issubset(set(ids_ref)), [range_starts, range_ends, refs, ids_start, ids_ref])
    check("P3 docx: commentsExtended.xml mit Elternverweis für Antwort und Erledigt-Zustand (1 erledigt, übrige offen)", len(ex) == 3 and reply_el is not None and done_map.get("1") == "1" and done_map.get("2") == "0" and reply_el["paraId"] in by_para and done_map.get(by_para.get(reply_el["paraId"])) == "0", [ex, done_map, reply_el])
    check("P3 docx: Word-kompatible Styles/Beziehungen/ContentTypes", "CommentText" in styles_xml and "CommentReference" in styles_xml and "comments.xml" in rels_xml and "commentsExtended.xml" in rels_xml and "comments+xml" in ct_xml and "commentsExtended+xml" in ct_xml, ["CommentText" in styles_xml, "comments.xml" in rels_xml, "comments+xml" in ct_xml])
    import docx as pydocx
    pdoc = pydocx.Document(docx_path)
    part_names = [str(p.partname) for p in pdoc.part.package.parts]
    try:
        py_cs = [{"author": c.author, "text": c.text, "id": c.comment_id} for c in pdoc.comments]
    except Exception as e:
        py_cs = []
        REPORT["python_docx_comment_error"] = repr(e)
    REPORT["gegenpruefung"] = {"parts": [n for n in names if "comment" in n or "document.xml" in n], "comments": c_info, "extended": ex, "range_starts": range_starts, "range_ends": range_ends, "refs": refs, "done_map": done_map, "python_docx_teile": [n for n in part_names if "comment" in n], "python_docx_kommentare": py_cs, "python_docx_absaetze": [p.text for p in pdoc.paragraphs if p.text.strip()]}
    check("P3 docx: python-docx öffnet die Datei und liest 3 Kommentare mit Autor/Text", len(py_cs) == 3 and {c["author"] for c in py_cs} == {"StrudelOffice", "Anna Prüfer", "Bert"} and {c["text"] for c in py_cs} == {"Bitte prüfen.", "Am Cursor.", "Antwort eins."} and "/word/comments.xml" in part_names, [py_cs, [n for n in part_names if "comment" in n], REPORT.get("python_docx_comment_error")])

    # ------------------------------------------------------------------
    # 6) Fremde .docx (mit python-docx erzeugt) importieren
    # ------------------------------------------------------------------
    foreign = pydocx.Document()
    p1 = foreign.add_paragraph("Fremder Absatz mit Hinweis.")
    p2 = foreign.add_paragraph("Zweiter fremder Absatz.")
    foreign.add_comment(p1.runs[0], "Fremder Kommentar", author="Erika Fremd", initials="EF")
    foreign.add_comment(p2.runs[0], "Zweite Anmerkung", author="Max Mustermann", initials="MM")
    foreign_path = os.path.join(OUT, "p3-fremd.docx")
    foreign.save(foreign_path)
    fz = zipfile.ZipFile(foreign_path)
    REPORT["fremd_datei"] = {"parts": [n for n in fz.namelist() if "comment" in n], "comments": fz.read("word/comments.xml").decode("utf-8")[:700] if "word/comments.xml" in fz.namelist() else ""}
    check("P3 Fremddatei: mit python-docx erzeugt und enthält word/comments.xml", "word/comments.xml" in fz.namelist(), fz.namelist())

    b2, ctx2, pg2, errs2 = launch(pw, 1280, 900)
    pg2.set_default_timeout(10000)
    home(pg2, base=BASE + "imp")
    pg2.wait_for_selector("#file-input", state="attached")
    pg2.set_input_files("#file-input", os.path.abspath(foreign_path))
    pg2.wait_for_selector("#app.view-writer", timeout=14000)
    pg2.wait_for_timeout(1100)
    fcards = cards(pg2)
    fm = model(pg2)
    fanchors = pg2.eval_on_selector_all("#w-page [data-comments]", "els => els.map(e => ({cls:e.className, ids:e.dataset.comments, text:e.textContent}))")
    pg2.screenshot(path=os.path.join(SHOTS, "p3-writer-import-fremd.png"))
    REPORT["fremd_import"] = {"karten": fcards, "anker": fanchors, "modell": fm.get("comments")}
    check("P3 Fremdimport: beide Kommentare gelesen, nummeriert, mit Autor und Text angezeigt", len(fcards) == 2 and [c["num"] for c in fcards] == ["1", "2"] and [c["author"] for c in fcards] == ["Erika Fremd", "Max Mustermann"] and [c["text"] for c in fcards] == ["Fremder Kommentar", "Zweite Anmerkung"], fcards)
    paragraphs_with = []
    for p in fm.get("paragraphs", []):
        for r in p.get("runs", []):
            if r.get("comments"):
                paragraphs_with.append((r.get("text"), r.get("comments")))
    # python-docx vergibt Kennungen ab 0; entscheidend ist die Zuordnung zum Absatz.
    fid1 = next((str(c.get("id")) for c in fm.get("comments", []) if c.get("text") == "Fremder Kommentar"), "?")
    fid2 = next((str(c.get("id")) for c in fm.get("comments", []) if c.get("text") == "Zweite Anmerkung"), "?")
    check("P3 Fremdimport: Kommentare sitzen an der richtigen Stelle (Absatz 1 und 2, nicht vertauscht)", any(t == "Fremder Absatz mit Hinweis." and c == [int(fid1)] for t, c in paragraphs_with) and any(t == "Zweiter fremder Absatz." and c == [int(fid2)] for t, c in paragraphs_with) and any("Fremder Absatz mit Hinweis." in a["text"] and fid1 in a["ids"].split() for a in fanchors) and any("Zweiter fremder Absatz." in a["text"] and fid2 in a["ids"].split() for a in fanchors) and fid1 != fid2, [paragraphs_with, fanchors, fid1, fid2])
    check("P3 Fremdimport: keine JS-/Konsolenfehler", len(errs2) == 0, list(errs2)[:3])
    b2.close()

    # ------------------------------------------------------------------
    # 7) Rundlauf: Export .docx in frischem Profil wieder öffnen
    # ------------------------------------------------------------------
    b3, ctx3, pg3, errs3 = launch(pw, 1280, 900)
    pg3.set_default_timeout(10000)
    home(pg3, base=BASE + "rt")
    pg3.wait_for_selector("#file-input", state="attached")
    pg3.set_input_files("#file-input", os.path.abspath(docx_path))
    pg3.wait_for_selector("#app.view-writer", timeout=14000)
    pg3.wait_for_timeout(1200)
    rcards = cards(pg3)
    rm = model(pg3)
    ranchors = pg3.eval_on_selector_all("#w-page [data-comments]", "els => els.map(e => ({cls:e.className, ids:e.dataset.comments, text:e.textContent}))")
    pg3.screenshot(path=os.path.join(SHOTS, "p3-writer-rundlauf.png"))
    rcomments = rm.get("comments", [])
    r_by_id = {c.get("id"): c for c in rcomments}
    rr = next((c for c in rcomments if c.get("parent") is not None), None)
    REPORT["rundlauf"] = {"karten": rcards, "anker": ranchors, "modell": rcomments, "errors": list(errs3)}
    check("P3 Rundlauf: frische Sitzung zeigt beide Kommentare samt Antwort und Nummern", len(rcards) == 2 and [c["num"] for c in rcards] == ["1", "2"] and rcards[0]["author"] == "StrudelOffice" and rcards[1]["author"] == "Anna Prüfer" and rcards[0]["text"] == "Bitte prüfen." and rcards[1]["text"] == "Am Cursor." and rcards[0]["replies"] == [{"author": "Bert", "text": "Antwort eins."}], rcards)
    check("P3 Rundlauf: Erledigt-Zustand erhalten (Kommentar 1 erledigt, Kommentar 2 offen)", "done" in rcards[0]["cls"] and "done" not in rcards[1]["cls"], [c["cls"] for c in rcards])
    check("P3 Rundlauf: Modell mit 3 Kommentaren, Antwort mit Elternverweis, Anker an richtiger Stelle", len(rcomments) == 3 and rr is not None and rr.get("author") == "Bert" and r_by_id.get(rr.get("parent"), {}).get("text") == "Bitte prüfen." and r_by_id.get(1, {}).get("done") is True and any("Erster Satz" in a["text"] and "1" in a["ids"] for a in ranchors) and any("w-cmt-point" in a["cls"] and "2" in a["ids"] for a in ranchors), [rcomments, ranchors])
    check("P3 Rundlauf: keine JS-/Konsolenfehler", len(errs3) == 0, list(errs3)[:3])
    b3.close()

    REPORT["results"] = [{"name": n, "ok": ok, "detail": str(d)[:300]} for n, ok, d in RESULTS]
    with open(os.path.join(HERE, "p3-writer.json"), "w") as f:
        json.dump(REPORT, f, ensure_ascii=False, indent=1)
    summary("P3 Writer")
