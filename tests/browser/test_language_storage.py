"""Browser checks for language saving and the top-bar language switcher.

The language choice is saved in localStorage (key strudel.lang) and mirrored
to a cookie as a fallback. Switching happens in the top bar (and on first
launch); there are no language controls in a Settings dialog any more, and all
texts point to the top bar.
"""
import sys, time, traceback
from playwright.sync_api import sync_playwright
from common import URL, launch_args

results = []
failures = []
errors = []


def check(name, cond, detail=""):
    results.append((name, bool(cond), detail))
    if not cond:
        failures.append(f"{name}: {detail}")


def wait(p, ms=350):
    p.wait_for_timeout(ms)


def errors_ignored(e):
    s = str(e).lower()
    return "permission" in s or "fullscreen" in s or "not granted" in s


def cookie_has(p, value):
    """True when document.cookie contains strudel.lang=<value>."""
    cookie = p.evaluate("document.cookie")
    return any(part.strip() == f"strudel.lang={value}" for part in cookie.split(";"))


EXPECT = {
    "de": {"locale": "de-DE", "code": "DE", "button_title": "Sprache wechseln", "chooser_ok": "Sprachauswahl oben rechts", "bad": ("Einstellungen",)},
    "en": {"locale": "en-US", "code": "EN", "button_title": "switch language", "chooser_ok": "language selector at the top right", "bad": ("settings",)},
    "ru": {"locale": "ru-RU", "code": "RU", "button_title": "сменить язык", "chooser_ok": "переключателя языка в правом верхнем углу", "bad": ("настройк",)},
}


def run():
    with sync_playwright() as pw:
        browser = pw.chromium.launch(**launch_args())

        # 1) First-launch chooser and top-bar switching save the language in
        #    localStorage and in the cookie mirror; the choice survives reload.
        for lang, exp in EXPECT.items():
            ctx = browser.new_context(locale="en-US", viewport={"width": 1440, "height": 1000})
            p = ctx.new_page()
            p.on("pageerror", lambda e: errors.append(str(e)) if not errors_ignored(e) else None)
            p.goto(URL)
            p.wait_for_selector("#lang-chooser", timeout=20000)
            wait(p, 300)
            p.locator('[data-action="lang:choose:en"]').click()
            wait(p, 200)
            p.locator('[data-action="lang:confirm"]').click()
            p.wait_for_selector(".home", timeout=15000)
            wait(p, 600)
            check(f"{lang}: chooser confirm saves EN in localStorage", p.evaluate("localStorage.getItem('strudel.lang')") == "en", str(p.evaluate("localStorage.getItem('strudel.lang')")))
            check(f"{lang}: chooser confirm saves EN cookie", cookie_has(p, "en"), p.evaluate("document.cookie"))

            p.locator(".tb-langbtn").click()
            wait(p, 250)
            check(f"{lang}: topbar menu opens", p.locator("#lang-menu").get_attribute("hidden") is None)
            p.locator(f'[data-action="lang:set:{lang}"]').click()
            wait(p, 800)
            check(f"{lang}: topbar switch sets html lang", p.evaluate("document.documentElement.lang") == lang, str(p.evaluate("document.documentElement.lang")))
            check(f"{lang}: topbar switch saves localStorage", p.evaluate("localStorage.getItem('strudel.lang')") == lang, str(p.evaluate("localStorage.getItem('strudel.lang')")))
            check(f"{lang}: topbar switch saves cookie", cookie_has(p, lang), p.evaluate("document.cookie"))
            check(f"{lang}: topbar badge shows {exp['code']}", p.locator(".tb-lang-code").first.inner_text().strip() == exp["code"], p.locator(".tb-lang-code").first.inner_text())
            title = p.locator(".tb-langbtn").get_attribute("title") or ""
            check(f"{lang}: language button tooltip localized", exp["button_title"].lower() in title.lower(), title)

            p.reload()
            p.wait_for_selector(".home", timeout=15000)
            wait(p, 600)
            check(f"{lang}: reload keeps language without chooser", p.locator("#lang-chooser").count() == 0)
            check(f"{lang}: reload keeps html lang", p.evaluate("document.documentElement.lang") == lang, str(p.evaluate("document.documentElement.lang")))
            check(f"{lang}: reload keeps topbar badge", p.locator(".tb-lang-code").first.inner_text().strip() == exp["code"])
            check(f"{lang}: reload keeps localStorage", p.evaluate("localStorage.getItem('strudel.lang')") == lang)

            # Cookie fallback: even if localStorage is cleared, the language stays.
            p.evaluate("localStorage.removeItem('strudel.lang')")
            p.reload()
            p.wait_for_selector(".home", timeout=15000)
            wait(p, 500)
            check(f"{lang}: cookie restores language after localStorage is cleared", p.evaluate("document.documentElement.lang") == lang and p.locator("#lang-chooser").count() == 0, str(p.evaluate("document.documentElement.lang")))
            ctx.close()

        # 2) localStorage full or blocked: the cookie keeps the choice across reloads.
        ctx = browser.new_context(locale="en-US", viewport={"width": 1440, "height": 1000})
        ctx.add_init_script("""
            (() => {
              const orig = Storage.prototype.setItem;
              Storage.prototype.setItem = function (k, v) {
                if (k === 'strudel.lang') throw new DOMException('QuotaExceededError', 'QuotaExceededError');
                return orig.call(this, k, v);
              };
            })();
        """)
        p = ctx.new_page()
        p.on("pageerror", lambda e: errors.append(str(e)) if not errors_ignored(e) else None)
        p.goto(URL)
        p.wait_for_selector("#lang-chooser", timeout=20000)
        wait(p, 300)
        p.locator('[data-action="lang:choose:ru"]').click()
        wait(p, 200)
        p.locator('[data-action="lang:confirm"]').click()
        p.wait_for_selector(".home", timeout=15000)
        wait(p, 600)
        check("blocked localStorage: chooser saves RU in cookie", cookie_has(p, "ru"), p.evaluate("document.cookie"))
        check("blocked localStorage: nothing saved in localStorage", p.evaluate("localStorage.getItem('strudel.lang')") is None, str(p.evaluate("localStorage.getItem('strudel.lang')")))
        p.reload()
        p.wait_for_selector(".home", timeout=15000)
        wait(p, 600)
        check("blocked localStorage: reload keeps RU from cookie", p.locator("#lang-chooser").count() == 0 and p.evaluate("document.documentElement.lang") == "ru", str(p.evaluate("document.documentElement.lang")))
        p.locator(".tb-langbtn").click()
        wait(p, 250)
        p.locator('[data-action="lang:set:de"]').click()
        wait(p, 800)
        check("blocked localStorage: topbar switch updates cookie", cookie_has(p, "de"), p.evaluate("document.cookie"))
        p.reload()
        p.wait_for_selector(".home", timeout=15000)
        wait(p, 600)
        check("blocked localStorage: reload keeps DE from cookie", p.evaluate("document.documentElement.lang") == "de" and p.locator(".tb-lang-code").first.inner_text().strip() == "DE", str(p.evaluate("document.documentElement.lang")))
        cookies = [c for c in ctx.cookies() if c["name"] == "strudel.lang"]
        check("cookie mirror exists", len(cookies) == 1, str(cookies))
        if cookies:
            c = cookies[0]
            check("cookie value is DE", c["value"] == "de", str(c))
            check("cookie path is /", c["path"] == "/", str(c.get("path")))
            check("cookie is SameSite Lax", c.get("sameSite") == "Lax", str(c.get("sameSite")))
            check("cookie lives about one year", c.get("expires", 0) > time.time() + 300 * 86400, str(c.get("expires")))
        ctx.close()

        # 2b) Choices saved by older builds (localStorage only): the next visit
        #     adds the cookie mirror without asking again.
        ctx = browser.new_context(locale="ru-RU", viewport={"width": 1440, "height": 1000})
        ctx.add_init_script("localStorage.setItem('strudel.lang', 'de');")
        p = ctx.new_page()
        p.on("pageerror", lambda e: errors.append(str(e)) if not errors_ignored(e) else None)
        p.goto(URL)
        p.wait_for_selector(".home", timeout=15000)
        wait(p, 600)
        check("old localStorage-only visit keeps DE without chooser", p.locator("#lang-chooser").count() == 0 and p.evaluate("document.documentElement.lang") == "de", str(p.evaluate("document.documentElement.lang")))
        check("old localStorage-only visit backfills cookie", cookie_has(p, "de"), p.evaluate("document.cookie"))
        ctx.close()

        # 2c) localStorage unavailable (access throws): chooser and top bar still
        #     save the language through the cookie.
        ctx = browser.new_context(locale="fr-FR", viewport={"width": 1440, "height": 1000})
        ctx.add_init_script("""
            Object.defineProperty(window, 'localStorage', {
              configurable: true,
              get() { throw new DOMException('denied', 'SecurityError'); }
            });
        """)
        p = ctx.new_page()
        p.on("pageerror", lambda e: errors.append(str(e)) if not errors_ignored(e) else None)
        p.goto(URL)
        p.wait_for_selector("#lang-chooser", timeout=20000)
        wait(p, 300)
        p.locator('[data-action="lang:choose:de"]').click()
        wait(p, 200)
        p.locator('[data-action="lang:confirm"]').click()
        p.wait_for_selector(".home", timeout=15000)
        wait(p, 600)
        check("unavailable localStorage: chooser saves DE in cookie", cookie_has(p, "de"), p.evaluate("document.cookie"))
        p.reload()
        p.wait_for_selector(".home", timeout=15000)
        wait(p, 600)
        check("unavailable localStorage: reload keeps DE from cookie", p.locator("#lang-chooser").count() == 0 and p.evaluate("document.documentElement.lang") == "de", str(p.evaluate("document.documentElement.lang")))
        p.locator(".tb-langbtn").click()
        wait(p, 250)
        p.locator('[data-action="lang:set:en"]').click()
        wait(p, 800)
        check("unavailable localStorage: topbar switch saves EN in cookie", cookie_has(p, "en"), p.evaluate("document.cookie"))
        p.reload()
        p.wait_for_selector(".home", timeout=15000)
        wait(p, 600)
        check("unavailable localStorage: reload keeps EN from cookie", p.evaluate("document.documentElement.lang") == "en", str(p.evaluate("document.documentElement.lang")))
        ctx.close()

        # 3) Settings is gone: no gear, no Settings dialog or actions, no language
        #    controls outside the top-bar menu, and no "Settings" entry in the backstage.
        for lang, exp in EXPECT.items():
            ctx = browser.new_context(locale=exp["locale"], viewport={"width": 1440, "height": 1000})
            ctx.add_init_script("localStorage.setItem('strudel.lang', '%s');" % lang)
            p = ctx.new_page()
            p.on("pageerror", lambda e: errors.append(str(e)) if not errors_ignored(e) else None)
            p.goto(URL)
            p.wait_for_selector(".home", timeout=20000)
            wait(p, 500)
            check(f"{lang}: no settings button in the title bar", p.locator(".tb-settingsbtn").count() == 0)
            check(f"{lang}: no settings dialog or settings actions", p.locator("#settings-dialog, [data-action^='settings:']").count() == 0)
            check(f"{lang}: no language choices on the page", p.locator(".home [data-action^='lang:set:']").count() == 0)
            p.locator(".tb-langbtn").click()
            wait(p, 250)
            items = p.locator("#lang-menu [data-action^='lang:set:']").count()
            check(f"{lang}: topbar menu offers all three languages", items == 3, str(items))
            p.keyboard.press("Escape")
            wait(p, 200)
            p.locator('[data-action="home:open:writer"]').click()
            p.wait_for_selector("#w-page", timeout=10000)
            wait(p, 700)
            p.locator('[data-action="writer:tab:file"]').click()
            wait(p, 700)
            bs = p.locator(".backstage")
            check(f"{lang}/writer: backstage has no settings action", bs.locator("[data-action^='settings:']").count() == 0)
            btext = bs.inner_text()
            check(f"{lang}/writer: backstage text does not mention settings", all(w.lower() not in btext.lower() for w in exp["bad"]), btext[:220].replace("\n", " | "))
            ctx.close()

        # 4) First-launch chooser text: no mention of Settings; it points to the top bar.
        for lang, exp in EXPECT.items():
            ctx = browser.new_context(locale=exp["locale"], viewport={"width": 1440, "height": 1000})
            p = ctx.new_page()
            p.on("pageerror", lambda e: errors.append(str(e)) if not errors_ignored(e) else None)
            p.goto(URL)
            p.wait_for_selector("#lang-chooser", timeout=20000)
            wait(p, 300)
            p.locator(f'[data-action="lang:choose:{lang}"]').click()
            wait(p, 300)
            ctext = p.locator(".lang-chooser-text").inner_text()
            check(f"{lang}: chooser text points to the top bar", exp["chooser_ok"].lower() in ctext.lower(), ctext)
            check(f"{lang}: chooser text does not mention settings", all(w.lower() not in ctext.lower() for w in exp["bad"]), ctext)
            ctx.close()

        browser.close()


try:
    run()
except Exception as e:
    failures.append("SCRIPT ERROR: " + repr(e) + "\n" + traceback.format_exc())

print("=== CHECKS ===")
for n, ok, d in results:
    print(("PASS " if ok else "FAIL ") + n + ((" | " + d.replace("\n", " ")[:180]) if (not ok and d) else ""))
print(f"=== {sum(1 for _, ok, _ in results if ok)}/{len(results)} passed, {len(failures)} failures ===")
errs = [e for e in errors if not errors_ignored(e)]
print("PAGE ERRORS:", errs[:10])
for f in failures:
    print("DETAIL:", f[:800])
if failures:
    sys.exit(1)
