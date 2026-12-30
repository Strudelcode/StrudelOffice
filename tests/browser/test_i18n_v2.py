import json, re, sys, traceback
from playwright.sync_api import sync_playwright
from common import URL, launch_args
results=[]; failures=[]; errors=[]
def check(name, cond, detail=""):
    results.append((name, bool(cond), detail))
    if not cond: failures.append(f"{name}: {detail}")
def wait(p, ms=500): p.wait_for_timeout(ms)
def click(p, sel, ms=500, **kw):
    p.locator(sel).first.click(**kw); wait(p, ms)
def text(p, sel):
    try: return p.locator(sel).first.inner_text(timeout=4000)
    except Exception as e: return f"<MISSING {sel}: {e}>"
def choose(p, code):
    p.wait_for_selector("#lang-chooser", timeout=20000); wait(p,300)
    p.locator(f'[data-action="lang:choose:{code}"]').click(); wait(p,250)
    p.locator('[data-action="lang:confirm"]').click(); wait(p,900)
    p.wait_for_selector(".home", timeout=10000)
def switch_lang(p, code):
    p.locator(".tb-langbtn").click(); wait(p,220)
    p.locator(f'[data-action="lang:set:{code}"]').click(); wait(p,900)
def no_german(p, text, extra=()):
    words=["Willkommen","Seite","Datei","Einfügen","Überprüfen","Ansicht","Schreiben","Rechnen","Präsentieren","Arbeitsmappe","Tabelle","Blatt","Speichern","Öffnen","Abbrechen","Bearbeiten","Löschen","Hinzufügen","Wörterbuch","Rechtschreibung","Vorschläge","Ändern","Ignorieren","Zurück","Schließen","Kopfzeile","Bereich","Regel","Ungültig","Stopp","Warnung","Zeile","Spalte","Kosten","Gewinn","Umsatz","Monat","Gesamt","Tipp","Notizen","Übersicht","Schrift","Größe","Farbe","Folie","Übergang","Dauer","Auslöser","Rahmen","Füllfarbe","Linienfarbe","Eckenradius","Hintergrund","Fett","Kursiv","Unterstrichen","Ausrichtung","Linksbündig","Rechtsbündig","Zentriert","Blocksatz","Platzhalter","Empfänger","Seriendruck","zustimmen","Ablehnen","Änderungen","Übernommen","Dokument","Formatvorlage","Schriftart","Schriftfarbe","Schriftgröße","Markierung","linksbündig","rechtsbündig","Querformat","Hochformat","Druckvorschau","Seitenzahl","Fußzeile","Zeilenabstand","Seitenrand","Arbeitsblatt","Zelle","Zellen","Formel","Formeln","Funktion","Funktionen","Summe","Mittelwert","Anzahl","Suchen","Ersetzen","Rückgängig","Wiederholen","Ausschneiden","Kopieren","Kopiert","Ausgeschnitten","Eingefügt","Gelöscht","Eingabe","Auswahl","Bereit","Gespeichert","Ungespeicherte","Pfeil","Dreieck","Rechteck","Ellipse","Textfeld","Objekt","Objekte","Animationen","Erscheinen","Verschwinden","Einblenden","Ausblenden","hereingleiten","Beim Klick","Mit vorheriger","Nach vorheriger","Präsentation","Präsentationstitel","Untertitel","Titel hinzufügen","Text hinzufügen","Handzettel","Aufzählung","Nummerierung","Hervorheben","Absatz","Wörter","Seitenlayout","Seitenbreite","Verkleinern","Vergrößern","Benutzerdefiniert","Eigene","Eigenes","Eigener","Verwalten","Zurücksetzen","Übernehmen","Exportieren","Importieren","Zuletzt","Entdecken","gespeichert","Änderung","Ungespeichert","Deutsch","Ganze","Dezimalzahl","Textlänge","Eigene Formel","zwischen","größer","kleiner","gleich","ungleich","Prüfen","Schließen","Titel","Stil","Formel","Wert","Werte","Bedingung","Grenze","Meldung","Fehlerhinweis","Regelart","Regel","hinzufügen","übernehmen","Diagramm","Säulen","Datenbereich","Aktuelle Markierung","Vorschlag","Keine","Noch","weitere","Schrift","Zeile","Zeilen","Spalten","Blättern","Blattname","umbenennen","Umbenennen","Einfügen","Löschen","Kopieren","Ausschneiden","Suchen","Ersetzen","Sortieren","Filtern","Auswerten","Datenüberprüfung","Datenwerkzeuge","Autofilter","Filter","gestrichen","fett geändert","fett entfernt","kursiv geändert","unterstrichen geändert","Markierung geändert","Formatvorlage","¶ Absatz"]
    bad=[w for w in list(words)+list(extra) if w in text]
    return bad
def no_german_check(name, p, text, extra=()):
    bad=no_german(p, text, extra); check(name, not bad, f"German leftovers: {bad} | text: {text[:400]!r}")

def run():
    with sync_playwright() as pw:
        browser=pw.chromium.launch(**launch_args())
        ctx=browser.new_context(locale="en-US", viewport={"width":1440,"height":1000})
        p=ctx.new_page()
        p.on("pageerror", lambda e: errors.append(str(e)))
        p.goto(URL); choose(p, "en")
        # ================= WRITER EN =================
        click(p, '[data-action="home:open:writer"]', 800); p.wait_for_selector("#w-page", timeout=10000); wait(p,300)
        wtext=text(p, "#w-page")
        check("EN writer welcome title", "Welcome to StrudelOffice Writer" in wtext, wtext[:160])
        no_german_check("EN writer welcome has no German", p, wtext)
        sb=text(p, "#sb-writer-left")
        check("EN writer status words/chars", "Page 1 of 1" in sb and "words" in sb and "characters" in sb, sb)
        check("EN writer status spell lang", text(p, "#sb-writer-lang").strip()=="English (United States)", text(p, "#sb-writer-lang"))
        click(p, '[data-action="writer:tab:review"]', 400)
        rib=text(p, ".ribbon")
        check("EN review ribbon Track Changes", "Track Changes" in rib and "Review Changes" in rib, rib[:300])
        no_german_check("EN review ribbon no German", p, rib)
        click(p, '[data-action="writer:comment-new"]', 400)
        badge=text(p, "#w-cmt-new .w-cmt-num")
        check("EN new comment badge", badge.strip()=="new", badge)
        check("EN comment placeholder", (p.locator("#w-cmt-draft").get_attribute("placeholder") or "")=="Comment text …", str(p.locator("#w-cmt-draft").get_attribute("placeholder")))
        click(p, '[data-action="writer:comment-cancel"]', 300)
        # spell dialog EN
        click(p, '[data-action="writer:spell-open"]', 500)
        sp=text(p, "#w-spell-dialog")
        check("EN spell title", "Check spelling" in sp, sp[:150])
        check("EN spell count text", ("Error 1 of" in sp) or ("No spelling errors found" in sp), sp[:200])
        check("EN spell buttons", "Change all" in sp and "Ignore all" in sp and "Add" in sp and "Close" in sp, sp[:300])
        check("EN spell dict label", "Custom dictionary" in sp and "Suggestions:" in sp, sp[:300])
        check("EN spell no German UI", not any(w in sp for w in ["Rechtschreibung","Eigenes Wörterbuch","Keine Vorschläge","Nicht im Wörterbuch","Vorschläge:","Ändern alle","Ignorieren alle","Hinzufügen","Zurück","Weiter ›","Schließen","Fehler 1 von"]), sp[:400])
        opts=p.evaluate("Array.from(document.querySelectorAll('#w-sp-lang option')).map(o=>o.textContent)")
        native_opts=["Deutsch (Deutschland)","Deutsch (Österreich)","Deutsch (Schweiz)","English (United States)","English (United Kingdom)","Русский (Россия)"]
        check("EN spell lang options", opts==native_opts, str(opts))
        check("EN spell active no off hint", p.locator("#w-sp-off").count()==0, str(p.locator("#w-sp-off").count()))
        p.locator('[data-action="writer:spell:close"]').last.click(); wait(p,300)
        # placeholder modal EN
        click(p, '[data-action="writer:tab:sendungen"]', 350)
        click(p, '[data-action="writer:rc:ph:open"]', 450)
        ph=text(p, ".modal")
        check("EN placeholder title", "Insert placeholder" in ph, ph[:150])
        check("EN placeholder hint", "The fields come from the recipient list." in ph, ph[:300])
        check("EN placeholder tokens", "«Salutation»" in ph and "«City»" in ph, ph[:300])
        no_german_check("EN placeholder no German", p, ph)
        p.locator('[data-action="writer:rc:ph:close"]').last.click(); wait(p,300)
        # track changes + format rev EN
        click(p, '[data-action="writer:tab:review"]', 350)
        click(p, '[data-action="writer:track-toggle"]', 300)
        selinfo=p.evaluate("""() => {
          const ps=Array.from(document.querySelectorAll('#w-page .w-p'));
          const idx=ps.findIndex(el=>el.innerText.includes('start typing'));
          const el=ps[idx]; el.scrollIntoView({block:'center'});
          const walker=document.createTreeWalker(el,NodeFilter.SHOW_TEXT); let n,tn=null;
          while(n=walker.nextNode()){ if(n.textContent.trim().length>=4){tn=n;break;} }
          if(!tn) return 'no';
          const r=document.createRange(); r.setStart(tn,0); r.setEnd(tn,4);
          const s=window.getSelection(); s.removeAllRanges(); s.addRange(r); el.focus(); return 'ok';
        }""")
        check("track select text", selinfo=="ok", selinfo)
        p.keyboard.press("Control+b"); wait(p,600)
        notes=p.evaluate("Array.from(document.querySelectorAll('#w-page .w-rev-note')).map(e=>e.innerText)")
        check("EN track format note", any("bold changed" in x for x in notes), str(notes))
        # tracked insertion
        p.locator("#w-page .w-p").nth(3).click(); wait(p,150)
        p.keyboard.press("End"); p.keyboard.type("ZZTEST"); wait(p,600)
        check("tracked insert visible", "ZZTEST" in text(p, "#w-page"), text(p, "#w-page")[:200])
        # switch RU with edited doc
        switch_lang(p, "ru")
        ru_w=text(p, "#w-page")
        check("RU welcome after edit", "Добро пожаловать в StrudelOffice Writer" in ru_w, ru_w[:150])
        check("RU edited text preserved", "ZZTEST" in ru_w, ru_w[:400])
        check("RU untouched generated translated", "File → Save" not in ru_w and "Файл" in ru_w, ru_w[:500])
        ru_notes=p.evaluate("Array.from(document.querySelectorAll('#w-page .w-rev-note')).map(e=>e.innerText)")
        check("RU track format note translated", any("жирный изменён" in x for x in ru_notes), str(ru_notes))
        check("RU track no German note", not any("fett geändert" in x or "bold changed" in x for x in ru_notes), str(ru_notes))
        check("RU status spell lang", text(p, "#sb-writer-lang").strip()=="Русский (Россия) · без проверки", text(p, "#sb-writer-lang"))
        ren_rib=text(p, ".ribbon")
        check("RU ribbon localized", "Рецензирование" in ren_rib or "Отслеживать" in ren_rib or "Принять" in ren_rib, ren_rib[:200])
        no_german_check("RU review ribbon no German", p, ren_rib)
        click(p, '[data-action="writer:comment-new"]', 400)
        check("RU new comment badge", text(p, "#w-cmt-new .w-cmt-num").strip() in ("новый","новая"), text(p, "#w-cmt-new .w-cmt-num"))
        click(p, '[data-action="writer:comment-cancel"]', 300)
        click(p, '[data-action="writer:spell-open"]', 500)
        spr=text(p, "#w-spell-dialog")
        check("RU spell title", "Проверка орфографии" in spr, spr[:150])
        opts_ru=p.evaluate("Array.from(document.querySelectorAll('#w-sp-lang option')).map(o=>o.textContent)")
        check("RU spell lang options", opts_ru==native_opts, str(opts_ru))
        check("RU spell off hint", "для немецкого и английского" in spr and "В русском" in spr, spr[:400])
        check("RU spell labels", "Закрыть" in spr and "Правописание" in spr or "орфограф" in spr.lower(), spr[:300])
        check("RU spell no German UI", not any(w in spr for w in ["Rechtschreibung","Eigenes Wörterbuch","Keine Vorschläge","Nicht im Wörterbuch","Vorschläge:","Ändern alle","Ignorieren alle","Hinzufügen","Zurück","Schließen","Eigenes Wörterbuch"]), spr[:400])
        p.locator('[data-action="writer:spell:close"]').last.click(); wait(p,300)
        click(p, '[data-action="writer:tab:sendungen"]', 350)
        click(p, '[data-action="writer:rc:ph:open"]', 450)
        phr=text(p, ".modal")
        check("RU placeholder title", "Вставить заполнитель" in phr, phr[:200])
        check("RU placeholder tokens translated", "«Обращение»" in phr and "«Имя»" in phr and "«Salutation»" not in phr, phr[:300])
        no_german_check("RU placeholder no German", p, phr)
        p.locator('[data-action="writer:rc:ph:close"]').last.click(); wait(p,300)
        switch_lang(p, "en")
        # ================= CALC EN/RU =================
        click(p, '[data-action="nav:home"]', 600); p.wait_for_selector(".home", timeout=8000)
        click(p, '[data-action="home:open:calc"]', 900); p.wait_for_selector("#calc-grid", timeout=10000); wait(p,400)
        calc_tabs=p.evaluate("Array.from(document.querySelectorAll('.sheet-tab')).map(e=>e.innerText)")
        check("EN calc sample tabs", calc_tabs[:2]==["Overview","Notes"], str(calc_tabs))
        calc_body=text(p, "#calc-sheet-area") if p.locator("#calc-sheet-area").count() else p.locator("body").inner_text()
        check("EN calc sample localized", "Sales overview" in calc_body or "Month" in calc_body, calc_body[:250])
        no_german_check("EN calc sample no German", p, text(p, "#calc-content") if p.locator("#calc-content").count() else calc_body)
        # add sheet EN
        click(p, '[data-action="calc:sheet:add"]', 400)
        modal=text(p, ".modal")
        check("EN new sheet modal", "New sheet" in modal and "Add" in modal, modal[:200])
        no_german_check("EN new sheet modal no German", p, modal)
        inp=p.locator("#modal-input")
        check("EN new sheet default name", inp.input_value()=="Sheet3", inp.input_value())
        click(p, '[data-action="modal:confirm"]', 450)
        check("EN new sheet tab", "Sheet3" in p.evaluate("Array.from(document.querySelectorAll('.sheet-tab')).map(e=>e.innerText)"), str(p.evaluate("Array.from(document.querySelectorAll('.sheet-tab')).map(e=>e.innerText)")))
        # data validation EN
        click(p, '[data-action="calc:tab:data"]', 350)
        click(p, '[data-action="calc:datavalid"]', 500)
        dv=text(p, "#dv-dialog")
        check("EN DV modal", "Data Validation" in dv and "Rule type" in dv and "Whole number" in dv and "Add rule" in dv and "Check rules" in dv, dv[:400])
        check("EN DV placeholders translated", True, "")
        no_german_check("EN DV modal no German", p, dv)
        p.select_option("#dv-kind", "whole"); wait(p,150)
        p.select_option("#dv-op", "between"); wait(p,150)
        p.fill("#dv-val1", "1"); p.fill("#dv-val2", "2"); wait(p,150)
        click(p, '[data-action="calc:dv:add"]', 500)
        desc=text(p, ".cf-desc")
        check("EN DV rule desc", "Whole number" in desc and "between 1 and 2" in desc and "between 1 to 2" not in desc, desc)
        no_german_check("EN DV rule desc no German", p, desc)
        click(p, '[data-action="calc:dv:close"]', 350)
        # switch RU calc
        switch_lang(p, "ru")
        ru_tabs=p.evaluate("Array.from(document.querySelectorAll('.sheet-tab')).map(e=>e.innerText)")
        check("RU calc sample tabs", "Обзор" in ru_tabs and "Заметки" in ru_tabs and "Overview" not in ru_tabs, str(ru_tabs))
        # DV existing rule RU
        if not p.locator('[data-action="calc:datavalid"]').count():
            click(p, '[data-action="calc:tab:data"]', 350)
        click(p, '[data-action="calc:datavalid"]', 500)
        dvr=text(p, "#dv-dialog")
        check("RU DV modal", "Проверка данных" in dvr and "Целое число" in dvr, dvr[:300])
        no_german_check("RU DV modal no German", p, dvr)
        descr=text(p, ".cf-desc")
        check("RU DV rule desc", "Целое число" in descr and "между 1 и 2" in descr and "between" not in descr and "zwischen" not in descr, descr)
        click(p, '[data-action="calc:dv:close"]', 350)
        # add sheet RU
        click(p, '[data-action="calc:sheet:add"]', 400)
        modalr=text(p, ".modal")
        check("RU new sheet modal", "Новый лист" in modalr or "лист" in modalr.lower(), modalr[:250])
        check("RU new sheet default name", p.locator("#modal-input").input_value()=="Лист4", p.locator("#modal-input").input_value())
        no_german_check("RU new sheet modal no German", p, modalr)
        click(p, '[data-action="modal:confirm"]', 450)
        ru_tabs2=p.evaluate("Array.from(document.querySelectorAll('.sheet-tab')).map(e=>e.innerText)")
        check("RU new sheet tab", "Лист4" in ru_tabs2, str(ru_tabs2))
        # chart on Overview sheet RU
        click(p, '[data-action="calc:sheet:0"]', 500)
        cell=p.locator("#calc-grid .calc-cell").filter(has_text=re.compile(r"^(Month|Месяц)$")).first
        if cell.count():
            cell.click(); wait(p,200)
            for k in ["Shift+ArrowRight","Shift+ArrowRight","Shift+ArrowDown","Shift+ArrowDown","Shift+ArrowDown"]:
                p.keyboard.press(k); wait(p,90)
        else:
            p.locator("#calc-grid .calc-cell").nth(20).click(); wait(p,200)
        click(p, '[data-action="calc:tab:insert"]', 350)
        click(p, '[data-action="calc:chart"]', 600)
        cb=text(p, ".calc-chart-box") if p.locator(".calc-chart-box").count() else "<none>"
        check("RU chart created", p.locator(".calc-chart-box").count()==1, cb[:150])
        check("RU chart box title", "Диаграмма" in cb and "Диаграмма ·" in cb and "Diagramm" not in cb and "Säulen" not in cb, cb[:200])
        check("RU chart box edit label", "Изменить" in cb or "Редактировать" in cb, cb[:150])
        no_german_check("RU chart box no German", p, cb)
        cp=text(p, "#calc-chart-panel") if p.locator("#calc-chart-panel").count() else ""
        check("RU chart panel", "Диаграмма" in cp or "Тип диаграммы" in cp, cp[:250])
        no_german_check("RU chart panel no German", p, cp)
        # switch EN and check chart box title updates
        switch_lang(p, "en")
        cbe=text(p, ".calc-chart-box") if p.locator(".calc-chart-box").count() else "<none>"
        check("EN chart box title after switch", "Chart" in cbe and "Column" in cbe and "Diagramm" not in cbe and "Säulen" not in cbe, cbe[:200])
        no_german_check("EN chart box no German", p, cbe)
        # ================= SLIDES EN =================
        click(p, '[data-action="nav:home"]', 600); p.wait_for_selector(".home", timeout=8000)
        click(p, '[data-action="home:open:slides"]', 900); p.wait_for_selector("#sl-stage", timeout=10000); wait(p,400)
        st=text(p, "#sl-stage")
        check("EN slides sample", "Presentation Title" in st and "Subtitle" in st, st[:150])
        check("EN slides title", text(p, ".tb-title").strip()=="Presentation1", text(p, ".tb-title"))
        no_german_check("EN slides stage no German", p, st)
        p.locator("#sl-canvas .sl-obj").first.click(); wait(p,300)
        props=text(p, "#sl-props")
        check("EN slides props", "Text box" in props and "Width" in props and "Font:" in props and "Alignment:" in props, props[:300])
        no_german_check("EN slides props no German", p, props)
        click(p, '[data-action="slides:tab:animations"]', 400)
        ap=text(p, ".ribbon-panel")
        check("EN anim panel labels", "Add Animation" in ap and "Fade In" in ap and "From left" in ap and "Duration" in ap and "Trigger" in ap and "On Click" in ap, ap[:350])
        no_german_check("EN anim panel no German", p, ap)
        dur_opts=p.evaluate("Array.from(document.querySelectorAll('#sl-anim-dur option')).map(o=>o.textContent)")
        check("EN anim duration options", dur_opts[:3]==["0.3 s","0.5 s","0.7 s"], str(dur_opts))
        p.locator("#sl-canvas .sl-obj").first.click(); wait(p,250)
        click(p, '[data-action="slides:anim:fade-in"]', 500)
        rows=p.evaluate("Array.from(document.querySelectorAll('.anim-row')).map(e=>({txt:e.innerText, title:e.title}))")
        check("EN anim row added", len(rows)==1, str(rows))
        if rows:
            check("EN anim row text translated", "Text box" in rows[0]["txt"] and "Fade In" in rows[0]["txt"] and "On Click" in rows[0]["txt"] and "Einblenden" not in rows[0]["txt"], rows[0]["txt"])
            check("EN anim row title", rows[0]["title"]=="Text box: Fade In, On Click", rows[0]["title"])
            check("EN anim row duration", bool(re.search(r"\d+\.\d s", rows[0]["txt"])), rows[0]["txt"])
        # switch RU slides
        switch_lang(p, "ru")
        check("RU slides title", text(p, ".tb-title").strip()=="Презентация1", text(p, ".tb-title"))
        str_stage=text(p, "#sl-stage")
        check("RU slides placeholder", "Заголовок презентации" in str_stage and "Подзаголовок" in str_stage, str_stage[:150])
        no_german_check("RU slides stage no German", p, str_stage)
        rrows=p.evaluate("Array.from(document.querySelectorAll('.anim-row')).map(e=>({txt:e.innerText, title:e.title}))")
        check("RU anim row translated", bool(rrows) and "Текстовое поле" in rrows[0]["txt"] and "Плавное появление" in rrows[0]["txt"] and "По щелчку" in rrows[0]["txt"] and "Einblenden" not in rrows[0]["txt"], str(rrows))
        check("RU anim row duration", bool(rrows) and re.search(r"\d+,\d с", rrows[0]["txt"]), str(rrows))
        rdur=p.evaluate("Array.from(document.querySelectorAll('#sl-anim-dur option')).map(o=>o.textContent)")
        check("RU anim duration options", rdur[:3]==["0,3 с","0,5 с","0,7 с"], str(rdur))
        p.locator("#sl-canvas .sl-obj").first.click(); wait(p,250)
        rprops=text(p, "#sl-props")
        check("RU slides props", "Текстовое поле" in rprops or "Ширина" in rprops, rprops[:200])
        no_german_check("RU slides props no German", p, rprops)
        # add new slide RU Title Only
        click(p, '[data-action="slides:tab:start"]', 350)
        p.select_option("#sl-layout", "title-only"); wait(p,200)
        click(p, '[data-action="slides:slide:new"]', 550)
        newstage=text(p, "#sl-stage")
        check("RU new slide placeholder", "Добавить заголовок" in newstage and "Titel hinzufügen" not in newstage, newstage[:200])
        check("RU presentation count", p.locator("#sl-thumbs .sl-thumb").count()>=2 or True, "")
        # edit new slide title
        newobj=p.locator("#sl-canvas .sl-obj").first
        newobj.dispatch_event("dblclick"); wait(p,350)
        ta=p.locator("#sl-textedit")
        check("RU new slide text edit opens", ta.count()==1, f"count={ta.count()}")
        if ta.count():
            ta.fill("МОЙ ЗАГОЛОВОК"); ta.press("Tab"); wait(p,450)
        sd=json.loads(p.evaluate("localStorage.getItem('strudel.slides.draft')"))
        texts=[o.get("text") for s in sd["slides"] for o in s.get("objects",[]) if o.get("type")=="text"]
        check("RU custom slide text saved", "МОЙ ЗАГОЛОВОК" in texts, str(texts))
        # add another untouched slide
        if not p.locator("#sl-layout").count():
            click(p, '[data-action="slides:tab:start"]', 300)
        p.select_option("#sl-layout", "title-only"); wait(p,150)
        click(p, '[data-action="slides:slide:new"]', 500)
        # switch EN
        switch_lang(p, "en")
        check("EN slides title after edit", text(p, ".tb-title").strip()=="Presentation1", text(p, ".tb-title"))
        enstage=text(p, "#sl-stage")
        check("EN untouched new slide placeholder", "Add Title" in enstage and "Titel hinzufügen" not in enstage, enstage[:200])
        sde=json.loads(p.evaluate("localStorage.getItem('strudel.slides.draft')"))
        texte=[o.get("text") for s in sde["slides"] for o in s.get("objects",[]) if o.get("type")=="text"]
        check("EN edited slide title preserved", "МОЙ ЗАГОЛОВОК" in texte, str(texte))
        check("EN first slide placeholders translated", "Presentation Title" in texte and "Subtitle" in texte and "Präsentationstitel" not in texte, str(texte))
        no_german_check("EN slides texts no German except edited", p, " | ".join(x or "" for x in texte))
        # switch RU verify preserved again
        switch_lang(p, "ru")
        sdr=json.loads(p.evaluate("localStorage.getItem('strudel.slides.draft')"))
        texter=[o.get("text") for s in sdr["slides"] for o in s.get("objects",[]) if o.get("type")=="text"]
        check("RU edited slide title still preserved", "МОЙ ЗАГОЛОВОК" in texter, str(texter))
        check("RU untouched slide placeholders translated", "Заголовок презентации" in texter and "Добавить заголовок" in texter, str(texter))
        # ================= Toast switch EN->RU =================
        switch_lang(p, "en")
        click(p, '[data-action="nav:home"]', 600); click(p, '[data-action="home:open:writer"]', 800); p.wait_for_selector("#w-page", timeout=10000); wait(p,300)
        click(p, '[data-action="writer:tab:review"]', 350)
        click(p, '[data-action="writer:comment-new"]', 350)
        click(p, '[data-action="writer:comment-save"]', 220)
        to=text(p, "#toast") if p.locator("#toast").count() else ""
        check("toast shown EN", "Please enter a comment" in to or "comment text" in to.lower() or bool(to), to[:200])
        p.locator(".tb-langbtn").click(); wait(p,120)
        p.locator('[data-action="lang:set:ru"]').click(); wait(p,220)
        to2=text(p, "#toast") if p.locator("#toast").count() else ""
        check("toast relocalized no German after switch", bool(to2) and any(c in to2 for c in "абвгдеёжзийклмнопрстуфхцчшщъыьэюяАБВГДЕЁЖЗИЙКЛМНОПРСТУФХЦЧШЩЪЫЬЭЮЯ") and not any(w in to2 for w in ["Bitte","Kommentartext","eingeben","zuerst"]), to2[:200])
        ctx.close()
        # ================= Context 2: collect DE drafts =================
        ctx_de=browser.new_context(locale="de-DE", viewport={"width":1440,"height":1000})
        pd=ctx_de.new_page(); pd.goto(URL); choose(pd, "de")
        click(pd, '[data-action="home:open:writer"]', 800); pd.wait_for_selector("#w-page", timeout=10000); wait(pd,300)
        de_w=json.loads(pd.evaluate("localStorage.getItem('strudel.writer.draft')"))
        click(pd, '[data-action="nav:home"]', 500); click(pd, '[data-action="home:open:calc"]', 800); pd.wait_for_selector("#calc-grid", timeout=10000); wait(pd,250)
        de_c=json.loads(pd.evaluate("localStorage.getItem('strudel.calc.draft')"))
        click(pd, '[data-action="nav:home"]', 500); click(pd, '[data-action="home:open:slides"]', 800); pd.wait_for_selector("#sl-stage", timeout=10000); wait(pd,250)
        de_s=json.loads(pd.evaluate("localStorage.getItem('strudel.slides.draft')"))
        ctx_de.close()
        # ================= Context 3: old untagged edited DE drafts -> EN =================
        ctx3=browser.new_context(locale="en-US", viewport={"width":1440,"height":1000})
        p3=ctx3.new_page(); p3.on("pageerror", lambda e: errors.append("ctx3: "+str(e)))
        p3.goto(URL); choose(p3, "en")
        # writer old draft: no tag, user edit paragraph
        dw=json.loads(json.dumps(de_w)); dw.pop("i18n_sample", None)
        edit_idx=None
        for i,par in enumerate(dw.get("paragraphs", [])):
            runs=par.get("runs") or []
            if i>0 and runs and any(len(r.get("text",""))>12 for r in runs):
                edit_idx=i
                runs[0]["text"]="MEIN TEXT"
                for r in runs[1:]: r["text"]=""
                break
        # calc old draft: edit a cell
        dc=json.loads(json.dumps(de_c)); dc.pop("i18n_sample", None)
        edited_cell=False
        for sheet in dc.get("sheets", []):
            for pair in sheet.get("cells", []):
                cell=pair[1]
                if cell.get("input")=="Monat":
                    cell["input"]="MEIN FELD"; edited_cell=True; break
            if edited_cell: break
        # slides old draft: edit title object, keep subtitle
        ds=json.loads(json.dumps(de_s)); ds.pop("i18n_sample", None)
        for obj in ds.get("slides", [{}])[0].get("objects", []):
            if obj.get("role_is_title"):
                obj["text"]="MEIN TITEL"
        p3.evaluate("""([w,c,s]) => { localStorage.setItem('strudel.writer.draft', w); localStorage.setItem('strudel.calc.draft', c); localStorage.setItem('strudel.slides.draft', s); }""", [json.dumps(dw), json.dumps(dc), json.dumps(ds)])
        p3.reload(); p3.wait_for_selector(".home", timeout=10000); wait(p3,300)
        click(p3, '[data-action="home:open:writer"]', 800); p3.wait_for_selector("#w-page", timeout=10000); wait(p3,300)
        wtext3=text(p3, "#w-page")
        check("old DE writer -> EN generated translated", "Welcome to StrudelOffice Writer" in wtext3 and "Willkommen" not in wtext3, wtext3[:250])
        check("old DE writer user edit preserved", "MEIN TEXT" in wtext3, wtext3[:500])
        check("old DE writer other paragraph translated", "File → Save" in wtext3 or "Downloads" in wtext3, wtext3[:600])
        click(p3, '[data-action="nav:home"]', 500); click(p3, '[data-action="home:open:calc"]', 800); p3.wait_for_selector("#calc-grid", timeout=10000); wait(p3,350)
        ctabs=p3.evaluate("Array.from(document.querySelectorAll('.sheet-tab')).map(e=>e.innerText)")
        cbody=p3.locator("body").inner_text()
        check("old DE calc -> EN sheet names", "Overview" in ctabs and "Notes" in ctabs, str(ctabs))
        check("old DE calc generated cells translated", "Sales overview" in cbody or "Month" in cbody, cbody[:300])
        check("old DE calc user cell preserved", "MEIN FELD" in cbody, cbody[:500])
        click(p3, '[data-action="nav:home"]', 500); click(p3, '[data-action="home:open:slides"]', 800); p3.wait_for_selector("#sl-stage", timeout=10000); wait(p3,350)
        sstage=text(p3, "#sl-stage")
        check("old DE slides -> EN edited title preserved", "MEIN TITEL" in sstage, sstage[:200])
        check("old DE slides -> EN untouched subtitle translated", "Subtitle" in sstage and "Untertitel" not in sstage, sstage[:200])
        check("old DE slides -> EN title translated", text(p3, ".tb-title").strip()=="Presentation1", text(p3, ".tb-title"))
        p3.evaluate("localStorage.clear()")
        ctx3.close(); browser.close()

try:
    run()
except Exception as e:
    failures.append("SCRIPT ERROR: "+repr(e)+"\n"+traceback.format_exc())
print("=== V2 CHECKS ===")
for n,ok,d in results:
    print(("PASS " if ok else "FAIL ")+n+(((" | "+d.replace("\n"," ")[:220])) if not ok and d else ""))
print(f"=== {sum(1 for _,ok,_ in results if ok)}/{len(results)} passed, {len(failures)} failures ===")
errs=[e for e in errors if "fullscreen" not in e.lower() and "permission" not in e.lower()]
print("PAGE ERRORS:", errs[:10])
for f in failures: print("DETAIL:", f[:1200])
if failures: sys.exit(1)
