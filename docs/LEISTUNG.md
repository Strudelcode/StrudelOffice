# Leistungsmessung StrudelOffice

Alle Werte wurden am 23./24.12.2026 an der veröffentlichten Vorschau
https://strudeloffice-2lqdr6-preview.freebuff.site gemessen. Runde J (Diagramme, bedingte Formatierungen, Formen, Übergänge, Textfelder/Spalten, unbekannte Funktionen) hat die
Abschnitte 1, 11 und 13 aktualisiert; Runde K (§14), Runde L (§15), Runde M (§16) und Runde N (§17) bringen je einen eigenen
Abschnitt mit Paketgrößen, Leerlauf, Proben, Tastatur und Screenshots; Runde O1a (§18) ergänzt das Writer-Kontextregister „Tabelle“, Runde O1b (§19) erhält den X-Versatz bei Umbruch „Quadrat rechts“ und behebt den Seitenumbruch mit umflossenen Bildern, Runde O2a (§20) lässt den Text bei „Quadrat links“, „Quadrat rechts“ und „Eng“ neben dem Bild laufen, Runde O2b (§21) prüft die einstellbaren Grenzen für Datenbalken und „Alle abwählen“ im Autofilter, Runde O2c (§22) behebt beim Aufteilen „Text in Spalten“ den offen bleibenden Dialog, Runde O5 (§27) ergänzt Handzettel und Notizen in Slides, Runde O6 (§28) die Animations-Zeitachse, Runde O7 (§29) bearbeitbare Diagramme in Calc, Runde O8 (§30) das Satzspiegel-Layout mit „Seite einrichten“ in Writer und Runde O9 (§31) Pivot-Tabellen in Calc und Runde O10 (§32) die Gesamtprobe über Writer, Calc und Slides samt Leerlaufmessung und Korrektur der Pivot-Hinweistexte, Runde P1 (§33) holt die offenen Punkte nach (PDF-Druck über den Browser, vollständiger Animationsablauf, Pivot-Rechenarten und Fall ohne Spaltenfeld, Datei-Rundlauf der O10-Ergebnisse, Diagramm unter dem markierten Bereich) und behebt die dabei gefundenen kleinen Fehler, Runde P2 (§34) ergänzt Fußnoten und ein Inhaltsverzeichnis im Writer samt echtem `.docx`-Rundlauf, Runde P3 (§35) Kommentare (Randnotizen) mit Antworten, Erledigt-Zustand und echtem `.docx`-Rundlauf; Abschnitt 1 nennt die Paketgrößen der aktuellen Runde P3.
Abschnitt 2 stammt aus Runde H, die Abschnitte 3–9 aus den Runden F2 und G und wurden seither nicht neu gemessen
(an Raster, Menüband, Druck und Import hat sich nichts Wesentliches geändert).
Browser: Chromium über Playwright, Fenster 1024 × 720 (Ladezeit) bzw. 1280 × 800 (Import, Export). Die Zahlen schwanken je
nach Netz und Gerät um einige Prozent.

## 1. Paketgrößen

| Teil | Größe |
|---|---|
| `pkg/strudel_web_bg.wasm` (Rust, Release, LTO, `opt-level = "s"`, danach `wasm-opt -Os`) | 1.665.207 B = **1.626 KB** (gzip 646.167 B = 631 KB) |
| `pkg/strudel_web.js` (wasm-bindgen-Brücke) | 51.434 B = **50 KB** (gzip 9.106 B) |
| `web/styles.css` | 98.245 B = **96 KB** (gzip 19.660 B) |
| `web/index.html` | 1.789 B (komprimiert 828 B) |
| `web/assets/logo.svg` | 2.414 B (komprimiert 1.084 B) |
| `pkg/build-info.js` | 84 B (komprimiert 103 B) |
| **Summe erster Aufruf (ohne Kompression)** | **ca. 1,73 MB** |
| **Summe erster Aufruf (komprimiert übertragen)** | **ca. 661 KB** |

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

Runde O1a: wasm 1.398.311 B (gzip 545.266 B), js 51.040 B, css 75.251 B. Gegenüber N sind das +47.058 B roh (+3,5 %)
bzw. +19.744 B gzip (+3,8 %) im wasm, +604 B js und +2.822 B css (+517 B gzip). Der Zuwachs kommt aus dem
Writer-Kontextregister „Tabelle“ (verbundene Zellen, Rahmenarten, wiederholte Kopfzeile in `writer.rs`, Export/Import
in `docx.rs`, Bedienoberfläche in `writer_ui.rs`); ohne neue Abhängigkeiten.

Runde O1b: wasm 1.398.569 B (gzip 545.290 B), js 51.040 B, css 75.251 B. Gegenüber O1a sind das +258 B roh
(+24 B gzip) im wasm, js und css sind unverändert. Der Zuwachs kommt aus dem Rückrechnen des X-Versatzes bei
„Quadrat rechts“ und der Korrektur des Seitenumbruchs mit umflossenen Bildern in `writer.rs`; ohne neue
Abhängigkeiten.

Runde O2a: wasm 1.401.749 B (gzip 546.834 B), js 51.040 B, css 75.384 B. Gegenüber O1b sind das +3.180 B roh
(+1.544 B gzip) im wasm, js unverändert, css +133 B roh (+32 B gzip). Der Zuwachs kommt aus der Float-Platzierung
und der Absatzhöhe mit Bildern in `writer.rs`, dem Umbruch „Eng“ (Export/Import plus Tests) in `docx.rs`, dem
Bild-Register in `writer_ui.rs` und den Float-Regeln in `styles.css`; ohne neue Abhängigkeiten.

Runde O2b: wasm 1.401.749 B (gzip 546.834 B), js 51.040 B, css 75.384 B – unverändert gegenüber O2a.
Die beiden Punkte (einstellbare Datenbalken-Grenzen, „Alle abwählen“ im Autofilter) waren im Quelltext bereits
enthalten; in O2b wurden sie im Browser und im `.xlsx`-Rundlauf geprüft und durch zwei neue Core-Tests
abgesichert (`calc.rs`, `xlsx.rs`). Kein neuer Produktcode, keine neuen Abhängigkeiten.

Runde O2c: wasm 1.401.754 B (gzip 546.838 B), js 51.040 B, css 75.384 B. Gegenüber O2b sind das +5 B roh
(+4 B gzip) im wasm, js und css sind unverändert. Der Zuwachs kommt aus dem Schließen des Dialogs „Text in Spalten“
nach dem Aufteilen in `calc_ui.rs`; ohne neue Abhängigkeiten.

Runde O3a: wasm 1.414.743 B (gzip 552.938 B), js 51.040 B, css 76.631 B. Gegenüber O2c sind das +12.989 B roh
(+6.100 B gzip) im wasm, js unverändert, css +1.247 B roh. Der Zuwachs kommt aus dem Register „Sendungen“ mit
der Empfängerliste in `writer_ui.rs` (Dialog, Speichern in `localStorage`, Aktionen `rc:*`), dem Kern-Typ
`Recipient` samt Beispielzeilen in `writer.rs` und den Tabellen-Regeln in `styles.css`; ohne neue Abhängigkeiten.

Runde O3b: wasm 1.417.375 B (gzip 554.966 B), js 51.040 B, css 77.254 B. Gegenüber O3a sind das +2.632 B roh
(+2.028 B gzip) im wasm, js unverändert, css +623 B roh. Der Zuwachs kommt aus „Platzhalter einfügen“ im Register
„Sendungen“ (`writer_ui.rs`: Knopf, Auswahlfenster, Einsetzen an der Cursorstelle über das Modell, `rc:ph:*`),
`MERGE_FIELDS`/`placeholder_text` in `writer.rs` und den Regeln für die Auswahl in `styles.css`; ohne neue
Abhängigkeiten.

Runde O3c: wasm 1.425.733 B (gzip 557.602 B), js 51.040 B, css 77.948 B. Gegenüber O3b sind das +8.358 B roh
(+2.636 B gzip) im wasm, js unverändert, css +694 B roh. Der Zuwachs kommt aus „Seriendruck fertig stellen“ und
„Drucken“ (`writer.rs`: `replace_merge_fields`, `Document::fill_merge_fields`; `writer_ui.rs`: `merge_docs`,
`merge_finish`, Blätterleiste, `rc:finish|prev|next|exit|print`; `print_ui.rs`: alle Empfängerdokumente in der
Druckvorschau; `styles.css`: `.w-merge-bar`, `.pr-merge-head`); ohne neue Abhängigkeiten.

Runde O4: wasm 1.451.907 B (gzip 567.143 B), js 51.040 B, css 79.462 B. Gegenüber O3c sind das +26.174 B roh
(+9.541 B gzip) im wasm, js unverändert, css +1.514 B roh. Der Zuwachs kommt aus dem Folienmaster in Slides
(`slides.rs`: `SlideMaster`, `apply_master`, `reset_master`, eigene Formatierungsflags `own_font`/`own_color`/
`own_rect`; `slides_ui.rs`: Fenster „Folienmaster“, Masterwerte, `on_master_input`, `master_change`; `pptx.rs`:
Master im `slideMaster`-XML mit Hintergrund, Platzhaltern und `txStyles`, Import davon; `styles.css`:
`.sl-master-*`); ohne neue Abhängigkeiten.

Runde O5: wasm 1.460.768 B (gzip 569.562 B), js 51.040 B, css 81.589 B. Gegenüber O4 sind das +8.861 B roh
(+2.419 B gzip) im wasm, js unverändert, css +2.127 B roh. Der Zuwachs kommt aus Handzetteln und Notizseiten in
Slides (`slides_ui.rs`: `print_mode`, `handout_per`, Schalter im Register „Ansicht“, `slide_scaled_html`,
`handout_pages`, `notes_pages`; `print_ui.rs`: Umschalter und Hinweis in der Druckvorschau, `slides_modes`;
`lib.rs`: `print:slides:mode:*` und `pp-handout-n`; `styles.css`: `.pp-modes`, `.pp-mode`, `.pp-sel`,
`.pr-handout`, `.pr-ho-*`, `.pr-notes-*`); Notizfelder (.pptx-Export/Import) waren bereits vorhanden und wurden
unverändert mitgeprüft; ohne neue Abhängigkeiten.

Runde O6: wasm 1.478.176 B (gzip 576.161 B), js 51.040 B, css 85.247 B. Gegenüber O5 sind das +17.408 B roh
(+6.599 B gzip) im wasm, js unverändert, css +3.658 B roh. Der Zuwachs kommt aus der Animations-Zeitachse in
Slides (`slides.rs`: `delay`, Effekte `fade-in`/`fly-down`, neue Bezeichnungen, `animation_schedule`; `pptx.rs`:
Verzögerung und `afterEffect` im `<p:timing>`, Import/Export von `fade-in`/`fly-down`; `slides_ui.rs`: Bereich
„Animation“ mit Zeitachse, `timeline_panel_html`, `playback_objects_html`, `anim_play`/`anim_stop`,
`tl_change`, Ziehen der Balken; `lib.rs`: Mausrouting für die Zeitachse; `styles.css`: `.sl-timeline`,
`.sl-tl-*`, neue Keyframes); ohne neue Abhängigkeiten.

Runde O7: wasm 1.506.969 B (gzip 587.543 B), js 51.040 B, css 88.560 B. Gegenüber O6 sind das +28.793 B roh
(+11.382 B gzip) im wasm, js unverändert, css +3.313 B roh. Der Zuwachs kommt aus den bearbeitbaren Diagrammen in
Calc (`calc.rs`: `Chart` mit `x_title`, `y_title`, `show_legend`, `show_labels`, `CHART_KINDS`; `xlsx.rs`:
Import/Export fuer Säulen, Linien und Kreis, Achsentitel, Legende, Datenbeschriftungen, Tests
`tests_charts_edit`; `calc_ui.rs`: Diagrammfelder im Blattinhalt mit SVG für drei Arten, Panel
„Diagramm bearbeiten“, Doppelklick, Ziehen/Größe, `ChartDrag`, `on_chart_*`; `lib.rs`: Mausrouting; `styles.css`:
`.calc-chart-*`, `.calc-cp-*`); ohne neue Abhängigkeiten.

Runde O8: wasm 1.518.598 B (gzip 591.234 B), js 51.040 B, css 90.609 B. Gegenüber O7 sind das +11.629 B roh
(+3.691 B gzip) im wasm, js unverändert, css +2.049 B roh. Der Zuwachs kommt aus dem Satzspiegel-Layout in Writer
(`writer.rs`: `PageSetup` mit `gutter`, `mirror`, `header_dist`, `footer_dist`, `CM`, `a5()`, `standard()`,
`usable_width()`, `side_margins()`; `docx.rs`: `w:pgMar` mit `header`/`footer`/`gutter`, `<w:mirrorMargins/>` in
`settings.xml`, Import beider Teile, Test `tests_page_setup`; `writer_ui.rs`: Fenster „Seite einrichten“,
`page_setup_change`, Seitenränder und Randflächen pro Seite, Lineal-Bänder, Kopf-/Fußzeilenabstand; `lib.rs`:
Dialog in `#modal-root`; `styles.css`: `.w-mg*`, `.w-rband`, `.w-ps-*`); ohne neue Abhängigkeiten.

Runde O9: wasm 1.558.703 B (gzip 606.967 B), js 51.040 B, css 92.217 B. Gegenüber O8 sind das +40.105 B roh
(+15.733 B gzip) im wasm, js unverändert, css +1.608 B roh. Der Zuwachs kommt aus den Pivot-Tabellen in Calc
(`calc.rs`: `PivotSpec`, `PivotResult`, `PIVOT_AGGS`, `pivot_headers`, `pivot_compute`, `pivot_write_sheet`,
`Sheet.pivot`; `xlsx.rs`: optionale Pivot-Verknüpfung als `<extLst><ext><pivot …/></ext></extLst>` im Blatt-XML,
Import, Test `tests_pivot`; `calc_ui.rs`: Dialog „Pivot-Tabelle“, Auswertung, Leiste `calc-pivot-bar` mit
„Aktualisieren“/„Zurück zur Quelle“, `pivot_*`; `lib.rs`: Dialog in `#modal-root` und Tasten; `styles.css`:
`.pv-*`, `.calc-pivot-bar`); ohne neue Abhängigkeiten.

Runde O10: wasm 1.558.954 B (gzip 605.277 B, mit `gzip -9` gemessen), js 51.040 B, css 92.217 B. Gegenüber O9 sind das
+251 B roh im wasm, js und css sind unverändert. Der Zuwachs kommt aus der Einzahl/Mehrzahl-Hilfe `pivot_count` und den
korrigierten Hinweistexten „Pivot-Tabelle erstellt/aktualisiert“ in `calc_ui.rs` („1 Datensatz“ bzw. „5 Datensätze“
statt „5 Datensatz/Datensätze“, „1 Zeile“/„5 Zeilen“, „1 Spalte“/„3 Spalten“); keine neuen Funktionen, keine neuen
Abhängigkeiten.

Runde P1: wasm 1.561.757 B (gzip 606.350 B, mit `gzip -9` gemessen), js 51.040 B, css 92.354 B. Gegenüber O10 sind das
+2.803 B roh (+1.073 B gzip) im wasm, js unverändert und css +137 B roh. Der Zuwachs kommt aus der Diagramm-Platzierung
und dem Diagramm-Druck samt gemeinsamer Druckumrechnung in `calc_ui.rs` und `.pr-chart` in `styles.css`, dem Füllmodus
der Animationsvorschau in `slides_ui.rs` und der Korrektur der Pivot-Ausgabe ohne Spaltenfeld in `calc.rs`; keine
neuen Abhängigkeiten.

Runde P2: wasm 1.604.566 B (gzip 621.857 B), js 51.040 B, css 93.369 B. Gegenüber P1 sind das +42.809 B roh
(+15.507 B gzip) im wasm, js unverändert und css +1.015 B roh (+377 B gzip). Der Zuwachs kommt aus Fußnoten und
Inhaltsverzeichnis in `writer.rs` (Modell, Pagination, Einfügen/Löschen/Aktualisieren), dem echten Word-Export/Import
(`footnotes.xml`, TOC-Feld, Styles) in `docx.rs`, der Bedienschnittstelle in `writer_ui.rs` (Register „Verweise“,
Fußnotenbereich, TOC-Einträge, Undo/Redo) und den Regeln `.w-fn*`/`.w-toc-*` in `styles.css`; keine neuen
Abhängigkeiten.

Quelltext: 34.431 Zeilen Rust (`strudel-core` 16.802, `strudel-web` 17.629; Runde L: 24.779), kein JavaScript-Framework.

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

## 18. Runde O1a: Writer-Kontextregister „Tabelle“ (24.12.2026)

Gebaut und geprüft am 24.12.2026 (WebAssembly 1.398.311 B, JavaScript-Brücke 51.040 B, Stylesheet 75.251 B;
Vorschau-Deploy `so-deploy-20261224-o1c`, 23:17 UTC, `published: true`, WebAssembly, JavaScript-Brücke und
Stylesheet der Vorschau md5-gleich mit dem lokalen Build). Browser: Chromium (Cloud-Browser) auf der Vorschau,
Fenster 1024 × 720. Paketgrößen und Zuwachs stehen in Abschnitt 1.

### 18.1 Verhalten

- **Kontextregister „Tabelle“:** Steht der Schreibzeiger in einer Tabellenzelle (erkannt über
  `selectionchange`), erscheint neben den festen Registern das Kontextregister „Tabelle“. Es erscheint auch, wenn
  der Fokus beim Bedienen eines Tabellenfelds kurz im Menüband liegt, und verschwindet, sobald der Schreibzeiger
  die Tabelle verlässt.
- **Genau diese Bedienelemente** (in `table_panel`, `writer_ui.rs`): Zeile oben, Zeile unten, Spalte links,
  Spalte rechts, Zelle verbinden, Zelle teilen, Rahmen an/aus, Kopfzeile wiederholen, Zeile löschen,
  Spalte löschen – jeweils mit Tooltip und Rückmeldung („… (Strg+Z macht es rückgängig.)“).
- **Wirkung:** Alle Befehle wirken auf die Zelle beim Schreibzeiger (bzw. den markierten Bereich beim Verbinden).
  Zeilen/Spalten einfügen und löschen verschieben bzw. kürzen bestehende Verbünde sinnvoll; die letzte Zeile und die
  letzte Spalte lassen sich nicht löschen (Knopf gesperrt). Verbinden fasst die Texte des Bereichs in der linken
  oberen Zelle zusammen; Teilen löst den Verbund auf.
- **Rückgängig/Wiederholen:** Jeder Tabellenbefehl legt einen Rückgängig-Schritt an. Die Tabellenauswahl und das
  Register „Tabelle“ bleiben dabei erhalten; die Knöpfe Verbinden/Teilen werden passend gesperrt/entsperrt.
- **Modell und .docx:** `Table` hat die Felder `merges`, `border` (`""` = alle Linien, `"none"`, `"outer"`,
  `"horizontal"`) und `repeat_header`. Die `.docx`-Ausgabe schreibt `tblBorders`, `gridSpan`, `vMerge`
  (restart/continue) und `tblHeader`; der Import liest sie wieder ein. Tabellen ohne Verbünde, Rahmen und
  wiederholte Kopfzeile werden wie bisher ausgegeben.

### 18.2 Prüfungen

- `cargo test -p strudel-core`: **95 Tests, 0 Fehler** (94 vorhandene + neuer Test
  `docx::tests_o::table_merges_borders_and_repeated_header_survive_docx_roundtrip`). Der Test prüft den
  `.docx`-Export (XML mit `gridSpan`, `vMerge`, `tblHeader`, `insideV val="nil"`) und den Reimport über
  `roundtrip::compare_docx`; `compare_docx` vergleicht jetzt auch verbundene Zellen, Rahmen und wiederholte
  Kopfzeile.
- **Browserprüfung auf der Vorschau (Deploy o1c):** 17 Einzelprüfungen, alle bestanden – Register erscheint,
  9 Aktionsknöpfe plus „Kopfzeile wiederholen“ mit passenden Beschriftungen, Zeile oben/unten (3 → 4 → 5),
  Spalte links/rechts (3 → 4 → 5), Rahmen an/aus (`data-border` und `.b-none`), Kopfzeile wiederholen
  (an: `<thead>`, aus: entfernt), Zelle verbinden (`colspan="2"`), Zelle teilen, Rückgängig (Verbund wieder
  getrennt, Register bleibt), Wiederholen, Zeile löschen, Spalte löschen.
- Die früheren Playwright-Proben (N/M/L/K) liefen in dieser Sitzung nicht erneut, weil die
  Playwright-Laufzeitumgebung nach dem Neustart der VM nicht verfügbar war; die Core-Tests decken Export und
  Reimport ab, die Browserprüfung deckt die Bedienung ab.
- Screenshot: `shots/o-writer-table.png` (Register „Tabelle“ aktiv, Tabelle 4 × 3 mit verbundenem Bereich,
  Rahmen und wiederholter Kopfzeile).

## 19. Runde O1b: X-Versatz bei „Quadrat rechts“ und Seitenumbruch mit umflossenen Bildern (24.12.2026)

Gebaut und geprüft am 24.12.2026 (WebAssembly 1.398.569 B, JavaScript-Brücke 51.040 B, Stylesheet 75.251 B;
Vorschau-Deploy `so-deploy-20261224-o1d`, 23:29 UTC, `published: true`, WebAssembly, JavaScript-Brücke und
Stylesheet der Vorschau md5-gleich mit dem lokalen Build). Browser: Chromium (Cloud-Browser) auf der Vorschau,
Fenster 1024 × 720. Paketgrößen und Zuwachs stehen in Abschnitt 1.

### 19.1 Verhalten

- **Export:** Bei „Quadrat rechts“ schreibt `image_run` in `docx.rs` die X-Lage ab linker Satzspiegelkante:
  `posOffset = Satzspiegelbreite − Bildbreite + X-Versatz` (relativ zur Spalte). Bei „Quadrat links“,
  „Hinter/Vor dem Text“ und „Im Text“ bleibt der X-Versatz unverändert der direkte `posOffset`.
- **Reimport:** `run_image` liest die Satzspiegelbreite aus `sectPr` (Seitenbreite minus linkem und rechtem Rand)
  und rechnet bei „Quadrat rechts“ `X = posOffset − (Satzspiegelbreite − Bildbreite)` zurück. Damit steht der
  X-Versatz nach dem Reimport wieder auf dem ursprünglichen Wert; die anderen Umbrucharten übernehmen
  `posOffset` unverändert.
- **Rundlauf-Vergleich:** `compare_docx` in `roundtrip.rs` vergleicht jetzt bei Bildern auch Umbruch und Versatz
  (X/Y mit 0,5 px Toleranz) und meldet Abweichungen, z. B. „Bildversatz (40, 12) -> (0, 12)“.
- **Gefunden und mitbehoben:** Durch den neuen Seitenumbruch für umflossene Bilder (`paginate_floats`) wurde der
  erste Absatz einer Seite nie in die Seite übernommen; weil die Seite dadurch leer blieb, galt jeder weitere
  Absatz als „erster“ – Dokumente mit „Quadrat links/rechts“ zeigten eine leere Seite, und nach dem Reimport
  war das Bild nicht sichtbar. Außerdem wurde die Bildbreite (`Run.size`) in der Höhenschätzung neben dem Bild
  als Schriftgröße behandelt. Beides ist korrigiert: Absätze werden immer der aktuellen Seite zugeordnet, und
  die Höhenschätzung ignoriert Bildläufe bei der Schriftgröße.

### 19.2 Prüfungen

- `cargo test -p strudel-core`: **98 Tests, 0 Fehler** (94 vorhandene + Tabellen-Rundlauf + 2 neue Bildtests +
  neuer Seitenumbruch-Test).
  - `docx::tests_o::square_right_image_keeps_x_offset_through_docx_roundtrip`: Bild 320 × 260 px,
    „Quadrat rechts“, X = 40 px, Y = 12 px; Export enthält `<wp:wrapSquare wrapText="left"/>` und
    `<wp:posOffset>3067050</wp:posOffset>` (322 px = 602 − 320 + 40); nach dem Reimport X = 40, Y = 12,
    `compare_docx` meldet keine Abweichung.
  - `docx::tests_o::square_left_image_offset_is_unchanged_through_docx_roundtrip`: „Quadrat links“,
    Export enthält `<wp:wrapSquare wrapText="right"/>` und `<wp:posOffset>381000</wp:posOffset>` (40 px);
    nach dem Reimport X = 40, Y = 12, `compare_docx` ohne Abweichung.
  - `writer::ext_tests::float_image_paragraphs_stay_in_paginated_pages`: Absätze vor und mit dem umflossenen
    Bild bleiben auf Seite 1 (`[0, 1]`), Seite ist nicht leer.
- **Browserprüfung auf der Vorschau (Deploy o1d):** Dokument mit Bild 320 × 260 px, Umbruch „Quadrat rechts“,
  X = 40, Y = 12 geladen; Register „Bild“ zeigt X = 40, Y = 12 und „Quadrat rechts (Text links)“, Bildstil
  `margin-left:52px;margin-top:18px` (12 + 40 bzw. 6 + 12). Über „Speichern“ als `.docx` exportiert, über
  „Datei öffnen“ wieder importiert: alle 4 Absätze sichtbar, X = 40, Y = 12, Umbruch „Quadrat rechts“,
  `margin-left:52px` – der Versatz bleibt erhalten.
- Die früheren Playwright-Proben (N/M/L/K) liefen in dieser Sitzung nicht erneut, weil die
  Playwright-Laufzeitumgebung nach dem Neustart der VM nicht verfügbar war; die Core-Tests und der
  Browser-Rundlauf decken den Punkt ab.
- Screenshot: `shots/o-image-offset.png` („Quadrat rechts“ mit X = 40, Y = 12; Register „Bild“ aktiv, Text
  läuft links neben dem Bild).

## 20. Runde O2a: Textfluss um verankerte Bilder (24.12.2026)

Gebaut und geprüft am 24.12.2026 (WebAssembly 1.401.749 B, JavaScript-Brücke 51.040 B, Stylesheet 75.384 B;
Vorschau-Deploy `so-deploy-20261224-o2a`, 23:40 UTC, `published: true`; WebAssembly, JavaScript-Brücke und
Stylesheet der Vorschau md5-gleich mit dem lokalen Build: wasm `a059772d…`, js `b22bf195…`, css `9a8ce772…`).
Browser: Chromium (Cloud-Browser) auf der Vorschau, Fenster 1024 × 720. Paketgrößen und Zuwachs stehen in
Abschnitt 1.

### 20.1 Verhalten

- **Umbrucharten:** „Quadrat links“ und „Quadrat rechts“ sind weiterhin Floats links bzw. rechts mit Text auf der
  anderen Seite; der Abstand beträgt links/rechts 14 px (plus X-Versatz). Neu ist „Eng“ (`wrap = "tight"`): Das
  Bild schwimmt links mit 6 px Abstand, der Text steht direkt rechts daneben; im Register „Bild“ heißt die Auswahl
  „Eng (Text direkt neben dem Bild)“. „Hinter dem Text“ und „Vor dem Text“ bleiben unverändert.
- **Keine Zeilenhöhe für Bildabsätze:** Ein Absatz, der nur verankerte Bilder enthält (Quadrat links/rechts, Eng),
  bekommt die Klasse `w-float-only` und damit `min-height: 0; height: 0; margin: 0; padding: 0`. Der Text des
  nächsten Absatzes beginnt auf derselben Höhe wie das Bild und läuft neben ihm, nicht darunter.
- **Bildgröße nicht mehr als Schriftgröße:** Die Höhenschätzung (`paragraph_height_at`, `paragraph_height_beside`)
  zählt Bildläufe nicht mehr als Schriftgröße (vorher galt die Bildbreite, z. B. 320 px, als Zeichengröße). Bilder
  im Textfluss zählen mit ihrer eigenen Höhe (Anzeigehöhe bzw. 0,75 × Breite, plus 12 px Rand), verankerte Bilder
  mit 0 px.
- **Mehrere Bilder hintereinander:** `place_float` setzt die Bilder wie CSS-Floats: links bzw. rechts am Rand,
  daneben weitere Bilder, sonst unterhalb des tiefsten überlappenden Bildes. Die Textbreite neben Bildern wird
  jetzt aus belegtem linken und rechten Rand statt aus der Summe aller Bildbreiten berechnet. Bilder und Text
  überlappen nicht.
- **`.docx`:** Der Export schreibt bei „Eng“ `<wp:wrapTight wrapText="right">` mit einem rechteckigen
  `wp:wrapPolygon` (0…21600) und `posOffset = X-Versatz` (wie „Quadrat links“). Der Import liest `wrapTight` als
  `tight`. `compare_docx` vergleicht Umbruch und Versatz weiterhin; die Seitenaufteilung nach dem Reimport ist
  gleich.

### 20.2 Prüfungen

- `cargo test -p strudel-core`: **102 Tests, 0 Fehler**. Neu:
  - `writer::ext_tests::float_images_have_no_line_height_and_do_not_overlap`: Bildabsätze mit Quadrat links,
    Quadrat rechts und Eng haben die Höhe 0; drei Floats überlappen paarweise nicht; Text neben dem Bild ist
    höher als derselbe Text ohne Bild (schmalere Zeilen); alle Absätze bleiben auf Seite 1.
  - `writer::ext_tests::inline_image_uses_image_height_not_width_as_font_size`: Bild 320 × 260 px im Textfluss
    ergibt 280 px Absatzhöhe (260 + 12 + 8) statt der früheren Scheinhöhe aus der Breite.
  - `docx::tests_o::tight_image_keeps_wrap_through_docx_roundtrip`: Export enthält `<wp:wrapTight wrapText="right">`
    und `<wp:wrapPolygon`, `posOffset 228600` (24 px); Reimport `tight` mit X = 24, Y = 8; `compare_docx` ohne
    Abweichung und meldet „Bildumbruch squareLeft -> tight“, wenn der Umbruch geändert wird.
  - `docx::tests_o::wrap_around_images_survive_docx_roundtrip_with_same_pages`: aufeinanderfolgende Bilder mit
    Quadrat links, Quadrat rechts und Eng plus Text; Export enthält `wrapSquare wrapText="right"`,
    `wrapSquare wrapText="left"` und `wrapTight`; Reimport liefert dieselben Umbrucharten, `compare_docx` ohne
    Abweichung und `paginate()` gleich.
- **Browserprüfung auf der Vorschau (Deploy o2a):** Dokument mit Titel, Einleitung, drei Bildabsätzen (130 × 80 px:
  Quadrat links, Quadrat rechts, Eng) und Textabsätzen; Register „Bild“ bietet „Im Text“, „Quadrat links“,
  „Quadrat rechts“, „Eng (Text direkt neben dem Bild)“, „Hinter dem Text“, „Vor dem Text“; „Quadrat links“ ist
  gewählt. Vor dem Export: alle drei Bildabsätze mit Klasse `w-float-only` und Höhe 0; Bilder bei x = 216/676/204,
  y = 422/474/548, je 130 × 80; Text beginnt jeweils auf derselben Höhe (y = 416/468/542) neben dem Bild; die
  Rechtecke x 216–346/y 422–502, x 676–806/y 474–554 und x 204–334/y 548–628 überlappen nicht. Export als
  `.docx` (50.327 B, PK), Reimport über „Datei öffnen“: Umbrucharten `wrap-left`, `wrap-right`, `wrap-tight`,
  Bild- und Absatzrechtecke vor und nach dem Reimport gleich.
- Die früheren Playwright-Proben (N/M/L/K) liefen in dieser Sitzung nicht erneut, weil die
  Playwright-Laufzeitumgebung nach dem Neustart der VM nicht verfügbar war; die Core-Tests und der
  Browser-Rundlauf decken den Punkt ab.
- Screenshot: `shots/o-wrap-around.png` (Titel „Textfluss um verankerte Bilder“, je ein Bild mit Quadrat links,
  Quadrat rechts und Eng, Text jeweils daneben; Register „Bild“ mit „Quadrat links“ aktiv).

## 21. Runde O2b: Datenbalken-Grenzen und „Alle abwählen“ im Autofilter (24.12.2026)

Gebaut und geprüft am 24.12.2026 (WebAssembly 1.401.749 B, JavaScript-Brücke 51.040 B, Stylesheet 75.384 B;
Vorschau-Deploy `so-deploy-20261224-o2b`, 23:50 UTC, `published: true`; WebAssembly, JavaScript-Brücke und
Stylesheet der Vorschau md5-gleich mit dem lokalen Build: wasm `a059772d…`, js `b22bf195…`, css `9a8ce772…`).
Browser: Chromium (Cloud-Browser) auf der Vorschau, Fenster 1024 × 720. Paketgrößen siehe Abschnitt 1.

**Ausgangslage:** Beide Punkte standen in `docs/OPTIK.md` noch als offen, waren im Quelltext aber bereits
umgesetzt: `Conditional::bar_bounds` und das Dialogformular in `calc_ui.rs` (Minimum/Maximum je „Automatisch“ oder
„Wert“), `<cfvo type="num">` in `xlsx.rs` für Export und Import, die Balkenlänge mit festen Grenzen in
`calc_ui.rs`; „Alle abwählen“ im Filterfenster (`calc:filter:none`) setzt alle Haken zurück und zeichnet nur die
Liste neu. In O2b wurde das nicht neu gebaut, sondern nachgewiesen und mit Tests festgehalten.

### 21.1 Verhalten (geprüft)

- **Datenbalken:** Im Dialog „Bedingte Formatierung“ → Regel „Datenbalken“ gibt es für Minimum und Maximum je
eine Auswahl „Automatisch“ oder „Wert“ mit Zahlenfeld. „Automatisch“ nimmt den kleinsten bzw. größten Wert im
Bereich, „Wert“ einen festen Wert; die Balkenlänge rechnet dann mit diesen Grenzen (`(Wert − Min) / (Max − Min)`,
4 % bis 100 %). Die Regelbeschreibung nennt die festen Werte („Mindestwert 0, Höchstwert 20000“), und beim
Bearbeiten stehen Modus und Zahlen wieder in den Feldern. Der Export schreibt `<cfvo type="num" val="…"/>`
für feste Werte und `<cfvo type="min"/>` bzw. `<cfvo type="max"/>` für „Automatisch“; der Import liest beides
zurück.
- **Autofilter:** Im Filterfenster einer Spalte stehen „Alle auswählen“ und „Alle abwählen“. „Alle abwählen“
  entfernt alle Haken auf einmal; das Fenster bleibt offen, die Liste und die Knöpfe bleiben stehen, und einzelne
  Haken lassen sich danach neu setzen. „OK“ übernimmt die Auswahl.

### 21.2 Prüfungen

- `cargo test -p strudel-core`: **104 Tests, 0 Fehler**. Neu:
  - `calc::tests_j::databar_bounds_read_fixed_values_or_auto`: feste Werte (`0`/`20000`), nur Minimum fest
    (`-50`), nur Maximum fest (`100`), leer oder unlesbar → automatisch; Dezimalzahlen mit Punkt werden gelesen.
  - `xlsx::tests_j::databar_fixed_min_and_max_survive_xlsx_roundtrip`: vier Datenbalken-Regeln (beide Grenzen fest,
    nur Minimum fest, nur Maximum fest, beides automatisch) → Export enthält `<cfvo type="num" val="0"/>` und
    `<cfvo type="num" val="20000"/>`, `num -50` + `max`, `min` + `num 100`, `min` + `max`; nach dem Reimport
    stimmen die Grenzen und die Farbe, `compare_xlsx` meldet keine Abweichung.
- **Browserprüfung auf der Vorschau (Deploy o2b):** Arbeitsmappe „Umsatzübersicht Q4“, Bereich D4:D6 (4.350 /
  6.030 / 8.190). Regel „Datenbalken“ mit Minimum „Wert“ 0 und Maximum „Wert“ 20000 angelegt: Balken 22 %, 30 %,
  41 %. Als `.xlsx` exportiert (13.619 B, PK) und über „Datei öffnen“ wieder importiert: Balken 22 %, 30 %, 41 %,
  Regelbeschreibung „D4:D6: Datenbalken (Farbe #638ec6, Mindestwert 0, Höchstwert 20000)“, unter „Bearbeiten“
  Minimum „Wert“ 0, Maximum „Wert“ 20000, Balkenfarbe `#638ec6`. Zweite Regel auf A15:A17 (4.350 / 6.030 /
  8.190, Farbe `#5b9bd5`, 0 bis 20000) zeigt dieselben Balkenlängen und ist im Screenshot zusammen mit dem Dialog
  zu sehen.
- **Autofilter in derselben Sitzung:** Autofilter eingeschaltet, Spalte A über ▾ geöffnet: 10 Werte, alle 10
  angehakt. „Alle abwählen“: Fenster weiter offen, weiter 10 Werte, 0 angehakt. „Okt“ angehakt, „OK“: Fenster
  zu, Meldung „Spalte A gefiltert: 1 von 13 Zeilen werden angezeigt (12 ausgeblendet)“.
- Die früheren Playwright-Proben (N/M/L/K) liefen in dieser Sitzung nicht erneut, weil die
  Playwright-Laufzeitumgebung nach dem Neustart der VM nicht verfügbar war; die Core-Tests und der
  Browser-Rundlauf decken die beiden Punkte ab.
- Screenshot: `shots/o-calc-bars.png` (Dialog „Bedingte Formatierung“ mit Datenbalken-Regeln, Minimum „Wert“ 0,
  Maximum „Wert“ 20000; dahinter in Spalte A die Balken der Werte 4.350 / 6.030 / 8.190).

## 22. Runde O2c: „Text in Spalten“ – Dialog schließen und Aufteilung prüfen (24.12.2026)

Gebaut und geprüft am 24.12.2026 (WebAssembly 1.401.754 B, JavaScript-Brücke 51.040 B, Stylesheet 75.384 B;
Vorschau-Deploy `so-deploy-20261224-o2c`, 23:54 UTC, `published: true`; WebAssembly, JavaScript-Brücke und
Stylesheet der Vorschau md5-gleich mit dem lokalen Build: wasm `6ac0f53d…`, js `b22bf195…`, css `9a8ce772…`).
Browser: Chromium (Cloud-Browser) auf der Vorschau, Fenster 1024 × 720. Paketgrößen und Zuwachs stehen in
Abschnitt 1.

**Ausgangslage und Fehler:** „Text in Spalten“ war im Register „Daten“ bereits vorhanden (`tc_span`, `tc_delim_of`,
`tc_split_parts`, `tc_plan`, `tc_preview_inner`, `tc_open_dialog`, `tc_apply` in `calc_ui.rs`), aber nach „Aufteilen“
blieb der Dialog offen: `tc_apply` rief `render(app)` auf, das nur die Calc-Ansicht zeichnet, und leerte `#modal-root`
nicht. **Behoben:** `render_tc_ui(app)` nach `render(app)` schließt den Dialog (zwei Zeilen in `calc_ui.rs`).

### 22.1 Verhalten

- **Aufruf:** Register „Daten“ → „Text in Spalten“. Der Dialog nennt Blatt, Spalte und Zeilenbereich; bei einer
  einzelnen markierten Zelle werden die belegten Zellen der Spalte ab dieser Zeile genommen, sonst die markierten
  Zeilen der linken Spalte.
- **Trennzeichen:** Semikolon, Komma, Tabulator, Leerzeichen und „Eigenes Zeichen“ (Eingabefeld mit höchstens
  4 Zeichen, nur bei „Eigenes Zeichen“ aktiv). „Leerzeichen“ trennt an jedem Leerraum (mehrere Leerzeichen
  ergeben keine leeren Teile).
- **Vorschau:** Zeigt bis zu 6 Zeilen und 8 Spalten mit Zielspalten („Spalte A“, „Spalte B“, …) und die Zeile
  „Vorschau: n Zeile(n) → m Spalte(n) ab Spalte X“; sie wird beim Wechsel des Trennzeichens und beim Tippen des
  eigenen Zeichens sofort aktualisiert. Leere Zeilen ergeben keine Teile; Zeilen ohne Trennzeichen bleiben
  unverändert.
- **Aufteilen:** Schreibt die Teile ab der markierten Zelle nach rechts (getrimmt); vorhandene Werte rechts
  daneben werden überschrieben. Das Ergebnis ist ein Rückgängig-Schritt (`CalcChange::Bulk`); danach ist der
  Dialog zu und eine Meldung nennt Zeilen und Spalten („Spalte A aufgeteilt: 3 Zeile(n) in 4 Spalten (Spalte A bis
  D). Strg+Z macht es rückgängig.“). „Abbrechen“ und Esc schließen ohne Änderung, Enter teilt auf.

### 22.2 Prüfungen

- `cargo test -p strudel-core`: **104 Tests, 0 Fehler** (unverändert; die Aufteilung liegt in `calc_ui.rs`, nicht im
  Kern).
- **Browserprüfung auf der Vorschau (Deploy o2c):** Arbeitsmappe „Umsatzübersicht Q4“, A15:A17 mit
  „Okt;Berlin;120 Stück;offen“, „Nov;Hamburg;95 Stück;erledigt“, „Dez;München;140 Stück;offen“; A15 markiert.
  Dialog: „Blatt „Übersicht“ · Spalte A, Zeilen 15–17“; Trennzeichen-Auswahl „Semikolon ( ; )“, „Komma ( , )“,
  „Leerzeichen“, „Tabulator (Tab)“, „Eigenes Zeichen“.
  Vorschau: Semikolon 3 Zeilen → 4 Spalten (Okt / Berlin / 120 Stück / offen …); Komma → 1 Spalte; Leerzeichen →
  4 Spalten; Tabulator → 1 Spalte; Eigenes Zeichen „|“ → 1 Spalte, „;“ → 4 Spalten (Feld erst dann aktiv).
  „Aufteilen“ mit Semikolon: Zellen A15:D17 = Okt/Berlin/120 Stück/offen, Nov/Hamburg/95 Stück/erledigt,
  Dez/München/140 Stück/offen; Dialog zu, `#modal-root` leer, Meldung mit „3 Zeile(n) in 4 Spalten“.
  **Rückgängig:** Strg+Z stellt A15:A17 auf die Ausgangstexte zurück und leert B–D; Strg+Y teilt wieder auf;
  erneutes Strg+Z stellt wieder her.
- Die früheren Playwright-Proben (N/M/L/K) liefen in dieser Sitzung nicht erneut, weil die
  Playwright-Laufzeitumgebung nach dem Neustart der VM nicht verfügbar war; der Browserlauf deckt den Punkt ab.
- Screenshot: `shots/o-text-to-columns.png` (Dialog „Text in Spalten“, Register „Daten“ aktiv, Trennzeichen
  Semikolon, Vorschau 3 Zeilen → 4 Spalten A–D, markierte Zelle A15 mit dem Ausgangstext).

## 23. Writer: Register „Sendungen“ mit Empfängerliste (Runde O3a)

**Auftrag (erster von drei Schritten):** Im Writer ein neues Register „Sendungen“ mit vorerst nur der
Empfängerliste. Platzhalter, „Seriendruck fertig stellen“ und „Drucken“ folgen in O3b/O3c.

**Ort im Quelltext:** `writer.rs` (`Recipient`, `recipient_samples`), `writer_ui.rs` (`TABS` mit
`("sendungen", "Sendungen")`, `WriterState.recipients`/`rc_open`, `STORE_RECIPIENTS`, `sendungen_panel`,
`rc_action`, `recipients_dialog_html`, `render_recipients_ui`), `lib.rs` (`render_modal`-Zweig für den
Writer-Dialog, `input`-/`change`-Weiterleitung für `w-rc-*`, Esc schließt, `rc_open` wird bei Ansichtswechsel
zurückgesetzt), `styles.css` (`.w-rc-dialog`, `.rc-table`, `.rc-in`, `.rc-empty`).

### 23.1 Verhalten

- **Register:** „Sendungen“ steht zwischen „Überprüfen“ und „Ansicht“. Das Menüband zeigt die Gruppe
  „Seriendruck“ mit dem Knopf „Empfängerliste“ und rechts einen Status („n Empfänger in der Liste …“).
- **Fenster „Empfängerliste“:** Tabelle mit den Spalten Nr., Anrede, Name, Straße, PLZ, Ort und „Löschen“.
  Jede Zelle ist ein Eingabefeld und wird direkt bearbeitet; jede Eingabe wird sofort gespeichert.
  „Zeile hinzufügen“ hängt eine leere Zeile an und setzt den Fokus auf „Anrede“; „Löschen“ entfernt die Zeile;
  „Schließen“, Klick auf den Hintergrund und Esc schließen das Fenster.
- **Beispielzeilen:** Beim ersten Öffnen (nichts unter `strudel.writer.recipients` gespeichert) stehen zwei
  Zeilen bereit: „Frau · Erika Mustermann · Hauptstraße 1 · 10115 · Berlin“ und „Herr · Max Beispiel ·
  Am Anger 7 · 20095 · Hamburg“. Leere Felder werden beim Speichern weggelassen und kommen leer zurück.
- **Speichern:** Die Liste liegt unter `strudel.writer.recipients` (JSON, `localStorage`) und bleibt bis zur
  nächsten Änderung erhalten; eine gespeicherte leere Liste bleibt leer (keine neuen Beispielzeilen).
- **Dokument:** Das Menüband ändert nichts am Dokument; Rückgängig/Wiederholen im Text bleiben unberührt.

### 23.2 Prüfungen

- `cargo test -p strudel-core`: **105 Tests, 0 Fehler** (davon neu `recipient_samples_and_storage_roundtrip`:
  zwei Beispielzeilen, JSON-Rundlauf mit leeren Feldern, kein „undefined“, leere Liste bleibt leer).
- **Browserprüfung auf der Vorschau (Deploy o3a):** Register „Sendungen“ sichtbar und aktiv; Menüband mit
  „Empfängerliste“ und Status. Nach Löschen des Speichers und Neuladen: zwei Beispielzeilen „Frau/Erika
  Mustermann/Hauptstraße 1/10115/Berlin“ und „Herr/Max Beispiel/Am Anger 7/20095/Hamburg“. „Zeile hinzufügen“ →
  3 Zeilen; Zeile 3: Anrede „Familie“, Name „Petra Ohne-PLZ“, Ort „Köln“; Zeile 2: PLZ von 20095 auf 20099
  geändert; Zeile 2 gelöscht → 2 Zeilen. `localStorage` hatte jede Änderung sofort übernommen. Nach Neuladen
  und erneutem Öffnen der Liste: weiterhin „Frau/Erika Mustermann/…/Berlin“ und „Familie/Petra Ohne-PLZ/leer/
  leer/Köln“, Status „2 Empfänger in der Liste“. Esc schließt das Fenster.
- Die früheren Playwright-Proben (N/M/L/K) liefen nicht erneut (Laufzeitumgebung nach VM-Neustart nicht
  verfügbar); der Browserlauf deckt diesen Schritt ab.
- Screenshot: `shots/o-sendungen-liste.png` (Register „Sendungen“ aktiv, Fenster „Empfängerliste“ mit zwei
  Zeilen, Spalten Anrede, Name, Straße, PLZ, Ort, Knöpfe „Zeile hinzufügen“, „Schließen“).

## 24. Writer: Platzhalter einfügen (Runde O3b)

**Auftrag (zweiter von drei Schritten):** Im Register „Sendungen“ ein Knopf „Platzhalter einfügen“ mit einer
kleinen Auswahl der Felder aus der Empfängerliste. Fertigstellen und Drucken folgen in O3c.

**Ort im Quelltext:** `writer.rs` (`MERGE_FIELDS`, `placeholder_text`), `writer_ui.rs` (`WriterState.ph_open`,
`sendungen_panel` mit Knopf `writer:rc:ph:open`, `rc_action` mit `ph:open`/`ph:close`/`ph:insert:<Feld>`,
`insert_placeholder`, `placeholder_dialog_html`, `render_sendungen_ui`), `lib.rs` (`render_modal`-Zweig und Esc
für beide Dialoge, `ph_open` wird bei Ansichtswechsel zurückgesetzt), `styles.css` (`.w-ph-dialog`, `.ph-list`,
`.ph-opt`, `.ph-foot`, `.ph-hint`).

### 24.1 Verhalten

- **Aufruf:** Register „Sendungen“ → „Platzhalter einfügen“. Es öffnet ein kleines Fenster mit fünf Knöpfen:
  «Anrede», «Name», «Straße», «PLZ», «Ort» (Feldnamen in französischen Anführungszeichen).
- **Einsetzen:** Ein Klick setzt den Platzhalter an der Cursorstelle als normalen Text ein (Run ohne Sonderrolle),
  schließt das Fenster und setzt den Schreibzeiger hinter den Platzhalter. Eine markierte Textstelle wird ersetzt.
  Die Einfügung geht über das Dokumentmodell (`Document::replace_range`), Seite und Autosave werden sofort
  aktualisiert. „Schließen“, Klick auf den Hintergrund und Esc schließen das Fenster ohne Änderung.
- **Rückgängig:** Die Einfügung ist ein Rückgängig-Schritt (`push_undo`); Strg+Z entfernt den Platzhalter und
  stellt die vorige Cursorstelle wieder her, Strg+Y setzt ihn wieder ein.
- **Speichern:** Platzhalter sind gewöhnlicher Text («…»). Der `.docx`-Export schreibt sie in die Textläufe,
  der Reimport liest sie unverändert zurück (auch in der Kopfzeile).

### 24.2 Prüfungen

- `cargo test -p strudel-core`: **106 Tests, 0 Fehler**. Neu/erweitert: `recipient_samples_and_storage_roundtrip`
  prüft `MERGE_FIELDS` und `placeholder_text("Name") == "«Name»"`; `placeholders_stay_normal_text_in_docx_roundtrip`
  in `docx.rs` prüft Export und Reimport von «Anrede», «Name», «Straße», «PLZ», «Ort» in Absätzen und Kopfzeile.
- **Browserprüfung auf der Vorschau (Deploy o3b):** Neues Dokument, „a n“ getippt, Cursor am Ende; „Platzhalter
  einfügen“ öffnet die Auswahl mit «Anrede», «Name», «Straße», «PLZ», «Ort». Klick auf «Name» → Dokument
  „a n«Name»“, Schreibzeiger dahinter, Modell und `localStorage` sofort „a n«Name»“, Meldung mit „Strg+Z macht
  es rückgängig“. Strg+Z → wieder „a n“; Strg+Y → wieder „a n«Name»“. Danach Leerzeichen und «Ort» → „a n«Name»
  «Ort»“. Esc schließt die Auswahl. **Speichern und Öffnen:** Strg+S erzeugt `Dokument1.docx` (11.637 B,
  `application/vnd.openxmlformats-officedocument.wordprocessingml.document`); nach „Neu“ und Öffnen dieser
  .docx-Datei zeigt das Dokument wieder „a n«Name» «Ort»“ in Seite, Modell und Entwurf.
- Die früheren Playwright-Proben (N/M/L/K) liefen nicht erneut (Laufzeitumgebung nach VM-Neustart nicht
  verfügbar); der Browserlauf deckt diesen Schritt ab.
- Screenshot: `shots/o-platzhalter.png` (Register „Sendungen“ aktiv, Dokument mit „«Name» «Ort»“, Auswahl
  „Platzhalter einfügen“ mit den fünf Feld-Knöpfen).

## 25. Writer: Seriendruck fertig stellen und drucken (Runde O3c)

**Auftrag (dritter und letzter Schritt):** Im Register „Sendungen“ die Knöpfe „Seriendruck fertig stellen“ und
„Drucken“.

**Ort im Quelltext:** `writer.rs` (`recipient_field`, `replace_merge_fields`, `Document::fill_merge_fields`),
`writer_ui.rs` (`WriterState.merge_docs`/`merge_names`/`merge_idx`/`merge_view`, `sendungen_panel`,
`merge_finish`, `main_html` mit Leiste `.w-merge-bar`, `rc_action` mit `finish`/`prev`/`next`/`exit`/`print`,
Schreibschutz in `on_page_input`, `undo`/`redo` und `insert_placeholder`), `print_ui.rs` (Writer-Zweig mit
`merge_docs`), `lib.rs` (`merge_view` wird bei Ansichtswechsel zurückgesetzt), `styles.css` (`.w-merge-bar`,
`.pr-merge-head`, Druckregeln).

### 25.1 Verhalten

- **Fertig stellen:** „Seriendruck fertig stellen“ nimmt die aktuelle Vorlage und ersetzt in Absätzen,
  Tabellenzellen, Kopf- und Fußzeile die Platzhalter «Anrede», «Name», «Straße», «PLZ» und «Ort» durch die Werte
  jedes Empfängers; jeder Empfänger erhält ein eigenes Dokument. Bei leerer Empfängerliste erscheint ein Hinweis.
  Leere Felder werden leer (kein „undefined“, kein «», keine stehen gebliebenen Platzhalter); unbekannte
  Platzhalter wie «Firma» bleiben als Text stehen.
- **Blättern:** Das fertige Dokument erscheint im selben Writer-Fenster, schreibgeschützt
  (`contenteditable="false"`). Eine Leiste über der Seite zeigt „Seriendruck · Empfänger i von n · Name“ und die
  Knöpfe „◀ Zurück“, „Weiter ▶“ (an den Enden deaktiviert) und „Zur Vorlage“. Die Statuszeile im Menüband nennt
  ebenfalls „Fertig gestellt: n Dokument(e), angezeigt wird Empfänger i von n.“
- **Zur Vorlage:** „Zur Vorlage“ zeigt wieder das Ausgangsdokument mit den Platzhaltern (bearbeitbar, die
  fertigen Dokumente bleiben zum Drucken erhalten, bis die Vorlage geändert oder ein anderes Dokument geöffnet
  wird). Ändert der Nutzer die Vorlage, werden die fertigen Dokumente verworfen.
- **Drucken:** „Drucken“ (ohne fertigen Seriendruck mit Hinweis) öffnet die vorhandene Druckvorschau des Writers
  (`print_ui::open`) und zeigt dort alle Empfängerdokumente hintereinander, je mit Kopfzeile „Empfänger i von n:
  Name“. „Drucken / Als PDF speichern“ druckt alle; im Druck wird jedes Dokument auf eine neue Seite gesetzt.
  Esc/Schließen schließt die Vorschau.

### 25.2 Prüfungen

- `cargo test -p strudel-core`: **107 Tests, 0 Fehler**. Neu: `merge_fields_replace_all_placeholders_without_undefined`
  in `writer.rs` (voller Empfänger, Empfänger mit leeren Feldern, leerer Empfänger; Absätze, Tabelle, Kopf- und
  Fußzeile; kein „undefined“, kein «», kein übrig gebliebener Platzhalter, Vorlage bleibt unverändert).
  Der `.docx`-Rundlauf der Platzhalter ist durch `placeholders_stay_normal_text_in_docx_roundtrip` abgedeckt.
- **Browserprüfung auf der Vorschau (Deploy o3c):** Empfängerliste mit 3 Empfängern (Frau/Erika Mustermann/
  Hauptstraße 1/10115/Berlin; Familie/Petra Ohne-PLZ/leer/leer/Köln; Herr/Max Beispiel/Am Anger 7/20095/Hamburg).
  Vorlage über „Platzhalter einfügen“ gebaut: «Anrede» / «Name» / «Straße» / «PLZ» «Ort» in vier Absätzen.
  „Seriendruck fertig stellen“ → Leiste „Empfänger 1 von 3 · Erika Mustermann“, Seite „Frau / Erika Mustermann /
  Hauptstraße 1 / 10115 Berlin“, `contenteditable=false`, Vorlage/`localStorage` unverändert mit Platzhaltern.
  „Weiter ▶“ → 2 von 3 „Familie / Petra Ohne-PLZ / leer / leer / Köln“ (keine „undefined“, kein «»);
  „Weiter ▶“ → 3 von 3 „Herr / Max Beispiel / Am Anger 7 / 20095 Hamburg“, „Weiter“ deaktiviert; „◀ Zurück“ →
  2 von 3; „Zur Vorlage“ → Vorlage mit «Anrede» … «PLZ» «Ort», bearbeitbar, Leiste weg. Erneut fertig gestellt
  und **„Drucken“**: Druckvorschau „Dokument1 – Seriendruck (3 Empfänger)“, 3 Seiten mit den Köpfen „Empfänger 1
  von 3: Erika Mustermann“, „Empfänger 2 von 3: Petra Ohne-PLZ“, „Empfänger 3 von 3: Max Beispiel“ und den drei
  getrennten Dokumenten; `window.print` wurde beim Klick auf „Drucken / Als PDF speichern“ einmal aufgerufen
  (Stub, kein echter Druckdialog).
- Die früheren Playwright-Proben (N/M/L/K) liefen nicht erneut (Laufzeitumgebung nach VM-Neustart nicht
  verfügbar); der Browserlauf deckt diesen Schritt ab.
- Screenshots: `shots/o-serienbrief-fertig.png` (fertiger Seriendruck, Empfänger 1 von 3, Leiste mit „Zurück/
  Weiter/Zur Vorlage“), `shots/o-serienbrief-druck.png` (Druckvorschau mit allen drei Empfängerdokumenten).

## 26. Slides: Folienmaster (Runde O4)

**Auftrag:** In Slides ein Fenster „Folienmaster“ (Register „Ansicht“): Hintergrundfarbe oder Hintergrundbild,
Schriftart und Schriftfarbe für Titel und Text, Position und Größe der Platzhalter für Titel und Inhalt. Jede
Folie übernimmt diese Werte, solange sie nicht selbst eine eigene Formatierung hat. Änderungen sind sofort auf
allen Folien sichtbar, rückgängig machbar und im .pptx-Export sowie beim Reimport erhalten.

**Ort im Quelltext:** `slides.rs` (`SlideMaster`, `apply_master_fields`, `Presentation::apply_master`,
`apply_master_to_slide`, `reset_master`, `MASTER_TITLE_RECT`/`MASTER_BODY_RECT`, Flags `own_font`/`own_color`/
`own_rect` an Textfeldern, `apply_theme` berücksichtigt die Flags), `pptx.rs` (`load_master`, `slide_master_xml`,
`master_def_rpr`, `export_pptx`), `slides_ui.rs` (`SlidesState.master_open`/`master_live`, `master_dialog_html`,
`render_master_ui`, `on_master_input`, `master_change`, Aktionen `master:open|close|reset|bg-image|bg-image-clear`,
`slide_bg_css`/`slide_bg_color`, eigene Formatierung wird bei Schrift, Farbe, Größe/Position gesetzt),
`lib.rs` (`render_modal`-Zweig, Esc, Live-Eingabe, Rücksetzen beim Ansichtswechsel), `styles.css` (`.sl-master-*`).

### 26.1 Verhalten

- **Fenster:** „Folienmaster“ im Register „Ansicht“ (Gruppe „Ansichten“) öffnet ein Fenster über der Präsentation
  mit drei Bereichen: Hintergrund (Farbe, „Bild wählen…“, „Bild entfernen“), Titel (Schriftart, Schriftfarbe,
  X/Y/Breite/Höhe) und Text/Inhalt (ebenso). „Master zurücksetzen“ entfernt alle Masterwerte, „Schließen“ und Esc
  schließen das Fenster.
- **Vererbung:** Hintergrund: eigener Folienhintergrund (`background`) geht vor Masterbild/-farbe, diese vor dem
  Design. Textfelder mit Titel- oder Textrolle übernehmen Schrift, Farbe und Platzhaltergröße aus dem Master,
  solange sie keine eigene Formatierung haben. Eigene Formatierung entsteht, sobald der Nutzer Schriftart,
  Schriftfarbe oder Größe/Position eines solchen Feldes ändert (Werkzeugleiste, Seitenleiste, Ziehen/Skalieren);
  dann bleibt dieses Attribut bei späteren Masteränderungen stehen. Freie Textfelder und Formen sind unberührt.
  Neue Folien übernehmen den Master sofort. „Designhintergrund verwenden“ einer Folie führt wieder zum
  Masterhintergrund zurück.
- **Sofort sichtbar:** Jede Änderung im Fenster aktualisiert Bühne, Miniaturansichten aller Folien und
  Seitenleiste sofort; die Farbwahl wirkt live. Die Dialogeingaben verlieren dabei den Fokus nicht.
- **Rückgängig:** Jede Masteränderung ist ein Rückgängig-Schritt (eine laufende Farbwahl wird zu einem Schritt
  zusammengefasst); „Master zurücksetzen“ ebenso. Strg+Z/Strg+Y bzw. die Knöpfe in der Titelleiste stellen den
  vorherigen Stand wieder her.
- **.pptx-Export/Import:** Export schreibt Hintergrundfarbe (`p:bg` solidFill), Hintergrundbild als
  bildschirmfüllendes Bild in der Master-Formliste, Platzhalter für Titel/Inhalt mit Position und Größe sowie
  Schriftart/Schriftfarbe in `p:txStyles` (`titleStyle`/`bodyStyle`). Der Import liest diese Masterwerte zurück
  (`pres.master`) und vererbt fehlende Platzhalterpositionen wie bisher. Eigene Formatierungen einzelner Felder
  stehen zusätzlich als konkrete Werte auf den Folien und bleiben dadurch ebenfalls erhalten.

### 26.2 Prüfungen

- `cargo test -p strudel-core`: **109 Tests, 0 Fehler**. Neu: `slides::tests_master::
  master_applies_to_inheriting_slides_and_keeps_own_formatting` (Vererbung an Titel/Untertitel, eigene Farbe und
  Position bleiben, freies Textfeld unberührt, JSON-Roundtrip des Masters, neue Folie erbt, Zurücksetzen stellt
  Designschrift wieder her) und `pptx::tests_master::slide_master_roundtrips_through_pptx` (Hintergrundfarbe,
  Hintergrundbild, Schriftarten, Schriftfarben, Platzhaltergrößen über Export und Reimport; ohne Master bleibt der
  Master leer).
- **Browserprüfung auf der Vorschau (Deploy o4-r4, ?v=o4r4b):** Präsentation mit zwei Folien (Titelfolie +
  „Titel und Inhalt“) über die Startseite neu angelegt und die zweite Folie eingefügt. Register „Ansicht“ →
  „Folienmaster“ öffnet das Fenster mit den Designvorgaben (Hintergrund #ffffff, Calibri, #1f3864/#262626,
  60/36/840/80 und 60/140/840/340). Geändert: Hintergrund #eef2ff, Titel Georgia/#112233/120/40/720/100,
  Text Verdana/#445566/120/180/720/300. Danach: Bühne und beide Miniaturansichten mit Hintergrund #eef2ff; auf
  Folie 1 („Präsentationstitel“/„Untertitel“) und nach Klick auf Folie 2 („Titel hinzufügen“/„Text hinzufügen“)
  beide Textfelder mit Georgia/Verdana, den neuen Farben und den neuen Positionen/Größen (Bühnenmaßstab 0,58125:
  links 69,75 px, oben 23,25/104,63 px, Breite 418,5 px, Höhe 58,13/174,38 px); `localStorage`-Entwurf enthält
  den Master. Fenster per „Schließen“ geschlossen. Rückgängig in der Titelleiste: Text-Platzhalter Höhe zurück
  auf 340 (Bühne 197,63 px), Rest des Masters bleibt; Wiederholen stellt 300 wieder her. **Speichern** als
  `Präsentation1.pptx` (18.132 B, Download-Hook) und **Wiederöffnen** über die Dateiauswahl (DataTransfer in
  `#file-input`): Toast „importiert“, 2 Folien, Master vollständig zurück (#eef2ff, Georgia/#112233,
  Verdana/#445566, 120/40/720/100 und 120/180/720/300), Bühne und Textfelder wie vor dem Speichern.
- **Nicht im Browser geprüft:** „Bild wählen…“ im Master-Fenster (Dateiauswahl nicht automatisierbar); der
  Hintergrundbild-Pfad ist über den Core-Test `slide_master_roundtrips_through_pptx` (Export/Reimport des Bilds)
  abgedeckt, nicht über einen echten Dateidialog. Eigene Formatierung eines Feldes wurde im Core-Test geprüft,
  nicht zusätzlich im Browser.
- Screenshot: `shots/o-folienmaster.png` (Fenster „Folienmaster“ mit geänderten Werten über der Präsentation).

## 27. Slides: Handzettel und Notizen drucken (Runde O5)

### 27.1 Verhalten

- Im Register „Ansicht“ gibt es die Gruppe „Drucken“ mit „Folien“ (eine Folie pro Querformat-Seite),
  „Handzettel“ (mehrere Folien als kleine Bilder im Raster) und „Notizen“ (eine Folie mit Notiztext pro Seite)
  sowie der Auswahl „Folien pro Seite“ (1, 2, 4, 6; Vorgabe 4). Jeder Knopf öffnet sofort die vorhandene
  Druckvorschau (`print_ui`), ebenso Strg+P und „Drucken“ in der Titelleiste; die Auswahl wird übernommen.
- In der Druckvorschau selbst stehen dieselben drei Umschalter („Folien“, „Handzettel“, „Notizen“) und die
  Auswahl 1/2/4/6 Folien pro Seite bereit; ein Wechsel baut die Vorschau neu auf, der Druckweg bleibt derselbe
  (`print:go` → `window.print()`).
- Handzettel: 1 Folie (1×1, volle Breite), 2 Folien (1×2 untereinander), 4 Folien (2×2) oder 6 Folien (2×3)
  je Querformat-Seite, jeweils mit Foliennummer „Folie n“ unter jedem Bild; unbesetzte Plätze bleiben leer.
  Fußzeile: „Handzettel · n Folie(n) pro Seite · Seite i / k“.
- Notizen: Hochformat-Seite mit Kopf „Folie i / n“ und Präsentationstitel, darüber die Folie (720×405 Bild),
  darunter ein umrandetes Notizfeld mit dem Notiztext der Folie („(keine Notizen)“, wenn leer).
- Notizfeld pro Folie: Textfeld „Notizen“ unter der Folie in Slides (bereits vorhanden); der Text wird im
  Browser-Entwurf gespeichert und beim Export als `notesSlide`-Teil in die .pptx geschrieben sowie beim Import
  wieder gelesen.

### 27.2 Prüfungen

- `cargo test -p strudel-core`: **109 Tests, 0 Fehler** (keine Core-Änderung in O5; Notizen-Roundtrip war bereits
  durch die bestehenden pptx-Tests abgedeckt).
- **Browserprüfung auf der Vorschau (Deploy o5, ?v=o5):** Neue Präsentation über die Startseite, 3 Folien
  (Titelfolie + zweimal „Titel und Inhalt“). In jede Folie eine Notiz über `#sl-notes` getippt („Begrüßung: Thema
  und Ablauf nennen.“, „Zwei Beispiele zeigen; Publikum fragen.“, „Abschluss: Danke sagen, nächste Schritte
  nennen.“); `localStorage`-Entwurf enthält alle drei Texte. Register „Ansicht“ zeigt Gruppe „Drucken“ mit drei
  Knöpfen und Auswahl (Vorgabe 4). Klick auf „Handzettel“ öffnet die Druckvorschau: Titel „Präsentation1 –
  Handzettel“, 1 Seite, 4 Zellen, 3 gefüllt, Nummern „Folie 1“–„Folie 3“, Folienbild 513,5×288,84 px, Raster
  `repeat(2, 1fr)`. Auswahl in der Vorschau umgestellt: 1 → 3 Seiten mit je 1 Folie (1043×586,69 px); 2 → 2 Seiten
  (2 + 1 gefüllt, 568,89×320 px); 6 → 1 Seite, 6 Zellen, 3 gefüllt (356,74×200,67 px), Nummern und Hinweistexte
  jeweils passend. „Notizen“ in der Vorschau: 3 Hochformat-Seiten (`pp-portrait`), je Folie 720×405 px, Kopfzeile
  „Folie i / 3“, Notiztexte vollständig. „Drucken / Als PDF speichern“ mit `window.print`-Stub: genau ein Aufruf.
  Schließen; in der Gruppe „Drucken“ Auswahl 2 gesetzt und „Handzettel“ geklickt → Vorschau 2 Seiten (2 + 1).
  **Speichern** als `Präsentation1.pptx` (27.440 B, Download-Hook) und **Wiederöffnen** über `#file-input`
  (DataTransfer): Toast „importiert“, 3 Folien, alle drei Notizen im Entwurf und im Notizfeld von Folie 1; im
  .pptx stecken die Notiztexte (zweiter Text ohne Umlaute direkt gefunden, die beiden anderen UTF-8-bedingt nur
  beim Reimport geprüft).
- **Nicht im Browser geprüft:** echter Druckdialog/PDF-Ausgabe (nur `window.print`-Aufruf per Stub), Seitenansicht
  im Druck (nur Bildschirmvorschau), Handzettel/Notizen aus einer importierten Fremd-.pptx.
- Screenshot: `shots/o-handzettel.png` (Druckvorschau Handzettel, 4 Folien pro Seite, 3 Folien mit Nummern).

## 28. Slides: Animations-Zeitachse (Runde O6)

### 28.1 Verhalten

- Register „Ansicht“ → Gruppe „Ansichten“ → „Animation“ blendet unter der Bühne den Bereich „Animation“ ein
  (über den Notizen). Er zeigt die Objekte der gewählten Folie untereinander mit Effekt, Startart, Dauer und
  Verzögerung sowie einer Zeitachse mit Sekundenlineal (0 bis Ende, mindestens 4 s).
- Pro Objekt: Effektauswahl (Einblenden, Von links/rechts/oben/unten hereingleiten, Ausblenden, Erscheinen,
  Verschwinden), Startart („Beim Klick“, „Mit vorheriger“, „Nach vorheriger“), Dauer in Sekunden (0,1–5,0) und
  Verzögerung in Sekunden (0–10,0) als Eingabefelder, Reihenfolge ▲/▼ und Entfernen ✕. Objekte ohne Animation
  haben eine Zeile „Keine Animation“ mit Effektauswahl zum Anlegen. Die Balken stehen an der berechneten
  Startzeit; „Beim Klick“ beginnt nach der vorherigen Klick-Gruppe, „Mit vorheriger“ startet wie die vorherige
  Animation, „Nach vorheriger“ nach deren Ende, die Verzögerung wird addiert.
- Ziehen: Balken verschieben ändert die Verzögerung, die rechte Kante (heller Griff) ändert die Dauer; Raster
  0,1 s, ein Rückgängig-Schritt pro Ziehen, Felder und Balken aktualisieren sich sofort.
- „▶ Abspielen“ zeigt die Folie im Bühnenbereich mit allen Animationen als zeitgesteuerte CSS-Animationen
  (Hinweis „Animationsvorschau läuft“), „■ Stopp“ beendet die Vorschau und stellt die normale Bühne wieder her;
  nach Ablauf der letzten Animation endet sie von selbst.
- .pptx: Effekte (inkl. `fade-in` als `presetID=10`/`entr` und `fly-down` als `presetID=2, subtype=1`),
  Startarten (`clickEffect`/`withEffect`/`afterEffect`), Dauer und Verzögerung (`<p:cond delay>` an der
  Effektgruppe) werden in `<p:timing>` geschrieben und beim Reimport gelesen. Nicht unterstützte Effekte
  (z. B. Bewegungspfade) meldet der Import wie bisher.

### 28.2 Prüfungen

- `cargo test -p strudel-core`: **111 Tests, 0 Fehler**. Neu:
  `slides::tests::animation_schedule_uses_trigger_and_delay` (Startzeiten für Beim Klick/Mit vorheriger/Nach
  vorheriger mit Verzögerung, alte JSON-Dateien ohne `delay` laden mit 0) und
  `pptx::tests_anim_timeline::effects_triggers_delays_and_durations_roundtrip` (`fade-in`/`fly-down`/`fade-out`,
  alle drei Startarten, Dauer und Verzögerung über Export und Reimport). Angepasst: Effektbezeichnungen und
  `fade-in` beim Import eines Altbestands in `transitions_animations_and_theme_colors_import_and_export`.
- **Browserprüfung auf der Vorschau (Deploy o6-r3, ?v=o6r3):** Neue Präsentation mit Titelfolie (2 Objekte:
  Titel und Untertitel). „Ansicht“ → „Animation“ öffnet die Zeitachse mit zwei Zeilen „Textfeld · Keine Animation“;
  für beide Objekte je einen Effekt gewählt. Alle sechs geforderten Effekte durchgeschaltet (Einblenden, Von links,
  Von rechts, Von oben, Von unten, Ausblenden) und alle drei Startarten (Beim Klick, Mit vorheriger, Nach
  vorheriger) gesetzt; der Entwurf übernimmt jeweils Effekt/Startart, der Balken springt bei „Mit vorheriger“ auf
  die Startzeit der Voranimation (0 %), bei „Nach vorheriger“/„Beim Klick“ dahinter. Endstand: Objekt 1
  „Einblenden · Beim Klick · 4,8 s · Verzögerung 0,5 s“ (Balken 4,55 %/43,64 %), Objekt 2 „Von links
  hereingleiten · Nach vorheriger · 4,5 s · 0,2 s“ (Balken 50,00 %/40,91 %), Zeitleiste 0–11 s. Ziehen mit
  synthetischen Mausereignissen: Balken +80 px → Verzögerung 500 → 2.300 ms, Griff −60 px → Dauer 4.800 →
  3.100 ms, Balken und Felder folgen; danach Werte über die Eingabefelder auf den Endstand zurückgesetzt.
  „▶ Abspielen“: Bühne zeigt Folie mit Badge „Animationsvorschau läuft“ und laufender Animation; „■ Stopp“
  beendet sie (Badge weg, normale Bühne, Kopfzeile ohne „Vorschau läuft“). **Speichern** als `Präsentation1.pptx`
  (16.466 B, Download-Hook): `<p:timing>` enthält `presetID="10" presetClass="entr"`, `afterEffect` und die
  Verzögerungen 500 und 200. **Wiederöffnen** über `#file-input` (DataTransfer): Toast „importiert“, 1 Folie,
  Entwurf und Zeitachse zeigen beide Animationen mit Effekt, Startart, Dauer, Verzögerung und Balken wie vor dem
  Speichern.
- **Nicht im Browser geprüft:** sichtbarer Animationsverlauf im Bühnenbereich (nur Start/Stopp-Zustand und
  CSS-Klassen geprüft, nicht Bild für Bild); Ziehen mit echter Maus (nur synthetische Mausereignisse); Import
  einer fremden PowerPoint-Datei mit Zeitachse.
- Screenshot: `shots/o-animation-zeitachse.png` (Bereich „Animation“ mit zwei Objekten, Balken, laufender
  Vorschau im Bühnenbereich).

## 29. Runde O7: Bearbeitbare Diagramme in Calc (25.12.2026)

### 29.1 Verhalten und Speicherformat

- **Erzeugen:** Zellen mit Daten markieren (z. B. A1:B5), Register „Einfügen“ → „Diagramm“ (Aktion `calc:chart`).
  Das Diagramm erscheint als Feld über den Zellen; es öffnet sich das schwebende Panel „Diagramm bearbeiten“.
  Die erste Spalte liefert die Kategorien, die weiteren Spalten die Werte (bei nur einer Spalte die Spaltennamen).
- **Bearbeiten:** Doppelklick auf das Diagramm oder Klick auf „Bearbeiten“ in seiner Kopfzeile öffnet das Panel.
  Einstellbar sind Diagrammart (Säulen, Linien, Kreis), Datenbereich (eintippen als `A1:B5` oder Zellen markieren
  und „Aktuelle Markierung“), Titel, X- und Y-Achsentitel, Legende Ja/Nein und Datenbeschriftungen Ja/Nein.
  Jede Änderung zeichnet das Diagramm sofort neu; „Löschen“ entfernt es vom Blatt, „Fertig“/„×“ schließt nur das
  Panel. Das Panel ist nicht modal, damit Zellen zum Neu-Auswählen markierbar bleiben.
- **Bewegen und Größe:** Am Diagramm (Kopfzeile oder Fläche) ziehen verschiebt es, an der Ecke unten rechts ziehen
  ändert die Größe (mindestens 180 × 130 px). Position und Größe liegen in Blatt-Pixeln im Modell (`Chart.x/y/w/h`).
- **Mitschrollen:** Die Diagramme liegen als absolut positionierte Elemente (`.calc-chart-box`, `z-index: 5`)
  im Blattinhalt `#calc-content` über den Zellen und wandern daher beim Scrollen mit; die SVG-Zeichnung skaliert
  mit der Feldgröße.
- **Speicherformat:** Export und Import nutzen das vorhandene Open-XML-Format `.xlsx`. Ein Diagramm liegt als
  eigener Teil `xl/charts/chartN.xml` in der ZIP-Datei, verankert über `xl/drawings/drawingN.xml`
  (`xdr:oneCellAnchor` mit Spalte/Zeile und Offsets sowie `ext` für Größe) und `xl/drawings/_rels/drawingN.xml.rels`
  sowie `<drawing r:id="…"/>` im Blatt (`xl/worksheets/sheetN.xml`). Der Diagrammteil enthält
  `<c:barChart>`, `<c:lineChart>` oder `<c:pieChart>`, Serien mit Zellbezügen (`<c:strRef>`/`<c:numRef>`),
  `<c:title>` (Diagramm und Achsen `catAx`/`valAx`), `<c:dLbls><c:showVal val="1"/></c:dLbls>` bei
  Datenbeschriftungen und `<c:legend>` nur bei aktiver Legende; beim Kreisdiagramm wird nur die erste Wertspalte
  geschrieben und keine Achsen. Der Import liest alle diese Angaben zurück (Art, Bereich, Titel, Achsentitel,
  Legende, Datenbeschriftungen, Position, Größe) und meldet unbekannte Diagrammtypen weiter als Hinweis.
  Zusätzlich speichert der Browser den Arbeitsstand automatisch als Entwurf in `localStorage` (`strudel.calc.draft`).

### 29.2 Prüfungen

- `cargo test -p strudel-core`: **112 Tests, 0 Fehler**. Neu:
  `xlsx::tests_charts_edit::line_and_pie_charts_with_options_roundtrip` (Linien- und Kreisdiagramm mit Titel,
  Achsentiteln, Legende, Datenbeschriftungen, Größe/Position; Export enthält `lineChart`/`pieChart`, `dLbls`,
  Legende nur wo aktiv, keine Achsen beim Kreis; Reimport stellt alle Felder und die Lage wieder her). Angepasst:
  `Chart`-Struct-Literale in `xlsx.rs` und `calc_ui.rs` um die neuen Felder ergänzt; bestehender Test
  `tests_j::chart_conditional_formatting_and_shapes_import_export_and_roundtrip` bleibt grün.
- **Browserprüfung auf der Vorschau (Deploy `so-deploy-20261225-o7`, `?v=o7`, 01:34 UTC):** In Calc neu angelegt,
  A1:B5 gefüllt (`Monat/Umsatz`, `Jan 10`, `Feb 25`, `Mär 18`, `Apr 32`), A1:B5 markiert (Namefeld `A1:B5`),
  „Einfügen“ → „Diagramm“: Diagrammfeld erscheint (460 × 280 px), Panel „Diagramm bearbeiten“ mit Bereich `A1:B5`
  und SVG `Säulendiagramm`. Art gewechselt: „Linien“ → `Liniendiagramm` mit Polylinie; „Kreis“ →
  `Kreisdiagramm` mit 3 Segmenten; zurück auf „Säulen“. Bereich geändert auf `A1:B4` (4 statt 5 Balken, Achsen-
  und Datenwerte neu) und wieder `A1:B5`. Titel „Umsatz je Monat“, X-Achse „Monat“, Y-Achse „Euro“ gesetzt
  (im Diagramm und in der Kopfzeile sichtbar); Legende „Nein“ entfernt die Legendenelemente, „Ja“ bringt sie
  zurück; Datenbeschriftungen „Ja“ zeigt die Werte an den Balken (10, 25, 18, 32). „Fertig“ schließt das Panel,
  Doppelklick auf die Diagrammfläche öffnet es wieder mit allen Werten. Ziehen mit synthetischen Mausereignissen:
  Kopf +100/+40 px → `left:308px; top:40px`, danach an der Ecke +80/+50 px → `540 × 330 px`; Scrollen
  (`scrollTop 200`, `scrollLeft 120`) verschiebt Diagramm und Blattinhalt gemeinsam (Abstand 0 px). **Speichern**
  als `Arbeitsmappe1.xlsx` (12.936 B, Download-Hook): `xl/charts/chart1.xml` enthält `<c:barChart>`, Titel
  „Umsatz je Monat“, Achsentitel „Monat“ und „Euro“, `<c:dLbls><c:showVal val="1"/></c:dLbls>`,
  `<c:legend>` und Bezüge `$A$1:$A$5`/`$B$1:$B$5`; `xl/drawings/drawing1.xml` verankert das Diagramm bei
  Spalte 3 + 20 px / Zeile 1 + 16 px mit `ext` 5.143.500 × 3.143.250 EMU (= 540 × 330 px); `<drawing r:id>` im
  Blatt vorhanden. **Wiederöffnen** über `#file-input` (DataTransfer): Toast „importiert“, 1 Diagramm mit
  `left:308px; top:40px; width:540px; height:330px`, Titel „Umsatz je Monat“, Art „Säulen“; Doppelklick zeigt
  Bereich `A1:B5`, X „Monat“, Y „Euro“, Legende „Ja“, Datenbeschriftungen „Ja“ – alle Einstellungen und die
  Lage sind zurück. Für den Screenshot das Diagramm auf `left:58px; top:140px` verschoben (Daten und Panel
  gleichzeitig sichtbar).
- **Nicht im Browser geprüft:** Ziehen mit echter Maus (nur synthetische Mausereignisse); Import eines fremden
  Excel-Diagramms (nur eigener Export/Reimport geprüft); Druck von Diagrammen; Kreisdiagramm mit negativen oder
  leeren Werten über die Oberfläche.
- Screenshot: `shots/o-diagramm-bearbeiten.png` (Calc mit Daten A1:B5, Säulendiagramm mit Titel, Achsentiteln,
  Legende und Datenbeschriftungen, offenes Panel „Diagramm bearbeiten“).

## 30. Runde O8: Satzspiegel-Layout in Writer (25.12.2026)

### 30.1 Verhalten und Speicherformat

- **Fenster „Seite einrichten“:** Register „Layout“ → „Seite einrichten“ (Aktion `writer:page-setup`) öffnet ein
  Fenster mit Seitenformat (A4, A5, US Letter, Eigenes Maß), Ausrichtung (Hoch-/Querformat), Breite/Höhe in cm
  für das eigene Maß, Rändern oben/unten/links/rechts in cm, Bundsteg in cm, „Spiegelränder“ (Ja/Nein; die
  Randfelder heißen dann Innen/Außen) sowie Abstand von Kopf- und Fußzeile zur Blattkante in cm. Änderungen werden
  sofort übernommen. „Standard wiederherstellen“ setzt A4 hoch mit 2,5 cm Rändern rundum, Bundsteg 0, ohne
  Spiegelränder und Kopf-/Fußzeile 1,27 cm von der Kante.
- **Seite und Lineal:** Jede Seite hat ihren Satzspiegel als Innenabstand; die Ränder sind als getönte Flächen
  sichtbar, ein gestrichelter Rahmen umschließt den Textbereich. Bei Spiegelrändern gilt für Seite 1 links = innen
  (Rand links + Bundsteg) und rechts = außen; auf Seite 2 sind links/rechts getauscht (wie im Buch). Das
  waagerechte Lineal zeigt den Textbereich der ersten Seite mit grauen Randbändern und Marken, das senkrechte
  Lineal oben/unten. Kopf- und Fußzeile sitzen auf ihrer Seite bündig zum Textbereich, oben bzw. unten mit dem
  eingestellten Abstand zur Blattkante.
- **Umbruch:** Die Satzspiegelbreite für den Zeilenumbruch ist Blattbreite abzüglich beider Ränder und Bundsteg.
- **Speicherformat:** `.docx` (Open XML): `<w:pgSz w:w=… w:h=… w:orient="landscape"/>` in `word/document.xml`
  (Twips, 15 je px), `<w:pgMar w:top=… w:right=… w:bottom=… w:left=… w:header=… w:footer=… w:gutter=…/>`,
  Spiegelränder als `<w:mirrorMargins/>` in `word/settings.xml`; `w:left`/`w:right` sind bei Spiegelrändern innen
  bzw. außen. Der Import liest alle diese Werte (inkl. `word/settings.xml`) zurück; alte Dateien ohne
  Spiegelränder bekommen „Nein“ und die Standardabstände 48 px (1,27 cm).

### 30.2 Prüfungen

- `cargo test -p strudel-core`: **113 Tests, 0 Fehler**. Neu:
  `docx::tests_page_setup::page_format_margins_gutter_mirror_and_header_distance_roundtrip` (A5 hoch mit eigenen
  Rändern, Bundsteg 0,7 cm, Spiegelrändern, Kopf-/Fußzeilenabstand; Export prüft `pgSz`, `w:pgMar` mit
  `header`/`footer`/`gutter` und `<w:mirrorMargins/>` in `settings.xml`; Reimport stellt alle Werte wieder her;
  zusätzlich A5 quer ohne Spiegelränder, „Standard wiederherstellen“ mit 2,5 cm rundum, Seitenwechsel
  innen/außen über `side_margins` und Satzspiegelbreite mit Bundsteg).
- **Browserprüfung auf der Vorschau (Deploy `so-deploy-20261225-o8-r3`, `?v=o8r3`, 01:48 UTC):** Writer-Dokument
  mit Seitenumbruch (2 Seiten) und Kopfzeile „Projektbericht 2026“; „Layout“ → „Seite einrichten“ zeigt alle
  Felder. **Standard wiederherstellen:** A4 hoch 794 × 1123 px, Polsterung 94,488 px rundum (= 2,5 cm), Kopf-/
  Fußzeile 1,27 cm, Bundsteg 0, Spiegelränder Nein. **Buchlayout:** oben 3, unten 2, innen 3,5, außen 2, Bundsteg
  0,6, Spiegelränder Ja, Kopfzeile 1,8 cm, Fußzeile 1,3 cm → Seite 1 Polsterung `113.4px 75.6px 75.6px 154.93px`
  (links 3,5 cm + 0,6 cm Bundsteg), Seite 2 `113.4px 154.93px 75.6px 75.6px` (getauscht); Kopfzeile Seite 1
  `left:154.9px; right:75.6px; top:68px` (= 1,8 cm von oben), Fußzeilenabstand 1,3 cm (im Feld und in der Datei; keine Fußzeile angezeigt); Randflächen und Satzspiegelrahmen
  folgen (oben 113,4 px, links 154,9 px), Lineal zeigt graue Bänder und Marken. **Querformat:** 1123 × 794 px,
  danach zurück hoch. **Formate:** A5 559,37 × 793,70 px, US Letter 816 × 1056 px, Eigenes Maß 18 × 25 cm →
  680,32 × 944,88 px (Auswahl zeigt „Eigenes Maß“). **Kopfzeile verschieben:** Abstand 2,0 cm → `top: 75.6px`.
  **Speichern** als `Dokument1.docx` (12.597 B, Download-Hook): `word/document.xml` enthält
  `<w:pgSz w:w="11910" w:h="16845" />` und `<w:pgMar w:top="1701" w:right="1134" w:bottom="1134"
  w:left="1984" w:header="1020" w:footer="737" w:gutter="340"/>`; Spiegelränder stehen in `word/settings.xml`
  (Test) und kommen als Ja zurück. **Wiederöffnen** über `#file-input` (DataTransfer): Toast „importiert“, 2 Seiten,
  Polsterung Seite 1/2 wie vor dem Speichern, Kopfzeile „Projektbericht 2026“ bei `top:68px`; „Seite einrichten“
  zeigt 3,00 / 2,00 / 3,50 / 2,00 cm, Bundsteg 0,60 cm, Spiegelränder Ja, Kopfzeile 1,80 cm, Fußzeile 1,30 cm.
- **Nicht im Browser geprüft:** Druck/PDF mit den neuen Rändern (Druckweg nutzt dieselben Seiten ohne
  Randflächen); echtes Tippen in die Zahlenfelder (Werte per Änderungsereignis gesetzt); sehr kleine Fenster
  (Fenster ist auf `max-height` begrenzt und scrollt); fremde .docx mit Abschnittswechseln.
- Screenshot: `shots/o-satzspiegel.png` (Seite mit getönten Rändern, Satzspiegelrahmen, Lineal, Kopfzeile und
  offenem Fenster „Seite einrichten“).


## 31. Runde O9: Pivot-Tabellen in Calc (25.12.2026)

### 31.1 Verhalten und Speicherformat

- **Dialog „Pivot-Tabelle“:** Register „Daten“ → „Pivot-Tabelle“ (Aktion `calc:pivot`) öffnet den Dialog. Der
  Bereich wird aus der aktuellen Markierung vorbelegt (bei nur einer Zelle der zusammenhängende belegte Block) und
  kann als „A1:C6“ eingetippt werden. Die erste Zeile des Bereichs ist die Kopfzeile; ihre Werte füllen die
  Klapplisten für Zeilenfeld, Spaltenfeld (optional, Auswahl „(kein Spaltenfeld)“) und Wertefeld.
  Vorauswahl bei drei Spalten: erste Spalte = Zeilen, zweite = Spalten, letzte = Werte. Rechenarten: Summe,
  Anzahl, Mittelwert, Min, Max. Enter erstellt, Esc bricht ab.
- **Auswertung:** Die Zeilen- und Spaltenbeschriftungen erscheinen in der Reihenfolge ihres ersten Auftretens.
  Leere Beschriftungen heißen „(leer)“. Jede Zelle enthält den Wert der gewählten Rechenart für die Kombination,
  nicht vorkommende Kombinationen bleiben leer (z. B. Mär/B). Rechts steht die Summenspalte (bei Summe
  „Summe“, sonst „Gesamt“), unten die Summenzeile, unten rechts der Gesamtwert; die Summen werden aus allen
  Datensätzen berechnet, nicht aus gerundeten Zellwerten. Ohne Spaltenfeld entsteht eine einzelne Wertspalte mit
  der Beschriftung „<Rechenart> von <Wertefeld>“. Anzahl zählt alle nichtleeren Werte (auch Text), die übrigen
  Rechenarten nur Zahlen; Zeilen ohne Wert im Wertefeld werden übersprungen.
- **Blatt „Pivot“:** Das Ergebnis wird als Werte in ein neues Blatt „Pivot“ geschrieben (A1 Titelzeile,
  Zeile 2 Kopfzeile mit „Zeilenfeld \ Spaltenfeld“, darunter Zeilen, rechts und unten die Summen). Ein vorhandenes
  Pivot-Blatt wird wiederverwendet, ein Blatt „Pivot“ mit eigenen Daten nicht überschrieben (dann „Pivot 2“ usw.).
  Das Pivot-Blatt ist ein normales Blatt und wird aktiv; sein Aufbau ist rückgängig zu machen (Rückgängig stellt
  die vorherigen Zellwerte wieder her; ein neu angelegtes Blatt bleibt leer zurück).
- **Aktualisieren / Zurück zur Quelle:** Über dem Raster eines Pivot-Blatts liegt die Leiste `calc-pivot-bar` mit
  Quelle, Bereich, Feldern und den Knöpfen „Aktualisieren“ und „Zurück zur Quelle“. „Aktualisieren“ rechnet aus
  den aktuellen Quelldaten neu (auch von der Quelle aus über die Aktion `calc:pivot:refresh`, wechselt dann zum
  Pivot-Blatt) und meldet die Anzahl der Datensätze und den Gesamtwert; sind die Werte gleich, meldet es „bereits
  aktuell“. „Zurück zur Quelle“ wechselt zum Quellblatt und markiert den Quellbereich (`calc:pivot:source`).
- **Speicherformat:** Die `.xlsx` enthält das Pivot-Blatt als normales Blatt mit den Werten (`xl/worksheets/
  sheetN.xml`), Rahmen und Kopfzeilenfarbe als Zellformate. Zusätzlich steht am Ende dieses Blatt-XML nach
  `<pageMargins …/>` optional `<extLst><ext uri="{B1C2D3E4-0000-4000-8000-000000000009}"><pivot
  xmlns="urn:strudeloffice:pivot" sourceSheet="…" r0="…" c0="…" r1="…" c1="…" rowField="…" colField="…"
  valField="…" agg="…"/></ext></extLst>`. Das ist eine Erweiterung (Excel ignoriert unbekannte Extensions, das
  Blatt bleibt mit Werten lesbar); der eigene Import liest die Verknüpfung zurück, sodass „Aktualisieren“ und
  „Zurück zur Quelle“ auch nach dem Öffnen funktionieren. Alte Dateien ohne diesen Eintrag werden normal geladen.
  Zusätzlich speichert der Browser den Arbeitsstand automatisch als Entwurf in `localStorage`
  (`strudel.calc.draft`).

### 31.2 Prüfungen

- `cargo test -p strudel-core`: **114 Tests, 0 Fehler**. Neu:
  `xlsx::tests_pivot::pivot_rows_columns_aggregations_and_xlsx_roundtrip` (Tabelle Monat/Produkt/Umsatz mit
  5 Datensätzen; Summe: Zeilen Jan/Feb/Mär, Spalten A/B, Werte 10/20, 15/5, 8/leer, Zeilensummen 30/20/8,
  Spaltensummen 33/25, Gesamt 58; Anzahl 5, Mittelwert 11,6, Min 5, Max 20; Export des Blatts „Pivot“ mit
  `<pivot … sourceSheet="Tabelle1">`, Reimport mit allen Werten, Kopfzeile `Monat \ Produkt`, Summenzeile und
  -spalte sowie Pivot-Verknüpfung; Neuberechnung nach Änderung 20 → 15 ergibt Gesamt 63).
- **Browserprüfung auf der Vorschau (Deploy `so-deploy-20261225-o9`, `?v=o9`, 01:58 UTC; wasm 1.558.703 B,
  gzip 606.967 B, js 51.040 B, css 92.217 B; md5 aller drei Dateien gleich dem lokalen Build, `published: true`):**
  Calc neu, Tabelle A1:C6 eingetippt (`Monat/Produkt/Umsatz`, `Jan A 10`, `Jan B 20`, `Feb A 15`, `Feb B 5`,
  `Mär A 8`), „Daten“ → „Pivot-Tabelle“: Dialog mit Bereich (nach Eintippen `A1:C6`), Kopfzeile „Monat ·
  Produkt · Umsatz“, Vorauswahl Zeilen `Monat`, Spalten `Produkt`, Werte `Umsatz`, Rechenart `Summe`;
  „Pivot-Tabelle erstellen“ → neues Blatt „Pivot“ aktiv, Leiste mit Quelle/Bereich/Feldern und Knöpfen, Werte:
  A2 `Monat \ Produkt`, B2 `A`, C2 `B`, D2 `Summe`, Jan 10/20/30, Feb 15/5/20, Mär 8/leer/8, Summe
  33/25/58. **Quelle ändern:** „Zurück zur Quelle“ wechselt zu „Tabelle1“ mit markiertem
  A1:C6; C3 (Jan/B) von 20 auf 30 geändert; zurück zum Blatt „Pivot“; „Aktualisieren“ → Jan 30, Zeilensumme 40,
  Spaltensumme B 35, Gesamt 68, Toast „Pivot-Tabelle aktualisiert: 5 Datensatz/Datensätze … Gesamt 68 (Summe)“.
  **Speichern** als `Arbeitsmappe1.xlsx` (12.363 B, Download-Hook, PK-ZIP-Kopf): aus dem Core-Test belegt, dass das
  Pivot-Blatt als normales Blatt mit Werten und der `<extLst>`-Verknüpfung in der Datei steht. **Wiederöffnen**
  über `#file-input` (DataTransfer): Toast „importiert“, Blätter „Tabelle1“ und „Pivot“ (Pivot aktiv), Leiste mit
  Quelle/Bereich/Feldern wieder da, alle Werte inkl. Summenspalte/-zeile und Gesamt 68 vorhanden; „Aktualisieren“
  meldet „bereits aktuell – keine Änderung an den Werten“; keine Konsolenfehler.
- **Nicht im Browser geprüft:** die Rechenarten Anzahl, Mittelwert, Min und Max (nur über den Core-Test);
  Pivot mit leerem Spaltenfeld über die Oberfläche (nur über den Core-Test / Logik); Rückgängig eines neu
  angelegten Pivot-Blatts; Markieren per Maus (Bereich im Dialog eingetippt); fremde Excel-Pivot-Tabellen
  (eigene Auswertung ist eine Werte-Tabelle, kein Excel-Pivot-Cache); Druck/PDF des Pivot-Blatts.
- Screenshot: `shots/o-pivot.png` (Blatt „Pivot“ mit Titel, Kopfzeile `Monat \ Produkt`, Zeilen Jan/Feb/Mär,
  Spalten A/B, Summenspalte, Summenzeile, Gesamt 68 und Leiste mit „Aktualisieren“/„Zurück zur Quelle“).


## 32. Runde O10: Gesamtprobe Writer/Calc/Slides, Leerlauf und Pivot-Hinweistexte (25.12.2026)

Gesamtprobe über alle drei Programme auf der Vorschau, Playwright (Chromium), Fenster 1280 × 800. Deploy
`so-deploy-20261225-o10`, 02:31 UTC, `?v=o10`, `published: true`; wasm 1.558.954 B (gzip 605.277 B), js 51.040 B,
css 92.217 B; md5 aller drei Dateien gleich dem lokalen Build (wasm `cbd87ca4da7e5316865d792d0f96fa9e`, js
`e4953d1acf1f7b210c2bfba94c4aff53`, css `dceff59de8a70517bceb27366886c7d9`). Prüfskript:
`docs/o-messung/o_gesamt.py` (49 Prüfungen: 21 Writer, 14 Calc, 14 Slides, alle grün); Messskript:
`docs/o-messung/o_idle.py`. Galerie unter `shots/gesamt/` (Liste in `docs/OPTIK.md`, Nachtrag O10).

### 32.1 Verhalten (geprüft)

- **Writer:** „Seite einrichten“ öffnet einen Dialog im Fenster; „Standard wiederherstellen“ setzt 2,50 cm rundum,
  Bundsteg 0,00 cm, Kopf/Fuß 1,27 cm. Buchlayout (oben 3, unten 2, links 3,5, rechts 2, Bundsteg 0,6, Spiegelränder,
  Kopf 1,8, Fuß 1,3) wird sofort als Polsterung übernommen (links 154,93 px), Schließen entfernt Dialog und
  Überlagerung. Empfängerliste mit 3 Empfängern (davon einer ohne Straße/PLZ), Platzhalter «Anrede»/«Name»/
  «Straße»/«PLZ» «Ort»; „Fertig stellen“ zeigt Empfänger 1 von 3 mit Erika Mustermann, Weiter ▶ Empfänger 2 von 3
  (Petra Ohne-PLZ, leere Felder leer, kein `undefined`) und 3 von 3 (Max Beispiel). Druckvorschau mit 3 Dokumenten
  und eigenen Köpfen „Empfänger n von 3: …“, `window.print` genau einmal, Esc schließt die Vorschau, „Zur Vorlage“
  bringt die Platzhalter bearbeitbar zurück. Tabelle 3 × 3 über Dialog „3 x 3“, Kontextregister „Tabelle“,
  „Zeile unten“ ergänzt auf 4 Zeilen. Bild (320 × 200) mit Umbruch „Quadrat links“: Text läuft rechts daneben
  (Umbruchklasse `wrap-left`, `float: left`), darunter die Tabelle. Nach Neuladen sind Text, Tabelle, Bild und
  Satzspiegel aus dem Entwurf zurück.
- **Calc:** Tabelle A1:C6 (Monat/Produkt/Umsatz, Jan 10/20, Feb 15/5, Mär 8). Diagramm aus A1:C6 als Liniendiagramm
  „Umsatz je Monat“ mit Achsentiteln „Monat“/„Euro“ und Datenbeschriftungen (Werte 10, 20, 15, 5, 8 sichtbar),
  Panel „Diagramm bearbeiten“; Diagramm lässt sich per Kopf ziehen. Pivot-Dialog erkennt die Kopfzeile und wählt
  Monat/Produkt/Umsatz/Summe vor; Blatt „Pivot“ mit 10/20/30, 15/5/20, 8/leer/8, Summe 33/25/58, Leiste mit
  „Aktualisieren“/„Zurück zur Quelle“. „Zurück zur Quelle“ markiert A1:C6; C3 (Jan/B) 20 → 30; „Aktualisieren“
  ergibt Jan/B 30, Zeile 40, Spalte B 35, Gesamt 68 und den Toast „… 5 Datensätze aus Blatt „Tabelle1“, Gesamt 68
  (Summe).“ „Text in Spalten“ teilt E2 (`Rot;Blau;Grün`) in F2/G2/H2 und schließt den Dialog. Datenbalken-Regel
  über „Bedingte Formatierung“ ergibt sichtbare Balken in C2:C6. Nach Neuladen sind Blätter (Tabelle1, Pivot),
  Pivot-Werte (Gesamt 68), Diagramm, Balken und die aufgeteilten Zellen zurück.
- **Slides:** 3 Folien mit Titeln und Notizen; Folienmaster-Dialog ändert Hintergrund (`#eef2ff`), Titel (Georgia,
  `#112233`, X 120, Y 40, B 720, H 100) und Textkörper (Verdana, `#334455`, X 120, Y 180, B 720, H 300); die
  Änderungen sind sofort auf der Folie sichtbar, Schließen entfernt den Dialog. Zeitachse: beide Objekte erhalten
  Animationen (Einblenden/Beim Klick/2,5 s/0,5 s und Von links hereingleiten/Nach vorheriger/1,5 s/0,2 s), Balken
  und Entwurf folgen; „Abspielen“ zeigt „Animationsvorschau läuft“ und „Vorschau läuft …“, „Stopp“ beendet beides.
  Handzettel 2 Folien/Seite: 2 Seiten, 4 Plätze, Nummern Folie 1–3, Fuß „Handzettel · 2 Folie(n) pro Seite“;
  Umstellung in der Vorschau auf 6: 1 Seite, 6 Plätze, 3 belegte, Fuß „6 Folie(n) pro Seite“. Notizen-Druck:
  3 Hochformat-Seiten mit allen drei Notiztexten und „Folie 1 / 3“. Nach Neuladen: 3 Folien, Master-Hintergrund und
  Notizen zurück.
- **Fenster und Konsole:** Jeder geöffnete Dialog ist der einzige offene `modal-backdrop`, liegt vollständig im
  Fenster und hinterlässt nach dem Schließen keine Überlagerung; die geprüften Druckvorschauen schließen sauber.
  Keine JS-Fehler und keine `console.error`-Meldungen in Writer, Calc und Slides.

### 32.2 Leerlauf-Messung (30 s nichts tun)

Aufbau wie in 15.1/16.1/17.1 (neuer Kontext → Startseite → Programm → ggf. Datei importieren → 2 s warten → CDP
`Performance.enable` → 30 s keine Eingabe → 10 s Kontrolle), gemessen an der Vorschau nach Deploy O10.

| Programm | Datei | Heap nach 2 s | nach 30 s | nach +10 s | CPU in 30 s | CPU im 10-s-Fenster | Hauptthread in 30 s | DOM-Knoten | Fehler |
|---|---|---|---|---|---|---|---|---|---|
| Writer | ohne | 3,13 MB | 2,48 MB | 2,48 MB | 0,20 % | 0,09 % | 61 ms | 1089 | 0 |
| Writer | `Projektbericht 2026.docx` (5 Seiten, 2 Spalten, Tabelle, Bild, Textfeld, Form) | 2,73 MB | 2,54 MB | 2,54 MB | 0,14 % | 0,08 % | 43 ms | 1241 | 0 |
| Calc | ohne | 3,12 MB | 2,46 MB | 2,46 MB | 0,07 % | 0,003 % | 20 ms | 1558 | 0 |
| Calc | `k-calc-export.xlsx` (2 Blätter, Diagramm, 5 Formen, bedingte Formatierung) | 3,24 MB | 2,51 MB | 2,51 MB | 0,09 % | 0,003 % | 27 ms | 1645 | 0 |
| Slides | ohne | 3,12 MB | 2,45 MB | 2,44 MB | 0,04 % | 0,05 % | 13 ms | 1175 | 0 |
| Slides | `k-slides-export.pptx` (3 Folien, Übergang, 3 Animationen, Bild, Formen) | 3,22 MB | 2,50 MB | 2,50 MB | 0,06 % | 0,004 % | 18 ms | 1218 | 0 |

**Ergebnis:** Der Speicher wächst in keinem Fall: In fünf Fällen ändert sich zwischen 30 s und 40 s 0 Byte, in
Slides ohne Datei sinkt der Heap um 4 KB (2,45 → 2,44 MB). Die CPU-Last liegt bei 0,04–0,20 % eines Kerns (im
10-s-Kontrollfenster 0,003–0,09 %), `ScriptDuration` ist überall 0 ms, keine Konsolenfehler. Gegenüber der letzten
Messung in §17.1 (Runde N) liegt der Heap nach 30 s um 0,22–0,24 MB höher (2,45–2,54 MB statt 2,22–2,31 MB), was
zu den seitdem ergänzten Oberflächen der Runden O1a–O9 passt; die CPU-Last ist vergleichbar (0,04–0,20 % statt
0,04–0,18 %). Die DOM-Knoten liegen nahe den N-Werten (1089 statt 1077, 1241 statt 1220, 1558 statt 1556, 1645
statt 1647, 1175 statt 1173, 1218 statt 1216). Rohwerte: `docs/o-messung/o-leerlauf.json` (Skript
`docs/o-messung/o_idle.py`).

### 32.3 Gefundene und behobene Fehler

- **Behoben:** Die Pivot-Hinweise in Calc zeigten bisher „5 Datensatz/Datensätze“, „3 Zeile(n) × 4 Spalte(n)“
  (bzw. immer die Form mit Schrägstrich). Neu bildet `pivot_count` in `calc_ui.rs` Einzahl und Mehrzahl richtig:
  „1 Datensatz“/„5 Datensätze“, „1 Zeile“/„5 Zeilen“, „1 Spalte“/„3 Spalten“. Im Browser nach dem Deploy geprüft:
  Toast „Pivot-Tabelle aktualisiert: 5 Datensätze aus Blatt „Tabelle1“, Gesamt 68 (Summe).“
- **Keine größeren Fehler gefunden.** Bei der Probe traten keine JS-/Konsolenfehler, keine kaputten Knöpfe, keine
  falschen Zahlen und keine Überlagerungen nach dem Schließen von Dialogen auf.

### 32.4 Offene Punkte und Hinweise

- Nicht im Browser geprüft (außerhalb dieser Gesamtprobe): echter Drucker/PDF-Druck der Serienbriefe und Handzettel
  (`window.print` wurde für den Serienbrief über einen Stub gezählt, die Handzettel und Notizen nur in der
  Druckvorschau), vollständiger Ablauf der Animationsvorschau über alle Effekte, Pivot mit anderen Rechenarten als
  Summe, Rundlauf der in O10 erzeugten Dateien als `.docx`/`.xlsx`/`.pptx` (die bisherigen Rundlaufprüfungen der
  Runden O3–O9 bleiben unberührt).
- Hinweis ohne Fehlerwert: Ein neu erzeugtes Diagramm liegt zunächst über den Zellen A1:C6; zum Markieren darunter
  muss es wie in §29 vorgesehen zur Seite gezogen werden. In der Notizen-Druckvorschau bleibt die
  Handzettel-Auswahl „6 Folie(n) pro Seite“ sichtbar; sie hat auf die Notizseiten keine Wirkung.
- Galerie: `shots/gesamt/01-writer-satzspiegel.png` bis `shots/gesamt/15-slides-notizen-druck.png` (Liste in
  `docs/OPTIK.md`, Nachtrag O10).

## 33. Runde P1: PDF-Druck, Animationsablauf, Pivot-Rechenarten, Datei-Rundlauf und Diagramm-Platzierung (25.12.2026)

Nachgeholte Proben aus §32.4 an der Vorschau nach Deploy P1 (`so-deploy-20261225-p1`). Skripte:
`docs/p-messung/p_pdf.py`, `p_anim.py`, `p_pivot.py`, `p_roundtrip.py`; Rohwerte `p-pdf.json`, `p-anim.json`,
`p-pivot.json`, `p-roundtrip.json`; Dateien in `downloads/p1/`, Bilder in `shots/p1/`.

### 33.1 Änderungen am Produkt

- **Diagramm-Platzierung (Calc):** `calc_ui.rs` setzt ein neu eingefügtes Diagramm auf `x = col_x(sh, c0)`,
  `y = row_y(sh, r1 + 1) + 8.0`, also 8 px unterhalb des markierten Bereichs. Bei A1:C6 liegt es ab Zeile 7; die
  Datenzellen bleiben sichtbar. Bild: `shots/p1/p1-diagramm-unter-daten.png`.
- **Diagramm im Calc-PDF:** `print_pages` druckt Diagramme wie Formen auf der Seite, auf der sie liegen (auch auf
  nicht aktiven Blättern), und bezieht sie in die Seitenaufteilung ein. Formen und Diagramme werden mit derselben
  Umrechnung wie die Drucktabelle platziert (Spalten strecken sich auf 706 px Inhaltsbreite, Zeilen sind 22 px
  hoch); vorher lag das Diagramm in der Vorschau über den Daten. `.pr-chart svg` füllt die Box.
- **Slides-Animationsvorschau:** `playback_objects_html` gibt der ersten Animation eines Objekts `fill-mode: both`,
  jeder weiteren `forwards`. Vorher überschrieb eine spätere Animation mit `both` schon während ihrer Wartezeit die
  Wirkung der ersten; Objekt 1 war bis 1700 ms unsichtbar.
- **Pivot ohne Spaltenfeld:** `pivot_write_sheet` schreibt ohne Spaltenfeld keine zusätzliche Summenspalte mehr; es
  bleibt eine Wertspalte „Summe von Umsatz“ neben der Zeilenbeschriftung und eine Summenzeile.
- Keine neuen Abhängigkeiten.

### 33.2 PDF-Druck über den Browser-Druckweg

Auf der geöffneten Druckvorschau mit Chromium erzeugt (`page.pdf(path, prefer_css_page_size=True,
print_background=True)`), also derselbe `@media print`-Weg wie der Browserdruck; danach mit pypdf gelesen, mit
pypdfium2 gerendert und angesehen.

| Teil | Datei | Seiten | Format | Geprüfter Inhalt |
|---|---|---|---|---|
| Writer, Buchlayout | `downloads/p1/p1-writer-raender.pdf` (14.229 B) | **2** | A4 hoch (595,0 × 841,9 pt) | Seite 1 Absätze 01–07, Seite 2 Absätze 08–11; Spiegelrand: linke Textkante Seite 1 116,2 pt (3,5 cm + 0,6 cm Bundsteg), Seite 2 schmaler; Oberkante 745,2 pt, Unterkante min. 263,7 pt; Polsterung `113.386px 75.5906px 75.5906px 154.961px` |
| Calc, Tabelle + Diagramm | `downloads/p1/p1-calc-diagramm.pdf` (20.957 B) | **1** | A4 hoch (595,0 × 841,9 pt) | Raster mit A1:C6 (Monat/Produkt/Umsatz, Jan/Feb/Mär, 10/20/15/5/8), Spalten A–E, Zeilen 1–19, „Seite 1 von 1“; Diagramm unterhalb von A1:C6 in den Zeilen 7–18, Titel „Umsatz je Monat“, Achsentitel „Monat“/„Euro“, Werte 5–20 als Text im PDF; Diagrammbox auf dem Schirm y 369 px, C6-Unterkante 361 px (8 px Abstand) |
| Slides, Handzettel 2 | `downloads/p1/p1-slides-handzettel2.pdf` (19.955 B) | **2** | A4 quer (841,9 × 595,0 pt) | 3 Folien auf 2 Seiten (2+1), Titel Folie 1–3, Foliennummern, Fußzeile „Handzettel · 2 Folie(n) pro Seite · Seite 1 / 2“ und „… Seite 2 / 2“ |

Keine JS-/Konsolenfehler; die Druckvorschau zeigte jeweils dieselbe Seitenzahl wie das PDF. Sichtprüfung der
gerenderten PDF-Seiten: `shots/p1/p1-pdf-writer.png`, `p1-pdf-calc.png`, `p1-pdf-slides.png`.

### 33.3 Slides-Animationsablauf

Aufbau auf Folie 1 mit 3 Objekten (Titel, Untertitel, neues Textfeld) und 4 Animationen über das Register „Animation“:

| # | Objekt | Effekt | Startart | Dauer | Start (Soll) | Ende |
|---|---|---|---|---|---|---|
| 1 | Titel | Einblenden | Beim Klick | 0,5 s | 0 ms | 500 ms |
| 2 | Untertitel | Von links | Mit vorheriger | 0,7 s | 0 ms | 700 ms |
| 3 | Textfeld | Einblenden | Nach vorheriger | 1,0 s | 700 ms | 1700 ms |
| 4 | Titel | Von rechts | Nach vorheriger | 0,5 s | 1700 ms | 2200 ms |

Gemessen alle ~35 ms im Vorschau-DOM (berechnete CSS-Animationen, Opazität, Transform), zwei Durchläufe:

- Berechnete Animationen bei Lauf 1 und 2 gleich: Titel `sl-fade-in, sl-fly-right`, Dauer `0.5s, 0.5s`, Verzögerung
  `0s, 1.7s`, Füllmodus `both, forwards`; Untertitel `sl-fly-left`, `0.7s`, `0s`; Textfeld `sl-fade-in`, `1s`, `0.7s`.
- Objekt 3 (Textfeld, „nach vorheriger“) erscheint erst ab 700 ms: erster Messwert über Opazität 0,05 bei 826 ms
  (Lauf 1) bzw. 823 ms (Lauf 2), vorher 0.
- Objekt 1 bleibt zwischen 600 und 1600 ms durchgehend voll sichtbar (28 Messwerte, Opazität min. 1,0, Transform 0)
  und gleitet ab 1700 ms von rechts herein (max. X-Versatz 152 px, danach wieder Opazität 1).
- Objekt 2 („mit vorheriger“) startet bei 0 ms (Opazität 0,75 im Fenster 300–480 ms, ab 800 ms 1,0).
- Vorschau endet bei 2465 ms (Lauf 1) bzw. 2466 ms (Lauf 2) – Soll 2200 + 250 ms; danach alle 3 Objekte mit
  Opazität 1, kein Abspiel-Hinweis.
- 20 Prüfungen grün; keine JS-/Konsolenfehler. Bild: `shots/p1/p1-animation-vorschau.png`.

### 33.4 Calc-Pivot: alle Rechenarten und ohne Spaltenfeld

Quelldaten A1:C6 wie in §32 (Jan A 10, Jan B 20, Feb A 15, Feb B 5, Mär A 8); jede Rechenart über „Daten“ →
„Pivot-Tabelle“ neu erzeugt und im aktiven Blatt „Pivot“ gelesen:

| Rechenart | Jan A | Jan B | Feb A | Feb B | Mär A | Gesamt | Prüfung |
|---|---|---|---|---|---|---|---|
| Summe | 10 | 20 | 15 | 5 | 8 | **58** | §32 und Rundlauf |
| Anzahl | 1 | 1 | 1 | 1 | 1 | **5** | Zellen und Summenzeile, 6 Prüfungen grün |
| Mittelwert | 10 | 20 | 15 | 5 | 8 | **11,6** (Zeile A 11, Spalte B 12,5) | 6 Prüfungen grün |
| Min | 10 | 20 | 15 | 5 | 8 | **5** | 6 Prüfungen grün |
| Max | 10 | 20 | 15 | 5 | 8 | **20** | 6 Prüfungen grün |

**Ohne Spaltenfeld** (Zeilen: Monat, Spalten: „(kein Spaltenfeld)“, Werte: Umsatz, Summe): Blatt „Pivot“ mit Kopf
`Monat | Summe von Umsatz`, Zeilen Jan 30, Feb 20, Mär 8, Summenzeile 58; die Leiste zeigt „Zeilen: Monat · ohne
Spaltenfeld · Werte: Summe von Umsatz“, der Toast „3 Zeilen × 1 Spalte, 5 Datensätze, Gesamt 58 (Summe)“. Die vorher
doppelte Spalte „Summe“ ist behoben. Bild: `shots/p1/p1-pivot-ohne-spaltenfeld.png`. 6 Prüfungen grün, keine
JS-/Konsolenfehler.

### 33.5 Datei-Rundlauf der O10-Ergebnisse

Jede Datei über StrudelOffice gespeichert (Strg+S, Browser-Download) und in einem neuen, leeren Browserprofil über
die Dateiöffnung geladen; für den Serienbrief zusätzlich im gleichen Profil fortgesetzt:

| Ergebnis | Datei | Bytes | Stichprobe nach dem Öffnen |
|---|---|---|---|
| Serienbrief (Writer) | `downloads/p1/p1-serienbrief.docx` | 11.835 | Frisches Profil: Vorlage mit «Anrede», «Name», «Straße», «PLZ», «Ort». Gleiches Profil: Empfängerliste (3) bleibt, „Fertig stellen“ zeigt Empfänger 1 von 3: Erika Mustermann, Frau, Hauptstraße 1, 10115 Berlin. Die Empfängerliste liegt im Browserprofil, nicht in der `.docx`. |
| Diagramm (Calc) | `downloads/p1/p1-diagramm.xlsx` | 13.559 | Daten A1:C6 unverändert; Diagramm mit Titel „Umsatz je Monat“, Achsentiteln „Monat“/„Euro“ und Werten 10/20/15/5/8; Diagrammbox y 352 px unter C6-Unterkante 344 px (8 px Abstand). |
| Pivot (Calc) | `downloads/p1/p1-pivot.xlsx` | 12.363 | Blätter Tabelle1 und Pivot; auf „Pivot“ Jan A 10, Jan B 30, Zeile Jan 40, Gesamt 68; Pivot-Leiste mit Bereich A1:C6 vorhanden. |
| Folienmaster mit Zeitachse (Slides) | `downloads/p1/p1-folienmaster.pptx` | 16.671 | Master: Hintergrund `#eef2ff`, Titel Georgia `#112233`, Text Verdana `#334455`, wirkt auf der Folie; Zeitachse mit 2 Animationen: Einblenden/Beim Klick/0,5 s und Von links/Nach vorheriger/0,7 s. |

14 Prüfungen grün; keine JS-/Konsolenfehler.

### 33.6 Gefundene und behobene Fehler

- **Slides-Animationsvorschau:** Bei mehreren Animationen auf demselben Objekt überschrieb eine spätere Animation mit
  `fill-mode: both` die erste bereits während der Wartezeit (Objekt 1 unsichtbar von 0 bis 1700 ms). Jetzt
  `both` für die erste, `forwards` für weitere; im Browser in zwei Durchläufen geprüft.
- **Diagramm-Platzierung (Calc):** Ein neu eingefügtes Diagramm lag über A1:C6. Jetzt 8 px unterhalb des markierten
  Bereichs; Datenzellen bleiben sichtbar.
- **Diagramm-Druck (Calc):** Das Diagramm fehlte im PDF. Nach dem Einbau überlappte es zuerst die Datenzeilen 4–6,
  weil Formen/Diagramme mit anderen Faktoren als die Drucktabelle umgerechnet wurden (0,75/0,78 gegen 22-px-Zeilen
  und auf 706 px gestreckte Spalten). Beide nutzen jetzt dieselbe Umrechnung; das Diagramm steht in den Zeilen 7–18
  unter den Daten und ist mit Titel, Achsentiteln und Werten im PDF.
- **Pivot ohne Spaltenfeld:** Die Ausgabe enthielt eine doppelte Spalte „Summe“ mit denselben Zahlen wie „Summe von
  Umsatz“. Jetzt genau eine Wertspalte je Zeile und eine Summenzeile.
- **Offener Hinweis:** Die Empfängerliste des Serienbriefs gehört zum Browserprofil und wird nicht in die `.docx`
  geschrieben; in einem frischen Profil öffnet die Datei als Vorlage mit Platzhaltern. Produktionsseite und Commits
  blieben unberührt.

### 33.7 Prüfungen

Core-Tests: 114 bestanden, 0 fehlgeschlagen. P1-Skripte auf der finalen Vorschau: PDF-Druck 11/11, Animation 20/20,
Pivot 6/6, Datei-Rundlauf 14/14 – zusammen 51 Prüfungen grün, keine JS-/Konsolenfehler. Paketgrößen in §1.

## 34. Runde P2: Fußnoten und Inhaltsverzeichnis im Writer mit .docx-Rundlauf (25.12.2026)

Gemessen an der Vorschau nach Deploy P2 (`so-deploy-20261225-p2`,
https://strudeloffice-2lqdr6-preview.freebuff.site, Playwright/Chromium, Fenster 1400 × 900). Skripte:
`docs/p-messung/p2_writer.py` und `p2_idle.py`; Rohwerte `p2-writer.json`, `p2-idle.json`; Dateien in
`downloads/p2/`, Bilder in `shots/p2/`.

### 34.1 Änderungen am Produkt

- **Fußnoten:** Das Dokumentmodell hat `Document.footnotes` (`Footnote { id, text }`) und einen zeichenlosen Verweis
  `Run.footnote` je Marke. Die Nummer ergibt sich aus der Reihenfolge der Verweise; `normalize()` entfernt verwaiste
  Noten und Verweise. Die Pagination reserviert den Fußnotenbereich je Seite iterativ und liefert in `PageInfo`
  nur die Noten, deren Verweis auf dieser Seite steht.
- **Bedienung:** Register „Verweise“ mit „Fußnote einfügen“ und „Fußnote löschen“; Einfügen setzt eine hochgestellte
  Zahl an der Cursorstelle und fokussiert den editierbaren Fußnotentext am Seitenende. Der Bereich zeigt eine
  Trennlinie und kleinere Schrift. Einfügen und Löschen sind über Rückgängig/Wiederholen abgedeckt.
- **Inhaltsverzeichnis:** Register „Verweise“ mit „Inhaltsverzeichnis einfügen“ und „Verzeichnis aktualisieren“.
  Es entstehen interne `toc`-Absätze aus Überschrift 1/2/3, nach Ebene eingerückt, mit Text, Füllpunkten und
  rechtsbündiger Seitenzahl; die Einträge sind Links auf die Überschrift. Titel und TOC-Absätze zählen nicht als
  Überschriften.
- **DOCX:** Export/Import als echte Word-Fußnoten (`word/footnotes.xml`, `footnoteReference`, `FootnoteText`,
  `FootnoteReference`) und als echtes TOC-Feld `TOC \o "1-3" \h \z \u` mit TOC1–3, Hyperlinks, PAGEREF und
  Textmarken `_TocStrudelN`. Beim Import wird das TOC-Feld übersprungen und das interne Verzeichnis aus den
  Überschriften neu aufgebaut.
- Keine neuen Abhängigkeiten.

### 34.2 Fußnoten und Verzeichnis im Browser

Aufbau: eine Überschrift 1 „Kapitel Eins“, Absatz mit Fußnote, Seitenumbruch, Überschrift 1 „Kapitel Zwei“,
Absatz mit Fußnote; darauf Verzeichnis einfügen, Überschrift ändern, Verzeichnis aktualisieren.

| Prüfung | Ergebnis |
|---|---|
| Fußnoten einfügen | Marken `1`, `2`, Texte „Erste Fußnote“, „Zweite Fußnote“, Modell `footnotes` = 2 Einträge |
| Seitenzuordnung | Seite 1 nur „1 Erste Fußnote“, Seite 2 nur „2 Zweite Fußnote“, Dokument 2 Seiten |
| Löschen der ersten Fußnote | verbleibende Note wird auf `1` neu nummeriert |
| Rückgängig/Wiederholen | stellt beide Noten mit Nummern 1/2 wieder her, Wiederholen löscht erneut und nummeriert neu; auch für das Einfügen geprüft (`1,2,3` → `1,2` → `1,2,3` → `1,2`) |
| Verzeichnis | Einträge „Kapitel Eins“ (Seite 1) und „Kapitel Zwei“ (Seite 2), Ebene 1, Füllpunkte, Link; Hinweis „2 Überschrift(en), 2 Fußnote(n)“ |
| Sprung | Klick auf „Kapitel Zwei“ setzt den Cursor in die Überschrift der Seite 2 |
| Aktualisieren | geänderter Text „Kapitel Eins Neu“ erscheint im Eintrag, Seitenzahlen bleiben 1/2; weiterhin 2 Überschriften und 3 TOC-Absätze, Dokument 2 Seiten |

Screenshots: `shots/p2/p2-writer-fussnoten-fenster.png` (Register „Verweise“, zweite Fußnote am Seitenende),
`p2-writer-fussnoten-seite1.png`/`-seite2.png` (Fußnotenbereiche der Seiten 1 und 2),
`p2-writer-verzeichnis-fenster.png` (Verzeichnis und Marke), `p2-writer-verzeichnis-sprung.png` (Sprung),
`p2-writer-wieder-geoeffnet.png` (frisches Profil nach Import).

### 34.3 PDF-Druck

Aus der Druckvorschau mit Chromium erzeugt (`page.pdf`, `prefer_css_page_size=True`, `print_background=True`),
danach mit pypdf gelesen. Datei `downloads/p2/p2-writer.pdf` (23.474 B).

| Größe | Wert |
|---|---|
| Seiten | **2**, je A4 hoch (595,0 × 841,9 pt), wie die Vorschau |
| Seite 1 | Text „Kapitel Eins Neu“, „Absatz mit Fußnote.“, „1 Erste Fußnote“, Verzeichnis mit „Kapitel Eins Neu 1“ und „Kapitel Zwei 2“ |
| Seite 2 | Text „Kapitel Zwei“, „Mehr Text.“, „2 Zweite Fußnote“ |
| Marken | hochgestellte kleine Ziffern an der Überschrift (10,6 pt) und am Absatz (10,7 pt) auf der jeweiligen Seite, Fußnotentexte 12 pt |

### 34.4 DOCX-Gegenprüfung und Rundlauf

Gespeicherte Datei `downloads/p2/p2-writer.docx` (17.473 B). Gegenprüfung direkt im ZIP/XML und mit `python-docx`:

- Paket enthält `word/footnotes.xml`, Relationship und Content-Type-Eintrag für Fußnoten.
- `footnotes.xml`: 2 echte Fußnoten mit Nummern 1/2 und Texten „Erste Fußnote“, „Zweite Fußnote“; im Dokument
  2 `footnoteReference`.
- TOC: Feld `TOC \o "1-3" \h \z \u`, 2 `PAGEREF _TocStrudelN \h`, 2 Hyperlinks, 2 Textmarken, Füllpunkt-Einstellung.
- Styles vorhanden: `Heading3`, `TOC1`, `TOC2`, `TOCHeading`, `FootnoteText`, `FootnoteReference`.
- `python-docx` öffnet die Datei; Teile `/word/document.xml` und `/word/footnotes.xml`; Überschriften `Heading 1`
  = „Kapitel Eins Neu“ und „Kapitel Zwei“; TOC-Absätze „Kapitel Eins Neu\t1“ und „Kapitel Zwei\t2“.

Rundlauf in einem frischen Browserprofil: importierte Datei zeigt 2 Seiten, Marken 1/2, Texte „Erste Fußnote“ und
„Zweite Fußnote“, Seitenzuordnung 1/2, Verzeichnis mit Seiten 1/2 und ohne Dublette, Klick auf „Kapitel Zwei“
springt zur Überschrift; Druckvorschau 2 Seiten mit Fußnoten; keine JS-/Konsolenfehler.

### 34.5 Leerlauf

30 s nach dem Laden, Writer, Chromium; Heap aus `performance.memory` (MB), CPU-Anteil im Leerlauf:

| Fall | Heap nach 0 s | nach 30 s | nach +10 s | CPU | JS-Fehler |
|---|---|---|---|---|---|
| ohne Datei (Willkommen) | 3,14 | **2,48** | **2,48** | 0,13 % / 0,08 % | 0 |
| mit P2-Datei (2 Fußnoten, 2 TOC-Einträge) | 3,27 | **2,54** | **2,54** | 0,13 % / 0,06 % | 0 |

Kein Heap-Zuwachs zwischen 30 s und 40 s; Skript-, Layout- und Recalc-Zähler bleiben 0 (Recalc 0,0).

### 34.6 Prüfungen und offene Punkte

Core-Tests: **117 bestanden, 0 fehlgeschlagen**. P2-Skript auf der finalen Vorschau: **29/29 grün** (Fußnoten 8,
Verzeichnis 6, PDF 5, DOCX/Gegenprüfung 5, Rundlauf 5), keine JS-/Konsolenfehler. Paketgrößen in §1.

Offen: Word und LibreOffice wurden hier nicht gestartet; die echten Fußnoten und das TOC-Feld sind über die
XML-Struktur und `python-docx` belegt, nicht in einer Word-Oberfläche angesehen. Das Verzeichnis aktualisiert sich
auf Knopfdruck, nicht automatisch bei jeder Textänderung. Keine Produktionsseite, keine Commits.
## 35. Runde P3: Kommentare (Randnotizen) im Writer mit .docx-Rundlauf (25.12.2026)

Gemessen an der Vorschau nach Deploy P3 (`so-deploy-20261225-p3`,
https://strudeloffice-2lqdr6-preview.freebuff.site, Playwright/Chromium, Writer-Fenster 1280 × 900 für die
Kommentare, 1400 × 900 in P2). Skripte: `docs/p-messung/p3_writer.py` und `p3_idle.py`; Rohwerte
`p3-writer.json`, `p3-idle.json`; Dateien in `downloads/p3/`, Bilder in `shots/p3/`.

### 35.1 Änderungen am Produkt

- **Kommentarmodell:** `Document.comments` (`Comment { id, author, date, text, done, parent }`), Anker als
  `Run.comments` je Lauf; eine leere Auswahl wird als unsichtbarer Punkt-Anker an der Cursorstelle gehalten.
  Antworten sind eigene Kommentare mit `parent = Wurzel` (eine Ebene, ohne eigenen Anker). Nummern vergibt
  `comment_roots()` in Anker-Reihenfolge (1-basiert, nur Wurzeln); `normalize()` entfernt verwaiste Anker und
  unpassende Eltern. Methoden: `add_comment`, `add_comment_reply`, `remove_comment`, `set_comment_done`,
  `set_comment_text`.
- **Bedienung:** Register „Überprüfen“ mit „Neuer Kommentar“, „Kommentar löschen“, „Kommentare anzeigen“,
  „Markup anzeigen“ und der kleinen Einstellung „Autor“ (Standard „StrudelOffice“, im Browser unter
  `strudel.writer.comment_author` gemerkt). „Neuer Kommentar“ öffnet an der markierten Stelle bzw. am Cursor ein
  kleines Textfeld; Speichern legt das Kästchen an, Abbrechen verwirft den Entwurf. „Kommentar löschen“ löscht den
  aktiven Kommentar (bei einer Wurzel samt Antworten), die übrigen Nummern rücken nach. Antworten öffnen ein
  eigenes Feld im Kästchen. „Erledigt“ markiert den Kommentar (bleibt sichtbar, durchgestrichen), „Wieder öffnen“
  nimmt das zurück. Anlegen, Löschen, Erledigt-Markieren und Antworten sind über Rückgängig/Wiederholen abgedeckt.
- **Anzeige:** Breite Fenster (> 1120 px) zeigen die Kästchen am rechten Rand mit Nummer, Autor, Datum, Text,
  Antworten und Bedienknöpfen, verbunden durch SVG-Linien zur markierten Stelle; Kästchen werden nach Ankerhöhe
  gestapelt, damit sie sich nicht überlappen. Schmale Fenster (≤ 1120 px) zeigen sie als Liste unter der Seite.
  Klick auf ein Kästchen hebt es hervor, Klick auf die Markierung im Text hebt das Kästchen hervor; „Zur Stelle“
  scrollt zum Anker. „Kommentare anzeigen“ blendet Kästchen und Linien aus, „Markup anzeigen“ schaltet die
  eingefärbte Markierung im Text um.
- **Druck/PDF:** Die Druckseiten (`pages_html(doc, false)`) enthalten weder Kommentarmarken noch Punkt-Anker noch
  Kästchen; gedruckt wird nur der reine Text.
- **DOCX:** Export als echtes `word/comments.xml` (`w:comment` mit `w:author`, `w:initials`, `w:date`,
  `CommentText`, `annotationRef` und `w14:paraId` am letzten Absatz), `word/commentsExtended.xml`
  (`w15:commentEx` mit `paraId`, `paraIdParent` für Antworten, `done="1"`/`"0"`), `commentRangeStart`,
  `commentRangeEnd` und `commentReference` im Dokument; Antworten werden als eigene Kommentare am selben Anker
  ausgegeben. Relationen, Content-Types und Styles `CommentText`/`CommentReference` werden ergänzt. Import liest
  beide Teile, ordnet Antworten und den Erledigt-Zustand zu und versteht Punkt-Anker (Referenz ohne Textbereich).
- Keine neuen Abhängigkeiten; keine Änderung an P2-Funktionen.

### 35.2 Kommentare im Browser

Aufbau: ein Absatz mit drei Sätzen; Kommentar 1 auf „Erster Satz“, Kommentar 2 als Punkt-Anker an der Cursorstelle
vor „Zweiter Satz“, Antwort auf Kommentar 1, Erledigt-Markierung für Kommentar 1.

| Prüfung | Ergebnis |
|---|---|
| Standard-Autor | Eingabefeld „Autor“ = „StrudelOffice“ |
| Anlegen auf Auswahl | Kästchen 1, Nummer 1, Autor „StrudelOffice“, Text „Bitte prüfen.“; eine Markierung `.w-cmt-mark`; Modell-Lauf „Erster Satz“ mit `comments=[1]` |
| Anlegen am Cursor | Kästchen 2, Nummer 2, Autor „Anna Prüfer“, Text „Am Cursor.“; ein Punkt-Anker `.w-cmt-point` |
| Antwort | ein Eintrag mit `parent=1`, Autor „Bert“, Text „Antwort eins.“; im Kästchen 1 unter dem Text sichtbar, weiterhin 2 Kästchen/Nummern |
| Erledigt | Kommentar 1 mit Klasse `done`, bleibt sichtbar; Rückgängig öffnet, Wiederholen markiert erneut |
| Löschen | Kästchen 2 entfernt, Kästchen 1 bleibt Nummer 1; Rückgängig stellt Kästchen 2 mit Nummer 2 wieder her, Wiederholen löscht erneut, Rückgängig stellt wieder her |
| Anlegen rückgängig | Kommentar 3 angelegt (3 Kästchen), Rückgängig → 2, Wiederholen → 3, danach wieder 2 Kästchen |

Anzeige bei drei Fensterbreiten (Kästchen 1 und 2, je mit Antwort/Bedienung):

| Breite | Layout | Kästchenüberlappung | Linien |
|---|---|---|---|
| 1280 px | rechte Randspalte (`.w-work`), Kästchen rechts der Seite | keine | 2 SVG-Linien |
| 800 px | schmale Liste unter der Seite (`.w-work.narrow`), beide Kästchen unterhalb der Seite | keine | 0 |
| 480 px | schmale Liste unter der Seite, beide Kästchen unterhalb der Seite | keine | 0 |

Schalter: „Kommentare anzeigen“ aus → `#w-comments` und `#w-cmt-svg` mit `display: none`, wieder an → sichtbar.
„Markup anzeigen“ aus → Klasse `no-markup`, Markierung transparent; wieder an → farbig. Klick auf Kästchen 2
setzt `active` an Kästchen 2; Klick auf die Textmarke 1 setzt `active` an Kästchen 1 (und entfernt es von 2).
„Zur Stelle“ bei Kommentar 2 scrollt aus Seitenende zurück zum Punkt-Anker (sichtbar im Fenster) und hebt
Kästchen 2 hervor.

Screenshots: `shots/p3/p3-writer-review-leer.png` (Register „Überprüfen“ mit Kommentar-Werkzeugen und Autor),
`p3-writer-kommentare-1280.png` (beide Kästchen mit Linien, Antwort und Erledigt-Zustand),
`p3-writer-1280.png`, `p3-writer-800.png`, `p3-writer-480.png` (Anzeige ohne Überlappung).

### 35.3 PDF-Druck ohne Kommentare

Aus der Druckvorschau mit Chromium erzeugt (`page.pdf`, `prefer_css_page_size=True`, `print_background=True`),
danach mit pypdf gelesen. Datei `downloads/p3/p3-writer.pdf` (7.845 B, 1 Seite).

| Prüfung | Ergebnis |
|---|---|
| Druckvorschau | 0 Kommentarkästchen, 0 Marken/Punkt-Anker |
| PDF-Text | enthält „Erster Satz mit Hinweis.“, „Zweiter Satz.“, „Dritter Satz.“ |
| Kommentare im PDF | keine Treffer für „Bitte prüfen.“, „Am Cursor.“, „Antwort eins.“, „StrudelOffice“, „Anna Prüfer“, „Bert“ |

Screenshot der Vorschau: `shots/p3/p3-writer-druck.png`.

### 35.4 DOCX-Gegenprüfung, Fremdimport und Rundlauf

Gespeicherte Datei `downloads/p3/p3-writer.docx` (17.044 B). Gegenprüfung direkt im ZIP/XML und mit `python-docx`:

- Paket enthält `word/comments.xml` und `word/commentsExtended.xml`, Relationship- und Content-Type-Einträge;
  Styles `CommentText` und `CommentReference` vorhanden.
- `comments.xml`: 3 echte `w:comment` (Wurzeln „Bitte prüfen.“ von „StrudelOffice“, „Am Cursor.“ von
  „Anna Prüfer“, Antwort „Antwort eins.“ von „Bert“), alle mit Datum (ISO-Zeitstempel) und Initialen.
- `document.xml`: 3 `commentRangeStart`, 3 `commentRangeEnd`, 3 `commentReference` (Bereich für Kommentar 1,
  Punkt-Anker für Kommentar 2, Antwort am selben Anker wie Kommentar 1).
- `commentsExtended.xml`: 3 `w15:commentEx`; die Antwort hat `paraIdParent`, Kommentar 1 `done="1"`, Kommentar 2
  und Antwort `done="0"`.
- `python-docx` öffnet die Datei und liest 3 Kommentare mit Autoren „StrudelOffice“, „Anna Prüfer“, „Bert“ und
  den Texten „Bitte prüfen.“, „Am Cursor.“, „Antwort eins.“.

Fremddatei `downloads/p3/p3-fremd.docx`, mit `python-docx` erzeugt (`Document.add_comment`, zwei Absätze,
Autoren „Erika Fremd“ und „Max Mustermann“, Texte „Fremder Kommentar“ und „Zweite Anmerkung“): Import in frischem
Profil zeigt 2 Kästchen mit Nummern 1/2, Autoren und Texten; die Kommentare sitzen an Absatz 1 bzw. Absatz 2
(nicht vertauscht), beide Anker sind markiert. (python-docx vergibt Kennungen ab 0; die Anzeige nummeriert
fortlaufend ab 1.) Keine JS-/Konsolenfehler. Screenshot: `shots/p3/p3-writer-import-fremd.png`.

Rundlauf: `p3-writer.docx` in frischem Browserprofil geöffnet. Angezeigt werden 2 Kästchen mit Nummern 1/2,
Autoren „StrudelOffice“ und „Anna Prüfer“, Texten „Bitte prüfen.“ und „Am Cursor.“, die Antwort „Bert / Antwort
eins.“ unter Kästchen 1; Kommentar 1 ist erledigt (`done`), Kommentar 2 offen. Das Modell hat 3 Kommentare
(`parent=1` für die Antwort, `done=true` für Kommentar 1); die Anker liegen wieder auf „Erster Satz“ (Bereich)
und als Punkt-Anker an der Cursorstelle. Keine JS-/Konsolenfehler. Screenshot: `shots/p3/p3-writer-rundlauf.png`.

Was `.docx` nicht hergibt und daher benannt wird: Kommentare sind nur an Absatzläufen des Writers verankert
(keine Kommentare in Tabellen, Kopf-/Fußzeilen oder Textfeldern); die Antwort-Ebene wird über
`commentsExtended.xml` (Word 2013+) abgebildet, ältere Programme ohne diesen Teil zeigen Antworten als einzelne
Kommentare am selben Anker. Die Rechteck-/Linienanordnung der Randspalte ist reine Anzeige und wird nicht
gespeichert. Ob Word oder LibreOffice die Datei in ihrer Oberfläche ohne Hinweis öffnen, wurde hier nicht
geprüft (Word/LibreOffice nicht gestartet); belegt sind XML-Struktur und `python-docx`.

### 35.5 Leerlauf

30 s nach dem Laden, Writer, Chromium; Heap aus `performance.memory` (MB), CPU-Anteil im Leerlauf:

| Fall | Heap nach 0 s | nach 30 s | nach +10 s | CPU | JS-Fehler |
|---|---|---|---|---|---|
| ohne Datei (Willkommen) | 3,27 | **2,58** | **2,58** | 0,17 % / 0,23 % | 0 |
| mit P3-Datei (2 Kommentare, 1 Antwort, 2 Marken) | 3,39 | **2,63** | **2,63** | 0,19 % / 0,09 % | 0 |

Kein Heap-Zuwachs zwischen 30 s und 40 s; Skript-, Layout- und Recalc-Zähler bleiben 0. Der Wert liegt wie in P2
bei etwa 2,6 MB (rund 0,1 MB über P2, vor allem durch die Kommentarleiste).

### 35.6 Prüfungen und offene Punkte

Core-Tests: **119 bestanden, 0 fehlgeschlagen** (davon 2 neue: Kommentar-Modell und DOCX-Rundlauf mit
`comments.xml`/`commentsExtended.xml`). P3-Skript auf der finalen Vorschau: **36/36 grün** (Anlegen/Autor/Antwort/
Erledigt/Undo 11, Anzeige 480/800/1280 7, Schalter/Klick/Sprung 4, PDF 1, DOCX/Gegenprüfung 5, Fremdimport 4,
Rundlauf 4), keine JS-/Konsolenfehler. Paketgrößen in §1 (wasm 1.665.207 B, gzip 646.167 B; css 98.245 B;
Rust-Zeilen 35.639).

Offen: Word und LibreOffice wurden nicht gestartet; die Kommentare, Antworten und der Erledigt-Zustand sind über
XML und `python-docx` belegt, nicht in einer Word-Oberfläche angesehen. Kommentare in Tabellen, Kopf-/Fußzeilen
und Textfeldern werden nicht unterstützt; importierte Kommentar-Kennungen werden unverändert übernommen (die
Anzeige nummeriert fortlaufend). Keine Produktionsseite, keine Commits, kein Push.

## §36 Änderungen verfolgen (P4) – Fassung P4b (25.12.2026)

- Register „Überprüfen“: Schalter „Änderungen verfolgen“ (an/aus) mit sichtbarem Zustand, Autor (Standard „StrudelOffice“, änderbar), Anzeigearten „Alle Markierungen“, „Ohne Markierungen“, „Original“; „Vorherige/Nächste Änderung“, „Übernehmen“, „Ablehnen“, „Alle übernehmen“, „Alle ablehnen“.
- Modell: `Run.revision: Option<Revision>` (Art Ins/Del, Kennung, Autor, Datum), `Document.rev_next`; Methoden `apply_revision`, `accept_all_revisions`, `reject_all_revisions`, `accept_revision_at`, `reject_revision_at`.
- Aufzeichnung in `writer_ui.rs`: Vergleich pro Eingabe mit Sonderfall markierter Text (alte Auswahl = gelöschter Bereich, neuer Text an ihrer Stelle), Koaleszenz über `adjacent_rev` (Tippen an derselben Stelle ergibt einen Block), bereits eingefügte und danach gelöschte Zeichen verschwinden ohne Löschmarke (`flat_rev_kinds`), Enter-/Absatzmarken werden ignoriert, unsichtbare Läufe bleiben als `<span class="w-rev-hidden">` im DOM erhalten; nach jeder Eingabe bei aktiver Aufzeichnung wird neu gezeichnet, der Caret nach Wiedereinfügen gelöschten Texts um `del_len` verschoben.
- Übernehmen/Ablehnen wirken auf die erste Änderung, wenn keine ausgewählt ist; „Alle“ auf alle; Undo/Redo stellt den Stand wieder her.
- Anzeige: `w-ins` unterstrichen, `w-del` durchgestrichen, `w-rev-hidden` (display:none) für die ausgeblendete Gegenseite; „Nächste/Vorherige“ mit Umlauf markiert den Bereich.
- Druck/PDF gibt den Endstand ohne Markierungen aus.
- DOCX-Export: echte `w:ins`/`w:del` mit `w:delText`, Autor, Datum, Kennung; Import liest `w:ins`/`w:del`/`w:delText` über `collect_items(..., rev_ctx)` mit Autor und Datum.

**Browserprüfung auf der Vorschau** (`docs/p-messung/p4_writer.py`, Chromium über Playwright, echte Klicks und Tastatur; Rohwerte `docs/p-messung/p4-writer.json`): **38/38 grün, 0 JS-/Konsolenfehler**. Abgedeckt: Autor/Schalter; Tippen (Zeichen, Wort mitten im Satz, ganzer Satz am Ende, zwei Absätze, Absatzgrenzen); Löschen eingefügten Texts; Ausschneiden/Einfügen; Ersetzen „Zwei“ → „ZweiPlus“ als `del "Zwei"` + `ins "ZweiPlus"` mit Autor/Datum; mehrere Änderungen und zweiter Durchgang nach „Alle übernehmen“; Übernehmen/Ablehnen einzeln und alle mit Textvergleich (Alle-Ansicht „Eins ZweiZweiPlus Drei“, Endtext „Eins ZweiPlus Drei“, Original „Eins Zwei Drei“) und Undo; Anzeigearten; Springen; Druck/PDF (1 Seite, Text „Eins ZweiPlus Drei“, 0 Markierungen); Anzeige 1280/800/480 px ohne Überlappung/Überlauf, Seite passt.

**DOCX** (`downloads/p4/p4-writer.docx`, 14.455 B): `document.xml` enthält `w:ins` „ZweiPlus“ und `w:del` mit `<w:delText>` „Zwei“, beide von „Anna Prüfer“ mit ISO-Datum, in der Reihenfolge `r, del, ins, r`; `python-docx` öffnet die Datei. Fremddatei (mit `python-docx` gebaut: `w:ins` „neu “, `w:del`/`w:delText` „alt “ von „Erika Fremd“) wird gelesen und angezeigt; Ablehnen ergibt „Fremder alt Text bleibt.“, Übernehmen „Fremder neu Text bleibt.“. Rundlauf in frischem Profil: Markierungen und Autoren wieder da, „Alle übernehmen“ ergibt „Eins ZweiPlus Drei“, erneut gespeichert und in frischem Profil geöffnet ebenfalls „Eins ZweiPlus Drei“ ohne Markierungen.

**Leerlauf** (`docs/p-messung/p4_idle.py`, 30 s + 10 s, `docs/p-messung/p4-idle.json`): Heap 3,18 → 2,52 → 2,52 MB ohne Datei und 3,39 → 2,60 → 2,60 MB mit P4-Datei, kein Zuwachs zwischen 30 s und 40 s, CPU 0,20 %/0,11 % bzw. 0,19 %/0,12 %, 0 Fehler.

**Core-Tests**: 122 bestanden, 0 fehlgeschlagen (3 neue: `revisions_insert_delete_accept_reject_all`, `revisions_accept_and_reject_one_by_one`, `revisions_export_import_and_accept_roundtrip`).

**Screenshots** in `shots/p4/`: `p4-track-markierungen.png`, `p4-view-all.png`, `p4-view-final.png`, `p4-view-original.png`, `p4-next-change.png`, `p4-accept-all.png`, `p4-druck.png`, `p4-writer-480.png`; dazu `p4-import-fremd.png`, `p4-rundlauf.png`.

Vorschau: Deploy `so-deploy-20261226-p4b-r7` (published), https://strudeloffice-2lqdr6-preview.freebuff.site. Keine Produktionsseite, keine Commits, kein Push.

Offen/Grenzen: Word/LibreOffice nicht gestartet (DOCX über XML und `python-docx` belegt); nur Text, keine Formatänderungen und keine Absatzmarken (reine Enter-Änderungen werden nicht aufgezeichnet); die Aufzeichnung arbeitet weiterhin mit einem Textvergleich pro Eingabe, ergänzt um den Auswahlfall bei markiertem Text; kein Test mit mehreren gleichzeitigen Nutzern/Autoren.

## §37 Änderungen verfolgen mit Formaten und Absatzmarken (P5, 25.12.2026)

- **Modell** (`writer.rs`): `Run.format_rev` (Zeichenformat: Fett, Kursiv, Unterstreichen, Durchstreichen, Schriftart, Schriftgröße, Schriftfarbe, Markierung) mit alten Werten in `FormatPatch`, `Paragraph.format_rev` (Ausrichtung, Formatvorlage) mit `ParaFormatPatch`, `Paragraph.mark_rev` (Absatzmarke Ins/Del mit `old_paras`); Kennungen aus `rev_next`.
- **Aufzeichnung** (`writer_ui.rs`): `apply_patch`/`apply_align`/`apply_style` schreiben bei eingeschaltetem Verfolgen `format_rev` statt direkt zu ändern; bestehende Markierung wird fortgeschrieben (alter Wert bleibt der erste). Enter (Absatzzahl +1) ergibt Absatzmarke Ins auf dem neuen Absatz, Rücktaste am Absatzanfang (Absatzzahl −1) ergibt Absatzmarke Del mit beiden Absätzen in `old_paras`. Text- und Formatänderungen wirken gemischt.
- **Anzeige**: „Alle Markierungen“ zeigt neue Formatierung, Randnotiz mit den Änderungen (z. B. „fett geändert · Schriftgröße 16 · Ausrichtung zentriert“, „¶ Absatz eingefügt“, „¶ Absatz gelöscht“) und umbricht innerhalb der Seitenbreite; „Ohne Markierungen“ zeigt neue Formatierung ohne Notizen; „Original“ zeigt alte Formatierung (`with_old_format`) und stellt gelöschte Absatzmarken wieder her. Randnotizen sind `contenteditable=false` und nicht Teil des Modelltexts.
- **Übernehmen/Ablehnen**: einzeln und alle für Text, Zeichenformat, Absatzformat und Absatzmarken, mit Undo/Redo. Absatzmarke Ins ablehnen führt die aktuellen Absätze zusammen (spätere Text-/Formatänderungen bleiben als eigene Markierungen erhalten), Absatzmarke Del ablehnen stellt beide Absätze wieder her. Druck/PDF zeigt den Endstand ohne Notizen.
- **DOCX**: Export `w:rPrChange` mit alter `w:rPr`, `w:pPrChange` mit alter `w:pPr` (Ausrichtung, Formatvorlage) sowie `w:rPr/w:ins` bzw. `w:rPr/w:del` in `w:pPr` mit Autor und Datum; Import liest alle vier und führt `w:del`-Absatzmarken mit dem Folgeabsatz zusammen. Absatzmarken-Ins und -Del im Export in Core-Test geprüft.

**Browserprüfung auf der Vorschau** (`docs/p-messung/p5_writer.py`, Chromium über Playwright, echte Klicks/Tastatur; Rohwerte `docs/p-messung/p5-writer.json`): **37/37 grün, 0 JS-/Konsolenfehler**. Abgedeckt: Fett, Kursiv, Unterstreichen, Schriftart, Schriftgröße, Schriftfarbe, Ausrichtung und Formatvorlage je einmal mit altem Wert und Notiz; Format über Auswahl über zwei Absätze; Anzeigearten mit Formatvergleich (neu fett/Georgia/rot/zentriert, Original normal/schwarz/links); Absatz- und Zeichenformat einzeln übernehmen/ablehnen mit Undo; alle übernehmen/ablehnen mit Text- und Formatvergleich; Enter und Absatz löschen mit Absatzzahl 1/2 und Textvergleich, einzeln und alle; Mischbetrieb Text + Fett + Ausrichtung + Enter; Springen; Druck/PDF (1 Seite, Endtext „Hallo schöne Welt“/„Neu“, fett, 0 Marken); Randnotizen innerhalb der Seitenbreite; 1280/800/480 px ohne Überlappung/Überlauf, Seite passt.

**DOCX** (`downloads/p5/p5-writer.docx`, 14.996 B): `document.xml` enthält 1×`w:rPrChange`, 1×`w:pPrChange`, 1×Absatzmarke `w:rPr/w:ins` und 3 Text-`w:ins`, jeweils mit „Anna Prüfer“ und ISO-Datum; `python-docx` öffnet die Datei. Fremddatei (python-docx, `w:rPrChange` alt nicht fett, `w:pPrChange` alt links, Absatzmarke `w:del`, Autor „Erika Fremd“) wird importiert und angezeigt; Ablehnen ergibt 2 Absätze „Fremd fett“/„ Zweiter“ (nicht fett, links), Übernehmen 1 Absatz „Fremd fett Zweiter“ (fett, zentriert). Rundlauf in frischem Profil: Format- und Absatzmarken mit Autor und Notizen wieder da; „Alle übernehmen“ ergibt „Hallo schöne Welt“/„Neu“ (fett, zentriert, 2 Absätze), erneut gespeichert und in frischem Profil geöffnet gleich.

**Leerlauf** (`docs/p-messung/p5_idle.py`, 30 s + 10 s, `docs/p-messung/p5-idle.json`): Heap 3,21 → 2,53 → 2,53 MB ohne Datei und 3,45 → 2,63 → 2,63 MB mit P5-Datei (5 sichtbare Marken, 3 Format-/Absatzmarken im Modell); kein Zuwachs zwischen 30 s und 40 s (2,759 MB → 2,755 MB), CPU 0,18 %/0,10 % bzw. 0,19 %/0,27 %, 0 Fehler.

**Core-Tests**: 125 bestanden, 0 fehlgeschlagen (3 neue: `revisions_format_change_accept_reject_single_and_all`, `revisions_paragraph_format_alignment_style_and_marks`, `docx::revisions_format_and_paragraph_mark_roundtrip`).

**Reparaturen** während der Prüfung: Absatznotizen wurden in „Alle Markierungen“ nicht angezeigt (`tracked_view_doc` löschte Marken auch dort); „Alle ablehnen“ ließ Textänderungen in wiederhergestellten Absätzen stehen (Warteschlange in `reject_all_revisions`); Absatzmarke-Ins-Ablehnen verlor spätere Textänderungen (jetzt Zusammenführen der aktuellen Absätze); Randnotiz lief über die Seitenbreite hinaus (Umbruch in `web/styles.css`).

**Screenshots** in `shots/p5/`: `p5-track-markierungen.png`, `p5-view-all.png`, `p5-view-final.png`, `p5-view-original.png`, `p5-next-change.png`, `p5-accept-all.png`, `p5-druck.png`, `p5-writer-480.png`, `p5-import-fremd.png`, `p5-rundlauf.png`.

Vorschau: Deploy `so-deploy-20261226-p5-r5`, https://strudeloffice-2lqdr6-preview.freebuff.site. Keine Produktionsseite, keine Commits, kein Push.

Offen/Grenzen: Word/LibreOffice nicht gestartet (DOCX über XML und `python-docx` belegt); der Browser-Exportlauf prüft `w:rPrChange`, `w:pPrChange` und Absatzmarke `w:ins`, Absatzmarke `w:del` ist im Core-Test (`docx::revisions_format_and_paragraph_mark_roundtrip`) belegt; kein Test mit mehreren gleichzeitigen Nutzern/Autoren.

## 38. P6: Calc Datenüberprüfung mit xlsx-Rundlauf

- **Modell** (`crates/strudel-core/src/calc.rs`): `Sheet.validations: Vec<DataValidation>` (eine Regel je Bereich, `range [r1,c1,r2,c2]`), Arten `list`, `whole`, `decimal`, `textLength`, `date`, `custom`, Bedingungen zwischen/größer/kleiner/gleich (plus ungleich, ≥, ≤, nicht zwischen), Grenzen `formula1`/`formula2`, Auswahlliste fest (`"A,B,C"`) oder als Bereich (`A1:A3`), `show_dropdown`, `show_error`, Eingabemeldung (`prompt_title`/`prompt`), Fehlermeldung (`error_title`/`error`), Stil `stop`/`warning`/`information`. Leere Eingaben sind gültig. `validation_text_ok`/`validation_ok` prüfen Liste (Groß-/Kleinschreibung und Zahlen tolerant), ganze Zahl (auch 5,5 wird abgelehnt), Dezimal, Textlänge, Datum (Seriennummer oder Datumstext) und eigene Formel (`eval_condition` mit relativen Bezügen).
- **Oberfläche** (`crates/strudel-web/src/calc_ui.rs`, `web/styles.css`): Register „Daten“ → Knopf „Datenüberprüfung“ öffnet `#dv-dialog` für den markierten Bereich mit allen Regelarten, Bereichsfeld, Eingabe- und Fehlermeldung, Stil, Häkchen „Pfeil anzeigen“ und „Fehlerhinweis nach Eingabe anzeigen“; bestehende Regel wird beim Öffnen gezeigt, Regeln lassen sich anlegen, ändern (inkl. Bereich), löschen und mit „Regeln prüfen“ prüfen. Eingabemeldung erscheint als Leiste `#calc-dv-prompt` über dem Blatt. Auswahlliste zeigt an der aktiven Zelle einen Pfeil (`.calc-dv-btn`), das Aufklappen (`.calc-dv-panel`) setzt den Wert. Stopp verwirft die Eingabe und hält die Auswahl auf der Zelle, Warnung fragt mit „Ja/Abbrechen“ (Ja übernimmt), Information nimmt an und zeigt den Hinweis. Verletzte gewählte Zellen und Treffer von „Regeln prüfen“ sind dezent rot umrandet (`.dv-invalid`, nur `box-shadow`, kein Layoutversatz); Druck zeigt keine Markierungen. Regeln werden als `CalcChange::Validations` in Undo/Redo geführt und bleiben bei Einfügen/Füllen/Löschen/Undo am Bereich. Der Füllgriff ist jetzt per Maus greifbar (`pointer-events: auto`), damit Füllen mit Regeln zusammenwirkt. „Verschobene Bereiche“ werden über das editierbare Bereichsfeld abgebildet (Zeilen-/Spalten-Einfügen gibt es in Calc nicht).
- **xlsx** (`crates/strudel-core/src/xlsx.rs`): Export schreibt je Blatt `<dataValidations count=…>` mit `type`, `operator`, `formula1`/`formula2`, `allowBlank`, `showDropDown` (Excel-Semantik: `0` = Pfeil an, `1` = Pfeil aus), `showErrorMessage`, `showInputMessage`, `promptTitle`/`prompt`, `errorTitle`/`error`, `errorStyle`, `sqref`; Listenwerte als `"A,B,C"`, eigene Formeln ohne führendes `=`. Import liest alle Attribute und Formeln, erzeugt je sqref-Teilbereich eine Regel und führt Datenüberprüfungen nicht mehr unter „nicht übernommen“.
- **Core-Tests**: 128 bestanden, 0 fehlgeschlagen (3 neue: `calc::tests_dv::data_validation_list_inline_and_range`, `calc::tests_dv::data_validation_whole_decimal_length_date_custom`, `xlsx::tests_dv_xlsx::data_validation_export_import_roundtrip`).

**Browserprüfung auf der Vorschau** (`docs/p-messung/p6_calc.py`, Chromium über Playwright, echte Klicks/Tastatur; Rohwerte `docs/p-messung/p6-calc.json`): **106/106 grün, 0 JS-/Konsolenfehler** (Hauptlauf, Fremdimport, Rundlauf). Abgedeckt: Dialog für markierten Bereich und bestehende Regel mit allen Feldern/Häkchen; Anlegen, Ändern der Fehlermeldung und des Bereichs (C2:C5 → C2:C6), Löschen und Rückgängig (Löschen und Anlegen rückgängig, andere Regeln bleiben); Auswahlliste mit Pfeil, Aufklappen, Auswahl „In Arbeit“, getippter gültiger Wert, Bereichsquelle A2:A4, Häkchen Pfeil aus und Fehlerhinweis aus; jede Regelart (Ganze Zahl zwischen 1–10 mit 0/5,5 abgelehnt, Dezimal > 2,5, Textlänge 2–5, Datum 2025, Eigene Formel `=LÄNGE(G2)<=5`); alle drei Fehlerstile (Stopp mit altem Wert, Warnung mit Abbrechen und Ja, Information mit Annahme und Hinweis); Eingabemeldung erscheint/verschwindet; Markierung der gewählten verletzten Zelle; „Regeln prüfen“ markiert C3, C4, H2, I2 (in P7 korrigiert: K2 mit abgeschaltetem Fehlerhinweis wird nicht mehr markiert) und nicht die gültigen Zellen; Einfügen (50/-3), Füllen (50 nach C5), Löschen, Rückgängig und erneute Regelprüfung; Druck ohne Markierungen; 1280/800/480 px ohne Überlappung/Überlauf, Blatt und Dialog passen.

**xlsx und Fremdimport**: `downloads/p6/p6-calc.xlsx` (13.014 B) enthält 10 `dataValidation`-Einträge; XML-Prüfung und `openpyxl` bestätigen Typen `list`, `whole`, `decimal`, `textLength`, `date`, `custom`, `operator`, `formula1`/`formula2`, `showDropDown="0"`/`"1"`, `showErrorMessage="0"` für K2, `errorStyle` stop/warning/information, `promptTitle`/`prompt`, `errorTitle`/`error` und alle `sqref`. Mit `openpyxl` erzeugte Fremddatei `downloads/p6/p6-fremd.xlsx` (5.176 B, Liste C2:C10, Ganze Zahl D2:D5/Warnung, Formel E2:E5/Information) wird importiert und im Fenster vollständig angezeigt; Liste, Auswahl, Warnung und Information verhalten sich wie vorgegeben. Rundlauf: `p6-calc.xlsx` in frischem Profil geöffnet, 10 Regeln, B2-Regel vollständig, Auswahl setzt „Fertig“, Stopp blockt „Gesperrt“, C2 lehnt 99 ab, Warnung H2 übernimmt „Eventuell“, K2 ohne Pfeil/Fehlerhinweis nimmt Z an.

**Leerlauf** (`docs/p-messung/p6_idle.py`, 30 s + 10 s, `docs/p-messung/p6-idle.json`): Heap 3,20 → 2,52 → 2,52 MB ohne Datei und 3,43 → 2,61 → 2,61 MB mit P6-Datei (10 Regeln); kein Zuwachs zwischen 30 s und 40 s, CPU 0,11 %/0,01 % bzw. 0,16 %/0,01 %, 0 Fehler.

**Reparaturen** während der Prüfung: `kind`-Auswahl im Dialog hatte ein überzähliges Anführungszeichen (gespeicherte Regelart fiel auf „Auswahlliste“ zurück); Enter hielt die Auswahl nach abgelehnter Eingabe nicht auf der Zelle (Stopp/Warnung); Füllgriff war wegen `pointer-events: none` nicht greifbar; Prüfmarkierungen wurden nach Einfügen/Füllen/Löschen zurückgesetzt.

**Screenshots** in `shots/p6/`: `p6-dialog.png`, `p6-liste.png`, `p6-auswahl.png`, `p6-warnung.png`, `p6-info.png`, `p6-pruefen.png`, `p6-druck.png`, `p6-import-fremd.png`, `p6-rundlauf.png`, `p6-calc-800.png`, `p6-calc-480.png`, `p6-dialog-480.png`.

Vorschau: Deploy `so-deploy-20261226-p6` mit Nachbesserungen `r2`–`r5` (zuletzt `so-deploy-20261226-p6-r5`), https://strudeloffice-2lqdr6-preview.freebuff.site. Keine Produktionsseite, keine Commits, kein Push.

Offen/Grenzen: Excel/LibreOffice nicht gestartet (xlsx über XML und `openpyxl` belegt); Zeilen-/Spalten-Einfügen gibt es im Calc nicht, „verschobene Bereiche“ sind über das editierbare Bereichsfeld im Dialog abgedeckt; „Regeln prüfen“ prüfte in P6 noch Regeln mit abgeschaltetem Fehlerhinweis (K2 wurde als Verstoß markiert); in P7 korrigiert: Regeln mit `show_error=false` werden weder angemahnt noch markiert, die Eingabeprüfung bleibt dort wie in Excel aus.

## §39 Zeilen und Spalten einfügen und löschen (P7, 26.12.2026)

- **Rechenkern** (`crates/strudel-core/src/calc.rs`): `SheetOp` (`InsertRows`/`DeleteRows`/`InsertCols`/`DeleteCols` mit Position und Anzahl), `adjust_range_op` und `transform_refs`; `Workbook::apply_sheet_op` bzw. `insert_rows`/`delete_rows`/`insert_cols`/`delete_cols`. Zellen, Formate, Spaltenbreiten, Zeilenhöhen, Verbünde, Druckbereich, Diagramm-Datenbereiche (`r0/c0/r1/c1`), bedingte Formatierungen (inkl. Datenbalken und Formel-Ausdrücke), Datenüberprüfungen (Bereich, Listenquelle als Bereich, eigene Formel) und Pivot-Quellen (`source_sheet` + `r0/c0/r1/c1`) wandern mit. Formeln auf allen Blättern werden angepasst: unqualifizierte Bezüge nur auf dem Zielblatt, `Blatt!`/`'Mein Blatt'!` nur bei passendem Zielblatt; `$`-Markierungen bleiben erhalten; Texte in Anführungszeichen und Funktionsnamen bleiben unangetastet. Bereiche wachsen/schrumpfen wie in Excel (`A1:A5` nach Löschen von Zeile 5 → `A1:A4`, `A2:A5` nach Einfügen vor Zeile 5 → `A2:A6`); Bezüge auf gelöschte Zellen werden zu `#BEZUG!`, vollständig gelöschte Bereiche, Diagramme/Regeln/Pivot-Verknüpfungen entfallen. Die Formel-Sprache kennt dafür nun Fehlerliterale wie `=#BEZUG!+1` (Tokenizer/Parser/Evaluator), sodass gelöschte Bezüge auch als `#BEZUG!` angezeigt werden.
- **Oberfläche** (`crates/strudel-web/src/calc_ui.rs`, `lib.rs`): Register „Start“ erhält die Gruppe „Zeilen & Spalten“ mit den vier Knöpfen „Zeilen einfügen“, „Zeilen löschen“, „Spalten einfügen“, „Spalten löschen“. Bei markiertem Bereich werden so viele ganze Zeilen/Spalten eingefügt bzw. gelöscht, wie markiert sind; eingefügt wird an der ersten markierten Zeile/Spalte. Rechtsklick auf eine Spalten- oder Zeilen-Kopfzelle öffnet ein eigenes Kontextmenü („Spalten einfügen/löschen“ bzw. „Zeilen einfügen/löschen“ plus Breite/Höhe); eine Markierung über mehrere Zeilen/Spalten bleibt dabei erhalten, sonst wird die angeklickte Kopfzeile/-spalte gewählt.
- **Rückgängig/Wiederholen**: neuer `CalcChange::Structure` sichert **alle Blätter** (wegen Formeln und Pivot-Quellen auf anderen Blättern), Auswahl und Autofilter-Zustand. Ein Einfügen/Löschen ist genau ein Undo-Schritt; Objekte, Formate, Breiten/Höhen, Verbünde, Druckbereich, Formeln und Filter kehren gemeinsam zurück. Der Autofilter-Bereich und seine erlaubten Spalten werden bei Strukturänderungen mitgeführt und die sichtbaren Zeilen neu berechnet; Undo stellt auch den Filterstand vor der Änderung wieder her.
- **P6-Kleinigkeit**: „Regeln prüfen“ überspringt Regeln mit ausgeschaltetem Fehlerhinweis (`show_error=false`); solche Zellen werden nicht mehr rot markiert, die Eingabeprüfung bleibt dort weiterhin aus (K2 in P6-Test angepasst).

**Core-Tests** (`cargo test -p strudel-core`): **133 bestanden, 0 fehlgeschlagen** (128 alte + 5 neue in `calc::tests_p7`: `transform_refs_insert_delete_simple`, `insert_row_moves_cells_formats_and_formulas`, `insert_cols_moves_ranges_charts_conditionals_validations_and_pivot`, `delete_rows_removes_or_shrinks_tables_and_gives_ref_error`, `delete_cols_and_fully_deleted_objects`). Abgedeckt: relative/absolute Bezüge, Bereiche, Summen, qualifizierte Blattbezüge, Texte/Funktionsnamen, Zell-/Format-/Breiten-/Höhen-/Verbund-/Druckbereichswanderung, Diagramme, bedingte Formatierungen, Datenbalken, Datenüberprüfung (Bereich + Listenquelle + eigene Formel), Pivot-Quelle, `#BEZUG!`-Anzeige und -Auswertung.

**Browserprüfung auf der Vorschau** (`docs/p-messung/p7_calc.py`, Chromium/Playwright, echte Klicks/Tastatur; Rohwerte `docs/p-messung/p7-calc.json`, Datei `downloads/p7/p7-calc.xlsx`): **67/67 grün, 0 JS-/Konsolenfehler**. Abgedeckt: Datenbalken/Formel-CF, Datenüberprüfung mit Bereichsquelle, Pivot-Anlage, „Regeln prüfen“ (K2 markiert, J2 mit Fehlerhinweis aus nicht), Einfügen einer Zeile über Start-Knopf mit allen Formeltexten (`C3=B3*2`, `C4=SUMME(B3:B4)`, `B6=SUMME(B3:B5)`, `D6=B6*1`), Datenbalken C3:C5, CF-Formel `B3>15`, Datenüberprüfung A3:A5 mit Quelle F3:F5, Pivot A1:F6, Kontextmenü Spalte löschen → `#BEZUG!` in B3/C3/B4/C4/B6, Formeltext `=#BEZUG!*2`, Datenbalken/Formel/DV-/Pivot-Grenzen beim Löschen, Undo/Redo mehrfach inkl. CF/DV/Pivot/Filter, Kopieren/Einfügen, Ausschneiden/Einfügen, Füllen, Autofilter (auch mit Einfügen und Filter-Neuberechnung), Text in Spalten, Kontextmenü Zeile einfügen/löschen, Knopf Zeilen löschen, Mehrfachauswahl (3 Zeilen → 3 Zeilen, 2 Spalten → 2 Spalten), Knopf Spalten löschen, Anzeige 480/800/1280 px ohne Überlauf/Überlappung (bei 480 die vier Knöpfe über „Mehr“ erreichbar), Rundlauf in frischem Profil.

**xlsx**: `downloads/p7/p7-calc.xlsx` (13.560 B) enthält nur die üblichen Teile (kein Sonderteil für Einfügen/Löschen); XML und `openpyxl` bestätigen Formeln `C3=B3*2`, `C4=SUMME(B3:B4)`, `B6=SUMME(B3:B5)`, `D3=B3*3`, `dataValidation` mit `sqref` A3:A5 (Liste aus F3:F5), J3 (ohne Fehlerhinweis) und K3 (Information). Nach dem Öffnen in frischem Profil stimmen Werte, Formeltexte, Dialogbereich A3:A5, Quelle F3:F5 und die Auswahlliste (Apfel/Birne/Kirsche). Excel/LibreOffice wurden nicht gestartet; belegt sind XML und `openpyxl`.

**Leerlauf** (`docs/p-messung/p7_idle.py`, 30 s + 10 s, `docs/p-messung/p7-idle.json`): Heap 3,11 → 2,45 → 2,44 MB ohne Datei und 3,37 → 2,55 → 2,55 MB mit P7-Datei (3 Regeln), kein Zuwachs zwischen 30 s und 40 s, CPU 0,08 %/0,17 % bzw. 0,19 %/0,01 %, 0 Fehler.

**Screenshots** in `shots/p7/`: `p7-kontextmenue.png`, `p7-zeile-eingefuegt.png`, `p7-spalte-geloescht-bezug.png`, `p7-undo.png`, `p7-pruefen.png`, `p7-pruefen-dialog.png`, `p7-start-480.png`, `p7-rundlauf.png`.

**Paket** (Release, `wasm-opt -Os`): wasm 1.830.126 B, js 51.434 B, css 100.704 B.

Vorschau: Deploy `so-deploy-20261226-p7-r2` (published), https://strudeloffice-2lqdr6-preview.freebuff.site. Keine Produktionsseite, keine Commits, kein Push.

Offen/Grenzen: Diagramme wandern nur mit ihrem Datenbereich, ihre Zeichenposition bleibt; Formen werden nicht verschoben. Pivot-Tabellenblätter werden nicht automatisch neu gerechnet (Quellbereich wird angepasst, Aktualisieren wie bisher über die Pivot-Leiste). Werden ganze Diagramm-/Regel-/Validierungsbereiche gelöscht, entfallen sie bzw. die Pivot-Verknüpfung wird entfernt. Excel/LibreOffice nicht gestartet (xlsx über XML/`openpyxl` belegt). Bei 480 px liegen die vier Struktur-Knöpfe im „Mehr“-Menü des Ribbons, nicht direkt sichtbar.

## §40 Gesamtprobe P8 (26.12.2026)

**Reste aus P7 glattgezogen.** Calc verschiebt jetzt Formen und Diagramme mit ihren Ankerzellen: Beim Einfügen von Zeilen/Spalten wandert `x`/`y` um die eingefügte Standardbreite/-höhe, beim Löschen um die tatsächliche Breite/Höhe der entfernten Zellen (inkl. benutzerdefinierter Zeilenhöhen/Spaltenbreiten). Liegt die Ankerzeile/-spalte im gelöschten Bereich, verschwindet das Objekt restlos; Diagramme passen zusätzlich ihren 0-basierten Datenbereich an. Pivot-Blätter werden nach einer Strukturänderung im Quellblatt automatisch neu gerechnet (Quellbereich wird mitgeführt); ist die Quelle größer als 5.000 Datenzeilen oder 50.000 Bereichszellen, bleibt der alte Stand stehen und das Blatt zeigt sichtbar **„Pivot veraltet, bitte aktualisieren“** (Flag `pivot_stale`, Leiste und Toast). Manuelles „Aktualisieren“ rechnet neu und löscht den Hinweis. Undo stellt Objekte und Pivot-Zustand über die Blatt-Snapshots wieder her.

**Core-Tests** (`cargo test -p strudel-core`): **135 bestanden, 0 fehlgeschlagen** (2 neue: `shapes_and_charts_move_with_anchor_and_vanish_on_delete`, `pivot_recalculates_after_source_insert_delete_and_marks_stale_when_too_large`; die P7-Chart-Erwartungen wurden auf die tatsächlich 0-basierte Speicherung korrigiert). Enthalten sind alle alten 133 Tests.

**Alte Proben vollständig auf der Vorschau** (`BASE=https://strudeloffice-2lqdr6-preview.freebuff.site/`): P6 `docs/p-messung/p6_calc.py` **106/106 grün**, 0 JS-Fehler; P7 `docs/p-messung/p7_calc.py` **67/67 grün**, 0 JS-Fehler. Keine offenen roten Punkte.

**P8-Calc-Probe** (`docs/p-messung/p8_calc.py`, Rohwerte `docs/p-messung/p8-calc.json`): **17/17 grün, 0 JS-/Konsolenfehler**. Geprüft: Diagramm aus A1:C6 (Bereich 0..5/0..2), nach Zeileneinfügen +24 px und Bereich A1:C7, Löschen der Ankerzeile entfernt das Diagramm; Form y +24 px nach Zeileneinfügen, x +96 px für Form und Diagramm nach Spalteneinfügen, Löschen der Ankerzeile entfernt die Form; Pivot nach Zeileneinfügen und nach Datenänderung + Zeilenlöschen selbst neu gerechnet (Jan/A 40, Spalte A 63, Gesamt 88, kein Stale-Hinweis); große Quelle A1:C6002 -> Flag, Toast und exakter Hinweis „Pivot veraltet, bitte aktualisieren“, alte Werte bleiben, „Aktualisieren“ löscht Hinweis und Flag.

**Gesamtprobe alle drei Programme** (`docs/p-messung/p8_gesamt.py`, Rohwerte `docs/p-messung/p8-gesamt.json`): **43 Prüfungen grün, 0 JS-/Konsolenfehler** – Writer **17/17** (schreiben, Satzspiegel, 2 Fußnoten auf 2 Seiten, Inhaltsverzeichnis mit Seitenzahlen/Füllpunkten/Links, Kommentar, Änderungen verfolgen mit Autor und „Alle übernehmen“, PDF-Druck mit Überschriften/Fußnoten/TOC/Text, Serienbrief mit 3 Empfängern inkl. Druck der 3 Dokumente und Rückkehr zur Vorlage), Calc **12/12** (Formeln/Bereiche D2=20/D3=58, Diagramm mit Titel/Linien, Pivot mit Gesamt 58, Zeile einfügen + Pivot-Auto-Neuberechnung, Spalte einfügen + Undo, Undo der Zeile, Datenüberprüfung E2:E6 mit Auswahlliste, Druck mit PDF-Inhalt), Slides **14/14** (3 Folien mit Notizen, Master #eef2ff + Georgia/Verdana, Übergang „Schieben von links“, Animations-Zeitachse mit fade-in 0,5 s, Handzettel, Notizen-Druck, Präsentation F5/Pfeil/Esc, PPTX-Export und Rundlauf in frischem Profil mit Master/Übergang/Notiz). Je Programm Anzeige **480/800/1280 px ohne Überlauf**, Hauptbereich sichtbar.

**Datei-Rundlauf über Testdateien** (`docs/p-messung/p_roundtrip.py`, erneut; Werte auch in `docs/p-messung/p8-roundtrip.json`): **14/14 grün, 0 Abweichungen, 0 JS-Fehler**. Dateien: `downloads/p1/p1-serienbrief.docx` **14.345 B**, `downloads/p1/p1-diagramm.xlsx` **13.559 B**, `downloads/p1/p1-pivot.xlsx` **12.363 B**, `downloads/p1/p1-folienmaster.pptx` **16.671 B**; zusätzlich aus der Gesamtprobe `downloads/p8/p8-gesamt-slides.pptx` **29.402 B** (3 Folien, Übergang, in frischem Profil geöffnet). Alle vier P1-Dateien wurden über StrudelOffice gespeichert, in frischem Profil geöffnet und geprüft (Serienbrief-Platzhalter/Fertigstellen, Diagramm mit Titel/Achsen/Werten, Pivot mit Gesamt 68, Slides mit Master und 2 Animationen).

**Leerlauf/Speicher** (`docs/p-messung/p8_idle.py`, 30 s Last + 10 s Kontrolle, Rohwerte `docs/p-messung/p8-idle.json` und `p8-idle-*.json`; Heap in MB, 0 s → 30 s → 40 s):

| Programm | Fall | Heap 0 s → 30 s → 40 s | CPU Last/Kontrolle | Fehler |
|---|---|---|---|---|
| Writer | ohne Datei | 3,28 → **2,59** → **2,59** | 0,19 % / 0,11 % | 0 |
| Writer | mit Serienbrief-Vorlage (14.345 B) | 3,49 → **2,67** → **2,67** | 0,23 % / 0,12 % | 0 |
| Calc | ohne Datei | 3,22 → **2,53** → **2,53** | 0,08 % / 0,11 % | 0 |
| Calc | mit P7-Arbeitsmappe (13.560 B) | 2,81 → **2,60** → **2,60** | 0,14 % / 0,01 % | 0 |
| Slides | ohne Datei | 3,18 → **2,50** → **2,50** | 0,07 % / 0,00 % | 0 |
| Slides | mit Präsentation (29.402 B) | 3,35 → **2,59** → **2,59** | 0,13 % / 0,00 % | 0 |

Kein Heap-Zuwachs zwischen 30 s und 40 s; Skript-, Layout- und Recalc-Zähler bleiben 0 (nur einzelne Task-Zeit). Werte im Bereich der Vorrunden (2,44–2,67 MB).

**Screenshots** in `shots/p8/`: `p8-diagramm-nach-zeile-eingefuegt.png`, `p8-form-mitverschoben.png`, `p8-pivot-nach-quellaenderung.png`, `p8-pivot-veraltet.png` sowie je ein Bild aus der Gesamtprobe `p8-gesamt-writer.png`, `p8-gesamt-calc.png`, `p8-gesamt-slides.png`, `p8-gesamt-slides-present.png`.

**Paket** (Release, `wasm-opt -Os`): wasm **1.834.987 B**, js **51.434 B**, css **100.903 B**.

Vorschau: Deploy `so-deploy-20261226-p8` (erster Lauf) und final `so-deploy-20261226-p8-r2` (published), https://strudeloffice-2lqdr6-preview.freebuff.site. Keine Produktionsseite, keine Commits, kein Push.

Offen/Grenzen: Schwelle für automatisches Pivot-Neu-Rechnen ist 5.000 Datenzeilen bzw. 50.000 Bereichszellen (darüber Hinweis statt stiller Neuberechnung); manuelles „Aktualisieren“ rechnet auch große Quellen. Objekte werden über ihre Ankerzelle (linke obere Zelle aus `x`/`y`) bewegt; Formen, die über die gelöschte Zeile hinausragen, aber nicht in ihr verankert sind, bleiben stehen. Excel/Word/LibreOffice wurden nicht gestartet; Rundlauf über XML/`openpyxl`/`python-docx`/Browser belegt. `p8_gesamt.py` nutzt für Writer-Dokument und Serienbrief zwei frische Durchläufe im selben Programm, damit das umfangreiche Dokument mit Fußnoten/TOC/Kommentaren nicht für die Serienbrief-Vorlage geleert werden muss.

## §41 Rechtschreibprüfung in Writer (P9, 26.12.2026)

**Umfang.** Writer prüft deutsch offline im Browser. Falsche Wörter bekommen eine rote Wellenlinie (CSS Custom Highlight `wspell`, `::highlight(wspell)`); die DOM-Struktur bleibt unangetastet, der Schreibzeiger springt nicht. Geprüft wird nach 180 ms Schreibpause und sofort beim Öffnen/Rendern. Rechtsklick auf ein markiertes Wort zeigt die 3 besten Vorschläge (Damerau-Levenshtein, Distanz aufsteigend, dann Häufigkeitsrang), „Alle ersetzen“, „Zum Wörterbuch hinzufügen“ und „Ignorieren“; ein Vorschlag ersetzt das Wort und ist per Undo rückgängig. Das Rechtschreibfenster im Register „Überprüfen“ führt mit „Fehler x von y“, Weiter/Zurück, Ändern, Ändern alle, Ignorieren, Ignorieren alle, Hinzufügen und dem Feld für die eigene Sprache durch alle Fehler. Das eigene Wörterbuch liegt in `strudel.writer.dictionary` (localStorage), überlebt Neuladen und ist im Fenster sichtbar und löschbar.

**Wortliste.** `crates/strudel-core/data/de_DE_50k.dict` (313.015 B, Format SDX1): 50.003 Wörter (FrequencyWords `de_50k` + Schreibweise aus `davidak/wortliste`, plus markeneigene Wörter), 391 Blöcke à 128 Wörter, zlib-komprimiert. Im WASM-Paket steckt nur diese komprimierte Datei; im Heap hält der Core einen Block-Index und einen kleinen LRU-Cache von 16 Blöcken. `check_paras` sammelt die Wortformen und prüft sie alphabetisch sortiert, damit jeder Block höchstens einmal entpackt wird (statt bei jedem Wort). Regeln: Großschreibung am Satzanfang, Umlaute/ß, Komposita aus zwei bekannten Wörtern mit optionalem Fugenlaut (s/es/en/er/n/e, z. B. Haus+Tür=Haustür), Satzzeichen; Zahlen, Datum/Uhrzeit, Abkürzungen (z. B., d.h., Dr., Str., usw., einbuchstabige Abkürzungen mit Punkt) und ALL-CAPS-Kürzel bis 5 Zeichen werden nicht markiert. Eigennamen, die in der Liste stehen, gelten als richtig. Vorschläge und eigene Wörter werden groß/klein an die Eingabe angepasst.

**Große Dokumente.** Bei Dokumenten über 50.000 Zeichen wird der lokale Entwurf während schnellen Tippens um 140 ms verzögert gespeichert (danach sofort); kleine Dokumente speichern wie bisher bei jeder Eingabe. Die Prüfung während des Tippens wartet 180 ms, damit kein Durchlauf zwischen Tastenanschlägen läuft.

**Core-Tests** (`cargo test -p strudel-core`): **144 bestanden, 0 fehlgeschlagen** (135 alte + 9 neue in `spell::tests`: `correct_words_are_accepted`, `wrong_words_are_marked`, `capitalisation_and_sentence_start`, `umlauts_and_sharp_s`, `compound_rule_accepts_known_and_new_compounds`, `numbers_dates_abbreviations_and_names_are_not_marked`, `suggestion_order_is_by_similarity`, `own_dictionary_words_are_used`, `document_offsets_match_flat_text`).

**Browserprüfung auf der Vorschau** (`docs/p-messung/p9_writer.py`, Chromium über Playwright, echte Klicks/Tastatur; Rohwerte `docs/p-messung/p9-writer.json`): **42/42 grün, 0 JS-/Konsolenfehler**. Abgedeckt: Tippen mit Pause (Wellenlinie für `falschh` erscheint nach der Pause, Weitertippen ohne Cursor-Sprung, 2 Markierungen), keine Fehlmarken bei Datum/Zahl/Abkürzung/Eigennamen/Straße/ß/Haustür/Gartentür, Schalter Wellenlinien aus/an, Rechtsklick mit 3 Vorschlägen (`falsch`, `falsche`, `falschen`), Menüpunkten Alle ersetzen/Wörterbuch/Ignorieren, Ersetzen + Undo, Alle ersetzen + Undo, Ignorieren im Menü, Hinzufügen; Fenster mit „Fehler 1 von 5“, Weiter/Zurück, Sprachfeld, Ändern (1 von 4), Ändern alle (1 von 3), Ignorieren (1 von 2), Hinzufügen (0 von 0), Wörterbuch anzeigen/löschen; Neuladen (Text und Wörterbuch `Quuxel` bleiben, gelöschtes `Fluxelwutz` weg); Öffnen von `p9-fehler.docx` (nur `falschh`/`Berln` markiert); Anzeige 480/800/1280 px ohne Überlauf; Druckvorschau/PDF ohne `wspell`/wavy und ohne Highlight-Bereiche im Druck; Datei im Fenster korrigieren; DOCX speichern (`downloads/p9/p9-korrigiert.docx`, 14.300 B) und wieder öffnen (Text „falsch Brief“/„Berlin“, 0 Fehler, Wörterbuch bleibt); XLSX-Rundlauf (`downloads/p9/p9-text-rundlauf.xlsx`, 8.880 B: Text `falschh`/`Berln`/`Berlin` und Formel `=A2*2` unverändert, Calc ohne Spell-Marken).

**Tempo** (`docs/p-messung/p9_perf.py`, Rohwerte `docs/p-messung/p9-perf.json`): DOCX mit **20.000 Wörtern** (4.922 verschiedene Wörter, 10 absichtliche Fehler). Vollständige Prüfung in Rust/WASM: **67,1 ms** (frühere Läufe 60–69 ms); vom Öffnen bis alle 10 Wellenlinien stehen 452,3 ms inklusive Import/Rendern. Tippen im normalen Dokument: Median **0,8 ms**, p95 1,9 ms, max. 15,9 ms. Tippen im 20.000-Wörter-Dokument: Median **57,6 ms**, p95 106,7 ms, max. 130,8 ms (Eingabeereignis bis Handler fertig, inkl. DOM-Abgleich von 1000 Absätzen); die Prüfung läuft währenddessen nicht. Nach der Tipppause erkennt die Nachprüfung den neuen Fehler (11 von 20.000) in **60,8 ms**. 0 JS-Fehler.

**Speicher/Leerlauf** (`docs/p-messung/p9_idle.py`, 30 s Last + 10 s Kontrolle, Rohwerte `docs/p-messung/p9-idle.json`; Heap in MB, 0 s → 30 s → 40 s):

| Fall | Heap 0 s → 30 s → 40 s | CPU Last/Kontrolle | Fehler |
|---|---|---|---|
| Writer ohne Datei | 2,90 → **2,55** → **2,55** | 0,20 % / 0,09 % | 0 |
| Writer mit Fehlerdatei (36.669 B) + offenem Rechtschreibfenster | 3,68 → **2,72** → **2,72** | 0,22 % / 0,12 % | 0 |

Kein Heap-Zuwachs zwischen 30 s und 40 s; Skript-/Layout-Zähler 0. Die Fehlerdatei zeigt im Leerlauf 2 Markierungen und „Fehler 1 von 2“.

**Weitere Writer-Funktionen unverändert** (gleiche Vorschau, aktuelle Builds): P3 Kommentare **36/36**, P4 Track Changes **38/38**, P5 Track Changes mit Formaten/Absatzmarken **37/37**, P8 Writer (Schreiben, Satzspiegel, Fußnoten, TOC, Kommentar, Track Changes, PDF, Serienbrief 3 Empfänger, 480/800/1280 px) **17/17**, jeweils 0 JS-Fehler. P2 Fußnoten/TOC **29/29** (0 JS-Fehler), nachdem die alte Probe vom nicht mehr vorhandenen Strg+Enter-Testweg auf den Layout-Knopf „Seitenumbruch“ umgestellt wurde; die Funktion selbst ist unverändert. `p_roundtrip`/P9 decken DOCX und XLSX mit Rechtschreibfehlern ab.

**Screenshots** in `shots/p9/`: `p9-wellenlinie.png`, `p9-rechtsklick-vorschlaege.png`, `p9-rechtschreibfenster.png`, `p9-woerterbuch.png`, `p9-druck-ohne-wellenlinien.png`, `p9-480.png`.

**Paket** (Release, `wasm-opt -Os`): wasm **2.199.260 B** (P8: 1.834.987 B, +364.273 B inkl. komprimierter Wortliste 313.015 B und Prüfcode), js **52.537 B** (P8: 51.434 B), css **104.494 B** (P8: 100.903 B).

Vorschau: Deploy `so-deploy-20261226-p9` (Erstlauf) und final `so-deploy-20261226-p9-r7` (published), https://strudeloffice-2lqdr6-preview.freebuff.site. Keine Produktionsseite, keine Commits, kein Push.

Offen/Grenzen: Nur deutsche Wortliste; das Sprachfeld ist eine Auswahl (Deutschland/Österreich/Schweiz), lädt aber keine eigenen Wörterbücher je Land. Seltene Wörter, die nicht in den 50.003 Wörtern stehen, werden markiert und können ins eigene Wörterbuch. „Ignorieren“ gilt für die laufende Sitzung, nicht über Neuladen; das eigene Wörterbuch bleibt. Komposita werden über eine allgemeine Regel erkannt (keine Ausnahmeliste); Dialekt-/Fremdwörter und Grammatik werden nicht geprüft. Vorschläge stammen nur aus der Wortliste + eigenem Wörterbuch. Die 20.000-Wörter-Eingabelatenz (Median 57,6 ms) entsteht im bestehenden DOM-Abgleich, nicht in der Prüfung; die Prüfung selbst liegt bei 67 ms. Word/LibreOffice wurden nicht gestartet; DOCX/XLSX über XML, `python-docx`, `openpyxl`, PDF über `pypdf` und Browser belegt.

## §42 Tempo- und Speicherrunde P10 (26.12.2026)

**Auftrag und Messaufbau.** Writer-Tippen in einem Dokument mit 20.000 Wörtern sollte flüssig bleiben (Median < 16 ms, kein Ausschlag > 50 ms), große docx/xlsx/pptx sollten schneller öffnen (docx unter 300 ms mit fertigen Wellenlinien), Calc mit 200.000 Formeln wurde in Rechenzeit, Bildrate und Bildschirmaufbau gemessen, der Speicher sollte klein und stabil bleiben. Alle Rohwerte liegen in `docs/p-messung/p10-*.json`: `p10-bench-before.json` (vorher, r16-Stand mit alten Funktionen) und `p10-bench-r16.json`, `p10-bench-r19.json`, `p10-bench-r20.json` (Nachher-Läufe auf der Vorschau); der finale Build ist `so-deploy-20261226-p10` (Code wie r19). Testdateien: `downloads/p10/p10-gross.docx` (20k Wörter, 10 Fehler), `p10-gross.xlsx` (20.000 × 5 = 100.005 Zellen), `p10-gross.pptx` (120 Folien), `p10-calc-200k.xlsx` (200.000 Formeln, davon 199.996 mit `=`).

**Writer-Tippen (Millisekunden je Tastendruck, `p10_bench.py`).**

| Fall | Stand | Median | p95 | Max |
|---|---|---:|---:|---:|
| Normal (64 Zeichen) | vorher | 0,6 | 1,8 | 5,3 |
| Normal (64 Zeichen) | r19 (final) | **0,4** | **1,3** | **5,2** |
| 20k-Dokument (45 Zeichen) | vorher | 55,8 | 105,4 | 122,4 |
| 20k-Dokument (45 Zeichen) | r16 | 1,7 | 3,4 | 17,5 |
| 20k-Dokument (45 Zeichen) | r19 (final) | **7,1** | **14,4** | **22,7** |
| 20k-Dokument (45 Zeichen) | r20 (Streuprobe) | 8,3 | – | 19,8 |

Median im 20k-Dokument 1,7–8,3 ms (Ziel < 16), Max 17,5–22,7 ms (Ziel < 50); auch der Max-Wert im Normalfall bleibt mit 5,2 ms im Ziel. Der frühere Ausreißer von 52,4 ms in r16 trat in r19/r20 nicht mehr auf. Nachprüfung: 10 Wellenlinien beim Öffnen, 11 Fehler nach einem absichtlich eingefügten Tippfehler, Nachprüfung 54,9 ms.

**Öffnen großer Dateien (Playwright-Wandzeit `oeffnen_ms` und In-Page-Zeit bis fertige Anzeige `oeffnen_app_ms`).**

| Datei | vorher | r16 | r19 (final) | r20 |
|---|---:|---:|---:|---:|
| docx20k (10 Markierungen) | 817,9 ms | 337,5 / 250 ms | 382,0 / **259 ms** | 486,7 / 407 ms |
| pptx gross (120 Folien) | 287,8 ms | 177,8 / 163 ms | **255,8 / 243 ms** | 163,3 / 153 ms |
| xlsx gross (100.005 Zellen) | 1398,5 ms | 736,1 / 715 ms | 841,2 / 758 ms | 710,7 / 652 ms |
| calc 200k (200.000 Formeln) | 2931,4 ms | 1481,8 ms | **1265,3 ms** | 1321,1 ms |

docx: In-Page mit fertigen Markierungen 250–259 ms in zwei von drei Nachher-Läufen (r20 entgleist mit 407 ms); die Playwright-Wandzeit liegt mit 337–487 ms darüber, weil sie Polling und Bildaufbau des Testtreibers enthält. Spell beim Öffnen 70,9–88,7 ms. pptx liegt mit 153–255 ms unter 300 ms. xlsx bleibt mit 652–758 ms Import+Render über 300 ms (offener Punkt, siehe unten). calc200k öffnet in 1,27–1,48 s statt 2,93 s.

**Umsetzung.** Writer: Fastpath für einfaches Tippen (nur den Absatz der Auswahl aus dem DOM lesen, Statuszeile ohne Menüband-Neuaufbau, `data-pi`-Wiederholung nach Enter wird erkannt und über den vollen Weg mit Neuaufbau behandelt; beim Leeren des Dokuments werden Ignorier-Markierungen gelöscht), `prepare_view` ohne Doppelrender beim Dateiöffnen, `layout_comments` steigt früh aus, wenn keine Kommentarkarten/aktiven Kommentare da sind, große Dokumente bekommen beim Öffnen bis 500 ms `content-visibility:auto` für Seiten außerhalb des Sichtbereichs (`w-many`), danach wird normal aufgebaut; Menüband zuerst per Näherung, exakte Messung nach 500 ms; Autosave großer Dateien um 140 ms verzögert. Rechtschreibung: kompakter Block-Cache (16 Blöcke à 128 Wörter, entpackter Text + Zeilenbereiche, Binärsuche, keine 50.000 Entry-Strings), Lookup ohne Entry-Klon, geborgte Tokens/Maps in `check_paras`, schneller Weg `.w-p[data-pi]` je Fehler mit `data-len` am Absatz. XLSX: schneller Textscanner `import_sheet_fast` für einfache Blätter (direkte Suche nach `<row>/<c>/<f>/<v>/<is>`, Attribute und Entities ohne XML-Baum) mit Rückfall auf den DOM/Quick-XML-Weg bei Sonderfällen; 15 XLSX-Core-Tests grün. Calc: Diagnose `window.__strudelCalcRecalcAll` (Engine invalidieren, alle Formeln des aktiven Blatts rechnen, Summe liefern).

**Calc 200.000 Formeln.** „Neu berechnen“ im Register Formeln: Bildschirm 467,5 ms (r16 398,1 ms), voller Durchlauf 440,2 ms für 199.996 Formeln, Summe 200.279.995. Scrollen: 59,2 fps (r16 60,0 fps), 60 Schritte, Build je sichtbarem Fenster 0,1 ms Median / 0,2 ms p95 / 0,2 ms Max, 299 Zellen im DOM. Heap vor/nach der Neuberechnung 9,54 → 9,54 MB.

**Speicher (JS-Heap per CDP, MB).**

| Programm | 40-s-Leerlauf Start → 30 s → 40 s | Härtetest Start → Ende | Wachstum |
|---|---|---|---:|
| Writer | 2,53 → 2,52 → 2,52 | 2,46 → 2,68 | +8,8 % |
| Calc | 2,45 → 2,44 → 2,44 | 2,38 → 2,57 | +7,9 % |
| Slides | 3,06 → 2,42 → 2,42 | 2,37 → 2,56 | +7,7 % |

Leerlauf 40 s: 3/3 grün, kein Wachstum, 0 JS-Fehler (`p10-idle-kurz.json`). Die Wortliste bleibt mit 313.015 B komprimiert im WASM; im Heap liegen nur Index und 16 Blöcke. Ein 1-Stunden-Lauf mit allen drei Programmen gleichzeitig (`p10_long.py`, `p10-idle.json`) wird unten nachgetragen.

**Härtetest** (`p10_hard.py`, `p10-hard.json`): je Programm 200-mal tippen, 50-mal Undo, 50-mal Redo, Blatt-/Folienwechsel, Speichern/Öffnen in 5,8–6,0 s; 3/3 grün, 0 JS-Fehler; Writer-Text vorhanden, Calc A1=198, Slides 2 Folien, gespeicherte Dateien 14.329 B / 8.890 B / 17.338 B. Heap-Messung jeweils nach kurzer Leer- und GC-Phase (Aktionen unverändert), Start nach geöffnetem Programm, Ende nach Speichern/Öffnen; Zuwachs 7,7–8,8 % (Toleranz 10 %).

**Core und alte Proben.** `cargo test -p strudel-core`: **144 bestanden, 0 fehlgeschlagen**. Alte Browserproben auf der finalen Vorschau: P2 **29/29**, P3 **36/36**, P4 **38/38**, P5 **37/37**, P6 **106/106**, P7 **67/67**, P8 gesamt **43/43**, P9 Writer **42/42**, P9 Tempo **5/5**, Datei-Rundlauf **14/14 mit 0 Abweichungen**, jeweils 0 JS-/Konsolenfehler. Beim ersten Lauf nach der P10-Optimierung fielen P2/P4/P5/P9 durch einen Fastpath-Fehler bei Enter (doppelte `data-pi`-Attribute ließen Absätze im Modell verschmelzen); behoben durch die Prüfung auf eindeutige `data-pi` und erzwungenen Neuaufbau, danach alle Proben grün.

**Screenshots** in `shots/p10/`: `p10-writer-gross.png` (20k-Dokument mit roten Wellenlinien), `p10-calc-200k.png` (200k-Arbeitsmappe mit Formelanzeige), `p10-speicher.png` (Speichertafel 30 s/40 s/Härtetest).

**Paket.** Release, `wasm-opt -Os`: wasm 2,2 MB (Wortliste weiter nur komprimiert), Build mit `./scripts/build.sh`.

Vorschau: finaler Deploy `so-deploy-20261226-p10` (published), https://strudeloffice-2lqdr6-preview.freebuff.site. Keine Produktionsseite, keine Commits, kein Push.

**Offen/Grenzen.** (1) xlsx mit 100.005 Zellen öffnet in 652–758 ms und verfehlt damit die 300-ms-Marke deutlich; Import (ca. 214–310 ms nativ) plus Calc-Aufbau (ca. 260 ms) und Testtreiber liegen darüber. (2) docx-Wandzeit 337–487 ms, In-Page 250–259 ms in zwei Läufen, ein Ausreißer 407 ms; die 300-ms-Marke ist nur für die In-Page-Zeit sicher belegt. (3) Leerlauf-1-h-Ergebnis siehe Nachtrag; der Lauf startete auf r16, der Codeunterschied zu r19 betrifft nur die 500-ms-Sichtbarkeitsrücknahme und den Ignorier-Reset, nicht die Heap-Nutzung im Leerlauf.

## §43 Prüf- und Sprachrunde P11 (27.12.2026)

**Auftrag und wichtigster Fund.** main sollte zuerst geprüft, dann die Mehrsprachigkeit DE/EN/RU überall greifbar gemacht werden. Der Merge-Commit `40839ca` („StrudelOffice P4-P10 updates (#4)“, Eltern `4ce5eb0`) hatte die Web-Verdrahtung der Mehrsprachigkeit aus `4ce5eb0` fast vollständig verloren: nur `i18n.rs`/`i18n_data.rs` waren übrig, Startbildschirm, Menübänder, Dialoge, Einstellungen und Sprachumschalter fehlten. Der Patch `git diff a3ec9e2 4ce5eb0` (ohne `web/pkg`) wurde auf `40839ca` mit `git apply -3` angewendet; Konflikte in `calc_ui.rs`, `writer_ui.rs` und `web/styles.css` wurden von Hand aufgelöst, die P10-Optimierungen (Tipp-Fastpath, `content-visibility`, Zoom, Speicher) blieben erhalten. Damit kamen auch die Sicherheits- und i18n-Anpassungen in `calc.rs`, `writer.rs`, `docx.rs`, `xlsx.rs`, `ooxml.rs`, `slides.rs` und `safety.rs` zurück. Keine Commits, kein Push, Produktionsseite unverändert.

**Mehrsprachigkeit.** Beim ersten Start erscheint die Sprachwahl mit der aus `navigator.languages` erkannten Sprache (Badge „Vom Browser erkannt“ / „Detected from your browser“ / „Определён браузером“). Die Sprache liegt in `localStorage['strudel.lang']` und bleibt über Neuladen erhalten. Wählbar ist sie in den Einstellungen (drei Knöpfe DE/EN/RU, wirkt sofort), im Erststart-Chooser und über den Globus-Knopf oben rechts in der Titelleiste mit Kürzel DE/EN/RU und Menü; ein Konto-Menü gibt es in StrudelOffice nicht. Der Katalog `crates/strudel-core/src/i18n_data.rs` wurde um rund 130 deutsche Schlüssel mit EN/RU-Übersetzungen ergänzt (Datenüberprüfung, Pivot, Kommentar „neu“, Zeilen & Spalten, Bereich, Rechtschreibung, Serienbrief-Platzhalter, Ausrichtungs-/Größenbegriffe, Animation-Dauern u. a.) und neu sortiert; neue DOM-Lokalisierung übersetzt auch `title`/`aria-label`/`placeholder` in geschützten Teilbäumen. Fehler behoben: Rich-HTML-Übersetzungen ersetzten spans mit `id`/`class`/`data-action` und verloren dabei z. B. `#sb-writer-left`, `#sb-calc-mode` und `#sb-slides-left`; solche Elemente werden jetzt nicht mehr als Ganzes ersetzt, ihre Textknoten werden einzeln übersetzt. Platzhalterzeichen wie «Straße» werden nur in der Anzeige übersetzt; im Dokument bleibt der Feldcode unverändert. Sprachdialog-Optionen „Deutsch (Österreich/Schweiz)“ bleiben bewusst als Sprachnamen stehen.

**Rechtschreibprüfung.** In Deutsch bleibt die eigene Prüfung mit roten Wellenlinien unverändert aktiv. In Englisch und Russisch ist die Prüfung **aus**: es werden keine deutschen Wellenlinien gesetzt (0 Markierungen) und eine kleine englische Wortliste gibt es nicht. Der Aus-Zustand ist sichtbar: Hinweis im Menüband „Überprüfen“ („Eigene Prüfung nur für Deutsch … In Englisch und Russisch ist die Prüfung aus – keine roten Wellenlinien.“), eigener Hinweiskasten `#w-sp-off` im Rechtschreibfenster und Sprachname in der Statusleiste; bei Rückkehr zu Deutsch erscheinen die Linien wieder.

**Core-Tests.** `cargo test -p strudel-core`: **164 bestanden, 0 fehlgeschlagen** (vor P11 auf `40839ca`: 158; die 6 zusätzlichen Tests kamen mit den zurückgeholten i18n- und Sicherheitsanpassungen; darunter 10/10 i18n-Tests inkl. Sortier- und Platzhalterprüfung). Release-Build `./scripts/build.sh`: grün, wasm **2.529.560 B** (vorher 2.477.965 B, +51.595 B bzw. +2,1 %).

**Browser-Bedienprüfung `docs/p-messung/p11_i18n.py`.** Auf finalem Build lokal gegen `web/` und danach auf der neu veröffentlichten Vorschau `so-deploy-20261227-p11`: **303 Prüfungen, 0 Fehler** (DE 65, EN 119, RU 119; Deutsch braucht keine Reste-Prüfung), beide Läufe mit identischem Ergebnis. Je Sprache: Erststart mit vorausgewählter Browsersprache und Badge, Bestätigung, localStorage, Neuladen ohne Chooser, Einstellungen (3 Knöpfe, sofortiger Wechsel, zurück, Neuladen), Umschalter oben rechts (Kürzel, Menü DE/EN/RU), Kontextmenüs in Writer/Calc/Slides, Überlauf bei 480/800/1280 px für Start, Writer, Calc, Slides (36 Messungen, alle ohne waagerechten Überlauf), 0 JS-/Konsolenfehler. Alle Menübänder wurden je Sprache geöffnet und auf deutsche Reste geprüft: Writer 11, Calc 9, Slides 10 Reiter (30 je Sprache, 90 Reiter-Prüfungen). Dialoge je Sprache (18 Arten): Einstellungen, Seite einrichten, Neuer Kommentar, Rechtschreibfenster, Suchen (Writer/Calc/Slides), Speichern unter, Empfängerliste, Platzhalter einfügen, Druck (Writer/Calc/Slides), Datenüberprüfung, Pivot-Tabelle, Text in Spalten, Bedingte Formatierung, Diagramm bearbeiten, Folienmaster, Fehlermeldung bei beschädigter Datei – jeweils Titel/Text in Zielsprache plus keine deutschen Reste in EN/RU. Rechtschreibung: DE >0 Wellenlinien, EN/RU 0, Hinweis sichtbar, nach Neuladen unverändert. Rohwert: `docs/p-messung/p11-i18n.json`.

**Alte Proben (P2–P10, auf finalem Build).** P2 Writer **29/29**, P3 Writer **36/36**, P4 Writer **38/38**, P5 Writer **37/37**, P6 Calc **106/106**, P7 Calc **67/67**, Datei-Rundlauf **14/14 mit 0 Abweichungen**, PDF-Druck **11/11**, Pivot **6/6**, Animation **20/20**, P8 Calc **17/17**, P8 gesamt **43/43** (Writer 17, Calc 12, Slides 14), P9 Writer **42/42**, P9 Tempo **5/5**, P10 Härtetest **3/3**; zusammen **474 Prüfungen, 0 Fehler**, jeweils 0 JS-/Konsolenfehler. Die alten Proben blieben unverändert; nur der gemeinsame Helfer `docs/m-messung/pw.py` (`home()`) bestätigt beim ersten Start einmal den Erststart-Chooser, damit die deutschen Proben wie bisher weiterlaufen. Alle Rohwerte der Runden liegen unverändert unter `docs/p-messung/p2-*.json` bis `p10-*.json`.

**Speicher und Leerlauf vor/nach (`docs/p-messung/p11_idle.py`, 40 s, große Dateien `downloads/p10/p10-gross.*`, JS-Heap per CDP, MB).**

| Programm | vor P11 (P10) Start → 40 s | nach P11 Start → 40 s | Wachstum 40 s | Fehler |
|---|---|---|---:|---|
| Writer (20k Wörter) | 2,53 → 2,52 | 3,19 → 2,48 | −22,35 % | 0 |
| Calc (100.005 Zellen) | 2,45 → 2,44 | 2,41 → 2,40 | −0,43 % | 0 |
| Slides (120 Folien) | 3,06 → 2,42 | 3,03 → 2,38 | −21,49 % | 0 |

Nach 40 s Leerlauf liegt der Heap mit 2,48 / 2,40 / 2,38 MB auf oder unter dem P10-Stand; der anfängliche Writer-Wert 3,19 MB fiel bis 30 s auf 2,48 MB. Kein Wachstum, 0 JS-Fehler, Sprache bleibt `de` (`docs/p-messung/p11-idle.json`). Der wasm-Zuwachs von 51.595 B (+2,1 %) ist der Preis für den größeren Übersetzungskatalog; Header und Startseite bleiben schlank.

**Screenshots `shots/p11/` (18 Bilder).** Je Programm in jeder Sprache: `p11-writer-de/en/ru.png`, `p11-calc-de/en/ru.png`, `p11-slides-de/en/ru.png`; dazu `p11-settings-de/en/ru.png` (Einstellungen), `p11-dialog-spell-de/en/ru.png` (Dialog Rechtschreibfenster mit Aus-Hinweis in EN/RU) und `p11-home-de/en/ru.png` (Startseite mit Umschalter oben rechts). Ansicht in den Bildern geprüft: keine abgeschnittenen Menübänder, keine deutschen Reste in EN/RU, Hinweise lesbar.

**Vorschau.** Die bisherige Vorschau stammte aus dem Chat „StrudelOffice: Rust-Büroprogramme“. Nach ausdrücklicher Bestätigung wurde sie mit dem Stand dieses Chats ersetzt: Deploy `so-deploy-20261227-p11`, Environment `preview`, Status `published` (geprüft per `sites inspect`), ausgeliefertes wasm 2.529.560 B (identisch zum Build), URL https://strudeloffice-2lqdr6-preview.freebuff.site. Die Produktionsseite https://strudeloffice-2lqdr6.freebuff.site wurde nicht angefasst.

**Offen/Grenzen.** (1) Rechtschreibprüfung in EN/RU ist bewusst aus mit sichtbarem Hinweis; eine englische Wortliste wurde nicht gebaut. (2) Der Umschalter sitzt oben rechts in der Titelleiste (Globus + DE/EN/RU), nicht in einem Konto-Menü, weil StrudelOffice kein Konto-Menü hat. (3) Es bleibt bei 0 Commits und 0 Pushes.

## §44 Zusammenarbeit, erster Teil (P12, 27.12.2026)

**Auftrag und Zuschnitt.** Zwei oder mehr Fenster/Tabs im selben Browser sollten dasselbe Dokument ohne Server bearbeiten können. P12 beginnt diesen letzten großen Punkt aus `docs/OPTIK.md` mit einem klaren, machbaren Zuschnitt: Zusammenarbeit nur im selben Browserprofil auf demselben Gerät, über `BroadcastChannel`. Kein Server, kein Netzwerk, keine externen Bibliotheken, keine dauerhafte Sitzung über Geräte hinweg.

**Was geht.** In Writer, Calc und Slides sitzt im Register „Überprüfen“ jetzt die Gruppe „Zusammenarbeiten“ mit dem Befehl „Zusammenarbeiten“ (öffnet das Dialogfenster) und dem Schalter „Sitzung teilen“. Beim Einschalten entsteht eine kurze Kennung aus vier Zeichen (z. B. „Sitzung K7QF“), die in der Titelleiste neben dem Dateinamen steht; der Schalter ist aktiv markiert. Beim Ausschalten ist alles wie vorher. Das Dialogfenster zeigt den Status, die Kennung groß, die Mitglieder und den Knopf „Sitzung beenden“; ohne aktive Sitzung bietet es ein Code-Eingabefeld mit „Beitreten“ und – wenn ein anderes Fenster bereits teilt – einen fertigen Knopf „Sitzung K7QF beitreten“ an. Ein zweites Fenster lädt beim Beitritt den aktuellen Stand und zeigt ihn an. Geteilt werden Writer-Absätze samt Formatierung (alle Läufe, Absatz- und Zeichenformate), Calc-Zellen samt Formeln (der Formeltext in `input`, nicht nur der berechnete Wert) und Slides-Folien samt Text und Positionen (x/y/w/h und alle Objekte). Am Ende einer Sitzung (Fenster geschlossen oder Sitzung beendet) steht deutlich „Sitzung beendet“ in der Titelleiste, der Schalter geht aus, der Peer-Punkt verschwindet und ein Hinweis erscheint; ein Neustart der Sitzung ist jederzeit möglich.

**Übertragung und Zusammenführung.** Der Kern liegt in `crates/strudel-core/src/collab.rs` als reine Rust-Logik: `split` zerlegt das serialisierte Modell in kleine Einheiten, `diff` liefert nur die geänderten Einheiten, `apply_patch`/`join` setzen sie zusammen. Writer: `meta` plus je Absatz `p:<i>`, Tabellen `t:<i>`, Textboxen `tb:<i>`, Formen `sh:<i>`, Fußnoten `fn:<i>`, Kommentare `cm:<i>`. Calc: Arbeitsmappe `meta`, je Blatt `sm:<i>` ohne Zellen und je Zelle `c:<blatt>:<zeile>:<spalte>`. Slides: Präsentation `meta`, je Folie `s:<i>:m` (Notizen, Hintergrund, Animationen, id) und je Objekt `s:<i>:o:<j>` (Text und Position). Die Web-Seite (`crates/strudel-web/src/collab.rs`) sammelt lokale Änderungen über einen 120-ms-Timer (serialisiert wird erst im Timer, nicht bei jedem Tastendruck) und sendet nur die geänderten Einheiten über den Kanal `strudeloffice-collab`. Wer zuletzt an derselben Einheit schreibt, gewinnt; Änderungen an anderen Einheiten bleiben in beiden Fenstern erhalten. Ein Sitzungs-Beitritt schickt einmalig einen vollständigen Stand als Snapshot. Ein Empfangs-Flag verhindert Echos und Schleifen; beim Empfang werden nur die empfangenen Einheiten in `last_sent` nachgezogen, noch nicht gesendete lokale Änderungen an anderen Einheiten gehen nicht verloren.

**Rückgängig im empfangenden Fenster.** Das bestehende Rückgängig-Modell speichert ganze Dokument-Schnappschüsse; eine saubere Trennung fremder und eigener Schritte darin wäre eine eigene, größere Runde gewesen. Umgesetzt ist deshalb der ausdrücklich erlaubte sichere Fallback: Trifft eine fremde Änderung ein, werden `undo` und `redo` des empfangenden Programms geleert. Rückgängig nach einer fremden Änderung nimmt damit die fremde Änderung nicht zurück und zerlegt den geteilten Stand nie; es tut an dieser Stelle schlicht nichts. Eigene Änderungen, die nach dem letzten fremden Stand gemacht wurden, lassen sich normal zurücknehmen (und werden dabei wieder an die anderen Fenster übertragen). Die P12-Probe prüft beides in Writer und Calc.

**Anwesenheit.** Für jedes andere Fenster erscheint in der Titelleiste ein kleiner farbiger Punkt mit zweistelligem Kürzel und lokalisierter Cursorposition (`Absatz 2 · Zeichen 2`, `Zelle A1`, `Folie 1`). Im Dokument zeigt eine dünne farbige Markierung die Stelle des anderen Fensters: im Writer als schmaler Cursorstrich mit Kürzelanhänger am Absatz/Zeichen, in Calc als Rahmen um die Zelle, in Slides als Rahmen um das Objekt (oder die Folie). Die Position wird bei Auswahl-/Cursoränderung und nach jedem Zeichnen per BroadcastChannel aktualisiert; Schließen des Fensters sendet beim `pagehide`/`beforeunload` ein `leave`, der Punkt verschwindet sofort. Bleibt kein anderes Fenster übrig, beendet sich die Sitzung lokal sichtbar mit „Sitzung beendet“.

**Sprachen.** Alle neuen Texte (Menüband, Dialog, Status, Schalter, Fehler, Tooltips, Positionsbeschriftungen) laufen über den Katalog in `crates/strudel-core/src/i18n_data.rs` mit DE/EN/RU-Einträgen und Platzhaltervorlagen (`Sitzung {}`, `Sitzung geteilt: Code {}`, `Sitzung {} beitreten`, `Absatz {} · Zeichen {}`, `Zelle {}`, `Folie {}` u. a.). Kein neuer Text ist fest eingetippt; die Probe prüft Writer, Calc und Slides in allen drei Sprachen.

**Einzelfenster und Dateien.** Ohne aktive Sitzung kehrt `collab::touch()` sofort zurück; es gibt keinen Timer, keine Serialisierung und keine Kanalnachricht. Der Einzelfenster-Betrieb, das lokale Speichern und das Öffnen/Speichern von `.docx`, `.xlsx` und `.pptx` bleiben unverändert (die alten Proben P2–P11 laufen weiter grün, siehe unten).

**Core-Tests.** `cargo test -p strudel-core`: **174 bestanden, 0 fehlgeschlagen** (164 bestehende + 10 neue Tests in `collab::tests`). Die neuen Tests decken ab: Split/Join-Rundlauf Writer und Slides, Diff nur eines Absatzes, gleichzeitige Writer-Änderungen an verschiedenen Absätzen in beiden Reihenfolgen, letzter Schreiber gewinnt am selben Absatz, Calc-Formel bleibt erhalten, gleichzeitige Calc-Zellen, Slides-Text und -Position an verschiedenen Objekten, Löschen von Einheiten per Patch sowie Formel-Erhalt bei Zelländerung anderswo.

**Browserprobe `docs/p-messung/p12_team.py`.** Zwei Fenster im selben Browserkontext, Writer, Calc und Slides, jeweils in DE, EN und RU: **126/126 Prüfungen grün** (lokal auf dem finalen Build und auf der neu veröffentlichten Vorschau `so-deploy-20261227-p12`), **0 JS-/Konsolenfehler** in beiden Fenstern. Geprüft je Sprache: Befehl/Schalter im Register „Überprüfen“, Kennung in der Titelleiste, Schalter an, Angebot/Beitritt, zweites Fenster lädt den aktuellen Stand, Änderung links→rechts und rechts→links, farbiger Punkt + Kürzel + Cursorposition, dünne Cursor-Markierung sichtbar, gleichzeitige Änderungen an verschiedenen Stellen bleiben beide erhalten, Rückgängig im Empfänger nimmt fremde Änderung nicht zurück, Schließen zeigt „Sitzung beendet“ mit Schalter aus und verschwundenem Peer-Punkt. Calc prüft zusätzlich die übertragene Formel (`=A1*3`, nicht nur den Wert 36) und gleichzeitige Zellen; Slides Text- und Positionsänderung sowie gleichzeitige Text-/Positionsänderung.

**Speicher/Leerlauf `docs/p-messung/p12_idle.py` (40 s, zwei Fenster, große P10-Dateien).** 6/6 Prüfungen grün, 0 Fehler: teilendes Fenster Writer 2,67 → 2,66 MB (−0,38 %), Calc 2,55 → 2,52 MB (−1,16 %), Slides 2,85 → 2,49 MB (−12,51 %); beigetretenes Fenster Writer 3,71 → 2,69 MB, Calc 8,33 → 2,54 MB, Slides 2,99 → 2,51 MB (anfängliche Spitzen bauen sich im Leerlauf ab, kein Wachstum). Die geteilte Sitzung frisst im Leerlauf keinen dauerhaften Speicher; der 120-ms-Timer läuft nur nach Änderungen, Anwesenheit nur bei Cursoränderung.

**Screenshots** in `shots/p12/`: `01_sitzung_geteilt.png` (Dialog mit Kennung und Status), `02_zweites_fenster_fremder_cursor.png` (fremder Punkt 9W, Position, dünner Cursorstrich im Text), `03_gleichzeitige_aenderungen.png` (beide gleichzeitigen Änderungen), `04_sitzung_beendet.png` (Titelleiste „Sitzung beendet“, Schalter aus), `05_calc_geteilt.png`, `06_slides_geteilt.png`.

**Alte Proben P2–P11.** Auf der neuen Vorschau `so-deploy-20261227-p12` liefen alle funktionalen Proben grün: P2 **29/29**, P3 **36/36**, P4 **38/38**, P5 **37/37**, P6 **106/106**, P7 **67/67**, P8 Calc **17/17**, P8 gesamt **43/43**, P9 Writer **42/42**, P9 Tempo **5/5**, Datei-Rundlauf **14/14**, PDF **11/11**, Pivot **6/6**, Animation **20/20**, P10 Härtetest **3/3** – zusammen **474/474**, dazu die P11-Sprachprobe **303/303**; jeweils 0 JS-/Konsolenfehler. **Grenze:** Die alten Leerlauf-Skripte (p2_idle bis p11_idle, p10_idle) wurden in dieser Runde aus Zeitgründen nicht erneut ausgeführt; die neue Leerlaufmessung `p12_idle.py` lief auf dem finalen lokalen Build (6/6).

**Paket und Veröffentlichung.** Release-Build `./scripts/build.sh`: wasm **2.845.132 B**, JS 54.877 B, CSS 113.946 B. Vorschau `so-deploy-20261227-p12`: **published**, https://strudeloffice-2lqdr6-preview.freebuff.site. Produktionsseite nicht angefasst, keine Commits, kein Push.

**Was nicht geht / Grenzen.** (1) **Nur gleicher Browser und gleiches Gerät:** Die Sitzung lebt ausschließlich im selben Browserprofil auf demselben Gerät (gleiche Origin, `BroadcastChannel`). Kein Netzwerk, kein Server, keine Sitzung über Geräte, Browser oder Profile hinweg. (2) Keine dauerhafte Sitzung: Nach Neuladen/Absturz eines Fensters gibt es keinen Wiederverbinden-Automatismus; die Kennung ist vier Zeichen lang und hat keine Authentifizierung oder Verschlüsselung – wer im selben Browser den Code kennt, kann beitreten. (3) Zusammenführung nur auf Einheiten-Ebene: Ein Absatz, eine Zelle oder ein Folienobjekt ist die kleinste Einheit; wer zuletzt dieselbe Einheit schreibt, gewinnt komplett. Gleichzeitige Änderungen in demselben Absatz, derselben Zelle oder demselben Folienobjekt werden nicht zeichenweise gemischt, sondern der spätere Stand ersetzt die Einheit. (4) Rückgängig im Empfänger ist der sichere Fallback: Nach jeder fremden Änderung ist der lokale Undo/Redo-Verlauf geleert; frühere eigene Schritte lassen sich dann nicht mehr zurücknehmen. (5) Anwesenheit hat keinen Heartbeat: Schließt ein Fenster normal, verschwindet der Punkt per `leave`; bei einem harten Absturz ohne `pagehide` bleibt er stehen, bis das Fenster geschlossen wird. (6) Ein Beitritt überträgt einmalig den ganzen Stand; bei sehr großen Arbeitsmappen (P10-Testdatei: ca. 6 MB JSON) dauert der Beitritt einige Sekunden, deshalb gilt erst nach 6 s „Sitzung nicht gefunden“. (7) `nav:home` beendet eine aktive Sitzung; ein neues Dokument/Öffnen einer Datei im geteilten Fenster teilt den neuen Stand. (8) Keine Konfliktmarkierungen, keine Versionshistorie, keine Offline-Warteschlange.



## §45 Zusammenarbeit, zweiter Teil – P13 (27.12.2026)

**Auftrag und Messaufbau.** Die Reste aus P12 (gleicher Browser über BroadcastChannel, kein Server, kein Netzwerk) sollten geschlossen werden: Wiederverbinden nach F5, sicheres Rückgängig im Empfänger, schnellerer Beitritt großer Arbeitsmappen mit Ladehinweis, Gerätehinweis im Dialog und erneute Messung der alten Leerlaufproben. Core-Erweiterungen liegen in `crates/strudel-core/src/collab.rs`, die Sitzungslogik in `crates/strudel-web/src/collab.rs`; die Browserprobe ist `docs/p-messung/p13_team.py` (Ergebnis `p13-team.json`), die Leerlaufmessung `p13_idle.py` (`p13-idle.json`), Screenshots in `shots/p13/`.

**Was jetzt geht.**

1. **Wiederverbinden nach F5.** Die Sitzung merkt sich Kennung, Programm und Rolle in `sessionStorage` (`strudel.collab.resume`: `{app, sid, role, ended}`) und die Fensterkennung stabil pro Tab (`strudel.collab.peer`). Beim Neuladen öffnet das Fenster die Zielansicht, zeigt sofort „Stand wird geladen“ und sendet `resume`; ein aktives Fenster (deterministisch die kleinste aktive Peer-Kennung, nicht mehr nur der Host) antwortet mit dem Stand, das Fenster übernimmt Sitzung und Schalter wieder auf „geteilt“. Beim normalen `leave` gilt eine Gnadenfrist von 520 ms, damit ein F5 nicht sofort als Sitzungsende zählt; trifft vorher `resume`/`join` ein, bleibt die Sitzung bestehen. Endet die Sitzung (anderes Fenster geschlossen oder beendet) oder antwortet nach 3 s niemand, zeigt das Fenster „Sitzung beendet“, lässt den Schalter aus und löscht den Sitzungsspeicher. Ein beendeter Stand wird als `ended` gemerkt, sodass auch ein F5 danach klar „Sitzung beendet“ zeigt und nicht erneut beitritt. Manuelles Ausschalten löscht den Eintrag.
2. **Sicheres Rückgängig im Empfänger.** Der Core führt `LocalStep`/`StepChange` mit `step_from_diff`, `safe_revert` und `safe_reapply`. Jede gesendete lokale Änderung wird als Schritt (Vorher/Nachher je Einheit) auf einem eigenen Sitzungs-Stack gemerkt; `Strg+Z`/`Strg+Y` (und die Menüband-Aktionen) werden bei aktiver Sitzung in Writer, Calc und Slides abgefangen. Rückgängig setzt nur Einheiten zurück, die noch exakt den eigenen Nachher-Wert tragen; inzwischen fremd geänderte Einheiten werden übersprungen und nie überschrieben oder zerlegt. Wiederholen prüft entsprechend den Vorher-Wert. Nach dem Anwenden wird ein Patch an die anderen Fenster gesendet und `last_sent` an den geänderten Einheiten nachgezogen, sodass der geteilte Stand in beiden Fenstern wieder übereinstimmt. Die nativen Undo-/Redo-Stapel werden nur noch bei Sitzungsstart, Beitritt und Sitzungsende geleert, nicht mehr bei jeder fremden Änderung.
3. **Beitritt großer Arbeitsmappen.** Der Stand wird einmal als roher JSON-String (`model_json`, `serde_json::to_string`) in einer BroadcastChannel-Nachricht übertragen; der Empfänger parst ihn direkt mit `serde_json::from_str` in das Modell (kein `Value`-Baum, kein `clone`, kein doppeltes `split`). Vorher zeigt der Dialog bzw. die Titelleiste den Hinweis „Stand wird geladen …“, danach wird die Anzeige in einem eigenen Task aufgebaut (35 ms Yield). Die Einheiten-Basis für `last_sent` wird erst nach dem Aufbau gebildet.
4. **Gerätehinweis im Dialog.** Unter dem Status steht in DE/EN/RU der Hinweis „Eine Sitzung gilt nur im selben Browser auf demselben Gerät.“ – ohne Server, Netzwerk oder neue Abhängigkeit.
5. **Alte Leerlaufproben.** Siehe unten.

**Core-Tests.** `cargo test -p strudel-core`: **183/183 grün** (174 bestehende + 9 neue: 5 für sicheres Rückgängig/Wiederholen einschließlich gemischter fremder Stellen und Writer-Absatz, 4 für den Sitzungsspeicher/Resume-Eintrag inklusive ungültiger/beendeter Daten). Die bestehenden 10 P12-Collab-Tests bleiben grün.

**Browserprobe `p13_team.py` (DE/EN/RU).** Lokal auf dem P13-Build **99/99**, auf der Vorschau `so-deploy-20261227-p13` **99/99**, je 0 JS-/Konsolenfehler. Geprüft: Dialog-Hinweis, fremde Änderung + eigener Schritt im Empfänger, Rückgängig/Wiederholen mit synchronem Stand in beiden Fenstern, F5 sowohl im Host- als auch im Gast-Fenster (Kennung, Schalter „geteilt“, aktueller Stand, beobachteter Ladehinweis, Rolle `host`/`guest` im Sitzungsspeicher, weitere Änderung kommt an), Schließen des anderen Fensters → „Sitzung beendet“, F5 danach → weiterhin „Sitzung beendet“, Schalter aus, kein Resume-Eintrag mehr; Beitritt der 20.000-Zeilen-Mappe (`p10-gross.xlsx`) mit sichtbarem „Stand wird geladen“ und vollständigen Daten.

**Beitrittszeit große Arbeitsmappe (20.000 Datenzeilen, `p10-gross.xlsx`, gleiche VM/Chromium, Klick „Beitreten“ bis Dialog zu).**

| Stand | Lauf 1 | Lauf 2 | Lauf 3 | Mittel |
|---|---:|---:|---:|---:|
| vorher (P12-Build, lokal) | 4.275 ms | 4.514 ms | – | 4.395 ms |
| nachher (P13-Build, lokal) | 2.742 ms | 2.916 ms | – | 2.829 ms |
| nachher (Vorschau P13, je Sprache) | DE 2.730 ms | EN 2.809 ms | RU 2.786 ms | 2.775 ms |

Das sind rund **36 % weniger** (4,39 s → 2,83 s) bei gleichem Messskript auf derselben Maschine; die Vorschau-Läufe liegen mit 2,73–2,81 s auf demselben Niveau. Der größte Rest ist das einmalige JSON-Parsen und der Blattaufbau; die Übertragung selbst ist ein Stück.

**Speicher und Leerlauf (P13, `p13_idle.py`, 40 s, zwei Fenster, Gast vorher einmal neu geladen und automatisch wieder verbunden).**

| Programm | Host Start → 20 s → 40 s | Gast Start → 40 s | Wachstum 40 s |
|---|---|---|---:|
| Writer | 4,24 → 4,24 → 2,67 MB | 4,22 → 3,52 MB | −37,1 % / −16,6 % |
| Calc | 2,62 → 2,52 → 2,52 MB | 3,64 → 3,33 MB | −3,6 % / −8,4 % |
| Slides | 2,86 → 2,86 → 2,50 MB | 3,71 → 3,33 MB | −12,8 % / −10,3 % |

**9/9 grün**, 0 JS-Fehler: In 40 s Leerlauf wächst kein Heap; anfängliche Spitzen bauen sich ab. Der wieder verbundene Gast hält keinen dauerhaften Zusatzspeicher.

**Screenshots** in `shots/p13/` (5): `01_dialog_hinweis.png` (Dialog mit Gerätehinweis), `02_rueckgaengig_empfaenger.png`, `03_nach_neuladen.png` (Host nach F5 wieder in Sitzung), `04_sitzung_weg_nach_neuladen.png` („Sitzung beendet“, Schalter aus), `05_grosse_mappe_geladen.png` (Calc mit beigetretener 20.000-Zeilen-Mappe).

**Alte Proben P2–P12 und P11-Sprachprobe.** Auf der Vorschau `so-deploy-20261227-p13` alle grün, je 0 JS-/Konsolenfehler: P2 **29/29**, P3 **36/36**, P4 **38/38**, P5 **37/37**, P6 **106/106**, P7 **67/67**, P8 Calc **17/17**, P8 gesamt **43/43**, P9 Writer **42/42**, P9 Tempo **5/5**, Datei-Rundlauf **14/14**, PDF **11/11**, Pivot **6/6**, Animation **20/20**, P10 Härtetest **3/3** – zusammen **474/474**; P12-Zusammenarbeit **126/126**; P11-Sprachprobe **303/303**.

**Alte Leerlaufproben (auf der Vorschau P13).** `p2_idle` bis `p7_idle`: **6/6 Läufe grün** (je 2 Modi: ohne Datei und mit Datei, 30 s + 10 s Kontrolle, 0 JS-Fehler, Heap fällt von anfänglich 3,5–3,8 MB auf stabile 2,7–2,8 MB, danach kein Wachstum). `p9_idle`: **3/3 grün** (ohne Datei, mit Fehlerdatei und offenem Rechtschreibfenster, Marken 2, Fenster „Fehler 1 von 2“). `p10_idle`: **3/3 grün** (Writer, Calc, Slides je 40 s ohne Wachstum). `p11_idle`: **3/3 grün**. `p8_idle`: **6/6 grün** (Writer, Calc, Slides je ohne Datei und mit Datei, 30 s + 10 s Kontrolle, 0 JS-Fehler; Heap Start 3,14–3,78 MB → stabile 2,59–2,78 MB, danach kein Wachstum). Der erste Lauf mit 240-s-Zeitgrenze wurde nach fünf vollständigen Modi abgebrochen (alle fünf ohne Wachstum und ohne Fehler); der zweite Lauf mit 480 s lief mit allen sechs Modi durch.

**Paket und Veröffentlichung.** Release-Build `./scripts/build.sh`: wasm **2.870.079 B** (P12: 2.845.132 B, +24.947 B), JS **55.305 B** (P12: 54.877 B, +428 B), CSS **114.435 B** (P12: 113.946 B, +489 B). Vorschau `so-deploy-20261227-p13`: **published**, https://strudeloffice-2lqdr6-preview.freebuff.site. Produktionsseite nicht angefasst, keine Commits, kein Push.

**Was weiterhin nicht geht / Grenzen.** (1) **Nur gleicher Browser und gleiches Gerät:** Die Sitzung lebt ausschließlich im selben Browserprofil auf demselben Gerät (gleiche Origin, `BroadcastChannel`). Kein Netzwerk, kein Server, keine Sitzung über Geräte, Browser oder Profile hinweg; der Dialog sagt das jetzt ausdrücklich. (2) **Wiederverbinden braucht ein aktives Fenster:** Beim Neuladen muss innerhalb der 520-ms-Gnadenfrist ein `resume` bei einem anderen offenen Fenster ankommen; auf sehr langsamen Geräten kann die Sitzung vorher enden. Laden zwei Fenster gleichzeitig neu oder ist das letzte andere Fenster schon zu, ist die Sitzung beendet und F5 zeigt „Sitzung beendet“. Der Sitzungsspeicher gilt nur pro Tab und nur bis zum Schließen des Tabs/Browsers; nach Sitzungsende wird nicht automatisch wieder beigetreten. (3) **Rückgängig nur innerhalb der laufenden Sitzung:** Der eigene Verlauf beginnt mit Sitzungsstart und wird nach F5 nicht mit übernommen; nach Sitzungsende sind die nativen Stapel geleert. Rückgängig arbeitet auf Einheiten (Absatz, Zelle, Folienobjekt): Hat ein anderes Fenster dieselbe Einheit nach dem eigenen Schritt geändert, wird nur diese Stelle übersprungen; sind alle Stellen eines Schritts fremd geändert, wird der Schritt übersprungen und verbraucht, ohne sichtbare Änderung. Innerhalb derselben Einheit wird weiterhin nicht zeichenweise gemischt (zuletzt geschriebene Einheit gewinnt). (4) **Große Mappe:** Der Beitritt der 20.000-Zeilen-Mappe dauert weiterhin rund 2,7–2,8 s (einmaliges Parsen und Blattaufbau); es gibt keine Stückelung, keinen Fortschrittsbalken, keine Komprimierung und keine Beitrittsmessung für die 50.000-Zeilen-Datei. Der 6-s-Timeout bleibt als Sicherheitsnetz. (5) **Anwesenheit:** Kein Heartbeat; nach normalem Schließen verschwindet der Peer (mit 520 ms Gnadenfrist), nach hartem Absturz ohne `pagehide` bleibt sein Eintrag stehen. (6) Keine Konfliktmarkierungen, keine Versionshistorie, keine Offline-Warteschlange, keine Authentifizierung oder Verschlüsselung des vierstelligen Codes. (7) `nav:home` beendet die Sitzung weiterhin; ein neues Dokument/eine geöffnete Datei im geteilten Fenster teilt den neuen Stand.

## §46 Lebenszeichen, Fortschritt beim Beitritt und Messungen – P14 (27.12.2026)

**Auftrag.** Die offenen Punkte aus P13 schließen: Anwesenheit mit Lebenszeichen (2 s, Timeout 6 s), echte Fortschrittsanzeige beim Beitritt großer Mappen, Messung der 20.000- und 50.000-Zeilen-Datei vorher/nachher, Rückgängig über F5 hinweg sowie Prüfen und Beheben von Auffälligkeiten. Core-Helfer in `crates/strudel-core/src/collab.rs`, Sitzungslogik in `crates/strudel-web/src/collab.rs`; neue Probe `docs/p-messung/p14_team.py` (`p14-team.json`), Leerlauf `p14_idle.py` (`p14-idle.json`), Screenshots `shots/p14/`.

**Was jetzt geht.**

1. **Lebenszeichen.** Jedes aktive geteilte Fenster sendet alle 2 s eine kleine `beat`-Nachricht (Kennung, Kürzel, Farbe, Cursorposition). Bleibt das Lebenszeichen eines Fensters länger als 6 s aus (Tab eingefroren, Rechner zugeklappt, harter Absturz ohne `pagehide`), entfernt der Empfänger den Peer samt Punkt in der Titelleiste, Cursor-Markierung im Dokument und Eintrag im Dialog; der Dialog wird neu gezeichnet und zeigt die verbleibenden Mitglieder (oder „Noch kein anderes Fenster beigetreten.“). Die Sitzung selbst bleibt aktiv. Sobald das Fenster wieder läuft, sendet es beim nächsten Tick sofort ein `beat`; der Peer erscheint mit Punkt, Cursor und Dialogeintrag wieder. Das normale Schließen (`leave` mit 520-ms-Gnadenfrist für F5) und das Sitzungsende über „Sitzung beenden“ bleiben unverändert. Die Prüfung steckt in den Core-Helfern `HEARTBEAT_INTERVAL_MS`, `HEARTBEAT_TIMEOUT_MS`, `heartbeat_due`, `peer_is_stale`, `stale_peers`.
2. **Beitritt großer Mappen mit echtem Fortschritt.** Der Sender zerlegt den serialisierten Stand in UTF-8-sichere Stücke von 1 MB (`text_chunk_ranges`) und sendet zuerst `state_begin` (Anzahl Stücke, Gesamtbytes, Host, Peers) und dann die Stücke als eigene Textnachrichten `SC|sid|ziel|nr|daten`. Der Empfänger zählt echte empfangene Bytes und zeigt `progress_percent` als „Stand wird geladen … 17 %“ im Dialogstatus und im Titelbalken-Badge (DE/EN/RU über den Katalog, Vorlage `Stand wird geladen … {} %`). Der Bytefortschritt deckt 0–95 % ab, danach folgen 95 % (Übertragung fertig), 96 % (nach dem Parsen/Einbauen) und 100 % (nach dem Zeichnen und der Einheiten-Basis). Zwischen den Stücken, vor dem Parsen und vor dem Zeichnen wird der Haupt-Thread abgegeben, sodass die Oberfläche während der Übertragung bedienbar bleibt und die Prozentwerte sichtbar durchlaufen; das einmalige Parsen, Zeichnen und die Einheiten-Basis laufen in getrennten Tasks. Der alte vollständige `state`-Weg bleibt als Fallback für einen einzelnen Schnappschuss erhalten. Scheitert die Übertragung (15-s-Stall), greift wie bisher die Fehlermeldung.
3. **Core-Helfer für Fortschritt und schnelle Einheiten.** `progress_percent`, `chunk_ranges`, `text_chunk_ranges` (UTF-8-Grenzen werden nie zerschnitten) und `calc_units_from_workbook` (Einheiten direkt aus dem `Workbook`, ohne den Umweg über einen `Value`-Baum). Der direkte Weg wird beim Sitzungsstart, beim Laden, beim Synchronisieren und beim Rückgängig genutzt.
4. **Auffälligkeiten beim Testen behoben.** (a) `snapshot_state` klonte bisher den kompletten `last_sent`-Einheitenbestand; bei 100.000 Zellen kostete das rund 0,8 s pro Presence/Heartbeat und pro Tastendruck. Der Snapshot für Metadaten lässt `last_sent` jetzt leer, und `flush_sync_app` liest den Bestand direkt unter der Borrow-Sperre. Das machte den Beitritt und jede Zusammenarbeit deutlich schneller. (b) Der Cursor-Overlay-Aufruf wird nicht mehr bei jedem Zeichnen neu aus JavaScript kompiliert und nach dem Beitritt erst nach dem Schließen des Dialogs nachgezogen. (c) Die Stücke werden ohne Timer-Schleife gepostet, weil Timer in einem Hintergrund-Tab gedrosselt werden; `BroadcastChannel` liefert die Stücke trotzdem als einzelne Tasks aus und der Empfänger aktualisiert seinen Fortschritt pro Stück.
5. **Rückgängig über F5: bewusste Grenze.** Der eigene Verlauf bleibt wie in P13 ein reiner Speicher-Stapel (`LocalStep`) in der laufenden Sitzung. Nach einem Neuladen (F5) ist er leer; die Sitzung wird zwar automatisch wieder verbunden und der Stand neu geladen, aber der eigene Verlauf beginnt dann von vorn (die nativen Stapel werden beim Laden geleert). Eine sichere Persistenz des Verlaufs über F5 hinweg hätte Vorher-/Nachher-Werte samt fremder Zwischenstände in `sessionStorage` schreiben und beim Wiederverbinden gegen den inzwischen geänderten Stand prüfen müssen; das wäre ein eigener Umbau mit Konfliktrisiko gewesen und wurde deshalb bewusst **nicht** halb eingebaut. Die P13-Grenze „Rückgängig nur innerhalb der laufenden Sitzung“ gilt damit ausdrücklich weiter.

**Core-Tests.** `cargo test -p strudel-core`: **191/191 grün** (183 bestehende + 8 neue Tests in `collab::tests`): Lebenszeichen fällig/nicht fällig, veralteter Peer bei 6 s, `stale_peers` mit gemischten Zeitstempeln und leerer Liste, `progress_percent` mit Null/Überlauf/Teilfortschritt, `chunk_ranges`, UTF-8-sichere `text_chunk_ranges` sowie `calc_units_from_workbook` gegen den bisherigen Split-Weg. Die bestehenden 183 Tests bleiben unverändert grün.

**Browserprobe `p14_team.py` (DE/EN/RU).** Lokal **39/39**, auf der Vorschau `so-deploy-20261227-p14` **39/39**, je 0 JS-/Konsolenfehler. Je Sprache geprüft: (a) Lebenszeichen: Host sieht Punkt, Dialogeintrag und Cursor-Markierung des Gasts; der Gast friert 9 s in einer Busy-Schleife ein (kein `leave`); nach **6,2–6,5 s** verschwinden Punkt, Cursor und Dialogeintrag, der Dialog zeigt die verbleibenden Mitglieder und die Sitzung bleibt aktiv; nach dem Auftauen ist der Gast nach **2,1–2,5 s** mit Punkt, Cursor und Dialogeintrag wieder da und dieselbe Sitzung bleibt nutzbar. (b) Beitritt der 20.000-Zeilen-Mappe: Fortschrittswerte **0, 17, 34, 52, 69, 87, 95, 96 %** beobachtet, danach Mappe geladen; ungedrosselte Beitrittszeit in der Probe DE 1.302 ms, EN 1.142 ms, RU 1.153 ms. Für das Screenshot der Fortschrittsanzeige wurde der Gast im reinen Bild-Beispiel gedrosselt (6× CPU), damit ein Zwischenstand sicher im Bild landet; die Zeitmessung läuft ungedrosselt.
**Screenshots** in `shots/p14/` (3): `01_fortschritt.png` (Dialog mit „Stand wird geladen … 95 %“ über der Calc-Mappe), `02_peer_verschwunden.png` (Host nach Lebenszeichen-Ausfall: kein Punkt, kein Cursor, Dialog „Noch kein anderes Fenster beigetreten.“, Sitzungskennung weiter aktiv), `03_peer_wieder_da.png` (Gast nach Auftauen wieder mit Punkt `BP`, Dialogeintrag `Absatz 1 · Zeichen 35` und Cursor-Markierung).

**Beitrittszeiten vorher/nachher (gleiches Skript `/tmp/measure_join14.py`, gleiche VM/Chromium, Klick „Beitreten“ bis Dialog zu, Vorschau P13 vs. P14).**

| Datei | Stand | Lauf 1 | Lauf 2 | Mittel | Änderung |
|---|---|---:|---:|---:|---:|
| `p10-gross.xlsx` (20.000 Datenzeilen) | vorher, P13-Vorschau | 3.124 ms | 3.200 ms | 3.162 ms | – |
| `p10-gross.xlsx` (20.000 Datenzeilen) | nachher, P14-Vorschau | 1.003 ms | 960 ms | 982 ms | **−69 %** |
| `p10-calc-200k.xlsx` (50.000 Datenzeilen/Formeln) | vorher, P13-Vorschau | 12.758 ms | 10.479 ms | 11.619 ms | – |
| `p10-calc-200k.xlsx` (50.000 Datenzeilen/Formeln) | nachher, P14-Vorschau | 2.508 ms | 2.773 ms | 2.641 ms | **−77 %** |

Die P13-Vorschau lag bei der 20.000er-Mappe in der P13-Probe bei 2.730–2.809 ms; die P14-Vorschau liegt mit demselben Messaufbau bei 0,96–1,30 s (Ziel „deutlich unter 2,7 s“ erreicht). Die 50.000er-Datei ist damit erstmals mit einer Zahl belegt: rund 2,5–2,8 s statt 10,5–12,8 s. Alle Läufe mit 0 JS-/Konsolenfehlern.

**Speicher und Leerlauf (`p14_idle.py`, 40 s, zwei Fenster, Lebenszeichen alle 2 s aktiv, P14-Vorschau).** **9/9 grün**, 0 JS-Fehler.

| Programm | Host Start → 20 s → 40 s | Gast Start → 40 s | Wachstum 40 s |
|---|---|---|---:|
| Writer | 3,36 → 3,38 → 2,91 MB | 4,49 → 2,92 MB | −13,58 % / −34,95 % |
| Calc | 2,76 → 2,78 → 2,72 MB | 2,84 → 2,75 MB | −1,22 % / −3,16 % |
| Slides | 2,82 → 2,84 → 2,71 MB | 3,92 → 2,71 MB | −3,81 % / −30,87 % |

In 40 s Leerlauf wächst kein Heap; der 2-s-Heartbeat erzeugt keine Ansammlung, anfängliche Spitzen bauen sich ab.

**Alte Proben P2–P13.** Auf der Vorschau `so-deploy-20261227-p14` alle grün, je 0 JS-/Konsolenfehler: P2 **29/29**, P3 **36/36**, P4 **38/38**, P5 **37/37**, P6 **106/106**, P7 **67/67**, P8 Calc **17/17**, P8 gesamt **43/43**, P9 Writer **42/42**, P9 Tempo **5/5**, Datei-Rundlauf **14/14**, PDF **11/11**, Pivot **6/6**, Animation **20/20**, P10 Härtetest **3/3** – zusammen **474/474**; P11-Sprachprobe **303/303**; P12-Zusammenarbeit **126/126**; P13-Zusammenarbeit **99/99** (zusammen **1.002/1.002**). P13 wurde dabei mit dem neuen Fortschritts- und Lebenszeichen-Code in DE/EN/RU geprüft.

**Paket und Veröffentlichung.** Release-Build `./scripts/build.sh`: wasm **2.895.724 B** (P13: 2.870.079 B, +25.645 B), JS **55.305 B** (unverändert), CSS **114.435 B** (unverändert). Vorschau `so-deploy-20261227-p14`: **published**, https://strudeloffice-2lqdr6-preview.freebuff.site. Produktionsseite nicht angefasst, keine Commits, kein Push.

**Was bewusst offen bleibt / Grenzen.** (1) **Rückgängig über F5:** bewusst nicht persistiert (siehe oben); der eigene Verlauf beginnt nach jedem Neuladen leer, es gibt kein halbes Speichern. (2) **Fortschritt und Einfrieren:** Die Übertragung ist in Stücken und die Oberfläche bleibt dabei bedienbar; das einmalige Entpacken/Parsen, das Zeichnen der großen Mappe und die Einheiten-Basis laufen aber weiterhin im Haupt-Thread (in getrennten Tasks mit 95/96-%-Anzeige dazwischen), nicht in einem Web Worker. Bei der 50.000er-Datei sind das zusammen rund 2,5–2,8 s. (3) **Lebenszeichen:** Ein hart abgestürztes Fenster bleibt bis zu rund 8 s (letztes Lebenszeichen + 6 s) sichtbar, bevor es verschwindet; „Sitzung beendet“ gibt es nur bei normalem Schließen/Beenden, nicht bei einem Timeout. (4) **Weiterhin nur gleicher Browser und gleiches Gerät** (BroadcastChannel, kein Server, kein Netzwerk), vierstelliger Code ohne Authentifizierung/Verschlüsselung, keine Konfliktmarkierungen, keine Versionshistorie, kein zeichenweises Mischen innerhalb einer Einheit, `nav:home` beendet die Sitzung weiterhin. (5) Die alten Leerlaufskripte p2_idle bis p13_idle wurden in dieser Runde nicht erneut einzeln ausgeführt; die neue 40-s-Leerlaufmessung `p14_idle.py` deckt die geteilte Sitzung mit Heartbeat in Writer, Calc und Slides ab.

## §47 Englische Rechtschreibprüfung und sichtbarer Text – P15 (27.12.2026)

**Auftrag.** Englisch bekommt eine eigene, offline eingebaute Rechtschreibprüfung mit roten Wellenlinien, Rechtsklick-Vorschlägen, Rechtschreibfenster und eigenem Wörterbuch. Russisch bleibt aus, der Hinweis bleibt ehrlich sichtbar. Beim Tippen im großen Dokument darf nur der sichtbare Text geprüft werden, Median weiter unter 10 ms. Keine neuen Abhängigkeiten außer der Wortliste.

**Was jetzt geht.**

1. **Englische Wortliste im Wasm.** Die Liste liegt komprimiert als `crates/strudel-core/data/en_US_50k.dict` im Wasm-Paket (SDX1 wie die deutsche Liste: Blöcke à 128 Wörter, zlib, 16-Slot-LRU-Cache, nur der gesuchte Block wird entpackt). Sie enthält **52.087 Wörter** (gerundet 407 Blöcke × 128 = 52.096), davon 52.000 häufige gültige Wörter aus der FrequencyWords-Liste und 87 eigene Ergänzungen: Kontraktionen/Kurzformen (`don't`, `it's`, `can't`, `we're`, `o'clock` …), häufige Eigennamen/Orte (Monday, London, Alice, Bob, Britain …) und Marken-/Fachwörter (StrudelOffice, WebAssembly, Browser …). Normaler englischer Text mit Eigennamen und Kurzformen erzeugt keine roten Wellen. Possessive (`John's`, `Alice's`) werden über das Grundwort akzeptiert, gerade und typografische Apostrophe (`'`/`’`) gleich behandelt; Klein-/Großschreibung ist bei englischen Einträgen frei (Flag 2), damit Satzanfang, Namen und Marken nicht fälschlich markiert werden.
2. **Herkunft und Lizenz.** Quelle ist **FrequencyWords** von Hermit Dave (https://github.com/hermitdave/FrequencyWords, Stand 2018, englische Liste aus dem OpenSubtitles-2018-Korpus; Code MIT, Inhalt **CC BY-SA 4.0**). `data/en_50k.txt` enthält die 52.000 häufigsten gültigen Wörter (Format `wort anzahl`) und wird mit den eigenen Ergänzungen über `scripts/build_dict_en.py` (nur Python-Standardbibliothek `re`, `struct`, `zlib`) zur komprimierten Liste gebaut; die eigene Ergänzung ist frei. Die Wortliste ist offline im Wasm enthalten, es gibt keinen Netzwerkzugriff. Die bestehende deutsche Liste (FrequencyWords `de_50k` + davidak/wortliste) bleibt unverändert.
3. **Prüfung, Vorschläge, Fenster, Wörterbuch.** Die Core-Funktionen in `crates/strudel-core/src/spell.rs` nehmen jetzt eine Sprache (`Lang`) entgegen: `is_supported`, `is_correct_word_in`, `check_document_in`, `check_text_in`, `check_paragraph_range_in`, `suggestions_in`, `find_word_ranges_in`, `dictionary_contains_in`, `dictionary_word_count_in`; die alten deutschen Funktionen bleiben als Wrapper erhalten. Englische Vorschläge kommen aus derselben Damerau-Levenshtein-Suche mit Häufigkeitsrang (`speling` → `spelling`, `teh` → `the`, `recieve` → `receive`, `Londn` → `London`). Im Browser ist Englisch damit wie Deutsch aktiv: rote Wellenlinien, Rechtsklick mit Vorschlägen/Ersetzen/Hinzufügen/Ignorieren, Rechtschreibfenster mit Blättern und „Ändern“/„Ändern alle“, eigenes Wörterbuch (lokal im Browser, überlebt Neuladen) und Ignorieren. Das Sprachfeld im Rechtschreibfenster enthält jetzt auch `English (United States)`, `English (United Kingdom)` und `Русский (Россия)`; die Oberflächensprache steuert die tatsächliche Prüfung. Fehlende Dialogtexte (Vorschläge:, Ändern, Ändern alle, Ignorieren alle, ‹ Zurück, Weiter ›) wurden für EN/RU im Katalog ergänzt; EN und RU haben keine deutschen UI-Reste mehr, auch wenn das Fenster Fehler anzeigt.
4. **Hinweise ohne „Englisch ungeprüft“.** Der Hinweis im Menüband „Überprüfen“ sagt jetzt „Eigene Prüfung für Deutsch und Englisch … In Russisch ist die Prüfung aus“ (DE/EN/RU übersetzt). Im Rechtschreibfenster erscheint der Aus-Hinweis (`#w-sp-off`) nur noch für Russisch; für Deutsch und Englisch steht dort die Fehlerliste bzw. „Keine Rechtschreibfehler gefunden“. Die Statusleiste zeigt für DE/EN die Sprachbezeichnung ohne Aus-Hinweis; für Russisch hängt sichtbar „· без проверки“ an (`Русский (Россия) · без проверки`), das Fenster erklärt „В русском красные волнистые линии выключены“, und der Menüband-Hinweis nennt Russisch ausdrücklich. Russisch bekommt keine halbe Prüfung: `spell::is_supported` liefert nur für Deutsch und Englisch `true`, in Russisch werden 0 Wellen gesetzt.
5. **Nur sichtbarer Text beim Tippen und Scrollen.** Beim Öffnen/Neuladen wird das Dokument einmal vollständig geprüft (für die Fehlerliste und damit das 20.000-Wörter-Dokument sofort markiert ist). Nach einer Tipppause (180 ms Debounce) prüft `refresh_spell_highlights_visible` nur die im Fenster sichtbaren Absätze samt 140-px-Rand (`visible_para_range` sucht die `.w-p[data-pi]`-Kästchen per Binärsuche gegen `#w-scroll`). Fehler vor dem sichtbaren Bereich behalten ihre Offsets; Fehler nach dem Bereich werden beim Tippen verworfen, damit keine veralteten Offsets stehen bleiben, und beim Scrollen (neuer Capture-Listener für `#w-scroll`, `on_writer_scroll`) für den dann sichtbaren Bereich neu berechnet. Die Fehlerliste für Rechtsklick/Rechtschreibfenster arbeitet mit den sichtbaren Fehlern plus den noch gültigen früheren. Neue Messwerte: `__strudelSpellFullMs` (volle Prüfung beim Öffnen), `__strudelSpellMs` (letzte Prüfung), `__strudelSpellVisibleMs`, `__strudelSpellScope` (`full`/`visible`), `__strudelSpellParas`. Beim Öffnen des 20.000-Wörter-Dokuments bleiben die 10 Fehler erhalten (P9-Tempo unverändert grün); nach dem Tippen werden nur rund ein Dutzend sichtbare Absätze geprüft (Nachprüfung 9,1 ms DE / 11,8 ms EN statt 27,4 ms DE vorher bei vollem Durchlauf).
6. **Beim Testen behoben.** (a) Englische Wörter am Satzanfang klein geschrieben wurden fälschlich markiert; die Satzanfang-Sonderlogik gilt jetzt nur noch für Deutsch. (b) `#w-sp-off` und Menüband-/Statusleisten-Hinweise waren fest auf „nur Deutsch“ verdrahtet; sie folgen jetzt der Sprache. (c) Rechtschreibfenster-Texte für EN/RU fehlten im Katalog, sobald Fehler angezeigt wurden; ergänzt. (d) `p11_i18n.py` wurde auf die neue Erwartung angepasst (EN geprüft, RU aus mit Hinweis).

**Core-Tests.** `cargo test -p strudel-core`: **199/199 grün** (191 bestehende + 8 neue englische Tests in `spell::tests`): Wörterbuch ≥50.000 Wörter inkl. Monday/London/don't/it's, normale Sätze mit Eigennamen/Kurzformen, typische Fehler (teh/speling/recieve/definately/wrongg), Vorschläge, Possessive und typografische Apostrophe, eigenes Wörterbuch und Ignorieren, lässige Groß-/Kleinschreibung, Offsets/Teilbereich/Wortbereiche gegen das Dokument. Alle deutschen Tests bleiben unverändert grün.

**Browserprobe `docs/p-messung/p15_spell_en.py`.** Lokal **20/20** und auf der Vorschau `so-deploy-20261227-p15` **20/20**, je 0 JS-/Konsolenfehler. Geprüft: EN normaler Text mit Monday/London/don't/it's/Alice/Bob ohne Wellen; EN-Fehler `teh`, `speling`, `recieve`, `Quuxelzauber` markiert; Menüband-Hinweis EN/DE/RU ohne „nur Deutsch“; Statusleiste EN „English (United States)“ ohne Aus-Hinweis, RU mit „без проверки“; Rechtsklick auf `speling` mit Vorschlag `spelling`; Rechtschreibfenster findet 4 Fehler, blättert zu Fehler 2 mit Vorschlag `spelling`, nimmt `speling` per „Hinzufügen“ ins Wörterbuch auf (Fehler verschwindet, 3 übrig, überlebt Neuladen); DE unverändert (`falschh` markiert, Vorschläge, Fenster ohne Aus-Hinweis); RU 0 Wellen, Hinweis in Menüband, Fenster und Statusleiste. Screenshots in `shots/p15/` (9): `p15-en-wellen.png`, `p15-en-vorschlaege.png`, `p15-en-fenster.png`, `p15-en-woerterbuch.png`, `p15-de-unveraendert.png`, `p15-ru-hinweis.png`, `p15-ru-fenster.png`, `p15-idle-de.png`, `p15-idle-en.png`.

**Tempo-Messung (`p15_perf.py`, je Sprache ein DOCX mit 1.000 Absätzen × 20 Wörtern = 20.000 Wörter, 10 Fehler; vorher auf der P14-Vorschau, nachher auf dem finalen P15-Build lokal, gleiche VM/Chromium).** Tippen = Median/Maximum der Eingabe-Latenz beim schnellen Tippen eines Satzes mit Fehler am Dokumentende; Prüfzeit = volle Prüfung beim Öffnen (`__strudelSpellFullMs`); Nachprüfung = sichtbare Absätze nach 180-ms-Tipppause.

| Sprache | Stand | Tippen Median | Tippen Max | Prüfzeit 20.000 Wörter | Nachprüfung nach Tipppause |
|---|---|---:|---:|---:|---:|
| Deutsch | vorher, P14-Vorschau | 9,6 ms | 18,9 ms | 70,0 ms (Core 66,9 + Map 3,1) | 27,4 ms (ganzes Dokument) |
| Deutsch | nachher, P15 | **9,3 ms** | **14,1 ms** | 75,7 ms (Core 69,9 + Map 5,7) | **9,1 ms** (sichtbar) |
| Englisch | vorher, P14-Vorschau | 9,0 ms | 19,6 ms | 0 ms (Prüfung war aus) | 0,1 ms (nur Timer, nichts geprüft) |
| Englisch | nachher, P15 | **9,7 ms** | **22,5 ms** | 35,4 ms (Core 34,3 + Map 1,1) | **11,8 ms** (sichtbar) |

Beide Medianwerte liegen unter dem Ziel 10 ms (in einem zweiten Lauf: DE 6,7 ms / EN 5,2 ms; die Streuung der VM liegt bei rund ±3 ms). Die volle Prüfung der 20.000 Wörter bleibt beim Öffnen einmalig (DE 70–76 ms, EN 28–35 ms; englische Tokenisierung/Blocktreffer sind günstiger als deutsche Komposita-Prüfung); beim Tippen/Scrollen wird nur der sichtbare Bereich geprüft, die Nachprüfung sinkt in DE von 27,4 auf 9,1 ms. `p15-perf-before.json` und `p15-perf.json` enthalten die Rohwerte.

**Speicher und Leerlauf (`p15_idle.py`, 40 s, je ein Writer mit dem 20.000-Wörter-Dokument und aktiver Prüfung, 10 Wellen).** **2/2 grün**, 0 JS-Fehler. Heap Start → 20 s → 30 s → 40 s: Deutsch 4,31 → 4,31 → 3,26 → 3,26 MB (−24,3 %), Englisch 3,42 → 3,42 → 3,42 → 3,42 MB (−0,05 %, −1.804 B). Kein Wachstum im Leerlauf.

**Alte Proben P2–P14.** Auf der Vorschau `so-deploy-20261227-p15` alle grün, je 0 JS-/Konsolenfehler: P2 **29/29**, P3 **36/36**, P4 **38/38**, P5 **37/37**, P6 **106/106**, P7 **67/67**, P8 Calc **17/17**, P8 gesamt **43/43**, P9 Writer **42/42**, P9 Tempo **5/5**, Datei-Rundlauf **14/14**, PDF **11/11**, Pivot **6/6**, Animation **20/20**, P10 Härtetest **3/3** – zusammen **474/474**; P11-Sprachprobe **303/303** (angepasst: EN mit roten Wellenlinien, RU aus mit ehrlichem Hinweis); P12-Zusammenarbeit **126/126**; P13-Zusammenarbeit **99/99**; P14-Zusammenarbeit **39/39** – zusammen **1.041/1.041**. P11 prüfte auf der Vorschau auch das englische Rechtschreibfenster ohne deutsche UI-Reste.

**Paket und Veröffentlichung.** Release-Build `./scripts/build.sh`: wasm **3.216.336 B** (P14: 2.895.724 B, **+320.612 B**; davon 307.576 B englische Wortliste, Rest Tokenizer/Sprachlogik/Katalog), JS **55.489 B** (P14: 55.305 B, +184 B), CSS **114.435 B** (unverändert). Vorschau `so-deploy-20261227-p15`: **published**, https://strudeloffice-2lqdr6-preview.freebuff.site. Produktionsseite nicht angefasst, keine Commits, kein Push.

**Was bewusst offen bleibt / Grenzen.** (1) **Russisch bleibt vorerst aus:** keine russische Wortliste, keine halbe Prüfung; der ehrliche Hinweis steht in Menüband, Rechtschreibfenster und Statusleiste. Eine russische Liste wäre eine eigene Runde (Wortliste + Lizenzprüfung, Tokenizer, Tests, Probe). (2) **Nur Rechtschreibung, keine Grammatik:** Die Prüfung arbeitet mit Häufigkeitslisten und einfachen Regeln (Apostroph, Possessiv, Bindestrich-Teile, Großschreibung frei). Seltene Fachwörter, neue Namen oder Komposita ohne Bindestrich können als Fehler erscheinen; dafür gibt es „Hinzufügen“ und „Ignorieren“. Das eigene Wörterbuch und die Ignorierliste sind sprachübergreifend eine lokale Liste im Browser. (3) **Sichtbarer Text:** Fehler außerhalb des sichtbaren Bereichs werden erst beim Scrollen dorthin geprüft; die Fehlerzahl im Rechtschreibfenster bezieht sich bei großen Dokumenten auf die sichtbaren plus frühere noch gültige Fehler, nicht auf das ganze Dokument. Beim Öffnen wird einmal vollständig geprüft. (4) **Wortliste aus Untertiteln:** FrequencyWords/OpenSubtitles enthält umgangssprachliche und fiktive Namen; die Liste ist freundlich für normale Texte, aber kein amtliches Wörterbuch. (5) **Leerlauf:** Die alte `p14_idle.py` (geteilte Sitzung) wurde in dieser Runde nicht erneut ausgeführt; die neue `p15_idle.py` misst 40 s Leerlauf in DE und EN mit aktiver Prüfung.
