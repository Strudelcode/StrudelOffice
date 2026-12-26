"""P10: Tempo-Benchmark (vorher/nachher).

Misst auf der Vorschau:
  - Tippen normal und im 20.000-Wörter-DOCX (Median, p95, Max in ms)
  - Öffnen: 20.000-Wörter-DOCX (bis fertige Wellenlinien), große XLSX, große PPTX
  - Calc 200.000 Formeln: Öffnen, Neuberechnen (sichtbarer Bildschirm), Scrollen
    (Bildrate, Bildaufbau bis zum nächsten Frame)
Rohwerte: docs/p-messung/p10-bench-<stage>.json

Aufruf:
    P10_STAGE=before BASE=https://strudeloffice-2lqdr6-preview.freebuff.site/ python3 docs/p-messung/p10_bench.py
"""
import os, sys, json, time, statistics

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "m-messung"))
from k_common import *

STAGE = os.environ.get("P10_STAGE", "after")
BASE = os.environ.get("BASE", "https://strudeloffice-2lqdr6-preview.freebuff.site/") + f"?v=p10{STAGE}"
OUT = "downloads/p10"
REPORT = {"stage": STAGE, "base": BASE}


def fresh(p):
    b, ctx, pg, errs = launch(p, 1280, 800)
    pg.set_default_timeout(30000)
    home(pg, base=BASE)
    pg.wait_for_selector("#file-input", state="attached")
    pg.evaluate("""() => {
  window.__p10Chg = 0;
  document.getElementById('file-input').addEventListener('change', () => { window.__p10Chg = performance.now(); }, {capture: true});
}""")
    return b, ctx, pg, errs


def attach_input(pg):
    pg.evaluate("""() => {
  window.__p10InputEnd = []; window.__p10InputCount = 0;
  window.addEventListener('input', () => { window.__p10InputCount++; }, true);
  window.addEventListener('input', ev => { window.__p10InputEnd.push(performance.now() - ev.timeStamp); });
}""")


def typing_stats(pg):
    lat = pg.evaluate("() => window.__p10InputEnd.slice()")
    s = sorted(lat)
    return {
        "n": len(lat),
        "median_ms": round(statistics.median(lat), 2) if lat else None,
        "p95_ms": round(s[max(0, int(len(s) * 0.95) - 1)], 2) if s else None,
        "max_ms": round(max(lat), 2) if lat else None,
    }


def open_writer(p, path, expect_errors):
    b, ctx, pg, errs = fresh(p)
    pg.set_input_files("#file-input", os.path.abspath(path))
    t0 = time.perf_counter()
    ready = None
    info = {}
    while time.perf_counter() - t0 < 90:
        info = pg.evaluate("""() => ({
  view: document.querySelector('#app')?.className || '',
  ms: window.__strudelSpellMs ?? null,
  errs: window.__strudelSpellErrors ?? null,
  hl: (window.CSS && CSS.highlights && CSS.highlights.has('wspell')) ? CSS.highlights.get('wspell').size : 0,
  textLen: (document.querySelector('#w-page')?.textContent || '').length
})""")
        if "view-writer" in info["view"] and info["textLen"] > 100000 and info["hl"] == expect_errors:
            ready = (time.perf_counter() - t0) * 1000
            break
        pg.wait_for_timeout(15)
    if ready is not None:
        info["app_ms"] = pg.evaluate("() => (window.__p10Chg && window.__strudelReadyAt) ? Math.round(window.__strudelReadyAt - window.__p10Chg) : null")
        pg.wait_for_timeout(400)
    return b, ctx, pg, errs, ready, info


def open_calc_gross(p, path):
    b, ctx, pg, errs = fresh(p)
    pg.set_input_files("#file-input", os.path.abspath(path))
    t0 = time.perf_counter()
    ready = None
    info = {}
    while time.perf_counter() - t0 < 120:
        info = pg.evaluate("""() => ({
  view: document.querySelector('#app')?.className || '',
  cells: document.querySelectorAll('.calc-cell').length,
  a1: document.querySelector('[data-action="calc:cell:1:1"]')?.innerText?.trim() || '',
  toast: document.querySelector('.toast')?.innerText || ''
})""")
        if "view-calc" in info["view"] and info["cells"] > 10 and ("importiert" in info["toast"] or info["a1"] == "Zeile"):
            ready = (time.perf_counter() - t0) * 1000
            break
        pg.wait_for_timeout(15)
    if ready is not None:
        info["app_ms"] = pg.evaluate("() => (window.__p10Chg && window.__strudelReadyAt) ? Math.round(window.__strudelReadyAt - window.__p10Chg) : null")
        pg.wait_for_timeout(400)
    return b, ctx, pg, errs, ready, info


def open_slides_gross(p, path, slides):
    b, ctx, pg, errs = fresh(p)
    pg.set_input_files("#file-input", os.path.abspath(path))
    t0 = time.perf_counter()
    ready = None
    info = {}
    while time.perf_counter() - t0 < 120:
        info = pg.evaluate("""() => ({
  view: document.querySelector('#app')?.className || '',
  thumbs: document.querySelectorAll('.sl-thumb-wrap').length,
  toast: document.querySelector('.toast')?.innerText || ''
})""")
        if "view-slides" in info["view"] and info["thumbs"] >= slides:
            ready = (time.perf_counter() - t0) * 1000
            break
        pg.wait_for_timeout(15)
    if ready is not None:
        info["app_ms"] = pg.evaluate("() => (window.__p10Chg && window.__strudelReadyAt) ? Math.round(window.__strudelReadyAt - window.__p10Chg) : null")
        pg.wait_for_timeout(400)
    return b, ctx, pg, errs, ready, info


with sync_playwright() as p:
    # ---------- 1) Tippen normal ----------
    b, ctx, pg, errs = fresh(p)
    pg.click('[data-action="home:new:writer"]'); pg.wait_for_selector("#app.view-writer"); pg.wait_for_timeout(400)
    attach_input(pg)
    pg.click("#w-page")
    normal = "Das ist ein normaler Satz ohne Fehler. Noch ein Satz zum Tippen."
    pg.keyboard.type(normal, delay=0)
    pg.wait_for_timeout(500)
    st = typing_stats(pg)
    REPORT["tippen_normal"] = {**st, "zeichen": len(normal), "errors": list(errs)}
    b.close()

    # ---------- 2) Großes DOCX öffnen + Tippen + Nachprüfung ----------
    b, ctx, pg, errs, ready, info = open_writer(p, os.path.join(OUT, "p10-gross.docx"), 10)
    attach_input(pg)
    pg.keyboard.press("Control+End"); pg.wait_for_timeout(250)
    pg.evaluate("() => { window.__p10InputEnd = []; window.__p10InputCount = 0; }")
    typed = "Das ist ein Testwort und ein falschh am Ende."
    pg.keyboard.type(typed, delay=0)
    pg.wait_for_timeout(80)
    st20 = typing_stats(pg)
    pg.wait_for_timeout(500)
    after = pg.evaluate("() => ({ms: window.__strudelSpellMs ?? null, errs: window.__strudelSpellErrors ?? null, hl: (window.CSS && CSS.highlights && CSS.highlights.has('wspell')) ? CSS.highlights.get('wspell').size : 0})")
    REPORT["docx20k"] = {
        "oeffnen_ms": round(ready, 1) if ready else None, "oeffnen_app_ms": info.get("app_ms"), "spell_ms": info.get("ms"),
        "markiert": info.get("hl"), "zeichen": info.get("textLen"),
        "tippen": {**st20, "zeichen": len(typed)},
        "nachpruefung_ms": after.get("ms"), "fehler_danach": after.get("errs"),
        "errors": list(errs),
    }
    b.close()

    # ---------- 3) Große XLSX öffnen ----------
    b, ctx, pg, errs, ready, info = open_calc_gross(p, os.path.join(OUT, "p10-gross.xlsx"))
    REPORT["xlsx_gross"] = {"oeffnen_ms": round(ready, 1) if ready else None, "oeffnen_app_ms": info.get("app_ms"), "info": info, "errors": list(errs)}
    b.close()

    # ---------- 4) Große PPTX öffnen ----------
    b, ctx, pg, errs, ready, info = open_slides_gross(p, os.path.join(OUT, "p10-gross.pptx"), 120)
    REPORT["pptx_gross"] = {"oeffnen_ms": round(ready, 1) if ready else None, "oeffnen_app_ms": info.get("app_ms"), "info": info, "errors": list(errs)}
    b.close()

    # ---------- 5) Calc 200.000 Formeln ----------
    b, ctx, pg, errs = fresh(p)
    pg.set_input_files("#file-input", os.path.abspath(os.path.join(OUT, "p10-calc-200k.xlsx")))
    t0 = time.perf_counter(); ready = None; cinfo = {}
    while time.perf_counter() - t0 < 180:
        cinfo = pg.evaluate("""() => ({
  view: document.querySelector('#app')?.className || '',
  cells: document.querySelectorAll('.calc-cell').length,
  a1: document.querySelector('[data-action="calc:cell:1:1"]')?.innerText?.trim() || '',
  toast: document.querySelector('.toast')?.innerText || ''
})""")
        if "view-calc" in cinfo["view"] and cinfo["cells"] > 10 and ("importiert" in cinfo["toast"] or cinfo["a1"] == "Wert"):
            ready = (time.perf_counter() - t0) * 1000
            break
        pg.wait_for_timeout(15)
    pg.wait_for_timeout(600)
    # Neuberechnen (Bildschirm sofort neu aufbauen): Register „Formeln“ öffnen,
    # damit der Knopf sichtbar ist.
    heap_calc_before = pg.evaluate("() => performance.memory ? Math.round(performance.memory.usedJSHeapSize / 1048576 * 100) / 100 : null")
    pg.click('[data-action="calc:tab:formulas"]'); pg.wait_for_timeout(120)
    recalc_ms = pg.evaluate("""() => {
  const b = [...document.querySelectorAll('[data-action="calc:recalc"]')].find(e => e.offsetParent !== null);
  if (!b) return -1;
  const t0 = performance.now(); b.click(); return performance.now() - t0;
}""")
    pg.wait_for_timeout(250)
    # Alle 200.000 Formeln einmal komplett durchrechnen (Diagnosefunktion).
    recalc_all = pg.evaluate("() => window.__strudelCalcRecalcAll ? window.__strudelCalcRecalcAll() : null")
    heap_calc_after = pg.evaluate("() => performance.memory ? Math.round(performance.memory.usedJSHeapSize / 1048576 * 100) / 100 : null")
    # Scrollen: 60 Schritte à 16 ms, ~40 px; Bildrate + Bildaufbau bis nächster Frame
    scroll = pg.evaluate("""async () => {
  const sc = document.getElementById('calc-scroll');
  if (!sc) return null;
  sc.scrollTop = 0; sc.scrollLeft = 0;
  await new Promise(r => setTimeout(r, 120));
  const frames = [], builds = [];
  let active = true;
  const onScroll = () => {
    const t = performance.now();
    requestAnimationFrame(() => builds.push(performance.now() - t));
  };
  sc.addEventListener('scroll', onScroll, {passive: true});
  const t0 = performance.now();
  const loop = (t) => { frames.push(t); if (active) requestAnimationFrame(loop); };
  requestAnimationFrame(loop);
  let step = 0;
  await new Promise(resolve => {
    const iv = setInterval(() => {
      sc.scrollTop += 120;
      step++;
      if (step >= 60) { clearInterval(iv); setTimeout(resolve, 120); }
    }, 16);
  });
  active = false;
  await new Promise(r => setTimeout(r, 80));
  sc.removeEventListener('scroll', onScroll);
  const dur = frames.length > 1 ? (frames[frames.length - 1] - frames[0]) : 1;
  const gaps = [];
  for (let i = 1; i < frames.length; i++) gaps.push(frames[i] - frames[i - 1]);
  gaps.sort((a, b) => a - b);
  builds.sort((a, b) => a - b);
  const q = (arr, p) => arr.length ? arr[Math.min(arr.length - 1, Math.max(0, Math.ceil(arr.length * p) - 1))] : null;
  return {
    fps: frames.length > 1 ? (frames.length - 1) * 1000 / dur : 0,
    frames: frames.length, steps: step, duration_ms: dur,
    frame_p95_ms: q(gaps, 0.95), frame_max_ms: gaps.length ? gaps[gaps.length - 1] : null,
    builds: builds.length,
    build_median_ms: builds.length ? builds[Math.floor(builds.length / 2)] : null,
    build_p95_ms: q(builds, 0.95), build_max_ms: builds.length ? builds[builds.length - 1] : null,
    scrollTop: sc.scrollTop, cells: document.querySelectorAll('.calc-cell').length,
    visText: document.querySelector('[data-action="calc:cell:1:1"]')?.innerText || ''
  };
}""")
    REPORT["calc200k"] = {
        "oeffnen_ms": round(ready, 1) if ready else None,
        "recalc_bildschirm_ms": round(recalc_ms, 2) if isinstance(recalc_ms, (int, float)) else recalc_ms,
        "recalc_200k": {"ms": round(recalc_all[0], 1) if recalc_all else None, "formeln": recalc_all[1] if recalc_all else None, "summe": recalc_all[2] if recalc_all else None},
        "heap_vorher_mb": heap_calc_before, "heap_nachher_mb": heap_calc_after,
        "scroll": scroll, "cells_dom": cinfo.get("cells"), "errors": list(errs),
    }
    b.close()

summary("P10 Benchmark " + STAGE)
fails = [r for r in RESULTS if not r[1]]
REPORT["checks"] = {"ok": len(RESULTS) - len(fails), "fails": len(fails)}
json.dump(REPORT, open(os.path.join(HERE, f"p10-bench-{STAGE}.json"), "w"), ensure_ascii=False, indent=1)
if fails:
    raise SystemExit(1)
