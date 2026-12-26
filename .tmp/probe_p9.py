import os, sys, json
HERE=os.path.abspath('docs/p-messung'); sys.path.insert(0,os.path.join(HERE,'..','m-messung'))
from k_common import *
BASE='https://strudeloffice-2lqdr6-preview.freebuff.site/?v=p9probe'
with sync_playwright() as p:
    b,ctx,pg,errs=launch(p,1280,800)
    home(pg, base=BASE)
    pg.click('[data-action="home:new:writer"]'); pg.wait_for_timeout(500)
    pg.click('#w-page'); pg.keyboard.type('Das ist ein falschh Wort und ein Berln.'); pg.wait_for_timeout(600)
    print('html', pg.inner_text('#w-page'))
    print('highlights', pg.evaluate("() => CSS.highlights && CSS.highlights.has('wspell') ? CSS.highlights.get('wspell').size : -1"))
    print('draft', pg.evaluate("() => localStorage.getItem('strudel.writer.draft')")[:200])
    # coordinates of falschh
    pos=pg.evaluate('''() => { const t=document.querySelector('#w-page .w-p').innerText; const el=document.querySelector('#w-page .w-p'); const i=t.indexOf('falschh'); const w=document.createTreeWalker(el,NodeFilter.SHOW_TEXT); let n; while((n=w.nextNode())){const j=n.nodeValue.indexOf('falschh'); if(j>=0){const r=document.createRange(); r.setStart(n,j); r.setEnd(n,j+7); const rc=r.getBoundingClientRect(); return [rc.left+rc.width/2, rc.top+rc.height/2];}} return null; }''')
    print('pos',pos)
    pg.mouse.click(pos[0],pos[1],button='right'); pg.wait_for_timeout(300)
    print('menu', pg.inner_text('#ctx-menu'))
    print('menu html', pg.inner_html('#ctx-menu')[:400])
    # click first suggestion
    if pg.locator('#ctx-menu .ctx-sug').count():
        pg.locator('#ctx-menu .ctx-sug').first.click(); pg.wait_for_timeout(500)
        print('after rep', pg.inner_text('#w-page'))
        pg.keyboard.press('Control+z'); pg.wait_for_timeout(500)
        print('after undo', pg.inner_text('#w-page'))
    # open spell window
    pg.click('[data-action="writer:tab:review"]'); pg.wait_for_timeout(250)
    pg.click('[data-action="writer:spell-open"]'); pg.wait_for_timeout(500)
    print('dialog', pg.inner_text('#w-spell-dialog')[:500])
    print('count', pg.inner_text('#w-sp-count'))
    pg.screenshot(path='.tmp/p9probe.png')
    print('errs',errs)
    b.close()
