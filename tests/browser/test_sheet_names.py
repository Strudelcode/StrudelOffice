import sys
from playwright.sync_api import sync_playwright
from common import URL, launch_args

fails = []
passed = 0


def check(name, cond, detail=""):
    global passed
    if cond:
        passed += 1
        print("PASS " + name)
    else:
        fails.append(name)
        print(f"FAIL {name} | {detail}")


with sync_playwright() as pw:
    browser = pw.chromium.launch(**launch_args())
    ctx = browser.new_context(locale="en-US", viewport={"width": 1440, "height": 1000})
    p = ctx.new_page()
    errs = []
    p.on("pageerror", lambda e: errs.append(str(e)) if "not granted" not in str(e) else None)
    p.goto(URL)
    p.wait_for_selector("#lang-chooser")
    p.click('[data-action="lang:choose:en"]')
    p.click('[data-action="lang:confirm"]')
    p.wait_for_selector(".home")
    p.click('[data-action="home:open:calc"]')
    p.wait_for_selector("#calc-grid")
    p.wait_for_timeout(500)
    p.click('[data-action="calc:sheet:add"]')
    p.wait_for_timeout(300)
    p.fill("#modal-input", "Notizen")
    p.click('[data-action="modal:confirm"]')
    p.wait_for_timeout(400)
    tabs = lambda: p.evaluate("Array.from(document.querySelectorAll('.sheet-tab')).map(e=>e.innerText)")
    en = tabs()
    check("user sheet Notizen kept in EN", "Notizen" in en, str(en))
    p.click(".tb-langbtn")
    p.wait_for_timeout(200)
    p.click('[data-action="lang:set:ru"]')
    p.wait_for_timeout(900)
    ru = tabs()
    check("user sheet Notizen kept in RU", ru and ru[-1] == "Notizen" and "Заметки" in ru and ru.count("Notizen") == 1, str(ru))
    p.click(".tb-langbtn")
    p.wait_for_timeout(200)
    p.click('[data-action="lang:set:de"]')
    p.wait_for_timeout(900)
    de = tabs()
    check("user sheet Notizen kept in DE", de and de[-1] == "Notizen" and len(de) == len(en), str(de))
    p.click(".tb-langbtn")
    p.wait_for_timeout(200)
    p.click('[data-action="lang:set:en"]')
    p.wait_for_timeout(900)
    en2 = tabs()
    check("user sheet Notizen kept in EN again", en2 == en, str(en2))
    check("no page errors", not errs, str(errs))
    print(f"TOTAL {passed} PASSED {len(fails)} FAILED")
    browser.close()
sys.exit(1 if fails else 0)
