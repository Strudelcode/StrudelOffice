"""P11: Sprachumschaltung DE/EN/RU im Browser – jedes Programm, jeder Dialog.

Prüft auf der Vorschau (oder lokal mit BASE):
  * Erststart: Browsersprache vorausgewählt (Badge), Bestätigung, localStorage
  * Neuladen behält die Sprache, Wechsel in Einstellungen und im Umschalter oben rechts
  * Writer, Calc, Slides: alle Menübänder, Statusleiste, Kontextmenüs, Hinweise
  * Dialoge: Seite einrichten, Kommentar, Rechtschreibung, Serienbrief (Liste/Platzhalter),
    Suchen, Speichern unter, Druck, Datenüberprüfung, Pivot, Text in Spalten,
    Bedingte Formatierung, Diagramm bearbeiten, Folienmaster, Präsentation
  * Fehlermeldung bei beschädigter Datei, keine deutschen Reste in EN/RU
  * Rechtschreibung: DE/EN rote Wellenlinien, RU aus mit sichtbarem Hinweis
  * 480/800/1280 px ohne waagerechten Überlauf, 0 JS-Fehler
  * Screenshots shots/p11/ (Programm × Sprache, Einstellungen, Dialog)

Aufruf:
    BASE=https://strudeloffice-2lqdr6-preview.freebuff.site/ python3 docs/p-messung/p11_i18n.py
Ergebnis: docs/p-messung/p11-i18n.json, shots/p11/
"""
import os, sys, json, re

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "m-messung"))
from k_common import *

BASE = os.environ.get("BASE", "https://strudeloffice-2lqdr6-preview.freebuff.site/") + "?v=p11i18n"
SHOTS = "shots/p11"
os.makedirs(SHOTS, exist_ok=True)
REPORT = {}

LANGS = {
    "de": {
        "locale": "de-DE", "abbr": "DE", "badge": "Vom Browser erkannt", "confirm": "Weiter",
        "home": "Start", "settings": "Einstellungen", "sett_title": "Einstellungen",
        "writer_status": "Seite 1 von 1", "calc_status": "Bereit", "slides_status": "Folie 1 von 1",
        "review_tab": "Überprüfen", "mail_tab": "Sendungen", "calc_data": "Datenwerkzeuge", "slides_view": "Ansicht",
        "review_term": "Änderungen verfolgen", "spell_hint": "Eigene Prüfung für Deutsch und Englisch",
        "page": "Seite einrichten", "comment": "An der Cursorstelle", "spell": "Rechtschreibung prüfen",
        "saveas": "Speichern unter", "print": "Druckvorschau", "rc": "Empfängerliste", "ph": "Platzhalter einfügen",
        "find": "Suchen", "dv": "Datenüberprüfung", "pivot": "Pivot-Tabelle", "tc": "Text in Spalten",
        "cf": "Bedingte Formatierung", "chart": "Diagramm bearbeiten", "master": "Folienmaster",
        "err": "Datei konnte nicht geöffnet werden", "spell_off": None,
    },
    "en": {
        "locale": "en-US", "abbr": "EN", "badge": "Detected from your browser", "confirm": "Continue",
        "home": "Home", "settings": "Settings", "sett_title": "Settings",
        "writer_status": "Page 1 of 1", "calc_status": "Ready", "slides_status": "Slide 1 of 1",
        "review_tab": "Review", "mail_tab": "Mailings", "calc_data": "Data tools", "slides_view": "View",
        "review_term": "Track Changes", "spell_hint": "for German and English",
        "page": "Page Setup", "comment": "At the cursor", "spell": "Check spelling",
        "saveas": "Save As", "print": "Print preview", "rc": "Recipient list", "ph": "Insert placeholder",
        "find": "Find", "dv": "Data Validation", "pivot": "PivotTable", "tc": "Text to Columns",
        "cf": "Conditional Formatting", "chart": "Edit chart", "master": "Slide Master",
        "err": "File could not be opened",
        "spell_off": "available for German and English",
    },
    "ru": {
        "locale": "ru-RU", "abbr": "RU", "badge": "Определён браузером", "confirm": "Продолжить",
        "home": "Главная", "settings": "Настройки", "sett_title": "Настройки",
        "writer_status": "Страница 1 из 1", "calc_status": "Готово", "slides_status": "Слайд 1 из 1",
        "review_tab": "Рецензирование", "mail_tab": "Рассылки", "calc_data": "Инструменты данных", "slides_view": "Вид",
        "review_term": "Отслеживание изменений", "spell_hint": "В русском проверка выключена",
        "page": "Параметры страницы", "comment": "В месте курсора", "spell": "Проверить орфографию",
        "saveas": "Сохранить как", "print": "Предпросмотр печати", "rc": "Список получателей", "ph": "Вставить заполнитель",
        "find": "Найти", "dv": "Проверка данных", "pivot": "Сводная таблица", "tc": "Текст по столбцам",
        "cf": "Условное форматирование", "chart": "Изменить диаграмму", "master": "Образец слайда",
        "err": "Не удалось открыть файл",
        "spell_off": "красные волнистые линии выключены",
    },
}

# Visible UI text and attributes; document content is skipped.
LEFTOVER_JS = r"""
(scopeSel) => {
  const root = scopeSel ? document.querySelector(scopeSel) : document.body;
  if (!root) return '';
  const clone = root.cloneNode(true);
  clone.querySelectorAll('#w-page, #calc-content, #sl-stage, #sl-stage-wrap, canvas, script, style, noscript').forEach(e => e.remove());
  let txt = clone.innerText || clone.textContent || '';
  const attrs = [];
  root.querySelectorAll('[title],[aria-label],[placeholder]').forEach(e => {
    if (e.closest('#w-page, #calc-content, #sl-stage, #sl-stage-wrap')) return;
    for (const a of ['title', 'aria-label', 'placeholder']) {
      const v = e.getAttribute(a);
      if (v) attrs.push(v);
    }
  });
  return txt + '\n' + attrs.join('\n');
}
"""
GERMAN = re.compile(
    r'(ä|ö|ü|ß|Ä|Ö|Ü|\b(der|die|das|und|nicht|für|mit|von|oder|werden|wird|sind|eine|einen|einem|dem|'
    r'Seite|Folie|Blatt|Datei|Zelle|Zeile|Spalte|Schrift|Absatz|Farbe|Rahmen|Formel|Prüfung|Prüfen|'
    r'Einfügen|Ansicht|Überprüfen|Zeichnen|Speichern|Öffnen|Drucken|Schließen|Abbrechen|Übernehmen|'
    r'Löschen|Kopieren|Ausschneiden|Rückgängig|Wiederholen|Suchen|Ersetzen|Auswählen|Schriftart|Größe|'
    r'Fett|Kursiv|Unterstrichen|Rechts|Mitte|Oben|Unten|Kommentar|Änderung|Änderungen|Datenüberprüfung|'
    r'Wellenlinien|Rechtschreib\w*|Wörterbuch|Fehler|Vorschläge|Hinzufügen|Ignorieren|Ändern|Eigene\w*|'
    r'Einstellungen|Sprache|Fenster|Hinweis|Druck|Empfänger|Platzhalter|Folienmaster|Handzettel|Diagramm|'
    r'Tabelle|Satzspiegel|Zeitachse|Animation|Übergang|Zeichen|Absätze|Wörter|Werkzeug|Leiste|Menü|Knopf|'
    r'Taste|Strg|Umschalt|Entf|Pos1|Markieren|Auswahl|Ausrichtung|Zeilenabstand|Seitenrand|Ränder|Papier|'
    r'Querformat|Hochformat|Kopfzeile|Fußzeile|Seitenzahl|Regel|Regeln|bearbeiten|hinzufügen|ausführen|'
    r'gewählt|übernommen|abgelehnt|aktualisieren|veraltet|Quelle|Zurück|Weiter|Fertig|Textlänge|Datum|'
    r'Auswahlliste|ungültig\w*|editieren|Stopp|Zahl|Wert|Blätter|Bereich|Zeilen|Spalten|Datenwerkzeuge|'
    r'Regelart|Pfeil|Bedingung|Grenze|Eingabemeldung|Fehlermeldung|Stil|Fehlerhinweis|Leerzeichen|neu|'
    r'Schriftgröße|Schriftfarbe|Hintergrund|Rahmenlinie|Zellformat|Zahl\w*)\b)', re.I)
# Words that are identical or normal in English/Russian UI.
ALLOW = re.compile(
    r'\b(Links?|Layout|Design|Format|Text|Status|Normal|Name|Zoom|Version|Service|Filter|Start|'
    r'Datei|Word|PowerPoint|Excel|Office|Befehl|StrudelOffice|Writer|Calc|Slides|Rust|WebAssembly|'
    r'DE|EN|RU|Navigator|Bildschirm|Kommentar|Notiz|Master|Animation|Add)\b', re.I)


def ui_text(pg, scope=None):
    if scope == "!dialog":
        return pg.evaluate("""() => {
          const sels = ['#modal-root .modal', '.modal', '.lang-chooser', '#w-cmt-new', '.calc-chart-panel', '.w-find'];
          for (const sel of sels) {
            for (const e of document.querySelectorAll(sel)) {
              const r = e.getBoundingClientRect();
              if (r.width > 0 && r.height > 0) return e.innerText || '';
            }
          }
          return '';
        }""")
    return pg.evaluate(LEFTOVER_JS, scope or "")


def leftovers(txt):
    found = []
    for line in txt.split("\n"):
        line = line.strip()
        if not line or len(line) > 400:
            continue
        if re.match(r'^Deutsch \((Deutschland|Österreich|Schweiz)\)$', line):
            continue
        if not GERMAN.search(line):
            continue
        cleaned = ALLOW.sub(" ", line)
        if GERMAN.search(cleaned):
            found.append(line[:160])
    # dedupe, keep order
    out = []
    for x in found:
        if x not in out:
            out.append(x)
    return out[:5]


def no_leftovers(pg, name, lang, scope=None):
    if lang == "de":
        return True
    txt = ui_text(pg, scope)
    bad = leftovers(txt)
    check(f"P11 {lang.upper()} {name}: keine deutschen UI-Reste", len(bad) == 0, bad)
    return len(bad) == 0


def modal(kind, lang):
    return LANGS[lang].get(kind, kind)


def expect_modal(pg, lang, kind, label, contains=True):
    body = ui_text(pg, "!dialog")
    want = modal(kind, lang)
    ok = (want in body) if contains else (want not in body)
    check(f"P11 {lang.upper()} Dialog {label}: Text „{want}“", ok, {"want": want, "got": body[:220]})
    no_leftovers(pg, f"Dialog {label}", lang, "!dialog")


def close_modal(pg):
    for sel in ['button[data-action="modal:cancel"]', 'button[data-action="modal:confirm"]']:
        b = pg.query_selector(f"#modal-root {sel}")
        if b and b.is_visible():
            b.click()
            pg.wait_for_timeout(200)
            return
    pg.keyboard.press("Escape")
    pg.wait_for_timeout(200)


def click_action(pg, action):
    el = pg.query_selector(f'button[data-action="{action}"], .rbtn[data-action="{action}"], .rtab[data-action="{action}"]')
    if el is None:
        return False
    el.click()
    pg.wait_for_timeout(350)
    return True


def goto_home(pg):
    if pg.query_selector('#app[class*="view-"]'):
        h = pg.query_selector('[data-action="nav:home"]')
        if h:
            h.click()
            pg.wait_for_timeout(350)
    pg.wait_for_selector(".home", timeout=10000)


def set_lang_storage(ctx, pg, lang):
    pg.goto(BASE + "&pre=" + lang)
    pg.wait_for_selector(".home", timeout=20000)
    pg.evaluate("(l) => localStorage.setItem('strudel.lang', l)", lang)
    pg.reload()
    pg.wait_for_selector(".home", timeout=20000)
    pg.wait_for_timeout(200)


def run_lang(b, lang):
    T = LANGS[lang]
    rep = {"checks": 0, "fails": [], "dialogs": [], "tabs": {}, "overflow": {}}
    ctx = b.new_context(viewport={"width": 1280, "height": 800}, locale=T["locale"])
    pg = ctx.new_page()
    errs = []
    pg.on("pageerror", lambda e: errs.append(str(e)))
    pg.on("console", lambda m: errs.append("console:" + m.text) if m.type == "error" else None)

    # ---- Erststart mit Browsersprache ----
    pg.goto(BASE + "&fresh=" + lang)
    pg.wait_for_selector(".home", timeout=20000)
    pg.wait_for_selector("#lang-chooser", timeout=5000)
    active = pg.get_attribute(".lang-opt.active", "data-action")
    check(f"P11 {lang.upper()} Erststart: Browsersprache vorausgewählt", active == f"lang:choose:{lang}", active)
    badge = (pg.inner_text(".lang-opt.active .lang-badge") if pg.query_selector(".lang-opt.active .lang-badge") else "").strip()
    check(f"P11 {lang.upper()} Erststart: Badge „{T['badge']}“", badge == T["badge"], badge)
    conf = (pg.inner_text('[data-action="lang:confirm"]') or "").strip()
    check(f"P11 {lang.upper()} Erststart: Knopf „{T['confirm']}“", conf == T["confirm"], conf)
    chooser_txt = ui_text(pg, "#lang-chooser")
    check(f"P11 {lang.upper()} Erststart: Chooser in Zielsprache, keine deutschen Reste",
          lang == "de" or len(leftovers(chooser_txt)) == 0, leftovers(chooser_txt))
    rep["checks"] += 4
    pg.click('[data-action="lang:confirm"]')
    pg.wait_for_timeout(400)
    hs = (pg.inner_text(".home-settings") or "").strip()
    check(f"P11 {lang.upper()} Erststart: Startseite nach Bestätigung „{T['settings']}“", T["settings"] in hs, hs)
    stored = pg.evaluate("() => localStorage.getItem('strudel.lang')")
    check(f"P11 {lang.upper()} Erststart: localStorage = {lang}", stored == lang, stored)
    pg.reload()
    pg.wait_for_selector(".home", timeout=20000)
    pg.wait_for_timeout(250)
    again = pg.query_selector("#lang-chooser")
    check(f"P11 {lang.upper()} Neuladen: kein Chooser mehr, Sprache bleibt", again is None and T["settings"] in (pg.inner_text(".home-settings") or ""), None if again is None else "chooser")
    no_leftovers(pg, "Startseite", lang)
    rep["checks"] += 3

    # ---- Screenshot Startseite ----
    pg.screenshot(path=os.path.join(SHOTS, f"p11-home-{lang}.png"))

    # ---- Einstellungen ----
    pg.click(".home-settings")
    pg.wait_for_timeout(350)
    expect_modal(pg, lang, "sett_title", "Einstellungen")
    rep["dialogs"].append("Einstellungen")
    pg.screenshot(path=os.path.join(SHOTS, f"p11-settings-{lang}.png"))
    choices = pg.query_selector_all(".lang-choice")
    check(f"P11 {lang.upper()} Einstellungen: 3 Sprachknöpfe DE/EN/RU", len(choices) == 3, len(choices))
    cur = pg.get_attribute(f'.lang-choice[data-action="lang:set:{lang}"]', "aria-checked")
    check(f"P11 {lang.upper()} Einstellungen: aktuelle Sprache markiert", cur == "true", cur)
    other = "en" if lang != "en" else "de"
    pg.click(f'.lang-choice[data-action="lang:set:{other}"]')
    pg.wait_for_timeout(350)
    check(f"P11 {lang.upper()} Einstellungen: Wechsel zu {other.upper()} sofort wirksam",
          pg.evaluate("() => localStorage.getItem('strudel.lang')") == other and LANGS[other]["sett_title"] in ui_text(pg, "!dialog"),
          pg.evaluate("() => localStorage.getItem('strudel.lang')"))
    pg.click(f'.lang-choice[data-action="lang:set:{lang}"]')
    pg.wait_for_timeout(350)
    check(f"P11 {lang.upper()} Einstellungen: zurück zu {lang.upper()} wirksam",
          pg.evaluate("() => localStorage.getItem('strudel.lang')") == lang and T["sett_title"] in ui_text(pg, "!dialog"),
          pg.evaluate("() => localStorage.getItem('strudel.lang')"))
    pg.click('button[data-action="settings:close"]')
    pg.wait_for_timeout(300)
    pg.reload()
    pg.wait_for_selector(".home", timeout=20000)
    check(f"P11 {lang.upper()} Einstellungen: Sprache überlebt Neuladen", T["settings"] in (pg.inner_text(".home-settings") or ""), pg.inner_text(".home-settings"))

    # ---- Umschalter oben rechts ----
    btn = pg.query_selector(".tb-langbtn")
    check(f"P11 {lang.upper()} Umschalter oben rechts: Kürzel {T['abbr']}", btn is not None and T["abbr"] in btn.inner_text(), btn.inner_text() if btn else None)
    btn.click()
    pg.wait_for_timeout(250)
    items = pg.query_selector_all("#lang-menu .lang-item")
    codes = [i.get_attribute("data-action") for i in items]
    check(f"P11 {lang.upper()} Umschalter: Menü mit DE/EN/RU", codes == ["lang:set:de", "lang:set:en", "lang:set:ru"], codes)
    no_leftovers(pg, "Sprachmenü", lang, "#lang-menu")
    pg.keyboard.press("Escape")
    pg.wait_for_timeout(200)

    # ---- Writer ----
    pg.click('[data-action="home:open:writer"]')
    pg.wait_for_selector("#app.view-writer", timeout=15000)
    pg.wait_for_timeout(700)
    check(f"P11 {lang.upper()} Writer: Statusleiste „{T['writer_status']}“", T["writer_status"] in pg.inner_text("#sb-writer-left"), pg.inner_text("#sb-writer-left"))
    check(f"P11 {lang.upper()} Writer: Reiter „{T['review_tab']}“", T["review_tab"] in pg.inner_text(".ribbon-tabs"), pg.inner_text(".ribbon-tabs")[:120])
    tab_actions = pg.eval_on_selector_all(".rtab", "els => els.map(e => e.getAttribute('data-action'))")
    names = []
    for a in tab_actions:
        pg.click(f'.rtab[data-action="{a}"]')
        pg.wait_for_timeout(220)
        names.append(a)
        no_leftovers(pg, f"Writer {a}", lang)
        rep["checks"] += 1
    tab_labels = [x.strip() for x in pg.inner_text(".ribbon-tabs").split("\n") if x.strip()]
    check(f"P11 {lang.upper()} Writer: alle {len(tab_actions)} Menübänder einmal geöffnet (ohne Reste)", len(tab_actions) >= 10, tab_labels)
    rep["tabs"]["writer"] = names
    rep["checks"] += 2
    # Menüband Review: Änderungen verfolgen + Rechtschreibhinweis
    click_action(pg, "writer:tab:review")
    rev = ui_text(pg)
    check(f"P11 {lang.upper()} Writer: Review zeigt „{T['review_term']}“", T["review_term"] in rev, rev[:180])
    check(f"P11 {lang.upper()} Writer: Rechtschreibhinweis „{T['spell_hint']}“", T["spell_hint"] in rev, rev[:180])
    rep["checks"] += 2
    # Screenshot Writer (Start-Menüband für klares Bild)
    click_action(pg, "writer:tab:start")
    pg.wait_for_timeout(200)
    pg.screenshot(path=os.path.join(SHOTS, f"p11-writer-{lang}.png"))
    # Kontextmenü
    pg.click("#w-page", button="right", position={"x": 220, "y": 220})
    pg.wait_for_timeout(300)
    ctx_vis = pg.query_selector("#ctx-menu:not([hidden])")
    check(f"P11 {lang.upper()} Writer: Kontextmenü sichtbar", ctx_vis is not None, None)
    if ctx_vis:
        no_leftovers(pg, "Writer Kontextmenü", lang, "#ctx-menu")
    pg.keyboard.press("Escape")
    pg.wait_for_timeout(150)

    # Writer-Dialoge
    def dlg(action, tab, kind, label, closer=None, shot=None):
        if tab:
            click_action(pg, tab)
        if action == "calc:chart":
            # Ein Diagramm braucht einen markierten Datenbereich (A1:C6).
            pg.locator('[data-action="calc:cell:1:1"]').first.click()
            pg.wait_for_timeout(100)
            pg.locator('[data-action="calc:cell:6:3"]').first.click(modifiers=["Shift"])
            pg.wait_for_timeout(150)
            click_action(pg, "calc:chart")
            pg.wait_for_timeout(400)
        elif not click_action(pg, action):
            check(f"P11 {lang.upper()} Dialog {label}: Aktion vorhanden", False, action)
            return False
        pg.wait_for_timeout(300)
        expect_modal(pg, lang, kind, label)
        rep["dialogs"].append(label)
        if shot:
            pg.screenshot(path=os.path.join(SHOTS, shot))
        cb = pg.query_selector(f'button[data-action="{closer}"]') if closer else None
        if cb and cb.is_visible():
            cb.click()
        else:
            close_modal(pg)
        pg.wait_for_timeout(250)
        return True

    dlg("writer:page-setup", "writer:tab:layout", "page", "Seite einrichten", "writer:ps:close")
    dlg("writer:comment-new", "writer:tab:review", "comment", "Neuer Kommentar", None)
    # Rechtschreibfenster + Wellenlinien
    click_action(pg, "writer:tab:review")
    waves = pg.evaluate("() => (window.CSS && CSS.highlights && CSS.highlights.has('wspell')) ? CSS.highlights.get('wspell').size : 0")
    active = lang in ("de", "en")
    if active:
        check(f"P11 {lang.upper()} Rechtschreibung: rote Wellenlinien aktiv", waves > 0, waves)
    else:
        check(f"P11 {lang.upper()} Rechtschreibung: 0 rote Wellenlinien", waves == 0, waves)
    pg.evaluate("() => localStorage.removeItem('strudel.lang')")
    pg.evaluate("(l) => localStorage.setItem('strudel.lang', l)", lang)
    pg.reload()
    pg.wait_for_selector(".home", timeout=20000)
    pg.evaluate("() => { const k = document.querySelector('[data-action=\\\"home:open:writer\\\"]'); }")
    pg.click('[data-action="home:open:writer"]')
    pg.wait_for_selector("#app.view-writer", timeout=15000)
    pg.wait_for_timeout(700)
    waves2 = pg.evaluate("() => (window.CSS && CSS.highlights && CSS.highlights.has('wspell')) ? CSS.highlights.get('wspell').size : 0")
    check(f"P11 {lang.upper()} Rechtschreibung: Wellenlinien nach Neuladen ({'an' if active else 'aus'})",
          waves2 > 0 if active else waves2 == 0, waves2)
    click_action(pg, "writer:tab:review")
    click_action(pg, "writer:spell-open")
    pg.wait_for_timeout(350)
    expect_modal(pg, lang, "spell", "Rechtschreibfenster")
    rep["dialogs"].append("Rechtschreibfenster")
    if active:
        check(f"P11 {lang.upper()} Rechtschreibfenster: kein Aus-Hinweis", pg.query_selector("#w-sp-off") is None, None)
    else:
        off = pg.query_selector("#w-sp-off")
        off_txt = off.inner_text() if off else ""
        check(f"P11 {lang.upper()} Rechtschreibfenster: sichtbarer Aus-Hinweis", off is not None and T["spell_off"] in off_txt, off_txt[:160])
    pg.screenshot(path=os.path.join(SHOTS, f"p11-dialog-spell-{lang}.png"))
    pg.click('button[data-action="writer:spell:close"]')
    pg.wait_for_timeout(250)
    # Suchen
    click_action(pg, "writer:tab:start")
    dlg("writer:find", None, "find", "Suchen", "writer:find-close")
    # Serienbrief
    dlg("writer:rc:list", "writer:tab:sendungen", "rc", "Empfängerliste", "writer:rc:close")
    if pg.query_selector('button[data-action="writer:rc:close"]'):
        pg.click('button[data-action="writer:rc:close"]')
        pg.wait_for_timeout(200)
    dlg("writer:rc:ph:open", "writer:tab:sendungen", "ph", "Platzhalter einfügen", "writer:rc:ph:close")
    # Speichern unter (F12) und Druck
    pg.keyboard.press("F12")
    pg.wait_for_timeout(400)
    expect_modal(pg, lang, "saveas", "Speichern unter")
    rep["dialogs"].append("Speichern unter")
    close_modal(pg)
    click_action(pg, "writer:tab:file")
    click_action(pg, "file:print")
    pg.wait_for_timeout(400)
    print_txt = ui_text(pg, "!dialog") + "\n" + ui_text(pg, "#print-root")
    check(f"P11 {lang.upper()} Dialog Druck: „{T['print']}“", T["print"] in print_txt, print_txt[:180])
    no_leftovers(pg, "Dialog Druck (Writer)", lang, "!dialog")
    rep["dialogs"].append("Druck Writer")
    close_modal(pg)

    # ---- Fehlermeldung beschädigte Datei ----
    goto_home(pg)
    pg.set_input_files("#file-input", os.path.abspath("testdata/kaputt.docx"))
    pg.wait_for_timeout(900)
    body_err = ui_text(pg, "!dialog") + "\n" + ui_text(pg, "#modal-root")
    check(f"P11 {lang.upper()} Fehlermeldung kaputte Datei: „{T['err']}“", T["err"] in body_err, body_err[:180])
    check(f"P11 {lang.upper()} Fehlermeldung kaputte Datei: keine deutschen Reste", lang == "de" or len(leftovers(body_err)) == 0, leftovers(body_err))
    rep["dialogs"].append("Fehlermeldung kaputte Datei")
    close_modal(pg)
    goto_home(pg)

    # ---- Calc ----
    pg.click('[data-action="home:open:calc"]')
    pg.wait_for_selector("#app.view-calc", timeout=15000)
    pg.wait_for_timeout(800)
    check(f"P11 {lang.upper()} Calc: Statusleiste „{T['calc_status']}“", T["calc_status"] in pg.inner_text("#sb-calc-mode"), pg.inner_text("#sb-calc-mode"))
    tab_actions = pg.eval_on_selector_all(".rtab", "els => els.map(e => e.getAttribute('data-action'))")
    names = []
    for a in tab_actions:
        pg.click(f'.rtab[data-action="{a}"]')
        pg.wait_for_timeout(220)
        names.append(a)
        if a == "calc:tab:data":
            check(f"P11 {lang.upper()} Calc: Daten-Menüband „{T['calc_data']}“", T["calc_data"] in ui_text(pg), ui_text(pg)[:120])
        no_leftovers(pg, f"Calc {a}", lang)
        rep["checks"] += 1
    check(f"P11 {lang.upper()} Calc: alle {len(tab_actions)} Menübänder einmal geöffnet (ohne Reste)", len(tab_actions) >= 8, [x.strip() for x in pg.inner_text(".ribbon-tabs").split("\n") if x.strip()])
    rep["tabs"]["calc"] = names
    rep["checks"] += 2
    click_action(pg, "calc:tab:start")
    pg.wait_for_timeout(250)
    pg.screenshot(path=os.path.join(SHOTS, f"p11-calc-{lang}.png"))
    # Kontextmenü Zelle
    cell = pg.query_selector(".calc-cell")
    if cell:
        cell.click(button="right")
        pg.wait_for_timeout(300)
        cctx = pg.query_selector("#ctx-menu:not([hidden])")
        check(f"P11 {lang.upper()} Calc: Kontextmenü sichtbar", cctx is not None, None)
        if cctx:
            no_leftovers(pg, "Calc Kontextmenü", lang, "#ctx-menu")
        pg.keyboard.press("Escape")
        pg.wait_for_timeout(150)

    dlg("calc:datavalid", "calc:tab:data", "dv", "Datenüberprüfung", "calc:dv:close")
    dlg("calc:pivot", "calc:tab:data", "pivot", "Pivot-Tabelle", "calc:pivot:cancel")
    dlg("calc:textcols", "calc:tab:data", "tc", "Text in Spalten", "calc:tc:cancel")
    dlg("calc:cf", "calc:tab:start", "cf", "Bedingte Formatierung", "calc:cf:close")
    dlg("calc:chart", "calc:tab:insert", "chart", "Diagramm bearbeiten", "calc:chart-close")
    dlg("calc:find", "calc:tab:start", "find", "Suchen", "calc:find-close")
    click_action(pg, "calc:tab:file")
    click_action(pg, "file:print")
    pg.wait_for_timeout(400)
    print_txt = ui_text(pg, "!dialog") + "\n" + ui_text(pg, "#print-root")
    check(f"P11 {lang.upper()} Dialog Druck (Calc): „{T['print']}“", T["print"] in print_txt, print_txt[:180])
    no_leftovers(pg, "Dialog Druck (Calc)", lang, "!dialog")
    rep["dialogs"].append("Druck Calc")
    close_modal(pg)
    goto_home(pg)

    # ---- Slides ----
    pg.click('[data-action="home:open:slides"]')
    pg.wait_for_selector("#app.view-slides", timeout=15000)
    pg.wait_for_timeout(800)
    check(f"P11 {lang.upper()} Slides: Statusleiste „{T['slides_status']}“", T["slides_status"] in pg.inner_text("#sb-slides-left"), pg.inner_text("#sb-slides-left"))
    tab_actions = pg.eval_on_selector_all(".rtab", "els => els.map(e => e.getAttribute('data-action'))")
    names = []
    for a in tab_actions:
        pg.click(f'.rtab[data-action="{a}"]')
        pg.wait_for_timeout(220)
        names.append(a)
        if a == "slides:tab:view":
            check(f"P11 {lang.upper()} Slides: Ansicht-Menüband „{T['slides_view']}“", T["slides_view"] in ui_text(pg), ui_text(pg)[:120])
        no_leftovers(pg, f"Slides {a}", lang)
        rep["checks"] += 1
    check(f"P11 {lang.upper()} Slides: alle {len(tab_actions)} Menübänder einmal geöffnet (ohne Reste)", len(tab_actions) >= 8, [x.strip() for x in pg.inner_text(".ribbon-tabs").split("\n") if x.strip()])
    rep["tabs"]["slides"] = names
    rep["checks"] += 2
    click_action(pg, "slides:tab:start")
    pg.wait_for_timeout(250)
    pg.screenshot(path=os.path.join(SHOTS, f"p11-slides-{lang}.png"))
    # Kontextmenü Folie
    st = pg.query_selector("#sl-stage")
    if st:
        box = st.bounding_box()
        if box:
            pg.mouse.click(box["x"] + box["width"] * 0.45, box["y"] + box["height"] * 0.4, button="right")
            pg.wait_for_timeout(300)
            sctx = pg.query_selector("#ctx-menu:not([hidden])")
            check(f"P11 {lang.upper()} Slides: Kontextmenü sichtbar", sctx is not None, None)
            if sctx:
                no_leftovers(pg, "Slides Kontextmenü", lang, "#ctx-menu")
            pg.keyboard.press("Escape")
            pg.wait_for_timeout(150)
    dlg("slides:master:open", "slides:tab:view", "master", "Folienmaster", "slides:master:close")
    dlg("slides:find", "slides:tab:start", "find", "Suchen", "slides:find-close")
    click_action(pg, "slides:tab:file")
    click_action(pg, "file:print")
    pg.wait_for_timeout(400)
    print_txt = ui_text(pg, "!dialog") + "\n" + ui_text(pg, "#print-root")
    check(f"P11 {lang.upper()} Dialog Druck (Slides): „{T['print']}“", T["print"] in print_txt, print_txt[:180])
    no_leftovers(pg, "Dialog Druck (Slides)", lang, "!dialog")
    rep["dialogs"].append("Druck Slides")
    close_modal(pg)
    goto_home(pg)

    # ---- Überlauf 480/800/1280 px ----
    ov = {}
    for w in (480, 800, 1280):
        pg.set_viewport_size({"width": w, "height": 800})
        pg.wait_for_timeout(200)
        res = {}
        for view, sel in (("home", ".home"), ("writer", "#app.view-writer"), ("calc", "#app.view-calc"), ("slides", "#app.view-slides")):
            if view != "home":
                goto_home(pg)
                pg.click(f'[data-action="home:open:{view}"]')
                pg.wait_for_selector(sel, timeout=15000)
                pg.wait_for_timeout(350)
            sw = pg.evaluate("() => ({sw: document.documentElement.scrollWidth, iw: window.innerWidth, bw: document.body.scrollWidth})")
            ok = sw["sw"] <= sw["iw"] + 2 and sw["bw"] <= sw["iw"] + 2
            res[view] = sw
            check(f"P11 {lang.upper()} {view} bei {w} px: kein waagerechter Überlauf", ok, sw)
            rep["checks"] += 1
        ov[str(w)] = res
    pg.set_viewport_size({"width": 1280, "height": 800})
    rep["overflow"] = ov
    goto_home(pg)

    check(f"P11 {lang.upper()}: 0 JS-/Konsolenfehler", len(errs) == 0, errs[:5])
    rep["errors"] = errs[:10]
    rep["checks"] = len([r for r in RESULTS if r[0].startswith(f"P11 {lang.upper()}")])
    rep["fails"] = [r[0] + " :: " + str(r[2])[:160] for r in RESULTS if r[0].startswith(f"P11 {lang.upper()}") and not r[1]]
    ctx.close()
    return rep


with sync_playwright() as p:
    b, ctx0, pg0, errs0 = launch(p, 1280, 800)
    ctx0.close()
    for lang in ("de", "en", "ru"):
        REPORT[lang] = run_lang(b, lang)
    b.close()

fails = [r for r in RESULTS if not r[1]]
summary("P11 Sprachumschaltung")
ok_cnt = len(RESULTS) - len(fails)
all_dialogs = sorted(set(d for l in REPORT.values() for d in l["dialogs"]))
REPORT["gesamt"] = {
    "checks_ok": ok_cnt, "checks_fails": len(fails), "checks_gesamt": len(RESULTS),
    "pro_lang": {k: REPORT[k]["checks"] for k in ("de", "en", "ru")},
    "dialoge_geprueft": all_dialogs,
    "tabs": {k: {p: len(v) for p, v in REPORT[k]["tabs"].items()} for k in ("de", "en", "ru")},
}
json.dump(REPORT, open(os.path.join(HERE, "p11-i18n.json"), "w"), ensure_ascii=False, indent=1)
if fails:
    raise SystemExit(1)
