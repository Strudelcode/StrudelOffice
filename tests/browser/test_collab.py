"""P12-P14 collaboration: DE/EN/RU UI, live sync and hardening of inbound messages."""
import json, re, sys, time, traceback
from playwright.sync_api import sync_playwright
from common import URL, launch_args

fails = []
passed = []


def check(name, cond, detail=""):
    (passed if cond else fails).append(name)
    print(("PASS " if cond else "FAIL ") + name + ((" | " + str(detail)[:240]) if not cond else ""))


def wait(p, ms=400):
    p.wait_for_timeout(ms)


def choose(p, code):
    p.wait_for_selector("#lang-chooser", timeout=20000)
    wait(p, 250)
    p.locator(f'[data-action="lang:choose:{code}"]').click()
    wait(p, 150)
    p.locator('[data-action="lang:confirm"]').click()
    wait(p, 900)
    p.wait_for_selector(".home", timeout=10000)


def switch_lang(p, code):
    p.locator(".tb-langbtn").click()
    wait(p, 200)
    p.locator(f'[data-action="lang:set:{code}"]').click()
    wait(p, 1000)


try:
    with sync_playwright() as pw:
        browser = pw.chromium.launch(**launch_args())
        ctx = browser.new_context(locale="en-US", viewport={"width": 1440, "height": 1000})
        errs = []
        reqs = []

        p1 = ctx.new_page()
        p1.on("pageerror", lambda e: errs.append("p1:" + str(e)))
        p1.on("request", lambda r: reqs.append(r.url))
        p1.goto(URL)
        choose(p1, "en")

        # ---- EN collab UI + session offer/join + live sync ----
        p1.locator('[data-action="home:open:writer"]').click()
        wait(p1, 800)
        p1.wait_for_selector("#w-page", timeout=10000)
        p1.locator('[data-action="writer:tab:review"]').first.click()
        wait(p1, 400)
        rib = p1.locator(".ribbon").first.text_content()
        check(
            "EN review ribbon collab localized",
            "Collaborate" in rib and "Share session" in rib and "Zusammenarbeiten" not in rib and "Sitzung teilen" not in rib,
            rib[:200],
        )
        p1.locator('.rgroup.collab-group [data-action="collab:open"]').click()
        wait(p1, 400)
        dlg = p1.locator("#collab-dialog").inner_text() if p1.locator("#collab-dialog").count() else ""
        check(
            "EN collab dialog localized",
            "No active session." in dlg and "Share session" in dlg and "Enter code" in dlg and "Join" in dlg and "Close" in dlg,
            dlg[:300],
        )
        check(
            "EN collab dialog no German",
            not any(w in dlg for w in ["Zusammenarbeiten", "Sitzung", "Beitreten", "Code eingeben", "Schließen", "Keine Sitzung", "Mitglieder"]),
            dlg[:300],
        )
        p1.locator("#collab-dialog-toggle").click()
        wait(p1, 700)
        code = p1.locator("#collab-code-badge").inner_text().strip() if p1.locator("#collab-code-badge").count() else ""
        check("EN collab session code shown", bool(re.match(r"^[A-Z0-9]{4,8}$", code)), code)

        p2 = ctx.new_page()
        p2.on("pageerror", lambda e: errs.append("p2:" + str(e)))
        p2.goto(URL)
        wait(p2, 900)
        if p2.locator("#lang-chooser").count():
            choose(p2, "en")
        p2.locator('[data-action="home:open:writer"]').click()
        wait(p2, 800)
        p2.wait_for_selector("#w-page", timeout=10000)
        p2.locator('[data-action="writer:tab:review"]').first.click()
        wait(p2, 400)
        p2.locator('.rgroup.collab-group [data-action="collab:open"]').click()
        wait(p2, 500)
        has_offer = p2.locator('[data-action^="collab:join-offer:"]').count() > 0
        check("EN collab offer visible in second window", has_offer, p2.locator("#collab-dialog").inner_text()[:200])
        if has_offer:
            p2.locator('[data-action^="collab:join-offer:"]').first.click()
        else:
            p2.fill("#collab-code", code)
            p2.locator("#collab-join-btn").click()
        wait(p2, 1600)
        tb2 = p2.locator("#tb-collab-session").inner_text() if p2.locator("#tb-collab-session").count() else ""
        check("EN collab guest joined", ("Session" in tb2) and (code in tb2), tb2)

        p1.locator("#collab-close-btn").click()
        wait(p1, 300)
        p1.locator("#w-page .w-p").nth(1).click()
        wait(p1, 150)
        p1.keyboard.press("End")
        p1.keyboard.type(" SYNC123")
        wait(p1, 1800)
        guest_txt = p2.locator("#w-page").inner_text()
        check("EN collab edit syncs to guest", "SYNC123" in guest_txt, guest_txt[-200:])

        # ---- RU switch while a session is active ----
        switch_lang(p1, "ru")
        wait(p1, 500)
        rib_ru = p1.locator(".ribbon").first.text_content()
        check(
            "RU review ribbon collab localized",
            "Совместная работа" in rib_ru and "Поделиться сеансом" in rib_ru and "Zusammenarbeiten" not in rib_ru and "Sitzung teilen" not in rib_ru,
            rib_ru[:250],
        )
        tb_ru = p1.locator("#tb-collab-session").inner_text() if p1.locator("#tb-collab-session").count() else ""
        check("RU collab topbar badge", ("Сеанс" in tb_ru) and (code in tb_ru), tb_ru)
        if not p1.locator("#collab-dialog").count():
            p1.locator('.rgroup.collab-group [data-action="collab:open"]').click()
            wait(p1, 450)
        dlg_ru = p1.locator("#collab-dialog").inner_text() if p1.locator("#collab-dialog").count() else ""
        check(
            "RU collab dialog localized",
            ("Сеанс открыт: код" in dlg_ru) and ("Завершить сеанс" in dlg_ru) and ("Участники" in dlg_ru) and ("Закрыть" in dlg_ru) and ("Код сеанса" in dlg_ru),
            dlg_ru[:300],
        )
        check(
            "RU collab dialog no German",
            not any(w in dlg_ru for w in ["Zusammenarbeiten", "Sitzung", "Mitglieder", "Beitreten", "Schließen", "Keine Sitzung"]),
            dlg_ru[:300],
        )
        p1.locator("#collab-leave-btn").click()
        wait(p1, 900)

        # ---- Hostile collab messages: peer color/abbr/cursor sanitization ----
        p1.locator('[data-action="nav:home"]').click()
        wait(p1, 700)
        p1.wait_for_selector(".home", timeout=8000)
        p1.locator('[data-action="home:open:calc"]').click()
        wait(p1, 900)
        p1.wait_for_selector("#calc-grid", timeout=10000)
        draft = p1.evaluate("localStorage.getItem('strudel.calc.draft')")
        p1.locator('[data-action="calc:tab:review"]').first.click()
        wait(p1, 400)
        c_rib = p1.locator(".ribbon").first.text_content()
        check("RU calc review ribbon collab", "Совместная работа" in c_rib and "Поделиться сеансом" in c_rib and "Zusammenarbeiten" not in c_rib, c_rib[:250])
        p1.locator('[data-action="collab:open"]').first.click()
        wait(p1, 400)
        c_dlg = p1.locator("#collab-dialog").inner_text() if p1.locator("#collab-dialog").count() else ""
        check("RU calc collab dialog", "Совместная работа" in c_dlg and "Введите код" in c_dlg and "Присоединиться" in c_dlg, c_dlg[:200])
        p1.locator("#collab-dialog-toggle").click()
        wait(p1, 700)

        p2.evaluate("""() => {
          window.__msgs = [];
          window.__ch = new BroadcastChannel('strudeloffice-collab');
          window.__ch.onmessage = e => { try { window.__msgs.push(e.data); } catch(_){} };
          window.__post = o => window.__ch.postMessage(JSON.stringify(o));
        }""")
        p2.evaluate("window.__post({t:'hello', app:'calc', from:'evil-probe', abbr:'EV', color:'#0078d4', cursor:null})")
        offer = None
        for _ in range(20):
            wait(p2, 150)
            for m in p2.evaluate("window.__msgs.slice()"):
                try:
                    o = json.loads(m)
                except Exception:
                    continue
                if o.get("t") == "offer" and o.get("app") == "calc":
                    offer = o
                    break
            if offer:
                break
        check("calc collab offer discovered", offer is not None, str(offer)[:200])
        if offer:
            sid = offer["sid"]
            evil_color = "red;background-image:url(/pixeltrack);position:fixed;top:0;left:0;width:100vw;height:100vh;z-index:2147483647"
            p2.evaluate("""(o) => window.__post(o)""", {
                "t": "beat", "app": "calc", "sid": sid, "from": "evil-peer",
                "abbr": '<img src=x onerror="window.__xss=1">', "color": evil_color,
                "cursor": {"app": "calc", "row": '1"]', "col": "x", "sheet": 0},
            })
            wait(p1, 900)
            check("hostile peer abbr did not execute", p1.evaluate("window.__xss === undefined"))
            check("hostile peer injected no img", p1.evaluate("document.querySelectorAll('#tb-collab img, #collab-dialog img, #collab-cursors img').length === 0"))
            dot = p1.evaluate("""() => {
              const el = document.querySelector('#tb-collab .tb-peer-dot');
              if (!el) return null;
              const cs = getComputedStyle(el); const b = el.getBoundingClientRect();
              return {position: cs.position, bgImage: cs.backgroundImage, zIndex: cs.zIndex, w: Math.round(b.width), h: Math.round(b.height)};
            }""")
            check(
                "hostile peer color clamped in topbar",
                dot is not None and dot["position"] != "fixed" and dot["bgImage"] == "none" and dot["w"] <= 60 and dot["h"] <= 60,
                dot,
            )
            ddot = p1.evaluate("""() => {
              const el = document.querySelector('#collab-dialog .collab-dot');
              if (!el) return null;
              const cs = getComputedStyle(el); const b = el.getBoundingClientRect();
              return {position: cs.position, bgImage: cs.backgroundImage, w: Math.round(b.width), h: Math.round(b.height)};
            }""")
            check(
                "hostile peer color clamped in dialog",
                ddot is not None and ddot["position"] != "fixed" and ddot["bgImage"] == "none" and ddot["w"] <= 60 and ddot["h"] <= 60,
                ddot,
            )
            abbr_len = p1.evaluate("(() => { const e = document.querySelector('#tb-collab .tb-peer-abbr'); return e ? e.textContent.length : -1; })()")
            check("hostile peer abbr clipped", 0 <= abbr_len <= 8, abbr_len)
            check("hostile peer color caused no external request", not any("pixeltrack" in u for u in reqs), [u for u in reqs if "pixeltrack" in u])

            # ---- Hostile snapshot: 300 sheets must be capped by sanitize_untrusted ----
            p1.locator("#collab-leave-btn").click()
            wait(p1, 900)
            p1.locator('[data-action="collab:open"]').first.click()
            wait(p1, 400)
            p2.evaluate("window.__post({t:'offer', app:'calc', sid:'EVL2', from:'evil-peer', abbr:'EV', color:'#0078d4', cursor:null})")
            wait(p1, 500)
            btn = p1.locator('[data-action="collab:join-offer:EVL2"]')
            check("fake calc offer join button visible", btn.count() > 0)
            if btn.count() and draft:
                btn.first.click()
                wait(p1, 400)
                join = None
                for m in p2.evaluate("window.__msgs.slice()"):
                    try:
                        o = json.loads(m)
                    except Exception:
                        continue
                    if o.get("t") == "join" and o.get("sid") == "EVL2":
                        join = o
                        break
                check("fake calc join request seen", join is not None, str(join)[:200])
                if join:
                    j = json.loads(draft)
                    j["sheets"] = [{"name": "S%d" % i} for i in range(300)]
                    j["sheets"][0]["cells"] = [[[1, 1], {"input": "7", "format": {"fill": "red;background-image:url(/pixeltrack2)"}}]]
                    model_json = json.dumps(j)
                    p2.evaluate("""(o) => window.__post(o)""", {
                        "t": "state", "app": "calc", "sid": "EVL2", "to": join["from"],
                        "from": "evil-peer", "abbr": "EV", "color": "#0078d4", "cursor": None,
                        "host": "evil-peer", "peers": [], "model_json": model_json,
                    })
                    tabs = []
                    for _ in range(40):
                        wait(p1, 150)
                        try:
                            tabs = p1.evaluate("Array.from(document.querySelectorAll('.sheet-tab')).map(e=>e.innerText)")
                            if tabs:
                                break
                        except Exception:
                            pass
                    check("joined 300-sheet snapshot capped at 100 tabs", 0 < len(tabs) <= 100, [len(tabs), tabs[:2], tabs[-2:] if tabs else []])
                    check("joined snapshot session shown", "EVL2" in (p1.locator("#tb-collab-session").inner_text() if p1.locator("#tb-collab-session").count() else ""))
                    wait(p1, 400)
                    cell_txt = p1.evaluate("(() => { const e = document.querySelector('.calc-cell[data-action=\"calc:cell:1:1\"]'); return e ? e.innerText.trim() : ''; })()")
                    check("joined snapshot renders sanitized sheet", "7" in cell_txt, cell_txt)
                    check("joined snapshot fill caused no external request", not any("pixeltrack2" in u for u in reqs), [u for u in reqs if "pixeltrack2" in u])
        check("collab test no page errors", not errs, errs[:3])
        ctx.close()
        browser.close()
except Exception as e:
    fails.append("SCRIPT ERROR")
    print("SCRIPT ERROR:", repr(e))
    traceback.print_exc()

print(f"=== {len(passed)} passed, {len(fails)} failed ===")
if fails:
    print("FAILED:", fails)
    sys.exit(1)
