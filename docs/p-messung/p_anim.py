"""P1: Slides-Animationsablauf im Browser prüfen.

Vier Animationen auf drei Objekten mit allen drei Startarten:
  Objekt 1 (Titel)      Einblenden, Klick,    0,5 s  -> Start 0,    Ende 500
  Objekt 2 (Untertitel) Von links,  mit,      0,7 s  -> Start 0,    Ende 700
  Objekt 3 (Textfeld)   Einblenden, nach,     1,0 s  -> Start 700,  Ende 1700
  Objekt 1 (Titel)      Von rechts, nach,     0,5 s  -> Start 1700, Ende 2200
Danach folgt ein zweiter Durchlauf. Gemessen werden die berechneten
CSS-Animationen (Name, Dauer, Verzögerung, Füllmodus), Opazität und
Transform der Objekte alle ~40 ms sowie das Ende der Vorschau.

Aufruf:
    BASE=https://strudeloffice-2lqdr6-preview.freebuff.site/ python3 docs/p-messung/p_anim.py
Ergebnis: docs/p-messung/p-anim.json, shots/p1/p1-animation-vorschau.png
"""
import os, sys, json

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "m-messung"))
from k_common import *

BASE = os.environ.get("BASE", "https://strudeloffice-2lqdr6-preview.freebuff.site/") + "?v=p1anim"
SHOTS = "shots/p1"
os.makedirs(SHOTS, exist_ok=True)
REPORT = {}

SAMPLER = """async (ms) => {
  const t0 = performance.now();
  const btn = document.querySelector('[data-action="slides:anim:play"]');
  if (!btn) return {error: 'kein Abspielen-Knopf'};
  btn.click();
  const samples = [];
  while (performance.now() - t0 < ms) {
    await new Promise(r => setTimeout(r, 35));
    const canvas = document.querySelector('#sl-canvas');
    const objs = canvas ? [...canvas.querySelectorAll('.sl-obj')].map(e => {
      const cs = getComputedStyle(e);
      return {txt: (e.innerText || '').trim().slice(0, 24), opacity: +(+cs.opacity).toFixed(3),
              transform: cs.transform, name: cs.animationName, dur: cs.animationDuration,
              delay: cs.animationDelay, fill: cs.animationFillMode,
              hasData: e.hasAttribute('data-object')};
    }) : [];
    samples.push({t: Math.round(performance.now() - t0), playing: !!(canvas && canvas.classList.contains('sl-playing')),
                  badge: !!(canvas && canvas.querySelector('.sl-play-badge')), objs});
  }
  return {samples};
}"""


def by_txt(sample, prefix):
    for o in sample["objs"]:
        if o["txt"].startswith(prefix):
            return o
    return None


def tx(transform):
    if not transform or transform == "none":
        return 0.0
    try:
        return float(transform.split("(")[1].split(",")[4])
    except Exception:
        return 0.0


def analyze(res):
    ss = res.get("samples", [])
    out = {"n": len(ss)}
    if not ss:
        return out
    # erster Sample mit sichtbarer Animation
    anim = next((s for s in ss if s["playing"] and len(s["objs"]) == 3), None)
    if anim is None:
        return out
    o1, o2, o3 = by_txt(anim, "Präsentationstitel"), by_txt(anim, "Untertitel"), by_txt(anim, "Text hinzufügen")
    out["anim"] = {"t": anim["t"], "o1": o1, "o2": o2, "o3": o3}
    # Opazitätsverlauf je Objekt
    out["opacity"] = []
    for s in ss:
        a, b, c = by_txt(s, "Präsentationstitel"), by_txt(s, "Untertitel"), by_txt(s, "Text hinzufügen")
        if a and b and c:
            out["opacity"].append({"t": s["t"], "playing": s["playing"], "o1": a["opacity"], "o2": b["opacity"], "o3": c["opacity"], "tx1": round(tx(a["transform"]), 1)})
    # Start Objekt 3 (nach vorheriger: 700 ms)
    o3_first = next((s["t"] for s in out["opacity"] if s["o3"] > 0.05), None)
    out["o3_start"] = o3_first
    # Plateau Objekt 1 zwischen Ende 1. Animation (500) und Start 2. (1700)
    plateau = [s for s in out["opacity"] if 600 <= s["t"] <= 1600 and s["playing"]]
    out["o1_plateau"] = {"n": len(plateau), "min_opacity": min((s["o1"] for s in plateau), default=None), "max_abs_tx": max((abs(s["tx1"]) for s in plateau), default=None)}
    # Flugphase Objekt 1 (1700..2200)
    fly = [s for s in out["opacity"] if 1700 <= s["t"] <= 2220 and s["playing"]]
    out["o1_fly"] = {"n": len(fly), "max_abs_tx": max((abs(s["tx1"]) for s in fly), default=None), "min_opacity": min((s["o1"] for s in fly), default=None)}
    # Objekt 2: mit vorheriger (Start 0), Ende 700
    mid2 = next((s for s in out["opacity"] if 300 <= s["t"] <= 480), None)
    late2 = next((s for s in out["opacity"] if 800 <= s["t"] <= 1000), None)
    out["o2"] = {"mid_opacity": mid2["o2"] if mid2 else None, "late_opacity": late2["o2"] if late2 else None}
    # Ende der Vorschau
    end = next((s for s in ss if not s["playing"]), None)
    out["end"] = {"t": end["t"] if end else None, "objs": len(end["objs"]) if end else 0,
                  "opacity": [o["opacity"] for o in end["objs"]] if end else [], "badge": end["badge"] if end else None}
    return out


def ok_run(a, label):
    anim = a.get("anim") or {}
    o1, o2, o3 = anim.get("o1") or {}, anim.get("o2") or {}, anim.get("o3") or {}
    check(f"{label}: drei Objekte mit Animationen im Vorschau-DOM", bool(o1 and o2 and o3), anim)
    check(f"{label}: berechnete Animationsfolge je Objekt",
          o1.get("name") == "sl-fade-in, sl-fly-right" and o1.get("dur") == "0.5s, 0.5s" and o1.get("delay") in ("0s, 1.7s", "0s, 1700ms")
          and o2.get("name") == "sl-fly-left" and o2.get("dur") == "0.7s" and o2.get("delay") == "0s"
          and o3.get("name") == "sl-fade-in" and o3.get("dur") == "1s" and o3.get("delay") in ("0.7s", "700ms"),
          {"o1": [o1.get("name"), o1.get("dur"), o1.get("delay")], "o2": [o2.get("name"), o2.get("dur"), o2.get("delay")], "o3": [o3.get("name"), o3.get("dur"), o3.get("delay")]})
    check(f"{label}: Füllmodus erste Animation both, weitere Animation forwards", o1.get("fill") == "both, forwards", o1.get("fill"))
    check(f"{label}: Objekt 3 startet nach vorheriger bei ~700 ms (nicht vorher)", a.get("o3_start") is not None and 630 <= a["o3_start"] <= 900, a.get("o3_start"))
    pl = a.get("o1_plateau") or {}
    check(f"{label}: Objekt 1 bleibt zwischen 600 und 1600 ms voll sichtbar (kein Rückfall auf 0)", pl.get("n", 0) >= 10 and (pl.get("min_opacity") or 0) >= 0.97 and (pl.get("max_abs_tx") or 0) < 0.5, pl)
    fl = a.get("o1_fly") or {}
    check(f"{label}: Objekt 1 gleitet ab ~1700 ms von rechts herein (Transform ändert sich, danach wieder sichtbar)", fl.get("n", 0) >= 6 and (fl.get("max_abs_tx") or 0) > 3, fl)
    o2s = a.get("o2") or {}
    check(f"{label}: Objekt 2 startet mit vorheriger bei 0 ms und ist nach 700 ms voll da", (o2s.get("mid_opacity") or 0) > 0.25 and (o2s.get("late_opacity") or 0) >= 0.98, o2s)
    end = a.get("end") or {}
    check(f"{label}: Vorschau endet nach 2200+250 ms, danach alle Objekte sichtbar, kein Abspiel-Hinweis", end.get("t") is not None and 2280 <= end["t"] <= 2850 and end.get("objs") == 3 and all(x >= 0.99 for x in end.get("opacity") or []) and not end.get("badge"), end)


with sync_playwright() as pw:
    b, ctx, pg, errs = launch(pw, 1280, 800)
    pg.set_default_timeout(9000)
    home(pg, base=BASE)
    pg.click('[data-action="home:new:slides"]'); pg.wait_for_selector("#app.view-slides"); pg.wait_for_timeout(450)
    pg.click('[data-action="slides:tab:insert"]'); pg.wait_for_timeout(150)
    pg.click('[data-action="slides:shape:text"]'); pg.wait_for_timeout(350)
    pg.click('[data-action="slides:tab:animations"]'); pg.wait_for_timeout(200)

    def select_obj(oid):
        pg.evaluate("""(oid) => {
          const e = document.querySelector(`#sl-canvas .sl-obj[data-object="${oid}"]`);
          const r = e.getBoundingClientRect();
          const o = {bubbles: true, cancelable: true, clientX: r.left + r.width / 2, clientY: r.top + r.height / 2, button: 0};
          e.dispatchEvent(new MouseEvent('mousedown', Object.assign({buttons: 1}, o)));
          window.dispatchEvent(new MouseEvent('mouseup', o));
        }""", oid)
        pg.wait_for_timeout(200)

    def add_anim(oid, trigger, dur, effect):
        select_obj(oid)
        # Auslöser nur setzen, wenn gewünscht: der Auslöser-Schalter ändert sonst
        # auch die letzte Animation des gewählten Objekts (hier Objekt 1, Klick).
        if trigger is not None:
            pg.select_option("#sl-anim-trigger", trigger); pg.wait_for_timeout(160)
        # Dauer setzen; bei gleichem Wert change auslösen, damit die Vorgabe greift.
        if pg.input_value("#sl-anim-dur") == str(dur):
            pg.evaluate("() => document.querySelector('#sl-anim-dur').dispatchEvent(new Event('change', {bubbles: true}))"); pg.wait_for_timeout(150)
        else:
            pg.select_option("#sl-anim-dur", str(dur)); pg.wait_for_timeout(160)
        pg.click(f'[data-action="slides:anim:{effect}"]'); pg.wait_for_timeout(350)

    add_anim(1, "click", 500, "fade-in")
    add_anim(2, "with", 700, "fly-left")
    add_anim(4, "after", 1000, "fade-in")
    add_anim(1, None, 500, "fly-right")
    rows = pg.eval_on_selector_all("#anim-list .anim-row", "els => els.map(e => e.innerText.replace(/\\s+/g,' ').trim())")
    check("Animationsliste: 4 Animationen in Reihenfolge (Klick/Mit/Nach/Nach)", len(rows) == 4 and "Einblenden" in rows[0] and "Beim Klick" in rows[0] and "Von links" in rows[1] and "Mit vorheriger" in rows[1] and "Einblenden" in rows[2] and "Nach vorheriger" in rows[2] and "Von rechts" in rows[3] and "Nach vorheriger" in rows[3], rows)
    # Zeitachse öffnen
    pg.click('[data-action="slides:tab:view"]'); pg.wait_for_timeout(180)
    if pg.locator("#sl-timeline").count() == 0 or not pg.locator("#sl-timeline").is_visible():
        pg.click('[data-action="slides:anim:panel"]'); pg.wait_for_timeout(350)
    tl_ok = pg.locator("#sl-timeline").count() == 1 and pg.locator(".sl-tl-row:not(.sl-tl-empty)").count() == 4
    check("Zeitachse: 4 Zeilen mit Balken sichtbar", tl_ok, pg.locator(".sl-tl-row:not(.sl-tl-empty)").count())
    tl_vals = pg.evaluate("() => [...document.querySelectorAll('.sl-tl-row:not(.sl-tl-empty)')].map(r => ({eff: r.querySelector('[data-field^=\"sl-tl:effect\"]')?.value, trig: r.querySelector('[data-field^=\"sl-tl:trigger\"]')?.value, dur: r.querySelector('[data-field^=\"sl-tl:dur\"]')?.value, bar: r.querySelector('.sl-tl-bar')?.getAttribute('style')}))")
    check("Zeitachse: Effekte, Startarten und Dauern gesetzt, Balken versetzt", [x["eff"] for x in tl_vals] == ["fade-in", "fly-right", "fly-left", "fade-in"] and [x["trig"] for x in tl_vals] == ["click", "after", "with", "after"] and [x["dur"] for x in tl_vals] == ["0.5", "0.5", "0.7", "1.0"] and tl_vals[1]["bar"] == "left:42.50%;width:12.50%;" and tl_vals[3]["bar"] == "left:17.50%;width:25.00%;", tl_vals)

    # 1. Durchlauf
    res1 = pg.evaluate(SAMPLER, 2800)
    a1 = analyze(res1)
    REPORT["lauf1"] = a1
    ok_run(a1, "Lauf 1")
    pg.wait_for_timeout(250)
    # 2. Durchlauf
    res2 = pg.evaluate(SAMPLER, 2800)
    a2 = analyze(res2)
    REPORT["lauf2"] = a2
    ok_run(a2, "Lauf 2")
    pg.wait_for_timeout(250)
    # kurzer dritter Lauf nur für das Bild
    pg.click('[data-action="slides:anim:play"]'); pg.wait_for_timeout(1150)
    pg.screenshot(path=os.path.join(SHOTS, "p1-animation-vorschau.png"))
    pg.wait_for_timeout(1600)
    REPORT["errors"] = errs
    check("Animation: keine JS-/Konsolenfehler", len(errs) == 0, errs[:3])
    b.close()
    json.dump(REPORT, open(os.path.join(HERE, "p-anim.json"), "w"), ensure_ascii=False, indent=1)
    summary("P1 Animation")
    print("ANIM", json.dumps({k: {kk: vv for kk, vv in (v or {}).items() if kk != "opacity"} if isinstance(v, dict) else v for k, v in REPORT.items()}, ensure_ascii=False))
