import sys
from playwright.sync_api import sync_playwright
from common import URL, launch_args
fails=[]
def ck(n,c,d=""):
    print(("PASS " if c else "FAIL ")+n+("" if c else f" | {d}"))
    if not c: fails.append(n)
with sync_playwright() as pw:
    b=pw.chromium.launch(**launch_args())
    def page(lang="en"):
        c=b.new_context(locale="en-US", viewport={"width":1440,"height":1000}); p=c.new_page(); p.goto(URL)
        p.wait_for_selector("#lang-chooser"); p.click(f'[data-action="lang:choose:{lang}"]'); p.click('[data-action="lang:confirm"]'); p.wait_for_selector(".home"); p.wait_for_timeout(900)
        return c,p
    def sw(p,code):
        p.click(".tb-langbtn"); p.wait_for_timeout(200); p.click(f'[data-action="lang:set:{code}"]'); p.wait_for_timeout(900)
    c,p=page("en")
    # Home switch must not create recipients storage
    ck("home switch no recipients storage yet", p.evaluate("localStorage.getItem('strudel.writer.recipients')") is None, str(p.evaluate("localStorage.getItem('strudel.writer.recipients')")))
    sw(p,"ru")
    ck("home switch still no recipients storage", p.evaluate("localStorage.getItem('strudel.writer.recipients')") is None, str(p.evaluate("localStorage.getItem('strudel.writer.recipients')")))
    sw(p,"en")
    p.click('[data-action="home:open:calc"]'); p.wait_for_selector("#calc-grid"); p.wait_for_timeout(500)
    tabs=lambda: p.evaluate("Array.from(document.querySelectorAll('.sheet-tab')).map(e=>e.innerText)")
    # user sheet Sheet9 must stay
    p.click('[data-action="calc:sheet:add"]'); p.wait_for_timeout(250); p.fill("#modal-input","Sheet9"); p.click('[data-action="modal:confirm"]'); p.wait_for_timeout(350)
    # generated default next sheet at index 3 -> should become Tabelle4 in DE
    p.click('[data-action="calc:sheet:add"]'); p.wait_for_timeout(250); dflt=p.locator("#modal-input").input_value(); p.click('[data-action="modal:confirm"]'); p.wait_for_timeout(350)
    ck("next default sheet is Sheet4", dflt=="Sheet4", dflt)
    p.click('[data-action="calc:sheet:add"]'); p.wait_for_timeout(250); p.fill("#modal-input","Pivot"); p.click('[data-action="modal:confirm"]'); p.wait_for_timeout(350)
    sw(p,"de")
    t=tabs(); ck("user Sheet9 preserved DE", "Sheet9" in t and "Tabelle9" not in t, str(t))
    ck("generated default Sheet4 -> Tabelle4", "Tabelle4" in t, str(t))
    ck("user sheet Pivot preserved DE", "Pivot" in t, str(t))
    sw(p,"ru")
    t=tabs(); ck("user Sheet9 preserved RU", "Sheet9" in t and "Лист9" not in t, str(t))
    ck("generated default Tabelle4 -> Лист4", "Лист4" in t, str(t))
    ck("user sheet Pivot preserved RU", "Pivot" in t and "Сводная" not in t, str(t))
    c.close()
    # merge user name literal Empfänger 5 stays raw
    c,p=page("en")
    p.click('[data-action="home:open:writer"]'); p.wait_for_selector("#w-page"); p.wait_for_timeout(300)
    p.click('[data-action="writer:tab:sendungen"]'); p.wait_for_timeout(300)
    p.click('[data-action="writer:rc:list"]'); p.wait_for_timeout(350)
    p.fill("#w-rc-0-name","Empfänger 5"); p.wait_for_timeout(150)
    p.locator('[data-action="writer:rc:close"]').last.click(); p.wait_for_timeout(300)
    p.click('[data-action="writer:rc:finish"]'); p.wait_for_timeout(500)
    bar=p.locator(".w-merge-info").inner_text(); ck("literal user name Empfänger 5 raw", "Empfänger 5" in bar and "Recipient 5" not in bar, bar)
    p.click('[data-action="writer:rc:next"]'); p.wait_for_timeout(300)
    # clear name row2 -> empty name default
    p.click('[data-action="writer:rc:exit"]'); p.wait_for_timeout(300)
    sw(p,"ru")
    p.click('[data-action="writer:rc:list"]'); p.wait_for_timeout(350); p.fill("#w-rc-1-name",""); p.wait_for_timeout(100)
    p.locator('[data-action="writer:rc:close"]').last.click(); p.wait_for_timeout(300)
    p.click('[data-action="writer:rc:finish"]'); p.wait_for_timeout(500)
    p.click('[data-action="writer:rc:next"]'); p.wait_for_timeout(300)
    bar=p.locator(".w-merge-info").inner_text(); ck("empty name default localized RU", "Получатель 2" in bar and "Empfänger" not in bar, bar)
    c.close(); b.close()
print("FAILS", fails)
sys.exit(1 if fails else 0)
