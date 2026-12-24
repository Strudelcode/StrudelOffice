# Leistungsmessung StrudelOffice

Alle Werte wurden am 23./24.12.2026 an der veröffentlichten Vorschau
https://strudeloffice-2lqdr6-preview.freebuff.site gemessen. Runde J (Diagramme, bedingte Formatierungen, Formen, Übergänge, Textfelder/Spalten, unbekannte Funktionen) hat die
Abschnitte 1, 11 und 13 aktualisiert; Runde K (§14), Runde L (§15), Runde M (§16) und Runde N (§17) bringen je einen eigenen
Abschnitt mit Paketgrößen, Leerlauf, Proben, Tastatur und Screenshots; Abschnitt 1 nennt die Paketgrößen der aktuellen Runde N.
Abschnitt 2 stammt aus Runde H, die Abschnitte 3–9 aus den Runden F2 und G und wurden seither nicht neu gemessen
(an Raster, Menüband, Druck und Import hat sich nichts Wesentliches geändert).
Browser: Chromium über Playwright, Fenster 1024 × 720 (Ladezeit) bzw. 1280 × 800 (Import, Export). Die Zahlen schwanken je
nach Netz und Gerät um einige Prozent.

## 1. Paketgrößen

| Teil | Größe |
|---|---|
| `pkg/strudel_web_bg.wasm` (Rust, Release, LTO, `opt-level = "s"`, danach `wasm-opt -Os`) | 1.351.253 B = **1.320 KB** (komprimiert übertragen 525.522 B = 513 KB) |
| `pkg/strudel_web.js` (wasm-bindgen-Brücke) | 50.436 B = **49 KB** (komprimiert 8.793 B) |
| `web/styles.css` | 72.429 B = **71 KB** (komprimiert 14.609 B) |
| `web/index.html` | 1.789 B (komprimiert 828 B) |
| `web/assets/logo.svg` | 2.414 B (komprimiert 1.084 B) |
| `pkg/build-info.js` | 84 B (komprimiert 102 B) |
| **Summe erster Aufruf (ohne Kompression)** | **ca. 1,41 MB** |
| **Summe erster Aufruf (komprimiert übertragen)** | **ca. 538 KB** |

Runde G: wasm 942.887 B (gzip 376.243 B), js 48.458 B, css 52.847 B. Runde H bringt +91.449 B roh (+9,7 %) bzw.
+30.885 B gzip (+8,2 %) im wasm und +529 B js, +246 B css (Formatwahl in den Dialogen). Der Zuwachs kommt von den
drei Exportern (ZIP-Schreiber, XML-Schreiber, .docx/.xlsx/.pptx-Ausgabe, Rundlauf-Vergleich), ohne neue
Abhängigkeiten. Um das Paket klein zu halten, werden die ZIP-Einträge der Exporte **unkomprimiert** gespeichert
(Methode 0): Das spart den Kompressor und damit 19 KB wasm (mit Deflate: 1.053.789 B). Die Exportdateien sind
dadurch größer als mit Kompression (siehe Abschnitt 10), aber weiter klein (7–208 KB). Die Dateien stehen in
`web/pkg/build-info.js` (vom Build-Skript erzeugt) und werden auf der Startseite in der Karte „Leistung dieser
Sitzung“ angezeigt.

Runde I: wasm 1.099.722 B (gzip 428.649 B), js 49.107 B, css 53.093 B. Gegenüber H sind das +65.386 B roh (+6,3 %)
bzw. +21.521 B gzip (+5,3 %) im wasm und +120 B js, 0 B css. Der Zuwachs kommt aus Blattbezügen und neuen Funktionen
inkl. Datum/Uhrzeit im Rechenkern, Designfarben-Auflösung (`Theme` in `ooxml.rs`), Zeilenhöhen und Hinweisen in
`xlsx.rs`, Animationen mit Auslösern und Übergangs-Hinweisen in `pptx.rs`, Textfeldern/Spalten in `docx.rs` sowie
Formen-Rückgängig, Druckseiten-Formen, Datum/Uhrzeit-Erkennung und Klick-Schutz in der Oberfläche; ohne neue
Abhängigkeiten.

Runde J: wasm 1.170.793 B (gzip 454.913 B), js 49.107 B, css 54.605 B. Gegenüber I sind das +71.071 B roh (+6,5 %)
bzw. +26.264 B gzip (+6,1 %) im wasm und 0 B js, +1.512 B css (+308 B gzip). Der Zuwachs kommt aus dem Export und
Import von Diagrammen (`xl/charts/chartN.xml`), bedingten Formatierungen (`dxfs`, `conditionalFormatting`),
Zeichnungsobjekten (`oneCellAnchor`) und Hinweisen in `xlsx.rs`, Übergängen in `pptx.rs`, Textfeldern/Formen/Spalten
in `docx.rs`, `#NAME?(NAME)`/`unknown_functions` in `calc.rs` und der Oberfläche (Übergangsleiste, gespeicherte
Diagramm-Vorschau, Formen auf Druckseiten, Seitenumbruch-Formen, Statuszeilen-Hinweis, Export-Hinweise); ohne neue
Abhängigkeiten.

Runde K: wasm 1.179.269 B, js 49.373 B, css 55.317 B (Werte in §14). Runde L: wasm 1.229.079 B
(gzip 478.345 B), js 49.818 B, css 62.948 B. Gegenüber J sind das +58.286 B roh (+5,0 %) bzw. +23.432 B gzip (+5,2 %) im
wasm, +711 B js und +8.343 B css (+1.682 B gzip). Der Zuwachs kommt aus Text-Regeln und Farbskalen bei bedingten
Formatierungen (Import, Export, Anzeige), `Document::replace_range` für Suchen und Ersetzen, dem Dialog „Bedingte
Formatierung“, der Formatvorlagen-Galerie, dem senkrechten Lineal, der schmalen Titelleiste, der Slides-Zwischenablage,
dem Zoomregler, der einklappbaren Seitenleiste und den Umbruchregeln für schmale Fenster; ohne neue Abhängigkeiten.

Runde M: wasm 1.293.208 B (gzip 502.267 B), js 50.058 B, css 67.998 B. Gegenüber L sind das +64.129 B roh (+5,2 %)
bzw. +23.922 B gzip (+5,0 %) im wasm, +240 B js und +5.050 B css (+1.003 B gzip). Der Zuwachs kommt aus den
Regelarten Formel, Datenbalken und Symbolsatz bei bedingten Formatierungen (Anzeige, Import, Export,
Bezugsverschiebung), dem Autofilter mit ausgeblendeten Zeilen und Häkchen-Liste, „Format übertragen“ in Writer und
Calc, dem Writer-Register „Zeichnen“ mit Formen, der Kürzelübersicht unter „Hilfe“, der verkleinerten
Seitendarstellung, Suchen und Ersetzen in Slides und der Seitenleiste als Überlagerung; ohne neue Abhängigkeiten.

Runde N: wasm 1.351.253 B (gzip 525.522 B), js 50.436 B, css 72.429 B. Gegenüber M sind das +58.045 B roh (+4,5 %)
bzw. +23.255 B gzip (+4,6 %) im wasm, +378 B js und +4.431 B css (+959 B gzip). Der Zuwachs kommt aus dem
Bild-Kontextregister in Writer (Zuschnitt, Größe, Position, Umbruch, Export/Import in `docx.rs`), der Suche und dem
Ersetzen über alle Blätter, der Blatt-Navigation mit Kontextmenü und Ausblenden (`Sheet.hidden` in `calc.rs` und
`xlsx.rs`), dem Datenbalken-Verlauf, dem dauerhaft aktiven „Format übertragen“ per Doppelklick und der
Schnellzugriffleiste in der Titelleiste; ohne neue Abhängigkeiten.



Quelltext: 26.232 Zeilen Rust (`strudel-core` 13.629, `strudel-web` 12.603; Runde L: 24.779), kein JavaScript-Framework.

## 2. Ladezeit (Vorschau)

Gemessen mit der Navigation-Timing-API und der Anzeige „Startbereit nach“ (Rust misst vom Seitenaufruf bis zum ersten
gezeichneten Bildschirm, einschließlich Download, Kompilieren des WebAssembly-Moduls und erstem Aufbau der Startseite).
Drei warme Aufrufe (Cache), ein kalter (neuer Browser-Kontext, Cache abgeschaltet):

| Messgröße | Warm (Dateien im Cache) | Kalt (alle Dateien neu geladen) |
|---|---|---|
| Erste Antwort (TTFB) | 15–37 ms | 35–47 ms |
| DOMContentLoaded / Load | 71–237 ms (meist 71–124 ms) | 182–236 ms |
| Startbereit (Startseite sichtbar) | **172–258 ms** | **261 ms** |

Runde H, gemessen in zwei Läufen (1280 × 800 und 1024 × 720) auf der Vorschau; das wasm wird warm in 20–29 ms
geladen/ausgeführt, kalt in 75 ms (395 KB gzip). Gegenüber Runde G (warm 134–135 ms, kalt 477 ms) ist der kalte
Aufruf schneller, der warme liegt mit 172–258 ms etwas höher – das größere Modul (+8 % gzip) kostet beim
Kompilieren/Instanziieren einige Millisekunden, die Streuung der gemeinsamen Testmaschine ist aber mindestens so
groß (DCL warm 71–237 ms bei gleichem Build). Die Rechenzeit in Rust liegt weiter unter 5 ms. Der erste Aufruf in
einem frischen Browser-Kontext lag in G bei 1.108 ms (Kompilieren ohne Cache).
Vorher (Runde F2): warm 0,18–0,30 s, kalt 0,46–0,97 s; Runde G: warm 134–135 ms, kalt 477 ms.

## 3. DOM-Knoten

Gezählt mit `document.getElementsByTagName('*').length` auf der Vorschau (ganze Seite inklusive Dialog-, Druck-
und Präsentationsbereich):

| Ansicht | Runde F | F2 | G |
|---|---|---|---|
| Startseite | 214 | 207 | 207 |
| Writer (Willkommensdokument) | 233 | 235 | 235 |
| Calc (Beispiel-Arbeitsmappe, 1024 × 720) | 452 | 479 | 479 |
| Slides (Titelfolie) | 246 | 251 | 251 |

Das Raster selbst ist unverändert virtuell: 162 Zellen im DOM bei 2,6 Mio. Zellen im Blatt. Mit importierten
Dateien: Writer 282 Knoten (Basisdatei) bzw. 792 (20 Seiten), Calc 610 bzw. 607 (5.000 Zellen), Slides 276 bzw. 447
(20 Folien). Bei Calc und Slides bleibt die Knotenzahl gleich, weil nur die sichtbare Folie bzw. der sichtbare
Rasterausschnitt im DOM steht; die 20 Folien liegen als 20 Miniaturansichten und Daten im Speicher.

## 4. Speicher: Klärung der Abweichung 1,5–2,0 MB → 3,8–4,2 MB

**Ergebnis: Es war der Messzeitpunkt.** Der echte JS-Heap liegt nach einer erzwungenen Bereinigung bei 2,1–2,2 MB,
also praktisch auf dem Niveau der früheren 1,5–2,0 MB. Die 3,8–4,2 MB waren noch nicht eingesammelter Müll
(abgelöste DOM-Strings und Objekte der letzten Zeichnung), den der Browser erst bei Gelegenheit bereinigt.

Warum `performance.memory` das nicht zeigt: Die API liefert nur grob gerundete Werte und wird erst nach einer
automatischen Bereinigung aktualisiert. Im Cloud-Browser (1024 × 720) ergab dieselbe Seite direkt nach dem Laden
3,8–4,2 MB, ein paar Minuten später im ruhenden Tab 1,39 MB. Im Playwright-Chromium war `performance.memory` sogar
über alle Zustände konstant 9,54 MB – als Messgröße unbrauchbar.

Deshalb wurde mit dem Chrome-DevTools-Protokoll gemessen (`Runtime.getHeapUsage`, exakte Bytes), und die Bereinigung
wurde mit `HeapProfiler.collectGarbage` (vollständige GC) und zusätzlich `window.gc()` (Start mit
`--js-flags=--expose-gc`) erzwungen.

Ablauf: Vorschau öffnen → Startseite → Writer → zurück → Calc → zurück → Slides → zurück → Startseite →
Benchmark `bench_calc(20000)` und `bench_calc(50000)`; nach jedem Schritt zweimal gemessen (vor und nach GC).

| Zustand | Heap vor GC | Heap nach GC | Heap-Grenze (total) |
|---|---|---|---|
| Startseite (frisch geladen) | 2,90 MB | **2,06 MB** | 3,89 → 3,64 MB |
| Writer geöffnet | 2,27 MB | 2,17 MB | 3,64 MB |
| Calc geöffnet | 2,27 MB | 2,21 MB | 3,64 MB |
| Slides geöffnet | 2,28 MB | 2,22 MB | 3,64 MB |
| wieder Startseite | 2,24 MB | 2,22 MB | 3,64 MB |
| nach beiden Benchmarks (100.000 + 250.000 Zellen) | 2,23 MB | 2,22 MB | 3,39 MB |

Vor GC liegt der Heap also zwischen 2,2 und 2,9 MB, nach GC bei 2,1–2,2 MB. Die Ansichtswechsel und die Benchmarks
hinterlassen keinen wachsenden Speicher (2,22 MB am Ende, total sinkt auf 3,39 MB). Das sind rund 0,05 % der
Heap-Grenze des Browsers. Die alten Werte (1,5–2,0 MB) wurden seinerzeit zufällig nach einer automatischen
Bereinigung abgelesen, die 3,8–4,2 MB direkt nach dem Laden davor.

**Import (Runde G), gleiches Verfahren auf der Vorschau:** Vor jedem Import wurde bereinigt und gemessen; nach dem
Import (dreimal dieselbe Datei) wieder gemessen, dann erzwungene Bereinigung und noch einmal gemessen.

| Import | Heap vorher | nach dem Import | nach erzwungener Bereinigung |
|---|---|---|---|
| 20 Seiten .docx (12 Seiten in StrudelOffice, 2.230 Wörter, 5 Tabellen, 4 Bilder) | 2,59 MB | 2,97 MB | **2,61 MB** |
| 5.000 Zellen .xlsx (2 Blätter) | 2,61 MB | 2,79 MB | **2,61 MB** |
| 20 Folien .pptx | 2,61 MB | 2,83 MB | **2,61 MB** |

Die importierten Modelle bleiben natürlich im Speicher (das Dokument ist ja geöffnet); der Anstieg nach der
Bereinigung (2,59 → 2,61 MB) ist der neue Dokumentinhalt selbst. Die Zwischenwerte (2,79–2,97 MB) sind wieder
nicht bereinigte Zwischenobjekte (entpackte XML-Texte, Bäume, Daten-URLs der Bilder), die die Bereinigung
vollständig einsammelt. Der Heap bleibt bei rund 0,06 % der Browser-Grenze.

## 5. Bedienung im Calc-Raster (1024 × 720)

Unverändert aus Runde 3 (die Rasterlogik wurde in F2 nicht geändert):

| Aktion | Zeit |
|---|---|
| Zelle anklicken (auswählen, Rahmen und Formelleiste aktualisieren) | 3,6 ms |
| Tastendruck zum Bearbeiten (Editor einblenden, fokussieren) | 5,6 ms |
| Enter (Wert übernehmen, neu rechnen, Raster und Statusleiste neu zeichnen) | 5,4 ms |

## 6. Große Tabellen: Rechenzeit bei Änderung

Die Funktion `bench_calc(zeilen)` ist in Rust geschrieben (`crates/strudel-web/src/lib.rs`) und im WebAssembly-Modul
enthalten. Sie baut eine Arbeitsmappe mit 5 Spalten je Zeile – A = Zahl, B = `=A*2`, C = `=A+B`,
D = `=WENNFEHLER(C/A;0)`, E = `=RUNDEN(B*1,2;2)` – und misst Aufbau, erstes Rechnen, Neu rechnen nach einer
Änderung und Lesen ohne Änderung (nur Cache).

Aufruf in der Browser-Konsole der Vorschau:

```js
const m = await import('./pkg/strudel_web.js');
console.log(m.bench_calc(50000));
```

| Zeilen | Zellen | Formeln | Aufbau | Erstes Rechnen | Neu rechnen nach 1 Änderung | Lesen ohne Änderung (Cache) |
|---|---|---|---|---|---|---|
| 20.000 | 100.000 | 80.000 | 99 ms | 216 ms | 158 ms | 15,1 ms |
| 50.000 | 250.000 | 200.000 | 112 ms | 422 ms | 394 ms | 51,1 ms |

Werte vom 23.12.2026 (F2, Playwright-Chromium). Runde F hatte für 50.000 Zeilen 78 / 276 / 251 / 35,8 ms gemessen;
die Abweichung ist Messschwankung der gemeinsamen Testmaschine (gleicher Code, gleiche Arbeitsmappe). Rund
0,5–1,6 µs pro Formel; ohne Änderung wird nichts gerechnet.

Mögliche Verbesserung (nicht umgesetzt): Abhängigkeitsgraph, damit nur betroffene Zellen neu gerechnet werden.

## 7. Schmale Fenster (800 / 640 / 480 px)

Getestet mit Playwright bei 800, 640 und 480 px Breite in allen drei Programmen. Das Menüband bleibt einzeilig
(Ausnahme Writer bei 800 px: 131 px hoch wegen der Formatvorlagen-Galerie, wie bei voller Breite), die Gruppe
„…“ erscheint, sobald nicht alle Gruppen passen; die Gruppen wandern in das Popup `#ribbon-more` und kommen beim
Vergrößern des Fensters wieder zurück. Registerkarten bleiben scrollbar (`overflow-x: auto`), die Seite hat keinen
waagerechten Überlauf.

| Programm | Breite | Menüband-Höhe | Gruppen sichtbar | im „…“-Menü | Panel scrollWidth / clientWidth | Reiter scrollWidth / clientWidth |
|---|---|---|---|---|---|---|
| Calc | 800 | 107 px | 6 | – | 800 / 800 | 800 / 800 |
| Calc | 640 | 107 px | 4 | Bearbeiten, Zellen | 640 / 640 | 675 / 640 |
| Calc | 480 | 107 px | 3 | Bearbeiten, Zellen, Zahl | 480 / 480 | 675 / 480 |
| Writer | 800 | 131 px | 5 | – | 800 / 800 | 800 / 800 |
| Writer | 640 | 107 px | 3 | Bearbeiten, Formatvorlagen | 640 / 640 | 640 / 640 |
| Writer | 480 | 107 px | 2 | Bearbeiten, Formatvorlagen, Absatz | 480 / 480 | 508 / 480 |
| Slides | 800 | 107 px | 5 | – | 800 / 800 | 874 / 800 |
| Slides | 640 | 107 px | 3 | Anordnen, Zeichnen | 640 / 640 | 874 / 640 |
| Slides | 480 | 107 px | 1 | Anordnen, Zeichnen, Absatz, Schrift | 480 / 480 | 874 / 480 |

Geprüft: Popup öffnet sich innerhalb des Fensters (rechte Kante ≤ Fensterbreite, z. B. Calc 640: x 209–624),
Esc und Klick daneben schließen es; eine Aktion aus dem Popup wirkt (Calc 640: „Blatt +“ öffnet den Dialog
„Neues Blatt“ mit Vorschlag „Tabelle3“ und schließt das Popup). Bilder: `shots/f2-narrow-<programm>-<breite>.png`.

Beim Testen gefunden und behoben: (a) das Popup wurde vor dem Einblenden gemessen (Breite 0) und lief rechts aus
dem Fenster; (b) beim Verkleinern gingen bereits ausgelagerte Gruppen verloren, weil das Menüband nicht neu aufgebaut
wurde; (c) „Blatt +“ und „Blatt umbenennen“ wurden nie ausgeführt, weil die Blattnummer-Abfrage auch bei
„sheet:add“ abbrach.

## 8. Drucktest (echte PDF-Dateien)

Erzeugt mit Playwright-Chromium: Druckvorschau öffnen → Schaltfläche „Drucken / Als PDF speichern“ →
`window.print()` abgefangen → `page.pdf()` mit der Druck-CSS der Seite (Medienemulation `print`).
Geprüft mit pypdf 7.4.2 (Seitenzahl, Seitengröße in Punkt, Textinhalt, keine Bedienelemente):

| Dokument | Datei | Seiten | Seitengröße | Inhalt |
|---|---|---|---|---|
| Writer, 2 Seiten (Seitenumbruch mit Strg+Enter) | `downloads/f2-writer.pdf` (27.134 B) | **2** | 595 × 842 pt = A4 hoch | Seite 1: „Willkommen bei StrudelOffice Writer“; Seite 2: Fließtext |
| Calc, Beispiel-Arbeitsmappe mit 2 Formen | `downloads/f2-calc.pdf` (36.059 B) | **1** | 595 × 842 pt = A4 hoch | Spalten A–E, „Umsatzübersicht“, Monat/Umsatz/Kosten/Gewinn/Marge, Formen (Datei 4,7 KB größer als ohne Formen) |
| Calc ohne Formen (Vergleich) | `downloads/f2-calc-plain.pdf` (31.305 B) | 1 | 595 × 842 pt | gleicher Text |
| Slides, Titelfolie | `downloads/f2-slides.pdf` (8.026 B) | **1** | 842 × 595 pt = **A4 quer** | „Präsentationstitel“, „Untertitel“, Fußzeile „Präsentation1 · Folie 1 / 1“ |

Zusätzlich unter `emulateMedia('print')` geprüft: `#app` ist `display: none` (Topbar und Menüband 0 × 0), die
Vorschau-Leiste `.pp-bar` und der Hinweis `.pp-foot` sind ausgeblendet, `#print-root` ist sichtbar; Writer hat den
Seitenumbruch `page` nach Seite 1, die Seitenboxen sind 794 × 1123 px (A4 hoch) bzw. 1123 × 794 px (Querformat).
In keiner PDF-Datei steht Oberflächentext („Drucken / Als PDF speichern“, „Druckvorschau“, „Zwischenablage“).
Der Klick auf „Drucken / Als PDF speichern“ ruft `window.print()` genau einmal auf (im Test abgefangen; den
System-Druckdialog selbst kann der Kopflauf-Browser nicht anzeigen).

Grenze: Formen werden nur auf der ersten Druckseite eines Blatts gezeichnet (die Druckvorschau zeichnet sie als
Überlagerung über das erste Seitenblatt).

## 9. Import von .docx / .xlsx / .pptx

Gemessen auf der veröffentlichten Vorschau mit Playwright-Chromium (1280 × 800). Die Zeit läuft vom Auswählen der
Datei (Browser-Dateidialog wird über `setInputFiles` ersetzt, die Datei ist lokal) bis das importierte Dokument
angezeigt ist und die Meldung erscheint. Die Datei wird in Rust gelesen (ZIP mit `miniz_oxide`, XML mit
`quick-xml`), die Oberfläche wird danach einmal neu gezeichnet. Die WebAssembly-Datei ist dabei schon geladen; die
Zeit enthält also nicht den Seitenaufruf (siehe Abschnitt 2).

| Datei | Inhalt | Lauf 1 | Lauf 2 | Lauf 3 |
|---|---|---|---|---|
| `testdata/import-basis.docx` | 38 KB, Überschriften, Listen, Tabelle, Bild, Umbruch | 184 ms | – | – |
| `testdata/typisch-20-seiten.docx` | 39 KB, **12 Seiten** in StrudelOffice (90 Absätze, 5 Tabellen, 4 Bilder, 2.230 Wörter) | 79 ms | 49 ms | 69 ms |
| `testdata/import-basis.xlsx` | 6 KB, 2 Blätter, Datum, Formeln, Rahmen, verbundene Zelle | 63 ms | – | – |
| `testdata/typisch-5000-zellen.xlsx` | 36 KB, **5.009 befüllte Zellen** (625 Zeilen × 8 Spalten, Formeln, Datums- und Währungsformat), 2 Blätter | 136 ms | 85 ms | 71 ms |
| `testdata/import-basis.pptx` | 36 KB, 3 Folien, Formen, Bild, Notizen | 66 ms | – | – |
| `testdata/typisch-20-folien.pptx` | 70 KB, **20 Folien** (Titel, Textrahmen, Rechtecke, Bilder, Notizen) | 62 ms | 45 ms | 40 ms |

Alle typischen Dateien bleiben deutlich unter einer Sekunde (langsamster Lauf 136 ms für 5.000 Zellen). Die lokale
Auslieferung desselben Builds misst praktisch dasselbe (typisch: .docx 71–84 ms, .xlsx 75–132 ms, .pptx 30–65 ms);
der Unterschied zur Vorschau ist Netzstreuung.

Fehlerfälle (alle mit Playwright gegen die Vorschau geprüft; jeder Fall zeigt den Dialog „Datei konnte nicht
geöffnet werden“, danach läuft das Programm weiter):

| Datei | Meldung |
|---|---|
| `alt.doc`, `alt.xls`, `alt.ppt` | „Die Datei ist im älteren Office-Format (.doc) gespeichert. StrudelOffice öffnet nur die neuen Formate .docx, .xlsx und .pptx. …“ |
| `kaputt.docx`, `kaputt.xlsx`, `kaputt.pptx` (abgeschnitten) | „Die Datei ist beschädigt und konnte nicht gelesen werden.“ |
| `falsch.docx` (Bild als .docx), `falsch.xlsx`, `falsch.pptx` (Text) | „Die Datei ist beschädigt oder keine echte .docx-Datei (ihr Inhalt passt nicht zur Endung). …“ |
| `leer.docx` | „Die Datei ist leer.“ |
| `zu-gross.docx` (32 MB + 64 KB) | „… ist zu groß. StrudelOffice öffnet Dateien bis 32 MB.“ |

Zusätzlich in `cargo test`: PDF/Text/Archiv ohne Office-Inhalt, ZIP ohne Dokument, Datei mit richtiger Endung aber
fremdem Inhalt, abgeschnittene Dateien an sechs Stellen sowie 400 zufällig veränderte Bytes einer .docx (jeweils
Fehler oder gültiges Ergebnis, nie ein Absturz). Die Importe sind gegen die erwarteten Inhalte geprüft (Überschriften,
Formatierung, Listen, Tabellen, Bilder, Umbrüche, Kopf-/Fußzeile; Blätter, Werte, Formate, Formeln, Rahmen, Farben,
Breiten, verbundene Zellen; Folienreihenfolge, Textrahmen, Formen, Bilder, Notizen).

## 10. Export (.docx / .xlsx / .pptx) und Rundlauf (Runde H)

**Rundlauf** (`crates/strudel-core/src/roundtrip.rs`, Test
`roundtrip::tests::every_testdata_document_survives_the_roundtrip_without_deviations`): Jede Datei aus `testdata/`
wird importiert, exportiert, wieder importiert und Feld für Feld verglichen. Native Werte mit
`cargo run -q -p strudel-core --example export_testdata -- /tmp/export-out` (Release, dieselbe Maschine):

| Datei | Exportgröße | Import | Export | Rundlauf gesamt (Import → Export → Import → Vergleich) | Abweichungen |
|---|---|---|---|---|---|
| `import-basis.docx` | 19.671 B | 55,3 ms | 2,3 ms | 45,6 ms | **0** |
| `typisch-20-seiten.docx` | 73.260 B | 51,1 ms | 7,8 ms | 66,5 ms | **0** |
| `import-basis.xlsx` | 12.728 B | 1,5 ms | 1,1 ms | 6,6 ms | **0** |
| `typisch-5000-zellen.xlsx` | 207.906 B | 84,6 ms | 32,5 ms | 208,9 ms | **0** |
| `import-basis.pptx` | 27.583 B | 4,5 ms | 2,1 ms | 8,8 ms | **0** |
| `typisch-20-folien.pptx` | 124.371 B | 12,3 ms | 9,9 ms | 46,0 ms | **0** |

Verglichen werden: Writer: Titel, Absätze (Stil, Text, Läufe mit Schrift/Größe/Fett/Kursiv/Unterstrichen/Farbe, Ausrichtung, Listenart und -ebene), Tabellen (Zeilen, Spalten, Zellen), Bilder (Anzahl, Daten), Seitenumbrüche, Seitenformat und Ränder, Kopf-/Fußzeile, Seitenzahl; Calc: Blätter (Name, Zellenwerte, Formeltext, Zahlenformat, Schrift, Füllung, Rahmen, Ausrichtung, Umbruch, Spaltenbreite), verbundene Zellen, Druckbereich; Slides: Folienzahl und -reihenfolge, Folienformat, Hintergrund, Notizen, Übergang, Textrahmen (Position, Größe, Text, Schrift), Formen (Art, Position, Größe, Füllung, Linie), Bilder. Bekannte, bewusst nicht geschriebene Eigenschaften (Zeilenhöhen, Calc-Formen, Animationen, Themenfarben) stehen als feste Hinweise in der Liste und sind keine Abweichung; die Liste ist für alle sechs Dateien leer. Der zweite Test `print_area_transition_and_merge_roundtrip` prüft Druckbereich, Übergang „Einblenden“ und verbundene Zellen gezielt.

**Export im Browser** auf der Vorschau (Playwright-Chromium, 1280 × 800): Datei importieren, dann Strg+S bzw.
„Speichern unter“; die Zeit läuft vom Tastendruck/Klick bis der Download fertig ist (enthält Export in Rust,
Neuzeichnen der Oberfläche, Meldung und die Download-Übergabe des Browsers; die Datei liegt lokal):

| Datei | Export | Lauf 1 | Lauf 2 | Lauf 3 | Dateigröße |
|---|---|---|---|---|---|
| `import-basis.docx` | Strg+S | 58 ms | – | – | 19.671 B |
| `typisch-20-seiten.docx` | Strg+S | 33 ms | 27 ms | 30 ms | 73.260 B |
| `import-basis.xlsx` | Strg+S | 42 ms | – | – | 12.728 B |
| `typisch-5000-zellen.xlsx` | Strg+S | 66 ms | 42 ms | 59 ms | 207.906 B |
| `import-basis.pptx` | Strg+S | 47 ms | – | – | 27.583 B |
| `typisch-20-folien.pptx` | Strg+S | 53 ms | 33 ms | 37 ms | 124.371 B |

„Speichern unter“ wurde in allen drei Programmen mit beiden Formaten geprüft: `.docx`/`.xlsx`/`.pptx` und
`.strudel.json` (z. B. „Mein Bericht.strudel.json“, 2.602 B) werden mit dem gewählten Namen geschrieben, die
Meldung nennt das Format, und der „Datei öffnen“-Dialog zeigt die drei Formatgruppen. Alle Downloads wurden
anschließend wieder geöffnet (Rundlauf im Browser) und mit unabhängigen Bibliotheken gelesen.

**Unabhängige Prüfung der Exporte** (Python: `python-docx`, `openpyxl`, `python-pptx`; ZIP-Integrität mit
`zipfile.testzip`): alle sechs Dateien in `/tmp/export-out` und alle Download-Dateien aus dem Browser öffnen sich
ohne Fehler. Stichproben: `import-basis.docx` 14 Absätze, 2 Überschriften, 1 Tabelle, 1 Bild, Kopfzeile
„StrudelOffice Testbericht“, Fußzeile „Seite 1“; `typisch-20-seiten.docx` 90 Absätze, 15 Überschriften, 5 Tabellen,
4 Bilder; `import-basis.xlsx` Blätter „Umsatz“ (8 × 4, 6 Formeln, 1 verbundener Bereich) und „Notizen“ (3 × 2);
`typisch-5000-zellen.xlsx` „Daten“ 627 × 8 mit 1875 Formeln und verbundenem Bereich, „Übersicht“ 2 × 2 mit 1 Formel;
`import-basis.pptx` 3 Folien, 2 Notizen, 1 Bild; `typisch-20-folien.pptx` 20 Folien, 19 Notizen, 3 Bilder; Folienformat
12191695 × 6858000 EMU (16:9, 1280 × 720 px). „Einblenden“ wird nur geschrieben, wenn der Übergang gesetzt ist
(keine der Testdateien hat einen; der gezielte Test in `cargo test` deckt ihn ab).

**LibreOffice-Prüfung – nicht möglich in der Arbeitsumgebung.** Es gibt keine Root-Rechte (`sudo` scheitert,
„no new privileges“), das LibreOffice-AppImage ließ sich nicht laden (Netzadresse nicht erreichbar), und die
entpackten Debian-Pakete (LibreOffice 24.2.7 nogui, 123 Pakete in `/tmp/lo/root`, gestartet mit
`-env:UserInstallation`, `SAL_USE_VCLPLUGIN=svp`) brachen beim Start mit
`com::sun::star::uno::DeploymentException` ab (die UNO-Registrierung lässt sich in der Teil-Installation nicht
initialisieren). Stattdessen wurden die oben genannten unabhängigen Bibliotheken und der eigene Rundlauf genutzt;
Word, LibreOffice und Google Docs selbst wurden nicht geöffnet.

**Behobene Fehler beim Testen:** (a) „Speichern unter“ im Datei-Bereich schrieb sofort, statt den Dialog mit der
Formatwahl zu öffnen; (b) das Schreiben der Datei löste den Klick auf das Download-Element innerhalb des
auslösenden Klick-Handlers aus, was in WebAssembly zu „closure invoked recursively“ führte – Klick und Dateiauswahl
werden jetzt entkoppelt ausgelöst; (c) die Toast-Meldung nutzte eine einmalige Closure, die beim Ausblenden
gelegentlich als „bereits freigegeben“ angesprochen wurde.

## 11. Reproduzieren

- Startseite öffnen → Karte „Leistung dieser Sitzung“ zeigt Paketgrößen, „Startbereit nach“, JS-Heap und DOM-Knoten
  der Startseite.
- In jeder Ansicht: `document.getElementsByTagName('*').length` in der Konsole.
- Calc-Benchmark: siehe Abschnitt 6.
- Import: Datei → Öffnen und eine Datei aus `testdata/` wählen; neu erzeugen mit
  `python3 testdata/make_testdata.py` (benötigt `python-docx`, `openpyxl`, `python-pptx`).
- Export und Rundlauf: Datei öffnen, Strg+S (bzw. Datei → Speichern unter für Formatwahl und Namen);
  `cargo run -p strudel-core --example export_testdata -- /tmp/export-out` für alle Testdateien mit Zeiten,
  Größen und Abweichungsliste.
- Native Tests: `cargo test -p strudel-core` (94 Tests, ca. 20 s; der größte Teil ist der Durchlauf mit veränderten
  Bytes und der Rundlauf).

## 12. Alltagsdateien, Formeln, Designfarben und Fehlerprotokoll (Runde I)

**Native Tests** (`cargo test -p strudel-core`): 76 Tests, alle grün. Neu in Runde I:

- `calc::tests_i::sheet_references_and_everyday_functions`: Blattbezüge (`Tabelle2!A1`, `'Mein Blatt'!A1`) und alle
  geforderten Funktionen (SUMME, MITTELWERT, MIN, MAX, ANZAHL, WENN, SVERWEIS, WVERWEIS, INDEX, VERGLEICH, RUNDEN,
  ABRUNDEN, AUFRUNDEN, ABS, HEUTE, DATUM, LÄNGE, LINKS, RECHTS, TEIL, VERKETTEN, TEXT, ZÄHLENWENN, SUMMEWENN) mit
  erwartetem Ergebnis, kein `#NAME?`; Zirkelbezug `#ZKREIS!`, unbekanntes Blatt `#BEZUG!`.
- `calc::tests_i::date_and_time_input_is_recognised_and_calculable`: „23.12.2026“, „2026-12-23“, „09:15“,
  „23.12.2026 14:30“ werden erkannt; Anzeige TT.MM.JJJJ, HH:MM, TT.MM.JJJJ HH:MM; Rechnen mit Uhrzeit (`=B2+1/24` → 10:15,
  `=B1+0,5` → 24.12.2026 02:30).
- `xlsx::tests_i::*`: Zeilenhöhen (54 px/30 px → 40,5 pt/22,5 pt → zurück, Toleranz 0,2 px), Datum-mit-Uhrzeit- und
  Uhrzeitformat im Rundlauf; Designfarben gegen ein eigenes `theme1.xml` (accent1 `4472C4` → `#4472c4`, Füllung mit
  tint 0,5 gleich `Theme::resolve(4, Some(0.5))`, nicht die Ersatzfarbe); `alltag-calc.xlsx` mit 29 Zellprüfungen,
  Zeilenhöhen 48 px/72 px, Hinweisen „1 Diagramm“ und „bedingte Formatierungen“, Designfarben (nicht `#aaaaaa`/`#bbbbbb`).
- `pptx::tests_i::transitions_animations_and_theme_colors_import_and_export`: `alltag-slides.pptx` → Einblenden erkannt,
  Hinweis auf andere Übergänge, Formen/Text in accent1 `#4f81bd`/accent2 `#c0504d`, drei Animationen
  (appear/click/500 ms, fly-left/with/700 ms, disappear/click), Klick-Schritte 0 → 2 → 3 und zurück 3 → 2 → 0; Export und
  erneuter Import mit gleichen Effekten, Auslösern, Dauern und Objekten; Export erzeugt keine Hinweise.
- `docx::tests_i::columns_textbox_and_theme_color_are_imported_with_hint`: Spalten- und Textfeld-Hinweis, Text beider
  Textfeld-Absätze und des Spaltenabsatzes vorhanden, Designfarbe accent2 `#c0504d` statt `#123456`, Text bleibt im
  eigenen Export erhalten.
- `roundtrip::tests::every_testdata_document_survives_the_roundtrip_without_deviations`: jetzt **neun** Dateien
  (sechs bisherige + `alltag-writer.docx`, `alltag-calc.xlsx`, `alltag-slides.pptx`), Abweichungen **0**. Zeilenhöhen und
  Animationen (Effekt, Auslöser, Dauer, Zielobjekt) werden verglichen statt als Abweichung gemeldet.

**Rundlauf nativ** (`cargo run -q --release --example export_testdata`): alle sechs bisherigen Dateien 0 Abweichungen;
Import 0,5–14,5 ms, Export 0,2–5,6 ms, Rundlauf gesamt 1,3–34,0 ms (Maschine wie Abschnitt 10).

**Browser-Prüfung (Playwright-Chromium) auf der Vorschau** `https://strudeloffice-2lqdr6-preview.freebuff.site`
(Deploy `so-deploy-20261223-i1`, 10:47 UTC, `published: true`): ein Durchlauf über **alle** Abläufe und Programme mit
Protokoll auf `pageerror` und `console.error`:

| Ablauf | Calc | Slides | Writer |
|---|---|---|---|
| Import aus `testdata/alltag-*` (Hinweise in der Meldung geprüft) | `alltag-calc.xlsx` | `alltag-slides.pptx` | `alltag-writer.docx` |
| Export per Strg+S (Download, Größe) | 14.285 B | 20.499 B | 12.118 B |
| Speichern unter (.xlsx/.pptx/.docx) | 14.285 B | 20.499 B | 12.118 B |
| Dialog abbrechen | ohne Wirkung | – | – |
| Speichern unter eigene Datei (`.strudel.json`) | 4.057 B | – | – |
| Export erneut öffnen (Werte/Animationen/Text geprüft) | ok | ok | ok |
| Speichern-unter-Datei erneut öffnen, dann Export öffnen | ok | ok | ok |
| Fehlerfall (`kaputt.xlsx`, Dialog) | Meldung, kein Absturz | – | – |

Ergebnis des Fehlerprotokolls: **0 Einträge** (kein `pageerror`, kein `console.error`, kein „closure invoked
recursively“) über Import, Export, Speichern unter, Abbrechen, Öffnen und Fehlerdialog in allen drei Programmen –
lokal und auf der Vorschau.

Geprüfte Funktionen im Browser: Zirkelbezug A28 zeigt `#ZKREIS!` und die Statuszeile „Zirkelbezug: Diese Zelle verweist
über Formeln auf sich selbst …“ (Screenshot `shots/i-calc-cycle.png`); „23.12.2026 14:30“ und „09:15“ in der Formelzeile
gesetzt mit Enter übernommen und automatisch als „Datum mit Uhrzeit“ bzw. „Uhrzeit“ formatiert, `=H2+1/24` mit Format
Uhrzeit zeigt 10:15 (`shots/i-calc-datetime.png`); Form einfügen → Rückgängig → Wiederholen, Form ziehen → Rückgängig;
Formen in der Druckvorschau: Seite 1 (Rechteck) und Seite 5 (Ellipse unten, `shots/i-calc-print-page2.png`);
Präsentation mit Klick-Schritten: Schritt 0 nur „Klick 2“, Klick 1 zeigt „Klick 1“ und „Mit vorheriger“ (0,5 s/0,7 s),
Klick 2 blendet „Klick 2“ aus, Zurück holt es wieder (`shots/i-slides-present-0..2.png`); Writer zeigt Textfeld-Text
(beide Zeilen), Spaltenabsatz und Designfarbe (`shots/i-writer-import.png`).

**Beim Testen gefundene und behobene Fehler:** (a) `HEUTE()`/`TODAY()` nutzte `SystemTime`, das es in WebAssembly nicht
gibt (Absturz „time not implemented on this platform“) – die Oberfläche setzt das heutige Datum jetzt beim Start über
`calc::set_today_serial`; (b) Enter in Formelzeile und Namefeld übernahm die Eingabe erst beim Klick woanders hin –
Enter übernimmt jetzt sofort (Formelzeile: eine Zeile nach unten), Escape verwirft; (c) die Statuszeile überschrieb den
Zirkelbezug-Hinweis nach der Zellwahl wieder mit „Bereit“; (d) Dezimalkomma in Formeln (`ABS(-4,5)`, `=B1+0,5`) wurde
als Argumenttrenner gelesen – deutsche Schreibweise mit Semikolon bzw. Ein-Argument-Funktionen wird jetzt erkannt;
(e) Textfelder in `.docx` wurden nur über `mc:AlternateContent`/`w:pict` erkannt, nicht direkt im Lauf (`w:drawing`);
(f) die Prüfung „Objekt ausgeblendet“ schaute auf das Vorhandensein im DOM statt auf die Deckkraft; die
Ausblend-Animation endet mit Deckkraft 0 (CSS `forwards`), der Text bleibt bis zum nächsten Neuzeichnen im DOM – der
Browser-Test prüft jetzt die berechnete Deckkraft.

## 13. Rundlauf ohne Verlust: Diagramme, Formate, Formen, Übergänge, Rahmen (Runde J)

**Native Tests** (`cargo test -p strudel-core`): **86 Tests**, alle grün (Runde I: 76). Neu in Runde J:

- `calc::tests_j::unknown_function_shows_its_name_and_hint_list` und
  `readme_unsupported_function_list_matches_the_engine`: `#NAME?(FOOBAR)` statt `#NAME?`, `unknown_functions` nennt die
  Funktion für die Statuszeile; je ein Beispiel aus jeder Gruppe der README-Liste (XVERWEIS, WENNS, SUMMEWENNS,
  SUMMENPRODUKT, KGRÖSST, RANG, JAHR, TAGE, SUCHEN, WECHSELN, ZEILE, SPALTE, QUOTIENT, INDIREKT, BEREICH.VERSCHIEBEN)
  liefert `#NAME?(NAME)` und wird in der Liste geführt; unterstützte Funktionen (SUMME, WENN, RUNDEN, VORZEICHEN, LOG,
  SVERWEIS) bleiben fehlerfrei.
- `calc::tests_j::conditionals_match_numbers_text_and_ranges`: Zellwert-Regeln (`>`, `<`, `=`, Text) mit Füllung,
  Schriftfarbe und Fett.
- `xlsx::tests_j::*`: Diagramm, bedingte Formatierung und Zeichnung (Ellipse, Pfeil, Rechteck über Seitenumbruch) in
  `j-calc.xlsx` erkannt; Export schreibt `xl/charts/chart1.xml` (BarChart mit `Tabelle1!$B$1:$B$5`), `dxfs` und
  `conditionalFormatting` sowie `oneCellAnchor`-Formen; erneuter Import gleich; Hinweise für nicht exportierbare Dinge
  („Nicht exportiert: …“) in `export_notes`.
- `pptx::tests_j::*`: alle sieben Übergänge (fade, push links/rechts/oben/unten, wipe, dissolve) Import, Export
  (`p:transition` mit `p:push dir=…`, `p:wipe`, `p:fade`, `p:dissolve`) und Rückimport; unbekannte Übergänge werden
  gemeldet; Animationen bleiben erhalten.
- `slides::tests_j::*`: Übergangsliste, `valid_transition`, `objects_at_ex`: nach einer Ausblend-Animation ist das
  Objekt ausgeblendet, beim Zurückblättern wieder sichtbar (kein Rest mit Deckkraft 0).
- `docx::tests_j::*`: `j-writer.docx` mit Absatzrahmen (`w:pBdr`), zwei Spalten (`w:cols w:num="2"`), verankertem
  Textfeld (`wp:anchor` + `wps:wsp` + `w:txbxContent`, Position 180/240 px) und Ellipse an fester Stelle; Export
  schreibt alles wieder, erneuter Import gleich.

**Rundlauf** (`roundtrip::tests`): jetzt **zwölf** Testdateien (neun bisherige + `j-calc.xlsx`, `j-slides.pptx`,
`j-writer.docx`), Abweichungen **0**. Der Beispiel-Lauf `cargo run --release -p strudel-core --example export_testdata`
über die sechs Basisdateien: 0 Abweichungen, Import 0,6–13,6 ms, Export 0,2–5,4 ms.

**Neue Testdateien** (`testdata/`): `j-calc.xlsx` (A1:B5 mit Diagramm „Werte“ ab D2, bedingte Formatierung B2:B5 `>150`
gelb/dunkelrot, Ellipse, Pfeil und ein Rechteck über dem Seitenumbruch bei Zeile 39), `j-slides.pptx` (drei Folien mit
„Schieben von links“), `j-writer.docx` (Überschrift, Absätze, Absatz mit Rahmen C0504D, zwei Spalten, Textfeld an
fester Stelle 180/240 240×90 mit Rahmen/Füllung, Ellipse 470/250 140×100).

**Exportdateien aus dem Browser** (auf der Vorschau gespeichert, mit unabhängigen Bibliotheken gelesen):
`j-out.xlsx` (openpyxl: 1 BarChart mit Titel, Regel `B2:B5 cellIs greaterThan 150`, Zeichnung mit 4 Ankern und
`ellipse`/`rightArrow`/`rect`), `j-out.pptx` (python-pptx: 3 Folien, je ein `<p:transition>`, Folie 1 `wipe dir="l"`),
`j-out.docx` (python-docx: 6 Absätze, `w:cols w:num="2"`, 1 `w:pBdr`, 2 `txbxContent`, `wp:anchor`, `prst="ellipse"`).

**Browser-Prüfung (Playwright-Chromium) auf der Vorschau** `https://strudeloffice-2lqdr6-preview.freebuff.site`
(Deploy `so-deploy-20261223-j1`, 11:27 UTC, `published: true`): 30 Prüfungen, **0 Fehler**, Fehlerprotokoll
(`pageerror`/`console.error`) **0 Einträge**, lokal wie auf der Vorschau. Geprüft: Import `j-calc.xlsx` (B4 gelb/dunkelrot,
B3 normal, gespeichertes Diagramm sichtbar und mit Inhalt, `#NAME?(FOOBAR)` und Statuszeile „Nicht unterstützte
Funktion: FOOBAR …“), Form aus dem Menüband einfügen → 3 → 4 Formen → Rückgängig → 3, Diagramm aus Auswahl A2:B5 →
gespeichert (1 → 2), Schließen entfernt es wieder (2 → 1), Druckvorschau 2 Seiten: Seite 1 mit 3 Formen, Seite 2 mit
der Form über dem Seitenumbruch, Speichern ohne „Nicht exportiert“; `j-slides.pptx` mit „Schieben von links“ aktiv,
„Aufdecken“ wählen, Präsentation zeigt `sl-tr-wipe` auf Folie 2, Ausblenden entfernt das Objekt aus dem DOM, Zurück
holt es sauber zurück; `j-writer.docx` mit Textfeld an 180/240 (240 breit), Rahmenfarbe 2B579A, Ellipse an 470/250,
`column-count: 2`, Absatzrahmen C0504D, Speichern. Screenshots: `shots/j-*.png`.

**Beim Testen gefundene und behobene Fehler:** (a) das Schließen der Diagramm-Vorschau entfernte auch ein schon
vorhandenes (importiertes) Diagramm mit gleichem Bereich – `ChartState.created` unterscheidet jetzt neu angelegte von
vorhandenen Diagrammen; (b) ein neu aus der Auswahl erstelltes Diagramm wurde nicht ins Autosave geschrieben und
fehlte nach dem Neuladen – Autosave jetzt auch beim Anlegen/Schließen; (c) die gespeicherte Diagramm-Vorschau lag
über dem Schließen-Knopf des offenen Diagramms – sie rückt bei offenem Diagramm nach links; (d) die statischen
Import-Hinweise („Formen und Rahmen entfallen“, „nur Überblenden“) waren nach Runde J falsch – Texte in
`Imported::note()` aktualisiert; (e) ein Test für die README-Funktionsliste zeigte, dass der Rechen-Cache bei
direktem Entfernen einer Zelle nicht geleert wird – der Test nutzt jetzt getrennte Zeilen und ein eigenes Blatt.

**Weiterhin nicht verlustfrei:** andere Diagrammarten als Säulen (werden als Säulen übernommen und gemeldet), bedingte
Formatierungen mit Formeln/Datenbalken/Farbskalen, Bilder und Pivot in Calc, Formen außer Rechteck/Ellipse/Linie/Pfeil,
mehr als zwei Spalten in Writer, Textfelder mit Sonderformen (WordArt, verknüpfte Felder), andere Übergänge als die
sieben und Bewegungspfade/weitere Animationseffekte, Makros, SmartArt, Diagramme in Writer/Slides. Solche Dinge werden
beim Import und (soweit bekannt) beim Export in der Meldung genannt; siehe README „Grenzen“.

## 14. Runde K: Optik, Alltagstest, Leerlauf und Tastatur (24.12.2026)

Gemessen am lokalen Build vom 24.12.2026 (WebAssembly 1.179.269 B, JavaScript-Brücke 49.373 B, Stylesheet
55.317 B; Vorschau-Deploy `so-deploy-20261224-k1`, 00:13 UTC, `published: true`). Browser: Chromium über
Playwright, Fenster 1280 × 800, ein Kern; die Last des Browsers selbst (Compositor, GPU-Prozess) zählt nicht mit.

### 14.1 Leerlauf-Messung (30 s nichts tun)

Aufbau je Fall: neuer Browser-Kontext (leerer Speicher) → Startseite → Programm öffnen → ggf. Datei importieren →
2 s warten → CDP `Performance.enable` → Messwerte vorher → **30 s keine Eingabe** → Messwerte nachher → weitere
10 s als Kontrollfenster. „CPU“ ist die Hauptthread-Zeit (`TaskDuration`) geteilt durch die Fensterlänge;
„Skript“ ist `ScriptDuration` (davon 0 ms in allen Fällen). Heap = `JSHeapUsedSize` (JavaScript- und
WebAssembly-Heap).

| Programm | Datei | Heap nach 2 s | nach 30 s | nach +10 s | CPU in 30 s | CPU im 10-s-Fenster | Hauptthread in 30 s | DOM-Knoten | Fehler |
|---|---|---|---|---|---|---|---|---|---|
| Writer | ohne | 3,31 MB | 2,35 MB | 2,35 MB | 0,13 % | 0,13 % | 38 ms | 966 | 0 |
| Writer | `Projektbericht 2026.docx` (5 Seiten, 2 Spalten, Tabelle, Bild, Textfeld, Form) | 3,09 MB | 2,41 MB | 2,41 MB | 0,14 % | 0,08 % | 41 ms | 1107 | 0 |
| Calc | ohne | 2,33 MB | 2,33 MB | 2,33 MB | 0,04 % | 0,003 % | 13 ms | 1411 | 0 |
| Calc | `k-calc-export.xlsx` (2 Blätter, Diagramm, 5 Formen, bedingte Formatierung) | 2,45 MB | 2,38 MB | 2,38 MB | 0,07 % | 0,005 % | 21 ms | 1501 | 0 |
| Slides | ohne | 3,24 MB | 2,30 MB | 2,30 MB | 0,07 % | 0,006 % | 20 ms | 1022 | 0 |
| Slides | `k-slides-export.pptx` (3 Folien, Übergang, 3 Animationen, Bild, Formen) | 3,02 MB | 2,35 MB | 2,35 MB | 0,07 % | 0,005 % | 21 ms | 1065 | 0 |

**Ergebnis:** In allen sechs Fällen bleibt der Speicher nach dem ersten Aufräumen (Garbage Collection, Heap
fällt von 3,0–3,3 MB auf 2,3–2,4 MB) konstant; zwischen 30 s und 40 s ändert sich nichts mehr (0 Byte). Die
CPU-Last liegt zwischen 0,04 % und 0,14 % eines Kerns, im Kontrollfenster bei 0,003–0,13 %; es laufen keine
Schleifen, keine Timer und keine Abfragen im Hintergrund. `ScriptDuration` ist überall 0 ms. Keine
Konsolenfehler. Writer liegt mit 38–41 ms Hauptthread-Zeit in 30 s etwas höher als Calc und Slides (13–21 ms);
die Ursache (vermutlich Cursor-Blinking im `contenteditable`-Bereich) wurde nicht weiter untersucht, weil der
Wert verschwindend klein ist.

**Startseite:** Die Karte „Leistung dieser Sitzung“ (`#perf-card`) zeigt jetzt zusätzlich die sechs
Leerlaufwerte fest hinterlegt an (`home_perf()` in `crates/strudel-web/src/lib.rs`); die Live-Werte
(Paketgrößen, Heap, Startzeit, DOM-Knoten) misst der Browser weiterhin selbst. Screenshot:
`shots/k-home-leerlauf.png`. Rohwerte: `docs/k-messung/k-leerlauf.json` (Messskript `docs/k-messung/k_idle.py`, archivierte Skripte siehe `docs/k-messung/README.md`).

### 14.2 Alltagstest (Playwright, lokal und auf der Vorschau)

| Probe | Prüfungen | Fehler | Inhalt |
|---|---|---|---|
| Writer (`docs/k-messung/k_writer.py`) | 38 | 0 | `j-writer.docx` importieren, umbenennen, Kopf-/Fußzeile und Seitenzahlen, 26 Absätze (1111 Wörter), Tabelle 3×3 mit Tab/Enter/Umschalt+Tab (neue Zeile am Ende), Bild, Absatzrahmen, Speichern als .docx (python-docx: 30 Absätze, Kopf, Fuß mit PAGE-Feld, Tabelle 4×3, Bild, `w:cols 2`, `w:pBdr`, Textfeld, Ellipse), Druckvorschau 5 Seiten = PDF 5 Seiten (Kopfzeile, Text, Tabelle, Bild, keine Oberflächentexte), Neu öffnen (5 Seiten, alle Inhalte) |
| Calc (`docs/k-messung/k_calc.py`) | 57 | 0 | `j-calc.xlsx` importieren (Diagramm, bedingte Formatierung B4 gelb/B2 nicht, 3 Formen), Blatt „Mein Blatt“ anlegen und umbenennen, 15 Eingaben + 9 Formeln (u. a. `=Tabelle1!B4`, `=SUMME(Tabelle1!B2:B5)`, `='Mein Blatt'!B2*2`), Währung, Fett, F2/Tab/Esc/Enter, Formelzeile (Enter/Tab/Esc), Entf, Strg+Z/Y, Strg+A, Strg+C/V/X, Diagramm aus A1:C4, 3 Formen + eine mit Entf gelöscht, Druckvorschau 2 Blätter = PDF, Speichern (.xlsx mit openpyxl: Formeln, Währung, fett, 2 Diagramme, bedingte Formatierung, 7 Anker, XML wohlgeformt), Neu öffnen (Werte, Formeln, Währung, 2 Formen, Diagramm, bedingte Formatierung) |
| Slides (`docs/k-messung/k_slides.py`) | 57 | 0 | Titel + Untertitel + Notizen, Folie 2 „Titel und Inhalt“ mit drei Zeilen, Rechteck/Ellipse/Pfeil, Füllfarbe, Bild über Dateidialog, Pfeiltasten (1 px/Umschalt 10 px), Strg+D/Entf/Strg+Z/Strg+Y, Strg+B/I/U, Übergang „Schieben von links“, Animationen (Rechteck „Einfliegen von links“ bei Klick, Ellipse „Erscheinen“ mit vorheriger, Bild „Erscheinen“ bei Klick), Folie 3 + Notizen, F5 (Notizen mit N, Klick-Schritte 0→2→3, Folie 3, zurück, Pos1/Ende, Esc), Druckvorschau 3 Querformat-Folien = PDF, Speichern (.pptx mit python-pptx: 3 Folien, Formen, Bild, Notizen, `<p:transition dir="l">` auf allen, `<p:timing>` auf Folie 2), Neu öffnen + erneute Präsentation |
| Tastatur (`docs/k-messung/k_keys.py`) | 26 | 0 | Writer 9, Calc 8, Slides 9 (siehe 14.4) |

Alle drei Proben liefen lokal und auf der Vorschau mit 0 Fehlern; das Fehlerprotokoll (`pageerror` und
`console.error`) blieb in allen Läufen leer.

### 14.3 Gefundene und behobene Fehler (Runde K)

| Nr. | Fehler | Ursache | Behebung |
|---|---|---|---|
| K1 | Zwei Spalten: Druckvorschau/PDF und Neu-Öffnen hatten eine Seite mehr als die Bearbeitung (5 statt 4); eine Folgeseite enthielt nur die Fußzeile | `Document::paginate()` rechnete mit voller Seitenbreite statt Spaltenbreite | `paragraph_height_at()` mit Spaltenbreite (283 px, 0,58 em/Zeichen) und halber Höhe je Absatz; Druck-CSS schneidet Überstand am A4-Blatt ab (`overflow:hidden`, 210 × 297 mm); Test `two_columns_fit_fewer_paragraphs_per_page` |
| K2 | Nach Textfeld/Form am Dokumentende landete Strg+Ende außerhalb der Seite; der nächste Absatz wurde an den vorletzten Absatz angehängt | Browser setzt den Schreibzeiger im `contenteditable` hinter das letzte nicht editierbare Element | Strg+Pos1/Strg+Ende in `writer_ui::on_keydown` fangen ab und setzen den Zeiger in den ersten/letzten Absatz |
| K3 | Nach dem Speichern eines Dokuments mit Textfeld/Form hatte die erneut geöffnete Datei ein leeres Extra-Blatt am Ende | `last_table` blieb nach dem Anhängen von Textfeld/Form gesetzt → zusätzlicher Leerabsatz `<w:p/>` | `last_table = false` nach Textfeld und Form |
| K4 | Calc: Bearbeiten einer Zelle sprang mit der Ansicht nach oben (die bearbeitete Zelle wanderte an den oberen Rand) | `scroll_into_view()` auf dem Editorfeld | entfernt; die Zelle ist über `ensure_visible` schon sichtbar |
| K5 | Calc: Nach Enter/Tab in der Formelzeile blieb die alte Formel in der Zeile stehen, obwohl die Auswahl weiterzog | Fokuswechsel erst nach `move_sel` | Fokus zuerst aufs Blatt, dann Auswahl bewegen |
| K6 | Calc: Tab in der Formelzeile sprang aus dem Feld, ohne zu übernehmen | Tab nicht behandelt | `formula_bar_tab()`: Tab = übernehmen + rechts, Umschalt+Tab = links |
| K7 | Slides: Einfügen eines Bildes über die Menüband-Schaltfläche warf `closure invoked recursively or after being dropped` | verstecktes Dateifeld wurde synchron im Klick-Handler ausgelöst | `dom::pick_image()` löst den Klick entkoppelt per `setTimeout(0)` aus (wie `pick_file`) |
| K8 | Slides: Objekte ließen sich nicht per Tastatur kopieren/ausschneiden/einfügen | nicht vorhanden | interne Zwischenablage (`SlidesState.clip`), `Presentation::paste_object()`, Strg+C/X/V |
| K9 | Testdaten `j-calc.xlsx` war kein wohlgeformtes XML (`xmlns:xdr` fehlte an der Zeichnung) | Fehler im Generator `testdata/make_testdata.py` | Namensräume `xdr` und `a` an `<wsDr>` ergänzt; Datei neu erzeugt (openpyxl liest sie jetzt) |

### 14.4 Tastatur-Matrix

| Kürzel | Writer | Calc | Slides |
|---|---|---|---|
| Strg+S / Strg+Umschalt+S | ja | ja | ja |
| Strg+O | ja (Dateiauswahl) | ja | ja |
| Strg+N | **Browser** (neues Fenster; in der Seite nicht abfangbar) – Ersatz: Datei → Neu | wie Writer | wie Writer |
| Strg+F | **Browser** (Seite durchsuchen; nicht abfangbar) | wie Writer | wie Writer |
| Strg+Z / Strg+Y | ja | ja | ja |
| Strg+C / Strg+V / Strg+X | ja (Browser-Zwischenablage) | ja | ja (in K ergänzt) |
| Strg+B / I / U | ja (Auswahl) | ja (Zelle) | ja (Textobjekt) |
| Strg+A | ja (gesamter Text) | ja (genutzter Bereich) | – |
| Strg+P | ja (Druckvorschau, Esc schließt) | ja | ja |
| Strg+Pos1 / Strg+Ende | ja: Anfang/Ende des Textes (in K ergänzt) | Strg+Pos1 = A1; Ende nicht belegt | – |
| Entf | – | ja (Zelle/Form) | ja (Objekt) |
| F5 / Umschalt+F5 | – | – | ja (Präsentation) |
| Pfeiltasten | – | ja (Zelle wechseln) | ja (Objekt 1 px, Umschalt 10 px) |
| Tab / Umschalt+Tab / Enter | ja in Tabellen (nächste/vorige Zelle, Zeile darunter, neue Zeile am Ende) | ja im Blatt und im Editor; Formelzeile: Enter runter, Tab rechts, Umschalt+Tab links | – |
| Pos1 / Ende | – | Pos1 = Zeilenanfang | ja (in Präsentation: erste/letzte Folie) |

Strg+N und Strg+F werden vom Browser abgefangen, bevor die Seite sie verarbeiten kann (`defaultPrevented`
bleibt `false`; in Chromium nicht abfangbar). Die Seite bleibt dabei bedienbar; für „Neu“ gibt es die
Schaltfläche unter „Datei“, fürs Suchen die Seitensuche des Browsers.

### 14.5 Optik und Screenshots

Vergleichsbilder: `shots/k-vergleich-writer.png`, `shots/k-vergleich-calc.png`, `shots/k-vergleich-slides.png`
(links Ist-Aufnahme, rechts Schema); Bewertung in `docs/OPTIK.md`. Weitere Screenshots: `shots/k-alltag-*.png`
(Writer lang/gedruckt/neu geöffnet, Calc Import/Diagramm/Druck/neu geöffnet, Slides Animation/Präsentation/
Druck/neu geöffnet), `shots/k-home-leerlauf.png` (Startseite mit Leerlaufwerten).

## 15. Runde L: Bedingte Formatierung, Suchen/Ersetzen, Zwischenablage, Titelleiste, Breiten (24.12.2026)

Gemessen am lokalen Build vom 24.12.2026 (WebAssembly 1.229.079 B, JavaScript-Brücke 49.818 B, Stylesheet
62.948 B; Vorschau-Deploy `so-deploy-20261224-l1`, 01:07 UTC, `published: true`). Browser: Chromium über
Playwright, Fenster 1280 × 800 (Breitenprobe 320/480/640/800/1280 × 760), ein Kern.

### 15.1 Leerlauf-Messung (30 s nichts tun)

Aufbau wie in 14.1 (neuer Kontext → Startseite → Programm → ggf. Datei importieren → 2 s warten → CDP
`Performance.enable` → 30 s keine Eingabe → 10 s Kontrolle). Die sechs Leerlaufwerte auf der Startseite
(`home_perf()` in `crates/strudel-web/src/lib.rs`) sind auf diese Messung gesetzt.

| Programm | Datei | Heap nach 2 s | nach 30 s | nach +10 s | CPU in 30 s | CPU im 10-s-Fenster | Hauptthread in 30 s | DOM-Knoten | Fehler |
|---|---|---|---|---|---|---|---|---|---|
| Writer | ohne | 3,32 MB | 2,36 MB | 2,36 MB | 0,13 % | 0,07 % | 38 ms | 1045 | 0 |
| Writer | `Projektbericht 2026.docx` (5 Seiten, 2 Spalten, Tabelle, Bild, Textfeld, Form) | 3,10 MB | 2,42 MB | 2,42 MB | 0,12 % | 0,12 % | 36 ms | 1186 | 0 |
| Calc | ohne | 2,34 MB | 2,34 MB | 2,34 MB | 0,04 % | 0,003 % | 13 ms | 1487 | 0 |
| Calc | `k-calc-export.xlsx` (2 Blätter, Diagramm, 5 Formen, bedingte Formatierung) | 2,47 MB | 2,39 MB | 2,39 MB | 0,07 % | 0,004 % | 20 ms | 1578 | 0 |
| Slides | ohne | 2,33 MB | 2,32 MB | 2,32 MB | 0,04 % | 0,003 % | 11 ms | 1140 | 0 |
| Slides | `k-slides-export.pptx` (3 Folien, Übergang, 3 Animationen, Bild, Formen) | 2,43 MB | 2,37 MB | 2,37 MB | 0,04 % | 0,002 % | 13 ms | 1183 | 0 |

**Ergebnis:** Der Speicher bleibt in allen sechs Fällen nach dem ersten Aufräumen konstant (zwischen 30 s und
40 s ändert sich 0 Byte), die CPU-Last liegt bei 0,04–0,13 % eines Kerns, `ScriptDuration` ist überall 0 ms,
keine Konsolenfehler. Rohwerte: `docs/l-messung/l-leerlauf.json` (Skript `docs/l-messung/l_idle.py`).

### 15.2 Proben (lokal und auf der Vorschau)

| Probe | Prüfungen | Fehler | Inhalt |
|---|---|---|---|
| Writer-L (`docs/l-messung/l_probe.py`) | 21 | 0 | Formatvorlagen-Galerie (5 Karten mit „Aa“-Vorschau, Namen, kein altes `.rchip`, Klick wendet „Überschrift 1“ an und markiert die Karte, „Normal“ stellt zurück, passt bei 1280 px ohne fit-Stufe), senkrechtes Lineal (links neben der Seite, Höhe = Seitenhöhe, graue Randbänder 25 mm oben/unten, zwei Textbereich-Marken), Strg+H / Strg+F / Knopf „Suchen & Ersetzen“ / ✕ / Esc, Hinweiszeile (Strg+H, Strg+F, Seitensuche, Esc), Suche „Datei“ (4 Treffer, Enter vor, Umschalt+Enter zurück, Hervorhebung, Fokus bleibt im Feld), Ersetzen einzeln/alle, Strg+Z in Schritten, Groß/Klein |
| Calc-L (`docs/l-messung/l_probe.py`) | 21 | 0 | Knopf „Bedingte Formatierung“ im Menüband, Dialog mit Auswahl B4:B8, passende Felder je Regelart (Wert/Text/Farbskala), Regel „größer als 15000“ (Füllung `#ffc7ce`, Schrift `#9c0006`), ungültige Eingabe abgelehnt, „Text enthält Okt“ (`#ddebf7`), Farbskala auf D4:D6 (3 Stufen), Bearbeiten 15000 → 18000, Löschen, Strg+Z/Y bei offenem Dialog, Text-Regel „Nov“ fett, Export (.xlsx mit `cellIs` greaterThan 18000, `colorScale`, `containsText` + `SEARCH`, dxf-Farben), Neu-Import (3 Regeln und Farben wieder da) |
| Slides-L (`docs/l-messung/l_probe.py`) | 24 | 0 | Gruppen Zwischenablage/Bearbeiten mit 5 Knöpfen, Hinweise bei leerer Auswahl/Zwischenablage, Kopieren/Einfügen/Ausschneiden/Undo/Redo über die Knöpfe, Zoom (100 → 110 → 160 % scrollbar → 100 %), Seitenleiste (Chevron ›/‹, Statusknopf, Bühne +180 px), Titelleiste in Slides/Writer/Calc/Start (34 px, Logo, „StrudelOffice“ + Programm, Dateiname, 3 Fensterknöpfe mit Attrappen-Hinweis, Umbenennen über die Leiste), kein Microsoft-Name im Fenster |
| Breiten-L (`docs/l-messung/l_probe.py`) | 20 | 0 | je 320/480/640/800/1280 px: Startseite, Writer, Calc, Slides – Dokumentbreite = Fensterbreite, Registerkarten ohne Abschneiden, sichtbare Gruppen vollständig im Menüband, keine schmale Gruppe, kein Knopf/Select über dem Rand, Titelleiste ohne Überstand |
| Tastatur-L (`docs/l-messung/l_keys.py`) | 19 | 0 | Writer 8, Calc 5, Slides 6 (siehe 15.5) |
| Alltagstest K unverändert (`docs/k-messung/k_writer.py`, `k_calc.py`, `k_slides.py`) | 38 / 57 / 57 | 0 | Import, Bearbeiten, Speichern, Druckvorschau = PDF, Neu öffnen – erneut grün auf dem L-Build |
| Tastatur K unverändert (`docs/k-messung/k_keys.py`) | 26 | 0 | Writer 9, Calc 8, Slides 9 |

`cargo test -q -p strudel-core`: **90 Tests, 0 Fehler**. Neu bzw. erweitert in Runde L:
`conditionals_match_numbers_text_and_ranges` (erweitert), `text_rule_and_color_scale` (`calc.rs`),
`text_and_color_scale_rules_roundtrip` (`xlsx.rs`), `replace_range_keeps_formatting_joins_and_splits_paragraphs`
(`writer.rs`).

Alle Läufe auf der Vorschau (Deploy `so-deploy-20261224-l1`) hatten 0 Fehler; das Fehlerprotokoll
(`pageerror`, `console.error`) blieb leer.

### 15.3 Breitenprüfung 320 / 480 / 640 / 800 / 1280 px

Geprüft mit `layout()` aus `l_probe.py`: `document.documentElement.scrollWidth == window.innerWidth`,
`body.scrollWidth == innerWidth`, `.ribbon-tabs` ohne Überstand, jede sichtbare `.rgroup` vollständig im
Menüband (nicht beschnitten, nicht schmaler als ihr Inhalt), kein sichtbarer Knopf/Select rechts über dem
Rand, Titelleiste (34 px) ohne Überstand, `.ribbon-tabs` endet oberhalb des Menüband-Inhalts (kein Überlappen).

| Breite | Home | Writer | Calc | Slides |
|---|---|---|---|---|
| 320 | ok (Titelleiste 34 px) | Register 2 Zeilen, fit-3 + „…“: Schriftart, Mehr | Register 3 Zeilen, fit-3 + „…“: Schriftart, Mehr | Register 4 Zeilen, fit-3 + „…“: Zwischenablage, Bearbeiten, Mehr |
| 480 | ok | Register 2 Zeilen, Schriftart, Absatz, Mehr | Register 2 Zeilen, Schriftart, Ausrichtung, Zahl, Mehr | Register 2 Zeilen, Zwischenablage, Bearbeiten, Folien, Mehr |
| 640 | ok | Register 1 Zeile, Schriftart, Absatz, Formatvorlagen (fit-3) | Register 2 Zeilen, Schriftart, Ausrichtung, Zahl, Zellen, Formatvorlagen | Register 2 Zeilen, Zwischenablage, Bearbeiten, Folien, Schrift, Absatz, Mehr |
| 800 | ok | Register 1 Zeile, Schriftart, Absatz, Formatvorlagen (fit-2) | Register 1 Zeile, Schriftart, Ausrichtung, Zahl, Zellen, Formatvorlagen (fit-2) | Register 2 Zeilen, Zwischenablage, Bearbeiten, Folien, Schrift, Absatz, Zeichnen (fit-2) |
| 1280 | ok | Register 1 Zeile, alle 5 Gruppen | Register 1 Zeile, alle 7 Gruppen (fit-1) | Register 1 Zeile, alle 7 Gruppen (fit-1) |

Der bisherige 1-px-Überlauf bei 480 px (Slides) ist weg: `scrollWidth == innerWidth` in allen 20 Fällen
(Startseite und drei Programme × fünf Breiten). Ab 900 px brechen die Registerkarten um; kleinere Gruppen
(`low`, z. B. Writer „Zwischenablage“/„Bearbeiten“, Calc „Zwischenablage“/„Bearbeiten“, Slides „Anordnen“)
werden ab `fit-2` ausgeblendet, alles Übrige wandert bei Bedarf in „…“. Writer zeigt die A4-Seite (794 px)
in einem waagerecht scrollbaren Bereich; das senkrechte Lineal steht links neben der Seite (bei 320 px
liegt es außerhalb des sichtbaren Ausschnitts, bis nach links gescrollt wird). Screenshots:
`shots/l-{home,writer,calc,slides}-{320,480,640,800,1280}.png`.

### 15.4 Gefundene und behobene Fehler (Runde L)

| Nr. | Fehler | Ursache | Behebung |
|---|---|---|---|
| L1 | Neue Regel „Text enthält“ speicherte keine Füll-/Schriftfarbe und kein „fett“; der Export ließ die Regel ganz weg, der Neu-Import brachte 2 statt 3 Regeln zurück | `cf_rule_from_form` las Farben und „fett“ nur im Zellwert-Zweig | Farben/„fett“ für alle Regelarten außer Farbskala lesen; Test `text_and_color_scale_rules_roundtrip` (Export enthält `containsText` + `SEARCH` + dxf, Import stellt die Regel wieder her) |
| L2 | Der Dialog „Bedingte Formatierung“ verschwand bei jedem vollständigen Neuzeichnen der Calc-Ansicht | `render_modal` leerte `#modal-root`, ohne den CF-Dialog neu einzusetzen | `render_modal` ruft `calc_ui::render_cf_ui`, solange `cf_open` ist |
| L3 | Suche: Nach dem ersten Enter verließ der Fokus das Suchfeld, ein zweites Enter suchte nicht weiter; ohne Fokus im Feld war der Treffer nicht hervorgehoben | `restore_selection` setzt den Fokus auf die Seite; Chromium löscht die Textauswahl, sobald der Fokus in ein Eingabefeld wechselt | Fokus bleibt im Suchfeld (Enter sucht weiter); der Treffer wird über die CSS-Custom-Highlight-API (`::highlight(so-find)`) gelb markiert; `find_close`/`replace_all` entfernen die Markierung |
| L4 | Slides bei 800 px: Registerkarte „Ansicht“ ragte über den rechten Rand (10 Register = 874 px) | Registerkarten brachen erst ab 760 px um | Umbruch ab 900 px (`@media (max-width: 900px)`) |
| L5 | Slides: die neuen Gruppen „Zwischenablage“ und „Bearbeiten“ wurden bei 640/800 px ausgeblendet | als `low` markiert (werden ab `fit-2` ausgeblendet) | beide als normale Gruppen geführt; „Anordnen“ bleibt die schwache Gruppe |
| L6 | Formatvorlagen-Galerie: „Überschrift 1“ und „Überschrift 2“ wurden beide zu „Überschrif…“ gekürzt | Name auf 62 px begrenzt | 68 px bei 10 px Schrift, leicht engere Laufweite; passt bei 1280 px ohne fit-Stufe |

Hinweis: In Writer und Calc bleiben die `low`-Gruppen („Zwischenablage“, „Bearbeiten“) bei schmalen Fenstern
wie in K ausgeblendet; in Writer ist „Suchen & Ersetzen“ dort über Strg+H und Strg+F erreichbar. In Slides
sind die neuen Gruppen „Zwischenablage“ und „Bearbeiten“ normale Gruppen und bei allen geprüften Breiten
sichtbar bzw. über „…“ erreichbar.

### 15.5 Tastatur (Runde L)

Zusätzlich zu 14.4 (weiterhin gültig, 26 Prüfungen grün):

| Kürzel | Wo | Wirkung |
|---|---|---|
| Strg+H | Writer | öffnet „Suchen und Ersetzen“ (eigene Leiste), Schreibzeiger im Suchfeld |
| Strg+F | Writer | öffnet dieselbe Leiste (`preventDefault`); Hinweis in der Leiste: gehört Strg+F dem Browser (Seitensuche), ist Strg+H der sichere Weg |
| Enter / Umschalt+Enter im Suchfeld | Writer | nächster / vorheriger Treffer; der Fokus bleibt im Feld, der Treffer wird gelb markiert |
| Esc im Suchfeld / auf ✕ | Writer | Leiste schließt, Schreibzeiger zurück im Dokument |
| Strg+S, Strg+O, Strg+H, Strg+F im Suchfeld | Writer | wirken auch bei Fokus im Suchfeld (Leiste bleibt offen) |
| Enter in einem CF-Feld | Calc | Regel hinzufügen bzw. „Änderung übernehmen“; ungültige Werte werden mit Hinweis abgelehnt, der Dialog bleibt offen |
| Esc im CF-Dialog | Calc | Dialog schließt, Regeln und Farben bleiben |
| Strg+Z / Strg+Y bei offenem CF-Dialog | Calc | Regel-Schritt zurück/vor, Liste und Zellen werden neu gezeichnet |
| Pfeiltasten, Pos1/Ende auf dem Zoomregler | Slides | 50–200 % in 10-%-Schritten (Pos1 = 50 %, Ende = 200 %) |
| Enter auf dem Seitenleisten-Knopf | Slides | klappt die Seitenleiste zu und wieder auf |

Die K-Tastaturprobe (26 Prüfungen) und die L-Tastaturprobe (19 Prüfungen) liefen lokal und auf der Vorschau
mit 0 Fehlern.

### 15.6 Optik und Screenshots

Bewertung in `docs/OPTIK.md` (Runde L). Bilder aus der Vorschau: `shots/l-home-{320,480,640,800,1280}.png`,
`shots/l-writer-{320,480,640,800,1280}.png`, `shots/l-calc-{320,480,640,800,1280}.png`,
`shots/l-slides-{320,480,640,800,1280}.png` sowie `shots/l-writer-1280.png` (Galerie + senkrechtes Lineal),
`shots/l-writer-find.png` (Suchen und Ersetzen mit markiertem Treffer), `shots/l-calc-cf-dialog.png` (Dialog
mit drei Regeln), `shots/l-calc-cf-rules.png` (Blatt mit Zellwert-, Text- und Farbskala-Regel),
`shots/l-slides-1280.png` (Start-Register mit Zwischenablage/Bearbeiten), `shots/l-slides-zoom.png` (160 %),
`shots/l-slides-sidebar.png` (Seitenleiste zugeklappt). Skripte: `docs/l-messung/README.md`.

## 16. Runde M: Writer-Zeichnen/Format übertragen/Hilfe, Calc-Autofilter und neue Regeln, Slides-Suche, Gesamtprobe (24.12.2026)

Gemessen am lokalen Build vom 24.12.2026 (WebAssembly 1.293.208 B, JavaScript-Brücke 50.058 B, Stylesheet
67.998 B; Vorschau-Deploy `so-deploy-20261224-m1`, 02:02 UTC, `published: true`, WebAssembly und Stylesheet der
Vorschau md5-gleich mit dem lokalen Build). Browser: Chromium über Playwright, Fenster 1280 × 800
(Breitenprobe 320/480/640/800/1280 × 760), ein Kern. Paketgrößen und Zuwachs stehen in Abschnitt 1.

### 16.1 Leerlauf-Messung (30 s nichts tun)

Aufbau wie in 15.1 (neuer Kontext → Startseite → Programm → ggf. Datei importieren → 2 s warten → CDP
`Performance.enable` → 30 s keine Eingabe → 10 s Kontrolle). Die sechs Leerlaufwerte auf der Startseite
(`home_perf()` in `crates/strudel-web/src/lib.rs`) sind auf diese Messung gesetzt.

| Programm | Datei | Heap nach 2 s | nach 30 s | nach +10 s | CPU in 30 s | CPU im 10-s-Fenster | Hauptthread in 30 s | DOM-Knoten | Fehler |
|---|---|---|---|---|---|---|---|---|---|
| Writer | ohne | 2,36 MB | 2,36 MB | 2,36 MB | 0,11 % | 0,08 % | 33 ms | 1051 | 0 |
| Writer | `Projektbericht 2026.docx` (5 Seiten, 2 Spalten, Tabelle, Bild, Textfeld, Form) | 2,51 MB | 2,42 MB | 2,42 MB | 0,15 % | 0,08 % | 46 ms | 1192 | 0 |
| Calc | ohne | 2,34 MB | 2,34 MB | 2,34 MB | 0,06 % | 0,005 % | 18 ms | 1515 | 0 |
| Calc | `k-calc-export.xlsx` (2 Blätter, Diagramm, 5 Formen, bedingte Formatierung) | 2,47 MB | 2,39 MB | 2,39 MB | 0,06 % | 0,003 % | 18 ms | 1606 | 0 |
| Slides | ohne | 2,33 MB | 2,33 MB | 2,33 MB | 0,03 % | 0,002 % | 10 ms | 1147 | 0 |
| Slides | `k-slides-export.pptx` (3 Folien, Übergang, 3 Animationen, Bild, Formen) | 2,44 MB | 2,37 MB | 2,37 MB | 0,05 % | 0,002 % | 15 ms | 1190 | 0 |

**Ergebnis:** Der Speicher bleibt in allen sechs Fällen konstant (zwischen 30 s und 40 s ändert sich 0 Byte),
die CPU-Last liegt bei 0,03–0,15 % eines Kerns, `ScriptDuration` ist überall 0 ms, keine Konsolenfehler. Die
DOM-Knoten sind gegenüber L um 6–28 gestiegen (neue Leisten/Knöpfe). Rohwerte: `docs/m-messung/m-leerlauf.json`
(Skript `docs/m-messung/m_idle.py`).

### 16.2 Proben (lokal und auf der Vorschau)

| Probe | Prüfungen | Fehler | Inhalt |
|---|---|---|---|
| Writer-M (`docs/m-messung/m_probe.py`) | 19 | 0 | Registerkarten „Zeichnen“, „Format übertragen“, „Hilfe“ (10 Register insgesamt), Formen einfügen (Rechteck, Ellipse, Linie, Pfeil), Farben, Liste, Löschen, Rückgängig; Hilfe-Kürzel und Sonderzeichen einfügen; Format übertragen (Quelle → Pinsel → Ziel, aktiver Knopf, Esc bricht ab, Tabwechsel beendet, Rückgängig); Seitenanpassung 1280 px (Seite ~794 px, Zoom 1), 480 px (Zoom 0,50, Seite 396 px, Lineal sichtbar), 320 px (Zoom 0,30), „Seitenbreite“ = 100 %, Lineal folgt |
| Calc-M (`docs/m-messung/m_probe.py`) | 30 | 0 | Menüband „Sortieren und Filtern“ (A↓Z, Z↓A, Autofilter), Format übertragen (aktiv, Zielbereich, Esc, Rückgängig), Autofilter (▾-Knöpfe in 5 Kopfzellen, Häkchen-Liste mit Werten, Abwahl blendet 4 Zeilen aus, Kopf bleibt, Statusmeldung, Pfeiltaste überspringt ausgeblendete Zeilen, „Filter löschen“, Ein/Aus über den Menüband-Knopf, „Filter entfernen“ in der Liste), bedingte Formatierung: Formel `REST($A4;2)=1`, Datenbalken `#5b9bd5`, Symbolsatz mit Schwellen, Export (.xlsx mit `formula`, `dataBar`, `iconSet`), Neu-Import (alle drei Arten und Farben wieder da) |
| Slides-M (`docs/m-messung/m_probe.py`) | 21 | 0 | Knopf „Suchen und Ersetzen“ im Start-Register, Strg+H / Strg+F / Esc, Leiste mit Trefferanzeige, Enter vor / Umschalt+Enter zurück, Treffer auf der Folie gelb markiert (CSS-Highlight), Suche über alle Folien (Wechsel zur Trefferfolie), Groß/Klein, Ersetzen einzeln (2 Treffer), Strg+Z in Schritten, Alle ersetzen (2 Ersetzungen, Rückgängig), Seitenleiste bei 700 px und 480 px als Überlagerung über der Bühne (Chevron sichtbar, 236 px breit, oben/unten bündig, auf- und zuklappbar), Bühne ohne Überlauf |
| Gesamtprobe A–M (`docs/m-messung/m_gesamt.py`) | 18 | 0 | je Programm: neu anlegen, bearbeiten, exportieren (Datei mit unabhängiger Bibliothek gelesen: python-docx, openpyxl, python-pptx), Druckvorschau öffnen, „Drucken“ ruft `window.print` genau 1×, PDF mit Inhalt, Vorschau schließen; Startseite → „Neu“ (leer), Datei neu öffnen (Inhalt, Form, Formel, bedingte Formatierung, Folien, Texte wieder da); Slides: F5-Präsentation (Folie 1/2, Pfeil blättert, Esc beendet) vor und nach dem Neu-Öffnen; Startseite mit 3 Karten, kein Überlauf, keine fremden Marken |
| Writer-L, Calc-L, Slides-L, Breiten-L, Tastatur-L (`docs/l-messung/`) | 21 / 21 / 24 / 20 / 19 | 0 | unverändert grün auf dem M-Build (Writer-Start bei 1280 px wieder fit-0, Calc/Slides fit-1) |
| Alltagstest K unverändert (`docs/k-messung/k_writer.py`, `k_calc.py`, `k_slides.py`) | 38 / 57 / 57 | 0 | Import, Bearbeiten, Speichern, Druckvorschau = PDF, Neu öffnen – erneut grün auf dem M-Build |
| Tastatur K unverändert (`docs/k-messung/k_keys.py`) | 26 | 0 | Writer 9, Calc 8, Slides 9 |

`cargo test -q -p strudel-core`: **94 Tests, 0 Fehler**. Neu in Runde M: `shift_refs_moves_relative_references_only`,
`expression_rule_evaluates_formula_per_row` und `hidden_rows_collapse_height_and_are_not_saved` (`calc.rs`),
`expression_databar_iconset_rules_roundtrip` (`xlsx.rs`).

Auf der Vorschau (Deploy `so-deploy-20261224-m1`) liefen `m_probe.py` (70), `m_gesamt.py` (18), `l_probe.py` (86)
und `l_keys.py` (19) mit 0 Fehlern; die K-Proben liefen lokal auf demselben Build (gleiche Prüfsumme). Das
Fehlerprotokoll (`pageerror`, `console.error`) blieb leer.

### 16.3 Verhalten der neuen Funktionen

- **Writer-Anpassung:** `fit = ((Fensterbreite − 84) / 794).clamp(0,24, 1,0)`; Seite (`.w-page-wrap`) und Lineal
  (`.w-ruler`, Breite wie Seite) werden mit `Zoom × fit` dargestellt, das senkrechte Lineal mit demselben Faktor.
  Bei 1280 px ist fit = 1 (Seite 794 px, Zoom 100 %), 800 px → 0,90, 640 px → 0,70, 480 px → 0,50, 320 px → 0,30.
  Der Regler setzt den Grundzoom; „Seitenbreite“ setzt Zoom 1,0 (Seite wieder 794 px).
- **Autofilter:** ausgeblendete Zeilen stehen in `Sheet.hidden_rows` (`#[serde(skip)]`), `row_height` liefert 0,
  die Zellendarstellung überspringt sie, `row_at_y`/Pfeiltasten ebenso; Kopfzeile bleibt. Der Filter ist reine
  Anzeige und wird weder gespeichert noch exportiert (wie in der Statusmeldung genannt).
- **Bedingte Formatierung:** Formel-Regeln werden je Zelle mit verschobenen Bezügen ausgewertet (ein Fehler in
  der Formel = Regel trifft nicht zu, kein Absturz); Datenbalken skalieren auf den kleinsten/größten Wert des
  Bereichs; Symbolsatz teilt nach Schwellen in Prozent in ▲ / ● / ▼ (Vorgabe 0/33/67). Export: `<formula>` ohne
  „=“ + `dxf`, `<dataBar>` mit `<cfvo min/max>` und `<color RGB>`, `<iconSet iconSet="3TrafficLights1">` mit
  Prozent-Schwellen; Import liest alle drei zurück.
- **Slides-Suche:** Treffer werden über die CSS-Custom-Highlight-API (`::highlight(so-find)`) auf der aktiven
  Folie markiert; die Suche läuft über alle Folien und Textobjekte, Ersetzen springt zur Trefferfolie; jede
  Ersetzung ist ein eigener Rückgängig-Schritt.

### 16.4 Gefundene und behobene Fehler (Runde M)

| Nr. | Fehler | Ursache | Behebung |
|---|---|---|---|
| M1 | Der ▾-Knopf des Autofilters in der Kopfzelle öffnete die Häkchen-Liste nie | Beim Drücken wählte die Zelllogik erst die Zelle und zeichnete das Raster neu; der Knopf verschwand zwischen Drücken und Loslassen, der Klick kam nicht mehr an (nur ein synthetischer Klick funktionierte) | `on_cell_mousedown` lässt Klicks auf `.calc-flt-btn` an der Zellauswahl vorbei; Knopf bleibt bis zum Klick im DOM |
| M2 | Writer-Menüband bei 1280 px rutschte durch einen zusätzlichen Pinsel-Knopf in der Start-Gruppe „Zwischenablage“ in die fit-1-Stufe (Inhalt 1309 px > 1280 px) | Start-Gruppe wurde um 17 px breiter | Zusatz-Knopf entfernt; „Format übertragen“ ist das eigene Register (Tab) und überall erreichbar |
| M3 | Neuer Core-Test `shift_refs_moves_relative_references_only` schlug fehl | Erwartung im Test war falsch („B4“ mit Spaltenversatz −1 ergibt „A4“, nicht „#BEZUG!“) | Erwartung korrigiert und um zwei echte `#BEZUG!`-Fälle ergänzt; der Code war richtig |

Proben-Erwartungen (keine Produktfehler): Seite bei 1280 px ist 794 px breit (nicht 816), das senkrechte Lineal
ist bei 480 px 10 px breit (Zoom 0,5), jede Slides-Ersetzung ist ein eigener Rückgängig-Schritt, und Formen im
`.pptx` werden über `prst="rect"` im XML geprüft (python-pptx meldet auch Formen mit leerem Textrahmen als
`has_text_frame`).

### 16.5 Tastatur (Runde M)

Zusätzlich zu 14.4 und 15.5 (weiterhin gültig, 26 + 19 Prüfungen grün):

| Kürzel | Wo | Wirkung |
|---|---|---|
| Esc | Writer, Calc | „Format übertragen“ abbrechen (Pinsel aus, Hinweis in der Statuszeile) |
| Esc | Calc | Häkchen-Liste des Autofilters schließen |
| Strg+H, Strg+F | Slides | „Suchen und Ersetzen“ öffnen (Leiste mit Fokus im Suchfeld) |
| Enter / Umschalt+Enter im Suchfeld | Slides | nächster / vorheriger Treffer über alle Folien |
| Esc im Suchfeld / auf ✕ | Slides | Leiste schließen, Markierung entfernen |
| Strg+S, Strg+O, Strg+H, Strg+F im Suchfeld | Slides | wirken auch bei Fokus im Suchfeld |

### 16.6 Optik und Screenshots

Bewertung und ehrliche Lückenliste (Aufwand klein/mittel/groß) in `docs/OPTIK.md` (Runde M). Bilder (lokal
aufgenommen, gleicher Build wie die Vorschau): `shots/m-writer-draw.png`, `shots/m-writer-painter.png`,
`shots/m-writer-help.png`, `shots/m-writer-480.png`, `shots/m-writer-320.png`, `shots/m-calc-filter.png`,
`shots/m-calc-filtered.png`, `shots/m-calc-cf-dialog.png`, `shots/m-calc-cf-rules.png`, `shots/m-calc-reimport.png`,
`shots/m-slides-find.png`, `shots/m-slides-700-sidebar.png`, `shots/m-slides-480-sidebar.png` sowie aus der
Gesamtprobe `shots/m-gesamt-{writer-print,calc-reopen,calc-print,slides-present,slides-print,slides-reopen}.png`.
Skripte und Rohwerte: `docs/m-messung/`.

## 17. Runde N: Schnellzugriff, Calc-Suche/Blätter/Datenbalken/Sticky, Writer-Bild-Werkzeuge (24.12.2026)

Gemessen am lokalen Build vom 24.12.2026 (WebAssembly 1.351.253 B, JavaScript-Brücke 50.436 B, Stylesheet
72.429 B; Vorschau-Deploy `so-deploy-20261224-n1`, 02:55 UTC, `published: true`, WebAssembly, JavaScript-Brücke
und Stylesheet der Vorschau md5-gleich mit dem lokalen Build). Browser: Chromium über Playwright, Fenster
1280 × 800, ein Kern. Paketgrößen und Zuwachs stehen in Abschnitt 1.

### 17.1 Leerlauf-Messung (30 s nichts tun)

Aufbau wie in 15.1/16.1 (neuer Kontext → Startseite → Programm → ggf. Datei importieren → 2 s warten → CDP
`Performance.enable` → 30 s keine Eingabe → 10 s Kontrolle).

| Programm | Datei | Heap nach 2 s | nach 30 s | nach +10 s | CPU in 30 s | CPU im 10-s-Fenster | Hauptthread in 30 s | DOM-Knoten | Fehler |
|---|---|---|---|---|---|---|---|---|---|
| Writer | ohne | 2,26 MB | 2,26 MB | 2,26 MB | 0,15 % | 0,10 % | 44 ms | 1077 | 0 |
| Writer | `Projektbericht 2026.docx` (5 Seiten, 2 Spalten, Tabelle, Bild, Textfeld, Form) | 2,40 MB | 2,31 MB | 2,31 MB | 0,18 % | 0,11 % | 55 ms | 1220 | 0 |
| Calc | ohne | 2,24 MB | 2,24 MB | 2,24 MB | 0,06 % | 0,007 % | 19 ms | 1556 | 0 |
| Calc | `k-calc-export.xlsx` (2 Blätter, Diagramm, 5 Formen, bedingte Formatierung) | 2,39 MB | 2,28 MB | 2,28 MB | 0,11 % | 0,004 % | 33 ms | 1647 | 0 |
| Slides | ohne | 2,22 MB | 2,22 MB | 2,22 MB | 0,04 % | 0,005 % | 13 ms | 1173 | 0 |
| Slides | `k-slides-export.pptx` (3 Folien, Übergang, 3 Animationen, Bild, Formen) | 2,33 MB | 2,26 MB | 2,26 MB | 0,06 % | 0,005 % | 18 ms | 1216 | 0 |

**Ergebnis:** Der Speicher bleibt in allen sechs Fällen konstant (zwischen 30 s und 40 s ändert sich 0 Byte),
die CPU-Last liegt bei 0,04–0,18 % eines Kerns, `ScriptDuration` ist überall 0 ms, keine Konsolenfehler. Die
DOM-Knoten sind gegenüber M um 26–41 gestiegen (Schnellzugriff, Blatt-Navigation, Suchleiste, Bild-Register).
Rohwerte: `docs/n-messung/n-leerlauf.json` (Skript `docs/n-messung/m_idle.py`).

### 17.2 Proben (lokal und auf der Vorschau)

| Probe | Prüfungen | Fehler | Inhalt |
|---|---|---|---|
| **Neu: N-Probe** (`docs/n-messung/n_probe.py`) | 62 | 0 | **Schnellzugriff (15):** in Writer, Calc und Slides je 4 Knöpfe in der Titelleiste mit Symbol und Tooltip, Drucken öffnet Vorschau (Esc schließt), Speichern lädt `.docx/.xlsx/.pptx`, Rückgängig/Wiederholen wirkt (Form in Writer/Slides, Fett in Calc). **Calc-Suche (12):** Knopf im Start-Register, Strg+H und Strg+F öffnen mit Schreibzeiger im Suchfeld; 5 Treffer auf 2 Blättern (Text und Formel), gelbe Umrandung; Enter springt A1 → B1 → A3 → aufs andere Blatt; Groß/Klein; Ersetzen einzeln (4 verbleibend); Alle ersetzen (4 Ersetzungen auf 2 Blättern, Formel und Text); Strg+Z stellt alles wieder her; Esc schließt und entfernt die Markierung. **Blätter (11):** drei Blätter, 4 Navigationsknöpfe (erstes/voriges/nächstes/letztes), Rechtsklick-Menü mit Umbenennen/Duplizieren/Löschen/Ausblenden, Duplizieren legt „Zweitblatt (2)“ dahinter an, Umbenennen, Ausblenden (Register weg, „… 1“, nächstes Blatt aktiv), Kontextmenü bietet Einblenden, `.xlsx` mit `state="hidden"` für das ausgeblendete Blatt, „… 1“ blendet wieder ein, Löschen mit Rückfrage. **Datenbalken + Sticky-Painter (5):** Farbverlauf mit zwei Farbstopps (Start `#5b9bd5`, heller werdend, Balken wächst mit dem Wert); Doppelklick auf den Pinsel hält „Format übertragen“ aktiv (E8 und E9 werden fett, Knopf bleibt markiert), Esc beendet (E10 bleibt unformatiert), Einzelklick endet weiterhin nach einem Ziel. **Writer-Bild (19):** Einfügen markiert das Bild (8 Griffe, Kontextregister „Bild“), Register mit 9 Feldern, Zuschnitt über Felder 10/20/5/8 % (Clip 70 % × 87 %, Bild verschoben), „Zuschnitt 0“, Ziehen am Griff rechts und unten (Clip wird um 40 bzw. 30 px schmaler, Strg+Z nimmt den Zug zurück), Größe skaliert im Seitenverhältnis (240 → 180, 90 → 120, 280 → 210), Position X 30/Y 12, Umbruch Quadrat links/rechts, Hinter/Vor dem Text, zurück auf Im Text; `.docx` mit `<a:srcRect l="10000" t="5000" r="20000" b="8000"/>`, `cx="2667000" cy="2000250"`, `<wp:anchor>` mit `wrapSquare wrapText="right"` und `posOffset` 285750/114300; Reimport: Bild mit Zuschnitt, Größe, Umbruch und allen Feldwerten (10/20/5/8, 280×210, X 30, Y 12, Quadrat links); Esc hebt die Markierung auf; „Bild löschen“ und Strg+Z |
| Writer-M, Calc-M, Slides-M (`docs/n-messung/m_probe.py`) | 19 / 30 / 21 | 0 | wie in 16.2; einzige Anpassung: die Datenbalken-Prüfung erwartet jetzt den Farbverlauf (zwei Stopps, Start `#5b9bd5`, heller werdend) statt einer einzigen Farbe – keine Abschwächung, sondern die gewollte N-Optik |
| Gesamtprobe A–M (`docs/n-messung/m_gesamt.py`) | 18 | 0 | unverändert grün auf dem N-Build |
| Writer-L, Calc-L, Slides-L, Breiten-L, Tastatur-L (`docs/l-messung/`) | 21 / 21 / 24 / 20 / 19 | 0 | unverändert grün auf dem N-Build |
| Alltagstest K (`docs/k-messung/k_writer.py`, `k_calc.py`, `k_slides.py`) | 38 / 57 / 57 | 0 | unverändert grün auf dem N-Build |
| Tastatur K (`docs/k-messung/k_keys.py`) | 26 | 0 | Writer 9, Calc 8, Slides 9 |

`cargo test -q -p strudel-core`: **94 Tests, 0 Fehler** (unverändert; die neuen Wege sind über die N-Probe
inklusive `.xlsx`-Export (`state="hidden"`) und `.docx`-Export/Reimport (`srcRect`, `wp:anchor`, `wrapSquare`)
geprüft).

Auf der Vorschau (Deploy `so-deploy-20261224-n1`) liefen `n_probe.py` (62), `m_probe.py` (70), `m_gesamt.py` (18),
`l_probe.py` (86) und `l_keys.py` (19) mit 0 Fehlern; die K-Proben liefen lokal auf demselben Build (gleiche
Prüfsumme). Das Fehlerprotokoll (`pageerror`, `console.error`) blieb leer.

### 17.3 Verhalten der neuen Funktionen

- **Schnellzugriff:** `topbar_html` hängt in allen drei Programmen `.tb-quick` mit `{programm}:save`, `{programm}:undo`,
  `{programm}:redo` und `file:print` ein (Symbole `save`, `undo`, `redo`, `print`, Tooltip mit Kürzel); unter
  640 px wird die Leiste ausgeblendet, damit der Dateiname lesbar bleibt.
- **Calc Suchen und Ersetzen:** Treffer sind alle Zellen **aller** Blätter, deren roher `cell.input` (Text oder
  Formeltext) den Suchtext enthält; Groß/Klein ist umschaltbar. Die aktive Zelle zeigt `.find-hit` (gelber
  Innenrahmen + gelber Schleier) und `.find-cur` (kräftiger). Enter/Umschalt+Enter springt vor/zurück und wechselt
  dabei das Blatt; „Ersetzen“ ersetzt das erste Vorkommen in der Zelle (Rohtext, Bezüge bleiben unverändert) und
  springt weiter; „Alle ersetzen“ arbeitet je Zelle mehrfach (alle Vorkommen) über alle Blätter und legt je Blatt
  einen Rückgängig-Schritt an. Esc schließt die Leiste und entfernt die Markierung; Strg+H und Strg+F öffnen sie,
  der Knopf „Suchen und Ersetzen“ sitzt im Start-Register.
- **Blätter:** `Sheet.hidden` (serde-Default, nicht gespeichert wenn false); die Blattleiste zeigt ◀◀ ◀ ▶ ▶▶
  (nur sichtbare Blätter), Rechtsklick auf ein Register öffnet das Blatt-Menü (Umbenennen, Duplizieren, Löschen,
  Ausblenden, Ausgeblendete einblenden, Neues Blatt) und aktiviert das angeklickte Blatt. Duplizieren fügt die
  Kopie direkt dahinter ein („Name (2)“, ohne ausgeblendete Zeilen); Ausblenden blendet das aktive Blatt aus
  (mindestens eines bleibt sichtbar) und wechselt zum nächsten sichtbaren; ein gelber Knopf „… n“ blendet alle
  wieder ein. `.xlsx`-Export schreibt `state="hidden"`, Import liest es, Druck überspringt ausgeblendete Blätter.
- **Datenbalken:** `linear-gradient(90deg, Farbe 0%, hellere Stufe 62 % 100%)` statt einfarbig; Länge wie bisher
  proportional zum Wert zwischen Minimum und Maximum des Bereichs.
- **Format übertragen (Calc):** Ein Doppelklick auf `#calc-painter-btn` setzt `painter_sticky`; `apply_painter`
  lässt den Pinsel dann aktiv (Knopf markiert, Status „Format übertragen (aktiv – Esc beendet)“). Esc beendet mit
  eigener Meldung; ein Einzelklick endet wie bisher nach einem Ziel, ein Tabwechsel setzt beides zurück.
- **Writer-Bild:** `Run` trägt `image_h`, `crop` (Bruchteil links/oben/rechts/unten), `wrap` (`inline`,
  `squareLeft`, `squareRight`, `behind`, `front`) und `pos`; alle Werte stehen als `data-*` am Bild und überstehen
  Tippen im Absatz. Ein Klick auf ein Bild markiert es (`img_sel`, blaue Umrandung, 8 Griffe `.w-crop-h`),
  das Kontextregister „Bild“ erscheint neben den Registern; Esc oder ein Klick in den Text heben es auf. Ziehen
  an einem Griff ändert den Zuschnitt live (Summe je Achse höchstens 92 %), die Felder Links/Rechts/Oben/Unten
  (Prozent), Breite/Höhe (Pixel, Seitenverhältnis bleibt), X/Y (Pixel) und der Umbruch-Select wirken sofort;
  jeder Schritt ist rückgängig. `.docx`: `a:srcRect` (1/1000 %), `cy`/`cx` aus Höhe/Breite, `<wp:anchor>` mit
  `wrapSquare` (`wrapText="right"` links, `"left"` rechts) bzw. `wrapNone`/`behindDoc` (hinter/vor dem Text),
  `positionH/V relativeFrom="column"/"paragraph"` mit `posOffset`; Import liest `cy`, `srcRect` und Anker zurück.
  Einschränkung: bei „Quadrat rechts“ wird der X-Versatz beim Reimport auf 0 gesetzt (im `posOffset` steckt die
  Satzspiegelbreite); der Textfluss um ein verankertes Bild wird in der Seitenansicht angenähert, weil die Seite
  weiterhin nach Absatzhöhen umbricht.

### 17.4 Gefundene und behobene Fehler (Runde N)

| Nr. | Fehler | Ursache | Behebung |
|---|---|---|---|
| N1 | Rechtsklick auf ein Blattregister aktivierte immer das erste Blatt; Duplizieren, Umbenennen, Löschen und Ausblenden trafen das falsche Blatt | Im Markup der Register fehlte das schließende Anführungszeichen nach `class="sheet-tab{}` – `data-sheet` und weitere Attribute landeten im `class`-Attribut, `data-sheet` fehlte | Anführungszeichen ergänzt (`class="sheet-tab{}" data-sheet="…"`); Rechtsklick-menü trifft jetzt das angeklickte Blatt |
| N2 | Writer-Register „Bild“: das Umbruch-Auswahlfeld zeigte immer „Im Text“ und speicherte scheinbar „inline“ | Im `<option>`-Markup fehlte das `>` nach `value="…"` samt `selected`; die Optionstexte wurden zu Attributen, nur der erste Wert blieb gültig | `>` ergänzt; die Auswahl zeigt und übernimmt den tatsächlichen Umbruch |
| N3 | `.docx`-Reimport verlor bei „Quadrat links“ den X-Versatz (X wurde 0) | Import setzte den X-Versatz für alle Quadrat-Umbrüche auf 0 (wegen „Quadrat rechts“) | Import übernimmt `posOffset` X jetzt direkt; nur „Quadrat rechts“ bleibt 0 |
| N4 | Calc: Esc beim einmaligen „Format übertragen“ meldete „beendet“ statt „abgebrochen“ (M-Probe schlug fehl) | Esc rief den allgemeinen Umschalter | Eigener Abbruchzweig: „Format übertragen abgebrochen.“ beim Einzelmodus, „… mit Esc aufgehoben“ beim dauerhaften Modus |

Proben-Erwartungen (keine Produktfehler): Die M-Prüfung des Datenbalkens erwartet jetzt den Farbverlauf; in der
neuen N-Probe waren eigene Zählfehler zu korrigieren (5 Treffer statt 4 auf den Testdaten, drei Rückgängig-Schritte
für Einzel-Ersetzen plus zwei Blatt-Schritte, `left:30.0px` im Stil).

### 17.5 Tastatur (Runde N)

Zusätzlich zu 14.4, 15.5 und 16.5 (weiterhin gültig, 26 + 19 Prüfungen grün):

| Kürzel / Eingabe | Wo | Wirkung |
|---|---|---|
| Strg+H, Strg+F | Calc | „Suchen und Ersetzen“ über alle Blätter öffnen (Schreibzeiger im Suchfeld) |
| Enter / Umschalt+Enter im Suchfeld | Calc | nächster / vorheriger Treffer, bei Bedarf Blattwechsel |
| Esc | Calc | Suchleiste schließen und Markierung entfernen; dauerhaftes „Format übertragen“ beenden |
| Esc | Writer | Bildmarkierung, Griffe und Register „Bild“ aufheben |
| Doppelklick auf den Pinsel | Calc | „Format übertragen“ bleibt bis Esc aktiv |
| Rechtsklick auf ein Blattregister | Calc | Blatt-Menü (Umbenennen, Duplizieren, Löschen, Ausblenden …) |

### 17.6 Optik und Screenshots

Bewertung und ehrliche Lückenliste (Aufwand klein/mittel/groß) in `docs/OPTIK.md` (Runde N). Bilder (lokal
aufgenommen, gleicher Build wie die Vorschau): `shots/n-schnellzugriff-writer.png`, `shots/n-calc-suche.png`,
`shots/n-calc-blattnav.png`, `shots/n-calc-blattmenu.png`, `shots/n-calc-blatt-ausgeblendet.png`,
`shots/n-calc-datenbalken.png`, `shots/n-calc-painter-sticky.png`, `shots/n-writer-bild-markiert.png`,
`shots/n-writer-bild-register.png`, `shots/n-writer-bild-zug.png`, `shots/n-writer-bild-zuschnitt.png`,
`shots/n-writer-bild-umbruch.png`, `shots/n-writer-bild-reimport.png`. Skripte und Rohwerte: `docs/n-messung/`.
