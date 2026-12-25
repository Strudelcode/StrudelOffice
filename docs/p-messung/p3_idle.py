"""P3: Leerlaufmessung Writer (ohne Datei / mit P3-Dokument), 30 s Last + 10 s Kontrolle.

Aufruf im Projektordner (zuerst p3_writer.py ausführen):
    BASE=https://strudeloffice-2lqdr6-preview.freebuff.site/ python3 docs/p-messung/p3_idle.py
Ergebnis: docs/p-messung/p3-idle.json
"""
import sys, os, json, time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "m-messung"))
from k_common import *

SECS = 30.0
FILES = os.path.join(os.path.dirname(HERE), "..", "downloads", "p3", "p3-writer.docx")
CASES = [("ohne Datei", None), ("mit P3-Datei (Kommentare + Antwort)", FILES)]


def metrics(cdp):
    return {x["name"]: x["value"] for x in cdp.send("Performance.getMetrics")["metrics"]}


with sync_playwright() as p:
    b, ctx0, pg0, errs0 = launch(p, 1280, 800)
    out = []
    base = os.environ.get("BASE", "http://localhost:3000/")
    for mode, f in CASES:
        ctx = b.new_context(viewport={"width": 1280, "height": 800}, locale="de-DE")
        pg = ctx.new_page()
        errs = []
        pg.on("pageerror", lambda e: errs.append(str(e)))
        pg.on("console", lambda m: errs.append("console:" + m.text) if m.type == "error" else None)
        home(pg, base=base + "?v=p3idle")
        open_view(pg, "writer")
        if f:
            pg.set_input_files("#file-input", os.path.abspath(f))
            pg.wait_for_timeout(1400)
        cdp = ctx.new_cdp_session(pg)
        cdp.send("Performance.enable")
        pg.wait_for_timeout(2000)
        m0 = metrics(cdp)
        t0 = time.time()
        pg.wait_for_timeout(int(SECS * 1000))
        m1 = metrics(cdp)
        dt = time.time() - t0
        pg.wait_for_timeout(10000)
        m2 = metrics(cdp)
        rec = {
            "view": "writer", "mode": mode, "secs": round(dt, 1),
            "heap0_mb": round(m0.get("JSHeapUsedSize", 0) / 1048576, 2),
            "heap1_mb": round(m1.get("JSHeapUsedSize", 0) / 1048576, 2),
            "heap2_mb": round(m2.get("JSHeapUsedSize", 0) / 1048576, 2),
            "heap0": m0.get("JSHeapUsedSize", 0), "heap1": m1.get("JSHeapUsedSize", 0), "heap2": m2.get("JSHeapUsedSize", 0),
            "task": (m1.get("TaskDuration", 0) - m0.get("TaskDuration", 0)),
            "task2": (m2.get("TaskDuration", 0) - m1.get("TaskDuration", 0)),
            "script": (m1.get("ScriptDuration", 0) - m0.get("ScriptDuration", 0)),
            "layout": (m1.get("LayoutDuration", 0) - m0.get("LayoutDuration", 0)),
            "recalc": (m1.get("RecalcStyleDuration", 0) - m0.get("RecalcStyleDuration", 0)),
            "nodes": m1.get("Nodes", 0),
            "errors": errs,
            "title": pg.inner_text(".tb-title") if pg.locator(".tb-title").count() else "",
            "hat_kommentare": pg.locator(".w-comments .w-cmt-card").count(),
            "hat_marken": pg.locator("#w-page .w-cmt-mark, #w-page .w-cmt-point").count(),
        }
        rec["cpu_pct"] = round(100.0 * rec["task"] / dt, 2)
        rec["cpu_pct2"] = round(100.0 * rec["task2"] / 10.0, 2)
        print(json.dumps(rec, ensure_ascii=False), flush=True)
        out.append(rec)
        ctx.close()
    b.close()
    json.dump(out, open(os.path.join(HERE, "p3-idle.json"), "w"), ensure_ascii=False, indent=1)
    print("DONE", flush=True)
