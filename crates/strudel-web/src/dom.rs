//! Small DOM / browser helpers. All UI is built in Rust through web-sys.

use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{Blob, BlobPropertyBag, Document, Element, Event, EventTarget, HtmlAnchorElement, HtmlElement, HtmlInputElement, HtmlSelectElement, HtmlTextAreaElement, Url, Window};

thread_local! {
    static TOAST_GEN: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

pub fn win() -> Window {
    web_sys::window().expect("window")
}

pub fn doc() -> Document {
    win().document().expect("document")
}

pub fn root() -> HtmlElement {
    doc().get_element_by_id("app").expect("app root").dyn_into::<HtmlElement>().expect("app is HtmlElement")
}

pub fn el_by_id<T: JsCast>(id: &str) -> Option<T> {
    doc().get_element_by_id(id).and_then(|e| e.dyn_into::<T>().ok())
}

pub fn qs(selector: &str) -> Option<Element> {
    doc().query_selector(selector).ok().flatten()
}

/// Register an event listener that lives for the whole page lifetime.
pub fn listen<E>(target: &EventTarget, event: &str, f: impl FnMut(E) + 'static)
where
    E: JsCast + wasm_bindgen::convert::FromWasmAbi + 'static,
{
    let cb = Closure::<dyn FnMut(E)>::new(f);
    let _ = target.add_event_listener_with_callback(event, cb.as_ref().unchecked_ref());
    cb.forget();
}

/// Register a capturing event listener that lives for the whole page lifetime.
pub fn listen_capture(target: &EventTarget, event: &str, f: impl FnMut(Event) + 'static) {
    let cb = Closure::<dyn FnMut(Event)>::new(f);
    let _ = target.add_event_listener_with_callback_and_bool(event, cb.as_ref().unchecked_ref(), true);
    cb.forget();
}

/// Escape text for use in HTML element content and attribute values.
pub fn esc(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
    out
}

pub fn storage_get(key: &str) -> Option<String> {
    win().local_storage().ok().flatten().and_then(|s| s.get_item(key).ok().flatten())
}

/// Write a value to `localStorage`. Returns `false` when storage is blocked
/// or full, so callers can fall back to another store such as a cookie.
pub fn storage_set(key: &str, value: &str) -> bool {
    if let Ok(Some(s)) = win().local_storage() {
        return s.set_item(key, value).is_ok();
    }
    false
}

/// Read a cookie value by name from `document.cookie`.
pub fn cookie_get(name: &str) -> Option<String> {
    let value = js_sys::Reflect::get(&doc(), &JsValue::from_str("cookie")).ok()?;
    let cookie = value.as_string()?;
    for part in cookie.split(';') {
        let part = part.trim();
        if let Some((key, value)) = part.split_once('=') {
            if key.trim() == name {
                return Some(value.trim().to_string());
            }
        }
    }
    None
}

/// Store a cookie for this site (one year, path `/`). The language choice
/// keeps this as a fallback for browsers where `localStorage` does not work.
pub fn cookie_set(name: &str, value: &str) -> bool {
    let cookie = format!("{}={}; Max-Age=31536000; Path=/; SameSite=Lax", name, value);
    js_sys::Reflect::set(&doc(), &JsValue::from_str("cookie"), &JsValue::from_str(&cookie)).is_ok()
}

pub fn input_value(id: &str) -> String {
    if let Some(el) = el_by_id::<HtmlInputElement>(id) {
        return el.value();
    }
    if let Some(el) = el_by_id::<HtmlTextAreaElement>(id) {
        return el.value();
    }
    if let Some(el) = el_by_id::<HtmlSelectElement>(id) {
        return el.value();
    }
    String::new()
}

pub fn set_input_value(id: &str, value: &str) {
    if let Some(el) = el_by_id::<HtmlInputElement>(id) {
        el.set_value(value);
    } else if let Some(el) = el_by_id::<HtmlTextAreaElement>(id) {
        el.set_value(value);
    } else if let Some(el) = el_by_id::<HtmlSelectElement>(id) {
        el.set_value(value);
    }
}

pub fn set_text(id: &str, text: &str) {
    if let Some(el) = el_by_id::<HtmlElement>(id) {
        el.set_text_content(Some(&crate::i18n::tr(text)));
    }
}

pub fn set_html(id: &str, html: &str) {
    if let Some(el) = el_by_id::<HtmlElement>(id) {
        el.set_inner_html(html);
        crate::i18n::localize_element(&el);
    }
}

/// Replace the whole app view and localize the rendered UI.
pub fn set_root_html(html: &str) {
    let root = root();
    root.set_inner_html(html);
    crate::i18n::localize_element(&root);
}

pub fn add_class(id: &str, class: &str) {
    if let Some(el) = el_by_id::<HtmlElement>(id) {
        let _ = el.class_list().add_1(class);
    }
}

pub fn remove_class(id: &str, class: &str) {
    if let Some(el) = el_by_id::<HtmlElement>(id) {
        let _ = el.class_list().remove_1(class);
    }
}

pub fn toggle_class_by_id(id: &str, class: &str, on: bool) {
    if on {
        add_class(id, class);
    } else {
        remove_class(id, class);
    }
}

/// Trigger a browser download of a binary file (z. B. .docx, .xlsx, .pptx).
pub fn download_bytes(filename: &str, mime: &str, content: &[u8]) {
    let arr = js_sys::Uint8Array::from(content);
    let parts = js_sys::Array::new();
    parts.push(&arr.buffer());
    let opts = BlobPropertyBag::new();
    opts.set_type(mime);
    let Ok(blob) = Blob::new_with_u8_array_sequence_and_options(&parts, &opts) else {
        return;
    };
    trigger_download(filename, &blob);
}

/// Trigger a browser download of a text file.
pub fn download(filename: &str, mime: &str, content: &str) {
    let parts = js_sys::Array::new();
    parts.push(&JsValue::from_str(content));
    let opts = BlobPropertyBag::new();
    opts.set_type(mime);
    let Ok(blob) = Blob::new_with_str_sequence_and_options(&parts, &opts) else {
        return;
    };
    trigger_download(filename, &blob);
}

fn trigger_download(filename: &str, blob: &Blob) {
    let Ok(url) = Url::create_object_url_with_blob(blob) else {
        return;
    };
    let Ok(anchor_el) = doc().create_element("a") else {
        return;
    };
    if let Ok(a) = anchor_el.dyn_into::<HtmlAnchorElement>() {
        a.set_href(&url);
        a.set_download(filename);
        a.style().set_property("display", "none").ok();
        if let Some(body) = doc().body() {
            let _ = body.append_child(a.as_ref());
        }
        // Klick entkoppelt auslösen: So läuft der Download nicht innerhalb
        // des auslösenden Klick-Handlers (keine verschachtelte Auslösung).
        let cb = Closure::wrap(Box::new(move || {
            a.click();
            let _ = a.remove();
        }) as Box<dyn FnMut()>);
        let _ = win().set_timeout_with_callback_and_timeout_and_arguments_0(cb.as_ref().unchecked_ref(), 0);
        cb.forget();
    }
    // Revoke the object URL a little later so the download can start.
    // FnMut-Closure, die absichtlich nicht freigegeben wird: Sie läuft genau
    // einmal nach 4 s. Wird die Seite vorher verlassen, verwirft der Browser
    // den Timer; ein bereits freigegebener Wasm-Aufruf entsteht so nicht.
    let url_clone = url.clone();
    let cb = Closure::wrap(Box::new(move || {
        let _ = Url::revoke_object_url(&url_clone);
    }) as Box<dyn FnMut()>);
    let _ = win().set_timeout_with_callback_and_timeout_and_arguments_0(cb.as_ref().unchecked_ref(), 4000);
    cb.forget();
}

/// Milliseconds since page load (high resolution).
pub fn now_ms() -> f64 {
    win().performance().map(|p| p.now()).unwrap_or(0.0)
}

/// Show a short message at the bottom of the screen.
pub fn toast(msg: &str) {
    let translated = crate::i18n::tr(msg);
    show_toast(msg, &translated, None);
}

/// Show a message built from a German template and raw captures. The captures
/// are user content (sheet names, picked values) and are never translated.
pub fn toast_template(key: &str, captures: &[&str]) {
    let translated = strudel_core::i18n::format_template(crate::i18n::current(), key, captures);
    show_toast(key, &translated, Some(captures));
}

fn show_toast(raw: &str, translated: &str, captures: Option<&[&str]>) {
    let d = doc();
    let el = match d.get_element_by_id("toast") {
        Some(el) => el.dyn_into::<HtmlElement>().ok(),
        None => {
            let el = d.create_element("div").ok().and_then(|e| e.dyn_into::<HtmlElement>().ok());
            if let Some(ref el) = el {
                el.set_id("toast");
                el.set_class_name("toast");
                if let Some(body) = d.body() {
                    let _ = body.append_child(el.as_ref());
                }
            }
            el
        }
    };
    let Some(el) = el else {
        return;
    };
    let _ = el.set_attribute("data-i18n-msg", raw);
    match captures {
        Some(caps) => {
            if let Ok(json) = serde_json::to_string(caps) {
                let _ = el.set_attribute("data-i18n-caps", &json);
            }
        }
        None => {
            let _ = el.remove_attribute("data-i18n-caps");
        }
    }
    el.set_text_content(Some(translated));
    let _ = el.class_list().add_1("show");
    let gen = TOAST_GEN.with(|g| {
        let next = g.get().wrapping_add(1);
        g.set(next);
        next
    });
    // FnMut-Closure, die absichtlich nicht freigegeben wird (sie läuft genau
    // einmal). So entsteht beim Ausblenden kein Aufruf einer freigegebenen
    // Closure.
    let cb = Closure::wrap(Box::new(move || {
        TOAST_GEN.with(|g| {
            if g.get() == gen {
                if let Some(el) = doc().get_element_by_id("toast") {
                    if let Some(el) = el.dyn_into::<HtmlElement>().ok() {
                        let _ = el.class_list().remove_1("show");
                    }
                }
            }
        });
    }) as Box<dyn FnMut()>);
    let _ = win().set_timeout_with_callback_and_timeout_and_arguments_0(cb.as_ref().unchecked_ref(), 2400);
    cb.forget();
}

/// Re-translate the visible toast after a language change.
pub fn relocalize_toast() {
    if let Some(el) = doc().get_element_by_id("toast").and_then(|e| e.dyn_into::<HtmlElement>().ok()) {
        if let Some(raw) = el.get_attribute("data-i18n-msg") {
            let text = match el.get_attribute("data-i18n-caps").and_then(|j| serde_json::from_str::<Vec<String>>(&j).ok()) {
                Some(caps) => {
                    let refs: Vec<&str> = caps.iter().map(|s| s.as_str()).collect();
                    strudel_core::i18n::format_template(crate::i18n::current(), &raw, &refs)
                }
                None => crate::i18n::tr(&raw),
            };
            el.set_text_content(Some(&text));
        }
    }
}

/// Call the legacy but widely supported `document.execCommand` (used for
/// inserting plain text into the contenteditable page and for copy/cut).
pub fn exec_command(command: &str, value: &str) -> bool {
    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_namespace = document, js_name = execCommand, catch)]
        fn exec(command: &str, show_ui: bool, value: &str) -> Result<JsValue, JsValue>;
    }
    exec(command, false, value).ok().and_then(|v| v.as_bool()).unwrap_or(false)
}

/// Create a hidden file input click for opening documents.
pub fn pick_file(accept: &str) {
    let Some(input) = el_by_id::<HtmlInputElement>("file-input") else {
        return;
    };
    input.set_accept(accept);
    input.set_value("");
    // Der Klick wird entkoppelt ausgelöst: So läuft der Dateidialog nicht
    // innerhalb des auslösenden Klick-Handlers (die Dateiauswahl bleibt im
    // Zeitfenster der Nutzeraktion).
    let cb = Closure::wrap(Box::new(move || {
        if let Some(input) = el_by_id::<HtmlInputElement>("file-input") {
            input.click();
        }
    }) as Box<dyn FnMut()>);
    let _ = win().set_timeout_with_callback_and_timeout_and_arguments_0(cb.as_ref().unchecked_ref(), 0);
    cb.forget();
}

/// Open the hidden image picker (for Writer images and Slides pictures).
pub fn pick_image() {
    // Wie bei pick_file entkoppelt auslösen: Ein Klick auf ein verstecktes
    // Dateifeld innerhalb des auslösenden Klick-Handlers würde den
    // Dokument-Listener verschachtelt aufrufen („closure invoked recursively“).
    let cb = Closure::wrap(Box::new(move || {
        if let Some(input) = el_by_id::<HtmlInputElement>("image-input") {
            input.click();
        }
    }) as Box<dyn FnMut()>);
    let _ = win().set_timeout_with_callback_and_timeout_and_arguments_0(cb.as_ref().unchecked_ref(), 0);
    cb.forget();
}

pub fn focus_id(id: &str) {
    if let Some(el) = el_by_id::<HtmlElement>(id) {
        let _ = el.focus();
    }
}

pub fn active_element_id() -> String {
    doc().active_element().map(|e| e.id()).unwrap_or_default()
}

pub fn is_text_input_target(target: &EventTarget) -> bool {
    let Some(el) = target.dyn_ref::<Element>() else {
        return false;
    };
    let tag = el.tag_name();
    tag == "INPUT" || tag == "TEXTAREA" || tag == "SELECT" || el.get_attribute("contenteditable").as_deref() == Some("true")
}

pub fn format_bytes(bytes: f64) -> String {
    if bytes >= 1024.0 * 1024.0 {
        format!("{:.2} MB", bytes / (1024.0 * 1024.0))
    } else if bytes >= 1024.0 {
        format!("{:.1} KB", bytes / 1024.0)
    } else {
        format!("{bytes:.0} B")
    }
}

/// Non-capturing event helper: the element that was clicked.
pub fn event_target_element(ev: &Event) -> Option<Element> {
    ev.target().and_then(|t| t.dyn_into::<Element>().ok())
}
