import os, sys, json
sys.path.insert(0,os.path.abspath('docs/m-messung'))
from k_common import *
BASE='https://strudeloffice-2lqdr6-preview.freebuff.site/?v=p9probe4'
with sync_playwright() as p:
    b,ctx,pg,errs=launch(p,1280,800)
    home(pg, base=BASE)
    pg.click('[data-action="home:new:writer"]'); pg.wait_for_timeout(400)
    pg.click('#w-page'); pg.keyboard.type('Das ist falschh und auch falschh. Ein Berln und Fluxelwutz.'); pg.wait_for_timeout(600)
    print('hl', pg.evaluate("() => Array.from(CSS.highlights.get('wspell')).map(r=>r.toString())"))
    pg.click('[data-action="writer:tab:review"]'); pg.wait_for_timeout(250)
    pg.click('[data-action="writer:spell-open"]'); pg.wait_for_timeout(400)
    print('count', pg.inner_text('#w-sp-count'), 'word', pg.input_value('#w-sp-word'), 'sugs', pg.eval_on_selector_all('.w-sp-sug','els=>els.map(e=>e.innerText)'))
    pg.click('[data-action="writer:spell:next"]'); pg.wait_for_timeout(250)
    print('after next count', pg.inner_text('#w-sp-count'), 'word', pg.input_value('#w-sp-word'))
    pg.click('[data-action="writer:spell:change"]'); pg.wait_for_timeout(500)
    print('after change doc', pg.inner_text('#w-page'), 'count', pg.inner_text('#w-sp-count'))
    pg.click('[data-action="writer:spell:change-all"]'); pg.wait_for_timeout(500)
    print('after change-all doc', pg.inner_text('#w-page'), 'count', pg.inner_text('#w-sp-count'))
    pg.click('[data-action="writer:spell:add"]'); pg.wait_for_timeout(500)
    print('after add count', pg.inner_text('#w-sp-count'), 'dict', pg.evaluate("() => localStorage.getItem('strudel.writer.dictionary')"), 'chips', pg.eval_on_selector_all('.w-sp-chip','els=>els.map(e=>e.getAttribute(\"data-word\"))'))
    pg.click('[data-action="writer:spell:close"]'); pg.wait_for_timeout(300)
    pg.reload(); pg.wait_for_timeout(1200)
    # after reload maybe home; open writer via home:open writer
    print('after reload home?', pg.locator('.home').count())
    if pg.locator('[data-action="home:open:writer"]').count():
        pg.click('[data-action="home:open:writer"]'); pg.wait_for_timeout(800)
    print('after reload doc', pg.inner_text('#w-page'))
    print('after reload dict', pg.evaluate("() => localStorage.getItem('strudel.writer.dictionary')"))
    print('after reload hl', pg.evaluate("() => CSS.highlights.has('wspell') ? Array.from(CSS.highlights.get('wspell')).map(r=>r.toString()) : []"))
    print('errs',errs)
    b.close()
