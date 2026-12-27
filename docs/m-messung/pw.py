import os, sys, json, time
from playwright.sync_api import sync_playwright

BASE = os.environ.get("BASE", "http://localhost:3000/")
ENV = dict(os.environ)
ENV["LD_LIBRARY_PATH"] = "/tmp/pw/libs/usr/lib/x86_64-linux-gnu:/tmp/pw/libs/lib/x86_64-linux-gnu"
ENV["FONTCONFIG_FILE"] = "/tmp/pw/fonts.conf"
os.environ.update(ENV)

def launch(pw, width=1280, height=800, accept_downloads=True):
    b = pw.chromium.launch(args=["--no-sandbox","--disable-gpu","--disable-dev-shm-usage","--js-flags=--expose-gc"])
    ctx = b.new_context(viewport={"width": width, "height": height}, accept_downloads=accept_downloads, locale="de-DE")
    pg = ctx.new_page()
    errs = []
    pg.on("pageerror", lambda e: errs.append(str(e)))
    pg.on("console", lambda m: errs.append("console:"+m.text) if m.type == "error" else None)
    return b, ctx, pg, errs

def home(pg, base=None):
    pg.goto(base or BASE)
    pg.wait_for_selector(".home", timeout=20000)
    # P11: first launch asks for the interface language (browser language is
    # preselected). The old probes stay German (locale de-DE), so confirm once.
    if pg.query_selector("#lang-chooser"):
        pg.click('[data-action="lang:confirm"]')
        pg.wait_for_timeout(300)

def open_view(pg, view):
    pg.click(f'[data-action="home:open:{view}"]')
    pg.wait_for_selector(f"#app.view-{view}", timeout=10000)
    pg.wait_for_timeout(300)
