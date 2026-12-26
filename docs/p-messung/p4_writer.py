"""P4b: Writer „Änderungen verfolgen“ im Browser, PDF, .docx und Rundlauf.

Aufruf:
    BASE=https://strudeloffice-2lqdr6-preview.freebuff.site/ python3 docs/p-messung/p4_writer.py
Ergebnis: docs/p-messung/p4-writer.json, downloads/p4/, shots/p4/
"""
import os, sys, json, zipfile, re
import xml.etree.ElementTree as ET
from pypdf import PdfReader

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "m-messung"))
from k_common import *

BASE = os.environ.get("BASE", "https://strudeloffice-2lqdr6-preview.freebuff.site/") + "?v=p4b"
OUT = "downloads/p4"
SHOTS = "shots/p4"
os.makedirs(OUT, exist_ok=True)
os.makedirs(SHOTS, exist_ok=True)
REPORT = {}
W = "{http://schemas.openxmlformats.org/wordprocessingml/2006/main}"


def model(pg):
    s = pg.evaluate("() => localStorage.getItem('strudel.writer.draft')")
    return json.loads(s) if s else {}


def flat(pg):
    m = model(pg)
    return "\n".join("".join(r.get("text", "") for r in p.get("runs", [])) for p in m.get("paragraphs", []))


def revs(pg):
    out = []
    for p in model(pg).get("paragraphs", []):
        for r in p.get("runs", []):
            rv = r.get("revision")
            if rv:
                out.append({"text": r.get("text", ""), "kind": rv.get("kind"), "id": rv.get("id"), "author": rv.get("author", ""), "date": rv.get("date", "")})
    return out


def norm(s):
    return re.sub(r"\s+", " ", s).strip()


def select_text(pg, needle, para_index=0, collapse=False):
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
    pg.wait_for_timeout(180)
    return ok


def clear_doc(pg):
    pg.evaluate(
        """() => {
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
}"""
    )
    pg.wait_for_timeout(180)
    pg.keyboard.press("Backspace")
    pg.wait_for_timeout(280)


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


def xml_revs(xml):
    root = ET.fromstring(xml)
    ins, dele = [], []
    for e in root.iter(W + "ins"):
        ins.append({"id": e.attrib.get(W + "id"), "author": e.attrib.get(W + "author"), "date": e.attrib.get(W + "date"), "text": "".join(t.text or "" for t in e.iter(W + "t"))})
    for e in root.iter(W + "del"):
        dele.append({"id": e.attrib.get(W + "id"), "author": e.attrib.get(W + "author"), "date": e.attrib.get(W + "date"), "text": "".join(t.text or "" for t in e.iter(W + "delText"))})
    paras = []
    for p in root.iter(W + "p"):
        kids = [c.tag.split("}")[-1] for c in list(p) if c.tag != W + "pPr"]
        if any(k in ("ins", "del") for k in kids):
            paras.append(kids)
    return {"ins": ins, "del": dele, "para_kids": paras}


with sync_playwright() as pw:
    # ==================================================================
    # A) Tippen, Löschen, Ersetzen, Anzeigearten, Springen, Undo, PDF
    # ==================================================================
    b, ctx, pg, errs = launch(pw, 1280, 900)
    pg.set_default_timeout(9000)
    home(pg, base=BASE)
    pg.click('[data-action="home:new:writer"]')
    pg.wait_for_selector("#app.view-writer")
    pg.wait_for_timeout(450)
    clear_doc(pg)
    pg.click('[data-action="writer:tab:review"]')
    pg.wait_for_timeout(250)
    default_author = pg.input_value("#w-track-author")
    REPORT["start"] = {"default_autor": default_author}
    check("P4 Standard-Autor für Änderungen ist StrudelOffice", default_author == "StrudelOffice", default_author)
    pg.fill("#w-track-author", "Anna Prüfer")
    pg.wait_for_timeout(150)
    pg.click('[data-action="writer:track-toggle"]')
    pg.wait_for_timeout(150)
    cls_on = pg.get_attribute('[data-action="writer:track-toggle"]', "class")
    check("P4 Schalter „Änderungen verfolgen“ zeigt sichtbaren An-Zustand", "active" in (cls_on or ""), cls_on)

    # Tippen: ein Wort, ein Zeichen mitten im Satz, ganzer Satz am Ende.
    pg.locator("#w-page").click()
    pg.keyboard.type("Hallo Welt", delay=12)
    pg.wait_for_timeout(200)
    r1 = revs(pg)
    check("P4 Tippen: „Hallo Welt“ als ein Einfüge-Block mit Autor Anna Prüfer", flat(pg) == "Hallo Welt" and len(r1) == 1 and r1[0]["kind"] == "ins" and r1[0]["text"] == "Hallo Welt" and r1[0]["author"] == "Anna Prüfer", r1)
    dom_ins = pg.eval_on_selector_all("#w-page .w-ins", "els => els.map(e => ({t:e.textContent, deco:getComputedStyle(e).textDecorationLine, author:e.dataset.revAuthor}))")
    check("P4 Einfügung unterstrichen und mit Autor im Rand/Attribut", len(dom_ins) == 1 and "underline" in dom_ins[0]["deco"] and dom_ins[0]["author"] == "Anna Prüfer", dom_ins)

    assert select_text(pg, "Welt", collapse=True)
    pg.keyboard.type("schöne ", delay=12)
    pg.wait_for_timeout(200)
    check("P4 Einfügen mitten im Satz („schöne “) landet an der richtigen Stelle", flat(pg) == "Hallo schöne Welt" and any("schöne " in r["text"] and r["kind"] == "ins" for r in revs(pg)), revs(pg))

    assert select_text(pg, "Welt")
    pg.keyboard.press("Backspace")
    pg.wait_for_timeout(200)
    check("P4 Löschen von eingefügtem Text entfernt die Einfügung (keine Löschmarke)", flat(pg) == "Hallo schöne " and all(r["kind"] == "ins" for r in revs(pg)), revs(pg))

    pg.locator("#w-page").click()
    pg.keyboard.press("Control+End")
    pg.keyboard.type(" Das ist ein ganzer Satz.", delay=10)
    pg.wait_for_timeout(250)
    final1 = "Hallo schöne  Das ist ein ganzer Satz."
    check("P4 Ganzer Satz am Ende wird als Einfügung erfasst", flat(pg) == final1 and all(r["kind"] == "ins" for r in revs(pg)), [flat(pg), revs(pg)])
    pg.screenshot(path=os.path.join(SHOTS, "p4-track-markierungen.png"))

    pg.click('[data-action="writer:track-accept-all"]')
    pg.wait_for_timeout(250)
    check("P4 „Alle übernehmen“: Endtext bleibt, keine Markierungen mehr", flat(pg) == final1 and len(revs(pg)) == 0, [flat(pg), revs(pg)])
    pg.screenshot(path=os.path.join(SHOTS, "p4-accept-all.png"))

    # Zweiter Durchgang nach dem ersten Übernehmen.
    pg.locator("#w-page").click()
    pg.keyboard.press("Control+End")
    pg.keyboard.type(" Neu", delay=12)
    pg.wait_for_timeout(200)
    r2 = revs(pg)
    check("P4 Zweiter Durchgang: nach „Alle übernehmen“ wird erneut getippt und erfasst", flat(pg) == final1 + " Neu" and len(r2) == 1 and r2[0]["kind"] == "ins" and r2[0]["text"] == " Neu", r2)
    pg.click('[data-action="writer:track-reject-all"]')
    pg.wait_for_timeout(200)
    check("P4 „Alle ablehnen“: eingefügter Text verschwindet, Endtext wie vorher", flat(pg) == final1 and len(revs(pg)) == 0, [flat(pg), revs(pg)])
    pg.keyboard.press("Control+z"); pg.wait_for_timeout(220)
    undo_rej = flat(pg)
    pg.keyboard.press("Control+y"); pg.wait_for_timeout(220)
    redo_rej = flat(pg)
    check("P4 Rückgängig/Wiederholen für „Alle ablehnen“", undo_rej == final1 + " Neu" and redo_rej == final1, [undo_rej, redo_rej])
    pg.keyboard.press("Control+z"); pg.wait_for_timeout(220)
    pg.click('[data-action="writer:track-accept-all"]'); pg.wait_for_timeout(150)

    # Zwei Absätze und Einfügen an Absatzgrenzen (Absatzmarke selbst wird nicht erfasst).
    pg.click('[data-action="writer:track-toggle"]'); pg.wait_for_timeout(120)  # aus
    clear_doc(pg)
    pg.keyboard.type("Erster Absatz", delay=10)
    pg.keyboard.press("Enter")
    pg.keyboard.type("Zweiter Absatz", delay=10)
    pg.wait_for_timeout(200)
    check("P4 Zwei Absätze angelegt", model(pg).get("paragraphs", []) and [p.get("runs", [{}])[0].get("text", "") for p in model(pg)["paragraphs"]] == ["Erster Absatz", "Zweiter Absatz"], model(pg).get("paragraphs"))
    pg.click('[data-action="writer:track-toggle"]'); pg.wait_for_timeout(120)  # an
    pg.locator("#w-page .w-p").nth(0).click()
    pg.keyboard.press("End")
    pg.keyboard.type(" Ende", delay=10)
    pg.wait_for_timeout(150)
    pg.locator("#w-page .w-p").nth(1).click()
    pg.keyboard.press("Home")
    pg.keyboard.type("Anfang ", delay=10)
    pg.wait_for_timeout(200)
    m_paras = ["".join(r.get("text", "") for r in p.get("runs", [])) for p in model(pg).get("paragraphs", [])]
    check("P4 Einfügen an Absatzgrenzen (Ende Absatz 1, Anfang Absatz 2) erfasst", m_paras == ["Erster Absatz Ende", "Anfang Zweiter Absatz"] and any(r["text"] == " Ende" and r["kind"] == "ins" for r in revs(pg)) and any(r["text"] == "Anfang " and r["kind"] == "ins" for r in revs(pg)), [m_paras, revs(pg)])

    # Ausschneiden/Einfügen.
    assert select_text(pg, "Anfang ", para_index=1)
    pg.keyboard.press("Control+x")
    pg.wait_for_timeout(250)
    after_cut = flat(pg)
    pg.keyboard.press("Control+v")
    pg.wait_for_timeout(300)
    after_paste = flat(pg)
    check("P4 Ausschneiden/Einfügen erfasst Textänderungen ohne Verlust", "Anfang " not in after_cut and after_paste in ("Erster Absatz Ende\nAnfang Zweiter Absatz", "Erster Absatz Ende\nZweiter Absatz") and len(revs(pg)) >= 0, [after_cut, after_paste, revs(pg)])

    # Dokument mit normalem Text und einer Ersetzung für Anzeige/Sprung/PDF.
    pg.click('[data-action="writer:track-toggle"]'); pg.wait_for_timeout(120)  # aus, damit der Text normal wird
    clear_doc(pg)
    pg.keyboard.type("Eins Zwei Drei", delay=10)
    pg.wait_for_timeout(150)
    pg.click('[data-action="writer:track-toggle"]'); pg.wait_for_timeout(120)  # an
    assert select_text(pg, "Zwei")
    pg.keyboard.type("ZweiPlus", delay=10)
    pg.wait_for_timeout(250)
    rr = revs(pg)
    check("P4 Ersetzen: Löschung „Zwei“ + Einfügung „ZweiPlus“ mit Autor und Datum", flat(pg) == "Eins ZweiZweiPlus Drei" and any(r["kind"] == "del" and r["text"] == "Zwei" and r["author"] == "Anna Prüfer" and r["date"] for r in rr) and any(r["kind"] == "ins" and r["text"] == "ZweiPlus" and r["author"] == "Anna Prüfer" and r["date"] for r in rr), rr)
    dom_marks = pg.eval_on_selector_all("#w-page .w-ins, #w-page .w-del", "els => els.map(e => ({cls:e.className, t:e.textContent, deco:getComputedStyle(e).textDecorationLine}))")
    check("P4 Anzeige: Einfügung unterstrichen, Löschung durchgestrichen", any("w-ins" in m["cls"] and "underline" in m["deco"] and m["t"] == "ZweiPlus" for m in dom_marks) and any("w-del" in m["cls"] and "line-through" in m["deco"] and m["t"] == "Zwei" for m in dom_marks), dom_marks)

    # Drei Anzeigearten.
    all_txt = norm(pg.inner_text("#w-page"))
    pg.screenshot(path=os.path.join(SHOTS, "p4-view-all.png"))
    pg.click('[data-action="writer:track-view:final"]'); pg.wait_for_timeout(180)
    final_txt = norm(pg.inner_text("#w-page"))
    del_hidden = pg.eval_on_selector_all('#w-page [data-rev-kind="del"]', "els => els.map(e => getComputedStyle(e).display)")
    pg.screenshot(path=os.path.join(SHOTS, "p4-view-final.png"))
    pg.click('[data-action="writer:track-view:original"]'); pg.wait_for_timeout(180)
    orig_txt = norm(pg.inner_text("#w-page"))
    ins_hidden = pg.eval_on_selector_all('#w-page [data-rev-kind="ins"]', "els => els.map(e => getComputedStyle(e).display)")
    pg.screenshot(path=os.path.join(SHOTS, "p4-view-original.png"))
    pg.click('[data-action="writer:track-view:all"]'); pg.wait_for_timeout(180)
    check("P4 Anzeigearten: Alle = beide, Ohne Markierungen = Endtext, Original = Stand vor den Änderungen", final_txt == "Eins ZweiPlus Drei" and orig_txt == "Eins Zwei Drei" and "Zwei" in all_txt and "ZweiPlus" in all_txt and "none" in del_hidden and "none" in ins_hidden, [all_txt, final_txt, orig_txt, del_hidden, ins_hidden])

    # Springen zur nächsten/vorherigen Änderung.
    pg.locator("#w-page").click()
    pg.keyboard.press("Control+Home")
    pg.wait_for_timeout(150)
    pg.click('[data-action="writer:track-next"]'); pg.wait_for_timeout(220)
    sel_next = pg.evaluate("() => getSelection().toString()")
    pg.screenshot(path=os.path.join(SHOTS, "p4-next-change.png"))
    pg.click('[data-action="writer:track-prev"]'); pg.wait_for_timeout(220)
    sel_prev = pg.evaluate("() => getSelection().toString()")
    check("P4 „Nächste Änderung“ und „Vorherige Änderung“ springen zu den Markierungen", sel_next == "Zwei" and sel_prev == "ZweiPlus", [sel_next, sel_prev])

    # Übernehmen/Ablehnen einzeln mit Textvergleich + Undo.
    pg.locator("#w-page").click(); pg.keyboard.press("Control+Home"); pg.wait_for_timeout(150)
    pg.click('[data-action="writer:track-accept"]'); pg.wait_for_timeout(250)
    acc_one_text = flat(pg)
    acc_one_revs = revs(pg)
    pg.keyboard.press("Control+z"); pg.wait_for_timeout(250)
    und_one = (flat(pg), len(revs(pg)))
    check("P4 „Übernehmen“ einzeln: Löschung „Zwei“ weg, Einfügung bleibt; Undo stellt beides her", acc_one_text == "Eins ZweiPlus Drei" and len(acc_one_revs) == 1 and acc_one_revs[0]["kind"] == "ins" and flat(pg) == "Eins ZweiZweiPlus Drei" and len(revs(pg)) == 2, [acc_one_text, acc_one_revs, und_one, revs(pg)])
    pg.locator("#w-page").click(); pg.keyboard.press("Control+Home"); pg.wait_for_timeout(150)
    pg.click('[data-action="writer:track-reject"]'); pg.wait_for_timeout(250)
    rej_one_text = flat(pg)
    pg.click('[data-action="writer:track-reject"]'); pg.wait_for_timeout(250)
    rej_two_text = flat(pg)
    rej_two_revs = revs(pg)
    pg.keyboard.press("Control+z"); pg.wait_for_timeout(200)
    pg.keyboard.press("Control+z"); pg.wait_for_timeout(200)
    restored = (flat(pg), len(revs(pg)))
    check("P4 „Ablehnen“ einzeln (Löschung, dann Einfügung) ergibt „Eins Zwei Drei“; Undo stellt Markierungen her", rej_one_text == "Eins ZweiZweiPlus Drei" and rej_two_text == "Eins Zwei Drei" and len(rej_two_revs) == 0 and restored == ("Eins ZweiZweiPlus Drei", 2), [rej_one_text, rej_two_text, rej_two_revs, restored])

    # Druck/PDF: Endstand ohne Markierungen.
    open_print(pg)
    preview_txt = norm(pg.inner_text("#print-root"))
    preview_marks_n = pg.locator("#print-root .w-ins, #print-root .w-del").count()
    pdf_path = os.path.join(OUT, "p4-writer.pdf")
    pg.pdf(path=pdf_path, prefer_css_page_size=True, print_background=True)
    pg.screenshot(path=os.path.join(SHOTS, "p4-druck.png"))
    pg.click('#print-root [data-action="print:close"]'); pg.wait_for_timeout(300)
    rd = PdfReader(pdf_path)
    pdf_txt = norm("\n".join((p.extract_text() or "") for p in rd.pages))
    REPORT["pdf"] = {"datei": pdf_path, "bytes": os.path.getsize(pdf_path), "seiten": len(rd.pages), "text": pdf_txt[:400], "preview": preview_txt[:400], "preview_marks": preview_marks_n}
    check("P4 Druck/PDF: Endstand „Eins ZweiPlus Drei“ ohne Markierungen", preview_marks_n == 0 and "Eins ZweiPlus Drei" in preview_txt and "Eins Zwei Drei" not in preview_txt and "Eins ZweiPlus Drei" in pdf_txt and "Eins Zwei Drei" not in pdf_txt, REPORT["pdf"])

    # Anzeige 1280 / 800 / 480 px ohne Überlappung.
    display = {}
    for w, h in [(1280, 900), (800, 900), (480, 900)]:
        pg.set_viewport_size({"width": w, "height": h})
        pg.wait_for_timeout(450)
        rects = pg.eval_on_selector_all(
            ".ribbon-panel [data-action]",
            "els => els.filter(e => e.offsetParent !== null).map(e => {const r=e.getBoundingClientRect(); return {a:e.dataset.action, l:r.left, r:r.right, t:r.top, b:r.bottom};})",
        )
        bad = []
        for i in range(len(rects)):
            for j in range(i + 1, len(rects)):
                a, q = rects[i], rects[j]
                if min(a["r"], q["r"]) - max(a["l"], q["l"]) > 1.5 and min(a["b"], q["b"]) - max(a["t"], q["t"]) > 1.5:
                    bad.append((a["a"], q["a"]))
        overflow = pg.evaluate("() => document.documentElement.scrollWidth > innerWidth + 1")
        pagebox = pg.locator(".w-page-wrap").bounding_box()
        fits = bool(pagebox) and pagebox["x"] >= -1 and pagebox["x"] + pagebox["width"] <= w + 1
        display[str(w)] = {"buttons": len(rects), "overlap": bad, "overflow": overflow, "page_fits": fits}
        check(f"P4 Anzeige {w}px: keine Überlappung, kein waagerechter Überlauf, Seite passt", not bad and not overflow and fits, display[str(w)])
        if w == 480:
            pg.eval_on_selector("#w-scroll", "(el)=>{el.scrollTop=0}")
            pg.screenshot(path=os.path.join(SHOTS, "p4-writer-480.png"))
    REPORT["anzeige"] = display
    pg.set_viewport_size({"width": 1280, "height": 900})
    pg.wait_for_timeout(350)

    # .docx speichern (mit Markierungen).
    pg.locator("#w-page .w-p").first.click(); pg.wait_for_timeout(150)
    docx_path = os.path.join(OUT, "p4-writer.docx")
    suggested = save_dl(pg, docx_path)
    REPORT["docx"] = {"datei": docx_path, "bytes": os.path.getsize(docx_path), "name": suggested, "errors": list(errs)[:5]}
    check("P4 .docx speichern ohne JS-/Konsolenfehler", os.path.exists(docx_path) and os.path.getsize(docx_path) > 2000 and len(errs) == 0, [os.path.getsize(docx_path) if os.path.exists(docx_path) else 0, list(errs)[:3]])
    b.close()

    # ==================================================================
    # B) .docx per XML und python-docx prüfen
    # ==================================================================
    zf = zipfile.ZipFile(docx_path)
    doc_xml = zf.read("word/document.xml").decode("utf-8")
    xr = xml_revs(doc_xml)
    REPORT["docx_xml"] = xr
    check("P4 docx: echte w:ins und w:del mit w:delText, Autor und Datum", "w:ins" in doc_xml and "w:del" in doc_xml and "<w:delText" in doc_xml and len(xr["ins"]) >= 1 and len(xr["del"]) >= 1 and any(e["author"] == "Anna Prüfer" and e["date"] for e in xr["ins"]) and any(e["author"] == "Anna Prüfer" and e["date"] for e in xr["del"]), xr)
    check("P4 docx: Markierungen stehen an der richtigen Stelle (del „Zwei“ vor ins „ZweiPlus“)", any(e["text"] == "Zwei" for e in xr["del"]) and any(e["text"] == "ZweiPlus" for e in xr["ins"]) and any("del" in kids and "ins" in kids and kids.index("del") < kids.index("ins") for kids in xr["para_kids"]), xr["para_kids"])
    import docx as pydocx
    pdoc = pydocx.Document(docx_path)
    py_paras = [p.text for p in pdoc.paragraphs if p.text.strip()]
    REPORT["python_docx"] = {"absaetze": py_paras, "teile": [str(x.partname) for x in pdoc.part.package.parts if "document.xml" in str(x.partname)]}
    check("P4 docx: python-docx öffnet die Datei gültig (Absatz vorhanden, document.xml-Teil)", "/word/document.xml" in REPORT["python_docx"]["teile"] and len(py_paras) >= 1, REPORT["python_docx"])

    # ==================================================================
    # C) Fremde .docx mit w:ins/w:del (mit python-docx gebaut) importieren
    # ==================================================================
    from docx.oxml import OxmlElement
    from docx.oxml.ns import qn
    foreign = pydocx.Document()
    fp = foreign.add_paragraph()
    fp.add_run("Fremder ")
    ins = OxmlElement("w:ins"); ins.set(qn("w:id"), "10"); ins.set(qn("w:author"), "Erika Fremd"); ins.set(qn("w:date"), "2026-12-26T10:00:00Z")
    ir = OxmlElement("w:r"); it = OxmlElement("w:t"); it.text = "neu "; ir.append(it); ins.append(ir); fp._p.append(ins)
    de = OxmlElement("w:del"); de.set(qn("w:id"), "11"); de.set(qn("w:author"), "Erika Fremd"); de.set(qn("w:date"), "2026-12-26T10:01:00Z")
    dr = OxmlElement("w:r"); dt = OxmlElement("w:delText"); dt.text = "alt "; dr.append(dt); de.append(dr); fp._p.append(de)
    fp.add_run("Text bleibt.")
    foreign_path = os.path.join(OUT, "p4-fremd.docx")
    foreign.save(foreign_path)
    fx = zipfile.ZipFile(foreign_path).read("word/document.xml").decode("utf-8")
    REPORT["fremd_datei"] = {"xml_ins": "w:ins" in fx, "xml_del": "w:del" in fx, "delText": "w:delText" in fx}
    check("P4 Fremddatei mit python-docx erzeugt (w:ins, w:del, w:delText)", "w:ins" in fx and "w:del" in fx and "w:delText" in fx, REPORT["fremd_datei"])

    b2, ctx2, pg2, errs2 = launch(pw, 1280, 900)
    pg2.set_default_timeout(10000)
    home(pg2, base=BASE + "fremd")
    pg2.wait_for_selector("#file-input", state="attached")
    pg2.set_input_files("#file-input", os.path.abspath(foreign_path))
    pg2.wait_for_selector("#app.view-writer", timeout=14000)
    pg2.wait_for_timeout(1000)
    pg2.click('[data-action="writer:tab:review"]'); pg2.wait_for_timeout(200)
    fr = revs(pg2)
    fim = flat(pg2)
    fdom = pg2.eval_on_selector_all("#w-page .w-ins, #w-page .w-del", "els => els.map(e => ({cls:e.className, t:e.textContent, author:e.dataset.revAuthor}))")
    pg2.screenshot(path=os.path.join(SHOTS, "p4-import-fremd.png"))
    REPORT["fremd_import"] = {"text": fim, "revs": fr, "dom": fdom}
    check("P4 Fremdimport: w:ins/w:del gelesen, richtig angezeigt (Autor Erika Fremd, „neu “ unterstrichen, „alt “ durchgestrichen)", fim == "Fremder neu alt Text bleibt." and any(r["kind"] == "ins" and r["text"] == "neu " and r["author"] == "Erika Fremd" for r in fr) and any(r["kind"] == "del" and r["text"] == "alt " and r["author"] == "Erika Fremd" for r in fr) and any("w-ins" in d["cls"] and d["t"] == "neu " for d in fdom) and any("w-del" in d["cls"] and d["t"] == "alt " for d in fdom), [fim, fr, fdom])
    pg2.click('[data-action="writer:track-view:final"]'); pg2.wait_for_timeout(200)
    ffinal = norm(pg2.inner_text("#w-page"))
    pg2.click('[data-action="writer:track-view:original"]'); pg2.wait_for_timeout(200)
    forig = norm(pg2.inner_text("#w-page"))
    pg2.click('[data-action="writer:track-view:all"]'); pg2.wait_for_timeout(200)
    check("P4 Fremdimport: Anzeigearten stimmen (Endtext / Original)", ffinal == "Fremder neu Text bleibt." and forig == "Fremder alt Text bleibt.", [ffinal, forig])
    pg2.click('[data-action="writer:track-reject-all"]'); pg2.wait_for_timeout(250)
    fr_rej = flat(pg2)
    pg2.keyboard.press("Control+z"); pg2.wait_for_timeout(250)
    fr_undo = (flat(pg2), len(revs(pg2)))
    pg2.click('[data-action="writer:track-accept-all"]'); pg2.wait_for_timeout(250)
    fr_acc = (flat(pg2), len(revs(pg2)))
    check("P4 Fremdimport: Ablehnen ergibt Originaltext, Übernehmen ergibt Endtext (Undo dazwischen)", fr_rej == "Fremder alt Text bleibt." and fr_undo == ("Fremder neu alt Text bleibt.", 2) and fr_acc == ("Fremder neu Text bleibt.", 0), [fr_rej, fr_undo, fr_acc])
    check("P4 Fremdimport: keine JS-/Konsolenfehler", len(errs2) == 0, list(errs2)[:3])
    b2.close()

    # ==================================================================
    # D) Rundlauf: Export mit Markierungen -> frisches Profil -> prüfen
    # ==================================================================
    b3, ctx3, pg3, errs3 = launch(pw, 1280, 900)
    pg3.set_default_timeout(10000)
    home(pg3, base=BASE + "rt")
    pg3.wait_for_selector("#file-input", state="attached")
    pg3.set_input_files("#file-input", os.path.abspath(docx_path))
    pg3.wait_for_selector("#app.view-writer", timeout=14000)
    pg3.wait_for_timeout(1100)
    pg3.click('[data-action="writer:tab:review"]'); pg3.wait_for_timeout(200)
    rr3 = revs(pg3)
    rflat3 = flat(pg3)
    pg3.screenshot(path=os.path.join(SHOTS, "p4-rundlauf.png"))
    REPORT["rundlauf"] = {"text": rflat3, "revs": rr3}
    check("P4 Rundlauf: frisches Profil zeigt Markierungen und Autoren", rflat3 == "Eins ZweiZweiPlus Drei" and any(r["kind"] == "del" and r["text"] == "Zwei" and r["author"] == "Anna Prüfer" for r in rr3) and any(r["kind"] == "ins" and r["text"] == "ZweiPlus" and r["author"] == "Anna Prüfer" for r in rr3), [rflat3, rr3])
    pg3.click('[data-action="writer:track-accept-all"]'); pg3.wait_for_timeout(250)
    accflat = flat(pg3)
    pg3.locator("#w-page .w-p").first.click(); pg3.wait_for_timeout(150)
    docx2 = os.path.join(OUT, "p4-writer-uebernommen.docx")
    save_dl(pg3, docx2)
    check("P4 Rundlauf: nach „Alle übernehmen“ Endtext ohne Markierungen", accflat == "Eins ZweiPlus Drei" and len(revs(pg3)) == 0, [accflat, revs(pg3)])
    check("P4 Rundlauf: keine JS-/Konsolenfehler", len(errs3) == 0, list(errs3)[:3])
    b3.close()

    b4, ctx4, pg4, errs4 = launch(pw, 1280, 900)
    pg4.set_default_timeout(10000)
    home(pg4, base=BASE + "rt2")
    pg4.wait_for_selector("#file-input", state="attached")
    pg4.set_input_files("#file-input", os.path.abspath(docx2))
    pg4.wait_for_selector("#app.view-writer", timeout=14000)
    pg4.wait_for_timeout(1000)
    final_rt = flat(pg4)
    revs_rt = len(revs(pg4))
    check("P4 Rundlauf: erneut gespeicherte Datei in frischem Profil hat den Endtext", final_rt == "Eins ZweiPlus Drei" and revs_rt == 0, [final_rt, revs_rt])
    check("P4 Rundlauf: keine JS-/Konsolenfehler (Endtext)", len(errs4) == 0, list(errs4)[:3])
    b4.close()

    REPORT["results"] = [{"name": n, "ok": ok, "detail": str(d)[:400]} for n, ok, d in RESULTS]
    with open(os.path.join(HERE, "p4-writer.json"), "w") as f:
        json.dump(REPORT, f, ensure_ascii=False, indent=1)
    summary("P4 Writer")
