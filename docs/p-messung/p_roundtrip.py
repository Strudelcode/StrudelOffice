"""P1: Datei-Rundlauf der O10-Ergebnisse (speichern, in frischem Browser öffnen, prüfen).

Vier Dateien werden über StrudelOffice gespeichert und danach in einem neuen,
leeren Browserprofil über die Dateiöffnung wieder geladen:
  1. downloads/p1/p1-serienbrief.docx  – Serienbrief mit 3 Empfängern, fertig gestellt
  2. downloads/p1/p1-diagramm.xlsx     – Calc-Daten A1:C6 + Diagramm (Titel, Achsen)
  3. downloads/p1/p1-pivot.xlsx        – Calc-Pivot nach Aktualisieren (Gesamt 68)
  4. downloads/p1/p1-folienmaster.pptx – Slides mit Master (Hintergrund/Schriften) + 2 Animationen

Aufruf:
    BASE=https://strudeloffice-2lqdr6-preview.freebuff.site/ python3 docs/p-messung/p_roundtrip.py
Ergebnis: docs/p-messung/p-roundtrip.json
"""
import os, sys, json

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "m-messung"))
from k_common import *

BASE = os.environ.get("BASE", "https://strudeloffice-2lqdr6-preview.freebuff.site/") + "?v=p1round"
OUT = "downloads/p1"
os.makedirs(OUT, exist_ok=True)
REPORT = {}


def put(pg, r, c, text):
    pg.locator(f'[data-action="calc:cell:{r}:{c}"]').first.click(); pg.wait_for_timeout(40)
    pg.keyboard.type(text, delay=5); pg.keyboard.press("Enter"); pg.wait_for_timeout(55)


def ctext(pg, r, c):
    loc = pg.locator(f'[data-action="calc:cell:{r}:{c}"]').first
    return loc.inner_text().strip() if loc.count() else ""


def save_dl(pg, path):
    with pg.expect_download(timeout=25000) as dl:
        pg.keyboard.press("Control+s")
    d = dl.value
    d.save_as(path)
    pg.wait_for_timeout(350)
    return d.suggested_filename


def reopen(pw, path, view):
    b, ctx, pg, errs = launch(pw, 1280, 800)
    pg.set_default_timeout(9000)
    home(pg, base=BASE)
    pg.wait_for_selector("#file-input", state="attached")
    pg.set_input_files("#file-input", os.path.abspath(path))
    pg.wait_for_selector(f"#app.view-{view}", timeout=12000)
    pg.wait_for_timeout(900)
    return b, ctx, pg, errs


with sync_playwright() as pw:
    # ------------------------------------------------------------------
    # 1) Writer: Serienbrief fertig stellen, als .docx speichern, neu öffnen
    # ------------------------------------------------------------------
    b, ctx, pg, errs = launch(pw, 1280, 800); pg.set_default_timeout(9000)
    home(pg, base=BASE)
    pg.click('[data-action="home:new:writer"]'); pg.wait_for_selector("#app.view-writer"); pg.wait_for_timeout(400)
    pg.click('[data-action="writer:tab:sendungen"]'); pg.wait_for_timeout(150)
    pg.click('[data-action="writer:rc:list"]'); pg.wait_for_selector("#w-rc-dialog"); pg.wait_for_timeout(250)
    for _ in range(10):
        n = pg.locator("#w-rc-dialog tbody tr input.rc-in").count() // 5
        if n >= 3:
            break
        pg.click('[data-action="writer:rc:add"]'); pg.wait_for_timeout(220)
    recips = [("Frau", "Erika Mustermann", "Hauptstraße 1", "10115", "Berlin"),
              ("Familie", "Petra Ohne-PLZ", "", "", "Köln"),
              ("Herr", "Max Beispiel", "Am Anger 7", "20095", "Hamburg")]
    for i, vals in enumerate(recips):
        for key, val in zip(["salutation", "name", "street", "plz", "city"], vals):
            pg.fill(f"#w-rc-{i}-{key}", val); pg.keyboard.press("Tab"); pg.wait_for_timeout(50)
    pg.click('#w-rc-dialog [data-action="writer:rc:close"]'); pg.wait_for_timeout(300)
    pg.click("#w-page .w-p"); pg.wait_for_timeout(120)
    pg.keyboard.press("Control+a"); pg.wait_for_timeout(80); pg.keyboard.press("Backspace"); pg.wait_for_timeout(120)
    for line in ["«Anrede»", "«Name»", "«Straße»", "«PLZ» «Ort»"]:
        pg.keyboard.insert_text(line); pg.keyboard.press("Enter"); pg.wait_for_timeout(70)
    pg.click('[data-action="writer:rc:finish"]'); pg.wait_for_timeout(450)
    bar = pg.inner_text(".w-merge-bar") if pg.query_selector(".w-merge-bar") else ""
    text_before = pg.inner_text("#w-page")
    check("Rundlauf Writer: Serienbrief fertig gestellt (Empfänger 1 von 3, Erika Mustermann)", "Empfänger 1 von 3" in bar and "Erika Mustermann" in bar and "Frau" in text_before and "10115 Berlin" in text_before, bar)
    save_err0 = list(errs)
    path = os.path.join(OUT, "p1-serienbrief.docx")
    suggested = save_dl(pg, path)
    REPORT["writer"] = {"datei": path, "bytes": os.path.getsize(path), "vorgabe": suggested, "errors": save_err0}
    # Frisches Profil: Die .docx enthält die Vorlage mit Platzhaltern (der Empfängerdatensatz
    # liegt in StrudelOffice im Browserprofil, nicht in der Office-Datei).
    b2, ctx2, pg2, errs2 = reopen(pw, path, "writer")
    wt = pg2.inner_text("#w-page")
    ok = all(x in wt for x in ["«Anrede»", "«Name»", "«Straße»", "«PLZ» und «Ort»"]) or all(x in wt for x in ["«Anrede»", "«Name»", "«Straße»", "«PLZ»", "«Ort»"])
    REPORT["writer"].update({"vorlage_text": wt[:120].replace("\n", " "), "errors_open_frisch": list(errs2)})
    check("Rundlauf Writer: .docx in frischem Profil geöffnet, Serienbrief-Vorlage mit allen Platzhaltern da", ok, wt[:160])
    b2.close()
    # Gleiches Profil: Empfängerliste liegt im localStorage des ursprünglichen Kontexts;
    # deshalb dort ein neues Blatt öffnen und die gespeicherte Datei damit fortsetzen.
    pg_s = ctx.new_page()
    errs_s = []
    pg_s.on("pageerror", lambda e: errs_s.append(str(e)))
    pg_s.on("console", lambda m: errs_s.append("console:" + m.text) if m.type == "error" else None)
    pg_s.set_default_timeout(9000)
    home(pg_s, base=BASE)
    pg_s.wait_for_selector("#file-input", state="attached")
    pg_s.set_input_files("#file-input", os.path.abspath(path))
    pg_s.wait_for_selector("#app.view-writer", timeout=12000); pg_s.wait_for_timeout(900)
    pg_s.click('[data-action="writer:tab:sendungen"]'); pg_s.wait_for_timeout(150)
    pg_s.click('[data-action="writer:rc:finish"]'); pg_s.wait_for_timeout(450)
    bar_after = pg_s.inner_text(".w-merge-bar") if pg_s.query_selector(".w-merge-bar") else ""
    wt_after = pg_s.inner_text("#w-page")
    ok2 = "Empfänger 1 von 3" in bar_after and "Erika Mustermann" in bar_after and all(x in wt_after for x in ["Frau", "Hauptstraße 1", "10115 Berlin"]) and "«" not in wt_after
    REPORT["writer"].update({"merge_bar": bar_after, "merge_text": wt_after[:160].replace("\n", " "), "errors_open": list(errs_s)})
    check("Rundlauf Writer: im gleichen Profil .docx geöffnet und mit den 3 Empfängern fertig gestellt (Empfänger 1: Erika Mustermann)", ok2, [bar_after, wt_after[:120]])
    check("Rundlauf Writer: keine JS-/Konsolenfehler", len(save_err0) == 0 and len(errs2) == 0 and len(errs_s) == 0, save_err0[:2] + errs2[:2] + errs_s[:2])
    b.close()

    # ------------------------------------------------------------------
    # 2) Calc: Daten + Diagramm speichern, neu öffnen
    # ------------------------------------------------------------------
    b, ctx, pg, errs = launch(pw, 1280, 800); pg.set_default_timeout(9000)
    home(pg, base=BASE)
    pg.click('[data-action="home:new:calc"]'); pg.wait_for_selector("#app.view-calc"); pg.wait_for_timeout(400)
    rows = [("Monat", "Produkt", "Umsatz"), ("Jan", "A", "10"), ("Jan", "B", "20"), ("Feb", "A", "15"), ("Feb", "B", "5"), ("Mär", "A", "8")]
    for r, row in enumerate(rows, 1):
        for c, v in enumerate(row, 1):
            put(pg, r, c, v)
    pg.locator('[data-action="calc:cell:1:1"]').click(); pg.wait_for_timeout(70)
    pg.locator('[data-action="calc:cell:6:3"]').click(modifiers=["Shift"]); pg.wait_for_timeout(100)
    pg.click('[data-action="calc:tab:insert"]'); pg.wait_for_timeout(120)
    pg.click('[data-action="calc:chart"]'); pg.wait_for_timeout(450)
    pg.fill("#calc-chart-title", "Umsatz je Monat"); pg.keyboard.press("Tab"); pg.wait_for_timeout(180)
    pg.select_option("#calc-chart-kind", "line"); pg.wait_for_timeout(300)
    pg.fill("#calc-chart-xtitle", "Monat"); pg.keyboard.press("Tab"); pg.wait_for_timeout(120)
    pg.fill("#calc-chart-ytitle", "Euro"); pg.keyboard.press("Tab"); pg.wait_for_timeout(120)
    pg.select_option('[data-field="calc-chart:labels"]', "1"); pg.wait_for_timeout(250)
    pg.click('[data-action="calc:chart-close"]'); pg.wait_for_timeout(300)
    svg_before = pg.inner_text(".calc-chart-box") if pg.query_selector(".calc-chart-box") else ""
    svg_before += pg.evaluate("() => document.querySelector('.calc-chart-box svg')?.textContent || ''")
    check("Rundlauf Calc-Diagramm: vor dem Speichern angelegt (Titel, Achsen, Datenbeschriftung)", pg.locator(".calc-chart-box svg").count() == 1 and "Umsatz je Monat" in svg_before and "Monat" in svg_before and "Euro" in svg_before, svg_before[:160])
    path = os.path.join(OUT, "p1-diagramm.xlsx")
    suggested = save_dl(pg, path)
    save_err1 = list(errs)
    REPORT["diagramm"] = {"datei": path, "bytes": os.path.getsize(path), "vorgabe": suggested, "errors": save_err1}
    b.close()
    b, ctx, pg, errs = reopen(pw, path, "calc")
    svg_after = pg.evaluate("() => document.querySelector('.calc-chart-box svg')?.textContent || ''")
    chart_txt = (pg.inner_text(".calc-chart-box") if pg.query_selector(".calc-chart-box") else "") + " " + svg_after
    cells_ok = (ctext(pg, 1, 1), ctext(pg, 2, 3), ctext(pg, 6, 1)) == ("Monat", "10", "Mär")
    cb = pg.locator(".calc-chart-box").first.bounding_box() if pg.locator(".calc-chart-box").count() else None
    cell6 = pg.locator('[data-action="calc:cell:6:3"]').first.bounding_box()
    ok = pg.locator(".calc-chart-box svg").count() == 1 and all(x in chart_txt for x in ["Umsatz je Monat", "Monat", "Euro", "10", "20"]) and cells_ok and cb and cell6 and cb["y"] > cell6["y"] + cell6["height"] + 5
    REPORT["diagramm"].update({"svg_text": svg_after[:200], "cells_ok": cells_ok, "chart_box": cb, "cell_6_3": cell6, "errors_open": list(errs)})
    check("Rundlauf Calc-Diagramm: .xlsx neu geöffnet, Daten A1:C6 und Diagramm (Titel, Achsen, Werte) unterhalb der Daten da", ok, [chart_txt[:120], cells_ok, cb, cell6])
    check("Rundlauf Calc-Diagramm: keine JS-/Konsolenfehler", len(save_err1) == 0 and len(errs) == 0, save_err1[:2] + errs[:2])
    b.close()

    # ------------------------------------------------------------------
    # 3) Calc: Pivot speichern (nach Aktualisieren, Gesamt 68), neu öffnen
    # ------------------------------------------------------------------
    b, ctx, pg, errs = launch(pw, 1280, 800); pg.set_default_timeout(9000)
    home(pg, base=BASE)
    pg.click('[data-action="home:new:calc"]'); pg.wait_for_selector("#app.view-calc"); pg.wait_for_timeout(400)
    rows = [("Monat", "Produkt", "Umsatz"), ("Jan", "A", "10"), ("Jan", "B", "20"), ("Feb", "A", "15"), ("Feb", "B", "5"), ("Mär", "A", "8")]
    for r, row in enumerate(rows, 1):
        for c, v in enumerate(row, 1):
            put(pg, r, c, v)
    pg.locator('[data-action="calc:cell:1:1"]').click(); pg.wait_for_timeout(70)
    pg.locator('[data-action="calc:cell:6:3"]').click(modifiers=["Shift"]); pg.wait_for_timeout(100)
    pg.click('[data-action="calc:tab:data"]'); pg.wait_for_timeout(100)
    pg.click('[data-action="calc:pivot"]'); pg.wait_for_selector("#pv-dialog"); pg.wait_for_timeout(220)
    pg.click('#pv-dialog [data-action="calc:pivot:ok"]'); pg.wait_for_timeout(450)
    pg.click('#calc-pivot-bar [data-action="calc:pivot:source"]'); pg.wait_for_timeout(350)
    put(pg, 3, 3, "30")
    pg.evaluate("() => { [...document.querySelectorAll('.sheet-tab')].find(e => e.textContent.trim() === 'Pivot')?.click(); }"); pg.wait_for_timeout(300)
    pg.click('#calc-pivot-bar [data-action="calc:pivot:refresh"]'); pg.wait_for_timeout(450)
    total_before = ctext(pg, 6, 4)
    check("Rundlauf Calc-Pivot: vor dem Speichern aktualisiert (Jan/B 30, Gesamt 68)", total_before == "68" and ctext(pg, 3, 3) == "30", [total_before, ctext(pg, 3, 3), toast(pg)])
    path = os.path.join(OUT, "p1-pivot.xlsx")
    suggested = save_dl(pg, path)
    save_err2 = list(errs)
    REPORT["pivot"] = {"datei": path, "bytes": os.path.getsize(path), "vorgabe": suggested, "errors": save_err2}
    b.close()
    b, ctx, pg, errs = reopen(pw, path, "calc")
    tabs = pg.eval_on_selector_all(".sheet-tab", "els => els.map(e => e.textContent.trim())")
    act = pg.evaluate("() => document.querySelector('.sheet-tab.active')?.textContent.trim()")
    if act != "Pivot":
        pg.evaluate("() => { [...document.querySelectorAll('.sheet-tab')].find(e => e.textContent.trim() === 'Pivot')?.click(); }"); pg.wait_for_timeout(300)
    g = {f"{r},{c}": ctext(pg, r, c) for r in range(2, 7) for c in range(1, 5)}
    bar = pg.inner_text("#calc-pivot-bar") if pg.query_selector("#calc-pivot-bar") else ""
    ok = tabs == ["Tabelle1", "Pivot"] and g.get("3,1") == "Jan" and g.get("3,2") == "10" and g.get("3,3") == "30" and g.get("3,4") == "40" and g.get("6,4") == "68" and "Bereich A1:C6" in bar and "Gesamt" not in bar
    REPORT["pivot"].update({"tabs": tabs, "grid": g, "bar": bar, "errors_open": list(errs)})
    check("Rundlauf Calc-Pivot: .xlsx neu geöffnet, Blatt Pivot mit Werten (Jan/B 30, Zeile 40, Gesamt 68) und Pivot-Leiste", ok, [tabs, g, bar[:100]])
    check("Rundlauf Calc-Pivot: keine JS-/Konsolenfehler", len(save_err2) == 0 and len(errs) == 0, save_err2[:2] + errs[:2])
    b.close()

    # ------------------------------------------------------------------
    # 4) Slides: Folienmaster + 2 Animationen speichern, neu öffnen
    # ------------------------------------------------------------------
    b, ctx, pg, errs = launch(pw, 1280, 800); pg.set_default_timeout(9000)
    home(pg, base=BASE)
    pg.click('[data-action="home:new:slides"]'); pg.wait_for_selector("#app.view-slides"); pg.wait_for_timeout(450)
    pg.click('[data-action="slides:tab:view"]'); pg.wait_for_timeout(150)
    pg.click('[data-action="slides:master:open"]'); pg.wait_for_selector("#sl-master-dialog"); pg.wait_for_timeout(250)
    pg.fill("#sl-master-bg-color", "#eef2ff"); pg.keyboard.press("Tab"); pg.wait_for_timeout(220)
    pg.select_option("#sl-master-title-font", "Georgia"); pg.wait_for_timeout(250)
    pg.fill("#sl-master-title-color", "#112233"); pg.keyboard.press("Tab"); pg.wait_for_timeout(220)
    pg.select_option("#sl-master-body-font", "Verdana"); pg.wait_for_timeout(250)
    pg.fill("#sl-master-body-color", "#334455"); pg.keyboard.press("Tab"); pg.wait_for_timeout(220)
    # 2 Animationen auf Folie 1: Titel Einblenden/Klick 0,5 s; Untertitel Von links/Nach vorheriger 0,7 s
    pg.click('#sl-master-dialog [data-action="slides:master:close"]'); pg.wait_for_timeout(300)
    pg.click('[data-action="slides:tab:animations"]'); pg.wait_for_timeout(180)
    def select_obj(oid):
        pg.evaluate("""(oid) => {
          const e = document.querySelector(`#sl-canvas .sl-obj[data-object="${oid}"]`);
          const r = e.getBoundingClientRect();
          const o = {bubbles: true, cancelable: true, clientX: r.left + r.width / 2, clientY: r.top + r.height / 2, button: 0};
          e.dispatchEvent(new MouseEvent('mousedown', Object.assign({buttons: 1}, o)));
          window.dispatchEvent(new MouseEvent('mouseup', o));
        }""", oid)
        pg.wait_for_timeout(180)
    select_obj(1); pg.select_option("#sl-anim-trigger", "click"); pg.wait_for_timeout(150); pg.select_option("#sl-anim-dur", "500"); pg.wait_for_timeout(150); pg.click('[data-action="slides:anim:fade-in"]'); pg.wait_for_timeout(350)
    select_obj(2); pg.select_option("#sl-anim-trigger", "after"); pg.wait_for_timeout(150); pg.select_option("#sl-anim-dur", "700"); pg.wait_for_timeout(150); pg.click('[data-action="slides:anim:fly-left"]'); pg.wait_for_timeout(350)
    pg.click('[data-action="slides:tab:view"]'); pg.wait_for_timeout(150)
    if pg.locator("#sl-timeline").count() == 0 or not pg.locator("#sl-timeline").is_visible():
        pg.click('[data-action="slides:anim:panel"]'); pg.wait_for_timeout(300)
    rows_before = pg.eval_on_selector_all(".sl-tl-row:not(.sl-tl-empty)", "els => els.map(r => ({eff: r.querySelector('[data-field^=\"sl-tl:effect\"]')?.value, trig: r.querySelector('[data-field^=\"sl-tl:trigger\"]')?.value, dur: r.querySelector('[data-field^=\"sl-tl:dur\"]')?.value}))")
    check("Rundlauf Slides: vor dem Speichern Master gesetzt und 2 Animationen angelegt", [x["eff"] for x in rows_before] == ["fade-in", "fly-left"] and [x["trig"] for x in rows_before] == ["click", "after"] and [x["dur"] for x in rows_before] == ["0.5", "0.7"], rows_before)
    pg.click(".sl-stage", position={"x": 8, "y": 8}); pg.wait_for_timeout(150)
    path = os.path.join(OUT, "p1-folienmaster.pptx")
    suggested = save_dl(pg, path)
    save_err3 = list(errs)
    REPORT["slides"] = {"datei": path, "bytes": os.path.getsize(path), "vorgabe": suggested, "errors": save_err3}
    b.close()
    b, ctx, pg, errs = reopen(pw, path, "slides")
    bg = pg.evaluate("() => { const c = document.querySelector('#sl-canvas'); return c ? getComputedStyle(c).backgroundColor : ''; }")
    html_c = pg.evaluate("() => document.querySelector('#sl-canvas')?.innerHTML || ''")
    pg.click('[data-action="slides:tab:view"]'); pg.wait_for_timeout(150)
    pg.click('[data-action="slides:master:open"]'); pg.wait_for_selector("#sl-master-dialog"); pg.wait_for_timeout(250)
    mv = {k: pg.input_value(f"#sl-master-{k}") for k in ["bg-color", "title-font", "title-color", "body-font", "body-color"]}
    pg.click('#sl-master-dialog [data-action="slides:master:close"]'); pg.wait_for_timeout(250)
    if pg.locator("#sl-timeline").count() == 0 or not pg.locator("#sl-timeline").is_visible():
        pg.click('[data-action="slides:anim:panel"]'); pg.wait_for_timeout(300)
    rows_after = pg.eval_on_selector_all(".sl-tl-row:not(.sl-tl-empty)", "els => els.map(r => ({eff: r.querySelector('[data-field^=\"sl-tl:effect\"]')?.value, trig: r.querySelector('[data-field^=\"sl-tl:trigger\"]')?.value, dur: r.querySelector('[data-field^=\"sl-tl:dur\"]')?.value}))")
    bg_ok = "238, 242, 255" in bg or "rgb(238, 242, 255)" in bg
    master_ok = mv["bg-color"].lower() == "#eef2ff" and mv["title-font"] == "Georgia" and mv["title-color"].lower() == "#112233" and mv["body-font"] == "Verdana" and mv["body-color"].lower() == "#334455" and bg_ok and "Georgia" in html_c and "Verdana" in html_c
    anim_ok = len(rows_after) == 2 and [x["eff"] for x in rows_after] == ["fade-in", "fly-left"] and [x["trig"] for x in rows_after] == ["click", "after"] and [x["dur"] for x in rows_after] == ["0.5", "0.7"]
    REPORT["slides"].update({"master": mv, "bg": bg, "canvas_has_fonts": ["Georgia" in html_c, "Verdana" in html_c], "timeline": rows_after, "errors_open": list(errs)})
    check("Rundlauf Slides: .pptx neu geöffnet, Folienmaster (Hintergrund, Georgia/Verdana, Farben) wirkt auf der Folie", master_ok, [mv, bg, "Georgia" in html_c, "Verdana" in html_c])
    check("Rundlauf Slides: 2 Animationen mit Effekt, Startart und Dauer nach dem Öffnen wieder da", anim_ok, rows_after)
    check("Rundlauf Slides: keine JS-/Konsolenfehler", len(save_err3) == 0 and len(errs) == 0, save_err3[:2] + errs[:2])
    b.close()

    json.dump(REPORT, open(os.path.join(HERE, "p-roundtrip.json"), "w"), ensure_ascii=False, indent=1)
    summary("P1 Datei-Rundlauf")
    print("ROUNDTRIP", json.dumps({k: {kk: vv for kk, vv in v.items() if kk in ("datei", "bytes", "vorgabe")} for k, v in REPORT.items()}, ensure_ascii=False))
