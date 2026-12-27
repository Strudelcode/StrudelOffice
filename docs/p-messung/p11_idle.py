"""P11: Speicher und Leerlauf nach der Sprachrunde (40 s, große Dateien).

Gleiche Dateien und Messung wie p10_idle.py (deutsch, 1280×800):
  downloads/p10/p10-gross.docx / .xlsx / .pptx, JS-Heap Start → 20 s → 30 s → 40 s.
Schreibt docs/p-messung/p11-idle.json und stellt die P10-Werte als „vorher“ gegenüber.
"""
import sys, os, json, time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "m-messung"))
from k_common import *

BASE = os.environ.get("BASE", "https://strudeloffice-2lqdr6-preview.freebuff.site/") + "?v=p11idle"
OUT_NAME = os.path.join(HERE, "p11-idle.json")


def heap(cdp):
    m = {x["name"]: x["value"] for x in cdp.send("Performance.getMetrics")["metrics"]}
    return m.get("JSHeapUsedSize", 0)


def mb(n):
    return round(n / 1048576, 2)


files = {
    "writer": os.path.join(os.getcwd(), "downloads", "p10", "p10-gross.docx"),
    "calc": os.path.join(os.getcwd(), "downloads", "p10", "p10-gross.xlsx"),
    "slides": os.path.join(os.getcwd(), "downloads", "p10", "p10-gross.pptx"),
}
out = {}
with sync_playwright() as p:
    b, ctx0, pg0, errs0 = launch(p, 1280, 800)
    ctx0.close()
    for app, rel in files.items():
        ctx = b.new_context(viewport={"width": 1280, "height": 800}, locale="de-DE")
        pg = ctx.new_page()
        errs = []
        pg.on("pageerror", lambda e: errs.append(str(e)))
        pg.on("console", lambda m: errs.append("console:" + m.text) if m.type == "error" else None)
        home(pg, base=BASE)
        pg.wait_for_selector("#file-input", state="attached")
        pg.set_input_files("#file-input", os.path.abspath(rel))
        if app == "writer":
            pg.wait_for_function("() => document.querySelector('#app')?.className === 'view-writer' && ((window.CSS && CSS.highlights && CSS.highlights.has('wspell')) ? CSS.highlights.get('wspell').size : 0) === 10", timeout=60000)
        elif app == "calc":
            pg.wait_for_function("() => document.querySelector('#app')?.className === 'view-calc' && document.querySelectorAll('.calc-cell').length > 10 && (document.querySelector('.toast')?.innerText || '').includes('importiert')", timeout=60000)
        else:
            pg.wait_for_function("() => document.querySelector('#app')?.className === 'view-slides' && document.querySelectorAll('.sl-thumb-wrap').length >= 120", timeout=60000)
        pg.wait_for_timeout(1200)
        cdp = ctx.new_cdp_session(pg)
        cdp.send("Performance.enable")
        h0 = heap(cdp)
        pg.wait_for_timeout(20000)
        h20 = heap(cdp)
        pg.wait_for_timeout(10000)
        h30 = heap(cdp)
        pg.wait_for_timeout(10000)
        h40 = heap(cdp)
        rec = {
            "start_mb": mb(h0), "nach_20s_mb": mb(h20), "nach_30s_mb": mb(h30), "nach_40s_mb": mb(h40),
            "start": h0, "nach_30s": h30, "nach_40s": h40, "errors": list(errs),
            "wachstum_40s_prozent": round(100.0 * (h40 - h0) / max(h0, 1), 2),
            "sprache": pg.evaluate("() => localStorage.getItem('strudel.lang')"),
        }
        out[app] = rec
        check(f"P11 Heap/Leerlauf {app}: kein Wachstum Start → 40 s", len(errs) == 0 and h40 <= h0 + 200000,
              {k: rec[k] for k in ("start_mb", "nach_30s_mb", "nach_40s_mb", "wachstum_40s_prozent", "errors")})
        ctx.close()
    b.close()

summary("P11 Speicher/Leerlauf (40 s)")
fails = [r for r in RESULTS if not r[1]]
before = {}
try:
    before = json.load(open(os.path.join(HERE, "p10-idle-kurz.json")))["laeufe"]
except Exception:
    pass
wasm = os.path.getsize(os.path.join(os.getcwd(), "web", "pkg", "strudel_web_bg.wasm"))
json.dump({
    "laeufe": out,
    "vorher_p10": {a: {"start_mb": v["start_mb"], "nach_40s_mb": v["nach_40s_mb"]} for a, v in before.items()},
    "wasm_bytes": wasm,
    "checks": {"ok": len(RESULTS) - len(fails), "fails": len(fails)},
}, open(OUT_NAME, "w"), ensure_ascii=False, indent=1)
if fails:
    raise SystemExit(1)
