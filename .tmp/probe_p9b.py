import os, sys
sys.path.insert(0,os.path.abspath('docs/m-messung'))
from k_common import *
BASE='https://strudeloffice-2lqdr6-preview.freebuff.site/?v=p9probe3'
with sync_playwright() as p:
    b,ctx,pg,errs=launch(p,1280,800)
    home(pg, base=BASE)
    pg.click('[data-action="home:new:writer"]'); pg.wait_for_timeout(400)
    pg.click('#w-page'); pg.keyboard.type('Das ist ein falschh Wort und ein Berln.'); pg.wait_for_timeout(500)
    pg.click('[data-action="writer:tab:review"]'); pg.wait_for_timeout(300)
    print('tab active', pg.eval_on_selector('.rtab.active', 'e=>e.innerText'))
    print('spell-open count', pg.locator('[data-action="writer:spell-open"]').count())
    print('btn visible', pg.locator('[data-action="writer:spell-open"]').is_visible())
    pg.click('[data-action="writer:spell-open"]'); pg.wait_for_timeout(600)
    print('modal root', pg.inner_html('#modal-root')[:300])
    print('body classes', pg.eval_on_selector('#app','e=>e.className'))
    print('errs',errs)
    pg.screenshot(path='.tmp/p9probe3.png')
    b.close()
