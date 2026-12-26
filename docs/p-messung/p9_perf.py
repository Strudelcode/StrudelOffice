"""P9: Tempo der Rechtschreibprüfung.

Erzeugt ein DOCX mit genau 20.000 Wörtern (ca. 5.000 verschiedene Wörter,
10 absichtliche Fehler), öffnet es im Writer und misst:
  - Dauer der vollständigen Prüfung (Rust/WASM, __strudelSpellMs) in ms
  - Wanduhr vom Öffnen bis Wellenlinien stehen
  - Tipp-Latenz (Eingabeereignis bis Rust-Handler fertig) in ms
  - Dauer der Nachprüfung nach 180-ms-Schreibpause in ms
Rohwerte: docs/p-messung/p9-perf.json, Testdatei downloads/p9/p9-20k.docx

Aufruf:
    BASE=https://strudeloffice-2lqdr6-preview.freebuff.site/ python3 docs/p-messung/p9_perf.py
"""
import os, sys, json, re, random, time, statistics

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "m-messung"))
from k_common import *

BASE = os.environ.get("BASE", "https://strudeloffice-2lqdr6-preview.freebuff.site/") + "?v=p9perf"
OUT = "downloads/p9"
os.makedirs(OUT, exist_ok=True)
REPORT = {}


def build_docx(path):
    from docx import Document as Docx
    # Häufigkeitsliste + Schreibweise aus derselben Quelle wie die Wortliste
    words = {}
    for line in open("data/de_50k.txt", encoding="utf-8"):
        p = line.split()
        if len(p) == 2 and p[0].strip():
            words.setdefault(p[0].strip().lower(), int(p[1]))
    case_lower, case_exact = set(), set()
    for line in open("data/wortliste.txt", encoding="utf-8"):
        w = line.rstrip("\n")
        if w:
            if w == w.lower():
                case_lower.add(w)
            case_exact.add(w)
    top = sorted(words, key=lambda w: words[w])
    norm = []
    for w in top:
        if not w.isalpha() or not w.isascii():
            continue
        if w in case_lower:
            norm.append(w)                       # klein erlaubt (auch Satzanfang)
        elif (w[:1].upper() + w[1:]) in case_exact:
            norm.append(w[:1].upper() + w[1:])   # Nomen/Eigenname groß
        else:
            continue
        if len(norm) >= 5000:
            break
    # 1000 Absätze x 20 Wörter = 20.000 Wörter
    rng = random.Random(9126)
    paras = []
    for p in range(1000):
        row = [rng.choice(norm) for _ in range(20)]
        first = row[0]
        if first[:1].islower():
            row[0] = first[:1].upper() + first[1:]
        paras.append(row)
    # 10 absichtliche Fehler in Absatz 7, 107, ... (nicht an Position 0)
    err_positions = []
    for k in range(10):
        row = paras[7 + 100 * k]
        pos = 5 + (k % 7)
        row[pos] = "falschh"
        err_positions.append((7 + 100 * k, pos))
    d = Docx()
    for row in paras:
        d.add_paragraph(" ".join(row) + ".")
    d.save(path)
    text = "\n".join(" ".join(r) + "." for r in paras)
    return len(text.split()), len(set(w.lower() for r in paras for w in r)), err_positions


with sync_playwright() as p:
    b, ctx, pg, errs = launch(p, 1280, 800)
    pg.set_default_timeout(20000)
    path = os.path.join(OUT, "p9-20k.docx")
    nwords, nuniq, errpos = build_docx(path)
    home(pg, base=BASE)
    pg.click('[data-action="home:new:writer"]')
    pg.wait_for_selector("#app.view-writer")
    pg.wait_for_timeout(400)
    pg.evaluate("""() => {
  window.__p9InputEnd = []; window.__p9InputCount = 0;
  window.addEventListener('input', () => { window.__p9InputCount++; }, true);
  window.addEventListener('input', ev => { window.__p9InputEnd.push(performance.now() - ev.timeStamp); });
}""")
    # --- Tippen im normalen Dokument (Referenz) ---
    pg.click("#w-page")
    normal_text = "Das ist ein normaler Satz ohne Fehler."
    pg.keyboard.type(normal_text, delay=0)
    pg.wait_for_timeout(900)
    lat_norm = pg.evaluate("() => window.__p9InputEnd.slice()")
    norm_sorted = sorted(lat_norm)
    REPORT["tippen_normal"] = {
        "zeichen": len(normal_text), "input_ereignisse": len(lat_norm),
        "median_ms": round(statistics.median(lat_norm), 2) if lat_norm else None,
        "p95_ms": round(norm_sorted[max(0, int(len(norm_sorted) * 0.95) - 1)], 2) if norm_sorted else None,
        "max_ms": round(max(lat_norm), 2) if lat_norm else None,
    }
    check("P9 Tempo: Tippen im normalen Dokument flüssig (max. Eingabelatenz < 60 ms)", len(lat_norm) == len(normal_text) and max(lat_norm) < 60, [len(lat_norm), round(max(lat_norm), 1) if lat_norm else None, REPORT["tippen_normal"]])
    # --- Vollständige Prüfung beim Öffnen ---
    t0 = time.perf_counter()
    pg.set_input_files("#file-input", os.path.abspath(path))
    ready_ms = None
    while time.perf_counter() - t0 < 60:
        info = pg.evaluate("""() => ({
  ms: window.__strudelSpellMs ?? null,
  errs: window.__strudelSpellErrors ?? null,
  hl: (window.CSS && CSS.highlights && CSS.highlights.has('wspell')) ? CSS.highlights.get('wspell').size : 0,
  textLen: (document.querySelector('#w-page')?.innerText || '').length
})""")
        if info["hl"] == 10 and info["errs"] == 10 and info["textLen"] > 100000:
            ready_ms = (time.perf_counter() - t0) * 1000
            break
        pg.wait_for_timeout(40)
    open_info = info
    check("P9 Tempo: 20.000-Wörter-DOCX geladen, 10 Fehler markiert", nwords == 20000 and ready_ms is not None and open_info["hl"] == 10 and open_info["errs"] == 10, [nwords, nuniq, ready_ms, open_info])
    REPORT["pruefung"] = {
        "woerter": nwords, "verschiedene_woerter": nuniq, "fehler": 10,
        "pruef_ms_rust": open_info["ms"],
        "oeffnen_bis_markiert_ms": round(ready_ms, 1) if ready_ms else None,
        "markiert": open_info["hl"], "text_zeichen": open_info["textLen"],
    }

    # --- Tippen am Dokumentende: Latenz pro Eingabe ---
    pg.keyboard.press("Control+End")
    pg.wait_for_timeout(300)
    pg.evaluate("() => { window.__p9InputEnd = []; window.__p9InputCount = 0; }")
    typed = "Das ist ein Testwort und ein falschh am Ende."
    pg.keyboard.type(typed, delay=0)
    pg.wait_for_timeout(60)
    lat = pg.evaluate("() => window.__p9InputEnd.slice()")
    cnt = pg.evaluate("() => window.__p9InputCount")
    # debounce-Nachprüfung abwarten
    pg.wait_for_timeout(700)
    after = pg.evaluate("() => ({ms: window.__strudelSpellMs ?? null, errs: window.__strudelSpellErrors ?? null, hl: (window.CSS && CSS.highlights && CSS.highlights.has('wspell')) ? CSS.highlights.get('wspell').size : 0})")
    tail_now = pg.inner_text("#w-page")[-80:]
    lat_sorted = sorted(lat)
    p95 = lat_sorted[max(0, int(len(lat_sorted) * 0.95) - 1)] if lat_sorted else None
    REPORT["tippen"] = {
        "getippt": typed, "zeichen": len(typed), "input_ereignisse": cnt,
        "latenz_ms": [round(x, 2) for x in lat],
        "min_ms": round(min(lat), 2) if lat else None,
        "median_ms": round(statistics.median(lat), 2) if lat else None,
        "p95_ms": round(p95, 2) if p95 else None,
        "max_ms": round(max(lat), 2) if lat else None,
        "nachpruefung_ms": after["ms"], "fehler_danach": after["errs"], "markiert_danach": after["hl"],
        "text_ende": tail_now,
    }
    check("P9 Tempo: Tippen im 20.000-Wörter-Dokument bleibt bedienbar (Median < 100 ms, max. < 150 ms)", len(lat) == len(typed) and statistics.median(lat) < 100 and max(lat) < 150, [len(lat), round(statistics.median(lat), 1) if lat else None, round(max(lat), 1) if lat else None])
    check("P9 Tempo: Nachprüfung nach Tipppause erkennt den neuen Fehler (11 von 20.000 Wörtern) und bleibt unter 150 ms", after["errs"] == 11 and after["hl"] == 11 and after["ms"] is not None and after["ms"] < 150, after)
    check("P9 Tempo: keine JS-/Konsolenfehler", len(errs) == 0, errs[:3])
    b.close()

summary("P9 Tempo")
fails = [r for r in RESULTS if not r[1]]
REPORT["checks"] = {"ok": len(RESULTS) - len(fails), "fails": len(fails)}
json.dump(REPORT, open(os.path.join(HERE, "p9-perf.json"), "w"), ensure_ascii=False, indent=1)
if fails:
    raise SystemExit(1)
