# Messskripte Runde K

Diese Skripte wurden für Runde K (Optik, Alltagstest, Leerlauf, Tastatur) mit Playwright/Chromium gegen die
lokale Vorschau (`python3 -m http.server 3000 --directory web`) bzw. gegen `BASE=https://strudeloffice-2lqdr6-preview.freebuff.site/`
ausgeführt. Sie sind als Nachweis der Messungen archiviert, nicht als Testsuite des Projekts (die Tests des
Projekts stehen in `crates/strudel-core` und laufen mit `cargo test`).

| Datei | Zweck |
|---|---|
| `k-leerlauf.json`, `dateien/` | Rohwerte der 30-s-Leerlaufmessung und die drei dafür geöffneten Dateien |
| `k_idle.py` | Leerlaufmessung (CDP `Performance.getMetrics`, 6 Fälle × 30 s + 10 s Kontrolle) |
| `k_writer.py`, `k_calc.py`, `k_slides.py` | Alltagstest je Programm (Import, Bearbeiten, Speichern, Druckvorschau/PDF, Neu öffnen) |
| `k_keys.py` | Tastaturprüfung (Strg+S/O/Z/Y/C/V/X/B/I/U/P/A, F5, Pfeile, Tab/Enter) |
| `k_common.py`, `pw.py` | gemeinsame Helfer (Prüfliste, Dialoge, Download, Playwright-Start) |

Die Skripte `k_writer.py`, `k_calc.py`, `k_slides.py` und `k_keys.py` legen ihre Zwischendateien unter
`.tmp/k-probe/` ab (Pfad beim Lauf im Projektordner); die Testdaten stammen aus `testdata/`.
