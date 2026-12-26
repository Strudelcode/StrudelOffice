import sys, os, json
sys.path.insert(0, "docs/m-messung")
from k_common import *
BASE="https://strudeloffice-2lqdr6-preview.freebuff.site/?v=dbgw"
def model(pg):
    s=pg.evaluate("()=>localStorage.getItem('strudel.writer.draft')")
    return json.loads(s) if s else {}
def show(pg,tag):
    m=model(pg)
    print(tag, [(p.get("style"), "".join(r.get("text","") for r in p.get("runs",[]))[:18], p.get("page_break_before")) for p in m.get("paragraphs",[])][:10], "sheets", pg.locator("#w-page .w-sheet").count(), "h1", pg.locator('#w-page .w-p[data-style="h1"]').count())
with sync_playwright() as pw:
    b,ctx,pg,errs=launch(pw,1280,900); pg.set_default_timeout(9000)
    home(pg,base=BASE); pg.click('[data-action="home:new:writer"]'); pg.wait_for_selector("#app.view-writer"); pg.wait_for_timeout(450)
    pg.click("#w-page .w-p"); pg.keyboard.press("Control+a"); pg.keyboard.press("Backspace"); pg.wait_for_timeout(150)
    for i,line in enumerate(["Kapitel Eins","Absatz mit Fußnote.","Kapitel Zwei","Mehr Text."]):
        pg.keyboard.insert_text(line)
        if i<3: pg.keyboard.press("Enter"); pg.wait_for_timeout(70)
    pg.wait_for_timeout(300); show(pg,"typed")
    pg.locator("#w-page .w-p").nth(0).click(); pg.wait_for_timeout(100)
    pg.click('[data-action="writer:tab:start"]'); pg.click('[data-action="writer:style:h1"]'); pg.wait_for_timeout(260); show(pg,"h1a")
    pg.locator("#w-page .w-p").nth(2).click(); pg.wait_for_timeout(100)
    pg.click('[data-action="writer:style:h1"]'); pg.wait_for_timeout(260); show(pg,"h1b")
    pg.locator("#w-page .w-p").nth(2).click(); pg.wait_for_timeout(120)
    pg.keyboard.press('Home'); pg.click('[data-action="writer:tab:layout"]'); pg.wait_for_timeout(150); pg.click('[data-action="writer:page-break"]'); pg.wait_for_timeout(420); show(pg,'break')
    b.close()
