import re, sys, base64, traceback
from playwright.sync_api import sync_playwright
from common import URL, launch_args, FIXTURES
results=[]; failures=[]; errors=[]
def check(name, cond, detail=""):
    results.append((name, bool(cond), detail))
    if not cond: failures.append(f"{name}: {detail}")
def wait(p, ms=400): p.wait_for_timeout(ms)
def click(p, sel, ms=450, **kw):
    p.locator(sel).first.click(**kw); wait(p, ms)
def text(p, sel):
    try: return p.locator(sel).first.inner_text(timeout=4000)
    except Exception as e: return f"<MISSING {sel}: {e}>"
def choose(p, code):
    p.wait_for_selector("#lang-chooser", timeout=20000); wait(p,250)
    p.locator(f'[data-action="lang:choose:{code}"]').click(); wait(p,200)
    p.locator('[data-action="lang:confirm"]').click(); wait(p,900)
    p.wait_for_selector(".home", timeout=10000)
def switch_lang(p, code):
    p.locator(".tb-langbtn").click(); wait(p,220)
    p.locator(f'[data-action="lang:set:{code}"]').click(); wait(p,900)
def new_page(browser, lang):
    ctx=browser.new_context(locale="en-US", viewport={"width":1440,"height":1000})
    p=ctx.new_page()
    p.on("pageerror", lambda e: errors.append(str(e)) if "not granted" not in str(e) else None)
    p.goto(URL); choose(p, lang)
    return ctx, p
def toast(p):
    return text(p, "#toast")
def tabs(p):
    return p.evaluate("Array.from(document.querySelectorAll('.sheet-tab')).map(e=>e.innerText)")

def run():
    with sync_playwright() as pw:
        browser=pw.chromium.launch(**launch_args())

        # ================= WRITER EN =================
        ctx, p = new_page(browser, "en")
        click(p, '[data-action="home:open:writer"]', 800); p.wait_for_selector("#w-page", timeout=10000); wait(p,400)
        # ribbon tooltip
        tip = p.locator('[data-action="writer:rc:ph:open"]').get_attribute("title") if False else None
        click(p, '[data-action="writer:tab:sendungen"]', 400)
        tip = p.locator('[data-action="writer:rc:ph:open"]').get_attribute("title") or ""
        check("EN ribbon placeholder tooltip", "«Name»" in tip and "«City»" in tip and "«Ort»" not in tip, tip)
        # recipients live switch
        click(p, '[data-action="writer:rc:open"]', 450) if p.locator('[data-action="writer:rc:open"]').count() else click(p, '[data-action="writer:rc:list"]', 450)
        vals_en = [p.locator(f"#w-rc-0-{k}").input_value() for k in ["salutation","name","street","plz","city"]]
        check("EN recipients sample", vals_en[0]=="Ms." and vals_en[1]=="Jane Doe", str(vals_en))
        p.locator('[data-action="writer:rc:close"]').last.click(); wait(p,350)
        switch_lang(p, "ru")
        click(p, '[data-action="writer:rc:list"]', 450)
        vals_ru = [p.locator(f"#w-rc-0-{k}").input_value() for k in ["salutation","name","street","plz","city"]]
        vals_ru2 = [p.locator(f"#w-rc-1-{k}").input_value() for k in ["salutation","name","city"]]
        check("RU recipients live switch", vals_ru[0]=="Г-жа" and vals_ru[1]=="Иван Иванов" and vals_ru[4]=="Москва" and vals_ru2[0]=="Г-н" and vals_ru2[1]=="Пётр Петров", f"{vals_ru} {vals_ru2}")
        check("RU ribbon placeholder tooltip", "«Имя»" in (p.locator('[data-action="writer:rc:ph:open"]').get_attribute("title") or "") and "«Город»" in (p.locator('[data-action="writer:rc:ph:open"]').get_attribute("title") or ""), str(p.locator('[data-action="writer:rc:ph:open"]').get_attribute("title")))
        # partial edit remains untouched while other values switch
        p.fill("#w-rc-0-name", "Alice Custom"); wait(p,150)
        p.locator('[data-action="writer:rc:close"]').last.click(); wait(p,350)
        switch_lang(p, "en")
        click(p, '[data-action="writer:rc:list"]', 450)
        vals_en2 = [p.locator(f"#w-rc-0-{k}").input_value() for k in ["salutation","name","street","city"]]
        check("EN after partial edit keeps custom name + translates rest", vals_en2[1]=="Alice Custom" and vals_en2[0] in ("Ms.","Mr.") and "Main Street" in vals_en2[2] and vals_en2[3]=="Berlin", str(vals_en2))
        # check row 2 translated EN
        check("EN row2 sample", p.locator("#w-rc-1-name").input_value()=="John Smith", p.locator("#w-rc-1-name").input_value())
        # add empty row, switch RU, finish merge -> default name localized
        click(p, '[data-action="writer:rc:add"]', 350)
        p.locator('[data-action="writer:rc:close"]').last.click(); wait(p,350)
        switch_lang(p, "ru")
        click(p, '[data-action="writer:rc:finish"]', 600)
        bar = text(p, ".w-merge-info")
        # next twice -> third (empty) recipient
        click(p, '[data-action="writer:rc:next"]', 300)
        click(p, '[data-action="writer:rc:next"]', 300)
        who = text(p, ".w-merge-info")
        check("RU empty recipient default name", "Получатель 3" in who and "Empfänger 3" not in who, who)
        switch_lang(p, "en")
        who2 = text(p, ".w-merge-info")
        check("EN empty recipient default name after switch", "Recipient 3" in who2 and "Empfänger 3" not in who2, who2)
        check("merge bar localized", "Mail Merge" in who2 and "Recipient 3 of 3" in who2, who2)
        # print preview head
        click(p, '[data-action="writer:rc:print"]', 700)
        heads = p.evaluate("Array.from(document.querySelectorAll('.pr-merge-head')).map(e=>e.innerText)")
        check("EN print merge head localized", len(heads)>=3 and "Recipient 3 of 3: Recipient 3" in heads[2] and "Empfänger" not in "".join(heads), str(heads))
        p.keyboard.press("Escape"); wait(p,300)
        click(p, '[data-action="writer:rc:exit"]', 400)
        # shape list EN
        click(p, '[data-action="writer:tab:draw"]', 350)
        click(p, '[data-action="writer:shape:rect"]', 300)
        click(p, '[data-action="writer:shape:line"]', 300)
        names = p.evaluate("Array.from(document.querySelectorAll('.w-shape-name')).map(e=>e.innerText)")
        check("EN draw shape list localized", any("Rectangle" in x for x in names) and any("Line" in x for x in names) and not any("Rechteck" in x or "Linie" in x for x in names), str(names))
        # image alt/crop EN
        click(p, '[data-action="writer:tab:insert"]', 350)
        try:
            p.locator("#image-input").set_input_files(str(FIXTURES / "tiny.png")); wait(p,700)
            img = p.locator("#w-page img.w-img").first
            alt = img.get_attribute("alt") if img.count() else None
            crops = p.evaluate("Array.from(document.querySelectorAll('#w-page .w-crop-h')).map(e=>e.title)")
            check("EN inserted image alt localized", alt=="Image", str(alt))
            check("EN crop tooltips localized EN", len(crops)>=1 and all(x.startswith("Drag: crop") for x in crops), str(crops))
            switch_lang(p, "ru"); wait(p,300)
            if p.locator("#w-page img.w-img").count():
                p.locator("#w-page img.w-img").first.click(); wait(p,350)
            alt_ru = p.locator("#w-page img.w-img").first.get_attribute("alt") if p.locator("#w-page img.w-img").count() else None
            crops_ru = p.evaluate("Array.from(document.querySelectorAll('#w-page .w-crop-h')).map(e=>e.title)")
            check("RU image alt localized", alt_ru=="Изображение", str(alt_ru))
            check("RU crop tooltips localized RU", len(crops_ru)>=1 and all(("Тянуть" in x or "Потяните" in x) and "обрезать" in x for x in crops_ru), str(crops_ru))
        except Exception as e:
            check("image insertion test", False, repr(e))
        ctx.close()

        # ================= WRITER EN spelling menu (P15) =================
        ctx, p = new_page(browser, "en")
        click(p, '[data-action="home:new:writer"]', 800); p.wait_for_selector("#w-page", timeout=10000); wait(p,500)
        p.evaluate("""() => {
          const pg=document.querySelector('#w-page'); if(!pg) return; pg.focus();
          const nodes=[]; const w=document.createTreeWalker(pg,NodeFilter.SHOW_TEXT); let n;
          while((n=w.nextNode())){ if(n.nodeValue && n.nodeValue.length) nodes.push(n); }
          if(!nodes.length) return;
          const r=document.createRange(); r.setStart(nodes[0],0); r.setEnd(nodes[nodes.length-1], nodes[nodes.length-1].nodeValue.length);
          const s=getSelection(); s.removeAllRanges(); s.addRange(r);
        }""")
        wait(p, 150); p.keyboard.press("Backspace"); wait(p, 300)
        p.locator("#w-page").click(); wait(p, 120)
        p.keyboard.type("This is teh speling test."); wait(p, 850)
        hl = p.evaluate("() => (window.CSS && CSS.highlights && CSS.highlights.has('wspell')) ? Array.from(CSS.highlights.get('wspell')).map(r => r.toString()) : []")
        check("EN spell typos highlighted", "teh" in hl and "speling" in hl, str(hl))
        xy = p.evaluate("""() => {
          const page=document.querySelector('#w-page'); if(!page) return null;
          const w=document.createTreeWalker(page,NodeFilter.SHOW_TEXT); let n;
          while((n=w.nextNode())){ const t=n.textContent||''; const i=t.indexOf('speling'); if(i>=0){ if(n.parentElement) n.parentElement.scrollIntoView({block:'center'}); const r=document.createRange(); r.setStart(n,i); r.setEnd(n,i+7); const b=r.getBoundingClientRect(); if(b.width>0) return [b.left+b.width/2,b.top+b.height/2]; } }
          return null; }""")
        got = None
        if xy:
            p.mouse.click(xy[0], xy[1], button="right"); wait(p, 350)
            if p.locator("#ctx-menu .ctx-title").count():
                got = text(p, "#ctx-menu")
        check("EN spell ctx menu found", got is not None, str(got))
        if got:
            check("EN spell ctx menu localized", "Spelling" in got and "Replace All" in got and "Add to dictionary" in got and "Ignore" in got and "Rechtschreibung" not in got and "Ignorieren" not in got and "Alle ersetzen" not in got, got)
        p.keyboard.press("Escape"); wait(p, 200)
        ctx.close()

        # ================= WRITER placeholders + merge (EN/RU) =================
        ctx, p = new_page(browser, "en")
        click(p, '[data-action="home:open:writer"]', 800); p.wait_for_selector("#w-page", timeout=10000); wait(p,300)
        click(p, '[data-action="writer:tab:sendungen"]', 350)
        click(p, '[data-action="writer:rc:ph:open"]', 400)
        click(p, '[data-action="writer:rc:ph:insert:Anrede"]', 450)
        page_txt = text(p, "#w-page")
        t_msg = toast(p)
        check("EN inserted placeholder token", "«Salutation»" in page_txt and "«Anrede»" not in page_txt, page_txt[:200])
        check("EN placeholder toast", "«Salutation»" in t_msg, t_msg)
        click(p, '[data-action="writer:rc:finish"]', 550)
        merged = text(p, "#w-page")
        check("EN merge replaces localized token", ("Ms." in merged or "Mr." in merged) and "«Salutation»" not in merged, merged[:200])
        click(p, '[data-action="writer:rc:exit"]', 400)
        # RU insert City
        switch_lang(p, "ru")
        click(p, '[data-action="writer:rc:ph:open"]', 400)
        click(p, '[data-action="writer:rc:ph:insert:Ort"]', 450)
        page_ru = text(p, "#w-page")
        t_ru = toast(p)
        check("RU inserted placeholder token", "«Город»" in page_ru and "«Ort»" not in page_ru, page_ru[:200])
        check("RU placeholder toast", "«Город»" in t_ru and "«Ort»" not in t_ru, t_ru)
        ctx.close()

        # ================= CALC EN =================
        ctx, p = new_page(browser, "en")
        click(p, '[data-action="home:open:calc"]', 900); p.wait_for_selector("#calc-grid", timeout=10000); wait(p,400)
        # default sheet name tracking
        click(p, '[data-action="calc:sheet:add"]', 350)
        check("EN add sheet default", p.locator("#modal-input").input_value()=="Sheet3", p.locator("#modal-input").input_value())
        click(p, '[data-action="modal:confirm"]', 450)
        switch_lang(p, "ru")
        check("RU default sheet renamed", "Лист3" in tabs(p) and "Sheet3" not in tabs(p), str(tabs(p)))
        switch_lang(p, "de")
        check("DE default sheet renamed", "Tabelle3" in tabs(p) and "Лист3" not in tabs(p), str(tabs(p)))
        switch_lang(p, "en")
        check("EN default sheet renamed back", "Sheet3" in tabs(p) and "Tabelle3" not in tabs(p), str(tabs(p)))
        # delete Sheet3 later? Keep for user sheet name test: add user sheet Notizen
        click(p, '[data-action="calc:sheet:add"]', 350)
        p.fill("#modal-input", "Notizen")
        click(p, '[data-action="modal:confirm"]', 450)
        t_add = toast(p)
        check("EN user sheet added toast raw name", "Notizen" in t_add and "Notes" not in t_add, t_add)
        # DV dialog subtitle on user sheet
        click(p, '[data-action="calc:tab:data"]', 350)
        click(p, '[data-action="calc:datavalid"]', 450)
        dv_sub = text(p, "#dv-dialog .cf-sub")
        check("EN DV subtitle raw sheet name", "“Notizen”" in dv_sub and "“Notes”" not in dv_sub, dv_sub)
        # F1/F2 on sample Overview sheet? switch to sheet 0 first, need close dialog
        click(p, '[data-action="calc:dv:close"]', 300)
        click(p, '[data-action="calc:sheet:0"]', 450)
        click(p, '[data-action="calc:tab:data"]', 300)
        click(p, '[data-action="calc:datavalid"]', 450)
        p.fill("#dv-range", "G16")
        p.select_option("#dv-kind", "list"); p.fill("#dv-list", "Notizen")
        click(p, '[data-action="calc:dv:add"]', 450)
        desc = text(p, ".cf-desc")
        check("EN DV desc keeps user list value", "Notizen" in desc and "Notes" not in desc and "List" in desc and "Stop" in desc, desc)
        click(p, '[data-action="calc:dv:close"]', 300)
        click(p, '[data-action="calc:cell:16:7"]', 300)
        click(p, '.calc-dv-btn', 350)
        p.locator(".calc-dv-item", has_text=re.compile("^Notizen$")).first.click(); wait(p,450)
        t_pick = toast(p)
        check("EN DV pick toast keeps user value", "Notizen" in t_pick and "Notes" not in t_pick, t_pick)
        # F2 user error title/text
        click(p, '[data-action="calc:cell:25:6"]', 300)
        click(p, '[data-action="calc:datavalid"]', 450)
        p.fill("#dv-range", "F25")
        p.select_option("#dv-kind", "whole")
        p.select_option("#dv-op", "greaterThan")
        p.fill("#dv-val1", "10")
        p.fill("#dv-error-title", "Notizen")
        p.fill("#dv-error-text", "Summe")
        click(p, '[data-action="calc:dv:add"]', 450)
        click(p, '[data-action="calc:dv:close"]', 300)
        click(p, '[data-action="calc:cell:25:6"]', 300)
        p.keyboard.type("5"); wait(p,200); p.keyboard.press("Enter"); wait(p,500)
        mt = text(p, "#modal-root .modal h3") if p.locator("#modal-root .modal h3").count() else "<none>"
        mm = text(p, "#modal-root .modal p") if p.locator("#modal-root .modal p").count() else "<none>"
        check("EN DV alert keeps user title", mt.strip()=="Notizen", mt)
        check("EN DV alert keeps user text", mm.strip()=="Summe", mm)
        if p.locator("#modal-root .modal .btn.primary").count():
            click(p, "#modal-root .modal .btn.primary", 300)
        # delete sheet modal raw name
        click(p, '[data-action="calc:tab:start"]', 300) if p.locator('[data-action="calc:tab:start"]').count() else None
        p.locator(".sheet-tab").filter(has_text=re.compile("^Notizen$")).first.click(button="right"); wait(p,300)
        # use sheet delete action from context menu or direct? click menu item if exists
        items = p.evaluate("Array.from(document.querySelectorAll('#ctx-menu .ctx-item')).map(e=>e.innerText)")
        # find delete item by data-action
        da = p.evaluate("Array.from(document.querySelectorAll('#ctx-menu [data-action]')).map(e=>e.getAttribute('data-action'))")
        if any(a and "sheet:delete" in a for a in da):
            p.locator('#ctx-menu [data-action*="sheet:delete"]').first.click(); wait(p,400)
            modal_txt = text(p, "#modal-root .modal")
            check("EN delete sheet modal raw name", "Notizen" in modal_txt and "Notes" not in modal_txt, modal_txt[:250])
            click(p, "#modal-root .modal .btn.danger", 350)
        else:
            check("delete sheet menu available", False, str(da))
        # (Leer) filter + sort toast
        click(p, '[data-action="calc:sheet:0"]', 400)
        click(p, '[data-action="calc:cell:3:1"]', 250)
        p.keyboard.press("Shift+ArrowRight"); p.keyboard.press("Shift+ArrowRight")
        p.keyboard.press("Shift+ArrowDown"); p.keyboard.press("Shift+ArrowDown"); p.keyboard.press("Shift+ArrowDown"); wait(p,250)
        click(p, '[data-action="calc:tab:data"]', 300)
        click(p, '[data-action="calc:autofilter"]', 450)
        if p.locator(".calc-flt-btn").count():
            click(p, ".calc-flt-btn", 450)
            fp = text(p, "#calc-filter-panel")
            check("EN autofilter empty label", "(Empty)" in fp and "(Leer)" not in fp, fp[:200])
            click(p, '[data-action="calc:filter:cancel"]', 250)
        else:
            check("autofilter opened", False, "no flt btn")
        click(p, '[data-action="calc:cell:3:1"]', 250)
        click(p, '[data-action="calc:sort:asc"]', 350)
        ts = toast(p)
        check("EN sort asc toast", "ascending" in ts and "aufsteigend" not in ts, ts)
        click(p, '[data-action="calc:sort:desc"]', 350)
        ts2 = toast(p)
        check("EN sort desc toast", "descending" in ts2 and "absteigend" not in ts2, ts2)
        ctx.close()
        ctx, p = new_page(browser, "en")
        click(p, '[data-action="home:open:calc"]', 900); p.wait_for_selector("#calc-grid", timeout=10000); wait(p,400)
        # pivot creation EN (select A3:C6)
        click(p, '[data-action="calc:cell:3:1"]', 200)
        for _ in range(2): p.keyboard.press("Shift+ArrowRight")
        for _ in range(3): p.keyboard.press("Shift+ArrowDown")
        wait(p,250)
        click(p, '[data-action="calc:tab:data"]', 300)
        click(p, '[data-action="calc:pivot"]', 450)
        click(p, '[data-action="calc:pivot:ok"]', 600)
        check("EN pivot sheet created", "Pivot" in tabs(p), str(tabs(p)))
        switch_lang(p, "ru")
        rtab = tabs(p)
        check("RU pivot sheet renamed", "Сводная" in rtab and "Pivot" not in rtab, str(rtab))
        bar = text(p, "#calc-pivot-bar") if p.locator("#calc-pivot-bar").count() else "<none>"
        bad = [w for w in ["Overview","Month","Sales","Costs","Source:","rows:","values:","Quelle:","PivotTable","Blatt"] if w in bar]
        check("RU pivot banner localized/remapped", not bad and "Источник" in bar and "Обзор" in bar and "Месяц" in bar, f"bad={bad} bar={bar[:260]}")
        area = text(p, "#calc-sheet-area") if p.locator("#calc-sheet-area").count() else p.locator("body").inner_text()
        check("RU pivot cells localized", "Сводная таблица" in area or "Сумма" in area, area[:200])
        click(p, '[data-action="calc:pivot:refresh"]', 500)
        tr = toast(p)
        check("RU pivot refresh works", "не найден" not in tr and "не удалось" not in tr.lower(), tr)
        click(p, '[data-action="calc:pivot:source"]', 500)
        tsrc = toast(p)
        act_tab = p.evaluate("document.querySelector('.sheet-tab.active')?.innerText || ''")
        check("RU pivot back to source", act_tab.strip()=="Обзор" and "Обзор" in tsrc and "Overview" not in tsrc, f"tab={act_tab} toast={tsrc}")
        # switch DE and check pivot
        switch_lang(p, "de")
        dtab = tabs(p)
        check("DE pivot sheet renamed", "Pivot" in dtab and "Сводная" not in dtab, str(dtab))
        # click pivot tab then banner
        p.locator(".sheet-tab").filter(has_text=re.compile("^Pivot$")).first.click(); wait(p,450)
        dbar = text(p, "#calc-pivot-bar")
        check("DE pivot banner remapped", "Quelle:" in dbar and "Übersicht" in dbar and "Monat" in dbar and "Source:" not in dbar and "Обзор" not in dbar, dbar[:260])
        click(p, '[data-action="calc:pivot:refresh"]', 500)
        tdr = toast(p)
        check("DE pivot refresh works", "nicht gefunden" not in tdr and "nicht möglich" not in tdr, tdr)
        switch_lang(p, "en")
        etab = tabs(p)
        check("EN pivot sheet back", "Pivot" in etab and "Сводная" not in etab, str(etab))
        p.locator(".sheet-tab").filter(has_text=re.compile("^Pivot$")).first.click(); wait(p,450)
        ebar = text(p, "#calc-pivot-bar")
        check("EN pivot banner remapped back", "Source:" in ebar and "Overview" in ebar and "Month" in ebar and "Quelle:" not in ebar and "Обзор" not in ebar, ebar[:260])
        earea = text(p, "#calc-sheet-area") if p.locator("#calc-sheet-area").count() else p.locator("body").inner_text()
        check("EN pivot cells back", "PivotTable" in earea and "of" in earea, earea[:200])
        click(p, '[data-action="calc:pivot:source"]', 500)
        # chart edit panel stays open
        click(p, '[data-action="calc:tab:insert"]', 300)
        click(p, '[data-action="calc:chart"]', 550)
        check("chart panel open before switch", p.locator("#calc-chart-panel").count()==1, str(p.locator("#calc-chart-panel").count()))
        switch_lang(p, "ru")
        check("RU chart panel stays open", p.locator("#calc-chart-panel").count()==1, str(p.locator("#calc-chart-panel").count()))
        ctx.close()

        # ================= CALC RU fresh =================
        ctx, p = new_page(browser, "ru")
        click(p, '[data-action="home:open:calc"]', 900); p.wait_for_selector("#calc-grid", timeout=10000); wait(p,400)
        click(p, '[data-action="calc:cell:3:1"]', 200)
        for _ in range(2): p.keyboard.press("Shift+ArrowRight")
        for _ in range(3): p.keyboard.press("Shift+ArrowDown")
        wait(p,250)
        click(p, '[data-action="calc:tab:data"]', 300)
        click(p, '[data-action="calc:pivot"]', 450)
        pv_dlg = text(p, "#pv-dialog")
        check("RU pivot dialog names Сводная", "«Сводная»" in pv_dlg and "«Pivot»" not in pv_dlg, pv_dlg[:400])
        click(p, '[data-action="calc:pivot:ok"]', 600)
        check("RU fresh pivot tab Сводная", "Сводная" in tabs(p), str(tabs(p)))
        tp = toast(p)
        check("RU pivot toast consistent", "Сводная" in tp and "Pivot" not in tp, tp)
        click(p, '[data-action="calc:sheet:0"]', 350)
        click(p, '[data-action="calc:cell:3:1"]', 200)
        click(p, '[data-action="calc:tab:data"]', 300)
        click(p, '[data-action="calc:sort:asc"]', 350)
        trs = toast(p)
        check("RU sort asc toast", "по возрастанию" in trs and "aufsteigend" not in trs and "ascending" not in trs, trs)
        # filter empty label RU
        click(p, '[data-action="calc:cell:3:1"]', 200)
        for _ in range(2): p.keyboard.press("Shift+ArrowRight")
        for _ in range(3): p.keyboard.press("Shift+ArrowDown")
        click(p, '[data-action="calc:autofilter"]', 400)
        if p.locator(".calc-flt-btn").count():
            click(p, ".calc-flt-btn", 400)
            fr = text(p, "#calc-filter-panel")
            check("RU autofilter empty label", "(Пусто)" in fr and "(Leer)" not in fr, fr[:200])
        ctx.close()

        # ================= SLIDES presenter hint + alt =================
        ctx, p = new_page(browser, "en")
        click(p, '[data-action="home:open:slides"]', 900); p.wait_for_selector("#sl-stage", timeout=10000); wait(p,400)
        p.locator("#sl-canvas .sl-obj").first.click(); wait(p,250)
        click(p, '[data-action="slides:tab:animations"]', 350)
        p.locator("#sl-canvas .sl-obj").first.click(); wait(p,250)
        click(p, '[data-action="slides:anim:fade-in"]', 450)
        click(p, '[data-action="slides:tab:slideshow"]', 300)
        click(p, '[data-action="slides:present:start"]', 600)
        hint = text(p, ".sl-present-hint") if p.locator(".sl-present-hint").count() else "<none>"
        check("EN presenter hint spacing", "notes · Animation 0 of 1" in hint and "notes·" not in hint, hint)
        p.keyboard.press("Escape"); wait(p,350)
        ctx.close()

        ctx, p = new_page(browser, "ru")
        click(p, '[data-action="home:open:slides"]', 900); p.wait_for_selector("#sl-stage", timeout=10000); wait(p,400)
        p.locator("#sl-canvas .sl-obj").first.click(); wait(p,250)
        click(p, '[data-action="slides:tab:animations"]', 350)
        p.locator("#sl-canvas .sl-obj").first.click(); wait(p,250)
        click(p, '[data-action="slides:anim:fade-in"]', 450)
        click(p, '[data-action="slides:tab:slideshow"]', 300)
        click(p, '[data-action="slides:present:start"]', 600)
        hint = text(p, ".sl-present-hint") if p.locator(".sl-present-hint").count() else "<none>"
        check("RU presenter hint spacing", "заметки · Анимация 0 из 1" in hint and "заметки·" not in hint, hint)
        p.keyboard.press("Escape"); wait(p,300)
        # slides image alt via inserting picture? check object_html through default no picture; skip upload heavy here
        ctx.close()

        browser.close()
    print(f"\nTOTAL {len(results)} PASS {sum(1 for _,ok,_ in results if ok)} FAIL {len(failures)} ERRORS {len(errors)}")
    for name, ok, detail in results:
        if not ok:
            print(f"FAIL: {name}: {detail[:400]}")
    if errors:
        print("PAGE ERRORS:", errors[:10])
    sys.exit(1 if failures or errors else 0)

try:
    run()
except Exception:
    traceback.print_exc()
    print(f"\nTOTAL {len(results)} PASS {sum(1 for _,ok,_ in results if ok)} FAIL {len(failures)} ERRORS {len(errors)}")
    for name, ok, detail in results:
        if not ok:
            print(f"FAIL: {name}: {detail[:400]}")
    sys.exit(2)
