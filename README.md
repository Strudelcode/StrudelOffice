# StrudelOffice

Ihre Büro-Suite im Browser: **Writer** (Dokumente), **Calc** (Tabellen) und **Slides** (Präsentationen).
Alles ist in Rust geschrieben und als WebAssembly übersetzt – der Kern (Dokumentmodell, Tabellenberechnung, Formatierung, Speichern/Laden, Folienlogik) und die Oberfläche. Keine JavaScript-Frameworks, kein Server, kein Konto. Office-Dateien werden gelesen **und geschrieben** (.docx, .xlsx, .pptx).

**Vorschau:** https://strudeloffice-2lqdr6-preview.freebuff.site – nur die Vorschau ist veröffentlicht, nicht die Produktionsseite.

![Startseite](shots/t3-home.png)

## Was die drei Programme können

| Programm | Funktionen |
|---|---|
| **Writer** | **Import aus .docx und Export als .docx** (Überschriften, Absätze, Schrift/Größe/Fett/Kursiv/Unterstrichen, Farben, Ausrichtung, Aufzählungen und Nummerierungen, Tabellen, Bilder, Seitenumbrüche, Seitenformat mit Rändern, Kopf-/Fußzeile mit Seitenzahl, **Absatzrahmen**, **zwei Spalten**, **Textfelder an fester Stelle** und **einfache Formen** (Ellipse/Rechteck) mit Position und Größe), A4-Seiten mit **echten Seitenumbrüchen** (auch automatisch beim Tippen), Lineal und Seitenmarkierungen, Kopf- und Fußzeile, Seitenzahlen, Tabellen (Zeilen/Spalten editierbar), Bilder einfügen (von der Festplatte), Inhaltsverzeichnis aus Überschriften, Tippen, Fett/Kursiv/Unterstrichen/Durchgestrichen, Textfarbe und Hervorhebung, Schriftart und -grad, links/zentriert/rechts/Blocksatz, Aufzählung und Nummerierung, Einzug, **Formatvorlagen-Galerie** mit „Aa“-Vorschaukarten (Normal, Titel, Überschrift 1/2, Zitat), **Suchen und Ersetzen** in eigener Leiste (Strg+H oder Strg+F, Knopf „Suchen & Ersetzen“, Enter/Umschalt+Enter, Groß/Klein, Ersetzen/Alle ersetzen, Strg+Z, Treffer gelb markiert; Hinweis auf das Kürzel in der Leiste), **senkrechtes Lineal** mit Randbändern, Seitenränder, Hoch-/Querformat, Zoom-Schieber, **Seite wird bei schmalen Fenstern verkleinert dargestellt (Lineal bleibt sichtbar)**, Rechtschreibprüfung des Browsers, Undo/Redo, Drucken/PDF mit Seitenvorschau, **Register „Zeichnen“** (Rechteck, Ellipse, Linie, Pfeil mit Füll- und Linienfarbe, Liste, Löschen, rückgängig), **Register „Format übertragen“** (Pinsel für Schrift und Absatz), **Register „Hilfe“** (Kürzelübersicht, Sonderzeichen), **Kontextregister „Bild“** (Bild anklicken: Zuschneiden an acht Griffen oder in Prozentfeldern, Größe, Position, Umbruch Im Text/Quadrat links/Quadrat rechts/Hinter dem Text/Vor dem Text, Bild löschen; Export und Reimport in .docx) |
| **Calc** | **Import aus .xlsx und Export als .xlsx** (alle Blätter, Werte, Formeln als echte Formeln, **Blattbezüge** wie `Tabelle2!A1` und `'Mein Blatt'!A1`, Zahlen-, Datums-, Uhrzeit- und Datum-mit-Uhrzeit-Formate, Rahmen, Füllfarben, Schriftformate, **Designfarben aus dem Theme**, Spaltenbreiten, **Zeilenhöhen**, verbundene Zellen, Druckbereich), Raster mit 50.000 Zeilen × 256 Spalten, virtuelles Scrollen, Zelle bearbeiten, Formeln und über 70 Funktionen (SUMME, MITTELWERT, MIN, MAX, ANZAHL, WENN, WENNFEHLER, SVERWEIS, WVERWEIS, INDEX, VERGLEICH, RUNDEN, ABRUNDEN, AUFRUNDEN, ABS, HEUTE, DATUM, LÄNGE, LINKS, RECHTS, TEIL, VERKETTEN, TEXT, ZÄHLENWENN, SUMMEWENN, Text, Mathe, Datum …; deutsche und englische Namen, `;` oder `,` als Trenner, Dezimalkomma), **Zirkelbezug** zeigt `#ZKREIS!` mit Hinweis in der Statuszeile statt abzustürzen, **Bereich markieren** (Ziehen, Umschalt+Klick, Umschalt+Pfeile), Summe/Mittelwert/Anzahl der Auswahl in der Statusleiste, **Kopieren/Einfügen/Ausschneiden** für Bereiche, **Füllgriff** (Ziehen zum Füllen, Formeln werden angepasst), Zahlenformate (€, %, Dezimal, Ganzzahl, Datum, **Datum mit Uhrzeit**, **Uhrzeit**), Schrift, Farben, Rahmen, Ausrichtung, Zeilenumbruch, Spaltenbreite und Zeilenhöhe, **Diagramm aus der Auswahl** (Säulen, HTML/SVG; wird als **echtes Diagramm** in die .xlsx geschrieben und von dort wieder gelesen), **bedingte Formatierungen** (Zellwert-Regeln größer/größer-gleich/kleiner/kleiner-gleich/gleich/ungleich/zwischen, Text enthält, Farbskala mit drei Farben, **Formel**, **Datenbalken** mit Farbe, **Symbolsatz** mit Schwellen in Prozent; Füll- und Schriftfarbe, fett; eigene Regeln im Menüband „Formatvorlagen“ anlegen, bearbeiten und löschen; Import und Export), **Sortieren und Filtern** (A↓Z, Z↓A, **Autofilter** mit Häkchen-Liste je Spalte: Zeilen aus-/einblenden, „Filter löschen“, auch im Register „Daten“), **Format übertragen** (Pinsel für Schrift, Farben, Rahmen, Zahlenformat, Ausrichtung; per Doppelklick bleibt der Pinsel bis Esc aktiv), **Suchen und Ersetzen** über alle Blätter (Strg+H oder Strg+F, Knopf im Start-Register, Treffer markiert, Ersetzen einzeln/alle, Groß/Klein), **Blatt-Navigation** (◀◀ ◀ ▶ ▶▶) und **Kontextmenü auf dem Blattregister** (Umbenennen, Duplizieren, Löschen, Ausblenden, Einblenden; ausgeblendete Blätter mit `state="hidden"` in der .xlsx), **Datenbalken mit Farbverlauf**, mehrere Blätter mit Namen, Formelfehler-Prüfung, Zoom-Schieber, **Zeichnen**: Rechteck, Ellipse, Linie, Pfeil auf dem Blatt einfügen, verschieben, an den Griffen Größe ändern, mit Entf löschen, nach vorne/hinten anordnen (**rückgängig zu machen**, auch nach dem Einfügen aus dem Menüband; erscheinen in der Druckvorschau **auf jeder Seite, die sie berühren**, auch wenn sie über einem Seitenumbruch liegen), **Formen und Zeichnungen** werden als Zeichnungsobjekte in die .xlsx geschrieben und von dort gelesen, Drucken/PDF mit Seitenvorschau, Undo/Redo; Datum, Uhrzeit und Datum+Uhrzeit werden beim Tippen erkannt und passend formatiert. **Unbekannte Funktionen** zeigen `#NAME?(NAME)` und die Statuszeile nennt Funktion und Hinweis (Liste siehe „Nicht unterstützte Excel-Funktionen“) |
| **Slides** | **Import aus .pptx und Export als .pptx** (Folienreihenfolge, Textrahmen mit Position/Größe/Schrift, Bilder, einfache Formen, Notizen, Folienformat, **Designfarben aus dem Theme**, **Übergänge** (Überblenden, Schieben von links/rechts/oben/unten, Aufdecken, Auflösen), **Animationen mit Auslöser je Objekt**: Klick, Mit vorheriger, Danach), Folien mit 6 Layouts, Textfelder, Formen (Rechteck, rund, Ellipse, Dreieck, Pfeil, Linie), **Bilder einfügen**, Verschieben und Größe ändern, **Ausrichten** (links/zentriert/rechts/oben/mitte/unten), Ebenenreihenfolge, Folienreihenfolge ändern (Miniaturansichten), 6 Designs, Folienhintergrund, **Notizen** (auch im Präsentationsmodus mit N), Eigenschaftenbereich, **Übergänge** (Kein Übergang, Überblenden, Schieben von links/rechts/oben/unten, Aufdecken, Auflösen; werden importiert, exportiert und im Präsentationsmodus abgespielt; andere Übergänge aus fremden Dateien werden beim Import gemeldet), **Animationen** je Objekt (Erscheinen, Einfliegen von links/rechts/unten, Ausblenden, Verschwinden; Dauer und Auslöser einstellbar; Liste mit Reihenfolge je Folie; im Präsentationsmodus läuft jeder Klick-Schritt mit allen „Mit vorheriger“/„Danach“-Animationen ab, Zurück springt schrittweise), Präsentationsmodus im Vollbild (F5), Drucken/PDF (eine Folie pro Querformat-Seite), Undo/Redo, **Zwischenablage und Bearbeiten im Start-Register** (Einfügen, Ausschneiden, Kopieren, Rückgängig, Wiederholen als Knöpfe), **Zoomregler** in der Statuszeile (50–200 %), **einklappbare Seitenleiste** (Chevron und Statusknopf; unter 820 px als Überlagerung über der Bühne), **Suchen und Ersetzen** wie in Writer (Strg+H oder Strg+F, Knopf im Start-Register, Treffer gelb markiert, Ersetzen einzeln/alle, Rückgängig) |

Gemeinsam: Startseite mit Logo und den drei Programmen, Office-artiges Menüband mit den Registerkarten des Originals (Writer: Datei, Start, Einfügen, Zeichnen, Layout, Verweise, Format übertragen, Überprüfen, Ansicht, Hilfe – Calc: Datei, Start, Einfügen, Seitenlayout, Formeln, Daten, Überprüfen, Ansicht – Slides: Datei, Start, Einfügen, Zeichnen, Entwurf, Übergänge, Bildschirmpräsentation, Überprüfen, Ansicht), Datei-Bereich mit Zurück-Pfeil (Neu, Öffnen, Speichern, Speichern unter, Drucken, Exportieren), Rechtsklick-Menüs je Programm, Tooltips, Dialoge in Office-Optik, Statusleiste mit Zoom-Schieber und Ansichtswechsel, Druckvorschau mit „Drucken / Als PDF speichern“ in allen drei Programmen, **eigene schmale Titelleiste** (34 px: Logo, „StrudelOffice“ + Programmname, Dateiname, Speicherstatus, **Schnellzugriff** Speichern/Rückgängig/Wiederholen/Drucken mit Symbol und Tooltip in allen drei Programmen, drei Fensterknöpfe als Attrappe mit Hinweis), **schmale Fenster**: bei 320, 480, 640 und 800 px brechen die Registerkarten um, das Menüband klappt gestuft und weniger wichtige Gruppen in ein „…“-Menü – ohne waagerechten Überlauf, Autospeichern im Browser; **schmale Fenster in Writer**: Die Seite wird verkleinert dargestellt (Faktor 0,24–1,0), Lineal und Seitenränder bleiben sichtbar statt waagerecht zu scrollen; **in Slides** bleibt die Seitenleiste unter 820 px als Überlagerung erreichbar; **Speichern** schreibt die Office-Datei (.docx/.xlsx/.pptx), **Speichern unter** bietet zusätzlich die eigene Datei `.strudel.json` an; **Öffnen** liest beide Formen; alle Dateidialoge sind deutsch und nennen das Format.

## Vorher / Nachher

| | Vorher | Nachher |
|---|---|---|
| Startseite | ![vorher](shots/e2-home.png) | ![nachher](shots/t3-home.png) |
| Writer | ![vorher](shots/e2-writer.png) | ![nachher](shots/t3-writer.png) |
| Calc | ![vorher](shots/e2-calc.png) | ![nachher](shots/t3-calc.png) |
| Slides | ![vorher](shots/e2-slides.png) | ![nachher](shots/t3-slides.png) |

Neu (N): [Titelleiste mit Schnellzugriff](shots/n-schnellzugriff-writer.png) · Calc: [Suchen und Ersetzen über alle Blätter](shots/n-calc-suche.png), [Blatt-Navigation](shots/n-calc-blattnav.png), [Kontextmenü auf dem Blattregister](shots/n-calc-blattmenu.png), [ausgeblendetes Blatt mit „… 1“](shots/n-calc-blatt-ausgeblendet.png), [Datenbalken mit Farbverlauf](shots/n-calc-datenbalken.png), [dauerhaft aktives „Format übertragen“](shots/n-calc-painter-sticky.png) · Writer: [Bild markiert mit Griffen](shots/n-writer-bild-markiert.png), [Kontextregister „Bild“](shots/n-writer-bild-register.png), [Ziehen am Griff](shots/n-writer-bild-zug.png), [Zuschnitt](shots/n-writer-bild-zuschnitt.png), [Umbruch Quadrat links](shots/n-writer-bild-umbruch.png), [nach Reimport der .docx](shots/n-writer-bild-reimport.png)

Neu (M): [Writer: Register Zeichnen mit Formen](shots/m-writer-draw.png) · [Format übertragen](shots/m-writer-painter.png) · [Hilfe mit Kürzelübersicht](shots/m-writer-help.png) · schmale Fenster mit verkleinerter Seite: [480 px](shots/m-writer-480.png), [320 px](shots/m-writer-320.png) · Calc: [Autofilter mit Häkchen-Liste](shots/m-calc-filter.png), [gefilterte Zeilen](shots/m-calc-filtered.png), [Dialog mit Formel-, Datenbalken- und Symbolsatz-Regel](shots/m-calc-cf-dialog.png), [Blatt mit diesen Regeln](shots/m-calc-cf-rules.png), [neu geöffnet](shots/m-calc-reimport.png) · Slides: [Suchen und Ersetzen mit markiertem Treffer](shots/m-slides-find.png), [Seitenleiste als Überlagerung bei 700 px](shots/m-slides-700-sidebar.png)/[480 px](shots/m-slides-480-sidebar.png) · Gesamtprobe A–M: Writer [Druck](shots/m-gesamt-writer-print.png) · Calc [neu geöffnet](shots/m-gesamt-calc-reopen.png), [Druck](shots/m-gesamt-calc-print.png) · Slides [Präsentation](shots/m-gesamt-slides-present.png), [Druck](shots/m-gesamt-slides-print.png), [neu geöffnet](shots/m-gesamt-slides-reopen.png)

Neu (L): [Writer mit Formatvorlagen-Galerie und senkrechtem Lineal](shots/l-writer-1280.png) · [Suchen und Ersetzen mit markiertem Treffer](shots/l-writer-find.png) · Calc: [Dialog „Bedingte Formatierung“](shots/l-calc-cf-dialog.png), [Blatt mit Zellwert-, Text- und Farbskala-Regel](shots/l-calc-cf-rules.png) · Slides: [Start mit Zwischenablage/Bearbeiten, Zoom und Seitenleiste](shots/l-slides-1280.png), [160 % Zoom](shots/l-slides-zoom.png), [Seitenleiste zugeklappt](shots/l-slides-sidebar.png) · Titelleiste und Breiten: [Startseite 1280](shots/l-home-1280.png), Writer [800](shots/l-writer-800.png)/[640](shots/l-writer-640.png)/[480](shots/l-writer-480.png)/[320](shots/l-writer-320.png), Calc [800](shots/l-calc-800.png)/[640](shots/l-calc-640.png)/[480](shots/l-calc-480.png)/[320](shots/l-calc-320.png), Slides [800](shots/l-slides-800.png)/[640](shots/l-slides-640.png)/[480](shots/l-slides-480.png)/[320](shots/l-slides-320.png)

Neu (K): Optik-Vergleich [Writer](shots/k-vergleich-writer.png), [Calc](shots/k-vergleich-calc.png), [Slides](shots/k-vergleich-slides.png) (links Ist-Aufnahme, rechts Schema; Bewertung in [docs/OPTIK.md](docs/OPTIK.md)) · Alltagstest: Writer [lang](shots/k-alltag-writer-lang.png), [Druck](shots/k-alltag-writer-print.png), [neu geöffnet](shots/k-alltag-writer-reopen.png) · Calc [Import](shots/k-alltag-calc-import.png), [Diagramm](shots/k-alltag-calc-chart.png), [Druck](shots/k-alltag-calc-print.png), [neu geöffnet](shots/k-alltag-calc-reopen.png) · Slides [Animationen](shots/k-alltag-slides-anim.png), [Präsentation](shots/k-alltag-slides-present2.png), [Druck](shots/k-alltag-slides-print.png), [neu geöffnet](shots/k-alltag-slides-reopen.png) · [Startseite mit Leerlaufwerten](shots/k-home-leerlauf.png)

Neu (J): [Calc: Diagramm, bedingte Formatierung, Formen aus j-calc.xlsx](shots/j-calc-import.png) · [Diagramm erstellt](shots/j-calc-chart-open.png) · [Unbekannte Funktion #NAME?(FOOBAR) mit Statuszeile](shots/j-calc-unknown-fn.png) · Druckvorschau: [Seite 1 mit drei Formen](shots/j-calc-print-page1.png), [Seite 2 mit der Form über dem Seitenumbruch](shots/j-calc-print-page2.png) · [Slides: Übergänge](shots/j-slides-transitions.png) · [Präsentation mit Aufdecken](shots/j-slides-present-wipe.png) · [Writer: Rahmen, zwei Spalten, Textfeld, Form](shots/j-writer-import.png) · Speichern: [Calc](shots/j-calc-save.png), [Writer](shots/j-writer-save.png)

Neu (I): [Calc mit Blattbezügen, Funktionen und Hinweis auf Diagramm/bedingte Formatierung](shots/i-calc-import.png) · [Zirkelbezug #ZKREIS! mit Hinweis](shots/i-calc-cycle.png) · [Datum mit Uhrzeit und Uhrzeit selbst getippt](shots/i-calc-datetime.png) · [Formen rückgängig](shots/i-calc-shape-undo.png) · [Form auf Seite 2 der Druckvorschau](shots/i-calc-print-page2.png) · [Slides: Designfarben, Animationen mit Klick/Mit vorheriger](shots/i-slides-animationen.png) · Präsentation: [Schritt 0](shots/i-slides-present-0.png), [Klick 1](shots/i-slides-present-1.png), [Klick 2 (ausgeblendet)](shots/i-slides-present-2.png) · [Writer: Spalten und Textfeld übernommen, Hinweis](shots/i-writer-import.png) · Speichern unter: [Calc](shots/i-save-as-calc.png), [Slides](shots/i-save-as-slides.png), [Writer](shots/i-save-as-writer.png) · [Fehlerdialog](shots/i-error-modal.png)

Neu (H): [Datei öffnen mit Formatwahl](shots/h-open-dialog.png) · [Speichern unter in Writer (.docx oder .strudel.json)](shots/h-save-as-writer.png) · [Speichern unter in Calc](shots/h-save-as-calc.png) · [Speichern unter in Slides](shots/h-save-as-slides.png) · [Nach dem Speichern: Meldung mit Format](shots/h-saved-docx.png)

Neu (G): [Import .docx in Writer](shots/g-import-docx.png) · [Import .xlsx in Calc](shots/g-import-xlsx.png) · [Import .pptx in Slides](shots/g-import-pptx.png) · [Folie 3 mit Bild und Formen](shots/g-import-pptx-folie3.png) · [Fehlermeldung bei altem .doc-Format](shots/g-import-error-alt.png)

Neu (F2): [Calc Zeichnen](shots/f2-calc-draw.png) · [Calc Formen in der Druckvorschau](shots/f2-calc-print-shapes.png) · [Slides Animationen](shots/f2-slides-animations.png) · [Slides Präsentation mit Animation](shots/f2-slides-present-anim.png) · schmale Fenster: [Calc 480](shots/f2-narrow-calc-480.png), [Calc 640 mit „…“-Menü](shots/f2-narrow-calc-640.png), [Writer 800](shots/f2-narrow-writer-800.png), [Writer 640](shots/f2-narrow-writer-640.png), [Slides 640 mit „…“-Menü](shots/f2-narrow-slides-640.png), [Slides 480](shots/f2-narrow-slides-480.png) · Druckvorschau: [Writer](shots/f2-print-writer.png), [Slides](shots/f2-print-slides.png)

Weitere Bilder: [Calc mit Rechtsklick-Menü](shots/t3-calc-ctx.png) · [Writer-Druckvorschau](shots/t3-writer-print.png) · [Slides-Druckvorschau](shots/t3-slides-print.png) · [Präsentationsmodus mit Notizen](shots/t3-slides-present.png)

## Schnellstart

Voraussetzungen: Rust (stabil) mit Ziel `wasm32-unknown-unknown`, `wasm-bindgen` 0.2.130 und optional `wasm-opt` (Binaryen).

```bash
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130

./scripts/build.sh                          # Rust -> WebAssembly -> web/pkg
python3 -m http.server 3000 --directory web # lokal ansehen: http://localhost:3000
```

`scripts/build.sh` baut `strudel-web` im Release-Modus (`opt-level = "s"`, LTO, `panic = "abort"`, `strip`), erzeugt mit `wasm-bindgen --target web` die JS-Brücke, optimiert die `.wasm` mit `wasm-opt -Os` und schreibt `web/pkg/build-info.js` mit den exakten Paketgrößen.

Tests:

```bash
cargo test -p strudel-core   # 94 Tests: Writer (inkl. Seitenumbruch, Tabellen, Bilder, Inhaltsverzeichnis, Textfelder, Designfarben), Calc (inkl. Blattbezüge, Funktionen, Zirkelbezug, Datum+Uhrzeit, Füllgriff, Formen, Zeilenhöhen, Designfarben, verbundene Zellen, Diagramme, bedingte Formatierungen mit Formel/Datenbalken/Symbolsatz, unbekannte Funktionen), Slides (inkl. Bilder, Animationen mit Auslöser, Übergänge, Designfarben), Dateierkennung, Import von .docx/.xlsx/.pptx (inkl. Fehlerfälle, kaputte Dateien, Hinweise auf nicht Übernommenes), Export und Rundlauf (Import → Export → Import → Vergleich) für alle zwölf Testdateien
cargo run -p strudel-core --example export_testdata -- /tmp/export-out   # exportiert alle Testdateien und gibt Zeiten, Größen und Abweichungen aus
```

## Projektstruktur

```
Cargo.toml                     Workspace + Release-Profil
crates/strudel-core/           reine Rust-Logik, kein Browser, nativ testbar
  src/lib.rs                   Version, Dateierkennung (detect_kind), Dateigrenze
  src/writer.rs                Dokumentmodell, Formatierung, Listen, Vorlagen, JSON
  src/calc.rs                  Arbeitsmappe, Formel-Parser, Rechenwerk mit Cache, Funktionen, Zahlenformate
  src/slides.rs                Präsentation, Folien, Formen, Designs, Übergänge, JSON
  src/ooxml.rs                 ZIP-Leser (miniz_oxide) und -Schreiber, XML-Baum (quick-xml), XML-Schreiber, Basis64, Beziehungen
  src/docx.rs                  Import und Export .docx <-> Writer-Dokument
  src/xlsx.rs                  Import und Export .xlsx <-> Calc-Arbeitsmappe
  src/pptx.rs                  Import und Export .pptx <-> Slides-Präsentation
  src/roundtrip.rs             Rundlauf-Vergleich (Import -> Export -> Import -> Abweichungsliste)
  examples/export_testdata.rs  exportiert alle Dateien aus testdata/ und berichtet Zeiten und Abweichungen
crates/strudel-web/            Oberfläche in Rust (wasm-bindgen + web-sys)
  src/lib.rs                   App, Startseite, Kopfzeile, Menüband-Anpassung, Dialoge, Datei-Ein/Ausgabe, Benchmark
  src/writer_ui.rs             Writer-Oberfläche
  src/calc_ui.rs               Calc-Oberfläche (virtuelles Raster)
  src/slides_ui.rs             Slides-Oberfläche inkl. Präsentationsmodus
  src/print_ui.rs              Druckvorschau und Drucken/PDF (gemeinsam für alle drei Programme)
  src/dom.rs                   kleine DOM-/Browser-Helfer
  src/icons.rs                 SVG-Symbole
web/                           die fertige App (wird veröffentlicht)
  index.html, styles.css, assets/logo.svg, pkg/ (Build-Ergebnis)
worker/index.js                kleiner Worker, der die Dateien unter web/ ausliefert
freebuff-site.json             Manifest für die Veröffentlichung
scripts/build.sh               Build-Skript
docs/site.json                 Site-Kennung und Vorschau-Adresse
docs/LEISTUNG.md               Messverfahren und Messwerte
shots/                         Bildschirmfotos
testdata/                      Testdateien (.docx/.xlsx/.pptx) und make_testdata.py (erzeugt sie neu)
```

## Dateien: Speichern und Öffnen

Alle Dateidialoge sind deutsch und nennen das Format:

| Aktion | Was passiert |
|---|---|
| **Speichern** (Strg+S oder Datei → Speichern) | schreibt die Office-Datei: Writer `.docx`, Calc `.xlsx`, Slides `.pptx` – mit Namen `<Name>.docx/.xlsx/.pptx` in den Download-Ordner. Die Meldung nennt das Format, z. B. „… wurde als Writer-Dokument (.docx) in den Download-Ordner gespeichert.“ |
| **Speichern unter** (F12 oder Strg+Umschalt+S oder Datei → Speichern unter) | Dialog „Speichern unter“ mit Namensfeld und **Formatwahl**: „Writer-Dokument (.docx) – für andere Büroprogramme“ (bzw. Calc-Arbeitsmappe `.xlsx`, Slides-Präsentation `.pptx`) oder „StrudelOffice-Datei (.strudel.json) – nur für StrudelOffice“. Endungen werden nicht doppelt angehängt. |
| **Öffnen** (Strg+O, Datei → Öffnen oder „Datei öffnen“ auf der Startseite) | Dialog „Datei öffnen“ mit Formatwahl: Alle unterstützten Formate, nur Office-Dokumente (`.docx, .xlsx, .pptx`) oder nur StrudelOffice-Datei (`.strudel.json`). Der Dateidialog des Browsers filtert passend; erkennen kann StrudelOffice jede Datei am **Inhalt** (`format`: `strudel-writer`, `strudel-calc`, `strudel-slides`, oder ZIP mit Office-Inhalt). Eine Calc-Datei öffnet sich also auch dann richtig, wenn Sie gerade in Writer sind. |

Eine beschädigte, leere, zu große (über 32 MB) oder fremde Datei zeigt einen klaren Fehlerdialog und lässt das aktuelle Dokument unverändert. Zusätzlich speichert jede Änderung automatisch im Browser (`localStorage`: `strudel.writer.draft`, `strudel.calc.draft`, `strudel.slides.draft`). Beim nächsten Öffnen geht es dort weiter.

## Office-Dateien speichern (.docx, .xlsx, .pptx)

ZIP und XML werden vollständig in Rust geschrieben (`crates/strudel-core/src/ooxml.rs`, `docx.rs`, `xlsx.rs`, `pptx.rs`), es läuft kein JavaScript für den Export und es gibt keine neuen Abhängigkeiten. Die Dateien sind gültige Office-Open-XML-Pakete (ZIP-Einträge unkomprimiert gespeichert, das spart den Kompressor im WebAssembly-Paket). Geschrieben wird, was der Import auch liest:

| Programm | Wird geschrieben | Nicht enthalten (Grenzen) |
|---|---|---|
| **Writer** (.docx) | Überschriften (Titel, Überschrift 1/2 als Formatvorlagen) und Absätze, Schriftart, Schriftgröße, Fett/Kursiv/Unterstrichen, Text- und Hervorhebungsfarbe (Theme-Farben als feste Farben), links/zentriert/rechts/Blocksatz, Aufzählungen und Nummerierungen (bis 9 Ebenen), Tabellen mit Kopfzeile, Bilder (PNG/JPEG/GIF, als Datei eingebettet, mehrfach verwendete Bilder nur einmal), Seitenumbrüche, Seitenformat (A4 hoch/quer) mit Rändern, Kopf- und Fußzeile mit Seitenzahl-Feld (`PAGE`, z. B. „Seite 1“) | Spalten, Textfelder, Formen, Absatzrahmen, Fußnoten, Inhaltsverzeichnis-Felder, eingebettete Schriftarten; beim Import werden Textfelder und Spalten als Textfluss übernommen (mit Hinweis). Kopf-/Fußzeile gelten für das ganze Dokument. |
| **Calc** (.xlsx) | alle Blätter mit Namen, Werte (Zahl, Text, Wahr/Falsch), **Formeln als echte Formeln** (ohne zwischengespeichertes Ergebnis; beim Öffnen rechnet das Büroprogramm neu; Blattbezüge wie `Tabelle2!A1` und `'Mein Blatt'!A1` bleiben erhalten), Zahlen-, Datums-, Uhrzeit- und Datum-mit-Uhrzeit-Formate (Ganzzahl, Dezimal, Prozent, Datum, Datum mit Uhrzeit, Uhrzeit, Euro), Rahmen, Füllfarben, Schrift (Name, Größe, Fett/Kursiv/Unterstrichen, Farbe), Ausrichtung, Zeilenumbruch, Spaltenbreiten, **Zeilenhöhen** (`ht`/`customHeight`), verbundene Zellen, **Druckbereich** (`_xlnm.Print_Area`), eigenes Theme (`xl/theme/theme1.xml` mit StrudelOffice-Palette) | Formen/Zeichnungen auf dem Blatt, Diagramme, bedingte Formatierungen, Kommentare, Bilder (beim Import als Hinweis gemeldet); Zeilen ab 50.000 und Spalten ab 256 werden nicht geschrieben |
| **Slides** (.pptx) | Folienreihenfolge, Textrahmen (Titel, Inhalt, freie Textfelder) mit Position, Größe, Schriftgröße, Fett/Kursiv/Unterstrichen, Farbe, Ausrichtung, Aufzählungszeichen, Bilder, einfache Formen (Rechteck, rundes Rechteck, Ellipse, Dreieck, Pfeil, Linie) mit Füllung und Linie, Foliennotizen, Folienformat (z. B. 16:9 mit 1280 × 720), Folienhintergrund, Übergang **„Überblenden“** (fade), **Animationen je Objekt mit Auslöser** (Klick-Gruppen, „Mit vorheriger“/„Danach“; Erscheinen, Einfliegen von links/rechts/unten, Ausblenden, Verschwinden) als `<p:timing>`, Theme (`ppt/theme/theme1.xml` mit StrudelOffice-Palette) | Andere Übergänge als „Überblenden“ (beim Import als Hinweis gemeldet), weitere Animationseffekte (Bewegungspfade, Hervorheben), Tabellen, Diagramme, SmartArt, WordArt, Gruppen (beim Import aufgelöst) |

Rundlauf: Jede Datei aus `testdata/` wird importiert, exportiert, wieder importiert und Feld für Feld verglichen (Text, Absätze, Formatierung, Tabellen, Bilder; Zellwerte, Formeln, Formate, Rahmen, Farben, Breiten, verbundene Zellen, Druckbereich; Folienzahl, Textrahmen, Formen, Bilder, Notizen, Folienformat, Übergang). Der Vergleich steht in `src/roundtrip.rs` und läuft als Test mit; für alle sechs Dateien ist die Abweichungsliste **leer**. Die erzeugten Dateien werden zusätzlich mit unabhängigen Bibliotheken geöffnet (`python-docx`, `openpyxl`, `python-pptx`) und auf Inhalt geprüft; Word, LibreOffice und Google Docs wurden nicht direkt gestartet (siehe [docs/LEISTUNG.md](docs/LEISTUNG.md), Abschnitt 10).

**Testdateien und Beispiel:** `cargo run -p strudel-core --example export_testdata -- /tmp/export-out` schreibt alle Exporte nach `/tmp/export-out` und gibt Größe, Import-/Exportzeit und Abweichungen aus.

## Office-Dateien importieren (.docx, .xlsx, .pptx)

**Öffnen** (Datei → Öffnen, Strg+O, „Datei öffnen“ auf der Startseite) liest neben eigenen `.strudel.json`-Dateien auch Dokumente im neuen Office-Format. Das Dateiformat wird am **Inhalt** erkannt, nicht an der Endung: Eine `.xlsx`-Datei landet also in Calc, auch wenn sie „tabelle.docx“ heißt. ZIP und XML werden vollständig in Rust gelesen (`miniz_oxide`, `quick-xml`), es läuft kein JavaScript für den Import.

| Programm | Wird übernommen | Wird vereinfacht oder weggelassen |
|---|---|---|
| **Writer** (.docx) | Überschriften (Titel, Überschrift 1/2 als Formatvorlage), Absätze in Reihenfolge, Fett/Kursiv/Unterstrichen/Durchgestrichen, Schriftart, Schriftgröße, Text- und Hervorhebungsfarbe (**Designfarben** aus `theme1.xml` aufgelöst, mit Aufhellung/Abdunkeln), links/zentriert/rechts/Blocksatz, Aufzählungen und Nummerierungen (auch aus Stilvorlagen), Tabellen mit Kopfzeile, Bilder (als Daten-URL eingebettet), Seitenumbrüche, Seitenformat und Ränder, Kopf- und Fußzeile, Seitenzahl-Feld; **Textfelder** (Text als Absatz) und **Spalten** (als einspaltiger Fluss) bleiben als Text erhalten und werden im Hinweis nach dem Import genannt | Formen, Rahmen um Absätze, Fußnoten, Inhaltsverzeichnis-Felder, eingebettete Schriftarten; Spaltenlayout und Textfeld-Rahmen/Position entfallen (Hinweis). Kopf-/Fußzeile gelten für das ganze Dokument. |
| **Calc** (.xlsx) | alle Blätter mit Namen, Zellwerte (Zahlen, Text, Wahrheitswerte), Zahlenformate (€, %, Dezimal, Ganzzahl), **Datumsformate** (TT.MM.JJJJ), **Uhrzeit** (HH:MM) und **Datum mit Uhrzeit** (TT.MM.JJJJ HH:MM), **Formeln bleiben Formeln** (inkl. geteilter Formeln und **Blattbezügen** `Tabelle2!A1`, `'Mein Blatt'!A1`; Zirkelbezüge zeigen `#ZKREIS!`), Rahmen, Zellfüllung, Fett/Kursiv/Unterstrichen, Schriftfarbe und -größe (**Designfarben** aus `theme1.xml` für Schrift und Füllung), Ausrichtung, Zeilenumbruch, Spaltenbreiten, **Zeilenhöhen**, **verbundene Zellen** | Diagramme, Bilder, bedingte Formatierungen, Kommentare, Pivot-Tabellen, Datenüberprüfungen werden **nicht übernommen, aber nach dem Import als Hinweis genannt** („Nicht übernommen: …“); Funktionen, die der Rechenkern nicht kennt, zeigen `#NAME?`, unbekannte Blattnamen `#BEZUG!`. Zeilen ab 50.000 und Spalten ab 256 werden nicht übernommen. |
| **Slides** (.pptx) | Folien in richtiger Reihenfolge, Textrahmen (Titel, Inhalt, freie Textfelder) mit Größe, Position, Schriftgröße, Fett/Kursiv/Unterstrichen, Farbe, Ausrichtung, Aufzählungszeichen, Bilder, einfache Formen (Rechteck, rundes Rechteck, Ellipse, Dreieck, Pfeil, Linie) mit Füllung und Linie, Folienhintergrund, **Foliennotizen**, Folienformat (z. B. 16:9 mit 1280 × 720), der Übergang **„Überblenden“** (fade), **Designfarben** aus `theme1.xml` (Füllung, Linie, Textfarbe, mit Aufhellung/Abdunkeln aufgelöst), **Animationen** aus `<p:timing>` mit Auslöser je Objekt (Klick, Mit vorheriger, Danach; Erscheinen, Einfliegen von links/rechts/unten, Ausblenden, Verschwinden) | Andere Übergänge als „Überblenden“ und weitere Animationseffekte (Hervorheben, Bewegungspfade) werden nicht übernommen und **als Hinweis genannt**. Tabellen, Diagramme, SmartArt, WordArt, Gruppen werden vereinfacht (Gruppen aufgelöst) oder weggelassen. |

Fehlerfälle zeigen einen deutschen Dialog, das aktuelle Dokument bleibt unverändert, das Programm läuft weiter:

| Fall | Meldung (Auszug) |
|---|---|
| Altes Format `.doc`, `.xls`, `.ppt` | „Die Datei ist im älteren Office-Format (.doc) gespeichert. StrudelOffice öffnet nur die neuen Formate .docx, .xlsx und .pptx. Bitte öffnen Sie die Datei in einem Büroprogramm, speichern Sie sie im neuen Format …“ |
| Beschädigte Datei (abgeschnitten, kaputtes ZIP/XML) | „Die Datei ist beschädigt und konnte nicht gelesen werden.“ |
| Falscher Dateityp unter Office-Endung (z. B. Bild als `.docx`) | „Die Datei ist beschädigt oder keine echte .docx-Datei (ihr Inhalt passt nicht zur Endung) …“ |
| Fremde Datei (z. B. PDF, Text, ZIP ohne Office-Inhalt) | „Die Datei ist kein unterstütztes Office-Dokument …“ bzw. „Das Archiv enthält kein Writer-, Calc- oder Slides-Dokument.“ |
| Leere Datei | „Die Datei ist leer.“ |
| Zu große Datei (über 32 MB) | „… ist zu groß. StrudelOffice öffnet Dateien bis 32 MB.“ |

Schutz gegen bösartige Archive: höchstens 64 MB entpackt je Teil, 128 MB insgesamt, 4096 Einträge; verschlüsselte Dateien werden mit klarer Meldung abgelehnt.

**Testdateien:** In `testdata/` liegen `import-basis.docx/.xlsx/.pptx` (kleine Dateien mit bekannten Inhalten), `typisch-20-seiten.docx`, `typisch-5000-zellen.xlsx`, `typisch-20-folien.pptx` (für die Messung), die Alltagsdateien `alltag-calc.xlsx` (Blattbezüge, 27 Funktionen, Zirkelbezug, Datum+Uhrzeit, Zeilenhöhen, Designfarben, Diagramm, bedingte Formatierung), `alltag-slides.pptx` (Designfarben, Einblenden + Wischen, Klick-/Mit-vorheriger-Animationen) und `alltag-writer.docx` (zwei Spalten, Textfeld, Designfarbe) sowie Fehlerfälle (`kaputt.*`, `falsch.*`, `alt.doc/.xls/.ppt`, `leer.docx`, `zu-gross.docx`). Neu erzeugen mit:

```bash
pip install python-docx openpyxl python-pptx
python3 testdata/make_testdata.py
```

## Tastenkürzel

| Kürzel | Writer | Calc | Slides |
|---|---|---|---|
| Strg+S | Speichern | Speichern | Speichern |
| Strg+Umschalt+S / F12 | Speichern unter | Speichern unter | Speichern unter |
| Strg+O | Öffnen | Öffnen | Öffnen |
| Strg+H | Suchen und Ersetzen (eigene Leiste; der sichere Ersatz für Strg+F) | Suchen und Ersetzen über alle Blätter (eigene Leiste, Treffer markiert) | Suchen und Ersetzen (eigene Leiste, Treffer auf allen Folien markiert) |
| Strg+F | eigene Suchleiste (Hinweis in der Leiste, falls der Browser die Seitensuche zeigt) | eigene Suchleiste (wie Strg+H) | eigene Suchleiste (wie Strg+H) |
| Enter / Umschalt+Enter im Suchfeld | nächster / vorheriger Treffer (der Schreibzeiger bleibt im Feld) | nächster / vorheriger Treffer (auch aufs nächste Blatt) | nächster / vorheriger Treffer |
| Strg+Z / Strg+Y | Rückgängig / Wiederholen | Rückgängig / Wiederholen (auch bei offenem Dialog „Bedingte Formatierung“) | Rückgängig / Wiederholen |
| Strg+C / Strg+X / Strg+V | Kopieren / Ausschneiden / Einfügen (Browser-Zwischenablage) | Kopieren / Ausschneiden / Einfügen (Zellen) | Objekt kopieren / ausschneiden / einfügen (Knöpfe im Start-Register) |
| Strg+B / Strg+I / Strg+U | Fett / Kursiv / Unterstrichen | Fett / Kursiv / Unterstrichen | Fett / Kursiv / Unterstrichen |
| Pfeiltasten, Enter, Tab | – | Zelle wechseln; im Editor: Enter = übernehmen und runter, Umschalt+Enter = hoch, Tab = rechts, Umschalt+Tab = links, Esc = abbrechen | Ausgewähltes Objekt verschieben (Umschalt = 10 px) |
| Tab / Umschalt+Tab / Enter in Tabellen | nächste / vorige Zelle, Zeile darunter; am Tabellenende neue Zeile | – | – |
| Tab in der Formelzeile | – | übernehmen und rechts (Umschalt+Tab: links); Enter übernimmt und geht runter | – |
| Entf | – | Zelleninhalt oder gewählte Form löschen | Ausgewähltes Objekt löschen |
| F2 / Enter | – | Zelle bearbeiten | Text des Objekts bearbeiten |
| F5 / Umschalt+F5 | – | – | Präsentation ab erster / ab aktueller Folie |
| Esc | Datei-Bereich oder Suchleiste schließen, Format übertragen abbrechen, Bildmarkierung aufheben | Editor abbrechen, Form abwählen, Format übertragen abbrechen (auch die dauerhafte Aktivierung), Suchleiste schließen, Datei-Bereich schließen | Auswahl aufheben, Präsentation beenden, Suchleiste schließen |
| Strg+D | – | – | Objekt duplizieren |
| Strg+P | Druckvorschau / Drucken | Druckvorschau / Drucken | Druckvorschau / Drucken |
| Strg+Pos1 / Strg+Ende | Anfang / Ende des Textes | A1 / – | – |
| Strg+Enter | Seitenumbruch einfügen | – | – |
| Strg+A | gesamten Text markieren | genutzten Bereich markieren | – |
| Umschalt+Pfeile | – | Auswahl erweitern | – |

**Strg+N** öffnet der Browser selbst (neues Fenster); Webseiten können das in Chromium nicht abfangen. Ersatz: „Datei → Neu“. **Strg+F** fängt Writer ab und öffnet die eigene Suchleiste; lässt ein Browser das nicht zu oder zeigt zusätzlich seine Seitensuche, ist **Strg+H** der sichere Weg (der Hinweis steht in der Suchleiste). „Format übertragen“ (Writer und Calc) wird mit Esc oder einem Tabwechsel beendet; in Calc bleibt es nach einem Doppelklick auf den Pinsel bis Esc aktiv. Im Dialog „Bedingte Formatierung“ übernimmt Enter die Regel (bzw. „Änderung übernehmen“) und Esc schließt; auf dem Zoomregler in Slides gehen Pfeiltasten, Pos1 (50 %) und Ende (200 %).

Im Präsentationsmodus: → / Leertaste = nächster Schritt (Animation oder Folie), ← = zurück, Pos1 / Ende = erste / letzte Folie, N = Notizen ein-/ausblenden, Esc = beenden.

Rechtsklick: In allen drei Programmen öffnet ein Rechtsklick ein Kontextmenü (z. B. Ausschneiden/Kopieren/Einfügen, Fett, Rahmen, Seitenumbruch, Tabelle/Bild einfügen, Diagramm, Objekt duplizieren/löschen/Ebenen). In Calc öffnet ein Rechtsklick auf ein Blattregister ein eigenes Menü (Blatt umbenennen, duplizieren, löschen, ausblenden, ausgeblendete wieder einblenden, neues Blatt). In Eingabefeldern erscheint weiterhin das Menü des Browsers.

## Logo ersetzen

Das Logo liegt als eine Datei unter `web/assets/logo.svg` und wird auf der Startseite, im Kopfbereich und als Favicon verwendet. Überschreiben Sie die Datei mit Ihrem eigenen SVG (quadratisch, z. B. 64 × 64) und bauen Sie neu bzw. laden Sie die Seite neu. Die Farben der Oberfläche stehen oben in `web/styles.css` (`--accent` je Programm).

## Veröffentlichen (Vorschau)

Die Vorschau läuft als statische Site auf Cloudflare (Sites): `worker/index.js` liefert `env.ASSETS.fetch(request)` aus, `assetsDirectory` ist `web`. Veröffentlicht wird nur die Umgebung `preview`; die Produktionsseite bleibt unveröffentlicht.

- Site-Kennung: `7c1e5a52-3b6d-4f0e-9a4c-5f8b2d1e6a90` (siehe `docs/site.json`)
- Vorschau: https://strudeloffice-2lqdr6-preview.freebuff.site

## Leistung

Gemessen in Chromium auf der Vorschau (siehe [docs/LEISTUNG.md](docs/LEISTUNG.md) für Verfahren und alle Werte; Optik-Abgleich in [docs/OPTIK.md](docs/OPTIK.md)):

| Messgröße | Wert |
|---|---|
| WebAssembly (Rust, mit `wasm-opt -Os`) | 1.320 KB (1.351.253 B, komprimiert 513 KB) |
| JavaScript-Brücke (wasm-bindgen) | 49 KB (komprimiert 9 KB) |
| Stylesheet | 71 KB (komprimiert 14 KB) |
| Leerlauf (30 s nichts tun), CPU / JS-Speicher mit geöffneter Datei | Writer 0,18 % / 2,31 MB · Calc 0,11 % / 2,28 MB · Slides 0,06 % / 2,26 MB – kein Zuwachs, keine Fehlermeldung (Abschnitt 17 in docs/LEISTUNG.md) |
| Seite bereit (DOMContentLoaded), warm / kalt | 0,07–0,20 s / 0,18–0,24 s |
| Erster Bildschirm sichtbar („Startbereit“), warm / kalt | 0,17–0,26 s / 0,26 s |
| Export aus dem geöffneten Dokument (Klick bis Download fertig), 20 Seiten .docx / 5.000 Zellen .xlsx / 20 Folien .pptx | 0,03 s / 0,04–0,07 s / 0,03–0,05 s |
| DOM-Knoten: Startseite / Writer / Calc / Slides | 207 / 235 / 479 / 251 |
| Import (bis Anzeige fertig): 20 Seiten .docx / 5.000 Zellen .xlsx / 20 Folien .pptx | 0,05–0,08 s / 0,07–0,14 s / 0,04–0,06 s |
| Sichtbare Zellen im Calc-Raster (von 2,6 Mio.) | 162 |
| JS-Speicher (Heap), nach erzwungener Bereinigung | ca. 2,6 MB (Import ändert das langfristig nicht; die früheren 3,8–4,2 MB waren nur noch nicht bereinigter Speicher) |
| Calc: Klick / Editor öffnen / Enter (übernehmen + neu zeichnen) | 3,6 / 5,6 / 5,4 ms |
| 50.000 Zeilen, 250.000 Zellen (200.000 Formeln): erstes Rechnen / nach einer Änderung / Lesen ohne Änderung | 422 / 394 / 51 ms (20.000 Zeilen: 216 / 158 / 15 ms) |

## Grenzen

- Writer: Seitenumbrüche werden aus Absatzhöhen geschätzt (kein Satzspiegel wie in Word); Text in Tabellen ist nicht Teil der Seitenzählung. Kopf-/Fußzeile und Seitenzahl gelten für das ganze Dokument. Bilder lassen sich über das Kontextregister „Bild“ oder direkt an acht Griffen zuschneiden, in der Größe ändern (Seitenverhältnis bleibt), verschieben und mit Umbruch einfügen (Im Text, Quadrat links, Quadrat rechts, Hinter dem Text, Vor dem Text; Export und Reimport in .docx). Der Textfluss um ein verankertes Bild wird in der Seitenansicht nur angenähert (die Seite bricht weiterhin nach Absatzhöhen um); bei „Quadrat rechts“ steht der X-Versatz nach dem Reimport auf 0. Ein Kontextregister für Tabellen fehlt.
- Calc: Formen sind nur Rechteck, Ellipse, Linie und Pfeil (kein Dreieck, kein Text in Formen, kein Drehen). Formen sind rückgängig zu machen und erscheinen in der Druckvorschau auf jeder Seite, die sie berühren (auch auf beiden Seiten eines Seitenumbruchs; die Druckseiten werden an Formen erweitert, die unter/neben den Daten liegen); die Lage wird dabei über Zeilen-/Spaltenmaße umgerechnet. Diagramme werden als Säulendiagramm geschrieben; andere Diagrammarten (Linie, Kreis, …) werden beim Import als Säulendiagramm übernommen und in der Meldung genannt. Bedingte Formatierungen als Zellwert-Regeln (größer, größer oder gleich, kleiner, kleiner oder gleich, gleich, ungleich, zwischen), Text enthält, Farbskala (3 Farben: klein – Mitte – groß), Formel (Bezüge werden je Zelle angepasst), Datenbalken (Farbverlauf, Tiefst-/Höchstwert automatisch) und Symbolsatz (3 Symbole ▲ ● ▼, Schwellen in Prozent); andere Regelarten aus fremden Dateien werden beim Import genannt, aber nicht übernommen. Der Autofilter blendet Zeilen nur zur Anzeige aus (nicht gespeichert oder exportiert); „Format übertragen“ überträgt einmalig auf den markierten Zielbereich, nach einem Doppelklick auf den Pinsel bleibt es bis Esc aktiv. Suchen und Ersetzen arbeitet auf dem Rohtext (Zellinhalt und Formel) aller Blätter; Blätter lassen sich über ◀◀ ◀ ▶ ▶▶ wechseln, per Rechtsklick umbenennen, duplizieren, löschen und ausblenden (ausgeblendete Blätter stehen in der .xlsx mit `state="hidden"`, mindestens ein Blatt bleibt sichtbar). Formen in Calc nur Rechteck, Ellipse, Linie, Pfeil. „Seitenlayout“ bietet Drucken/PDF und die Seitenaufteilung, keine freien Seitenumbrüche. Zahlen werden mit deutschem Dezimalkomma angezeigt; in Formeln gilt das Komma als Dezimaltrennzeichen, wenn ein Semikolon vorkommt, keine Klammern vorkommen oder die Funktion nur ein Argument hat, sonst trennt es Argumente (englische Art).
- Slides: Animationen sind Erscheinen, Einfliegen (links/rechts/unten), Ausblenden und Verschwinden mit den Auslösern Klick, Mit vorheriger und Danach; keine Bewegungspfade oder Hervorhebungen. Übergänge: Überblenden, Schieben von links/rechts/oben/unten, Aufdecken, Auflösen; andere (z. B. Zoom, Zufall, Splittern) werden beim Import genannt, aber nicht übernommen. Nach einer Ausblend-Animation wird das Objekt aus dem DOM entfernt und beim Neuzeichnen/Zurückblättern sauber wieder mit voller Deckkraft dargestellt (kein Rest mit Deckkraft 0). Suchen und Ersetzen durchsucht die Textobjekte aller Folien (Notizen nicht).
- Drucken/PDF nutzt den Druckdialog des Browsers („Als PDF speichern“); es wird keine PDF-Datei in Rust erzeugt. Geprüft wurde mit dem PDF-Druck von Chromium (Playwright).
- Schmale Fenster: ab 900 px brechen die Registerkarten um; bei 320, 480, 640 und 800 px klappt das Menüband gestuft (zuletzt mit „…“-Menü), ohne waagerechten Überlauf (in Runde L geprüft). In Writer wird die Seite bei schmalen Fenstern verkleinert dargestellt (Faktor 0,24–1,0), waagerechtes und senkrechtes Lineal bleiben sichtbar; „Seitenbreite“ setzt die Seite wieder auf 100 %. In Slides öffnet die Seitenleiste unter 820 px als Überlagerung über der Bühne.
- Optik (siehe docs/OPTIK.md): Die schmale Titelleiste mit Logo, Dateiname und drei Fensterknöpfen ist eine eigene Leiste; die Fensterknöpfe sind eine Attrappe (das Fenster gehört dem Browser) und sagen das per Hinweis. Alle drei Programme haben eine Schnellzugriffleiste in der Titelleiste (Speichern, Rückgängig, Wiederholen, Drucken). Writer hat die Register „Zeichnen“, „Format übertragen“ und „Hilfe“, die verkleinerte Seitendarstellung und das Kontextregister „Bild“ (Zuschnitt, Größe, Position, Umbruch); es fehlen weiterhin das Register „Sendungen“, ein Kontextregister für Tabellen und ein echtes Satzspiegel-Layout. Calc hat „Format übertragen“ (per Doppelklick bis Esc aktiv), Sortieren/Autofilter, bedingte Formatierungen mit Formel, Datenbalken (Farbverlauf) und Symbolsatz, Suchen/Ersetzen über alle Blätter sowie Blatt-Navigation mit Kontextmenü; es fehlen Datenbefehle wie „Text in Spalten“, bearbeitbare Diagramme und Pivot-Tabellen. Slides hat Suchen/Ersetzen und eine auch unter 820 px erreichbare Seitenleiste; es fehlen Handzettel-Druck, Folienmaster und eine Animations-Zeitachse. Die ehrliche Lückenliste mit Aufwand (klein/mittel/groß) steht in `docs/OPTIK.md` unter „Was noch fehlt“.
- Import und Export: Siehe Tabellen oben. Beim Import nicht übernommen und **als Hinweis genannt** werden: Bilder/andere Diagrammarten/Pivot/Sparklines (.xlsx), Textfelder mit Sonderformen und andere Formen als Rechteck/Ellipse/Linie/Pfeil sowie mehr als zwei Spalten (.docx), andere Übergänge als die sieben oben und weitere Animationseffekte (z. B. Bewegungspfade; .pptx). Unbekannte Funktionen in Formeln zeigen `#NAME?(NAME)` und die Statuszeile nennt Funktion und Hinweis, unbekannte Blattnamen `#BEZUG!`, Zirkelbezüge `#ZKREIS!` mit Hinweis. Designfarben werden beim Import in feste Farben aufgelöst (mit Aufhellung/Abdunkeln); beim Export schreibt jede Datei ein eigenes Theme mit der StrudelOffice-Palette.
- Was technisch nicht exportiert wird (z. B. Bilder in Calc, andere Formen als Rechteck/Ellipse/Linie/Pfeil, andere Diagrammarten), wird beim Speichern in der Meldung genannt („Nicht exportiert: …“), nicht stillschweigend weggelassen. Office-Dateien werden nicht komprimiert (ZIP-Methode „gespeichert“), sie sind daher etwas größer als mit Kompression. Word, LibreOffice und Google Docs wurden nicht direkt auf einem Rechner gestartet; geprüft wurde mit unabhängigen Bibliotheken (python-docx/openpyxl/python-pptx) und dem eigenen Rundlauf. LibreOffice ließ sich in der Arbeitsumgebung nicht starten (keine Rechte, kein Netz für den Download, Startfehler der UNO-Bibliothek – siehe docs/LEISTUNG.md).
- Formeln werden bei jeder Änderung vollständig neu berechnet (mit Zwischen-Cache); bei sehr großen Blättern dauert das proportional zur Zahl der Formeln.
- Keine Zusammenarbeit mehrerer Personen, keine Makros, keine Cloud-Ablage.

## Nicht unterstützte Excel-Funktionen

Unterstützt werden (deutsche und englische Namen, `;` oder `,` als Trenner):
WENN/IF, WENNFEHLER/IFERROR, SUMME/SUM, MITTELWERT/AVERAGE, MIN, MAX, ANZAHL/COUNT, ANZAHL2/COUNTA, PRODUKT/PRODUCT,
MEDIAN, UND/AND, ODER/OR, NICHT/NOT, RUNDEN/ROUND, AUFRUNDEN/ROUNDUP, ABRUNDEN/ROUNDDOWN, ABS, GANZZAHL/INT, REST/MOD,
WURZEL/SQRT, POTENZ/POWER, VORZEICHEN/SIGN, EXP, LN, LOG/LOG10, PI, HEUTE/TODAY, DATUM/DATE, TEXT, LÄNGE/LEN,
LINKS/LEFT, RECHTS/RIGHT, TEIL/MID, GROSS/UPPER, KLEIN/LOWER, GLÄTTEN/TRIM, VERKETTEN/CONCATENATE/CONCAT/TEXTKETTE,
WERT/VALUE, ZÄHLENWENN/COUNTIF, SUMMEWENN/SUMIF, MITTELWERTWENN/AVERAGEIF, SVERWEIS/VLOOKUP, WVERWEIS/HLOOKUP,
INDEX, VERGLEICH/MATCH.

**Nicht unterstützt** (Ergebnis `#NAME?(NAME)` mit Funktionsnamen in der Zelle und Hinweis in der Statuszeile; Export
schreibt die Formel unverändert, damit die fremde Anwendung sie rechnen kann):

| Gruppe | Funktionen (Beispiele) |
|---|---|
| Suchen/Verweisen | XVERWEIS/XLOOKUP, VERWEIS/LOOKUP, INDIREKT/INDIRECT, BEREICH.VERSCHIEBEN/OFFSET, ADRESSE/ADDRESS, WAHL/CHOOSE |
| Summieren/Bedingung | WENNS/IFS, SUMMEWENNS/SUMIFS, ZÄHLENWENNS/COUNTIFS, MITTELWERTWENNS/AVERAGEIFS, SUMMENPRODUKT/SUMPRODUCT, DBSUMME/DSUM |
| Statistik | RANG/RANK, KGRÖSST/LARGE, KKLEINSTE/SMALL, VARIANZ/VAR, STABW/STDEV, ZUFALLSZAHL/RAND, ZUFALLSBEREICH/RANDBETWEEN |
| Datum/Zeit | JAHR/YEAR, MONAT/MONTH, TAG/DAY, STUNDE/HOUR, MINUTE/MINUTE, SEKUNDE/SECOND, WOCHENTAG/WEEKDAY, TAGE/DAYS, NETTOARBEITSTAGE/NETWORKDAYS, ARBEITSTAG/WORKDAY |
| Text | FINDEN/FIND, SUCHEN/SEARCH, WECHSELN/SUBSTITUTE, WIEDERHOLEN/REPT, ERSETZEN/REPLACE, ZEICHEN/CHAR, CODE, TEXTNACH/TEXTVOR |
| Technisch | ZEILE/ROW, SPALTE/COLUMN, ROMAN, ARABISCH, KURZ, QUOTIENT, OGRAD/ISODD, GERADE/ISEVEN, DBANZAHL/DCOUNT |

Alle übrigen Funktionen werden genauso behandelt: kein stilles `#NAME?`, sondern `#NAME?(Funktionsname)` und der
Statuszeilen-Hinweis „Nicht unterstützte Funktion: NAME. Die Zelle zeigt den Namen in #NAME?(…). Bitte Schreibweise
prüfen oder die Funktion meiden.“ Die Liste ist in `calc.rs` an `CalcError::Name` und `Engine::unknown_functions`
gebunden; `calc::tests_j::readme_unsupported_function_list_matches_the_engine` prüft Beispiele aus jeder Gruppe.
