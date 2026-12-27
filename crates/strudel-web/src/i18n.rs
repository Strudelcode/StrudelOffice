//! Browser side of the localization: persistence, browser language
//! detection and DOM localization of the rendered UI.
//!
//! The UI is rendered from German message templates (pure Rust). When another
//! language is active, the finished UI tree is localized in place: text
//! nodes, tooltips/ARIA labels and short inline-rich blocks are translated
//! through the Rust catalog in `strudel-core::i18n`. Document content (page
//! text, cells, slide objects) is skipped so user data is never touched.

use std::cell::Cell;
use strudel_core::i18n::{self as core_i18n, Lang, normalize_ws};
use wasm_bindgen::JsCast;
use wasm_bindgen::JsValue;
use web_sys::{Element, HtmlElement, Node};

pub use strudel_core::i18n::Lang as Language;

const STORE_LANG: &str = "strudel.lang";
const ATTRS: [&str; 4] = ["title", "aria-label", "placeholder", "alt"];

thread_local! {
    /// True while `localize_element` walks the tree (prevents re-entrance).
    static LOCALIZING: Cell<bool> = const { Cell::new(false) };
}

/// Read the stored language, detect the browser language on first launch and
/// apply the result. Returns `(language, first_run, browser_detected)`.
pub fn boot() -> (Lang, bool, Option<Lang>) {
    let stored = crate::dom::storage_get(STORE_LANG).and_then(|v| Lang::from_tag(&v));
    let detected = detect_browser();
    let lang = stored.or(detected).unwrap_or(Lang::En);
    apply(lang);
    (lang, stored.is_none(), detected)
}

/// Language from `navigator.language` (first supported match, else None).
pub fn detect_browser() -> Option<Lang> {
    let nav = js_sys::Reflect::get(&js_sys::global(), &JsValue::from_str("navigator")).ok()?;
    if let Ok(langs) = js_sys::Reflect::get(&nav, &JsValue::from_str("languages")) {
        if let Ok(arr) = langs.dyn_into::<js_sys::Array>() {
            for i in 0..arr.length() {
                if let Some(tag) = arr.get(i).as_string() {
                    if let Some(lang) = Lang::from_tag(&tag) {
                        return Some(lang);
                    }
                }
            }
        }
    }
    let tag = js_sys::Reflect::get(&nav, &JsValue::from_str("language")).ok()?.as_string()?;
    Lang::from_tag(&tag)
}

/// Apply a language for this session: catalog, `<html lang>` and metadata.
pub fn apply(lang: Lang) {
    core_i18n::set_current(lang);
    let doc = crate::dom::doc();
    if let Some(html) = doc.document_element() {
        let _ = html.set_attribute("lang", lang.code());
    }
    if let Some(meta) = doc.query_selector("meta[name=\"description\"]").ok().flatten() {
        let _ = meta.set_attribute("content", &tr("StrudelOffice: Ihre Büro-Suite im Browser – Writer, Calc und Slides, gebaut mit Rust und WebAssembly."));
    }
}

/// Apply and remember a language chosen by the user.
pub fn activate(lang: Lang) {
    apply(lang);
    crate::dom::storage_set(STORE_LANG, lang.code());
}

/// Current interface language.
pub fn current() -> Lang {
    core_i18n::current()
}

/// Translate a single message into the current language.
pub fn tr(text: &str) -> String {
    core_i18n::translate(current(), text)
}

/// Translate a single message into a given language.
pub fn tr_in(lang: Lang, text: &str) -> String {
    core_i18n::translate(lang, text)
}

/// Native language name with the region used for spell checking.
pub fn proofing_label() -> &'static str {
    match current() {
        Lang::De => "Deutsch (Deutschland)",
        Lang::En => "English (United States)",
        Lang::Ru => "Русский (Россия)",
    }
}

/// Localize a freshly rendered UI subtree in place. German is a no-op
/// because the source templates are already German.
pub fn localize_element(root: &Element) {
    let lang = current();
    if lang == Lang::De {
        return;
    }
    if LOCALIZING.with(|f| f.replace(true)) {
        return;
    }
    localize_node(root, lang);
    LOCALIZING.with(|f| f.set(false));
}

fn localize_node(el: &Element, lang: Lang) {
    // Attributes are translated even on protected elements (a document tab
    // keeps its name, but its tooltip is still UI text).
    for attr in ATTRS {
        if let Some(value) = el.get_attribute(attr) {
            let trimmed = value.trim();
            if !trimmed.is_empty() {
                if let Some(done) = core_i18n::translate_opt(lang, trimmed) {
                    if done != trimmed {
                        let _ = el.set_attribute(attr, &done);
                    }
                }
            }
        }
    }
    if protect_children(el) {
        // Protected subtrees hold document content (text is never touched),
        // but tooltips and ARIA labels on controls inside them are UI text.
        localize_descendant_attrs(el, lang);
        return;
    }
    let children = el.child_nodes();
    let has_element_child = (0..children.length())
        .any(|i| children.item(i).map(|n| n.node_type() == Node::ELEMENT_NODE).unwrap_or(false));
    if has_element_child {
        if let Some(sig) = rich_signature(&children) {
            if sig.len() <= 420 && !sig.contains("<svg") && sig.contains('<') {
                if let Some(done) = core_i18n::translate_rich_opt(lang, &sig) {
                    if done != sig {
                        el.set_inner_html(&done);
                        return;
                    }
                }
            }
        }
    }
    for i in 0..children.length() {
        let Some(node) = children.item(i) else { continue };
        match node.node_type() {
            Node::ELEMENT_NODE => {
                if let Some(child) = node.dyn_ref::<Element>() {
                    localize_node(child, lang);
                }
            }
            Node::TEXT_NODE => localize_text_node(&node, lang),
            _ => {}
        }
    }
}

fn localize_descendant_attrs(el: &Element, lang: Lang) {
    let kids = el.children();
    for i in 0..kids.length() {
        let Some(child) = kids.item(i) else { continue };
        for attr in ["title", "aria-label", "placeholder"] {
            if let Some(value) = child.get_attribute(attr) {
                let trimmed = value.trim();
                if !trimmed.is_empty() {
                    if let Some(done) = core_i18n::translate_opt(lang, trimmed) {
                        if done != trimmed {
                            let _ = child.set_attribute(attr, &done);
                        }
                    }
                }
            }
        }
        localize_descendant_attrs(&child, lang);
    }
}

fn localize_text_node(node: &Node, lang: Lang) {
    let Some(data) = node.text_content() else { return };
    let trimmed = data.trim();
    if trimmed.is_empty() || !trimmed.chars().any(|c| c.is_alphabetic()) {
        return;
    }
    let Some(done) = core_i18n::translate_opt(lang, trimmed) else { return };
    if done == trimmed {
        return;
    }
    let start = data.len() - data.trim_start().len();
    let end = data.trim_end().len();
    let mut out = String::with_capacity(data.len() + done.len());
    out.push_str(&data[..start]);
    out.push_str(&done);
    out.push_str(&data[end..]);
    node.set_text_content(Some(&out));
}

/// Elements whose subtree is user content or technical markup (not UI text).
fn protect_children(el: &Element) -> bool {
    if el.get_attribute("data-i18n").as_deref() == Some("off") {
        return true;
    }
    if el.get_attribute("contenteditable").as_deref() == Some("true") {
        return true;
    }
    let tag = el.tag_name();
    if matches!(tag.as_str(), "SCRIPT" | "STYLE" | "SVG" | "TEXTAREA" | "INPUT" | "NOSCRIPT") {
        return true;
    }
    let id = el.id();
    if matches!(
        id.as_str(),
        "w-page"
            | "calc-content"
            | "calc-colheads"
            | "calc-rowheads"
            | "calc-editor"
            | "sl-stage"
            | "sl-thumbs"
            | "sl-notes"
            | "sl-textedit"
            | "lang-menu"
    ) {
        return true;
    }
    let cls = el.get_attribute("class").unwrap_or_default();
    for word in cls.split_whitespace() {
        if matches!(word, "pp-doc" | "sl-present-slide" | "w-comments-page") {
            return true;
        }
    }
    if tag == "SPAN" {
        let parent_cls = el
            .parent_element()
            .and_then(|p| p.get_attribute("class"))
            .unwrap_or_default();
        if parent_cls.split_whitespace().any(|w| w == "sl-present-notes") {
            return true;
        }
    }
    false
}

/// Canonical inline-rich signature of an element's children: inline tags
/// without attributes, text nodes decoded by the DOM, whitespace collapsed.
/// Returns `None` when the subtree contains anything that is not inline.
fn rich_signature(children: &web_sys::NodeList) -> Option<String> {
    let mut out = String::new();
    for i in 0..children.length() {
        let node = children.item(i)?;
        if !append_signature(&node, &mut out, 0) {
            return None;
        }
    }
    Some(normalize_ws(&out))
}

fn append_signature(node: &Node, out: &mut String, depth: usize) -> bool {
    if depth > 6 {
        return false;
    }
    match node.node_type() {
        Node::TEXT_NODE => {
            if let Some(text) = node.text_content() {
                out.push_str(&text);
            }
            true
        }
        Node::ELEMENT_NODE => {
            let Some(el) = node.dyn_ref::<Element>() else { return false };
            if el.get_attribute("data-i18n").as_deref() == Some("off") {
                return false;
            }
            // Keep styled/identified spans intact: translating the outer innerHTML
            // would drop ids, classes and data-actions. Their text nodes are
            // translated one by one instead.
            if el.has_attribute("id") || el.has_attribute("class") || el.has_attribute("data-action") {
                return false;
            }
            let tag = el.tag_name().to_ascii_lowercase();
            if !matches!(
                tag.as_str(),
                "b" | "strong" | "i" | "em" | "u" | "s" | "code" | "kbd" | "br" | "span" | "small" | "mark" | "sub" | "sup" | "a"
            ) {
                return false;
            }
            if tag == "br" {
                out.push_str("<br>");
                return true;
            }
            out.push('<');
            out.push_str(&tag);
            out.push('>');
            let kids = el.child_nodes();
            for i in 0..kids.length() {
                let Some(kid) = kids.item(i) else { continue };
                if !append_signature(&kid, out, depth + 1) {
                    return false;
                }
            }
            out.push_str("</");
            out.push_str(&tag);
            out.push('>');
            true
        }
        _ => false,
    }
}

/// Helper for callers that only have an `HtmlElement`.
pub fn localize_html_element(el: &HtmlElement) {
    localize_element(el);
}
