import sys, os, re, zipfile, json
sys.path.insert(0, ".tmp")
from k_common import *

PROBE = ".tmp/k-probe"
SHOTS = "shots"
os.makedirs(PROBE, exist_ok=True)
os.makedirs(SHOTS, exist_ok=True)

def act(pg, a, wait=200):
    pg.click(f'[data-action="{a}"]')
    pg.wait_for_timeout(wait)

def cell(pg, r, c):
    return pg.locator(f'[data-action="calc:cell:{r}:{c}"]').first

def bg(pg, r, c):
    return pg.evaluate("""(a) => { const e = document.querySelector(`[data-action="calc:cell:${a[0]}:${a[1]}"]`); return e ? getComputedStyle(e).backgroundColor : null; }""", [r, c])

def objs(pg):
    return pg.locator("#sl-canvas .sl-obj").count()

def sel_id(pg):
    return pg.evaluate("() => { const e = document.querySelector('#sl-canvas .sl-obj.selected'); return e ? +e.dataset.object : null; }")

def select_obj(pg, oid):
    pg.evaluate("""(oid) => {
      const e = document.querySelector(`#sl-canvas .sl-obj[data-object="${oid}"]`);
      const r = e.getBoundingClientRect();
      const x = r.left + r.width / 2, y = r.top + r.height / 2;
      const o = {bubbles: true, cancelable: true, clientX: x, clientY: y, button: 0};
      e.dispatchEvent(new MouseEvent('mousedown', Object.assign({buttons: 1}, o)));
      window.dispatchEvent(new MouseEvent('mouseup', o));
    }""", oid)
    pg.wait_for_timeout(200)

def last_obj_id(pg):
    return pg.evaluate("() => { const els = [...document.querySelectorAll('#sl-canvas .sl-obj')]; return els.length ? +els[els.length-1].dataset.object : null; }")

def zoom_state(pg):
    return pg.evaluate("""() => {
      const c = document.querySelector('#sl-canvas'); const r = c ? c.getBoundingClientRect() : {width: 0, height: 0};
      const lab = document.querySelector('#sb-zoom-val'); const sl = document.querySelector('#sb-zoom');
      const st = document.querySelector('#sl-stage');
      return {w: Math.round(r.width), h: Math.round(r.height), label: lab ? lab.textContent.trim() : '', slider: sl ? sl.value : '',
              stageSW: st ? st.scrollWidth : 0, stageCW: st ? st.clientWidth : 0};
    }""")

def layout(pg):
    return pg.evaluate("""() => {
      const iw = window.innerWidth, de = document.documentElement;
      const out = {sw: de.scrollWidth, iw, bsw: document.body.scrollWidth};
      const r = document.querySelector('.ribbon');
      if (r) {
        out.ribbonRight = Math.round(r.getBoundingClientRect().right);
        out.ribbonSW = r.scrollWidth; out.ribbonCW = r.clientWidth;
        const panel = r.querySelector('.ribbon-panel');
        const pr = panel ? panel.getBoundingClientRect() : null;
        const groups = [...r.querySelectorAll('.rgroup')].filter(e => e.offsetParent !== null);
        out.groups = groups.length;
        out.groupsOut = [];
        out.groupsClip = [];
        out.groupsNarrow = [];
        for (const g of groups) {
          const b = g.getBoundingClientRect();
          const lab = (g.querySelector('.rgroup-label') || {}).textContent || '?';
          if (b.right > iw + 0.5 || b.left < -0.5) out.groupsOut.push(lab);
          if (pr && (b.bottom > pr.bottom + 0.5 || b.top < pr.top - 0.5 || b.right > pr.right + 0.5)) out.groupsClip.push([lab, Math.round(b.bottom - pr.bottom), Math.round(b.right - pr.right)]);
          if (g.scrollWidth > g.clientWidth + 1) out.groupsNarrow.push([lab, g.scrollWidth, g.clientWidth]);
        }
        out.ribbonH = Math.round(r.getBoundingClientRect().height);
        // Einzelne sichtbare Knöpfe/Selects, die rechts über den Rand ragen
        out.poke = [...r.querySelectorAll('.rgroup:not([hidden]) button, .rgroup:not([hidden]) select, .rgroup:not([hidden]) input')]
          .filter(e => e.offsetParent !== null && e.getBoundingClientRect().width > 0)
          .filter(e => e.getBoundingClientRect().right > iw + 0.5).length;
        out.emptySel = [...r.querySelectorAll('.rgroup:not([hidden]) select')].filter(e => e.offsetParent !== null && e.clientWidth < 24).length;
      }
      const tabs = document.querySelector('.ribbon-tabs');
      if (tabs) {
        out.tabsSW = tabs.scrollWidth; out.tabsCW = tabs.clientWidth;
        const vis = [...tabs.querySelectorAll('.rtab')].filter(e => e.offsetParent !== null);
        out.tabsTotal = tabs.querySelectorAll('.rtab').length;
        out.tabsOut = vis.filter(e => { const b = e.getBoundingClientRect(); return b.right > iw + 0.5 || b.left < -0.5; }).map(e => e.textContent.trim());
        const tb = tabs.getBoundingClientRect();
        const p2 = r ? r.querySelector('.ribbon-panel') : null;
        if (p2) out.tabsOverlap = Math.round(p2.getBoundingClientRect().top - tb.bottom);
      }
      const tb = document.querySelector('.titlebar');
      if (tb) {
        const b = tb.getBoundingClientRect();
        out.tbH = Math.round(b.height); out.tbRight = Math.round(b.right); out.tbLeft = Math.round(b.left);
        out.tbKidsOut = [...tb.querySelectorAll('*')].filter(e => { const x = e.getBoundingClientRect(); return x.width > 0 && x.height > 0 && (x.right > iw + 0.5 || x.left < -0.5); }).map(e => String(e.className || e.tagName)).slice(0, 4);
        const wins = [...tb.querySelectorAll('.tb-winbtn')].map(e => Math.round(e.getBoundingClientRect().right));
        out.tbWinRight = wins.length ? Math.max(...wins) : -1;
      }
      return out;
    }""")

def layout_ok(L):
    return (L.get("sw", 0) <= L["iw"] and L.get("bsw", 0) <= L["iw"]
            and L.get("ribbonRight", 0) <= L["iw"] and L.get("ribbonSW", 0) <= L.get("ribbonCW", 0) + 1
            and not L.get("groupsOut") and not L.get("groupsClip") and not L.get("groupsNarrow")
            and L.get("tabsSW", 0) <= L.get("tabsCW", 0) + 1 and not L.get("tabsOut", [])
            and L.get("tabsOverlap", 0) >= -1
            and L.get("tbRight", 0) <= L["iw"] and not L.get("tbKidsOut") and (L.get("tbWinRight", 0) <= L["iw"])
            and L.get("poke", 0) == 0 and L.get("emptySel", 0) == 0)

def layout_detail(L):
    keys = ["sw", "iw", "bsw", "ribbonRight", "ribbonSW", "ribbonCW", "ribbonH", "groups", "groupsOut", "groupsClip", "groupsNarrow", "poke", "emptySel", "tabsSW", "tabsCW", "tabsOut", "tabsOverlap", "tbH", "tbKidsOut", "tbWinRight"]
    return {k: L.get(k) for k in keys if k in L}

with sync_playwright() as p:
    # ================================================================== Writer
    b, ctx, pg, errs = launch(p)
    home(pg); open_view(pg, "writer"); pg.wait_for_timeout(300)
    pg.screenshot(path=os.path.join(SHOTS, "l-writer-1280.png"))
    # --- Formatvorlagen-Galerie
    names = pg.eval_on_selector_all(".rstyles .style-name", "els => els.map(e => e.textContent.trim())")
    prevs = pg.eval_on_selector_all(".rstyles .style-prev .style-aa", "els => els.map(e => e.textContent.trim())")
    check("W-Galerie: 5 Karten mit Vorschau 'Aa' und Namen", len(names) == 5 and all(x == "Aa" for x in prevs) and names == ["Normal", "Titel", "Überschrift 1", "Überschrift 2", "Zitat"], [names, prevs])
    rib_cls = pg.evaluate("() => document.querySelector('.ribbon').className")
    check("W-Galerie: passt bei 1280 px ohne Abschneiden in das Menüband", rib_cls == "ribbon", rib_cls)
    check("W-Galerie: keine alten .rchip-Schaltflächen mehr", pg.locator("#ribbon .rchip").count() == 0, pg.locator("#ribbon .rchip").count())
    pg.click(".w-p"); pg.keyboard.press("Control+Home"); pg.wait_for_timeout(150)
    PJS = "() => { const p = [...document.querySelectorAll('#w-page .w-p')].find(e => e.textContent.includes('Willkommen')); const s = p ? (p.querySelector('span') || p) : null; return s ? [parseFloat(getComputedStyle(s).fontSize), p.dataset.style || ''] : [-1, '']; }"
    fs0 = pg.evaluate(PJS)
    pg.click('.style-card[data-action="writer:style:h1"]'); pg.wait_for_timeout(400)
    fs1 = pg.evaluate(PJS)
    active = pg.eval_on_selector_all(".style-card.active", "els => els.map(e => e.dataset.action)")
    check("W-Galerie: Klick wendet 'Überschrift 1' an, Karte ist markiert", fs0[0] > 30 and abs(fs1[0] - 24.0) <= 0.6 and fs1[1] == "h1" and "writer:style:h1" in active, [fs0, fs1, active])
    pg.click('.style-card[data-action="writer:style:normal"]'); pg.wait_for_timeout(350)
    fs2 = pg.evaluate(PJS)
    active2 = pg.eval_on_selector_all(".style-card.active", "els => els.map(e => e.dataset.action)")
    check("W-Galerie: 'Normal' stellt den Absatz wieder um, Karte markiert", fs2[0] < 16 and fs2[1] in ("", "normal") and "writer:style:normal" in active2, [fs2, active2])
    # --- senkrechtes Lineal
    vr = pg.evaluate("""() => {
      const r = document.querySelector('#w-vruler'), p = document.querySelector('#w-page');
      if (!r || !p) return null;
      const rr = r.getBoundingClientRect(), pr = p.getBoundingClientRect();
      const top = r.querySelector('.w-vband.top'), bot = r.querySelector('.w-vband.bottom');
      const marks = [...r.querySelectorAll('.w-vmark')].map(m => Math.round(m.getBoundingClientRect().top - rr.top + 5));
      return {rh: rr.height, ph: pr.height, rLeft: rr.left, rRight: rr.right, pLeft: pr.left, pTop: pr.top, rTop: rr.top,
              topH: top ? top.getBoundingClientRect().height : -1, botH: bot ? bot.getBoundingClientRect().height : -1,
              marks, title: r.title, bg: top ? getComputedStyle(top).backgroundColor : ''};
    }""")
    check("W-Lineal: senkrecht links neben der Seite, so hoch wie die Seite", vr is not None and vr["rRight"] <= vr["pLeft"] + 0.5 and abs(vr["rh"] - vr["ph"]) <= 1.0 and abs(vr["rTop"] - vr["pTop"]) <= 1.0 and vr["rLeft"] >= 0, vr)
    check("W-Lineal: graue Randbänder oben/unten, Marken am Textbereich (oben und unten)", vr is not None and vr["topH"] > 40 and vr["topH"] == vr["botH"] and vr["bg"] == "rgb(227, 225, 223)" and len(vr["marks"]) == 2 and abs(vr["marks"][0] - vr["topH"]) <= 2 and abs(vr["marks"][1] - (vr["rh"] - vr["botH"])) <= 2, vr)
    # --- Suchen und Ersetzen
    pg.keyboard.press("Control+h"); pg.wait_for_timeout(350)
    check("W-Strg+H öffnet eigene Suchleiste mit Feldern", pg.locator("#w-find").count() == 1 and pg.locator("#w-find-input").count() == 1 and pg.locator("#w-replace-input").count() == 1, pg.locator("#w-find").count())
    hint = pg.inner_text(".w-find-hint")
    check("W-Hinweis: nennt Strg+H, Strg+F (Browser) und Esc", "Strg+H" in hint and "Strg+F" in hint and "Seitensuche" in hint and "Esc" in hint, hint[:160])
    def ptext():
        return pg.evaluate("() => document.querySelector('#w-page').innerText")
    def cnt(word):
        return len(re.findall(word, ptext()))
    def hit_marked():
        return pg.evaluate("() => !!(window.CSS && CSS.highlights && CSS.highlights.has('so-find'))")
    pg.fill("#w-find-input", "Datei"); pg.wait_for_timeout(120)
    pg.keyboard.press("Enter"); pg.wait_for_timeout(400)
    info1 = pg.inner_text("#w-find-info")
    m = re.search(r"Treffer (\d+) von (\d+)", info1)
    total = int(m.group(2)) if m else 0
    ae = pg.evaluate("() => document.activeElement.id")
    check("W-Suche: Enter springt zum ersten Treffer, hebt ihn hervor, Feld bleibt aktiv", m is not None and m.group(1) == "1" and total == 4 and hit_marked() and ae == "w-find-input", [info1, hit_marked(), ae])
    pg.keyboard.press("Enter"); pg.wait_for_timeout(350)
    info2 = pg.inner_text("#w-find-info")
    check("W-Suche: Enter sucht weiter (Treffer 2 von 4)", info2 == "Treffer 2 von 4" and hit_marked(), info2)
    pg.screenshot(path=os.path.join(SHOTS, "l-writer-find.png"))
    # Einzelnes Ersetzen
    pg.fill("#w-replace-input", "Unterlage"); pg.wait_for_timeout(120)
    pg.click('[data-action="writer:replace-one"]'); pg.wait_for_timeout(450)
    a1 = [cnt("Unterlage"), cnt("Datei"), pg.inner_text("#w-find-info")]
    check("W-Ersetzen: 'Ersetzen' ersetzt den Treffer und springt zum nächsten", a1[0] == 1 and a1[1] == total - 1 and a1[2] == "Treffer 2 von 3", a1)
    pg.click('[data-action="writer:replace-one"]'); pg.wait_for_timeout(450)
    a2 = [cnt("Unterlage"), cnt("Datei")]
    check("W-Ersetzen: zweiter Klick ersetzt den nächsten Treffer", a2[0] == 2 and a2[1] == total - 2, a2)
    pg.click('[data-action="writer:replace-all"]'); pg.wait_for_timeout(550)
    a3 = [cnt("Unterlage"), cnt("Datei"), toast(pg)]
    check("W-Ersetzen: 'Alle ersetzen' ersetzt alle übrigen Treffer", a3[0] == total and a3[1] == 0 and "Ersetzung" in a3[2] and not hit_marked(), a3)
    pg.click("#w-page"); pg.keyboard.press("Control+z"); pg.wait_for_timeout(450)
    check("W-Ersetzen: Strg+Z nimmt 'Alle ersetzen' als einen Schritt zurück", cnt("Datei") == total - 2 and cnt("Unterlage") == 2 and not hit_marked(), [cnt("Datei"), cnt("Unterlage"), hit_marked()])
    pg.keyboard.press("Control+z"); pg.wait_for_timeout(350); pg.keyboard.press("Control+z"); pg.wait_for_timeout(350)
    check("W-Ersetzen: weitere Strg+Z stellen den Originaltext wieder her", cnt("Datei") == total and cnt("Unterlage") == 0, [cnt("Datei"), cnt("Unterlage")])
    # Groß/Klein
    pg.focus("#w-find-input")
    pg.fill("#w-find-input", "strudeloffice"); pg.keyboard.press("Enter"); pg.wait_for_timeout(350)
    i_case = pg.inner_text("#w-find-info")
    pg.check("#w-find-case"); pg.wait_for_timeout(100)
    pg.click('[data-action="writer:find-next"]'); pg.wait_for_timeout(350)
    i_case2 = pg.inner_text("#w-find-info")
    pg.uncheck("#w-find-case"); pg.wait_for_timeout(100)
    check("W-Suche: 'Groß/Klein' beachtet die Schreibweise", "Treffer 1 von" in i_case and "0 Treffer" in i_case2, [i_case, i_case2])
    # Esc schließt, Fokus zurück im Dokument
    pg.focus("#w-find-input"); pg.keyboard.press("Escape"); pg.wait_for_timeout(300)
    ae = pg.evaluate("() => document.activeElement ? document.activeElement.id : ''")
    check("W-Suche: Esc schließt die Leiste, Schreibzeiger wieder im Dokument", pg.locator("#w-find").count() == 0 and ae in ("w-page", ""), [pg.locator("#w-find").count(), ae])
    # Strg+F öffnet die eigene Leiste
    pg.keyboard.press("Control+f"); pg.wait_for_timeout(350)
    check("W-Strg+F öffnet die eigene Suchleiste", pg.locator("#w-find").count() == 1, pg.locator("#w-find").count())
    pg.focus("#w-find-input"); pg.keyboard.press("Escape"); pg.wait_for_timeout(250)
    # Knopf im Menüband (Start → Bearbeiten)
    act(pg, "writer:find", 350)
    check("W-Knopf 'Suchen' im Menüband öffnet die Leiste", pg.locator("#w-find").count() == 1, pg.locator("#w-find").count())
    pg.click('[data-action="writer:find-close"]'); pg.wait_for_timeout(250)
    check("W-Suche: ✕ schließt die Leiste", pg.locator("#w-find").count() == 0, pg.locator("#w-find").count())
    # Lineal-Schalter (Ansicht) blendet es aus/ein
    pg.keyboard.press("Control+Home"); pg.wait_for_timeout(100)
    print("errors writer-L:", errs)
    summary("L Writer"); RESULTS.clear(); b.close()

    # ================================================================== Calc
    b, ctx, pg, errs = launch(p)
    home(pg); open_view(pg, "calc"); pg.wait_for_timeout(500)
    has_btn = pg.locator('[data-action="calc:cf"]').count() == 1 and pg.locator('[data-action="calc:cf"]').is_visible()
    check("C-Menüband: Knopf 'Bedingte Formatierung' sichtbar", has_btn, pg.locator('[data-action="calc:cf"]').count())
    if not has_btn:
        # ggf. in "Weitere Formate" – dann Tab 'Start' prüfen
        print("Calc ribbon groups:", pg.eval_on_selector_all("#ribbon .rgroup-label", "els => els.map(e => e.textContent)"))
    # Bereich B4:B8 markieren
    cell(pg, 4, 2).click(); pg.wait_for_timeout(80)
    for _ in range(4):
        pg.keyboard.press("Shift+ArrowDown"); pg.wait_for_timeout(40)
    nb = pg.input_value("#calc-namebox")
    act(pg, "calc:cf", 350)
    check("C-CF: Dialog offen, Auswahl B4:B8", pg.locator("#cf-dialog").count() == 1 and "B4:B8" in pg.inner_text("#cf-dialog .cf-sub"), [nb, pg.locator("#cf-dialog .cf-sub").inner_text() if pg.locator("#cf-dialog .cf-sub").count() else ""])
    # Regel 1: Zellwert größer als 15000, Füllung hellrot
    pg.select_option("#cf-kind", "greaterThan"); pg.wait_for_timeout(150)
    check("C-CF: Modus 'Wert' zeigt Wert + Füll-/Schriftfarbe", pg.locator("#cf-val").is_visible() and pg.locator("#cf-fill").is_visible() and pg.locator("#cf-color").is_visible() and not pg.locator("#cf-low").is_visible(), "")
    pg.fill("#cf-val", "15000")
    pg.locator("#cf-fill").evaluate("(e) => { e.value = '#ffc7ce'; e.dispatchEvent(new Event('input', {bubbles:true})); e.dispatchEvent(new Event('change', {bubbles:true})); }")
    pg.locator("#cf-color").evaluate("(e) => { e.value = '#9c0006'; e.dispatchEvent(new Event('input', {bubbles:true})); e.dispatchEvent(new Event('change', {bubbles:true})); }")
    pg.click('[data-action="calc:cf:add"]'); pg.wait_for_timeout(450)
    items = pg.locator("#cf-dialog .cf-item").count()
    desc0 = pg.inner_text("#cf-dialog .cf-item .cf-desc") if items else ""
    check("C-CF: Regel 'größer als' angelegt (Liste + Toast)", items == 1 and "größer als 15000" in desc0 and "hinzugefügt" in toast(pg), [items, desc0, toast(pg)])
    # Falsche Eingabe wird abgefangen
    pg.fill("#cf-val", "abc"); pg.click('[data-action="calc:cf:add"]'); pg.wait_for_timeout(300)
    check("C-CF: ungültiger Wert wird mit Hinweis abgelehnt", pg.locator("#cf-dialog .cf-item").count() == 1 and "Zahl" in toast(pg), toast(pg))
    pg.fill("#cf-val", "15000")
    pg.click('[data-action="calc:cf:close"]'); pg.wait_for_timeout(300)
    check("C-CF: Zellen B5/B6 eingefärbt, B4 nicht", bg(pg, 5, 2) == "rgb(255, 199, 206)" and bg(pg, 6, 2) == "rgb(255, 199, 206)" and bg(pg, 4, 2) != "rgb(255, 199, 206)", [bg(pg, 4, 2), bg(pg, 5, 2), bg(pg, 6, 2)])
    # Regel 2: Text enthält "Okt"
    cell(pg, 4, 1).click(); pg.keyboard.press("Shift+ArrowDown"); pg.keyboard.press("Shift+ArrowDown"); pg.wait_for_timeout(100)
    act(pg, "calc:cf", 350)
    pg.select_option("#cf-kind", "containsText"); pg.wait_for_timeout(150)
    check("C-CF: Modus 'Text' zeigt Textfeld + Farben, kein Farbskala-Feld", pg.locator("#cf-val").is_visible() and pg.locator("#cf-fill").is_visible() and not pg.locator("#cf-low").is_visible() and not pg.locator("#cf-val2").is_visible(), "")
    pg.fill("#cf-val", "Okt")
    pg.locator("#cf-fill").evaluate("(e) => { e.value = '#ddebf7'; e.dispatchEvent(new Event('input', {bubbles:true})); e.dispatchEvent(new Event('change', {bubbles:true})); }")
    pg.click('[data-action="calc:cf:add"]'); pg.wait_for_timeout(450)
    descs = pg.eval_on_selector_all("#cf-dialog .cf-item .cf-desc", "els => els.map(e => e.textContent)")
    check("C-CF: Regel 'Text enthält' angelegt", len(descs) == 2 and "enthält" in descs[1] and "Okt" in descs[1] and "A4:A6" in descs[1], descs)
    pg.click('[data-action="calc:cf:close"]'); pg.wait_for_timeout(300)
    check("C-CF: A4 eingefärbt, A5 nicht", bg(pg, 4, 1) == "rgb(221, 235, 247)" and bg(pg, 5, 1) != "rgb(221, 235, 247)", [bg(pg, 4, 1), bg(pg, 5, 1)])
    # Regel 3: Farbskala auf D4:D6
    cell(pg, 4, 4).click(); pg.keyboard.press("Shift+ArrowDown"); pg.keyboard.press("Shift+ArrowDown"); pg.wait_for_timeout(100)
    act(pg, "calc:cf", 350)
    pg.select_option("#cf-kind", "colorScale"); pg.wait_for_timeout(150)
    check("C-CF: Modus 'Farbskala' zeigt nur die drei Farbfelder", pg.locator("#cf-low").is_visible() and pg.locator("#cf-mid").is_visible() and pg.locator("#cf-high").is_visible() and not pg.locator("#cf-val").is_visible() and not pg.locator("#cf-fill").is_visible(), "")
    pg.click('[data-action="calc:cf:add"]'); pg.wait_for_timeout(450)
    descs = pg.eval_on_selector_all("#cf-dialog .cf-item .cf-desc", "els => els.map(e => e.textContent)")
    check("C-CF: Farbskala-Regel angelegt", len(descs) == 3 and "Farbskala" in descs[2] and "D4:D6" in descs[2], descs)
    pg.screenshot(path=os.path.join(SHOTS, "l-calc-cf-dialog.png"))
    pg.click('[data-action="calc:cf:close"]'); pg.wait_for_timeout(300)
    d_bgs = [bg(pg, r, 4) for r in (4, 5, 6)]
    check("C-CF: Farbskala färbt D4:D6 unterschiedlich (3 Stufen)", len(set(d_bgs)) == 3 and all(b not in ("rgba(0, 0, 0, 0)", "rgb(255, 255, 255)") for b in d_bgs), d_bgs)
    pg.screenshot(path=os.path.join(SHOTS, "l-calc-cf-rules.png"))
    # Bearbeiten: Regel 0 von 15000 auf 18000 ändern
    act(pg, "calc:cf", 350)
    pg.click('[data-action="calc:cf:edit:0"]'); pg.wait_for_timeout(300)
    ed = pg.evaluate("""() => ({val: document.querySelector('#cf-val').value, kind: document.querySelector('#cf-kind').value, save: !!document.querySelector('[data-action="calc:cf:save"]'), active: document.querySelectorAll('#cf-dialog .cf-item.active').length})""")
    check("C-CF: 'Bearbeiten' füllt das Formular und zeigt 'Änderung übernehmen'", ed["val"] == "15000" and ed["kind"] == "greaterThan" and ed["save"] and ed["active"] == 1, ed)
    pg.fill("#cf-val", "18000")
    pg.click('[data-action="calc:cf:save"]'); pg.wait_for_timeout(450)
    descs = pg.eval_on_selector_all("#cf-dialog .cf-item .cf-desc", "els => els.map(e => e.textContent)")
    pg.click('[data-action="calc:cf:close"]'); pg.wait_for_timeout(350)
    check("C-CF: Änderung übernommen (Liste + Zellen)", len(descs) == 3 and "größer als 18000" in descs[0] and "geändert" in toast(pg) and bg(pg, 5, 2) != "rgb(255, 199, 206)" and bg(pg, 6, 2) == "rgb(255, 199, 206)", [descs, toast(pg), bg(pg, 5, 2), bg(pg, 6, 2)])
    # Löschen: Regel 1 (Text enthält)
    act(pg, "calc:cf", 350)
    pg.click('[data-action="calc:cf:del:1"]'); pg.wait_for_timeout(450)
    descs = pg.eval_on_selector_all("#cf-dialog .cf-item .cf-desc", "els => els.map(e => e.textContent)")
    check("C-CF: 'Löschen' entfernt die Regel (Liste)", len(descs) == 2 and all("enthält" not in d for d in descs) and "gelöscht" in toast(pg), [descs, toast(pg)])
    # Rückgängig mit offenem Dialog
    pg.keyboard.press("Control+z"); pg.wait_for_timeout(450)
    descs_u = pg.eval_on_selector_all("#cf-dialog .cf-item .cf-desc", "els => els.map(e => e.textContent)")
    pg.keyboard.press("Control+y"); pg.wait_for_timeout(450)
    descs_r = pg.eval_on_selector_all("#cf-dialog .cf-item .cf-desc", "els => els.map(e => e.textContent)")
    check("C-CF: Strg+Z / Strg+Y stellt Regel wieder her bzw. löscht erneut", len(descs_u) == 3 and len(descs_r) == 2, [len(descs_u), len(descs_r)])
    pg.click('[data-action="calc:cf:close"]'); pg.wait_for_timeout(300)
    check("C-CF: A4 nach dem Löschen wieder ohne Füllung", bg(pg, 4, 1) != "rgb(221, 235, 247)", bg(pg, 4, 1))
    # Text-Regel erneut anlegen (für den Export)
    cell(pg, 4, 1).click(); pg.keyboard.press("Shift+ArrowDown"); pg.keyboard.press("Shift+ArrowDown"); pg.wait_for_timeout(100)
    act(pg, "calc:cf", 350)
    pg.select_option("#cf-kind", "containsText"); pg.wait_for_timeout(150)
    pg.fill("#cf-val", "Nov")
    pg.locator("#cf-fill").evaluate("(e) => { e.value = '#ddebf7'; e.dispatchEvent(new Event('input', {bubbles:true})); e.dispatchEvent(new Event('change', {bubbles:true})); }")
    pg.locator("#cf-bold").check()
    pg.click('[data-action="calc:cf:add"]'); pg.wait_for_timeout(450)
    descs = pg.eval_on_selector_all("#cf-dialog .cf-item .cf-desc", "els => els.map(e => e.textContent)")
    check("C-CF: dritte Regel (Text enthält 'Nov', fett)", len(descs) == 3 and "Nov" in descs[2] and "fett" in descs[2], descs)
    pg.click('[data-action="calc:cf:close"]'); pg.wait_for_timeout(300)
    # Export
    try:
        xpath = save_download(pg, "Control+s")
        z = zipfile.ZipFile(xpath)
        names_z = z.namelist()
        sheet_xml = z.read("xl/worksheets/sheet1.xml").decode("utf-8")
        styles_xml = z.read("xl/styles.xml").decode("utf-8") if "xl/styles.xml" in names_z else ""
        has_cf = "conditionalFormatting" in sheet_xml
        has_gt = 'operator="greaterThan"' in sheet_xml and "<formula>18000</formula>" in sheet_xml
        has_scale = "<colorScale>" in sheet_xml and "63BE7B" in sheet_xml.upper()
        has_text = 'type="containsText"' in sheet_xml and "Nov" in sheet_xml and "SEARCH(" in sheet_xml
        has_dxf = "DDEBF7" in styles_xml.upper() and "FFC7CE" in styles_xml.upper()
        check("C-CF-Export: .xlsx enthält Zellwert-, Farbskala- und Text-Regel", has_cf and has_gt and has_scale and has_text and has_dxf, [xpath, has_cf, has_gt, has_scale, has_text, has_dxf])
    except Exception as e:
        xpath = None
        check("C-CF-Export: .xlsx enthält Zellwert-, Farbskala- und Text-Regel", False, str(e)[:120])
    # Neu importieren
    if xpath and os.path.exists(xpath):
        pg.set_input_files("#file-input", xpath); pg.wait_for_timeout(1200)
        cell(pg, 1, 1).click(); pg.wait_for_timeout(100)
        act(pg, "calc:cf", 400)
        descs = pg.eval_on_selector_all("#cf-dialog .cf-item .cf-desc", "els => els.map(e => e.textContent)")
        pg.click('[data-action="calc:cf:close"]'); pg.wait_for_timeout(300)
        check("C-CF-Import: Regeln aus der exportierten Datei kommen zurück", len(descs) == 3 and any("18000" in d for d in descs) and any("Farbskala" in d for d in descs) and any("Nov" in d for d in descs), descs)
        check("C-CF-Import: Farben wirken wieder (B6 rot, D4:D6 Skala, A5 blau)", bg(pg, 6, 2) == "rgb(255, 199, 206)" and len(set(bg(pg, r, 4) for r in (4, 5, 6))) == 3 and bg(pg, 5, 1) == "rgb(221, 235, 247)", [bg(pg, 6, 2), [bg(pg, r, 4) for r in (4, 5, 6)], bg(pg, 5, 1)])
    print("errors calc-L:", errs)
    summary("L Calc"); RESULTS.clear(); b.close()

    # ================================================================== Slides
    b, ctx, pg, errs = launch(p)
    home(pg); open_view(pg, "slides"); pg.wait_for_timeout(450)
    pg.screenshot(path=os.path.join(SHOTS, "l-slides-1280.png"))
    groups = pg.eval_on_selector_all(".ribbon .rgroup-label", "els => els.map(e => e.textContent.trim())")
    check("S-Start: Gruppen 'Zwischenablage' und 'Bearbeiten' vorhanden", "Zwischenablage" in groups and "Bearbeiten" in groups, groups)
    vis = {a: pg.locator(f'.ribbon [data-action="slides:{a}"]').count() > 0 and pg.locator(f'.ribbon [data-action="slides:{a}"]').first.is_visible() for a in ["copy", "cut", "paste", "undo", "redo"]}
    check("S-Start: Knöpfe Kopieren, Ausschneiden, Einfügen, Rückgängig, Wiederholen sichtbar", all(vis.values()), vis)
    # nichts markiert
    pg.locator("#sl-stage").click(position={"x": 8, "y": 8}); pg.wait_for_timeout(250)
    sid0 = sel_id(pg)
    act(pg, "slides:copy", 250)
    t_copy0 = toast(pg)
    check("S-Kopieren ohne Auswahl: Hinweis statt Fehler", sid0 is None and "Objekt" in t_copy0, [sid0, t_copy0])
    act(pg, "slides:paste", 250)
    t_paste0 = toast(pg)
    check("S-Einfügen mit leerer Zwischenablage: Hinweis", "Zwischenablage" in t_paste0 and "leer" in t_paste0, t_paste0)
    # Form einfügen, kopieren, einfügen, ausschneiden, rückgängig, wiederholen
    n0 = objs(pg)
    act(pg, "slides:shape:rect", 300)
    oid = sel_id(pg); n1 = objs(pg)
    act(pg, "slides:copy", 250); t_copy = toast(pg)
    check("S-Kopieren: Form kopiert (Toast)", n1 == n0 + 1 and oid is not None and "kopiert" in t_copy, [n0, n1, oid, t_copy])
    act(pg, "slides:paste", 350); n2 = objs(pg); sid2 = sel_id(pg)
    check("S-Einfügen: kopierte Form liegt auf der Folie", n2 == n1 + 1 and sid2 is not None and sid2 != oid, [n1, n2, oid, sid2])
    if sid2 is None:
        select_obj(pg, last_obj_id(pg)); sid2 = sel_id(pg)
    act(pg, "slides:cut", 350); n3 = objs(pg); t_cut = toast(pg)
    check("S-Ausschneiden: Form entfernt, Toast", n3 == n2 - 1 and "ausgeschnitten" in t_cut, [n2, n3, t_cut])
    act(pg, "slides:paste", 350); n4 = objs(pg)
    act(pg, "slides:undo", 350); n5 = objs(pg)
    act(pg, "slides:redo", 350); n6 = objs(pg)
    check("S-Rückgängig / Wiederholen über die Menüband-Knöpfe", n4 == n3 + 1 and n5 == n4 - 1 and n6 == n4, [n3, n4, n5, n6])
    # Zoomregler
    z0 = zoom_state(pg)
    check("S-Zoom: Regler in der Statuszeile, Start 100 %", z0["slider"] == "100" and z0["label"].endswith("%") and z0["w"] > 200, z0)
    act(pg, "slides:zoom-in", 250); z1 = zoom_state(pg)
    check("S-Zoom: '+' vergrößert (110 %, Bühne wächst)", z1["slider"] == "110" and z1["w"] > z0["w"] * 1.06 and z1["label"] != z0["label"], [z0, z1])
    act(pg, "slides:zoom-in", 250); act(pg, "slides:zoom-out", 250); z2 = zoom_state(pg)
    check("S-Zoom: '−' verkleinert wieder auf 110 %", z2["slider"] == "110" and abs(z2["w"] - z1["w"]) <= 2, z2)
    pg.locator("#sb-zoom").evaluate("(e) => { e.value = '160'; e.dispatchEvent(new Event('input', {bubbles:true})); e.dispatchEvent(new Event('change', {bubbles:true})); }")
    pg.wait_for_timeout(350); z3 = zoom_state(pg)
    check("S-Zoom: Regler auf 160 % ziehen vergrößert die Bühne und macht sie scrollbar", z3["slider"] == "160" and abs(z3["w"] - z0["w"] * 1.6) <= 4 and z3["stageSW"] > z3["stageCW"] and z3["h"] > z0["h"], [z0, z3])
    pg.screenshot(path=os.path.join(SHOTS, "l-slides-zoom.png"))
    for _ in range(6):
        pg.click('[data-action="slides:zoom-out"]'); pg.wait_for_timeout(70)
    pg.wait_for_timeout(250); z4 = zoom_state(pg)
    check("S-Zoom: '−' bis 100 % stellt die Passform wieder her", z4["slider"] == "100" and abs(z4["w"] - z0["w"]) <= 2 and z4["label"] == z0["label"], [z0, z4])
    # Seitenleiste
    p_open = pg.evaluate("() => { const p = document.querySelector('#sl-props'); const r = p ? p.getBoundingClientRect() : null; return {vis: !!p && p.offsetParent !== null, w: r ? Math.round(r.width) : 0, chev: (document.querySelector('.sl-props-chev')||{}).textContent||'', sb: !![...document.querySelectorAll('.statusbar [data-action=\"slides:sidebar\"]')].find(e => e.classList.contains('active')), stageW: document.querySelector('#sl-stage').clientWidth}; }")
    check("S-Seitenleiste: offen, Chevron ›, Statusknopf aktiv", p_open["vis"] and p_open["w"] > 180 and p_open["chev"] == "›" and p_open["sb"], p_open)
    pg.click(".sl-props-toggle"); pg.wait_for_timeout(350)
    p_c = pg.evaluate("() => { const p = document.querySelector('#sl-props'); const r = p ? p.getBoundingClientRect() : null; const t = document.querySelector('.sl-props-toggle').getBoundingClientRect(); return {vis: !!p && p.offsetParent !== null && r.width > 0, w: r ? Math.round(r.width) : 0, chev: (document.querySelector('.sl-props-chev')||{}).textContent||'', btnVis: t.width > 4 && t.right <= window.innerWidth, sb: !![...document.querySelectorAll('.statusbar [data-action=\"slides:sidebar\"]')].find(e => e.classList.contains('active')), stageW: document.querySelector('#sl-stage').clientWidth}; }")
    check("S-Seitenleiste: Klick auf › klappt sie zu, Bühne wird breiter, Knopf bleibt", (not p_c["vis"]) and p_c["chev"] == "‹" and p_c["btnVis"] and not p_c["sb"] and p_c["stageW"] > p_open["stageW"] + 180, [p_open, p_c])
    pg.screenshot(path=os.path.join(SHOTS, "l-slides-sidebar.png"))
    pg.click('.statusbar [data-action="slides:sidebar"]'); pg.wait_for_timeout(350)
    p_o2 = pg.evaluate("() => { const p = document.querySelector('#sl-props'); return {vis: !!p && p.offsetParent !== null, chev: (document.querySelector('.sl-props-chev')||{}).textContent||'', items: p ? p.querySelectorAll('input,select,button').length : 0}; }")
    check("S-Seitenleiste: Statusknopf klappt sie wieder auf (Eigenschaften da)", p_o2["vis"] and p_o2["chev"] == "›" and p_o2["items"] > 3, p_o2)
    # Titelleiste
    tb = pg.evaluate("""() => {
      const t = document.querySelector('.titlebar'); if (!t) return null;
      const r = t.getBoundingClientRect();
      const titleEl = t.querySelector('.tb-title'); const apps = t.querySelector('.tb-apps');
      return {h: r.height, top: r.top, left: r.left, right: r.right, logo: !!t.querySelector('.tb-logo img'), brand: apps ? apps.querySelector('.tb-brand').textContent : '', app: apps ? apps.querySelector('.tb-appname').textContent : '', title: titleEl ? titleEl.textContent : '', titleAction: titleEl ? titleEl.dataset.action : '', btns: [...t.querySelectorAll('.tb-winbtn')].map(e => e.dataset.action), saved: !!t.querySelector('.tb-saved'), oldTopbar: document.querySelectorAll('.topbar').length, txt: t.innerText.replace(/\\s+/g, ' ')};
    }""")
    check("T-Titelleiste: schmal (34 px) ganz oben mit Logo, StrudelOffice, App-Name, Dateiname", tb is not None and abs(tb["h"] - 34) <= 1 and tb["top"] == 0 and tb["left"] == 0 and tb["right"] == 1280 and tb["logo"] and tb["brand"] == "StrudelOffice" and tb["app"] == "Slides" and tb["title"].strip() != "" and tb["oldTopbar"] == 0, tb)
    check("T-Titelleiste: 3 Fensterknöpfe + Dateiname klickbar (Umbenennen)", tb is not None and tb["btns"] == ["win:min", "win:max", "win:close"] and tb["titleAction"] == "app:rename", tb["btns"] if tb else None)
    pg.click('[data-action="win:max"]'); pg.wait_for_timeout(200); t_max = toast(pg)
    pg.click('[data-action="win:close"]'); pg.wait_for_timeout(200); t_close = toast(pg)
    pg.click('[data-action="win:min"]'); pg.wait_for_timeout(200); t_min = toast(pg)
    check("T-Fensterknöpfe sind Attrappen mit ehrlichem Hinweis", "Attrappe" in t_max and "Attrappe" in t_close and "Attrappe" in t_min and "Browser" in t_close, [t_min[:40], t_max[:40], t_close[:60]])
    t_html = pg.inner_text(".titlebar")
    pg.click('[data-action="app:rename"]'); pg.wait_for_timeout(250)
    has_rename = pg.locator("#modal-input").count() == 1
    if has_rename:
        pg.locator("#modal-input").evaluate("(e) => e.blur()")
        pg.click('[data-action="modal:cancel"]'); pg.wait_for_timeout(200)
    check("T-Dateiname lässt sich über die Titelleiste umbenennen", has_rename, t_html[:80])
    # Titelleiste in Writer/Calc/Start
    for v, app in (("writer", "Writer"), ("calc", "Calc")):
        home(pg); open_view(pg, v); pg.wait_for_timeout(350)
        t = pg.evaluate("() => { const t = document.querySelector('.titlebar'); const a = t.querySelector('.tb-appname'); return {h: Math.round(t.getBoundingClientRect().height), app: a ? a.textContent : '', launch: !!t.querySelector('.tb-launcher'), title: (t.querySelector('.tb-title')||{}).textContent||'', btns: t.querySelectorAll('.tb-winbtn').length}; }")
        check(f"T-Titelleiste in {app}: 34 px, Logo, Dateiname, 3 Knöpfe", t["h"] == 34 and t["app"] == app and t["launch"] and t["title"].strip() != "" and t["btns"] == 3, t)
    home(pg); pg.wait_for_timeout(300)
    th = pg.evaluate("() => { const t = document.querySelector('.titlebar'); return t ? {h: Math.round(t.getBoundingClientRect().height), brand: t.querySelector('.tb-brand').textContent, app: (t.querySelector('.tb-appname')||{}).textContent||'', launch: !!t.querySelector('.tb-launcher'), btns: t.querySelectorAll('.tb-winbtn').length} : null; }")
    check("T-Titelleiste auf der Startseite: 34 px, ohne Launcher", th is not None and th["h"] == 34 and th["brand"] == "StrudelOffice" and th["app"] == "Start" and not th["launch"] and th["btns"] == 3, th)
    allhtml = pg.content().lower()
    check("T-Keine Microsoft-Namen oder -Logos im Fenster", "microsoft" not in allhtml and "office 365" not in allhtml and "ms-office" not in allhtml, "")
    print("errors slides-L:", errs)
    summary("L Slides"); RESULTS.clear(); b.close()

    # ================================================================== Breiten
    for w in (320, 480, 640, 800, 1280):
        b, ctx, pg, errs = launch(p, width=w, height=760)
        home(pg); pg.wait_for_timeout(350)
        Lh = layout(pg); pg.screenshot(path=os.path.join(SHOTS, f"l-home-{w}.png"))
        check(f"B-{w}: Startseite ohne Überlauf, Titelleiste passt", layout_ok(Lh), layout_detail(Lh))
        for view in ("writer", "calc", "slides"):
            open_view(pg, view); pg.wait_for_timeout(650)
            if view == "writer":
                pg.click(".w-p"); pg.wait_for_timeout(120)
            if view == "calc":
                pg.wait_for_timeout(350)
            if view == "slides":
                pg.wait_for_timeout(350)
            L = layout(pg)
            pg.evaluate("() => { const sc = document.querySelector('.w-scroll'); if (sc) sc.scrollLeft = 0; }"); pg.wait_for_timeout(150)
            pg.screenshot(path=os.path.join(SHOTS, f"l-{view}-{w}.png"))
            extra = {}
            if view == "writer":
                extra = pg.evaluate("() => { const r = document.querySelector('#w-vruler'); const sc = document.querySelector('.w-scroll'); return {vr: r ? Math.round(r.getBoundingClientRect().left) : null, scSW: sc.scrollWidth, scCW: sc.clientWidth, sl: Math.round(sc.scrollLeft)}; }")
            ok = layout_ok(L) and (view != "writer" or extra["vr"] is not None)
            check(f"B-{w} {view}: kein Überlauf, Menüband sauber umgebrochen", ok, {**layout_detail(L), **extra, "errs": errs[:2]})
            if view == "writer":
                home(pg); pg.wait_for_timeout(250)
            if view == "calc":
                # zurück zur Startseite über Launcher
                pg.click(".tb-launcher"); pg.wait_for_timeout(350)
            if view == "slides":
                pg.click(".tb-launcher"); pg.wait_for_timeout(300)
        summary(f"L Breiten {w}"); RESULTS.clear(); b.close()
