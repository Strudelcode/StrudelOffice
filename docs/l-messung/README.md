# Messskripte Runde L

Diese Skripte wurden für Runde L (bedingte Formatierung in Calc, Suchen/Ersetzen und Formatvorlagen-Galerie in
Writer, Zwischenablage/Zoom/Seitenleiste in Slides, schmale Titelleiste, Breiten 320–1280 px) mit
Playwright/Chromium gegen die lokale Vorschau (`python3 -m http.server 3000 --directory web`) bzw. gegen
`BASE=https://strudeloffice-2lqdr6-preview.freebuff.site/` ausgeführt. Sie sind als Nachweis der Messungen
archiviert, nicht als Testsuite des Projekts (die Tests des Projekts stehen in `crates/strudel-core` und laufen
mit `cargo test`).

| Datei | Zweck |
|---|---|
| `l_probe.py` | Proben für Runde L: Writer (Galerie, senkrechtes Lineal, Suchen/Ersetzen), Calc (Regeln anlegen, bearbeiten, löschen, Export/Import), Slides (Gruppen, Zoom, Seitenleiste, Titelleiste), Breiten 320/480/640/800/1280 px; legt die Screenshots `shots/l-*.png` an (86 Prüfungen) |
| `l_keys.py` | Tastaturprüfung Runde L (Strg+H, Strg+F, Enter/Umschalt+Enter im Suchfeld, Esc im CF-Dialog, Zoomregler, Seitenleistenknopf; 19 Prüfungen) |
| `l_idle.py`, `l-leerlauf.json`, `dateien/` | Leerlaufmessung (6 Fälle × 30 s + 10 s Kontrolle) und Rohwerte aus Runde L |
| `k_common.py`, `pw.py` | gemeinsame Helfer (Prüfliste, Dialoge, Download, Playwright-Start) |

Lauf im Projektordner (Zwischendateien landen unter `.tmp/k-probe/`, `shots/` wird beschrieben):

```bash
python3 .tmp/l_probe.py
python3 .tmp/l_keys.py
```

Die Alltags- und Tastaturproben aus Runde K (`k_writer.py`, `k_calc.py`, `k_slides.py`, `k_keys.py`) liegen
unverändert in `docs/k-messung/` und wurden in Runde L erneut ausgeführt.
