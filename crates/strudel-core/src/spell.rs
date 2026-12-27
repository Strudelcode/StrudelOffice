//! Offline spell checking for Writer (German and English).
//!
//! Both bundled word lists are compressed frequency lists embedded in the WASM
//! module (German: FrequencyWords de_50k + davidak/wortliste; English:
//! FrequencyWords en_full/en_50k, CC BY-SA 4.0). They are never unpacked as a
//! whole: the module keeps a small block index and decompresses only the
//! 128-word block needed for a lookup. Russian is intentionally not checked.

use crate::i18n::Lang;
use crate::writer::Document;
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::OnceLock;

const DATA: &[u8] = include_bytes!("../data/de_DE_50k.dict");
const DATA_EN: &[u8] = include_bytes!("../data/en_US_50k.dict");
const BLOCK_WORDS: usize = 128;

#[derive(Clone, Copy)]
struct BlockRef {
    offset: usize,
    len: usize,
    first_start: usize,
    first_len: usize,
}

#[derive(Clone)]
struct Entry {
    key: String,
    flag: u8,
    rank: u32,
}

/// Kleiner LRU-Cache für dekomprimierte Blöcke (16 x 128 Wörter). Die großen
/// Wortlisten bleiben komprimiert im WASM-Paket; nur wenige Blöcke liegen im
/// Heap. Für Deutsch und Englisch gibt es je einen eigenen Cache.
struct BlockSlot {
    idx: usize,
    /// Entpackter Blocktext (128 Zeilen "wort\tflag\trang").
    text: String,
    /// Byte-Bereiche der Zeilen im Blocktext (ohne Zeilenende).
    lines: Vec<(u32, u32)>,
    tick: u64,
}

struct BlockCache {
    slots: Vec<BlockSlot>,
    tick: u64,
}

const BLOCK_CACHE_SLOTS: usize = 16;

thread_local! {
    static BLOCK_CACHE: RefCell<BlockCache> = RefCell::new(BlockCache { slots: Vec::with_capacity(BLOCK_CACHE_SLOTS), tick: 0 });
    static BLOCK_CACHE_EN: RefCell<BlockCache> = RefCell::new(BlockCache { slots: Vec::with_capacity(BLOCK_CACHE_SLOTS), tick: 0 });
}

/// German and English are checked; Russian stays off until a Russian list exists.
pub fn is_supported(lang: Lang) -> bool {
    matches!(lang, Lang::De | Lang::En)
}

fn is_english(lang: Lang) -> bool {
    matches!(lang, Lang::En)
}

fn data_for(lang: Lang) -> &'static [u8] {
    if is_english(lang) { DATA_EN } else { DATA }
}

static BLOCKS_DE: OnceLock<Vec<BlockRef>> = OnceLock::new();
static BLOCKS_EN: OnceLock<Vec<BlockRef>> = OnceLock::new();

fn read_u32(data: &[u8], pos: usize) -> u32 {
    u32::from_le_bytes([data[pos], data[pos + 1], data[pos + 2], data[pos + 3]])
}

fn parse_blocks(data: &[u8]) -> Vec<BlockRef> {
    if data.len() < 8 || &data[0..4] != b"SDX1" {
        return Vec::new();
    }
    let n = read_u32(data, 4) as usize;
    let mut out = Vec::with_capacity(n);
    let mut pos = 8usize;
    for _ in 0..n {
        if pos + 9 > data.len() {
            break;
        }
        let offset = read_u32(data, pos) as usize;
        let len = read_u32(data, pos + 4) as usize;
        let flen = data[pos + 8] as usize;
        pos += 9;
        if pos + flen > data.len() {
            break;
        }
        out.push(BlockRef { offset, len, first_start: pos, first_len: flen });
        pos += flen;
    }
    out
}

fn blocks_for(lang: Lang) -> &'static Vec<BlockRef> {
    if is_english(lang) {
        BLOCKS_EN.get_or_init(|| parse_blocks(DATA_EN))
    } else {
        BLOCKS_DE.get_or_init(|| parse_blocks(DATA))
    }
}

fn decode_block(lang: Lang, idx: usize) -> Vec<Entry> {
    let data = data_for(lang);
    let bs = blocks_for(lang);
    let Some(b) = bs.get(idx) else { return Vec::new() };
    let end = b.offset.saturating_add(b.len);
    if end > data.len() {
        return Vec::new();
    }
    let Ok(text_raw) = miniz_oxide::inflate::decompress_to_vec_zlib(&data[b.offset..end]) else {
        return Vec::new();
    };
    let Ok(text) = std::str::from_utf8(&text_raw) else { return Vec::new() };
    let mut out = Vec::with_capacity(BLOCK_WORDS);
    for line in text.lines() {
        let mut parts = line.split('\t');
        let Some(key) = parts.next() else { continue };
        let flag = parts.next().and_then(|v| v.parse::<u8>().ok()).unwrap_or(0);
        let rank = parts.next().and_then(|v| v.parse::<u32>().ok()).unwrap_or(u32::MAX);
        out.push(Entry { key: key.to_string(), flag, rank });
    }
    out
}

fn load_slot(lang: Lang, idx: usize) -> BlockSlot {
    let data = data_for(lang);
    let bs = blocks_for(lang);
    let Some(b) = bs.get(idx) else {
        return BlockSlot { idx, text: String::new(), lines: Vec::new(), tick: 0 };
    };
    let end = b.offset.saturating_add(b.len);
    if end > data.len() {
        return BlockSlot { idx, text: String::new(), lines: Vec::new(), tick: 0 };
    }
    let Ok(raw) = miniz_oxide::inflate::decompress_to_vec_zlib(&data[b.offset..end]) else {
        return BlockSlot { idx, text: String::new(), lines: Vec::new(), tick: 0 };
    };
    let Ok(text) = String::from_utf8(raw) else {
        return BlockSlot { idx, text: String::new(), lines: Vec::new(), tick: 0 };
    };
    let mut lines = Vec::with_capacity(BLOCK_WORDS);
    let bytes = text.as_bytes();
    let mut start = 0usize;
    for i in 0..bytes.len() {
        if bytes[i] == b'\n' {
            let mut end = i;
            if end > start && bytes[end - 1] == b'\r' {
                end -= 1;
            }
            lines.push((start as u32, end as u32));
            start = i + 1;
        }
    }
    if start < bytes.len() {
        lines.push((start as u32, bytes.len() as u32));
    }
    BlockSlot { idx, text, lines, tick: 0 }
}

/// Sucht einen Schlüssel im kompakten Block (Zeilen sind sortiert) und liefert
/// sein Formkennzeichen. Es werden keine Wörter als Strings kopiert.
fn lookup_in_slot(slot: &BlockSlot, key: &str) -> Option<u8> {
    let bytes = slot.text.as_bytes();
    let kb = key.as_bytes();
    let line_key = |(s, e): (u32, u32)| -> &[u8] {
        let line = &bytes[s as usize..e as usize];
        match line.iter().position(|c| *c == b'\t') {
            Some(p) => &line[..p],
            None => line,
        }
    };
    let mut lo = 0usize;
    let mut hi = slot.lines.len();
    while lo < hi {
        let mid = (lo + hi) / 2;
        match line_key(slot.lines[mid]).cmp(kb) {
            std::cmp::Ordering::Less => lo = mid + 1,
            std::cmp::Ordering::Greater => hi = mid,
            std::cmp::Ordering::Equal => {
                let (s, e) = slot.lines[mid];
                let line = &bytes[s as usize..e as usize];
                let tab = line.iter().position(|c| *c == b'\t')?;
                let rest = &line[tab + 1..];
                let end = rest.iter().position(|c| *c == b'\t').unwrap_or(rest.len());
                return std::str::from_utf8(&rest[..end]).ok().and_then(|v| v.parse::<u8>().ok());
            }
        }
    }
    None
}

fn with_cache_ref<R>(cache: &RefCell<BlockCache>, lang: Lang, idx: usize, f: impl FnOnce(&BlockSlot) -> R) -> R {
    let mut c = cache.borrow_mut();
    c.tick += 1;
    let tick = c.tick;
    if let Some(slot) = c.slots.iter_mut().find(|s| s.idx == idx) {
        slot.tick = tick;
        return f(slot);
    }
    let mut slot = load_slot(lang, idx);
    slot.tick = tick;
    let pos = if c.slots.len() < BLOCK_CACHE_SLOTS {
        c.slots.push(slot);
        c.slots.len() - 1
    } else {
        let (pos, _) = c.slots.iter().enumerate().min_by_key(|(_, s)| s.tick).unwrap_or((0, &c.slots[0]));
        c.slots[pos] = slot;
        pos
    };
    f(&c.slots[pos])
}

fn with_block<R>(lang: Lang, idx: usize, f: impl FnOnce(&BlockSlot) -> R) -> R {
    if is_english(lang) {
        BLOCK_CACHE_EN.with(|c| with_cache_ref(c, lang, idx, f))
    } else {
        BLOCK_CACHE.with(|c| with_cache_ref(c, lang, idx, f))
    }
}

fn find_block(lang: Lang, key: &str) -> Option<usize> {
    let data = data_for(lang);
    let bs = blocks_for(lang);
    if bs.is_empty() {
        return None;
    }
    let kb = key.as_bytes();
    let mut lo = 0usize;
    let mut hi = bs.len();
    while lo < hi {
        let mid = (lo + hi) / 2;
        let b = &bs[mid];
        let first = &data[b.first_start..b.first_start + b.first_len];
        if first <= kb {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    if lo == 0 { None } else { Some(lo - 1) }
}

/// Look up a lowercase key in the bundled list for the given language.
fn lookup_flag(lang: Lang, key: &str) -> Option<u8> {
    let idx = find_block(lang, key)?;
    with_block(lang, idx, |slot| lookup_in_slot(slot, key))
}

fn cap_first(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    if let Some(c) = chars.next() {
        for u in c.to_uppercase() {
            out.push(u);
        }
        out.push_str(chars.as_str());
    }
    out
}

fn first_is_upper(s: &str) -> bool {
    s.chars().find(|c| c.is_alphabetic()).map(|c| c.is_uppercase()).unwrap_or(false)
}

fn first_is_lower(s: &str) -> bool {
    s.chars().find(|c| c.is_alphabetic()).map(|c| c.is_lowercase()).unwrap_or(false)
}

fn is_all_upper(s: &str) -> bool {
    let mut any = false;
    for c in s.chars() {
        if c.is_alphabetic() {
            any = true;
            if !c.is_uppercase() {
                return false;
            }
        }
    }
    any
}

fn user_has(user_words: &[String], key: &str) -> bool {
    user_words.iter().any(|w| w.trim().to_lowercase() == key)
}

fn ignored_has(ignored: &[String], key: &str) -> bool {
    ignored.iter().any(|w| w.to_lowercase() == key)
}

fn part_exists(part: &str, user_words: &[String]) -> bool {
    let key = part.to_lowercase();
    if key.is_empty() {
        return false;
    }
    user_has(user_words, &key) || lookup_flag(Lang::De, &key).is_some()
}

/// Word composition rule: two known words may form a compound, optionally with
/// a common German linking element (s, es, en, er, n, e).
fn is_compound(word: &str, user_words: &[String]) -> bool {
    let positions: Vec<usize> = word.char_indices().map(|(i, _)| i).chain(std::iter::once(word.len())).collect();
    let n = positions.len().saturating_sub(1);
    if n < 6 {
        return false;
    }
    for i in 3..=(n - 3) {
        let cut = positions[i];
        let prefix = &word[..cut];
        if !part_exists(prefix, user_words) {
            continue;
        }
        let rest = &word[cut..];
        for conn in ["", "s", "es", "en", "er", "n", "e"] {
            let Some(tail) = rest.strip_prefix(conn) else { continue };
            if tail.chars().count() < 3 {
                continue;
            }
            if part_exists(tail, user_words) {
                return true;
            }
        }
    }
    false
}

fn english_key(word: &str) -> String {
    word.to_lowercase().replace('\u{2019}', "'")
}

fn english_ok(word: &str, lang: Lang, user_words: &[String], ignored: &[String]) -> bool {
    let key = english_key(word);
    if key.is_empty() {
        return true;
    }
    if ignored_has(ignored, &key) || user_has(user_words, &key) {
        return true;
    }
    if is_all_upper(word) && word.chars().count() <= 5 {
        return true;
    }
    if lookup_flag(lang, &key).is_some() {
        return true;
    }
    // Possessive "John's": the base word is listed, the 's is regular.
    if let Some(base) = key.strip_suffix("'s") {
        if !base.is_empty()
            && (lookup_flag(lang, base).is_some()
                || user_has(user_words, base)
                || ignored_has(ignored, base))
        {
            return true;
        }
    }
    false
}

fn base_word_ok(word: &str, at_start: bool, lang: Lang, user_words: &[String], ignored: &[String]) -> bool {
    if is_english(lang) {
        return english_ok(word, lang, user_words, ignored);
    }
    let key = word.to_lowercase();
    if key.is_empty() {
        return true;
    }
    if ignored_has(ignored, &key) || user_has(user_words, &key) {
        return true;
    }
    if is_all_upper(word) && word.chars().count() <= 5 {
        return true;
    }
    if let Some(flag) = lookup_flag(lang, &key) {
        let upper = first_is_upper(word);
        let lower = first_is_lower(word);
        if at_start && lower {
            return false;
        }
        return match flag {
            1 => upper,
            0 => lower || (at_start && upper),
            _ => true,
        };
    }
    if at_start && first_is_lower(word) {
        return false;
    }
    is_compound(word, user_words)
}

/// Wie `is_correct_word`, aber mit bereits klein geschriebenem Schlüssel.
fn is_correct_word_key(word: &str, at_start: bool, key: &str, lang: Lang, user_words: &[String], ignored: &[String]) -> bool {
    if word.is_empty() {
        return true;
    }
    if is_english(lang) {
        return english_ok(word, lang, user_words, ignored);
    }
    if word.contains('-') {
        return is_correct_word_in(word, at_start, lang, user_words, ignored);
    }
    if key.is_empty() {
        return true;
    }
    if ignored_has(ignored, key) || user_has(user_words, key) {
        return true;
    }
    if is_all_upper(word) && word.chars().count() <= 5 {
        return true;
    }
    if let Some(flag) = lookup_flag(lang, key) {
        let upper = first_is_upper(word);
        let lower = first_is_lower(word);
        if at_start && lower {
            return false;
        }
        return match flag {
            1 => upper,
            0 => lower || (at_start && upper),
            _ => true,
        };
    }
    if at_start && first_is_lower(word) {
        return false;
    }
    is_compound(word, user_words)
}

/// True if a single word is correct in the given sentence position.
pub fn is_correct_word_in(word: &str, at_start: bool, lang: Lang, user_words: &[String], ignored: &[String]) -> bool {
    let word = word.trim_matches(|c: char| !c.is_alphabetic());
    if word.is_empty() {
        return true;
    }
    if word.contains('-') {
        let mut first = true;
        for part in word.split('-').filter(|p| !p.is_empty()) {
            if !base_word_ok(part, first && at_start, lang, user_words, ignored) {
                return false;
            }
            first = false;
        }
        return true;
    }
    if is_english(lang) {
        return english_ok(word, lang, user_words, ignored);
    }
    let key = word.to_lowercase();
    is_correct_word_key(word, at_start, &key, lang, user_words, ignored)
}

/// German wrapper kept for existing callers and tests.
pub fn is_correct_word(word: &str, at_start: bool, user_words: &[String], ignored: &[String]) -> bool {
    is_correct_word_in(word, at_start, Lang::De, user_words, ignored)
}

const ABBREVIATIONS: &[&str] = &[
    "z.b", "d.h", "u.a", "u.s.w", "usw", "etc", "dr", "prof", "nr", "str", "tel", "abs", "art",
    "bzw", "ca", "evtl", "ggf", "inkl", "max", "min", "mio", "mrd", "hr", "fr", "st", "dipl",
    "ing", "mag", "vgl", "sog", "zzgl", "mwst", "ggü", "einschl", "geb", "gest", "jh", "jhd",
    "allg", "bes", "insb", "mind", "u.ä", "o.ä", "i.d.r", "u.v.m", "v.a",
    "mr", "mrs", "ms", "messrs", "vs", "fig", "approx", "dept", "univ", "ave", "blvd",
    "inc", "ltd", "corp", "jr", "sr", "jan", "feb", "mar", "apr", "jun", "jul", "aug",
    "sep", "sept", "oct", "nov", "dec", "mon", "tue", "tues", "wed", "thu", "thur", "thurs",
    "fri", "sat", "sun", "e.g", "i.e", "eg", "ie", "etc", "ok",
];

fn is_abbrev(word: &str) -> bool {
    let l = word.to_lowercase();
    if ABBREVIATIONS.contains(&l.as_str()) {
        return true;
    }
    // Single-letter abbreviations like "z." or "B." in "z. B.".
    word.chars().count() == 1 && word.chars().next().map(|c| c.is_alphabetic()).unwrap_or(false)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpellError {
    pub start: usize,
    pub end: usize,
    pub word: String,
}

#[derive(Clone, Debug)]
struct Token<'a> {
    start: usize,
    end: usize,
    word: &'a str,
    /// Klein geschriebene Form für Wortliste und Vergleiche.
    key: String,
    at_start: bool,
    skip: bool,
}

fn tokenize_para<'a>(text: &'a str, lang: Lang) -> Vec<Token<'a>> {
    let english = is_english(lang);
    let mut out = Vec::new();
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let mut ci = 0usize;
    let mut at_start = true;
    while ci < chars.len() {
        let (_, c) = chars[ci];
        if c.is_alphabetic() {
            let start_char = ci;
            let start_byte = chars[ci].0;
            let mut j = ci + 1;
            while j < chars.len() {
                let (_, cj) = chars[j];
                if cj.is_alphabetic() {
                    j += 1;
                } else if cj == '-' && j + 1 < chars.len() && chars[j + 1].1.is_alphabetic() {
                    j += 1;
                } else if english
                    && (cj == '\'' || cj == '\u{2019}')
                    && j + 1 < chars.len()
                    && chars[j + 1].1.is_alphabetic()
                {
                    j += 1;
                } else {
                    break;
                }
            }
            let end_char = j;
            let end_byte = if j < chars.len() { chars[j].0 } else { text.len() };
            let word = &text[start_byte..end_byte];
            // Abbreviation followed by a dot: skip the word and consume the dot.
            let followed_by_dot = j < chars.len() && chars[j].1 == '.';
            let mut skip = false;
            let mut dot_end = j;
            if followed_by_dot && (is_abbrev(word) || (is_all_upper(word) && word.chars().count() <= 5)) {
                skip = true;
                dot_end = j + 1;
            }
            let key = if english { english_key(word) } else { word.to_lowercase() };
            out.push(Token { start: start_char, end: end_char, word, key, at_start, skip });
            ci = if skip { dot_end } else { j };
            at_start = false;
            continue;
        }
        if c.is_ascii_digit() {
            // Number, date or time: consume digits and separators between digits.
            let mut j = ci + 1;
            let mut had_dot = false;
            while j < chars.len() {
                let cj = chars[j].1;
                if cj.is_ascii_digit() {
                    j += 1;
                } else if matches!(cj, '.' | ',' | ':' | '/' | '-') && j + 1 < chars.len() && chars[j + 1].1.is_ascii_digit() {
                    if cj == '.' {
                        had_dot = true;
                    }
                    j += 1;
                } else {
                    break;
                }
            }
            // A date like "25.12.2026." ends with a dot that belongs to the date,
            // not to the sentence; it must not start a new sentence.
            if had_dot && j < chars.len() && chars[j].1 == '.' {
                j += 1;
            }
            ci = j;
            continue;
        }
        if matches!(c, '.' | '!' | '?') {
            at_start = true;
        }
        ci += 1;
    }
    out
}

fn check_paras_with_bases(paras: &[String], bases: &[usize], lang: Lang, user_words: &[String], ignored: &[String]) -> Vec<SpellError> {
    let mut toks: Vec<(usize, Token)> = Vec::new();
    for (pi, text) in paras.iter().enumerate() {
        let base = bases.get(pi).copied().unwrap_or(0);
        for tok in tokenize_para(text, lang) {
            if !tok.skip {
                toks.push((base, tok));
            }
        }
    }
    let mut reps: std::collections::BTreeMap<&str, [Option<&str>; 2]> = std::collections::BTreeMap::new();
    for (_, tok) in &toks {
        let variant = usize::from(first_is_upper(&tok.word));
        let slot = &mut reps.entry(tok.key.as_str()).or_insert([None, None])[variant];
        if slot.is_none() {
            *slot = Some(tok.word);
        }
    }
    let mut results: HashMap<&str, [Option<(bool, bool)>; 2]> = HashMap::with_capacity(reps.len());
    for (key, forms) in &reps {
        let mut pair: [Option<(bool, bool)>; 2] = [None, None];
        for v in 0..2 {
            if let Some(form) = forms[v] {
                let key: &str = key;
                let mid = is_correct_word_key(form, false, key, lang, user_words, ignored);
                let start = if is_english(lang) {
                    mid
                } else if first_is_lower(form) {
                    false
                } else {
                    is_correct_word_key(form, true, key, lang, user_words, ignored)
                };
                pair[v] = Some((mid, start));
            }
        }
        results.insert(key, pair);
    }
    let mut out = Vec::new();
    for (base, tok) in &toks {
        let variant = usize::from(first_is_upper(&tok.word));
        let ok = results
            .get(tok.key.as_str())
            .and_then(|p| p[variant])
            .map(|(mid, start)| if tok.at_start { start } else { mid })
            .unwrap_or(true);
        if !ok {
            out.push(SpellError { start: base + tok.start, end: base + tok.end, word: tok.word.to_string() });
        }
    }
    out
}

fn check_paras(paras: &[String], lang: Lang, user_words: &[String], ignored: &[String]) -> Vec<SpellError> {
    let mut bases = Vec::with_capacity(paras.len());
    let mut base = 0usize;
    for text in paras {
        bases.push(base);
        base += text.chars().count() + 1;
    }
    check_paras_with_bases(paras, &bases, lang, user_words, ignored)
}

/// Check all paragraphs of a document. Flat offsets match `Document` text offsets.
pub fn check_document_in(lang: Lang, doc: &Document, user_words: &[String], ignored: &[String]) -> Vec<SpellError> {
    let paras: Vec<String> = doc.paragraphs.iter().map(|p| p.text()).collect();
    check_paras(&paras, lang, user_words, ignored)
}

pub fn check_document(doc: &Document, user_words: &[String], ignored: &[String]) -> Vec<SpellError> {
    check_document_in(Lang::De, doc, user_words, ignored)
}

/// Check a plain text (each line starts a new paragraph).
pub fn check_text_in(lang: Lang, text: &str, user_words: &[String], ignored: &[String]) -> Vec<SpellError> {
    let paras: Vec<String> = text.split('\n').map(|s| s.to_string()).collect();
    check_paras(&paras, lang, user_words, ignored)
}

pub fn check_text(text: &str, user_words: &[String], ignored: &[String]) -> Vec<SpellError> {
    check_text_in(Lang::De, text, user_words, ignored)
}

/// Check only a range of paragraphs (used for the visible part of large docs).
/// Offsets are still the document-wide flat offsets.
pub fn check_paragraph_range_in(
    lang: Lang,
    doc: &Document,
    start_pi: usize,
    end_pi: usize,
    user_words: &[String],
    ignored: &[String],
) -> Vec<SpellError> {
    if doc.paragraphs.is_empty() {
        return Vec::new();
    }
    let start = start_pi.min(doc.paragraphs.len() - 1);
    let end = end_pi.min(doc.paragraphs.len() - 1);
    if start > end {
        return Vec::new();
    }
    let mut paras = Vec::with_capacity(end - start + 1);
    let mut bases = Vec::with_capacity(end - start + 1);
    for pi in start..=end {
        bases.push(doc.para_range(pi).0);
        paras.push(doc.paragraphs[pi].text());
    }
    check_paras_with_bases(&paras, &bases, lang, user_words, ignored)
}

fn damerau(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let n = a.len();
    let m = b.len();
    if n == 0 {
        return m;
    }
    if m == 0 {
        return n;
    }
    let mut d = vec![vec![0usize; m + 1]; n + 1];
    for i in 0..=n {
        d[i][0] = i;
    }
    for j in 0..=m {
        d[0][j] = j;
    }
    for i in 1..=n {
        for j in 1..=m {
            let cost = if a[i - 1] == b[j - 1] { 0 } else { 1 };
            let mut v = (d[i - 1][j] + 1).min(d[i][j - 1] + 1).min(d[i - 1][j - 1] + cost);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                v = v.min(d[i - 2][j - 2] + 1);
            }
            d[i][j] = v;
        }
    }
    d[n][m]
}

fn display_form(key: &str, flag: u8, input: &str) -> String {
    if flag == 1 || first_is_upper(input) {
        cap_first(key)
    } else {
        key.to_string()
    }
}

/// Return the best suggestions, sorted by edit distance and then frequency.
pub fn suggestions_in(lang: Lang, word: &str, user_words: &[String], limit: usize) -> Vec<String> {
    let input = word.trim_matches(|c: char| !c.is_alphabetic() && c != '\'' && c != '\u{2019}');
    if input.is_empty() || limit == 0 {
        return Vec::new();
    }
    let key = if is_english(lang) { english_key(input) } else { input.to_lowercase() };
    let n = key.chars().count();
    let mut best: Vec<(usize, u32, String)> = Vec::new();
    let mut consider = |k: &str, flag: u8, rank: u32| {
        if k == key {
            return;
        }
        let kl = k.chars().count();
        if kl > n + 3 || n > kl + 3 {
            return;
        }
        let dist = damerau(&key, k);
        if dist > 3 {
            return;
        }
        let shown = display_form(k, flag, input);
        best.push((dist, rank, shown));
        best.sort_by(|a, b| a.0.cmp(&b.0).then(b.1.cmp(&a.1)).then(a.2.cmp(&b.2)));
        best.truncate(limit);
    };
    for (idx, _) in blocks_for(lang).iter().enumerate() {
        for e in decode_block(lang, idx) {
            consider(&e.key, e.flag, e.rank);
        }
    }
    for w in user_words {
        let k = if is_english(lang) { english_key(w.trim()) } else { w.trim().to_lowercase() };
        if !k.is_empty() {
            consider(&k, 1, 1);
        }
    }
    best.into_iter().map(|(_, _, w)| w).collect()
}

pub fn suggestions(word: &str, user_words: &[String], limit: usize) -> Vec<String> {
    suggestions_in(Lang::De, word, user_words, limit)
}

/// All occurrences of a word (case-insensitive, word boundaries) in a document.
pub fn find_word_ranges_in(lang: Lang, doc: &Document, word: &str) -> Vec<(usize, usize)> {
    let target = if is_english(lang) { english_key(word.trim()) } else { word.trim().to_lowercase() };
    let mut out = Vec::new();
    if target.is_empty() {
        return out;
    }
    let mut base = 0usize;
    for p in &doc.paragraphs {
        let text = p.text();
        let len = text.chars().count();
        for tok in tokenize_para(&text, lang) {
            if tok.key == target {
                out.push((base + tok.start, base + tok.end));
            }
        }
        base += len + 1;
    }
    out
}

pub fn find_word_ranges(doc: &Document, word: &str) -> Vec<(usize, usize)> {
    find_word_ranges_in(Lang::De, doc, word)
}

/// True if the bundled dictionary contains the word (any capitalisation).
pub fn dictionary_contains_in(lang: Lang, word: &str) -> bool {
    let key = if is_english(lang) { english_key(word.trim()) } else { word.to_lowercase() };
    lookup_flag(lang, &key).is_some()
}

pub fn dictionary_contains(word: &str) -> bool {
    dictionary_contains_in(Lang::De, word)
}

/// Number of words in the bundled list (rounded to full blocks).
pub fn dictionary_word_count_in(lang: Lang) -> usize {
    blocks_for(lang).len() * BLOCK_WORDS
}

pub fn dictionary_word_count() -> usize {
    dictionary_word_count_in(Lang::De)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn errs(text: &str) -> Vec<String> {
        check_text(text, &[], &[]).into_iter().map(|e| e.word).collect()
    }

    #[test]
    fn correct_words_are_accepted() {
        let words = ["Haus", "Straße", "Berlin", "Müller", "Haustür", "Gartentür", "Schreibtischlampe", "Übung", "groß", "größer"];
        let user: Vec<String> = Vec::new();
        for w in words {
            assert!(is_correct_word(w, false, &user, &[]), "soll richtig sein: {w}");
        }
        assert!(check_text("Das ist ein Haus an der Straße in Berlin.", &[], &[]).is_empty());
    }

    #[test]
    fn wrong_words_are_marked() {
        let e = errs("Das ist ein falschh Wort.");
        assert_eq!(e, vec!["falschh"]);
        let e = errs("Hier steht Berln und ein falschh Wort.");
        assert!(e.contains(&"Berln".to_string()));
        assert!(e.contains(&"falschh".to_string()));
        assert!(!e.contains(&"Wort".to_string()));
    }

    #[test]
    fn capitalisation_and_sentence_start() {
        let user: Vec<String> = Vec::new();
        assert!(is_correct_word("Berlin", false, &user, &[]));
        assert!(!is_correct_word("berlin", false, &user, &[]));
        assert!(is_correct_word("Gehen", true, &user, &[]));
        assert!(!is_correct_word("gehen", true, &user, &[]));
        assert!(is_correct_word("gehen", false, &user, &[]));
        let e = errs("Das ist berlin. Danach geht es weiter.");
        assert_eq!(e, vec!["berlin"]);
        let e = errs("das ist ein Haus.");
        assert_eq!(e, vec!["das"]);
    }

    #[test]
    fn umlauts_and_sharp_s() {
        let user: Vec<String> = Vec::new();
        for w in ["Straße", "Müller", "Übung", "Öl", "Äpfel", "groß"] {
            assert!(is_correct_word(w, false, &user, &[]), "Umlaut/ß: {w}");
        }
        let e = errs("Die Straße führt zu Müller.");
        assert!(e.is_empty(), "falsche Markierung: {e:?}");
    }

    #[test]
    fn compound_rule_accepts_known_and_new_compounds() {
        let user: Vec<String> = Vec::new();
        for w in ["Haustür", "Gartentür", "Schreibtischlampe", "Krankenhaus"] {
            assert!(is_correct_word(w, false, &user, &[]), "Kompositum: {w}");
        }
        assert!(!is_correct_word("Hauszzz", false, &user, &[]));
        assert!(is_compound("Haustür", &[]));
        assert!(is_compound("Gartentür", &[]));
        assert!(is_compound("Kinderwagen", &[]));
        assert!(!is_compound("Hauszzz", &[]));
    }

    #[test]
    fn numbers_dates_abbreviations_and_names_are_not_marked() {
        let text = "Am 25.12.2026 zahlt Dr. Erika Mustermann z.B. 1.234,56 € an Str. Nr. 5 in Berlin, usw.";
        let e = errs(text);
        assert!(e.is_empty(), "falsche Markierungen: {e:?}");
    }

    #[test]
    fn suggestion_order_is_by_similarity() {
        let s = suggestions("falschh", &[], 3);
        assert_eq!(s.first().map(|x| x.as_str()), Some("falsch"), "Vorschläge: {s:?}");
        assert_eq!(s.len(), 3);
        let s = suggestions("Berln", &[], 3);
        assert_eq!(s.first().map(|x| x.as_str()), Some("Berlin"), "Vorschläge: {s:?}");
        let s = suggestions("Müler", &[], 3);
        assert!(s.iter().any(|x| x == "Müller"), "Vorschläge: {s:?}");
    }

    #[test]
    fn own_dictionary_words_are_used() {
        let user = vec!["StrudelOffice".to_string(), "Wortzauber".to_string()];
        assert!(is_correct_word("StrudelOffice", false, &user, &[]));
        assert!(is_correct_word("Wortzauber", false, &user, &[]));
        assert!(check_text("StrudelOffice kann Wortzauber.", &user, &[]).is_empty());
        assert!(is_correct_word("falschh", false, &[], &["falschh".to_string()]));
    }

    #[test]
    fn document_offsets_match_flat_text() {
        let mut doc = Document::default();
        let mut p1 = crate::writer::Paragraph::new();
        p1.runs.push(crate::writer::Run::plain("Das ist falschh."));
        let mut p2 = crate::writer::Paragraph::new();
        p2.runs.push(crate::writer::Run::plain("Und hier auch falschh."));
        doc.paragraphs = vec![p1, p2];
        let e = check_document(&doc, &[], &[]);
        let flat = doc.flat_text();
        assert_eq!(e.len(), 2);
        for err in &e {
            assert_eq!(flat.chars().skip(err.start).take(err.end - err.start).collect::<String>(), err.word);
        }
        let ranges = find_word_ranges(&doc, "falschh");
        assert_eq!(ranges, vec![(e[0].start, e[0].end), (e[1].start, e[1].end)]);
    }
    fn errs_in(lang: Lang, text: &str) -> Vec<String> {
        check_text_in(lang, text, &[], &[]).into_iter().map(|e| e.word).collect()
    }

    #[test]
    fn english_dictionary_has_at_least_50k_words() {
        assert!(is_supported(Lang::De));
        assert!(is_supported(Lang::En));
        assert!(!is_supported(Lang::Ru));
        assert!(dictionary_word_count_in(Lang::En) >= 50_000);
        assert!(dictionary_word_count_in(Lang::De) >= 50_000);
        for w in ["hello", "world", "Monday", "London", "don't", "it's", "quick", "brown", "fox"] {
            assert!(dictionary_contains_in(Lang::En, w), "fehlt: {w}");
        }
    }

    #[test]
    fn english_common_sentences_are_accepted() {
        assert!(check_text_in(Lang::En, "This is a simple test with a few common words.", &[], &[]).is_empty());
        let text = "On Monday I don't think it's wrong for Alice and Bob to visit London.";
        let e = errs_in(Lang::En, text);
        assert!(e.is_empty(), "falsche Markierung: {e:?}");
    }

    #[test]
    fn english_misspellings_are_marked() {
        let e = errs_in(Lang::En, "This is teh speling test.");
        assert_eq!(e, vec!["teh", "speling"]);
        let e = errs_in(Lang::En, "I recieve definately a wrongg word.");
        assert!(e.contains(&"recieve".to_string()));
        assert!(e.contains(&"definately".to_string()));
        assert!(e.contains(&"wrongg".to_string()));
        assert!(!e.contains(&"word".to_string()));
    }

    #[test]
    fn english_suggestions_are_offered() {
        let s = suggestions_in(Lang::En, "speling", &[], 5);
        assert!(s.contains(&"spelling".to_string()), "speling -> {s:?}");
        let s = suggestions_in(Lang::En, "teh", &[], 5);
        assert!(s.contains(&"the".to_string()), "teh -> {s:?}");
        let s = suggestions_in(Lang::En, "recieve", &[], 5);
        assert!(s.contains(&"receive".to_string()), "recieve -> {s:?}");
        let s = suggestions_in(Lang::En, "Londn", &[], 5);
        assert!(s.contains(&"London".to_string()), "Londn -> {s:?}");
    }

    #[test]
    fn english_possessives_and_contractions_are_accepted() {
        let user = Vec::new();
        for w in ["John's", "Alice's", "don't", "it's", "can't", "we're", "they've", "I'll", "o'clock"] {
            assert!(is_correct_word_in(w, false, Lang::En, &user, &[]), "soll richtig sein: {w}");
        }
        assert!(check_text_in(Lang::En, "John's book and Alice's notes are here.", &[], &[]).is_empty());
        assert!(check_text_in(Lang::En, "It\u{2019}s fine, don\u{2019}t worry.", &[], &[]).is_empty());
        assert!(errs_in(Lang::En, "Jhon's book is here.").iter().any(|w| w == "Jhon's"));
    }

    #[test]
    fn english_user_dictionary_and_ignore_work() {
        let user = vec!["StrudelOffice".to_string(), "Zauberwort".to_string()];
        assert!(is_correct_word_in("StrudelOffice", false, Lang::En, &user, &[]));
        assert!(check_text_in(Lang::En, "StrudelOffice uses Zauberwort.", &user, &[]).is_empty());
        let ignored = vec!["foobaz".to_string()];
        assert!(check_text_in(Lang::En, "This foobaz is fine.", &[], &ignored).is_empty());
        let e: Vec<String> = check_text_in(Lang::En, "This foobaz is wronggg.", &[], &ignored).into_iter().map(|e| e.word).collect();
        assert_eq!(e, vec!["wronggg"]);
    }

    #[test]
    fn english_capitalisation_is_lenient_for_names_and_sentences() {
        let user = Vec::new();
        for w in ["London", "london", "Monday", "monday", "English", "english", "NASA", "OK", "I"] {
            assert!(is_correct_word_in(w, false, Lang::En, &user, &[]), "soll richtig sein: {w}");
        }
        let e = errs_in(Lang::En, "i am fine and london is big.");
        assert!(e.is_empty(), "falsche Markierung: {e:?}");
    }

    #[test]
    fn english_offsets_range_and_word_ranges_match_document() {
        use crate::writer::Document;
        let mut doc = Document::default();
        let mut p1 = crate::writer::Paragraph::new();
        p1.runs.push(crate::writer::Run::plain("This is teh first line."));
        let mut p2 = crate::writer::Paragraph::new();
        p2.runs.push(crate::writer::Run::plain("And speling on the second line."));
        doc.paragraphs = vec![p1, p2];
        let all = check_document_in(Lang::En, &doc, &[], &[]);
        assert_eq!(all.iter().map(|e| e.word.as_str()).collect::<Vec<_>>(), vec!["teh", "speling"]);
        let flat = doc.flat_text();
        for e in &all {
            let got: String = flat.chars().skip(e.start).take(e.end - e.start).collect();
            assert_eq!(got, e.word, "Offset stimmt nicht: {e:?}");
        }
        let only_second = check_paragraph_range_in(Lang::En, &doc, 1, 1, &[], &[]);
        assert_eq!(only_second.len(), 1);
        assert_eq!(only_second[0].word, "speling");
        assert!(only_second[0].start >= doc.paragraphs[0].text().chars().count() + 1);
        let ranges = find_word_ranges_in(Lang::En, &doc, "speling");
        assert_eq!(ranges.len(), 1);
        let rtext: String = flat.chars().skip(ranges[0].0).take(ranges[0].1 - ranges[0].0).collect();
        assert_eq!(rtext, "speling");
    }

}
