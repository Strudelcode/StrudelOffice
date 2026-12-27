"""P13: Speicher und Leerlauf mit geteilter Sitzung und Wiederverbinden (40 s, zwei Fenster).

Wie p10_idle.py/p11_idle.py, aber das erste Fenster teilt die Sitzung und ein
zweites Fenster im selben Browser ist beigetreten. Gemessen wird der JS-Heap
des teilenden Fensters (Start -> 20 s -> 30 s -> 40 s) und des beigetretenen
Fensters (Start -> 40 s), damit die geteilte Sitzung im Leerlauf keinen
Speicher wachsen laesst. Dateien: downloads/p10/p10-gross.docx / .xlsx / .pptx.
Schreibt docs/p-messung/p13-idle.json.
"""
import sys, os, re, json

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "m-messung"))
from k_common import *

BASE = os.environ.get("BASE", "https://strudeloffice-2lqdr6-preview.freebuff.site/") + "?v=p13idle"
OUT_NAME = os.path.join(HERE, "p13-idle.json")
SHOTS = "shots/p13"
os.makedirs(SHOTS, exist_ok=True)


def heap(cdp):
    m = {x["name"]: x["value"] for x in cdp.send("Performance.getMetrics")["metrics"]}
    return m.get("JSHeapUsedSize", 0)


def mb(n):
    return round(n / 1048576, 2)


def attach_errs(pg, errs):
    pg.on("pageerror", lambda e: errs.append(str(e)))
    pg.on("console", lambda m: errs.append("console:" + m.text) if m.type == "error" else None)


def wait_loaded(pg, app):
    if app == "writer":
        pg.wait_for_function("() => document.querySelector('#app')?.className === 'view-writer' && ((window.CSS && CSS.highlights && CSS.highlights.has('wspell')) ? CSS.highlights.get('wspell').size : 0) === 10", timeout=60000)
    elif app == "calc":
        pg.wait_for_function("() => document.querySelector('#app')?.className === 'view-calc' && document.querySelectorAll('.calc-cell').length > 10 && (document.querySelector('.toast')?.innerText || '').includes('importiert')", timeout=60000)
    else:
        pg.wait_for_function("() => document.querySelector('#app')?.className === 'view-slides' && document.querySelectorAll('.sl-thumb-wrap').length >= 120", timeout=60000)


files = {
    "writer": os.path.join(os.getcwd(), "downloads", "p10", "p10-gross.docx"),
    "calc": os.path.join(os.getcwd(), "downloads", "p10", "p10-gross.xlsx"),
    "slides": os.path.join(os.getcwd(), "downloads", "p10", "p10-gross.pptx"),
}
tab_act = {"writer": "writer:tab:review", "calc": "calc:tab:review", "slides": "slides:tab:review"}
out = {}
with sync_playwright() as p:
    b, ctx0, pg0, errs0 = launch(p, 1280, 800)
    ctx0.close()
    for app, rel in files.items():
        ctx = b.new_context(viewport={"width": 1280, "height": 800}, locale="de-DE")
        errs = []
        pg = ctx.new_page()
        attach_errs(pg, errs)
        home(pg, base=BASE)
        pg.wait_for_selector("#file-input", state="attached")
        pg.set_input_files("#file-input", os.path.abspath(rel))
        wait_loaded(pg, app)
        pg.wait_for_timeout(900)
        pg.click(f'[data-action="{tab_act[app]}"]'); pg.wait_for_timeout(300)
        pg.click("#collab-share-btn"); pg.wait_for_timeout(400)
        t = pg.inner_text("#tb-collab-session")
        m = re.search(r"([A-Z0-9]{4})", t)
        code = m.group(1) if m else ""

        pg2 = ctx.new_page()
        attach_errs(pg2, errs)
        home(pg2, base=BASE)
        pg2.wait_for_selector("#file-input", state="attached")
        pg2.set_input_files("#file-input", os.path.abspath(rel))
        wait_loaded(pg2, app)
        pg2.wait_for_timeout(900)
        pg2.click(f'[data-action="{tab_act[app]}"]'); pg2.wait_for_timeout(300)
        pg2.click('[data-action="collab:open"]'); pg2.wait_for_timeout(400)
        pg2.fill("#collab-code", code)
        pg2.click("#collab-join-btn")
        pg2.wait_for_function("() => !document.querySelector('#collab-dialog')", timeout=35000)
        pg2.wait_for_timeout(800)
        # P13: beigetretenes Fenster neu laden und automatisch wieder verbinden.
        pg2.reload(wait_until="domcontentloaded")
        pg2.wait_for_function("(c) => (document.querySelector('#tb-collab-session')?.innerText || '').includes(c) && !document.querySelector('#tb-collab-loading') && document.querySelectorAll('.calc-cell, .w-p, .sl-thumb-wrap').length > 0", arg=code, timeout=35000)
        pg2.wait_for_timeout(900)
        check(f"P13 Idle {app}: Gast nach Neuladen wieder verbunden", code in (pg2.inner_text('#tb-collab') if pg2.query_selector('#tb-collab') else ''), pg2.inner_text('#tb-collab') if pg2.query_selector('#tb-collab') else '')
        pg.wait_for_timeout(400)

        cdp = ctx.new_cdp_session(pg); cdp.send("Performance.enable")
        cdp2 = ctx.new_cdp_session(pg2); cdp2.send("Performance.enable")
        h0 = heap(cdp); h2_0 = heap(cdp2)
        pg.wait_for_timeout(20000)
        h20 = heap(cdp)
        pg.wait_for_timeout(10000)
        h30 = heap(cdp)
        pg.wait_for_timeout(10000)
        h40 = heap(cdp); h2_40 = heap(cdp2)
        rec = {
            "start_mb": mb(h0), "nach_20s_mb": mb(h20), "nach_30s_mb": mb(h30), "nach_40s_mb": mb(h40),
            "peer_start_mb": mb(h2_0), "peer_nach_40s_mb": mb(h2_40),
            "start": h0, "nach_30s": h30, "nach_40s": h40,
            "peer_start": h2_0, "peer_nach_40s": h2_40,
            "wachstum_40s_prozent": round(100.0 * (h40 - h0) / max(h0, 1), 2),
            "peer_wachstum_40s_prozent": round(100.0 * (h2_40 - h2_0) / max(h2_0, 1), 2),
            "errors": list(errs),
            "sprache": pg.evaluate("() => localStorage.getItem('strudel.lang')"),
        }
        out[app] = rec
        check(f"P13 Heap/Leerlauf geteilt {app}: teilendes Fenster ohne Wachstum Start -> 40 s",
              len(errs) == 0 and h40 <= h0 + 200000,
              {k: rec[k] for k in ("start_mb", "nach_20s_mb", "nach_30s_mb", "nach_40s_mb", "wachstum_40s_prozent", "errors")})
        check(f"P13 Heap/Leerlauf geteilt {app}: beigetretenes Fenster ohne Wachstum Start -> 40 s",
              h2_40 <= h2_0 + 200000,
              {"peer_start_mb": rec["peer_start_mb"], "peer_nach_40s_mb": rec["peer_nach_40s_mb"], "peer_wachstum_40s_prozent": rec["peer_wachstum_40s_prozent"]})
        ctx.close()
    b.close()

summary("P13 Speicher/Leerlauf geteilte Sitzung mit Wiederverbinden (40 s)")
fails = [r for r in RESULTS if not r[1]]
wasm = os.path.getsize(os.path.join(os.getcwd(), "web", "pkg", "strudel_web_bg.wasm"))
json.dump({
    "laeufe": out,
    "wasm_bytes": wasm,
    "checks": {"ok": len(RESULTS) - len(fails), "fails": len(fails)},
    "fehlgeschlagen": [{"name": n, "detail": str(d)} for n, _, d in fails],
}, open(OUT_NAME, "w"), ensure_ascii=False, indent=1)
if fails:
    raise SystemExit(1)
