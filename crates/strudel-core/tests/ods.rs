//! Tests for Calc's OpenDocument Spreadsheet (.ods) import and export.

use strudel_core::calc::{
    self, Cell, CellFormat, Engine, HAlign, NumberFormat, Sheet, Value, Workbook, MAX_CELLS_PER_SHEET, MAX_COLS,
    MAX_ROWS,
};
use strudel_core::ods::{export_notes, export_ods, from_openformula, import_ods, to_openformula, MIME_ODS};
use strudel_core::ooxml::{self, Zip, ZipWriter};
use strudel_core::roundtrip::compare_xlsx;

fn cell(input: &str) -> Cell {
    Cell {
        input: input.to_string(),
        format: CellFormat::default(),
    }
}

fn cell_fmt(input: &str, format: CellFormat) -> Cell {
    Cell {
        input: input.to_string(),
        format,
    }
}

fn make_zip(parts: &[(&str, &str)]) -> Vec<u8> {
    let mut z = ZipWriter::new();
    for (name, content) in parts {
        z.add_text(name, content);
    }
    z.finish()
}

#[test]
fn ods_roundtrip_preserves_cells_formulas_formats_and_layout() {
    let mut wb = Workbook::default();
    wb.name = "ODS Test".to_string();
    wb.sheets.clear();
    let mut s1 = Sheet::new("Daten");
    s1.cells.insert(
        (1, 1),
        cell_fmt(
            "Überschrift",
            CellFormat {
                bold: true,
                fill: Some("#dbe5f4".to_string()),
                align: HAlign::Center,
                wrap: true,
                border: true,
                ..Default::default()
            },
        ),
    );
    s1.cells.insert(
        (2, 1),
        cell_fmt(
            "42",
            CellFormat {
                number: NumberFormat::Integer,
                ..Default::default()
            },
        ),
    );
    s1.cells.insert(
        (2, 2),
        cell_fmt(
            "3.5",
            CellFormat {
                number: NumberFormat::Decimal2,
                ..Default::default()
            },
        ),
    );
    s1.cells.insert((2, 3), cell("=SUM(A2:B2)"));
    s1.cells.insert(
        (3, 1),
        cell_fmt(
            "0.25",
            CellFormat {
                number: NumberFormat::Percent,
                ..Default::default()
            },
        ),
    );
    s1.cells.insert(
        (3, 2),
        cell_fmt(
            "9.5",
            CellFormat {
                number: NumberFormat::Currency,
                ..Default::default()
            },
        ),
    );
    s1.cells.insert(
        (3, 3),
        cell_fmt(
            &format!("{}", calc::date_serial(2025, 1, 15, 0, 0, 0)),
            CellFormat {
                number: NumberFormat::Date,
                ..Default::default()
            },
        ),
    );
    s1.cells.insert(
        (3, 4),
        cell_fmt(
            &format!("{}", calc::date_serial(2026, 12, 23, 14, 30, 0)),
            CellFormat {
                number: NumberFormat::DateTime,
                ..Default::default()
            },
        ),
    );
    s1.cells.insert(
        (3, 5),
        cell_fmt(
            &format!("{}", 33300.0 / 86400.0),
            CellFormat {
                number: NumberFormat::Time,
                ..Default::default()
            },
        ),
    );
    s1.cells.insert((4, 1), cell("WAHR"));
    s1.cells.insert(
        (4, 2),
        cell_fmt(
            "Grüße & <Test>\nZeile 2  mit  Abstand\tTab \"Zitat\"",
            CellFormat {
                italic: true,
                underline: true,
                font: Some("Georgia".to_string()),
                font_size: Some(14.0),
                color: Some("#c00000".to_string()),
                align: HAlign::Right,
                border: true,
                ..Default::default()
            },
        ),
    );
    s1.cells.insert((4, 3), cell("  Rand  "));
    s1.merges.push([1, 1, 1, 3]);
    s1.merges.push([5, 1, 6, 2]);
    s1.cells.insert((5, 1), cell("Verbunden"));
    s1.col_widths.insert(2, 160.0);
    s1.col_widths.insert(4, 60.0);
    s1.row_heights.insert(3, 54.0);
    s1.row_heights.insert(6, 30.0);
    let mut s2 = Sheet::new("Zweites Blatt");
    s2.hidden = true;
    s2.cells.insert((1, 1), cell("=SUM(Daten!A2:B2)"));
    s2.cells.insert((1, 2), cell("=Daten!A2*2"));
    wb.sheets.push(s1);
    wb.sheets.push(s2);
    wb.active = 0;

    let data = export_ods(&wb);
    let zip = Zip::open(&data).unwrap();
    assert_eq!(zip.read_text("mimetype").unwrap().as_deref(), Some(MIME_ODS));
    assert_eq!(zip.names().first().map(String::as_str), Some("mimetype"));
    for part in ["META-INF/manifest.xml", "content.xml", "styles.xml", "meta.xml", "settings.xml"] {
        assert!(zip.has(part), "missing {part}");
    }
    let content = zip.read_text("content.xml").unwrap().unwrap();
    assert!(content.contains("table:formula=\"of:=SUM([.A2:.B2])\""), "{content}");
    assert!(content.contains("table:number-columns-spanned=\"3\""), "{content}");
    assert!(content.contains("<table:covered-table-cell/>"), "{content}");
    assert!(content.contains("table:display=\"false\""), "{content}");
    assert!(content.contains("office:value-type=\"date\" office:date-value=\"2025-01-15\""), "{content}");
    assert!(content.contains("office:value-type=\"time\" office:time-value=\"PT09H15M00S\""), "{content}");
    assert!(content.contains("office:currency=\"EUR\""), "{content}");
    assert!(content.contains("<text:s text:c=\"2\"/>"), "{content}");
    assert!(content.contains("<text:tab/>"), "{content}");
    let settings = zip.read_text("settings.xml").unwrap().unwrap();
    assert!(settings.contains("ActiveTable") && settings.contains(">Daten<"), "{settings}");
    let meta = zip.read_text("meta.xml").unwrap().unwrap();
    assert!(meta.contains("<dc:title>ODS Test</dc:title>"), "{meta}");

    let back = import_ods(&data, "x.ods").unwrap();
    let diffs = compare_xlsx(&wb, &back);
    assert!(diffs.is_empty(), "{diffs:#?}");
    assert!(back.sheets[1].hidden);
    assert_eq!(back.active, 0);
    let mut engine = Engine::new();
    assert_eq!(engine.cell_value(&back, 0, 2, 3), Ok(Value::Number(45.5)));
    assert_eq!(engine.cell_value(&back, 0, 3, 3), Ok(Value::Number(calc::date_serial(2025, 1, 15, 0, 0, 0))));
    assert_eq!(engine.display(&back, 0, 3, 4), "23.12.2026 14:30");
    assert_eq!(engine.display(&back, 0, 3, 5), "09:15");
    assert_eq!(engine.cell_value(&back, 0, 4, 1), Ok(Value::Bool(true)));
    assert_eq!(back.sheets[1].cells[&(1, 1)].input, "=SUM(Daten!A2:B2)");
}

#[test]
fn openformula_conversion_handles_refs_functions_and_errors() {
    assert_eq!(to_openformula("=SUMME(A1:B2)"), "of:=SUM([.A1:.B2])");
    assert_eq!(
        to_openformula("=SUMME('Mein Blatt'!$A$1:B2;Tabelle2!C3)"),
        "of:=SUM([$'Mein Blatt'.$A$1:.B2];[$Tabelle2.C3])"
    );
    assert_eq!(to_openformula("=WENN(A1>0;\"ja\";\"nein\")"), "of:=IF([.A1]>0;\"ja\";\"nein\")");
    assert_eq!(to_openformula("=ABS(-4,5)"), "of:=ABS(-4.5)");
    assert_eq!(to_openformula("=WAHR"), "of:=TRUE()");
    assert_eq!(to_openformula("=FALSCH"), "of:=FALSE()");
    assert_eq!(to_openformula("=RANG(A1;A1:A3)"), "of:=RANK([.A1];[.A1:.A3])");
    assert_eq!(to_openformula("='Mein Blatt'!A1"), "of:=[$'Mein Blatt'.A1]");
    assert_eq!(to_openformula("=SUMME(A1:A2)+1"), "of:=SUM([.A1:.A2])+1");
    assert_eq!(to_openformula("=ZÄHLENWENN(A1:A9;\">2\")"), "of:=COUNTIF([.A1:.A9];\">2\")");

    assert_eq!(from_openformula("of:=SUM([.A1:.B2])*2"), "=SUM(A1:B2)*2");
    assert_eq!(from_openformula("oooc:=[.$A$1]+[.A1]"), "=$A$1+A1");
    assert_eq!(
        from_openformula("of:=[$'Mein Blatt'.A1]+[Tabelle2.B2]"),
        "='Mein Blatt'!A1+Tabelle2!B2"
    );
    assert_eq!(from_openformula("of:=IF([.A1]>=10;\"x\";\"y\")"), "=IF(A1>=10;\"x\";\"y\")");
    assert_eq!(from_openformula("of:=TRUE()+FALSE()"), "=WAHR+FALSCH");
    assert_eq!(from_openformula("of:=#DIV/0!"), "=#DIV/0!");
    assert_eq!(from_openformula("of:=#REF!"), "=#BEZUG!");
    assert_eq!(from_openformula("of:=#VALUE!"), "=#WERT!");
    assert_eq!(from_openformula("of:=#N/A"), "=#NV!");
    assert_eq!(from_openformula("of:=SUM([$Tabelle1.A1:.B2])"), "=SUM(Tabelle1!A1:B2)");
    assert_eq!(
        from_openformula("of:=SUM([$'Mein Blatt'.$A$1:.B2])"),
        "=SUM('Mein Blatt'!$A$1:B2)"
    );
    assert_eq!(from_openformula("of:=SUM([.A:.B])"), "=SUM(A1:B50000)");
    assert_eq!(from_openformula("of:=[.2:.4]"), "=A2:IV4");
}

const FOREIGN_CONTENT: &str = r##"<?xml version="1.0" encoding="UTF-8"?>
<office:document-content xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0" xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0" xmlns:number="urn:oasis:names:tc:opendocument:xmlns:datastyle:1.0" xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" xmlns:of="urn:oasis:names:tc:opendocument:xmlns:of:1.2" office:version="1.2">
<office:automatic-styles>
<number:number-style style:name="Nint"><number:number number:decimal-places="0" number:min-integer-digits="1"/></number:number-style>
<number:percentage-style style:name="Npct"><number:number number:decimal-places="0"/><text>%</text></number:percentage-style>
<number:currency-style style:name="Ncur"><number:number number:decimal-places="2"/><text> </text><number:currency-symbol>&#8364;</number:currency-symbol></number:currency-style>
<number:date-style style:name="Ndate"><number:day number:style="long"/><text>.</text><number:month number:style="long"/><text>.</text><number:year number:style="long"/></number:date-style>
<number:date-style style:name="Ndt"><number:day number:style="long"/><text>.</text><number:month number:style="long"/><text>.</text><number:year number:style="long"/><text> </text><number:hours number:style="long"/><text>:</text><number:minutes number:style="long"/></number:date-style>
<number:time-style style:name="Ntime"><number:hours number:style="long"/><text>:</text><number:minutes number:style="long"/></number:time-style>
<style:style style:name="ceBold" style:family="table-cell" style:data-style-name="Nint"><style:table-cell-properties fo:background-color="#DBE5F4" fo:border="0.5pt solid #000000" fo:wrap-option="wrap"/><style:paragraph-properties fo:text-align="center"/><style:text-properties fo:font-weight="bold"/></style:style>
<style:style style:name="cePct" style:family="table-cell" style:data-style-name="Npct"/>
<style:style style:name="ceCur" style:family="table-cell" style:data-style-name="Ncur"/>
<style:style style:name="ceDate" style:family="table-cell" style:data-style-name="Ndate"/>
<style:style style:name="ceDt" style:family="table-cell" style:data-style-name="Ndt"/>
<style:style style:name="ceTime" style:family="table-cell" style:data-style-name="Ntime"/>
<style:style style:name="ceParent" style:family="table-cell"><style:text-properties style:font-name="Georgia" fo:font-weight="bold"/></style:style>
<style:style style:name="ceChild" style:family="table-cell" style:parent-style-name="ceParent"><style:text-properties fo:font-style="italic"/></style:style>
<style:style style:name="ceMap" style:family="table-cell"><style:map style:condition="cell-content-is-between(1,5)" style:apply-style-name="ceBold"/></style:style>
<style:style style:name="coWide" style:family="table-column"><style:table-column-properties style:column-width="3cm"/></style:style>
<style:style style:name="roTall" style:family="table-row"><style:table-row-properties style:row-height="1.5cm"/></style:style>
<style:style style:name="taHidden" style:family="table"><style:table-properties table:display="false"/></style:style>
</office:automatic-styles>
<office:body><office:spreadsheet>
<table:table table:name="Tabelle1">
<table:table-column table:style-name="coWide"/><table:table-column table:style-name="coWide" table:number-columns-repeated="2"/>
<table:table-row table:style-name="roTall">
<table:table-cell office:value-type="string"><text:p>Hallo<text:s text:c="2"/>Welt<text:tab/>Ende</text:p></table:table-cell>
<table:table-cell table:style-name="ceBold" office:value-type="float" office:value="42"><text:p>42</text:p></table:table-cell>
<table:table-cell table:formula="of:=SUM([.A1:.A3])" office:value-type="float" office:value="0"/>
</table:table-row>
<table:table-row>
<table:table-cell table:style-name="ceDate" office:value-type="date" office:date-value="2025-01-15"><text:p>15.01.2025</text:p></table:table-cell>
<table:table-cell table:style-name="ceTime" office:value-type="time" office:time-value="PT09H15M00S"/>
<table:table-cell office:value-type="boolean" office:boolean-value="true"><text:p>TRUE</text:p></table:table-cell>
</table:table-row>
<table:table-row>
<table:table-cell table:style-name="cePct" office:value-type="percentage" office:value="0.25"/>
<table:table-cell table:style-name="ceCur" office:value-type="currency" office:value="9.5" office:currency="EUR"/>
<table:table-cell table:formula="of:=[$'Mein Blatt'.A1]*2" office:value-type="float" office:value="14"/>
</table:table-row>
<table:table-row>
<table:table-cell table:style-name="ceDt" office:value-type="date" office:date-value="2026-12-23T14:30:00"/>
<table:table-cell table:style-name="ceChild" office:value-type="string"><text:p>Text</text:p></table:table-cell>
<table:table-cell table:style-name="ceMap" office:value-type="float" office:value="3"/>
</table:table-row>
<table:table-row>
<table:table-cell table:number-columns-spanned="2" table:number-rows-spanned="1" office:value-type="string"><text:p>Verbunden</text:p></table:table-cell>
<table:covered-table-cell/>
<table:table-cell/>
</table:table-row>
<table:table-row table:number-rows-repeated="2"><table:table-cell office:value-type="string"><text:p>X</text:p></table:table-cell></table:table-row>
<table:table-row table:number-rows-repeated="1048576"><table:table-cell/></table:table-row>
<table:shapes><draw:frame draw:name="Chart1"/></table:shapes>
</table:table>
<table:table table:name="Mein Blatt" table:style-name="taHidden">
<table:table-row><table:table-cell office:value-type="float" office:value="7"/></table:table-row>
</table:table>
<table:content-validation table:name="Check"/>
</office:spreadsheet></office:body></office:document-content>"##;

fn foreign_ods() -> Vec<u8> {
    let styles = r##"<?xml version="1.0" encoding="UTF-8"?>
<office:document-styles xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" office:version="1.2"><office:font-face-decls><style:font-face style:name="Georgia" svg:font-family="'Georgia'"/></office:font-face-decls><office:styles><style:default-style style:family="table-cell"/></office:styles></office:document-styles>"##;
    let meta = r##"<?xml version="1.0" encoding="UTF-8"?>
<office:document-meta xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:meta="urn:oasis:names:tc:opendocument:xmlns:meta:1.0" xmlns:dc="http://purl.org/dc/elements/1.1/" office:version="1.2"><office:meta><dc:title>Fremd ODS</dc:title></office:meta></office:document-meta>"##;
    let settings = r##"<?xml version="1.0" encoding="UTF-8"?>
<office:document-settings xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:config="urn:oasis:names:tc:opendocument:xmlns:config:1.0" office:version="1.2"><office:settings><config:config-item-set config:name="ooo:configuration-settings"><config:config-item config:name="ActiveTable" config:type="string">Mein Blatt</config:config-item></config:config-item-set></office:settings></office:document-settings>"##;
    make_zip(&[
        ("mimetype", MIME_ODS),
        ("styles.xml", styles),
        ("meta.xml", meta),
        ("settings.xml", settings),
        ("content.xml", FOREIGN_CONTENT),
    ])
}

#[test]
fn imports_foreign_ods_with_styles_repeats_dates_and_notes() {
    let data = foreign_ods();
    let wb = import_ods(&data, "fremd.ods").unwrap();
    assert_eq!(wb.name, "Fremd ODS");
    assert_eq!(wb.sheets.len(), 2);
    assert_eq!(wb.active, 0);
    assert!(!wb.sheets[0].hidden);
    assert!(wb.sheets[1].hidden);
    assert_eq!(wb.sheets[1].name, "Mein Blatt");
    let sh = &wb.sheets[0];
    assert_eq!(sh.name, "Tabelle1");
    assert_eq!(sh.cells[&(1, 1)].input, "Hallo  Welt\tEnde");
    let b1 = &sh.cells[&(1, 2)];
    assert_eq!(b1.input, "42");
    assert_eq!(b1.format.number, NumberFormat::Integer);
    assert!(b1.format.bold && b1.format.wrap && b1.format.border);
    assert_eq!(b1.format.align, HAlign::Center);
    assert_eq!(b1.format.fill.as_deref(), Some("#dbe5f4"));
    assert_eq!(sh.cells[&(1, 3)].input, "=SUM(A1:A3)");
    let a2 = &sh.cells[&(2, 1)];
    assert_eq!(a2.input, "45672");
    assert_eq!(a2.format.number, NumberFormat::Date);
    let b2 = &sh.cells[&(2, 2)];
    assert_eq!(b2.format.number, NumberFormat::Time);
    let mut engine = Engine::new();
    assert_eq!(engine.display(&wb, 0, 2, 2), "09:15");
    assert_eq!(sh.cells[&(2, 3)].input, "WAHR");
    assert_eq!(sh.cells[&(3, 1)].input, "0.25");
    assert_eq!(sh.cells[&(3, 1)].format.number, NumberFormat::Percent);
    assert_eq!(sh.cells[&(3, 2)].input, "9.5");
    assert_eq!(sh.cells[&(3, 2)].format.number, NumberFormat::Currency);
    assert_eq!(sh.cells[&(3, 3)].input, "='Mein Blatt'!A1*2");
    let a4 = &sh.cells[&(4, 1)];
    assert_eq!(a4.format.number, NumberFormat::DateTime);
    assert_eq!(a4.input, format!("{}", calc::date_serial(2026, 12, 23, 14, 30, 0)));
    let b4 = &sh.cells[&(4, 2)];
    assert_eq!(b4.input, "Text");
    assert_eq!(b4.format.font.as_deref(), Some("Georgia"));
    assert!(b4.format.bold && b4.format.italic);
    assert_eq!(sh.cells[&(4, 3)].input, "3");
    assert!(sh.merges.contains(&[5, 1, 5, 2]));
    assert_eq!(sh.cells[&(5, 1)].input, "Verbunden");
    assert!(!sh.cells.contains_key(&(5, 2)));
    assert_eq!(sh.cells[&(6, 1)].input, "X");
    assert_eq!(sh.cells[&(7, 1)].input, "X");
    assert!((sh.column_width(1) - 3.0 * 96.0 / 2.54).abs() < 0.5, "{}", sh.column_width(1));
    assert!((sh.column_width(2) - 3.0 * 96.0 / 2.54).abs() < 0.5, "{}", sh.column_width(2));
    assert!((sh.row_height(1) - 1.5 * 96.0 / 2.54).abs() < 0.3, "{}", sh.row_height(1));
    for note in ["Datenüberprüfungen", "Diagramme und Zeichnungen", "Bedingte Formatierungen"] {
        assert!(sh.unsupported.iter().any(|n| n == note), "missing note {note}: {:?}", sh.unsupported);
    }
    assert_eq!(wb.sheets[1].cells[&(1, 1)].input, "7");
    assert_eq!(wb.sheets[1].cells[&(1, 1)].format, CellFormat::default());
    let total: usize = wb.sheets.iter().map(|s| s.cells.len()).sum();
    assert_eq!(total, 16);
    assert!(!sh.cells.keys().any(|(r, _)| *r > 7));
}

#[test]
fn imported_xlsx_basis_survives_ods_roundtrip_and_reports_missing_features() {
    let basis = strudel_core::xlsx::import_xlsx(
        include_bytes!("../../../testdata/alltag-calc.xlsx"),
        "alltag-calc.xlsx",
    )
    .unwrap();
    let all_notes = export_notes(&basis).join("\n");
    for needle in ["Diagramme", "bedingte Formatierungen"] {
        assert!(all_notes.contains(needle), "missing {needle} in notes: {all_notes}");
    }
    let mut with_more = basis.clone();
    with_more.sheets[0].shapes.push(strudel_core::calc::Shape {
        id: 1,
        kind: "rect".to_string(),
        x: 10.0,
        y: 10.0,
        w: 40.0,
        h: 20.0,
        fill: "#ffcc00".to_string(),
        line: "#000000".to_string(),
    });
    with_more.sheets[0].print_area = Some([1, 1, 3, 3]);
    let more_notes = export_notes(&with_more).join("\n");
    for needle in ["Formen und Zeichnungen", "Druckbereich"] {
        assert!(more_notes.contains(needle), "missing {needle} in notes: {more_notes}");
    }
    let mut expected = basis.clone();
    for sh in &mut expected.sheets {
        sh.charts.clear();
        sh.shapes.clear();
        sh.conditionals.clear();
        sh.validations.clear();
        sh.pivot = None;
        sh.print_area = None;
        sh.unsupported.clear();
    }
    let data = export_ods(&basis);
    let back = import_ods(&data, "alltag-calc.ods").unwrap();
    // Formulas may be written with ';' separators and localized booleans after
    // the ODS round trip, and date/time serials may carry full f64 precision.
    // Compare values, formats and layout instead of raw input strings.
    assert_eq!(expected.name, back.name);
    assert_eq!(expected.active, back.active);
    assert_eq!(expected.sheets.len(), back.sheets.len());
    let mut eng_a = Engine::new();
    let mut eng_b = Engine::new();
    for (si, (sa, sb)) in expected.sheets.iter().zip(back.sheets.iter()).enumerate() {
        assert_eq!(sa.name, sb.name, "sheet {si}");
        assert_eq!(sa.hidden, sb.hidden, "hidden sheet {si}");
        let mut keys: std::collections::BTreeSet<(u32, u32)> = sa.cells.keys().copied().collect();
        keys.extend(sb.cells.keys().copied());
        for key in keys {
            let (ca, cb) = (sa.cells.get(&key), sb.cells.get(&key));
            let (label, ca, cb) = (format!("sheet {si} cell {:?}", key), ca, cb);
            match (ca, cb) {
                (Some(a), Some(b)) => {
                    assert_eq!(a.format, b.format, "{label}: format");
                    if a.input.trim_start().starts_with('=') {
                        assert!(b.input.trim_start().starts_with('='), "{label}: formula lost: {}", b.input);
                    }
                }
                _ => panic!("{label}: cell presence differs: {ca:?} vs {cb:?}"),
            }
            let va = eng_a.cell_value(&expected, si, key.0, key.1);
            let vb = eng_b.cell_value(&back, si, key.0, key.1);
            let same = match (&va, &vb) {
                (Ok(Value::Number(x)), Ok(Value::Number(y))) => (x - y).abs() <= 1e-6 * x.abs().max(1.0),
                (Ok(Value::Text(x)), Ok(Value::Text(y))) => x == y,
                (Ok(Value::Bool(x)), Ok(Value::Bool(y))) => x == y,
                (Ok(Value::Empty), Ok(Value::Empty)) => true,
                (Err(x), Err(y)) => std::mem::discriminant(x) == std::mem::discriminant(y),
                _ => false,
            };
            assert!(same, "{label}: value {va:?} vs {vb:?}");
        }
        let mut ma = sa.merges.clone();
        let mut mb = sb.merges.clone();
        ma.sort();
        mb.sort();
        assert_eq!(ma, mb, "sheet {si}: merges");
        for c in sa.col_widths.keys().chain(sb.col_widths.keys()) {
            assert!(
                (sa.column_width(*c) - sb.column_width(*c)).abs() <= 0.51,
                "sheet {si} col {c}: width {} vs {}",
                sa.column_width(*c),
                sb.column_width(*c)
            );
        }
        for r in sa.row_heights.keys().chain(sb.row_heights.keys()) {
            assert!(
                (sa.row_height(*r) - sb.row_height(*r)).abs() <= 0.2,
                "sheet {si} row {r}: height {} vs {}",
                sa.row_height(*r),
                sb.row_height(*r)
            );
        }
    }
}

#[test]
fn huge_repeats_are_clamped_to_the_calc_limits() {
    let content = r##"<?xml version="1.0" encoding="UTF-8"?>
<office:document-content xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" office:version="1.2"><office:body><office:spreadsheet>
<table:table table:name="Viele"><table:table-row table:number-rows-repeated="60000"><table:table-cell office:value-type="string"><text:p>x</text:p></table:table-cell><table:table-cell office:value-type="string"><text:p>y</text:p></table:table-cell></table:table-row></table:table>
<table:table table:name="Breit"><table:table-row><table:table-cell table:number-columns-repeated="1024" office:value-type="string"><text:p>z</text:p></table:table-cell><table:table-cell office:value-type="string"><text:p>after</text:p></table:table-cell></table:table-row></table:table>
</office:spreadsheet></office:body></office:document-content>"##;
    let data = make_zip(&[("mimetype", MIME_ODS), ("content.xml", content)]);
    let wb = import_ods(&data, "gross.ods").unwrap();
    assert_eq!(wb.sheets.len(), 2);
    let viele = &wb.sheets[0];
    assert_eq!(viele.name, "Viele");
    assert_eq!(viele.cells.len(), MAX_CELLS_PER_SHEET);
    assert!(viele.cells.keys().all(|(r, c)| *r <= MAX_ROWS && *c <= MAX_COLS));
    assert!(
        viele.unsupported.iter().any(|n| n.contains("Weitere Zellen")),
        "{:?}",
        viele.unsupported
    );
    assert!(
        viele.unsupported.iter().any(|n| n.contains("Weitere Zeilen")),
        "{:?}",
        viele.unsupported
    );
    let breit = &wb.sheets[1];
    assert_eq!(breit.name, "Breit");
    assert_eq!(breit.cells.len(), MAX_COLS as usize);
    assert_eq!(breit.cells[&(1, 1)].input, "z");
    assert_eq!(breit.cells[&(1, MAX_COLS)].input, "z");
    assert!(!breit.cells.values().any(|c| c.input == "after"));
}

#[test]
fn bad_or_foreign_ods_files_are_rejected_with_clear_errors() {
    assert!(import_ods(b"", "x.ods").is_err());
    assert!(import_ods(b"PK\x03\x04kaputt", "x.ods").is_err());

    let no_content = make_zip(&[("mimetype", MIME_ODS)]);
    let err = import_ods(&no_content, "x.ods").unwrap_err();
    assert!(err.contains("content.xml"), "{err}");

    let odt = make_zip(&[
        ("mimetype", "application/vnd.oasis.opendocument.text"),
        (
            "content.xml",
            r#"<?xml version="1.0"?><office:document-content xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0"><office:body><office:text/></office:body></office:document-content>"#,
        ),
    ]);
    let err = import_ods(&odt, "x.odt").unwrap_err();
    assert!(err.contains(".odt"), "{err}");

    let broken = make_zip(&[("mimetype", MIME_ODS), ("content.xml", "<office:document-content><office:body>")]);
    let err = import_ods(&broken, "x.ods").unwrap_err();
    assert!(err.contains("beschädigt"), "{err}");

    // import_office routes ODF packages by content, not by extension.
    let imported = strudel_core::import_office(&foreign_ods(), "unbekannt.dat").unwrap();
    assert_eq!(imported.kind(), strudel_core::FileKind::Calc);
    assert!(matches!(imported, strudel_core::Imported::Calc(_)));
    let err = strudel_core::import_office(&odt, "brief.odt").unwrap_err();
    assert!(err.contains(".odt"), "{err}");
    let err = strudel_core::import_office(b"hello world", "kaputt.ods").unwrap_err();
    assert!(err.contains("beschädigt") && err.contains(".ods"), "{err}");
    let other_zip = make_zip(&[("foo.txt", "bar")]);
    let err = strudel_core::import_office(&other_zip, "archiv.zip").unwrap_err();
    assert!(err.contains(".ods"), "{err}");
}
