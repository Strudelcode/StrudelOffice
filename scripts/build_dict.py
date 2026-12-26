#!/usr/bin/env python3
"""Baut die komprimierte deutsche Häufigkeitsliste für die Rechtschreibprüfung.

Quellen (offline mitgeliefert):
  data/de_50k.txt     Häufigkeitsliste (Wort Rang) aus FrequencyWords, Deutsch 2018
  data/wortliste.txt  deutsche Wortliste mit Groß-/Kleinschreibung (davidak/wortliste)
Ausgabe: crates/strudel-core/data/de_DE_50k.dict

Format SDX1:
  4 B Magic, u32 Anzahl Blöcke, je Block: u32 Offset, u32 Länge, u8 Erstwort-Länge, Erstwort
  Blockdaten: zlib-komprimierte Zeilen "wort\tflag\trank\n" (flag 0=nur klein, 1=nur groß, 2=beides)
"""
import os, struct, zlib

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SRC = os.path.join(ROOT, 'data', 'de_50k.txt')
CASE = os.path.join(ROOT, 'data', 'wortliste.txt')
OUT = os.path.join(ROOT, 'crates', 'strudel-core', 'data', 'de_DE_50k.dict')
BLOCK = 128

def cap(w):
    return w[:1].upper() + w[1:]

words = {}
with open(SRC, encoding='utf-8') as f:
    for line in f:
        p = line.split()
        if len(p) != 2:
            continue
        w = p[0].strip().lower()
        if not w or not any(ch.isalpha() for ch in w):
            continue
        rank = int(p[1])
        if w not in words or rank > words[w]:
            words[w] = rank

# Zusätzliche markeneigene Wörter; eigene Wörter des Nutzers kommen im Browser dazu.
extra = ['strudeloffice', 'strudel', 'rechtschreibprüfung', 'donaudampfschifffahrt']
for w in extra:
    words.setdefault(w, 1000)

case_lower = set()
case_exact = set()
with open(CASE, encoding='utf-8') as f:
    for line in f:
        w = line.rstrip('\n')
        if not w:
            continue
        if w == w.lower():
            case_lower.add(w)
        case_exact.add(w)

entries = []
for key in sorted(words):
    lower_ok = key in case_lower
    cap_ok = cap(key) in case_exact
    if key == 'strudeloffice':
        flag = 1
    elif key in ('strudel',):
        flag = 2
    elif cap_ok and not lower_ok:
        flag = 1
    elif cap_ok and lower_ok:
        flag = 2
    else:
        flag = 0
    entries.append((key, flag, words[key]))

blocks = []
for i in range(0, len(entries), BLOCK):
    part = entries[i:i+BLOCK]
    text = ''.join(f'{w}\t{fl}\t{r}\n' for w, fl, r in part).encode('utf-8')
    blocks.append((part[0][0], zlib.compress(text, 9)))

out = bytearray(b'SDX1')
out += struct.pack('<I', len(blocks))
data_off = 8 + sum(4 + 4 + 1 + len(first.encode('utf-8')) for first, _ in blocks)
data = bytearray()
for first, comp in blocks:
    fb = first.encode('utf-8')
    out += struct.pack('<II', data_off + len(data), len(comp))
    out += bytes([len(fb)]) + fb
    data += comp
out += data
os.makedirs(os.path.dirname(OUT), exist_ok=True)
open(OUT, 'wb').write(out)
print(f'{len(entries)} Wörter, {len(blocks)} Blöcke, {len(out)} B -> {OUT}')
