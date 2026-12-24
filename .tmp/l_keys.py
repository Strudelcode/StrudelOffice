import sys, os, re
sys.path.insert(0, ".tmp")
from k_common import *

PROBE = ".tmp/k-probe"

with sync_playwright() as p:
    # ---------------------------------------------------------------- Writer
    b, ctx, pg, errs = launch(p)
    home(pg); open_view(pg, "writer"); pg.wait_for_timeout(300)
    pg.click(".w-p"); pg.wait_for_timeout(150)
    # Strg+H öffnet die Suchleiste
    pg.keyboard.press("Control+h"); pg.wait_for_timeout(350)
    fh = pg.locator("#w-find").count() == 1 and pg.evaluate("() => document.activeElement.id") == "w-find-input"
    check("W-Strg+H öffnet Suchen und Ersetzen, Schreibzeiger im Suchfeld", fh, pg.locator("#w-find").count())
    # Tippen, Enter, Enter
    pg.keyboard.type("Dokument", delay=15); pg.wait_for_timeout(150)
    pg.keyboard.press("Enter"); pg.wait_for_timeout(350)
    i1 = pg.inner_text("#w-find-info")
    h1 = pg.evaluate("() => !!(window.CSS && CSS.highlights && CSS.highlights.has('so-find'))")
    pg.keyboard.press("Enter"); pg.wait_for_timeout(350)
    i2 = pg.inner_text("#w-find-info")
    pg.keyboard.press("Shift+Enter"); pg.wait_for_timeout(350)
    i3 = pg.inner_text("#w-find-info")
    check("W-Suche: Enter sucht vorwärts, Umschalt+Enter rückwärts, Treffer markiert", re.match(r"Treffer 1 von \d+", i1) is not None and h1 and i2 != i1 and "Treffer 1 von" in i3, [i1, i2, i3, h1])
    # Tab in das Ersetzen-Feld, tippen, Enter im Ersetzen-Feld sucht weiter (kein Einfügen)
    words0 = pg.inner_text("#sb-writer-left")
    pg.focus("#w-replace-input"); pg.keyboard.type("Urkunde", delay=15); pg.wait_for_timeout(100)
    pg.keyboard.press("Enter"); pg.wait_for_timeout(350)
    i4 = pg.inner_text("#w-find-info")
    words1 = pg.inner_text("#sb-writer-left")
    check("W-Ersetzen-Feld: Enter sucht weiter und fügt keinen Text ein", words0 == words1 and i4.startswith("Treffer"), [words0, words1, i4])
    # Esc schließt, Fokus im Dokument
    pg.keyboard.press("Escape"); pg.wait_for_timeout(300)
    ae = pg.evaluate("() => document.activeElement.id")
    check("W-Esc schließt die Suchleiste, Schreibzeiger im Dokument", pg.locator("#w-find").count() == 0 and ae == "w-page", [pg.locator("#w-find").count(), ae])
    # Strg+F öffnet die eigene Leiste
    pg.keyboard.press("Control+f"); pg.wait_for_timeout(350)
    check("W-Strg+F öffnet die eigene Suchleiste (Seitensuche wird nicht benötigt)", pg.locator("#w-find").count() == 1 and pg.evaluate("() => document.activeElement.id") == "w-find-input", pg.locator("#w-find").count())
    # Strg+S / Strg+O / Esc auch aus dem Suchfeld heraus
    pg.focus("#w-find-input")
    pg.keyboard.press("Control+a"); pg.keyboard.press("Backspace"); pg.wait_for_timeout(120)
    try:
        pth = save_download(pg, "Control+s"); ok_s = os.path.exists(pth) and os.path.getsize(pth) > 1000
    except Exception as e:
        ok_s = False
    pg.wait_for_timeout(250)
    check("W-Strg+S speichert auch bei Fokus im Suchfeld, Leiste bleibt offen", ok_s and pg.locator("#w-find").count() == 1, ok_s)
    pg.keyboard.press("Escape"); pg.wait_for_timeout(250)
    # Ohne Treffer: Hinweis, kein Absturz
    pg.keyboard.press("Control+h"); pg.wait_for_timeout(300)
    pg.keyboard.type("xyzgibtesnicht", delay=10); pg.keyboard.press("Enter"); pg.wait_for_timeout(350)
    i5 = pg.inner_text("#w-find-info")
    check("W-Suche ohne Treffer: '0 Treffer' und Hinweis", i5 == "0 Treffer" and "nicht gefunden" in toast(pg), [i5, toast(pg)])
    pg.keyboard.press("Escape"); pg.wait_for_timeout(250)
    # Normaler Textfluss wieder da: Tippen landet im Dokument
    pg.click(".w-p"); pg.keyboard.press("Control+End"); pg.wait_for_timeout(120)
    pg.keyboard.type("Zusatz", delay=15); pg.wait_for_timeout(250)
    t = pg.evaluate("() => document.querySelector('#w-page').innerText")
    check("W-Nach dem Schließen: Tippen landet wieder im Dokument", "Zusatz" in t, t[-40:])
    print("errors writer:", errs)
    summary("Tastatur L Writer"); RESULTS.clear(); b.close()

    # ---------------------------------------------------------------- Calc
    b, ctx, pg, errs = launch(p)
    home(pg); open_view(pg, "calc"); pg.wait_for_timeout(500)
    pg.click('[data-action="calc:cell:4:2"]'); pg.wait_for_timeout(100)
    pg.keyboard.press("Shift+ArrowDown"); pg.keyboard.press("Shift+ArrowDown"); pg.wait_for_timeout(100)
    pg.click('[data-action="calc:cf"]'); pg.wait_for_timeout(400)
    opened = pg.locator("#cf-dialog").count() == 1
    # Enter im Wertefeld mit leerem Wert: freundlicher Hinweis, Dialog bleibt offen
    pg.focus("#cf-val"); pg.keyboard.press("Enter"); pg.wait_for_timeout(350)
    t_enter = toast(pg)
    still = pg.locator("#cf-dialog").count() == 1 and pg.locator("#cf-dialog .cf-item").count() == 0
    check("C-CF: Enter im leeren Wertefeld erklärt den Fehler, Dialog bleibt offen", opened and still and "Vergleichswert" in t_enter, [opened, still, t_enter])
    # Werte tippen + Enter legt die Regel an
    pg.fill("#cf-val", "15000"); pg.focus("#cf-val"); pg.keyboard.press("Enter"); pg.wait_for_timeout(450)
    made = pg.locator("#cf-dialog .cf-item").count() == 1 and "hinzugefügt" in toast(pg)
    check("C-CF: Enter im Wertefeld legt die Regel an", made, [pg.locator("#cf-dialog .cf-item").count(), toast(pg)])
    # Esc im Select schließt den Dialog
    pg.focus("#cf-kind"); pg.keyboard.press("Escape"); pg.wait_for_timeout(350)
    bg_esc = pg.evaluate("() => getComputedStyle(document.querySelector('[data-action=\"calc:cell:5:2\"]')).backgroundColor")
    check("C-CF: Esc schließt den Dialog, Zellen bleiben gefärbt", pg.locator("#cf-dialog").count() == 0 and bg_esc == "rgb(255, 230, 153)", [pg.locator("#cf-dialog").count(), bg_esc])
    # Strg+Z nimmt die Regel zurück
    pg.click('[data-action="calc:cell:1:1"]'); pg.wait_for_timeout(100)
    bg_after = pg.evaluate("() => getComputedStyle(document.querySelector('[data-action=\"calc:cell:5:2\"]')).backgroundColor")
    pg.keyboard.press("Control+z"); pg.wait_for_timeout(400)
    bg_undo = pg.evaluate("() => getComputedStyle(document.querySelector('[data-action=\"calc:cell:5:2\"]')).backgroundColor")
    check("C-CF: Strg+Z nimmt die neue Regel zurück (Füllung weg)", bg_after != bg_undo and bg_after != "rgb(255, 255, 255)", [bg_after, bg_undo])
    pg.keyboard.press("Control+y"); pg.wait_for_timeout(400)
    bg_redo = pg.evaluate("() => getComputedStyle(document.querySelector('[data-action=\"calc:cell:5:2\"]')).backgroundColor")
    check("C-CF: Strg+Y stellt die Regel wieder her", bg_redo == bg_after, [bg_after, bg_redo])
    # Alt+F1? nein – F2 bearbeitet weiterhin Zellen
    print("errors calc:", errs)
    summary("Tastatur L Calc"); RESULTS.clear(); b.close()

    # ---------------------------------------------------------------- Slides
    b, ctx, pg, errs = launch(p)
    home(pg); open_view(pg, "slides"); pg.wait_for_timeout(450)
    pg.click('[data-action="slides:shape:rect"]'); pg.wait_for_timeout(300)
    n0 = pg.locator("#sl-canvas .sl-obj").count()
    pg.keyboard.press("Control+c"); pg.wait_for_timeout(200)
    pg.keyboard.press("Control+v"); pg.wait_for_timeout(300)
    n1 = pg.locator("#sl-canvas .sl-obj").count()
    pg.keyboard.press("Control+d"); pg.wait_for_timeout(300)
    n2 = pg.locator("#sl-canvas .sl-obj").count()
    check("S-Strg+C / Strg+V / Strg+D weiterhin vorhanden", n1 == n0 + 1 and n2 == n1 + 1, [n0, n1, n2])
    # Zoom per Tastatur? + / − in der Statuszeile sind Knöpfe; Tab-Reihenfolge prüfen: Regler ist fokussierbar
    zr = pg.evaluate("() => { const z = document.querySelector('#sb-zoom'); return z ? {disabled: z.disabled, tab: z.tabIndex >= 0, min: z.min, max: z.max, step: z.step, aria: z.getAttribute('aria-label')} : null; }")
    check("S-Zoomregler: per Tastatur bedienbar (Bereich 50–200 %, Schritt 10)", zr is not None and not zr["disabled"] and zr["tab"] and zr["min"] == "50" and zr["max"] == "200" and zr["step"] == "10" and zr["aria"], zr)
    pg.focus("#sb-zoom")
    for _ in range(3):
        pg.keyboard.press("ArrowRight"); pg.wait_for_timeout(120)
    z1 = pg.inner_text("#sb-zoom-val"); zv = pg.input_value("#sb-zoom")
    check("S-Zoomregler: Pfeiltasten rechts vergrößern (130 %)", zv == "130" and z1 != "0 %", [zv, z1])
    pg.keyboard.press("Home"); pg.wait_for_timeout(200)
    z2 = pg.input_value("#sb-zoom")
    pg.keyboard.press("End"); pg.wait_for_timeout(200)
    z3 = pg.input_value("#sb-zoom")
    check("S-Zoomregler: Pos1 = 50 %, Ende = 200 %", z2 == "50" and z3 == "200", [z2, z3])
    for _ in range(10):
        pg.click('[data-action="slides:zoom-out"]'); pg.wait_for_timeout(50)
    pg.wait_for_timeout(200)
    check("S-Zoom: zurück auf 100 %", pg.input_value("#sb-zoom") == "100", pg.input_value("#sb-zoom"))
    # Tab-Falle: Fokus bleibt nach Umschalten der Seitenleiste bedienbar
    pg.focus(".sl-props-toggle"); pg.keyboard.press("Enter"); pg.wait_for_timeout(350)
    c1 = pg.evaluate("() => document.querySelector('.sl-props-chev').textContent")
    pg.focus(".sl-props-toggle"); pg.keyboard.press("Enter"); pg.wait_for_timeout(350)
    c2 = pg.evaluate("() => document.querySelector('.sl-props-chev').textContent")
    check("S-Seitenleiste: Knopf mit Enter bedienbar (zu und wieder auf)", c1 == "‹" and c2 == "›", [c1, c2])
    print("errors slides:", errs)
    summary("Tastatur L Slides"); RESULTS.clear(); b.close()
