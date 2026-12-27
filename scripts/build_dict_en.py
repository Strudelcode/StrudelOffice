#!/usr/bin/env python3
"""Baut die komprimierte englische Häufigkeitsliste für die Rechtschreibprüfung.

Quelle (frei nutzbar, offline mitgeliefert):
  FrequencyWords, Englisch 2018 (Hermit Dave), https://github.com/hermitdave/FrequencyWords
  Inhalt: OpenSubtitles-2018-Korpus, Lizenz CC BY-SA 4.0 (Code MIT).
  data/en_50k.txt enthält die 52.000 häufigsten gültigen Wörter aus en_full.txt
  (Wort Anzahl) sowie häufige Kurzformen, Eigennamen und markeneigene Wörter.

Ausgabe: crates/strudel-core/data/en_US_50k.dict
Format SDX1 (wie de_DE_50k.dict): Blöcke à 128 Wörter, zlib-komprimiert,
Zeilen "wort\tflag\trank"; für Englisch ist flag immer 2 (Groß-/Kleinschreibung
frei, da die Liste aus Kleinschreibung besteht und Eigennamen enthält).
"""
import os, re, struct, zlib

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SRC = os.path.join(ROOT, 'data', 'en_50k.txt')
OUT = os.path.join(ROOT, 'crates', 'strudel-core', 'data', 'en_US_50k.dict')
BLOCK = 128

words = {}
with open(SRC, encoding='utf-8') as f:
    for line in f:
        p = line.split()
        if len(p) != 2:
            continue
        w = p[0].strip().lower().replace('\u2019', "'")
        if not w or not re.fullmatch(r"[a-z][a-z'-]*[a-z]|[a-z]", w):
            continue
        try:
            count = int(p[1])
        except ValueError:
            continue
        if w not in words or count > words[w]:
            words[w] = count

# Häufige Kurzformen, Eigennamen und Markenwörter (eigene Ergänzung, frei).
extras = [
    # contractions
    "don't", "doesn't", "didn't", "isn't", "aren't", "wasn't", "weren't",
    "haven't", "hasn't", "hadn't", "won't", "wouldn't", "can't", "couldn't",
    "shouldn't", "mustn't", "mightn't", "needn't", "oughtn't", "shan't", "ain't",
    "let's", "that's", "it's", "he's", "she's", "there's", "here's", "what's",
    "who's", "where's", "when's", "why's", "how's", "i'm", "i've", "i'll", "i'd",
    "you're", "you've", "you'll", "you'd", "we're", "we've", "we'll", "we'd",
    "they're", "they've", "they'll", "they'd", "he'd", "he'll", "she'd",
    "she'll", "it'll", "it'd", "that'll", "that'd", "there'll", "there'd",
    "who'll", "who'd", "who've", "what'll", "what'd", "what've", "where'd",
    "when'd", "why'd", "how'd", "y'all", "ma'am", "o'clock", "o'er", "ne'er",
    "e'er", "rock'n'roll", "will-o'-the-wisp",
    # common names and places
    "alice", "bob", "charlie", "david", "emma", "john", "mary", "michael",
    "sarah", "james", "robert", "william", "richard", "thomas", "daniel",
    "matthew", "anthony", "mark", "steven", "andrew", "kenneth", "george",
    "joshua", "kevin", "brian", "edward", "ronald", "timothy", "jason",
    "jeffrey", "ryan", "jacob", "gary", "nicholas", "eric", "stephen",
    "jonathan", "larry", "justin", "scott", "brandon", "benjamin", "samuel",
    "frank", "gregory", "raymond", "alexander", "patrick", "jack", "dennis",
    "jerry", "tyler", "aaron", "jose", "adam", "henry", "nathan", "douglas",
    "zachary", "peter", "kyle", "walter", "ethan", "jeremy", "harold", "keith",
    "christian", "roger", "noah", "gerald", "carl", "terry", "sean", "austin",
    "arthur", "lawrence", "jesse", "dylan", "bryan", "joe", "jordan", "billy",
    "bruce", "albert", "willie", "gabriel", "logan", "alan", "juan", "wayne",
    "roy", "ralph", "randy", "eugene", "vincent", "russell", "elijah", "louis",
    "bobby", "philip", "johnny", "bradley", "oliver", "harry", "sam", "ben",
    "tom", "tim", "alex", "max", "leo", "mia", "anna", "emily", "sophia",
    "olivia", "amelia", "isabella", "charlotte", "lucas", "mason", "logan",
    "oxford", "cambridge", "manchester", "liverpool", "birmingham", "glasgow",
    "edinburgh", "dublin", "scotland", "wales", "ireland", "england",
    "britain", "canada", "australia", "new zealand", "france", "germany",
    "italy", "spain", "portugal", "netherlands", "belgium", "switzerland",
    "austria", "sweden", "norway", "denmark", "finland", "poland", "china",
    "japan", "india", "brazil", "mexico", "russia", "europe", "america",
    "africa", "asia", "mars", "venus", "jupiter", "saturn", "mercury",
    "neptune", "uranus", "pluto", "strudel", "strudeloffice", "webassembly",
    "wasm", "browser", "browsers", "offline", "spellcheck", "spellchecker",
    "google", "windows", "macos", "linux", "android", "iphone",
    "ipad", "chrome", "chromium", "firefox", "safari", "edge", "github",
]
for w in extras:
    w = w.lower().replace('\u2019', "'")
    if ' ' in w:
        continue
    words.setdefault(w, 150000)

entries = [(key, 2, words[key]) for key in sorted(words)]
blocks = []
for i in range(0, len(entries), BLOCK):
    part = entries[i:i + BLOCK]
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
