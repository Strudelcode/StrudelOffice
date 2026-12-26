//! Kleine Helfer für Office-Dateien im ZIP/XML-Format: ein ZIP-Leser (nur
//! entpacken, was gebraucht wird), ein ZIP-Schreiber, ein XML-Baum, Basis64
//! für eingebettete Bilder sowie gemeinsame Teile (Thema, Dokumentangaben).
//! Alles in Rust, ohne Browser.

use std::cell::Cell;

/// Größte entpackte Datei, die aus einem Archiv gelesen wird (Schutz vor ZIP-Bomben).
pub const MAX_ENTRY_BYTES: usize = 64 * 1024 * 1024;
/// Größte Summe aller entpackten Teile einer Datei.
pub const MAX_TOTAL_BYTES: usize = 128 * 1024 * 1024;
/// Größte Zahl von Einträgen im Archiv.
pub const MAX_ENTRIES: usize = 4096;
/// Largest allowed nesting depth of XML elements inside an Office part.
pub const MAX_XML_DEPTH: usize = 256;

pub const MSG_BROKEN: &str = "Die Datei ist beschädigt und konnte nicht gelesen werden.";
pub const MSG_BROKEN_XML: &str = "Die Datei ist beschädigt (ihr Inhalt lässt sich nicht lesen).";

// ---------------------------------------------------------------------------
// ZIP
// ---------------------------------------------------------------------------

struct Entry {
    name: String,
    method: u16,
    comp_size: usize,
    uncomp_size: usize,
    local_off: usize,
    encrypted: bool,
}

/// Ein geöffnetes ZIP-Archiv. Liest nur die Einträge, die der Import braucht.
pub struct Zip<'a> {
    data: &'a [u8],
    entries: Vec<Entry>,
    total: Cell<usize>,
}

fn u16_at(d: &[u8], i: usize) -> Option<u16> {
    d.get(i..i + 2).map(|b| u16::from_le_bytes([b[0], b[1]]))
}
fn u32_at(d: &[u8], i: usize) -> Option<u32> {
    d.get(i..i + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

impl<'a> Zip<'a> {
    /// Öffnet das Archiv. `Err` bedeutet: keine gültige ZIP-Datei (beschädigt
    /// oder kein Office-Dokument).
    pub fn open(data: &'a [u8]) -> Result<Zip<'a>, String> {
        if data.len() < 22 {
            return Err(MSG_BROKEN.to_string());
        }
        // End-of-central-directory: Signatur 0x06054b50, höchstens 64 KB Kommentar.
        let min = data.len().saturating_sub(22 + 65_535);
        let mut eocd = None;
        let mut i = data.len() - 22;
        loop {
            if u32_at(data, i) == Some(0x0605_4b50) {
                eocd = Some(i);
                break;
            }
            if i == min || i == 0 {
                break;
            }
            i -= 1;
        }
        let Some(eocd) = eocd else {
            return Err(MSG_BROKEN.to_string());
        };
        let count = u16_at(data, eocd + 10).unwrap_or(0) as usize;
        let cd_off = u32_at(data, eocd + 16).unwrap_or(0) as usize;
        if count == 0 || count > MAX_ENTRIES {
            return Err(MSG_BROKEN.to_string());
        }
        let mut entries = Vec::with_capacity(count);
        let mut p = cd_off;
        for _ in 0..count {
            if u32_at(data, p) != Some(0x0201_4b50) {
                return Err(MSG_BROKEN.to_string());
            }
            let flags = u16_at(data, p + 8).unwrap_or(0);
            let method = u16_at(data, p + 10).unwrap_or(0);
            let comp_size = u32_at(data, p + 20).unwrap_or(0) as usize;
            let uncomp_size = u32_at(data, p + 24).unwrap_or(0) as usize;
            let name_len = u16_at(data, p + 28).unwrap_or(0) as usize;
            let extra_len = u16_at(data, p + 30).unwrap_or(0) as usize;
            let comment_len = u16_at(data, p + 32).unwrap_or(0) as usize;
            let local_off = u32_at(data, p + 42).unwrap_or(0) as usize;
            let name_bytes = data.get(p + 46..p + 46 + name_len).ok_or_else(|| MSG_BROKEN.to_string())?;
            let name = String::from_utf8_lossy(name_bytes).replace('\\', "/");
            entries.push(Entry {
                name,
                method,
                comp_size,
                uncomp_size,
                local_off,
                encrypted: flags & 1 != 0,
            });
            p = p + 46 + name_len + extra_len + comment_len;
            if p > data.len() {
                return Err(MSG_BROKEN.to_string());
            }
        }
        Ok(Zip { data, entries, total: Cell::new(0) })
    }

    pub fn has(&self, name: &str) -> bool {
        self.entries.iter().any(|e| e.name == name)
    }

    /// Namen aller Einträge im Archiv.
    pub fn names(&self) -> Vec<String> {
        self.entries.iter().map(|e| e.name.clone()).collect()
    }

    /// Liest einen Eintrag. `Ok(None)` heißt: gibt es nicht.
    pub fn read(&self, name: &str) -> Result<Option<Vec<u8>>, String> {
        let Some(e) = self.entries.iter().find(|e| e.name == name) else {
            return Ok(None);
        };
        if e.encrypted {
            return Err("Die Datei ist mit einem Kennwort geschützt. Geschützte Dateien können nicht geöffnet werden.".to_string());
        }
        let lo = e.local_off;
        if u32_at(self.data, lo) != Some(0x0403_4b50) {
            return Err(MSG_BROKEN.to_string());
        }
        let nlen = u16_at(self.data, lo + 26).unwrap_or(0) as usize;
        let xlen = u16_at(self.data, lo + 28).unwrap_or(0) as usize;
        let start = lo + 30 + nlen + xlen;
        let end = start.checked_add(e.comp_size).ok_or_else(|| MSG_BROKEN.to_string())?;
        let raw = self.data.get(start..end).ok_or_else(|| MSG_BROKEN.to_string())?;
        let remaining = MAX_TOTAL_BYTES.saturating_sub(self.total.get());
        let limit = MAX_ENTRY_BYTES.min(remaining);
        if e.uncomp_size > limit {
            return Err("Die Datei ist zu groß für StrudelOffice.".to_string());
        }
        let out = match e.method {
            0 => {
                if raw.len() > limit {
                    return Err("Die Datei ist zu groß für StrudelOffice.".to_string());
                }
                raw.to_vec()
            }
            8 => {
                if raw.len() > MAX_ENTRY_BYTES {
                    return Err("Die Datei ist zu groß für StrudelOffice.".to_string());
                }
                miniz_oxide::inflate::decompress_to_vec_with_limit(raw, limit)
                    .map_err(|_| "Die Datei ist zu groß für StrudelOffice.".to_string())?
            }
            _ => return Err("Die Datei nutzt eine unbekannte Kompressionsart und kann nicht geöffnet werden.".to_string()),
        };
        if out.len() > MAX_ENTRY_BYTES {
            return Err("Die Datei ist zu groß für StrudelOffice.".to_string());
        }
        let total = self.total.get() + out.len();
        if total > MAX_TOTAL_BYTES {
            return Err("Die Datei ist zu groß für StrudelOffice.".to_string());
        }
        self.total.set(total);
        Ok(Some(out))
    }

    /// Liest einen Eintrag als UTF-8-Text.
    pub fn read_text(&self, name: &str) -> Result<Option<String>, String> {
        Ok(self.read(name)?.map(|b| String::from_utf8_lossy(&b).into_owned()))
    }
}

// ---------------------------------------------------------------------------
// XML-Baum
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub struct XEl {
    /// Name ohne Namensraum-Präfix (z. B. "p" für `<w:p>`).
    pub name: String,
    /// Attribute ohne Präfix; `xmlns`-Deklarationen sind weggelassen.
    pub attrs: Vec<(String, String)>,
    pub kids: Vec<XNode>,
}

#[derive(Debug, Clone)]
pub enum XNode {
    El(XEl),
    Text(String),
}

fn local_name(raw: &str) -> String {
    match raw.rsplit_once(':') {
        Some((_, l)) => l.to_string(),
        None => raw.to_string(),
    }
}

impl XEl {
    pub fn attr(&self, name: &str) -> Option<&str> {
        self.attrs.iter().find(|(k, _)| k == name).map(|(_, v)| v.as_str())
    }
    pub fn attr_f(&self, name: &str) -> f32 {
        self.attr(name).and_then(|v| v.trim().parse::<f32>().ok()).unwrap_or(0.0)
    }
    pub fn attr_i(&self, name: &str) -> Option<i64> {
        self.attr(name).and_then(|v| v.trim().parse::<i64>().ok())
    }
    pub fn elems(&self) -> impl Iterator<Item = &XEl> {
        self.kids.iter().filter_map(|k| match k {
            XNode::El(e) => Some(e),
            _ => None,
        })
    }
    pub fn child(&self, name: &str) -> Option<&XEl> {
        self.elems().find(|e| e.name == name)
    }
    pub fn kids_named<'s>(&'s self, name: &'s str) -> impl Iterator<Item = &'s XEl> + 's {
        self.elems().filter(move |e| e.name == name)
    }
    /// Erster Nachfahre mit diesem Namen (Tiefensuche).
    pub fn find(&self, name: &str) -> Option<&XEl> {
        for e in self.elems() {
            if e.name == name {
                return Some(e);
            }
            if let Some(found) = e.find(name) {
                return Some(found);
            }
        }
        None
    }
    pub fn find_all<'s>(&'s self, name: &str, out: &mut Vec<&'s XEl>) {
        for e in self.elems() {
            if e.name == name {
                out.push(e);
            }
            e.find_all(name, out);
        }
    }
    /// Text direkt in diesem Element (ohne Kind-Elemente).
    pub fn text(&self) -> String {
        let mut s = String::new();
        for k in &self.kids {
            if let XNode::Text(t) = k {
                s.push_str(t);
            }
        }
        s
    }
    /// Text dieses Elements und aller Nachfahren.
    pub fn all_text(&self) -> String {
        let mut s = String::new();
        for k in &self.kids {
            match k {
                XNode::Text(t) => s.push_str(t),
                XNode::El(e) => s.push_str(&e.all_text()),
            }
        }
        s
    }
}

fn xml_attrs(reader: &quick_xml::Reader<&[u8]>, e: &quick_xml::events::BytesStart) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for a in e.attributes().flatten() {
        let key = a.key.as_ref().to_string();
        if key == "xmlns" || key.starts_with("xmlns:") {
            continue;
        }
        let val = match a.unescape_value() {
            Ok(v) => v.into_owned(),
            Err(_) => a.value.as_ref().to_string(),
        };
        let _ = reader;
        out.push((local_name(&key), val));
    }
    out
}

fn resolve_ref(name: &str) -> String {
    match name {
        "amp" => "&".to_string(),
        "lt" => "<".to_string(),
        "gt" => ">".to_string(),
        "quot" => "\"".to_string(),
        "apos" => "'".to_string(),
        other => {
            if let Some(num) = other.strip_prefix('#') {
                let code = if let Some(hex) = num.strip_prefix('x').or_else(|| num.strip_prefix('X')) {
                    u32::from_str_radix(hex, 16).ok()
                } else {
                    num.parse::<u32>().ok()
                };
                code.and_then(char::from_u32).map(|c| c.to_string()).unwrap_or_default()
            } else {
                String::new()
            }
        }
    }
}

fn attach(stack: &mut Vec<XEl>, root: &mut Option<XEl>, node: XNode) {
    match stack.last_mut() {
        Some(parent) => parent.kids.push(node),
        None => {
            if let XNode::El(el) = node {
                if root.is_none() {
                    *root = Some(el);
                }
            }
        }
    }
}

/// Liest ein XML-Dokument in einen einfachen Baum. Präfixe werden entfernt.
pub fn parse_xml(src: &str) -> Result<XEl, String> {
    use quick_xml::events::Event;
    let mut reader = quick_xml::Reader::from_str(src);
    reader.config_mut().trim_text(false);
    let mut stack: Vec<XEl> = Vec::new();
    let mut root: Option<XEl> = None;
    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) => {
                if stack.len() >= MAX_XML_DEPTH {
                    return Err(MSG_BROKEN_XML.to_string());
                }
                let name = local_name(e.name().as_ref());
                let attrs = xml_attrs(&reader, &e);
                stack.push(XEl { name, attrs, kids: Vec::new() });
            }
            Ok(Event::Empty(e)) => {
                if stack.len() >= MAX_XML_DEPTH {
                    return Err(MSG_BROKEN_XML.to_string());
                }
                let name = local_name(e.name().as_ref());
                let attrs = xml_attrs(&reader, &e);
                attach(&mut stack, &mut root, XNode::El(XEl { name, attrs, kids: Vec::new() }));
            }
            Ok(Event::End(_)) => {
                if let Some(el) = stack.pop() {
                    attach(&mut stack, &mut root, XNode::El(el));
                }
            }
            Ok(Event::Text(t)) => {
                let raw = t.into_inner();
                if !raw.is_empty() {
                    attach(&mut stack, &mut root, XNode::Text(raw.into_owned()));
                }
            }
            Ok(Event::GeneralRef(r)) => {
                let name = r.as_ref().to_string();
                let text = resolve_ref(&name);
                if !text.is_empty() {
                    attach(&mut stack, &mut root, XNode::Text(text));
                }
            }
            Ok(Event::CData(c)) => {
                let text = c.as_ref().to_string();
                if !text.is_empty() {
                    attach(&mut stack, &mut root, XNode::Text(text));
                }
            }
            Ok(Event::Eof) => break,
            Err(_) => return Err(MSG_BROKEN_XML.to_string()),
            _ => {}
        }
    }
    root.ok_or_else(|| MSG_BROKEN_XML.to_string())
}

// ---------------------------------------------------------------------------
// Basis64 und Pfade
// ---------------------------------------------------------------------------

/// Basis64 (Standard, mit Auffüllung) für eingebettete Bilder als data-URL.
pub fn base64(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity((data.len() + 2) / 3 * 4);
    for chunk in data.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = *chunk.get(1).unwrap_or(&0) as u32;
        let b2 = *chunk.get(2).unwrap_or(&0) as u32;
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(T[((n >> 18) & 63) as usize] as char);
        out.push(T[((n >> 12) & 63) as usize] as char);
        out.push(if chunk.len() > 1 { T[((n >> 6) & 63) as usize] as char } else { '=' });
        out.push(if chunk.len() > 2 { T[(n & 63) as usize] as char } else { '=' });
    }
    out
}

/// MIME-Typ eines Bildes anhand der ersten Bytes.
pub fn image_mime(data: &[u8]) -> &'static str {
    if data.starts_with(b"\x89PNG") {
        "image/png"
    } else if data.starts_with(&[0xFF, 0xD8]) {
        "image/jpeg"
    } else if data.starts_with(b"GIF8") {
        "image/gif"
    } else if data.starts_with(b"BM") {
        "image/bmp"
    } else if data.len() > 12 && &data[0..4] == b"RIFF" && &data[8..12] == b"WEBP" {
        "image/webp"
    } else {
        "image/png"
    }
}

/// Macht aus einem Bild-Bytes einen data-URL für die Anzeige.
pub fn data_url(data: &[u8]) -> String {
    format!("data:{};base64,{}", image_mime(data), base64(data))
}

/// Verzeichnis eines Teils im Archiv ("word/document.xml" -> "word").
pub fn part_dir(part: &str) -> &str {
    match part.rsplit_once('/') {
        Some((d, _)) => d,
        None => "",
    }
}

/// Löst ein Ziel aus einer .rels-Datei relativ zum Teil auf.
/// `part` ist der Teil, zu dem die Beziehungen gehören ("word/document.xml").
pub fn resolve_target(part: &str, target: &str) -> String {
    if let Some(t) = target.strip_prefix('/') {
        return t.to_string();
    }
    let dir = part_dir(part);
    let mut segs: Vec<&str> = if dir.is_empty() { Vec::new() } else { dir.split('/').collect() };
    for seg in target.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                segs.pop();
            }
            s => segs.push(s),
        }
    }
    segs.join("/")
}

/// Pfad der .rels-Datei zu einem Teil ("word/document.xml" -> "word/_rels/document.xml.rels").
pub fn rels_path(part: &str) -> String {
    match part.rsplit_once('/') {
        Some((d, f)) => format!("{d}/_rels/{f}.rels"),
        None => format!("_rels/{part}.rels"),
    }
}

/// Eine Beziehung aus einer .rels-Datei: Id, Typ (letzter Teil der URL) und Ziel.
#[derive(Debug, Clone)]
pub struct Rel {
    pub id: String,
    pub kind: String,
    pub target: String,
}

/// Liest alle Beziehungen einer .rels-Datei. Fehlt sie, ist die Liste leer.
pub fn read_rels(zip: &Zip, part: &str) -> Vec<Rel> {
    let path = rels_path(part);
    let Ok(Some(text)) = zip.read_text(&path) else { return Vec::new() };
    let Ok(root) = parse_xml(&text) else { return Vec::new() };
    let mut out = Vec::new();
    for rel in root.kids_named("Relationship") {
        let id = rel.attr("Id").unwrap_or("").to_string();
        let typ = rel.attr("Type").unwrap_or("");
        let kind = typ.rsplit('/').next().unwrap_or("").to_string();
        let target = rel.attr("Target").unwrap_or("");
        out.push(Rel { id, kind, target: resolve_target(part, target) });
    }
    out
}

/// Beziehung mit dieser Id.
pub fn rel_target(rels: &[Rel], id: &str) -> Option<String> {
    rels.iter().find(|r| r.id == id).map(|r| r.target.clone())
}

/// Erster Beziehungspfad dieses Typs (z. B. "header").
pub fn rel_of_kind(rels: &[Rel], kind: &str) -> Option<String> {
    rels.iter().find(|r| r.kind == kind).map(|r| r.target.clone())
}

/// Titel aus docProps/core.xml (dc:title), falls vorhanden.
pub fn core_title(zip: &Zip) -> Option<String> {
    let text = zip.read_text("docProps/core.xml").ok()??;
    let root = parse_xml(&text).ok()?;
    let t = root.find("title")?.all_text();
    let t = t.trim().to_string();
    if t.is_empty() {
        None
    } else {
        Some(t)
    }
}

// ---------------------------------------------------------------------------
// Schreiben: ZIP, XML-Hilfen und gemeinsame Teile (Thema, Dokumentangaben)
// ---------------------------------------------------------------------------

/// Escapes text for XML element content and attribute values.
pub fn xesc(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            '\t' | '\n' | '\r' => out.push(c),
            c if (c as u32) < 0x20 => {}
            c => out.push(c),
        }
    }
    out
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc: u32 = 0xFFFF_FFFF;
    for &b in data {
        crc ^= b as u32;
        for _ in 0..8 {
            crc = if crc & 1 != 0 { (crc >> 1) ^ 0xEDB8_8320 } else { crc >> 1 };
        }
    }
    !crc
}

/// Schreibt ein ZIP-Archiv (Deflate für XML/Text, unkomprimiert für Bilder).
pub struct ZipWriter {
    data: Vec<u8>,
    central: Vec<u8>,
    count: u16,
}

impl Default for ZipWriter {
    fn default() -> Self {
        Self::new()
    }
}

impl ZipWriter {
    pub fn new() -> Self {
        Self { data: Vec::new(), central: Vec::new(), count: 0 }
    }

    /// Fügt einen Teil hinzu. Der Name wird relativ zum Archivwurzelverzeichnis erwartet.
    pub fn add(&mut self, name: &str, content: &[u8]) {
        let crc = crc32(content);
        // Einträge werden unkomprimiert gespeichert (Methode 0): Das spart den
        // Kompressor im WebAssembly-Paket; Office-Dateien aus StrudelOffice sind
        // ohnehin klein.
        let (method, payload): (u16, Vec<u8>) = (0, content.to_vec());
        let offset = self.data.len() as u32;
        let nb = name.as_bytes();
        let flags: u16 = 0x0800; // Dateinamen sind UTF-8
        let (dtime, ddate): (u16, u16) = (0, 0x21); // 01.01.1980, 00:00
        self.data.extend_from_slice(&0x0403_4b50u32.to_le_bytes());
        self.data.extend_from_slice(&20u16.to_le_bytes());
        self.data.extend_from_slice(&flags.to_le_bytes());
        self.data.extend_from_slice(&method.to_le_bytes());
        self.data.extend_from_slice(&dtime.to_le_bytes());
        self.data.extend_from_slice(&ddate.to_le_bytes());
        self.data.extend_from_slice(&crc.to_le_bytes());
        self.data.extend_from_slice(&(payload.len() as u32).to_le_bytes());
        self.data.extend_from_slice(&(content.len() as u32).to_le_bytes());
        self.data.extend_from_slice(&(nb.len() as u16).to_le_bytes());
        self.data.extend_from_slice(&0u16.to_le_bytes());
        self.data.extend_from_slice(nb);
        self.data.extend_from_slice(&payload);

        self.central.extend_from_slice(&0x0201_4b50u32.to_le_bytes());
        self.central.extend_from_slice(&20u16.to_le_bytes());
        self.central.extend_from_slice(&20u16.to_le_bytes());
        self.central.extend_from_slice(&flags.to_le_bytes());
        self.central.extend_from_slice(&method.to_le_bytes());
        self.central.extend_from_slice(&dtime.to_le_bytes());
        self.central.extend_from_slice(&ddate.to_le_bytes());
        self.central.extend_from_slice(&crc.to_le_bytes());
        self.central.extend_from_slice(&(payload.len() as u32).to_le_bytes());
        self.central.extend_from_slice(&(content.len() as u32).to_le_bytes());
        self.central.extend_from_slice(&(nb.len() as u16).to_le_bytes());
        self.central.extend_from_slice(&0u16.to_le_bytes());
        self.central.extend_from_slice(&0u16.to_le_bytes());
        self.central.extend_from_slice(&0u16.to_le_bytes());
        self.central.extend_from_slice(&0u16.to_le_bytes());
        self.central.extend_from_slice(&0u32.to_le_bytes());
        self.central.extend_from_slice(&offset.to_le_bytes());
        self.central.extend_from_slice(nb);
        self.count += 1;
    }

    pub fn add_text(&mut self, name: &str, text: &str) {
        self.add(name, text.as_bytes());
    }

    /// Schließt das Archiv ab und liefert die fertigen Bytes.
    pub fn finish(mut self) -> Vec<u8> {
        let cd_off = self.data.len() as u32;
        let cd_size = self.central.len() as u32;
        self.data.extend_from_slice(&self.central);
        self.data.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
        self.data.extend_from_slice(&0u16.to_le_bytes());
        self.data.extend_from_slice(&0u16.to_le_bytes());
        self.data.extend_from_slice(&self.count.to_le_bytes());
        self.data.extend_from_slice(&self.count.to_le_bytes());
        self.data.extend_from_slice(&cd_size.to_le_bytes());
        self.data.extend_from_slice(&cd_off.to_le_bytes());
        self.data.extend_from_slice(&0u16.to_le_bytes());
        self.data
    }
}

/// Basis64 dekodieren (für data-URLs der Bilder).
pub fn base64_decode(s: &str) -> Option<Vec<u8>> {
    let val = |c: u8| -> Option<u32> {
        match c {
            b'A'..=b'Z' => Some((c - b'A') as u32),
            b'a'..=b'z' => Some((c - b'a' + 26) as u32),
            b'0'..=b'9' => Some((c - b'0' + 52) as u32),
            b'+' => Some(62),
            b'/' => Some(63),
            _ => None,
        }
    };
    let mut out = Vec::new();
    let mut buf: u32 = 0;
    let mut bits = 0u32;
    for &b in s.as_bytes() {
        if b == b'=' {
            break;
        }
        if b.is_ascii_whitespace() {
            continue;
        }
        let v = val(b)?;
        buf = (buf << 6) | v;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push(((buf >> bits) & 0xFF) as u8);
        }
    }
    Some(out)
}

/// Zerlegt eine data-URL in MIME-Typ und Bytes. `None`, wenn es keine data-URL ist.
pub fn decode_data_url(url: &str) -> Option<(String, Vec<u8>)> {
    let rest = url.strip_prefix("data:")?;
    let (head, data) = rest.split_once(',')?;
    let mime = head.split(';').next().unwrap_or("application/octet-stream").to_string();
    if head.ends_with(";base64") {
        base64_decode(data).map(|b| (mime, b))
    } else {
        Some((mime, data.as_bytes().to_vec()))
    }
}

/// Dateiendung für ein eingebettetes Bild.
pub fn ext_for_mime(mime: &str) -> &'static str {
    match mime {
        "image/jpeg" | "image/jpg" => "jpeg",
        "image/gif" => "gif",
        "image/bmp" => "bmp",
        "image/webp" => "webp",
        _ => "png",
    }
}

/// Pixelmaße eines Bildes aus den Kopfdaten (PNG, GIF, JPEG); sonst 4:3.
pub fn image_size(data: &[u8]) -> (f32, f32) {
    if data.len() >= 24 && data.starts_with(b"\x89PNG") {
        let w = u32::from_be_bytes([data[16], data[17], data[18], data[19]]) as f32;
        let h = u32::from_be_bytes([data[20], data[21], data[22], data[23]]) as f32;
        if w > 0.0 && h > 0.0 {
            return (w, h);
        }
    }
    if data.len() >= 10 && data.starts_with(b"GIF8") {
        let w = u16::from_le_bytes([data[6], data[7]]) as f32;
        let h = u16::from_le_bytes([data[8], data[9]]) as f32;
        if w > 0.0 && h > 0.0 {
            return (w, h);
        }
    }
    if data.len() > 4 && data[0] == 0xFF && data[1] == 0xD8 {
        let mut i = 2usize;
        while i + 9 < data.len() {
            if data[i] != 0xFF {
                i += 1;
                continue;
            }
            let marker = data[i + 1];
            if marker == 0xFF || marker == 0x01 || (0xD0..=0xD8).contains(&marker) {
                i += 2;
                continue;
            }
            if marker == 0xD9 || marker == 0xDA {
                break;
            }
            let seg = u16::from_be_bytes([data[i + 2], data[i + 3]]) as usize;
            let is_sof = matches!(marker, 0xC0..=0xC3 | 0xC5..=0xC7 | 0xC9..=0xCB | 0xCD..=0xCF);
            if is_sof {
                let h = u16::from_be_bytes([data[i + 5], data[i + 6]]) as f32;
                let w = u16::from_be_bytes([data[i + 7], data[i + 8]]) as f32;
                if w > 0.0 && h > 0.0 {
                    return (w, h);
                }
                break;
            }
            if seg < 2 {
                break;
            }
            i += 2 + seg;
        }
    }
    (400.0, 300.0)
}

fn timestamp() -> String {
    // Fester Zeitstempel für reproduzierbare Dateien (2026-12-23T00:00:00Z).
    "2026-12-23T00:00:00Z".to_string()
}

/// docProps/core.xml mit Titel und Programmnamen (ohne persönliche Daten).
pub fn core_xml(title: &str) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<cp:coreProperties xmlns:cp=\"http://schemas.openxmlformats.org/package/2006/metadata/core-properties\" xmlns:dc=\"http://purl.org/dc/elements/1.1/\" xmlns:dcterms=\"http://purl.org/dc/terms/\" xmlns:dcmitype=\"http://purl.org/dc/dcmitype/\" xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\"><dc:title>{}</dc:title><dc:creator>StrudelOffice</dc:creator><cp:lastModifiedBy>StrudelOffice</cp:lastModifiedBy><dcterms:created xsi:type=\"dcterms:W3CDTF\">{ts}</dcterms:created><dcterms:modified xsi:type=\"dcterms:W3CDTF\">{ts}</dcterms:modified></cp:coreProperties>",
        xesc(title),
        ts = timestamp()
    )
}

/// docProps/app.xml mit dem Programmnamen.
pub fn app_xml() -> String {
    "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<Properties xmlns=\"http://schemas.openxmlformats.org/officeDocument/2006/extended-properties\" xmlns:vt=\"http://schemas.openxmlformats.org/officeDocument/2006/docPropsVTypes\"><Application>StrudelOffice</Application></Properties>".to_string()
}

/// Gemeinsames Farbschema und Schriftbild (thema1.xml) für Calc und Slides.
pub fn theme_xml() -> String {
    r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<a:theme xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" name="StrudelOffice"><a:themeElements><a:clrScheme name="StrudelOffice"><a:dk1><a:srgbClr val="000000"/></a:dk1><a:lt1><a:srgbClr val="FFFFFF"/></a:lt1><a:dk2><a:srgbClr val="1F3864"/></a:dk2><a:lt2><a:srgbClr val="DBE5F4"/></a:lt2><a:accent1><a:srgbClr val="2B579A"/></a:accent1><a:accent2><a:srgbClr val="E8A33D"/></a:accent2><a:accent3><a:srgbClr val="70AD47"/></a:accent3><a:accent4><a:srgbClr val="C00000"/></a:accent4><a:accent5><a:srgbClr val="7030A0"/></a:accent5><a:accent6><a:srgbClr val="00B0F0"/></a:accent6><a:hlink><a:srgbClr val="2B579A"/></a:hlink><a:folHlink><a:srgbClr val="7030A0"/></a:folHlink></a:clrScheme><a:fontScheme name="StrudelOffice"><a:majorFont><a:latin typeface="Calibri Light"/><a:ea typeface=""/><a:cs typeface=""/></a:majorFont><a:minorFont><a:latin typeface="Calibri"/><a:ea typeface=""/><a:cs typeface=""/></a:minorFont></a:fontScheme><a:fmtScheme name="StrudelOffice"><a:fillStyleLst><a:solidFill><a:schemeClr val="phClr"/></a:solidFill><a:solidFill><a:schemeClr val="phClr"/></a:solidFill><a:solidFill><a:schemeClr val="phClr"/></a:solidFill></a:fillStyleLst><a:lnStyleLst><a:ln w="9525" cap="flat" cmpd="sng" algn="ctr"><a:solidFill><a:schemeClr val="phClr"/></a:solidFill><a:prstDash val="solid"/></a:ln><a:ln w="19050" cap="flat" cmpd="sng" algn="ctr"><a:solidFill><a:schemeClr val="phClr"/></a:solidFill><a:prstDash val="solid"/></a:ln><a:ln w="28575" cap="flat" cmpd="sng" algn="ctr"><a:solidFill><a:schemeClr val="phClr"/></a:solidFill><a:prstDash val="solid"/></a:ln></a:lnStyleLst><a:effectStyleLst><a:effectStyle><a:effectLst/></a:effectStyle><a:effectStyle><a:effectLst/></a:effectStyle><a:effectStyle><a:effectLst/></a:effectStyle></a:effectStyleLst><a:bgFillStyleLst><a:solidFill><a:schemeClr val="phClr"/></a:solidFill><a:solidFill><a:schemeClr val="phClr"/></a:solidFill><a:solidFill><a:schemeClr val="phClr"/></a:solidFill></a:bgFillStyleLst></a:fmtScheme></a:themeElements><a:objectDefaults/><a:extraClrSchemeLst/></a:theme>"#.to_string()
}

/// Farben aus dem Office-Design (`theme1.xml`). Reihenfolge wie in OOXML
/// adressiert: 0 = lt1, 1 = dk1, 2 = lt2, 3 = dk2, 4..=9 = accent1..6,
/// 10 = hlink, 11 = folHlink.
#[derive(Clone, Debug, PartialEq)]
pub struct Theme {
    pub colors: [String; 12],
}

impl Default for Theme {
    fn default() -> Self {
        Theme {
            colors: [
                "#ffffff".into(),
                "#000000".into(),
                "#dbe5f4".into(),
                "#1f3864".into(),
                "#2b579a".into(),
                "#e8a33d".into(),
                "#70ad47".into(),
                "#c00000".into(),
                "#7030a0".into(),
                "#00b0f0".into(),
                "#2b579a".into(),
                "#7030a0".into(),
            ],
        }
    }
}

impl Theme {
    /// Lädt das Design aus dem Paket (Reihenfolge der Teile: Calc, Slides, Writer).
    pub fn load(zip: &Zip) -> Theme {
        for part in ["xl/theme/theme1.xml", "ppt/theme/theme1.xml", "word/theme/theme1.xml"] {
            if let Ok(Some(text)) = zip.read_text(part) {
                if let Ok(root) = parse_xml(&text) {
                    if let Some(t) = Theme::from_xml(&root) {
                        return t;
                    }
                }
            }
        }
        Theme::default()
    }

    pub fn from_xml(root: &XEl) -> Option<Theme> {
        let scheme = root.find("clrScheme")?;
        let mut colors: [String; 12] = Theme::default().colors;
        let slots = ["lt1", "dk1", "lt2", "dk2", "accent1", "accent2", "accent3", "accent4", "accent5", "accent6", "hlink", "folHlink"];
        let mut any = false;
        for (i, slot) in slots.iter().enumerate() {
            if let Some(el) = scheme.child(slot) {
                let hex = el
                    .child("srgbClr")
                    .and_then(|c| c.attr("val"))
                    .or_else(|| el.child("sysClr").and_then(|c| c.attr("lastClr")))
                    .and_then(hex_color);
                if let Some(h) = hex {
                    colors[i] = h;
                    any = true;
                }
            }
        }
        if any {
            Some(Theme { colors })
        } else {
            None
        }
    }

    /// Farbe zu einem OOXML-Designindex (0..=11) mit optionalem Aufhellen/Abdunkeln.
    pub fn resolve(&self, index: usize, tint: Option<f64>) -> Option<String> {
        let base = self.colors.get(index)?;
        Some(apply_tint(base, tint.unwrap_or(0.0)))
    }

    /// Farbe zu einem Designnamen (z. B. `dk1`, `tx1`, `accent2`, `bg1`).
    pub fn resolve_name(&self, name: &str, tint: Option<f64>) -> Option<String> {
        let index = match name {
            "lt1" | "bg1" => 0,
            "dk1" | "tx1" => 1,
            "lt2" | "bg2" => 2,
            "dk2" | "tx2" => 3,
            "accent1" => 4,
            "accent2" => 5,
            "accent3" => 6,
            "accent4" => 7,
            "accent5" => 8,
            "accent6" => 9,
            "hlink" => 10,
            "folHlink" => 11,
            _ => return None,
        };
        self.resolve(index, tint)
    }
}

fn hex_color(v: &str) -> Option<String> {
    let t = v.trim();
    if t.len() == 6 && t.chars().all(|c| c.is_ascii_hexdigit()) {
        return Some(format!("#{}", t.to_ascii_lowercase()));
    }
    if t.len() == 8 && t.chars().all(|c| c.is_ascii_hexdigit()) {
        return Some(format!("#{}", t[2..].to_ascii_lowercase()));
    }
    None
}

/// OOXML-Tint (`tint`-Attribut, -1..1) auf eine Farbe anwenden: negativ dunkler,
/// positiv heller (im HLS-Farbraum, wie in den Office-Programmen).
pub fn apply_tint(hex: &str, tint: f64) -> String {
    let h = hex.trim_start_matches('#');
    if h.len() != 6 || tint.abs() < 0.0001 {
        return format!("#{}", h.to_ascii_lowercase());
    }
    let r = u8::from_str_radix(&h[0..2], 16).unwrap_or(0) as f64 / 255.0;
    let g = u8::from_str_radix(&h[2..4], 16).unwrap_or(0) as f64 / 255.0;
    let b = u8::from_str_radix(&h[4..6], 16).unwrap_or(0) as f64 / 255.0;
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let l0 = (max + min) / 2.0;
    let (mut hue, mut sat) = if (max - min).abs() < 1e-9 {
        (0.0, 0.0)
    } else {
        let d = max - min;
        let s = if l0 > 0.5 { d / (2.0 - max - min) } else { d / (max + min) };
        let hh = if max == r {
            ((g - b) / d + if g < b { 6.0 } else { 0.0 }) / 6.0
        } else if max == g {
            ((b - r) / d + 2.0) / 6.0
        } else {
            ((r - g) / d + 4.0) / 6.0
        };
        (hh, s)
    };
    let lum = if tint < 0.0 { l0 * (1.0 + tint) } else { l0 * (1.0 - tint) + tint };
    let lum = lum.clamp(0.0, 1.0);
    if sat.abs() < 1e-9 {
        hue = 0.0;
    }
    let q = if lum < 0.5 { lum * (1.0 + sat) } else { lum + sat - lum * sat };
    let p2 = 2.0 * lum - q;
    let hue_to = |mut t: f64| -> f64 {
        if t < 0.0 {
            t += 1.0;
        }
        if t > 1.0 {
            t -= 1.0;
        }
        if t < 1.0 / 6.0 {
            p2 + (q - p2) * 6.0 * t
        } else if t < 0.5 {
            q
        } else if t < 2.0 / 3.0 {
            p2 + (q - p2) * (2.0 / 3.0 - t) * 6.0
        } else {
            p2
        }
    };
    let (rr, gg, bb) = if sat.abs() < 1e-9 {
        (lum, lum, lum)
    } else {
        (hue_to(hue + 1.0 / 3.0), hue_to(hue), hue_to(hue - 1.0 / 3.0))
    };
    format!("#{:02x}{:02x}{:02x}", (rr * 255.0).round() as u8, (gg * 255.0).round() as u8, (bb * 255.0).round() as u8)
}

/// Prüft, ob ein Paket alle Teile hat, die im Manifest stehen, und ob jede
/// XML-Datei wohlgeformt ist. Nur für Tests und Prüfwerkzeuge gedacht.
pub fn verify_package(data: &[u8]) -> Result<Vec<String>, String> {
    let zip = Zip::open(data).map_err(|e| format!("ZIP: {e}"))?;
    let mut out = Vec::new();
    for probe in ["[Content_Types].xml", "_rels/.rels"] {
        if !zip.has(probe) {
            return Err(format!("Teil {probe} fehlt"));
        }
    }
    for name in zip.names() {
        out.push(name.clone());
        if name.ends_with(".xml") || name.ends_with(".rels") {
            let bytes = zip.read(&name)?.ok_or_else(|| format!("Teil {name} fehlt"))?;
            let text = String::from_utf8(bytes).map_err(|_| format!("{name}: kein UTF-8"))?;
            parse_xml(&text).map_err(|e| format!("{name}: {e}"))?;
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xml_depth_is_limited() {
        let deep = format!("<r>{}{}</r>", "<x>".repeat(300), "</x>".repeat(300));
        assert!(parse_xml(&deep).is_err());
        let ok = format!("<r>{}{}</r>", "<x>".repeat(50), "</x>".repeat(50));
        assert!(parse_xml(&ok).is_ok());
    }

    #[test]
    fn base64_matches_known_values() {
        assert_eq!(base64(b""), "");
        assert_eq!(base64(b"f"), "Zg==");
        assert_eq!(base64(b"fo"), "Zm8=");
        assert_eq!(base64(b"foo"), "Zm9v");
        assert_eq!(base64(b"foobar"), "Zm9vYmFy");
    }

    #[test]
    fn resolves_relative_and_absolute_targets() {
        assert_eq!(resolve_target("word/document.xml", "media/image1.png"), "word/media/image1.png");
        assert_eq!(resolve_target("ppt/slides/slide2.xml", "../media/image1.png"), "ppt/media/image1.png");
        assert_eq!(resolve_target("word/document.xml", "/word/styles.xml"), "word/styles.xml");
        assert_eq!(rels_path("word/document.xml"), "word/_rels/document.xml.rels");
        assert_eq!(rels_path("ppt/presentation.xml"), "ppt/_rels/presentation.xml.rels");
    }

    #[test]
    fn parses_xml_with_entities_and_namespaces() {
        let el = parse_xml(r#"<?xml version="1.0"?><w:root xmlns:w="u" w:a="1 &amp; 2"><w:t>Gr&#252;&#223;e &amp; &lt;T&gt;</w:t><w:empty/></w:root>"#).unwrap();
        assert_eq!(el.name, "root");
        assert_eq!(el.attr("a"), Some("1 & 2"));
        let t = el.child("t").unwrap();
        assert_eq!(t.text(), "Grüße & <T>");
        assert!(el.child("empty").is_some());
    }

    #[test]
    fn rejects_garbage_as_zip() {
        let err = Zip::open(b"no zip here at all, just some text .........................................................................").err().unwrap();
        assert_eq!(err, MSG_BROKEN);
        let err = Zip::open(b"PK\x03\x04 truncated").err().unwrap();
        assert_eq!(err, MSG_BROKEN);
    }
}
