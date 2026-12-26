"""P8: Leerlaufmessung Writer, Calc und Slides (ohne Datei / mit Testdatei), 30 s Last + 10 s Kontrolle.

Aufruf im Projektordner:
    BASE=https://strudeloffice-2lqdr6-preview.freebuff.site/ python3 docs/p-messung/p8_idle.py
Optional nur ein Programm: P8_VIEW=calc|writer|slides (schreibt p8-idle-<view>.json).
Ergebnis: docs/p-messung/p8-idle.json
"""
import sys, os, json, time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "m-messung"))
from k_common import *

SECS = 30.0
FILES = {
    "writer": os.path.join(os.path.dirname(HERE), "..", "downloads", "p1", "p1-serienbrief.docx"),
    "calc": os.path.join(os.path.dirname(HERE), "..", "downloads", "p7", "p7-calc.xlsx"),
    "slides": os.path.join(os.path.dirname(HERE), "..", "downloads", "p8", "p8-gesamt-slides.pptx"),
}
LABELS = {
    "writer": ("Writer", "Serienbrief-Vorlage (.docx)"),
    "calc": ("Calc", "Arbeitsmappe mit Struktur-Eingriff und Datenüberprüfung (.xlsx)"),
    "slides": ("Slides", "Präsentation mit Master, Übergang und Animation (.pptx)"),
}


def metrics(cdp):
    return {x["name"]: x["value"] for x in cdp.send("Performance.getMetrics")["metrics"]}


with sync_playwright() as p:
    b, ctx0, pg0, errs0 = launch(p, 1280, 800)
    out = []
    base = os.environ.get("BASE", "https://strudeloffice-2lqdr6-preview.freebuff.site/")
    only = os.environ.get("P8_VIEW", "").strip()
    views = [only] if only in FILES else ["writer", "calc", "slides"]
    for view in views:
        label, desc = LABELS[view]
        f = FILES[view]
        for mode, path in [("ohne Datei", None), (f"mit {label}-Datei ({desc})", f)]:
            ctx = b.new_context(viewport={"width": 1280, "height": 800}, locale="de-DE")
            pg = ctx.new_page()
            errs = []
            pg.on("pageerror", lambda e: errs.append(str(e)))
            pg.on("console", lambda m: errs.append("console:" + m.text) if m.type == "error" else None)
            home(pg, base=base + "?v=p8idle")
            open_view(pg, view)
            if path:
                pg.set_input_files("#file-input", os.path.abspath(path))
                pg.wait_for_timeout(1400)
                if view == "calc":
                    pg.click('[data-action="calc:tab:data"]')
                    pg.wait_for_timeout(250)
                elif view == "writer":
                    pg.click('[data-action="writer:tab:review"]')
                    pg.wait_for_timeout(250)
                else:
                    pg.click('[data-action="slides:tab:transitions"]')
                    pg.wait_for_timeout(250)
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
                "view": view, "mode": mode, "secs": round(dt, 1),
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
                "file": os.path.getsize(path) if path and os.path.exists(path) else 0,
            }
            rec["cpu_pct"] = round(100.0 * rec["task"] / dt, 2)
            rec["cpu_pct2"] = round(100.0 * rec["task2"] / 10.0, 2)
            print(json.dumps(rec, ensure_ascii=False), flush=True)
            out.append(rec)
            ctx.close()
    b.close()
    if only in FILES:
        json.dump(out, open(os.path.join(HERE, f"p8-idle-{only}.json"), "w"), ensure_ascii=False, indent=1)
    else:
        json.dump(out, open(os.path.join(HERE, "p8-idle.json"), "w"), ensure_ascii=False, indent=1)
    print("DONE", flush=True)
