"""P15: Englische Rechtschreibprüfung im Browser.

Prüft auf lokaler Seite oder Vorschau (BASE):
  * EN: normale Sätze mit Monday/London/don't/it's/Alice/Bob ohne rote Wellen
  * EN: typische Fehler (teh, speling, recieve, Quuxelzauber) werden rot markiert
  * EN: Menüband-Hinweis ohne „nur Deutsch“, Statusleiste zeigt Prüfung an
  * EN: Rechtsklick zeigt Vorschläge (spelling), Rechtschreibfenster findet Fehler
  * EN: Wörterbuch nimmt „speling“ auf (überlebt Neuladen), Fehler verschwindet
  * DE: unverändert (falschh markiert, Vorschlag, kein Aus-Hinweis)
  * RU: 0 Wellen, ehrlicher Hinweis in Menüband, Rechtschreibfenster und Statusleiste
  * 0 JS-Fehler, Screenshots shots/p15/
Ergebnis: docs/p-messung/p15-spell-en.json
"""
import os, sys, json, re

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "m-messung"))
from k_common import *

BASE = os.environ.get("BASE", "http://localhost:3000/") + "?v=p15spell"
SHOTS = "shots/p15"
os.makedirs(SHOTS, exist_ok=True)
os.makedirs("downloads/p15", exist_ok=True)
REPORT = {}


def dom_text(pg):
    return pg.evaluate("() => document.body.textContent || ''")


def hl(pg):
    return pg.evaluate("() => (window.CSS && CSS.highlights && CSS.highlights.has('wspell')) ? Array.from(CSS.highlights.get('wspell')).map(r => r.toString()) : []")


def dict_store(pg):
    s = pg.evaluate("() => localStorage.getItem('strudel.writer.dictionary')")
    return json.loads(s) if s else []


def clear_doc(pg):
    pg.evaluate("""() => {
  const p = document.querySelector('#w-page');
  if (!p) return;
  p.focus();
  const nodes = [];
  const w = document.createTreeWalker(p, NodeFilter.SHOW_TEXT);
  let n;
  while ((n = w.nextNode())) { if (n.nodeValue && n.nodeValue.length) nodes.push(n); }
  if (!nodes.length) return;
  const r = document.createRange();
  r.setStart(nodes[0], 0);
  r.setEnd(nodes[nodes.length - 1], nodes[nodes.length - 1].nodeValue.length);
  const s = getSelection(); s.removeAllRanges(); s.addRange(r);
}""")
    pg.wait_for_timeout(160)
    pg.keyboard.press("Backspace")
    pg.wait_for_timeout(300)


def type_text(pg, text, wait=650):
    pg.click("#w-page")
    pg.keyboard.insert_text(text)
    pg.wait_for_timeout(wait)


def rect_of(pg, needle, nth=0):
    return pg.evaluate("""([needle, nth]) => {
  const page = document.querySelector('#w-page');
  if (!page) return null;
  const text = page.innerText;
  let from = 0, idx = -1;
  for (let k = 0; k <= nth; k++) {
    idx = text.indexOf(needle, from);
    if (idx < 0) return null;
    from = idx + needle.length;
  }
  const w = document.createTreeWalker(page, NodeFilter.SHOW_TEXT);
  let n, pos = 0;
  while ((n = w.nextNode())) {
    const val = n.nodeValue || '';
    if (idx >= pos && idx + needle.length <= pos + val.length) {
      const r = document.createRange();
      const s = idx - pos;
      r.setStart(n, s); r.setEnd(n, s + needle.length);
      const rc = r.getBoundingClientRect();
      return [rc.left + rc.width / 2, rc.top + rc.height / 2];
    }
    pos += val.length;
  }
  return null;
}""", [needle, nth])


def right_click(pg, needle, nth=0):
    pos = rect_of(pg, needle, nth)
    assert pos, f"Text nicht gefunden: {needle}"
    pg.mouse.click(pos[0], pos[1], button="right")
    pg.wait_for_timeout(300)
    return pos


def set_lang(pg, lang):
    pg.evaluate("(l) => localStorage.setItem('strudel.lang', l)", lang)
    pg.reload()
    pg.wait_for_selector(".home", timeout=20000)


def new_writer(pg):
    pg.click('[data-action="home:new:writer"]')
    pg.wait_for_selector("#app.view-writer", timeout=15000)
    pg.wait_for_timeout(450)


def open_spell(pg):
    pg.click('[data-action="writer:tab:review"]')
    pg.wait_for_timeout(220)
    pg.click('[data-action="writer:spell-open"]')
    pg.wait_for_selector("#w-spell-dialog", timeout=6000)
    pg.wait_for_timeout(400)


with sync_playwright() as p:
    b, ctx, pg, errs = launch(p, 1280, 800)
    pg.set_default_timeout(12000)
    home(pg, base=BASE)
    set_lang(pg, "en")
    pg.evaluate("() => { localStorage.removeItem('strudel.writer.dictionary'); localStorage.removeItem('strudel.writer.ignored'); }")
    pg.reload()
    pg.wait_for_selector(".home", timeout=20000)
    new_writer(pg)
    clear_doc(pg)
    good = "On Monday I don't think it's wrong for Alice and Bob to visit London."
    type_text(pg, good)
    good_hl = hl(pg)
    check("P15 EN: normaler Text mit Monday/London/don't/it's/Alice/Bob ohne rote Wellen", good_hl == [], good_hl)

    clear_doc(pg)
    text = "On Monday I don't think it's wrong for Alice and Bob to visit London. This is teh speling test with a recieve mistake and Quuxelzauber."
    type_text(pg, text)
    got = hl(pg)
    check("P15 EN: Fehler teh, speling, recieve, Quuxelzauber markiert; normale Wörter nicht",
          got == ["teh", "speling", "recieve", "Quuxelzauber"], got)
    REPORT["en_wellen"] = {"text": text, "highlights": got}
    pg.click('[data-action="writer:tab:review"]')
    pg.wait_for_timeout(300)
    rev = dom_text(pg)
    check("P15 EN Menüband: Hinweis nennt Deutsch und Englisch, kein „nur Deutsch“/„German only“",
          ("Deutsch und Englisch" in rev or "German and English" in rev) and not re.search(r"nur für Deutsch|German only|für Deutsch", rev), rev[:260])
    sb = pg.inner_text("#sb-writer-lang")
    check("P15 EN Statusleiste: zeigt „English (United States)“ ohne Aus-Hinweis",
          "English (United States)" in sb and not re.search(r"not checked|ohne Prüfung|без проверки", sb), sb)
    pg.screenshot(path=os.path.join(SHOTS, "p15-en-wellen.png"))

    # Rechtsklick auf speling -> Vorschlag spelling
    right_click(pg, "speling")
    sugs = pg.eval_on_selector_all("#ctx-menu .ctx-sug", "els => els.map(e => e.innerText.trim())")
    check("P15 EN Rechtsklick: Vorschläge sichtbar, darunter spelling", any("spelling" in s for s in sugs) and len(sugs) >= 1, sugs)
    REPORT["en_vorschlaege"] = sugs
    pg.screenshot(path=os.path.join(SHOTS, "p15-en-vorschlaege.png"))
    pg.keyboard.press("Escape")
    pg.wait_for_timeout(200)
    pg.click("#w-page")
    pg.keyboard.press("Control+Home")
    pg.wait_for_timeout(150)

    # Rechtschreibfenster: 4 Fehler, Vorschlag, Wörterbuch
    open_spell(pg)
    count1 = pg.inner_text("#w-sp-count")
    check("P15 EN Rechtschreibfenster: findet die 4 Fehler (1 von 4)", "1" in count1 and "4" in count1 and pg.query_selector("#w-sp-off") is None, count1)
    pg.click('#w-spell-dialog [data-action="writer:spell:next"]')
    pg.wait_for_timeout(300)
    count2 = pg.inner_text("#w-sp-count")
    val2 = pg.input_value("#w-sp-word")
    check("P15 EN Rechtschreibfenster: Blättern zu Fehler 2 (speling), Vorschlag spelling",
          "2" in count2 and val2.lower() == "spelling", [count2, val2])
    pg.screenshot(path=os.path.join(SHOTS, "p15-en-fenster.png"))
    pg.click('#w-spell-dialog [data-action="writer:spell:add"]')
    pg.wait_for_timeout(550)
    store = dict_store(pg)
    hl_after_add = hl(pg)
    count3 = pg.inner_text("#w-sp-count")
    check("P15 EN Wörterbuch: „speling“ aufgenommen, Fehler verschwindet, 3 Fehler übrig",
          any(w.lower() == "speling" for w in store) and "speling" not in hl_after_add and len(hl_after_add) == 3 and "3" in count3,
          [store, hl_after_add, count3])
    REPORT["en_woerterbuch"] = {"store": store, "highlights": hl_after_add}
    pg.screenshot(path=os.path.join(SHOTS, "p15-en-woerterbuch.png"))
    pg.click('button[data-action="writer:spell:close"]')
    pg.wait_for_timeout(300)

    # Wörterbuch überlebt Neuladen, Text bleibt ohne Markierung für speling
    set_lang(pg, "en")
    if pg.locator('[data-action="home:open:writer"]').count():
        pg.click('[data-action="home:open:writer"]')
    else:
        pg.click('[data-action="home:new:writer"]')
    pg.wait_for_selector("#app.view-writer", timeout=15000)
    pg.wait_for_timeout(800)
    persisted = dict_store(pg)
    hl_reload = hl(pg)
    check("P15 EN Wörterbuch: überlebt Neuladen, speling bleibt akzeptiert",
          any(w.lower() == "speling" for w in persisted) and "speling" not in hl_reload and "speling" in pg.inner_text("#w-page"),
          [persisted, hl_reload])
    check("P15 EN Statusleiste nach Neuladen: „English (United States)“", "English (United States)" in pg.inner_text("#sb-writer-lang"), pg.inner_text("#sb-writer-lang"))

    # Deutsch unverändert
    set_lang(pg, "de")
    new_writer(pg)
    clear_doc(pg)
    type_text(pg, "Das ist ein falschh Wort in Berlin.")
    de_hl = hl(pg)
    de_sb = pg.inner_text("#sb-writer-lang")
    check("P15 DE unverändert: falschh markiert, Berlin nicht", de_hl == ["falschh"], de_hl)
    check("P15 DE Statusleiste: „Deutsch (Deutschland)“ ohne Aus-Hinweis", "Deutsch (Deutschland)" in de_sb and "ohne Prüfung" not in de_sb, de_sb)
    pg.click('[data-action="writer:tab:review"]')
    pg.wait_for_timeout(250)
    de_rev = dom_text(pg)
    check("P15 DE Menüband: Hinweis nennt Deutsch und Englisch, kein „nur für Deutsch“",
          "Deutsch und Englisch" in de_rev and "nur für Deutsch" not in de_rev, de_rev[:260])
    right_click(pg, "falschh")
    de_sugs = pg.eval_on_selector_all("#ctx-menu .ctx-sug", "els => els.map(e => e.innerText.trim())")
    check("P15 DE Rechtsklick: Vorschläge weiter vorhanden", len(de_sugs) >= 1 and "falsch" in de_sugs, de_sugs)
    pg.keyboard.press("Escape")
    pg.wait_for_timeout(150)
    open_spell(pg)
    check("P15 DE Rechtschreibfenster: kein Aus-Hinweis, Fehler 1 von 1",
          pg.query_selector("#w-sp-off") is None and "1" in pg.inner_text("#w-sp-count"), pg.inner_text("#w-sp-count"))
    pg.screenshot(path=os.path.join(SHOTS, "p15-de-unveraendert.png"))
    pg.click('button[data-action="writer:spell:close"]')
    pg.wait_for_timeout(250)

    # Russisch: aus, aber ehrlicher Hinweis überall
    set_lang(pg, "ru")
    new_writer(pg)
    clear_doc(pg)
    type_text(pg, "Это простой русский текст без проверки.")
    ru_hl = hl(pg)
    ru_sb = pg.inner_text("#sb-writer-lang")
    check("P15 RU: 0 rote Wellenlinien", ru_hl == [], ru_hl)
    check("P15 RU Statusleiste: Hinweis „без проверки“ sichtbar", "без проверки" in ru_sb, ru_sb)
    pg.click('[data-action="writer:tab:review"]')
    pg.wait_for_timeout(250)
    ru_rev = dom_text(pg)
    check("P15 RU Menüband: ehrlicher Hinweis „В русском проверка выключена“",
          "В русском проверка выключена" in ru_rev and "только для немецкого" not in ru_rev, ru_rev[:260])
    pg.screenshot(path=os.path.join(SHOTS, "p15-ru-hinweis.png"))
    open_spell(pg)
    off = pg.query_selector("#w-sp-off")
    off_txt = off.inner_text() if off else ""
    check("P15 RU Rechtschreibfenster: sichtbarer Aus-Hinweis für Russisch",
          off is not None and "В русском" in off_txt and "красные волнистые линии выключены" in off_txt, off_txt[:200])
    pg.screenshot(path=os.path.join(SHOTS, "p15-ru-fenster.png"))
    pg.click('button[data-action="writer:spell:close"]')
    pg.wait_for_timeout(200)

    check("P15: 0 JS-/Konsolenfehler über alle Sprachen", len(errs) == 0, errs[:3])
    REPORT["checks"] = {"ok": sum(1 for r in RESULTS if r[1]), "fails": sum(1 for r in RESULTS if not r[1])}
    b.close()

summary("P15 Englische Rechtschreibung")
json.dump(REPORT, open(os.path.join(HERE, "p15-spell-en.json"), "w"), ensure_ascii=False, indent=1)
if any(not r[1] for r in RESULTS):
    raise SystemExit(1)
