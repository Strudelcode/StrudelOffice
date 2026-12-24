# Messung Runde N (24.12.2026)

Skripte und Rohwerte zur N-Messung; die Zahlen stehen in `docs/LEISTUNG.md`, Abschnitt 17.

| Datei | Inhalt |
|---|---|
| `n_probe.py` | neue Probe für Runde N (62 Prüfungen): Schnellzugriff in allen drei Programmen, Calc Suchen/Ersetzen über alle Blätter, Blatt-Navigation/Kontextmenü/Ausblenden inkl. `.xlsx`-`state="hidden"`, Datenbalken-Farbverlauf, dauerhaft aktives „Format übertragen“ (Doppelklick/Esc), Writer-Kontextregister „Bild“ (Zuschneiden an Griffen und Feldern, Größe, Position, Umbruch, `.docx`-Export und Reimport). Legt `shots/n-*.png` und `.tmp/k-probe/n-bild.png` selbst an. |
| `m_probe.py` | M-Probe (70 Prüfungen), für N nur bei der Datenbalken-Prüfung auf den Farbverlauf angepasst (zwei Farbstopps, Start `#5b9bd5`, heller werdend). |
| `m_gesamt.py` | Gesamtprobe A–M (18 Prüfungen), unverändert. |
| `m_idle.py` | Leerlauf-Messung (30 s nichts tun, 6 Fälle), schreibt `n-leerlauf.json`. Braucht `dateien/` (Beispiel `.docx/.xlsx/.pptx`) unter `.tmp/dateien/`. |
| `n-leerlauf.json` | Rohwerte der Leerlauf-Messung auf dem N-Build. |
| `k_common.py`, `pw.py` | gemeinsame Helfer (Playwright-Start, `check`, `toast`, `modal_input`, `save_download`, `summary`). |
| `dateien/` | Beispieldateien für `m_idle.py` (Kopie aus `docs/m-messung/dateien/`). |

## Ausführen

```bash
export LD_LIBRARY_PATH=/tmp/pw/libs/usr/lib/x86_64-linux-gnu:/tmp/pw/libs/lib/x86_64-linux-gnu
export FONTCONFIG_FILE=/tmp/pw/fonts.conf
mkdir -p .tmp && cp docs/n-messung/*.py .tmp/ && cp docs/n-messung/dateien/* .tmp/ 2>/dev/null
python3 -m http.server 3000 --directory web &            # lokal bauen mit ./scripts/build.sh
python3 .tmp/n_probe.py                                  # lokal
BASE=https://strudeloffice-2lqdr6-preview.freebuff.site/ python3 .tmp/n_probe.py   # Vorschau
```

Die unveränderten Proben aus den Runden K und L liegen weiter in `docs/l-messung/` und `docs/k-messung/`
(Writer-L/Calc-L/Slides-L/Breiten/Tastatur-L: 86 + 19 Prüfungen; Alltagstest K: 38/57/57; Tastatur K: 26).
Die K-Proben brauchen `testdata/` und `.tmp/k-probe/probe-bild.png` (z. B. `.tmp/k-probe/n-bild.png` nach
`probe-bild.png` kopieren; `n-bild.png` legt `n_probe.py` an).

Ergebnis auf dem N-Build (lokal und Vorschau): `n_probe` 62, `m_probe` 70, `m_gesamt` 18, `l_probe` 86,
`l_keys` 19, `k_writer` 38, `k_calc` 57, `k_slides` 57, `k_keys` 26 – alle 0 Fehler; `cargo test -p strudel-core`
94 Tests grün.
