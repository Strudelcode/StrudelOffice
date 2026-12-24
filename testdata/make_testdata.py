#!/usr/bin/env python3
"""Erzeugt die Testdateien für den Import in StrudelOffice.

Aufruf:  python3 testdata/make_testdata.py
Benötigt: python-docx, openpyxl, python-pptx (pip install python-docx openpyxl python-pptx)
"""
import datetime as dt
import io
import os
import struct
import zlib

HERE = os.path.dirname(os.path.abspath(__file__))


def make_png(width=320, height=160):
    """Kleines PNG (blauer Balken auf hellem Grund) ohne zusätzliche Bibliotheken."""
    rows = []
    for y in range(height):
        row = bytearray([0])
        for x in range(width):
            if 30 <= y < height - 30 and 20 <= x < width - 20:
                if (x // 20) % 2 == 0:
                    row += bytes((43, 87, 154))
                else:
                    row += bytes((219, 229, 244))
            else:
                row += bytes((255, 255, 255))
        rows.append(bytes(row))
    raw = b"".join(rows)

    def chunk(tag, data):
        c = struct.pack(">I", len(data)) + tag + data
        return c + struct.pack(">I", zlib.crc32(tag + data) & 0xFFFFFFFF)

    png = b"\x89PNG\r\n\x1a\n"
    png += chunk(b"IHDR", struct.pack(">IIBBBBB", width, height, 8, 2, 0, 0, 0))
    png += chunk(b"IDAT", zlib.compress(raw, 9))
    png += chunk(b"IEND", b"")
    return png


def write(name, data):
    path = os.path.join(HERE, name)
    with open(path, "wb") as f:
        f.write(data)
    print(f"{name}: {len(data)} Bytes")


# ---------------------------------------------------------------------------
# Writer (.docx)
# ---------------------------------------------------------------------------
def make_docx():
    from docx import Document
    from docx.enum.text import WD_ALIGN_PARAGRAPH
    from docx.oxml import OxmlElement
    from docx.oxml.ns import qn
    from docx.shared import Inches, Pt, RGBColor

    png_path = os.path.join(HERE, "_bild.png")
    with open(png_path, "wb") as f:
        f.write(make_png())

    def add_footer_page_number(section, prefix="Seite "):
        p = section.footer.paragraphs[0]
        p.alignment = WD_ALIGN_PARAGRAPH.CENTER
        p.add_run(prefix)
        fld = OxmlElement("w:fldSimple")
        fld.set(qn("w:instr"), "PAGE")
        r = OxmlElement("w:r")
        t = OxmlElement("w:t")
        t.text = "1"
        r.append(t)
        fld.append(r)
        p._p.append(fld)

    # --- kleine Datei mit bekannten Inhalten für die Tests ---
    doc = Document()
    section = doc.sections[0]
    section.header.paragraphs[0].text = "StrudelOffice Testbericht"
    add_footer_page_number(section)
    core = doc.core_properties
    core.title = "Import-Basis"
    core.author = "StrudelOffice"

    doc.add_heading("Import-Basis", level=1)
    p = doc.add_paragraph()
    r = p.add_run("Fett")
    r.bold = True
    p.add_run(" und ")
    r = p.add_run("kursiv")
    r.italic = True
    p.add_run(", ")
    r = p.add_run("unterstrichen")
    r.underline = True
    p.add_run(" sowie ")
    r = p.add_run("groß und bunt")
    r.font.size = Pt(16)
    r.font.name = "Arial"
    r.font.color.rgb = RGBColor(0xC0, 0x00, 0x00)
    p.add_run(".")
    doc.add_heading("Abschnitt zwei", level=2)
    p = doc.add_paragraph("Dieser Absatz ist zentriert.")
    p.alignment = WD_ALIGN_PARAGRAPH.CENTER
    p = doc.add_paragraph("Dieser Absatz ist rechtsbündig.")
    p.alignment = WD_ALIGN_PARAGRAPH.RIGHT
    p = doc.add_paragraph()
    p.alignment = WD_ALIGN_PARAGRAPH.JUSTIFY
    p.add_run("Ein Blocksatz-Absatz mit genug Text, damit die Zeile umbricht und der Blocksatz sichtbar wird. " * 3)
    doc.add_paragraph("Erster Punkt", style="List Bullet")
    doc.add_paragraph("Zweiter Punkt", style="List Bullet")
    doc.add_paragraph("Erster Schritt", style="List Number")
    doc.add_paragraph("Zweiter Schritt", style="List Number")
    tbl = doc.add_table(rows=3, cols=3)
    tbl.style = "Table Grid"
    for i, row in enumerate([["Monat", "Umsatz", "Gewinn"], ["Jan", "120", "30"], ["Feb", "150", "40"]]):
        for j, val in enumerate(row):
            cell = tbl.cell(i, j)
            cell.text = ""
            run = cell.paragraphs[0].add_run(val)
            if i == 0:
                run.bold = True
    doc.add_paragraph("Nach der Tabelle folgt ein Bild:")
    doc.add_picture(png_path, width=Inches(2.2))
    doc.add_paragraph("Text nach dem Bild.")
    # Seitenumbruch: davor und danach Text
    doc.add_paragraph().add_run().add_break(__import__("docx").enum.text.WD_BREAK.PAGE)
    doc.add_paragraph("Text auf Seite zwei des Basisdokuments.")
    buf = io.BytesIO()
    doc.save(buf)
    write("import-basis.docx", buf.getvalue())

    # --- typische Datei: etwa 20 Seiten ---
    doc = Document()
    section = doc.sections[0]
    section.header.paragraphs[0].text = "Projekt Strudel – Quartalsbericht"
    add_footer_page_number(section)
    doc.core_properties.title = "Quartalsbericht"
    doc.add_heading("Quartalsbericht Strudel", level=1)
    doc.add_paragraph(
        "Dieser Bericht beschreibt den Verlauf des Quartals mit Zahlen, Tabellen und Bildern. "
        "Er dient als typische Datei für die Messung der Importzeit in StrudelOffice."
    )
    for chapter in range(1, 15):
        doc.add_heading(f"{chapter}. Kapitel: Ergebnisse und Einordnung", level=1)
        for para in range(3):
            p = doc.add_paragraph()
            p.add_run("Im ").font.size = Pt(11)
            r = p.add_run(f"Kapitel {chapter}")
            r.bold = True
            p.add_run(
                f", Absatz {para + 1}: Die Auswertung zeigt eine stabile Entwicklung über die Wochen. "
                "Die Abweichungen liegen im üblichen Rahmen und wurden mit der Fachabteilung abgestimmt. "
                "Besonders die Bereiche Vertrieb und Service tragen zum Ergebnis bei. "
            )
            r = p.add_run("Hinweis: ")
            r.italic = True
            r.font.color.rgb = RGBColor(0x2B, 0x57, 0x9A)
            p.add_run("Alle Zahlen sind vorläufig und gerundet.")
        doc.add_paragraph(f"Punkt {chapter}.1 zur Planung", style="List Bullet")
        doc.add_paragraph(f"Punkt {chapter}.2 zur Umsetzung", style="List Bullet")
        if chapter % 3 == 1:
            tbl = doc.add_table(rows=5, cols=4)
            tbl.style = "Table Grid"
            for i in range(5):
                for j in range(4):
                    run = tbl.cell(i, j).paragraphs[0].add_run(f"W{chapter}-{i}-{j}" if i else f"Spalte {j + 1}")
                    if i == 0:
                        run.bold = True
        if chapter % 4 == 2:
            doc.add_picture(png_path, width=Inches(2.0))
        if chapter % 3 == 0:
            doc.add_page_break()
    buf = io.BytesIO()
    doc.save(buf)
    write("typisch-20-seiten.docx", buf.getvalue())
    os.remove(png_path)


# ---------------------------------------------------------------------------
# Calc (.xlsx)
# ---------------------------------------------------------------------------
def make_xlsx():
    from openpyxl import Workbook
    from openpyxl.styles import Alignment, Border, Font, PatternFill, Side
    from openpyxl.utils import get_column_letter

    thin = Side(style="thin", color="2B579A")
    border = Border(left=thin, right=thin, top=thin, bottom=thin)

    # --- kleine Datei mit bekannten Inhalten ---
    wb = Workbook()
    ws = wb.active
    ws.title = "Umsatz"
    ws["A1"] = "Umsatzübersicht"
    ws.merge_cells("A1:D1")
    ws["A1"].font = Font(bold=True, size=14, color="FFFFFF", name="Arial")
    ws["A1"].fill = PatternFill("solid", fgColor="2B579A")
    ws["A1"].alignment = Alignment(horizontal="center")
    headers = ["Monat", "Umsatz", "Kosten", "Marge"]
    for j, h in enumerate(headers, start=1):
        c = ws.cell(row=2, column=j, value=h)
        c.font = Font(bold=True)
        c.fill = PatternFill("solid", fgColor="DBE5F4")
        c.border = border
    ws["A3"] = dt.date(2025, 1, 15)
    ws["B3"] = 12450.5
    ws["C3"] = 8100
    ws["D3"] = "=B3/C3"
    ws["A4"] = dt.date(2025, 2, 15)
    ws["B4"] = 15230
    ws["C4"] = 9200
    ws["D4"] = "=B4/C4"
    ws["A5"] = dt.date(2025, 3, 15)
    ws["B5"] = 18640
    ws["C5"] = 10450
    ws["D5"] = "=B5/C5"
    ws["A6"] = "Gesamt"
    ws["A6"].font = Font(bold=True)
    ws["B6"] = "=SUM(B3:B5)"
    ws["B6"].number_format = "#,##0.00 €"
    ws["B6"].font = Font(bold=True)
    ws["C6"] = "=SUM(C3:C5)"
    ws["C6"].number_format = "#,##0.00 €"
    ws["D6"] = "=AVERAGE(D3:D5)"
    ws["D6"].number_format = "0.0%"
    for r in (3, 4, 5, 6):
        ws.cell(row=r, column=3).number_format = "#,##0.00 €"
        ws.cell(row=r, column=4).number_format = "0.0%"
        ws.cell(row=r, column=2).border = border
    for r in (3, 4, 5):
        ws.cell(row=r, column=1).number_format = "DD.MM.YYYY"
    ws.column_dimensions["A"].width = 22
    ws.column_dimensions["B"].width = 16
    ws.column_dimensions["D"].width = 12
    ws["A8"] = "Notiz: Zahlen aus dem Testsatz."
    ws["A8"].font = Font(italic=True, color="C00000")

    ws2 = wb.create_sheet("Notizen")
    ws2["A1"] = "Thema"
    ws2["B1"] = "Wert"
    ws2["A2"] = "Prüfung"
    ws2["B2"] = "bestanden"
    ws2["A3"] = "Anzahl"
    ws2["B3"] = 7
    wb.save(os.path.join(HERE, "import-basis.xlsx"))
    print("import-basis.xlsx")

    # --- typische Datei: 5.000 befüllte Zellen ---
    wb = Workbook()
    ws = wb.active
    ws.title = "Daten"
    ws["A1"] = "Verkaufsdaten"
    ws.merge_cells("A1:H1")
    ws["A1"].font = Font(bold=True, size=14)
    cols = ["Datum", "Region", "Artikel", "Menge", "Preis", "Umsatz", "Kosten", "Gewinn"]
    for j, h in enumerate(cols, start=1):
        c = ws.cell(row=2, column=j, value=h)
        c.font = Font(bold=True, color="FFFFFF")
        c.fill = PatternFill("solid", fgColor="2B579A")
        c.border = border
        ws.column_dimensions[get_column_letter(j)].width = 14
    regions = ["Nord", "Süd", "Ost", "West", "Mitte"]
    for i in range(625):  # 625 Zeilen x 8 Spalten = 5.000 Zellen
        r = 3 + i
        ws.cell(row=r, column=1, value=dt.date(2025, 1, 1) + dt.timedelta(days=i % 365)).number_format = "DD.MM.YYYY"
        ws.cell(row=r, column=2, value=regions[i % 5])
        ws.cell(row=r, column=3, value=f"Artikel {i % 40 + 1:02d}")
        ws.cell(row=r, column=4, value=(i * 7) % 50 + 1)
        ws.cell(row=r, column=5, value=round(9.5 + (i % 23) * 1.25, 2)).number_format = "#,##0.00 €"
        ws.cell(row=r, column=6, value=f"=D{r}*E{r}").number_format = "#,##0.00 €"
        ws.cell(row=r, column=7, value=f"=ROUND(F{r}*0.62,2)").number_format = "#,##0.00 €"
        ws.cell(row=r, column=8, value=f"=F{r}-G{r}").number_format = "#,##0.00 €"
    ws.freeze_panes = "A3"
    ws2 = wb.create_sheet("Übersicht")
    ws2["A1"] = "Summe Umsatz"
    ws2["B1"] = "=SUM(Daten!F3:F627)"
    ws2["A2"] = "Zeilen"
    ws2["B2"] = 625
    wb.save(os.path.join(HERE, "typisch-5000-zellen.xlsx"))
    print("typisch-5000-zellen.xlsx")


# ---------------------------------------------------------------------------
# Slides (.pptx)
# ---------------------------------------------------------------------------
def make_pptx():
    from pptx import Presentation
    from pptx.dml.color import RGBColor
    from pptx.enum.shapes import MSO_SHAPE
    from pptx.enum.text import PP_ALIGN
    from pptx.util import Inches, Pt

    png_path = os.path.join(HERE, "_bild.png")
    with open(png_path, "wb") as f:
        f.write(make_png())

    def new_prs():
        prs = Presentation()
        prs.slide_width = Inches(13.333)
        prs.slide_height = Inches(7.5)
        return prs

    # --- kleine Datei mit bekannten Inhalten ---
    prs = new_prs()
    s1 = prs.slides.add_slide(prs.slide_layouts[0])
    s1.shapes.title.text = "Import-Basis"
    s1.placeholders[1].text = "Folien aus einer fremden Datei"
    s2 = prs.slides.add_slide(prs.slide_layouts[1])
    s2.shapes.title.text = "Erste Folie"
    tf = s2.placeholders[1].text_frame
    tf.text = "Erster Punkt"
    for line in ["Zweiter Punkt", "Dritter Punkt"]:
        tf.add_paragraph().text = line
    s2.notes_slide.notes_text_frame.text = "Notiz zur ersten Folie: ruhig sprechen."
    for shp in s2.shapes:
        if shp.has_text_frame:
            for p in shp.text_frame.paragraphs:
                for r in p.runs:
                    r.font.size = Pt(28 if shp == s2.shapes.title else 20)
    box = s2.shapes.add_shape(MSO_SHAPE.RECTANGLE, Inches(10.6), Inches(0.5), Inches(2.0), Inches(1.0))
    box.fill.solid()
    box.fill.fore_color.rgb = RGBColor(0x2B, 0x57, 0x9A)
    box.line.color.rgb = RGBColor(0x1F, 0x3B, 0x6B)
    box.text_frame.text = ""
    s3 = prs.slides.add_slide(prs.slide_layouts[6])
    tb = s3.shapes.add_textbox(Inches(1.0), Inches(1.0), Inches(6.0), Inches(1.2))
    tb.text_frame.text = "Freies Textfeld"
    tb.text_frame.paragraphs[0].runs[0].font.size = Pt(32)
    tb.text_frame.paragraphs[0].runs[0].font.bold = True
    oval = s3.shapes.add_shape(MSO_SHAPE.OVAL, Inches(1.0), Inches(3.0), Inches(2.5), Inches(1.5))
    oval.fill.solid()
    oval.fill.fore_color.rgb = RGBColor(0xDB, 0xE5, 0xF4)
    arrow = s3.shapes.add_shape(MSO_SHAPE.RIGHT_ARROW, Inches(4.0), Inches(3.2), Inches(2.0), Inches(1.0))
    arrow.fill.solid()
    arrow.fill.fore_color.rgb = RGBColor(0xE8, 0xA3, 0x3D)
    s3.shapes.add_picture(png_path, Inches(7.5), Inches(2.5), width=Inches(4.0))
    s3.notes_slide.notes_text_frame.text = "Dritte Folie mit Bild und Formen."
    prs.save(os.path.join(HERE, "import-basis.pptx"))
    print("import-basis.pptx")

    # --- typische Datei: 20 Folien ---
    prs = new_prs()
    s = prs.slides.add_slide(prs.slide_layouts[0])
    s.shapes.title.text = "Quartalsbericht Strudel"
    s.placeholders[1].text = "20 Folien für die Messung"
    for n in range(1, 20):
        s = prs.slides.add_slide(prs.slide_layouts[1])
        s.shapes.title.text = f"Folie {n}: Thema {n}"
        tf = s.placeholders[1].text_frame
        tf.text = f"Erster Punkt zu Thema {n}"
        for k in range(1, 5):
            tf.add_paragraph().text = f"Punkt {k + 1}: Erläuterung mit einigen Wörtern zum Thema {n}."
        if n % 2 == 0:
            box = s.shapes.add_shape(MSO_SHAPE.RECTANGLE, Inches(10.6), Inches(0.5), Inches(2.0), Inches(1.0))
            box.fill.solid()
            box.fill.fore_color.rgb = RGBColor(0x2B, 0x57, 0x9A)
        if n % 5 == 0:
            s.shapes.add_picture(png_path, Inches(9.0), Inches(4.5), width=Inches(3.0))
        s.notes_slide.notes_text_frame.text = f"Notiz zu Folie {n}."
    prs.save(os.path.join(HERE, "typisch-20-folien.pptx"))
    print("typisch-20-folien.pptx")
    os.remove(png_path)


# ---------------------------------------------------------------------------
# Fehlerfälle
# ---------------------------------------------------------------------------
def make_errors():
    import json

    basis_docx = open(os.path.join(HERE, "import-basis.docx"), "rb").read()
    basis_xlsx = open(os.path.join(HERE, "import-basis.xlsx"), "rb").read()
    basis_pptx = open(os.path.join(HERE, "import-basis.pptx"), "rb").read()
    # Abgeschnittene Dateien: das zentrale Verzeichnis am Ende fehlt.
    write("kaputt.docx", basis_docx[: len(basis_docx) // 3])
    write("kaputt.xlsx", basis_xlsx[: len(basis_xlsx) // 3])
    write("kaputt.pptx", basis_pptx[: len(basis_pptx) // 3])
    # Falscher Inhalt unter richtiger Endung.
    write("falsch.docx", make_png())
    write("falsch.xlsx", b"Das ist nur Text und keine Tabelle.\n")
    write("falsch.pptx", b"Das ist nur Text und keine Praesentation.\n")
    # Altes Binärformat (OLE-Signatur) unter .doc/.xls/.ppt.
    ole = b"\xd0\xcf\x11\xe0\xa1\xb1\x1a\xe1" + b"\x00" * 504
    write("alt.doc", ole)
    write("alt.xls", ole)
    write("alt.ppt", ole)
    # Leere Datei.
    write("leer.docx", b"")
    # Zu groß: über der Grenze von 32 MB.
    big = bytearray(b"PK\x03\x04")
    big += b"\x00" * (32 * 1024 * 1024 + 64 * 1024)
    write("zu-gross.docx", bytes(big))


# ---------------------------------------------------------------------------
# Auftrag I: Alltagsfälle mit echten Dateien
#   alltag-calc.xlsx   Blattbezüge, Funktionen, Datum+Uhrzeit, Zeilenhöhen,
#                      Designfarben, Diagramm, bedingte Formatierung, Zirkelbezug
#   alltag-slides.pptx Designfarben, Übergänge (Einblenden + Wischen),
#                      Animationen mit Klick-/Mit-Auslöser
#   alltag-writer.docx Spalten, Textfeld, Designfarbe
# ---------------------------------------------------------------------------
def _patch_zip(raw, edits):
    """Ersetzt Text in Einträgen eines ZIP-Archivs und ergänzt neue Einträge."""
    import zipfile

    src = zipfile.ZipFile(io.BytesIO(raw))
    out = io.BytesIO()
    with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED) as dst:
        for item in src.infolist():
            data = src.read(item.filename)
            if item.filename in edits:
                data = edits[item.filename](data.decode("utf-8")).encode("utf-8")
            dst.writestr(item, data)
    return out.getvalue()


def make_alltag_xlsx():
    from openpyxl import Workbook
    from openpyxl.chart import BarChart, Reference
    from openpyxl.formatting.rule import CellIsRule
    from openpyxl.styles import Font, PatternFill
    import re

    wb = Workbook()
    ws1 = wb.active
    ws1.title = "Tabelle1"
    ws2 = wb.create_sheet("Tabelle2")
    ws3 = wb.create_sheet("Mein Blatt")

    for addr, val in [("A1", 10), ("A2", 20), ("B1", "Apfel"), ("B2", "Birne"), ("C1", 5), ("C2", 7), ("D1", "Apfel"), ("E1", "Birne"), ("D2", 5), ("E2", 7)]:
        ws2[addr] = val
    ws3["A1"] = 100
    ws3["A2"] = 200

    # Datum mit Uhrzeit, Uhrzeit, rechnende Uhrzeit
    ws1["B1"] = dt.datetime(2026, 12, 23, 14, 30)
    ws1["B1"].number_format = "DD.MM.YYYY HH:MM"
    ws1["B2"] = dt.time(9, 15)
    ws1["B2"].number_format = "HH:MM"
    ws1["B3"] = "=B2+1/24"
    ws1["B3"].number_format = "HH:MM"
    ws1["B4"] = "=TODAY()+B2"
    ws1["B4"].number_format = "DD.MM.YYYY HH:MM"

    # Formeln (Excel speichert englische Funktionsnamen und Komma als Trenner)
    formulas = [
        ("A1", "=Tabelle2!A1+Tabelle2!A2"),
        ("A2", "='Mein Blatt'!A1*2"),
        ("A3", "=SUM(Tabelle2!A1:A2)"),
        ("A4", "=SUM('Mein Blatt'!A1:A2)"),
        ("A5", "=AVERAGE(Tabelle2!A1:A2)"),
        ("A6", "=MIN(Tabelle2!A1:A2,'Mein Blatt'!A1)"),
        ("A7", "=MAX(Tabelle2!A1:A2,'Mein Blatt'!A1)"),
        ("A8", "=COUNT(Tabelle2!A1:A2)"),
        ("A9", '=IF(Tabelle2!A1>5,"groß","klein")'),
        ("A10", '=VLOOKUP("Birne",Tabelle2!B1:C2,2,FALSE)'),
        ("A11", '=HLOOKUP("Birne",Tabelle2!D1:E2,2,FALSE)'),
        ("A12", "=INDEX(Tabelle2!C1:C2,2)"),
        ("A13", '=MATCH("Birne",Tabelle2!B1:B2,0)'),
        ("A14", "=ROUND(3.14159,2)"),
        ("A15", "=ROUNDDOWN(3.9,0)"),
        ("A16", "=ROUNDUP(3.1,0)"),
        ("A17", "=ABS(-4.5)"),
        ("A18", '=LEN("Strudel")'),
        ("A19", '=LEFT("StrudelOffice",7)'),
        ("A20", '=RIGHT("StrudelOffice",6)'),
        ("A21", '=MID("StrudelOffice",8,3)'),
        ("A22", '=CONCATENATE("Hallo"," ","Welt")'),
        ("A23", '=TEXT(45658,"TT.MM.JJJJ")'),
        ("A24", '=COUNTIF(Tabelle2!C1:C2,">6")'),
        ("A25", '=SUMIF(Tabelle2!C1:C2,">6",Tabelle2!C1:C2)'),
        ("A26", "=DATE(2026,12,23)"),
        ("A27", "=TODAY()"),
        ("A28", "=A29+1"),
        ("A29", "=A28+1"),
    ]
    for addr, f in formulas:
        ws1[addr] = f
    ws1["A26"].number_format = "DD.MM.YYYY"
    ws1["A27"].number_format = "DD.MM.YYYY"

    # Zeilenhöhen (Punkt): Zeile 5 = 36 pt, Zeile 12 = 54 pt
    ws1.row_dimensions[5].height = 36
    ws1.row_dimensions[12].height = 54
    # Weit unten ein Eintrag, damit der Druck zwei Seiten hat (Formen auf Seite 2)
    ws1["A60"] = "Ende der Tabelle"

    # Designfarben: Schrift und Füllung als Platzhalterfarben, die unten im
    # styles.xml auf theme="4" (accent1) bzw. theme="5" tint="0.4" umgestellt werden.
    ws1["D1"] = 11
    ws1["D1"].font = Font(color="FFAAAAAA", bold=True)
    ws1["D1"].fill = PatternFill("solid", fgColor="FFBBBBBB")
    for r, v in zip(range(1, 6), (5, 12, 18, 9, 21)):
        ws1.cell(row=r, column=5, value=v)

    # Bedingte Formatierung auf E1:E5
    ws1.conditional_formatting.add(
        "E1:E5",
        CellIsRule(operator="greaterThan", formula=["15"], fill=PatternFill(start_color="FFFFC7CE", end_color="FFFFC7CE", fill_type="solid"), font=Font(color="FF9C0006")),
    )

    # Diagramm (Balken) zu Tabelle2!C1:C2 auf Tabelle1
    chart = BarChart()
    chart.title = "Werte"
    data = Reference(ws2, min_col=3, min_row=1, max_row=2)
    chart.add_data(data, titles_from_data=False)
    chart.anchor = "G2"
    chart.width = 12
    chart.height = 7
    ws1.add_chart(chart, "G2")

    buf = io.BytesIO()
    wb.save(buf)

    def styles(text):
        text = re.sub(r'rgb="[0-9A-Fa-f]{2}AAAAAA"', 'theme="4"', text)
        text = re.sub(r'rgb="[0-9A-Fa-f]{2}BBBBBB"', 'theme="5" tint="0.6"', text)
        return text

    write("alltag-calc.xlsx", _patch_zip(buf.getvalue(), {"xl/styles.xml": styles}))


def make_alltag_pptx():
    from pptx import Presentation
    from pptx.dml.color import RGBColor
    from pptx.enum.dml import MSO_THEME_COLOR
    from pptx.enum.shapes import MSO_SHAPE
    from pptx.oxml import parse_xml
    from pptx.util import Inches, Pt

    prs = Presentation()
    prs.slide_width = Inches(13.333)
    prs.slide_height = Inches(7.5)

    s1 = prs.slides.add_slide(prs.slide_layouts[6])
    tb = s1.shapes.add_textbox(Inches(0.8), Inches(0.5), Inches(11.5), Inches(1.0))
    tb.text_frame.text = "Designfarben, Übergang und Animationen"
    r = tb.text_frame.paragraphs[0].runs[0]
    r.font.size = Pt(32)
    r.font.color.theme_color = MSO_THEME_COLOR.ACCENT_1
    rect = s1.shapes.add_shape(MSO_SHAPE.RECTANGLE, Inches(1.0), Inches(2.2), Inches(3.5), Inches(1.4))
    rect.fill.solid()
    rect.fill.fore_color.theme_color = MSO_THEME_COLOR.ACCENT_1
    rect.line.color.theme_color = MSO_THEME_COLOR.ACCENT_2
    rect2 = s1.shapes.add_shape(MSO_SHAPE.OVAL, Inches(5.5), Inches(2.2), Inches(2.5), Inches(1.4))
    rect2.fill.solid()
    rect2.fill.fore_color.theme_color = MSO_THEME_COLOR.ACCENT_2

    s2 = prs.slides.add_slide(prs.slide_layouts[6])
    a = s2.shapes.add_shape(MSO_SHAPE.RECTANGLE, Inches(1.0), Inches(1.5), Inches(3.0), Inches(1.2))
    a.text_frame.text = "Klick 1: erscheint"
    b = s2.shapes.add_shape(MSO_SHAPE.CHEVRON, Inches(4.8), Inches(1.5), Inches(3.0), Inches(1.2))
    b.text_frame.text = "Mit vorheriger: fliegt ein"
    c = s2.shapes.add_shape(MSO_SHAPE.OVAL, Inches(8.6), Inches(1.5), Inches(3.0), Inches(1.2))
    c.text_frame.text = "Klick 2: verschwindet"
    for shp in (a, b, c):
        shp.fill.solid()
        shp.fill.fore_color.theme_color = MSO_THEME_COLOR.ACCENT_3

    from pptx.oxml.ns import qn

    # Folie 1: Übergang „Einblenden“ (fade)
    t_fade = parse_xml('<p:transition %s spd="med"><p:fade/></p:transition>' % 'xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main"')
    s1._element.append(t_fade)
    # Folie 2: anderer Übergang (Wischen von links) + Animationen
    t_wipe = parse_xml('<p:transition %s spd="med"><p:wipe dir="l"/></p:transition>' % 'xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main"')
    s2._element.append(t_wipe)
    ids = (a.shape_id, b.shape_id, c.shape_id)
    p_ns = 'xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main"'
    timing = (
        '<p:timing %s><p:tnLst><p:par><p:cTn id="1" dur="indefinite" restart="never" nodeType="tmRoot"><p:childTnLst>'
        '<p:seq concurrent="1" nextAc="seek"><p:cTn id="2" dur="indefinite" nodeType="mainSeq"><p:childTnLst>'
        # Klick-Gruppe 1: Objekt a erscheint, Objekt b fliegt gleichzeitig von links ein
        '<p:par><p:cTn id="3" fill="hold"><p:stCondLst><p:cond delay="indefinite"/></p:stCondLst><p:childTnLst>'
        '<p:par><p:cTn id="4" presetID="1" presetClass="entr" presetSubtype="0" fill="hold" grpId="0" nodeType="clickEffect"><p:stCondLst><p:cond delay="0"/></p:stCondLst><p:childTnLst>'
        '<p:set><p:cBhvr><p:cTn id="5" dur="1" fill="hold"><p:stCondLst><p:cond delay="0"/></p:stCondLst></p:cTn><p:tgtEl><p:spTgt spid="%d"/></p:tgtEl><p:attrNameLst><p:attrName>style.visibility</p:attrName></p:attrNameLst></p:cBhvr><p:to><p:strVal val="visible"/></p:to></p:set>'
        '<p:animEffect transition="in" filter="fade"><p:cBhvr><p:cTn id="6" dur="500"/><p:tgtEl><p:spTgt spid="%d"/></p:tgtEl></p:cBhvr></p:animEffect>'
        '</p:childTnLst></p:cTn></p:par>'
        '<p:par><p:cTn id="7" presetID="2" presetClass="entr" presetSubtype="8" fill="hold" grpId="0" nodeType="withEffect"><p:stCondLst><p:cond delay="0"/></p:stCondLst><p:childTnLst>'
        '<p:set><p:cBhvr><p:cTn id="8" dur="1" fill="hold"><p:stCondLst><p:cond delay="0"/></p:stCondLst></p:cTn><p:tgtEl><p:spTgt spid="%d"/></p:tgtEl><p:attrNameLst><p:attrName>style.visibility</p:attrName></p:attrNameLst></p:cBhvr><p:to><p:strVal val="visible"/></p:to></p:set>'
        '<p:animEffect transition="in" filter="slide(fromLeft)"><p:cBhvr><p:cTn id="9" dur="700"/><p:tgtEl><p:spTgt spid="%d"/></p:tgtEl></p:cBhvr></p:animEffect>'
        '</p:childTnLst></p:cTn></p:par>'
        '</p:childTnLst></p:cTn></p:par>'
        # Klick-Gruppe 2: Objekt c verschwindet
        '<p:par><p:cTn id="10" fill="hold"><p:stCondLst><p:cond delay="indefinite"/></p:stCondLst><p:childTnLst>'
        '<p:par><p:cTn id="11" presetID="1" presetClass="exit" presetSubtype="0" fill="hold" grpId="0" nodeType="clickEffect"><p:stCondLst><p:cond delay="0"/></p:stCondLst><p:childTnLst>'
        '<p:set><p:cBhvr><p:cTn id="12" dur="1" fill="hold"><p:stCondLst><p:cond delay="0"/></p:stCondLst></p:cTn><p:tgtEl><p:spTgt spid="%d"/></p:tgtEl><p:attrNameLst><p:attrName>style.visibility</p:attrName></p:attrNameLst></p:cBhvr><p:to><p:strVal val="hidden"/></p:to></p:set>'
        '</p:childTnLst></p:cTn></p:par>'
        '</p:childTnLst></p:cTn></p:par>'
        '</p:childTnLst></p:cTn>'
        '<p:prevCondLst><p:cond evt="onPrev" delay="0"><p:tgtEl><p:sldTgt/></p:tgtEl></p:cond></p:prevCondLst>'
        '<p:nextCondLst><p:cond evt="onNext" delay="0"><p:tgtEl><p:sldTgt/></p:tgtEl></p:cond></p:nextCondLst>'
        '</p:seq></p:childTnLst></p:cTn></p:par></p:tnLst></p:timing>'
    ) % (p_ns, ids[0], ids[0], ids[1], ids[1], ids[2])
    s2._element.append(parse_xml(timing))

    buf = io.BytesIO()
    prs.save(buf)
    write("alltag-slides.pptx", buf.getvalue())


def make_alltag_docx():
    from docx import Document
    from docx.oxml import parse_xml
    from docx.oxml.ns import qn
    from docx.shared import RGBColor

    doc = Document()
    doc.add_heading("Alltag Writer", 1)
    doc.add_paragraph("Absatz vor dem Textfeld.")
    p2 = doc.add_paragraph()
    r = p2.add_run("Absatz mit Designfarbe (accent2)")
    r.font.color.rgb = RGBColor(0x12, 0x34, 0x56)
    doc.add_paragraph("Absatz im Spaltenlayout: Der Text läuft über zwei Spalten und bleibt beim Import als einspaltiger Fluss erhalten.")
    # Zwei Spalten im Abschnitt
    sectPr = doc.sections[0]._sectPr
    cols = sectPr.xpath("./w:cols")
    if cols:
        cols[0].set(qn("w:num"), "2")
        cols[0].set(qn("w:space"), "720")
    # Textfeld (DrawingML) mit zwei Absätzen
    tx = (
        '<w:p xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"'
        ' xmlns:wp="http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing"'
        ' xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"'
        ' xmlns:wps="http://schemas.microsoft.com/office/word/2010/wordprocessingShape"'
        ' xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships">'
        '<w:r><w:drawing><wp:inline distT="0" distB="0" distL="0" distR="0">'
        '<wp:extent cx="2286000" cy="762000"/><wp:docPr id="10" name="Textfeld 1"/>'
        '<a:graphic><a:graphicData uri="http://schemas.microsoft.com/office/word/2010/wordprocessingShape">'
        '<wps:wsp><wps:cNvSpPr txBox="1"/><wps:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="2286000" cy="762000"/></a:xfrm>'
        '<a:prstGeom prst="rect"><a:avLst/></a:prstGeom></wps:spPr>'
        '<wps:txbx><w:txbxContent>'
        '<w:p><w:r><w:t>Text im Textfeld bleibt erhalten</w:t></w:r></w:p>'
        '<w:p><w:r><w:t>Zweite Zeile im Feld</w:t></w:r></w:p>'
        '</w:txbxContent></wps:txbx><wps:bodyPr/></wps:wsp></a:graphicData></a:graphic>'
        '</wp:inline></w:drawing></w:r></w:p>'
    )
    body = doc.element.body
    body.insert(len(body) - 1, parse_xml(tx))

    buf = io.BytesIO()
    doc.save(buf)

    def document_xml(text):
        return text.replace('<w:color w:val="123456"/>', '<w:color w:val="123456" w:themeColor="accent2"/>')

    write("alltag-writer.docx", _patch_zip(buf.getvalue(), {"word/document.xml": document_xml}))


def make_j_calc():
    """Runde J: Diagramm, bedingte Formatierung und Formen (auch über einen
    Seitenumbruch) in einer .xlsx."""
    from openpyxl import Workbook
    from openpyxl.chart import BarChart, Reference
    from openpyxl.formatting.rule import CellIsRule
    from openpyxl.styles import Font, PatternFill

    wb = Workbook()
    ws = wb.active
    ws.title = "Tabelle1"
    ws["A1"] = "Monat"
    ws["B1"] = "Wert"
    for i, (m, v) in enumerate([("Jan", 120), ("Feb", 80), ("Mrz", 210), ("Apr", 160)]):
        ws.cell(row=2 + i, column=1, value=m)
        ws.cell(row=2 + i, column=2, value=v)
    ws["A60"] = "Ende der Tabelle"
    chart = BarChart()
    chart.title = "Werte"
    chart.add_data(Reference(ws, min_col=2, min_row=1, max_row=5), titles_from_data=False)
    chart.set_categories(Reference(ws, min_col=1, min_row=2, max_row=5))
    chart.width = 15
    chart.height = 9
    ws.add_chart(chart, "D2")
    ws.conditional_formatting.add(
        "B2:B5",
        CellIsRule(
            operator="greaterThan",
            formula=["150"],
            fill=PatternFill(start_color="FFFF00", end_color="FFFF00", fill_type="solid"),
            font=Font(color="9C0006"),
        ),
    )
    buf = io.BytesIO()
    wb.save(buf)

    def emu(px):
        return int(round(px * 9525))

    def anchor_sp(prst, x, y, w, h, fill, line):
        cxx, cyy = emu(w), emu(h)
        fill_xml = '<a:noFill/>' if not fill else '<a:solidFill><a:srgbClr val="%s"/></a:solidFill>' % fill
        ln_xml = '<a:ln w="19050"><a:solidFill><a:srgbClr val="%s"/></a:solidFill></a:ln>' % line
        # Anker: Spalte/Zeile aus Pixeln (Standardbreite 96 px, Standardhöhe 24 px in StrudelOffice)
        col = int(x // 96)
        col_off = emu(x - col * 96)
        row = int(y // 24)
        row_off = emu(y - row * 24)
        return (
            '<xdr:oneCellAnchor><xdr:from><xdr:col>%d</xdr:col><xdr:colOff>%d</xdr:colOff>'
            '<xdr:row>%d</xdr:row><xdr:rowOff>%d</xdr:rowOff></xdr:from>'
            '<xdr:ext cx="%d" cy="%d"/>'
            '<xdr:sp macro="" textlink=""><xdr:nvSpPr><xdr:cNvPr id="9" name="Form"/><xdr:cNvSpPr/></xdr:nvSpPr>'
            '<xdr:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="%d" cy="%d"/></a:xfrm>'
            '<a:prstGeom prst="%s"><a:avLst/></a:prstGeom>%s%s</xdr:spPr></xdr:sp><xdr:clientData/></xdr:oneCellAnchor>'
            % (col, col_off, row, row_off, cxx, cyy, cxx, cyy, prst, fill_xml, ln_xml)
        )

    shapes = (
        anchor_sp("ellipse", 420, 40, 120, 80, "FDE9D9", "C0504D")
        + anchor_sp("rightArrow", 40, 40, 160, 30, "", "2B579A")
        # Rechteck, das über den Seitenumbruch (zwischen Zeile ~39 und ~63) liegt
        + anchor_sp("rect", 300, 760, 260, 520, "DBE5F4", "2B579A")
    )
    def add_shapes(t):
        # openpyxl schreibt die Zeichnung mit Standard-Namensraum; die angehängten
        # Formen nutzen die Präfixe xdr: und a:, deshalb hier deklarieren.
        t = t.replace(
            "<wsDr ",
            '<wsDr xmlns:xdr="http://schemas.openxmlformats.org/drawingml/2006/spreadsheetDrawing" '
            'xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" ',
            1,
        )
        return t.replace("</wsDr>", shapes + "</wsDr>")

    out = _patch_zip(buf.getvalue(), {"xl/drawings/drawing1.xml": add_shapes})
    write("j-calc.xlsx", out)


def make_j_slides():
    """Runde J: Übergang „Schieben von links“ auf allen Folien."""
    from pptx import Presentation
    from pptx.oxml import parse_xml
    from pptx.util import Inches, Pt

    prs = Presentation()
    prs.slide_width = Inches(13.333)
    prs.slide_height = Inches(7.5)
    p_ns = 'xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main"'
    texts = [("Schieben von links", "Folie 1"), ("Zweite Folie", "Folie 2"), ("Dritte Folie", "Folie 3")]
    for title, sub in texts:
        s = prs.slides.add_slide(prs.slide_layouts[6])
        tb = s.shapes.add_textbox(Inches(0.8), Inches(0.6), Inches(11.5), Inches(1.2))
        tb.text_frame.text = title
        tb.text_frame.paragraphs[0].runs[0].font.size = Pt(36)
        tb2 = s.shapes.add_textbox(Inches(0.8), Inches(2.2), Inches(11.5), Inches(0.8))
        tb2.text_frame.text = sub
        s._element.append(parse_xml('<p:transition %s spd="med"><p:push dir="l"/></p:transition>' % p_ns))
    buf = io.BytesIO()
    prs.save(buf)
    write("j-slides.pptx", buf.getvalue())


def make_j_writer():
    """Runde J: zwei Spalten, Absatzrahmen, Textfeld an fester Stelle und eine Form."""
    from docx import Document
    from docx.oxml import parse_xml
    from docx.oxml.ns import qn

    doc = Document()
    doc.add_heading("Runde J: Rahmen, Spalten, Textfeld", 1)
    doc.add_paragraph("Erster Absatz im Spaltenlayout. Der Text läuft über zwei Spalten und bleibt beim Export erhalten.")
    pb = doc.add_paragraph("Absatz mit Rahmen: dieser Absatz hat einen Rahmen in der Farbe C0504D.")
    pPr = pb._p.get_or_add_pPr()
    bdr = parse_xml(
        '<w:pBdr xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">'
        '<w:top w:val="single" w:sz="8" w:space="4" w:color="C0504D"/>'
        '<w:left w:val="single" w:sz="8" w:space="4" w:color="C0504D"/>'
        '<w:bottom w:val="single" w:sz="8" w:space="4" w:color="C0504D"/>'
        '<w:right w:val="single" w:sz="8" w:space="4" w:color="C0504D"/>'
        '</w:pBdr>'
    )
    pPr.insert(0, bdr)
    doc.add_paragraph("Dritter Absatz nach dem Rahmen.")
    sectPr = doc.sections[0]._sectPr
    cols = sectPr.xpath("./w:cols")
    if cols:
        cols[0].set(qn("w:num"), "2")
        cols[0].set(qn("w:space"), "720")

    ns = (
        ' xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"'
        ' xmlns:wp="http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing"'
        ' xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"'
        ' xmlns:wps="http://schemas.microsoft.com/office/word/2010/wordprocessingShape"'
        ' xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"'
    )

    def anchor(inner, x, y, w, h, did, name):
        cx, cy = int(w * 9525), int(h * 9525)
        ox, oy = int(x * 9525), int(y * 9525)
        return (
            '<w:p%s><w:r><w:drawing><wp:anchor distT="0" distB="0" distL="0" distR="0" simplePos="0" relativeHeight="2" behindDoc="0" locked="0" layoutInCell="1" allowOverlap="1">'
            '<wp:simplePos x="0" y="0"/><wp:positionH relativeFrom="page"><wp:posOffset>%d</wp:posOffset></wp:positionH>'
            '<wp:positionV relativeFrom="page"><wp:posOffset>%d</wp:posOffset></wp:positionV><wp:extent cx="%d" cy="%d"/>'
            '<wp:effectExtent l="0" t="0" r="0" b="0"/><wp:wrapNone/><wp:docPr id="%d" name="%s"/><wp:cNvGraphicFramePr/>'
            '<a:graphic><a:graphicData uri="http://schemas.microsoft.com/office/word/2010/wordprocessingShape">%s</a:graphicData></a:graphic>'
            '</wp:anchor></w:drawing></w:r></w:p>' % (ns, ox, oy, cx, cy, did, name, inner)
        )

    tb_inner = (
        '<wps:wsp><wps:cNvSpPr txBox="1"/><wps:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="2286000" cy="857250"/></a:xfrm>'
        '<a:prstGeom prst="rect"><a:avLst/></a:prstGeom>'
        '<a:solidFill><a:srgbClr val="DBE5F4"/></a:solidFill>'
        '<a:ln w="12700"><a:solidFill><a:srgbClr val="2B579A"/></a:solidFill></a:ln></wps:spPr>'
        '<wps:txbx><w:txbxContent>'
        '<w:p><w:r><w:t>Textfeld an fester Stelle</w:t></w:r></w:p>'
        '<w:p><w:r><w:t>Zweite Zeile im Feld</w:t></w:r></w:p>'
        '</w:txbxContent></wps:txbx><wps:bodyPr/></wps:wsp>'
    )
    sh_inner = (
        '<wps:wsp><wps:cNvSpPr/><wps:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="1333500" cy="952500"/></a:xfrm>'
        '<a:prstGeom prst="ellipse"><a:avLst/></a:prstGeom>'
        '<a:solidFill><a:srgbClr val="FDE9D9"/></a:solidFill>'
        '<a:ln w="12700"><a:solidFill><a:srgbClr val="C0504D"/></a:solidFill></a:ln></wps:spPr><wps:bodyPr/></wps:wsp>'
    )
    body = doc.element.body
    body.insert(len(body) - 1, parse_xml(anchor(tb_inner, 180, 240, 240, 90, 11, "Textfeld 1")))
    body.insert(len(body) - 1, parse_xml(anchor(sh_inner, 470, 250, 140, 100, 12, "Ellipse 1")))

    buf = io.BytesIO()
    doc.save(buf)
    write("j-writer.docx", buf.getvalue())


if __name__ == "__main__":
    make_docx()
    make_xlsx()
    make_pptx()
    make_errors()
    make_alltag_xlsx()
    make_alltag_pptx()
    make_alltag_docx()
    make_j_calc()
    make_j_slides()
    make_j_writer()
