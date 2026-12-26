"""P10: Heap im Leerlauf für Writer, Calc, Slides.

Misst den JS-Heap nach dem Öffnen (Start), nach 30 s, nach 40 s und optional
nach einer Stunde (P10_LONG=1). Ergebnis: docs/p-messung/p10-idle.json
"""
import sys, os, json, time

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "m-messung"))
from k_common import *

BASE = os.environ.get("BASE", "https://strudeloffice-2lqdr6-preview.freebuff.site/") + "?v=p10idle"
LONG = os.environ.get("P10_LONG") == "1"
TOTAL = 3600 if LONG else 40
OUT_NAME = "p10-idle.json" if LONG else "p10-idle-kurz.json"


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
        t0 = time.time()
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
        }
        if LONG:
            # bis 1 Stunde ab Start; Zwischenwerte alle 5 Minuten
            snaps = []
            while time.time() - t0 < TOTAL - 2:
                pg.wait_for_timeout(300000 if TOTAL - (time.time() - t0) > 305 else max(1000, int((TOTAL - (time.time() - t0) - 2) * 1000)))
                snaps.append({"t_s": round(time.time() - t0), "heap_mb": mb(heap(cdp))})
            h1h = heap(cdp)
            rec["nach_1h_mb"] = mb(h1h)
            rec["nach_1h"] = h1h
            rec["verlauf"] = snaps
            rec["dauer_s"] = round(time.time() - t0, 1)
        rec["wachstum_40s_prozent"] = round(100.0 * (h40 - h0) / max(h0, 1), 2)
        out[app] = rec
        check(f"P10 Heap/Leerlauf {app}: kein Wachstum Start → 40 s", len(errs) == 0 and h40 <= h0 + 200000,
              {k: rec[k] for k in ("start_mb", "nach_30s_mb", "nach_40s_mb", "wachstum_40s_prozent", "errors")})
        ctx.close()
    b.close()

summary("P10 Heap/Leerlauf" + (" (1 Stunde)" if LONG else " (40 s)"))
fails = [r for r in RESULTS if not r[1]]
json.dump({"laeufe": out, "checks": {"ok": len(RESULTS) - len(fails), "fails": len(fails)}}, open(os.path.join(os.path.dirname(os.path.abspath(__file__)), OUT_NAME), "w"), ensure_ascii=False, indent=1)
if fails:
    raise SystemExit(1)
