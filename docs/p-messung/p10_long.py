"""P10: Ein-Stunden-Leerlaufmessung für Writer, Calc, Slides gleichzeitig."""
import sys, os, json, time
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "m-messung"))
from k_common import *

BASE = os.environ.get("BASE", "https://strudeloffice-2lqdr6-preview.freebuff.site/") + "?v=p10long"
HERE = os.path.dirname(os.path.abspath(__file__))
TOTAL = float(os.environ.get("P10_SECS", "3600"))


def heap(cdp):
    m = {x["name"]: x["value"] for x in cdp.send("Performance.getMetrics")["metrics"]}
    return m.get("JSHeapUsedSize", 0)


def mb(n):
    return round(n / 1048576, 2)


files = {
    "writer": ("downloads/p10/p10-gross.docx", "() => document.querySelector('#app')?.className === 'view-writer' && ((window.CSS && CSS.highlights && CSS.highlights.has('wspell')) ? CSS.highlights.get('wspell').size : 0) === 10"),
    "calc": ("downloads/p10/p10-gross.xlsx", "() => document.querySelector('#app')?.className === 'view-calc' && document.querySelectorAll('.calc-cell').length > 10 && (document.querySelector('.toast')?.innerText || '').includes('importiert')"),
    "slides": ("downloads/p10/p10-gross.pptx", "() => document.querySelector('#app')?.className === 'view-slides' && document.querySelectorAll('.sl-thumb-wrap').length >= 120"),
}
out = {}
with sync_playwright() as p:
    b, ctx0, pg0, errs0 = launch(p, 1280, 800)
    ctx0.close()
    pages = {}
    for app, (rel, cond) in files.items():
        ctx = b.new_context(viewport={"width": 1280, "height": 800}, locale="de-DE")
        pg = ctx.new_page()
        errs = []
        pg.on("pageerror", lambda e, errs=errs: errs.append(str(e)))
        pg.on("console", lambda m, errs=errs: errs.append("console:" + m.text) if m.type == "error" else None)
        home(pg, base=BASE)
        pg.wait_for_selector("#file-input", state="attached")
        pg.set_input_files("#file-input", os.path.abspath(rel))
        pg.wait_for_function(cond, timeout=90000)
        pg.wait_for_timeout(1200)
        cdp = ctx.new_cdp_session(pg)
        cdp.send("Performance.enable")
        pages[app] = (ctx, pg, cdp, errs)
    t0 = time.time()
    data = {app: {"start": heap(x[2]), "snaps": [], "errors": x[3]} for app, x in pages.items()}
    marks = [20, 30, 40]
    next_mark = 0
    while True:
        elapsed = time.time() - t0
        if next_mark < len(marks) and elapsed >= marks[next_mark]:
            for app, x in pages.items():
                data[app][f"nach_{marks[next_mark]}s"] = heap(x[2])
            next_mark += 1
        if elapsed >= TOTAL:
            break
        if elapsed < 45:
            time.sleep(1)
        else:
            for app, x in pages.items():
                data[app]["snaps"].append({"t_s": round(elapsed), "heap_mb": mb(heap(x[2]))})
            time.sleep(60)
    for app, x in pages.items():
        h1 = heap(x[2])
        d = data[app]
        out[app] = {
            "start_mb": mb(d["start"]), "nach_30s_mb": mb(d.get("nach_30s", 0)), "nach_40s_mb": mb(d.get("nach_40s", 0)),
            "nach_1h_mb": mb(h1), "start": d["start"], "nach_30s": d.get("nach_30s", 0), "nach_40s": d.get("nach_40s", 0),
            "nach_1h": h1, "dauer_s": round(time.time() - t0, 1), "verlauf": d["snaps"], "errors": d["errors"],
        }
        check(f"P10 1 Stunde Leerlauf {app}: kein Wachstum", len(d["errors"]) == 0 and h1 <= d["start"] + 400000,
              {"start_mb": out[app]["start_mb"], "nach_1h_mb": out[app]["nach_1h_mb"], "errors": d["errors"]})
        x[0].close()
    b.close()

summary("P10 1 Stunde Leerlauf")
fails = [r for r in RESULTS if not r[1]]
json.dump({"laeufe": out, "checks": {"ok": len(RESULTS) - len(fails), "fails": len(fails)}}, open(os.path.join(HERE, "p10-idle.json"), "w"), ensure_ascii=False, indent=1)
if fails:
    raise SystemExit(1)
