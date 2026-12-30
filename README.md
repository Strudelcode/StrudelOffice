# StrudelOffice

Ihre Büro-Suite im Browser: **Writer** (Dokumente), **Calc** (Tabellen) und **Slides** (Präsentationen).
Alles ist in Rust geschrieben und als WebAssembly übersetzt – der Kern (Dokumentmodell, Tabellenberechnung, Formatierung, Speichern/Laden, Folienlogik) und die Oberfläche. Keine JavaScript-Frameworks, kein Server, kein Konto. Office-Dateien werden gelesen **und geschrieben** (.docx, .xlsx, .pptx).

**Vorschau:** https://strudeloffice-2lqdr6-preview.freebuff.site – nur die Vorschau ist veröffentlicht, nicht die Produktionsseite.

![Startseite](shots/t3-home.png)

## Was die drei Programme können

| Programm | Funktionen |
|---|---|
| **Writer** | **Import aus .docx und Export als .docx** (Überschriften, Absätze, Schrift/Größe/Fett/Kursiv/Unterstrichen, Farben, Ausrichtung, Aufzählungen und Nummerierungen, Tabellen, Bilder, Seitenumbrüche, Seitenformat mit Rändern, Kopf-/Fußzeile mit Seitenzahl, **Absatzrahmen**, **zwei Spalten**, **Textfelder an fester Stelle** und **einfache Formen** (Ellipse/Rechteck) mit Position und Größe), A4-Seiten mit **echten Seitenumbrüchen** (auch automatisch beim Tippen), Lineal und Seitenmarkierungen, Kopf- und Fußzeile, Seitenzahlen, Tabellen (Zeilen/Spalten editierbar), Bilder einfügen (von der Festplatte), Inhaltsverzeichnis aus Überschriften, Tippen, Fett/Kursiv/Unterstrichen/Durchgestrichen, Textfarbe und Hervorhebung, Schriftart und -grad, links/zentriert/rechts/Blocksatz, Aufzählung und Nummerierung, Einzug, **Formatvorlagen-Galerie** mit „Aa“-Vorschaukarten (Normal, Titel, Überschrift 1/2, Zitat), **Suchen und Ersetzen** in eigener Leiste (Strg+H oder Strg+F, Knopf „Suchen & Ersetzen“, Enter/Umschalt+Enter, Groß/Klein, Ersetzen/Alle ersetzen, Strg+Z, Treffer gelb markiert; Hinweis auf das Kürzel in der Leiste), **senkrechtes Lineal** mit Randbändern, Seitenränder, Hoch-/Querformat, Zoom-Schieber, **Seite wird bei schmalen Fenstern verkleinert dargestellt (Lineal bleibt sichtbar)**, **Rechtschreibprüfung** (eigenes Fenster, rote Wellenlinien, Vorschläge, eigenes Wörterbuch; Deutsch und Englisch), Undo/Redo, Drucken/PDF mit Seitenvorschau, **Register „Zeichnen“** (Rechteck, Ellipse, Linie, Pfeil mit Füll- und Linienfarbe, Liste, Löschen, rückgängig), **Register „Format übertragen“** (Pinsel für Schrift und Absatz), **Register „Hilfe“** (Kürzelübersicht, Sonderzeichen), **Kontextregister „Bild“** (Bild anklicken: Zuschneiden an acht Griffen oder in Prozentfeldern, Größe, Position, Umbruch Im Text/Quadrat links/Quadrat rechts/Eng/Hinter dem Text/Vor dem Text, Bild löschen; Export und Reimport in .docx), **Kontextregister „Tabelle“** (Zeile/Spalte einfügen/löschen, Zellen verbinden/teilen, Rahmen an/aus, Kopfzeile wiederholen), **Fußnoten** und **Inhaltsverzeichnis** (Register „Verweise“; Sprung zu Einträgen; echtes TOC-Feld in .docx), **Kommentare** mit Antworten, erledigt/öffnen und Autor, **Änderungen verfolgen** (Anzeige Alle/Ohne Markierungen/Original, Übernehmen/Ablehnen einzeln/alle), **Register „Sendungen“** (Empfängerliste, Platzhalter einfügen, Seriendruck mit einem Dokument je Empfänger und Druck aller), **„Seite einrichten“** (A4/A5/Letter/eigenes Maß, Ränder, Bundsteg, Spiegelränder, Kopf-/Fußzeilenabstand) |
| **Calc** | **Import aus .xlsx, .ods und CSV/TSV und Export als .xlsx, .ods und CSV** (ODS: alle Blätter, Werte, Formeln als OpenFormula, Zahlen-, Datums-, Uhrzeit- und Datum-mit-Uhrzeit-Formate, Rahmen, Füllfarben, Schrift, Ausrichtung, Zeilenumbruch, Spaltenbreiten, Zeilenhöhen, verbundene Zellen, ausgeblendete Blätter; Diagramme, Formen, bedingte Formatierungen, Datenüberprüfungen, Pivot-Verknüpfung und Druckbereich werden nicht exportiert und als Hinweis genannt; Import übernimmt Zellwerte, Formeln, Formate, Rahmen, Farben, Schrift, Breiten, Höhen, Verbindungen und ausgeblendete Blätter; ODT und ODP werden noch nicht geöffnet; CSV: ein Blatt, Trennzeichen `;`/`,`/Tabulator wird erkannt, Zeichensatz UTF-8/UTF-16/Windows-1252, Datum und Formeln werden erkannt; Export nur aktuelles Blatt mit angezeigten Werten statt Formeln, in Deutsch/Russisch mit `;`, in Englisch mit `,`; .xlsx: alle Blätter, Werte, Formeln als echte Formeln, **Blattbezüge** wie `Tabelle2!A1` und `'Mein Blatt'!A1`, Zahlen-, Datums-, Uhrzeit- und Datum-mit-Uhrzeit-Formate, Rahmen, Füllfarben, Schriftformate, **Designfarben aus dem Theme**, Spaltenbreiten, **Zeilenhöhen**, verbundene Zellen, Druckbereich), Raster mit 50.000 Zeilen × 256 Spalten, virtuelles Scrollen, Zelle bearbeiten, Formeln und über 175 Funktionen (SUMME, WENN, SVERWEIS, XVERWEIS, SUMMEWENNS, SUMMENPRODUKT, RANG, JAHR, FINDEN, WECHSELN, TEXTVERKETTEN, ZEILE …; deutsche, englische und russische Namen, `;` oder `,` als Trenner, Dezimalkomma), **Zirkelbezug** zeigt `#ZKREIS!` mit Hinweis in der Statuszeile statt abzustürzen, **Bereich markieren** (Ziehen, Umschalt+Klick, Umschalt+Pfeile), Summe/Mittelwert/Anzahl der Auswahl in der Statusleiste, **Kopieren/Einfügen/Ausschneiden** für Bereiche, **Füllgriff** (Ziehen zum Füllen, Formeln werden angepasst), Zahlenformate (€, %, Dezimal, Ganzzahl, Datum, **Datum mit Uhrzeit**, **Uhrzeit**), Schrift, Farben, Rahmen, Ausrichtung, Zeilenumbruch, Spaltenbreite und Zeilenhöhe, **bearbeitbare Diagramme** (Säulen, Linien, Kreis; Titel, Achsentitel, Legende, Datenbeschriftungen, Datenbereich; als **echtes Diagramm** in die .xlsx geschrieben und von dort wieder gelesen), **bedingte Formatierungen** (Zellwert-Regeln größer/größer-gleich/kleiner/kleiner-gleich/gleich/ungleich/zwischen, Text enthält, Farbskala mit drei Farben, **Formel**, **Datenbalken** mit Farbe und festen oder automatischen Grenzen, **Symbolsatz** mit Schwellen in Prozent; Füll- und Schriftfarbe, fett; eigene Regeln im Menüband „Formatvorlagen“ anlegen, bearbeiten und löschen; Import und Export), **Sortieren und Filtern** (A↓Z, Z↓A, **Autofilter** mit Häkchen-Liste je Spalte: Zeilen aus-/einblenden, „Filter löschen“, auch im Register „Daten“), **Format übertragen** (Pinsel für Schrift, Farben, Rahmen, Zahlenformat, Ausrichtung; per Doppelklick bleibt der Pinsel bis Esc aktiv), **Suchen und Ersetzen** über alle Blätter (Strg+H oder Strg+F, Knopf im Start-Register, Treffer markiert, Ersetzen einzeln/alle, Groß/Klein), **Blatt-Navigation** (◀◀ ◀ ▶ ▶▶) und **Kontextmenü auf dem Blattregister** (Umbenennen, Duplizieren, Löschen, Ausblenden, Einblenden; ausgeblendete Blätter mit `state="hidden"` in der .xlsx), **Datenbalken mit Farbverlauf**, mehrere Blätter mit Namen, Formelfehler-Prüfung, Zoom-Schieber, **Zeichnen**: Rechteck, Ellipse, Linie, Pfeil auf dem Blatt einfügen, verschieben, an den Griffen Größe ändern, mit Entf löschen, nach vorne/hinten anordnen (**rückgängig zu machen**, auch nach dem Einfügen aus dem Menüband; erscheinen in der Druckvorschau **auf jeder Seite, die sie berühren**, auch wenn sie über einem Seitenumbruch liegen), **Formen und Zeichnungen** werden als Zeichnungsobjekte in die .xlsx geschrieben und von dort gelesen, **Zeilen und Spalten einfügen/löschen** (Gruppe „Zeilen & Spalten“ und Kontextmenü auf den Kopfzellen; Formeln, Formen und Diagramme wandern mit), **Text in Spalten** (Register „Daten“), **Datenüberprüfung** (Auswahlliste, Zahl, Textlänge, Datum, eigene Formel; Eingabe- und Fehlermeldung; Regeln prüfen), **Pivot-Tabellen** (Zeilen-/Spaltenfeld, Wert, Summe/Anzahl/Mittelwert/Min/Max; eigenes Blatt mit „Aktualisieren“ und „Zurück zur Quelle“), Drucken/PDF mit Seitenvorschau, Undo/Redo; Datum, Uhrzeit und Datum+Uhrzeit werden beim Tippen erkannt und passend formatiert. **Unbekannte Funktionen** zeigen `#NAME?(NAME)` und die Statuszeile nennt Funktion und Hinweis (Liste siehe „Excel-Funktionen“) |
| **Slides** | **Import aus .pptx und Export als .pptx** (Folienreihenfolge, Textrahmen mit Position/Größe/Schrift, Bilder, einfache Formen, Notizen, Folienformat, **Designfarben aus dem Theme**, **Übergänge** (Überblenden, Schieben von links/rechts/oben/unten, Aufdecken, Auflösen), **Animationen mit Auslöser je Objekt**: Klick, Mit vorheriger, Danach), Folien mit 6 Layouts, Textfelder, Formen (Rechteck, rund, Ellipse, Dreieck, Pfeil, Linie), **Bilder einfügen**, Verschieben und Größe ändern, **Ausrichten** (links/zentriert/rechts/oben/mitte/unten), Ebenenreihenfolge, Folienreihenfolge ändern (Miniaturansichten), 6 Designs, Folienhintergrund, **Notizen** (auch im Präsentationsmodus mit N), Eigenschaftenbereich, **Übergänge** (Kein Übergang, Überblenden, Schieben von links/rechts/oben/unten, Aufdecken, Auflösen; werden importiert, exportiert und im Präsentationsmodus abgespielt; andere Übergänge aus fremden Dateien werden beim Import gemeldet), **Animationen** je Objekt (Erscheinen, Einfliegen von links/rechts/unten, Ausblenden, Verschwinden; Dauer und Auslöser einstellbar; Liste mit Reihenfolge je Folie; im Präsentationsmodus läuft jeder Klick-Schritt mit allen „Mit vorheriger“/„Danach“-Animationen ab, Zurück springt schrittweise), **Folienmaster** (Hintergrund, Schrift, Platzhalter), **Animations-Zeitachse** (Register „Ansicht“: Effekt, Startart, Dauer, Verzögerung, ziehbare Balken, Vorschau abspielen/stoppen), **Drucken/PDF als Folien, Handzettel (1/2/4/6 pro Seite) oder Notizen**, Präsentationsmodus im Vollbild (F5), Undo/Redo, **Zwischenablage und Bearbeiten im Start-Register** (Einfügen, Ausschneiden, Kopieren, Rückgängig, Wiederholen als Knöpfe), **Zoomregler** in der Statuszeile (50–200 %), **einklappbare Seitenleiste** (Chevron und Statusknopf; unter 820 px als Überlagerung über der Bühne), **Suchen und Ersetzen** wie in Writer (Strg+H oder Strg+F, Knopf im Start-Register, Treffer gelb markiert, Ersetzen einzeln/alle, Rückgängig) |

Gemeinsam: Startseite mit Logo und den drei Programmen, Office-artiges Menüband mit den Registerkarten des Originals (Writer: Datei, Start, Einfügen, Zeichnen, Layout, Verweise, Format übertragen, Überprüfen, Sendungen, Ansicht, Hilfe – Calc: Datei, Start, Einfügen, Zeichnen, Seitenlayout, Formeln, Daten, Überprüfen, Ansicht – Slides: Datei, Start, Einfügen, Zeichnen, Entwurf, Übergänge, Animationen, Bildschirmpräsentation, Überprüfen, Ansicht), Datei-Bereich mit Zurück-Pfeil (Neu, Öffnen, Speichern, Speichern unter, Drucken, Exportieren), Rechtsklick-Menüs je Programm, Tooltips, Dialoge in Office-Optik, Statusleiste mit Zoom-Schieber und Ansichtswechsel, Druckvorschau mit „Drucken / Als PDF speichern“ in allen drei Programmen, **eigene schmale Titelleiste** (34 px: Logo, „StrudelOffice“ + Programmname, Dateiname, Speicherstatus, **Schnellzugriff** Speichern/Rückgängig/Wiederholen/Drucken mit Symbol und Tooltip in allen drei Programmen, drei Fensterknöpfe als Attrappe mit Hinweis), **schmale Fenster**: bei 320, 480, 640 und 800 px brechen die Registerkarten um, das Menüband klappt gestuft und weniger wichtige Gruppen in ein „…“-Menü – ohne waagerechten Überlauf, Autospeichern im Browser; **schmale Fenster in Writer**: Die Seite wird verkleinert dargestellt (Faktor 0,24–1,0), Lineal und Seitenränder bleiben sichtbar statt waagerecht zu scrollen; **in Slides** bleibt die Seitenleiste unter 820 px als Überlagerung erreichbar; **Speichern** schreibt die Office-Datei (.docx/.xlsx/.pptx; in Calc zusätzlich .ods und CSV über „Speichern unter“), **Speichern unter** bietet zusätzlich die eigene Datei `.strudel.json` an; **Öffnen** liest beide Formen; **Zusammenarbeiten** (Register „Überprüfen“: Sitzung teilen, Kennung, Beitritt, Mitgliederliste, fremde Cursor; nur im selben Browser auf demselben Gerät, kein Server); **Oberfläche in Deutsch, Englisch und Russisch** (Sprachwahl oben rechts, beim ersten Start mit Vorschlag; die Wahl wird im Browser gespeichert); alle Dateidialoge nennen das Format.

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

## Dokumentation

- [docs/STRUDELOFFICE.md](docs/STRUDELOFFICE.md) – Architektur, gemeinsame Funktionen, Sicherheit, Lokalisierung
- [docs/ANALYSE.md](docs/ANALYSE.md) – Bestandsaufnahme, Lücken, technische Schulden, Entscheidungen
- [docs/ROADMAP.md](docs/ROADMAP.md) – priorisierte Roadmap
- [docs/STRUDELTEXT.md](docs/STRUDELTEXT.md), [docs/STRUDELSHEETS.md](docs/STRUDELSHEETS.md), [docs/STRUDELSLIDES.md](docs/STRUDELSLIDES.md) – Dokumentation je Programm
- [docs/CHECKPOINT.md](docs/CHECKPOINT.md) – aktueller Projektstand und nächste Schritte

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
cargo test -p strudel-core   # 233 Tests: Writer (inkl. Seitenumbruch, Tabellen, Bilder, Inhaltsverzeichnis, Textfelder, Designfarben), Calc (inkl. Blattbezüge, Funktionen, Zirkelbezug, Datum+Uhrzeit, Füllgriff, Formen, Zeilenhöhen, Designfarben, verbundene Zellen, Diagramme, bedingte Formatierungen mit Formel/Datenbalken/Symbolsatz, unbekannte Funktionen, CSV/TSV, ODS), Slides (inkl. Bilder, Animationen mit Auslöser, Übergänge, Designfarben), Dateierkennung, Import von .docx/.xlsx/.pptx/.ods (inkl. Fehlerfälle, kaputte Dateien, Hinweise auf nicht Übernommenes), Export und Rundlauf (Import → Export → Import → Vergleich) für alle Testdateien
cargo run -p strudel-core --example export_testdata -- /tmp/export-out   # exportiert alle Testdateien und gibt Zeiten, Größen und Abweichungen aus
```

## Projektstruktur

```
Cargo.toml                     Workspace + Release-Profil
crates/strudel-core/           reine Rust-Logik, kein Browser, nativ testbar
  src/lib.rs                   Version, Dateierkennung (detect_kind), Dateigrenze
  src/writer.rs                Dokumentmodell, Formatierung, Listen, Vorlagen, JSON
  src/calc.rs                  Arbeitsmappe, Formel-Parser, Rechenwerk mit Cache, Funktionen, Zahlenformate
  src/csv.rs                   CSV/TSV-Import und CSV-Export für Calc
  src/ods.rs, ods_names.rs     ODS-Import und -Export für Calc, OpenFormula-Umwandlung, Funktionsnamen
  src/slides.rs                Präsentation, Folien, Formen, Designs, Übergänge, JSON
  src/i18n.rs, i18n_data.rs    Oberflächensprachen Deutsch/Englisch/Russisch und Katalog
  src/safety.rs                Bereinigung von Farben und eingebetteten Bildern
  src/spell.rs                 Rechtschreibprüfung (Deutsch, Englisch) und Wörterbuch
  src/collab.rs                Zusammenarbeit im selben Browser (Änderungen, Sitzung)
  src/ooxml.rs                 ZIP-Leser (miniz_oxide) und -Schreiber, XML-Baum (quick-xml), XML-Schreiber, Basis64, Beziehungen
  src/docx.rs                  Import und Export .docx <-> Writer-Dokument
  src/xlsx.rs                  Import und Export .xlsx <-> Calc-Arbeitsmappe
  src/pptx.rs                  Import und Export .pptx <-> Slides-Präsentation
  src/roundtrip.rs             Rundlauf-Vergleich (Import -> Export -> Import -> Abweichungsliste)
  examples/export_testdata.rs  exportiert alle Dateien aus testdata/ und berichtet Zeiten und Abweichungen
crates/strudel-web/            Oberfläche in Rust (wasm-bindgen + web-sys)
  src/lib.rs                   App, Startseite, Kopfzeile, Menüband-Anpassung, Dialoge, Datei-Ein/Ausgabe, Benchmark
  src/i18n.rs                  Sprachwahl und Übersetzung der Oberfläche
  src/collab.rs                Sitzungen, Nachrichten, fremde Cursor und Beitritt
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

Alle Dateidialoge nennen das Format (Texte in der gewählten Oberflächensprache):

| Aktion | Was passiert |
|---|---|
| **Speichern** (Strg+S oder Datei → Speichern) | schreibt die Office-Datei: Writer `.docx`, Calc `.xlsx`, Slides `.pptx` – mit Namen `<Name>.docx/.xlsx/.pptx` in den Download-Ordner. Die Meldung nennt das Format, z. B. „… wurde als Writer-Dokument (.docx) in den Download-Ordner gespeichert.“ |
| **Speichern unter** (F12 oder Strg+Umschalt+S oder Datei → Speichern unter) | Dialog „Speichern unter“ mit Namensfeld und **Formatwahl**: „Writer-Dokument (.docx) – für andere Büroprogramme“ (bzw. Calc-Arbeitsmappe `.xlsx`, OpenDocument-Tabelle `.ods` oder CSV-Tabelle `.csv`, Slides-Präsentation `.pptx`) oder „StrudelOffice-Datei (.strudel.json) – nur für StrudelOffice“. Endungen werden nicht doppelt angehängt. |
| **Öffnen** (Strg+O, Datei → Öffnen oder „Datei öffnen“ auf der Startseite) | Dialog „Datei öffnen“ mit Formatwahl: Alle unterstützten Formate, nur Office-Dokumente (`.docx, .xlsx, .ods, .pptx`), nur CSV-Tabelle (`.csv, .tsv`) oder nur StrudelOffice-Datei (`.strudel.json`). Der Dateidialog des Browsers filtert passend; erkennen kann StrudelOffice jede Datei am **Inhalt** (`format`: `strudel-writer`, `strudel-calc`, `strudel-slides`, ZIP mit Office-Inhalt (DOCX/XLSX/ODS/PPTX) oder CSV/TSV am Text). Eine Calc-Datei öffnet sich also auch dann richtig, wenn Sie gerade in Writer sind. |

Eine beschädigte, leere, zu große (über 32 MB) oder fremde Datei zeigt einen klaren Fehlerdialog und lässt das aktuelle Dokument unverändert. Zusätzlich speichert jede Änderung automatisch im Browser (`localStorage`: `strudel.writer.draft`, `strudel.calc.draft`, `strudel.slides.draft`). Beim nächsten Öffnen geht es dort weiter.

## Office-Dateien speichern (.docx, .xlsx, .ods, .pptx)

ZIP und XML werden vollständig in Rust geschrieben (`crates/strudel-core/src/ooxml.rs`, `docx.rs`, `xlsx.rs`, `ods.rs`, `pptx.rs`), es läuft kein JavaScript für den Export und es gibt keine neuen Abhängigkeiten. Die Dateien sind gültige Office-Open-XML-Pakete bzw. bei ODS ein OpenDocument-Paket nach ODF 1.2 (ZIP-Einträge unkomprimiert gespeichert, das spart den Kompressor im WebAssembly-Paket). Geschrieben wird, was der Import auch liest:

| Programm | Wird geschrieben | Nicht enthalten (Grenzen) |
|---|---|---|
| **Writer** (.docx) | Überschriften (Titel, Überschrift 1/2 als Formatvorlagen) und Absätze, Schriftart, Schriftgröße, Fett/Kursiv/Unterstrichen/Durchgestrichen, Text- und Hervorhebungsfarbe (Theme-Farben als feste Farben), links/zentriert/rechts/Blocksatz, Aufzählungen und Nummerierungen (bis 9 Ebenen), Tabellen mit Kopfzeile, verbundenen Zellen, Rahmen und wiederholter Kopfzeile, Bilder (PNG/JPEG/GIF, als Datei eingebettet, mehrfach verwendete Bilder nur einmal; Zuschnitt, Größe, Position und Umbruch), Seitenumbrüche, Seitenformat (A4/A5/Letter/eigenes Maß, hoch/quer) mit Rändern, Bundsteg und Spiegelrändern, zwei bis vier Spalten, Absatzrahmen, Textfelder und einfache Formen (Rechteck/Ellipse/Linie/Pfeil) an fester Stelle, Fußnoten (`footnotes.xml`), Inhaltsverzeichnis als echtes TOC-Feld, Kommentare mit Antworten (`comments.xml`), Änderungen verfolgen (`w:ins`/`w:del` und Formatänderungen), Kopf- und Fußzeile mit Seitenzahl-Feld (`PAGE`, z. B. „Seite 1“) | eingebettete Schriftarten, Endnoten, Felder und Querverweise, Hyperlinks; Seriendruck-Platzhalter bleiben Text. Kopf-/Fußzeile gelten für das ganze Dokument. |
| **Calc** (.xlsx) | alle Blätter mit Namen (auch ausgeblendete mit `state="hidden"`), Werte (Zahl, Text, Wahr/Falsch), **Formeln als echte Formeln** (ohne zwischengespeichertes Ergebnis; beim Öffnen rechnet das Büroprogramm neu; Blattbezüge wie `Tabelle2!A1` und `'Mein Blatt'!A1` bleiben erhalten), Zahlen-, Datums-, Uhrzeit- und Datum-mit-Uhrzeit-Formate (Ganzzahl, Dezimal, Prozent, Datum, Datum mit Uhrzeit, Uhrzeit, Euro), Rahmen, Füllfarben, Schrift (Name, Größe, Fett/Kursiv/Unterstrichen, Farbe), Ausrichtung, Zeilenumbruch, Spaltenbreiten, **Zeilenhöhen** (`ht`/`customHeight`), verbundene Zellen, **Druckbereich** (`_xlnm.Print_Area`), **Formen** (Rechteck, Ellipse, Linie, Pfeil), **Diagramme** (Säulen, Linien, Kreis; Titel, Achsentitel, Legende, Datenbeschriftungen), **bedingte Formatierungen** (Zellwert-, Text-, Formel-, Datenbalken-, Symbolsatz- und Farbskala-Regeln), **Datenüberprüfungen**, **Pivot-Verknüpfung** (eigenes Blatt mit Werten und Leiste), eigenes Theme (`xl/theme/theme1.xml` mit StrudelOffice-Palette) | Kommentare, Bilder, Autofilter (nur Anzeige), Sparklines und fremde Pivot-Tabellen; weitere Diagrammarten, Formen und Regeln werden beim Import als Hinweis genannt; Zeilen ab 50.000 und Spalten ab 256 werden nicht geschrieben |
| **Calc** (.ods) | OpenDocument-Paket nach ODF 1.2 (`mimetype` zuerst, `META-INF/manifest.xml`, `content.xml`, `styles.xml`, `meta.xml`, `settings.xml`), alle Blätter mit Namen (auch ausgeblendet), Werte (Zahl, Text, Wahr/Falsch, Datum, Uhrzeit), **Formeln als OpenFormula** (`table:formula="of:=…"` mit englischen Funktionsnamen, `[.A1]`/`[$Blatt.A1]`, `;` als Trenner, `$` bleibt erhalten), Zahlen-, Datums-, Uhrzeit- und Datum-mit-Uhrzeit-Formate, Rahmen, Füllfarben, Schrift (Name, Größe, Fett/Kursiv/Unterstrichen, Farbe), Ausrichtung, Zeilenumbruch, Spaltenbreiten, Zeilenhöhen, verbundene Zellen (`covered-table-cell`), aktives Blatt (`ActiveTable`), Titel in `meta.xml` | Diagramme, Formen, bedingte Formatierungen, Datenüberprüfungen, Pivot-Verknüpfung (nur Werte), Druckbereich, Bilder, Kommentare und Autofilter werden **nicht exportiert** und beim Speichern als Hinweis genannt („Nicht exportiert: …“); Zeilen ab 50.000 und Spalten ab 256 werden nicht geschrieben. |
| **Slides** (.pptx) | Folienreihenfolge, Textrahmen (Titel, Inhalt, freie Textfelder) mit Position, Größe, Schriftgröße, Fett/Kursiv/Unterstrichen, Farbe, Ausrichtung, Aufzählungszeichen, Bilder, einfache Formen (Rechteck, rundes Rechteck, Ellipse, Dreieck, Pfeil, Linie) mit Füllung und Linie, Foliennotizen, Folienformat (z. B. 16:9 mit 1280 × 720), Folienhintergrund, **alle sieben Übergänge** (Überblenden, Schieben von links/rechts/oben/unten, Aufdecken, Auflösen) als `<p:transition>`, **Animationen je Objekt mit Auslöser** (Klick-Gruppen, „Mit vorheriger“/„Danach“; Erscheinen, Einfliegen von links/rechts/unten, Ausblenden, Verschwinden; Dauer und Verzögerung) als `<p:timing>`, Folienmaster (Hintergrund, Schrift, Platzhalter), Theme (`ppt/theme/theme1.xml` mit StrudelOffice-Palette) | Weitere Übergänge (z. B. Zoom, Morphen, Splittern) und weitere Animationseffekte (Bewegungspfade, Hervorheben) werden beim Import als Hinweis genannt; Tabellen, Diagramme, SmartArt, WordArt, Gruppen (beim Import aufgelöst) |

Rundlauf: Jede Datei aus `testdata/` wird importiert, exportiert, wieder importiert und Feld für Feld verglichen (Text, Absätze, Formatierung, Tabellen, Bilder; Zellwerte, Formeln, Formate, Rahmen, Farben, Breiten, verbundene Zellen, Druckbereich; Folienzahl, Textrahmen, Formen, Bilder, Notizen, Folienformat, Übergang). Der Vergleich steht in `src/roundtrip.rs` und läuft als Test mit; für alle Testdateien ist die Abweichungsliste **leer**. Die erzeugten Dateien werden zusätzlich mit unabhängigen Bibliotheken geöffnet (`python-docx`, `openpyxl`, `python-pptx`) und auf Inhalt geprüft; Word, LibreOffice und Google Docs wurden nicht direkt gestartet (siehe [docs/LEISTUNG.md](docs/LEISTUNG.md), Abschnitt 10). ODS wird zusätzlich im Kern- (`tests/ods.rs`) und Browsertest (`tests/browser/test_ods.py`) exportiert, wieder importiert und geprüft; eine fremde, von Hand gebaute ODS-Datei deckt Stile, Wiederholungen, Datum/Uhrzeit, Verbünde und Hinweise ab.

**Testdateien und Beispiel:** `cargo run -p strudel-core --example export_testdata -- /tmp/export-out` schreibt alle Exporte nach `/tmp/export-out` und gibt Größe, Import-/Exportzeit und Abweichungen aus.

## Office-Dateien importieren (.docx, .xlsx, .ods, .pptx)

**Öffnen** (Datei → Öffnen, Strg+O, „Datei öffnen“ auf der Startseite) liest neben eigenen `.strudel.json`-Dateien auch Dokumente im neuen Office-Format und OpenDocument-Tabellen (.ods). Das Dateiformat wird am **Inhalt** erkannt, nicht an der Endung: Eine `.xlsx`-Datei landet also in Calc, auch wenn sie „tabelle.docx“ heißt. ZIP und XML werden vollständig in Rust gelesen (`miniz_oxide`, `quick-xml`), es läuft kein JavaScript für den Import; OpenDocument-Pakete werden über `content.xml`/`styles.xml` gelesen (`ods.rs`), `.odt` und `.odp` werden mit klarer Meldung abgelehnt.

| Programm | Wird übernommen | Wird vereinfacht oder weggelassen |
|---|---|---|
| **Writer** (.docx) | Überschriften (Titel, Überschrift 1/2 als Formatvorlage), Absätze in Reihenfolge, Fett/Kursiv/Unterstrichen/Durchgestrichen, Schriftart, Schriftgröße, Text- und Hervorhebungsfarbe (**Designfarben** aus `theme1.xml` aufgelöst, mit Aufhellung/Abdunkeln), links/zentriert/rechts/Blocksatz, Aufzählungen und Nummerierungen (auch aus Stilvorlagen), Tabellen mit Kopfzeile, verbundenen Zellen, Rahmen und wiederholter Kopfzeile, Bilder (als Daten-URL eingebettet; Zuschnitt, Größe, Position, Umbruch), Seitenumbrüche, Seitenformat, Ränder, Bundsteg und Spiegelränder, Kopf- und Fußzeile, Seitenzahl-Feld, **bis zu vier Spalten**, **Absatzrahmen**, **Textfelder** und **einfache Formen** (Rechteck/Ellipse/Linie/Pfeil) an fester Stelle, **Fußnoten**, **Inhaltsverzeichnis** (TOC-Feld), **Kommentare** mit Antworten, **Änderungen verfolgen** (Text, Formate, Absatzmarken) | eingebettete Schriftarten, Endnoten, Felder und Querverweise; Formen in älterer VML-Darstellung und andere Formarten als Rechteck/Ellipse/Linie/Pfeil werden **als Hinweis genannt** (näherungsweise als Rechteck übernommen). Kopf-/Fußzeile gelten für das ganze Dokument. |
| **Calc** (.xlsx) | alle Blätter mit Namen (auch ausgeblendet), Zellwerte (Zahlen, Text, Wahrheitswerte), Zahlenformate (€, %, Dezimal, Ganzzahl), **Datumsformate** (TT.MM.JJJJ), **Uhrzeit** (HH:MM) und **Datum mit Uhrzeit** (TT.MM.JJJJ HH:MM), **Formeln bleiben Formeln** (inkl. geteilter Formeln und **Blattbezügen** `Tabelle2!A1`, `'Mein Blatt'!A1`; Zirkelbezüge zeigen `#ZKREIS!`), Rahmen, Zellfüllung, Fett/Kursiv/Unterstrichen, Schriftfarbe und -größe (**Designfarben** aus `theme1.xml` für Schrift und Füllung), Ausrichtung, Zeilenumbruch, Spaltenbreiten, **Zeilenhöhen**, **verbundene Zellen**, **Diagramme** (Säulen, Linien, Kreis; Titel, Achsentitel, Legende, Datenbeschriftungen), **bedingte Formatierungen** (Zellwert-, Text-, Formel-, Datenbalken-, Symbolsatz- und Farbskala-Regeln), **Datenüberprüfungen**, **Formen** (Rechteck, Ellipse, Linie, Pfeil), **Pivot-Verknüpfung** eigener Dateien, **Druckbereich** | Bilder, Kommentare, Sparklines, fremde Pivot-Tabellen, weitere Diagrammarten, Formen, Regeln und Datenüberprüfungs-Typen werden **nicht übernommen, aber nach dem Import als Hinweis genannt** („Nicht übernommen: …“); Funktionen, die der Rechenkern nicht kennt, zeigen `#NAME?`, unbekannte Blattnamen `#BEZUG!`. Zeilen ab 50.000 und Spalten ab 256 werden nicht übernommen. |
| **Calc** (.ods) | alle Blätter mit Namen (auch ausgeblendet, höchstens 100), Zellwerte (Zahl, Prozent, Währung, Text, Wahr/Falsch, Datum, Uhrzeit, Datum mit Uhrzeit), **Formeln** (OpenFormula `of:=…`/`oooc:=…` wird in die interne Schreibweise übersetzt: `[.A1]`/`[$Blatt.A1]`, Bereiche, `$`-Markierungen, Fehlerwerte `#BEZUG!`/`#WERT!`/`#ZAHL!`/`#NV!`, `WAHR`/`FALSCH`), Zahlenformate aus `style:data-style-name`, Rahmen, Füllfarben, Schrift (Name, Größe, Fett/Kursiv/Unterstrichen, Farbe; auch über `parent-style-name` geerbt), Ausrichtung, Zeilenumbruch, Spaltenbreiten (`cm`/`mm`/`in`/`pt`), Zeilenhöhen, verbundene Zellen, aktives Blatt (`ActiveTable`), Titel aus `meta.xml`, Zeilen-/Zellwiederholungen (`number-rows-repeated`/`number-columns-repeated`) | Diagramme und Zeichnungen, bedingte Formatierungen (`style:map`), Datenüberprüfungen, Pivot-Tabellen, Kommentare und Druckbereich werden **nicht übernommen, aber nach dem Import als Hinweis genannt**; Zeilen ab 50.000, Spalten ab 256, Blätter ab 100 und Zellen über 50.000 je Blatt bzw. 100.000 gesamt werden begrenzt und in der Meldung genannt. `.odt` und `.odp` werden mit klarer Meldung abgelehnt. |
| **Slides** (.pptx) | Folien in richtiger Reihenfolge, Textrahmen (Titel, Inhalt, freie Textfelder) mit Größe, Position, Schriftgröße, Fett/Kursiv/Unterstrichen, Farbe, Ausrichtung, Aufzählungszeichen, Bilder, einfache Formen (Rechteck, rundes Rechteck, Ellipse, Dreieck, Pfeil, Linie) mit Füllung und Linie, Folienhintergrund, **Foliennotizen**, Folienformat (z. B. 16:9 mit 1280 × 720), **alle sieben Übergänge** (Überblenden, Schieben von links/rechts/oben/unten, Aufdecken, Auflösen), **Designfarben** aus `theme1.xml` (Füllung, Linie, Textfarbe, mit Aufhellung/Abdunkeln aufgelöst), **Animationen** aus `<p:timing>` mit Auslöser je Objekt (Klick, Mit vorheriger, Danach; Erscheinen, Einfliegen von links/rechts/unten, Ausblenden, Verschwinden) | Weitere Übergänge (z. B. Zoom, Morphen, Splittern) und weitere Animationseffekte (Hervorheben, Bewegungspfade) werden nicht übernommen und **als Hinweis genannt**. Tabellen, Diagramme, SmartArt und WordArt werden weggelassen, Gruppen aufgelöst. |

Fehlerfälle zeigen einen deutschen Dialog, das aktuelle Dokument bleibt unverändert, das Programm läuft weiter:

| Fall | Meldung (Auszug) |
|---|---|
| Altes Format `.doc`, `.xls`, `.ppt` | „Die Datei ist im älteren Office-Format (.doc) gespeichert. StrudelOffice öffnet nur die neuen Formate .docx, .xlsx, .ods und .pptx. Bitte öffnen Sie die Datei in einem Büroprogramm, speichern Sie sie im neuen Format …“ |
| Beschädigte Datei (abgeschnitten, kaputtes ZIP/XML) | „Die Datei ist beschädigt und konnte nicht gelesen werden.“ |
| Falscher Dateityp unter Office-Endung (z. B. Bild als `.docx` oder `.ods`) | „Die Datei ist beschädigt oder keine echte .docx-Datei (ihr Inhalt passt nicht zur Endung) …“ (erwartet werden .docx, .xlsx, .ods und .pptx) |
| Fremde Datei (z. B. PDF, Text, ZIP ohne Office-Inhalt) | „Die Datei ist kein unterstütztes Office-Dokument …“ bzw. „Das Archiv enthält kein Writer-, Calc- oder Slides-Dokument. StrudelOffice öffnet .docx, .xlsx, .ods und .pptx.“ |
| OpenDocument-Text oder -Präsentation (`.odt`, `.odp`) | „Die Datei ist ein OpenDocument-Textdokument (.odt). StrudelOffice öffnet .odt noch nicht; unterstützt wird .ods (Calc).“ (bzw. `.odp`) |
| Leere Datei | „Die Datei ist leer.“ |
| Zu große Datei (über 32 MB) | „… ist zu groß. StrudelOffice öffnet Dateien bis 32 MB.“ |

Schutz gegen bösartige Archive: höchstens 64 MB entpackt je Teil, 128 MB insgesamt, 4096 Einträge und 256 verschachtelte XML-Ebenen; verschlüsselte Dateien werden mit klarer Meldung abgelehnt.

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
| WebAssembly (Rust, mit `wasm-opt -Os`) | 1.320 KB (1.351.253 B, komprimiert 513 KB) – Wert aus einer früheren Messung, neue Messung steht aus |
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

- Writer: Seitenumbrüche werden aus Absatzhöhen geschätzt (kein Satzspiegel wie in Word); Text in Tabellen ist nicht Teil der Seitenzählung, Tabellen werden nicht über Seiten umbrochen. Kopf-/Fußzeile und Seitenzahl gelten für das ganze Dokument. Bilder lassen sich über das Kontextregister „Bild“ oder direkt an acht Griffen zuschneiden, in der Größe ändern (Seitenverhältnis bleibt), verschieben und mit Umbruch einfügen (Im Text, Quadrat links, Quadrat rechts, Eng, Hinter dem Text, Vor dem Text; Export und Reimport in .docx). Der Textfluss um ein verankertes Bild wird in der Seitenansicht nur angenähert (die Seite bricht weiterhin nach Absatzhöhen um). Endnoten, Felder und Querverweise fehlen; DOCX-Export schreibt keine eingebetteten Schriftarten, Endnoten, Felder oder Hyperlinks. Seriendruck geht über die Empfängerliste, Platzhalter und ein Dokument je Empfänger nicht hinaus (keine Etiketten, Filter, Bedingungen, Sortierung).
- Calc: Formen sind nur Rechteck, Ellipse, Linie und Pfeil (kein Dreieck, kein Text in Formen, kein Drehen). Formen sind rückgängig zu machen und erscheinen in der Druckvorschau auf jeder Seite, die sie berühren (auch auf beiden Seiten eines Seitenumbruchs; die Druckseiten werden an Formen erweitert, die unter/neben den Daten liegen); die Lage wird dabei über Zeilen-/Spaltenmaße umgerechnet. Diagramme sind bearbeitbar als Säulen-, Linien- oder Kreisdiagramm (Titel, Achsentitel, Legende, Datenbeschriftungen, Datenbereich); andere Diagrammarten aus fremden Dateien werden beim Import als Hinweis genannt und nicht übernommen. Bedingte Formatierungen als Zellwert-Regeln (größer, größer oder gleich, kleiner, kleiner oder gleich, gleich, ungleich, zwischen, nicht zwischen), Text enthält, Farbskala (3 Farben: klein – Mitte – groß), Formel (Bezüge werden je Zelle angepasst), Datenbalken (Farbverlauf; Grenzen automatisch oder als fester Wert) und Symbolsatz (3 Symbole ▲ ● ▼, Schwellen in Prozent; keine 4-/5-stufigen Sätze); andere Regelarten aus fremden Dateien werden beim Import genannt, aber nicht übernommen. Datenüberprüfungen gibt es für Auswahlliste, ganze Zahl, Dezimalzahl, Textlänge, Datum und eigene Formel (höchstens 256 Regeln je Blatt); Pivot-Auswertungen verweigern Bereiche über 20.000 Zeilen oder 200.000 Zellen und Ergebnisse über 5.000 Zeilenbeschriftungen, 256 Spaltenbeschriftungen oder 50.000 Ausgabezellen. Der Autofilter blendet Zeilen nur zur Anzeige aus (nicht gespeichert oder exportiert); „Format übertragen“ überträgt einmalig auf den markierten Zielbereich, nach einem Doppelklick auf den Pinsel bleibt es bis Esc aktiv. Suchen und Ersetzen arbeitet auf dem Rohtext (Zellinhalt und Formel) aller Blätter; Blätter lassen sich über ◀◀ ◀ ▶ ▶▶ wechseln, per Rechtsklick umbenennen, duplizieren, löschen und ausblenden (ausgeblendete Blätter stehen in der .xlsx mit `state="hidden"`, mindestens ein Blatt bleibt sichtbar). „Seitenlayout“ bietet Drucken/PDF und die Seitenaufteilung, keine freien Seitenumbrüche. Zahlen werden in den Konventionen der Oberflächensprache angezeigt (Deutsch und Russisch mit Dezimalkomma, Englisch mit Dezimalpunkt); in Formeln gilt das Komma als Dezimaltrennzeichen, wenn ein Semikolon vorkommt, keine Klammern vorkommen oder die Funktion nur ein Argument hat, sonst trennt es Argumente (englische Art). CSV hat nur ein Blatt, keine Formate und schreibt Werte statt Formeln; englische Datumsangaben werden beim Export als angezeigter Text geschrieben und beim Import nicht wieder als Datum erkannt. ODS-Export enthält keine Diagramme, Formen, bedingten Formatierungen, Datenüberprüfungen, Pivot-Verknüpfung, Druckbereich, Bilder, Kommentare oder Autofilter; ODS-Import nennt nicht übernommene Inhalte (Diagramme und Zeichnungen, bedingte Formatierungen, Datenüberprüfungen, Pivot-Tabellen, Kommentare, Druckbereich) und begrenzt Wiederholungen auf 50.000 Zeilen, 256 Spalten, 100 Blätter und 50.000/100.000 Zellen. ODT und ODP werden noch nicht geöffnet. Duplikate entfernen, Zellkommentare, Bilder im Blatt und bereichsübergreifende Namen fehlen.
- Slides: Animationen sind Erscheinen, Einfliegen (links/rechts/unten), Ausblenden und Verschwinden mit den Auslösern Klick, Mit vorheriger und Danach sowie Dauer und Verzögerung; keine Bewegungspfade oder Hervorhebungen. Übergänge: Überblenden, Schieben von links/rechts/oben/unten, Aufdecken, Auflösen; andere (z. B. Zoom, Morphen, Splittern) werden beim Import genannt, aber nicht übernommen. Nach einer Ausblend-Animation wird das Objekt aus dem DOM entfernt und beim Neuzeichnen/Zurückblättern sauber wieder mit voller Deckkraft dargestellt (kein Rest mit Deckkraft 0). Suchen und Ersetzen durchsucht die Textobjekte aller Folien (Notizen nicht). Es gibt keine Objektgruppen, keine Tabellen und Diagramme auf Folien, keine Referentenansicht und keinen Export von Bewegungspfaden oder weiteren Übergängen.
- Drucken/PDF nutzt den Druckdialog des Browsers („Als PDF speichern“); es wird keine PDF-Datei in Rust erzeugt. Geprüft wurde mit dem PDF-Druck von Chromium (Playwright).
- Schmale Fenster: ab 900 px brechen die Registerkarten um; bei 320, 480, 640 und 800 px klappt das Menüband gestuft (zuletzt mit „…“-Menü), ohne waagerechten Überlauf (in Runde L geprüft). In Writer wird die Seite bei schmalen Fenstern verkleinert dargestellt (Faktor 0,24–1,0), waagerechtes und senkrechtes Lineal bleiben sichtbar; „Seitenbreite“ setzt die Seite wieder auf 100 %. In Slides öffnet die Seitenleiste unter 820 px als Überlagerung über der Bühne.
- Optik (siehe docs/OPTIK.md): Die schmale Titelleiste mit Logo, Dateiname und drei Fensterknöpfen ist eine eigene Leiste; die Fensterknöpfe sind eine Attrappe (das Fenster gehört dem Browser) und sagen das per Hinweis. Alle drei Programme haben eine Schnellzugriffleiste in der Titelleiste (Speichern, Rückgängig, Wiederholen, Drucken) und die Register „Überprüfen“ mit Zusammenarbeiten. Writer hat die Register „Zeichnen“, „Format übertragen“, „Hilfe“ und „Sendungen“ (Empfängerliste, Platzhalter, Seriendruck), die verkleinerte Seitendarstellung, die Kontextregister „Bild“ (Zuschnitt, Größe, Position, Umbruch) und „Tabelle“ (Zeile/Spalte, Verbinden/Teilen, Rahmen, Kopfzeile), Fußnoten, Inhaltsverzeichnis, Kommentare, Änderungen verfolgen und „Seite einrichten“; es fehlen weiterhin ein echtes Satzspiegel-Layout mit Umbruch mitten in Tabellen, Endnoten und Felder/Querverweise. Calc hat „Format übertragen“ (per Doppelklick bis Esc aktiv), Sortieren/Autofilter, bedingte Formatierungen mit Formel, Datenbalken (Farbverlauf, feste Grenzen) und Symbolsatz, Suchen/Ersetzen über alle Blätter, Blatt-Navigation mit Kontextmenü, „Text in Spalten“, Datenüberprüfung, Zeilen & Spalten, bearbeitbare Diagramme (Säulen, Linien, Kreis) und Pivot-Tabellen; es fehlen „Duplikate entfernen“, Bilder im Blatt und Zellkommentare. Slides hat Suchen/Ersetzen, eine auch unter 820 px erreichbare Seitenleiste, Folienmaster, Handzettel-/Notizen-Druck und eine Animations-Zeitachse; es fehlen Tabellen/Diagramme auf Folien, eine Referentenansicht und Bewegungspfade. Die ehrliche Lückenliste mit Aufwand (klein/mittel/groß) steht in `docs/OPTIK.md` unter „Was noch fehlt“.
- Import und Export: Siehe Tabellen oben. Beim Import nicht übernommen und **als Hinweis genannt** werden: Bilder, Kommentare, Sparklines, fremde Pivot-Tabellen und weitere Diagrammarten/Formen/Regeln (.xlsx), VML-Formen, andere Formarten als Rechteck/Ellipse/Linie/Pfeil, eingebettete Schriftarten, Endnoten und Felder (.docx), andere Übergänge als die sieben oben, weitere Animationseffekte (z. B. Bewegungspfade), Tabellen/Diagramme/SmartArt/WordArt (.pptx; Gruppen werden aufgelöst). Für CSV und ODS siehe Calc-Abschnitt. Unbekannte Funktionen in Formeln zeigen `#NAME?(NAME)` und die Statuszeile nennt Funktion und Hinweis, unbekannte Blattnamen `#BEZUG!`, Zirkelbezüge `#ZKREIS!` mit Hinweis. Designfarben werden beim Import in feste Farben aufgelöst (mit Aufhellung/Abdunkeln); beim Export schreibt jede Datei ein eigenes Theme mit der StrudelOffice-Palette.
- Was technisch nicht exportiert wird (z. B. Bilder und Kommentare in Calc, Endnoten und eingebettete Schriften in Writer, Tabellen und Diagramme in Slides), wird beim Speichern in der Meldung genannt („Nicht exportiert: …“), sofern es beim Import als nicht übernommen erkannt wurde. Office-Dateien werden nicht komprimiert (ZIP-Methode „gespeichert“), sie sind daher etwas größer als mit Kompression. Word, LibreOffice und Google Docs wurden nicht direkt auf einem Rechner gestartet; geprüft wurde mit unabhängigen Bibliotheken (python-docx/openpyxl/python-pptx) und dem eigenen Rundlauf. LibreOffice ließ sich in der Arbeitsumgebung nicht starten (keine Rechte, kein Netz für den Download, Startfehler der UNO-Bibliothek – siehe docs/LEISTUNG.md).
- Formeln werden bei jeder Änderung vollständig neu berechnet (mit Zwischen-Cache); bei sehr großen Blättern dauert das proportional zur Zahl der Formeln.
- Zusammenarbeit gilt nur im selben Browser auf demselben Gerät (kein Server, kein Netzwerk). Makros und Cloud-Ablage gibt es nicht. Oberflächensprachen sind Deutsch, Englisch und Russisch; Italienisch ist nicht enthalten.

## Excel-Funktionen

Unterstützt werden (deutsche, englische und russische Namen, `;` oder `,` als Trenner):
WENN/IF/ЕСЛИ, WENNS/IFS/ЕСЛИМН, WENNFEHLER/IFERROR/ЕСЛИОШИБКА, WENNNV/IFNA/ЕСЛИНД,
SUMME/SUM/СУММ, MITTELWERT/AVERAGE/СРЗНАЧ, MIN, MAX, ANZAHL/COUNT/СЧЁТ, ANZAHL2/COUNTA/СЧЁТЗ,
PRODUKT/PRODUCT/ПРОИЗВЕД, MEDIAN/МЕДИАНА, SUMMENPRODUKT/SUMPRODUCT/СУММПРОИЗВ, UND/AND/И, ODER/OR/ИЛИ, NICHT/NOT/НЕ,
RUNDEN/ROUND/ОКРУГЛ, AUFRUNDEN/ROUNDUP/ОКРУГЛВВЕРХ, ABRUNDEN/ROUNDDOWN/ОКРУГЛВНИЗ, KÜRZEN/TRUNC/ОТБР, ABS, GANZZAHL/INT/ЦЕЛОЕ,
REST/MOD/ОСТАТ, WURZEL/SQRT/КОРЕНЬ, POTENZ/POWER/СТЕПЕНЬ, VORZEICHEN/SIGN/ЗНАК, EXP, LN, LOG/LOG10, PI,
QUOTIENT/ЧАСТНОЕ, OGRAD/ISODD/НЕЧЁТ, GERADE/ISEVEN/ЧЁТН, ZUFALLSZAHL/RAND/СЛЧИС, ZUFALLSBEREICH/RANDBETWEEN/СЛУЧМЕЖДУ,
RANG/RANK/РАНГ, KGRÖSST/LARGE/НАИБОЛЬШИЙ, KKLEINSTE/SMALL/НАИМЕНЬШИЙ, VARIANZ/VAR/ДИСП, VARIANZEN/VARP/ДИСП.Г,
STABW/STDEV/СТАНДОТКЛОН, STABWN/STDEVP/СТАНДОТКЛОН.Г,
ZÄHLENWENN/COUNTIF/СЧЁТЕСЛИ, SUMMEWENN/SUMIF/СУММЕСЛИ, MITTELWERTWENN/AVERAGEIF/СРЗНАЧЕСЛИ,
ZÄHLENWENNS/COUNTIFS/СЧЁТЕСЛИМН, SUMMEWENNS/SUMIFS/СУММЕСЛИМН, MITTELWERTWENNS/AVERAGEIFS/СРЗНАЧЕСЛИМН,
SVERWEIS/VLOOKUP/ВПР, WVERWEIS/HLOOKUP/ГПР, XVERWEIS/XLOOKUP/ПРОСМОТРX, VERWEIS/LOOKUP/ПРОСМОТР, INDEX/ИНДЕКС, VERGLEICH/MATCH/ПОИСКПОЗ,
WAHL/CHOOSE/ВЫБОР, ADRESSE/ADDRESS/АДРЕС, INDIREKT/INDIRECT/ДВССЫЛ, BEREICH.VERSCHIEBEN/OFFSET/СМЕЩ,
ZEILE/ROW/СТРОКА, SPALTE/COLUMN/СТОЛБЕЦ, ZEILEN/ROWS/ЧСТРОК, SPALTEN/COLUMNS/ЧИСЛСТОЛБ,
HEUTE/TODAY/СЕГОДНЯ, DATUM/DATE/ДАТА, JAHR/YEAR/ГОД, MONAT/MONTH/МЕСЯЦ, TAG/DAY/ДЕНЬ, STUNDE/HOUR/ЧАС, MINUTE/МИНУТА,
SEKUNDE/SECOND/СЕКУНДА, WOCHENTAG/WEEKDAY/ДЕНЬНЕД, TAGE/DAYS/ДНИ, NETTOARBEITSTAGE/NETWORKDAYS/ЧИСТРАБДНИ, ARBEITSTAG/WORKDAY/РАБДЕНЬ,
LÄNGE/LEN/ДЛСТР, LINKS/LEFT/ЛЕВСИМВ, RECHTS/RIGHT/ПРАВСИМВ, TEIL/MID/ПСТР, GROSS/UPPER/ПРОПИСН, KLEIN/LOWER/СТРОЧН, GLÄTTEN/TRIM/СЖПРОБЕЛЫ,
VERKETTEN/CONCATENATE/CONCAT/TEXTKETTE/СЦЕПИТЬ, TEXTVERKETTEN/TEXTJOIN/ОБЪЕДИНИТЬ, WERT/VALUE/ЗНАЧЕН, TEXT/ТЕКСТ,
FINDEN/FIND/НАЙТИ, SUCHEN/SEARCH/ПОИСК, WECHSELN/SUBSTITUTE/ПОДСТАВИТЬ, ERSETZEN/REPLACE/ЗАМЕНИТЬ, WIEDERHOLEN/REPT/ПОВТОР,
ZEICHEN/CHAR/СИМВОЛ, CODE/КОДСИМВ, TEXTNACH/TEXTAFTER/ТЕКСТПОСЛЕ, TEXTVOR/TEXTBEFORE/ТЕКСТДО,
ISTFEHLER/ISERROR/ЕОШИБКА, ISTNV/ISNA/ЕСНД, ISTZAHL/ISNUMBER/ЧИСЛО, ISTTEXT/ISTEXT/ЕТЕКСТ, ISTLEER/ISBLANK/ЕНД,
ISTLOG/ISLOGICAL/ЕЛОГИЧ, ISTKTEXT/ISNONTEXT/ЕНЕТЕКСТ, TYP/TYPE/ТИП, FEHLER.TYP/ERROR.TYPE/ТИП.ОШИБКИ, ROMAN/RÖMISCH/РИМСКОЕ, ARABISCH/ARABIC/АРАБСКОЕ.
DBSUMME/DSUM/БДСУММ, DBANZAHL/DCOUNT/БСЧЁТ, DBANZAHL2/DCOUNTA/БСЧЁТА, DBMITTELWERT/DAVERAGE/ДСРЗНАЧ, DBMAX/DMAX/ДМАКС, DBMIN/DMIN/ДМИН,
DBAUSZUG/DGET/БИЗВЛЕЧЬ, DBPRODUKT/DPRODUCT/БДПРОИЗВЕД, DBSTDABW/DSTDEV/ДСТАНДОТКЛ, DBSTDABWN/DSTDEVP/ДСТАНДОТКЛП, DBVARIANZ/DVAR/БДДИСП, DBVARIANZEN/DVARP/БДДИСПП,
RMZ/PMT/ПЛТ, BW/PV/ПС, ZW/FV/БС, ZZR/NPER/КПЕР, ZINS/RATE/СТАВКА, NBW/NPV/ЧПС, IKV/IRR/ВСД, ZINSZ/IPMT/ПРПЛТ, KAPZ/PPMT/ОСПЛТ,
KUMZINSZ/CUMIPMT/ОБЩПЛАТ, KUMKAPITAL/CUMPRINC/ОБЩДОХОД, LIA/SLN/АПЛ, DIA/SYD/АСЧ, GDA/DDB/ДДОБ, GDA2/DB/ФУО, EFFEKTIV/EFFECT/ЭФФЕКТ, NOMINAL/НОМИНАЛ,
MAXWENNS/MAXIFS/МАКСЕСЛИ, MINWENNS/MINIFS/МИНЕСЛИ,
OBERGRENZE/CEILING/ОКРВВЕРХ, UNTERGRENZE/FLOOR/ОКРВНИЗ, VRUNDEN/MROUND/ОКРУГЛТ, FAKULTÄT/FACT/ФАКТР, KOMBINATIONEN/COMBIN/ЧИСЛКОМБ, GGT/GCD/НОД, KGV/LCM/НОК,
SIN, COS, TAN, ARCSIN/ASIN, ARCCOS/ACOS, ARCTAN/ATAN, ARCTAN2/ATAN2, SINHYP/SINH, COSHYP/COSH, TANHYP/TANH, ARCSINHYP/ASINH, ARCCOSHYP/ACOSH, ARCTANHYP/ATANH,
GRAD/DEGREES/ГРАДУСЫ, BOGENMASS/RADIANS/РАДИАНЫ,
IDENTISCH/EXACT/СОВПАД, SÄUBERN/CLEAN/ПЕЧСИМВ, FEST/FIXED/ФИКСИРОВАННЫЙ, GROSS2/PROPER/ПРОПНАЧ,
EDATUM/EDATE/ДАТАМЕС, MONATSENDE/EOMONTH/КОНМЕСЯЦА, ZEIT/TIME/ВРЕМЯ, ZEITWERT/TIMEVALUE/ВРЕМЗНАЧ, DATWERT/DATEVALUE/ДАТАЗНАЧ,
BLATT/SHEET/ЛИСТ, BLÄTTER/SHEETS/ЛИСТЫ, ISTFORMEL/ISFORMULA/ЕФОРМУЛА, ISTBEZUG/ISREF/ЕССЫЛКА, FORMELTEXT/FORMULATEXT/Ф.ТЕКСТ,
ZELLE/CELL/ЯЧЕЙКА, INFO/ИНФОРМ, NV/NA/НД, T/Т, N/Ч, ISTFEHL/ISERR/ЕОШ.

Die Namen sind in allen drei Oberflächensprachen verfügbar; `;` und `,` trennen Argumente, das Dezimalkomma gilt in
deutscher Schreibweise (mit Semikolon) und bei den einstelligen Funktionen wie `ABS(-4,5)` oder `STUNDE(0,5)`.
`ZUFALLSZAHL`, `ZUFALLSBEREICH` und `RAND` liefern bei jedem Neuzeichnen einen neuen Wert und werden nicht
zwischengespeichert.

**Nicht unterstützt** (Ergebnis `#NAME?(NAME)` mit Funktionsnamen in der Zelle und Hinweis in der Statuszeile; Export
schreibt die Formel unverändert, damit die fremde Anwendung sie rechnen kann):

| Gruppe | Funktionen (Beispiele) |
|---|---|
| Matrix (dynamische Arrays) | FILTER, SORTIEREN/SORT, EINDEUTIG/UNIQUE, SEQUENZ/SEQUENCE, MTRANS/TRANSPOSE, ZUFALLSMATRIX/RANDARRAY |
| Statistik (Verteilungen) | NORMVERT/NORM.DIST, BINOMVERT/BINOM.DIST, CHIQU.TEST/CHISQ.TEST |
| Technik | UMWANDELN/CONVERT, BININDEZ/BIN2DEC |
| Finanzen (Wertpapiere) | KURS/PRICE, RENDITE/YIELD, DURATION, DISAGIO/DISC |

Alle übrigen Funktionen werden genauso behandelt: kein stilles `#NAME?`, sondern `#NAME?(Funktionsname)` und der
Statuszeilen-Hinweis „Nicht unterstützte Funktion: NAME. Die Zelle zeigt den Namen in #NAME?(…). Bitte Schreibweise
prüfen oder die Funktion meiden.“ Die Liste ist in `calc.rs` an `CalcError::Name` und `Engine::unknown_functions`
gebunden; `calc::tests_j::readme_unsupported_function_list_matches_the_engine` prüft Beispiele aus jeder Gruppe.
