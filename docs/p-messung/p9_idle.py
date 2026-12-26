"""P9: Speicher- und Leerlaufmessung Writer mit Rechtschreibprüfung.

Zwei Läufe: Writer ohne Datei und Writer mit Fehlerdatei + geöffnetem
Rechtschreibfenster. Je Lauf 30 s Last + 10 s Kontrolle (Heap, CPU, Tasks).
Ergebnis: docs/p-messung/p9-idle.json

Aufruf:
    BASE=https://strudeloffice-2lqdr6-preview.freebuff.site/ python3 docs/p-messung/p9_idle.py
"""
import sys, os, json, time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "m-messung"))
from k_common import *

SECS = 30.0
BASE = os.environ.get("BASE", "https://strudeloffice-2lqdr6-preview.freebuff.site/") + "?v=p9idle"
FILE = os.path.join(os.path.dirname(HERE), "..", "downloads", "p9", "p9-fehler.docx")


def metrics(cdp):
    return {x["name"]: x["value"] for x in cdp.send("Performance.getMetrics")["metrics"]}


with sync_playwright() as p:
    b, ctx0, pg0, errs0 = launch(p, 1280, 800)
    out = []
    modes = [
        ("ohne Datei", False),
        ("mit Fehlerdatei (.docx) und offenem Rechtschreibfenster", True),
    ]
    for mode, with_file in modes:
        ctx = b.new_context(viewport={"width": 1280, "height": 800}, locale="de-DE")
        pg = ctx.new_page()
        errs = []
        pg.on("pageerror", lambda e: errs.append(str(e)))
        pg.on("console", lambda m: errs.append("console:" + m.text) if m.type == "error" else None)
        home(pg, base=BASE)
        pg.click('[data-action="home:new:writer"]')
        pg.wait_for_selector("#app.view-writer")
        pg.wait_for_timeout(500)
        extra = {}
        if with_file:
            pg.set_input_files("#file-input", os.path.abspath(FILE))
            pg.wait_for_timeout(1200)
            pg.click('[data-action="writer:tab:review"]')
            pg.wait_for_timeout(250)
            pg.click('[data-action="writer:spell-open"]')
            pg.wait_for_selector("#w-spell-dialog")
            pg.wait_for_timeout(700)
            extra = {
                "fehler": pg.inner_text("#w-sp-count").strip(),
                "highlights": pg.evaluate("() => (window.CSS && CSS.highlights && CSS.highlights.has('wspell')) ? CSS.highlights.get('wspell').size : 0"),
            }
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
            "nodes": m2.get("Nodes", 0),
            "errors": list(errs),
            "file": os.path.getsize(FILE) if with_file else 0,
            "cpu_pct": round(100.0 * (m1.get("TaskDuration", 0) - m0.get("TaskDuration", 0)) / max(dt, 1e-6), 2),
            "cpu_pct2": round(100.0 * (m2.get("TaskDuration", 0) - m1.get("TaskDuration", 0)) / 10.0, 2),
            **extra,
        }
        out.append(rec)
        check(f"P9 Speicher/Leerlauf: {mode} – kein Fehler und kein Heap-Wachstum in der Kontrolle",
              len(errs) == 0 and rec["heap2"] <= rec["heap1"] + 150000,
              {k: rec[k] for k in ("heap0_mb", "heap1_mb", "heap2_mb", "cpu_pct", "cpu_pct2", "task", "task2", "errors")})
        if with_file:
            check("P9 Speicher/Leerlauf: Fehlerdatei im Leerlauf mit 2 Markierungen und Fenster Fehler 1 von 2",
                  rec.get("highlights") == 2 and rec.get("fehler") == "Fehler 1 von 2", {k: rec.get(k) for k in ("highlights", "fehler")})
        ctx.close()
    b.close()

meta = {
    "wasm_vorher_p8": 1834987,
    "wasm_nachher_p9": os.path.getsize("web/pkg/strudel_web_bg.wasm"),
    "js_vorher_p8": 51434,
    "js_nachher_p9": os.path.getsize("web/pkg/strudel_web.js"),
    "css_vorher_p8": 100903,
    "css_nachher_p9": os.path.getsize("web/styles.css"),
}
summary("P9 Speicher/Leerlauf")
fails = [r for r in RESULTS if not r[1]]
json.dump({"meta": meta, "laeufe": out, "checks": {"ok": len(RESULTS) - len(fails), "fails": len(fails)}}, open(os.path.join(HERE, "p9-idle.json"), "w"), ensure_ascii=False, indent=1)
if fails:
    raise SystemExit(1)
