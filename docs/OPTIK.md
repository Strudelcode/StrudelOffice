# Optik-Abgleich: StrudelOffice neben typischen Büroprogrammen

Runde N, 24.12.2026 (Fortschreibung von Runde M). Vorgabe des Nutzers: „am Ende soll das ausschauen wie die
richtigen Word, Excel und PowerPoint, aber mit meinem Logo und Namen“.

## Vorgehen

- **Ist-Aufnahmen:** Die drei Programme wurden in der Vorschau (Chromium über Playwright, Fenster 1280 × 800)
  fotografiert. Vergleichsbilder aus Runde K liegen in `shots/k-vergleich-writer.png`,
  `shots/k-vergleich-calc.png` und `shots/k-vergleich-slides.png` (links Ist-Aufnahme, rechts Schema). Die
  Aufnahmen aus Runde M stehen in `shots/m-writer-draw.png` (Register „Zeichnen“ mit Formen),
  `shots/m-writer-help.png` (Register „Hilfe“ mit Kürzelübersicht), `shots/m-writer-painter.png` (Format
  übertragen), `shots/m-writer-480.png` / `shots/m-writer-320.png` (verkleinerte Seite mit sichtbarem Lineal),
  `shots/m-calc-filter.png` (Häkchen-Liste des Autofilters), `shots/m-calc-filtered.png` (gefilterte Zeilen),
  `shots/m-calc-cf-dialog.png` (Dialog mit Formel-, Datenbalken- und Symbolsatz-Regel), `shots/m-calc-cf-rules.png`
  (Blatt mit Formel-Regel, Datenbalken und Symbolen), `shots/m-slides-find.png` (Suchen und Ersetzen mit
  markiertem Treffer), `shots/m-slides-700-sidebar.png` / `shots/m-slides-480-sidebar.png` (Seitenleiste als
  Überlagerung). **Runde N** ergänzt: `shots/n-schnellzugriff-writer.png` (Titelleiste mit Schnellzugriff),
  `shots/n-calc-suche.png` (Suchen und Ersetzen über alle Blätter mit markierten Treffern),
  `shots/n-calc-blattnav.png` / `shots/n-calc-blattmenu.png` / `shots/n-calc-blatt-ausgeblendet.png`
  (Blatt-Navigation, Kontextmenü, ausgeblendetes Blatt mit „… 1“), `shots/n-calc-datenbalken.png` (Farbverlauf),
  `shots/n-calc-painter-sticky.png` (dauerhaft aktives „Format übertragen“), `shots/n-writer-bild-markiert.png`,
  `shots/n-writer-bild-register.png`, `shots/n-writer-bild-zug.png`, `shots/n-writer-bild-zuschnitt.png`,
  `shots/n-writer-bild-umbruch.png`, `shots/n-writer-bild-reimport.png` (Kontextregister „Bild“, Zuschnitt am
  Bild, Umbruch, Reimport). Übersicht: `docs/LEISTUNG.md`, Abschnitt 16.6 und 17.6.
- **Vergleichsbild:** **Rechts** steht ein selbst gezeichnetes Schema des typischen Aufbaus der jeweiligen
  Programmart (Titelleiste, Registerkarten, Gruppen des Start-Registers, Lineal bzw. Formelleiste, Arbeitsfläche,
  Blattregister/Folienleiste/Notizbereich, Statuszeile). Die echten Programme (Word, Excel, PowerPoint) können in
  dieser Umgebung nicht gestartet werden; das Schema ist deshalb **keine Aufnahme**, sondern eine Scheme-Zeichnung
  aus `docs/OPTIK.md` und allgemein bekannten Aufbauprinzipien. Es enthält keine Namen und keine Logos fremder
  Hersteller. Der Vergleich ist daher ein Abgleich „Aufbau und Reihenfolge“ und keine pixelgenaue Messung.
- **Bewertung:** „passt“ = gleicher Aufbau, gleiche Reihenfolge, gleiche Farbe/Lage; „weicht ab“ = sichtbarer
  Unterschied. Abweichungen, die mit wenig Aufwand zu beheben waren, sind in den Runden K–N und O1–O10 sowie P1–P15
  behoben worden („in … behoben“). Der Stand der Statusspalten entspricht dem Code vom 28.12.2026.
- **Breitenprüfung (Runde L):** 320, 480, 640, 800 und 1280 px Fensterbreite, je Startseite und alle drei
  Programme (20 Fälle): kein waagerechter Überlauf, Registerkarten brechen ab 900 px um, sichtbare Gruppen
  liegen vollständig im Menüband, Titelleiste ohne Überstand. Werte und sichtbare Gruppen je Breite:
  `docs/LEISTUNG.md`, Abschnitt 15.3; Bilder: `shots/l-{home,writer,calc,slides}-{320,480,640,800,1280}.png`.
  In Runde M und erneut in Runde N grün (`l_probe.py`, 86 Prüfungen).

## Gemeinsam (alle drei Programme)

| Punkt | Typisch | StrudelOffice | Bewertung |
|---|---|---|---|
| Fenster-Titelleiste | Titel, Schnellzugriff, Minimieren/Maximieren/Schließen | **eigene schmale Titelleiste (34 px)** ganz oben: Startknopf (außer Startseite), Logo, „StrudelOffice“ + Programmname, Dateiname (klickbar zum Umbenennen), Speicherstatus, **Schnellzugriff** (Speichern, Rückgängig, Wiederholen, Drucken mit Symbolen und Tooltip), rechts Minimieren/Maximieren/Schließen | **in L/N behoben**: Aufbau, Höhe und Schnellzugriff passen (in N ergänzt; unter 640 px ausgeblendet, damit der Dateiname lesbar bleibt); die drei Fensterknöpfe sind eine Attrappe (Browserfenster) und sagen das per Hinweis |
| Farbcodierung | Blau (Text), Grün (Tabelle), Rot-Orange (Präsentation) | Blau `#185ABD`, Grün `#107C41`, Rot-Orange `#C43E1C` (auch Titelleiste) | passt |
| Registerkarten oben | Datei, Start, … | Datei, Start, … in gleicher Reihenfolge, aktives Register hinterlegt; bei schmalen Fenstern Umbruch in mehrere Zeilen | passt; einzelne Register fehlen (siehe unten) |
| Marke | Herstellerlogo oben links | eigenes Logo + „StrudelOffice“ in der Titelleiste | so gewünscht (eigene Marke) |
| Sprache | Deutsch | Deutsch, Englisch und Russisch; Sprachwahl oben rechts (Kürzel DE/EN/RU), beim ersten Start als Dialog mit Vorschlag nach Browsersprache; die Wahl wird im Browser gespeichert | **in P11/P15 ergänzt**; Italienisch offen |
| Zusammenarbeit | (nicht Teil der Optik) | Register „Überprüfen“ mit „Zusammenarbeiten“ und Schalter „Sitzung teilen“; grüner Sitzungs-Badge in der Titelleiste, farbige Punkte mit Kürzel und Position, dünne Cursor-Markierung im Dokument, Dialog mit Kennung, Mitgliedern, Beitritt und Fortschritt | **in P12–P14 ergänzt** (nur im selben Browser auf demselben Gerät) |

## Writer

**Was passt**

- Blaue Titelleiste und **zehn Registerkarten**: „Datei, Start, Einfügen, Zeichnen, Layout, Verweise,
  Format übertragen, Überprüfen, Ansicht, Hilfe“; „Datei“ als farbige Schaltfläche, „Start“ aktiv.
- Start-Register mit den Gruppen in typischer Reihenfolge: **Zwischenablage** (großes „Einfügen“, Schneiden,
  Kopieren), **Schriftart**, **Absatz**, **Formatvorlagen** (Galerie mit Vorschaukarten „Aa“), **Bearbeiten**
  (Suchen & Ersetzen, Rückgängig, Wiederholen).
- **Zeichnen** (in M neu): Formen **Rechteck, Ellipse, Linie, Pfeil** als Knöpfe, Farbwahl für Füllung und
  Linie, Liste der Formen der Seite mit „Löschen“; Formen erscheinen auf der Seite, lassen sich rückgängig
  machen und wandern mit in die .docx.
- **Format übertragen** (in M neu, eigenes Register mit Pinsel): Quellabsatz markieren → Pinsel → Zielabsatz
  markieren; übertragen werden Schriftart, Größe, Fett/Kursiv/Unterstrichen, Farbe, Hervorhebung, Ausrichtung
  und Aufzählung/Nummerierung. Esc bricht ab, ein Tabwechsel beendet den Pinsel; der Pinsel-Knopf zeigt den
  aktiven Zustand.
- **Hilfe** (in M neu): Übersicht der Tastenkürzel (Strg+S, Strg+Umschalt+S, Strg+O, Strg+P, Strg+Z/Y, Strg+B/I/U,
  Strg+H, Strg+F, Tab, Enter, F5, Esc) und eine Auswahl häufiger Sonderzeichen (€, §, ©, ®, ™, Aufzählung,
  Gedankenstrich) zum Einfügen.
- Waagerechtes Lineal über der Seite und **senkrechtes Lineal** links neben der Seite (Höhe = Seitenhöhe,
  graue Randbänder, zwei Textbereich-Marken); weiße Seite mit Schatten auf grauem Grund; A4. Seit O8 zeigen
  Seite und Lineal die in „Seite einrichten“ gewählten Maße, Ränder als Flächen und bei Spiegelrändern
  wechselnde Innen-/Außenseiten.
- **Schmale Fenster** (in M neu): Die Seite wird **verkleinert dargestellt** (Faktor 0,24–1,0, live beim Ziehen
  des Fensters), statt waagerecht zu scrollen; waagerechtes und senkrechtes Lineal werden mit verkleinert und
  bleiben sichtbar. Bei 480 px: Seite 396 px breit, Zoom 50 %; bei 320 px: Zoom 30 %. „Seitenbreite“ setzt
  wieder 100 %.
- **Bild-Werkzeuge** (in N neu): Ein Klick auf ein Bild markiert es (blaue Umrandung, acht Ziehgriffe an den
  Rändern und Ecken) und blendet das **Kontextregister „Bild“** ein (wie in Word: eine eigene Registerkarte
  neben den normalen Registern). Es bietet **Zuschneiden** (Links/Rechts/Oben/Unten in Prozent, „Zuschnitt 0“),
  **Größe** (Breite/Höhe in Pixel, Seitenverhältnis bleibt), **Position** (X/Y, „0 / 0“), **Umbruch**
  (Im Text, Quadrat links, Quadrat rechts, Hinter dem Text, Vor dem Text) und „Bild löschen“. Zuschneiden geht
  auch direkt am Bild durch Ziehen der Griffe; Esc hebt die Markierung auf. Alles wandert in die .docx
  (`a:srcRect`, `wp:anchor` mit `wrapSquare`/`wrapNone`, Position) und kommt beim Import zurück.
- **Suchen und Ersetzen** als eigene Leiste unter dem Menüband (Strg+H / Strg+F, Knopf im Start-Register,
  Treffer gelb markiert).
- Statuszeile: Seite/Wörter/Zeichen links, Ansicht („Seitenlayout“, „Seitenbreite“), Zoomregler und Sprache
  rechts.

**Was sichtbar abweicht**

| Abweichung | Aufwand | Status |
|---|---|---|
| Register „Zeichnen“ fehlte (Formen lagen unter „Einfügen“) | mittel | **in M behoben** (eigenes Register mit vier Formen, Farben, Liste, Löschen, Rückgängig) |
| „Format übertragen“ fehlte | mittel | **in M behoben** (eigenes Register mit Pinsel für Schrift und Absatz, Esc bricht ab) |
| Register „Hilfe“ fehlte | klein | **in M behoben** (Kürzelübersicht und Sonderzeichen) |
| Bei schmalen Fenstern blieb der A4-Bogen 794 px breit und wurde waagerecht gescrollt | klein | **in M behoben** (Seite und Lineal werden verkleinert dargestellt, kein waagerechtes Scrollen nötig) |
| Register „Sendungen“ fehlt | groß | **behoben in O3c**: Register „Sendungen“ mit Empfängerliste (Anrede, Name, Straße, PLZ, Ort; Zeilen hinzufügen, löschen, bearbeiten; im Browser gespeichert, zwei Beispielzeilen), „Platzhalter einfügen“ («Anrede», «Name», «Straße», «PLZ», «Ort» an der Cursorstelle) und Seriendruck („Seriendruck fertig stellen“ erzeugt je Empfänger ein Dokument mit eingesetzten Werten, Blättern und „Zur Vorlage“; „Drucken“ druckt alle über die Writer-Druckvorschau; leere Felder bleiben leer) |
| Kein echtes Satzspiegel-Layout: Seitenumbrüche werden aus Absatzhöhen geschätzt, kein Umbruch mitten in Tabellen, keine Endnoten | groß | **teilweise behoben**: „Seite einrichten“ mit Satzspiegel, Rändern, Bundsteg und Spiegelrändern (O8), Fußnoten und Inhaltsverzeichnis (P2); Seitenumbrüche bleiben geschätzt, Tabellen werden nicht über Seiten umbrochen |
| Keine Schnellzugriffleiste in der Titelleiste | klein | **in N behoben** (Speichern, Rückgängig, Wiederholen, Drucken mit Symbol und Tooltip in allen drei Programmen) |
| Keine Kontextregister beim Anklicken von Tabellen/Bildern | mittel | **in N/O1a behoben**: Register „Bild“ mit Zuschnitt, Größe, Position, Umbruch (N) und Kontextregister „Tabelle“ mit Zeile/Spalte einfügen/löschen, Verbinden/Teilen, Rahmen, Kopfzeile wiederholen (O1a); Zellschattierung und Spaltenbreite per Ziehen fehlen weiter |
| Bilder nicht zuschneidbar, kein Textumfluss | mittel | **in N/O1b/O2a behoben**: Zuschneiden an acht Griffen und über Prozentfelder, Größe, Position, Umbruch Im Text/Quadrat links/Quadrat rechts/Eng/Hinter/Vor dem Text, Export und Reimport in .docx; X-Versatz bei „Quadrat rechts“ bleibt erhalten (O1b), Text läuft neben dem Bild (O2a). Einschränkung: Der Textfluss um ein verankertes Bild wird in der Seitenansicht nur angenähert (die Seite bricht weiterhin nach Absatzhöhen um) |
| Keine Änderungen verfolgen, keine Kommentare, keine Felder/Querverweise | groß | **teilweise behoben**: Kommentare mit Antworten und Erledigt-Zustand (P3), Änderungen verfolgen mit Text, Formaten und Absatzmarken (P4b/P5); Felder und Querverweise offen |

## Calc

**Was passt**

- Grüne Titelleiste und Registerkarten „Datei, Start, Einfügen, Zeichnen, Seitenlayout, Formeln, Daten,
  Überprüfen, Ansicht“; „Start“ aktiv.
- Start-Register: **Zwischenablage**, **Schriftart**, **Ausrichtung**, **Zahl**, **Zellen**, **Sortieren und
  Filtern** (in M neu: A↓Z, Z↓A, Autofilter), **Formatvorlagen** (Bedingte Formatierung, **Format übertragen**)
  und **Bearbeiten** (AutoSumme, Löschen, Rückgängig, Wiederholen).
- **Sortieren und Filtern** (in M neu): „A↓Z“ und „Z↓A“ sortieren die aktuelle Spalte im Datenbereich;
  **Autofilter** legt in der Kopfzeile jeder Spalte einen ▾-Knopf an (auch im Register „Daten“). Ein Klick
  öffnet die **Häkchen-Liste** der Spalte mit allen Werten („(Leer)“ für leere Zellen), „Alle“, „OK“,
  „Filter entfernen“, „Abbrechen“. Nicht angehakte Zeilen werden ausgeblendet (auch beim Scrollen und mit den
  Pfeiltasten übersprungen), der Kopf bleibt, die Statuszeile meldet „x von y Zeilen werden angezeigt“ und der
  ▾-Knopf der Spalte ist markiert. „Filter löschen“ im Menüband entfernt den Autofilter wieder; die
  ausgeblendeten Zeilen sind reine Anzeige und werden nicht gespeichert oder exportiert.
- **Format übertragen** (in M neu, Pinsel im Start-Register): Quellzelle markieren → Pinsel → Zielbereich
  markieren; übertragen werden Schriftart, Größe, Fett/Kursiv/Unterstrichen, Schrift- und Füllfarbe, Rahmen,
  Zahlenformat, Ausrichtung und Zeilenumbruch. Esc bricht ab; Rückgängig macht die Übertragung als einen
  Schritt rückgängig. **In N neu:** Ein **Doppelklick** auf den Pinsel lässt ihn aktiv, bis Esc gedrückt wird
  (mehrere Ziele nacheinander); ein Einzelklick endet wie bisher nach einem Ziel.
- **Suchen und Ersetzen** (in N neu, wie in Writer): Knopf „Suchen und Ersetzen“ im Start-Register, Strg+H oder
  Strg+F öffnet die Leiste unter dem Menüband; gesucht wird auf **allen Blättern** in Zellinhalten und Formeln,
  Treffer werden in der Zelle gelb umrandet (der aktuelle kräftiger), die Trefferanzeige nennt Nummer, Blatt und
  Zelle („Treffer 2 von 5 – Blatt „Tabelle1“ · B1“). Enter/Umschalt+Enter springt vor/zurück (auch aufs nächste
  Blatt), „Ersetzen“ ersetzt einzeln, „Alle ersetzen“ über alle Blätter, „Groß/Klein“ beachtet die Schreibweise,
  Esc schließt und entfernt die Umrandung; jede Ersetzung ist rückgängig zu machen.
- **Blatt-Navigation und Blatt-Kontextmenü** (in N neu): Links in der Blattleiste springen ◀◀ ◀ ▶ ▶▶ zum
  ersten/vorigen/nächsten/letzten sichtbaren Blatt. Rechtsklick auf ein Blattregister öffnet ein eigenes Menü
  (Blatt umbenennen, duplizieren, löschen, ausblenden, ausgeblendete wieder einblenden, neues Blatt); ein
  ausgeblendetes Blatt verschwindet aus der Leiste und wird in der .xlsx mit `state="hidden"` geschrieben; ein
  gelber Knopf „… n“ blendet alle wieder ein.
- **Bedingte Formatierung** (Dialog im Stil der anderen Dialoge, in M um drei Regelarten erweitert):
  Zellwert-Regeln, Text enthält, Farbskala (3 Stufen) und neu **Formel** (Formel ohne „=“ schreiben, z. B.
  `REST($A4;2)=1`; relative/absolute Bezüge werden je Zelle angepasst), **Datenbalken** (Balken in der Zelle,
  Farbe wählbar, Vorgabe `#638EC6`) und **Symbolsatz** (3 Symbole ▲ ● ▼ mit Schwellen in Prozent, Vorgabe
  0/33/67). **Datenbalken** werden seit N mit **Farbverlauf** gezeichnet (vom gewählten Farbton links zu einer
  helleren Stufe rechts). Alle Regelarten werden angezeigt, als `.xlsx` exportiert (`<formula>`, `<dataBar>`,
  `<iconSet>`) und wieder importiert.
- Formelleiste mit Namefeld, `fx` und Eingabefeld; Spaltenköpfe, Zeilenköpfe, Zellraster; Markierungsrahmen in
  Grün; Blattregister unten links; Statuszeile mit „Bereit“ und Ansicht/Zoom.

**Was sichtbar abweicht**

| Abweichung | Aufwand | Status |
|---|---|---|
| „Format übertragen“ (Pinsel) fehlte | klein | **in M behoben** |
| Sortieren/Filtern im Menüband fehlte | mittel | **in M behoben** (A↓Z, Z↓A, Autofilter mit Häkchen-Liste je Spalte, „Filter löschen“) |
| Bedingte Formatierung nur als Zellwert-, Text- und Farbskala-Regeln | mittel | **in M behoben** (neu: Formel, Datenbalken, Symbolsatz – Anzeige, Export, Import) |
| „Bearbeiten“ zeigt AutoSumme, Löschen, Rückgängig/Wiederholen, kein Suchen/Ersetzen | mittel | **in N behoben**: „Suchen und Ersetzen“ im Start-Register, Strg+H/Strg+F, Treffer über alle Blätter markiert, Ersetzen einzeln/alle |
| Blattregister nur links unten, kein horizontaler Bildlauf/Blatt-Navigation | klein | **in N behoben**: ◀◀ ◀ ▶ ▶▶, Kontextmenü auf dem Register (Umbenennen, Duplizieren, Löschen, Ausblenden, Einblenden), „… n“ für ausgeblendete Blätter |
| Datenbalken nur als einfarbiger Balken (kein Farbverlauf, kein Mindest-/Höchstwert-Regler) | klein | **behoben** (N: Farbverlauf; O2b: Mindest-/Höchstwert je „Automatisch“ oder „Wert“, bleibt im `.xlsx`-Rundlauf erhalten – Regler waren bereits im Quelltext, in O2b geprüft und mit Tests abgesichert) |
| Symbolsatz nur die drei Zeichen ▲ ● ▼ (keine Ampel-/Pfeil-Varianten, keine 4-/5-stufigen Sätze) | klein | offen (3 Symbole ▲ ● ▼ mit Schwellen in Prozent sind vorhanden; weitere Varianten fehlen) |
| Keine Datenüberprüfung | mittel | **in P6 behoben**: Dialog „Datenüberprüfung“, Auswahlliste mit Pfeil, Eingabemeldung, Fehlermeldung, Prüfung verletzter Zellen, höchstens 256 Regeln je Blatt |
| Zeilen/Spalten einfügen und löschen fehlte | mittel | **in P7 behoben**: Gruppe „Zeilen & Spalten“, Kontextmenü auf Kopfzellen, Formeln/Formen/Diagramme wandern mit, Rückgängig |
| Pivot-Leiste auf schmalen Anzeigen abgeschnitten, kein Hinweis auf veraltete Auswertung | klein | **in P8 behoben** (Umbruch, oranger Hinweis „Pivot veraltet, bitte aktualisieren“) |
| Kein „Daten → Text in Spalten / Duplikate entfernen“ (Suchen/Ersetzen ist in N behoben) | mittel | **teilweise in O2c**: „Text in Spalten“ (Trennzeichen inkl. eigenes Zeichen, Vorschau, Undo/Redo) vorhanden, Dialog schließt nach dem Aufteilen; „Duplikate entfernen“ offen |
| Diagramme (Säulen, Linien, Kreis) im Blatt bearbeitbar (Art, Bereich, Titel, Achsen, Legende, Datenbeschriftungen, Ziehen/Größe); Pivot-Tabellen und Bilder im Blatt | mittel | **in O7/O9 behoben** (Diagramme in O7; Pivot-Tabellen in O9; Bilder im Blatt bleiben offen) |
| „Format übertragen“ nur einmalig (kein Doppelklick für mehrere Ziele) | klein | **in N behoben**: Doppelklick auf den Pinsel lässt ihn bis Esc aktiv |

## Slides

**Was passt**

- Rot-orange Titelleiste und Registerkarten „Datei, Start, Einfügen, Zeichnen, Entwurf, Übergänge,
  Animationen, Bildschirmpräsentation, Überprüfen, Ansicht“.
- Start-Register: **Zwischenablage** (großes „Einfügen“, Ausschneiden, Kopieren), **Bearbeiten** (Rückgängig,
  Wiederholen, **Suchen und Ersetzen**), **Folien** (Neue Folie, Layout, ▲▼, Duplizieren, Löschen), **Schrift**,
  **Absatz**, **Zeichnen**, **Anordnen**.
- **Suchen und Ersetzen** (in M neu, wie in Writer): Knopf „Suchen und Ersetzen“ im Start-Register, Strg+H oder
  Strg+F öffnet die Leiste unter dem Menüband: Feld „Suchen“, „Weitersuchen“ (Enter), „Zurück“ (Umschalt+Enter),
  ✕ (Esc), Feld „Ersetzen“, „Ersetzen“, „Alle ersetzen“, „Groß/Klein“, Trefferanzeige („Treffer 2 von 5 –
  Folie 1“). Treffer werden auf der Folie **gelb markiert** (CSS-Highlight), die Suche geht über alle Folien
  und alle Textobjekte; Ersetzen springt zur Trefferfolie; jede Ersetzung ist ein Rückgängig-Schritt.
- Folienleiste links, Bühne in der Mitte, Notizbereich darunter, **rechte Seitenleiste** („Folie“:
  Hintergrund, Design, Hinweise) mit Zuklapp-Knopf (Chevron ›/‹) und Schalter „Seitenleiste“ in der Statuszeile.
  **Unter 820 px** (in M neu) wird die Seitenleiste nicht mehr ausgeblendet: Der Chevron bleibt am rechten Rand
  sichtbar, ein Klick klappt die Leiste als **Überlagerung über die Bühne** auf (236 px breit, oben/unten
  bündig), ein zweiter Klick auf den Chevron schließt sie wieder (wie bei breiten Fenstern).
- **Zoomregler** in der Statuszeile (50–200 %, Schritt 10, `−`/`+`, Prozentanzeige).
- Statuszeile: „Folie x von y“, Ansicht, Design und Sprache.

**Was sichtbar abweicht**

| Abweichung | Aufwand | Status |
|---|---|---|
| Kein „Suchen/Ersetzen“ | mittel | **in M behoben** (Leiste wie in Writer, Strg+H/Strg+F, Treffer markiert, Ersetzen einzeln/alle, Rückgängig) |
| Rechte Seitenleiste unter 820 px nicht erreichbar | mittel | **in M behoben** (Chevron bleibt sichtbar, Leiste öffnet als Überlagerung über der Bühne) |
| Kein Handzettel-/Notizseiten-Druck (nur eine Folie pro Querformat-Seite) | mittel | **in O5 behoben**: Register „Ansicht“ → Gruppe „Drucken“ mit „Folien“, „Handzettel“ (1/2/4/6 Folien pro Seite als Raster mit Foliennummern) und „Notizen“ (Folie mit Notiztext pro Seite); in der vorhandenen Druckvorschau umschaltbar; Notizen je Folie werden in der .pptx gespeichert und wieder gelesen |
| Kein Folienmaster: Designs und Layouts nicht bearbeitbar, keine Platzhalter-Verknüpfung | mittel | **in O4 behoben**: Fenster „Folienmaster“ (Register „Ansicht“) mit Hintergrundfarbe/-bild, Schriftart und -farbe für Titel und Text sowie Position/Größe der Platzhalter; Folien erben die Werte, eigene Formatierungen bleiben; sofort sichtbar, rückgängig, im .pptx-Export und Reimport erhalten. Designs und Layouts selbst bleiben unverändert |
| Animationen ohne Bewegungspfade/Hervorhebungen, Übergänge ohne Zoom/Morphen/Splittern | mittel | **in O6 teilweise behoben**: Bereich „Animation“ (Register „Ansicht“) mit Zeitachse je Objekt (Effekt, Startart, Dauer, Verzögerung, ziehbare Balken, Abspielen/Stopp im Bühnenbereich); .pptx speichert Effekte, Startarten, Dauer und Verzögerung. Bewegungspfade/Hervorhebungen und Zoom/Morphen/Splittern fehlen weiter |
| Keine Tabellen, Diagramme oder SmartArt-Objekte auf Folien | groß | offen |
| Keine Referentenansicht mit Notizen und Zeit (Notizen nur mit N im Präsentationsmodus) | mittel | offen |

## Was noch fehlt, um wirksam wie das Original zu wirken (Runde N, Stand 28.12.2026)

Kurz und ehrlich: Der **erste Eindruck** (Titelleiste, Register, Gruppen, Farben, Lineal/Formelleiste,
Galerie, Dialoge, Statuszeile) passt in allen drei Programmen. Was den Unterschied im Alltag noch ausmacht,
sortiert nach Aufwand. **Stand 28.12.2026:** Umgesetzte Punkte sind mit „erledigt“ und der Runde markiert
(O1–O10, P1–P15); alle übrigen Punkte sind weiter offen.

**Klein (wenige Stunden je Punkt)**
- Writer: Kontextregister „Tabelle“ mit Zeile/Spalte, Verbinden/Teilen, Rahmen und Kopfzeile wiederholen – **erledigt (O1a)**;
  Schattierung und Spaltenbreite per Ziehen offen; Bildgröße auch durch Ziehen an der Bildecke offen; Textfluss-Umbruch im Satzspiegel offen (siehe groß).
- Calc: AutoFit per Doppelklick auf die Spalten-/Zeilengrenze offen;
  weitere Symbol-Varianten offen; Knopf „Weitere Blätter“ für sehr viele
  Register offen (die Leiste scrollt bereits).
- Slides: Knopf „Ans Fenster anpassen“ (100 %) und Layout-Vorschau im Menü offen; Foliennummern ein-/ausblenden offen;
  Suche mit „Nur aktuelle Folie“-Schalter offen.
- Gemeinsam: Zoomstufe und Ansicht je Programm merken, seitengenaue Lineal-Marken, Schnellzugriff anpassbar – offen.
  Sprache DE/EN/RU **erledigt (P11)**; Italienisch offen.

**Mittel (Tage bis wenige Wochen)**
- Writer: Tabellenwerkzeuge **erledigt (O1a)**, Schattierung offen; Kopf-/Fußzeile und Seitenränder je Abschnitt offen;
  Fußnoten **erledigt (P2)**; Register „Überprüfen“ gibt es (Kommentare P3, Änderungen verfolgen P4b/P5, Rechtschreibung P9/P15);
  Silbentrennungs-Hinweis offen; Suchen mit Platzhaltern offen; „Seite einrichten“ **erledigt (O8)**.
- Calc: „Text in Spalten“ und „Gültigkeit“ (Datenüberprüfung) **erledigt (O2c/P6)**; „Duplikate entfernen“ offen;
  Zellkommentare offen; Namen für Bereiche offen; Blattschutz offen; eigene Zahlenformat-Codes offen;
  Pivot-Tabellen **erledigt (O9)**.
- Slides: Übergänge mit Dauer und Ton offen; Linien- und
  Kreisdiagramme auf Folien offen; Objekt-Formatierung mit Schatten und Transparenz offen;
  Folienmaster **erledigt (O4)**, Handzettel/Notizen-Druck **erledigt (O5)**, Animations-Zeitachse **erledigt (O6)**.
- Gemeinsam: vollständige Kontextmenüs je Objektart, Rückgängig mit Verlauf, Tastaturbedienung
  der Menübänder (Alt-Zugriffstasten) – offen.

**Groß (Wochen bis Monate, in dieser Runde bewusst weggelassen)**
- Writer: Umbruch mitten in Absätzen/Tabellen, Silbentrennung, Tabellen über Seiten offen; Änderungen verfolgen und
  Kommentare **erledigt (P3–P5)**; Felder und Querverweise offen; Inhaltsverzeichnis einfügen/aktualisieren **erledigt (P2)**;
  Seriendruck über die Empfängerliste hinaus (Etiketten, Filter, Bedingungen, Sortierung) offen.
- Calc: Pivot-Tabellen **erledigt (O9)**; bearbeitbare Diagramme **erledigt (O7)**; inkrementelle
  Neuberechnung sehr großer Blätter offen; Bilder und Formen mit Text offen; Blattschutz und bedingte Formatierung mit
  übergreifenden Bezügen offen.
- Slides: Animations-Zeitachse **erledigt (O6)**; Bewegungspfade und Hervorheben offen; weitere Übergänge
  (Morphen, Zoom, Splittern) offen; Tabellen, Diagramme und SmartArt auf Folien offen; Referentenansicht offen.
- Gemeinsam: Zusammenarbeit im selben Browser auf demselben Gerät **erledigt (P12–P14)**; Zusammenarbeit über
  mehrere Geräte, Cloud-Ablage und Makros offen; Kommentare im Writer **erledigt (P3)**.

**Offen gesagt (Stand 28.12.2026):** Von den großen Punkten sind inzwischen mehrere umgesetzt (Fußnoten,
Inhaltsverzeichnis, Kommentare und Änderungen verfolgen in Writer; bearbeitbare Diagramme und Pivot-Tabellen
in Calc; Folienmaster und Animations-Zeitachse in Slides; Zusammenarbeit im selben Browser). Offen bleiben
vor allem der echte Seitenumbruch in Writer, Silbentrennung, Bewegungspfade und weitere Übergänge, Tabellen
und Diagramme auf Folien, die Referentenansicht, Blattschutz sowie Zusammenarbeit über mehrere Geräte. Für
gewöhnliche Dokumente, Tabellen und Präsentationen wirkt StrudelOffice wie das Original mit eigenem Namen
und Logo.

## Fazit

In Runde N sind die mittleren und kleinen Lücken aus der M-Liste geschlossen worden: Alle drei Programme haben
eine Schnellzugriffleiste in der Titelleiste (Speichern, Rückgängig, Wiederholen, Drucken); Calc hat Suchen und
Ersetzen über alle Blätter, Blatt-Navigation mit Kontextmenü (Umbenennen, Duplizieren, Löschen, Ausblenden),
Datenbalken mit Farbverlauf und ein bis Esc dauerhaft aktives „Format übertragen“ (Doppelklick); Writer hat das
Kontextregister „Bild“ mit Zuschneiden (auch direkt an acht Griffen), Größe, Position und Umbruch sowie Export
und Reimport in die .docx. Offen bleiben die großen Punkte (echtes Satzspiegel-Layout, Diagramm-/Master-
Bearbeitung, Zusammenarbeit) und einige kleine/mittlere Komfortfunktionen (z. B. Kontextregister für Tabellen,
Datenbalken-Regler, „Alle abwählen“). Diese Punkte stehen auch in der README unter „Grenzen“.

## Nachtrag Runde O1a (24.12.2026)

Der kleine Writer-Punkt aus der N-Liste ist umgesetzt: Steht der Schreibzeiger in einer Tabelle, erscheint oben
im Menüband das Kontextregister „Tabelle“ (wie „Tabellenwerkzeuge“ in Word). Es zeigt genau die vereinbarten
Knöpfe: Zeile oben, Zeile unten, Spalte links, Spalte rechts, Zelle verbinden, Zelle teilen, Rahmen an/aus,
Kopfzeile wiederholen, Zeile löschen, Spalte löschen; dazu einen Hinweis „Tabelle 4 × 3 · Zelle A4“ und bei
markiertem Bereich dessen Koordinaten. Verbundene Zellen, Rahmen und die wiederholte Kopfzeile bleiben im
`.docx`-Export und beim Reimport erhalten. Bild: `shots/o-writer-table.png`.

Weiter offen (unverändert): Zellschattierung und Spaltenbreiten per Ziehen, Tabellen über Seiten hinweg,
Tabellenstile, Formeln in Tabellenzellen.

## Nachtrag Runde O1b (24.12.2026)

Bei Bildern mit Umbruch „Quadrat rechts“ bleibt der X-Versatz beim `.docx`-Export und beim Reimport erhalten
(Export schreibt die Lage ab linker Satzspiegelkante, der Import rechnet sie mit der Satzspiegelbreite wieder
zurück); andere Umbrucharten sind unverändert. Zusätzlich behoben: Dokumente mit umflossenen Bildern zeigten
wegen eines Fehlers im Seitenumbruch eine leere Seite – der Text läuft jetzt wieder links bzw. rechts neben dem
Bild weiter, und das Bild ist nach dem Reimport sichtbar. Bild: `shots/o-image-offset.png`.

## Nachtrag Runde O2a (24.12.2026)

Bei „Quadrat links“, „Quadrat rechts“ und dem neuen „Eng“ steht der Text neben dem Bild: Bildabsätze ohne Text
haben keine Zeilenhöhe mehr, der Text beginnt direkt auf Bildhöhe und läuft neben dem Bild statt darunter. Die
Bildbreite zählt nicht mehr als Schriftgröße; mehrere Bilder hintereinander stehen nebeneinander bzw. untereinander
ohne Überlappung. Nach dem `.docx`-Export und Reimport sieht es genauso aus. „Eng“ steht im Register „Bild“ als
„Eng (Text direkt neben dem Bild)“ (6 px Abstand, Text rechts). Bild: `shots/o-wrap-around.png`.

## Nachtrag Runde O2b (24.12.2026)

Datenbalken: Im Regel-Dialog lassen sich Minimum und Maximum je auf „Automatisch“ oder „Wert“ stellen; die
Balkenlänge folgt diesen Grenzen, die Regelbeschreibung nennt feste Werte, und der `.xlsx`-Export/Reimport
erhält sie. Autofilter: „Alle abwählen“ im Filterfenster entfernt alle Haken auf einmal, das Fenster bleibt offen
und einzelne Haken lassen sich neu setzen. Bild: `shots/o-calc-bars.png`.

## Nachtrag Runde O2c (24.12.2026)

„Text in Spalten“ im Register „Daten“ teilt markierte Zellen an Semikolon, Komma, Tabulator, Leerzeichen oder einem
eigenen Zeichen auf mehrere Spalten nach rechts auf, mit Vorschau der Aufteilung; Schließen, Abbrechen und Esc
funktionieren, und der Dialog schließt nach „Aufteilen“ (behoben). Strg+Z macht die ganze Aufteilung in einem
Schritt rückgängig, Strg+Y wiederholt sie. Bild: `shots/o-text-to-columns.png`.

## Nachtrag Runde O3a (25.12.2026)

Neues Register „Sendungen“ zwischen „Überprüfen“ und „Ansicht“: Menüband mit „Empfängerliste“ und Statuszeile.
Das Fenster „Empfängerliste“ zeigt eine Tabelle mit Anrede, Name, Straße, PLZ und Ort; jede Zelle ist direkt
bearbeitbar, „Zeile hinzufügen“ hängt eine Zeile an, „Löschen“ entfernt sie, „Schließen“/Esc schließen das
Fenster. Beim ersten Öffnen stehen zwei Beispielzeilen bereit; die Liste wird bei jeder Änderung unter
`strudel.writer.recipients` im Browser gespeichert und übersteht ein Neuladen. Bild: `shots/o-sendungen-liste.png`.

## Nachtrag Runde O3b (25.12.2026)

„Platzhalter einfügen“ im Register „Sendungen“ öffnet eine kleine Auswahl mit «Anrede», «Name», «Straße», «PLZ»
und «Ort». Ein Klick setzt den Platzhalter als normalen Text an der Cursorstelle ein (Modell, Seite und Autosave
sofort aktualisiert), Esc/Schließen bricht ab. Die Einfügung lässt sich mit Strg+Z entfernen und mit Strg+Y
wiederherstellen. Platzhalter überstehen Speichern als `.docx` und erneutes Öffnen unverändert. Bild:
`shots/o-platzhalter.png`.

## Nachtrag Runde O3c (25.12.2026)

„Seriendruck fertig stellen“ ersetzt in der Vorlage «Anrede», «Name», «Straße», «PLZ» und «Ort» durch die Werte
jedes Empfängers und zeigt je Empfänger ein schreibgeschütztes Dokument im Writer-Fenster; die Leiste
„Seriendruck · Empfänger i von n · Name“ blättert mit „◀ Zurück“/„Weiter ▶“ und führt mit „Zur Vorlage“ zurück
zum Ausgangsdokument. Leere Felder bleiben leer (kein „undefined“, kein «»). „Drucken“ öffnet die vorhandene
Druckvorschau mit allen Empfängerdokumenten hintereinander. Bilder: `shots/o-serienbrief-fertig.png`,
`shots/o-serienbrief-druck.png`.

## Nachtrag Runde O4 (25.12.2026)

Fenster „Folienmaster“ im Register „Ansicht“: Der Nutzer legt für alle Folien Hintergrundfarbe oder
Hintergrundbild, Schriftart und Schriftfarbe für Titel und Text sowie Position und Größe der Platzhalter für Titel
und Inhalt fest. Jede Folie übernimmt diese Werte, solange sie nicht selbst eine eigene Formatierung hat (eigener
Folienhintergrund, eigene Schrift/Farbe/Position eines Textfelds). Änderungen sind sofort auf allen Folien und
Miniaturansichten sichtbar, mit einem Rückgängig-Schritt rückgängig zu machen und überstehen den .pptx-Export und
den Reimport. Bild: `shots/o-folienmaster.png`.

## Nachtrag Runde O5 (25.12.2026)

Handzettel und Notizen drucken in Slides über den vorhandenen Druckweg: Im Register „Ansicht“ (Gruppe „Drucken“)
und in der Druckvorschau selbst lässt sich zwischen „Folien“ (eine Folie pro Querformat-Seite), „Handzettel“
(1, 2, 4 oder 6 Folien pro Seite als kleine Bilder im Raster, mit Foliennummern unter jedem Bild) und „Notizen“
(eine Hochformat-Seite mit Folie und ihrem Notiztext) wählen. Das Notizfeld unter der Folie gibt es je Folie;
seine Texte überstehen Speichern als .pptx und erneutes Öffnen. Bild: `shots/o-handzettel.png`.

## Nachtrag Runde O6 (25.12.2026)

Animations-Zeitachse in Slides: Über „Ansicht“ → „Animation“ erscheint unter der Bühne der Bereich „Animation“
mit den Objekten der Folie untereinander, je Effekt (Einblenden, Von links/rechts/oben/unten hereingleiten,
Ausblenden, Erscheinen, Verschwinden), Startart („Beim Klick“, „Mit vorheriger“, „Nach vorheriger“), Dauer und
Verzögerung in Sekunden als Eingabefeld und als ziehbarer Balken (Balken = Verzögerung, rechte Kante = Dauer).
„▶ Abspielen“ spielt die Folie mit den Animationen im Bühnenbereich ab, „■ Stopp“ beendet die Vorschau.
Effekte, Startarten, Dauer und Verzögerung werden in der .pptx gespeichert und beim Reimport gelesen. Bild:
`shots/o-animation-zeitachse.png`.


## Nachtrag Runde O7 (25.12.2026)

Bearbeitbare Diagramme in Calc: „Einfügen“ → „Diagramm“ erzeugt aus dem markierten Bereich ein Diagramm als Feld
über den Zellen (Kopfzeile mit Titel, Art, „Bearbeiten“, „×“; Ecke unten rechts zum Ziehen der Größe). Doppelklick
oder „Bearbeiten“ öffnet rechts das schwebende Panel „Diagramm bearbeiten“ mit Diagrammart (Säulen, Linien, Kreis),
Datenbereich (Eingabefeld oder „Aktuelle Markierung“), Titel, X-/Y-Achsentitel sowie Legende und Datenbeschriftungen
(Ja/Nein). Das Diagramm zeichnet sich sofort neu, wandert beim Scrollen mit dem Blattinhalt und bleibt beim
Verschieben über den Zellen; Lage, Größe und Einstellungen überstehen Speichern als `.xlsx` und erneutes Öffnen.
Bild: `shots/o-diagramm-bearbeiten.png`.


## Nachtrag Runde O8 (25.12.2026)

„Seite einrichten“ im Register „Layout“ öffnet ein Fenster mit Seitenformat (A4, A5, Letter, eigenes Maß),
Ausrichtung, Rändern oben/unten/links/rechts, Bundsteg, Spiegelrändern (innen/außen) und Abstand von Kopf-/
Fußzeile zur Blattkante – alle Längen in Zentimetern. Die Seite zeigt den Satzspiegel mit getönten Randflächen
und gestricheltem Rahmen, das Lineal die Randbänder und Textbereichsmarken; bei Spiegelrändern wechselt die
breite Innenseite wie im Buch von Seite zu Seite. „Standard wiederherstellen“ setzt A4 hoch mit 2,5 cm rundum.
Alle Maße stehen in der `.docx` (`pgSz`, `pgMar` mit `header`/`footer`/`gutter`, `<w:mirrorMargins/>` in
`settings.xml`) und kommen beim Öffnen zurück. Bild: `shots/o-satzspiegel.png`.


## Nachtrag Runde O9 (25.12.2026)

Pivot-Tabellen in Calc: „Daten“ → „Pivot-Tabelle“ öffnet einen Dialog mit Quelldaten (markierter Bereich oder
eingetippt), Zeilenfeld, optionalem Spaltenfeld, Wertefeld und Rechenart (Summe, Anzahl, Mittelwert, Min, Max);
die erste Zeile des Bereichs liefert die Feldnamen. Das Ergebnis steht als echtes Blatt „Pivot“ mit
Zeilen-/Spaltenbeschriftungen, Summenspalte, Summenzeile und Gesamtwert (Kopfzeile blau hinterlegt, Summen fett,
Rahmen). Über dem Raster zeigt eine Leiste Quelle, Bereich und Felder sowie „Aktualisieren“ (rechnet aus den
aktuellen Quelldaten neu) und „Zurück zur Quelle“ (wechselt zum Quellblatt mit markiertem Bereich). Das Pivot-Blatt
wird als normales Blatt mit Werten in der `.xlsx` gespeichert und kommt beim Öffnen mit Leiste und Werten zurück.
Bild: `shots/o-pivot.png`.


## Nachtrag Runde O10 (25.12.2026)

Gesamtprobe über Writer, Calc und Slides auf der Vorschau (`?v=o10`, Playwright, Fenster 1280 × 800). Die
Galerie liegt unter `shots/gesamt/` und zeigt die wichtigsten Ansichten der geprüften Abläufe:

- `01-writer-satzspiegel.png` – Writer: Fenster „Seite einrichten“ mit Buchlayout (Spiegelränder, Bundsteg,
  Kopf-/Fußzeile) und getöntem Satzspiegel.
- `02-writer-serienbrief-fertig.png` – Writer: Serienbrief fertig gestellt, Empfänger 1 von 3 (Erika Mustermann)
  im Brief und Empfängerleiste mit Blätterknöpfen.
- `03-writer-serienbrief-druck.png` – Writer: Druckvorschau mit drei Empfängerdokumenten und eigenen
  Empfängerköpfen.
- `04-writer-tabelle.png` – Writer: eingefügte 3×3-Tabelle mit „Artikel“, nach „Zeile unten“ vier Zeilen, offenes
  Kontextregister „Tabelle“.
- `05-writer-bild-umbruch.png` – Writer: Bild mit Umbruch „Quadrat links“ (Bild-Register sichtbar), Text läuft
  rechts neben dem Bild, darunter die Tabelle.
- `06-calc-diagramm.png` – Calc: bearbeitbares Liniendiagramm „Umsatz je Monat“ mit Achsentiteln und
  Datenbeschriftungen, Panel „Diagramm bearbeiten“.
- `07-calc-pivot-dialog.png` – Calc: Dialog „Pivot-Tabelle“ mit Bereich A1:C6 und Vorauswahl
  Monat/Produkt/Umsatz/Summe.
- `08-calc-pivot.png` – Calc: Blatt „Pivot“ mit Werten, Summenspalte/-zeile, Gesamt 68 und Leiste
  „Aktualisieren“/„Zurück zur Quelle“.
- `09-calc-datenbalken.png` – Calc: Datenbalken in der Umsatzspalte und Dialog „Bedingte Formatierung“.
- `10-slides-notizen.png` – Slides: drei Folien in der Übersicht, Folie 3 aktiv, Notizenbereich mit
  Abschlussnotiz.
- `11-slides-master.png` – Slides: Fenster „Folienmaster“ mit geändertem Hintergrund, Schriftarten, Farben und
  Platzhaltermaßen.
- `12-slides-zeitachse.png` – Slides: Animations-Zeitachse mit zwei Balken und laufender Vorschau
  („Animationsvorschau läuft“).
- `13-slides-handzettel-2.png` – Slides: Handzettel 2 Folien pro Seite (zwei Seiten, Folien 1–3 mit Nummern).
- `14-slides-handzettel-6.png` – Slides: in der Vorschau auf 6 Folien pro Seite umgestellt (eine Seite, sechs
  Plätze, drei belegte).
- `15-slides-notizen-druck.png` – Slides: Druckvorschau „Notizen“ mit Hochformat-Seite, Folie 1 und Notiztext.


## Nachtrag Runde P1 (25.12.2026)

Nachholproben zu den offenen Punkten aus O10, gemessen an der Vorschau nach Deploy P1 (`?v=p1…`, Playwright,
Fenster 1280 × 800); Werte in `docs/LEISTUNG.md`, Abschnitt 33. Die neuen Bilder liegen unter `shots/p1/`:

- `p1-diagramm-unter-daten.png` – Calc: neu eingefügtes Diagramm „Umsatz je Monat“ liegt jetzt ab Zeile 7, also
  8 px unter dem markierten Bereich A1:C6; die Datenzellen und das Panel „Diagramm bearbeiten“ bleiben sichtbar.
- `p1-animation-vorschau.png` – Slides: laufende Animationsvorschau mit Titel, Untertitel und drittem Textfeld;
  die Füllmodus-Korrektur hält Objekt 1 zwischen seinen beiden Animationen sichtbar.
- `p1-pivot-ohne-spaltenfeld.png` – Calc: Pivot-Blatt ohne Spaltenfeld mit genau einer Wertspalte
  „Summe von Umsatz“ (Jan 30, Feb 20, Mär 8, Summe 58) und Leiste mit „ohne Spaltenfeld“.
- `p1-pdf-writer.png`, `p1-pdf-calc.png`, `p1-pdf-slides.png` – gerenderte erste Seiten der über den
  Browser-Druckweg erzeugten PDFs (`downloads/p1/`): Writer mit Buchlayout und Spiegelrand, Calc mit Raster und
  Diagramm unter den Daten, Slides-Handzettel 2 mit zwei Folien auf der ersten Seite.

Die Druckvorschau zeigt das Diagramm im Calc-Blatt nun ebenfalls unterhalb der Daten statt darüber; die
Druckseiten-Ränder des Writers und die Handzettel-Aufteilung sind unverändert. Die Oberfläche selbst wurde nicht
umgestaltet; neu sind nur die korrigierte Diagrammlage, die Pivot-Ausgabe ohne doppelte Spalte und der
Animationsfüllmodus. Keine Produktionsseite, keine Commits.


## Nachtrag Runde P2 (25.12.2026)

Fußnoten und Inhaltsverzeichnis im Writer, gemessen an der Vorschau nach Deploy P2 (`?v=p2…`, Playwright,
Fenster 1400 × 900); Werte in `docs/LEISTUNG.md`, Abschnitt 34. Die neuen Bilder liegen unter `shots/p2/`:

- `p2-writer-fussnoten-fenster.png` – Writer mit Register „Verweise“ (Knöpfe „Fußnote einfügen“ und „Fußnote löschen“,
  Gruppe „Fußnoten (2)“): am Seitenende steht die zweite Fußnote mit Trennlinie, kleinerer Schrift und Nummer 2;
  Hinweis „Fußnote 2 eingefügt – schreiben Sie den Text im Fußnotenbereich am Seitenende.“
- `p2-writer-fussnoten-seite1.png` – Seitenende von Seite 1 mit Trennlinie und „1 Erste Fußnote“.
- `p2-writer-fussnoten-seite2.png` – Seitenende von Seite 2 mit Trennlinie und „2 Zweite Fußnote“.
- `p2-writer-verzeichnis-fenster.png` – Seite 1 nach „Inhaltsverzeichnis einfügen“: Titel „Inhaltsverzeichnis“,
  darunter die Einträge „Kapitel Eins Neu“ (Seite 1) und „Kapitel Zwei“ (Seite 2), rechtsbündige Seitenzahlen mit
  Füllpunkten, darunter die Überschrift „Kapitel Eins Neu“ mit hochgestellter Fußnotenmarke 1; Hinweis
  „Inhaltsverzeichnis aktualisiert (2 Einträge).“
- `p2-writer-verzeichnis-sprung.png` – nach Klick auf den Verzeichnis-Eintrag „Kapitel Zwei“: Seite 2 mit
  Überschrift „Kapitel Zwei“, Absatz „Mehr Text.“ und Fußnotenmarke 2.
- `p2-writer-wieder-geoeffnet.png` – `.docx` im frischen Profil geöffnet: Überschrift „Kapitel Zwei“ mit
  Fußnotenmarke 2 und Hinweis „p2-writer.docx importiert. Übernommen: Überschriften, Absätze, …“.

Das Register „Verweise“ ist zweigeteilt in „Fußnoten“ und „Inhaltsverzeichnis“; der Hinweis rechts nennt die Zahl
der Überschriften und Fußnoten. Das Verzeichnis nutzt in der Seitenansicht eingerückte Einträge mit punktierter
Führung (`.w-toc-dots`) und Seitenzahl am rechten Rand (`.w-toc-page`); die Fußnotenbereiche (`.w-fn-area`) stehen
am unteren Seitenrand, abgesetzt durch eine kurze Trennlinie (`.w-fn-sep`) und kleinere Schrift. Keine
Produktionsseite, keine Commits.

## Nachtrag Runde P3 (25.12.2026)

Kommentare (Randnotizen) im Writer, gemessen an der Vorschau nach Deploy P3 (`?v=p3…`, Playwright,
Fenster 1280 × 900, für die Anzeige zusätzlich 800 × 900 und 480 × 900); Werte in `docs/LEISTUNG.md`,
Abschnitt 35. Die neuen Bilder liegen unter `shots/p3/`:

- `p3-writer-review-leer.png` – Register „Überprüfen“ mit den Knöpfen „Neuer Kommentar“, „Kommentar löschen“,
  „Kommentare anzeigen“ und „Markup anzeigen“ (Gruppe „Kommentare“), kleiner Einstellung „Autor“ und
  Rechtschreibprüfung; die Seite ist noch ohne Kommentare.
- `p3-writer-kommentare-1280.png` – zwei Kommentarkästchen am rechten Rand mit gelber Linie zur markierten
  Stelle; Kästchen 1 („Bitte prüfen.“, Autor „StrudelOffice“, erledigt/durchgestrichen) mit Antwort „Bert –
  Antwort eins.“ und den Knöpfen „Wieder öffnen“, „Antworten“, „Zur Stelle“; Kästchen 2 („Am Cursor.“, Autor
  „Anna Prüfer“) am Punkt-Anker. Der markierte Text ist gelb eingefärbt.
- `p3-writer-1280.png`, `p3-writer-800.png`, `p3-writer-480.png` – dieselben Kommentare bei 1280 px (rechte
  Randspalte mit Verbindungslinien), 800 px und 480 px (Liste unter der Seite, keine Überlappung).
- `p3-writer-druck.png` – Druckvorschau: nur der reine Text, keine Kommentarkästchen, Linien oder Markierungen.
- `p3-writer-import-fremd.png` – mit `python-docx` erzeugte Fremddatei importiert: zwei Kästchen („Erika Fremd“,
  „Max Mustermann“) mit Markierungen an den beiden Absätzen.
- `p3-writer-rundlauf.png` – `p3-writer.docx` im frischen Profil geöffnet: beide Kästchen mit Nummern, Autoren,
  Antwort und Erledigt-Zustand wieder da.

Das Register „Überprüfen“ behält Statistik und Rechtschreibprüfung und bekommt davor die Kommentar-Gruppe; die
Kästchen sind cremeweiß mit goldener linker Kante (erledigt grau, aktiv blau umrandet), die Verbindungslinien
laufen rechtwinklig in Gold (aktives Kästchen blau) von der Textmarke zum Kästchen. Die Kopfzeile der Seite
(Lineal, Seitenfläche) und die P2-Fußnoten/Verzeichnis-Elemente sind unverändert. Keine Produktionsseite,
keine Commits.

## Nachtrag Runde P4b (25.12.2026)

Änderungen verfolgen („Überprüfen“), gemessen an der Vorschau nach Deploy `so-deploy-20261226-p4b-r7`
(Playwright, 1280 × 900, für die Anzeige zusätzlich 800 × 900 und 480 × 900); Werte in `docs/LEISTUNG.md` §36,
Rohwerte in `docs/p-messung/p4-writer.json` und `p4-idle.json`. Die Bilder liegen unter `shots/p4/`:

- `p4-track-markierungen.png` – Register „Überprüfen“ mit aktivem Schalter „Änderungen verfolgen“ und Autor
  „Anna Prüfer“; eingefügter Text unterstrichen, gelöschter durchgestrichen.
- `p4-view-all.png`, `p4-view-final.png`, `p4-view-original.png` – die drei Anzeigearten für die Ersetzung
  „Zwei“ → „ZweiPlus“: alle Markierungen („Eins ZweiZweiPlus Drei“), ohne Markierungen („Eins ZweiPlus Drei“),
  Original („Eins Zwei Drei“).
- `p4-next-change.png` – nach „Nächste Änderung“ markierter Bereich an der Änderung.
- `p4-accept-all.png` – nach „Alle übernehmen“: Endtext ohne Markierungen, Schalter weiter sichtbar.
- `p4-druck.png` – Druckvorschau mit reinem Endtext ohne Markierungen.
- `p4-writer-480.png` – 480 px: Menüband und Seite ohne Überlappung, Seite passt in die Breite.
- `p4-import-fremd.png` – mit `python-docx` erzeugte Fremddatei mit `w:ins`/`w:del` importiert, Markierungen
  und Autor „Erika Fremd“ sichtbar.
- `p4-rundlauf.png` – `p4-writer.docx` im frischen Profil geöffnet: Markierungen „Zwei“/„ZweiPlus“ und Autor
  wieder da.

Einfügungen sind blau unterstrichen, Löschungen rot durchgestrichen; ausgeblendete Läufe der Gegenseite bleiben
im DOM (`w-rev-hidden`, `display:none`), damit die Bearbeitung in „Ohne Markierungen“ nichts verliert. Das übrige
Erscheinungsbild (Ribbon, Seite, Kommentarspalte, Fußnoten) ist unverändert. Keine Produktionsseite, keine
Commits.

## Nachtrag Runde P5 (25.12.2026)

Änderungen verfolgen mit Formaten und Absatzmarken, gemessen an der Vorschau nach Deploy
`so-deploy-20261226-p5-r5` (Playwright, 1280 × 900, für die Anzeige zusätzlich 800 × 900 und 480 × 900); Werte
in `docs/LEISTUNG.md` §37, Rohwerte in `docs/p-messung/p5-writer.json` und `p5-idle.json`. Die Bilder liegen
unter `shots/p5/`:

- `p5-track-markierungen.png` – zwei Absätze mit allen Formatarten: Fett, Kursiv, Unterstreichen, Schriftart,
  Größe und Farbe an einzelnen Wörtern, Überschrift „Titelzeile“ in der Vorlage Titel; die Randnotizen nennen die
  Änderungen („fett geändert · kursiv geändert · … · Ausrichtung zentriert“) als cremefarbene Kästchen mit
  goldener linker Kante und umbrechen innerhalb der Seite.
- `p5-view-all.png`, `p5-view-final.png`, `p5-view-original.png` – die drei Anzeigearten: alle Markierungen mit
  neuer Formatierung und Notizen, ohne Markierungen nur die neue Formatierung, Original die alte Formatierung
  ohne Notizen („Eins“ wieder normal, „Vier“ wieder Calibri, „Sechs“ wieder schwarz, Absatz links).
- `p5-next-change.png` – nach „Nächste Änderung“ markierter Text an der nächsten Änderung.
- `p5-accept-all.png` – nach „Alle übernehmen“: Endtext mit fetter Überschrift, Absatz zentriert, keine Notizen.
- `p5-druck.png` – Druckvorschau mit Endtext und Endformatierung („Hallo“ fett, Absatz zentriert), ohne Marken.
- `p5-writer-480.png` – 480 px: Menüband und Seite ohne Überlappung, Seite passt in die Breite.
- `p5-import-fremd.png` – mit `python-docx` erzeugte Fremddatei mit `w:rPrChange`, `w:pPrChange` und
  Absatzmarke `w:del` importiert: „Fremd **fett**“ mit rotem durchgestrichenem Absatzmarken-Hinweis
  „¶ Absatz gelöscht“, Notiz „fett geändert · Ausrichtung zentriert · ¶ Absatz gelöscht“.
- `p5-rundlauf.png` – `p5-writer.docx` im frischen Profil geöffnet: Text „Hallo schöne Welt“/„Neu“ mit
  Einfügungen, Fett, zentriertem Absatz und Notizen „fett geändert · Ausrichtung zentriert“ sowie
  „¶ Absatz eingefügt“.

Absatzmarken erscheinen als Randnotiz mit „¶“ („¶ Absatz eingefügt“ bzw. „¶ Absatz gelöscht“) neben dem Absatz; Zeichenformate
werden direkt im Text sichtbar, Absatzformate an Ausrichtung und Vorlage. Die Notizen sind nicht editierbar und
wandern beim Umbruch mit. Das übrige Erscheinungsbild (Ribbon, Seite, Kommentarspalte, Fußnoten) ist unverändert.
Keine Produktionsseite, keine Commits.

## Nachtrag P6: Datenüberprüfung (Calc)

- Der Dialog „Datenüberprüfung“ (Register „Daten“ → „Datenüberprüfung“) nutzt das bestehende Fensterlayout (`.cf-dialog`/`.dv-dialog`): Bereich, Regelart, Abschnitte für Auswahlliste, Zahl/Textlänge/Datum, Eigene Formel, Eingabemeldung und Fehlermeldung mit Stil-Auswahl und zwei Häkchen; darunter die Liste der Regeln mit „Bearbeiten“/„Löschen“ und die Aktionsleiste „Regeln prüfen“, „Regel hinzufügen“/„Änderung übernehmen“ und „Schließen“. Auf schmalen Anzeigen bleibt der Dialog in der Breite und scrollt senkrecht; die Aktionsknöpfe bleiben erreichbar.
- Die Eingabemeldung erscheint als schmale gelbliche Leiste mit goldener linker Kante über dem Blatt (Titel fett, Text daneben) und verschwindet bei Zellen ohne Meldung.
- Der Pfeil der Auswahlliste sitzt klein rechts in der aktiven Zelle (`.calc-dv-btn`), die aufgeklappte Liste (`.calc-dv-panel`) erscheint direkt unter der Zelle mit weißen Einträgen und blauem Hover.
- Verletzte Zellen werden dezent mit einer roten Innenumrandung markiert (`box-shadow`, kein Layoutversatz); die Markierung bleibt nur an der gewählten verletzten Zelle bzw. an den Treffern von „Regeln prüfen“ und erscheint nicht im Druck.
- Die übrigen Calc-Bereiche (Menüband, Blatt, Statusleiste) sind unverändert; der Füllgriff ist jetzt mit der Maus greifbar.

## Nachtrag P7 (26.12.2026): Zeilen & Spalten in Calc

- Register „Start“ hat zwischen „Zellen“ und „Sortieren und Filtern“ die Gruppe **„Zeilen & Spalten“** mit vier kleinen Knöpfen in zwei Reihen: „Zeilen einfügen“, „Zeilen löschen“, „Spalten einfügen“, „Spalten löschen“ (Symbole Plus/Papierkorb, Beschriftung sichtbar).
- Rechtsklick auf eine Spalten- oder Zeilen-Kopfzelle zeigt ein eigenes Kontextmenü: „Spalten einfügen“, „Spalten löschen“, „Spaltenbreite …“ bzw. „Zeilen einfügen“, „Zeilen löschen“, „Zeilenhöhe …“; die Kopfzelle wird dabei aktiv.
- Anzeige 480/800/1280 px: kein horizontaler Überlauf, keine überlappenden Bedienelemente, Blatt passt in die Breite. Bei 800/1280 px stehen die vier Knöpfe direkt im Ribbon, bei 480 px klappt das Ribbon wie bisher Gruppen in „Mehr“ ein; die vier Knöpfe sind dort vollständig sichtbar und erreichbar. Screenshot `shots/p7/p7-start-480.png`.
- Neue Screenshots in `shots/p7/`: `p7-kontextmenue.png`, `p7-zeile-eingefuegt.png` (Formelleiste `=B3*2`), `p7-spalte-geloescht-bezug.png` (`#BEZUG!`), `p7-undo.png`, `p7-pruefen.png`, `p7-pruefen-dialog.png`, `p7-rundlauf.png`.

## Nachtrag P8 (26.12.2026): Gesamtprobe, Pivot-Hinweis

- Pivot-Leiste (`#calc-pivot-bar`): unverändert blau/weiß, aber jetzt mit Umbruch statt abgeschnittenem Inhalt auf schmalen Anzeigen. Bei veralteter Auswertung erscheint zwischen Info und Knöpfen ein eigener oranger Hinweis `Pivot veraltet, bitte aktualisieren` (`.pv-stale`, `#pv-stale`, kräftig, Rand `#e0b36a`, Fläche `#fff4e5`); er bleibt bei 480/800/1280 px vollständig sichtbar, die Knöpfe „Aktualisieren“/„Zurück zur Quelle“ werden nicht weggeschoben.
- Formen und Diagramme behalten ihr Aussehen; sie wandern beim Einfügen/Löschen von Zeilen/Spalten mit ihrer Ankerzelle, Diagramme passen ihren Datenbereich an. Gelöschte Ankerzeilen entfernen das Objekt ohne Rest.
- Neue Bilder in `shots/p8/`: `p8-diagramm-nach-zeile-eingefuegt.png`, `p8-form-mitverschoben.png`, `p8-pivot-nach-quellaenderung.png`, `p8-pivot-veraltet.png`, `p8-gesamt-writer.png`, `p8-gesamt-calc.png`, `p8-gesamt-slides.png`, `p8-gesamt-slides-present.png`.
- Übrige Oberfläche unverändert.

## Nachtrag P9 (26.12.2026): Rechtschreibung in Writer

- Falsche Wörter tragen eine rote Wellenlinie direkt unter dem Wort (CSS Custom Highlight `wspell`, `::highlight(wspell)`; `text-decoration-style: wavy` in Rot). Kein DOM-Umbau, kein Layoutsprung; die Linie erscheint auch beim Öffnen einer Datei und nach kurzer Tipppause. In Druckvorschau, PDF und DOCX erscheint sie nicht.
- Rechtsklick auf ein markiertes Wort öffnet ein schmales Menü mit Titel „Rechtschreibung“, bis zu drei Vorschlägen (`.ctx-sug`, mit Häkchen-Symbol) und den Punkten „Alle ersetzen“, „Zum Wörterbuch hinzufügen“, „Ignorieren“; Trennlinien wie bei den übrigen Writer-Kontextmenüs.
- Das Rechtschreibfenster (`#w-spell-dialog`) ist ein heller Dialog mit Zähler „Fehler x von y“, großem Eingabefeld für das aktuelle Wort bzw. die Korrektur, Vorschlagsliste und den Knöpfen „Ändern“, „Ändern alle“, „Ignorieren“, „Ignorieren alle“, „Hinzufügen“, „Zurück“, „Weiter“, „Schließen“. Darunter stehen Sprachauswahl und das eigene Wörterbuch als Chips (`.w-sp-chip` mit × zum Löschen). Bei 480/800/1280 px kein Überlauf, Dialog scrollt senkrecht.
- Das Register „Überprüfen“ zeigt im Abschnitt Rechtschreibung die Knöpfe „Rechtschreibfenster“ und „Wellenlinien“ (Schalter); der frühere Browser-Prüfhinweis ist ersetzt. Statusleiste und übrige Register unverändert.
- Screenshots `shots/p9/`: `p9-wellenlinie.png`, `p9-rechtsklick-vorschlaege.png`, `p9-rechtschreibfenster.png`, `p9-woerterbuch.png`, `p9-druck-ohne-wellenlinien.png`, `p9-480.png`.

## Nachtrag P10 (26.12.2026): Tempo- und Speicherrunde

- Keine sichtbare Oberflächenänderung. Die Marken-Farben, Menübänder, Dialoge und die roten Wellenlinien bleiben wie in P9.
- Große Writer-Dokumente bauen Seiten außerhalb des Sichtbereichs nur in den ersten 500 ms nach dem Öffnen verzögert auf (`#w-page.w-many > .w-sheet { content-visibility:auto; contain-intrinsic-size:auto 1123px; }`); danach ist die Seite vollständig normal aufgebaut. In Druckvorschau und Druck bleibt `content-visibility:visible`.
- Das Menüband erscheint beim Öffnen großer Dokumente zuerst mit der Breiten-Näherung und wird nach 500 ms exakt ausgerichtet; sichtbar ist kein Sprung im Inhalt.
- Neue Screenshots in `shots/p10/`: `p10-writer-gross.png` (20k-Dokument mit Wellenlinien), `p10-calc-200k.png` (Calc mit 200.000 Formeln in Formelanzeige), `p10-speicher.png` (Speichertafel).
- Übrige Oberfläche unverändert.

## Nachtrag P11 (27.12.2026): Sprachrunde DE/EN/RU

- Der Globus-Knopf oben rechts in der Titelleiste zeigt das Kürzel **DE**, **EN** oder **RU**; ein Klick öffnet ein kleines Menü mit den drei Sprachen inkl. Häkchen und Muttersprachnamen. Die Einstellungen haben den Abschnitt „SPRACHE“ mit drei großen Zeilenknöpfen (Deutsch / English / Русский) und „Fertig“. Beim ersten Start erscheint die Sprachwahl als heller Dialog mit Marke StrudelOffice, gold-blauem Rahmen wie die übrigen Dialoge, Badge „Vom Browser erkannt“ an der erkannten Sprache und Knopf „Weiter“.
- Übersetzte Menübänder, Dialoge und Statusleisten behalten Aussehen, Farben, Symbole und Anordnung; nur Texte, Tooltips, ARIA-Beschriftungen und Platzhalter wechseln. Fehler behoben: Statusleisten-Spans in Writer/Calc/Slides verlieren ihre Kennung nicht mehr beim Übersetzen (Überschriften-Zähler und Zoom bleiben an ihrem Platz).
- Rechtschreibung: In EN/RU erscheint im Register „Überprüfen“ statt der roten Linien der Hinweis „Eigene Prüfung nur für Deutsch …“; das Rechtschreibfenster zeigt einen hellgrünen Kasten mit dem Aus-Hinweis, die Statusleiste die Sprache (z. B. English (United States), Русский (Россия)). In DE bleibt alles wie P9.
- Serienbrief-Platzhalter zeigen in EN/RU lokalisierte Namen (z. B. «Street», «Улица»), im Dokument selbst bleibt der Feldcode «Straße». Das Rechtschreibfenster nennt die Wörterbuchsprachen weiter auf Deutsch (Deutsch (Österreich), Deutsch (Schweiz)).
- Screenshots `shots/p11/`: `p11-writer-de/en/ru.png`, `p11-calc-de/en/ru.png`, `p11-slides-de/en/ru.png`, `p11-settings-de/en/ru.png`, `p11-dialog-spell-de/en/ru.png`, `p11-home-de/en/ru.png`.
- Übrige Oberfläche unverändert.

## Nachtrag P12 (27.12.2026): Zusammenarbeit, erster Teil

- Im Register „Überprüfen“ steht bei Writer, Calc und Slides rechts die neue Gruppe **Zusammenarbeiten** mit dem Befehl „Zusammenarbeiten“ (Dialog) und dem Schalter **Sitzung teilen** (aktiver Zustand grün hinterlegt, Symbol `◉`). Das Menüband bleibt in allen drei Programmen in seiner gewohnten Reihenfolge; der neue Befehl sitzt am rechten Rand der Gruppe „Überprüfen“.
- In der Titelleiste erscheint bei aktiver Sitzung direkt neben dem Dateinamen ein grüner Badge **„Sitzung K7QF“** mit kleinem Live-Punkt; nach dem Ende wird daraus ein roter Badge **„Sitzung beendet“**. Rechts daneben zeigen farbige Punkte mit zweistelligem Kürzel und Cursorposition (z. B. `9W` · `Absatz 2 · Zeichen 2`) die anderen Fenster; in Calc heißt die Position `Zelle A1`, in Slides `Folie 1`.
- Das Dialogfenster „Zusammenarbeiten“ nutzt denselben hellen Kartenstil wie die übrigen Dialoge: Statuszeile (grün bei aktiver Sitzung, rot bei beendet, grau bei keiner Sitzung), Schalter, großes Kennungsfeld in Monospace, Mitgliederliste mit farbigen Punkten, Beitrittszeile mit Code-Eingabefeld und blauem „Beitreten“ sowie „Schließen“. Angebotene Sitzungen erscheinen als fertige Knöpfe „Sitzung K7QF beitreten“.
- Im Dokument zeigt eine dünne farbige Cursor-Markierung (2 px Strich im Writer mit kleinem Kürzelanhänger, Rahmen um Calc-Zelle oder Slides-Objekt) die Stelle des anderen Fensters; sie liegt über dem Inhalt, fängt keine Klicks ab und verschwindet mit dem Fenster.
- Alle neuen Texte sind in DE/EN/RU übersetzt (einschließlich Tooltips und Positionsbeschriftungen). Screenshots `shots/p12/`: `01_sitzung_geteilt.png`, `02_zweites_fenster_fremder_cursor.png`, `03_gleichzeitige_aenderungen.png`, `04_sitzung_beendet.png`, `05_calc_geteilt.png`, `06_slides_geteilt.png`.
- Übrige Oberfläche, Einzelfenster-Betrieb und Datei-Dialoge unverändert.



## Nachtrag P13 (27.12.2026): Zusammenarbeit, zweiter Teil

- Ladehinweis: Der Dialogstatus zeigt bei Beitritt/Wiederverbindung „Stand wird geladen …“ als gelbliche Zeile (`.collab-status.loading`, `#collab-status`), die Titelleiste während des Wiederverbindens einen kleinen gelben Badge „Stand wird geladen …“ (`.tb-collab-loading`, `#tb-collab-loading`) direkt neben dem Sitzungs-Badge. Nach dem Laden verschwinden beide.
- Gerätehinweis: Im Dialog „Zusammenarbeiten“ steht unter dem Inhalt ein grauer Info-Kasten (`.collab-device-hint`, `#collab-device-hint`) mit „Eine Sitzung gilt nur im selben Browser auf demselben Gerät.“, in DE/EN/RU übersetzt. Der bestehende Hinweis im Kennungsfeld („Mit anderen Fenstern im selben Browser teilen. Kein Server, kein Netzwerk.“) bleibt.
- Sitzung beendet nach F5: gleicher roter Badge „Sitzung beendet“ in der Titelleiste, Schalter „Sitzung teilen“ aus; nach dem Wiederverbinden steht der Schalter wieder grün auf „geteilt“.
- Keine weiteren Oberflächenänderungen; Menübänder, Dialoge, Statusleisten und Einzelfenster-Betrieb bleiben wie in P12. Screenshots in `shots/p13/`: `01_dialog_hinweis.png`, `02_rueckgaengig_empfaenger.png`, `03_nach_neuladen.png`, `04_sitzung_weg_nach_neuladen.png`, `05_grosse_mappe_geladen.png`.



## Nachtrag P14 (27.12.2026): Lebenszeichen und Fortschritt

- Der Ladehinweis im Dialog und der gelbe Badge in der Titelleiste zeigen jetzt echte Prozentwerte: „Stand wird geladen … 17 %“, „… 52 %“, „… 95 %“, „… 96 %“ (DE/EN/RU, Vorlage `Stand wird geladen … {} %`). Die Prozentwerte laufen während der stückweisen Übertragung sichtbar durch; danach verschwindet der Dialog wie bisher.
- Die Anwesenheitsanzeige bleibt optisch unverändert (grüner Sitzungs-Badge, farbige Punkte mit Kürzel und Position, dünne Cursor-Markierung im Dokument, Mitgliederliste im Dialog). Neu ist das Verhalten: Verschwindet das Lebenszeichen eines Fensters länger als 6 s, verschwinden Punkt, Cursor-Markierung und Dialogeintrag; der Dialog zeigt dann „Noch kein anderes Fenster beigetreten.“ (bzw. die verbleibenden Mitglieder). Kommt das Fenster zurück, erscheinen Punkt, Cursor und Eintrag wieder.
- Rückgängig über F5 bleibt bewusst ohne Persistenz (Verlauf beginnt nach dem Neuladen leer); die Sitzung selbst verbindet sich weiter automatisch wieder.
- Keine weiteren Oberflächenänderungen; Screenshots in `shots/p14/`: `01_fortschritt.png`, `02_peer_verschwunden.png`, `03_peer_wieder_da.png`.


## Nachtrag P15 (27.12.2026): Englische Rechtschreibung

- Keine sichtbare Umgestaltung: Die roten Wellenlinien, das Rechtschreibfenster, das Kontextmenü und der Wörterbuchbereich sehen in Englisch genauso aus wie in Deutsch. Neu ist nur, dass sie in englischer Oberfläche jetzt gefüllt und aktiv sind.
- Hinweise: Im Menüband „Überprüfen“ steht jetzt „Eigene Prüfung für Deutsch und Englisch … In Russisch ist die Prüfung aus“ (DE/EN/RU übersetzt). Das Rechtschreibfenster zeigt den grauen Aus-Hinweis `#w-sp-off` nur noch in Russisch; in Englisch erscheinen Fehlerzähler, Vorschläge und Wörterbuch. Die Statusleiste zeigt in Englisch „English (United States)“ ohne Zusatz, in Russisch „Русский (Россия) · без проверки“ mit sichtbarem Aus-Hinweis.
- Das Sprachfeld im Rechtschreibfenster bietet zusätzlich `English (United States)`, `English (United Kingdom)` und `Русский (Россия)`; die Oberflächensprache bestimmt die Prüfung. Fehlende Dialogtexte (Vorschläge:, Ändern, Ändern alle, Ignorieren alle, ‹ Zurück, Weiter ›) sind in EN/RU übersetzt.
- Screenshots in `shots/p15/`: `p15-en-wellen.png`, `p15-en-vorschlaege.png`, `p15-en-fenster.png`, `p15-en-woerterbuch.png`, `p15-de-unveraendert.png`, `p15-ru-hinweis.png`, `p15-ru-fenster.png`, `p15-idle-de.png`, `p15-idle-en.png`.
