# StrudelOffice – Benutzerhandbuch

**Stand:** Entwicklungsfassung  
**Produkte:** StrudelText, StrudelSheets und StrudelSlides  
**Plattformziel:** Windows, macOS und Linux  
**Prinzipien:** Rust, offline-first, lokale Dateien, keine KI und kein verpflichtendes Konto

Dieses Handbuch erklärt die geplanten Anwendungen und unterscheidet konsequent zwischen bereits vorhandenen Funktionen und noch geplanter Funktionalität. Es ist kein Versprechen, dass alle beschriebenen Ziel-Funktionen bereits implementiert sind.

## 1. StrudelOffice kennenlernen

StrudelOffice ist eine Desktop-Office-Suite aus drei eigenständigen Programmen:

- **StrudelText** – Texte, Briefe, Berichte und längere Dokumente.
- **StrudelSheets** – Tabellen, Berechnungen, Daten und Diagramme.
- **StrudelSlides** – Präsentationen, Folien und Vorträge.

Die Programme sollen eine gemeinsame Bedienlogik, Dateiverwaltung, Einstellungen, Tastaturkonventionen und ein konsistentes Design teilen. Jede App behält eine eigene visuelle Akzentfarbe.

### Grundprinzipien

- **Offline:** Erstellen, Bearbeiten und Speichern lokaler Dateien soll ohne Internet funktionieren.
- **Lokal und privat:** Dokumente bleiben auf dem eigenen Gerät. Es gibt keine verpflichtende Cloud.
- **Keine KI:** Keine KI-Assistenten, Modell-Downloads oder KI-Netzwerkdienste.
- **Plattformübergreifend:** Windows, macOS und Linux sind gleichberechtigte Entwicklungsziele.
- **Dateikompatibilität:** Microsoft-Office- und OpenDocument-Formate werden schrittweise unterstützt. Vollständige Kompatibilität wird erst nach umfangreichen Tests behauptet.

## 2. Installation und Start

### Entwicklungs-Build

Voraussetzung ist eine installierte stabile Rust-Toolchain. Die plattformspezifischen Voraussetzungen stehen in [Plattformunterstützung und Builds](docs/PLATTFORMEN.md).

Im Repository-Ordner:

```bash
cargo run -p strudel-text
cargo run -p strudel-sheets
cargo run -p strudel-slides
```

Die Befehle starten die jeweilige Anwendung aus dem Quellcode. Unter Windows gibt es zusätzlich Start- und Testskripte im Ordner `scripts`. Eine vollständige Schritt-für-Schritt-Anleitung mit Voraussetzungen für Windows, macOS und Linux steht in [Lokales Bauen und Testen](docs/LOCAL_TESTING.md). Installationspakete für Endnutzer sind noch nicht fertiggestellt.

## 3. StrudelText – Textverarbeitung

StrudelText ist der Texteditor der Suite. Das langfristige Ziel ist eine vollständige, seitenorientierte Textverarbeitung.

### 3.1 Bereits implementiert

- Dokumenttitel und Text bearbeiten.
- Eigenes versioniertes `.stext`-Dokumentformat (aktuell ein JSON-Prototyp).
- Lokale `.stext`-Dateien öffnen und speichern.
- TXT-Dateien öffnen und Text als TXT exportieren.
- Speichern unter und Schutz vor versehentlichem Verwerfen ungespeicherter Änderungen bei Neu/Öffnen.
- Rückgängig/Wiederholen mit begrenztem Verlauf (bis zu 100 Änderungen).
- Papierformat A4 und Letter auswählen.
- Obere, untere, linke und rechte Seitenränder konfigurieren.
- Wort-, Zeichen- und Zeilenanzahl anzeigen.
- Zoom- und Schriftgrößensteuerung als erste Bearbeitungsfunktionen.
- Erste Oberfläche auf Englisch, Deutsch und Italienisch.

### 3.2 Erste Bedienung

1. StrudelText starten.
2. In die Dokumentfläche klicken und Text eingeben.
3. Über **Datei → Neu** ein neues Dokument beginnen.
4. Über **Datei → Öffnen** eine vorhandene `.stext`- oder TXT-Datei laden.
5. Über **Datei → Speichern** speichern. Bei einem neuen Dokument wird ein Speicherort abgefragt.
6. Über **Datei → Speichern unter** einen anderen Dateinamen oder Speicherort wählen.
7. Über **Datei → Als TXT exportieren** eine reine Textkopie erzeugen.

### 3.3 Tastenkürzel

| Aktion | Windows / Linux | macOS |
|---|---|---|
| Neu | Ctrl + N | Cmd + N |
| Öffnen | Ctrl + O | Cmd + O |
| Speichern | Ctrl + S | Cmd + S |
| Speichern unter | Ctrl + Shift + S | Cmd + Shift + S |
| Rückgängig | Ctrl + Z | Cmd + Z |
| Wiederholen | Ctrl + Y oder Ctrl + Shift + Z | Cmd + Y oder Cmd + Shift + Z |

Die Plattformzuordnung folgt der nativen Command-Taste von egui. Einzelne Shortcuts können sich ändern, wenn die vollständige Befehls- und Fokusverwaltung eingeführt wird.

### 3.4 Performance und Speicher

StrudelText soll auch bei langen Dokumenten flüssig bleiben. Bereits umgesetzt sind zusammengefasste Undo-Snapshots nach einer kurzen Tipp-Pause, ein begrenztes Verlaufsspeicherbudget und zwischengespeicherte Wort-/Zeichen-/Zeilenzähler. Dadurch werden vollständige Dokumentkopien und Zählvorgänge nicht mehr bei jeder einzelnen Taste beziehungsweise in jedem UI-Frame ausgelöst.

Noch in Arbeit sind ein Rope- oder Piece-Table-Textmodell, inkrementelles Layout und Paginierung sowie das Rendern nur sichtbarer Textbereiche. Die aktuelle Oberfläche verwendet weiterhin einen zusammenhängenden Textpuffer; konkrete RAM- oder Geschwindigkeitswerte werden erst nach reproduzierbaren Benchmarks veröffentlicht.

### 3.5 Suchen und Ersetzen

Im Reiter **Einfügen** steht ein einfaches Dialogfenster zum Suchen und Ersetzen bereit. Es sucht literal nach der eingegebenen Zeichenfolge und kann alle Treffer ersetzen. Die Funktion ist über **Strg+H** (Windows/Linux) beziehungsweise **Cmd+H** (macOS) erreichbar. Ersetzungen lassen sich über Rückgängig wiederherstellen. Eine Navigation zum nächsten/vorherigen Treffer ist noch nicht enthalten.

### 3.6 Geplante Funktionen

**Textformatierung:** Fett, kursiv, unterstrichen, durchgestrichen, Schriftart, Schriftgröße, Textfarbe, Hervorhebung, Hoch- und Tiefstellung.

**Absätze und Stile:** Ausrichtung, Zeilenabstand, Einzüge, Tabstopps, Aufzählungen, Nummerierungen und Formatvorlagen wie Standard, Titel und Überschrift 1–9.

**Seitenlayout:** Mehrseitige Dokumente, Seitenumbrüche, Abschnittsumbrüche, Hoch-/Querformat, benutzerdefinierte Papiergrößen, Kopf- und Fußzeilen sowie Seitenzahlen.

**Objekte:** Tabellen, Bilder, Formen, Textfelder, Hyperlinks, Lesezeichen, Beschriftungen, Fußnoten und Endnoten.

**Überarbeiten:** Suchen und Ersetzen, Kommentare, Änderungsverfolgung, Änderungen annehmen/ablehnen, Dokumentvergleich und Offline-Rechtschreibprüfung.

**Ausgabe:** Druckvorschau, PDF-Export und Drucken.

**Dateiformate:** DOCX, ODT, RTF, TXT und PDF. Der aktuelle `.stext`-Prototyp ist noch kein endgültig festgelegtes, stabiles Austauschformat.

## 4. StrudelSheets – Tabellenkalkulation

StrudelSheets ist für Tabellen, Berechnungen und Datenanalyse vorgesehen.

### Geplanter Funktionsumfang

- Arbeitsmappen mit mehreren Tabellenblättern.
- Zellen, Zellbereiche, Zeilen, Spalten und Formelleiste.
- Relative, absolute und gemischte Zellbezüge.
- Formeln und automatische Neuberechnung.
- Mathematische, statistische, logische, Text-, Datums- und Suchfunktionen.
- Zahlenformate, Schrift, Farben, Rahmen und Ausrichtung.
- Sortieren, Filtern, Tabellen und bedingte Formatierung.
- Diagramme, Datenvalidierung und benannte Bereiche.
- Fixierte Zeilen/Spalten, Drucklayout und Seitenansicht.
- CSV sowie schrittweise XLSX- und ODS-Kompatibilität.

### Bereits implementiert (Entwicklungsstand)

- Arbeitsmappen mit mehreren Tabellenblättern und lokalem Öffnen/Speichern.
- Zellen bearbeiten, Formeln anzeigen und Ergebnisse berechnen.
- Formelleiste mit direkter Eingabe und Sprung zu Zelladressen; das sichtbare 12×40-Zellenfenster folgt dem ausgewählten Zellbereich.
- Arithmetik mit Zellbezügen sowie `SUM`, `AVERAGE`, `MIN`, `MAX`, `COUNT`, `ABS`, `ROUND`, `SQRT` und `POWER`.
- Begrenzte Zellbereichsauswertung, Erkennung zirkulärer Bezüge und Fehleranzeige.
- Tabellenblätter hinzufügen, umbenennen und entfernen (mindestens eines bleibt erhalten).
- CSV-Import und -Export für das aktive Tabellenblatt.
- Grundlegende Tastaturnavigation, Einzelzellen-Kopieren und begrenztes TSV-Einfügen.
- Zuletzt geöffnete Arbeitsmappen erneut öffnen und Verlauf löschen.

**Noch nicht fertig:** Zellformatierung, Bereichsauswahl, vollständige Zwischenablage, relative/absolute Bezüge, logische/Text-/Datums-/Suchfunktionen, Sortieren, Filtern, Diagramme, XLSX/ODS und Druck/PDF. Die neuen Tests sind geschrieben, aber noch nicht ausgeführt; die Funktionen sind daher nicht als verifiziert freigegeben. Speichern: Ctrl/Cmd+S, Speichern unter: Ctrl/Cmd+Shift+S, Öffnen: Ctrl/Cmd+O, Neu: Ctrl/Cmd+N.

## 5. StrudelSlides – Präsentationen

StrudelSlides ist für die Erstellung und Vorführung von Präsentationen vorgesehen.

### Geplanter Funktionsumfang

- Folien, Layouts, Masterfolien, Designs und Vorlagen.
- Textfelder, Formen, Bilder, Tabellen und Diagramme.
- Objekte auswählen, verschieben, skalieren, drehen, gruppieren und ausrichten.
- Ebenenreihenfolge, Hilfslinien, Raster und Einrastfunktionen.
- Folienübersicht, Notizen und Auswahlbereich.
- Übergänge und Animationen mit Zeitleiste.
- Präsentationsmodus, Referentenansicht und Vollbild.
- PDF-Ausgabe sowie schrittweise PPTX- und ODP-Kompatibilität.

### Bereits implementiert (Entwicklungsstand)

- Folien hinzufügen, duplizieren, löschen und navigieren.
- Textfelder, Rechtecke und Ellipsen einfügen, auswählen und verschieben.
- Eigenschaften von Text- und Formobjekten bearbeiten.
- Ebenenreihenfolge mit Vorwärts-/Rückwärts-Aktionen ändern.
- Folientitel, Hintergrundfarbe, Folienbreite/-höhe und Referentennotizen bearbeiten.
- Lokales Öffnen/Speichern, Rückgängig/Wiederholen und zuletzt geöffnete Präsentationen erneut öffnen.
- Schutz vor dem Öffnen einer anderen Präsentation bei ungespeicherten Änderungen.

**Noch nicht fertig:** Bilddateien tatsächlich rendern/einfügen, Größenänderungsgriffe, Mehrfachauswahl, Ausrichten, Folienmaster, Designs, Tabellen, Diagramme, Vollbild-Präsentation, PPTX/ODP und PDF. Die neuen Tests sind geschrieben, aber noch nicht ausgeführt; die Funktionen sind daher nicht als verifiziert freigegeben.

## 6. Dateien, Sicherheit und Datenschutz

- Speichere wichtige Dokumente regelmäßig, solange Wiederherstellung und automatische Sicherung noch nicht vollständig implementiert sind.
- Öffne nur Dateien aus vertrauenswürdigen Quellen.
- Office-Makros und eingebettete Skripte werden nicht automatisch ausgeführt.
- Bei Importen müssen nicht unterstützte Inhalte klar gemeldet werden.
- Eine Konvertierung darf das Original nicht ohne ausdrückliche Bestätigung überschreiben.
- StrudelOffice soll keine Dokumentinhalte hochladen und keine Telemetrie senden.

## 7. Sprachen und Darstellung

Die vorgesehenen Oberflächensprachen sind:

- English
- Deutsch
- Italiano

Die Sprache der Benutzeroberfläche und die Sprache eines Dokuments (z. B. für Rechtschreibprüfung) sind getrennte Einstellungen. Ein vollständiges Einstellungsmenü und ein systemweites Theme-System sind noch in Arbeit.

## 8. Bekannte Grenzen der Entwicklungsfassung

- StrudelText besitzt noch keine echte Rich-Text-Formatierung oder Mehrseiten-Paginierung.
- Der `.stext`-JSON-Prototyp ist noch kein endgültiges Dateiformat.
- DOCX, XLSX, PPTX, ODT, ODS, ODP, RTF und PDF sind noch nicht vollständig integriert.
- StrudelSheets besitzt einen ersten Formelkern und CSV-Workflow, aber noch keine vollständige Tabellenkalkulation.
- StrudelSlides hat einen frühen Folieneditor, aber noch keinen vollständigen Präsentationsmodus.
- Native Installer, Signierung, macOS-Notarisierung und distributionsspezifische Linux-Pakete fehlen.
- Die CI prüft die drei Betriebssysteme; manuelle GUI-Tests auf realer Hardware bleiben notwendig.

## 9. Hilfe und Fehlerberichte

Bei einem Fehler sollten folgende Informationen festgehalten werden:

1. Betriebssystem und Version.
2. Betroffene App und deren Versionsstand.
3. Schritte, mit denen sich der Fehler reproduzieren lässt.
4. Erwartetes und tatsächliches Verhalten.
5. Ob die Datei vorher gespeichert wurde und ob der Fehler mit einer bestimmten Datei auftritt.

Vor dem Melden eines Problems sollten vertrauliche Dokumentinhalte, persönliche Pfade und private Metadaten aus Screenshots und Logs entfernt werden.

## 10. Versions- und Funktionsstatus

Der verbindliche technische Fortschritt steht in den jeweiligen App-Dateien:

- `apps/strudel-text/Analyse.md`
- `apps/strudel-text/todo.md`
- `apps/strudel-sheets/Analyse.md`
- `apps/strudel-slides/Analyse.md`
- [Plattformunterstützung](docs/PLATTFORMEN.md)

Dieses Handbuch wird bei jedem größeren Funktionsmeilenstein aktualisiert. Implementierte Funktionen und geplante Funktionen müssen dabei getrennt bleiben.


### CSV import and export (StrudelSheets)

The active worksheet can be imported from and exported to UTF-8 CSV files using the toolbar. Import supports quoted fields, escaped double quotes, commas, CRLF line endings and embedded newlines. Numeric fields become numbers, fields beginning with `=` become formulas supported by the built-in arithmetic evaluator, and other fields remain text. Export writes calculated formula values rather than formula source text and uses standard CSV quoting. Reads and writes use the shared bounded file service; CSV processing is limited to 25 MiB, 250,000 cells, 100,000 rows and 16,384 columns. CSV export contains only the active worksheet and does not preserve workbook formatting or multiple sheets.
