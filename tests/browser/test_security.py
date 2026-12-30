import json, time, sys, traceback
from playwright.sync_api import sync_playwright
from common import URL, launch_args
BASE = URL.rstrip("/") + "/"
fails = []
passed = []

def check(name, cond, detail=""):
    (passed if cond else fails).append(name)
    print(("PASS " if cond else "FAIL ") + name + ((" | " + str(detail)[:200]) if not cond else ""))

def wait(p, ms=600):
    p.wait_for_timeout(ms)

def open_app(browser, lang="en"):
    ctx = browser.new_context(locale="en-US", viewport={"width": 1440, "height": 1000})
    ctx.add_init_script(f"if (location.protocol.startsWith('http')) localStorage.setItem('strudel.lang','{lang}');")
    page = ctx.new_page()
    errs = []
    reqs = []
    page.on("pageerror", lambda e: errs.append(str(e)))
    page.on("request", lambda r: reqs.append(r.url))
    page.goto(URL)
    page.wait_for_selector(".home", timeout=20000)
    return ctx, page, errs, reqs

def load_draft(page, kind, key):
    click = page.locator(f'[data-action="home:open:{kind}"]').first
    click.click(); wait(page, 900)
    page.locator('[data-action="nav:home"]').first.click(); wait(page, 500)
    return json.loads(page.evaluate(f"localStorage.getItem('{key}')"))

def put_draft(page, key, obj):
    page.evaluate("([k,v]) => localStorage.setItem(k, JSON.stringify(v))", [key, obj])

try:
    with sync_playwright() as pw:
        browser = pw.chromium.launch(**launch_args())
        ctx, page, errs, reqs = open_app(browser, "en")

        # ---- Slides: malicious background/master/transition/animation ----
        sl = load_draft(page, "slides", "strudel.slides.draft")
        payload = 'x"><img src=x onerror="window.__xss_sl=1"><div class="'
        sl.setdefault("master", {})["bg_color"] = f"red;background-image:url({BASE}leak-master.png)"
        sl.setdefault("master", {})["bg_image"] = payload
        sl["slides"][0]["background"] = payload
        sl["transition"] = payload
        obj_id = sl["slides"][0]["objects"][0]["id"]
        sl["slides"][0]["animations"] = [{"object": obj_id, "effect": payload, "duration": 700, "delay": 0, "trigger": "click"}]
        put_draft(page, "strudel.slides.draft", sl)
        page.reload(); page.wait_for_selector(".home", timeout=10000)
        page.locator('[data-action="home:open:slides"]').first.click(); wait(page, 1000)
        check("slides bg/master payload did not execute", page.evaluate("window.__xss_sl === undefined"))
        check("slides canvas has no injected img", page.evaluate("document.querySelectorAll('#sl-canvas img[src=\"x\"]').length === 0"))
        check("slides external background not requested", not any("leak-master" in u for u in reqs), reqs[-5:])
        page.locator('.sb-btn[data-action="slides:present:start"]').first.click(); wait(page, 800)
        page.keyboard.press("ArrowRight"); wait(page, 600)
        check("slides transition/anim payload did not execute", page.evaluate("window.__xss_sl === undefined"))
        check("presenter has no injected img", page.evaluate("document.querySelectorAll('#present-root img[src=\"x\"]').length === 0"))
        page.keyboard.press("Escape"); wait(page, 400)
        page.locator('[data-action="nav:home"]').first.click(); wait(page, 500)

        # ---- Writer external CSS color request ----
        wd = load_draft(page, "writer", "strudel.writer.draft")
        wd["paragraphs"][0]["runs"][0]["color"] = f"red;background-image:url({BASE}leak-writer.png)"
        wd["paragraphs"][0]["runs"][0]["image"] = f"{BASE}leak-img.png"
        put_draft(page, "strudel.writer.draft", wd)
        page.reload(); page.wait_for_selector(".home", timeout=10000)
        page.locator('[data-action="home:open:writer"]').first.click(); wait(page, 900)
        check("writer CSS color external request blocked", not any("leak-writer" in u or "leak-img" in u for u in reqs), [u for u in reqs if "leak" in u])
        page.locator('[data-action="nav:home"]').first.click(); wait(page, 500)

        # ---- Calc rich localization XSS: malicious sheet name + header ----
        cd = load_draft(page, "calc", "strudel.calc.draft")
        cd["sheets"][0]["name"] = "<img src=x onerror=window.x=1>"
        for entry in cd["sheets"][0]["cells"]:
            if entry[0] == [3, 2]:
                entry[1]["input"] = "<img src=x onerror=window.x=1>"
        put_draft(page, "strudel.calc.draft", cd)
        page.reload(); page.wait_for_selector(".home", timeout=10000)
        page.locator('[data-action="home:open:calc"]').first.click(); wait(page, 1000)
        page.locator('[data-action="calc:cf"]').first.click(); wait(page, 600)
        check("calc CF dialog payload did not execute", page.evaluate("window.x === undefined"))
        check("calc CF dialog has no injected img", page.evaluate("document.querySelectorAll('#cf-dialog img[src=\"x\"]').length === 0"))
        page.locator('[data-action="calc:cf:close"]').first.click(); wait(page, 300)
        page.locator('[data-action="calc:cell:3:1"]').first.click(); wait(page, 250)
        page.locator('[data-action="calc:cell:4:3"]').first.click(modifiers=["Shift"]); wait(page, 250)
        page.locator('[data-action="calc:tab:data"]').first.click(); wait(page, 300)
        page.locator('[data-action="calc:pivot"]').first.click(); wait(page, 600)
        check("calc pivot dialog payload did not execute", page.evaluate("window.x === undefined"))
        check("calc pivot header escaped", page.evaluate("document.querySelectorAll('#pv-dialog img[src=\"x\"]').length === 0"))
        if page.locator('[data-action="calc:pivot:cancel"]').count():
            page.locator('[data-action="calc:pivot:cancel"]').first.click(); wait(page, 300)

        # ---- Calc huge chart range opens quickly ----
        page.locator('[data-action="nav:home"]').first.click(); wait(page, 400)
        cd2 = load_draft(page, "calc", "strudel.calc.draft")
        cd2["sheets"][0]["charts"] = [{"id": 1, "kind": "bar", "r0": 0, "c0": 0, "r1": 4000000000, "c1": 1, "w": 300, "h": 200}]
        put_draft(page, "strudel.calc.draft", cd2)
        page.reload(); page.wait_for_selector(".home", timeout=10000)
        t0 = time.time()
        page.locator('[data-action="home:open:calc"]').first.click()
        page.wait_for_selector("#calc-grid", timeout=8000)
        wait(page, 500)
        dt = time.time() - t0
        check("huge chart range opens quickly", dt < 5.0, f"{dt:.2f}s")
        page.locator('[data-action="nav:home"]').first.click(); wait(page, 400)

        # ---- Calc deep formula does not crash WASM ----
        cd3 = load_draft(page, "calc", "strudel.calc.draft")
        for entry in cd3["sheets"][0]["cells"]:
            if entry[0] == [1, 1]:
                entry[1]["input"] = "=" + "(" * 5000 + "1" + ")" * 5000
        put_draft(page, "strudel.calc.draft", cd3)
        page.reload(); page.wait_for_selector(".home", timeout=10000)
        page.locator('[data-action="home:open:calc"]').first.click()
        page.wait_for_selector("#calc-grid", timeout=8000)
        wait(page, 700)
        check("deep formula still renders Calc", page.locator("#calc-grid").count() > 0)
        check("deep formula caused no page crash", not any("memory access" in e or "unreachable" in e.lower() for e in errs), errs[-3:])
        ctx.close()
        browser.close()
except Exception as e:
    fails.append("SCRIPT ERROR")
    print("SCRIPT ERROR:", repr(e)); traceback.print_exc()

print(f"=== {len(passed)} passed, {len(fails)} failed ===")
if fails:
    print("FAILED:", fails)
    sys.exit(1)
