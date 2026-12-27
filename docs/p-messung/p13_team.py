"""P13: Zusammenarbeit, zweiter Teil – Wiederverbinden, sicheres Rueckgaengig,
grosse Arbeitsmappe mit Ladehinweis, Sitzung weg nach Neuladen.

Prueft in DE, EN und RU:
- Dialog-Hinweis "nur im selben Browser auf demselben Geraet"
- Rueckgaengig im Empfaenger nimmt nur eigene Schritte zurueck, fremde bleiben,
  und der geteilte Stand im anderen Fenster stimmt danach (auch Wiederholen)
- F5 in geteiltem Fenster (Host und Gast): Sitzung wird wieder aufgenommen,
  Stand geladen, Schalter wieder auf "geteilt", "Stand wird geladen" sichtbar
- Beitritt einer Arbeitsmappe mit 20.000 Datenzeilen (p10-gross.xlsx):
  Ladehinweis sichtbar, Zeitmessung, Daten danach da
- Sitzung weg: anderes Fenster schliessen, F5 -> "Sitzung beendet", Schalter aus
- 0 JS-/Konsolenfehler
Screenshots in shots/p13/ (DE). Ergebnis: docs/p-messung/p13-team.json

Aufruf:
    BASE=http://localhost:3000/ python3 docs/p-messung/p13_team.py
    BASE=https://strudeloffice-2lqdr6-preview.freebuff.site/ python3 docs/p-messung/p13_team.py
"""
import os, sys, re, json, time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "m-messung"))
from k_common import *

BASE = os.environ.get("BASE", "https://strudeloffice-2lqdr6-preview.freebuff.site/")
SHOTS = "shots/p13"
os.makedirs(SHOTS, exist_ok=True)
GROSS = os.path.join(os.getcwd(), "downloads", "p10", "p10-gross.xlsx")

LANGS = {
    "de": {
        "locale": "de-DE",
        "collab": "Zusammenarbeiten", "share": "Sitzung teilen", "session": "Sitzung",
        "ended": "Sitzung beendet", "join": "Beitreten", "enter": "Code eingeben",
        "close": "Schließen", "leave": "Sitzung beenden",
        "loading": "Stand wird geladen", "device": "nur im selben Browser auf demselben Gerät",
        "imported": "importiert",
    },
    "en": {
        "locale": "en-US",
        "collab": "Collaborate", "share": "Share session", "session": "Session",
        "ended": "Session ended", "join": "Join", "enter": "Enter code",
        "close": "Close", "leave": "End session",
        "loading": "Loading state", "device": "same browser on the same device",
        "imported": "imported",
    },
    "ru": {
        "locale": "ru-RU",
        "collab": "Совместная работа", "share": "Поделиться сеансом", "session": "Сеанс",
        "ended": "Сеанс завершён", "join": "Присоединиться", "enter": "Введите код",
        "close": "Закрыть", "leave": "Завершить сеанс",
        "loading": "Загрузка состояния", "device": "одном браузере на одном устройстве",
        "imported": "импортирован",
    },
}


def new_page(ctx, errs):
    pg = ctx.new_page()
    pg.set_default_timeout(15000)
    pg.on("pageerror", lambda e: errs.append(str(e)))
    pg.on("console", lambda m: errs.append("console:" + m.text) if m.type == "error" else None)
    return pg


def add_loading_observer(ctx, label):
    script = """
(() => {
  window.__sawLoading = false;
  const label = %s;
  const check = () => {
    try { if (document.body && document.body.innerText.includes(label)) window.__sawLoading = true; } catch (e) {}
  };
  const start = () => {
    check();
    try { new MutationObserver(check).observe(document.documentElement, {childList:true, subtree:true, characterData:true, attributes:true}); } catch (e) {}
  };
  if (document.documentElement) start(); else document.addEventListener('DOMContentLoaded', start);
  setInterval(check, 10);
})();
""" % json.dumps(label)
    ctx.add_init_script(script)


def enter_view(pg, view):
    home(pg, base=BASE + "?v=p13team")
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


def join_code(pg, L, code):
    pg.click('[data-action="collab:open"]')
    pg.wait_for_selector("#collab-dialog")
    pg.wait_for_timeout(450)
    offer = pg.query_selector(".collab-offer")
    if offer:
        offer.click()
    else:
        pg.fill("#collab-code", code)
        pg.click("#collab-join-btn")
    pg.wait_for_function("() => !document.querySelector('#collab-dialog')", timeout=12000)
    pg.wait_for_timeout(350)


def run_writer(p, locale, L, lang, shots=False):
    label = f"Writer {lang.upper()}"
    errs = []
    b = p.chromium.launch(args=["--no-sandbox", "--disable-gpu", "--disable-dev-shm-usage"])
    ctx = b.new_context(viewport={"width": 1400, "height": 900}, locale=locale)
    add_loading_observer(ctx, L["loading"])
    pg = new_page(ctx, errs)
    enter_view(pg, "writer")
    pg.click('#w-page .w-p[data-pi="0"]'); pg.keyboard.press("End")
    pg.keyboard.press("Enter"); pg.keyboard.type("Zweiter Absatz", delay=5); pg.wait_for_timeout(250)
    pg.click('[data-action="writer:tab:review"]'); pg.wait_for_timeout(250)
    pg.click("#collab-share-btn"); pg.wait_for_timeout(400)
    code = code_of(pg)
    check(f"{label}: Sitzungskennung in der Titelleiste", bool(code) and title_has_session(pg, L, code), pg.inner_text("#tb-collab"))

    # Dialog-Hinweis: nur derselbe Browser auf demselben Geraet.
    pg.click('[data-action="collab:open"]'); pg.wait_for_selector("#collab-dialog"); pg.wait_for_timeout(250)
    hint = pg.inner_text("#collab-device-hint") if pg.query_selector("#collab-device-hint") else ""
    check(f"{label}: Dialog nennt 'nur im selben Browser auf demselben Geraet'", L["device"] in hint, hint)
    if shots:
        pg.screenshot(path=os.path.join(SHOTS, "01_dialog_hinweis.png"))
    pg.click("#collab-close-btn"); pg.wait_for_timeout(200)

    pg2 = new_page(ctx, errs)
    enter_view(pg2, "writer")
    pg2.click('[data-action="writer:tab:review"]'); pg.wait_for_timeout(250)
    join_code(pg2, L, code)
    check(f"{label}: zweites Fenster zeigt Kennung", title_has_session(pg2, L, code), pg2.inner_text("#tb-collab") if pg2.query_selector("#tb-collab") else "")

    # Fremde Aenderung im Empfaenger, danach eigener Schritt im Empfaenger.
    pg.click('#w-page .w-p[data-pi="1"]'); pg.keyboard.press("End")
    pg.keyboard.type(" FREMD", delay=5); pg.wait_for_timeout(650)
    r1 = pg2.inner_text('#w-page .w-p[data-pi="1"]')
    check(f"{label}: fremde Aenderung kommt im Empfaenger an", "FREMD" in r1, r1)
    pg2.click('#w-page .w-p[data-pi="0"]'); pg2.keyboard.press("End")
    pg2.keyboard.type(" EIGEN", delay=5); pg2.wait_for_timeout(700)
    l0 = pg.inner_text('#w-page .w-p[data-pi="0"]')
    check(f"{label}: eigener Schritt kommt beim anderen Fenster an", "EIGEN" in l0, l0)

    # Rueckgaengig im Empfaenger: eigener Schritt weg, fremde Aenderung bleibt, Stand synchron.
    pg2.keyboard.press("Control+z"); pg.wait_for_timeout(800)
    g0, g1 = pg2.inner_text('#w-page .w-p[data-pi="0"]'), pg2.inner_text('#w-page .w-p[data-pi="1"]')
    h0, h1 = pg.inner_text('#w-page .w-p[data-pi="0"]'), pg.inner_text('#w-page .w-p[data-pi="1"]')
    check(f"{label}: Rueckgaengig nimmt eigenen Schritt zurueck", "EIGEN" not in g0, g0)
    check(f"{label}: fremde Aenderung bleibt beim Rueckgaengig erhalten", "FREMD" in g1 and "FREMD" in h1, [g1, h1])
    check(f"{label}: geteilter Stand stimmt nach Rueckgaengig in beiden Fenstern", g0 == h0 and g1 == h1, [g0, g1, h0, h1])
    if shots:
        pg2.screenshot(path=os.path.join(SHOTS, "02_rueckgaengig_empfaenger.png"))

    # Wiederholen (Ctrl+Y) holt den eigenen Schritt zurueck.
    pg2.keyboard.press("Control+y"); pg.wait_for_timeout(700)
    g0r = pg2.inner_text('#w-page .w-p[data-pi="0"]'); h0r = pg.inner_text('#w-page .w-p[data-pi="0"]')
    check(f"{label}: Wiederholen bringt eigenen Schritt zurueck und synchronisiert", "EIGEN" in g0r and "EIGEN" in h0r, [g0r, h0r])
    pg2.keyboard.press("Control+z"); pg.wait_for_timeout(700)
    g0u = pg2.inner_text('#w-page .w-p[data-pi="0"]'); h0u = pg.inner_text('#w-page .w-p[data-pi="0"]')
    check(f"{label}: zweites Rueckgaengig synchronisiert wieder", "EIGEN" not in g0u and g0u == h0u and "FREMD" in pg.inner_text('#w-page .w-p[data-pi="1"]'), [g0u, h0u])

    # F5 im Host-Fenster: Sitzung wieder aufnehmen, Stand holen, Schalter wieder "geteilt".
    pg.reload(wait_until="domcontentloaded")
    pg.wait_for_function("(c) => document.querySelector('#app')?.classList.contains('view-writer') && (document.querySelector('#tb-collab-session')?.innerText || '').includes(c) && !document.querySelector('#tb-collab-loading')", arg=code, timeout=15000)
    pg.wait_for_timeout(500)
    partial = pg.inner_text("#tb-collab") if pg.query_selector("#tb-collab") else ""
    saw = pg.evaluate("() => !!window.__sawLoading")
    pg.click('[data-action="writer:tab:review"]'); pg.wait_for_timeout(300)
    check(f"{label}: Host nach F5 wieder in Sitzung", title_has_session(pg, L, code), partial)
    check(f"{label}: Schalter nach F5 wieder auf geteilt", pg.get_attribute("#collab-share-btn", "aria-pressed") == "true",
          pg.get_attribute("#collab-share-btn", "aria-pressed"))
    h0n, h1n = pg.inner_text('#w-page .w-p[data-pi="0"]'), pg.inner_text('#w-page .w-p[data-pi="1"]')
    check(f"{label}: Host holt nach F5 aktuellen Stand", h0n == g0u and "FREMD" in h1n, [h0n, h1n, g0u])
    check(f"{label}: Ladehinweis beim Wiederverbinden sichtbar", saw, saw)
    role = pg.evaluate("() => { try { return JSON.parse(sessionStorage.getItem('strudel.collab.resume') || '{}').role || ''; } catch(e) { return ''; } }")
    check(f"{label}: Rolle host im Sitzungsspeicher", role == "host", role)
    if shots:
        pg.screenshot(path=os.path.join(SHOTS, "03_nach_neuladen.png"))
    pg.click('#w-page .w-p[data-pi="1"]'); pg.keyboard.press("End")
    pg.keyboard.type(" NACHRELOAD", delay=5); pg.wait_for_timeout(700)
    r1n = pg2.inner_text('#w-page .w-p[data-pi="1"]')
    check(f"{label}: Aenderung nach Host-F5 kommt beim Gast an", "NACHRELOAD" in r1n, r1n)

    # F5 im Gast-Fenster: auch der Gast wird wieder aufgenommen.
    pg2.reload(wait_until="domcontentloaded")
    pg2.wait_for_function("(c) => document.querySelector('#app')?.classList.contains('view-writer') && (document.querySelector('#tb-collab-session')?.innerText || '').includes(c) && !document.querySelector('#tb-collab-loading')", arg=code, timeout=15000)
    pg2.wait_for_timeout(500)
    partial2 = pg2.inner_text("#tb-collab") if pg2.query_selector("#tb-collab") else ""
    saw2 = pg2.evaluate("() => !!window.__sawLoading")
    pg2.click('[data-action="writer:tab:review"]'); pg2.wait_for_timeout(300)
    check(f"{label}: Gast nach F5 wieder in Sitzung", title_has_session(pg2, L, code), partial2)
    check(f"{label}: Gast-Schalter nach F5 wieder auf geteilt", pg2.get_attribute("#collab-share-btn", "aria-pressed") == "true",
          pg2.get_attribute("#collab-share-btn", "aria-pressed"))
    r1r = pg2.inner_text('#w-page .w-p[data-pi="1"]')
    check(f"{label}: Gast holt nach F5 aktuellen Stand", "NACHRELOAD" in r1r, r1r)
    role2 = pg2.evaluate("() => { try { return JSON.parse(sessionStorage.getItem('strudel.collab.resume') || '{}').role || ''; } catch(e) { return ''; } }")
    check(f"{label}: Rolle guest im Sitzungsspeicher", role2 == "guest", role2)
    check(f"{label}: Ladehinweis beim Wiederverbinden des Gasts sichtbar", saw2, saw2)

    # Sitzung weg: Gast schliessen, Host sieht "Sitzung beendet", F5 -> bleibt aus.
    pg2.close()
    pg.wait_for_timeout(1100)
    t_end = pg.inner_text("#tb-collab") if pg.query_selector("#tb-collab") else ""
    check(f"{label}: Schliessen zeigt '{L['ended']}'", L["ended"] in t_end, t_end)
    pg.reload(wait_until="domcontentloaded")
    pg.wait_for_function("(e) => document.querySelector('#app')?.classList.contains('view-writer') && (document.querySelector('#tb-collab')?.innerText || '').includes(e)", arg=L["ended"], timeout=15000)
    pg.wait_for_timeout(400)
    t_after = pg.inner_text("#tb-collab") if pg.query_selector("#tb-collab") else ""
    pg.click('[data-action="writer:tab:review"]'); pg.wait_for_timeout(300)
    btn = pg.query_selector("#collab-share-btn")
    rem = pg.evaluate("() => sessionStorage.getItem('strudel.collab.resume')")
    check(f"{label}: nach F5 ohne Sitzung klar '{L['ended']}'", L["ended"] in t_after, t_after)
    check(f"{label}: Schalter nach F5 ohne Sitzung aus", btn is not None and btn.get_attribute("aria-pressed") == "false",
          btn.get_attribute("aria-pressed") if btn else "kein Schalter")
    check(f"{label}: kein Wiederverbinden nach beendeter Sitzung", rem is None, rem)
    if shots:
        pg.screenshot(path=os.path.join(SHOTS, "04_sitzung_weg_nach_neuladen.png"))
    check(f"{label}: 0 JS-/Konsolenfehler (beide Fenster)", len(errs) == 0, errs)
    ctx.close(); b.close()


def run_large_calc(p, locale, L, lang, shots=False, timings=None):
    label = f"Calc grosse Mappe {lang.upper()}"
    errs = []
    b = p.chromium.launch(args=["--no-sandbox", "--disable-gpu", "--disable-dev-shm-usage"])
    ctx = b.new_context(viewport={"width": 1400, "height": 900}, locale=locale)
    add_loading_observer(ctx, L["loading"])
    pg = new_page(ctx, errs)
    home(pg, base=BASE + "?v=p13team")
    pg.wait_for_selector("#file-input", state="attached")
    pg.set_input_files("#file-input", os.path.abspath(GROSS))
    pg.wait_for_function("() => document.querySelector('#app')?.className === 'view-calc' && (document.querySelector('.toast')?.innerText || '').includes(%s)" % json.dumps(L["imported"]), timeout=60000)
    pg.wait_for_timeout(900)
    pg.click('[data-action="calc:tab:review"]'); pg.wait_for_timeout(250)
    pg.click("#collab-share-btn"); pg.wait_for_timeout(450)
    code = code_of(pg)
    check(f"{label}: Sitzung geteilt, Kennung vorhanden", bool(code) and title_has_session(pg, L, code), pg.inner_text("#tb-collab"))

    pg2 = new_page(ctx, errs)
    home(pg2, base=BASE + "?v=p13team")
    pg2.wait_for_selector("#file-input", state="attached")
    pg2.set_input_files("#file-input", os.path.abspath(GROSS))
    pg2.wait_for_function("() => document.querySelector('#app')?.className === 'view-calc' && (document.querySelector('.toast')?.innerText || '').includes(%s)" % json.dumps(L["imported"]), timeout=60000)
    pg2.wait_for_timeout(900)
    pg2.click('[data-action="calc:tab:review"]'); pg2.wait_for_timeout(250)
    pg2.click('[data-action="collab:open"]'); pg2.wait_for_selector("#collab-dialog"); pg2.wait_for_timeout(350)
    pg2.fill("#collab-code", code)
    t0 = time.time()
    pg2.click("#collab-join-btn")
    # Ladehinweis muss waehrend des Beitritts sichtbar sein (Dialog oder Titelbalken).
    try:
        pg2.wait_for_selector("#collab-status.loading", timeout=4000)
    except Exception:
        pass
    st = pg2.inner_text("#collab-status") if pg2.query_selector("#collab-status") else ""
    check(f"{label}: Hinweis 'Stand wird geladen' waehrend des Beitritts", L["loading"] in st, st)
    pg2.wait_for_function("() => !document.querySelector('#collab-dialog')", timeout=45000)
    dt = round((time.time() - t0) * 1000)
    pg2.wait_for_function("() => document.querySelectorAll('.calc-cell').length > 10", timeout=30000)
    pg2.wait_for_timeout(400)
    if timings is not None:
        timings[lang] = dt
    check(f"{label}: Beitritt beendet, Kennung im zweiten Fenster", title_has_session(pg2, L, code), pg2.inner_text("#tb-collab") if pg2.query_selector("#tb-collab") else "")
    check(f"{label}: Schalter im zweiten Fenster an", pg2.get_attribute("#collab-share-btn", "aria-pressed") == "true")
    cells = pg2.evaluate("() => document.querySelectorAll('.calc-cell').length")
    first = pg2.evaluate("() => (document.querySelector('.calc-cell')?.innerText || '') + ' ' + (document.querySelector('#calc-formula')?.value || document.querySelector('#calc-grid')?.innerText?.slice(0,200) || '')")
    check(f"{label}: 20.000-Zeilen-Mappe ist nach dem Beitritt da", cells > 10 and ("Zeile" in pg2.inner_text("#app") or "Zeile" in first), [cells, first[:120]])
    saw = pg2.evaluate("() => !!window.__sawLoading")
    check(f"{label}: Ladehinweis im Dokument beobachtet", saw, saw)
    if shots:
        pg2.screenshot(path=os.path.join(SHOTS, "05_grosse_mappe_geladen.png"))
    check(f"{label}: 0 JS-/Konsolenfehler (beide Fenster)", len(errs) == 0, errs)
    ctx.close(); b.close()


with sync_playwright() as p:
    timings = {}
    for lang, L in LANGS.items():
        run_writer(p, L["locale"], L, lang, shots=(lang == "de"))
        run_large_calc(p, L["locale"], L, lang, shots=(lang == "de"), timings=timings)
    summary("P13 Zusammenarbeit (Wiederverbinden, Undo, grosse Mappe)")
    fails = [r for r in RESULTS if not r[1]]
    json.dump({
        "checks": {"ok": len(RESULTS) - len(fails), "fails": len(fails)},
        "fehlgeschlagen": [{"name": n, "detail": str(d)} for n, _, d in fails],
        "sprachen": list(LANGS.keys()),
        "beitritt_grosse_mappe_ms": timings,
        "screenshots": sorted(f for f in os.listdir(SHOTS) if f.endswith(".png")) if os.path.isdir(SHOTS) else [],
    }, open(os.path.join(HERE, "p13-team.json"), "w"), ensure_ascii=False, indent=1)
    if fails:
        raise SystemExit(1)
