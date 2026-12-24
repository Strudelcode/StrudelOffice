import sys, os, json, time
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from k_common import *

SECS = 30.0
CASES = [
    ("writer", "ohne Datei", None),
    ("writer", "mit Datei", os.path.join(HERE, "dateien", "Projektbericht 2026.docx")),
    ("calc", "ohne Datei", None),
    ("calc", "mit Datei", os.path.join(HERE, "dateien", "k-calc-export.xlsx")),
    ("slides", "ohne Datei", None),
    ("slides", "mit Datei", os.path.join(HERE, "dateien", "k-slides-export.pptx")),
]

def metrics(pg, cdp):
    m = {x["name"]: x["value"] for x in cdp.send("Performance.getMetrics")["metrics"]}
    return m

with sync_playwright() as p:
    b = p.chromium.launch(args=["--no-sandbox", "--disable-gpu", "--disable-dev-shm-usage"])
    out = []
    for view, mode, f in CASES:
        ctx = b.new_context(viewport={"width": 1280, "height": 800}, locale="de-DE")
        pg = ctx.new_page()
        errs = []
        pg.on("pageerror", lambda e: errs.append(str(e)))
        pg.on("console", lambda m: errs.append("console:" + m.text) if m.type == "error" else None)
        home(pg); open_view(pg, view)
        if f:
            pg.set_input_files("#file-input", f)
            pg.wait_for_timeout(1200)
        cdp = ctx.new_cdp_session(pg)
        cdp.send("Performance.enable")
        pg.wait_for_timeout(2000)
        m0 = metrics(pg, cdp)
        t0 = time.time()
        pg.wait_for_timeout(int(SECS * 1000))
        m1 = metrics(pg, cdp)
        dt = time.time() - t0
        # 2. kurzes Fenster: nochmals 10 s, um zu sehen, ob es weiter wächst
        pg.wait_for_timeout(10000)
        m2 = metrics(pg, cdp)
        rec = {
            "view": view, "mode": mode, "secs": round(dt, 1),
            "heap0": m0.get("JSHeapUsedSize", 0), "heap1": m1.get("JSHeapUsedSize", 0), "heap2": m2.get("JSHeapUsedSize", 0),
            "task": (m1.get("TaskDuration", 0) - m0.get("TaskDuration", 0)),
            "script": (m1.get("ScriptDuration", 0) - m0.get("ScriptDuration", 0)),
            "layout": (m1.get("LayoutDuration", 0) - m0.get("LayoutDuration", 0)),
            "recalc": (m1.get("RecalcStyleDuration", 0) - m0.get("RecalcStyleDuration", 0)),
            "task2": (m2.get("TaskDuration", 0) - m1.get("TaskDuration", 0)),
            "nodes": m1.get("Nodes", 0),
            "errors": errs,
            "title": pg.inner_text(".topbar-title") if pg.locator(".topbar-title").count() else "",
        }
        rec["cpu_pct"] = 100.0 * rec["task"] / dt
        rec["cpu_pct2"] = 100.0 * rec["task2"] / 10.0
        rec["has_file"] = bool(f)
        print(json.dumps(rec, ensure_ascii=False), flush=True)
        out.append(rec)
        ctx.close()
    b.close()
    json.dump(out, open(os.path.join(HERE, "k-leerlauf.json"), "w"), ensure_ascii=False, indent=1)
    print("DONE", flush=True)
