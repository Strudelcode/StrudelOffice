import sys, os, re, json, zipfile, zlib, struct
sys.path.insert(0, ".tmp")
from k_common import *

SHOTS = "shots"
PROBE = ".tmp/k-probe"
os.makedirs(PROBE, exist_ok=True)
os.makedirs(SHOTS, exist_ok=True)
IMG = os.path.join(PROBE, "n-bild.png")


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


def shot(pg, name, full=False):
    pg.screenshot(path=os.path.join(SHOTS, name), full_page=full)


def act(pg, a, wait=220):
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


def cstyle(pg, r, c):
    return pg.evaluate("""([r, c]) => { const e = document.querySelector(`[data-action="calc:cell:${r}:${c}"]`); if (!e) return null; const cs = getComputedStyle(e); return {bold: cs.fontWeight, bg: cs.backgroundColor, html: e.innerHTML.slice(0, 200)}; }""", [r, c])


def tabs(pg):
    return pg.eval_on_selector_all(".sheet-tab", "els => els.map(e => e.textContent.trim())")


def active_tab(pg):
    return pg.evaluate("() => { const e = document.querySelector('.sheet-tab.active'); return e ? e.textContent.trim() : null; }")


def find_info(pg):
    return pg.inner_text("#calc-find-info") if pg.query_selector("#calc-find-info") else ""


def set_field(pg, sel, val, wait=300):
    pg.fill(sel, str(val))
    pg.keyboard.press("Tab")
    pg.wait_for_timeout(wait)


def wrapper_info(pg):
    return pg.evaluate("""() => {
      const w = document.querySelector('#w-page .w-imgwrap');
      if (!w) return null;
      const clip = w.querySelector('.w-imgclip');
      const img = w.querySelector('img.w-img');
      const r = w.getBoundingClientRect();
      const cr = clip ? clip.getBoundingClientRect() : r;
      const cs = getComputedStyle(w);
      return {
        cls: w.className, w: r.width, h: r.height, cw: cr.width, ch: cr.height,
        crop: img ? (img.getAttribute('data-crop') || '') : '',
        pos: img ? (img.getAttribute('data-pos') || '') : '',
        wrap: img ? (img.getAttribute('data-wrap') || '') : '',
        style: w.getAttribute('style') || '',
        float: cs.float, position: cs.position, z: cs.zIndex,
        imgW: img ? img.getBoundingClientRect().width : 0,
        imgH: img ? img.getBoundingClientRect().height : 0,
        ml: img ? getComputedStyle(img).marginLeft : '', mt: img ? getComputedStyle(img).marginTop : '',
        handles: document.querySelectorAll('#w-page .w-crop-h').length,
      };
    }""")


def parse_crop(s):
    try:
        return [float(x) for x in s.split(",")]
    except Exception:
        return [0.0, 0.0, 0.0, 0.0]


with sync_playwright() as pw:
    b, ctx, pg, errs = launch(pw, 1280, 800)

    # =====================================================================
    # 1) Schnellzugriffleiste in allen drei Programmen
    # =====================================================================
    q_expect = {
        "writer": (["writer:save", "writer:undo", "writer:redo", "file:print"], ".docx"),
        "calc": (["calc:save", "calc:undo", "calc:redo", "file:print"], ".xlsx"),
        "slides": (["slides:save", "slides:undo", "slides:redo", "file:print"], ".pptx"),
    }
    for view, (acts, ext) in q_expect.items():
        home(pg)
        open_view(pg, view)
        pg.wait_for_timeout(250)
        q = pg.evaluate("""() => { const box = document.querySelector('.titlebar .tb-quick'); if (!box) return null; return [...box.querySelectorAll('button')].map(b => ({a: b.dataset.action, title: b.title, svg: !!b.querySelector('svg'), vis: b.getBoundingClientRect().width > 4})); }""")
        check(f"N-{view}: Schnellzugriff in der Titelleiste (4 Knöpfe, Symbole, Tooltips)", q is not None and [x["a"] for x in q] == acts and all(x["svg"] and x["vis"] and x["title"] for x in q), q)
        words = {"Speichern": 0, "Rückgängig": 1, "Wiederholen": 2, "Drucken": 3}
        check(f"N-{view}: Tooltips Speichern/Rückgängig/Wiederholen/Drucken", q is not None and all(w in q[i]["title"] for w, i in words.items()), [x["title"] for x in q] if q else None)
        # Drucken öffnet die Vorschau, Esc schließt sie
        pg.click('.tb-quick [data-action="file:print"]')
        try:
            pg.wait_for_selector("#print-root .print-preview", timeout=6000)
            opened = True
        except Exception:
            opened = False
        if opened:
            pg.keyboard.press("Escape")
            pg.wait_for_timeout(350)
        check(f"N-{view}: Schnellzugriff Drucken öffnet Vorschau, Esc schließt", opened and pg.query_selector("#print-root .print-preview") is None, toast(pg))
        # Speichern über Schnellzugriff
        dest = os.path.join(PROBE, f"n-quick-{view}{ext}")
        with pg.expect_download(timeout=20000) as dl:
            pg.click(f'.tb-quick [data-action="{view}:save"]')
        d = dl.value
        d.save_as(dest)
        pg.wait_for_timeout(350)
        check(f"N-{view}: Schnellzugriff Speichern lädt {ext} herunter", d.suggested_filename.endswith(ext) and os.path.exists(dest) and os.path.getsize(dest) > 500, [d.suggested_filename, os.path.getsize(dest) if os.path.exists(dest) else 0])
        # Rückgängig/Wiederholen über Schnellzugriff
        if view == "writer":
            act(pg, "writer:tab:draw", 250)
            n0 = pg.locator("#w-page .w-shape").count()
            act(pg, "writer:shape:rect", 350)
            n1 = pg.locator("#w-page .w-shape").count()
            pg.click('.tb-quick [data-action="writer:undo"]'); pg.wait_for_timeout(350)
            n2 = pg.locator("#w-page .w-shape").count()
            pg.click('.tb-quick [data-action="writer:redo"]'); pg.wait_for_timeout(350)
            n3 = pg.locator("#w-page .w-shape").count()
            check("N-writer: Schnellzugriff Rückgängig/Wiederholen wirkt (Form)", (n1, n2, n3) == (n0 + 1, n0, n0 + 1), [n0, n1, n2, n3])
            shot(pg, "n-schnellzugriff-writer.png")
        elif view == "calc":
            cell(pg, 2, 2).click(); pg.wait_for_timeout(120)
            act(pg, "calc:bold", 250)
            b0 = cstyle(pg, 2, 2)["bold"]
            pg.click('.tb-quick [data-action="calc:undo"]'); pg.wait_for_timeout(350)
            b1 = cstyle(pg, 2, 2)["bold"]
            pg.click('.tb-quick [data-action="calc:redo"]'); pg.wait_for_timeout(350)
            b2 = cstyle(pg, 2, 2)["bold"]
            check("N-calc: Schnellzugriff Rückgängig/Wiederholen wirkt (Fett)", b0 == "700" and b1 != "700" and b2 == "700", [b0, b1, b2])
        else:
            n0 = pg.locator("#sl-canvas .sl-obj").count()
            act(pg, "slides:shape:rect", 350)
            n1 = pg.locator("#sl-canvas .sl-obj").count()
            pg.click('.tb-quick [data-action="slides:undo"]'); pg.wait_for_timeout(350)
            n2 = pg.locator("#sl-canvas .sl-obj").count()
            pg.click('.tb-quick [data-action="slides:redo"]'); pg.wait_for_timeout(350)
            n3 = pg.locator("#sl-canvas .sl-obj").count()
            check("N-slides: Schnellzugriff Rückgängig/Wiederholen wirkt (Form)", (n1, n2, n3) == (n0 + 1, n0, n0 + 1), [n0, n1, n2, n3])
    print("errors 1:", errs[:3])
    summary("N 1 Schnellzugriff")
    RESULTS.clear()

    # =====================================================================
    # 2) Calc: Suchen und Ersetzen über alle Blätter
    # =====================================================================
    new_view(pg, "calc")
    check("N-C Suche: Knopf im Menüband sichtbar", pg.locator("#calc-find-btn").first.is_visible())
    pg.click("#calc-find-btn"); pg.wait_for_timeout(350)
    f_open = pg.locator("#calc-find").is_visible()
    f_focus = pg.evaluate("() => document.activeElement && document.activeElement.id")
    check("N-C Suche: Knopf öffnet Leiste, Schreibzeiger im Suchfeld", f_open and f_focus == "calc-find-input", [f_open, f_focus])
    pg.keyboard.press("Escape"); pg.wait_for_timeout(300)
    check("N-C Suche: Esc schließt die Leiste", pg.locator("#calc-find").count() == 0)
    # Daten auf zwei Blättern anlegen
    for r, c, t in [(1, 1, "Apfel"), (2, 1, "Birne"), (3, 1, "Apfelmus"), (1, 2, '=A1&"Apfel"')]:
        put(pg, r, c, t)
    pg.click(".sheet-add"); pg.wait_for_timeout(300)
    pg.fill("#modal-input", "Suche2"); pg.click('[data-action="modal:confirm"]'); pg.wait_for_timeout(450)
    for r, c, t in [(1, 1, "Apfel"), (2, 1, "Birne"), (3, 1, "Apfelkuchen")]:
        put(pg, r, c, t)
    pg.locator(".sheet-tab", has_text="Tabelle1").click(); pg.wait_for_timeout(350)
    # Strg+H öffnet und fokussiert
    pg.keyboard.press("Control+h"); pg.wait_for_timeout(350)
    f_focus = pg.evaluate("() => document.activeElement && document.activeElement.id")
    check("N-C Suche: Strg+H öffnet Leiste mit Schreibzeiger im Suchfeld", pg.locator("#calc-find").is_visible() and f_focus == "calc-find-input", [pg.locator("#calc-find").count(), f_focus])
    pg.fill("#calc-find-input", "Apfel"); pg.wait_for_timeout(350)
    info = find_info(pg)
    hits1 = pg.locator(".calc-cell.find-hit").count()
    hit_style = pg.evaluate("() => { const e = document.querySelector('.calc-cell.find-hit'); if (!e) return null; const cs = getComputedStyle(e); return {shadow: cs.boxShadow, bg: cs.backgroundImage}; }")
    check("N-C Suche: 5 Treffer auf 2 Blättern gezählt, Treffer auf dem aktiven Blatt markiert", "5 Treffer" in info and hits1 == 3 and hit_style and "rgb(240, 165, 0)" in hit_style["shadow"], [info, hits1, hit_style])
    shot(pg, "n-calc-suche.png")
    pg.keyboard.press("Enter"); pg.wait_for_timeout(300)
    n1 = pg.input_value("#calc-namebox"); cur1 = pg.locator(".calc-cell.find-cur").count()
    pg.keyboard.press("Enter"); pg.wait_for_timeout(300)
    n2 = pg.input_value("#calc-namebox")
    pg.keyboard.press("Enter"); pg.wait_for_timeout(300)
    n3 = pg.input_value("#calc-namebox"); sheet3 = active_tab(pg)
    pg.keyboard.press("Enter"); pg.wait_for_timeout(450)
    sheet4 = active_tab(pg); n4 = pg.input_value("#calc-namebox")
    info4 = find_info(pg)
    check("N-C Suche: Enter springt nacheinander durch die Treffer, auch aufs andere Blatt", (n1, n2, n3) == ("A1", "B1", "A3") and sheet3 == "Tabelle1" and sheet4 == "Suche2" and n4 == "A1" and cur1 == 1 and "Treffer 4 von 5" in info4 and "Suche2" in info4, [n1, n2, n3, sheet3, sheet4, n4, cur1, info4])
    pg.locator(".sheet-tab", has_text="Tabelle1").click(); pg.wait_for_timeout(350)
    # Groß/Klein
    pg.fill("#calc-find-input", "apfel"); pg.wait_for_timeout(300)
    i_lo = find_info(pg)
    pg.check("#calc-find-case"); pg.wait_for_timeout(350)
    i_case = find_info(pg)
    pg.uncheck("#calc-find-case"); pg.wait_for_timeout(350)
    i_back = find_info(pg)
    check("N-C Suche: Schalter Groß/Klein wirkt (apfel: 5 Treffer, mit Groß/Klein: keine)", "5 Treffer" in i_lo and "Keine Treffer" in i_case and "5 Treffer" in i_back, [i_lo, i_case, i_back])
    # Ersetzen einzeln
    pg.fill("#calc-find-input", "Apfel"); pg.wait_for_timeout(300)
    pg.keyboard.press("Enter"); pg.wait_for_timeout(300)  # erster Treffer: Tabelle1 A1
    pg.fill("#calc-replace-input", "Kirsche"); pg.wait_for_timeout(150)
    pg.click('[data-action="calc:replace-one"]'); pg.wait_for_timeout(400)
    r_a1 = ctext(pg, 1, 1); r_info = find_info(pg)
    check("N-C Ersetzen: einzelner Treffer ersetzt, Hinweis 4 verbleibende Treffer", r_a1 == "Kirsche" and "von 4" in r_info, [r_a1, r_info, toast(pg)])
    # Alle ersetzen (über beide Blätter)
    pg.click('[data-action="calc:replace-all"]'); pg.wait_for_timeout(500)
    t_all = toast(pg); i_all = find_info(pg)
    cell(pg, 1, 2).click(); pg.wait_for_timeout(200)
    f_b2 = pg.input_value("#calc-formula")
    pg.locator(".sheet-tab", has_text="Suche2").click(); pg.wait_for_timeout(350)
    s_a1 = ctext(pg, 1, 1); s_a3 = ctext(pg, 3, 1)
    # zurück zum Suchergebnis: Leiste ist nach Blattwechsel noch offen
    check("N-C Alle ersetzen: 4 Ersetzungen auf 2 Blättern (Text und Formel), Info aktualisiert", "4 Ersetzungen" in i_all and "2 Blatt" in i_all and '=A1&"Kirsche"' in f_b2 and s_a1 == "Kirsche" and s_a3 == "Kirschekuchen", [t_all, i_all, f_b2, s_a1, s_a3])
    # Strg+Z: je Blatt ein Schritt für „Alle ersetzen“, dazu der vorherige Einzel-Ersetzen-Schritt
    pg.locator(".sheet-tab", has_text="Tabelle1").click(); pg.wait_for_timeout(300)
    pg.keyboard.press("Control+z"); pg.wait_for_timeout(350)
    pg.keyboard.press("Control+z"); pg.wait_for_timeout(350)
    pg.keyboard.press("Control+z"); pg.wait_for_timeout(350)
    u_a1 = ctext(pg, 1, 1)
    cell(pg, 1, 2).click(); pg.wait_for_timeout(200)
    u_b2 = pg.input_value("#calc-formula")
    pg.locator(".sheet-tab", has_text="Suche2").click(); pg.wait_for_timeout(350)
    u_s1 = ctext(pg, 1, 1)
    check("N-C Alle ersetzen: Strg+Z stellt Ursprungstext auf beiden Blättern wieder her", u_a1 == "Apfel" and '=A1&"Apfel"' in u_b2 and u_s1 == "Apfel", [u_a1, u_b2, u_s1])
    # Strg+F und Esc mit Markierungen
    pg.locator(".sheet-tab", has_text="Tabelle1").click(); pg.wait_for_timeout(300)
    pg.keyboard.press("Escape"); pg.wait_for_timeout(250)
    closed = pg.locator("#calc-find").count() == 0
    marks = pg.locator(".calc-cell.find-hit").count()
    check("N-C Suche: Esc schließt Leiste und entfernt die Treffer-Umrandung", closed and marks == 0, [closed, marks])
    pg.keyboard.press("Control+f"); pg.wait_for_timeout(350)
    f2 = pg.locator("#calc-find").is_visible() and pg.evaluate("() => document.activeElement && document.activeElement.id") == "calc-find-input"
    pg.keyboard.press("Escape"); pg.wait_for_timeout(250)
    check("N-C Suche: Strg+F öffnet die Leiste ebenfalls", f2 and pg.locator("#calc-find").count() == 0)
    print("errors 2:", errs[:3])
    summary("N 2 Calc-Suche")
    RESULTS.clear()

    # =====================================================================
    # 3) Calc: Blatt-Navigation und Kontextmenü der Blattregister
    # =====================================================================
    new_view(pg, "calc")
    pg.click(".sheet-add"); pg.wait_for_timeout(300)
    pg.fill("#modal-input", "Zweitblatt"); pg.click('[data-action="modal:confirm"]'); pg.wait_for_timeout(450)
    pg.click(".sheet-add"); pg.wait_for_timeout(300)
    pg.fill("#modal-input", "Drittblatt"); pg.click('[data-action="modal:confirm"]'); pg.wait_for_timeout(450)
    check("N-C Blätter: drei Blätter angelegt", tabs(pg) == ["Tabelle1", "Zweitblatt", "Drittblatt"] and active_tab(pg) == "Drittblatt", [tabs(pg), active_tab(pg)])
    navs = pg.eval_on_selector_all(".sheet-nav", "els => els.map(e => ({a: e.dataset.action, t: e.title, txt: e.textContent}))")
    check("N-C Blätter: 4 Navigationsknöpfe mit Tooltip", [n["a"] for n in navs] == ["calc:sheet:first", "calc:sheet:prev", "calc:sheet:next", "calc:sheet:last"] and all(n["t"] for n in navs), navs)
    act(pg, "calc:sheet:first", 350); s1 = active_tab(pg)
    act(pg, "calc:sheet:last", 350); s2 = active_tab(pg)
    act(pg, "calc:sheet:prev", 350); s3 = active_tab(pg)
    act(pg, "calc:sheet:prev", 350); s4 = active_tab(pg)
    act(pg, "calc:sheet:next", 350); s5 = active_tab(pg)
    check("N-C Blätter: Knöpfe springen erstes/letztes/voriges/nächstes Blatt", (s1, s2, s3, s4, s5) == ("Tabelle1", "Drittblatt", "Zweitblatt", "Tabelle1", "Zweitblatt"), [s1, s2, s3, s4, s5])
    shot(pg, "n-calc-blattnav.png")
    # Kontextmenü
    pg.locator(".sheet-tab", has_text="Zweitblatt").click(button="right"); pg.wait_for_timeout(350)
    menu_vis = pg.locator("#ctx-menu:not([hidden])").count() > 0
    mitems = pg.eval_on_selector_all("#ctx-menu [data-action]", "els => els.map(e => ({t: e.textContent.trim(), a: e.dataset.action}))")
    mtxt = [m["t"] for m in mitems]
    check("N-C Blätter: Rechtsklick öffnet Kontextmenü mit Umbenennen/Duplizieren/Löschen/Ausblenden", menu_vis and all(any(k in t for t in mtxt) for k in ["umbenennen", "duplizieren", "löschen", "ausblenden"]) and any(m["a"] == "calc:sheet:dup" for m in mitems), mitems)
    shot(pg, "n-calc-blattmenu.png")
    # Duplizieren
    pg.click('#ctx-menu [data-action="calc:sheet:dup"]'); pg.wait_for_timeout(400)
    check("N-C Blätter: Blatt duplizieren legt Kopie dahinter an und aktiviert sie", tabs(pg) == ["Tabelle1", "Zweitblatt", "Zweitblatt (2)", "Drittblatt"] and active_tab(pg) == "Zweitblatt (2)", [tabs(pg), active_tab(pg)])
    # Umbenennen über Kontextmenü
    pg.locator(".sheet-tab", has_text="Zweitblatt (2)").click(button="right"); pg.wait_for_timeout(300)
    pg.click('#ctx-menu [data-action="calc:sheet:rename"]'); pg.wait_for_timeout(300)
    modal_input(pg, "Kopie 2")
    check("N-C Blätter: Umbenennen über Kontextmenü", "Kopie 2" in tabs(pg) and active_tab(pg) == "Kopie 2", [tabs(pg), active_tab(pg)])
    # Ausblenden
    pg.locator(".sheet-tab", has_text="Drittblatt").click(button="right"); pg.wait_for_timeout(300)
    pg.click('#ctx-menu [data-action="calc:sheet:hide"]'); pg.wait_for_timeout(450)
    shown = tabs(pg)
    hidden_btn = pg.locator(".sheet-hidden").inner_text().strip() if pg.locator(".sheet-hidden").count() else ""
    check("N-C Blätter: Ausblenden entfernt Register, Knopf „… 1“ erscheint, nächstes sichtbares Blatt aktiv", "Drittblatt" not in shown and shown == ["Tabelle1", "Zweitblatt", "Kopie 2"] and hidden_btn == "… 1" and active_tab(pg) == "Tabelle1" and "ausgeblendet" in toast(pg), [shown, hidden_btn, active_tab(pg), toast(pg)])
    shot(pg, "n-calc-blatt-ausgeblendet.png")
    # Kontextmenü bietet Einblenden an
    pg.locator(".sheet-tab", has_text="Zweitblatt").click(button="right"); pg.wait_for_timeout(300)
    has_unhide = pg.locator('#ctx-menu [data-action="calc:sheet:unhide-all"]').count() == 1
    pg.keyboard.press("Escape"); pg.wait_for_timeout(200)
    check("N-C Blätter: Kontextmenü bietet „Ausgeblendete Blätter einblenden“ an", has_unhide)
    # Export: ausgeblendetes Blatt mit state="hidden"
    xlsx = save_download(pg, "Control+s")
    z = zipfile.ZipFile(xlsx)
    wbx = z.read("xl/workbook.xml").decode()
    tags = re.findall(r"<sheet\b[^>]*>", wbx)
    hidden_ok = any('name="Drittblatt"' in t and 'state="hidden"' in t for t in tags) and any('name="Tabelle1"' in t and "state=" not in t for t in tags)
    check("N-C Blätter: .xlsx-Export kennzeichnet ausgeblendetes Blatt mit state=\"hidden\"", hidden_ok, tags)
    # Einblenden über den Knopf
    pg.click(".sheet-hidden"); pg.wait_for_timeout(400)
    check("N-C Blätter: „… 1“ blendet alle ausgeblendeten Blätter wieder ein", "Drittblatt" in tabs(pg) and pg.locator(".sheet-hidden").count() == 0, [tabs(pg), pg.locator(".sheet-hidden").count()])
    # Löschen über Kontextmenü (mit Rückfrage)
    pg.locator(".sheet-tab", has_text="Kopie 2").click(button="right"); pg.wait_for_timeout(300)
    pg.click('#ctx-menu [data-action="calc:sheet:delete"]'); pg.wait_for_timeout(350)
    pg.click('[data-action="modal:confirm"]'); pg.wait_for_timeout(450)
    check("N-C Blätter: Löschen über Kontextmenü entfernt das Blatt nach Rückfrage", "Kopie 2" not in tabs(pg) and tabs(pg) == ["Tabelle1", "Zweitblatt", "Drittblatt"], [tabs(pg), toast(pg)])
    print("errors 3:", errs[:3])
    summary("N 3 Blätter")
    RESULTS.clear()

    # =====================================================================
    # 4) Calc: Datenbalken mit Farbverlauf, „Format übertragen“ bleibt aktiv
    # =====================================================================
    new_view(pg, "calc")
    for r, v in [(4, "10"), (5, "50"), (6, "100")]:
        put(pg, r, 4, v)
    cell(pg, 4, 4).click(); pg.wait_for_timeout(100)
    cell(pg, 6, 4).click(modifiers=["Shift"]); pg.wait_for_timeout(150)
    act(pg, "calc:cf", 400)
    pg.select_option("#cf-kind", "dataBar"); pg.wait_for_timeout(200)
    pg.fill("#cf-bar", "#5b9bd5"); pg.wait_for_timeout(100)
    pg.click('[data-action="calc:cf:add"]'); pg.wait_for_timeout(450)
    pg.click('[data-action="calc:cf:close"]'); pg.wait_for_timeout(350)
    bars = pg.evaluate("""() => [4,5,6].map(r => { const c = document.querySelector(`[data-action="calc:cell:${r}:4"]`); const i = c ? c.querySelector('.cf-bar i') : null; if (!i) return null; const cs = getComputedStyle(i); return {w: Math.round(i.getBoundingClientRect().width), bg: cs.backgroundImage, bgc: cs.backgroundColor}; })""")
    rgbs = []
    for x in bars:
        if x:
            rgbs.append(re.findall(r"rgb\((\d+), (\d+), (\d+)\)", x["bg"]))
    grad_ok = all(x is not None for x in bars) and bars[0]["w"] < bars[1]["w"] < bars[2]["w"] and all("linear-gradient" in x["bg"] and x["bgc"] == "rgba(0, 0, 0, 0)" for x in bars)
    color_ok = len(rgbs) == 3 and all(len(st) >= 2 for st in rgbs) and rgbs[0][0] == ("91", "155", "213") and all(sum(int(v) for v in st[1]) > sum(int(v) for v in st[0]) for st in rgbs)
    check("N-C Datenbalken: Farbverlauf (zwei Farbstopps, heller werdend) statt einfarbig", grad_ok and color_ok, bars)
    shot(pg, "n-calc-datenbalken.png")
    # „Format übertragen“ per Doppelklick dauerhaft aktiv
    pg.click('[data-action="calc:tab:start"]'); pg.wait_for_timeout(250)
    cell(pg, 4, 3).click(); pg.wait_for_timeout(120)
    act(pg, "calc:bold", 250)
    src_bold = cstyle(pg, 4, 3)["bold"]
    pg.dblclick("#calc-painter-btn"); pg.wait_for_timeout(400)
    btn_d = pg.get_attribute("#calc-painter-btn", "class") or ""
    t_d = toast(pg)
    check("N-C Format übertragen: Doppelklick aktiviert dauerhaft (Hinweis „bis Esc“)", src_bold == "700" and "active" in btn_d and "bleibt aktiv" in t_d and "Esc" in t_d, [src_bold, btn_d, t_d])
    cell(pg, 8, 5).click(); pg.wait_for_timeout(350)
    e8 = cstyle(pg, 8, 5)["bold"]
    still1 = "active" in (pg.get_attribute("#calc-painter-btn", "class") or "")
    t1 = toast(pg)
    cell(pg, 9, 5).click(); pg.wait_for_timeout(350)
    e9 = cstyle(pg, 9, 5)["bold"]
    still2 = "active" in (pg.get_attribute("#calc-painter-btn", "class") or "")
    check("N-C Format übertragen: bleibt nach dem Übertragen auf E8 aktiv, E9 wird ebenfalls übertragen", e8 == "700" and e9 == "700" and still1 and still2 and "Bleibt aktiv" in t1, [e8, e9, still1, still2, t1])
    shot(pg, "n-calc-painter-sticky.png")
    pg.keyboard.press("Escape"); pg.wait_for_timeout(350)
    off = "active" not in (pg.get_attribute("#calc-painter-btn", "class") or "")
    t_esc = toast(pg)
    cell(pg, 10, 5).click(); pg.wait_for_timeout(300)
    e10 = cstyle(pg, 10, 5)["bold"]
    check("N-C Format übertragen: Esc beendet den dauerhaften Modus, danach wird nichts mehr übertragen", off and "beendet" in t_esc and "abgebrochen" not in t_esc and e10 != "700", [off, t_esc, e10])
    # Einzelklick endet weiterhin nach einmal (Regression)
    cell(pg, 4, 3).click(); pg.wait_for_timeout(120)
    pg.click("#calc-painter-btn"); pg.wait_for_timeout(300)
    cell(pg, 12, 5).click(); pg.wait_for_timeout(350)
    e12 = cstyle(pg, 12, 5)["bold"]
    off2 = "active" not in (pg.get_attribute("#calc-painter-btn", "class") or "")
    check("N-C Format übertragen: Einzelklick endet nach einem Ziel wie bisher", e12 == "700" and off2, [e12, off2])
    print("errors 4:", errs[:3])
    summary("N 4 Datenbalken + Sticky-Painter")
    RESULTS.clear()

    # =====================================================================
    # 5) Writer: Kontextregister „Bild“ mit Zuschnitt, Größe, Position, Umbruch
    # =====================================================================
    new_view(pg, "writer")
    pg.click("#w-page .w-p"); pg.wait_for_timeout(150)
    pg.keyboard.type("Bericht mit Bild und langem Text, damit der Umbruch sichtbar wird. " * 3, delay=2)
    pg.wait_for_timeout(350)
    pg.set_input_files("#image-input", os.path.abspath(IMG))
    pg.wait_for_timeout(1000)
    ctx_tab = pg.locator(".rtab.ctx")
    check("N-W Bild: eingefügt, markiert (8 Ziehgriffe) und Kontextregister „Bild“ erscheint", pg.locator("#w-page .w-img").count() == 1 and pg.locator("#w-page .w-imgwrap.sel").count() == 1 and pg.locator("#w-page .w-crop-h").count() == 8 and ctx_tab.count() == 1 and ctx_tab.inner_text().strip() == "Bild", [pg.locator("#w-page .w-img").count(), pg.locator("#w-page .w-crop-h").count(), ctx_tab.inner_text() if ctx_tab.count() else "kein Tab", toast(pg)])
    shot(pg, "n-writer-bild-markiert.png")
    ctx_tab.click(); pg.wait_for_timeout(350)
    panel = pg.evaluate("() => ({tab: (document.querySelector('.rtab.active')||{}).textContent, inputs: ['w-img-l','w-img-r','w-img-t','w-img-b','w-img-w','w-img-h','w-img-x','w-img-y','w-img-wrap'].filter(id => !!document.getElementById(id))})")
    check("N-W Bild: Register „Bild“ zeigt Zuschneiden, Größe, Position, Umbruch", panel["tab"] == "Bild" and len(panel["inputs"]) == 9 and pg.input_value("#w-img-w") == "400" and pg.input_value("#w-img-h") == "300", panel)
    shot(pg, "n-writer-bild-register.png")
    base = wrapper_info(pg)
    base_ok = base is not None and abs(base["w"] - 400) <= 2 and abs(base["cw"] - base["w"]) <= 1 and abs(base["h"] - base["ch"]) <= 1 and abs(base["h"] - 300) <= 2
    check("N-W Bild: Ausgangsgröße 400×300 px, kein Zuschnitt", base_ok, base)
    # Zuschneiden über Felder: links 10 %, rechts 20 %, oben 5 %, unten 8 %
    set_field(pg, "#w-img-l", 10)
    a = wrapper_info(pg)
    set_field(pg, "#w-img-r", 20)
    b2 = wrapper_info(pg)
    set_field(pg, "#w-img-t", 5)
    c = wrapper_info(pg)
    set_field(pg, "#w-img-b", 8)
    d = wrapper_info(pg)
    cr = parse_crop(d["crop"])
    crop_fields_ok = (
        abs(cr[0] - 0.10) < 0.005 and abs(cr[1] - 0.05) < 0.005 and abs(cr[2] - 0.20) < 0.005 and abs(cr[3] - 0.08) < 0.005
        and abs(b2["cw"] - base["w"] * 0.70) <= 2.5
        and abs(d["cw"] - base["w"] * 0.70) <= 2.5 and abs(d["ch"] - base["h"] * 0.87) <= 2.5
        and d["ml"] == "-40px" and d["mt"] == "-15px"
    )
    check("N-W Bild: Zuschneiden über Felder (10/20/5/8 %) beschneidet die Anzeige und verschiebt das Bild", crop_fields_ok, [base, b2 and b2["cw"], d, cr])
    pg.click('[data-action="writer:img:reset-crop"]'); pg.wait_for_timeout(350)
    r0 = wrapper_info(pg)
    check("N-W Bild: „Zuschnitt 0“ setzt den Zuschnitt zurück", parse_crop(r0["crop"]) == [0.0, 0.0, 0.0, 0.0] and abs(r0["cw"] - base["cw"]) <= 1.5 and abs(r0["ch"] - base["ch"]) <= 1.5, r0)
    # Direkter Zuschnitt am Bild: Griff rechts nach innen ziehen
    before = wrapper_info(pg)
    hb = pg.locator("#w-page .w-crop-h.e").bounding_box()
    cx, cy = hb["x"] + hb["width"] / 2, hb["y"] + hb["height"] / 2
    pg.mouse.move(cx, cy); pg.mouse.down(); pg.mouse.move(cx + 40, cy, steps=6); pg.wait_for_timeout(120)
    shot(pg, "n-writer-bild-zug.png")
    pg.mouse.up(); pg.wait_for_timeout(400)
    after_drag = wrapper_info(pg)
    dr = parse_crop(after_drag["crop"])
    exp_r = 40.0 / before["w"]
    drag_ok = abs(dr[2] - exp_r) < 0.02 and abs(after_drag["cw"] - (before["cw"] - 40.0)) <= 3.0 and after_drag["handles"] == 8 and after_drag["cls"].endswith("sel")
    check("N-W Bild: Ziehen am Griff rechts schneidet direkt am Bild zu (Clip schmaler, Griffe bleiben)", drag_ok, [before and before["w"], after_drag, dr, exp_r])
    shot(pg, "n-writer-bild-zuschnitt.png")
    pg.keyboard.press("Control+z"); pg.wait_for_timeout(400)
    after_undo = wrapper_info(pg)
    check("N-W Bild: Strg+Z nimmt den Zuschnitt-Zug zurück", parse_crop(after_undo["crop"]) == [0.0, 0.0, 0.0, 0.0] and abs(after_undo["cw"] - before["cw"]) <= 1.5, after_undo)
    # Griff unten ziehen
    sb = pg.locator("#w-page .w-crop-h.s").bounding_box()
    cx, cy = sb["x"] + sb["width"] / 2, sb["y"] + sb["height"] / 2
    pg.mouse.move(cx, cy); pg.mouse.down(); pg.mouse.move(cx, cy + 30, steps=6); pg.mouse.up(); pg.wait_for_timeout(400)
    after_s = wrapper_info(pg)
    ds = parse_crop(after_s["crop"])
    check("N-W Bild: Ziehen am Griff unten schneidet unten zu", abs(ds[3] - 30.0 / before["h"]) < 0.02 and abs(after_s["ch"] - (before["ch"] - 30.0)) <= 3.0, [after_s, ds])
    pg.click('[data-action="writer:img:reset-crop"]'); pg.wait_for_timeout(350)
    # Größe ändern (Seitenverhältnis bleibt)
    set_field(pg, "#w-img-w", 240)
    g1 = wrapper_info(pg)
    hval1 = pg.input_value("#w-img-h")
    set_field(pg, "#w-img-h", 90)
    g2 = wrapper_info(pg)
    wval2 = pg.input_value("#w-img-w")
    check("N-W Bild: Größe ändern skaliert im Seitenverhältnis (Breite 240 → Höhe 180; Höhe 90 → Breite 120)", abs(g1["cw"] - 240) <= 2 and hval1 == "180" and abs(g2["ch"] - 90) <= 2 and wval2 == "120", [g1, hval1, g2, wval2])
    set_field(pg, "#w-img-w", 280)
    g3 = wrapper_info(pg)
    check("N-W Bild: Breite 280 ergibt Höhe 210", abs(g3["cw"] - 280) <= 2 and pg.input_value("#w-img-h") == "210" and abs(g3["ch"] - 210) <= 2, g3)
    # Position
    set_field(pg, "#w-img-x", 30)
    set_field(pg, "#w-img-y", 12)
    p1 = wrapper_info(pg)
    check("N-W Bild: Position (X 30, Y 12) verschiebt das Bild", p1["pos"] == "30.0,12.0" and "position:relative" in p1["style"] and ("left:30px" in p1["style"] or "left:30.0px" in p1["style"]) and ("top:12px" in p1["style"] or "top:12.0px" in p1["style"]), p1)
    # Umbruch
    pg.select_option("#w-img-wrap", "squareLeft"); pg.wait_for_timeout(350)
    u1 = wrapper_info(pg)
    pg.select_option("#w-img-wrap", "squareRight"); pg.wait_for_timeout(350)
    u2 = wrapper_info(pg)
    pg.select_option("#w-img-wrap", "behind"); pg.wait_for_timeout(350)
    u3 = wrapper_info(pg)
    pg.select_option("#w-img-wrap", "front"); pg.wait_for_timeout(350)
    u4 = wrapper_info(pg)
    pg.select_option("#w-img-wrap", "inline"); pg.wait_for_timeout(350)
    u5 = wrapper_info(pg)
    wrap_ok = (
        "wrap-left" in u1["cls"] and u1["float"] == "left" and u1["wrap"] == "squareLeft" and "margin-left:42px" in u1["style"]
        and "wrap-right" in u2["cls"] and u2["float"] == "right"
        and "wrap-behind" in u3["cls"] and u3["position"] == "absolute" and int(u3["z"]) >= 0
        and "wrap-front" in u4["cls"] and u4["position"] == "absolute" and int(u4["z"]) >= 5
        and "wrap-" not in u5["cls"] and u5["wrap"] == "inline"
    )
    check("N-W Bild: Umbruch „Quadrat links/rechts“, „Hinter/Vor dem Text“, zurück auf „Im Text“", wrap_ok, [u1, u2, u3, u4, u5])
    # Für Export: Quadrat links + Zuschnitt 10/20/5/8 %
    pg.select_option("#w-img-wrap", "squareLeft"); pg.wait_for_timeout(350)
    set_field(pg, "#w-img-l", 10)
    set_field(pg, "#w-img-r", 20)
    set_field(pg, "#w-img-t", 5)
    set_field(pg, "#w-img-b", 8)
    fin = wrapper_info(pg)
    shot(pg, "n-writer-bild-umbruch.png")
    check("N-W Bild: Endzustand für Export (Quadrat links, 280×210 px, 10/20/5/8 %, X 30, Y 12)", "wrap-left" in fin["cls"] and abs(fin["cw"] - 196) <= 2.5 and abs(fin["ch"] - 182.7) <= 2.5 and "margin-left:42px" in fin["style"], fin)
    # Export .docx prüfen
    docx = save_download(pg, "Control+s")
    z = zipfile.ZipFile(docx)
    dx = z.read("word/document.xml").decode()
    src_ok = '<a:srcRect l="10000" t="5000" r="20000" b="8000"/>' in dx
    anchor_ok = "<wp:anchor" in dx and "<wp:wrapSquare wrapText=\"right\"/>" in dx and 'cx="2667000" cy="2000250"' in dx and "<wp:posOffset>285750</wp:posOffset>" in dx and "<wp:posOffset>114300</wp:posOffset>" in dx
    check("N-W Export: .docx enthält Zuschnitt (srcRect), Größe (cx/cy) und Anker mit Umbruch Quadrat links + Position", src_ok and anchor_ok, [src_ok, anchor_ok, dx[dx.find("srcRect") - 40:dx.find("srcRect") + 110] if "srcRect" in dx else "kein srcRect"])
    # Reimport in neues Dokument
    new_view(pg, "writer")
    pg.set_input_files("#file-input", docx); pg.wait_for_timeout(1400)
    w_imp = wrapper_info(pg)
    imp_ok = w_imp is not None and "wrap-left" in w_imp["cls"] and abs(w_imp["cw"] - 196) <= 2.5 and abs(w_imp["ch"] - 182.7) <= 2.5 and w_imp["crop"] == "0.1000,0.0500,0.2000,0.0800"
    check("N-W Reimport: Bild mit Zuschnitt, Größe und Umbruch „Quadrat links“ wieder da", imp_ok, w_imp)
    pg.click("#w-page .w-imgwrap"); pg.wait_for_timeout(400)
    ct2 = pg.locator(".rtab.ctx")
    has_ctx = ct2.count() == 1 and ct2.inner_text().strip() == "Bild"
    if has_ctx:
        ct2.click(); pg.wait_for_timeout(350)
    vals = pg.evaluate("""() => { const g = id => { const e = document.getElementById(id); return e ? e.value : null; }; return {l: g('w-img-l'), r: g('w-img-r'), t: g('w-img-t'), b: g('w-img-b'), w: g('w-img-w'), h: g('w-img-h'), x: g('w-img-x'), y: g('w-img-y'), wrap: g('w-img-wrap')}; }""")
    check("N-W Reimport: Bild anklicken zeigt Register „Bild“ mit allen übernommenen Werten", has_ctx and vals == {"l": "10", "r": "20", "t": "5", "b": "8", "w": "280", "h": "210", "x": "30", "y": "12", "wrap": "squareLeft"}, [has_ctx, vals])
    shot(pg, "n-writer-bild-reimport.png")
    # Esc hebt Markierung auf
    pg.keyboard.press("Escape"); pg.wait_for_timeout(350)
    check("N-W Bild: Esc hebt Bildmarkierung, Griffe und Register „Bild“ auf", pg.locator("#w-page .w-imgwrap.sel").count() == 0 and pg.locator("#w-page .w-crop-h").count() == 0 and pg.locator(".rtab.ctx").count() == 0 and pg.locator("#w-page .w-img").count() == 1, [pg.locator("#w-page .w-crop-h").count(), pg.locator(".rtab.ctx").count()])
    # Bild löschen und zurückholen
    pg.click("#w-page .w-imgwrap"); pg.wait_for_timeout(400)
    pg.click(".rtab.ctx"); pg.wait_for_timeout(350)
    pg.click('[data-action="writer:img:del"]'); pg.wait_for_timeout(400)
    n_del = pg.locator("#w-page .w-img").count()
    pg.click("#w-page .w-p"); pg.keyboard.press("Control+z"); pg.wait_for_timeout(400)
    n_back = pg.locator("#w-page .w-img").count()
    check("N-W Bild: „Bild löschen“ entfernt das Bild, Strg+Z holt es zurück", n_del == 0 and n_back == 1, [n_del, n_back, toast(pg)])
    print("errors 5:", errs[:5])
    check("N: keine JS-Fehler auf der Seite", len(errs) == 0, errs[:3])
    summary("N 5 Writer-Bild")
    RESULTS.clear()
    b.close()
