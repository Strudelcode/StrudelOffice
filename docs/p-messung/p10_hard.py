"""P10: Härtetest für Writer, Calc, Slides.

Je Programm: 200-mal tippen, 50-mal rückgängig, 50-mal wiederherstellen,
Blatt-/Folienwechsel, Datei speichern und wieder öffnen. Danach Heap ≤ Start +10 %,
keine JS-Fehler, nichts hängt. Ergebnis: docs/p-messung/p10-hard.json
"""
import sys, os, json, time

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "m-messung"))
from k_common import *

BASE = os.environ.get("BASE", "https://strudeloffice-2lqdr6-preview.freebuff.site/") + "?v=p10hard"
HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "..", "..", "downloads", "p10")
os.makedirs(OUT, exist_ok=True)


def heap(cdp):
    m = {x["name"]: x["value"] for x in cdp.send("Performance.getMetrics")["metrics"]}
    return m.get("JSHeapUsedSize", 0)


def mb(n):
    return round(n / 1048576, 2)


def jclick(pg, action):
    return pg.evaluate("(a) => { const e = document.querySelector('[data-action=\\\"' + a + '\\\"]'); if (e) { e.click(); return true; } return false; }", action)


def repeat_key(pg, combo, n):
    for _ in range(n):
        pg.keyboard.press(combo)
    pg.wait_for_timeout(200)


def run_writer(pg, cdp):
    pg.click('[data-action="home:new:writer"]'); pg.wait_for_selector("#app.view-writer"); pg.wait_for_timeout(500)
    cdp.send("HeapProfiler.collectGarbage"); pg.wait_for_timeout(200)
    base_heap = heap(cdp)
    pg.click("#w-page"); pg.wait_for_timeout(120)
    pg.keyboard.type("Härtetest " + "a" * 190, delay=0); pg.wait_for_timeout(120)
    repeat_key(pg, "Control+z", 50)
    repeat_key(pg, "Control+y", 50)
    repeat_key(pg, "Control+z", 50)
    repeat_key(pg, "Control+y", 50)
    path = os.path.join(OUT, "p10-hard-writer.docx")
    with pg.expect_download(timeout=30000) as dl:
        pg.keyboard.press("Control+s")
    dl.value.save_as(path); pg.wait_for_timeout(250)
    pg.set_input_files("#file-input", path)
    pg.wait_for_function("() => document.querySelector('#app')?.className === 'view-writer'", timeout=30000)
    pg.wait_for_timeout(600)
    return {"_start": base_heap, "gespeichert": os.path.getsize(path), "hat_text": "Härtetest" in pg.inner_text("#w-page")}


def run_calc(pg, cdp):
    pg.click('[data-action="home:new:calc"]'); pg.wait_for_selector("#app.view-calc"); pg.wait_for_timeout(500)
    cdp.send("HeapProfiler.collectGarbage"); pg.wait_for_timeout(200)
    base_heap = heap(cdp)
    pg.click('[data-action="calc:cell:1:1"]'); pg.wait_for_timeout(100)
    pg.keyboard.type("=1+2+" + "+".join(["1"] * 195), delay=0); pg.keyboard.press("Enter"); pg.wait_for_timeout(150)
    repeat_key(pg, "Control+z", 50)
    repeat_key(pg, "Control+y", 50)
    repeat_key(pg, "Control+z", 50)
    repeat_key(pg, "Control+y", 50)
    jclick(pg, "calc:sheet:dup"); pg.wait_for_timeout(150)
    jclick(pg, "calc:sheet:prev"); pg.wait_for_timeout(100)
    jclick(pg, "calc:sheet:next"); pg.wait_for_timeout(100)
    path = os.path.join(OUT, "p10-hard-calc.xlsx")
    with pg.expect_download(timeout=30000) as dl:
        pg.keyboard.press("Control+s")
    dl.value.save_as(path); pg.wait_for_timeout(250)
    pg.set_input_files("#file-input", path)
    pg.wait_for_function("() => document.querySelector('#app')?.className === 'view-calc' && document.querySelectorAll('.calc-cell').length > 10", timeout=30000)
    pg.wait_for_timeout(600)
    return {"_start": base_heap, "gespeichert": os.path.getsize(path), "a1": pg.inner_text('[data-action="calc:cell:1:1"]').strip()}


def run_slides(pg, cdp):
    pg.click('[data-action="home:new:slides"]'); pg.wait_for_selector("#app.view-slides"); pg.wait_for_timeout(500)
    cdp.send("HeapProfiler.collectGarbage"); pg.wait_for_timeout(200)
    base_heap = heap(cdp)
    # Titelobjekt bearbeiten
    obj = pg.locator("#sl-canvas .sl-obj").first
    if obj.count() == 0:
        jclick(pg, "slides:slide:new"); pg.wait_for_timeout(250)
        obj = pg.locator("#sl-canvas .sl-obj").first
    obj.dblclick(); pg.wait_for_timeout(250)
    ta = pg.locator("#sl-textedit")
    if ta.count() == 0:
        obj.click(); pg.wait_for_timeout(150); obj.dblclick(); pg.wait_for_timeout(250)
    if ta.count() > 0:
        ta.click(); ta.fill("Härtetest " + "b" * 190); pg.keyboard.press("Escape"); pg.wait_for_timeout(200)
    repeat_key(pg, "Control+z", 50)
    repeat_key(pg, "Control+y", 50)
    repeat_key(pg, "Control+z", 50)
    repeat_key(pg, "Control+y", 50)
    jclick(pg, "slides:slide:new"); pg.wait_for_timeout(250)
    thumbs = pg.locator(".sl-thumb-wrap")
    if thumbs.count() >= 2:
        thumbs.nth(1).click(); pg.wait_for_timeout(180)
        thumbs.nth(0).click(); pg.wait_for_timeout(180)
    path = os.path.join(OUT, "p10-hard-slides.pptx")
    with pg.expect_download(timeout=30000) as dl:
        pg.keyboard.press("Control+s")
    dl.value.save_as(path); pg.wait_for_timeout(250)
    pg.set_input_files("#file-input", path)
    pg.wait_for_function("() => document.querySelector('#app')?.className === 'view-slides' && document.querySelectorAll('.sl-thumb-wrap').length >= 2", timeout=30000)
    pg.wait_for_timeout(600)
    return {"_start": base_heap, "gespeichert": os.path.getsize(path), "folien": pg.locator(".sl-thumb-wrap").count()}


runners = {"writer": run_writer, "calc": run_calc, "slides": run_slides}
out = {}
with sync_playwright() as p:
    b, ctx0, pg0, errs0 = launch(p, 1280, 800)
    ctx0.close()
    for app, fn in runners.items():
        ctx = b.new_context(viewport={"width": 1280, "height": 800}, locale="de-DE", accept_downloads=True)
        pg = ctx.new_page()
        errs = []
        pg.on("pageerror", lambda e, errs=errs: errs.append(str(e)))
        pg.on("console", lambda m, errs=errs: errs.append("console:" + m.text) if m.type == "error" else None)
        home(pg, base=BASE)
        pg.wait_for_selector("#file-input", state="attached")
        cdp = ctx.new_cdp_session(pg)
        cdp.send("Performance.enable")
        cdp.send("HeapProfiler.enable"); cdp.send("HeapProfiler.collectGarbage")
        pg.wait_for_timeout(300)
        h0 = heap(cdp)
        t0 = time.time()
        info = fn(pg, cdp)
        pg.wait_for_timeout(500)
        cdp.send("HeapProfiler.collectGarbage")
        pg.wait_for_timeout(300)
        h1 = heap(cdp)
        h0 = info.pop("_start", h0)
        dt = round(time.time() - t0, 2)
        rec = {
            "start_mb": mb(h0), "ende_mb": mb(h1), "start": h0, "ende": h1,
            "wachstum_prozent": round(100.0 * (h1 - h0) / max(h0, 1), 2),
            "dauer_s": dt, "errors": list(errs), **info,
        }
        out[app] = rec
        check(f"P10 Härtetest {app}: 200 tippen, 50 Undo/Redo, Wechsel, Speichern/Öffnen, Heap ≤ +10 %, keine Fehler",
              len(errs) == 0 and h1 <= h0 * 1.10 and dt < 60, {k: rec[k] for k in ("start_mb", "ende_mb", "wachstum_prozent", "dauer_s", "errors", "gespeichert")})
        ctx.close()
    b.close()

summary("P10 Härtetest")
fails = [r for r in RESULTS if not r[1]]
reps = out
json.dump({"laeufe": out, "checks": {"ok": len(RESULTS) - len(fails), "fails": len(fails)}}, open(os.path.join(HERE, "p10-hard.json"), "w"), ensure_ascii=False, indent=1)
if fails:
    raise SystemExit(1)
