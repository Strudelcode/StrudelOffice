import sys, os, shutil, zipfile
sys.path.insert(0, ".tmp")
from k_common import *
import openpyxl
from pypdf import PdfReader

PROBE = ".tmp/k-probe"
os.makedirs(PROBE, exist_ok=True)
SRC = os.path.abspath("testdata/j-calc.xlsx")

def cell(pg, r, c):
    return pg.locator(f'[data-action="calc:cell:{r}:{c}"]').first

def ctext(pg, r, c):
    try:
        return cell(pg, r, c).inner_text().strip()
    except Exception:
        return "<missing>"

def put(pg, r, c, text, key="Enter"):
    cell(pg, r, c).click()
    pg.wait_for_timeout(60)
    pg.keyboard.type(text, delay=8)
    pg.keyboard.press(key)
    pg.wait_for_timeout(70)

def namebox(pg):
    return pg.input_value("#calc-namebox")

def tabs(pg):
    return pg.eval_on_selector_all(".sheet-tab", "els => els.map(e => e.textContent)")

def act(pg, a):
    pg.click(f'[data-action="{a}"]')
    pg.wait_for_timeout(150)

with sync_playwright() as p:
    b, ctx, pg, errs = launch(p)
    home(pg); open_view(pg, "calc")
    pg.set_input_files("#file-input", SRC)
    pg.wait_for_timeout(1000)
    check("C-Import: Toast", "importiert" in toast(pg) or "übernommen" in toast(pg) or "geladen" in toast(pg) or "Tabelle1" in toast(pg), toast(pg))
    check("C-Import: Blatt Tabelle1", tabs(pg) == ["Tabelle1"], tabs(pg))
    check("C-Import: Zellwerte", ctext(pg, 1, 1) == "Monat" and ctext(pg, 4, 2) == "210", [ctext(pg, 1, 1), ctext(pg, 4, 2)])
    check("C-Import: Diagramm sichtbar", pg.locator("#calc-chart").count() > 0 or pg.locator(".calc-stored-chart").count() > 0, pg.eval_on_selector_all("[id^=calc-chart], [class*=chart]", "els => els.map(e => e.id + '.' + e.className)"))
    st_b4 = cell(pg, 4, 2).get_attribute("style") or ""
    st_b2 = cell(pg, 2, 2).get_attribute("style") or ""
    check("C-Import: bedingte Formatierung (B4 gelb, B2 nicht)", "#ffff00" in st_b4 and "#ffff00" not in st_b2, [st_b4, st_b2])
    check("C-Import: 3 Formen", pg.locator(".calc-shape").count() == 3, pg.locator(".calc-shape").count())
    pg.screenshot(path=os.path.join(PROBE, "shot-calc-import.png"))

    # Neues Blatt + Umbenennen
    pg.click(".sheet-add"); pg.wait_for_timeout(300)
    pg.fill("#modal-input", "Mein Blatt"); pg.click('[data-action="modal:confirm"]'); pg.wait_for_timeout(400)
    check("C-Neues Blatt umbenannt", tabs(pg) == ["Tabelle1", "Mein Blatt"], tabs(pg))

    # Daten eingeben
    rows = [
        (1, 1, "Artikel"), (1, 2, "Menge"), (1, 3, "Preis"), (1, 4, "Summe"),
        (2, 1, "Stift"), (2, 2, "12"), (2, 3, "1,5"),
        (3, 1, "Block"), (3, 2, "4"), (3, 3, "3,25"),
        (4, 1, "Mappe"), (4, 2, "7"), (4, 3, "4,5"),
        (5, 1, "Gesamt"),
    ]
    for r, c, text in rows:
        put(pg, r, c, text)
    put(pg, 2, 4, "=B2*C2"); put(pg, 3, 4, "=B3*C3"); put(pg, 4, 4, "=B4*C4")
    put(pg, 5, 2, "=SUMME(D2:D4)")
    put(pg, 5, 4, "=SUMME(D4:D2)")
    put(pg, 6, 1, "Blattbezug"); put(pg, 6, 2, "=Tabelle1!B4"); put(pg, 6, 3, "=SUMME(Tabelle1!B2:B5)")
    put(pg, 6, 4, "=B2+1"); put(pg, 6, 5, "='Mein Blatt'!B2*2")
    got = [ctext(pg, 2, 4), ctext(pg, 3, 4), ctext(pg, 4, 4), ctext(pg, 5, 2), ctext(pg, 5, 4), ctext(pg, 6, 2), ctext(pg, 6, 3), ctext(pg, 6, 4), ctext(pg, 6, 5)]
    check("C-Formeln rechnen", got[:8] == ["18", "13", "31,5", "62,5", "62,5", "210", "570", "13"] and got[8] == "24", got)
    check("C-Formel Anzeige (Formelzeile D2)", (cell(pg, 2, 4).click() or True) and pg.input_value("#calc-formula") == "=B2*C2", pg.input_value("#calc-formula"))

    # Zahlenformat + Fett
    cell(pg, 2, 3).click()
    pg.keyboard.press("Shift+ArrowDown"); pg.keyboard.press("Shift+ArrowDown"); pg.wait_for_timeout(80)
    act(pg, "calc:numfmt:currency")
    check("C-Währung C2:C4", "€" in ctext(pg, 2, 3) and "€" in ctext(pg, 4, 3), [ctext(pg, 2, 3), ctext(pg, 4, 3)])
    cell(pg, 5, 1).click()
    for _ in range(3): pg.keyboard.press("Shift+ArrowRight")
    pg.wait_for_timeout(80)
    pg.keyboard.press("Control+b"); pg.wait_for_timeout(150)
    fw = cell(pg, 5, 1).evaluate("e => getComputedStyle(e).fontWeight")
    check("C-Strg+B fett", fw in ("700", "bold"), fw)

    # Tastatur im Blatt
    cell(pg, 1, 1).click(); pg.wait_for_timeout(80)
    pg.keyboard.press("ArrowRight"); pg.keyboard.press("ArrowDown"); pg.wait_for_timeout(80)
    check("C-Pfeiltasten", namebox(pg) == "B2", namebox(pg))
    pg.keyboard.press("Tab"); pg.wait_for_timeout(60)
    check("C-Tab rechts", namebox(pg) == "C2", namebox(pg))
    pg.keyboard.press("Enter"); pg.wait_for_timeout(60)
    check("C-Enter unten", namebox(pg) == "C3", namebox(pg))
    pg.keyboard.press("Shift+Tab"); pg.wait_for_timeout(60)
    check("C-Umschalt+Tab links", namebox(pg) == "B3", namebox(pg))
    pg.keyboard.press("Shift+Enter"); pg.wait_for_timeout(60)
    check("C-Umschalt+Enter hoch", namebox(pg) == "B2", namebox(pg))
    # F2 + Bearbeiten + Enter
    cell(pg, 2, 4).click(); pg.keyboard.press("F2"); pg.wait_for_timeout(120)
    check("C-F2 öffnet Editor mit Formel", pg.locator("#calc-editor").count() == 1 and pg.input_value("#calc-editor") == "=B2*C2", pg.input_value("#calc-editor") if pg.locator("#calc-editor").count() else "kein Editor")
    pg.keyboard.press("End"); pg.keyboard.type("+1"); pg.keyboard.press("Tab"); pg.wait_for_timeout(150)
    check("C-Editor Tab: Wert 19, Auswahl D2→E2", ctext(pg, 2, 4) == "19" and namebox(pg) == "E2", [ctext(pg, 2, 4), namebox(pg)])
    pg.keyboard.press("Shift+Tab"); pg.keyboard.press("F2"); pg.wait_for_timeout(100)
    pg.keyboard.type("-1"); pg.keyboard.press("Escape"); pg.wait_for_timeout(120)
    check("C-Editor Esc verwirft", ctext(pg, 2, 4) == "19" and pg.locator("#calc-editor").count() == 0, ctext(pg, 2, 4))
    pg.keyboard.press("F2"); pg.wait_for_timeout(100); pg.keyboard.press("Control+a"); pg.keyboard.type("=B2*C2"); pg.keyboard.press("Enter"); pg.wait_for_timeout(150)
    check("C-Editor Enter: Wert 18, Auswahl eine Zeile tiefer", ctext(pg, 2, 4) == "18" and namebox(pg) == "D3", [ctext(pg, 2, 4), namebox(pg)])
    # Formelzeile: Enter / Tab / Esc
    cell(pg, 7, 1).click(); pg.click("#calc-formula"); pg.fill("#calc-formula", "=2+3"); pg.keyboard.press("Enter"); pg.wait_for_timeout(200)
    check("C-Formelzeile Enter: A7=5, Auswahl A8, Formelzeile leer", ctext(pg, 7, 1) == "5" and namebox(pg) == "A8" and pg.input_value("#calc-formula") == "", [ctext(pg, 7, 1), namebox(pg), pg.input_value("#calc-formula")])
    pg.click("#calc-formula"); pg.fill("#calc-formula", "=4*5"); pg.keyboard.press("Tab"); pg.wait_for_timeout(200)
    check("C-Formelzeile Tab: A8=20, Auswahl B8, Formelzeile leer", ctext(pg, 8, 1) == "20" and namebox(pg) == "B8" and pg.input_value("#calc-formula") == "", [ctext(pg, 8, 1), namebox(pg), pg.input_value("#calc-formula")])
    pg.click("#calc-formula"); pg.fill("#calc-formula", "=9*9"); pg.keyboard.press("Escape"); pg.wait_for_timeout(150)
    check("C-Formelzeile Esc verwirft", ctext(pg, 8, 2) != "81" and pg.input_value("#calc-formula") == "", [ctext(pg, 8, 2), pg.input_value("#calc-formula")])
    # Entf + Strg+Z/Y
    put(pg, 10, 1, "weg")
    cell(pg, 10, 1).click(); pg.keyboard.press("Delete"); pg.wait_for_timeout(120)
    ok_del = ctext(pg, 10, 1) == ""
    pg.keyboard.press("Control+z"); pg.wait_for_timeout(150); ok_undo = ctext(pg, 10, 1) == "weg"
    pg.keyboard.press("Control+y"); pg.wait_for_timeout(150); ok_redo = ctext(pg, 10, 1) == ""
    check("C-Entf löscht, Strg+Z / Strg+Y", ok_del and ok_undo and ok_redo, [ok_del, ok_undo, ok_redo])
    # Strg+A
    cell(pg, 1, 1).click(); pg.keyboard.press("Control+a"); pg.wait_for_timeout(150)
    check("C-Strg+A markiert genutzten Bereich", namebox(pg) in ("A1:E8", "A1:E9"), namebox(pg))
    # Strg+C/V und Strg+X/V
    cell(pg, 2, 1).click(); pg.wait_for_timeout(80)
    pg.keyboard.press("Control+c"); pg.wait_for_timeout(150)
    cell(pg, 12, 1).click(); pg.keyboard.press("Control+v"); pg.wait_for_timeout(250)
    check("C-Strg+C / Strg+V", ctext(pg, 12, 1) == "Stift", [ctext(pg, 12, 1), toast(pg)])
    put(pg, 12, 3, "X1")
    cell(pg, 12, 3).click(); pg.keyboard.press("Control+x"); pg.wait_for_timeout(200)
    cell(pg, 12, 4).click(); pg.keyboard.press("Control+v"); pg.wait_for_timeout(250)
    check("C-Strg+X / Strg+V", ctext(pg, 12, 3) == "" and ctext(pg, 12, 4) == "X1", [ctext(pg, 12, 3), ctext(pg, 12, 4), toast(pg)])
    # aufräumen
    cell(pg, 12, 1).click(); pg.keyboard.press("Delete"); cell(pg, 12, 4).click(); pg.keyboard.press("Delete"); pg.wait_for_timeout(150)

    # Diagramm aus Bereich
    cell(pg, 1, 1).click(); pg.keyboard.press("Shift+ArrowRight"); pg.keyboard.press("Shift+ArrowRight"); pg.keyboard.press("Shift+ArrowDown"); pg.keyboard.press("Shift+ArrowDown"); pg.keyboard.press("Shift+ArrowDown"); pg.wait_for_timeout(100)
    check("C-Bereich A1:C4 markiert", namebox(pg) == "A1:C4", namebox(pg))
    act(pg, "calc:tab:insert")
    act(pg, "calc:chart")
    check("C-Diagramm erstellt", pg.locator("#calc-chart").count() == 1 and "Diagramm" in toast(pg), [pg.locator("#calc-chart").count(), toast(pg)])
    pg.screenshot(path=os.path.join(PROBE, "shot-calc-chart.png"))
    check("C-Diagramm bleibt im Blatt", pg.locator("#calc-chart").count() == 1, pg.locator("#calc-chart").count())

    # Formen
    act(pg, "calc:tab:draw")
    act(pg, "calc:shape:rect"); act(pg, "calc:shape:ellipse"); act(pg, "calc:shape:arrow")
    check("C-Formen eingefügt (3)", pg.locator(".calc-shape").count() == 3, pg.locator(".calc-shape").count())
    pg.locator(".calc-shape").last.click(); pg.wait_for_timeout(150)
    pg.keyboard.press("Delete"); pg.wait_for_timeout(150)
    check("C-Form mit Entf gelöscht", pg.locator(".calc-shape").count() == 2, pg.locator(".calc-shape").count())

    # Drucken
    pg.evaluate("() => { window.__prints = 0; window.print = () => { window.__prints += 1; }; }")
    pg.keyboard.press("Control+p"); pg.wait_for_timeout(500)
    check("C-Druckvorschau offen", pg.locator("#print-root .print-preview").count() == 1, "")
    pv = pg.locator("#print-root .pr-page.pr-calc").count()
    pv_text = pg.inner_text("#print-root .pr-pages, #print-root .pp-doc") if pg.locator("#print-root .pp-doc").count() else ""
    check("C-Druckvorschau: beide Blätter", "Mein Blatt" in pv_text and "Tabelle1" in pv_text and pv >= 2, [pv, pv_text[:120]])
    pg.click('#print-root [data-action="print:go"]'); pg.wait_for_timeout(300)
    check("C-Drucken ruft Druckdialog genau 1x", pg.evaluate("() => window.__prints") == 1, pg.evaluate("() => window.__prints"))
    pg.screenshot(path=os.path.join(PROBE, "shot-calc-print.png"))
    pg.emulate_media(media="print")
    pdf = os.path.join(PROBE, "probe-calc.pdf")
    pg.pdf(path=pdf, format="A4", print_background=True, prefer_css_page_size=True)
    pg.emulate_media(media="screen")
    rd = PdfReader(pdf)
    ptxt = "\n".join((pgc.extract_text() or "") for pgc in rd.pages)
    check("C-PDF: Seiten == Vorschau", len(rd.pages) == pv, [len(rd.pages), pv])
    check("C-PDF: Werte + Blattnamen", "Gesamt" in ptxt and "570" in ptxt and "Tabelle1" in ptxt and "Mein Blatt" in ptxt, ptxt[:200])
    check("C-PDF: keine Oberflächentexte", "Druckvorschau" not in ptxt and "Strg+S" not in ptxt, "")
    pg.keyboard.press("Escape"); pg.wait_for_timeout(200)
    check("C-Druckvorschau mit Esc geschlossen", pg.locator("#print-root .print-preview").count() == 0, "")

    # Speichern
    act(pg, "calc:tab:start")
    pg.click("#calc-scroll"); pg.wait_for_timeout(100)
    path = save_download(pg, "Control+s")
    out = os.path.join(PROBE, "k-calc-export.xlsx")
    shutil.copy(path, out)
    check("C-Speichern: Datei heruntergeladen", os.path.getsize(out) > 3000, [path, os.path.getsize(out) if os.path.exists(out) else 0])
    pg.screenshot(path=os.path.join(PROBE, "shot-calc-final.png"))

    # Prüfung der Exportdatei
    wb = openpyxl.load_workbook(out)
    check("C-Export: Blätter", wb.sheetnames == ["Tabelle1", "Mein Blatt"], wb.sheetnames)
    ws = wb["Mein Blatt"]
    vals = {k: ws[k].value for k in ["A1", "D2", "D3", "D4", "B5", "D5", "B6", "C6", "D6", "E6"]}
    exp = {"A1": "Artikel", "D2": "=B2*C2", "D3": "=B3*C3", "D4": "=B4*C4", "B5": "=SUMME(D2:D4)", "D5": "=SUMME(D4:D2)", "B6": "=Tabelle1!B4", "C6": "=SUMME(Tabelle1!B2:B5)", "D6": "=B2+1", "E6": "='Mein Blatt'!B2*2"}
    check("C-Export: Formeln mit Blattbezug", vals == exp, vals)
    check("C-Export: Währungsformat C2:C4", all("€" in (ws[f"C{r}"].number_format or "") or "EUR" in (ws[f"C{r}"].number_format or "") or "$" in (ws[f"C{r}"].number_format or "") for r in (2, 3, 4)), [ws["C2"].number_format, ws["C3"].number_format])
    check("C-Export: fett A5:D5", all(ws[f"{col}5"].font.bold for col in "ABCD"), [ws[f"{col}5"].font.bold for col in "ABCD"])
    ws1 = wb["Tabelle1"]
    check("C-Export: Diagramm vorhanden (Tabelle1 + Mein Blatt)", len(ws1._charts) == 1 and len(ws._charts) == 1, [len(ws1._charts), len(ws._charts)])
    check("C-Export: bedingte Formatierung erhalten", len(list(ws1.conditional_formatting)) == 1 and str(list(ws1.conditional_formatting)[0].sqref) == "B2:B5", [str(r.sqref) for r in ws1.conditional_formatting])
    z = zipfile.ZipFile(out)
    dr = [n for n in z.namelist() if n.startswith("xl/drawings/drawing") and n.endswith(".xml")]
    anchors = sum(z.read(n).decode("utf8").count("<xdr:oneCellAnchor>") + z.read(n).decode("utf8").count("<xdr:twoCellAnchor") for n in dr)
    check("C-Export: Formen + Diagramme als Anker (3+1 Blatt1, 2+1 Blatt2)", anchors == 7, [anchors, dr])
    # XML-Wohlgeformtheit aller Zeichnungen
    from lxml import etree
    okxml = True
    for n in dr:
        try: etree.fromstring(z.read(n))
        except Exception: okxml = False
    check("C-Export: Zeichnungs-XML wohlgeformt", okxml, dr)

    # Neu öffnen
    pg.reload(); pg.wait_for_timeout(600); home(pg); open_view(pg, "calc")
    pg.set_input_files("#file-input", out); pg.wait_for_timeout(1000)
    check("C-Neu öffnen: Blätter", tabs(pg) == ["Tabelle1", "Mein Blatt"], tabs(pg))
    check("C-Neu öffnen: kein Fehlerdialog", pg.locator("#modal").count() == 0 or pg.locator("#modal").is_hidden(), toast(pg))
    pg.locator(".sheet-tab", has_text="Mein Blatt").click(); pg.wait_for_timeout(300)
    got = [ctext(pg, 2, 4), ctext(pg, 5, 2), ctext(pg, 6, 2), ctext(pg, 6, 3), ctext(pg, 6, 4), ctext(pg, 6, 5)]
    check("C-Neu öffnen: Werte + Blattbezug", got == ["18", "62,5", "210", "570", "13", "24"], got)
    check("C-Neu öffnen: Formel erhalten", (cell(pg, 6, 3).click() or True) and pg.input_value("#calc-formula") == "=SUMME(Tabelle1!B2:B5)", pg.input_value("#calc-formula"))
    check("C-Neu öffnen: Währung", "€" in ctext(pg, 2, 3), ctext(pg, 2, 3))
    check("C-Neu öffnen: 2 Formen", pg.locator(".calc-shape").count() == 2, pg.locator(".calc-shape").count())
    check("C-Neu öffnen: Diagramm", pg.locator("[class*=chart]").count() >= 1, pg.eval_on_selector_all("[class*=chart]", "els => els.map(e => e.className)"))
    pg.locator(".sheet-tab", has_text="Tabelle1").click(); pg.wait_for_timeout(300)
    st_b4 = cell(pg, 4, 2).get_attribute("style") or ""
    check("C-Neu öffnen: bedingte Formatierung sichtbar", "#ffff00" in st_b4, st_b4)
    pg.screenshot(path=os.path.join(PROBE, "shot-calc-reopen.png"))

    # Strg+O öffnet Dateiauswahl (ohne Auswahl abbrechen)
    try:
        with pg.expect_file_chooser(timeout=4000) as fc:
            pg.keyboard.press("Control+o")
        check("C-Strg+O öffnet Dateiauswahl", True, "")
    except Exception as e:
        check("C-Strg+O öffnet Dateiauswahl", False, str(e)[:80])
    print("errors:", errs)
    summary("Calc")
    RESULTS.clear()
    b.close()
