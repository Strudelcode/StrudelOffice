"""P15: Speicher und Leerlauf 40 s mit aktiver Rechtschreibprüfung (DE und EN).

Öffnet das 20.000-Wörter-Dokument je Sprache, wartet auf die vollen roten
Wellenlinien (10 Fehler) und misst den JS-Heap über 40 s Leerlauf.
Dateien: downloads/p15/p15-20k-de.docx / p15-20k-en.docx (aus p15_perf.py).
Schreibt docs/p-messung/p15-idle.json.
"""
import sys, os, json

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "m-messung"))
from k_common import *

BASE = os.environ.get("BASE", "http://localhost:3000/") + "?v=p15idle"
OUT_NAME = os.path.join(HERE, "p15-idle.json")
SHOTS = "shots/p15"
os.makedirs(SHOTS, exist_ok=True)


def heap(cdp):
    m = {x["name"]: x["value"] for x in cdp.send("Performance.getMetrics")["metrics"]}
    return m.get("JSHeapUsedSize", 0)


def mb(n):
    return round(n / 1048576, 2)


out = {}
with sync_playwright() as p:
    b, ctx0, pg0, errs0 = launch(p, 1280, 800)
    ctx0.close()
    for lang in ("de", "en"):
        path = os.path.join(os.getcwd(), "downloads", "p15", f"p15-20k-{lang}.docx")
        ctx = b.new_context(viewport={"width": 1280, "height": 800}, locale="de-DE")
        errs = []
        pg = ctx.new_page()
        pg.set_default_timeout(20000)
        pg.on("pageerror", lambda e: errs.append(str(e)))
        pg.on("console", lambda m: errs.append("console:" + m.text) if m.type == "error" else None)
        home(pg, base=BASE)
        pg.evaluate("(l) => localStorage.setItem('strudel.lang', l)", lang)
        pg.reload()
        pg.wait_for_selector(".home", timeout=20000)
        pg.wait_for_selector("#file-input", state="attached")
        pg.set_input_files("#file-input", os.path.abspath(path))
        pg.wait_for_function("() => document.querySelector('#app')?.className === 'view-writer' && document.querySelectorAll('#w-page .w-p').length >= 1000", timeout=60000)
        pg.wait_for_function("() => ((window.CSS && CSS.highlights && CSS.highlights.has('wspell')) ? CSS.highlights.get('wspell').size : 0) === 10", timeout=30000)
        pg.wait_for_timeout(900)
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
            "start": h0, "nach_30s": h30, "nach_40s": h40,
            "wachstum_40s_prozent": round(100.0 * (h40 - h0) / max(h0, 1), 2),
            "wachstum_bytes": h40 - h0,
            "errors": list(errs),
            "highlights": pg.evaluate("() => (window.CSS && CSS.highlights && CSS.highlights.has('wspell')) ? CSS.highlights.get('wspell').size : 0"),
            "sprache": pg.evaluate("() => localStorage.getItem('strudel.lang')"),
        }
        out[lang] = rec
        check(f"P15 Heap/Leerlauf {lang.upper()}: 40 s ohne Wachstum (20.000 Wörter, Prüfung aktiv)",
              len(errs) == 0 and h40 <= h0 + 200000 and rec["highlights"] == 10,
              {k: rec[k] for k in ("start_mb", "nach_20s_mb", "nach_30s_mb", "nach_40s_mb", "wachstum_40s_prozent", "wachstum_bytes", "errors", "highlights")})
        pg.screenshot(path=os.path.join(SHOTS, f"p15-idle-{lang}.png"))
        ctx.close()
    b.close()

summary("P15 Speicher/Leerlauf (40 s, DE und EN)")
fails = [r for r in RESULTS if not r[1]]
wasm = os.path.getsize(os.path.join(os.getcwd(), "web", "pkg", "strudel_web_bg.wasm"))
js = os.path.getsize(os.path.join(os.getcwd(), "web", "pkg", "strudel_web.js"))
json.dump({
    "laeufe": out,
    "wasm_bytes": wasm,
    "js_bytes": js,
    "checks": {"ok": len(RESULTS) - len(fails), "fails": len(fails)},
    "fehlgeschlagen": [{"name": n, "detail": str(d)} for n, _, d in fails],
}, open(OUT_NAME, "w"), ensure_ascii=False, indent=1)
if fails:
    raise SystemExit(1)
