import sys, os, re, json, base64, zipfile, zlib, struct
sys.path.insert(0, ".tmp")
from k_common import *

SHOTS = "shots"
PROBE = ".tmp/k-probe"
os.makedirs(PROBE, exist_ok=True)
os.makedirs(SHOTS, exist_ok=True)
IMG = os.path.join(PROBE, "o-bild.png")


def write_png(path, w=400, h=300):
    rows = b""
    for y in range(h):
        row = bytearray([0])
        for x in range(w):
            row += bytes([(x * 255 // w), (y * 255 // h), 140])
        rows += bytes(row)

    def chunk(tag, data):
        c = struct.pack(">I", len(data)) + tag + data
        return c + struct.pack(">I", zlib.crc32(tag + data) & 0xffffffff)

    png = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 2, 0, 0, 0)) + chunk(b"IDAT", zlib.compress(rows, 6)) + chunk(b"IEND", b"")
    with open(path, "wb") as f:
        f.write(png)


write_png(IMG)
DU = "data:image/png;base64," + base64.b64encode(open(IMG, "rb").read()).decode()


def shot(pg, name, full=False):
    pg.screenshot(path=os.path.join(SHOTS, name), full_page=full)


def act(pg, a, wait=250):
    pg.click(f'[data-action="{a}"]')
    pg.wait_for_timeout(wait)


def new_view(pg, view):
    home(pg)
    pg.click(f'[data-action="home:new:{view}"]')
    pg.wait_for_selector(f"#app.view-{view}", timeout=10000)
    pg.wait_for_timeout(400)


def cell(pg, r, c):
    return pg.locator(f'[data-action="calc:cell:{r}:{c}"]').first


def ctext(pg, r, c):
    try:
        return cell(pg, r, c).inner_text().strip()
    except Exception:
        return "<missing>"


def put(pg, r, c, text, key="Enter"):
    cell(pg, r, c).click()
    pg.wait_for_timeout(60)
    pg.keyboard.type(text, delay=8)
    pg.keyboard.press(key)
    pg.wait_for_timeout(80)


def wcell(pg, r, c):
    return pg.locator(f'#w-page .w-table [data-r="{r}"][data-c="{c}"]').first


def wfill(pg, r, c, text):
    wcell(pg, r, c).click()
    pg.wait_for_timeout(140)
    pg.keyboard.insert_text(text)
    pg.wait_for_timeout(240)


def table_info(pg):
    return pg.evaluate("""() => {
      const t = document.querySelector('#w-page .w-table');
      if (!t) return null;
      const trs = [...t.querySelectorAll('tr')];
      const rows = trs.map(tr => [...tr.children].map(td => ({txt: (td.textContent||'').trim(), r: td.getAttribute('data-r'), c: td.getAttribute('data-c'), rs: td.getAttribute('rowspan'), cs: td.getAttribute('colspan'), tag: td.tagName})));
      return {cls: t.className, cols: t.querySelectorAll('colgroup col').length, rows, border: t.getAttribute('data-border'), header: t.getAttribute('data-header'), repeat: t.getAttribute('data-repeat'), thead: t.querySelectorAll('thead').length, th: t.querySelectorAll('thead th').length};
    }""")


def panel_hint(pg):
    try:
        return pg.inner_text(".ribbon-panel .hint")
    except Exception:
        return ""


def select_range(pg, r1, c1, r2, c2):
    pg.evaluate("""([r1, c1, r2, c2]) => {
      const a = document.querySelector(`#w-page .w-table [data-r="${r1}"][data-c="${c1}"]`);
      const b = document.querySelector(`#w-page .w-table [data-r="${r2}"][data-c="${c2}"]`);
      const r = document.createRange();
      r.setStart(a, 0);
      r.setEnd(b, 0);
      const s = getSelection();
      s.removeAllRanges();
      s.addRange(r);
    }""", [r1, c1, r2, c2])
    pg.wait_for_timeout(380)


def bars_info(pg, col=4, rows=(4, 5, 6)):
    return pg.evaluate("""([col, rows]) => rows.map(r => {
      const c = document.querySelector(`[data-action="calc:cell:${r}:${col}"]`);
      const bar = c ? c.querySelector('.cf-bar') : null;
      const i = bar ? bar.querySelector('i') : null;
      if (!bar || !i) return null;
      return {ratio: i.getBoundingClientRect().width / Math.max(1, bar.getBoundingClientRect().width), style: i.getAttribute('style') || ''};
    })""", [col, list(rows)])


with sync_playwright() as pw:
    b, ctx, pg, errs = launch(pw, 1280, 800)

    # =====================================================================
    # 1) Writer: Kontextregister „Tabelle“
    # =====================================================================
    new_view(pg, "writer")
    pg.click("#w-page .w-p")
    pg.wait_for_timeout(150)
    pg.keyboard.press("Control+End")
    pg.click('[data-action="writer:tab:insert"]')
    pg.wait_for_timeout(250)
    pg.click('[data-action="writer:table"]')
    pg.wait_for_timeout(250)
    modal_input(pg, "4 x 3")
    pg.wait_for_timeout(450)
    info = table_info(pg)
    check("O-W Tabelle: 4×3 eingefügt (3 Spalten, Kopfzeile th)", info is not None and len(info["rows"]) == 4 and info["cols"] == 3 and all(c["tag"] == "TH" for c in info["rows"][0]), info)
    for r, c, txt in [(0, 0, "A"), (0, 1, "B"), (0, 2, "C"), (1, 0, "1"), (1, 1, "2"), (1, 2, "3"), (2, 0, "4"), (2, 1, "5"), (2, 2, "6"), (3, 0, "7"), (3, 1, "8"), (3, 2, "9")]:
        wfill(pg, r, c, txt)
    wcell(pg, 1, 1).click()
    pg.wait_for_timeout(350)
    ctx_tab = pg.locator(".rtab.ctx", has_text="Tabelle")
    has_ctx = ctx_tab.count() == 1 and "Tabelle" in ctx_tab.inner_text()
    check("O-W Tabelle: Klick in Zelle zeigt Kontextregister „Tabelle“", has_ctx, [ctx_tab.count(), toast(pg)])
    if has_ctx:
        ctx_tab.click()
        pg.wait_for_timeout(400)
    check("O-W Tabelle: Register zeigt aktive Zelle B2 und Tabellengröße 4 × 3 an", "Zelle B2" in panel_hint(pg) and "4 × 3" in panel_hint(pg), panel_hint(pg))
    active = pg.locator(".rtab.ctx.active").inner_text().strip() if pg.locator(".rtab.ctx.active").count() else ""
    btns = pg.eval_on_selector_all('.ribbon [data-action^="writer:tbl:"]', 'els => els.map(e => ({a:e.dataset.action, t:e.textContent.trim(), dis:e.disabled}))')
    acts = [x["a"] for x in btns]
    want_acts = ["writer:tbl:row-above", "writer:tbl:row-below", "writer:tbl:col-left", "writer:tbl:col-right", "writer:tbl:merge", "writer:tbl:split", "writer:tbl:row-del", "writer:tbl:col-del"]
    check("O-W Tabelle: Register aktiv, alle 8 Tabellenbefehle sichtbar", active == "Tabelle" and all(a in acts for a in want_acts), [active, acts, toast(pg)])
    fields = pg.evaluate("""() => ({border: (document.getElementById('w-tbl-border')||{}).value, header: (document.getElementById('w-tbl-header')||{}).checked, repeat: (document.getElementById('w-tbl-repeat')||{}).checked, opts: [...((document.getElementById('w-tbl-border')||{querySelectorAll:()=>[]}).querySelectorAll('option')||[])].map(o=>o.value)})""")
    check("O-W Tabelle: Felder Rahmen/Kopfzeile/Kopfzeile wiederholen vorhanden", fields["border"] == "all" and fields["header"] is True and fields["repeat"] is False and fields["opts"] == ["all", "none", "outer", "horizontal"], fields)
    shot(pg, "o-writer-tabelle-register.png")

    # Zeile oben (in Zeile 2 = Index 1 mit "2")
    act(pg, "writer:tbl:row-above", 420)
    info = table_info(pg)
    check("O-W Tabelle: Zeile oben fügt leere Zeile vor B2 ein, Kopfzeile bleibt", info is not None and len(info["rows"]) == 5 and [c["txt"] for c in info["rows"][1]] == ["", "", ""] and info["rows"][2][1]["txt"] == "2" and info["rows"][0][0]["tag"] == "TH" and "Zelle B2" in panel_hint(pg), [table_info(pg), panel_hint(pg)])
    # Zeile unten (aktive Zelle ist jetzt neue leere Zeile 2)
    act(pg, "writer:tbl:row-below", 420)
    info = table_info(pg)
    check("O-W Tabelle: Zeile unten fügt leere Zeile unter B2 ein, Werte wandern mit", info is not None and len(info["rows"]) == 6 and info["rows"][2][1]["txt"] == "" and info["rows"][3][1]["txt"] == "2" and "Zelle B3" in panel_hint(pg), [table_info(pg), panel_hint(pg)])

    # Spalte links von B1
    wcell(pg, 0, 1).click()
    pg.wait_for_timeout(300)
    act(pg, "writer:tbl:col-left", 420)
    info = table_info(pg)
    row0 = [c["txt"] for c in info["rows"][0]] if info else []
    check("O-W Tabelle: Spalte links von B1 einfügen (4 Spalten, Kopfzeile A/leer/B/C)", info is not None and info["cols"] == 4 and len(info["rows"][0]) == 4 and row0 == ["A", "", "B", "C"] and "Zelle B1" in panel_hint(pg), [info and info["cols"], row0, panel_hint(pg)])
    # Spalte rechts (von der neuen leeren B1)
    act(pg, "writer:tbl:col-right", 420)
    info = table_info(pg)
    row0 = [c["txt"] for c in info["rows"][0]] if info else []
    check("O-W Tabelle: Spalte rechts einfügen (5 Spalten, Kopfzeile A/leer/leer/B/C)", info is not None and info["cols"] == 5 and len(info["rows"][0]) == 5 and row0 == ["A", "", "", "B", "C"], [info and info["cols"], row0])
    # Rückgängig / Wiederholen
    pg.click('.tb-quick [data-action="writer:undo"]')
    pg.wait_for_timeout(420)
    c_undo = table_info(pg)["cols"]
    pg.click('.tb-quick [data-action="writer:redo"]')
    pg.wait_for_timeout(420)
    c_redo = table_info(pg)["cols"]
    check("O-W Tabelle: Strg+Z/Wiederholen nimmt Spalteneinfügen zurück und holt es wieder", (c_undo, c_redo) == (4, 5), [c_undo, c_redo])

    # Zellen verbinden (A2:B3)
    select_range(pg, 1, 0, 2, 1)
    hint_r = panel_hint(pg)
    merge_btn = pg.locator('[data-action="writer:tbl:merge"]')
    merge_en = not merge_btn.is_disabled()
    if merge_en:
        merge_btn.click()
        pg.wait_for_timeout(450)
    info = table_info(pg)
    mcell = None
    if info:
        for row in info["rows"]:
            for c in row:
                if c["r"] == "1" and c["c"] == "0":
                    mcell = c
    merged_ok = info is not None and mcell is not None and mcell["rs"] == "2" and mcell["cs"] == "2"
    check("O-W Tabelle: Bereich A2:B3 markieren und verbinden (rowspan 2, colspan 2)", merge_en and "Bereich A2:B3" in hint_r and merged_ok, [hint_r, merge_en, mcell, toast(pg)])
    split_btn = pg.locator('[data-action="writer:tbl:split"]')
    split_en = not split_btn.is_disabled()
    if split_en:
        split_btn.click()
        pg.wait_for_timeout(450)
    info2 = table_info(pg)
    split_ok = info2 is not None and any(c["r"] == "2" and c["c"] == "1" for row in info2["rows"] for c in row) and not any(c["rs"] or c["cs"] for row in info2["rows"] for c in row)
    check("O-W Tabelle: Zelle teilen stellt die 4 Zellen wieder her", split_en and split_ok, [split_en, info2, toast(pg)])

    # Rahmen
    pg.select_option("#w-tbl-border", "none")
    pg.wait_for_timeout(420)
    b_none = table_info(pg)
    pg.select_option("#w-tbl-border", "outer")
    pg.wait_for_timeout(420)
    b_outer = table_info(pg)
    pg.select_option("#w-tbl-border", "horizontal")
    pg.wait_for_timeout(420)
    b_horiz = table_info(pg)
    b_ok = (
        b_none and "b-none" in b_none["cls"] and b_none["border"] == "none"
        and b_outer and "b-outer" in b_outer["cls"] and b_outer["border"] == "outer"
        and b_horiz and "b-horiz" in b_horiz["cls"] and b_horiz["border"] == "horizontal"
    )
    check("O-W Tabelle: Rahmen umschalten (keine / nur außen / nur waagerecht)", b_ok, [b_none and b_none["cls"], b_outer and b_outer["cls"], b_horiz and b_horiz["cls"], toast(pg)])
    # Kopfzeile aus/ein, Kopfzeile wiederholen
    pg.uncheck("#w-tbl-header")
    pg.wait_for_timeout(420)
    h_off = table_info(pg)
    pg.check("#w-tbl-header")
    pg.wait_for_timeout(420)
    h_on = table_info(pg)
    pg.check("#w-tbl-repeat")
    pg.wait_for_timeout(420)
    h_rep = table_info(pg)
    h_ok = (
        h_off and h_off["header"] == "0" and h_off["rows"][0][0]["tag"] == "TD"
        and h_on and h_on["header"] == "1" and h_on["rows"][0][0]["tag"] == "TH" and h_on["thead"] == 0
        and h_rep and h_rep["repeat"] == "1" and h_rep["thead"] == 1 and h_rep["th"] == 5
    )
    check("O-W Tabelle: Kopfzeile aus/ein und „Kopfzeile wiederholen“ (thead)", h_ok, [h_off and h_off["header"], h_on and h_on["header"], h_rep, toast(pg)])

    # Spalte löschen (B, leer) und Zeile löschen (Zeile 4 mit "1")
    wcell(pg, 1, 1).click()
    pg.wait_for_timeout(280)
    act(pg, "writer:tbl:col-del", 420)
    info = table_info(pg)
    col_del_ok = info is not None and info["cols"] == 4 and len(info["rows"][0]) == 4
    wcell(pg, 3, 0).click()
    pg.wait_for_timeout(280)
    before_txt = wcell(pg, 3, 0).inner_text().strip()
    act(pg, "writer:tbl:row-del", 420)
    info = table_info(pg)
    row_del_ok = info is not None and len(info["rows"]) == 5 and info["rows"][3][0]["txt"] == "4"
    check("O-W Tabelle: Spalte löschen und Zeile löschen (Werte rücken nach)", col_del_ok and row_del_ok and before_txt == "1", [info and info["cols"], info and len(info["rows"]), info and info["rows"][3] if info else None, toast(pg)])
    pg.click('.tb-quick [data-action="writer:undo"]')
    pg.wait_for_timeout(420)
    back_rows = table_info(pg)["rows"]
    check("O-W Tabelle: Rückgängig holt die gelöschte Zeile zurück", len(back_rows) == 6 and back_rows[3][0]["txt"] == "1", len(back_rows))

    # Für Export: A2:B3 verbinden (Kopfzeile wiederholen + Rahmen waagerecht bleiben)
    select_range(pg, 1, 0, 2, 1)
    if not pg.locator('[data-action="writer:tbl:merge"]').is_disabled():
        pg.click('[data-action="writer:tbl:merge"]')
        pg.wait_for_timeout(450)
    shot(pg, "o-writer-tabelle.png")
    docx = save_download(pg, "Control+s")
    z = zipfile.ZipFile(docx)
    dx = z.read("word/document.xml").decode()
    x_ok = (
        "<w:tblHeader/>" in dx
        and '<w:insideV w:val="nil"/>' in dx
        and '<w:gridSpan w:val="2"/>' in dx
        and '<w:vMerge w:val="restart"/>' in dx
        and "<w:vMerge/>" in dx
    )
    check("O-W Export: .docx enthält tblHeader, Rahmen waagerecht (insideV nil), gridSpan und vMerge", x_ok, [("<w:tblHeader/>" in dx), ('<w:insideV w:val="nil"/>' in dx), ('<w:gridSpan w:val="2"/>' in dx), ('<w:vMerge w:val="restart"/>' in dx), ("<w:vMerge/>" in dx)])
    # Reimport
    new_view(pg, "writer")
    pg.set_input_files("#file-input", docx)
    pg.wait_for_timeout(1500)
    ri = table_info(pg)
    rm = None
    if ri:
        for row in ri["rows"]:
            for c in row:
                if c["r"] == "1" and c["c"] == "0":
                    rm = c
    ri_ok = ri is not None and len(ri["rows"]) == 6 and ri["cols"] == 4 and ri["thead"] == 1 and ri["border"] == "horizontal" and "b-horiz" in ri["cls"] and rm is not None and rm["rs"] == "2" and rm["cs"] == "2"
    check("O-W Reimport: Tabelle mit Verbund (2×2), Kopfzeile wiederholen und Rahmen waagerecht wieder da", ri_ok, [ri and (len(ri["rows"]), ri["cols"], ri["thead"], ri["border"], ri["cls"]), rm])
    wcell(pg, 1, 0).click()
    pg.wait_for_timeout(380)
    ct = pg.locator(".rtab.ctx", has_text="Tabelle")
    if ct.count():
        ct.click()
        pg.wait_for_timeout(400)
    vals = pg.evaluate("""() => ({border: (document.getElementById('w-tbl-border')||{}).value, header: (document.getElementById('w-tbl-header')||{}).checked, repeat: (document.getElementById('w-tbl-repeat')||{}).checked, splitDis: (document.querySelector('[data-action="writer:tbl:split"]')||{}).disabled})""")
    check("O-W Reimport: Register „Tabelle“ zeigt Rahmen waagerecht, Kopfzeile + wiederholen an, Teilen aktiv", vals == {"border": "horizontal", "header": True, "repeat": True, "splitDis": False}, [vals, toast(pg)])
    print("errors 1:", errs[:3])
    summary("O 1 Writer-Tabelle")
    RESULTS.clear()

    # =====================================================================
    # 2) Writer: sauberer Textfluss um umflossene Bilder (Seitenumbruch)
    # =====================================================================
    paras = [{"runs": [{"text": f"Oben {i}"}]} for i in range(25)]
    paras.append({"runs": [{"text": "Text neben dem Bild läuft hier weiter und bricht neben dem Bild schmal um. " * 2}, {"image": DU, "size": 320, "image_h": 260, "wrap": "squareRight", "pos": [20, 0]}]})
    paras += [{"runs": [{"text": f"Absatz unter dem Bild {i}"}]} for i in range(1, 11)]
    float_doc = {
        "format": "strudel-writer", "version": 1, "title": "O-Textfluss",
        "page": {"width": 794, "height": 1123, "margin_top": 96, "margin_right": 96, "margin_bottom": 96, "margin_left": 96},
        "font_family": "Calibri", "font_size": 11, "paragraphs": paras,
    }
    fpath = os.path.join(PROBE, "o-float.json")
    with open(fpath, "w", encoding="utf-8") as f:
        json.dump(float_doc, f, ensure_ascii=False)
    new_view(pg, "writer")
    pg.set_input_files("#file-input", os.path.abspath(fpath))
    pg.wait_for_timeout(1400)
    pages = pg.evaluate("""() => [...document.querySelectorAll('.w-sheet')].map(s => ({paras: s.querySelectorAll('.w-body > .w-p').length, img: !!s.querySelector('.w-imgwrap'), last: (() => { const ps = s.querySelectorAll('.w-body > .w-p'); return ps.length ? ps[ps.length-1].innerText.trim() : ''; })()}))""")
    ok_float = len(pages) == 2 and pages[0]["paras"] == 25 and not pages[0]["img"] and pages[1]["paras"] == 11 and pages[1]["img"] and pages[1]["last"] == "Absatz unter dem Bild 10"
    check("O-W Textfluss: Bild passt nicht mehr auf Seite 1 → Seite 2; Absatz darüber bleibt Seite 1, Absätze darunter laufen alle auf Seite 2 weiter", ok_float, pages)
    # Text unterhalb des Bildes: Absatz 10 steht auf Seite 2; kein Absatz der 10 unter dem Bild wurde auf Seite 1 abgeschnitten
    p1_text = pg.evaluate("() => document.querySelectorAll('.w-sheet')[0].innerText")
    check("O-W Textfluss: Seite 1 enthält keinen Absatz von unterhalb des Bildes", "Oben 24" in p1_text and "Absatz unter dem Bild" not in p1_text and "Text neben dem Bild" not in p1_text)
    shot(pg, "o-writer-textfluss.png")
    print("errors 2:", errs[:3])
    summary("O 2 Writer-Textfluss")
    RESULTS.clear()

    # =====================================================================
    # 3) Writer: „Quadrat rechts“ X-Versatz Export + Reimport
    # =====================================================================
    qdoc = {
        "format": "strudel-writer", "version": 1, "title": "O-Quadrat-rechts",
        "page": {"width": 794, "height": 1123, "margin_top": 96, "margin_right": 96, "margin_bottom": 96, "margin_left": 96},
        "font_family": "Calibri", "font_size": 11,
        "paragraphs": [{"runs": [{"text": "Bild mit Umbruch Quadrat rechts und festem X-Versatz: " * 3}, {"image": DU, "size": 320, "image_h": 300, "wrap": "squareRight", "pos": [40, 12]}]}],
    }
    qpath = os.path.join(PROBE, "o-square-right.json")
    with open(qpath, "w", encoding="utf-8") as f:
        json.dump(qdoc, f, ensure_ascii=False)
    new_view(pg, "writer")
    pg.set_input_files("#file-input", os.path.abspath(qpath))
    pg.wait_for_timeout(1300)
    pg.click("#w-page .w-imgwrap")
    pg.wait_for_timeout(400)
    ct = pg.locator(".rtab.ctx", has_text="Bild")
    if ct.count():
        ct.click()
        pg.wait_for_timeout(400)
    x0 = pg.input_value("#w-img-x") if pg.locator("#w-img-x").count() else "?"
    y0 = pg.input_value("#w-img-y") if pg.locator("#w-img-y").count() else "?"
    wrap0 = pg.input_value("#w-img-wrap") if pg.locator("#w-img-wrap").count() else "?"
    style0 = pg.evaluate("() => { const w = document.querySelector('#w-page .w-imgwrap'); return w ? w.getAttribute('style') : ''; }")
    check("O-W Quadrat rechts: Ausgangszustand X 40, Y 12, Umbruch squareRight", (x0, y0, wrap0) == ("40", "12", "squareRight") and "margin-left:52px" in style0, [x0, y0, wrap0, style0])
    qdocx = save_download(pg, "Control+s")
    z = zipfile.ZipFile(qdocx)
    qx = z.read("word/document.xml").decode()
    # usable = 794-96-96 = 602; 602 - 320 + 40 = 322 px → 3067050 EMU; Y 12 px → 114300 EMU
    off_ok = "<wp:wrapSquare wrapText=\"left\"/>" in qx and "<wp:posOffset>3067050</wp:posOffset>" in qx and "<wp:posOffset>114300</wp:posOffset>" in qx
    check("O-W Export: Quadrat rechts schreibt X-Versatz als Satzspiegel − Breite + dx (322 px → 3067050 EMU)", off_ok, [('wrapText="left"' in qx), qx[qx.find("positionH"):qx.find("positionH") + 90] if "positionH" in qx else ""])
    new_view(pg, "writer")
    pg.set_input_files("#file-input", qdocx)
    pg.wait_for_timeout(1400)
    pg.click("#w-page .w-imgwrap")
    pg.wait_for_timeout(400)
    ct = pg.locator(".rtab.ctx", has_text="Bild")
    if ct.count():
        ct.click()
        pg.wait_for_timeout(400)
    x1 = pg.input_value("#w-img-x") if pg.locator("#w-img-x").count() else "?"
    y1 = pg.input_value("#w-img-y") if pg.locator("#w-img-y").count() else "?"
    wrap1 = pg.input_value("#w-img-wrap") if pg.locator("#w-img-wrap").count() else "?"
    style1 = pg.evaluate("() => { const w = document.querySelector('#w-page .w-imgwrap'); return w ? w.getAttribute('style') : ''; }")
    check("O-W Reimport: Quadrat rechts behält X 40, Y 12 und Umbruch squareRight", (x1, y1, wrap1) == ("40", "12", "squareRight") and "margin-left:52px" in style1, [x1, y1, wrap1, style1])
    shot(pg, "o-writer-quadrat-rechts.png")
    print("errors 3:", errs[:3])
    summary("O 3 Writer-Quadrat-rechts")
    RESULTS.clear()

    # =====================================================================
    # 4) Calc: Datenbalken mit Mindest-/Höchstwert
    # =====================================================================
    new_view(pg, "calc")
    for r, v in [(4, "10"), (5, "50"), (6, "100")]:
        put(pg, r, 4, v)
    cell(pg, 4, 4).click()
    pg.wait_for_timeout(100)
    cell(pg, 6, 4).click(modifiers=["Shift"])
    pg.wait_for_timeout(150)
    act(pg, "calc:cf", 400)
    pg.select_option("#cf-kind", "dataBar")
    pg.wait_for_timeout(250)
    pg.fill("#cf-bar", "#5b9bd5")
    dfields = pg.evaluate("""() => ({
      minMode: (document.getElementById('cf-bar-min-mode')||{}).value, maxMode: (document.getElementById('cf-bar-max-mode')||{}).value,
      minOpts: [...((document.getElementById('cf-bar-min-mode')||{querySelectorAll:()=>[]}).querySelectorAll('option')||[])].map(o => ({v:o.value, t:o.textContent.trim()})),
      maxOpts: [...((document.getElementById('cf-bar-max-mode')||{querySelectorAll:()=>[]}).querySelectorAll('option')||[])].map(o => o.value),
      minVal: (document.getElementById('cf-bar-min')||{}).value, maxVal: (document.getElementById('cf-bar-max')||{}).value,
      vis: !!(document.getElementById('cf-bar-min') && document.getElementById('cf-bar-min').getBoundingClientRect().width > 4)
    })""")
    check("O-C Datenbalken: Dialog zeigt Minimum/Maximum (Automatisch/Wert) und Zahlenfelder", dfields["minMode"] == "auto" and dfields["maxMode"] == "auto" and [o["v"] for o in dfields["minOpts"]] == ["auto", "value"] and dfields["maxOpts"] == ["auto", "value"] and dfields["vis"] and "Automatisch" in dfields["minOpts"][0]["t"], dfields)
    pg.select_option("#cf-bar-min-mode", "value")
    pg.wait_for_timeout(150)
    pg.fill("#cf-bar-min", "30")
    pg.select_option("#cf-bar-max-mode", "value")
    pg.wait_for_timeout(150)
    pg.fill("#cf-bar-max", "130")
    pg.wait_for_timeout(150)
    shot(pg, "o-calc-datenbalken-dialog.png")
    pg.click('[data-action="calc:cf:add"]')
    pg.wait_for_timeout(450)
    desc = pg.evaluate("() => { const e = document.querySelector('.cf-item .cf-desc'); return e ? e.textContent.trim() : ''; }")
    check("O-C Datenbalken: Regel mit Mindestwert 30 und Höchstwert 130 angelegt und beschrieben", "Datenbalken" in desc and "Mindestwert 30" in desc and "Höchstwert 130" in desc, [desc, toast(pg)])
    # Bearbeiten öffnet Werte wieder
    pg.click('[data-action="calc:cf:edit:0"]')
    pg.wait_for_timeout(350)
    edit_vals = pg.evaluate("""() => ({mm: (document.getElementById('cf-bar-min-mode')||{}).value, mn: (document.getElementById('cf-bar-min')||{}).value, xm: (document.getElementById('cf-bar-max-mode')||{}).value, mx: (document.getElementById('cf-bar-max')||{}).value})""")
    check("O-C Datenbalken: Bearbeiten zeigt Mindest-/Höchstwert (Wert, 30, Wert, 130)", edit_vals == {"mm": "value", "mn": "30", "xm": "value", "mx": "130"}, edit_vals)
    pg.click('[data-action="calc:cf:cancel-edit"]')
    pg.wait_for_timeout(300)
    pg.click('[data-action="calc:cf:close"]')
    pg.wait_for_timeout(350)
    bars = bars_info(pg)
    ratios = [round(x["ratio"], 2) if x else None for x in bars]
    bars_ok = all(x is not None for x in bars) and abs(bars[0]["ratio"] - 0.04) < 0.035 and abs(bars[1]["ratio"] - 0.20) < 0.05 and abs(bars[2]["ratio"] - 0.70) < 0.05
    check("O-C Datenbalken: Balkenlänge nach festem Bereich 30–130 (10 → ~4 %, 50 → 20 %, 100 → 70 %)", bars_ok, [ratios, [x["style"] if x else "" for x in bars]])
    shot(pg, "o-calc-datenbalken.png")
    xlsx = save_download(pg, "Control+s")
    z = zipfile.ZipFile(xlsx)
    sx = z.read("xl/worksheets/sheet1.xml").decode()
    exp_ok = 'type="dataBar"' in sx and '<cfvo type="num" val="30"/><cfvo type="num" val="130"/>' in sx
    check("O-C Export: .xlsx schreibt die Datenbalken-Grenzen als cfvo type=num (30/130)", exp_ok, sx[sx.find("dataBar") - 40:sx.find("dataBar") + 190] if "dataBar" in sx else "kein dataBar")
    # Reimport
    new_view(pg, "calc")
    pg.set_input_files("#file-input", xlsx)
    pg.wait_for_timeout(1400)
    cell(pg, 4, 4).click()
    pg.wait_for_timeout(120)
    cell(pg, 6, 4).click(modifiers=["Shift"])
    pg.wait_for_timeout(150)
    bars2 = bars_info(pg)
    ratios2 = [round(x["ratio"], 2) if x else None for x in bars2]
    bars2_ok = all(x is not None for x in bars2) and abs(bars2[0]["ratio"] - 0.04) < 0.035 and abs(bars2[1]["ratio"] - 0.20) < 0.05 and abs(bars2[2]["ratio"] - 0.70) < 0.05
    act(pg, "calc:cf", 400)
    desc2 = pg.evaluate("() => { const e = document.querySelector('.cf-item .cf-desc'); return e ? e.textContent.trim() : ''; }")
    check("O-C Reimport: Grenzen 30/130 aus .xlsx übernommen (Balken und Beschreibung)", bars2_ok and "Mindestwert 30" in desc2 and "Höchstwert 130" in desc2, [ratios2, desc2])
    if pg.locator("#cf-dialog").count():
        pg.click('[data-action="calc:cf:close"]')
        pg.wait_for_timeout(300)
    print("errors 4:", errs[:3])
    summary("O 4 Calc-Datenbalken")
    RESULTS.clear()

    # =====================================================================
    # 5) Calc: Autofilter „Alle abwählen“ / „Alle auswählen“
    # =====================================================================
    new_view(pg, "calc")
    for r, c, t in [(1, 1, "Name"), (1, 2, "Wert"), (2, 1, "Apfel"), (2, 2, "10"), (3, 1, "Birne"), (3, 2, "20"), (4, 1, "Kirsche"), (4, 2, "30")]:
        put(pg, r, c, t)
    act(pg, "calc:autofilter", 420)
    fbtn = pg.locator('[data-action^="calc:filter:open"]').first
    fbtn.click()
    pg.wait_for_timeout(350)
    fbtns = pg.eval_on_selector_all("#calc-filter-panel .flt-actions button", "els => els.map(e => ({a:e.dataset.action, t:e.textContent.trim()}))")
    has_all = any(b["a"] == "calc:filter:all" and "Alle auswählen" in b["t"] for b in fbtns)
    has_none = any(b["a"] == "calc:filter:none" and "Alle abwählen" in b["t"] for b in fbtns)
    check("O-C Autofilter: Knöpfe „Alle auswählen“ und „Alle abwählen“ im Panel", has_all and has_none, fbtns)
    vals = "#calc-filter-panel .flt-val"
    n_vals = pg.locator(vals).count()
    pg.click('[data-action="calc:filter:none"]')
    pg.wait_for_timeout(300)
    n_checked_none = pg.eval_on_selector_all(vals, "els => els.filter(e => e.checked).length")
    pg.click('[data-action="calc:filter:all"]')
    pg.wait_for_timeout(300)
    n_checked_all = pg.eval_on_selector_all(vals, "els => els.filter(e => e.checked).length")
    check("O-C Autofilter: „Alle abwählen“ entfernt alle Häkchen, „Alle auswählen“ setzt alle wieder", n_vals == 3 and n_checked_none == 0 and n_checked_all == n_vals, [n_vals, n_checked_none, n_checked_all])
    shot(pg, "o-calc-autofilter.png")
    # Nur „Birne“ abwählen und anwenden
    pg.locator(f'{vals}[value="Birne"]').uncheck()
    pg.wait_for_timeout(150)
    pg.click('[data-action="calc:filter:ok"]')
    pg.wait_for_timeout(420)
    hidden_ok = pg.locator('[data-action="calc:cell:3:1"]').count() == 0 and pg.locator('[data-action="calc:cell:2:1"]').count() == 1 and pg.locator('[data-action="calc:cell:4:1"]').count() == 1
    check("O-C Autofilter: OK blendet nur die abgewählte Zeile (Birne) aus", hidden_ok, [pg.locator('[data-action="calc:cell:3:1"]').count(), toast(pg)])
    # Panel erneut öffnen, alle abwählen, alle auswählen, OK → alle Zeilen wieder da
    pg.locator('[data-action^="calc:filter:open"]').first.click()
    pg.wait_for_timeout(350)
    pg.click('[data-action="calc:filter:none"]')
    pg.wait_for_timeout(200)
    pg.click('[data-action="calc:filter:all"]')
    pg.wait_for_timeout(200)
    pg.click('[data-action="calc:filter:ok"]')
    pg.wait_for_timeout(420)
    all_vis = all(pg.locator(f'[data-action="calc:cell:{r}:1"]').count() == 1 for r in (2, 3, 4))
    check("O-C Autofilter: Alle abwählen + Alle auswählen + OK zeigt wieder alle 3 Zeilen", all_vis and "alle 3 Zeilen" in toast(pg), [all_vis, toast(pg)])
    act(pg, "calc:filter:clear", 350)
    print("errors 5:", errs[:3])
    summary("O 5 Calc-Autofilter")
    RESULTS.clear()

    # =====================================================================
    # 6) Calc: „Daten → Text in Spalten“ mit Vorschau
    # =====================================================================
    new_view(pg, "calc")
    for r, t in [(1, "Vorname;Nachname;Ort"), (2, "Anna;Muster;Bern"), (3, "Beat;Beispiel;Zürich"), (4, "NurEins")]:
        put(pg, r, 1, t)
    cell(pg, 1, 1).click()
    pg.wait_for_timeout(100)
    cell(pg, 3, 1).click(modifiers=["Shift"])
    pg.wait_for_timeout(150)
    pg.click('[data-action="calc:tab:data"]')
    pg.wait_for_timeout(300)
    tc_btn = pg.locator('[data-action="calc:textcols"]')
    visible = tc_btn.count() == 1 and tc_btn.first.is_visible()
    tc_btn.first.click()
    pg.wait_for_timeout(400)
    dlg = pg.locator("#tc-dialog")
    popts = pg.eval_on_selector_all("#tc-delim option", "els => els.map(e => e.value)")
    check("O-C Text in Spalten: Knopf im Register „Daten“ öffnet Dialog mit Trennzeichen-Auswahl", visible and dlg.count() == 1 and popts == ["semicolon", "comma", "space", "tab", "custom"], [visible, dlg.count(), popts, toast(pg)])
    prev = pg.evaluate("""() => { const p = document.getElementById('tc-preview'); if (!p) return null; return {title: (p.querySelector('.tc-prev-title')||{}).textContent||'', rows: [...p.querySelectorAll('tbody tr')].map(tr => [...tr.children].map(td => td.textContent.trim())), head: [...p.querySelectorAll('thead th')].map(th => th.textContent.trim())}; }""")
    prev_ok = (
        prev is not None and "3 Zeile(n)" in prev["title"] and "3 Spalte(n)" in prev["title"] and "ab Spalte A" in prev["title"]
        and len(prev["rows"]) == 3 and prev["rows"][1][1:] == ["Anna", "Muster", "Bern"] and prev["rows"][2][1:] == ["Beat", "Beispiel", "Zürich"]
        and prev["head"][:4] == ["Zeile", "Spalte A", "Spalte B", "Spalte C"]
    )
    check("O-C Text in Spalten: Vorschau zeigt Semikolon-Aufteilung (3 Zeilen → 3 Spalten A/B/C)", prev_ok, prev)
    shot(pg, "o-calc-textspalten.png")
    # Komma → keine Aufteilung
    pg.select_option("#tc-delim", "comma")
    pg.wait_for_timeout(350)
    pt_c = pg.evaluate("() => { const p = document.getElementById('tc-preview'); return p ? p.innerText : ''; }")
    check("O-C Text in Spalten: Trennzeichen Komma zeigt Vorschau ohne Aufteilung (1 Spalte, Text mit Semikolon)", "1 Spalte(n)" in pt_c and "Anna;Muster;Bern" in pt_c, pt_c[:160])
    # Eigenes Zeichen: disabled bis custom, dann ';' → Vorschau 3 Spalten
    c_dis0 = pg.is_disabled("#tc-custom")
    pg.select_option("#tc-delim", "custom")
    pg.wait_for_timeout(350)
    c_dis1 = pg.is_disabled("#tc-custom")
    pg.fill("#tc-custom", "#")
    pg.keyboard.press("Tab")
    pg.wait_for_timeout(350)
    pt_h = pg.evaluate("() => { const p = document.getElementById('tc-preview'); return p ? p.innerText : ''; }")
    pg.fill("#tc-custom", ";")
    pg.keyboard.press("Tab")
    pg.wait_for_timeout(350)
    pt_s = pg.evaluate("() => { const p = document.getElementById('tc-preview'); return p ? p.innerText : ''; }")
    custom_ok = c_dis0 and not c_dis1 and "1 Spalte(n)" in pt_h and "3 Spalte(n)" in pt_s and "Anna" in pt_s and "Bern" in pt_s
    check("O-C Text in Spalten: Eigenes Zeichen (Feld erst bei „Eigenes Zeichen“ aktiv) ändert die Vorschau live", custom_ok, [c_dis0, c_dis1, pt_h[:120], pt_s[:160]])
    # Auf Semikolon zurück und aufteilen
    pg.select_option("#tc-delim", "semicolon")
    pg.wait_for_timeout(350)
    pg.click('[data-action="calc:tc:ok"]')
    pg.wait_for_timeout(500)
    grid = [[ctext(pg, r, c) for c in (1, 2, 3)] for r in (1, 2, 3, 4)]
    t_ok = (
        grid[0] == ["Vorname", "Nachname", "Ort"] and grid[1] == ["Anna", "Muster", "Bern"] and grid[2] == ["Beat", "Beispiel", "Zürich"] and grid[3] == ["NurEins", "", ""]
        and pg.locator("#tc-dialog").count() == 0 and "Spalte A aufgeteilt" in toast(pg) and "3 Spalten" in toast(pg)
    )
    check("O-C Text in Spalten: Aufteilen schreibt A/B/C, Einzelwert bleibt, Dialog zu, Hinweis erscheint", t_ok, [grid, pg.locator("#tc-dialog").count(), toast(pg)])
    shot(pg, "o-calc-textspalten-ergebnis.png")
    # Rückgängig (ein Schritt)
    pg.keyboard.press("Control+z")
    pg.wait_for_timeout(420)
    undo_row = [ctext(pg, r, c) for r in (1, 2, 3) for c in (1, 2, 3)]
    u_ok = undo_row[0] == "Vorname;Nachname;Ort" and undo_row[2] == "Anna;Muster;Bern" and ctext(pg, 1, 2) == "" and ctext(pg, 2, 2) == ""
    check("O-C Text in Spalten: Strg+Z stellt die Ursprungsspalte in einem Schritt wieder her", u_ok, undo_row[:6])
    # Einzelzelle + keine Trennzeichen → Hinweis, Dialog bleibt offen; Esc schließt
    cell(pg, 2, 1).click()
    pg.wait_for_timeout(120)
    pg.click('[data-action="calc:textcols"]')
    pg.wait_for_timeout(380)
    pg.select_option("#tc-delim", "comma")
    pg.wait_for_timeout(300)
    caption = pg.inner_text("#tc-dialog .cf-sub")
    pg.click('[data-action="calc:tc:ok"]')
    pg.wait_for_timeout(350)
    t_none = toast(pg)
    still_open = pg.locator("#tc-dialog").count() == 1
    pg.keyboard.press("Escape")
    pg.wait_for_timeout(350)
    closed_esc = pg.locator("#tc-dialog").count() == 0
    check("O-C Text in Spalten: Einzelzelle nimmt die belegte Spalte (Zeilen 2–4); ohne Trennzeichen Hinweis, Esc schließt", "Zeilen 2–4" in caption and "Keine Trennzeichen" in t_none and still_open and closed_esc, [caption, t_none, still_open, closed_esc])
    print("errors 6:", errs[:6])
    check("O: keine JS-Fehler auf der Seite", len(errs) == 0, errs[:4])
    summary("O 6 Calc-Text-in-Spalten")
    RESULTS.clear()
    b.close()
