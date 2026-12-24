import sys, os, re, json, zipfile
sys.path.insert(0, ".tmp")
from k_common import *

SHOTS = "shots"
PROBE = ".tmp/k-probe"
os.makedirs(PROBE, exist_ok=True)
os.makedirs(SHOTS, exist_ok=True)

def shot(pg, name):
    pg.screenshot(path=os.path.join(SHOTS, name))

def act(pg, a, wait=200):
    pg.click(f'[data-action="{a}"]')
    pg.wait_for_timeout(wait)

def sel_text(pg, pi, a, b):
    pg.evaluate("""([pi, a, b]) => {
      const page = document.querySelector('#w-page');
      page.focus();
      const p = page.querySelectorAll('p.w-p')[pi];
      const w = document.createTreeWalker(p, NodeFilter.SHOW_TEXT, null);
      let nodes = [], lens = [], n, total = 0;
      while ((n = w.nextNode())) { nodes.push(n); lens.push(n.nodeValue.length); total += n.nodeValue.length; }
      function loc(off) { let acc = 0; for (let i = 0; i < nodes.length; i++) { if (off <= acc + lens[i]) return [nodes[i], off - acc]; acc += lens[i]; } return [nodes[nodes.length - 1], lens[lens.length - 1]]; }
      const s = loc(a), e = loc(Math.min(b, total));
      const r = document.createRange(); r.setStart(s[0], s[1]); r.setEnd(e[0], e[1]);
      const sel = window.getSelection(); sel.removeAllRanges(); sel.addRange(r);
      document.dispatchEvent(new Event('selectionchange'));
    }""", [pi, a, b])
    pg.wait_for_timeout(220)

def style_at(pg, pi, off):
    return pg.evaluate("""([pi, off]) => {
      const p = document.querySelectorAll('#w-page p.w-p')[pi];
      const w = document.createTreeWalker(p, NodeFilter.SHOW_TEXT, null);
      let n, acc = 0;
      while ((n = w.nextNode())) { const len = n.nodeValue.length; if (off < acc + len) { const el = n.parentElement; const cs = getComputedStyle(el); return {fs: parseFloat(cs.fontSize), color: cs.color, ff: cs.fontFamily, fw: cs.fontWeight, align: getComputedStyle(p).textAlign}; } acc += len; }
      const cs = getComputedStyle(p); return {fs: parseFloat(cs.fontSize), color: cs.color, ff: cs.fontFamily, fw: cs.fontWeight, align: getComputedStyle(p).textAlign};
    }""", [pi, off])

def cell(pg, r, c):
    return pg.locator(f'[data-action="calc:cell:{r}:{c}"]').first

def cstyle(pg, r, c):
    return pg.evaluate("""([r, c]) => { const e = document.querySelector(`[data-action="calc:cell:${r}:${c}"]`); if (!e) return null; const cs = getComputedStyle(e); return {bold: cs.fontWeight, bg: cs.backgroundColor, html: e.innerHTML.slice(0, 200)}; }""", [r, c])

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

def hl_text(pg):
    return pg.evaluate("""() => { try { if (!window.CSS || !CSS.highlights || !CSS.highlights.has('so-find')) return null; const h = CSS.highlights.get('so-find'); let out = ''; for (const r of h) out += r.toString(); return out; } catch (e) { return 'ERR:' + e; } }""")

with sync_playwright() as pw:
    b, ctx, pg, errs = launch(pw, 1280, 800)
    home(pg); open_view(pg, "writer")

    # ---------------- Writer: Registerkarten
    tabs = pg.eval_on_selector_all(".rtab", "els => els.map(e => e.textContent.trim())")
    check("W-Tabs: Zeichnen, Format übertragen, Hilfe vorhanden", all(t in tabs for t in ["Zeichnen", "Format übertragen", "Hilfe"]), tabs)
    check("W-Start: 1280 px ohne fit-1 (Galerie passt)", "fit-1" not in (pg.get_attribute(".ribbon", "class") or ""), pg.get_attribute(".ribbon", "class"))

    # ---------------- Writer: Zeichnen
    pg.click('[data-action="writer:tab:draw"]'); pg.wait_for_timeout(250)
    check("W-Zeichnen: 4 Formenknöpfe sichtbar", all(pg.locator(f'[data-action="writer:shape:{k}"]').first.is_visible() for k in ["rect", "ellipse", "line", "arrow"]))
    n0 = pg.locator("#w-page .w-shape").count()
    act(pg, "writer:shape:rect", 350)
    act(pg, "writer:shape:ellipse", 350)
    act(pg, "writer:shape:arrow", 350)
    n1 = pg.locator("#w-page .w-shape").count()
    check("W-Zeichnen: Rechteck, Ellipse, Pfeil eingefügt", n1 == n0 + 3, [n0, n1, toast(pg)])
    items = pg.locator(".w-shape-item").count()
    check("W-Zeichnen: Liste zeigt die Formen", items == 3, items)
    pg.screenshot(path=os.path.join(SHOTS, "m-writer-draw.png"))
    pg.locator(".w-shape-del").first.click(); pg.wait_for_timeout(300)
    n2 = pg.locator("#w-page .w-shape").count()
    pg.click(".w-p"); pg.keyboard.press("Control+z"); pg.wait_for_timeout(350)
    n3 = pg.locator("#w-page .w-shape").count()
    check("W-Zeichnen: Form löschen und mit Strg+Z zurückholen", n2 == n1 - 1 and n3 == n1, [n1, n2, n3])

    # ---------------- Writer: Hilfe
    pg.click('[data-action="writer:tab:help"]'); pg.wait_for_timeout(250)
    keys = pg.eval_on_selector_all(".w-keys kbd", "els => els.map(e => e.textContent)")
    check("W-Hilfe: Kürzelübersicht sichtbar mit Strg+S, Strg+H, F5, Esc", pg.locator(".w-keys").is_visible() and all(k in keys for k in ["Strg+S", "Strg+H", "F5", "Esc"]), keys)
    pg.screenshot(path=os.path.join(SHOTS, "m-writer-help.png"))

    # ---------------- Writer: Format übertragen (Schrift + Absatz)
    pg.click('[data-action="writer:tab:start"]'); pg.wait_for_timeout(250)
    sel_text(pg, 0, 0, 6)
    act(pg, "writer:align:center", 300)
    sel_text(pg, 0, 0, 10)
    src0 = style_at(pg, 0, 1)
    tgt0 = style_at(pg, 2, 1)
    pg.click('[data-action="writer:tab:move"]'); pg.wait_for_timeout(300)
    check("W-Format übertragen: Registerkarte mit Knopf und Hinweis", pg.locator('[data-action="writer:painter"]').first.is_visible() and "Quelltext markieren" in pg.inner_text(".ribbon"), pg.inner_text(".ribbon")[:120])
    act(pg, "writer:painter", 350)
    painting = pg.evaluate("() => document.querySelector('.w-page-wrap').classList.contains('painting')")
    check("W-Format übertragen: Modus aktiv (Kopie-Cursor, Hinweis)", painting and "übernommen" in toast(pg), [painting, toast(pg)])
    sel_text(pg, 2, 2, 12)
    pg.wait_for_timeout(450)
    tgt1 = style_at(pg, 2, 3)
    check("W-Format übertragen: Schrift (Größe, Farbe, Schriftart) übertragen", abs(tgt1["fs"] - src0["fs"]) <= 0.6 and tgt1["color"] == src0["color"] and "Light" in tgt1["ff"] and abs(tgt0["fs"] - tgt1["fs"]) > 4, [src0, tgt0, tgt1, toast(pg)])
    check("W-Format übertragen: Absatz-Ausrichtung übertragen", tgt1["align"] == "center", [tgt0, tgt1])
    check("W-Format übertragen: Modus danach beendet", not pg.evaluate("() => document.querySelector('.w-page-wrap').classList.contains('painting')"), toast(pg))
    pg.screenshot(path=os.path.join(SHOTS, "m-writer-painter.png"))
    # Esc bricht ab
    sel_text(pg, 0, 0, 8)
    pg.click('[data-action="writer:tab:move"]'); pg.wait_for_timeout(250)
    pg.click('[data-action="writer:tab:move"]'); pg.wait_for_timeout(250)
    sel_text(pg, 0, 0, 8)
    act(pg, "writer:painter", 300)
    pg.keyboard.press("Escape"); pg.wait_for_timeout(300)
    tgt_before = style_at(pg, 4, 3)
    sel_text(pg, 4, 2, 8); pg.wait_for_timeout(350)
    tgt_after = style_at(pg, 4, 3)
    check("W-Format übertragen: Esc bricht ab, Ziel bleibt unverändert", not pg.evaluate("() => document.querySelector('.w-page-wrap').classList.contains('painting')") and abs(tgt_after["fs"] - tgt_before["fs"]) <= 0.3 and "abgebrochen" in toast(pg), [tgt_before, tgt_after, toast(pg)])
    print("errors writer:", errs[:3])

    # ---------------- Writer: Seite passt sich an schmale Fenster an
    pg.click('[data-action="writer:tab:start"]'); pg.wait_for_timeout(250)
    def fitinfo(pg):
        return pg.evaluate("""() => {
          const w = document.querySelector('.w-page-wrap'); const pgp = document.querySelector('#w-page');
          const sc = document.querySelector('#w-scroll'); const ru = document.querySelector('.w-ruler'); const vr = document.querySelector('.w-vruler');
          const wr = w.getBoundingClientRect(), rr = ru ? ru.getBoundingClientRect() : null, vrr = vr ? vr.getBoundingClientRect() : null;
          return {iw: window.innerWidth, zoom: w.style.zoom, wl: Math.round(wr.left), wr: Math.round(wr.right), ww: Math.round(wr.width),
                  sw: sc.scrollWidth, cw: sc.clientWidth, ruL: rr ? Math.round(rr.left) : null, ruR: rr ? Math.round(rr.right) : null,
                  vrL: vrr ? Math.round(vrr.left) : null, vrW: vrr ? Math.round(vrr.width) : null, vrR: vrr ? Math.round(vrr.right) : null, pl: Math.round(pgp.getBoundingClientRect().left)};
        }""")
    ok1280 = fitinfo(pg)
    check("W-Anpassung 1280 px: volle Seitengröße (Zoom 1, Seite ~794 px)", ok1280["zoom"] in ("1", "") and 780 <= ok1280["ww"] <= 820, ok1280)
    pg.set_viewport_size({"width": 480, "height": 800}); pg.wait_for_timeout(450)
    f480 = fitinfo(pg)
    check("W-Anpassung 480 px: Seite verkleinert, passt ohne waagerechtes Scrollen", f480["zoom"] not in ("1", "") and float(f480["zoom"] or 1) < 0.75 and f480["wl"] >= 0 and f480["wr"] <= 480 and f480["sw"] <= f480["cw"] + 2 and f480["ww"] > 180, f480)
    check("W-Anpassung 480 px: waagerechtes Lineal sichtbar und passend", f480["ruL"] is not None and f480["ruL"] >= 0 and f480["ruR"] <= 480 and (f480["ruR"] - f480["ruL"]) > 180, f480)
    check("W-Anpassung 480 px: senkrechtes Lineal sichtbar", f480["vrL"] is not None and f480["vrL"] >= 0 and f480["vrW"] >= 6 and f480["vrR"] <= f480["pl"] + 1, f480)
    pg.screenshot(path=os.path.join(SHOTS, "m-writer-480.png"))
    pg.set_viewport_size({"width": 320, "height": 700}); pg.wait_for_timeout(450)
    f320 = fitinfo(pg)
    check("W-Anpassung 320 px: Seite und Lineal weiter vollständig sichtbar", f320["sw"] <= f320["cw"] + 2 and f320["wl"] >= 0 and f320["wr"] <= 320 and f320["ruL"] >= 0 and f320["ruR"] <= 320 and f320["vrL"] >= 0 and f320["ww"] > 150, f320)
    pg.screenshot(path=os.path.join(SHOTS, "m-writer-320.png"))
    # Nach Neuzeichnen (Tabwechsel) bei 480 px bleibt die Anpassung
    pg.set_viewport_size({"width": 480, "height": 800}); pg.wait_for_timeout(350)
    pg.click('[data-action="writer:tab:help"]'); pg.wait_for_timeout(350)
    f480b = fitinfo(pg)
    check("W-Anpassung 480 px: bleibt nach Neuzeichnen (Tabwechsel) erhalten", f480b["sw"] <= f480b["cw"] + 2 and f480b["ruR"] <= 480 and f480b["wr"] <= 480, f480b)
    pg.set_viewport_size({"width": 1280, "height": 800}); pg.wait_for_timeout(350)
    print("errors writer2:", errs[:3])
    summary("M Writer"); RESULTS.clear(); b.close()

    # ---------------- Calc
    b, ctx, pg, errs = launch(pw, 1280, 800)
    home(pg); open_view(pg, "calc")
    check("C-Menüband: Format übertragen sichtbar", pg.locator('[data-action="calc:painter"]').first.is_visible())
    check("C-Menüband: A→Z, Z→A und Autofilter in Start sichtbar", pg.locator('[data-action="calc:sort:asc"]').first.is_visible() and pg.locator('[data-action="calc:sort:desc"]').first.is_visible() and pg.locator("#calc-filter-btn").is_visible())

    # Format übertragen: C4 fett machen, auf E8 übertragen, dann Bereich D4:D6 per Ziehen
    cell(pg, 4, 3).click(); pg.wait_for_timeout(150)
    act(pg, "calc:bold", 200)
    act(pg, "calc:painter", 250)
    active = "active" in (pg.get_attribute("#calc-painter-btn", "class") or "")
    check("C-Format übertragen: Modus aktiv, Knopf markiert, Hinweis", active and "übernommen" in toast(pg), [active, toast(pg)])
    cell(pg, 8, 5).click(); pg.wait_for_timeout(350)
    st = cstyle(pg, 8, 5)
    check("C-Format übertragen: Format auf E8 übertragen (fett), Modus beendet", st and st["bold"] == "700" and "active" not in (pg.get_attribute("#calc-painter-btn", "class") or "") and "E8" in toast(pg), [st, toast(pg), pg.get_attribute("#calc-painter-btn", "class")])
    # Esc bricht ab
    cell(pg, 5, 3).click(); pg.wait_for_timeout(120)
    act(pg, "calc:painter", 200)
    pg.keyboard.press("Escape"); pg.wait_for_timeout(250)
    check("C-Format übertragen: Esc bricht ab", "active" not in (pg.get_attribute("#calc-painter-btn", "class") or "") and "abgebrochen" in toast(pg), toast(pg))
    cell(pg, 9, 5).click(); pg.wait_for_timeout(250)
    check("C-Format übertragen: nach Esc bleibt Ziel unformatiert", cstyle(pg, 9, 5)["bold"] != "700", cstyle(pg, 9, 5))
    # Bereich per Ziehen
    cell(pg, 4, 3).click(); pg.wait_for_timeout(120)
    act(pg, "calc:painter", 200)
    b4 = cell(pg, 4, 4).bounding_box(); b6 = cell(pg, 6, 4).bounding_box()
    pg.mouse.move(b4["x"] + b4["width"] / 2, b4["y"] + b4["height"] / 2); pg.mouse.down()
    pg.mouse.move(b6["x"] + b6["width"] / 2, b6["y"] + b6["height"] / 2, steps=6); pg.mouse.up(); pg.wait_for_timeout(350)
    ds = [cstyle(pg, r, 4)["bold"] for r in (4, 5, 6)]
    check("C-Format übertragen: auf markierten Bereich D4:D6 (alle fett)", ds == ["700", "700", "700"] and "D4:D6" in toast(pg), [ds, toast(pg)])
    pg.keyboard.press("Control+z"); pg.wait_for_timeout(350)
    ds2 = [cstyle(pg, r, 4)["bold"] for r in (4, 5, 6)]
    check("C-Format übertragen: ein Strg+Z nimmt den ganzen Bereich zurück", all(x != "700" for x in ds2), ds2)

    # Autofilter
    pg.click("#calc-filter-btn"); pg.wait_for_timeout(400)
    btns = pg.locator(".calc-flt-btn").count()
    check("C-Autofilter: aktiv, Häkchen-Knopf in jeder Kopfzelle (5 Spalten)", btns == 5 and "Autofilter" in toast(pg), [btns, toast(pg)])
    pg.click('[data-action="calc:filter:open:1"]'); pg.wait_for_timeout(300)
    rows = pg.locator("#calc-filter-panel .flt-row").count()
    check("C-Autofilter: Häkchen-Liste der Spalte A mit Werten", pg.locator("#calc-filter-panel").is_visible() and rows >= 6, rows)
    pg.screenshot(path=os.path.join(SHOTS, "m-calc-filter.png"))
    vals = pg.eval_on_selector_all("#calc-filter-panel .flt-val", "els => els.map(e => ({v: e.value, on: e.checked}))")
    hidden_val = vals[0]["v"]
    pg.locator("#calc-filter-panel .flt-val").first.uncheck(); pg.wait_for_timeout(100)
    pg.click('[data-action="calc:filter:ok"]'); pg.wait_for_timeout(400)
    data_rows = [r for r in range(2, 15) if pg.locator(f'[data-action="calc:cell:{r}:1"]').count() == 1]
    hidden_rows = [r for r in range(2, 15) if r not in data_rows]
    vis_head = pg.evaluate("() => [...document.querySelectorAll('.calc-rowhead')].filter(e => e.getBoundingClientRect().height > 2).map(e => +e.dataset.row)")
    check("C-Autofilter: nicht gewählte Zeilen ausgeblendet, Kopfzeile bleibt", pg.locator("#calc-filter-panel").count() == 0 and len(hidden_rows) >= 1 and len(data_rows) >= 1 and 1 in vis_head and all(h not in vis_head for h in hidden_rows) and "ausgeblendet" in toast(pg), [hidden_rows, data_rows[:5], vis_head[:16], toast(pg)])
    check("C-Autofilter: ausgeblendete Zeilen haben keine Zellen, sichtbare schon", all(pg.locator(f'[data-action="calc:cell:{r}:1"]').count() == 1 for r in data_rows) and pg.locator(".calc-flt-btn.filtered").count() == 1, [len(data_rows), len(hidden_rows), pg.locator(".calc-flt-btn.filtered").count()])
    pg.screenshot(path=os.path.join(SHOTS, "m-calc-filtered.png"))
    # Pfeiltaste überspringt ausgeblendete Zeilen
    first_vis = data_rows[0]
    shown_rows = sorted([1] + data_rows)
    next_vis = shown_rows[shown_rows.index(first_vis) + 1]
    cell(pg, first_vis, 1).click(); pg.wait_for_timeout(150)
    pg.keyboard.press("ArrowDown"); pg.wait_for_timeout(200)
    nb = pg.input_value("#calc-namebox")
    check("C-Autofilter: Pfeil nach unten überspringt ausgeblendete Zeilen", nb == f"A{next_vis}", [nb, next_vis, hidden_rows[:4]])
    # Filter löschen (Daten-Register)
    pg.click('[data-action="calc:tab:data"]'); pg.wait_for_timeout(250)
    act(pg, "calc:filter:clear", 350)
    vis2 = [r for r in range(1, 15) if pg.locator(f'[data-action="calc:cell:{r}:1"]').count() == 1]
    check("C-Autofilter: 'Filter löschen' zeigt alle Zeilen wieder und entfernt den Autofilter", vis2 == list(range(1, 15)) and pg.locator(".calc-flt-btn").count() == 0 and "entfernt" in toast(pg), [vis2, pg.locator(".calc-flt-btn").count(), toast(pg)])
    act(pg, "calc:autofilter", 350)
    on_again = pg.locator(".calc-flt-btn").count() == 5 and "aktiv" in toast(pg)
    act(pg, "calc:autofilter", 350)
    check("C-Autofilter: Menüband-Knopf schaltet ein und wieder aus", on_again and pg.locator(".calc-flt-btn").count() == 0 and "entfernt" in toast(pg), [on_again, pg.locator(".calc-flt-btn").count(), toast(pg)])
    # Sortieren im Start-Menüband
    pg.click('[data-action="calc:tab:start"]'); pg.wait_for_timeout(250)
    cell(pg, 4, 2).click(); pg.wait_for_timeout(120)
    act(pg, "calc:sort:asc", 350)
    check("C-Sortieren: A→Z im Start-Menüband sortiert die Spalte", "sortiert" in toast(pg), toast(pg))
    pg.keyboard.press("Control+z"); pg.wait_for_timeout(300)

    # ---------------- Calc: neue CF-Regelarten
    def cf_pick(r0, c0, r1, c1):
        cell(pg, r0, c0).click(); pg.wait_for_timeout(100)
        if (r0, c0) != (r1, c1):
            cell(pg, r1, c1).click(modifiers=["Shift"]); pg.wait_for_timeout(120)
    def cf_add(kind, fill=None, select_val=None):
        act(pg, "calc:cf", 350)
        pg.select_option("#cf-kind", kind); pg.wait_for_timeout(150)
        if fill:
            pg.fill(select_val, fill); pg.wait_for_timeout(80)
        pg.click('[data-action="calc:cf:add"]'); pg.wait_for_timeout(400)

    # Formel-Regel: B4:B6, =B4>15000 (B4=12450 nein, B5=15230 ja, B6=18640 ja)
    cf_pick(4, 2, 6, 2)
    act(pg, "calc:cf", 350)
    pg.select_option("#cf-kind", "expression"); pg.wait_for_timeout(180)
    vis = {"formula": pg.locator("#cf-formula").is_visible(), "val": pg.locator("#cf-val").is_visible(), "fill": pg.locator("#cf-fill").is_visible(), "bar": pg.locator("#cf-bar").is_visible()}
    check("C-CF Formel: Formelfeld + Farben sichtbar, Wert/Balken nicht", vis == {"formula": True, "val": False, "fill": True, "bar": False}, vis)
    pg.fill("#cf-formula", "=B4>15000"); pg.wait_for_timeout(80)
    pg.click('[data-action="calc:cf:add"]'); pg.wait_for_timeout(450)
    descs = pg.eval_on_selector_all("#cf-dialog .cf-item .cf-desc", "els => els.map(e => e.textContent)")
    check("C-CF Formel: Regel angelegt (Liste nennt Formel und Bereich)", len(descs) == 1 and "Formel = B4>15000" in descs[0] and "B4:B6" in descs[0], descs)
    pg.click('[data-action="calc:cf:close"]'); pg.wait_for_timeout(300)
    bgs = [cstyle(pg, r, 2)["bg"] for r in (4, 5, 6)]
    check("C-CF Formel: B5/B6 gefüllt, B4 nicht", bgs[0] != "rgb(255, 230, 153)" and bgs[1] == "rgb(255, 230, 153)" and bgs[2] == "rgb(255, 230, 153)", bgs)

    # Datenbalken D4:D6
    cf_pick(4, 4, 6, 4)
    act(pg, "calc:cf", 350)
    pg.select_option("#cf-kind", "dataBar"); pg.wait_for_timeout(180)
    vis = {"bar": pg.locator("#cf-bar").is_visible(), "val": pg.locator("#cf-val").is_visible(), "fill": pg.locator("#cf-fill").is_visible(), "formula": pg.locator("#cf-formula").is_visible()}
    check("C-CF Datenbalken: Farbfeld sichtbar, Wert/Farbe/Formel nicht", vis == {"bar": True, "val": False, "fill": False, "formula": False}, vis)
    pg.fill("#cf-bar", "#5b9bd5"); pg.wait_for_timeout(80)
    pg.click('[data-action="calc:cf:add"]'); pg.wait_for_timeout(450)
    descs = pg.eval_on_selector_all("#cf-dialog .cf-item .cf-desc", "els => els.map(e => e.textContent)")
    check("C-CF Datenbalken: Regel angelegt", len(descs) == 2 and "Datenbalken" in descs[1] and "#5b9bd5" in descs[1], descs)
    pg.click('[data-action="calc:cf:close"]'); pg.wait_for_timeout(300)
    bars = pg.evaluate("""() => [4,5,6].map(r => { const c = document.querySelector(`[data-action="calc:cell:${r}:4"]`); const i = c ? c.querySelector('.cf-bar i') : null; if (!i) return null; const cs = getComputedStyle(i); return {w: Math.round(i.getBoundingClientRect().width), bg: cs.backgroundImage, bgc: cs.backgroundColor}; })""")
    check("C-CF Datenbalken: Balken in D4:D6, Länge wächst mit dem Wert, Farbverlauf ab #5b9bd5", all(b is not None for b in bars) and bars[0]["w"] < bars[1]["w"] < bars[2]["w"] and "linear-gradient" in bars[0]["bg"] and "rgb(91, 155, 213)" in bars[0]["bg"] and bars[0]["bg"].count("rgb(") >= 2 and bars[0]["bgc"] == "rgba(0, 0, 0, 0)", bars)

    # Symbolsatz B4:B6
    cf_pick(4, 2, 6, 2)
    act(pg, "calc:cf", 350)
    pg.select_option("#cf-kind", "iconSet"); pg.wait_for_timeout(180)
    vis = {"icons": pg.locator('#cf-dialog .cf-for[data-for="icons"]').is_visible(), "val": pg.locator("#cf-val").is_visible(), "fill": pg.locator("#cf-fill").is_visible()}
    check("C-CF Symbolsatz: Hinweis sichtbar, Wert/Farbe nicht", vis == {"icons": True, "val": False, "fill": False}, vis)
    pg.click('[data-action="calc:cf:add"]'); pg.wait_for_timeout(450)
    descs = pg.eval_on_selector_all("#cf-dialog .cf-item .cf-desc", "els => els.map(e => e.textContent)")
    check("C-CF Symbolsatz: Regel angelegt", len(descs) == 3 and "Symbolsatz" in descs[2], descs)
    pg.screenshot(path=os.path.join(SHOTS, "m-calc-cf-dialog.png"))
    pg.click('[data-action="calc:cf:close"]'); pg.wait_for_timeout(300)
    icons = pg.evaluate("""() => [4,5,6].map(r => { const c = document.querySelector(`[data-action="calc:cell:${r}:2"]`); const i = c ? c.querySelector('.cf-icon') : null; return i ? {cls: i.className, t: i.textContent, c: getComputedStyle(i).color} : null; })""")
    check("C-CF Symbolsatz: ▼ rot, ● gelb, ▲ grün nach Wert", icons[0] and icons[1] and icons[2] and "low" in icons[0]["cls"] and icons[0]["t"] == "▼" and "mid" in icons[1]["cls"] and icons[1]["t"] == "●" and "up" in icons[2]["cls"] and icons[2]["t"] == "▲" and icons[2]["c"] == "rgb(16, 124, 65)", icons)
    pg.screenshot(path=os.path.join(SHOTS, "m-calc-cf-rules.png"))

    # Export .xlsx und neu öffnen
    xlsx = save_download(pg, "Control+s")
    z = zipfile.ZipFile(xlsx)
    sx = z.read("xl/worksheets/sheet1.xml").decode()
    check("C-CF Export: .xlsx enthält expression-Regel mit Formel", 'type="expression"' in sx and "<formula>B4&gt;15000</formula>" in sx, "")
    check("C-CF Export: .xlsx enthält Datenbalken mit Farbe", 'type="dataBar"' in sx and 'rgb="FF5B9BD5"' in sx, "")
    check("C-CF Export: .xlsx enthält Symbolsatz 3TrafficLights1", 'type="iconSet"' in sx and 'iconSet="3TrafficLights1"' in sx and '<cfvo type="percent" val="33"/>' in sx, "")

    pg2 = ctx.new_page(); errs2 = []
    pg2.on("pageerror", lambda e: errs2.append(str(e)))
    home(pg2)
    pg2.click('[data-action="home:new:calc"]'); pg2.wait_for_selector("#app.view-calc", timeout=8000); pg2.wait_for_timeout(400)
    pg2.set_input_files("#file-input", xlsx); pg2.wait_for_timeout(1200)
    act(pg2, "calc:cf", 400)
    descs2 = pg2.eval_on_selector_all("#cf-dialog .cf-item .cf-desc", "els => els.map(e => e.textContent)")
    check("C-CF Neu öffnen: alle drei Regelarten wieder da", len(descs2) == 3 and "Formel = B4>15000" in descs2[0] and "Datenbalken" in descs2[1] and "Symbolsatz" in descs2[2], descs2)
    pg2.click('[data-action="calc:cf:close"]'); pg2.wait_for_timeout(300)
    bgs2 = [cstyle(pg2, r, 2)["bg"] for r in (4, 5, 6)]
    bars2 = pg2.locator(".cf-bar i").count(); icons2 = pg2.locator(".cf-icon").count()
    check("C-CF Neu öffnen: Darstellung wieder da (Formel-Füllung, Balken, Symbole)", bgs2[1] == "rgb(255, 230, 153)" and bars2 == 3 and icons2 == 3, [bgs2, bars2, icons2])
    pg2.screenshot(path=os.path.join(SHOTS, "m-calc-reimport.png"))
    print("errors calc:", errs[:3], errs2[:3])
    summary("M Calc"); RESULTS.clear(); b.close()

    # ---------------- Slides
    b, ctx, pg, errs = launch(pw, 1280, 800)
    home(pg); open_view(pg, "slides")
    check("S-Menüband: Knopf Suchen und Ersetzen sichtbar", pg.locator('[data-action="slides:find"]').first.is_visible())
    o = sl_objs(pg)
    check("S-Start: Titelfolie mit Objekten", len(o) >= 2, o)
    title_id = o[0]["id"]
    sub_id = o[1]["id"] if len(o) > 1 else None
    sl_edit(pg, title_id, "Quartalsbericht Umsatz 2026")
    if sub_id:
        sl_edit(pg, sub_id, "Umsatz nach Regionen")
    pg.click(".sl-stage", position={"x": 10, "y": 10}); pg.wait_for_timeout(200)
    # Strg+H öffnet die Leiste
    pg.keyboard.press("Control+h"); pg.wait_for_timeout(350)
    check("S-Strg+H öffnet Suchen und Ersetzen, Schreibzeiger im Suchfeld", pg.locator("#sl-find").count() == 1 and pg.evaluate("() => document.activeElement.id") == "sl-find-input", pg.locator("#sl-find").count())
    pg.keyboard.type("Umsatz", delay=15); pg.wait_for_timeout(150)
    pg.keyboard.press("Enter"); pg.wait_for_timeout(450)
    i1 = pg.inner_text("#sl-find-info")
    h1 = hl_text(pg)
    sel1 = pg.evaluate("() => { const e = document.querySelector('#sl-canvas .sl-obj.selected'); return e ? +e.dataset.object : null; }")
    check("S-Suche: Enter springt zum Treffer, markiert Objekt + Treffer gelb", "Treffer 1 von 2" in i1 and h1 == "Umsatz" and sel1 is not None and "Folie 1" in i1, [i1, h1, sel1])
    pg.screenshot(path=os.path.join(SHOTS, "m-slides-find.png"))
    pg.keyboard.press("Enter"); pg.wait_for_timeout(450)
    i2 = pg.inner_text("#sl-find-info")
    h2 = hl_text(pg)
    sel2 = pg.evaluate("() => { const e = document.querySelector('#sl-canvas .sl-obj.selected'); return e ? +e.dataset.object : null; }")
    check("S-Suche: zweiter Treffer ist das andere Objekt, ebenfalls markiert", "Treffer 2 von 2" in i2 and h2 == "Umsatz" and sel2 != sel1, [i2, h2, sel1, sel2])
    pg.keyboard.press("Shift+Enter"); pg.wait_for_timeout(400)
    i3 = pg.inner_text("#sl-find-info")
    check("S-Suche: Umschalt+Enter sucht rückwärts", "Treffer 1 von 2" in i3, i3)
    # Groß/Klein
    pg.check("#sl-find-case"); pg.wait_for_timeout(100)
    pg.focus("#sl-find-input"); pg.keyboard.press("Control+a"); pg.keyboard.type("umsatz"); pg.wait_for_timeout(120); pg.keyboard.press("Enter"); pg.wait_for_timeout(350)
    i_case = pg.inner_text("#sl-find-info"); h_case = hl_text(pg)
    init_len = len(pg.eval_on_selector_all("#sl-canvas .sl-obj", "els => els"))
    pg.uncheck("#sl-find-case"); pg.wait_for_timeout(120)
    pg.focus("#sl-find-input"); pg.keyboard.press("Enter"); pg.wait_for_timeout(350)
    i_nocase = pg.inner_text("#sl-find-info")
    check("S-Suche: 'Groß/Klein' beachtet die Schreibweise", i_case == "0 Treffer" and h_case is None and i_nocase.startswith("Treffer 1 von"), [i_case, h_case, i_nocase, init_len])
    # Ersetzen einzeln
    pg.fill("#sl-replace-input", "Erlös"); pg.wait_for_timeout(100)
    pg.click('[data-action="slides:replace-one"]'); pg.wait_for_timeout(500)
    txt1 = pg.inner_text("#sl-canvas")
    ri1 = pg.inner_text("#sl-find-info")
    check("S-Ersetzen: erster Treffer ersetzt, Hinweis 1 Ersetzung", "Erlös" in txt1 and "Umsatz" in txt1 and "1 Ersetzung" in ri1, [txt1[:120], ri1])
    pg.focus("#sl-find-input"); pg.keyboard.press("Enter"); pg.wait_for_timeout(400)
    pg.click('[data-action="slides:replace-one"]'); pg.wait_for_timeout(500)
    txt2 = pg.inner_text("#sl-canvas")
    check("S-Ersetzen: zweiter Klick ersetzt auch den zweiten Treffer", txt2.count("Erlös") == 2 and "Umsatz" not in txt2, txt2[:120])
    # Jede einzelne Ersetzung ist ein Rückgängig-Schritt
    pg.click(".sl-stage", position={"x": 10, "y": 10}); pg.wait_for_timeout(200)
    pg.keyboard.press("Control+z"); pg.wait_for_timeout(400)
    txt3 = pg.inner_text("#sl-canvas")
    check("S-Ersetzen: Strg+Z nimmt die zweite Ersetzung zurück", txt3.count("Erlös") == 1 and txt3.count("Umsatz") == 1, txt3[:120])
    pg.keyboard.press("Control+z"); pg.wait_for_timeout(400)
    txt3b = pg.inner_text("#sl-canvas")
    check("S-Ersetzen: zweites Strg+Z stellt den Ursprungstext wieder her", txt3b.count("Umsatz") == 2 and "Erlös" not in txt3b, txt3b[:120])
    pg.keyboard.press("Control+Shift+z"); pg.wait_for_timeout(350)
    pg.keyboard.press("Control+Shift+z"); pg.wait_for_timeout(400)
    txt4 = pg.inner_text("#sl-canvas")
    check("S-Ersetzen: Strg+Umschalt+Z stellt die Ersetzungen wieder her", txt4.count("Erlös") == 2, txt4[:120])

    # Zweite Folie mit Treffer, 'Alle ersetzen' über Folien
    pg.click('[data-action="slides:find"]'); pg.wait_for_timeout(300)
    pg.keyboard.press("Escape"); pg.wait_for_timeout(250)
    pg.select_option("#sl-layout", "title_content") if pg.locator("#sl-layout option[value='title_content']").count() else None
    act(pg, "slides:slide:new", 400)
    o2 = sl_objs(pg)
    check("S-Folie 2 angelegt", len(o2) >= 1, o2)
    sl_edit(pg, o2[0]["id"], "Erlös Ausblick")
    pg.click(".sl-stage", position={"x": 10, "y": 10}); pg.wait_for_timeout(200)
    pg.keyboard.press("Control+h"); pg.wait_for_timeout(350)
    pg.fill("#sl-find-input", "Erlös"); pg.wait_for_timeout(100)
    pg.fill("#sl-replace-input", "Gewinn"); pg.wait_for_timeout(100)
    pg.click('[data-action="slides:replace-all"]'); pg.wait_for_timeout(600)
    ra = pg.inner_text("#sl-find-info")
    th = pg.locator(".sl-thumb-wrap").count()
    alltext = pg.evaluate("() => [...document.querySelectorAll('.sl-thumb-wrap')].map(e => e.innerText).join(' | ')")
    check("S-Alle ersetzen: 3 Treffer auf 2 Folien ersetzt", "3 Ersetzung(en)" in ra and th == 2 and alltext.count("Gewinn") == 3 and "Erlös" not in alltext, [ra, alltext[:160]])
    pg.click(".sl-stage", position={"x": 10, "y": 10}); pg.wait_for_timeout(150)
    pg.keyboard.press("Control+z"); pg.wait_for_timeout(400)
    alltext2 = pg.evaluate("() => [...document.querySelectorAll('.sl-thumb-wrap')].map(e => e.innerText).join(' | ')")
    check("S-Alle ersetzen: ein Strg+Z nimmt alle Ersetzungen zurück", alltext2.count("Erlös") == 3, alltext2[:160])
    # Esc schließt die Leiste
    pg.keyboard.press("Control+h"); pg.wait_for_timeout(350)
    pg.keyboard.press("Escape"); pg.wait_for_timeout(300)
    check("S-Suche: Esc schließt die Leiste, Markierung weg", pg.locator("#sl-find").count() == 0 and hl_text(pg) is None, pg.locator("#sl-find").count())
    # Zurück zu Folie 1, Titel markieren (Eigenschaften sichtbar)
    pg.click(".sl-thumb-wrap >> nth=0"); pg.wait_for_timeout(350)
    sl_select(pg, title_id)

    # Seitenleiste unter 820 px als Überlagerung
    pg.set_viewport_size({"width": 700, "height": 800}); pg.wait_for_timeout(500)
    def side(pg):
        return pg.evaluate("""() => {
          const w = document.querySelector('.sl-props-wrap'); const p = document.querySelector('.sl-props'); const t = document.querySelector('.sl-props-toggle'); const st = document.querySelector('#sl-stage'); const m = document.querySelector('.slides-main');
          const wr = w.getBoundingClientRect(), tr = t.getBoundingClientRect(), pr = p.getBoundingClientRect(), sr = st.getBoundingClientRect(), mr = m.getBoundingClientRect();
          return {wVis: wr.width > 0 && wr.height > 0, tVis: tr.width > 0 && tr.height > 0, tRight: Math.round(tr.right), tLeft: Math.round(tr.left),
                  pVis: getComputedStyle(p).display !== 'none', pLeft: Math.round(pr.left), pRight: Math.round(pr.right), pW: Math.round(pr.width), pTop: Math.round(pr.top), pBottom: Math.round(pr.bottom),
                  stageW: Math.round(sr.width), stageR: Math.round(sr.right), iw: innerWidth, ih: innerHeight, chev: document.querySelector('.sl-props-chev').textContent, items: p.querySelectorAll('input, select, button, .prop-row').length};
        }""")
    s0 = side(pg)
    check("S-700: Seitenleiste sichtbar als Überlagerung über der Bühne", s0["tVis"] and s0["pVis"] and s0["tLeft"] >= 0 and s0["tRight"] <= 700 and s0["pRight"] <= 700 and s0["pLeft"] >= 0 and s0["pW"] > 180 and s0["items"] > 3 and s0["chev"] == "›", s0)
    pg.screenshot(path=os.path.join(SHOTS, "m-slides-700-sidebar.png"))
    pg.set_viewport_size({"width": 480, "height": 800}); pg.wait_for_timeout(450)
    s480 = side(pg)
    check("S-480: Seitenleiste bleibt erreichbar und passt ins Fenster", s480["tVis"] and s480["tRight"] <= 480 and s480["pRight"] <= 480 and s480["pLeft"] >= 0 and s480["pW"] > 150, s480)
    pg.screenshot(path=os.path.join(SHOTS, "m-slides-480-sidebar.png"))
    pg.click(".sl-props-toggle"); pg.wait_for_timeout(350)
    sC = side(pg)
    check("S-480: Zuklappen blendet die Leiste aus, Knopf bleibt, Bühne gleich breit", not sC["pVis"] and sC["tVis"] and sC["chev"] == "‹" and abs(sC["stageW"] - s480["stageW"]) <= 1, [sC, s480["stageW"]])
    pg.click(".sl-props-toggle"); pg.wait_for_timeout(350)
    sO = side(pg)
    check("S-480: Aufklappen zeigt die Eigenschaften wieder", sO["pVis"] and sO["chev"] == "›" and sO["items"] > 3, sO)
    pg.set_viewport_size({"width": 1280, "height": 800}); pg.wait_for_timeout(400)
    sD = side(pg)
    check("S-1280: Seitenleiste wieder normale Spalte (nicht über der Bühne)", sD["pVis"] and sD["pLeft"] >= sD["stageR"] - 1, [sD["pLeft"], sD["stageR"]])
    print("errors slides:", errs[:3])
    summary("M Slides"); RESULTS.clear(); b.close()
