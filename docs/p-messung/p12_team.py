"""P12: Zusammenarbeit, erster Teil – zwei Fenster im selben Browser teilen ein Dokument.

Prueft Writer, Calc und Slides in DE, EN und RU ueber BroadcastChannel:
Sitzung teilen, zweites Fenster laedt den Stand, Aenderungen in beide
Richtungen, gleichzeitige Aenderungen an verschiedenen Stellen, Anwesenheit
(Punkt + Kuerzel + Position in der Titelleiste, duenne Cursor-Markierung),
Rueckgaengig im empfangenden Fenster, Schliessen -> "Sitzung beendet" und
Schalter aus, 0 JS-/Konsolenfehler. Screenshots in shots/p12/ (DE).

Aufruf:
    BASE=http://localhost:3000/ python3 docs/p-messung/p12_team.py
    BASE=https://strudeloffice-2lqdr6-preview.freebuff.site/ python3 docs/p-messung/p12_team.py
Ergebnis: docs/p-messung/p12-team.json, shots/p12/
"""
import os, sys, re, json

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "m-messung"))
from k_common import *

BASE = os.environ.get("BASE", "https://strudeloffice-2lqdr6-preview.freebuff.site/")
SHOTS = "shots/p12"
os.makedirs(SHOTS, exist_ok=True)

LANGS = {
    "de": {
        "locale": "de-DE",
        "collab": "Zusammenarbeiten", "share": "Sitzung teilen", "session": "Sitzung",
        "ended": "Sitzung beendet", "join": "Beitreten", "enter": "Code eingeben",
        "close": "Schließen", "leave": "Sitzung beenden",
        "writer_pos": "Zeichen", "calc_cell": "Zelle", "slides_slide": "Folie",
    },
    "en": {
        "locale": "en-US",
        "collab": "Collaborate", "share": "Share session", "session": "Session",
        "ended": "Session ended", "join": "Join", "enter": "Enter code",
        "close": "Close", "leave": "End session",
        "writer_pos": "character", "calc_cell": "Cell", "slides_slide": "Slide",
    },
    "ru": {
        "locale": "ru-RU",
        "collab": "Совместная работа", "share": "Поделиться сеансом", "session": "Сеанс",
        "ended": "Сеанс завершён", "join": "Присоединиться", "enter": "Введите код",
        "close": "Закрыть", "leave": "Завершить сеанс",
        "writer_pos": "знак", "calc_cell": "Ячейка", "slides_slide": "Слайд",
    },
}


def new_page(ctx, errs):
    pg = ctx.new_page()
    pg.set_default_timeout(12000)
    pg.on("pageerror", lambda e: errs.append(str(e)))
    pg.on("console", lambda m: errs.append("console:" + m.text) if m.type == "error" else None)
    return pg


def enter_view(pg, view):
    home(pg, base=BASE + "?v=p12team")
    if view == "writer":
        pg.click('[data-action="home:open:writer"]'); pg.wait_for_selector("#app.view-writer")
    elif view == "calc":
        pg.click('[data-action="home:new:calc"]'); pg.wait_for_selector("#app.view-calc")
    else:
        pg.click('[data-action="home:new:slides"]'); pg.wait_for_selector("#app.view-slides")
    pg.wait_for_timeout(350)


def code_of(pg):
    txt = pg.inner_text("#tb-collab-session")
    m = re.search(r"([A-Z0-9]{4})", txt)
    return m.group(1) if m else ""


def title_has_session(pg, L, code):
    if not pg.query_selector("#tb-collab-session"):
        return False
    t = pg.inner_text("#tb-collab-session")
    return L["session"] in t and code in t


def join_from_dialog(pg, L, code, errs):
    pg.click('[data-action="collab:open"]')
    pg.wait_for_selector("#collab-dialog")
    pg.wait_for_timeout(450)
    offer = pg.query_selector(".collab-offer")
    if offer:
        txt = offer.inner_text()
        check(f"{L['locale']} Angebot nennt Sitzung und Beitreten-Label", L["join"].lower() in txt.lower() and code in txt, txt)
        offer.click()
    else:
        pg.fill("#collab-code", code)
        pg.click("#collab-join-btn")
    pg.wait_for_function("() => !document.querySelector('#collab-dialog')", timeout=6000)
    pg.wait_for_timeout(350)


def finish_pair(pg, pg2, L, errs, label, shot=None):
    pg2.close()
    pg.wait_for_timeout(750)
    t = pg.inner_text("#tb-collab") if pg.query_selector("#tb-collab") else ""
    check(f"{label}: Schliessen zeigt '{L['ended']}'", L["ended"] in t, t)
    btn = pg.query_selector("#collab-share-btn")
    check(f"{label}: Schalter 'Sitzung teilen' geht aus", btn is not None and btn.get_attribute("aria-pressed") == "false",
          btn.get_attribute("aria-pressed") if btn else "kein Schalter")
    check(f"{label}: Peer-Punkt verschwindet", len(pg.query_selector_all(".tb-peer")) == 0)
    if shot:
        pg.screenshot(path=os.path.join(SHOTS, shot))
    check(f"{label}: 0 JS-/Konsolenfehler (beide Fenster)", len(errs) == 0, errs)
    return t


def run_writer(p, locale, L, lang, shots=False):
    label = f"Writer {lang.upper()}"
    errs = []
    b = p.chromium.launch(args=["--no-sandbox", "--disable-gpu", "--disable-dev-shm-usage"])
    ctx = b.new_context(viewport={"width": 1400, "height": 900}, locale=locale)
    pg = new_page(ctx, errs)
    enter_view(pg, "writer")
    pg.click('[data-action="writer:tab:review"]'); pg.wait_for_timeout(250)
    # Zwei Absaetze anlegen, damit gleichzeitige Aenderungen verschiedene Stellen treffen.
    pg.click('#w-page .w-p[data-pi="0"]'); pg.keyboard.press("End")
    pg.keyboard.press("Enter"); pg.keyboard.type("Zweiter Absatz", delay=5); pg.wait_for_timeout(250)
    labels = [e.inner_text().strip() for e in pg.query_selector_all(".collab-group .lbl")]
    check(f"{label}: Befehl '{L['collab']}' und Schalter '{L['share']}' im Register Ueberpruefen",
          L["collab"] in labels and L["share"] in labels, labels)
    pg.click("#collab-share-btn"); pg.wait_for_timeout(350)
    code = code_of(pg)
    check(f"{label}: Sitzungskennung in der Titelleiste", bool(code) and title_has_session(pg, L, code), pg.inner_text("#tb-collab"))
    check(f"{label}: Schalter an", pg.get_attribute("#collab-share-btn", "aria-pressed") == "true")
    if shots:
        pg.click('[data-action="collab:open"]'); pg.wait_for_timeout(400)
        pg.screenshot(path=os.path.join(SHOTS, "01_sitzung_geteilt.png"))
        pg.click("#collab-close-btn"); pg.wait_for_timeout(200)
    # Stand vor dem Beitritt aendern: das zweite Fenster muss ihn laden.
    pg.click('#w-page .w-p[data-pi="0"]'); pg.keyboard.press("End")
    pg.keyboard.type(" VORAB", delay=5); pg.wait_for_timeout(500)

    pg2 = new_page(ctx, errs)
    enter_view(pg2, "writer")
    pg2.click('[data-action="writer:tab:review"]'); pg2.wait_for_timeout(250)
    join_from_dialog(pg2, L, code, errs)
    check(f"{label}: zweites Fenster zeigt Kennung", title_has_session(pg2, L, code), pg2.inner_text("#tb-collab") if pg2.query_selector("#tb-collab") else "")
    t0 = pg2.inner_text('#w-page .w-p[data-pi="0"]')
    check(f"{label}: zweites Fenster laedt aktuellen Stand", "VORAB" in t0, t0)

    # Links -> rechts
    pg.click('#w-page .w-p[data-pi="0"]'); pg.keyboard.press("End")
    pg.keyboard.type(" LINKS", delay=5); pg.wait_for_timeout(550)
    t0r = pg2.inner_text('#w-page .w-p[data-pi="0"]')
    check(f"{label}: Aenderung links erscheint rechts", "LINKS" in t0r, t0r)
    # Rechts -> links
    pg2.click('#w-page .w-p[data-pi="1"]'); pg.keyboard.press("End")
    pg2.keyboard.type(" RECHTS", delay=5); pg.wait_for_timeout(550)
    t1 = pg.inner_text('#w-page .w-p[data-pi="1"]')
    check(f"{label}: Aenderung rechts erscheint links", "RECHTS" in t1, t1)

    # Anwesenheit: linkes Fenster steht in Absatz 2 -> Punkt + Position + Cursor-Markierung rechts.
    pg.locator('#w-page .w-p[data-pi="1"]').click(position={"x": 20, "y": 8}); pg.wait_for_timeout(500)
    peers = pg2.query_selector_all(".tb-peer")
    dot = pg2.query_selector(".tb-peer .tb-peer-dot")
    abbr = pg2.inner_text(".tb-peer .tb-peer-abbr") if pg2.query_selector(".tb-peer .tb-peer-abbr") else ""
    pos = pg2.inner_text(".tb-peer .tb-peer-pos") if pg2.query_selector(".tb-peer .tb-peer-pos") else ""
    has_col = False
    if dot:
        st = pg2.evaluate("(e) => getComputedStyle(e).backgroundColor", dot)
        has_col = bool(st) and st != "rgba(0, 0, 0, 0)"
    check(f"{label}: farbiger Punkt + Kuerzel in der Titelleiste", len(peers) >= 1 and has_col and 1 <= len(abbr.strip()) <= 2, [len(peers), abbr])
    check(f"{label}: Cursorposition in der Titelleiste", L["writer_pos"] in pos and "2" in pos, pos)
    marks = pg2.query_selector_all(".collab-cursor")
    mbox = marks[0].bounding_box() if marks else None
    check(f"{label}: duenne Cursor-Markierung im Text sichtbar", len(marks) >= 1 and mbox is not None and mbox["height"] > 4 and mbox["width"] <= 6, [len(marks), mbox])
    if shots:
        pg2.screenshot(path=os.path.join(SHOTS, "02_zweites_fenster_fremder_cursor.png"))

    # Gleichzeitige Aenderungen an verschiedenen Stellen (beide tippen, bevor der 120-ms-Timer sendet).
    pg.click('#w-page .w-p[data-pi="0"]'); pg.keyboard.press("End")
    pg2.click('#w-page .w-p[data-pi="1"]'); pg2.keyboard.press("End")
    pg.keyboard.type(" AAA", delay=0)
    pg2.keyboard.type(" BBB", delay=0)
    pg.wait_for_timeout(950)
    l0, l1 = pg.inner_text('#w-page .w-p[data-pi="0"]'), pg.inner_text('#w-page .w-p[data-pi="1"]')
    r0, r1 = pg2.inner_text('#w-page .w-p[data-pi="0"]'), pg2.inner_text('#w-page .w-p[data-pi="1"]')
    check(f"{label}: gleichzeitige Aenderungen an verschiedenen Stellen bleiben beide erhalten",
          "AAA" in l0 and "BBB" in l1 and "AAA" in r0 and "BBB" in r1, [l0, l1, r0, r1])
    if shots:
        pg2.screenshot(path=os.path.join(SHOTS, "03_gleichzeitige_aenderungen.png"))

    # Rueckgaengig im empfangenden Fenster darf fremde Aenderung nicht zuruecknehmen/zerlegen.
    pg2.keyboard.press("Control+z"); pg.wait_for_timeout(400)
    l0u, l1u = pg.inner_text('#w-page .w-p[data-pi="0"]'), pg.inner_text('#w-page .w-p[data-pi="1"]')
    r0u, r1u = pg2.inner_text('#w-page .w-p[data-pi="0"]'), pg2.inner_text('#w-page .w-p[data-pi="1"]')
    check(f"{label}: Rueckgaengig im Empfaenger nimmt fremde Aenderung nicht zurueck",
          "AAA" in l0u and "BBB" in r1u and r1u == l1u and l0u == r0u, [l0u, l1u, r0u, r1u])

    finish_pair(pg, pg2, L, errs, label, "04_sitzung_beendet.png" if shots else None)
    ctx.close(); b.close()


def run_calc(p, locale, L, lang, shots=False):
    label = f"Calc {lang.upper()}"
    errs = []
    b = p.chromium.launch(args=["--no-sandbox", "--disable-gpu", "--disable-dev-shm-usage"])
    ctx = b.new_context(viewport={"width": 1400, "height": 900}, locale=locale)
    pg = new_page(ctx, errs)

    def put(page, r, c, text):
        page.locator(f'[data-action="calc:cell:{r}:{c}"]').first.click(); page.wait_for_timeout(50)
        page.keyboard.type(text, delay=5); page.keyboard.press("Enter"); page.wait_for_timeout(80)

    def ct(page, r, c):
        loc = page.locator(f'[data-action="calc:cell:{r}:{c}"]').first
        return loc.inner_text().strip() if loc.count() else ""

    def formulas(page):
        return page.evaluate("""() => { const d = JSON.parse(localStorage.getItem('strudel.calc.draft') || '{}');
          const out = {}; for (const sh of d.sheets || []) for (const p of sh.cells || []) { const k = p[0]; out[k[0]+':'+k[1]] = p[1] && p[1].input; } return out; }""")

    enter_view(pg, "calc")
    pg.click('[data-action="calc:tab:review"]'); pg.wait_for_timeout(250)
    labels = [e.inner_text().strip() for e in pg.query_selector_all(".collab-group .lbl")]
    check(f"{label}: Befehl und Schalter im Register Ueberpruefen", L["collab"] in labels and L["share"] in labels, labels)
    put(pg, 1, 1, "12"); pg.wait_for_timeout(450)
    pg.click("#collab-share-btn"); pg.wait_for_timeout(350)
    code = code_of(pg)
    check(f"{label}: Sitzungskennung in der Titelleiste", bool(code) and title_has_session(pg, L, code), pg.inner_text("#tb-collab"))

    pg2 = new_page(ctx, errs)
    enter_view(pg2, "calc")
    pg2.click('[data-action="calc:tab:review"]'); pg2.wait_for_timeout(250)
    join_from_dialog(pg2, L, code, errs)
    check(f"{label}: zweites Fenster laedt Zellwert", ct(pg2, 1, 1) == "12", ct(pg2, 1, 1))
    put(pg2, 1, 2, "=A1*3"); pg.wait_for_timeout(550)
    check(f"{label}: Formel erscheint links und rechnet mit", ct(pg, 1, 2) == "36", ct(pg, 1, 2))
    check(f"{label}: Formel (nicht nur Wert) wird uebertragen", formulas(pg).get("1:2") == "=A1*3" and formulas(pg2).get("1:2") == "=A1*3", [formulas(pg).get("1:2"), formulas(pg2).get("1:2")])
    # Gleichzeitig verschiedene Zellen
    pg.locator('[data-action="calc:cell:2:1"]').first.click(); pg.wait_for_timeout(40)
    pg2.locator('[data-action="calc:cell:3:1"]').first.click(); pg2.wait_for_timeout(40)
    pg.keyboard.type("L", delay=0); pg.keyboard.press("Enter")
    pg2.keyboard.type("R", delay=0); pg2.keyboard.press("Enter")
    pg.wait_for_timeout(900)
    check(f"{label}: gleichzeitige Zelleingaben bleiben beide erhalten",
          ct(pg, 2, 1) == "L" and ct(pg, 3, 1) == "R" and ct(pg2, 2, 1) == "L" and ct(pg2, 3, 1) == "R",
          [ct(pg, 2, 1), ct(pg, 3, 1), ct(pg2, 2, 1), ct(pg2, 3, 1)])
    # Anwesenheit (linkes Fenster steht nach Enter auf A3)
    pg.wait_for_timeout(350)
    pos = pg2.inner_text(".tb-peer .tb-peer-pos") if pg2.query_selector(".tb-peer .tb-peer-pos") else ""
    marks = pg2.query_selector_all(".collab-cursor")
    check(f"{label}: Punkt, Zellposition und Cursor-Markierung sichtbar",
          len(pg2.query_selector_all(".tb-peer")) >= 1 and L["calc_cell"] in pos and len(marks) >= 1, [pos, len(marks)])
    # Rueckgaengig im Empfaenger nimmt fremde Zelle nicht zurueck.
    pg2.keyboard.press("Control+z"); pg2.wait_for_timeout(350)
    check(f"{label}: Rueckgaengig im Empfaenger laesst fremde Zelle L stehen", ct(pg2, 2, 1) == "L" and ct(pg, 2, 1) == "L", [ct(pg2, 2, 1), ct(pg, 2, 1)])
    if shots:
        pg.screenshot(path=os.path.join(SHOTS, "05_calc_geteilt.png"))
    finish_pair(pg, pg2, L, errs, label)
    ctx.close(); b.close()


def run_slides(p, locale, L, lang, shots=False):
    label = f"Slides {lang.upper()}"
    errs = []
    b = p.chromium.launch(args=["--no-sandbox", "--disable-gpu", "--disable-dev-shm-usage"])
    ctx = b.new_context(viewport={"width": 1400, "height": 900}, locale=locale)
    pg = new_page(ctx, errs)

    def objs(page):
        return page.evaluate("""() => [...document.querySelectorAll('#sl-canvas .sl-obj')].map(e => ({id: +e.dataset.object, text: (e.innerText||'').slice(0,60), left: Math.round(e.getBoundingClientRect().left)}))""")

    def select_obj(page, oid):
        page.evaluate("""(oid) => { const e = document.querySelector(`#sl-canvas .sl-obj[data-object="${oid}"]`);
          const r = e.getBoundingClientRect(); const o = {bubbles:true, cancelable:true, clientX:r.left+r.width/2, clientY:r.top+r.height/2, button:0};
          e.dispatchEvent(new MouseEvent('mousedown', Object.assign({buttons:1}, o)));
          window.dispatchEvent(new MouseEvent('mouseup', o)); }""", oid)
        page.wait_for_timeout(200)

    def edit_text(page, oid, text):
        select_obj(page, oid)
        page.keyboard.press("Enter"); page.wait_for_timeout(220)
        page.fill("#sl-textedit", text)
        page.keyboard.press("Control+Enter"); page.wait_for_timeout(250)

    enter_view(pg, "slides")
    pg.click('[data-action="slides:tab:review"]'); pg.wait_for_timeout(250)
    labels = [e.inner_text().strip() for e in pg.query_selector_all(".collab-group .lbl")]
    check(f"{label}: Befehl und Schalter im Register Ueberpruefen", L["collab"] in labels and L["share"] in labels, labels)
    pg.click("#collab-share-btn"); pg.wait_for_timeout(350)
    code = code_of(pg)
    check(f"{label}: Sitzungskennung in der Titelleiste", bool(code) and title_has_session(pg, L, code), pg.inner_text("#tb-collab"))
    pg2 = new_page(ctx, errs)
    enter_view(pg2, "slides")
    pg2.click('[data-action="slides:tab:review"]'); pg2.wait_for_timeout(250)
    join_from_dialog(pg2, L, code, errs)
    base_l, base_r = objs(pg), objs(pg2)
    check(f"{label}: zweites Fenster laedt Folienobjekte", [(o["id"], o["text"]) for o in base_l] == [(o["id"], o["text"]) for o in base_r], [base_l, base_r])
    # Links Text aendern -> rechts sichtbar
    edit_text(pg, base_l[0]["id"], "GEMEINSAM " + lang.upper()); pg.wait_for_timeout(550)
    r = objs(pg2)
    check(f"{label}: Text links erscheint rechts", ("GEMEINSAM " + lang.upper()) in r[0]["text"], r)
    # Rechts Position des zweiten Objekts aendern (Pfeiltasten) -> links sichtbar
    oid2 = base_r[1]["id"]
    before_x = [o for o in objs(pg) if o["id"] == oid2][0]["left"]
    select_obj(pg2, oid2)
    for _ in range(6):
        pg2.keyboard.press("ArrowRight")
    pg2.wait_for_timeout(650)
    l2 = objs(pg); r2 = objs(pg2)
    lx = [o for o in l2 if o["id"] == oid2][0]["left"]; rx = [o for o in r2 if o["id"] == oid2][0]["left"]
    check(f"{label}: Positionsaenderung rechts erscheint links", lx == rx and lx != before_x, [before_x, lx, rx])
    # Anwesenheit: linkes Fenster waehlt Titelobjekt -> Markierung rechts
    select_obj(pg, base_l[0]["id"]); pg.wait_for_timeout(450)
    pos = pg2.inner_text(".tb-peer .tb-peer-pos") if pg2.query_selector(".tb-peer .tb-peer-pos") else ""
    marks = pg2.query_selector_all(".collab-cursor")
    check(f"{label}: Punkt, Folienposition und Cursor-Markierung sichtbar",
          len(pg2.query_selector_all(".tb-peer")) >= 1 and L["slides_slide"] in pos and len(marks) >= 1, [pos, len(marks)])
    # Gleichzeitig: links Text, rechts Position (verschiedene Objekte)
    pg2.keyboard.press("ArrowLeft"); pg2.keyboard.press("ArrowLeft")
    select_obj(pg2, oid2)
    pg2.keyboard.press("ArrowRight")
    edit_text(pg, base_l[0]["id"], "SIMULTAN " + lang.upper())
    pg2.keyboard.type("")  # no-op
    pg.wait_for_timeout(900)
    l3, r3 = objs(pg), objs(pg2)
    xl = [o for o in l3 if o["id"] == oid2][0]["left"]; xr = [o for o in r3 if o["id"] == oid2][0]["left"]
    check(f"{label}: gleichzeitige Aenderungen an Text und Position bleiben erhalten",
          ("SIMULTAN " + lang.upper()) in l3[0]["text"] and ("SIMULTAN " + lang.upper()) in r3[0]["text"] and xl == xr,
          [l3, r3])
    if shots:
        pg.screenshot(path=os.path.join(SHOTS, "06_slides_geteilt.png"))
    finish_pair(pg, pg2, L, errs, label)
    ctx.close(); b.close()


with sync_playwright() as p:
    for lang, L in LANGS.items():
        run_writer(p, L["locale"], L, lang, shots=(lang == "de"))
        run_calc(p, L["locale"], L, lang, shots=(lang == "de"))
        run_slides(p, L["locale"], L, lang, shots=(lang == "de"))
    summary("P12 Zusammenarbeit (gleicher Browser)")
    fails = [r for r in RESULTS if not r[1]]
    json.dump({
        "checks": {"ok": len(RESULTS) - len(fails), "fails": len(fails)},
        "fehlgeschlagen": [{"name": n, "detail": str(d)} for n, _, d in fails],
        "sprachen": list(LANGS.keys()),
        "apps": ["writer", "calc", "slides"],
        "screenshots": sorted(f for f in os.listdir(SHOTS) if f.endswith(".png")) if os.path.isdir(SHOTS) else [],
    }, open(os.path.join(HERE, "p12-team.json"), "w"), ensure_ascii=False, indent=1)
    if fails:
        raise SystemExit(1)
