import sys, os
sys.path.insert(0, ".tmp")
from k_common import *
import docx as pydocx
from pypdf import PdfReader
import zipfile

PARA = ("Dieser Abschnitt gehört zur Gesamtprobe von StrudelOffice Writer. Er enthält genug Text, "
        "damit die Seiten automatisch umbrochen werden und die Kopfzeile, die Fußzeile und die "
        "Seitenzahlen auf jeder Seite erscheinen. Die Tabelle, das Bild und der Rahmen weiter unten "
        "bleiben dabei vollständig erhalten. ")

with sync_playwright() as p:
    b, ctx, pg, errs = launch(p)
    home(pg)
    open_view(pg, "writer")

    # 1) Import the document with frame, two columns, text box and shape
    pg.set_input_files("#file-input", os.path.abspath("testdata/j-writer.docx"))
    pg.wait_for_timeout(1200)
    t = toast(pg)
    check("W-Import Hinweis nennt Spalten/Rahmen/Textfeld/Form", all(k in t for k in ["Spalten", "Absatzrahmen", "Textfelder", "Formen"]), t)
    check("W-Import 2 Spalten sichtbar", pg.query_selector(".w-cols") is not None)
    check("W-Import Absatzrahmen sichtbar", pg.eval_on_selector_all(".w-p", "els => els.some(e => /border/.test(e.getAttribute('style')||''))"))
    check("W-Import Textfeld + Form sichtbar", pg.query_selector(".w-tbox") is not None and pg.query_selector(".w-shape") is not None)

    # 2) Rename the document
    pg.click(".tb-title")
    modal_input(pg, "Projektbericht 2026")
    check("W-Umbenennen Titel", pg.inner_text(".tb-title").strip() == "Projektbericht 2026", pg.inner_text(".tb-title"))

    # 3) Header, footer, page numbers
    pg.click('[data-action="writer:tab:layout"]')
    pg.click('[data-action="writer:header"]')
    modal_input(pg, "Projektbericht 2026 · Vertraulich")
    pg.click('[data-action="writer:tab:layout"]')
    pg.click('[data-action="writer:footer"]')
    modal_input(pg, "StrudelOffice · Gesamtprobe")
    pg.click('[data-action="writer:tab:layout"]')
    pg.click('[data-action="writer:page-numbers"]')
    pg.wait_for_timeout(300)
    check("W-Kopfzeile gesetzt", "Projektbericht 2026 · Vertraulich" in pg.inner_text(".w-hdr"), pg.eval_on_selector_all(".w-hdr", "els=>els.map(e=>e.innerText).slice(0,3)"))
    check("W-Fußzeile + Seitenzahl gesetzt", "StrudelOffice · Gesamtprobe" in pg.inner_text(".w-ftr"), pg.eval_on_selector_all(".w-ftr", "els=>els.map(e=>e.innerText).slice(0,3)"))

    # 4) Type many paragraphs at the end -> several pages
    pg.click('[data-action="writer:tab:start"]')
    pg.click(".w-p")
    pg.keyboard.press("Control+End")
    for i in range(26):
        pg.keyboard.press("Enter")
        pg.keyboard.insert_text(PARA)
    pg.wait_for_timeout(600)
    pages = pg.eval_on_selector_all(".w-sheet", "els => els.length")
    check("W-mehrere Seiten nach Tippen (>= 3)", pages >= 3, f"pages={pages} status={pg.inner_text('.statusbar')[:60]}")
    pg.screenshot(path=".tmp/k-probe/shot-writer-long.png")

    # 5) Table at the end, fill with Tab and Enter
    pg.keyboard.press("Control+End")
    pg.click('[data-action="writer:tab:insert"]')
    pg.click('[data-action="writer:table"]')
    modal_input(pg, "3 x 3")
    pg.wait_for_timeout(400)
    rows = pg.eval_on_selector_all(".w-table tr", "els => els.length")
    check("W-Tabelle 3x3 eingefügt", rows == 3, f"rows={rows} toast={toast(pg)}")
    if rows == 3:
        pg.query_selector_all(".w-table td")[0].click()
        pg.keyboard.insert_text("Position")
        pg.keyboard.press("Tab")
        pg.keyboard.insert_text("Menge")
        pg.keyboard.press("Tab")
        pg.keyboard.insert_text("Preis")
        pg.wait_for_timeout(300)
        cells = pg.eval_on_selector_all(".w-table td", "els => els.map(e => e.innerText.trim())")
        check("W-Tabelle: Tab springt in die nächste Zelle", cells[:3] == ["Position", "Menge", "Preis"], cells[:6])
        # Enter moves down in the same column (caret is in "Preis", column 2)
        pg.keyboard.press("Enter")
        pg.keyboard.insert_text("3")
        pg.wait_for_timeout(300)
        cells = pg.eval_on_selector_all(".w-table td", "els => els.map(e => e.innerText.trim())")
        check("W-Tabelle: Enter springt eine Zeile tiefer (gleiche Spalte)", cells[3:6] == ["", "", "3"], cells[:9])
        # Tab from the last cell adds a new row
        pg.keyboard.press("Tab")
        pg.keyboard.insert_text("Neu")
        pg.keyboard.press("Tab")
        pg.keyboard.insert_text("Ende")
        pg.wait_for_timeout(300)
        rows2 = pg.eval_on_selector_all(".w-table tr", "els => els.length")
        cells = pg.eval_on_selector_all(".w-table td", "els => els.map(e => e.innerText.trim())")
        check("W-Tabelle: Tab in letzter Zelle hängt eine Zeile an", rows2 == 4 and cells == ["Position", "Menge", "Preis", "", "", "3", "Neu", "Ende", ""], f"rows={rows2} cells={cells}")

    # 6) Image at the end
    pg.keyboard.press("Control+End")
    pg.set_input_files("#image-input", os.path.abspath(".tmp/k-probe/probe-bild.png"))
    pg.wait_for_timeout(800)
    imgs = pg.eval_on_selector_all(".w-img", "els => els.length")
    check("W-Bild eingefügt", imgs == 1, f"imgs={imgs} toast={toast(pg)}")
    pg.wait_for_timeout(300)
    pages = pg.eval_on_selector_all(".w-sheet", "els => els.length")
    bdr = pg.eval_on_selector_all(".w-p", "els => els.some(e => /border/.test(e.getAttribute('style')||''))")
    check("W-Absatzrahmen bleibt nach Bild/Text erhalten", bdr, "Rahmen fehlt im DOM")
    pg.screenshot(path=".tmp/k-probe/shot-writer-probe.png")

    # 7) Save as .docx (Ctrl+S)
    saved = save_download(pg)
    check("W-Speichern Download .docx", saved.endswith(".docx") and os.path.getsize(saved) > 5000, saved)
    d = pydocx.Document(saved)
    n_par = len(d.paragraphs)
    n_tables = len(d.tables)
    n_imgs = len(d.inline_shapes)
    hdr = d.sections[0].header.paragraphs[0].text if d.sections[0].header.paragraphs else ""
    ftxt = " ".join(x.text for x in d.sections[0].footer.paragraphs)
    xml = d.element.xml
    z = zipfile.ZipFile(saved)
    allxml = "".join(z.read(n).decode() for n in z.namelist() if n.startswith("word/") and n.endswith(".xml"))
    check("W-DOCX: Absätze >= 22", n_par >= 22, n_par)
    check("W-DOCX: Kopfzeile", "Projektbericht 2026 · Vertraulich" in hdr, hdr)
    check("W-DOCX: Fußzeile", "StrudelOffice" in ftxt, ftxt)
    check("W-DOCX: Seitenzahl-Feld im Fußbereich", "PAGE" in allxml, "")
    check("W-DOCX: Tabelle 4x3 mit Text", n_tables == 1 and len(d.tables[0].rows) == 4 and [d.tables[0].cell(1, c).text for c in range(3)] == ["Position", "Menge", "Preis"] and d.tables[0].cell(2, 2).text == "3" and d.tables[0].cell(3, 0).text == "Neu" and d.tables[0].cell(3, 1).text == "Ende",
          f"tables={n_tables} rows={[len(x.rows) for x in d.tables]} cells={[[c.text for c in r.cells] for r in d.tables[0].rows] if n_tables else None}")
    check("W-DOCX: Bild", n_imgs == 1, n_imgs)
    check("W-DOCX: zwei Spalten (w:cols num=2)", 'w:num="2"' in xml, "")
    check("W-DOCX: Absatzrahmen (w:pBdr)", "w:pBdr" in xml, "")
    check("W-DOCX: Textfeld (txbxContent) + Form (prst)", "txbxContent" in xml and "prst=" in xml, "")
    print("  docx info:", n_par, "paras,", n_tables, "tables,", n_imgs, "images, pages in app:", pages, ", size", os.path.getsize(saved))

    # 8) Print preview + PDF of the long document
    pg.keyboard.press("Control+p")
    pg.wait_for_selector(".print-preview", timeout=5000)
    pp_pages = pg.eval_on_selector_all(".pr-page, .pr-writer .w-sheet", "els => els.length")
    sub = pg.inner_text(".pp-sub")
    check("W-Druckvorschau Seiten == Dokumentseiten", pp_pages == pages and pp_pages >= 4, f"pr={pp_pages} doc={pages} sub={sub}")
    pg.evaluate("() => { window.__printed = 0; window.print = function(){ window.__printed++; }; }")
    pg.click('[data-action="print:go"]')
    pg.wait_for_timeout(200)
    check("W-Drucken ruft Druckdialog genau 1x", pg.evaluate("window.__printed") == 1, pg.evaluate("window.__printed"))
    pg.emulate_media(media="print")
    pdf_path = ".tmp/k-probe/probe-writer.pdf"
    pg.pdf(path=pdf_path, format="A4", print_background=True, prefer_css_page_size=True)
    pg.emulate_media(media="screen")
    pg.keyboard.press("Escape")
    pg.wait_for_timeout(300)
    check("W-Druckvorschau mit Esc geschlossen", pg.query_selector(".print-preview") is None)
    rd = PdfReader(pdf_path)
    text_pages = [pgx.extract_text() or "" for pgx in rd.pages]
    check("W-PDF: Seiten == Vorschau", len(rd.pages) == pp_pages, f"pdf={len(rd.pages)} preview={pp_pages}")
    check("W-PDF: Kopfzeile auf Seite 1 und letzter Seite", "Vertraulich" in text_pages[0] and "Vertraulich" in text_pages[-1], text_pages[0][:80].replace("\n"," "))
    check("W-PDF: Abschnittstext + Tabelle + Bild vorhanden", any("Dieser Abschnitt gehört" in t for t in text_pages) and any("Position" in t and "Menge" in t and "Ende" in t for t in text_pages) and any("Neu" in t for t in text_pages), "")
    check("W-PDF: keine Oberflächentexte", all("Druckvorschau" not in t and "Als PDF speichern" not in t for t in text_pages), "")
    pg.screenshot(path=".tmp/k-probe/shot-writer-print.png")

    # 9) Reopen the exported file in a fresh page
    pg2 = ctx.new_page()
    errs2 = []
    pg2.on("pageerror", lambda e: errs2.append(str(e)))
    home(pg2)
    open_view(pg2, "writer")
    pg2.set_input_files("#file-input", saved)
    pg2.wait_for_timeout(1500)
    t2 = toast(pg2)
    check("W-Neu öffnen: kein Fehlerdialog", pg2.query_selector(".modal") is None, t2)
    pages2 = pg2.eval_on_selector_all(".w-sheet", "els => els.length")
    check("W-Neu öffnen: Seitenzahl gleich", pages2 == pages, f"reopen={pages2} vorher={pages}")
    check("W-Neu öffnen: Titel", pg2.inner_text(".tb-title").strip() == "Projektbericht 2026", pg2.inner_text(".tb-title"))
    check("W-Neu öffnen: Tabelle, Bild, Textfeld, Form, 2 Spalten",
          pg2.query_selector(".w-table") is not None and pg2.query_selector(".w-img") is not None and pg2.query_selector(".w-tbox") is not None and pg2.query_selector(".w-shape") is not None and pg2.query_selector(".w-cols") is not None,
          pg2.evaluate("({t:!!document.querySelector('.w-table'),i:!!document.querySelector('.w-img'),tb:!!document.querySelector('.w-tbox'),s:!!document.querySelector('.w-shape'),c:!!document.querySelector('.w-cols')})"))
    check("W-Neu öffnen: Kopfzeile", "Vertraulich" in pg2.inner_text(".w-hdr"))
    check("W-Neu öffnen: Absatzrahmen sichtbar", pg2.eval_on_selector_all(".w-p", "els => els.some(e => /border/.test(e.getAttribute('style')||''))"))
    check("W-Neu öffnen: Tabellentext", "Position" in pg2.inner_text(".w-table") and "Neu" in pg2.inner_text(".w-table") if pg2.query_selector(".w-table") else False)
    pg2.screenshot(path=".tmp/k-probe/shot-writer-reopen.png")
    print("errors:", errs, errs2)
    b.close()
    summary("Writer")
