"""P6: Calc Datenüberprüfung mit xlsx-Rundlauf.

Aufruf:
    BASE=https://strudeloffice-2lqdr6-preview.freebuff.site/ python3 docs/p-messung/p6_calc.py
Ergebnis: docs/p-messung/p6-calc.json, downloads/p6/, shots/p6/
"""
import os, sys, json, zipfile
import xml.etree.ElementTree as ET
from openpyxl import Workbook, load_workbook
from openpyxl.worksheet.datavalidation import DataValidation

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "m-messung"))
from k_common import *

BASE = os.environ.get("BASE", "https://strudeloffice-2lqdr6-preview.freebuff.site/") + "?v=p6r5"
OUT = "downloads/p6"
SHOTS = "shots/p6"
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


def sel(pg, r, c):
    pg.locator(f'[data-action="calc:cell:{r}:{c}"]').first.click(); pg.wait_for_timeout(110)


def sel_range(pg, r1, c1, r2, c2):
    pg.locator(f'[data-action="calc:cell:{r1}:{c1}"]').first.click(); pg.wait_for_timeout(70)
    pg.locator(f'[data-action="calc:cell:{r2}:{c2}"]').first.click(modifiers=["Shift"]); pg.wait_for_timeout(110)


def open_dv(pg):
    pg.click('[data-action="calc:tab:data"]'); pg.wait_for_timeout(90)
    pg.click('[data-action="calc:datavalid"]'); pg.wait_for_selector("#dv-dialog"); pg.wait_for_timeout(200)


def close_dv(pg):
    pg.click('#dv-dialog [data-action="calc:dv:close"]'); pg.wait_for_timeout(180)


def set_kind(pg, kind):
    pg.select_option("#dv-kind", kind); pg.wait_for_timeout(60)


def add_rule(pg, rng, kind, fields=None, check=None):
    pg.fill("#dv-range", rng)
    set_kind(pg, kind)
    for k, v in (fields or {}).items():
        if k in ("dv-op", "dv-error-style"):
            pg.select_option(f"#{k}", v)
        else:
            pg.fill(f"#{k}", v)
    for k, v in (check or {}).items():
        pg.set_checked(f"#{k}", v)
    pg.click('#dv-dialog [data-action="calc:dv:add"]'); pg.wait_for_timeout(280)
    close_dv(pg)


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


def dialog_fields(pg):
    return {
        "range": pg.input_value("#dv-range"),
        "kind": pg.input_value("#dv-kind"),
        "list": pg.input_value("#dv-list"),
        "op": pg.input_value("#dv-op"),
        "val1": pg.input_value("#dv-val1"),
        "val2": pg.input_value("#dv-val2"),
        "formula": pg.input_value("#dv-formula"),
        "prompt_title": pg.input_value("#dv-prompt-title"),
        "prompt": pg.input_value("#dv-prompt-text"),
        "error_title": pg.input_value("#dv-error-title"),
        "error": pg.input_value("#dv-error-text"),
        "error_style": pg.input_value("#dv-error-style"),
        "arrow": pg.is_checked("#dv-arrow"),
        "show_error": pg.is_checked("#dv-show-error"),
    }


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
    # A) Regeln anlegen und im Alltag prüfen
    # ==================================================================
    b, ctx, pg, errs = launch(pw, 1280, 900); pg.set_default_timeout(9000)
    home(pg, base=BASE)
    pg.click('[data-action="home:new:calc"]'); pg.wait_for_selector("#app.view-calc"); pg.wait_for_timeout(450)

    put(pg, 1, 1, "Quelle")
    put(pg, 2, 1, "Offen"); put(pg, 3, 1, "In Arbeit"); put(pg, 4, 1, "Fertig")
    put(pg, 1, 2, "Liste"); put(pg, 1, 3, "Ganzzahl"); put(pg, 1, 4, "Dezimal"); put(pg, 1, 5, "Textlänge")
    put(pg, 1, 6, "Datum"); put(pg, 1, 7, "Formel"); put(pg, 1, 8, "Warnung"); put(pg, 1, 9, "Info"); put(pg, 1, 11, "Ohne Pfeil")

    # Auswahlliste mit fester Werteliste, Eingabe- und Fehlermeldung
    sel_range(pg, 2, 2, 6, 2)
    open_dv(pg)
    check("P6 Dialog: öffnet für markierten Bereich B2:B6, noch keine Regeln", pg.input_value("#dv-range") == "B2:B6" and pg.locator("#dv-dialog .cf-item").count() == 0)
    pg.fill("#dv-list", "Offen;In Arbeit;Fertig")
    pg.fill("#dv-prompt-title", "Status wählen"); pg.fill("#dv-prompt-text", "Bitte einen Status wählen.")
    pg.fill("#dv-error-title", "Falscher Status"); pg.fill("#dv-error-text", "Nur Offen, In Arbeit oder Fertig.")
    check("P6 Dialog: Art Auswahlliste, Pfeil und Fehlerhinweis vorbelegt", pg.input_value("#dv-kind") == "list" and pg.is_checked("#dv-arrow") and pg.is_checked("#dv-show-error"))
    pg.click('#dv-dialog [data-action="calc:dv:add"]'); pg.wait_for_timeout(300)
    check("P6 Anlegen: Regel hinzugefügt, Dialog listet sie", "Regel hinzugefügt" in toast(pg) and pg.locator("#dv-dialog .cf-item").count() == 1, [toast(pg), pg.locator("#dv-dialog .cf-item").count()])
    close_dv(pg)
    sel(pg, 2, 2)
    prompt_txt = pg.inner_text("#calc-dv-prompt") if pg.locator("#calc-dv-prompt").count() else ""
    check("P6 Eingabemeldung: erscheint beim Anklicken von B2", "Status wählen" in prompt_txt and "Bitte einen Status wählen." in prompt_txt and pg.get_attribute("#calc-dv-prompt", "hidden") is None, prompt_txt)
    check("P6 Auswahlliste: Zelle B2 zeigt Pfeil", pg.locator(".calc-dv-btn").count() == 1)
    pg.screenshot(path=os.path.join(SHOTS, "p6-liste.png"))
    pg.click(".calc-dv-btn"); pg.wait_for_timeout(220)
    items = pg.locator(".calc-dv-panel .calc-dv-item").all_inner_texts()
    pg.screenshot(path=os.path.join(SHOTS, "p6-auswahl.png"))
    check("P6 Auswahlliste: Aufklappen zeigt die drei Werte", items == ["Offen", "In Arbeit", "Fertig"], items)
    pg.locator(".calc-dv-panel .calc-dv-item").nth(1).click(); pg.wait_for_timeout(280)
    check("P6 Auswahlliste: Auswahl setzt B2 auf „In Arbeit“", cell_val(pg, 2, 2) == "In Arbeit" and pg.locator(".calc-dv-panel").count() == 0, cell_val(pg, 2, 2))
    type_enter(pg, "Gesperrt")
    t, txt, ok, cancel = modal_info(pg)
    check("P6 Fehlerstil Stopp: ungültiger Wert zeigt Fehlermeldung", "Falscher Status" in txt and "Nur Offen, In Arbeit oder Fertig." in txt and ok and "Abbrechen" not in txt, txt[:120])
    click_modal(pg, "modal:confirm")
    check("P6 Fehlerstil Stopp: alter Wert „In Arbeit“ bleibt", cell_val(pg, 2, 2) == "In Arbeit", cell_val(pg, 2, 2))
    type_enter(pg, "Offen")
    check("P6 Auswahlliste: gültiger getippter Wert „Offen“ wird angenommen", cell_val(pg, 2, 2) == "Offen", cell_val(pg, 2, 2))

    # Auswahlliste mit Bereich als Quelle B7:B8 -> A2:A4
    sel_range(pg, 7, 2, 8, 2); open_dv(pg)
    add_rule(pg, "B7:B8", "list", {"dv-list": "A2:A4"}, {"dv-arrow": True})
    sel(pg, 7, 2); pg.click(".calc-dv-btn"); pg.wait_for_timeout(200)
    items2 = pg.locator(".calc-dv-panel .calc-dv-item").all_inner_texts()
    check("P6 Auswahlliste Bereichsquelle: Werte aus A2:A4 erscheinen", items2 == ["Offen", "In Arbeit", "Fertig"], items2)
    pg.locator(".calc-dv-panel .calc-dv-item").nth(2).click(); pg.wait_for_timeout(250)
    check("P6 Auswahlliste Bereichsquelle: Auswahl setzt B7 auf „Fertig“", cell_val(pg, 7, 2) == "Fertig", cell_val(pg, 7, 2))

    # Regel ohne Pfeil und ohne Fehlerhinweis (K2)
    sel(pg, 2, 11); open_dv(pg)
    add_rule(pg, "K2", "list", {"dv-list": "X;Y"}, {"dv-arrow": False, "dv-show-error": False})
    sel(pg, 2, 11)
    check("P6 Häkchen „Pfeil anzeigen“ aus: kein Pfeil an K2", pg.locator(".calc-dv-btn").count() == 0)
    type_enter(pg, "Z")
    t, txt, ok, cancel = modal_info(pg)
    check("P6 Häkchen „Fehlerhinweis anzeigen“ aus: ungültiges Z wird ohne Meldung angenommen", cell_val(pg, 2, 11) == "Z" and not txt, [cell_val(pg, 2, 11), txt[:80]])

    # Bestehende Regel anzeigen und ändern
    sel(pg, 2, 2); open_dv(pg)
    f = dialog_fields(pg)
    check("P6 Bestehende Regel: Fenster zeigt Bereich, Art, Liste, Meldungen und Häkchen",
          f["range"] == "B2:B6" and f["kind"] == "list" and f["list"] == "Offen;In Arbeit;Fertig"
          and f["prompt_title"] == "Status wählen" and f["prompt"] == "Bitte einen Status wählen."
          and f["error_title"] == "Falscher Status" and f["error"] == "Nur Offen, In Arbeit oder Fertig."
          and f["error_style"] == "stop" and f["arrow"] and f["show_error"], f)
    pg.fill("#dv-error-text", "Bitte Status aus der Liste wählen.")
    pg.click('#dv-dialog [data-action="calc:dv:save"]'); pg.wait_for_timeout(300)
    check("P6 Ändern: Änderung übernommen", "Regel geändert" in toast(pg), toast(pg))
    close_dv(pg)
    sel(pg, 2, 2); type_enter(pg, "Gesperrt")
    t, txt, ok, cancel = modal_info(pg)
    check("P6 Ändern: neue Fehlermeldung erscheint bei ungültiger Eingabe", "Bitte Status aus der Liste wählen." in txt, txt[:100])
    click_modal(pg, "modal:confirm")
    check("P6 Ändern: B2 bleibt „Offen“", cell_val(pg, 2, 2) == "Offen", cell_val(pg, 2, 2))

    # Ganze Zahl zwischen 1 und 10 (C2:C5)
    sel_range(pg, 2, 3, 5, 3); open_dv(pg)
    add_rule(pg, "C2:C5", "whole", {"dv-op": "between", "dv-val1": "1", "dv-val2": "10", "dv-error-title": "Zahl 1–10", "dv-error-text": "Bitte 1 bis 10."})
    sel(pg, 2, 3); type_enter(pg, "5")
    check("P6 Ganze Zahl: 5 liegt zwischen 1 und 10 und wird angenommen", cell_val(pg, 2, 3) == "5", cell_val(pg, 2, 3))
    type_enter(pg, "0"); t, txt, _, _ = modal_info(pg)
    check("P6 Ganze Zahl: 0 wird mit Stopp abgelehnt", "Zahl 1–10" in txt and "Bitte 1 bis 10." in txt, txt[:100])
    click_modal(pg, "modal:confirm")
    type_enter(pg, "5.5"); t, txt, _, _ = modal_info(pg)
    check("P6 Ganze Zahl: 5,5 wird als Nicht-Ganzzahl abgelehnt, alter Wert 5 bleibt", "Zahl 1–10" in txt and cell_val(pg, 2, 3) == "5", [txt[:80], cell_val(pg, 2, 3)])
    click_modal(pg, "modal:confirm")
    check("P6 Ganze Zahl: Wert bleibt 5", cell_val(pg, 2, 3) == "5", cell_val(pg, 2, 3))

    # Dezimalzahl größer als 2,5 (D2:D5)
    sel_range(pg, 2, 4, 5, 4); open_dv(pg)
    add_rule(pg, "D2:D5", "decimal", {"dv-op": "greaterThan", "dv-val1": "2.5", "dv-error-title": "Dezimal > 2,5", "dv-error-text": "Bitte größer als 2,5."})
    sel(pg, 2, 4); type_enter(pg, "2,6")
    v_dec = cell_val(pg, 2, 4)
    check("P6 Dezimalzahl: 2,6 ist größer als 2,5", v_dec in ("2,6", "2.6"), v_dec)
    type_enter(pg, "2,5"); t, txt, _, _ = modal_info(pg)
    check("P6 Dezimalzahl: 2,5 wird abgelehnt, alter Wert bleibt", "Dezimal > 2,5" in txt and cell_val(pg, 2, 4) == v_dec, [txt[:80], cell_val(pg, 2, 4)])
    click_modal(pg, "modal:confirm")

    # Textlänge zwischen 2 und 5 (E2:E5)
    sel_range(pg, 2, 5, 5, 5); open_dv(pg)
    add_rule(pg, "E2:E5", "textLength", {"dv-op": "between", "dv-val1": "2", "dv-val2": "5", "dv-error-title": "Textlänge 2–5", "dv-error-text": "Bitte 2 bis 5 Zeichen."})
    sel(pg, 2, 5); type_enter(pg, "abc")
    check("P6 Textlänge: „abc“ (3 Zeichen) wird angenommen", cell_val(pg, 2, 5) == "abc", cell_val(pg, 2, 5))
    type_enter(pg, "a"); t1, txt1, _, _ = modal_info(pg); click_modal(pg, "modal:confirm")
    type_enter(pg, "abcdef"); t2, txt2, _, _ = modal_info(pg); click_modal(pg, "modal:confirm")
    check("P6 Textlänge: „a“ und „abcdef“ werden abgelehnt, „abc“ bleibt", "Textlänge 2–5" in txt1 and "Textlänge 2–5" in txt2 and cell_val(pg, 2, 5) == "abc", [txt1[:60], txt2[:60], cell_val(pg, 2, 5)])

    # Datum zwischen 01.01.2025 und 31.12.2025 (F2:F5)
    sel_range(pg, 2, 6, 5, 6); open_dv(pg)
    add_rule(pg, "F2:F5", "date", {"dv-op": "between", "dv-val1": "01.01.2025", "dv-val2": "31.12.2025", "dv-error-title": "Datum 2025", "dv-error-text": "Bitte ein Datum in 2025."})
    sel(pg, 2, 6); type_enter(pg, "15.06.2025")
    v_date = cell_val(pg, 2, 6)
    check("P6 Datum: 15.06.2025 liegt in 2025 und wird angenommen", "2025" in v_date, v_date)
    type_enter(pg, "01.01.2026"); t, txt, _, _ = modal_info(pg)
    check("P6 Datum: 01.01.2026 wird abgelehnt, alter Wert bleibt", "Datum 2025" in txt and cell_val(pg, 2, 6) == v_date, [txt[:80], cell_val(pg, 2, 6)])
    click_modal(pg, "modal:confirm")

    # Eigene Formel =LÄNGE(G2)<=5 (G2:G2)
    sel(pg, 2, 7); open_dv(pg)
    add_rule(pg, "G2:G2", "custom", {"dv-formula": "=LÄNGE(G2)<=5", "dv-error-title": "Formel", "dv-error-text": "Höchstens 5 Zeichen (Formel)."})
    sel(pg, 2, 7); type_enter(pg, "abc")
    check("P6 Eigene Formel: „abc“ erfüllt LÄNGE(G2)<=5", cell_val(pg, 2, 7) == "abc", cell_val(pg, 2, 7))
    sel(pg, 2, 7)
    type_enter(pg, "abcdef"); t, txt, _, _ = modal_info(pg)
    check("P6 Eigene Formel: „abcdef“ wird abgelehnt, „abc“ bleibt", "Formel" in txt and cell_val(pg, 2, 7) == "abc", [txt[:80], cell_val(pg, 2, 7)])
    click_modal(pg, "modal:confirm")

    # Fehlerstil Warnung (H2:H3)
    sel_range(pg, 2, 8, 3, 8); open_dv(pg)
    add_rule(pg, "H2:H3", "list", {"dv-list": "Ja;Nein", "dv-error-title": "Warnung", "dv-error-text": "Wert nicht in der Liste. Trotzdem übernehmen?", "dv-error-style": "warning"})
    sel(pg, 2, 8); type_enter(pg, "Nein")
    check("P6 Warnung: gültiges „Nein“ wird ohne Rückfrage angenommen", cell_val(pg, 2, 8) == "Nein", cell_val(pg, 2, 8))
    sel(pg, 2, 8)
    type_enter(pg, "Vielleicht")
    t, txt, ok, cancel = modal_info(pg)
    check("P6 Fehlerstil Warnung: fragt mit Ja/Abbrechen nach", "Warnung" in txt and ok and cancel and "Abbrechen" in txt, [txt[:100], ok, cancel])
    pg.screenshot(path=os.path.join(SHOTS, "p6-warnung.png"))
    click_modal(pg, "modal:cancel")
    check("P6 Warnung: Abbrechen lässt alten Wert „Nein“ stehen", cell_val(pg, 2, 8) == "Nein", cell_val(pg, 2, 8))
    type_enter(pg, "Vielleicht"); click_modal(pg, "modal:confirm")
    check("P6 Warnung: Ja übernimmt „Vielleicht“", cell_val(pg, 2, 8) == "Vielleicht", cell_val(pg, 2, 8))
    cls_h2 = pg.locator('[data-action="calc:cell:2:8"]').first.get_attribute("class") or ""
    check("P6 Markierung: verletzte gewählte Zelle H2 ist markiert", "dv-invalid" in cls_h2, cls_h2)

    # Fehlerstil Information (I2:I2)
    sel(pg, 2, 9); open_dv(pg)
    add_rule(pg, "I2:I2", "list", {"dv-list": "A;B", "dv-error-title": "Hinweis", "dv-error-text": "Nur ein Hinweis, Wert wird angenommen.", "dv-error-style": "information"})
    sel(pg, 2, 9); type_enter(pg, "X")
    t, txt, ok, cancel = modal_info(pg)
    check("P6 Fehlerstil Information: zeigt nur Hinweis", "Hinweis" in txt and "Nur ein Hinweis, Wert wird angenommen." in txt, txt[:120])
    pg.screenshot(path=os.path.join(SHOTS, "p6-info.png"))
    click_modal(pg, "modal:confirm")
    sel(pg, 2, 9); pg.wait_for_timeout(120)
    check("P6 Information: „X“ wird angenommen und als verletzt markiert", cell_val(pg, 2, 9) == "X" and "dv-invalid" in (pg.locator('[data-action="calc:cell:2:9"]').first.get_attribute("class") or ""), [cell_val(pg, 2, 9), pg.locator('[data-action="calc:cell:2:9"]').first.get_attribute("class")])

    # Bereich ändern (C2:C5 -> C2:C6) und Regel bleibt am neuen Bereich gültig
    sel(pg, 2, 3); open_dv(pg)
    pg.fill("#dv-range", "C2:C6")
    pg.click('#dv-dialog [data-action="calc:dv:save"]'); pg.wait_for_timeout(280)
    close_dv(pg)
    sel(pg, 6, 3); type_enter(pg, "7")
    check("P6 Bereich ändern: neuer Bereich C2:C6, C6 nimmt 7 an", cell_val(pg, 6, 3) == "7", cell_val(pg, 6, 3))
    sel(pg, 6, 3)
    type_enter(pg, "99"); t, txt, _, _ = modal_info(pg)
    check("P6 Bereich ändern: C6 lehnt 99 mit Regel ab, 7 bleibt", "Zahl 1–10" in txt and cell_val(pg, 6, 3) == "7", [txt[:80], cell_val(pg, 6, 3)])
    click_modal(pg, "modal:confirm")
    sel(pg, 2, 3); open_dv(pg)
    check("P6 Bereich ändern: gespeicherter Bereich C2:C6 wird angezeigt", pg.input_value("#dv-range") == "C2:C6", pg.input_value("#dv-range"))
    close_dv(pg)

    # Löschen und Rückgängig (temporäre Regel J2)
    sel(pg, 2, 10); open_dv(pg)
    add_rule(pg, "J2", "list", {"dv-list": "A;B", "dv-error-title": "Temp"})
    sel(pg, 2, 10)
    check("P6 Temporäre Regel J2: Pfeil vorhanden", pg.locator(".calc-dv-btn").count() == 1)
    open_dv(pg)
    item = pg.locator("#dv-dialog .cf-item", has_text="J2")
    item.locator('[data-action^="calc:dv:del:"]').click(); pg.wait_for_timeout(280)
    check("P6 Löschen: Regel J2 entfernt", "Regel gelöscht" in toast(pg) and pg.locator("#dv-dialog .cf-item", has_text="J2").count() == 0, [toast(pg), pg.locator("#dv-dialog .cf-item").count()])
    close_dv(pg)
    sel(pg, 2, 10)
    check("P6 Löschen: kein Pfeil mehr an J2", pg.locator(".calc-dv-btn").count() == 0)
    pg.keyboard.press("Control+z"); pg.wait_for_timeout(300)
    sel(pg, 2, 10)
    check("P6 Rückgängig: gelöschte Regel J2 ist wieder da (Pfeil)", pg.locator(".calc-dv-btn").count() == 1)
    pg.keyboard.press("Control+z"); pg.wait_for_timeout(300)
    sel(pg, 2, 10)
    check("P6 Rückgängig: Anlegen rückgängig, J2 ohne Pfeil", pg.locator(".calc-dv-btn").count() == 0)
    sel(pg, 2, 2)
    check("P6 Rückgängig: andere Regeln bleiben (B2 Pfeil)", pg.locator(".calc-dv-btn").count() == 1)

    # Einfügen, Füllen, Löschen, Undo mit Regel C2:C6
    sel(pg, 3, 3)
    paste_text(pg, "50\n-3")
    check("P6 Einfügen: 50 und -3 landen in C3/C4 (Regel bleibt)", cell_val(pg, 3, 3) == "50" and cell_val(pg, 4, 3) == "-3" and "eingefügt" in toast(pg), [cell_val(pg, 3, 3), cell_val(pg, 4, 3), toast(pg)])
    # Füllen: C3 (50) am Füllgriff nach C5 ziehen
    sel(pg, 3, 3)
    fh = pg.locator(".calc-fillhandle").bounding_box()
    tb = pg.locator('[data-action="calc:cell:5:3"]').first.bounding_box()
    if fh and tb:
        pg.mouse.move(fh["x"] + fh["width"] / 2, fh["y"] + fh["height"] / 2); pg.mouse.down()
        pg.mouse.move(tb["x"] + tb["width"] / 2, tb["y"] + tb["height"] / 2, steps=10); pg.mouse.up()
        pg.wait_for_timeout(320)
    check("P6 Füllen: 50 wird von C3 nach C5 gefüllt", cell_val(pg, 5, 3) == "50", [cell_val(pg, 5, 3), bool(fh), bool(tb)])
    sel_range(pg, 3, 3, 5, 3)
    pg.keyboard.press("Delete"); pg.wait_for_timeout(300)
    check("P6 Löschen: C3:C5 geleert", cell_val(pg, 3, 3) == "" and cell_val(pg, 4, 3) == "" and cell_val(pg, 5, 3) == "", [cell_val(pg, 3, 3), cell_val(pg, 4, 3), cell_val(pg, 5, 3)])
    pg.keyboard.press("Control+z"); pg.wait_for_timeout(300)
    check("P6 Rückgängig: Löschen rückgängig, 50/50/50 wieder da", cell_val(pg, 3, 3) == "50" and cell_val(pg, 4, 3) == "50" and cell_val(pg, 5, 3) == "50", [cell_val(pg, 3, 3), cell_val(pg, 4, 3), cell_val(pg, 5, 3)])
    pg.keyboard.press("Control+z"); pg.wait_for_timeout(300)
    check("P6 Rückgängig: Füllen rückgängig, C5 leer, C3/C4 bleiben", cell_val(pg, 5, 3) == "" and cell_val(pg, 3, 3) == "50" and cell_val(pg, 4, 3) == "-3", [cell_val(pg, 3, 3), cell_val(pg, 4, 3), cell_val(pg, 5, 3)])
    sel(pg, 5, 3); type_enter(pg, "6")
    check("P6 Regel bleibt nach Einfügen/Füllen/Löschen/Undo: C5 nimmt 6 an", cell_val(pg, 5, 3) == "6", cell_val(pg, 5, 3))
    type_enter(pg, "88"); t, txt, _, _ = modal_info(pg)
    check("P6 Regel bleibt: C5 lehnt 88 ab", "Zahl 1–10" in txt and cell_val(pg, 5, 3) == "6", [txt[:70], cell_val(pg, 5, 3)])
    click_modal(pg, "modal:confirm")

    # Regeln prüfen: markiert verletzte Zellen mit aktivem Fehlerhinweis (u. a. C3, C4, H2, I2), nicht K2
    sel(pg, 2, 2); open_dv(pg)
    pg.screenshot(path=os.path.join(SHOTS, "p6-dialog.png"))
    pg.click('#dv-dialog [data-action="calc:dv:check"]'); pg.wait_for_timeout(380)
    chk_toast = toast(pg)
    close_dv(pg)
    marked = pg.eval_on_selector_all(".calc-cell.dv-invalid", "els => els.map(e => e.dataset.action.replace('calc:cell:', ''))")
    check("P6 Regeln prüfen: meldet verletzte Zellen", "Zelle(n)" in chk_toast and "rot markiert" in chk_toast, chk_toast)
    check("P6 Regeln prüfen: markiert C3, C4, H2, I2, aber NICHT K2 (Fehlerhinweis aus)", all(x in marked for x in ["3:3", "4:3", "2:8", "2:9"]) and "2:11" not in marked, marked)
    check("P6 Regeln prüfen: gültige Zellen B2, C2, C6, F2 nicht markiert", all(x not in marked for x in ["2:2", "2:3", "6:3", "2:6"]), marked)
    sel(pg, 3, 3); pg.wait_for_timeout(150)
    check("P6 Markierung: verletzte gewählte Zelle C3 bleibt markiert", "dv-invalid" in (pg.locator('[data-action="calc:cell:3:3"]').first.get_attribute("class") or ""))
    pg.screenshot(path=os.path.join(SHOTS, "p6-pruefen.png"))
    sel(pg, 2, 3); pg.wait_for_timeout(150)
    check("P6 Eingabemeldung: bei Zelle ohne Meldung ausgeblendet", pg.get_attribute("#calc-dv-prompt", "hidden") is not None)

    # Druck ohne Markierungen
    pg.click('[data-action="file:print"]'); pg.wait_for_selector("#print-root .print-preview", timeout=8000); pg.wait_for_timeout(500)
    pr_marks = pg.locator("#print-root .dv-invalid").count()
    pr_text = pg.inner_text("#print-root .print-preview")
    pg.screenshot(path=os.path.join(SHOTS, "p6-druck.png"))
    pg.keyboard.press("Escape"); pg.wait_for_timeout(250)
    check("P6 Druck: Vorschau zeigt Werte, aber keine Prüfmarkierungen", pr_marks == 0 and "In Arbeit" in pr_text and "Vielleicht" in pr_text, [pr_marks, pr_text[:100]])

    # Anzeige 1280 / 800 / 480 px ohne Überlappung
    display = {}
    for w, h in [(1280, 900), (800, 900), (480, 900)]:
        pg.set_viewport_size({"width": w, "height": h}); pg.wait_for_timeout(400)
        rects = pg.eval_on_selector_all(".calc-ribbon [data-action], .ribbon-panel [data-action]",
            "els => els.filter(e => e.offsetParent !== null).map(e => {const r=e.getBoundingClientRect(); return {a:e.dataset.action, l:r.left, r:r.right, t:r.top, b:r.bottom};})")
        bad = []
        for i in range(len(rects)):
            for j in range(i + 1, len(rects)):
                a, q = rects[i], rects[j]
                if min(a["r"], q["r"]) - max(a["l"], q["l"]) > 1.5 and min(a["b"], q["b"]) - max(a["t"], q["t"]) > 1.5:
                    bad.append((a["a"], q["a"]))
        overflow = pg.evaluate("() => document.documentElement.scrollWidth > innerWidth + 1")
        scrollbox = pg.locator("#calc-scroll").bounding_box() if pg.locator("#calc-scroll").count() else None
        fits = bool(scrollbox) and scrollbox["x"] >= -1 and scrollbox["x"] + scrollbox["width"] <= w + 1
        sel(pg, 2, 2); open_dv(pg)
        dbox = pg.locator("#dv-dialog").bounding_box()
        dfits = bool(dbox) and dbox["x"] >= -1 and dbox["x"] + dbox["width"] <= w + 1
        dlg_fields = pg.eval_on_selector_all("#dv-dialog input, #dv-dialog select, #dv-dialog button",
            "els => els.filter(e => e.offsetParent !== null).map(e => {const r=e.getBoundingClientRect(); return {id:e.id||e.dataset.action, l:r.left, r:r.right, t:r.top, b:r.bottom};}).filter(x => x.l >= -1 && x.r <= innerWidth + 1 && x.t >= -1 && x.b <= innerHeight + 1)")
        dbad = []
        for i in range(len(dlg_fields)):
            for j in range(i + 1, len(dlg_fields)):
                a, q = dlg_fields[i], dlg_fields[j]
                if min(a["r"], q["r"]) - max(a["l"], q["l"]) > 1.5 and min(a["b"], q["b"]) - max(a["t"], q["t"]) > 1.5:
                    dbad.append((a["id"], q["id"]))
        display[str(w)] = {"buttons": len(rects), "overlap": bad, "overflow": overflow, "calc_fits": fits, "dialog_fits": dfits, "dialog_overlap": dbad, "dialog_visible_controls": len(dlg_fields)}
        if w == 480:
            pg.screenshot(path=os.path.join(SHOTS, "p6-dialog-480.png"))
        close_dv(pg)
        check(f"P6 Anzeige {w}px: keine Überlappung, kein Überlauf, Blatt und Dialog passen", not bad and not overflow and fits and dfits and not dbad, display[str(w)])
        if w in (480, 800):
            sel(pg, 2, 2); pg.screenshot(path=os.path.join(SHOTS, f"p6-calc-{w}.png")); pg.wait_for_timeout(120)
    REPORT["anzeige"] = display
    pg.set_viewport_size({"width": 1280, "height": 900}); pg.wait_for_timeout(350)

    check("P6 keine JS-/Konsolenfehler (Hauptlauf)", len(errs) == 0, errs[:3])
    REPORT["errors_main"] = list(errs)

    # ==================================================================
    # B) Speichern, XML und openpyxl prüfen
    # ==================================================================
    xlsx_path = os.path.join(OUT, "p6-calc.xlsx")
    sel(pg, 2, 2)
    suggested = save_dl(pg, xlsx_path)
    z = zipfile.ZipFile(xlsx_path)
    xml = z.read("xl/worksheets/sheet1.xml").decode("utf-8")
    root = ET.fromstring(xml)
    dvs = root.findall(f".//{X}dataValidations/{X}dataValidation")
    REPORT["xlsx"] = {"datei": xlsx_path, "bytes": os.path.getsize(xlsx_path), "vorgabe": suggested, "count": len(dvs), "dataValidations_xml": ET.tostring(root.find(f".//{X}dataValidations"), encoding="unicode")[:6000]}
    check("P6 XML: genau 10 dataValidation-Einträge je Blatt", len(dvs) == 10, len(dvs))
    for typ in ["list", "whole", "decimal", "textLength", "date", "custom"]:
        check(f"P6 XML: Typ {typ} vorhanden", f'type="{typ}"' in xml)
    check("P6 XML: Operatoren between/greaterThan und Formel1/Formel2", 'operator="between"' in xml and 'operator="greaterThan"' in xml and '<formula1>1</formula1><formula2>10</formula2>' in xml)
    f1s = [e.text or "" for e in root.findall(f".//{X}formula1")]
    check("P6 XML: Listenformel und Bereichsformel", '"Offen,In Arbeit,Fertig"' in f1s and 'A2:A4' in f1s, f1s)
    check("P6 XML: showDropDown 0 (Pfeil an) und 1 (Pfeil aus)", 'showDropDown="0"' in xml and 'showDropDown="1"' in xml)
    check("P6 XML: showErrorMessage 0 für K2", 'showErrorMessage="0"' in xml)
    check("P6 XML: errorStyle stop/warning/information", 'errorStyle="stop"' in xml and 'errorStyle="warning"' in xml and 'errorStyle="information"' in xml)
    check("P6 XML: promptTitle/prompt und errorTitle/error", all(s in xml for s in ['promptTitle="Status wählen"', 'prompt="Bitte einen Status wählen."', 'errorTitle="Falscher Status"', 'error="Bitte Status aus der Liste wählen."', 'errorTitle="Warnung"', 'errorTitle="Hinweis"']))
    sqrefs = [e.attrib.get("sqref") for e in dvs]
    check("P6 XML: sqref für alle Bereiche", all(s in sqrefs for s in ["B2:B6", "B7:B8", "C2:C6", "D2:D5", "E2:E5", "F2:F5", "G2:G2", "H2:H3", "I2:I2", "K2:K2"]), sqrefs)
    # openpyxl-Gegenprüfung
    wb = load_workbook(xlsx_path)
    ws = wb.active
    dv_map = {}
    for d in ws.data_validations.dataValidation:
        dv_map[str(d.sqref)] = {
            "type": d.type, "operator": d.operator, "formula1": d.formula1, "formula2": d.formula2,
            "showDropDown": d.showDropDown, "showErrorMessage": d.showErrorMessage, "errorStyle": d.errorStyle,
            "promptTitle": d.promptTitle, "prompt": d.prompt, "errorTitle": d.errorTitle, "error": d.error,
        }
    REPORT["openpyxl"] = dv_map
    dl = dv_map.get("B2:B6", {})
    check("P6 openpyxl: Liste B2:B6 mit Formel, Meldungen, Stil Stopp", dl.get("type") == "list" and dl.get("formula1") == '"Offen,In Arbeit,Fertig"' and dl.get("promptTitle") == "Status wählen" and dl.get("prompt") == "Bitte einen Status wählen." and dl.get("errorTitle") == "Falscher Status" and dl.get("error") == "Bitte Status aus der Liste wählen." and dl.get("errorStyle") == "stop" and dl.get("showDropDown") in (False, None) and dl.get("showErrorMessage") in (True, None), dl)
    wh = dv_map.get("C2:C6", {})
    check("P6 openpyxl: Ganze Zahl C2:C6 zwischen 1 und 10", wh.get("type") == "whole" and wh.get("operator") == "between" and str(wh.get("formula1")) == "1" and str(wh.get("formula2")) == "10", wh)
    dc = dv_map.get("D2:D5", {}); tl = dv_map.get("E2:E5", {}); dt = dv_map.get("F2:F5", {}); cu = dv_map.get("G2", {}); wr = dv_map.get("H2:H3", {}); inf = dv_map.get("I2", {}); kk = dv_map.get("K2", {})
    check("P6 openpyxl: Dezimal, Textlänge, Datum, Eigene Formel", dc.get("type") == "decimal" and dc.get("operator") == "greaterThan" and str(dc.get("formula1")) == "2.5" and tl.get("type") == "textLength" and tl.get("operator") == "between" and dt.get("type") == "date" and dt.get("operator") == "between" and cu.get("type") == "custom" and str(cu.get("formula1")) == "LÄNGE(G2)<=5", [dc, tl, dt, cu])
    check("P6 openpyxl: Stile Warnung und Information", wr.get("errorStyle") == "warning" and inf.get("errorStyle") == "information" and wr.get("errorTitle") == "Warnung" and inf.get("errorTitle") == "Hinweis", [wr, inf])
    check("P6 openpyxl: Pfeil aus (showDropDown True) und Fehlerhinweis aus an K2", kk.get("showDropDown") is True and kk.get("showErrorMessage") is False, kk)
    check("P6 openpyxl: Bereichsquelle B7:B8", dv_map.get("B7:B8", {}).get("formula1") == "A2:A4" and dv_map.get("B7:B8", {}).get("type") == "list", dv_map.get("B7:B8", {}))
    b.close()

    # ==================================================================
    # C) Fremdimport: mit openpyxl erzeugte Datei
    # ==================================================================
    fpath = os.path.join(OUT, "p6-fremd.xlsx")
    fw = Workbook(); fs = fw.active; fs.title = "Fremd"
    fs["A1"] = "Import"; fs["C1"] = "Farbe"; fs["D1"] = "Zahl"; fs["E1"] = "Kurz"
    dv1 = DataValidation(type="list", formula1='"Rot,Gelb,Grün"', allow_blank=True, showDropDown=False, showErrorMessage=True,
                         promptTitle="Farbe", prompt="Bitte Farbe wählen.", errorTitle="Falsche Farbe", error="Nur Rot, Gelb oder Grün.", errorStyle="stop")
    fs.add_data_validation(dv1); dv1.add("C2:C10")
    dv2 = DataValidation(type="whole", operator="between", formula1="1", formula2="100", allow_blank=True, showErrorMessage=True,
                         errorTitle="Zahl 1 bis 100", error="Bitte eine ganze Zahl von 1 bis 100.", errorStyle="warning")
    fs.add_data_validation(dv2); dv2.add("D2:D5")
    dv3 = DataValidation(type="custom", formula1="LEN(E2)<=4", allow_blank=True, showErrorMessage=True,
                         errorTitle="Höchstens 4", error="Bitte höchstens 4 Zeichen.", errorStyle="information")
    fs.add_data_validation(dv3); dv3.add("E2:E5")
    fw.save(fpath)

    b2, ctx2, pg2, errs2 = launch(pw, 1280, 900); pg2.set_default_timeout(9000)
    home(pg2, base=BASE)
    pg2.wait_for_selector("#file-input", state="attached")
    pg2.set_input_files("#file-input", os.path.abspath(fpath))
    pg2.wait_for_selector("#app.view-calc", timeout=12000); pg2.wait_for_timeout(900)
    sel(pg2, 2, 3); open_dv(pg2)
    ff = dialog_fields(pg2)
    items_f = pg2.locator("#dv-dialog .cf-item").all_inner_texts()
    check("P6 Fremdimport: Regel C2:C10 wird mit Art, Liste, Meldungen und Stil angezeigt",
          ff["range"] == "C2:C10" and ff["kind"] == "list" and ff["list"] == "Rot;Gelb;Grün"
          and ff["prompt_title"] == "Farbe" and ff["prompt"] == "Bitte Farbe wählen."
          and ff["error_title"] == "Falsche Farbe" and ff["error"] == "Nur Rot, Gelb oder Grün."
          and ff["error_style"] == "stop" and ff["show_error"], [ff, len(items_f)])
    check("P6 Fremdimport: drei Regeln auf dem Blatt", len(items_f) == 3, items_f)
    pg2.screenshot(path=os.path.join(SHOTS, "p6-import-fremd.png"))
    close_dv(pg2)
    sel(pg2, 2, 3)
    check("P6 Fremdimport: Eingabemeldung und Pfeil an C2", "Farbe" in pg2.inner_text("#calc-dv-prompt") and pg2.locator(".calc-dv-btn").count() == 1)
    pg2.click(".calc-dv-btn"); pg2.wait_for_timeout(200)
    items_fp = pg2.locator(".calc-dv-panel .calc-dv-item").all_inner_texts()
    check("P6 Fremdimport: Auswahlliste zeigt Rot/Gelb/Grün", items_fp == ["Rot", "Gelb", "Grün"], items_fp)
    pg2.locator(".calc-dv-panel .calc-dv-item").nth(1).click(); pg2.wait_for_timeout(250)
    check("P6 Fremdimport: Auswahl setzt C2 auf „Gelb“", cell_val(pg2, 2, 3) == "Gelb", cell_val(pg2, 2, 3))
    # Warnung aus Fremddatei (D2:D5)
    sel(pg2, 2, 4); open_dv(pg2)
    fd = dialog_fields(pg2)
    check("P6 Fremdimport: Ganze Zahl D2:D5 zwischen 1 und 100, Stil Warnung", fd["range"] == "D2:D5" and fd["kind"] == "whole" and fd["op"] == "between" and fd["val1"] == "1" and fd["val2"] == "100" and fd["error_style"] == "warning", fd)
    close_dv(pg2)
    sel(pg2, 2, 4); type_enter(pg2, "200")
    t, txt, ok, cancel = modal_info(pg2)
    check("P6 Fremdimport: Warnung bei 200 aus Fremdregel", "Zahl 1 bis 100" in txt and ok and cancel, txt[:100])
    click_modal(pg2, "modal:confirm")
    check("P6 Fremdimport: Ja übernimmt 200", cell_val(pg2, 2, 4) == "200", cell_val(pg2, 2, 4))
    # Eigene Formel aus Fremddatei (E2:E5, Stil Information)
    sel(pg2, 2, 5); open_dv(pg2)
    fe = dialog_fields(pg2)
    check("P6 Fremdimport: Eigene Formel E2:E5 LEN(E2)<=4, Stil Information", fe["range"] == "E2:E5" and fe["kind"] == "custom" and fe["formula"].upper().replace(" ", "") in ("LEN(E2)<=4", "=LEN(E2)<=4") and fe["error_style"] == "information", fe)
    close_dv(pg2)
    sel(pg2, 2, 5); type_enter(pg2, "abcdef")
    t, txt, _, _ = modal_info(pg2)
    check("P6 Fremdimport: Information zeigt Hinweis bei zu langem Text", "Höchstens 4" in txt and "Bitte höchstens 4 Zeichen." in txt, txt[:100])
    click_modal(pg2, "modal:confirm")
    check("P6 Fremdimport: Information nimmt „abcdef“ an", cell_val(pg2, 2, 5) == "abcdef", cell_val(pg2, 2, 5))
    check("P6 Fremdimport: keine JS-/Konsolenfehler", len(errs2) == 0, errs2[:3])
    REPORT["fremd"] = {"datei": fpath, "bytes": os.path.getsize(fpath), "errors": list(errs2)}
    b2.close()

    # ==================================================================
    # D) Rundlauf: gespeicherte Datei in frischem Profil öffnen
    # ==================================================================
    b3, ctx3, pg3, errs3 = launch(pw, 1280, 900); pg3.set_default_timeout(9000)
    home(pg3, base=BASE)
    pg3.wait_for_selector("#file-input", state="attached")
    pg3.set_input_files("#file-input", os.path.abspath(xlsx_path))
    pg3.wait_for_selector("#app.view-calc", timeout=12000); pg3.wait_for_timeout(1000)
    check("P6 Rundlauf: B2 nach dem Öffnen „Offen“", cell_val(pg3, 2, 2) == "Offen", cell_val(pg3, 2, 2))
    sel(pg3, 2, 2)
    check("P6 Rundlauf: Eingabemeldung und Pfeil an B2 wieder da", "Status wählen" in pg3.inner_text("#calc-dv-prompt") and pg3.locator(".calc-dv-btn").count() == 1)
    open_dv(pg3)
    rf = dialog_fields(pg3)
    ritems = pg3.locator("#dv-dialog .cf-item").all_inner_texts()
    check("P6 Rundlauf: Regel B2:B6 vollständig (Liste, Meldungen, Stil) und 10 Regeln", rf["range"] == "B2:B6" and rf["kind"] == "list" and rf["list"] == "Offen;In Arbeit;Fertig" and rf["prompt_title"] == "Status wählen" and rf["prompt"] == "Bitte einen Status wählen." and rf["error_title"] == "Falscher Status" and rf["error"] == "Bitte Status aus der Liste wählen." and rf["error_style"] == "stop" and rf["arrow"] and rf["show_error"] and len(ritems) == 10, [rf, len(ritems)])
    close_dv(pg3)
    sel(pg3, 2, 2); pg3.click(".calc-dv-btn"); pg3.wait_for_timeout(200)
    rl = pg3.locator(".calc-dv-panel .calc-dv-item").all_inner_texts()
    check("P6 Rundlauf: Auswahlliste öffnet mit den drei Werten", rl == ["Offen", "In Arbeit", "Fertig"], rl)
    pg3.locator(".calc-dv-panel .calc-dv-item").nth(2).click(); pg3.wait_for_timeout(250)
    check("P6 Rundlauf: Auswahl setzt B2 auf „Fertig“", cell_val(pg3, 2, 2) == "Fertig", cell_val(pg3, 2, 2))
    type_enter(pg3, "Gesperrt")
    t, txt, ok, cancel = modal_info(pg3)
    check("P6 Rundlauf: Stopp lehnt „Gesperrt“ mit gespeicherter Meldung ab", "Falscher Status" in txt and "Bitte Status aus der Liste wählen." in txt and cell_val(pg3, 2, 2) == "Fertig", [txt[:100], cell_val(pg3, 2, 2)])
    click_modal(pg3, "modal:confirm")
    sel(pg3, 2, 3); type_enter(pg3, "99")
    t, txt, _, _ = modal_info(pg3)
    check("P6 Rundlauf: ganze Zahl C2 lehnt 99 ab", "Zahl 1–10" in txt and cell_val(pg3, 2, 3) == "5", [txt[:80], cell_val(pg3, 2, 3)])
    click_modal(pg3, "modal:confirm")
    sel(pg3, 2, 8); type_enter(pg3, "Eventuell")
    t, txt, ok, cancel = modal_info(pg3)
    check("P6 Rundlauf: Warnung H2 fragt nach, Ja übernimmt", "Warnung" in txt and ok and cancel, txt[:80])
    click_modal(pg3, "modal:confirm")
    check("P6 Rundlauf: H2 übernimmt „Eventuell“", cell_val(pg3, 2, 8) == "Eventuell", cell_val(pg3, 2, 8))
    # K2 ohne Pfeil / ohne Fehlerhinweis nach Rundlauf
    sel(pg3, 2, 11)
    k_arrow = pg3.locator(".calc-dv-btn").count()
    type_enter(pg3, "Z")
    t, txt, _, _ = modal_info(pg3)
    check("P6 Rundlauf: K2 ohne Pfeil und ohne Fehlerhinweis (Z wird angenommen)", k_arrow == 0 and cell_val(pg3, 2, 11) == "Z" and not txt, [k_arrow, cell_val(pg3, 2, 11), txt[:60]])
    pg3.screenshot(path=os.path.join(SHOTS, "p6-rundlauf.png"))
    check("P6 Rundlauf: keine JS-/Konsolenfehler", len(errs3) == 0, errs3[:3])
    REPORT["rundlauf"] = {"datei": xlsx_path, "errors": list(errs3)}
    b3.close()

    REPORT["results"] = [{"name": n, "ok": ok, "detail": str(d)[:300]} for n, ok, d in RESULTS]
    json.dump(REPORT, open(os.path.join(HERE, "p6-calc.json"), "w"), ensure_ascii=False, indent=1)
    summary("P6")
    ok = sum(1 for _, o, _ in RESULTS if o)
    print(f"P6 gesamt: {ok}/{len(RESULTS)}")
    print("SHOTS", sorted(os.listdir(SHOTS)))
