"""P15: Tempo der Rechtschreibprüfung DE/EN (20.000 Wörter).

Erzeugt je Sprache ein DOCX mit 1000 Absätzen à 20 Wörtern (20.000 Wörter,
10 absichtliche Fehler), öffnet es im Writer und misst:
  - volle Prüfung beim Öffnen (__strudelSpellMs / Core / Map)
  - Tipp-Latenz am Dokumentende (Median, Max; Ereignis bis Handler fertig)
  - Nachprüfung nach 180 ms Tipppause (sichtbarer Text)
  - Fehlerzahl und Markierungen
Rohwerte: docs/p-messung/p15-perf.json (TAG=after) bzw. p15-perf-before.json.
Aufruf:
  BASE=http://localhost:3000/ TAG=after python3 docs/p-messung/p15_perf.py
"""
import os, sys, json, random, time, statistics

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "m-messung"))
from k_common import *

BASE = os.environ.get("BASE", "https://strudeloffice-2lqdr6-preview.freebuff.site/") + "?v=p15perf"
TAG = os.environ.get("TAG", "after")
OUTDIR = "downloads/p15"
os.makedirs(OUTDIR, exist_ok=True)
REPORT = {"tag": TAG, "base": BASE}


def build_words(rel, flag):
    words = {}
    for line in open(rel, encoding="utf-8"):
        p = line.split()
        if len(p) == 2 and p[0].strip():
            words.setdefault(p[0].strip().lower(), int(p[1]))
    top = sorted(words, key=lambda w: -words[w])
    out = []
    for w in top:
        if not w.isalpha() or not w.isascii():
            continue
        if len(w) < 2:
            continue
        out.append(w if flag == "en" else w)
        if len(out) >= 5000:
            break
    return out


def build_docx(path, lang, errors):
    from docx import Document as Docx
    if lang == "de":
        norm = build_words("data/de_50k.txt", "de")
        # Großschreibung aus der deutschen Wortliste (wie p9_perf.py)
        case_lower, case_exact = set(), set()
        for line in open("data/wortliste.txt", encoding="utf-8"):
            w = line.rstrip("\n")
            if w:
                if w == w.lower():
                    case_lower.add(w)
                case_exact.add(w)
        fixed = []
        for w in norm:
            if w in case_lower:
                fixed.append(w)
            elif (w[:1].upper() + w[1:]) in case_exact:
                fixed.append(w[:1].upper() + w[1:])
            if len(fixed) >= 5000:
                break
        norm = fixed or norm
    else:
        norm = build_words("data/en_50k.txt", "en")
    rng = random.Random(1526 if lang == "en" else 9126)
    paras = []
    for _ in range(1000):
        row = [rng.choice(norm) for _ in range(20)]
        row[0] = row[0][:1].upper() + row[0][1:]
        paras.append(row)
    for k in range(10):
        row = paras[7 + 100 * k]
        row[5 + (k % 7)] = errors[k % len(errors)]
    d = Docx()
    for row in paras:
        d.add_paragraph(" ".join(row) + ".")
    d.save(path)
    return sum(len(r) for r in paras)


TYPED = {
    "de": "Das ist ein Testwort und ein falschh am Ende.",
    "en": "This is a test word and a speling mistake at the end.",
}
ERRS = {"de": ["falschh", "Wortfehlr"], "en": ["recieve", "speling", "teh", "definately"]}

with sync_playwright() as p:
    b, ctx, pg, errs = launch(p, 1280, 800)
    pg.set_default_timeout(25000)
    for lang in ("de", "en"):
        home(pg, base=BASE)
        pg.evaluate("(l) => localStorage.setItem('strudel.lang', l)", lang)
        pg.reload()
        pg.wait_for_selector(".home", timeout=20000)
        pg.click('[data-action="home:new:writer"]')
        pg.wait_for_selector("#app.view-writer")
        pg.wait_for_timeout(350)
        path = os.path.abspath(os.path.join(OUTDIR, f"p15-20k-{lang}.docx"))
        nwords = build_docx(path, lang, ERRS[lang])
        pg.set_input_files("#file-input", path)
        pg.wait_for_function("() => document.querySelector('#app')?.className === 'view-writer' && document.querySelectorAll('#w-page .w-p').length >= 1000", timeout=60000)
        pg.wait_for_timeout(1800)
        info = pg.evaluate("""() => ({
  ms: (window.__strudelSpellFullMs ?? window.__strudelSpellMs) ?? null,
  core: window.__strudelSpellFullCoreMs ?? window.__strudelSpellCoreMs ?? null,
  map: window.__strudelSpellFullMapMs ?? window.__strudelSpellMapMs ?? null,
  visible: window.__strudelSpellVisibleMs ?? null, scope: window.__strudelSpellScope ?? null,
  errs: window.__strudelSpellErrors ?? null,
  hl: (window.CSS && CSS.highlights && CSS.highlights.has('wspell')) ? CSS.highlights.get('wspell').size : 0,
  words: document.querySelectorAll('#w-page .w-p').length
})""")
        pg.keyboard.press("Control+End")
        pg.wait_for_timeout(300)
        pg.evaluate("""() => {
  window.__p15Lat = []; window.__p15Count = 0;
  window.addEventListener('input', () => { window.__p15Count++; }, true);
  window.addEventListener('input', ev => { window.__p15Lat.push(performance.now() - ev.timeStamp); });
}""")
        typed = TYPED[lang]
        pg.keyboard.type(typed, delay=0)
        pg.wait_for_timeout(700)
        lat = pg.evaluate("() => window.__p15Lat.slice()")
        cnt = pg.evaluate("() => window.__p15Count")
        after = pg.evaluate("""() => ({
  ms: window.__strudelSpellMs ?? null, errs: window.__strudelSpellErrors ?? null,
  hl: (window.CSS && CSS.highlights && CSS.highlights.has('wspell')) ? CSS.highlights.get('wspell').size : 0,
  body: (document.querySelector('#w-page')?.innerText || '').slice(-80)
})""")
        rec = {
            "woerter": nwords, "geprueft_absaetze": info["words"],
            "pruefung_ms": info["ms"], "pruefung_core_ms": info["core"], "pruefung_map_ms": info["map"],
            "sichtbar_ms": info["visible"], "scope": info["scope"],
            "fehler": info["errs"], "markiert": info["hl"],
            "tippen": {
                "zeichen": len(typed), "input_ereignisse": cnt, "lat_ms": [round(x, 2) for x in lat],
                "median_ms": round(statistics.median(lat), 2) if lat else None,
                "max_ms": round(max(lat), 2) if lat else None,
                "min_ms": round(min(lat), 2) if lat else None,
            },
            "nachpruefung_ms": after["ms"], "fehler_danach": after["errs"], "markiert_danach": after["hl"],
            "text_ende": after["body"],
        }
        REPORT[lang] = rec
        check(f"P15 Tempo {lang.upper()}: 20.000-Wörter-Dokument geladen, volle Prüfung gemessen", nwords == 20000 and info["ms"] is not None and (info["errs"] or 0) >= 10, [info])
        check(f"P15 Tempo {lang.upper()}: Tippen Median < 10 ms", len(lat) == len(typed) and lat and statistics.median(lat) < 10, [len(lat), rec["tippen"]])
        check(f"P15 Tempo {lang.upper()}: Nachprüfung nach Tipppause erkennt neuen Fehler", (after["errs"] or 0) >= 11 and (after["hl"] or 0) >= 11 and after["ms"] is not None and after["ms"] < 150, after)
        check(f"P15 Tempo {lang.upper()}: 0 JS-/Konsolenfehler", len(errs) == 0, errs[:3])
        print(lang.upper(), json.dumps({k: rec[k] for k in ("pruefung_ms", "pruefung_core_ms", "pruefung_map_ms", "fehler", "markiert", "nachpruefung_ms", "fehler_danach", "markiert_danach")}, ensure_ascii=False), "tippen", rec["tippen"]["median_ms"], rec["tippen"]["max_ms"], flush=True)
    b.close()

summary("P15 Tempo")
fails = [r for r in RESULTS if not r[1]]
REPORT["checks"] = {"ok": len(RESULTS) - len(fails), "fails": len(fails)}
outname = "p15-perf.json" if TAG == "after" else f"p15-perf-{TAG}.json"
json.dump(REPORT, open(os.path.join(HERE, outname), "w"), ensure_ascii=False, indent=1)
if fails:
    raise SystemExit(1)
