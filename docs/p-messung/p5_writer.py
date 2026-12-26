"""P5: Writer „Änderungen verfolgen“ mit Formatänderungen und Absatzmarken.

Aufruf:
    BASE=https://strudeloffice-2lqdr6-preview.freebuff.site/ python3 docs/p-messung/p5_writer.py
Ergebnis: docs/p-messung/p5-writer.json, downloads/p5/, shots/p5/
"""
import os, sys, json, zipfile, re
import xml.etree.ElementTree as ET
from pypdf import PdfReader

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "m-messung"))
from k_common import *

BASE = os.environ.get("BASE", "https://strudeloffice-2lqdr6-preview.freebuff.site/") + "?v=p5r5"
OUT = "downloads/p5"
SHOTS = "shots/p5"
os.makedirs(OUT, exist_ok=True)
os.makedirs(SHOTS, exist_ok=True)
REPORT = {}
W = "{http://schemas.openxmlformats.org/wordprocessingml/2006/main}"


def model(pg):
    s = pg.evaluate("() => localStorage.getItem('strudel.writer.draft')")
    return json.loads(s) if s else {}


def paras(pg):
    return model(pg).get("paragraphs", [])


def flat(pg):
    return "\n".join("".join(r.get("text", "") for r in p.get("runs", [])) for p in paras(pg))


def all_runs(pg):
    out = []
    for pi, p in enumerate(paras(pg)):
        for r in p.get("runs", []):
            out.append((pi, r))
    return out


def fmt_revs(pg):
    out = []
    for pi, p in enumerate(paras(pg)):
        if p.get("format_rev"):
            fr = p["format_rev"]
            out.append({"para": pi, "art": "para", "id": fr.get("id"), "author": fr.get("author", ""), "date": fr.get("date", ""), "old": fr.get("old", {})})
        if p.get("mark_rev"):
            mr = p["mark_rev"]
            out.append({"para": pi, "art": "mark", "kind": mr.get("kind"), "id": mr.get("id"), "author": mr.get("author", ""), "date": mr.get("date", "")})
        for r in p.get("runs", []):
            if r.get("format_rev"):
                fr = r["format_rev"]
                out.append({"para": pi, "art": "char", "text": r.get("text", ""), "id": fr.get("id"), "author": fr.get("author", ""), "date": fr.get("date", ""), "old": fr.get("old", {})})
    return out


def text_revs(pg):
    out = []
    for p in paras(pg):
        for r in p.get("runs", []):
            rv = r.get("revision")
            if rv:
                out.append({"text": r.get("text", ""), "kind": rv.get("kind"), "id": rv.get("id")})
    return out


def notes(pg):
    return pg.locator("#w-page .w-rev-note").all_inner_texts()


def norm(s):
    return re.sub(r"\s+", " ", s).strip()


SEL_JS = """([a,b])=>{
  const blocks=[...document.querySelectorAll('#w-page .w-p')];
  let pos=0, first=null, last=null, fo=0, lo=0;
  for (let bi=0; bi<blocks.length && !last; bi++) {
    const w=document.createTreeWalker(blocks[bi], NodeFilter.SHOW_TEXT); let n;
    while ((n=w.nextNode())) {
      const par=n.parentElement;
      if (par && par.closest('.w-rev-note')) continue;
      const len=n.nodeValue.length;
      if (!first && a <= pos+len) { first=n; fo=a-pos; }
      if (b <= pos+len) { last=n; lo=b-pos; break; }
      pos += len;
    }
    if (!last) pos += 1;
  }
  if (!first || !last) return false;
  const r=document.createRange(); r.setStart(first, Math.max(0,fo)); r.setEnd(last, Math.max(0,lo));
  const s=getSelection(); s.removeAllRanges(); s.addRange(r);
  return s.toString();
}"""


def select_flat(pg, a, b):
    txt = pg.evaluate(SEL_JS, [a, b])
    pg.evaluate("()=>{document.querySelector('#w-page').focus(); document.dispatchEvent(new Event('selectionchange'));}")
    pg.wait_for_timeout(180)
    return txt


def collapse_flat(pg, a):
    pg.evaluate("""(a)=>{
  const blocks=[...document.querySelectorAll('#w-page .w-p')];
  let pos=0, node=null, off=0;
  for (let bi=0; bi<blocks.length; bi++) {
    const w=document.createTreeWalker(blocks[bi], NodeFilter.SHOW_TEXT); let n;
    while ((n=w.nextNode())) {
      const par=n.parentElement; if (par && par.closest('.w-rev-note')) continue;
      const len=n.nodeValue.length;
      if (a <= pos+len) { node=n; off=a-pos; break; }
      pos += len;
    }
    if (node) break;
    pos += 1;
  }
  if (!node) return false;
  const r=document.createRange(); r.setStart(node, Math.max(0,off)); r.collapse(true);
  const s=getSelection(); s.removeAllRanges(); s.addRange(r);
  document.querySelector('#w-page').focus();
  document.dispatchEvent(new Event('selectionchange'));
  return true;
}""", a)
    pg.wait_for_timeout(150)


def type_text(pg, txt, delay=15):
    pg.keyboard.type(txt, delay=delay)
    pg.wait_for_timeout(250)


def tab(pg, name):
    pg.click(f'[data-action="writer:tab:{name}"]')
    pg.wait_for_timeout(200)


def clear_doc(pg):
    pg.evaluate("""()=>{
  const p=document.querySelector('#w-page'); if(!p) return;
  p.focus();
  const nodes=[]; const w=document.createTreeWalker(p,NodeFilter.SHOW_TEXT); let n;
  while((n=w.nextNode())){ const par=n.parentElement; if(par && par.closest('.w-rev-note')) continue; if(n.nodeValue && n.nodeValue.length) nodes.push(n); }
  if(!nodes.length) return;
  const r=document.createRange(); r.setStart(nodes[0],0); r.setEnd(nodes[nodes.length-1], nodes[nodes.length-1].nodeValue.length);
  const s=getSelection(); s.removeAllRanges(); s.addRange(r);
}""")
    pg.wait_for_timeout(180)
    pg.keyboard.press("Backspace")
    pg.wait_for_timeout(300)


def setup_new(pg, base_suffix):
    home(pg, base=BASE + base_suffix)
    pg.locator("button", has_text="Neu").first.click()
    pg.wait_for_selector("#w-page .w-p")
    pg.locator("#w-page .w-p").first.click()
    pg.wait_for_timeout(150)


def track_set(pg, on, author=None):
    tab(pg, "review")
    cls = pg.get_attribute('[data-action="writer:track-toggle"]', "class") or ""
    is_on = "active" in cls.split()
    if on != is_on:
        pg.click('[data-action="writer:track-toggle"]')
        pg.wait_for_timeout(200)
    if author is not None:
        pg.fill("#w-track-author", author)
        pg.wait_for_timeout(200)


def track_on(pg, author="Anna Prüfer"):
    track_set(pg, True, author)


def go_off(pg, n):
    pg.locator("#w-page").click()
    pg.keyboard.press("Control+Home")
    for _ in range(n):
        pg.keyboard.press("ArrowRight")
    pg.wait_for_timeout(200)


def apply_action(pg, act):
    tab(pg, "start")
    pg.click(f'[data-action="{act}"]')
    pg.wait_for_timeout(300)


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


def xml_info(xml):
    root = ET.fromstring(xml)
    rchg, pchg, markins, markdel, ins, dele = [], [], [], [], [], []
    for e in root.iter(W + "rPrChange"):
        rchg.append({"id": e.attrib.get(W + "id"), "author": e.attrib.get(W + "author"), "date": e.attrib.get(W + "date"), "old": ET.tostring(e.find(W + "rPr"), encoding="unicode") if e.find(W + "rPr") is not None else ""})
    for e in root.iter(W + "pPrChange"):
        pchg.append({"id": e.attrib.get(W + "id"), "author": e.attrib.get(W + "author"), "date": e.attrib.get(W + "date"), "old": ET.tostring(e.find(W + "pPr"), encoding="unicode") if e.find(W + "pPr") is not None else ""})
    for p in root.iter(W + "p"):
        ppr = p.find(W + "pPr")
        if ppr is not None:
            rpr = ppr.find(W + "rPr")
            if rpr is not None:
                for tag, lst in (("ins", markins), ("del", markdel)):
                    for e in rpr.findall(W + tag):
                        lst.append({"id": e.attrib.get(W + "id"), "author": e.attrib.get(W + "author"), "date": e.attrib.get(W + "date")})
    for e in root.iter(W + "ins"):
        parent = None
        # Absatzmarken-ins stehen in pPr/rPr und werden oben separat erfasst.
        if e.attrib.get(W + "author") and e.find(W + "r") is not None:
            ins.append({"id": e.attrib.get(W + "id"), "author": e.attrib.get(W + "author"), "date": e.attrib.get(W + "date"), "text": "".join(t.text or "" for t in e.iter(W + "t"))})
    for e in root.iter(W + "del"):
        if e.find(W + "r") is not None:
            dele.append({"id": e.attrib.get(W + "id"), "author": e.attrib.get(W + "author"), "date": e.attrib.get(W + "date"), "text": "".join(t.text or "" for t in e.iter(W + "delText"))})
    return {"rPrChange": rchg, "pPrChange": pchg, "mark_ins": markins, "mark_del": markdel, "ins": ins, "del": dele}


with sync_playwright() as pw:
    # ==================================================================
    # A) Formate einzeln, über Absätze, Anzeigearten, einzeln/alle, Undo
    # ==================================================================
    b, ctx, pg, errs = launch(pw, 1280, 900)
    pg.set_default_timeout(12000)
    setup_new(pg, "a")
    type_text(pg, "Eins Zwei Drei Vier Fünf Sechs")
    pg.keyboard.press("Enter"); pg.wait_for_timeout(200)
    type_text(pg, "Titelzeile")
    track_on(pg)
    full = flat(pg)
    base_off = full.index("Titelzeile")
    tab(pg, "start")
    # Fett, Kursiv, Unterstrichen, Schriftart, Größe, Farbe je einmal.
    checks = []
    for needle, act in [("Eins", "writer:bold"), ("Zwei", "writer:italic"), ("Drei", "writer:underline")]:
        i = full.index(needle)
        select_flat(pg, i, i + len(needle))
        apply_action(pg, act)
        checks.append((needle, act))
    i = full.index("Vier")
    select_flat(pg, i, i + 4); tab(pg, "start")
    pg.select_option("#w-font", "Georgia"); pg.wait_for_timeout(300)
    i = full.index("Fünf")
    select_flat(pg, i, i + 4); tab(pg, "start")
    pg.select_option("#w-size", "16"); pg.wait_for_timeout(300)
    i = full.index("Sechs")
    select_flat(pg, i, i + 5); tab(pg, "start")
    pg.evaluate("()=>{const i=document.querySelector('#w-color'); i.value='#c00000'; i.dispatchEvent(new Event('change',{bubbles:true}));}")
    pg.wait_for_timeout(300)
    # Ausrichtung des ersten Absatzes.
    select_flat(pg, 0, 1)
    apply_action(pg, "writer:align:center")
    # Formatvorlage des zweiten Absatzes.
    select_flat(pg, base_off, base_off + len("Titelzeile"))
    apply_action(pg, "writer:style:title")
    tab(pg, "review"); pg.wait_for_timeout(200)

    pr0 = paras(pg)[0]
    runs0 = pr0.get("runs", [])
    bytext = {r.get("text"): r for r in runs0}
    print('A_TEXT', json.dumps({k: v for k, v in bytext.items()}, ensure_ascii=False)[:1200], flush=True)
    char_ok = (
        bytext.get("Eins", {}).get("bold") is True and bytext.get("Eins", {}).get("format_rev", {}).get("old", {}).get("bold") is False
        and bytext.get("Zwei", {}).get("italic") is True and bytext.get("Zwei", {}).get("format_rev", {}).get("old", {}).get("italic") is False
        and bytext.get("Drei", {}).get("underline") is True and bytext.get("Drei", {}).get("format_rev", {}).get("old", {}).get("underline") is False
        and bytext.get("Vier", {}).get("font") == "Georgia" and bytext.get("Vier", {}).get("format_rev", {}).get("old", {}).get("font") is None
        and bytext.get("Fünf", {}).get("size") == 16 and bytext.get("Fünf", {}).get("format_rev", {}).get("old", {}).get("size") is None
        and bytext.get("Sechs", {}).get("color") == "#c00000" and bytext.get("Sechs", {}).get("format_rev", {}).get("old", {}).get("color") is None
    )
    check("P5 Zeichenformate einzeln erfasst (Fett, Kursiv, Unterstreichen, Schriftart, Größe, Farbe) mit alten Werten", char_ok, runs0)
    pf = pr0.get("format_rev") or {}
    p1 = paras(pg)[1] if len(paras(pg)) > 1 else {}
    check("P5 Absatzformate erfasst (Ausrichtung zentriert, Formatvorlage Titel) mit alten Werten", pr0.get("align") == "center" and pf.get("old", {}).get("align") == "left" and p1.get("style") == "title" and (p1.get("format_rev") or {}).get("old", {}).get("style") is None, [pr0.get("align"), pf, p1.get("style"), p1.get("format_rev")])
    ns = notes(pg)
    need_notes = ["fett geändert", "kursiv geändert", "unterstrichen geändert", "Schriftart Georgia", "Schriftgröße 16", "Schriftfarbe #c00000", "Ausrichtung zentriert", "Formatvorlage Titel"]
    joined = " · ".join(ns)
    check("P5 Randmarken nennen die Formatänderungen", all(n in joined for n in need_notes), ns)
    note_boxes = pg.eval_on_selector_all("#w-page .w-rev-note", "els => els.map(e => {const r=e.getBoundingClientRect(); return {l:r.left, r:r.right};})")
    page_box = pg.locator("#w-page").bounding_box()
    inside = all(nb["l"] >= page_box["x"] - 1 and nb["r"] <= page_box["x"] + page_box["width"] + 1 for nb in note_boxes)
    check("P5 Randnotizen bleiben innerhalb der Seitenbreite (kein Überlauf)", inside, [note_boxes[:3], page_box])
    pg.screenshot(path=os.path.join(SHOTS, "p5-track-markierungen.png"))

    # Format über eine Auswahl über mehrere Absätze (Fünf Sechs + Titel).
    a_multi = full.index("Fünf")
    b_multi = base_off + 5
    select_flat(pg, a_multi, b_multi)
    apply_action(pg, "writer:underline")
    tab(pg, "review"); pg.wait_for_timeout(200)
    multi_ok = any(r.get("underline") and (r.get("format_rev") or {}).get("old", {}).get("underline") is False for pi, r in all_runs(pg) if pi == 0 and "Fünf" in r.get("text", ""))
    multi_ok = multi_ok and any(r.get("underline") and (r.get("format_rev") or {}).get("old", {}).get("underline") is False for pi, r in all_runs(pg) if pi == 1 and "Titel" in r.get("text", ""))
    check("P5 Format an Auswahl über mehrere Absätze erfasst (Unterstreichen in Absatz 1 und 2)", multi_ok, fmt_revs(pg))

    # Anzeigearten mit Formatvergleich.
    pg.click('[data-action="writer:track-view:all"]'); pg.wait_for_timeout(200)
    all_notes = len(notes(pg))
    pg.screenshot(path=os.path.join(SHOTS, "p5-view-all.png"))
    pg.click('[data-action="writer:track-view:final"]'); pg.wait_for_timeout(250)
    final_notes = pg.locator("#w-page .w-rev-note").count()
    final_style = pg.evaluate("""()=>{const p=document.querySelector('#w-page .w-p'); const spans=[...p.querySelectorAll('span')].filter(s=>s.textContent==='Eins'||s.textContent==='Vier'||s.textContent==='Sechs'); return {align:getComputedStyle(p).textAlign, vals:spans.map(s=>({t:s.textContent, w:getComputedStyle(s).fontWeight, f:getComputedStyle(s).fontFamily, c:getComputedStyle(s).color, sz:getComputedStyle(s).fontSize}))};}""")
    pg.screenshot(path=os.path.join(SHOTS, "p5-view-final.png"))
    pg.click('[data-action="writer:track-view:original"]'); pg.wait_for_timeout(250)
    orig_notes = pg.locator("#w-page .w-rev-note").count()
    orig_style = pg.evaluate("""()=>{const p=document.querySelector('#w-page .w-p'); const spans=[...p.querySelectorAll('span')].filter(s=>s.textContent==='Eins'||s.textContent==='Vier'||s.textContent==='Sechs'); return {align:getComputedStyle(p).textAlign, vals:spans.map(s=>({t:s.textContent, w:getComputedStyle(s).fontWeight, f:getComputedStyle(s).fontFamily, c:getComputedStyle(s).color, sz:getComputedStyle(s).fontSize}))};}""")
    pg.screenshot(path=os.path.join(SHOTS, "p5-view-original.png"))
    pg.click('[data-action="writer:track-view:all"]'); pg.wait_for_timeout(200)
    print('A_STYLES', json.dumps({"final": final_style, "orig": orig_style}, ensure_ascii=False), flush=True)
    orig_map = {v["t"]: v for v in orig_style["vals"]}
    final_map = {v["t"]: v for v in final_style["vals"]}
    check("P5 Anzeigearten: Alle mit Marken, Ohne Markierungen neu (fett, Georgia, rot, zentriert), Original alt (normal, schwarz, links)", all_notes >= 2 and final_notes == 0 and orig_notes == 0 and final_style["align"] == "center" and int(final_map["Eins"]["w"]) >= 600 and "Georgia" in final_map["Vier"]["f"] and final_map["Sechs"]["c"] == "rgb(192, 0, 0)" and orig_style["align"] == "left" and int(orig_map["Eins"]["w"]) < 600 and "Georgia" not in orig_map["Vier"]["f"] and orig_map["Sechs"]["c"] == "rgb(0, 0, 0)", [all_notes, final_notes, orig_notes, final_style, orig_style])

    # Einzelnes Übernehmen/Ablehnen von Formatänderungen mit Undo:
    # erst Absatzformat (Ausrichtung), dann Zeichenformat (Fett auf „Eins“).
    collapse_flat(pg, 0)
    pg.click('[data-action="writer:track-accept"]'); pg.wait_for_timeout(300)
    acc_para = (paras(pg)[0].get("format_rev"), paras(pg)[0].get("align"))
    collapse_flat(pg, 0)
    pg.click('[data-action="writer:track-accept"]'); pg.wait_for_timeout(300)
    acc_fmt = (next((r for pi, r in all_runs(pg) if r.get("text") == "Eins"), {}).get("bold"), next((r for pi, r in all_runs(pg) if r.get("text") == "Eins"), {}).get("format_rev"))
    pg.keyboard.press("Control+z"); pg.wait_for_timeout(300)
    undo_char = next((r for pi, r in all_runs(pg) if r.get("text") == "Eins"), {}).get("format_rev")
    pg.keyboard.press("Control+z"); pg.wait_for_timeout(300)
    undo_para = paras(pg)[0].get("format_rev")
    collapse_flat(pg, 0)
    pg.click('[data-action="writer:track-reject"]'); pg.wait_for_timeout(300)
    rej_para = (paras(pg)[0].get("format_rev"), paras(pg)[0].get("align") or "left")
    collapse_flat(pg, 0)
    pg.click('[data-action="writer:track-reject"]'); pg.wait_for_timeout(300)
    rej_fmt = next((r for pi, r in all_runs(pg) if r.get("text") == "Eins"), {})
    pg.keyboard.press("Control+z"); pg.wait_for_timeout(300)
    undo_char2 = next((r for pi, r in all_runs(pg) if r.get("text") == "Eins"), {})
    pg.keyboard.press("Control+z"); pg.wait_for_timeout(300)
    undo_para2 = paras(pg)[0].get("format_rev")
    check("P5 Absatz- und Zeichenformat einzeln übernehmen/ablehnen mit Undo", acc_para == (None, "center") and acc_fmt[0] is True and acc_fmt[1] is None and undo_char is not None and undo_para is not None and rej_para == (None, "left") and rej_fmt.get("bold") is not True and rej_fmt.get("format_rev") is None and undo_char2.get("bold") is True and undo_char2.get("format_rev") is not None and undo_para2 is not None, [acc_para, acc_fmt, bool(undo_char), bool(undo_para), rej_para, rej_fmt, undo_char2, bool(undo_para2)])

    # Alle übernehmen / alle ablehnen mit Format- und Textvergleich.
    before_txt = flat(pg)
    pg.click('[data-action="writer:track-accept-all"]'); pg.wait_for_timeout(300)
    acc_all = (flat(pg), len(fmt_revs(pg)), len(text_revs(pg)), len(notes(pg)), paras(pg)[0].get("align"), paras(pg)[1].get("style"), next((r for pi, r in all_runs(pg) if r.get("text") == "Eins"), {}).get("bold"), next((r for pi, r in all_runs(pg) if r.get("text") == "Vier"), {}).get("font"))
    check("P5 „Alle übernehmen“ behält neuen Text und neue Formate, entfernt alle Marken", acc_all == (before_txt, 0, 0, 0, "center", "title", True, "Georgia"), acc_all)
    pg.keyboard.press("Control+z"); pg.wait_for_timeout(300)
    undo_all = (len(fmt_revs(pg)) > 0, len(notes(pg)) > 0)
    pg.click('[data-action="writer:track-reject-all"]'); pg.wait_for_timeout(300)
    rej_all_para = paras(pg)[0]
    rej_run_eins = next((r for pi, r in all_runs(pg) if r.get("text") == "Eins"), {})
    rej_run_vier = next((r for pi, r in all_runs(pg) if r.get("text") == "Vier"), {})
    rej_all_align = rej_all_para.get("align") or "left"
    rej_all = (flat(pg), len(fmt_revs(pg)), len(text_revs(pg)), len(notes(pg)), rej_all_align, paras(pg)[1].get("style"), rej_run_eins.get("bold"), rej_run_vier.get("font"))
    pg.keyboard.press("Control+z"); pg.wait_for_timeout(300)
    undo_rej = (len(fmt_revs(pg)) > 0, len(notes(pg)) > 0, next((r for pi, r in all_runs(pg) if r.get("text") == "Eins"), {}).get("bold"))
    rej_all_cmp = (rej_all[0], rej_all[1], rej_all[2], rej_all[3], rej_all[4], rej_all[5], rej_all[6] in (False, None), rej_all[7])
    check("P5 „Alle ablehnen“ setzt Formate zurück (normal, links, keine Vorlage), Undo stellt Marken her", rej_all_cmp == (before_txt, 0, 0, 0, "left", None, True, None) and undo_all == (True, True) and undo_rej == (True, True, True), [rej_all, undo_all, undo_rej])

    check("P5 Abschnitt A keine JS-/Konsolenfehler", len(errs) == 0, list(errs)[:3])
    b.close()

    # ==================================================================
    # B) Absatzmarken: Enter und Absatz löschen, übernehmen/ablehnen
    # ==================================================================
    b, ctx, pg, errs = launch(pw, 1280, 900)
    pg.set_default_timeout(12000)
    setup_new(pg, "b")
    type_text(pg, "Eins Zwei")
    track_on(pg)
    pg.locator("#w-page").click()
    pg.keyboard.press("Control+End"); pg.wait_for_timeout(150)
    pg.keyboard.press("Enter"); pg.wait_for_timeout(350)
    type_text(pg, "Drei")
    after_enter = (["".join(r.get("text", "") for r in p.get("runs", [])) for p in paras(pg)], notes(pg), (paras(pg)[1].get("mark_rev") or {}).get("kind"))
    check("P5 Enter: neuer Absatz mit Marke ¶ erfasst", after_enter[0] == ["Eins Zwei", "Drei"] and any("¶ Absatz eingefügt" in n for n in after_enter[1]) and after_enter[2] == "ins", after_enter)
    mark_at = len(flat(pg))
    collapse_flat(pg, mark_at)
    pg.click('[data-action="writer:track-reject"]'); pg.wait_for_timeout(300)
    enter_rej = (["".join(r.get("text", "") for r in p.get("runs", [])) for p in paras(pg)], len(fmt_revs(pg)))
    pg.keyboard.press("Control+z"); pg.wait_for_timeout(300)
    enter_undo = (len(paras(pg)), notes(pg))
    collapse_flat(pg, mark_at)
    pg.click('[data-action="writer:track-accept"]'); pg.wait_for_timeout(300)
    enter_acc = (len(paras(pg)), len(fmt_revs(pg)), [p.get("mark_rev") for p in paras(pg)])
    check("P5 Enter-Marke einzeln ablehnen/übernehmen mit Undo und korrekter Absatzzahl", enter_rej[0] == ["Eins ZweiDrei"] and enter_rej[1] == 0 and enter_undo[0] == 2 and any("¶ Absatz eingefügt" in n for n in enter_undo[1]) and enter_acc == (2, 0, [None, None]), [enter_rej, enter_undo, enter_acc])

    # Absatz löschen: Rücktaste am Anfang des zweiten Absatzes.
    pg.keyboard.press("Home"); pg.wait_for_timeout(120)
    pg.keyboard.press("Backspace"); pg.wait_for_timeout(350)
    after_del = (["".join(r.get("text", "") for r in p.get("runs", [])) for p in paras(pg)], notes(pg), (paras(pg)[0].get("mark_rev") or {}).get("kind"))
    check("P5 Absatz löschen: Absatzmarke ¶ gelöscht erfasst, Absätze zusammengeführt", after_del[0] == ["Eins ZweiDrei"] and any("¶ Absatz gelöscht" in n for n in after_del[1]) and after_del[2] == "del", after_del)
    collapse_flat(pg, len(flat(pg)))
    pg.click('[data-action="writer:track-reject"]'); pg.wait_for_timeout(300)
    del_rej = (["".join(r.get("text", "") for r in p.get("runs", [])) for p in paras(pg)], len(fmt_revs(pg)))
    pg.keyboard.press("Control+z"); pg.wait_for_timeout(300)
    del_undo = (len(paras(pg)), notes(pg))
    collapse_flat(pg, len(flat(pg)))
    pg.click('[data-action="writer:track-accept"]'); pg.wait_for_timeout(300)
    del_acc = (len(paras(pg)), len(fmt_revs(pg)))
    check("P5 Absatzmarke löschen einzeln ablehnen/übernehmen mit Undo (Absatzzahl 1/2)", del_rej == (["Eins Zwei", "Drei"], 0) and del_undo[0] == 1 and any("¶ Absatz gelöscht" in n for n in del_undo[1]) and del_acc == (1, 0), [del_rej, del_undo, del_acc])

    check("P5 Abschnitt B keine JS-/Konsolenfehler", len(errs) == 0, list(errs)[:3])
    b.close()

    # ==================================================================
    # C) Gemischt: Text, Format, Absatzmarke, Springen, Druck, Breiten
    # ==================================================================
    b, ctx, pg, errs = launch(pw, 1280, 900)
    pg.set_default_timeout(12000)
    setup_new(pg, "c")
    type_text(pg, "Hallo Welt")
    track_on(pg)
    go_off(pg, 5)
    type_text(pg, " schöne")
    pg.keyboard.press("Control+End"); pg.wait_for_timeout(150)
    pg.keyboard.press("Enter"); pg.wait_for_timeout(300)
    type_text(pg, "Neu")
    select_flat(pg, 0, 5)
    apply_action(pg, "writer:bold")
    # Ausrichtung des ersten Absatzes.
    select_flat(pg, 0, 1)
    apply_action(pg, "writer:align:center")
    tab(pg, "review"); pg.wait_for_timeout(200)
    mixed_state = (flat(pg), len(paras(pg)), text_revs(pg), fmt_revs(pg), notes(pg))
    ins_texts = "".join(r["text"] for r in mixed_state[2] if r["kind"] == "ins")
    check("P5 Gemischt: Textänderungen, Fett, Ausrichtung und Enter-Marke gleichzeitig erfasst", mixed_state[0] == "Hallo schöne Welt\nNeu" and mixed_state[1] == 2 and len([r for r in mixed_state[2] if r["kind"] == "ins"]) >= 2 and "schöne" in ins_texts and "Neu" in ins_texts and any(x["art"] == "char" and x["text"] == "Hallo" for x in mixed_state[3]) and any(x["art"] == "para" for x in mixed_state[3]) and any(x["art"] == "mark" and x["kind"] == "ins" for x in mixed_state[3]) and any("fett geändert" in " ".join(mixed_state[4]) for _ in [0]), mixed_state)

    # Springen zur nächsten/vorherigen Änderung.
    pg.keyboard.press("Control+Home"); pg.wait_for_timeout(150)
    pg.click('[data-action="writer:track-next"]'); pg.wait_for_timeout(250)
    sel_next = pg.evaluate("() => getSelection().toString()")
    pg.screenshot(path=os.path.join(SHOTS, "p5-next-change.png"))
    pg.click('[data-action="writer:track-prev"]'); pg.wait_for_timeout(250)
    sel_prev = pg.evaluate("() => getSelection().toString()")
    check("P5 Springen zur nächsten/vorherigen Änderung erfasst Text- und Formatänderungen", "schöne" in sel_next and sel_prev != "", [sel_next, sel_prev])

    # Alle ablehnen -> Original, Undo -> Marken wieder da.
    pg.click('[data-action="writer:track-reject-all"]'); pg.wait_for_timeout(300)
    mixed_run_bold = next((r for pi, r in all_runs(pg) if "Hallo" in r.get("text", "")), {}).get("bold")
    mixed_rej = (flat(pg), len(paras(pg)), len(fmt_revs(pg)), len(text_revs(pg)), mixed_run_bold, paras(pg)[0].get("align") or "left")
    pg.keyboard.press("Control+z"); pg.wait_for_timeout(300)
    mixed_undo = (flat(pg), len(fmt_revs(pg)) > 0)
    check("P5 Gemischt „Alle ablehnen“ ergibt den Originaltext ohne Format, Undo stellt alles her", mixed_rej[0] == "Hallo Welt" and mixed_rej[1] == 1 and mixed_rej[2] == 0 and mixed_rej[3] == 0 and mixed_rej[4] is not True and mixed_rej[5] == "left" and mixed_undo[0] == "Hallo schöne Welt\nNeu" and mixed_undo[1], [mixed_rej, mixed_undo])

    # .docx mit Markierungen speichern (vor dem Übernehmen).
    pg.locator("#w-page .w-p").first.click(); pg.wait_for_timeout(200)
    docx_path = os.path.join(OUT, "p5-writer.docx")
    suggested = save_dl(pg, docx_path)
    REPORT["docx"] = {"datei": docx_path, "bytes": os.path.getsize(docx_path), "name": suggested, "errors": list(errs)[:5]}
    check("P5 .docx speichern ohne JS-/Konsolenfehler", os.path.exists(docx_path) and os.path.getsize(docx_path) > 2000 and len(errs) == 0, [os.path.getsize(docx_path) if os.path.exists(docx_path) else 0, list(errs)[:3]])

    # Alle übernehmen -> Endstand, Screenshot, Druck/PDF und Breiten.
    pg.click('[data-action="writer:track-accept-all"]'); pg.wait_for_timeout(350)
    acc_state = (flat(pg), len(paras(pg)), len(fmt_revs(pg)), len(text_revs(pg)), len(notes(pg)), next((r for pi, r in all_runs(pg) if "Hallo" in r.get("text", "")), {}).get("bold"), paras(pg)[0].get("align"))
    pg.screenshot(path=os.path.join(SHOTS, "p5-accept-all.png"))
    check("P5 Gemischt „Alle übernehmen“: Endtext, 2 Absätze, Fett und zentriert, keine Marken", acc_state == ("Hallo schöne Welt\nNeu", 2, 0, 0, 0, True, "center"), acc_state)

    open_print(pg)
    preview_txt = norm(pg.inner_text("#print-root"))
    preview_marks_n = pg.locator("#print-root .w-rev-note, #print-root .w-ins, #print-root .w-del").count()
    preview_bold = pg.evaluate("""()=>{const el=[...document.querySelectorAll('#print-root span')].find(s=>s.textContent.includes('Hallo')); return el?getComputedStyle(el).fontWeight:null;}""")
    pdf_path = os.path.join(OUT, "p5-writer.pdf")
    pg.pdf(path=pdf_path, prefer_css_page_size=True, print_background=True)
    pg.screenshot(path=os.path.join(SHOTS, "p5-druck.png"))
    pg.click('#print-root [data-action="print:close"]'); pg.wait_for_timeout(300)
    rd = PdfReader(pdf_path)
    pdf_txt = norm("\n".join((p.extract_text() or "") for p in rd.pages))
    REPORT["pdf"] = {"datei": pdf_path, "bytes": os.path.getsize(pdf_path), "seiten": len(rd.pages), "text": pdf_txt[:300], "preview": preview_txt[:300], "preview_marks": preview_marks_n, "preview_bold": preview_bold}
    check("P5 Druck/PDF: Endstand mit neuer Formatierung (fett), ohne Marken", preview_marks_n == 0 and "Hallo schöne Welt" in preview_txt and "Neu" in preview_txt and preview_bold is not None and int(preview_bold) >= 600 and "Hallo schöne Welt" in pdf_txt and "Neu" in pdf_txt, REPORT["pdf"])

    display = {}
    for w, h in [(1280, 900), (800, 900), (480, 900)]:
        pg.set_viewport_size({"width": w, "height": h})
        pg.wait_for_timeout(450)
        rects = pg.eval_on_selector_all(".ribbon-panel [data-action]", "els => els.filter(e => e.offsetParent !== null).map(e => {const r=e.getBoundingClientRect(); return {a:e.dataset.action, l:r.left, r:r.right, t:r.top, b:r.bottom};})")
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
        check(f"P5 Anzeige {w}px: keine Überlappung, kein waagerechter Überlauf, Seite passt", not bad and not overflow and fits, display[str(w)])
        if w == 480:
            pg.eval_on_selector("#w-scroll", "(el)=>{el.scrollTop=0}")
            pg.screenshot(path=os.path.join(SHOTS, "p5-writer-480.png"))
    REPORT["anzeige"] = display
    pg.set_viewport_size({"width": 1280, "height": 900}); pg.wait_for_timeout(350)
    check("P5 Hauptlauf keine JS-/Konsolenfehler", len(errs) == 0, list(errs)[:3])
    b.close()

    # ==================================================================
    # D) .docx: XML, python-docx, Fremdimport, Rundlauf
    # ==================================================================
    zf = zipfile.ZipFile(docx_path)
    doc_xml = zf.read("word/document.xml").decode("utf-8")
    xi = xml_info(doc_xml)
    REPORT["docx_xml"] = xi
    rchg_ok = len(xi["rPrChange"]) >= 1 and any(e["author"] == "Anna Prüfer" and e["date"] for e in xi["rPrChange"])
    pchg_ok = len(xi["pPrChange"]) >= 1 and any(e["author"] == "Anna Prüfer" and e["date"] for e in xi["pPrChange"])
    mark_ok = len(xi["mark_ins"]) >= 1 and any(e["author"] == "Anna Prüfer" and e["date"] for e in xi["mark_ins"])
    check("P5 docx: w:rPrChange, w:pPrChange und Absatzmarke w:rPr/w:ins mit Autor und Datum", rchg_ok and pchg_ok and mark_ok, xi)
    import docx as pydocx
    pdoc = pydocx.Document(docx_path)
    py_paras = [p.text for p in pdoc.paragraphs if p.text.strip()]
    REPORT["python_docx"] = {"absaetze": py_paras, "teile": [str(x.partname) for x in pdoc.part.package.parts if "document.xml" in str(x.partname)]}
    check("P5 docx: python-docx öffnet die Datei gültig", "/word/document.xml" in REPORT["python_docx"]["teile"] and len(py_paras) >= 1, REPORT["python_docx"])

    # Fremddatei mit python-docx bauen: rPrChange, pPrChange, Absatzmarke w:del.
    from docx.oxml import OxmlElement
    from docx.oxml.ns import qn
    from docx.enum.text import WD_ALIGN_PARAGRAPH
    foreign = pydocx.Document()
    fp1 = foreign.add_paragraph()
    fp1.add_run("Fremd ")
    fr_run = fp1.add_run("fett")
    fr_run.bold = True
    fp1.alignment = WD_ALIGN_PARAGRAPH.CENTER
    fp2 = foreign.add_paragraph()
    fp2.add_run(" Zweiter")
    ppr = fp1._p.get_or_add_pPr()
    pchg = OxmlElement("w:pPrChange"); pchg.set(qn("w:id"), "21"); pchg.set(qn("w:author"), "Erika Fremd"); pchg.set(qn("w:date"), "2026-12-26T12:00:00Z")
    oldppr = OxmlElement("w:pPr"); jc_old = OxmlElement("w:jc"); jc_old.set(qn("w:val"), "left"); oldppr.append(jc_old); pchg.append(oldppr); ppr.append(pchg)
    prpr = OxmlElement("w:rPr"); pdel = OxmlElement("w:del"); pdel.set(qn("w:id"), "22"); pdel.set(qn("w:author"), "Erika Fremd"); pdel.set(qn("w:date"), "2026-12-26T12:00:01Z"); prpr.append(pdel); ppr.append(prpr)
    rpr = fr_run._r.get_or_add_rPr()
    rchg = OxmlElement("w:rPrChange"); rchg.set(qn("w:id"), "23"); rchg.set(qn("w:author"), "Erika Fremd"); rchg.set(qn("w:date"), "2026-12-26T12:00:02Z")
    oldrpr = OxmlElement("w:rPr"); rchg.append(oldrpr); rpr.append(rchg)
    foreign_path = os.path.join(OUT, "p5-fremd.docx")
    foreign.save(foreign_path)
    fx = zipfile.ZipFile(foreign_path).read("word/document.xml").decode("utf-8")
    REPORT["fremd_datei"] = {"xml_rPrChange": "w:rPrChange" in fx, "xml_pPrChange": "w:pPrChange" in fx, "xml_mark_del": "<w:rPr><w:del" in fx}
    check("P5 Fremddatei mit python-docx erzeugt (w:rPrChange, w:pPrChange, Absatzmarke w:del)", REPORT["fremd_datei"]["xml_rPrChange"] and REPORT["fremd_datei"]["xml_pPrChange"] and REPORT["fremd_datei"]["xml_mark_del"], REPORT["fremd_datei"])

    b2, ctx2, pg2, errs2 = launch(pw, 1280, 900)
    pg2.set_default_timeout(10000)
    home(pg2, base=BASE + "fremd5")
    pg2.wait_for_selector("#file-input", state="attached")
    pg2.set_input_files("#file-input", os.path.abspath(foreign_path))
    pg2.wait_for_selector("#app.view-writer", timeout=14000)
    pg2.wait_for_timeout(1100)
    pg2.click('[data-action="writer:tab:review"]'); pg2.wait_for_timeout(250)
    f_model = paras(pg2)
    f_fr = fmt_revs(pg2)
    f_notes = notes(pg2)
    f_norm = norm(pg2.inner_text("#w-page"))
    pg2.screenshot(path=os.path.join(SHOTS, "p5-import-fremd.png"))
    REPORT["fremd_import"] = {"text": flat(pg2), "paras": len(f_model), "fmt_revs": f_fr, "notes": f_notes}
    f_ok = (
        flat(pg2) == "Fremd fett Zweiter" and len(f_model) == 1
        and any(x["art"] == "char" and x["text"] == "fett" and x["author"] == "Erika Fremd" and x["old"].get("bold") is False for x in f_fr)
        and any(x["art"] == "para" and x["author"] == "Erika Fremd" and x["old"].get("align") == "left" for x in f_fr)
        and any(x["art"] == "mark" and x["kind"] == "del" and x["author"] == "Erika Fremd" for x in f_fr)
        and any("fett geändert" in " ".join(f_notes) for _ in [0]) and any("Ausrichtung zentriert" in " ".join(f_notes) for _ in [0]) and any("¶ Absatz gelöscht" in " ".join(f_notes) for _ in [0])
    )
    check("P5 Fremdimport: w:rPrChange, w:pPrChange und Absatzmarke w:del gelesen und angezeigt", f_ok, REPORT["fremd_import"])

    pg2.click('[data-action="writer:track-view:original"]'); pg2.wait_for_timeout(250)
    f_orig = pg2.evaluate("""()=>{const p=document.querySelector('#w-page .w-p'); const run=[...p.querySelectorAll('span')].find(s=>s.textContent==='fett'); return {align:getComputedStyle(p).textAlign, bold:run?getComputedStyle(run).fontWeight:null, notes:document.querySelectorAll('#w-page .w-rev-note').length, pars:document.querySelectorAll('#w-page .w-p').length};}""")
    pg2.click('[data-action="writer:track-view:final"]'); pg2.wait_for_timeout(250)
    f_final = pg2.evaluate("""()=>{const p=document.querySelector('#w-page .w-p'); const run=[...p.querySelectorAll('span')].find(s=>s.textContent==='fett'); return {align:getComputedStyle(p).textAlign, bold:run?getComputedStyle(run).fontWeight:null, notes:document.querySelectorAll('#w-page .w-rev-note').length, pars:document.querySelectorAll('#w-page .w-p').length};}""")
    pg2.click('[data-action="writer:track-view:all"]'); pg2.wait_for_timeout(200)
    check("P5 Fremdimport: Original alt (links, nicht fett, 2 Absätze), Ohne Markierungen neu (zentriert, fett, 1 Absatz)", f_orig == {"align": "left", "bold": "400", "notes": 0, "pars": 2} and f_final == {"align": "center", "bold": "700", "notes": 0, "pars": 1}, [f_orig, f_final])

    pg2.click('[data-action="writer:track-reject-all"]'); pg2.wait_for_timeout(300)
    f_rej = (["".join(r.get("text", "") for r in p.get("runs", [])) for p in paras(pg2)], len(fmt_revs(pg2)), next((r for pi, r in all_runs(pg2) if r.get("text") == "fett"), {}).get("bold"), paras(pg2)[0].get("align") or "left")
    pg2.keyboard.press("Control+z"); pg2.wait_for_timeout(300)
    f_undo = (flat(pg2), len(fmt_revs(pg2)) > 0)
    pg2.click('[data-action="writer:track-accept-all"]'); pg2.wait_for_timeout(300)
    f_acc = (flat(pg2), len(paras(pg2)), len(fmt_revs(pg2)), next((r for pi, r in all_runs(pg2) if r.get("text") == "fett"), {}).get("bold"), paras(pg2)[0].get("align"))
    check("P5 Fremdimport: Ablehnen ergibt 2 Absätze alt (nicht fett, links), Übernehmen ergibt Endstand (fett, zentriert, 1 Absatz), Undo dazwischen", f_rej == (["Fremd fett", " Zweiter"], 0, None, "left") and f_undo == ("Fremd fett Zweiter", True) and f_acc == ("Fremd fett Zweiter", 1, 0, True, "center"), [f_rej, f_undo, f_acc])
    check("P5 Fremdimport: keine JS-/Konsolenfehler", len(errs2) == 0, list(errs2)[:3])
    b2.close()

    # Rundlauf: Export mit Marken -> frisches Profil -> prüfen -> alle übernehmen -> erneut öffnen.
    b3, ctx3, pg3, errs3 = launch(pw, 1280, 900)
    pg3.set_default_timeout(10000)
    home(pg3, base=BASE + "rt5")
    pg3.wait_for_selector("#file-input", state="attached")
    pg3.set_input_files("#file-input", os.path.abspath(docx_path))
    pg3.wait_for_selector("#app.view-writer", timeout=14000)
    pg3.wait_for_timeout(1200)
    pg3.click('[data-action="writer:tab:review"]'); pg3.wait_for_timeout(250)
    rt_revs = fmt_revs(pg3)
    rt_txt = flat(pg3)
    rt_notes = notes(pg3)
    pg3.screenshot(path=os.path.join(SHOTS, "p5-rundlauf.png"))
    rt_ok = (
        rt_txt == "Hallo schöne Welt\nNeu" and len(paras(pg3)) == 2
        and any(x["art"] == "char" and x["author"] == "Anna Prüfer" and x["old"].get("bold") is False for x in rt_revs)
        and any(x["art"] == "para" and x["author"] == "Anna Prüfer" and x["old"].get("align") == "left" for x in rt_revs)
        and any(x["art"] == "mark" and x["kind"] == "ins" and x["author"] == "Anna Prüfer" for x in rt_revs)
        and any("fett geändert" in " ".join(rt_notes) for _ in [0]) and any("¶ Absatz eingefügt" in " ".join(rt_notes) for _ in [0])
    )
    REPORT["rundlauf"] = {"text": rt_txt, "paras": len(paras(pg3)), "fmt_revs": rt_revs, "notes": rt_notes}
    check("P5 Rundlauf: frisches Profil zeigt Format- und Absatzmarken mit Autoren", rt_ok, REPORT["rundlauf"])
    pg3.click('[data-action="writer:track-accept-all"]'); pg3.wait_for_timeout(300)
    rt_acc = (flat(pg3), len(paras(pg3)), len(fmt_revs(pg3)), next((r for pi, r in all_runs(pg3) if "Hallo" in r.get("text", "")), {}).get("bold"), paras(pg3)[0].get("align"))
    pg3.locator("#w-page .w-p").first.click(); pg3.wait_for_timeout(200)
    docx2 = os.path.join(OUT, "p5-writer-uebernommen.docx")
    save_dl(pg3, docx2)
    check("P5 Rundlauf: nach „Alle übernehmen“ Endtext mit neuer Formatierung ohne Marken", rt_acc == ("Hallo schöne Welt\nNeu", 2, 0, True, "center"), rt_acc)
    check("P5 Rundlauf: keine JS-/Konsolenfehler", len(errs3) == 0, list(errs3)[:3])
    b3.close()

    b4, ctx4, pg4, errs4 = launch(pw, 1280, 900)
    pg4.set_default_timeout(10000)
    home(pg4, base=BASE + "rt5b")
    pg4.wait_for_selector("#file-input", state="attached")
    pg4.set_input_files("#file-input", os.path.abspath(docx2))
    pg4.wait_for_selector("#app.view-writer", timeout=14000)
    pg4.wait_for_timeout(1100)
    final_txt = flat(pg4)
    final_bold = next((r for pi, r in all_runs(pg4) if "Hallo" in r.get("text", "")), {}).get("bold")
    final_align = paras(pg4)[0].get("align")
    final_revs = len(fmt_revs(pg4)) + len(text_revs(pg4))
    check("P5 Rundlauf: erneut gespeicherte Datei in frischem Profil hat Endtext und Endformat", final_txt == "Hallo schöne Welt\nNeu" and final_bold is True and final_align == "center" and final_revs == 0, [final_txt, final_bold, final_align, final_revs])
    check("P5 Rundlauf: keine JS-/Konsolenfehler (Endstand)", len(errs4) == 0, list(errs4)[:3])
    b4.close()

    REPORT["results"] = [{"name": n, "ok": ok, "detail": str(d)[:500]} for n, ok, d in RESULTS]
    with open(os.path.join(HERE, "p5-writer.json"), "w") as f:
        json.dump(REPORT, f, ensure_ascii=False, indent=1)
    summary("P5 Writer")
