import json, sys, time, traceback
from playwright.sync_api import sync_playwright
from common import URL, launch_args
results = []
failures = []
errors = []

def check(name, cond, detail=""):
    results.append((name, bool(cond), detail))
    if not cond:
        failures.append(f"{name}: {detail}")

def wait(p, ms=600):
    p.wait_for_timeout(ms)

def click(p, sel, ms=500, **kw):
    p.locator(sel).first.click(**kw)
    wait(p, ms)

def text(p, sel):
    try:
        return p.locator(sel).first.inner_text(timeout=4000)
    except Exception as e:
        return f"<<MISSING {sel}: {e}>>"

def run():
    with sync_playwright() as pw:
        browser = pw.chromium.launch(**launch_args())
        ctx = browser.new_context(locale="en-US", viewport={"width": 1440, "height": 1000})
        page = ctx.new_page()
        page.on("pageerror", lambda e: errors.append(str(e)))

        # ---------- First launch (en-US browser) -> choose RU ----------
        page.goto(URL)
        page.wait_for_selector("#lang-chooser", timeout=20000)
        wait(page)
        active = page.locator(".lang-opt.active")
        check("chooser preselects browser language EN", active.get_attribute("data-action") == "lang:choose:en")
        badge = text(page, ".lang-opt.active .lang-badge")
        check("chooser marks detected option", "Detected from your browser" in badge, badge)
        check("chooser title EN", "Choose language" in text(page, "#lang-chooser-title"))
        click(page, '[data-action="lang:choose:ru"]')
        check("chooser previews RU title", "Выберите язык" in text(page, "#lang-chooser-title"), text(page, "#lang-chooser-title"))
        check("chooser confirms RU", page.locator(".lang-opt.active").get_attribute("data-action") == "lang:choose:ru")
        click(page, '[data-action="lang:confirm"]', ms=900)
        page.wait_for_selector(".home", timeout=10000)
        check("html lang RU", page.evaluate("document.documentElement.lang") == "ru")
        check("topbar badge RU", text(page, ".tb-lang-code").strip() == "RU", text(page, ".tb-lang-code"))
        home_text = text(page, ".home")
        check("home RU hero", "Писать. Считать. Презентовать." in home_text or "Пишите" in home_text or "Писать" in home_text, home_text[:200])
        check("no German home title", "Schreiben. Rechnen. Präsentieren." not in home_text)
        # Escape closes topbar language menu
        click(page, ".tb-langbtn", ms=300)
        check("lang menu opens", page.locator("#lang-menu").get_attribute("hidden") is None)
        page.keyboard.press("Escape")
        wait(page, 300)
        check("Escape closes lang menu", page.locator("#lang-menu").get_attribute("hidden") is not None)
        check("lang button aria collapsed", page.locator(".tb-langbtn").get_attribute("aria-expanded") == "false")

        # ---------- Writer: Russian seeds, TOC, print, comments ----------
        click(page, '[data-action="home:open:writer"]', ms=900)
        page.wait_for_selector("#w-page", timeout=10000)
        wtext = text(page, "#w-page")
        check("RU writer sample title", "Добро пожаловать в StrudelOffice Writer" in wtext, wtext[:160])
        check("RU writer sample body", "начните печатать" in wtext or "Лента" in wtext, wtext[:300])
        check("no German writer sample", "Willkommen bei StrudelOffice Writer" not in wtext)
        wdraft = json.loads(page.evaluate("localStorage.getItem('strudel.writer.draft')"))
        check("RU writer draft title saved", wdraft.get("title") == "Добро пожаловать", wdraft.get("title"))
        # TOC
        click(page, '[data-action="writer:tab:references"]')
        click(page, '[data-action="writer:toc"]', ms=800)
        wtext2 = text(page, "#w-page")
        check("RU writer TOC heading", "Оглавление" in wtext2, wtext2[:160])
        check("TOC heading not German", "Inhaltsverzeichnis" not in wtext2)
        # Print preview
        click(page, '[data-action="writer:page-numbers"]', ms=400)
        click(page, '[data-action="file:print"]', ms=700)
        page.wait_for_selector("#print-root .pp-title", timeout=5000)
        pp_title = text(page, "#print-root .pp-title")
        pp_sub = text(page, "#print-root .pp-sub")
        pp_foot = text(page, "#print-root .pp-foot")
        pp_pg = text(page, "#print-root .pp-doc .w-pg")
        check("RU writer print title suffix", "Предпросмотр печати" in pp_title, pp_title)
        check("RU writer print hint", "Страница" in pp_sub or "страниц" in pp_sub.lower(), pp_sub)
        check("RU writer print footer tip", "Совет" in pp_foot or "PDF" in pp_foot, pp_foot)
        check("RU writer page footer", "Страница 1 из" in pp_pg, pp_pg)
        check("no German in writer print UI", "Seite" not in pp_pg and "Druckvorschau" not in pp_title, pp_title + " / " + pp_pg)
        click(page, '[data-action="print:close"]', ms=400)

        # Inject user comments/author/title matching catalog words, reload
        page.evaluate("""() => {
          const k='strudel.writer.draft';
          const d=JSON.parse(localStorage.getItem(k));
          d.title='Notizen';
          d.comments=[{id:99, author:'Notizen', date:'2026-01-01T10:00', text:'Notizen', done:false},
                      {id:100, parent:99, author:'Notizen', date:'2026-01-01T10:05', text:'Notizen', done:false}];
          if (!d.paragraphs || !d.paragraphs[0] || !d.paragraphs[0].runs || !d.paragraphs[0].runs[0]) throw new Error('no run');
          d.paragraphs[0].runs[0].comments=[99];
          localStorage.setItem(k, JSON.stringify(d));
        }""")
        page.reload()
        page.wait_for_selector(".home", timeout=10000)
        check("lang persisted after reload", page.evaluate("document.documentElement.lang") == "ru")
        click(page, '[data-action="home:open:writer"]', ms=900)
        page.wait_for_selector("#w-comments", timeout=8000)
        author = text(page, ".w-cmt-author")
        ctext = text(page, ".w-cmt-text")
        rtext = text(page, ".w-cmt-rtext")
        check("comment author preserved", author.strip() == "Notizen", author)
        check("comment text preserved", ctext.strip() == "Notizen", ctext)
        check("comment reply preserved", rtext.strip() == "Notizen", rtext)
        check("writer UI still RU around comments", "Проверка" in text(page, ".ribbon-tabs") or "Рецензирование" in text(page, ".ribbon-tabs"), text(page, ".ribbon-tabs"))
        tb_title = text(page, ".tb-title")
        check("writer titlebar user title preserved", tb_title.strip() == "Notizen", tb_title)
        # Backstage document title protection (writer file tab)
        click(page, '[data-action="writer:tab:file"]', ms=700)
        bs_h1 = text(page, ".bs-h1")
        check("backstage doc title preserved", bs_h1.strip() == "Notizen", bs_h1)
        check("backstage UI RU", "Назад" in text(page, ".backstage") or "Открыть" in text(page, ".backstage"), text(page, ".backstage")[:200])

        # ---------- Slides: Title Only + text box placeholders, presenter, print ----------
        click(page, '[data-action="nav:home"]', ms=800)
        page.wait_for_selector(".home", timeout=8000)
        click(page, '[data-action="home:open:slides"]', ms=900)
        page.wait_for_selector("#sl-stage", timeout=8000)
        check("RU slides title placeholder", "Заголовок презентации" in text(page, "#sl-stage"), text(page, "#sl-stage")[:140])
        page.select_option("#sl-layout", "title-only")
        wait(page, 250)
        click(page, '[data-action="slides:slide:new"]', ms=800)
        stage = text(page, "#sl-stage")
        check("new Title Only slide placeholder RU", "Добавить заголовок" in stage, stage[:200])
        check("new slide placeholder not German", "Titel hinzufügen" not in stage, stage[:200])
        click(page, '[data-action="slides:shape:text"]', ms=800)
        stage2 = text(page, "#sl-stage")
        check("new text box placeholder RU", "Добавить текст" in stage2, stage2[:300])
        check("new text box placeholder not German", "Text hinzufügen" not in stage2)
        # Presenter on last slide (notes empty)
        click(page, '.sb-btn[data-action="slides:present:start"]', ms=900)
        page.wait_for_selector(".sl-present", timeout=6000)
        pres_notes = text(page, ".sl-present-notes")
        pres_hint = text(page, ".sl-present-hint")
        check("presenter empty notes RU", "(нет заметок к этому слайду)" in pres_notes, pres_notes)
        check("presenter notes label RU", "заметки" in pres_notes.lower(), pres_notes)
        check("presenter hint RU", "Слайд" in pres_hint, pres_hint)
        page.keyboard.press("Escape")
        wait(page, 500)
        # Print preview slides
        click(page, '[data-action="file:print"]', ms=800)
        page.wait_for_selector("#print-root .pp-title", timeout=5000)
        sl_title = text(page, "#print-root .pp-title")
        sl_sub = text(page, "#print-root .pp-sub")
        sl_foot = text(page, "#print-root .pp-doc .pr-foot")
        sl_modes = text(page, "#print-root .pp-modes")
        check("slides print title RU", "Предпросмотр печати" in sl_title, sl_title)
        check("slides print hint RU", "Слайд" in sl_sub or "страниц" in sl_sub.lower(), sl_sub)
        check("slides print footer RU", "Слайд 1 /" in sl_foot, sl_foot)
        check("slides print mode labels RU", "Слайды" in sl_modes and "Раздаточные материалы" in sl_modes and "Заметки" in sl_modes, sl_modes)
        click(page, '[data-action="print:slides:mode:handout"]', ms=700)
        ho = text(page, "#print-root .pp-doc")
        check("handout RU label", "Раздаточные материалы" in ho and "Handzettel" not in ho, ho[:400])
        click(page, '[data-action="print:slides:mode:notes"]', ms=700)
        notes_doc = text(page, "#print-root .pp-doc")
        check("notes print RU labels", "заметки" in notes_doc.lower() and "(нет заметок)" in notes_doc.lower() and "Слайд 1 /" in notes_doc, notes_doc[:400])
        check("slides notes print not German", "Folie" not in notes_doc and "Handzettel" not in notes_doc and "(keine Notizen)" not in notes_doc, notes_doc[:400])
        click(page, '[data-action="print:close"]', ms=400)

        # ---------- Calc: Russian seed, pivot raw captures/totals, print footer ----------
        click(page, '[data-action="nav:home"]', ms=800)
        click(page, '[data-action="home:open:calc"]', ms=1000)
        page.wait_for_selector("#calc-grid", timeout=8000)
        calc_body = text(page, ".calc-app") if page.locator(".calc-app").count() else text(page, "body")
        check("RU calc sample", "Обзор продаж" in calc_body or "Выручка" in calc_body, calc_body[:300])
        check("RU calc sheet tab notes", "Обзор" in calc_body, calc_body[:300])
        cjson = json.loads(page.evaluate("localStorage.getItem('strudel.calc.draft')"))
        check("calc draft name RU", cjson.get("name") == "Обзор продаж", cjson.get("name"))
        # Replace two header values with catalog words so nested translation would show
        changed = {"n": 0}
        for sh in cjson.get("sheets", []):
            for entry in (sh.get("cells") or []):
                cell = entry[1]
                inp = cell.get("input")
                if inp == "Выручка":
                    cell["input"] = "Notizen"; changed["n"] += 1
                elif inp == "Затраты":
                    cell["input"] = "Summe"; changed["n"] += 1
        check("modified calc header cells", changed["n"] >= 2, str(changed))
        page.evaluate("(j) => localStorage.setItem('strudel.calc.draft', JSON.stringify(j))", cjson)
        page.reload()
        page.wait_for_selector(".home", timeout=10000)
        click(page, '[data-action="home:open:calc"]', ms=1000)
        page.wait_for_selector("#calc-grid", timeout=8000)
        click(page, '[data-action="calc:cell:3:1"]', ms=250)
        click(page, '[data-action="calc:cell:5:3"]', ms=250, modifiers=["Shift"])
        click(page, '[data-action="calc:tab:data"]', ms=300)
        click(page, '[data-action="calc:pivot"]', ms=500)
        page.wait_for_selector("#pv-dialog", timeout=5000)
        rng = page.input_value("#pv-range")
        check("pivot range from selection", rng == "A3:C5", rng)
        if rng != "A3:C5":
            page.fill("#pv-range", "A3:C5")
            page.dispatch_event("#pv-range", "change")
            wait(page, 400)
        rowval = page.input_value("#pv-row")
        colval = page.input_value("#pv-col")
        valval = page.input_value("#pv-val")
        check("pivot fields are raw user headers", rowval == "Месяц" and colval == "Notizen" and valval == "Summe", f"{rowval}|{colval}|{valval}")
        dialog_text = text(page, "#pv-dialog")
        check("pivot dialog RU UI", "Сводная таблица" in dialog_text and "Pivot-Tabelle erstellen" not in dialog_text, dialog_text[:250])
        click(page, '[data-action="calc:pivot:ok"]', ms=1100)
        content = text(page, "#calc-content")
        check("pivot title localized with raw field", "Сводная таблица: Сумма по полю «Summe»" in content, content[:400])
        check("pivot title did not translate user field", "Сумма»" not in content and "«Заметки»" not in content, content[:400])
        check("pivot raw col header preserved", "Notizen" in content and "Заметки" not in content, content[:400])
        check("pivot totals localized", content.count("Сумма") >= 3 and "Gesamt" not in content, content[:400])
        check("no German pivot leftovers", "Pivot-Tabelle:" not in content and "Gesamt" not in content and " von " not in content, content[:400])
        # Print preview calc
        click(page, '[data-action="file:print"]', ms=800)
        page.wait_for_selector("#print-root .pp-title", timeout=5000)
        cp_title = text(page, "#print-root .pp-title")
        cp_sub = text(page, "#print-root .pp-sub")
        cp_foot = text(page, "#print-root .pp-doc .pr-foot")
        check("calc print title RU", "Предпросмотр печати" in cp_title, cp_title)
        check("calc print hint RU", "лист" in cp_sub.lower() or "Столб" in cp_sub, cp_sub)
        check("calc print footer RU", "Страница 1 из" in cp_foot, cp_foot)
        check("calc print no German footer", "Seite" not in cp_foot, cp_foot)
        click(page, '[data-action="print:close"]', ms=400)

        # ---------- Topbar switch to EN / RU and back (language lives only in the top bar) ----------
        click(page, '[data-action="nav:home"]', ms=700)
        page.wait_for_selector(".home", timeout=6000)
        click(page, ".tb-langbtn", ms=300)
        click(page, '[data-action="lang:set:en"]', ms=800)
        check("topbar switch sets EN lang attr", page.evaluate("document.documentElement.lang") == "en")
        check("topbar switch shows EN badge", text(page, ".tb-lang-code").strip() == "EN")
        check("topbar switch localizes home", "Write. Calculate. Present." in text(page, ".home") or "Rust" in text(page, ".home"), text(page, ".home")[:250])
        check("topbar switch persists EN", page.evaluate("localStorage.getItem('strudel.lang')") == "en", str(page.evaluate("localStorage.getItem('strudel.lang')")))
        check("no settings button, dialog or settings action", page.locator(".tb-settingsbtn, #settings-dialog, [data-action^='settings:']").count() == 0)
        click(page, ".tb-langbtn", ms=300)
        click(page, '[data-action="lang:set:ru"]', ms=800)
        check("topbar switch sets RU lang attr", page.evaluate("document.documentElement.lang") == "ru")
        check("topbar switch shows RU badge", text(page, ".tb-lang-code").strip() == "RU")
        check("topbar switch persists RU", page.evaluate("localStorage.getItem('strudel.lang')") == "ru", str(page.evaluate("localStorage.getItem('strudel.lang')")))
        click(page, ".tb-langbtn", ms=300)
        click(page, '[data-action="lang:set:en"]', ms=800)
        check("topbar switches back EN", page.evaluate("document.documentElement.lang") == "en")
        check("topbar switch persists EN again", page.evaluate("localStorage.getItem('strudel.lang')") == "en")
        ctx.close()

        # ---------- Fresh German browser first launch -> choose EN; EN checks + backstage protection ----------
        ctx2 = browser.new_context(locale="de-DE", viewport={"width": 1440, "height": 1000})
        page2 = ctx2.new_page()
        page2.on("pageerror", lambda e: errors.append(str(e)))
        page2.goto(URL)
        page2.wait_for_selector("#lang-chooser", timeout=20000)
        wait(page2)
        act2 = page2.locator(".lang-opt.active")
        check("chooser preselects browser DE", act2.get_attribute("data-action") == "lang:choose:de", act2.get_attribute("data-action"))
        badge2 = text(page2, ".lang-opt.active .lang-badge")
        check("chooser marks detected DE", "Vom Browser erkannt" in badge2, badge2)
        click(page2, '[data-action="lang:choose:en"]', ms=400)
        check("chooser previews EN", "Choose language" in text(page2, "#lang-chooser-title"))
        click(page2, '[data-action="lang:confirm"]', ms=900)
        page2.wait_for_selector(".home", timeout=10000)
        check("html lang EN after choose", page2.evaluate("document.documentElement.lang") == "en")
        h_en = text(page2, ".home")
        check("EN home hero", "Write. Calculate. Present." in h_en or "Calculate" in h_en, h_en[:300])
        check("no German home hero", "Schreiben. Rechnen. Präsentieren." not in h_en)
        click(page2, '[data-action="home:open:writer"]', ms=900)
        page2.wait_for_selector("#w-page", timeout=8000)
        enw = text(page2, "#w-page")
        check("EN writer sample localized", "Welcome to StrudelOffice Writer" in enw, enw[:160])
        check("no German writer sample EN", "Willkommen" not in enw)
        endraft = json.loads(page2.evaluate("localStorage.getItem('strudel.writer.draft')"))
        check("EN writer draft title", endraft.get("title") == "Welcome", endraft.get("title"))
        click(page2, '[data-action="home:open:slides"]', ms=100) if False else None
        click(page2, '[data-action="nav:home"]', ms=700)
        click(page2, '[data-action="home:open:slides"]', ms=900)
        page2.wait_for_selector("#sl-stage", timeout=8000)
        ens = text(page2, "#sl-stage")
        check("EN slides placeholder", "Presentation Title" in ens, ens[:180])
        check("no German slides placeholder EN", "Präsentationstitel" not in ens)
        click(page2, '[data-action="nav:home"]', ms=700)
        click(page2, '[data-action="home:open:calc"]', ms=1000)
        page2.wait_for_selector("#calc-grid", timeout=8000)
        encl = text(page2, "body")
        check("EN calc sample localized", "Sales overview" in encl or "Sales" in encl, encl[:300])
        check("no German calc sample EN", "Umsatzübersicht" not in encl and "Monat" not in encl, encl[:300])
        # Inject EN comments + title Notizen, reload, test backstage and comments protection
        page2.evaluate("""() => {
          const k='strudel.writer.draft';
          const d=JSON.parse(localStorage.getItem(k));
          d.title='Notizen';
          d.comments=[{id:99, author:'Notizen', date:'2026-01-01T10:00', text:'Notizen', done:false}];
          if (d.paragraphs && d.paragraphs[0] && d.paragraphs[0].runs && d.paragraphs[0].runs[0]) d.paragraphs[0].runs[0].comments=[99];
          localStorage.setItem(k, JSON.stringify(d));
        }""")
        page2.reload()
        page2.wait_for_selector(".home", timeout=10000)
        click(page2, '[data-action="home:open:writer"]', ms=900)
        page2.wait_for_selector("#w-comments", timeout=8000)
        check("EN comment author preserved", text(page2, ".w-cmt-author").strip() == "Notizen", text(page2, ".w-cmt-author"))
        check("EN comment text preserved", text(page2, ".w-cmt-text").strip() == "Notizen", text(page2, ".w-cmt-text"))
        check("EN writer titlebar title preserved", text(page2, ".tb-title").strip() == "Notizen", text(page2, ".tb-title"))
        click(page2, '[data-action="writer:tab:file"]', ms=700)
        bs_en = text(page2, ".bs-h1")
        check("EN backstage title Notizen preserved", bs_en.strip() == "Notizen", bs_en)
        check("EN backstage UI localized", "Open" in text(page2, ".backstage") or "Save" in text(page2, ".backstage"), text(page2, ".backstage")[:200])
        ctx2.close()
        browser.close()

try:
    run()
except Exception as e:
    failures.append("SCRIPT ERROR: " + repr(e) + "\n" + traceback.format_exc())

print("=== CHECKS ===")
for n, ok, d in results:
    print(("PASS " if ok else "FAIL ") + n + ((" | " + d.replace("\n", " ")[:180]) if (not ok and d) else ""))
print(f"=== {sum(1 for _, ok, _ in results if ok)}/{len(results)} passed, {len(failures)} failures ===")
errs = [e for e in errors if "fullscreen" not in e.lower() and "not granted" not in e.lower() and "permission" not in e.lower()]
print("PAGE ERRORS:", errs[:10])
for f in failures:
    print("DETAIL:", f[:800])
if failures:
    sys.exit(1)
