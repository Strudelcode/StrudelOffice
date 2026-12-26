//! Localization core for StrudelOffice: pure Rust, no browser dependencies.
//!
//! The German UI text is the message key. Every other language lives in a
//! compiled catalog (`i18n_data.rs`) with exact entries and template entries
//! that contain `{}` placeholders. Templates use `{0}`, `{1}`, … in their
//! translations and may add plural forms with `{0:one|few|many}`.

use std::cell::Cell;

#[path = "i18n_data.rs"]
mod i18n_data;

/// Interface languages supported by StrudelOffice.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    De,
    En,
    Ru,
}

impl Lang {
    pub const ALL: [Lang; 3] = [Lang::De, Lang::En, Lang::Ru];

    /// ISO 639-1 code, also used for `<html lang>` and localStorage.
    pub fn code(self) -> &'static str {
        match self {
            Lang::De => "de",
            Lang::En => "en",
            Lang::Ru => "ru",
        }
    }

    /// Two-letter abbreviation for compact language buttons (DE / EN / RU).
    pub fn abbr(self) -> &'static str {
        match self {
            Lang::De => "DE",
            Lang::En => "EN",
            Lang::Ru => "RU",
        }
    }

    /// Name of the language in the language itself.
    pub fn native_name(self) -> &'static str {
        match self {
            Lang::De => "Deutsch",
            Lang::En => "English",
            Lang::Ru => "Русский",
        }
    }

    /// Parse a language code or browser tag such as `ru`, `ru-RU` or `de_DE`.
    pub fn from_tag(tag: &str) -> Option<Lang> {
        let tag = tag.trim().to_ascii_lowercase();
        let primary = tag.split(['-', '_']).next().unwrap_or("");
        match primary {
            "de" => Some(Lang::De),
            "en" => Some(Lang::En),
            "ru" => Some(Lang::Ru),
            _ => None,
        }
    }
}

thread_local! {
    /// Current interface language for non-browser helpers (defaults, samples).
    static CURRENT: Cell<Lang> = const { Cell::new(Lang::De) };
}

pub fn current() -> Lang {
    CURRENT.with(|c| c.get())
}

pub fn set_current(lang: Lang) {
    CURRENT.with(|c| c.set(lang));
}

/// Collapse every whitespace run (including line breaks and non-breaking
/// spaces) to one space and trim the ends.
pub fn normalize_ws(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut pending_space = false;
    for ch in text.chars() {
        if ch.is_whitespace() {
            if !out.is_empty() {
                pending_space = true;
            }
        } else {
            if pending_space {
                out.push(' ');
                pending_space = false;
            }
            out.push(ch);
        }
    }
    out
}

/// Translate `text` into `lang`. Unknown text is returned unchanged.
pub fn translate(lang: Lang, text: &str) -> String {
    translate_opt(lang, text).unwrap_or_else(|| text.to_string())
}

/// Translate into the current interface language (used for defaults and samples).
pub fn t(text: &str) -> String {
    translate(current(), text)
}

/// Translate a catalog template and insert `captures` verbatim (they are not
/// translated again). Use this for templates that embed user content such as
/// document titles, sheet names or pivot field names.
pub fn format_template(lang: Lang, key: &str, captures: &[&str]) -> String {
    if lang != Lang::De {
        let (exact, patterns) = tables(lang);
        if let Some((_, value)) = exact
            .binary_search_by(|(k, _)| (*k).cmp(key))
            .ok()
            .map(|i| &exact[i])
        {
            return render_raw(value, captures, lang);
        }
        if let Some((_, value)) = patterns
            .binary_search_by(|(k, _)| (*k).cmp(key))
            .ok()
            .map(|i| &patterns[i])
        {
            return render_raw(value, captures, lang);
        }
    }
    fill_braces(key, captures)
}

fn fill_braces(template: &str, captures: &[&str]) -> String {
    let mut out = String::with_capacity(template.len() + 16);
    let mut rest = template;
    let mut index = 0;
    while let Some(open) = rest.find("{}") {
        out.push_str(&rest[..open]);
        if let Some(capture) = captures.get(index) {
            out.push_str(capture);
            index += 1;
        }
        rest = &rest[open + 2..];
    }
    out.push_str(rest);
    out
}

/// Render a translated template with raw captures and plural forms.
fn render_raw(value: &str, captures: &[&str], lang: Lang) -> String {
    let mut out = String::with_capacity(value.len() + 16);
    let mut rest = value;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        let Some(close) = after.find('}') else {
            out.push_str(&rest[open..]);
            return out;
        };
        let spec = &after[..close];
        let (index_part, forms_part) = match spec.split_once(':') {
            Some((a, b)) => (a, Some(b)),
            None => (spec, None),
        };
        match index_part.trim().parse::<usize>() {
            Ok(index) if index < captures.len() => {
                let captured = captures[index];
                let chosen = match forms_part {
                    Some(forms) => pick_plural(lang, captured, forms),
                    None => captured.to_string(),
                };
                out.push_str(&chosen);
            }
            _ => {
                out.push('{');
                out.push_str(spec);
                out.push('}');
            }
        }
        rest = &after[close + 1..];
    }
    out.push_str(rest);
    out
}

/// Translate `text` into `lang`; `None` when there is no catalog entry.
pub fn translate_opt(lang: Lang, text: &str) -> Option<String> {
    if text.trim().is_empty() {
        return None;
    }
    lookup_with(lang, text, 0, false)
}

/// Translate an inline-rich UI signature whose output is inserted with
/// `innerHTML`. Captures from the DOM are HTML-escaped so user text can never
/// become executable markup.
pub fn translate_rich_opt(lang: Lang, text: &str) -> Option<String> {
    if text.trim().is_empty() {
        return None;
    }
    lookup_with(lang, text, 0, true)
}

fn lookup_with(lang: Lang, text: &str, depth: u8, rich: bool) -> Option<String> {
    if lang == Lang::De || depth > 3 {
        return None;
    }
    let (exact, patterns) = tables(lang);
    if let Some((_, value)) = exact
        .binary_search_by(|(key, _)| (*key).cmp(text))
        .ok()
        .map(|i| &exact[i])
    {
        return Some(render(value, &[], lang, depth, rich));
    }
    if let Some(value) = match_patterns(patterns, text, lang, rich, depth) {
        return Some(value);
    }
    // Try again with normalized whitespace (rendered HTML often carries
    // indentation and line breaks that are not part of the message).
    let norm = normalize_ws(text);
    if norm != text {
        if let Some((_, value)) = exact
            .binary_search_by(|(key, _)| (*key).cmp(norm.as_str()))
            .ok()
            .map(|i| &exact[i])
        {
            return Some(render(value, &[], lang, depth, rich));
        }
        if let Some(value) = match_patterns(patterns, &norm, lang, rich, depth) {
            return Some(value);
        }
    }
    // Lists such as import hints are joined with "; " before they reach the
    // UI. Translate each part and keep the separator.
    if depth == 0 && text.contains("; ") {
        let mut changed = false;
        let parts: Vec<String> = text
            .split("; ")
            .map(|part| match lookup_with(lang, part, 1, rich) {
                Some(t) => {
                    changed = true;
                    t
                }
                None => part.to_string(),
            })
            .collect();
        if changed {
            return Some(parts.join("; "));
        }
    }
    None
}

fn tables(lang: Lang) -> (&'static [(&'static str, &'static str)], &'static [(&'static str, &'static str)]) {
    match lang {
        Lang::De => (&[], &[]),
        Lang::En => (i18n_data::EN_EXACT, i18n_data::EN_PATTERNS),
        Lang::Ru => (i18n_data::RU_EXACT, i18n_data::RU_PATTERNS),
    }
}

fn match_patterns(
    patterns: &'static [(&'static str, &'static str)],
    text: &str,
    lang: Lang,
    rich: bool,
    depth: u8,
) -> Option<String> {
    // Several templates can match the same text (for example "Design: {}" and
    // the full "Design: <b>{}</b><br>Folie {} von {}<br>…" hint). Pick the most
    // specific match (longest literal text) instead of the first one in the
    // table, otherwise a short prefix pattern swallows whole sentences.
    let mut best: Option<(usize, &'static str, Vec<String>)> = None;
    for (key, value) in patterns {
        let Some(captures) = match_pattern(key, text) else { continue };
        let parts: Vec<&str> = key.split("{}").collect();
        // Patterns made only of placeholders around one short word ("{} von {}")
        // must not capture whole sentences or marked-up blocks.
        if key.starts_with("{}") && key.ends_with("{}") {
            let literal_chars: usize = parts.iter().map(|p| p.trim().chars().count()).sum();
            let bad_capture = captures.iter().any(|c| {
                c.chars().count() > 48 || c.contains(['.', '!', '?', '<', '>', '\n', ':'])
            });
            if literal_chars <= 10 && (bad_capture || text.chars().count() > 60) {
                continue;
            }
        }
        let score: usize = parts.iter().map(|p| p.chars().count()).sum();
        if best.as_ref().map(|(s, _, _)| score > *s).unwrap_or(true) {
            best = Some((score, value, captures));
        }
    }
    best.map(|(_, value, captures)| render_with(value, &captures, lang, rich, depth))
}

/// Match a `{}` template against text. Captures are returned in order.
fn match_pattern(pattern: &str, text: &str) -> Option<Vec<String>> {
    let parts: Vec<&str> = pattern.split("{}").collect();
    if parts.len() < 2 {
        return None;
    }
    let first = parts[0];
    if !text.starts_with(first) {
        return None;
    }
    let last = parts[parts.len() - 1];
    if !text.ends_with(last) {
        return None;
    }
    let mut pos = first.len();
    let end = text.len() - last.len();
    if pos > end {
        return None;
    }
    let mut captures = Vec::with_capacity(parts.len() - 1);
    for part in &parts[1..parts.len() - 1] {
        if part.is_empty() {
            return None;
        }
        let hay = &text[pos..end];
        let idx = hay.find(part)?;
        let cap_end = pos + idx;
        captures.push(text[pos..cap_end].to_string());
        pos = cap_end + part.len();
        if pos > end {
            return None;
        }
    }
    captures.push(text[pos..end].to_string());
    Some(captures)
}

fn render(value: &str, captures: &[String], lang: Lang, depth: u8, rich: bool) -> String {
    render_with(value, captures, lang, rich, depth)
}

fn render_with(value: &str, captures: &[String], lang: Lang, rich: bool, depth: u8) -> String {
    let mut out = String::with_capacity(value.len() + 16);
    let mut rest = value;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        let Some(close) = after.find('}') else {
            out.push_str(&rest[open..]);
            return out;
        };
        let spec = &after[..close];
        let (index_part, forms_part) = match spec.split_once(':') {
            Some((a, b)) => (a, Some(b)),
            None => (spec, None),
        };
        match index_part.trim().parse::<usize>() {
            Ok(index) if index < captures.len() => {
                let captured = captures[index].trim();
                let resolved = match lookup_with(lang, captured, depth + 1, rich) {
                    Some(t) => t,
                    None => captured.to_string(),
                };
                let chosen = match forms_part {
                    Some(forms) => pick_plural(lang, &resolved, forms),
                    None => resolved,
                };
                if rich {
                    push_escaped(&mut out, &chosen);
                } else {
                    out.push_str(&chosen);
                }
            }
            _ => {
                out.push('{');
                out.push_str(spec);
                out.push('}');
            }
        }
        rest = &after[close + 1..];
    }
    out.push_str(rest);
    out
}

fn push_escaped(out: &mut String, text: &str) {
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
}

/// Pick the plural form for a captured value. Forms are separated with `|`.
/// Russian needs three forms (one / few / many), English two (one / other).
fn pick_plural(lang: Lang, value: &str, forms: &str) -> String {
    let forms: Vec<&str> = forms.split('|').collect();
    if forms.len() <= 1 {
        return forms.first().copied().unwrap_or("").to_string();
    }
    let number = last_number(value);
    let index = match lang {
        Lang::De => 0,
        Lang::En => match number {
            Some(1) => 0,
            Some(_) => 1,
            None => 1,
        },
        Lang::Ru => match number {
            Some(n) => {
                let n = n.abs();
                if n % 10 == 1 && n % 100 != 11 {
                    0
                } else if (2..=4).contains(&(n % 10)) && !(12..=14).contains(&(n % 100)) {
                    1
                } else {
                    2
                }
            }
            // Fractions such as "1,5" use the genitive singular ("1,5 секунды").
            None => 1,
        },
    };
    forms[index.min(forms.len() - 1)].to_string()
}

/// Last run of ASCII digits in a captured value (ignores "· " prefixes etc.).
fn last_number(value: &str) -> Option<i64> {
    let mut best: Option<i64> = None;
    let mut current: Option<i64> = None;
    for ch in value.chars() {
        if let Some(d) = ch.to_digit(10) {
            let next = current.unwrap_or(0).saturating_mul(10).saturating_add(d as i64);
            current = Some(next);
        } else if let Some(n) = current.take() {
            best = Some(n);
        }
    }
    current.or(best)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn language_tags_and_names() {
        assert_eq!(Lang::from_tag("ru-RU"), Some(Lang::Ru));
        assert_eq!(Lang::from_tag("DE_de"), Some(Lang::De));
        assert_eq!(Lang::from_tag("en"), Some(Lang::En));
        assert_eq!(Lang::from_tag("it-IT"), None);
        assert_eq!(Lang::Ru.native_name(), "Русский");
        assert_eq!(Lang::En.abbr(), "EN");
    }

    #[test]
    fn whitespace_is_normalized() {
        assert_eq!(normalize_ws("  a\n\t b  "), "a b");
        assert_eq!(normalize_ws("a\u{a0}b"), "a b");
    }

    #[test]
    fn patterns_capture_and_render() {
        let caps = match_pattern("{} Wörter · {} Zeichen", "12 Wörter · 34 Zeichen").unwrap();
        assert_eq!(caps, vec!["12".to_string(), "34".to_string()]);
        assert!(match_pattern("{} Wörter", "Wörter").is_none());
        assert!(match_pattern("Seite {} von {}", "Seite 2 von 5").is_some());
        assert!(match_pattern("Seite {} von {}", "Seite 2 von").is_none());
    }

    #[test]
    fn plurals_work_for_russian_and_english() {
        assert_eq!(pick_plural(Lang::Ru, "1", "слово|слова|слов"), "слово");
        assert_eq!(pick_plural(Lang::Ru, "3", "слово|слова|слов"), "слова");
        assert_eq!(pick_plural(Lang::Ru, "5", "слово|слова|слов"), "слов");
        assert_eq!(pick_plural(Lang::Ru, "11", "слово|слова|слов"), "слов");
        assert_eq!(pick_plural(Lang::Ru, "21", "слово|слова|слов"), "слово");
        assert_eq!(pick_plural(Lang::Ru, "· 22", "слово|слова|слов"), "слова");
        assert_eq!(pick_plural(Lang::En, "1", "word|words"), "word");
        assert_eq!(pick_plural(Lang::En, "2", "word|words"), "words");
    }

    #[test]
    fn format_template_keeps_user_captures_verbatim() {
        assert_eq!(format_template(Lang::Ru, "{} von {}", &["Сумма", "Notizen"]), "Сумма по полю «Notizen»");
        assert_eq!(format_template(Lang::En, "{} von {}", &["Sum", "Notizen"]), "Sum of Notizen");
        assert_eq!(format_template(Lang::De, "{} von {}", &["Summe", "Notizen"]), "Summe von Notizen");
        assert_eq!(
            format_template(Lang::Ru, "Pivot-Tabelle: {} von {}", &["Сумма", "Заметки"]),
            "Сводная таблица: Сумма по полю «Заметки»"
        );
    }

    #[test]
    fn rich_translation_escapes_captures() {
        let en = translate_rich_opt(Lang::En, "Kopfzeile erkannt: <b><img src=x onerror=1></b>").unwrap();
        assert_eq!(en, "Header row detected: <b>&lt;img src=x onerror=1&gt;</b>");
        let ru = translate_rich_opt(Lang::Ru, "Blatt „<img src=x onerror=1>“ · Auswahl: <b>A1</b>").unwrap();
        assert!(ru.contains("&lt;img src=x onerror=1&gt;"));
        assert!(!ru.contains("<img"));
    }

    #[test]
    fn render_replaces_indexed_placeholders() {
        let caps = vec!["5".to_string(), "Datei.docx".to_string()];
        assert_eq!(render_with("{0} Dateien: {1}", &caps, Lang::Ru, false, 0), "5 Dateien: Datei.docx");
        assert_eq!(render_with("<b>{0}</b> Wörter", &caps, Lang::Ru, true, 0), "<b>5</b> Wörter");
    }

    #[test]
    fn rich_captures_are_escaped() {
        let caps = vec!["<img onerror=x>".to_string()];
        assert_eq!(render_with("<b>{0}</b>", &caps, Lang::En, true, 0), "<b>&lt;img onerror=x&gt;</b>");
    }

    #[test]
    fn catalogs_are_sorted_and_placeholders_match() {
        for lang in [Lang::En, Lang::Ru] {
            let (exact, patterns) = tables(lang);
            for table in [exact, patterns] {
                for w in table.windows(2) {
                    assert!(w[0].0 < w[1].0, "catalog not sorted: {:?} >= {:?}", w[0].0, w[1].0);
                }
            }
            for (key, value) in exact {
                assert!(!key.contains("{}"), "exact key must not contain a placeholder: {key}");
            }
            for (key, value) in patterns {
                let count = key.matches("{}").count();
                assert!(count >= 1, "pattern without placeholder: {key}");
                assert!(!key.contains("{}{}"), "empty capture in pattern: {key}");
                let mut used = false;
                let mut rest: &str = value;
                while let Some(i) = rest.find('{') {
                    let after = &rest[i + 1..];
                    let Some(j) = after.find('}') else { break };
                    let spec = &after[..j];
                    let idx = spec.split(':').next().unwrap_or("").trim();
                    if let Ok(n) = idx.parse::<usize>() {
                        assert!(n < count, "placeholder out of range in {value:?} for {key:?}");
                        used = true;
                    }
                    rest = &after[j + 1..];
                }
                if count > 0 {
                    assert!(used, "template {value:?} for {key:?} does not use any placeholder");
                }
            }
        }
    }

    #[test]
    fn specific_patterns_win_and_generic_ones_do_not_swallow_sentences() {
        // A full rich hint must not be reduced to its "Design: {}" prefix.
        let hint = "Folien: 3 · Objekte auf dieser Folie: 4<br>Notizen stehen im Präsentationsmodus mit der Taste N zur Verfügung.";
        let en = translate(Lang::En, hint);
        assert_eq!(en, "Slides: 3 · Objects on this slide: 4<br>Notes are available in presentation mode with the N key.");
        let ru = translate(Lang::Ru, hint);
        assert_eq!(ru, "Слайдов: 3 · объектов на этом слайде: 4<br>В режиме показа заметки доступны по клавише N.");

        // The short "{} von {}" template works for pivot labels but rejects sentences.
        assert_eq!(translate(Lang::En, "Summe von Umsatz"), "Sum of Sales");
        assert_eq!(translate(Lang::Ru, "Summe von Umsatz"), "Сумма по полю «Выручка»");
        assert_eq!(translate_opt(Lang::En, "Ein Satz mit Text von Bedeutung."), None);
        let meta = translate(Lang::En, "StrudelOffice: Ihre Büro-Suite im Browser – Writer, Calc und Slides, gebaut mit Rust und WebAssembly.");
        assert!(meta.starts_with("StrudelOffice: your office suite"), "{meta}");
    }
}
