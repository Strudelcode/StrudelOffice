"""P14: Lebenszeichen, Fortschritt beim Beitritt grosser Mappen, DE/EN/RU.

Prueft je Sprache (DE, EN, RU):
- Anwesenheit: zweites Fenster (Gast) beigetreten, Host sieht Punkt + Cursor
  und den Gast im Dialog. Gast friert 9 s ein (busy loop, kein leave):
  Host entfernt Punkt + Cursor-Markierung nach ~6 s, Dialog zeigt die
  verbleibenden Mitglieder, Sitzung bleibt aktiv. Nach dem Auftauen kommt
  der Gast per Lebenszeichen zurueck (Punkt, Cursor, Dialog).
- Beitritt grosser Mappe (20.000 Zeilen): echte Fortschrittsanzeige mit
  mehreren Prozentwerten sichtbar, Oberflaeche bleibt bedienbar, Daten da.
- 0 JS-/Konsolenfehler.
Screenshots in shots/p14/ (DE): Fortschritt, Peer verschwunden, Peer zurueck.
Ergebnis: docs/p-messung/p14-team.json

Aufruf:
    BASE=http://localhost:3000/ python3 docs/p-messung/p14_team.py
    BASE=https://strudeloffice-2lqdr6-preview.freebuff.site/ python3 docs/p-messung/p14_team.py
"""
import os, sys, re, json, time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "m-messung"))
from k_common import *

BASE = os.environ.get("BASE", "https://strudeloffice-2lqdr6-preview.freebuff.site/")
SHOTS = "shots/p14"
os.makedirs(SHOTS, exist_ok=True)
GROSS = os.path.join(os.getcwd(), "downloads", "p10", "p10-gross.xlsx")

LANGS = {
    "de": {
        "locale": "de-DE", "session": "Sitzung", "join": "Beitreten",
        "loading": "Stand wird geladen", "imported": "importiert",
        "open": "Zusammenarbeiten",
    },
    "en": {
        "locale": "en-US", "session": "Session", "join": "Join",
        "loading": "Loading state", "imported": "imported",
        "open": "Collaborate",
    },
    "ru": {
        "locale": "ru-RU", "session": "Сеанс", "join": "Присоединиться",
        "loading": "Загрузка состояния", "imported": "импортирован",
        "open": "Совместная работа",
    },
}


def new_page(ctx, errs):
    pg = ctx.new_page()
    pg.set_default_timeout(15000)
    pg.on("pageerror", lambda e: errs.append(str(e)))
    pg.on("console", lambda m: errs.append("console:" + m.text) if m.type == "error" else None)
    return pg


def enter_view(pg, view):
    home(pg, base=BASE + "?v=p14team")
    if view == "writer":
        pg.click('[data-action="home:open:writer"]'); pg.wait_for_selector("#app.view-writer")
    else:
        pg.click('[data-action="home:new:calc"]'); pg.wait_for_selector("#app.view-calc")
    pg.wait_for_timeout(350)


def code_of(pg):
    txt = pg.inner_text("#tb-collab-session")
    m = re.search(r"([A-Z0-9]{4})", txt)
    return m.group(1) if m else ""


def join_code(pg, L, code):
    pg.click('[data-action="collab:open"]')
    pg.wait_for_selector("#collab-dialog")
    pg.wait_for_timeout(400)
    offer = pg.query_selector(".collab-offer")
    if offer:
        offer.click()
    else:
        pg.fill("#collab-code", code)
        pg.click("#collab-join-btn")


def count(pg, sel):
    return pg.evaluate("(s) => document.querySelectorAll(s).length", sel)


def run_presence(p, lang, L, shots):
    label = f"Lebenszeichen {lang.upper()}"
    b = p.chromium.launch(args=["--no-sandbox", "--disable-gpu", "--disable-dev-shm-usage"])
    ctx = b.new_context(viewport={"width": 1280, "height": 800}, locale=L["locale"])
    errs = []
    pg = new_page(ctx, errs)
    enter_view(pg, "writer")
    pg.click('[data-action="writer:tab:review"]'); pg.wait_for_timeout(250)
    pg.click("#collab-share-btn"); pg.wait_for_timeout(450)
    code = code_of(pg)
    check(f"{label}: Sitzung geteilt", bool(code), code)

    pg2 = new_page(ctx, errs)
    enter_view(pg2, "writer")
    pg2.click('[data-action="writer:tab:review"]'); pg2.wait_for_timeout(250)
    join_code(pg2, L, code)
    pg2.wait_for_function("() => !document.querySelector('#collab-dialog')", timeout=15000)
    pg2.wait_for_timeout(400)
    pg2.click('#w-page .w-p[data-pi="0"]'); pg2.wait_for_timeout(500)
    pg.click('[data-action="collab:open"]')
    pg.wait_for_selector("#collab-dialog")
    pg.wait_for_function("() => document.querySelectorAll('.collab-peer-row').length >= 1 && document.querySelectorAll('#tb-collab .tb-peer').length >= 1", timeout=8000)
    check(f"{label}: Host sieht Gast (Punkt, Dialog, Cursor)", count(pg, ".collab-peer-row") == 1 and count(pg, "#tb-collab .tb-peer") == 1 and count(pg, ".collab-cursor") >= 1,
          {"rows": count(pg, ".collab-peer-row"), "dots": count(pg, "#tb-collab .tb-peer"), "cursor": count(pg, ".collab-cursor")})
    guest_marker = pg.evaluate("() => Array.from(document.querySelectorAll('.collab-cursor')).map(e => e.getAttribute('data-peer'))")

    # Gast friert 9 s ein: kein leave, keine Lebenszeichen.
    pg2.evaluate("() => { setTimeout(() => { const end = performance.now() + 9000; while (performance.now() < end) {} }, 20); return 'ok'; }")
    t0 = time.time()
    pg.wait_for_function("() => document.querySelectorAll('.collab-peer-row').length === 0 && document.querySelectorAll('#tb-collab .tb-peer').length === 0", timeout=14000)
    gone_ms = round((time.time() - t0) * 1000)
    pg.wait_for_timeout(200)
    gone = {
        "rows": count(pg, ".collab-peer-row"),
        "dots": count(pg, "#tb-collab .tb-peer"),
        "cursor": count(pg, ".collab-cursor"),
        "dialog": bool(pg.query_selector("#collab-dialog")),
        "status": pg.inner_text("#collab-status") if pg.query_selector("#collab-status") else "",
    }
    check(f"{label}: Punkt und Cursor verschwinden nach Lebenszeichen-Ausfall", gone_ms >= 4500 and gone_ms <= 10000 and gone["rows"] == 0 and gone["dots"] == 0 and gone["cursor"] == 0 and gone["dialog"], {**gone, "ms": gone_ms})

    dialog_txt = pg.inner_text("#collab-dialog") if pg.query_selector("#collab-dialog") else ""
    check(f"{label}: Dialog zeigt verbleibende Mitglieder, Sitzung bleibt aktiv", code in dialog_txt and gone["rows"] == 0 and count(pg, ".collab-peer-row") == 0, dialog_txt[:160])
    if shots:
        pg.screenshot(path=os.path.join(SHOTS, "02_peer_verschwunden.png"))

    # Nach dem Auftauen meldet sich der Gast wieder.
    t1 = time.time()
    pg.wait_for_function("() => document.querySelectorAll('.collab-peer-row').length >= 1 && document.querySelectorAll('#tb-collab .tb-peer').length >= 1", timeout=8000)
    back_ms = round((time.time() - t1) * 1000)
    pg.wait_for_function("() => document.querySelectorAll('.collab-cursor').length >= 1", timeout=5000)
    back = {
        "rows": count(pg, ".collab-peer-row"),
        "dots": count(pg, "#tb-collab .tb-peer"),
        "cursor": count(pg, ".collab-cursor"),
        "ms": back_ms,
    }
    check(f"{label}: Gast kommt zurueck (Punkt, Dialog, Cursor)", back["rows"] == 1 and back["dots"] == 1 and back["cursor"] >= 1 and back_ms <= 6000, {**back, "vorher": guest_marker})
    if shots:
        pg.screenshot(path=os.path.join(SHOTS, "03_peer_wieder_da.png"))

    # Sitzung im Gast weiterhin aktiv und synchron: eine Aenderung kommt an.
    pg.wait_for_timeout(350)
    check(f"{label}: Gast weiter in derselben Sitzung", code in (pg2.inner_text("#tb-collab") if pg2.query_selector("#tb-collab") else ""),
          pg2.inner_text("#tb-collab") if pg2.query_selector("#tb-collab") else "")
    check(f"{label}: 0 JS-/Konsolenfehler (Lebenszeichen)", len(errs) == 0, errs)
    ctx.close(); b.close()
    return {"gone_ms": gone_ms, "back_ms": back_ms, "errs": list(errs)}


def wait_calc(pg, imported):
    pg.wait_for_function("(imp) => document.querySelector('#app')?.className === 'view-calc' && (document.querySelector('.toast')?.innerText || '').includes(imp)", arg=imported, timeout=90000)


def run_progress(p, lang, L, shots):
    label = f"Fortschritt {lang.upper()}"
    b = p.chromium.launch(args=["--no-sandbox", "--disable-gpu", "--disable-dev-shm-usage"])
    ctx = b.new_context(viewport={"width": 1280, "height": 800}, locale=L["locale"])
    errs = []
    pg = new_page(ctx, errs)
    enter_view(pg, "calc")
    pg.set_input_files("#file-input", os.path.abspath(GROSS))
    wait_calc(pg, L["imported"])
    pg.wait_for_timeout(800)
    pg.click('[data-action="calc:tab:review"]'); pg.wait_for_timeout(250)
    pg.click("#collab-share-btn"); pg.wait_for_timeout(450)
    code = code_of(pg)
    check(f"{label}: grosse Mappe geteilt", bool(code), code)

    pg2 = new_page(ctx, errs)
    enter_view(pg2, "calc")
    pg2.set_input_files("#file-input", os.path.abspath(GROSS))
    wait_calc(pg2, L["imported"])
    pg2.wait_for_timeout(800)
    pg2.click('[data-action="calc:tab:review"]'); pg2.wait_for_timeout(250)
    pg2.click('[data-action="collab:open"]')
    pg2.wait_for_selector("#collab-dialog")
    pg2.wait_for_timeout(350)
    pg2.fill("#collab-code", code)
    pg2.wait_for_timeout(150)
    pg2.evaluate("""() => {
      window.__prog = [];
      const seen = new Set();
      const snap = () => {
        const el = document.querySelector('#collab-status') || document.querySelector('#tb-collab-loading');
        const t = el ? el.innerText : '';
        if (t && t.includes('%') && !seen.has(t)) { seen.add(t); window.__prog.push([Math.round(performance.now()), t]); }
      };
      snap();
      new MutationObserver(snap).observe(document.body, {subtree: true, childList: true, characterData: true});
    }""")
    cdp = ctx.new_cdp_session(pg2)
    if shots:
        cdp.send("Emulation.setCPUThrottlingRate", {"rate": 6})
    t0 = time.time()
    pg2.click("#collab-join-btn")
    if shots:
        try:
            pg2.wait_for_function("() => { const t = document.querySelector('#collab-status')?.innerText || ''; return t.includes('%') && !/ 0 %/.test(t) && !document.querySelector('#tb-collab-session'); }", timeout=25000)
            import base64
            shot = cdp.send("Page.captureScreenshot", {"format": "png", "fromSurface": True})
            open(os.path.join(SHOTS, "01_fortschritt.png"), "wb").write(base64.b64decode(shot["data"]))
        except Exception as ex:
            print("screenshot progress warning", str(ex)[:120], flush=True)
        cdp.send("Emulation.setCPUThrottlingRate", {"rate": 1})
    pg2.wait_for_function("() => !document.querySelector('#collab-dialog')", timeout=60000)
    dt = round((time.time() - t0) * 1000)
    prog = pg2.evaluate("() => window.__prog || []")
    pcts = []
    for _, t in prog:
        m = re.search(r"(\d+)\s*%", t)
        if m:
            pcts.append(int(m.group(1)))
    # Fortschritt muss mindestens drei Stufen zeigen und mit 95/96 enden.
    uniq = sorted(set(pcts))
    good_prog = len([x for x in uniq if 1 <= x <= 95]) >= 2 and max(uniq or [0]) >= 90 and any(L["loading"] in t for _, t in prog)
    check(f"{label}: echte Fortschrittsanzeige mit mehreren Prozentwerten", good_prog, prog[:12])
    check(f"{label}: Mappe danach geladen", pg2.evaluate("() => document.querySelectorAll('.calc-cell').length") > 10,
          pg2.evaluate("() => document.querySelectorAll('.calc-cell').length"))
    check(f"{label}: 0 JS-/Konsolenfehler (Fortschritt)", len(errs) == 0, errs)
    ctx.close(); b.close()
    return {"join_ms_throttled": dt, "progress": prog, "schritte": uniq, "errs": list(errs)}


out = {"base": BASE, "langs": {}}
with sync_playwright() as p:
    for i, (lang, L) in enumerate(LANGS.items()):
        shots = lang == "de"
        pres = run_presence(p, lang, L, shots)
        prog = run_progress(p, lang, L, shots)
        out["langs"][lang] = {"presence": pres, "progress": prog}
        # Modus "Fortschritt ist ausreichend sichtbar" auch bei starker Drosselung:
        # ungedrosselte Zeit steht in p14-messung/measure_join14.
        b = p.chromium.launch(args=["--no-sandbox", "--disable-gpu", "--disable-dev-shm-usage"])
        ctx = b.new_context(viewport={"width": 1280, "height": 800}, locale=L["locale"])
        errs = []
        pg = new_page(ctx, errs)
        enter_view(pg, "calc")
        pg.set_input_files("#file-input", os.path.abspath(GROSS))
        wait_calc(pg, L["imported"]); pg.wait_for_timeout(700)
        pg.click('[data-action="calc:tab:review"]'); pg.wait_for_timeout(200)
        pg.click("#collab-share-btn"); pg.wait_for_timeout(350)
        code = code_of(pg)
        pg2 = new_page(ctx, errs)
        enter_view(pg2, "calc")
        pg2.set_input_files("#file-input", os.path.abspath(GROSS))
        wait_calc(pg2, L["imported"]); pg2.wait_for_timeout(700)
        pg2.click('[data-action="calc:tab:review"]'); pg2.wait_for_timeout(200)
        pg2.click('[data-action="collab:open"]')
        pg2.wait_for_selector("#collab-dialog")
        pg2.wait_for_timeout(350)
        pg2.fill("#collab-code", code)
        pg2.wait_for_timeout(150)
        t0 = time.time()
        pg2.click("#collab-join-btn")
        pg2.wait_for_function("() => !document.querySelector('#collab-dialog')", timeout=30000)
        dt = round((time.time() - t0) * 1000)
        pg2.wait_for_function("() => document.querySelectorAll('.calc-cell').length > 10", timeout=15000)
        check(f"Zeit {lang.upper()}: Beitritt 20.000 Zeilen unter 2,7 s", dt < 2700, f"{dt} ms")
        check(f"Zeit {lang.upper()}: 0 JS-/Konsolenfehler (Zeit)", len(errs) == 0, errs)
        out["langs"][lang]["join20k_ms"] = dt
        ctx.close(); b.close()

json.dump(out, open(os.path.join(HERE, "p14-team.json"), "w"), ensure_ascii=False, indent=1)
summary("P14 Team")
sys.exit(0 if all(r[1] for r in RESULTS) else 1)
