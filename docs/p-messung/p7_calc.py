"""P7: Calc Zeilen/Spalten einfügen und löschen mit Formel-Anpassung, Undo/Redo, xlsx-Rundlauf.

Aufruf:
    BASE=https://strudeloffice-2lqdr6-preview.freebuff.site/ python3 docs/p-messung/p7_calc.py
Ergebnis: docs/p-messung/p7-calc.json, downloads/p7/, shots/p7/
"""
import os, sys, json, zipfile
import xml.etree.ElementTree as ET
from openpyxl import load_workbook

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "m-messung"))
from k_common import *

BASE = os.environ.get("BASE", "https://strudeloffice-2lqdr6-preview.freebuff.site/") + "?v=p7r2"
OUT = "downloads/p7"
SHOTS = "shots/p7"
os.makedirs(OUT, exist_ok=True)
os.makedirs(SHOTS, exist_ok=True)
REPORT = {}
X = "{http://schemas.openxmlformats.org/spreadsheetml/2006/main}"


def put(pg, r, c, text):
    pg.locator(f'[data-action="calc:cell:{r}:{c}"]').first.click(); pg.wait_for_timeout(45)
    pg.keyboard.type(text, delay=5); pg.keyboard.press("Enter"); pg.wait_for_timeout(100)


def cell_val(pg, r, c):
    loc = pg.locator(f'[data-action="calc:cell:{r}:{c}"]').first
    if not loc.count():
        return ""
    return loc.evaluate("el => { const c = el.cloneNode(true); c.querySelectorAll('button').forEach(b => b.remove()); return c.textContent.trim(); }")


def cell_classes(pg, r, c):
    loc = pg.locator(f'[data-action="calc:cell:{r}:{c}"]').first
    return (loc.get_attribute("class") or "") if loc.count() else ""


def sel(pg, r, c):
    pg.locator(f'[data-action="calc:cell:{r}:{c}"]').first.click(); pg.wait_for_timeout(110)


def sel_range(pg, r1, c1, r2, c2):
    pg.locator(f'[data-action="calc:cell:{r1}:{c1}"]').first.click(); pg.wait_for_timeout(70)
    pg.locator(f'[data-action="calc:cell:{r2}:{c2}"]').first.click(modifiers=["Shift"]); pg.wait_for_timeout(110)


def formula(pg, r, c):
    sel(pg, r, c)
    return pg.input_value("#calc-formula")


def draft(pg):
    return pg.evaluate("() => { const s = localStorage.getItem('strudel.calc.draft'); return s ? JSON.parse(s) : null; }")


def sheet_of(pg, name):
    d = draft(pg) or {}
    for sh in d.get("sheets") or []:
        if sh.get("name") == name:
            return sh
    return {}


def meta(pg):
    d = draft(pg) or {}
    act = d.get("active", 0)
    shs = d.get("sheets") or []
    return {"active": shs[act]["name"] if 0 <= act < len(shs) else "", "sheets": [s.get("name") for s in shs]}


def open_dv(pg):
    pg.click('[data-action="calc:tab:data"]'); pg.wait_for_timeout(90)
    pg.click('[data-action="calc:datavalid"]'); pg.wait_for_selector("#dv-dialog"); pg.wait_for_timeout(200)


def close_dv(pg):
    pg.click('#dv-dialog [data-action="calc:dv:close"]'); pg.wait_for_timeout(180)


def open_cf(pg):
    pg.click('[data-action="calc:tab:start"]'); pg.wait_for_timeout(90)
    pg.click('[data-action="calc:cf"]'); pg.wait_for_selector("#cf-dialog"); pg.wait_for_timeout(200)


def close_cf(pg):
    pg.click('#cf-dialog [data-action="calc:cf:close"]'); pg.wait_for_timeout(180)


def modal_info(pg):
    root = pg.locator("#modal-root")
    txt = root.inner_text().strip() if root.count() else ""
    title = pg.inner_text("#modal-root .modal h3") if pg.locator("#modal-root .modal h3").count() else txt.split("\n")[0]
    btn_ok = pg.locator('#modal-root [data-action="modal:confirm"]').count() > 0
    btn_cancel = pg.locator('#modal-root [data-action="modal:cancel"]').count() > 0
    return title, txt, btn_ok, btn_cancel


def click_modal(pg, action):
    pg.click(f'#modal-root [data-action="{action}"]'); pg.wait_for_timeout(250)


def type_enter(pg, text, wait=260):
    pg.keyboard.type(text, delay=5); pg.keyboard.press("Enter"); pg.wait_for_timeout(wait)


def paste_text(pg, text):
    pg.evaluate("""(text) => {
      const dt = new DataTransfer(); dt.setData('text/plain', text);
      const ev = new ClipboardEvent('paste', {clipboardData: dt, bubbles: true, cancelable: true});
      document.body.dispatchEvent(ev);
    }""", text)
    pg.wait_for_timeout(320)


def save_dl(pg, path, key="Control+s"):
    with pg.expect_download(timeout=25000) as dl:
        pg.keyboard.press(key)
    d = dl.value
    d.save_as(path)
    pg.wait_for_timeout(400)
    return d.suggested_filename


with sync_playwright() as pw:
    # ==================================================================
    # A) Daten, Formatierung, Datenüberprüfung, Pivot, Regeln prüfen
    # ==================================================================
    b, ctx, pg, errs = launch(pw, 1280, 900); pg.set_default_timeout(9000)
    try:
        ctx.grant_permissions(["clipboard-read", "clipboard-write"])
    except Exception:
        pass
    home(pg, base=BASE)
    pg.click('[data-action="home:new:calc"]'); pg.wait_for_selector("#app.view-calc"); pg.wait_for_timeout(450)

    rows = [
        ("Name", "Wert", "Summe", "Verweis", "Prüfung", "Liste"),
        ("Apfel", "10", "=B2*2", "=B2*3", "", "Apfel"),
        ("Birne", "20", "=SUMME(B2:B3)", "=B3+1", "", "Birne"),
        ("Kirsche", "30", "=B4*2", "=B4+1", "", "Kirsche"),
        ("Gesamt", "=SUMME(B2:B4)", "=B2+B3+B4", "=B5*1", "", ""),
    ]
    for r, row in enumerate(rows, 1):
        for c, v in enumerate(row, 1):
            if v != "":
                put(pg, r, c, v)

    check("P7 Ausgangslage: Formeln liefern 20/30/60/60/60/60",
          all(cell_val(pg, r, c) == v for r, c, v in [(2, 3, "20"), (3, 3, "30"), (4, 3, "60"), (5, 2, "60"), (5, 3, "60"), (5, 4, "60")]),
          [cell_val(pg, 2, 3), cell_val(pg, 3, 3), cell_val(pg, 4, 3), cell_val(pg, 5, 2), cell_val(pg, 5, 3), cell_val(pg, 5, 4)])

    # Datenbalken C2:C4
    sel_range(pg, 2, 3, 4, 3)
    open_cf(pg)
    pg.select_option("#cf-kind", "dataBar"); pg.wait_for_timeout(100)
    pg.click('#cf-dialog [data-action="calc:cf:add"]'); pg.wait_for_timeout(260)
    close_cf(pg)
    # Formel-Regel D2:D4: =B2>15
    sel_range(pg, 2, 4, 4, 4)
    open_cf(pg)
    pg.select_option("#cf-kind", "expression"); pg.wait_for_timeout(120)
    pg.fill("#cf-formula", "B2>15")
    pg.click('#cf-dialog [data-action="calc:cf:add"]'); pg.wait_for_timeout(260)
    close_cf(pg)
    bars0 = [bool(pg.locator(f'[data-action="calc:cell:{r}:3"] .cf-bar').count()) for r in (2, 3, 4)]
    check("P7 Ausgangslage: Datenbalken an C2:C4", bars0 == [True, True, True], bars0)
    conds0 = sheet_of(pg, "Tabelle1").get("conditionals") or []
    check("P7 Ausgangslage: Regeln Datenbalken C2:C4 und Formel D2:D4 (=B2>15) gespeichert",
          len(conds0) == 2 and conds0[0].get("range") == [2, 3, 4, 3] and conds0[0].get("op") == "dataBar" and conds0[1].get("range") == [2, 4, 4, 4] and conds0[1].get("op") == "expression" and (conds0[1].get("formulas") or [""])[0] == "B2>15",
          conds0)

    # Datenüberprüfung: Regel A2:A4 mit Bereichsquelle F2:F4
    sel_range(pg, 2, 1, 4, 1)
    open_dv(pg)
    pg.fill("#dv-list", "F2:F4")
    pg.click('#dv-dialog [data-action="calc:dv:add"]'); pg.wait_for_timeout(260)
    close_dv(pg)
    # Regel J2 ohne Fehlerhinweis (P6-Kleinigkeit)
    sel(pg, 2, 10)
    open_dv(pg)
    pg.fill("#dv-list", "X;Y")
    pg.set_checked("#dv-show-error", False)
    pg.click('#dv-dialog [data-action="calc:dv:add"]'); pg.wait_for_timeout(260)
    close_dv(pg)
    sel(pg, 2, 10); type_enter(pg, "Z")
    check("P7 P6-Kleinigkeit: J2 mit Fehlerhinweis aus nimmt „Z“ ohne Meldung an", cell_val(pg, 2, 10) == "Z", cell_val(pg, 2, 10))
    # Regel K2 mit Information (ungültig, aber angenommen und markierbar)
    sel(pg, 2, 11)
    open_dv(pg)
    pg.fill("#dv-list", "A;B")
    pg.fill("#dv-error-title", "Hinweis")
    pg.select_option("#dv-error-style", "information")
    pg.click('#dv-dialog [data-action="calc:dv:add"]'); pg.wait_for_timeout(260)
    close_dv(pg)
    sel(pg, 2, 11); type_enter(pg, "Q")
    t, txt, _, _ = modal_info(pg)
    check("P7 P6-Kleinigkeit: K2 Information zeigt Hinweis", "Hinweis" in txt, txt[:100])
    click_modal(pg, "modal:confirm")
    check("P7 P6-Kleinigkeit: K2 nimmt ungültiges „Q“ an", cell_val(pg, 2, 11) == "Q", cell_val(pg, 2, 11))

    # Regeln prüfen: K2 markiert, J2 (Fehlerhinweis aus) nicht
    sel(pg, 2, 1); open_dv(pg)
    pg.click('#dv-dialog [data-action="calc:dv:check"]'); pg.wait_for_timeout(420)
    chk_toast = toast(pg)
    pg.screenshot(path=os.path.join(SHOTS, "p7-pruefen-dialog.png"))
    close_dv(pg)
    marked = pg.eval_on_selector_all(".calc-cell.dv-invalid", "els => els.map(e => e.dataset.action.replace('calc:cell:', ''))")
    check("P7 P6-Kleinigkeit: Regeln prüfen meldet verletzte Zelle", "Zelle(n)" in chk_toast and "rot markiert" in chk_toast, chk_toast)
    check("P7 P6-Kleinigkeit: K2 (Information, Fehlerhinweis an) markiert, J2 (Fehlerhinweis aus) NICHT markiert",
          "2:11" in marked and "2:10" not in marked, marked)
    sel(pg, 2, 11)
    pg.screenshot(path=os.path.join(SHOTS, "p7-pruefen.png"))

    # Pivot aus A1:F5 anlegen (Quelle Tabelle1!A1:F5)
    sel_range(pg, 1, 1, 5, 6)
    pg.click('[data-action="calc:tab:data"]'); pg.wait_for_timeout(100)
    pg.click('[data-action="calc:pivot"]'); pg.wait_for_selector("#pv-dialog"); pg.wait_for_timeout(220)
    pg.click('#pv-dialog [data-action="calc:pivot:ok"]'); pg.wait_for_timeout(500)
    m = meta(pg)
    piv0 = sheet_of(pg, "Pivot").get("pivot") or {}
    check("P7 Pivot angelegt: Blätter Tabelle1/Pivot, Quelle Tabelle1!A1:F5",
          m["sheets"] == ["Tabelle1", "Pivot"] and piv0.get("source_sheet") == "Tabelle1" and [piv0.get(k) for k in ("r0", "c0", "r1", "c1")] == [1, 1, 5, 6], [m, piv0])
    pg.evaluate("() => { [...document.querySelectorAll('.sheet-tab')].find(e => e.textContent.trim() === 'Tabelle1')?.click(); }")
    pg.wait_for_timeout(320)

    # ==================================================================
    # B) Zeile über Start-Knopf einfügen (A5 -> A6, Bereiche, Objekte)
    # ==================================================================
    sel(pg, 2, 1)
    pg.click('[data-action="calc:tab:start"]'); pg.wait_for_timeout(130)
    start_btns = pg.eval_on_selector_all('.ribbon-panel button[data-action^="calc:insert"], .ribbon-panel button[data-action^="calc:delete"]',
                                         "els => els.map(e => (e.dataset.action || '') + '|' + e.textContent.trim())")
    check("P7 Start-Register: vier Knöpfe Zeilen/Spalten einfügen/löschen vorhanden",
          all(any(a in s for s in start_btns) for a in ["calc:insert:row|Zeilen einfügen", "calc:delete:row|Zeilen löschen", "calc:insert:col|Spalten einfügen", "calc:delete:col|Spalten löschen"]), start_btns)
    pg.click('[data-action="calc:insert:row"]'); pg.wait_for_timeout(380)
    check("P7 Einfügen über Knopf: Toast „1 Zeile eingefügt.“", "1 Zeile eingefügt" in toast(pg), toast(pg))
    check("P7 Einfügen: neue Zeile 2 leer, alte Daten ab Zeile 3", cell_val(pg, 2, 1) == "" and cell_val(pg, 3, 1) == "Apfel" and cell_val(pg, 3, 2) == "10" and cell_val(pg, 6, 1) == "Gesamt",
          [cell_val(pg, 2, 1), cell_val(pg, 3, 1), cell_val(pg, 3, 2), cell_val(pg, 6, 1)])
    check("P7 Einfügen: Formeln wandern mit (C3=20, C4=30, C5=60, B6=60, C6=60, D6=60)",
          [cell_val(pg, 3, 3), cell_val(pg, 4, 3), cell_val(pg, 5, 3), cell_val(pg, 6, 2), cell_val(pg, 6, 3), cell_val(pg, 6, 4)] == ["20", "30", "60", "60", "60", "60"],
          [cell_val(pg, 3, 3), cell_val(pg, 4, 3), cell_val(pg, 5, 3), cell_val(pg, 6, 2), cell_val(pg, 6, 3), cell_val(pg, 6, 4)])
    f_c3 = formula(pg, 3, 3); f_c4 = formula(pg, 4, 3); f_b6 = formula(pg, 6, 2); f_c6 = formula(pg, 6, 3); f_d6 = formula(pg, 6, 4); f_d3 = formula(pg, 3, 4)
    check("P7 Einfügen: Formeltexte angepasst (C3=B3*2, C4=SUMME(B3:B4), B6=SUMME(B3:B5), C6=B3+B4+B5, D6=B6*1, D3=B3*3)",
          f_c3 == "=B3*2" and f_c4 == "=SUMME(B3:B4)" and f_b6 == "=SUMME(B3:B5)" and f_c6 == "=B3+B4+B5" and f_d6 == "=B6*1" and f_d3 == "=B3*3",
          [f_c3, f_c4, f_b6, f_c6, f_d6, f_d3])

    bars1 = {r: bool(pg.locator(f'[data-action="calc:cell:{r}:3"] .cf-bar').count()) for r in (2, 3, 4, 5)}
    check("P7 Einfügen: Datenbalken wandern an C3:C5, C2 leer", bars1 == {2: False, 3: True, 4: True, 5: True}, bars1)
    conds1 = sheet_of(pg, "Tabelle1").get("conditionals") or []
    check("P7 Einfügen: bedingte Formatierung Bereich/Formel mitgeführt (Datenbalken C3:C5, Formel D3:D5 =B3>15)",
          conds1[0].get("range") == [3, 3, 5, 3] and conds1[1].get("range") == [3, 4, 5, 4] and (conds1[1].get("formulas") or [""])[0] == "B3>15", conds1)
    vals1 = sheet_of(pg, "Tabelle1").get("validations") or []
    arule = next((v for v in vals1 if v.get("range") == [3, 1, 5, 1]), {})
    check("P7 Einfügen: Datenüberprüfung A3:A5 mit Bereichsquelle F3:F5", arule.get("formula1") == "F3:F5", vals1)
    piv1 = sheet_of(pg, "Pivot").get("pivot") or {}
    check("P7 Einfügen: Pivot-Quelle auf A1:F6 erweitert", [piv1.get(k) for k in ("r0", "c0", "r1", "c1")] == [1, 1, 6, 6], piv1)

    # Dialog und Auswahlliste nach dem Verschieben
    sel(pg, 3, 1); open_dv(pg)
    dv_range1 = pg.input_value("#dv-range"); dv_list1 = pg.input_value("#dv-list")
    close_dv(pg)
    check("P7 Einfügen: Datenüberprüfungs-Dialog zeigt A3:A5 und Quelle F3:F5", dv_range1 == "A3:A5" and dv_list1 == "F3:F5", [dv_range1, dv_list1])
    sel(pg, 3, 1); pg.click(".calc-dv-btn"); pg.wait_for_timeout(220)
    items1 = pg.locator(".calc-dv-panel .calc-dv-item").all_inner_texts()
    check("P7 Einfügen: Auswahlliste an A3 zeigt verschobene Quelle (Apfel/Birne/Kirsche)", items1 == ["Apfel", "Birne", "Kirsche"], items1)
    pg.keyboard.press("Escape"); pg.wait_for_timeout(180)
    # Stopp-Regel greift weiterhin
    sel(pg, 3, 1); type_enter(pg, "Quitte")
    t, txt, _, _ = modal_info(pg)
    check("P7 Einfügen: Regel A3:A5 lehnt „Quitte“ weiterhin ab", "Ungültige Eingabe" in txt and "nicht erlaubt" in txt, txt[:100])
    click_modal(pg, "modal:confirm")

    # Screenshot: eingefügte Zeile mit angepasster Formel in C3
    sel(pg, 3, 3); pg.wait_for_timeout(160)
    pg.screenshot(path=os.path.join(SHOTS, "p7-zeile-eingefuegt.png"))

    # ==================================================================
    # C) Speichern + XML/openpyxl (verschobenes Blatt)
    # ==================================================================
    xlsx_path = os.path.join(OUT, "p7-calc.xlsx")
    sel(pg, 3, 3)
    suggested = save_dl(pg, xlsx_path)
    z = zipfile.ZipFile(xlsx_path)
    names = z.namelist()
    xml = z.read("xl/worksheets/sheet1.xml").decode("utf-8")
    root = ET.fromstring(xml)
    formulas = {c.attrib.get("r"): (c.find(f"{X}f").text if c.find(f"{X}f") is not None else "") for c in root.findall(f".//{X}c") if c.find(f"{X}f") is not None}
    REPORT["xlsx"] = {"datei": xlsx_path, "bytes": os.path.getsize(xlsx_path), "vorgabe": suggested, "parts": names, "formulas": formulas, "dataValidations_xml": ET.tostring(root.find(f".//{X}dataValidations"), encoding="unicode")[:4000]}
    check("P7 xlsx: nur Zellen verschoben (Formeln C3=B3*2, C4=SUMME(B3:B4), B6=SUMME(B3:B5), D3=B3*3)",
          formulas.get("C3") == "B3*2" and formulas.get("C4") == "SUMME(B3:B4)" and formulas.get("B6") == "SUMME(B3:B5)" and formulas.get("D3") == "B3*3", formulas)
    dvs = root.findall(f".//{X}dataValidations/{X}dataValidation")
    sqrefs = [e.attrib.get("sqref") for e in dvs]
    check("P7 XML: dataValidation-Bereiche verschoben (A3:A5, J3, K3)", "A3:A5" in sqrefs and any(str(x).startswith("J3") for x in sqrefs) and any(str(x).startswith("K3") for x in sqrefs), sqrefs)
    f1s = [e.text or "" for e in root.findall(f".//{X}formula1")]
    check("P7 XML: Listenquelle F3:F5 nach Verschieben", "F3:F5" in f1s, f1s)
    wb = load_workbook(xlsx_path)
    ws = wb["Tabelle1"]
    check("P7 openpyxl: Formeln im verschobenen Blatt", str(ws["C3"].value) == "=B3*2" and str(ws["C4"].value) == "=SUMME(B3:B4)" and str(ws["B6"].value) == "=SUMME(B3:B5)", [ws["C3"].value, ws["C4"].value, ws["B6"].value])
    dv_map = {str(d.sqref): {"type": d.type, "formula1": d.formula1, "showErrorMessage": d.showErrorMessage, "errorStyle": d.errorStyle} for d in ws.data_validations.dataValidation}
    REPORT["openpyxl"] = dv_map
    check("P7 openpyxl: dataValidation A3:A5 mit Quelle F3:F5 und J3 ohne Fehlerhinweis",
          dv_map.get("A3:A5", {}).get("formula1") == "F3:F5" and dv_map.get("J3", {}).get("showErrorMessage") is False, dv_map)

    # ==================================================================
    # D) Spalte über Kopfleisten-Kontextmenü löschen -> #BEZUG!
    # ==================================================================
    pg.click('[data-action="calc:col:2"]', button="right"); pg.wait_for_timeout(280)
    menu_items = pg.locator("#ctx-menu .ctx-item").all_inner_texts()
    check("P7 Kontextmenü Kopfleiste: Spalten einfügen/löschen vorhanden", any("Spalten einfügen" in x for x in menu_items) and any("Spalten löschen" in x for x in menu_items), menu_items)
    pg.screenshot(path=os.path.join(SHOTS, "p7-kontextmenue.png"))
    pg.click('#ctx-menu [data-action="calc:delete:col"]'); pg.wait_for_timeout(420)
    check("P7 Löschen über Kontextmenü: Toast Spalte gelöscht", "Spalte gelöscht" in toast(pg), toast(pg))
    vals_del = [(3, 2), (3, 3), (4, 2), (4, 3), (6, 2)]
    got_del = [cell_val(pg, r, c) for r, c in vals_del]
    check("P7 Spalte B gelöscht: Formeln zeigen #BEZUG!", all(v == "#BEZUG!" for v in got_del), got_del)
    check("P7 Spalte B gelöscht: übrige Zellen bleiben (A3=Apfel, A4=Birne, D3/E3 leer, E3? F->E)", cell_val(pg, 3, 1) == "Apfel" and cell_val(pg, 4, 1) == "Birne" and cell_val(pg, 3, 5) == "Apfel", [cell_val(pg, 3, 1), cell_val(pg, 4, 1), cell_val(pg, 3, 5)])
    f_b3 = formula(pg, 3, 2)
    check("P7 Spalte B gelöscht: Formeltext B3 = #BEZUG!*2", f_b3 == "=#BEZUG!*2", f_b3)
    conds2 = sheet_of(pg, "Tabelle1").get("conditionals") or []
    vals2 = sheet_of(pg, "Tabelle1").get("validations") or []
    arule2 = next((v for v in vals2 if v.get("range") == [3, 1, 5, 1]), {})
    piv2 = sheet_of(pg, "Pivot").get("pivot") or {}
    check("P7 Spalte gelöscht: Datenbalken-Regel auf B3:B5, Formelregel auf C3:C5 mit #BEZUG!>15",
          conds2[0].get("range") == [3, 2, 5, 2] and conds2[1].get("range") == [3, 3, 5, 3] and (conds2[1].get("formulas") or [""])[0] == "#BEZUG!>15", conds2)
    check("P7 Spalte gelöscht: Datenüberprüfung A3:A5 Quelle E3:E5, Pivot-Quelle A1:E6",
          arule2.get("formula1") == "E3:E5" and [piv2.get(k) for k in ("r0", "c0", "r1", "c1")] == [1, 1, 6, 5], [[val for val in vals2 if val.get("range") == [3, 1, 5, 1]], piv2])
    sel(pg, 3, 2); pg.wait_for_timeout(140)
    pg.screenshot(path=os.path.join(SHOTS, "p7-spalte-geloescht-bezug.png"))

    # ==================================================================
    # E) Undo/Redo in einem Schritt
    # ==================================================================
    pg.keyboard.press("Control+z"); pg.wait_for_timeout(420)
    sel(pg, 3, 3); pg.wait_for_timeout(120)
    undo_f = pg.input_value("#calc-formula")
    check("P7 Undo: Spalte ist zurück, C3=20, B6=60, D3=30, Formel C3 =B3*2",
          cell_val(pg, 3, 3) == "20" and cell_val(pg, 6, 2) == "60" and cell_val(pg, 3, 4) == "30" and undo_f == "=B3*2",
          [cell_val(pg, 3, 3), cell_val(pg, 6, 2), cell_val(pg, 3, 4), undo_f])
    conds3 = sheet_of(pg, "Tabelle1").get("conditionals") or []
    vals3 = sheet_of(pg, "Tabelle1").get("validations") or []
    arule3 = next((v for v in vals3 if v.get("range") == [3, 1, 5, 1]), {})
    piv3 = sheet_of(pg, "Pivot").get("pivot") or {}
    bars3 = [bool(pg.locator(f'[data-action="calc:cell:{r}:3"] .cf-bar').count()) for r in (3, 4, 5)]
    check("P7 Undo: Datenbalken C3:C5, bedingte Formatierung/Formel, Datenüberprüfung, Pivot wiederhergestellt",
          conds3[0].get("range") == [3, 3, 5, 3] and conds3[1].get("range") == [3, 4, 5, 4] and (conds3[1].get("formulas") or [""])[0] == "B3>15" and arule3.get("formula1") == "F3:F5" and [piv3.get(k) for k in ("r0", "c0", "r1", "c1")] == [1, 1, 6, 6] and bars3 == [True, True, True],
          [conds3, arule3, piv3, bars3])
    sel(pg, 3, 3); pg.wait_for_timeout(160)
    pg.screenshot(path=os.path.join(SHOTS, "p7-undo.png"))
    pg.keyboard.press("Control+y"); pg.wait_for_timeout(420)
    check("P7 Redo: Spalte wieder gelöscht, B3=#BEZUG!", cell_val(pg, 3, 2) == "#BEZUG!" and cell_val(pg, 3, 3) == "#BEZUG!", [cell_val(pg, 3, 2), cell_val(pg, 3, 3)])
    pg.keyboard.press("Control+z"); pg.wait_for_timeout(420)
    check("P7 Undo nach Redo: Spalte wieder da, C3=20", cell_val(pg, 3, 3) == "20" and cell_val(pg, 3, 2) == "10", [cell_val(pg, 3, 3), cell_val(pg, 3, 2)])

    # ==================================================================
    # F) Kopieren, Ausschneiden, Füllen, Autofilter, Text in Spalten
    # ==================================================================
    # Kopieren/Einfügen
    sel(pg, 3, 1)
    pg.keyboard.press("Control+c"); pg.wait_for_timeout(250)
    sel(pg, 8, 1)
    pg.keyboard.press("Control+v"); pg.wait_for_timeout(300)
    copy_ok = cell_val(pg, 8, 1) == "Apfel"
    check("P7 nach Struktur: Kopieren/Einfügen funktioniert (A3 -> A8)", copy_ok, [cell_val(pg, 8, 1), toast(pg)])
    # Ausschneiden/Einfügen
    if copy_ok:
        sel(pg, 8, 1)
        pg.keyboard.press("Control+x"); pg.wait_for_timeout(260)
        sel(pg, 9, 1)
        pg.keyboard.press("Control+v"); pg.wait_for_timeout(300)
        check("P7 nach Struktur: Ausschneiden/Einfügen verschiebt A8 -> A9", cell_val(pg, 8, 1) == "" and cell_val(pg, 9, 1) == "Apfel", [cell_val(pg, 8, 1), cell_val(pg, 9, 1)])
    # Füllen A11 -> A13
    put(pg, 11, 1, "5")
    sel(pg, 11, 1)
    fh = pg.locator(".calc-fillhandle").bounding_box()
    tb = pg.locator('[data-action="calc:cell:13:1"]').first.bounding_box()
    if fh and tb:
        pg.mouse.move(fh["x"] + fh["width"] / 2, fh["y"] + fh["height"] / 2); pg.mouse.down()
        pg.mouse.move(tb["x"] + tb["width"] / 2, tb["y"] + tb["height"] / 2, steps=10); pg.mouse.up()
        pg.wait_for_timeout(320)
    check("P7 nach Struktur: Füllen A11 -> A12/A13", cell_val(pg, 12, 1) == "5" and cell_val(pg, 13, 1) == "5", [cell_val(pg, 12, 1), cell_val(pg, 13, 1), bool(fh), bool(tb)])

    # Autofilter: einschalten, Spalte A auf Apfel filtern, Zeile 4/5 ausgeblendet, dann löschen
    pg.click('[data-action="calc:tab:data"]'); pg.wait_for_timeout(120)
    pg.click('[data-action="calc:autofilter"]'); pg.wait_for_timeout(380)
    flt_btns = pg.locator(".calc-flt-btn").count()
    pg.click('[data-action="calc:filter:open:1"]'); pg.wait_for_timeout(280)
    panel_vals = pg.locator("#calc-filter-panel .flt-val").evaluate_all("els => els.map(e => e.value)")
    check("P7 nach Struktur: Autofilter aktiv, Kopfknöpfe und Werte der Spalte A vorhanden", flt_btns >= 1 and "Apfel" in panel_vals and "Birne" in panel_vals, [flt_btns, panel_vals])
    pg.click('#calc-filter-panel [data-action="calc:filter:none"]'); pg.wait_for_timeout(160)
    pg.locator('#calc-filter-panel .flt-val[value="Apfel"]').check(); pg.wait_for_timeout(120)
    pg.click('#calc-filter-panel [data-action="calc:filter:ok"]'); pg.wait_for_timeout(380)
    hidden = pg.evaluate("() => { const r = (n) => !!document.querySelector('[data-action=\\\"calc:cell:' + n + ':1\\\"]'); return {r2: r(2), r3: r(3), r4: r(4), r5: r(5), r6: r(6)}; }")
    check("P7 Autofilter: nur Apfel-Zeile bleibt sichtbar (Zeile 3), Birne/Kirsche/Gesamt ausgeblendet", hidden.get("r3") and not hidden.get("r4") and not hidden.get("r5") and not hidden.get("r6"), hidden)
    pg.click('[data-action="calc:tab:start"]'); pg.wait_for_timeout(100)
    sel(pg, 4, 1) if pg.locator('[data-action="calc:cell:4:1"]').count() else None
    # Filter mit Strukturänderung: Zeile oberhalb der Trefferzeile einfügen (A1 markieren)
    sel(pg, 1, 1)
    pg.click('[data-action="calc:insert:row"]'); pg.wait_for_timeout(420)
    active_after_flt = pg.locator("#calc-filter-btn.active").count() > 0
    pg.click('[data-action="calc:tab:data"]'); pg.wait_for_timeout(100)
    pg.click('[data-action="calc:filter:open:1"]'); pg.wait_for_timeout(260)
    pg.click('#calc-filter-panel [data-action="calc:filter:none"]'); pg.wait_for_timeout(120)
    pg.locator('#calc-filter-panel .flt-val[value="Apfel"]').check(); pg.wait_for_timeout(100)
    pg.click('#calc-filter-panel [data-action="calc:filter:ok"]'); pg.wait_for_timeout(360)
    hidden2 = pg.evaluate("() => { const r = (n) => !!document.querySelector('[data-action=\\\"calc:cell:' + n + ':1\\\"]'); return {r3: r(3), r4: r(4), r5: r(5)}; }")
    check("P7 Autofilter bleibt nach Einfügen aktiv und filtert die verschobene Apfel-Zeile (Zeile 4)", active_after_flt and hidden2.get("r4") and not hidden2.get("r5"), [active_after_flt, hidden2])
    pg.click('[data-action="calc:tab:data"]'); pg.wait_for_timeout(100)
    pg.click('[data-action="calc:filter:clear"]'); pg.wait_for_timeout(320)
    pg.keyboard.press("Control+z"); pg.wait_for_timeout(360)  # Einfügen zurücknehmen
    # Undo stellt auch den Filterstand vor dem Einfügen wieder her; für die weiteren Schritte Filter entfernen.
    pg.click('[data-action="calc:tab:data"]'); pg.wait_for_timeout(100)
    pg.click('[data-action="calc:filter:clear"]'); pg.wait_for_timeout(320)
    check("P7 Autofilter entfernt und Einfügen zurückgenommen: Zeile 3 Apfel und Zeile 4 Birne wieder sichtbar", cell_val(pg, 3, 1) == "Apfel" and cell_val(pg, 2, 1) == "" and cell_val(pg, 4, 1) == "Birne", [cell_val(pg, 3, 1), cell_val(pg, 2, 1), cell_val(pg, 4, 1)])

    # Text in Spalten: H20 "eins,zwei" -> H20/I20
    put(pg, 20, 8, "eins,zwei"); sel(pg, 20, 8)
    pg.click('[data-action="calc:tab:data"]'); pg.wait_for_timeout(100)
    pg.click('[data-action="calc:textcols"]'); pg.wait_for_selector("#tc-dialog"); pg.wait_for_timeout(220)
    pg.select_option("#tc-delim", "comma"); pg.wait_for_timeout(200)
    pg.click('#tc-dialog [data-action="calc:tc:ok"]'); pg.wait_for_timeout(360)
    check("P7 nach Struktur: Text in Spalten teilt H20 an Komma in H20/I20", cell_val(pg, 20, 8) == "eins" and cell_val(pg, 20, 9) == "zwei", [cell_val(pg, 20, 8), cell_val(pg, 20, 9), toast(pg)])

    # Weitere Wege: Kontextmenü Zeile, Knöpfe Zeilen löschen / Spalten einfügen/löschen, Mehrfachauswahl
    pg.click('[data-action="calc:row:3"]', button="right"); pg.wait_for_timeout(260)
    row_menu = pg.locator("#ctx-menu .ctx-item").all_inner_texts()
    check("P7 Kontextmenü Kopfleiste: Zeilen einfügen/löschen vorhanden", any("Zeilen einfügen" in x for x in row_menu) and any("Zeilen löschen" in x for x in row_menu), row_menu)
    pg.click('#ctx-menu [data-action="calc:insert:row"]'); pg.wait_for_timeout(360)
    check("P7 Kontextmenü Zeile einfügen: neue Zeile 3 leer, Apfel nach Zeile 4, C4=20 (=B4*2)",
          cell_val(pg, 3, 1) == "" and cell_val(pg, 4, 1) == "Apfel" and cell_val(pg, 4, 3) == "20" and formula(pg, 4, 3) == "=B4*2",
          [cell_val(pg, 3, 1), cell_val(pg, 4, 1), cell_val(pg, 4, 3), formula(pg, 4, 3)])
    pg.keyboard.press("Control+z"); pg.wait_for_timeout(380)
    check("P7 Undo nach Kontextmenü-Zeile: Apfel wieder in Zeile 3", cell_val(pg, 3, 1) == "Apfel" and cell_val(pg, 2, 1) == "", [cell_val(pg, 3, 1), cell_val(pg, 2, 1)])

    pg.click('[data-action="calc:row:3"]', button="right"); pg.wait_for_timeout(240)
    pg.click('#ctx-menu [data-action="calc:delete:row"]'); pg.wait_for_timeout(360)
    check("P7 Kontextmenü Zeile löschen: Apfel-Zeile weg, Birne rutscht in Zeile 3", "Zeile gelöscht" in toast(pg) and cell_val(pg, 3, 1) == "Birne", [toast(pg), cell_val(pg, 3, 1)])
    pg.keyboard.press("Control+z"); pg.wait_for_timeout(380)
    check("P7 Undo nach Zeile löschen: Apfel wieder in Zeile 3", cell_val(pg, 3, 1) == "Apfel" and cell_val(pg, 4, 1) == "Birne", [cell_val(pg, 3, 1), cell_val(pg, 4, 1)])

    sel(pg, 3, 1)
    pg.click('[data-action="calc:tab:start"]'); pg.wait_for_timeout(100)
    pg.click('[data-action="calc:delete:row"]'); pg.wait_for_timeout(360)
    check("P7 Knopf Zeilen löschen: Apfel-Zeile entfernt, Birne in Zeile 3", "Zeile gelöscht" in toast(pg) and cell_val(pg, 3, 1) == "Birne", [toast(pg), cell_val(pg, 3, 1)])
    pg.keyboard.press("Control+z"); pg.wait_for_timeout(380)
    check("P7 Undo nach Knopf Zeilen löschen: Apfel wieder da", cell_val(pg, 3, 1) == "Apfel", cell_val(pg, 3, 1))

    sel_range(pg, 2, 1, 4, 1)
    pg.click('[data-action="calc:tab:start"]'); pg.wait_for_timeout(100)
    pg.click('[data-action="calc:insert:row"]'); pg.wait_for_timeout(380)
    check("P7 Mehrfachauswahl Zeilen: 3 markierte Zeilen -> 3 Zeilen eingefügt, Apfel in Zeile 6, C6=20",
          "3 Zeilen eingefügt" in toast(pg) and cell_val(pg, 6, 1) == "Apfel" and cell_val(pg, 6, 3) == "20" and formula(pg, 6, 3) == "=B6*2",
          [toast(pg), cell_val(pg, 6, 1), cell_val(pg, 6, 3), formula(pg, 6, 3)])
    pg.keyboard.press("Control+z"); pg.wait_for_timeout(380)
    check("P7 Undo nach 3 Zeilen: Apfel wieder in Zeile 3", cell_val(pg, 3, 1) == "Apfel" and cell_val(pg, 5, 1) == "Kirsche", [cell_val(pg, 3, 1), cell_val(pg, 5, 1)])

    sel_range(pg, 1, 2, 1, 3)
    pg.click('[data-action="calc:tab:start"]'); pg.wait_for_timeout(100)
    pg.click('[data-action="calc:insert:col"]'); pg.wait_for_timeout(380)
    check("P7 Mehrfachauswahl Spalten: 2 markierte Spalten -> 2 Spalten eingefügt, alter Wert 10 in D3, Formel D3? =D3*2 in E3=20",
          "2 Spalten eingefügt" in toast(pg) and cell_val(pg, 3, 4) == "10" and cell_val(pg, 3, 5) == "20" and formula(pg, 3, 5) == "=D3*2",
          [toast(pg), cell_val(pg, 3, 4), cell_val(pg, 3, 5), formula(pg, 3, 5)])
    pg.keyboard.press("Control+z"); pg.wait_for_timeout(380)
    sel(pg, 3, 2)
    pg.click('[data-action="calc:tab:start"]'); pg.wait_for_timeout(100)
    pg.click('[data-action="calc:delete:col"]'); pg.wait_for_timeout(380)
    check("P7 Knopf Spalten löschen: Spalte B weg, B3=#BEZUG!", "Spalte gelöscht" in toast(pg) and cell_val(pg, 3, 2) == "#BEZUG!" and cell_val(pg, 3, 1) == "Apfel", [toast(pg), cell_val(pg, 3, 2), cell_val(pg, 3, 1)])
    pg.keyboard.press("Control+z"); pg.wait_for_timeout(380)
    check("P7 Undo nach Knopf Spalten löschen: Spalte B zurück, C3=20", cell_val(pg, 3, 2) == "10" and cell_val(pg, 3, 3) == "20", [cell_val(pg, 3, 2), cell_val(pg, 3, 3)])

    # ==================================================================
    # G) Anzeige 480/800/1280 px ohne Überlauf/Überlappung
    # ==================================================================
    display = {}
    pg.click('[data-action="calc:tab:start"]'); pg.wait_for_timeout(140)
    for w, h in [(480, 820), (800, 820), (1280, 900)]:
        pg.set_viewport_size({"width": w, "height": h}); pg.wait_for_timeout(380)
        rects = pg.eval_on_selector_all(
            ".ribbon-panel button, .ribbon-panel select",
            "els => els.filter(e => e.offsetParent !== null).map(e => {const r=e.getBoundingClientRect(); return {a:e.dataset.action||e.id, l:r.left, r:r.right, t:r.top, b:r.bottom};}).filter(x => x.r > 0 && x.l < innerWidth)")
        bad = []
        for i in range(len(rects)):
            for j in range(i + 1, len(rects)):
                a, q = rects[i], rects[j]
                if min(a["r"], q["r"]) - max(a["l"], q["l"]) > 1.5 and min(a["b"], q["b"]) - max(a["t"], q["t"]) > 1.5:
                    bad.append((a["a"], q["a"]))
        overflow = pg.evaluate("() => document.documentElement.scrollWidth > innerWidth + 1")
        scrollbox = pg.locator("#calc-scroll").bounding_box() if pg.locator("#calc-scroll").count() else None
        fits = bool(scrollbox) and scrollbox["x"] >= -1 and scrollbox["x"] + scrollbox["width"] <= w + 1
        p7_actions = ['calc:insert:row','calc:delete:row','calc:insert:col','calc:delete:col']
        btns_visible = pg.evaluate("(acts) => acts.map(a => { const e = document.querySelector('.ribbon-panel [data-action=\"'+a+'\"]'); if(!e) return false; const r=e.getBoundingClientRect(); return r.width>0 && r.height>0 && r.left>=-1 && r.right<=innerWidth+1; })", p7_actions)
        in_more = []
        if not all(btns_visible):
            pg.click('[data-action="ribbon:more"]'); pg.wait_for_timeout(240)
            in_more = pg.evaluate("(acts) => acts.map(a => { const e = document.querySelector('#ribbon-more [data-action=\"'+a+'\"]'); if(!e) return false; const r=e.getBoundingClientRect(); return r.width>0 && r.height>0 && r.left>=-1 && r.right<=innerWidth+1; })", p7_actions)
            pg.keyboard.press("Escape"); pg.wait_for_timeout(180)
        display[str(w)] = {"buttons": len(rects), "overlap": bad, "overflow": overflow, "calc_fits": fits, "p7_buttons_direct": btns_visible, "p7_buttons_in_mehr": in_more}
        if w == 480:
            pg.screenshot(path=os.path.join(SHOTS, "p7-start-480.png"))
        check(f"P7 Anzeige {w}px: kein Überlauf, keine Überlappung, Blatt passt, vier Struktur-Knöpfe erreichbar (direkt oder unter Mehr)",
              not bad and not overflow and fits and (all(btns_visible) or (len(in_more) == 4 and all(in_more))), display[str(w)])
    REPORT["anzeige"] = display
    pg.set_viewport_size({"width": 1280, "height": 900}); pg.wait_for_timeout(320)

    check("P7 keine JS-/Konsolenfehler (Hauptlauf)", len(errs) == 0, errs[:4])
    REPORT["errors_main"] = list(errs)
    b.close()

    # ==================================================================
    # H) Rundlauf: gespeicherte Datei in frischem Profil öffnen
    # ==================================================================
    b2, ctx2, pg2, errs2 = launch(pw, 1280, 900); pg2.set_default_timeout(9000)
    home(pg2, base=BASE)
    pg2.wait_for_selector("#file-input", state="attached")
    pg2.set_input_files("#file-input", os.path.abspath(xlsx_path))
    pg2.wait_for_selector("#app.view-calc", timeout=12000); pg2.wait_for_timeout(1000)
    check("P7 Rundlauf: Datei geöffnet, Blätter Tabelle1/Pivot", meta(pg2)["sheets"] == ["Tabelle1", "Pivot"], meta(pg2))
    pg2.evaluate("() => { [...document.querySelectorAll('.sheet-tab')].find(e => e.textContent.trim() === 'Tabelle1')?.click(); }")
    pg2.wait_for_timeout(320)
    check("P7 Rundlauf: Werte/Formeln nach dem Öffnen (C3=20, C4=30, B6=60, C6=60, D6=60)",
          [cell_val(pg2, 3, 3), cell_val(pg2, 4, 3), cell_val(pg2, 6, 2), cell_val(pg2, 6, 3), cell_val(pg2, 6, 4)] == ["20", "30", "60", "60", "60"],
          [cell_val(pg2, 3, 3), cell_val(pg2, 4, 3), cell_val(pg2, 6, 2), cell_val(pg2, 6, 3), cell_val(pg2, 6, 4)])
    check("P7 Rundlauf: Formeltexte C3=B3*2, B6=SUMME(B3:B5), D3=B3*3", formula(pg2, 3, 3) == "=B3*2" and formula(pg2, 6, 2) == "=SUMME(B3:B5)" and formula(pg2, 3, 4) == "=B3*3", [formula(pg2, 3, 3), formula(pg2, 6, 2), formula(pg2, 3, 4)])
    sel(pg2, 3, 1); open_dv(pg2)
    r_range, r_list = pg2.input_value("#dv-range"), pg2.input_value("#dv-list")
    close_dv(pg2)
    check("P7 Rundlauf: dataValidation A3:A5 mit Quelle F3:F5 wieder da", r_range == "A3:A5" and r_list == "F3:F5", [r_range, r_list])
    sel(pg2, 3, 1); pg2.click(".calc-dv-btn"); pg2.wait_for_timeout(220)
    r_items = pg2.locator(".calc-dv-panel .calc-dv-item").all_inner_texts()
    check("P7 Rundlauf: Auswahlliste der verschobenen Quelle funktioniert", r_items == ["Apfel", "Birne", "Kirsche"], r_items)
    pg2.keyboard.press("Escape"); pg2.wait_for_timeout(160)
    check("P7 Rundlauf: keine JS-/Konsolenfehler", len(errs2) == 0, errs2[:4])
    REPORT["rundlauf"] = {"datei": xlsx_path, "errors": list(errs2)}
    pg2.screenshot(path=os.path.join(SHOTS, "p7-rundlauf.png"))
    b2.close()

    REPORT["results"] = [{"name": n, "ok": ok, "detail": str(d)[:400]} for n, ok, d in RESULTS]
    json.dump(REPORT, open(os.path.join(HERE, "p7-calc.json"), "w"), ensure_ascii=False, indent=1)
    summary("P7")
