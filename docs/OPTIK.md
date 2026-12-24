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
  Unterschied. Abweichungen, die mit wenig Aufwand zu beheben waren, sind in Runde K („in K behoben“), Runde L
  („in L behoben“), Runde M („in M behoben“) oder Runde N („in N behoben“) behoben worden.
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
| Sprache | Deutsch | Deutsch | passt |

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
  graue Randbänder, zwei Textbereich-Marken); weiße Seite mit Schatten auf grauem Grund; A4.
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
| Register „Sendungen“ fehlt | groß | offen (kein Serienbrief, keine Etiketten) |
| Kein echtes Satzspiegel-Layout: Seitenumbrüche werden aus Absatzhöhen geschätzt, kein Umbruch mitten in Tabellen, keine Fußnoten | groß | offen |
| Keine Schnellzugriffleiste in der Titelleiste | klein | **in N behoben** (Speichern, Rückgängig, Wiederholen, Drucken mit Symbol und Tooltip in allen drei Programmen) |
| Keine Kontextregister beim Anklicken von Tabellen/Bildern | mittel | **teilweise in N behoben**: Register „Bild“ mit Zuschnitt, Größe, Position, Umbruch erscheint beim Anklicken eines Bildes; Kontextregister „Tabellenwerkzeuge“ fehlt weiterhin |
| Bilder nicht zuschneidbar, kein Textumfluss | mittel | **in N behoben** (Zuschneiden an acht Griffen und über Prozentfelder, Größe, Position, Umbruch Im Text/Quadrat links/rechts/Hinter/Vor dem Text; Export und Reimport in .docx). Einschränkung: Der Textfluss um ein verankertes Bild wird in der Seitenansicht nur angenähert (die Seite bricht weiterhin nach Absatzhöhen um), und bei „Quadrat rechts“ wird der X-Versatz beim Reimport auf 0 gesetzt |
| Keine Änderungen verfolgen, keine Kommentare, keine Felder/Querverweise | groß | offen |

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
| Datenbalken nur als einfarbiger Balken (kein Farbverlauf, kein Mindest-/Höchstwert-Regler) | klein | **teilweise in N behoben**: Farbverlauf ist da; Mindest-/Höchstwert-Regler fehlen weiterhin |
| Symbolsatz nur die drei Zeichen ▲ ● ▼ (keine Ampel-/Pfeil-Varianten, keine 4-/5-stufigen Sätze) | klein | offen |
| Kein „Daten → Text in Spalten / Duplikate entfernen“ (Suchen/Ersetzen ist in N behoben) | mittel | offen |
| Diagramme nur als Säulendiagramm, nicht im Blatt bearbeitbar; keine Pivot-Tabellen, keine Bilder im Blatt | groß | offen |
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
| Kein Handzettel-/Notizseiten-Druck (nur eine Folie pro Querformat-Seite) | mittel | offen |
| Kein Folienmaster: Designs und Layouts nicht bearbeitbar, keine Platzhalter-Verknüpfung | mittel | offen |
| Animationen ohne Bewegungspfade/Hervorhebungen, Übergänge ohne Zoom/Morphen/Splittern | mittel | offen |
| Keine Tabellen, Diagramme oder SmartArt-Objekte auf Folien | groß | offen |
| Keine Referentenansicht mit Notizen und Zeit (Notizen nur mit N im Präsentationsmodus) | mittel | offen |

## Was noch fehlt, um wirksam wie das Original zu wirken (Runde N)

Kurz und ehrlich: Der **erste Eindruck** (Titelleiste, Register, Gruppen, Farben, Lineal/Formelleiste,
Galerie, Dialoge, Statuszeile) passt in allen drei Programmen. Was den Unterschied im Alltag noch ausmacht,
sortiert nach Aufwand:

**Klein (wenige Stunden je Punkt)**
- Writer: Kontextregister „Tabellenwerkzeuge“ (Zeile/Spalte einfügen/löschen, verbinden, Rahmen, Schattierung);
  Bildgröße auch durch Ziehen an der Bildecke; Textfluss-Umbruch im Satzspiegel (siehe groß).
- Calc: „Alle abwählen“ in der Häkchen-Liste; AutoFit per Doppelklick auf die Spalten-/Zeilengrenze;
  Mindest-/Höchstwert-Regler für Datenbalken; weitere Symbol-Varianten; Knopf „Weitere Blätter“ für sehr viele
  Register (die Leiste scrollt bereits).
- Slides: Knopf „Ans Fenster anpassen“ (100 %) und Layout-Vorschau im Menü; Foliennummern ein-/ausblenden;
  Suche mit „Nur aktuelle Folie“-Schalter.
- Gemeinsam: Zoomstufe und Ansicht je Programm merken; seitengenaue Lineal-Marken für Einzüge (Dreiecke am
  Lineal ziehen); Schnellzugriff anpassbar (eigene Knöpfe).

**Mittel (Tage bis wenige Wochen)**
- Writer: Kontextregister „Tabellenwerkzeuge“ (Zeile/Spalte einfügen/löschen, verbinden, Rahmen, Schattierung);
  Kopf-/Fußzeile und Seitenränder je Abschnitt; Fußnoten; Register „Überprüfen“ mit Wortzahl und
  Silbentrennungs-Hinweis; Suchen mit Platzhaltern.
- Calc: „Daten“-Befehle (Text in Spalten, Duplikate entfernen, Gültigkeit); Zellkommentare;
  Namen für Bereiche („Namen definieren“); Blattschutz; eigene Zahlenformat-Codes.
- Slides: Handzettel- und Notizseiten-Druck; Folienmaster bearbeiten; Übergänge mit Dauer und Ton; Linien- und
  Kreisdiagramme auf Folien; Objekt-Formatierung mit Schatten und Transparenz.
- Gemeinsam: vollständige Kontextmenüs je Objektart; Rückgängig mit Verlauf (Liste der Schritte); Tastaturbedienung
  der Menübänder (Alt-Zugriffstasten).

**Groß (Wochen bis Monate, in dieser Runde bewusst weggelassen)**
- Writer: echtes Satzspiegel-Layout mit Umbruch mitten in Absätzen/Tabellen, Silbentrennung, Tabellen über
  Seiten; Änderungen verfolgen und Kommentare; Register „Sendungen“ (Serienbrief mit Datenquelle); Felder und
  Querverweise; Inhaltsverzeichnis aktualisierbar.
- Calc: Diagramme im Blatt bearbeiten (alle Arten, Achsen, Datenbeschriftung); Pivot-Tabellen; inkrementelle
  Neuberechnung sehr großer Blätter; Bilder und Formen mit Text; Blattschutz und bedingte Formatierung mit
  übergreifenden Bezügen.
- Slides: echte Animations-Engine (Bewegungspfade, Hervorheben, Reihenfolge mit Zeitachse); weitere Übergänge
  (Morphen, Zoom, Splittern); Tabellen, Diagramme und SmartArt auf Folien; Referentenansicht.
- Gemeinsam: Zusammenarbeit mehrerer Personen, Kommentare, Cloud-Ablage, Makros.

**Offen gesagt:** Die großen Punkte (echter Seitenumbruch in Writer, Diagramm-Bearbeitung und Pivot in Calc,
Animations-Zeitachse und Master in Slides) sind mit dieser Runde nicht angefasst worden; sie sind der Grund,
warum ein geübter Nutzer den Unterschied bei anspruchsvollen Dokumenten weiterhin merkt. Für gewöhnliche
Dokumente, Tabellen und Präsentationen wirkt StrudelOffice durch die Runden K–N jetzt wie das Original mit
eigenem Namen und Logo.

## Fazit

In Runde N sind die mittleren und kleinen Lücken aus der M-Liste geschlossen worden: Alle drei Programme haben
eine Schnellzugriffleiste in der Titelleiste (Speichern, Rückgängig, Wiederholen, Drucken); Calc hat Suchen und
Ersetzen über alle Blätter, Blatt-Navigation mit Kontextmenü (Umbenennen, Duplizieren, Löschen, Ausblenden),
Datenbalken mit Farbverlauf und ein bis Esc dauerhaft aktives „Format übertragen“ (Doppelklick); Writer hat das
Kontextregister „Bild“ mit Zuschneiden (auch direkt an acht Griffen), Größe, Position und Umbruch sowie Export
und Reimport in die .docx. Offen bleiben die großen Punkte (echtes Satzspiegel-Layout, Diagramm-/Master-
Bearbeitung, Zusammenarbeit) und einige kleine/mittlere Komfortfunktionen (z. B. Kontextregister für Tabellen,
Datenbalken-Regler, „Alle abwählen“). Diese Punkte stehen auch in der README unter „Grenzen“.
