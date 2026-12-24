# Messskripte Runde M

Diese Skripte wurden für Runde M (Writer: Register „Zeichnen“, „Format übertragen“, „Hilfe“, verkleinerte
Seitendarstellung; Calc: „Format übertragen“, Sortieren/Autofilter mit Häkchen-Liste, bedingte Formatierung mit
Formel, Datenbalken und Symbolsatz; Slides: Suchen und Ersetzen, Seitenleiste als Überlagerung unter 820 px;
Gesamtprobe A–M) mit Playwright/Chromium gegen die lokale Vorschau (`python3 -m http.server 3000 --directory web`)
ausgeführt. Sie sind als Nachweis der Messungen archiviert, nicht als Testsuite des Projekts (die Tests des
Projekts stehen in `crates/strudel-core` und laufen mit `cargo test`).

| Datei | Zweck |
|---|---|
| `m_probe.py` | Proben für Runde M: Writer (Zeichnen, Hilfe, Format übertragen, Seitenanpassung 1280/480/320 px), Calc (Format übertragen, Autofilter, neue CF-Regelarten mit Export/Reimport), Slides (Suchen/Ersetzen, Seitenleiste als Überlagerung bei 700/480 px); legt die Screenshots `shots/m-*.png` an (70 Prüfungen: Writer 19, Calc 30, Slides 21) |
| `m_gesamt.py` | Gesamtprobe A–M: je Programm neu anlegen, exportieren (Prüfung mit python-docx/openpyxl/python-pptx), Druckvorschau + PDF, „Drucken“ genau 1×, neu anlegen über die Startseite, Datei neu öffnen, Slides F5-Präsentation (18 Prüfungen) |
| `m_idle.py`, `m-leerlauf.json`, `dateien/` | Leerlaufmessung (6 Fälle × 30 s + 10 s Kontrolle) und Rohwerte aus Runde M |
| `k_common.py`, `pw.py` | gemeinsame Helfer (Prüfliste, Dialoge, Download, Playwright-Start) |

Lauf im Projektordner (Zwischendateien landen unter `.tmp/k-probe/`, `shots/` wird beschrieben):

```bash
cp -r docs/m-messung/dateien .tmp/dateien   # nur für m_idle.py nötig
python3 .tmp/m_probe.py
python3 .tmp/m_gesamt.py
```

Die Proben aus den Runden K und L (`docs/k-messung/`, `docs/l-messung/`) wurden unverändert erneut auf dem
M-Build ausgeführt (38/57/57, 26, 86, 19 Prüfungen, 0 Fehler).
