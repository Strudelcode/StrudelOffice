import os, sys, json, time
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from pw import *
RESULTS = []
def check(name, cond, detail=""):
    RESULTS.append((name, bool(cond), detail))
    print(("PASS " if cond else "FAIL ") + name + ((" | " + str(detail)[:300]) if (detail and not cond) else ""))
    return bool(cond)
def toast(pg):
    try:
        return pg.inner_text(".toast") if pg.query_selector(".toast") else ""
    except Exception:
        return ""
def modal_input(pg, value, select_value=None):
    pg.wait_for_selector("#modal-input, #modal-format", timeout=5000)
    if pg.query_selector("#modal-input"):
        pg.fill("#modal-input", value)
    if select_value is not None:
        pg.select_option("#modal-format", select_value)
    pg.click('[data-action="modal:confirm"]')
    pg.wait_for_timeout(350)
def save_download(pg, key="Control+s", dest_dir=".tmp/k-probe"):
    with pg.expect_download(timeout=20000) as dl:
        pg.keyboard.press(key)
    d = dl.value
    path = os.path.join(dest_dir, d.suggested_filename)
    d.save_as(path)
    pg.wait_for_timeout(300)
    return path
def summary(tag):
    fails = [r for r in RESULTS if not r[1]]
    print(f"== {tag}: {len(RESULTS)-len(fails)} ok, {len(fails)} fails")
    for n,_,d in fails:
        print("   FAILED:", n, "|", str(d)[:200])
