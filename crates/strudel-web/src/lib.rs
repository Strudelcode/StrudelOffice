//! StrudelOffice web front end. Everything (routing, home screen, ribbon,
//! Writer, Calc, Slides) is written in Rust and compiled to WebAssembly.

mod calc_ui;
mod dom;
mod i18n;
mod icons;
mod print_ui;
mod slides_ui;
mod writer_ui;

use std::cell::RefCell;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{ClipboardEvent, Element, Event, File, FileReader, HtmlElement, HtmlInputElement, HtmlSelectElement, HtmlTextAreaElement, KeyboardEvent, MouseEvent};

pub const STORE_WRITER: &str = "strudel.writer.draft";
pub const STORE_CALC: &str = "strudel.calc.draft";
pub const STORE_SLIDES: &str = "strudel.slides.draft";
const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum View {
    Home,
    Writer,
    Calc,
    Slides,
}

/// Prefix for modal titles/messages that are already localized at the call
/// site and embed raw user content. `render_modal` keeps them verbatim.
pub const RAW_MODAL: &str = "\u{1}";

pub struct Modal {
    pub title: String,
    pub message: String,
    pub input: Option<String>,
    /// Format-Auswahl (Wert, Beschriftung). Leer = keine Auswahl.
    pub formats: Vec<(String, String)>,
    pub placeholder: String,
    pub confirm_label: String,
    pub action: String,
    /// Show the "Abbrechen" button? Error dialogs only need "OK".
    pub cancel: bool,
    pub danger: bool,
}

pub struct App {
    pub view: View,
    pub writer: writer_ui::WriterState,
    pub calc: calc_ui::CalcState,
    pub slides: slides_ui::SlidesState,
    pub modal: Option<Modal>,
    /// Active interface language.
    pub lang: i18n::Language,
    /// First launch: ask for the language before anything else.
    pub first_run: bool,
    /// Language selected in the first-launch chooser (not yet saved).
    pub chooser: Option<i18n::Language>,
    /// Language detected from the browser, marked in the chooser.
    pub chooser_auto: Option<i18n::Language>,
    /// Settings dialog open (language section).
    pub settings_open: bool,
}

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
}

pub fn with_app(f: impl FnOnce(&mut App)) {
    APP.with(|cell| {
        if let Ok(mut borrow) = cell.try_borrow_mut() {
            if let Some(app) = borrow.as_mut() {
                f(app);
            }
        }
    });
}

thread_local! {
    /// Milliseconds from script start until the first screen was rendered.
    static INIT_MS: std::cell::Cell<f64> = const { std::cell::Cell::new(0.0) };
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    // Heutiges Datum für HEUTE() in Calc (WebAssembly hat keine Systemzeit).
    strudel_core::calc::set_today_serial(js_sys::Date::now() / 86_400_000.0 + 25569.0);
    let t0 = dom::now_ms();
    console_error_panic_hook::set_once();
    let app = App::new();
    APP.with(|cell| *cell.borrow_mut() = Some(app));
    install_listeners();
    // Diagnosefunktion für die P10-Messung (alle Formeln einmal durchrechnen).
    let bench_cb = wasm_bindgen::closure::Closure::wrap(Box::new(|| calc_ui::bench_recalc_all()) as Box<dyn FnMut() -> JsValue>);
    let _ = js_sys::Reflect::set(&JsValue::from(dom::win()), &JsValue::from_str("__strudelCalcRecalcAll"), bench_cb.as_ref().unchecked_ref());
    bench_cb.forget();
    with_app(|app| app.render());
    let _ = t0;
    // Milliseconds from the start of page navigation until the first screen
    // was visible (WebAssembly download + compile + first render included).
    // The start screen card was rendered a moment ago, so fill in the value now.
    let ready_ms = dom::now_ms();
    INIT_MS.with(|c| c.set(ready_ms));
    dom::set_text("perf-init", &format!("{ready_ms:.0} ms"));
    Ok(())
}

impl App {
    fn new() -> Self {
        let (lang, first_run, detected) = i18n::boot();
        Self {
            view: View::Home,
            writer: writer_ui::WriterState::load(),
            calc: calc_ui::CalcState::load(),
            slides: slides_ui::SlidesState::load(),
            modal: None,
            lang,
            first_run,
            chooser: if first_run { Some(lang) } else { None },
            chooser_auto: detected,
            settings_open: false,
        }
    }

    /// Switch the interface language, remember it and redraw the view.
    pub fn set_language(&mut self, lang: i18n::Language) {
        self.lang = lang;
        i18n::activate(lang);
        // Untouched sample documents were generated in the previous language;
        // rebuild them in the new language. User-edited content stays as is.
        self.writer.refresh_generated();
        self.calc.refresh_generated();
        self.slides.refresh_generated();
        // Persist re-localized drafts that already exist; do not create new
        // storage entries (and recent-file cards on Home) just by switching.
        if dom::storage_get(STORE_WRITER).is_some() {
            writer_ui::autosave(self);
        }
        if dom::storage_get(STORE_CALC).is_some() {
            calc_ui::autosave(self);
        }
        if dom::storage_get(STORE_SLIDES).is_some() {
            slides_ui::autosave(self);
        }
        dom::relocalize_toast();
        self.render();
    }

    pub fn render(&mut self) {
        match self.view {
            View::Home => self.render_home(),
            View::Writer => writer_ui::render(self),
            View::Calc => calc_ui::render(self),
            View::Slides => slides_ui::render(self),
        }
        render_modal(self);
    }

    fn render_home(&mut self) {
        dom::root().set_class_name("view-home");
        dom::set_root_html(&home_html());
        home_perf();
    }

    fn flush_drafts(&self) {
        writer_ui::autosave(self);
        calc_ui::autosave(self);
        slides_ui::autosave(self);
    }

    fn go_home(&mut self) {
        slides_ui::exit_present(self);
        if self.view == View::Slides {
            slides_ui::action(self, "present:exit");
        }
        self.flush_drafts();
        self.modal = None;
        self.settings_open = false;
        self.writer.rc_open = false;
        self.writer.page_setup_open = false;
        self.writer.ph_open = false;
        self.writer.merge_view = false;
        self.slides.master_open = false;
        self.slides.master_live = false;
        self.view = View::Home;
        self.render();
    }

    fn open_view(&mut self, view: View) {
        self.prepare_view(view);
        self.render();
    }

    /// Ansicht und Dialogzustände umstellen, ohne schon zu zeichnen. Beim
    /// Öffnen einer Datei zeichnet danach direkt der Importvorgang.
    fn prepare_view(&mut self, view: View) {
        self.flush_drafts();
        self.modal = None;
        self.settings_open = false;
        self.writer.rc_open = false;
        self.writer.page_setup_open = false;
        self.writer.ph_open = false;
        self.writer.merge_view = false;
        self.slides.master_open = false;
        self.slides.master_live = false;
        self.view = view;
    }

    fn confirm_modal(&mut self) {
        let Some(modal) = self.modal.take() else { return };
        let value = dom::input_value("modal-input");
        let format = dom::input_value("modal-format");
        render_modal(self);
        self.dispatch_with(&modal.action, &value, &format);
    }

    fn dispatch_with(&mut self, action: &str, value: &str, format: &str) {
        match action {
            "modal:cancel" => {
                self.modal = None;
                render_modal(self);
            }
            "do:rename" => match self.view {
                View::Writer => writer_ui::do_rename(self, value),
                View::Calc => calc_ui::do_rename(self, value),
                View::Slides => slides_ui::do_rename(self, value),
                View::Home => {}
            },
            "do:save-as" => match self.view {
                View::Writer => writer_ui::do_save_as(self, value, format),
                View::Calc => calc_ui::do_save_as(self, value, format),
                View::Slides => slides_ui::do_save_as(self, value, format),
                View::Home => {}
            },
            "do:open" => {
                // Deutsche Dateiauswahl: Der Filter im Dateidialog passt zur
                // gewählten Formatgruppe; erkennen kann StrudelOffice jede Datei.
                match format {
                    "office" => dom::pick_file(".docx,.xlsx,.pptx,.doc,.xls,.ppt"),
                    "json" => dom::pick_file(".json,.strudel,application/json"),
                    _ => dom::pick_file(".json,.strudel,.docx,.xlsx,.pptx,.doc,.xls,.ppt,application/json"),
                }
                return;
            }
            "do:header" | "do:footer" | "do:table" => writer_ui::do_modal(self, action, value),
            other => calc_ui::do_modal(self, other, value),
        }
    }

    pub fn dispatch(&mut self, action: &str) {
        // Language controls work from every view and dialog.
        if let Some(code) = action.strip_prefix("lang:set:") {
            if let Some(lang) = i18n::Language::from_tag(code) {
                self.set_language(lang);
            }
            return;
        }
        if let Some(code) = action.strip_prefix("lang:choose:") {
            if self.first_run {
                if let Some(lang) = i18n::Language::from_tag(code) {
                    self.chooser = Some(lang);
                    render_modal(self);
                }
            }
            return;
        }
        match action {
            "lang:menu" => {
                toggle_lang_menu();
                return;
            }
            "lang:confirm" => {
                if self.first_run {
                    let lang = self.chooser.unwrap_or(self.lang);
                    self.lang = lang;
                    self.first_run = false;
                    self.chooser = None;
                    i18n::activate(lang);
                    // Sample documents were seeded during boot, before the chosen
                    // language was known. Load them again so untouched samples
                    // (and sample recipients) are created in the chosen language;
                    // existing drafts are loaded unchanged.
                    self.writer = writer_ui::WriterState::load();
                    self.calc = calc_ui::CalcState::load();
                    self.slides = slides_ui::SlidesState::load();
                    self.render();
                }
                return;
            }
            "settings:open" => {
                self.modal = None;
                self.settings_open = true;
                render_modal(self);
                return;
            }
            "settings:close" => {
                self.settings_open = false;
                render_modal(self);
                return;
            }
            _ => {}
        }
        if self.first_run {
            return;
        }
        match action {
            "modal:noop" | "" => return,
            "ribbon:more" => {
                toggle_ribbon_more();
                return;
            }
            "modal:cancel" => {
                self.modal = None;
                render_modal(self);
                return;
            }
            "modal:confirm" => {
                self.confirm_modal();
                return;
            }
            "nav:home" => {
                self.go_home();
                return;
            }
            "app:rename" => {
                match self.view {
                    View::Writer => writer_ui::ask_rename(self),
                    View::Calc => calc_ui::ask_rename(self),
                    View::Slides => slides_ui::ask_rename(self),
                    View::Home => return,
                }
                render_modal(self);
                return;
            }
            "file:open" => {
                open_file_dialog(self);
                return;
            }
            "file:back" => {
                match self.view {
                    View::Writer => self.writer.tab = "start".into(),
                    View::Calc => {
                        self.calc.tab = "start".into();
                        calc_ui::autosave(self);
                    }
                    View::Slides => {
                        self.slides.tab = "start".into();
                        slides_ui::autosave(self);
                    }
                    View::Home => {}
                }
                self.render();
                return;
            }
            "win:min" => {
                dom::toast("Fensterknopf „Minimieren“ ist eine Attrappe: Ihr Browser verwaltet das Fenster.");
                return;
            }
            "win:max" => {
                dom::toast("Fensterknopf „Maximieren“ ist eine Attrappe: Ihr Browser verwaltet die Fenstergröße.");
                return;
            }
            "win:close" => {
                dom::toast("Fensterknopf „Schließen“ ist eine Attrappe: Zum Schließen den Browser-Tab schließen. Ihr Entwurf ist lokal gespeichert.");
                return;
            }
            "file:print" | "file:pdf" => {
                print_ui::open(self);
                return;
            }
            "print:go" => {
                print_ui::print_now();
                return;
            }
            "print:slides:mode:slides" | "print:slides:mode:handout" | "print:slides:mode:notes" => {
                if self.view == View::Slides {
                    self.slides.print_mode = action.rsplit(':').next().unwrap_or("slides").to_string();
                    print_ui::open(self);
                }
                return;
            }
            "print:close" => {
                print_ui::close();
                return;
            }
            _ => {}
        }
        if let Some(rest) = action.strip_prefix("home:") {
            if let Some(kind) = rest.strip_prefix("open:") {
                match kind {
                    "writer" => self.open_view(View::Writer),
                    "calc" => self.open_view(View::Calc),
                    "slides" => self.open_view(View::Slides),
                    _ => {}
                }
            } else if let Some(kind) = rest.strip_prefix("new:") {
                match kind {
                    "writer" => {
                        self.writer = writer_ui::WriterState::blank();
                        self.open_view(View::Writer);
                        dom::toast("Neues, leeres Dokument.");
                    }
                    "calc" => {
                        self.calc = calc_ui::CalcState::blank();
                        self.open_view(View::Calc);
                        dom::toast("Neue, leere Arbeitsmappe.");
                    }
                    "slides" => {
                        self.slides = slides_ui::SlidesState::blank();
                        self.open_view(View::Slides);
                        dom::toast("Neue Präsentation mit einer Titelfolie.");
                    }
                    _ => {}
                }
            }
            return;
        }
        match self.view {
            View::Writer => writer_ui::action(self, action.strip_prefix("writer:").unwrap_or("")),
            View::Calc => calc_ui::action(self, action.strip_prefix("calc:").unwrap_or("")),
            View::Slides => slides_ui::action(self, action.strip_prefix("slides:").unwrap_or("")),
            View::Home => {}
        }
    }

    /// Open a text that the user picked with the file dialog. The program is
    /// chosen from the file content, so opening works from the start screen
    /// and from any of the three programs. Broken or foreign files show a
    /// clear error dialog and leave the current document untouched.
    /// Open any file the user picked. Own .strudel.json files come as text;
    /// Office files (.docx, .xlsx, .pptx) come as bytes and are imported in
    /// Rust. The program is chosen from the content, so opening works from
    /// the start screen and from any of the three programs.
    fn on_file_bytes(&mut self, name: &str, bytes: &[u8]) {
        let t_bytes = dom::now_ms();
        let first = bytes.iter().position(|b| !matches!(b, b' ' | b'\t' | b'\r' | b'\n' | 0xEF | 0xBB | 0xBF));
        if let (Some(i), Ok(text)) = (first, std::str::from_utf8(bytes)) {
            if bytes[i] == b'{' {
                self.on_file_loaded(name, text);
                return;
            }
        }
        let t_imp = dom::now_ms();
        let imported_res = strudel_core::import_office(bytes, name);
        let _ = js_sys::Reflect::set(&JsValue::from(dom::win()), &JsValue::from_str("__strudelImportMs"), &JsValue::from_f64(dom::now_ms() - t_imp));
        match imported_res {
            Ok(imported) => {
                let target = match imported.kind() {
                    strudel_core::FileKind::Writer => View::Writer,
                    strudel_core::FileKind::Calc => View::Calc,
                    strudel_core::FileKind::Slides => View::Slides,
                };
                if self.view != target {
                    self.prepare_view(target);
                }
                let mut note = imported.note().to_string();
                let hints: Vec<String> = match &imported {
                    strudel_core::Imported::Writer(_) => strudel_core::docx::import_hints(bytes),
                    strudel_core::Imported::Calc(wb) => {
                        // Die Hinweise stehen schon im importierten Workbook; kein zweiter Import.
                        let mut out: Vec<String> = Vec::new();
                        for sh in &wb.sheets {
                            for n in &sh.unsupported {
                                if !out.contains(n) {
                                    out.push(n.clone());
                                }
                            }
                        }
                        out
                    }
                    strudel_core::Imported::Slides(_) => strudel_core::pptx::import_hints(bytes),
                };
                if !hints.is_empty() {
                    note.push_str(" Nicht übernommen: ");
                    note.push_str(&hints.join("; "));
                    note.push('.');
                }
                let note = note.as_str();
                match imported {
                    strudel_core::Imported::Writer(doc) => writer_ui::on_imported(self, name, doc, note),
                    strudel_core::Imported::Calc(wb) => calc_ui::on_imported(self, name, wb, note),
                    strudel_core::Imported::Slides(pres) => slides_ui::on_imported(self, name, pres, note),
                }
                let winv0 = JsValue::from(dom::win());
                let _ = js_sys::Reflect::set(&winv0, &JsValue::from_str("__strudelOnBytesMs"), &JsValue::from_f64(dom::now_ms() - t_bytes));
                let _ = js_sys::Reflect::set(&winv0, &JsValue::from_str("__strudelReadyAt"), &JsValue::from_f64(dom::now_ms()));
            }
            Err(reason) => {
                error_modal(
                    self,
                    "Datei konnte nicht geöffnet werden",
                    &format!("„{name}“ konnte nicht geöffnet werden.\n\n{reason}"),
                );
            }
        }
    }

    fn on_file_loaded(&mut self, name: &str, raw: &str) {
        let content = raw.trim_start_matches('\u{feff}');
        match strudel_core::detect_kind(content) {
            Ok(kind) => {
                let target = match kind {
                    strudel_core::FileKind::Writer => View::Writer,
                    strudel_core::FileKind::Calc => View::Calc,
                    strudel_core::FileKind::Slides => View::Slides,
                };
                let switched = self.view != target;
                if switched {
                    self.prepare_view(target);
                }
                match kind {
                    strudel_core::FileKind::Writer => writer_ui::on_file_loaded(self, name, content),
                    strudel_core::FileKind::Calc => calc_ui::on_file_loaded(self, name, content),
                    strudel_core::FileKind::Slides => slides_ui::on_file_loaded(self, name, content),
                }
                if switched {
                    dom::toast(&format!("„{name}“ ist ein {} und wurde geöffnet.", kind.label()));
                }
            }
            Err(reason) => {
                error_modal(
                    self,
                    "Datei konnte nicht geöffnet werden",
                    &format!("„{name}“ konnte nicht geöffnet werden.\n\n{reason}\n\nBitte wählen Sie eine Datei, die Sie mit StrudelOffice gespeichert haben (.strudel.json), oder ein Office-Dokument (.docx, .xlsx, .pptx)."),
                );
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Shared chrome: top bar, tabs, backstage, modal
// ---------------------------------------------------------------------------

/// Schmale Fenster-Titelleiste: Logo, Programmname, Dateiname, Speicherstatus
/// und die drei Fensterknöpfe (Attrappe – das Fenster gehört dem Browser).
pub fn topbar_html(app_name: &str, title: &str, saved: &str, kind: &str) -> String {
    let launcher = if kind == "home" {
        String::new()
    } else {
        format!(
            "<button class=\"tb-launcher\" data-action=\"nav:home\" title=\"Zur Startseite von StrudelOffice\">{}</button>",
            icons::icon("waffle")
        )
    };
    let title_html = if title.is_empty() {
        String::new()
    } else {
        format!("<div class=\"tb-title\" data-action=\"app:rename\" data-i18n=\"off\" title=\"Klicken, um den Namen zu ändern\">{}</div>", dom::esc(title))
    };
    let saved_html = if saved.is_empty() {
        String::new()
    } else {
        format!("<div class=\"tb-saved\">{}</div>", dom::esc(saved))
    };
    // Schnellzugriff: Speichern, Rückgängig, Wiederholen, Drucken (in allen drei Programmen).
    let quick_html = if kind == "home" {
        String::new()
    } else {
        format!(
            r##"<div class="tb-quick" role="toolbar" aria-label="Schnellzugriff">
    <button class="tb-qbtn keep-focus" data-action="{kind}:save" title="Speichern (Strg+S)" aria-label="Speichern">{save}</button>
    <button class="tb-qbtn keep-focus" data-action="{kind}:undo" title="Rückgängig (Strg+Z)" aria-label="Rückgängig">{undo}</button>
    <button class="tb-qbtn keep-focus" data-action="{kind}:redo" title="Wiederholen (Strg+Y)" aria-label="Wiederholen">{redo}</button>
    <span class="tb-qsep" aria-hidden="true"></span>
    <button class="tb-qbtn" data-action="file:print" title="Drucken (Strg+P)" aria-label="Drucken">{print}</button>
  </div>"##,
            save = icons::icon("save"),
            undo = icons::icon("undo"),
            redo = icons::icon("redo"),
            print = icons::icon("print"),
        )
    };
    let cur = i18n::current();
    let mut lang_items = String::new();
    for lang in i18n::Language::ALL {
        let active = lang == cur;
        lang_items.push_str(&format!(
            "<button class=\"lang-item{}\" data-action=\"lang:set:{}\" role=\"menuitemradio\" aria-checked=\"{}\"><span class=\"lang-check\">{}</span><span class=\"lang-native\">{}</span><span class=\"lang-code\">{}</span></button>",
            if active { " active" } else { "" },
            lang.code(),
            if active { "true" } else { "false" },
            if active { icons::icon("check") } else { "" },
            lang.native_name(),
            lang.abbr(),
        ));
    }
    let lang_html = format!(
        r##"<div class="tb-lang">
    <button class="tb-langbtn keep-focus" data-action="lang:menu" title="Sprache: {} – Sprache wechseln" aria-label="Sprache wechseln (aktuell: {})" aria-haspopup="true" aria-expanded="false">{globe}<span class="tb-lang-code">{}</span></button>
    <div class="lang-menu" id="lang-menu" role="menu" aria-label="Sprache" hidden>{items}</div>
  </div>"##,
        cur.native_name(),
        cur.abbr(),
        cur.abbr(),
        globe = icons::icon("globe"),
        items = lang_items,
    );
    format!(
        r##"<header class="titlebar tb-{kind}">
  {launcher}
  <div class="tb-logo"><img src="assets/logo.svg" alt="StrudelOffice Logo"></div>
  <div class="tb-apps"><span class="tb-brand">StrudelOffice</span><span class="tb-appname">{app_name}</span></div>
  {title_html}
  {saved_html}
  {quick_html}
  <div class="tb-spacer"></div>
  {lang_html}
  <div class="tb-winbtns" role="group" aria-label="Fensterknöpfe (Attrappe)">
    <button class="tb-winbtn" data-action="win:min" title="Minimieren (Attrappe – Ihr Browser verwaltet das Fenster)" aria-label="Minimieren (Attrappe)"><span class="tb-wglyph min"></span></button>
    <button class="tb-winbtn" data-action="win:max" title="Maximieren (Attrappe – Ihr Browser verwaltet das Fenster)" aria-label="Maximieren (Attrappe)"><span class="tb-wglyph max"></span></button>
    <button class="tb-winbtn close" data-action="win:close" title="Schließen (Attrappe – zum Schließen den Browser-Tab schließen)" aria-label="Schließen (Attrappe)"><span class="tb-wglyph close">✕</span></button>
  </div>
</header>"##,
        launcher = launcher,
        app_name = dom::esc(app_name),
        title_html = title_html,
        saved_html = saved_html,
        quick_html = quick_html,
        lang_html = lang_html,
        kind = kind,
    )
}

pub fn tabs_html(prefix: &str, tabs: &[(&str, &str)], active: &str) -> String {
    let mut s = String::from("<div class=\"ribbon-tabs\">");
    for (id, label) in tabs {
        let file = if *id == "file" { " file" } else { "" };
        let act = if *id == active { " active" } else { "" };
        s.push_str(&format!("<button class=\"rtab{file}{act}\" data-action=\"{prefix}:tab:{id}\">{label}</button>"));
    }
    s.push_str("<div class=\"ribbon-tabs-spacer\"></div><div class=\"ribbon-tabs-note\">Rust · WebAssembly · kommt ohne Server aus</div></div>");
    s
}

pub fn backstage_html(kind: &str, title: &str, info: &str, kind_label: &str) -> String {
    let (save_small, save_as_small) = match kind {
        "writer" => ("Als Writer-Dokument (.docx) herunterladen (Strg+S)", "Name und Format wählen: .docx oder .strudel.json (F12)"),
        "calc" => ("Als Calc-Arbeitsmappe (.xlsx) herunterladen (Strg+S)", "Name und Format wählen: .xlsx oder .strudel.json (F12)"),
        _ => ("Als Slides-Präsentation (.pptx) herunterladen (Strg+S)", "Name und Format wählen: .pptx oder .strudel.json (F12)"),
    };
    format!(
        r##"<div class="backstage">
  <nav class="bs-nav">
    <button class="bs-back" data-action="file:back" title="Zurück zum Dokument (Esc)">{arrow_left}<span>Zurück</span></button>
    <div class="bs-item" data-action="nav:home">{home}<span>Startseite</span></div>
    <div class="bs-item active" data-action="modal:noop">{info_ic}<span>Informationen</span></div>
    <div class="bs-item" data-action="{kind}:new">{new}<span>Neu</span></div>
    <div class="bs-item" data-action="file:open">{folder}<span>Öffnen</span></div>
    <div class="bs-item" data-action="{kind}:save">{save}<span>Speichern</span></div>
    <div class="bs-item" data-action="{kind}:save-as">{download}<span>Speichern unter</span></div>
    <div class="bs-item" data-action="file:print">{print}<span>Drucken</span></div>
    <div class="bs-item" data-action="file:pdf">{pdf}<span>Exportieren</span></div>
    <div class="bs-item" data-action="settings:open">{gear}<span>Einstellungen</span></div>
    <div class="bs-item" data-action="nav:home">{close}<span>Schließen</span></div>
  </nav>
  <section class="bs-main">
    <div class="bs-kind">{kind_label}</div>
    <h1 class="bs-h1" data-i18n="off">{title}</h1>
    <p class="bs-sub">{info}</p>
    <div class="bs-actions">
      <button class="bs-action" data-action="{kind}:new"><span class="bs-ic">{new}</span><span><b>Neu</b><small>Leer beginnen – der bisherige Inhalt wird ersetzt</small></span></button>
      <button class="bs-action" data-action="file:open"><span class="bs-ic">{folder}</span><span><b>Öffnen</b><small>Office-Datei (.docx, .xlsx, .pptx) oder StrudelOffice-Datei (.strudel.json) auswählen</small></span></button>
      <button class="bs-action" data-action="{kind}:save"><span class="bs-ic">{save}</span><span><b>Speichern</b><small>{save_small}</small></span></button>
      <button class="bs-action" data-action="{kind}:save-as"><span class="bs-ic">{download}</span><span><b>Speichern unter</b><small>{save_as_small}</small></span></button>
      <button class="bs-action" data-action="file:print"><span class="bs-ic">{print}</span><span><b>Drucken</b><small>Seitenvorschau öffnen und drucken (Strg+P)</small></span></button>
      <button class="bs-action" data-action="file:pdf"><span class="bs-ic">{pdf}</span><span><b>Exportieren</b><small>Als PDF speichern – über den Druckdialog</small></span></button>
      <button class="bs-action" data-action="settings:open"><span class="bs-ic">{gear}</span><span><b>Einstellungen</b><small>Sprache der Oberfläche wählen</small></span></button>
      <button class="bs-action" data-action="nav:home"><span class="bs-ic">{close}</span><span><b>Schließen</b><small>Zurück zur Startseite von StrudelOffice</small></span></button>
    </div>
    <p class="bs-note">Automatische Speicherung: Jede Änderung liegt zusätzlich im lokalen Speicher Ihres Browsers. Beim nächsten Öffnen machen Sie genau dort weiter.</p>
  </section>
</div>"##,
        arrow_left = icons::icon("arrow-left"),
        home = icons::icon("home"),
        info_ic = icons::icon("info"),
        new = icons::icon("new"),
        folder = icons::icon("folder"),
        save = icons::icon("save"),
        download = icons::icon("download"),
        print = icons::icon("print"),
        pdf = icons::icon("pdf"),
        gear = icons::icon("settings"),
        close = icons::icon("close"),
        kind = kind,
        save_small = save_small,
        save_as_small = save_as_small,
        kind_label = dom::esc(kind_label),
        title = dom::esc(title),
        info = dom::esc(info),
    )
}

pub fn push_modal(app: &mut App, modal: Modal) {
    app.modal = Some(modal);
    render_modal(app);
}

/// Show a clear error dialog with one "OK" button. Used when a file cannot be
/// opened or read, so the user always gets a readable reason.
pub fn error_modal(app: &mut App, title: &str, message: &str) {
    push_modal(app, Modal {
        title: title.to_string(),
        message: message.to_string(),
        input: None,
        formats: Vec::new(),
        placeholder: String::new(),
        confirm_label: "OK".to_string(),
        action: "modal:cancel".to_string(),
        cancel: false,
        danger: false,
    });
}

/// Error dialog whose title and message are already localized and may embed
/// raw user text (data validation messages).
pub fn error_modal_raw(app: &mut App, title: &str, message: &str) {
    push_modal(app, Modal {
        title: format!("{RAW_MODAL}{title}"),
        message: format!("{RAW_MODAL}{message}"),
        input: None,
        formats: Vec::new(),
        placeholder: String::new(),
        confirm_label: "OK".to_string(),
        action: "modal:cancel".to_string(),
        cancel: false,
        danger: false,
    });
}

/// Deutsche Dateiauswahl: erst die Formatgruppe wählen, dann öffnet sich der
/// Dateidialog des Browsers mit passendem Filter.
pub fn open_file_dialog(app: &mut App) {
    push_modal(app, Modal {
        title: "Datei öffnen".to_string(),
        message: "Wählen Sie das Format der Datei. Das passende Programm erkennt StrudelOffice am Inhalt: Writer-Dokumente (.docx), Calc-Arbeitsmappen (.xlsx), Slides-Präsentationen (.pptx) und eigene StrudelOffice-Dateien (.strudel.json).".to_string(),
        input: None,
        formats: vec![
            ("auto".to_string(), "Alle unterstützten Formate (.docx, .xlsx, .pptx, .strudel.json)".to_string()),
            ("office".to_string(), "Office-Dokument (.docx, .xlsx, .pptx)".to_string()),
            ("json".to_string(), "StrudelOffice-Datei (.strudel.json)".to_string()),
        ],
        placeholder: String::new(),
        confirm_label: "Datei auswählen…".to_string(),
        action: "do:open".to_string(),
        cancel: true,
        danger: false,
    });
}

/// First-launch chooser: shown until the user picks a language. The texts are
/// rendered in the highlighted language so the choice is visible at once.
fn chooser_html(selected: i18n::Language, detected: Option<i18n::Language>) -> String {
    let tr = |text: &str| i18n::tr_in(selected, text);
    let mut options = String::new();
    for lang in i18n::Language::ALL {
        let active = lang == selected;
        let badge = if Some(lang) == detected {
            format!("<span class=\"lang-badge\">{}</span>", tr("Vom Browser erkannt"))
        } else {
            String::new()
        };
        let check = if active { icons::icon("check") } else { "" };
        options.push_str(&format!(
            "<button class=\"lang-opt{}\" data-action=\"lang:choose:{}\" aria-pressed=\"{}\"><span class=\"lang-opt-mark\">{}</span><span class=\"lang-opt-text\"><span class=\"lang-opt-name\">{}</span><span class=\"lang-opt-code\">{}</span></span>{}</button>",
            if active { " active" } else { "" },
            lang.code(),
            if active { "true" } else { "false" },
            check,
            lang.native_name(),
            lang.abbr(),
            badge,
        ));
    }
    format!(
        r##"<div class="lang-chooser-backdrop">
  <div class="lang-chooser" id="lang-chooser" role="dialog" aria-modal="true" aria-labelledby="lang-chooser-title">
    <div class="lang-chooser-brand"><img src="assets/logo.svg" alt=""><span>Strudel<b>Office</b></span></div>
    <h2 id="lang-chooser-title">{title}</h2>
    <p class="lang-chooser-text">{text}</p>
    <div class="lang-opts" role="group" aria-label="{label}">{options}</div>
    <div class="lang-chooser-actions"><button class="btn primary" data-action="lang:confirm">{confirm}</button></div>
  </div>
</div>"##,
        title = dom::esc(&tr("Sprache wählen")),
        text = dom::esc(&tr("Wählen Sie die Sprache für StrudelOffice. Sie können sie später jederzeit in den Einstellungen ändern.")),
        label = dom::esc(&tr("Sprache")),
        options = options,
        confirm = dom::esc(&tr("Weiter")),
    )
}

/// Settings dialog (language section). Rendered in German and localized by
/// `dom::set_html`, like every other dialog.
fn settings_html() -> String {
    let cur = i18n::current();
    let mut choices = String::new();
    for lang in i18n::Language::ALL {
        let active = lang == cur;
        choices.push_str(&format!(
            "<button class=\"lang-choice{}\" data-action=\"lang:set:{}\" role=\"radio\" aria-checked=\"{}\"><span class=\"lang-choice-radio\" aria-hidden=\"true\">{}</span><span class=\"lang-choice-name\">{}</span><span class=\"lang-choice-code\">{}</span></button>",
            if active { " active" } else { "" },
            lang.code(),
            if active { "true" } else { "false" },
            if active { icons::icon("check") } else { "" },
            lang.native_name(),
            lang.abbr(),
        ));
    }
    format!(
        r##"<div class="modal-backdrop" data-action="settings:close">
  <div class="modal settings-dialog" id="settings-dialog" role="dialog" aria-modal="true" aria-labelledby="settings-title" data-action="modal:noop">
    <h3 id="settings-title">Einstellungen</h3>
    <div class="settings-section">
      <div class="settings-label">Sprache</div>
      <p class="settings-hint">Wählen Sie die Sprache der Oberfläche. Die Änderung gilt sofort und wird auf diesem Gerät gespeichert.</p>
      <div class="lang-choices" role="radiogroup" aria-label="Sprache">{choices}</div>
    </div>
    <div class="modal-actions"><button class="btn primary" data-action="settings:close">Fertig</button></div>
  </div>
</div>"##,
        choices = choices,
    )
}

fn toggle_lang_menu() {
    let Some(menu) = dom::el_by_id::<HtmlElement>("lang-menu") else { return };
    let open = menu.has_attribute("hidden");
    if open {
        let _ = menu.remove_attribute("hidden");
    } else {
        let _ = menu.set_attribute("hidden", "");
    }
    if let Some(btn) = dom::qs(".tb-langbtn") {
        let _ = btn.set_attribute("aria-expanded", if open { "true" } else { "false" });
    }
}

fn hide_lang_menu() {
    if let Some(menu) = dom::el_by_id::<HtmlElement>("lang-menu") {
        if !menu.has_attribute("hidden") {
            let _ = menu.set_attribute("hidden", "");
        }
    }
    if let Some(btn) = dom::qs(".tb-langbtn") {
        let _ = btn.set_attribute("aria-expanded", "false");
    }
}

fn render_modal(app: &App) {
    // First launch: language chooser takes precedence over everything else.
    if app.first_run {
        if let Some(root) = dom::el_by_id::<HtmlElement>("modal-root") {
            root.set_inner_html(&chooser_html(app.chooser.unwrap_or(app.lang), app.chooser_auto));
        }
        return;
    }
    // Settings dialog: language is chosen here at any time.
    if app.settings_open && app.modal.is_none() {
        dom::set_html("modal-root", &settings_html());
        return;
    }
    // Die Dialoge „Bedingte Formatierung“ und „Text in Spalten“ (Calc) leben
    // ebenfalls in #modal-root und müssen ein vollständiges Neuzeichnen überstehen.
    if app.modal.is_none() && app.view == View::Calc && (app.calc.cf_open || app.calc.tc_open || app.calc.pivot_open || app.calc.dv_open) {
        if app.calc.cf_open {
            crate::calc_ui::render_cf_ui(app);
        } else if app.calc.dv_open {
            crate::calc_ui::render_dv_ui(app);
        } else if app.calc.pivot_open {
            crate::calc_ui::render_pivot_ui(app);
        } else {
            crate::calc_ui::render_tc_ui(app);
        }
        return;
    }
    // Rechtschreibfenster (Writer, Register „Überprüfen“) lebt ebenfalls in #modal-root.
    if app.modal.is_none() && app.view == View::Writer && app.writer.spell_open {
        crate::writer_ui::render_spell_ui(app);
        return;
    }
    // Dialoge „Empfängerliste“ und „Platzhalter einfügen“ (Writer, Register „Sendungen“) leben ebenfalls in #modal-root.
    if app.modal.is_none() && app.view == View::Writer && (app.writer.rc_open || app.writer.ph_open) {
        crate::writer_ui::render_sendungen_ui(app);
        return;
    }
    // Fenster „Seite einrichten“ (Writer, Register „Layout“) lebt ebenfalls in #modal-root.
    if app.modal.is_none() && app.view == View::Writer && app.writer.page_setup_open {
        crate::writer_ui::render_page_setup_ui(app);
        return;
    }
    // Fenster „Folienmaster“ (Slides, Register „Ansicht“) lebt ebenfalls in #modal-root.
    if app.modal.is_none() && app.view == View::Slides && app.slides.master_open {
        crate::slides_ui::render_master_ui(app);
        return;
    }
    let html = match &app.modal {
        None => String::new(),
        Some(m) => {
            let input = match &m.input {
                Some(value) => format!(
                    "<input id=\"modal-input\" type=\"text\" value=\"{}\" placeholder=\"{}\" spellcheck=\"false\" autocomplete=\"off\">",
                    dom::esc(value),
                    dom::esc(&m.placeholder)
                ),
                None => String::new(),
            };
            let select = if m.formats.is_empty() {
                String::new()
            } else {
                let mut s = String::from("<select id=\"modal-format\" class=\"modal-select\">");
                for (i, (value, label)) in m.formats.iter().enumerate() {
                    let sel = if i == 0 { " selected" } else { "" };
                    s.push_str(&format!("<option value=\"{}\"{sel}>{}</option>", dom::esc(value), dom::esc(label)));
                }
                s.push_str("</select>");
                s
            };
            let title_raw = m.title.starts_with(RAW_MODAL);
            let msg_raw = m.message.starts_with(RAW_MODAL);
            let title_text = m.title.strip_prefix(RAW_MODAL).unwrap_or(&m.title);
            let msg_text = m.message.strip_prefix(RAW_MODAL).unwrap_or(&m.message);
            let title_attr = if title_raw { " data-i18n=\"off\"" } else { "" };
            let msg_attr = if msg_raw { " data-i18n=\"off\"" } else { "" };
            format!(
                r##"<div class="modal-backdrop" data-action="modal:cancel">
  <div class="modal" data-action="modal:noop">
    <h3{title_attr}>{title}</h3>
    <p{msg_attr}>{message}</p>
    {input}
    {select}
    <div class="modal-actions">
      {cancel_btn}
      <button class="btn {confirm_cls}" data-action="modal:confirm">{confirm}</button>
    </div>
  </div>
</div>"##,
                title_attr = title_attr,
                msg_attr = msg_attr,
                title = dom::esc(title_text),
                message = dom::esc(msg_text),
                input = input,
                select = select,
                cancel_btn = if m.cancel { "<button class=\"btn\" data-action=\"modal:cancel\">Abbrechen</button>" } else { "" },
                confirm_cls = if m.danger { "danger" } else { "primary" },
                confirm = dom::esc(&m.confirm_label),
            )
        }
    };
    dom::set_html("modal-root", &html);
    if app.modal.as_ref().map(|m| m.input.is_some()).unwrap_or(false) {
        if let Some(input) = dom::el_by_id::<HtmlInputElement>("modal-input") {
            let _ = input.focus();
            input.select();
        }
    }
}

// ---------------------------------------------------------------------------
// Home screen
// ---------------------------------------------------------------------------

fn draft_info(kind: &str) -> Option<(String, String)> {
    match kind {
        "writer" => {
            let json = dom::storage_get(STORE_WRITER)?;
            let doc = strudel_core::writer::Document::from_json(&json).ok()?;
            Some((doc.title.clone(), format!("{} Wörter", doc.word_count())))
        }
        "calc" => {
            let json = dom::storage_get(STORE_CALC)?;
            let wb = strudel_core::calc::Workbook::from_json(&json).ok()?;
            let cells: usize = wb.sheets.iter().map(|s| s.cells.values().filter(|c| !c.input.trim().is_empty()).count()).sum();
            Some((wb.name.clone(), format!("{} belegte Zellen · {} Blatt/Blätter", cells, wb.sheets.len())))
        }
        "slides" => {
            let json = dom::storage_get(STORE_SLIDES)?;
            let pres = strudel_core::slides::Presentation::from_json(&json).ok()?;
            Some((pres.title.clone(), format!("{} Folie(n) · Design {}", pres.slides.len(), pres.theme().name)))
        }
        _ => None,
    }
}

fn app_card(kind: &str, name: &str, tag: &str, desc: &str, icon_svg: &str, preview: &str) -> String {
    let draft_html = match draft_info(kind) {
        Some((title, detail)) => format!(
            "<div class=\"ac-draft\"><span class=\"ac-draft-dot\"></span><span class=\"ac-draft-text\"><b data-i18n=\"off\">{}</b> · {}</span></div>",
            dom::esc(&title),
            dom::esc(&detail)
        ),
        None => "<div class=\"ac-draft empty\">Noch kein Dokument gespeichert – jetzt starten</div>".to_string(),
    };
    format!(
        r##"<article class="app-card {kind}">
  <div class="ac-top">
    <div class="ac-icon">{icon_svg}</div>
    <div><div class="ac-name">{name}</div><div class="ac-tag">{tag}</div></div>
  </div>
  <div class="ac-preview {kind}">{preview}</div>
  <p class="ac-desc">{desc}</p>
  {draft_html}
  <div class="ac-actions">
    <button class="ac-open" data-action="home:open:{kind}">Öffnen <span aria-hidden="true">→</span></button>
    <button class="ac-new" data-action="home:new:{kind}" title="Neu beginnen (ersetzt den gespeicherten Entwurf)">Neu</button>
    <button class="ac-file" data-action="file:open" title="Office-Datei (.docx, .xlsx, .pptx) oder eigene StrudelOffice-Datei (.strudel.json) öffnen – Writer, Calc oder Slides">Datei öffnen</button>
  </div>
</article>"##,
        kind = kind,
        icon_svg = icon_svg,
        name = name,
        tag = tag,
        preview = preview,
        desc = desc,
        draft_html = draft_html,
    )
}

fn home_html() -> String {
    let writer_preview = r##"
      <div class="pv-ribbon"><i></i><i></i><i></i><span></span></div>
      <div class="pv-page">
        <div class="pv-line title"></div>
        <div class="pv-line"></div>
        <div class="pv-line short"></div>
        <div class="pv-line"></div>
        <div class="pv-line li"></div>
        <div class="pv-line li"></div>
        <div class="pv-line short"></div>
      </div>"##;
    let calc_preview = r##"
      <div class="pv-ribbon green"><i></i><i></i><i></i><span></span></div>
      <div class="pv-sheet">
        <div class="pv-row head"><b></b><b></b><b></b><b></b></div>
        <div class="pv-row"><b></b><b class="num"></b><b class="num"></b><b class="num strong"></b></div>
        <div class="pv-row"><b></b><b class="num"></b><b class="num"></b><b class="num strong"></b></div>
        <div class="pv-row"><b></b><b class="num"></b><b class="num"></b><b class="num strong"></b></div>
        <div class="pv-row total"><b></b><b class="num"></b><b class="num"></b><b class="num strong"></b></div>
      </div>"##;
    let slides_preview = r##"
      <div class="pv-ribbon orange"><i></i><i></i><i></i><span></span></div>
      <div class="pv-slide-wrap">
        <div class="pv-thumbs"><i class="on"></i><i></i><i></i></div>
        <div class="pv-slide">
          <div class="pv-title"></div>
          <div class="pv-text"></div>
          <div class="pv-circle"></div>
          <div class="pv-bar"></div>
        </div>
      </div>"##;

    let cards = [
        app_card(
            "writer",
            "Writer",
            "Dokumente",
            "Texte schreiben und formatieren – mit Seitenansicht, Lineal, Schriftarten, Farben, Ausrichtung und Listen.",
            icons::icon("page"),
            writer_preview,
        ),
        app_card(
            "calc",
            "Calc",
            "Tabellen",
            "Tabellen mit Formeln und Funktionen: SUMME, MITTELWERT, WENN, SVERWEIS und mehr – flüssig auch bei 50.000 Zeilen.",
            icons::icon("grid"),
            calc_preview,
        ),
        app_card(
            "slides",
            "Slides",
            "Präsentationen",
            "Folien mit Text, Formen und Designs gestalten und im Präsentationsmodus im Vollbild zeigen.",
            icons::icon("present"),
            slides_preview,
        ),
    ]
    .join("\n");

    format!(
        r##"{titlebar}<div class="home">
  <header class="home-header">
    <div class="home-brand"><img src="assets/logo.svg" alt="StrudelOffice Logo"><span class="home-wordmark">Strudel<b>Office</b></span></div>
    <div class="home-badge">Rust · WebAssembly · Version {version}</div>
    <button class="home-settings" data-action="settings:open" title="Einstellungen öffnen: Sprache und mehr">{gear}<span>Einstellungen</span></button>
  </header>
  <main class="home-main">
    <section class="home-hero">
      <img class="home-logo" src="assets/logo.svg" alt="StrudelOffice Logo">
      <div class="home-hero-text">
        <h1>Schreiben. Rechnen. Präsentieren.</h1>
        <p>StrudelOffice ist Ihre Büro-Suite im Browser: <b>Writer</b>, <b>Calc</b> und <b>Slides</b> – schnell, schlank und komplett in Rust gebaut. Alles läuft direkt auf Ihrem Gerät, ohne Installation und ohne Konto.</p>
      </div>
    </section>
    <section class="home-cards">
      {cards}
    </section>
    <section class="home-lower">
      <div class="home-features">
        <div class="feature"><span class="f-ic">{ic_rust}</span><div><b>Komplett in Rust</b><small>Dokumentmodell, Tabellenberechnung, Formatierung und Oberfläche sind in Rust geschrieben und als WebAssembly übersetzt.</small></div></div>
        <div class="feature"><span class="f-ic">{ic_save}</span><div><b>Speichert automatisch lokal</b><small>Jede Änderung bleibt im Browser gespeichert. Zusätzlich speichern Sie Ihre Dateien als Office-Datei (<code>.docx</code>, <code>.xlsx</code>, <code>.pptx</code>) für andere Programme oder als StrudelOffice-Datei (<code>.strudel.json</code>) und öffnen sie wieder.</small></div></div>
        <div class="feature"><span class="f-ic">{ic_grid}</span><div><b>Sparsam mit Speicher und Rechenzeit</b><small>Große Tabellen zeigen nur sichtbare Zellen, Formeln werden nur bei Änderung neu berechnet.</small></div></div>
        <div class="feature"><span class="f-ic">{ic_logo}</span><div><b>Eigenes Logo, eigene Marke</b><small>Das Logo liegt als eine Datei unter <code>web/assets/logo.svg</code> und lässt sich jederzeit durch ein eigenes Bild ersetzen.</small></div></div>
      </div>
      <aside class="perf-card" id="perf-card">
        <div class="perf-title">Leistung dieser Sitzung</div>
        <div class="perf-row"><span>Wird gemessen …</span></div>
      </aside>
    </section>
  </main>
  <footer class="home-footer">StrudelOffice {version} · Läuft vollständig in Ihrem Browser · Keine Daten verlassen dieses Gerät.</footer>
</div>"##,
        version = VERSION,
        titlebar = topbar_html("Start", "", "", "home"),
        cards = cards,
        ic_rust = icons::icon("check"),
        ic_save = icons::icon("save"),
        ic_grid = icons::icon("grid"),
        ic_logo = icons::icon("page"),
        gear = icons::icon("settings"),
    )
}

fn js_get(obj: &JsValue, key: &str) -> JsValue {
    js_sys::Reflect::get(obj, &JsValue::from_str(key)).unwrap_or(JsValue::UNDEFINED)
}

/// Fill the live performance card on the home screen using browser APIs.
fn home_perf() {
    let d = dom::doc();
    let win = dom::win();
    let nodes = d.get_elements_by_tag_name("*").length();
    let mut wasm_bytes = 0f64;
    let mut js_bytes = 0f64;
    let mut css_bytes = 0f64;
    if let Some(perf) = win.performance() {
        let f = js_get(&perf, "getEntriesByType");
        if let Ok(func) = f.dyn_into::<js_sys::Function>() {
            if let Ok(entries) = func.call1(&perf, &JsValue::from_str("resource")) {
                if let Ok(arr) = entries.dyn_into::<js_sys::Array>() {
                    for i in 0..arr.length() {
                        let entry = arr.get(i);
                        let name = js_get(&entry, "name").as_string().unwrap_or_default();
                        let decoded = js_get(&entry, "decodedBodySize").as_f64().unwrap_or(0.0);
                        let transfer = js_get(&entry, "transferSize").as_f64().unwrap_or(0.0);
                        let size = if decoded > 0.0 { decoded } else { transfer };
                        if name.ends_with(".wasm") {
                            wasm_bytes += size;
                        } else if name.ends_with(".js") || name.ends_with(".mjs") {
                            js_bytes += size;
                        } else if name.ends_with(".css") {
                            css_bytes += size;
                        }
                    }
                }
            }
        }
    }
    // Exact package sizes from the build (independent of browser timing).
    let build = js_get(&win, "STRUDEL_BUILD");
    if !build.is_undefined() && !build.is_null() {
        let w = js_get(&build, "wasmBytes").as_f64().unwrap_or(0.0);
        let j = js_get(&build, "jsBytes").as_f64().unwrap_or(0.0);
        let c = js_get(&build, "cssBytes").as_f64().unwrap_or(0.0);
        if w > 0.0 {
            wasm_bytes = w;
        }
        if j > 0.0 {
            js_bytes = j;
        }
        if c > 0.0 {
            css_bytes = c;
        }
    }
    let mut heap_line = String::new();
    if let Some(perf) = win.performance() {
        let mem = js_get(&perf, "memory");
        if !mem.is_undefined() && !mem.is_null() {
            let used = js_get(&mem, "usedJSHeapSize").as_f64().unwrap_or(0.0);
            let limit = js_get(&mem, "jsHeapSizeLimit").as_f64().unwrap_or(0.0);
            if used > 0.0 {
                let of_word = crate::i18n::tr("von");
                heap_line = format!(
                    "<div class=\"perf-row\"><span>JS-Speicher (Heap)</span><b>{} {of_word} {}</b></div>",
                    dom::format_bytes(used),
                    dom::format_bytes(limit)
                );
            }
        }
    }
    let fmt_size = |b: f64| if b > 0.0 { dom::format_bytes(b) } else { "–".to_string() };
    // Leerlauf-Messung aus Runde M (30 s nichts tun, Chromium 1280 × 800, mit/ohne
    // geöffnete Datei). Werte stehen auch in docs/LEISTUNG.md, Abschnitt 16.
    let en_numbers = crate::i18n::current() == i18n::Language::En;
    let idle: String = [
        ("Writer · ohne Datei", "0,11 % CPU · 2,36 MB"),
        ("Writer · mit Datei", "0,15 % CPU · 2,42 MB"),
        ("Calc · ohne Datei", "0,06 % CPU · 2,34 MB"),
        ("Calc · mit Datei", "0,06 % CPU · 2,39 MB"),
        ("Slides · ohne Datei", "0,03 % CPU · 2,33 MB"),
        ("Slides · mit Datei", "0,05 % CPU · 2,37 MB"),
    ]
    .iter()
    .map(|(name, val)| {
        let val = if en_numbers { val.replace(',', ".") } else { (*val).to_string() };
        format!("<div class=\"perf-row\"><span>{name}</span><b>{val}</b></div>")
    })
    .collect();
    let html = format!(
        r##"<div class="perf-title">Leistung dieser Sitzung</div>
<div class="perf-row"><span>WebAssembly-Paket (Rust)</span><b>{wasm}</b></div>
<div class="perf-row"><span>JavaScript-Brücke (wasm-bindgen)</span><b>{js}</b></div>
<div class="perf-row"><span>Stylesheet</span><b>{css}</b></div>
{heap}
<div class="perf-row"><span>Startbereit nach</span><b id="perf-init">{init}</b></div>
<div class="perf-row"><span>DOM-Knoten (Startseite)</span><b>{nodes}</b></div>
<div class="perf-sep"></div>
<div class="perf-sub">Leerlauf: 30 s nichts tun, mit und ohne geöffnete Datei</div>
{idle}
<div class="perf-note">Die ersten Werte misst der Browser in dieser Sitzung (Resource-Timing- und Memory-API). Die Leerlaufwerte sind fest hinterlegt: CPU-Last und JS-Speicher nach 30 s Leerlauf in Chromium, ohne Zuwachs und ohne Fehlermeldung. Aufbau und Rohwerte: docs/LEISTUNG.md, Abschnitt 14.</div>"##,
        wasm = fmt_size(wasm_bytes),
        js = fmt_size(js_bytes),
        css = fmt_size(css_bytes),
        heap = heap_line,
        init = format!("{:.0} ms", INIT_MS.with(|c| c.get())),
        nodes = nodes,
        idle = idle,
    );
    dom::set_html("perf-card", &html);
}

// ---------------------------------------------------------------------------
// Ribbon fitting: on narrow windows the ribbon folds itself step by step
// ---------------------------------------------------------------------------

/// Measure the ribbon and add `fit-1`, `fit-2`, `fit-3` to it until nothing
/// overflows any more. Step 1 hides button labels (icons only), step 2 shrinks
/// selects and hides less important groups, step 3 compacts everything further.
fn hide_ribbon_more() {
    if let Some(m) = dom::el_by_id::<HtmlElement>("ribbon-more") {
        if !m.has_attribute("hidden") {
            let _ = m.set_attribute("hidden", "");
        }
    }
}

fn toggle_ribbon_more() {
    let Some(m) = dom::el_by_id::<HtmlElement>("ribbon-more") else { return };
    if !m.has_attribute("hidden") {
        let _ = m.set_attribute("hidden", "");
        return;
    }
    let win_w = dom::win().inner_width().ok().and_then(|v| v.as_f64()).unwrap_or(1024.0);
    let (x, y) = dom::qs(".rgroup-more .rbtn")
        .map(|b| {
            let r = b.get_bounding_client_rect();
            (r.left(), r.bottom() + 2.0)
        })
        .unwrap_or((40.0, 140.0));
    // Show first so the popup has a width, then keep it inside the window.
    let _ = m.remove_attribute("hidden");
    let mw = m.offset_width() as f64;
    let left = x.min(win_w - mw - 16.0).max(6.0);
    let _ = m.set_attribute("style", &format!("left:{left:.0}px;top:{y:.0}px"));
}

fn panel_groups(panel: &Element) -> Vec<Element> {
    let mut out = Vec::new();
    if let Ok(list) = panel.query_selector_all(".rgroup") {
        for i in 0..list.length() {
            if let Some(n) = list.item(i) {
                if let Ok(el) = n.dyn_into::<Element>() {
                    out.push(el);
                }
            }
        }
    }
    out
}

/// Adapt the ribbon to the window width. Step by step: icon-only buttons
/// (fit-1), fewer selects and hints (fit-2), tight spacing (fit-3). When the
/// panel still does not fit, the right-most groups move into the "…" menu.
/// Schnelle Näherung für das Menüband anhand der Fensterbreite, damit es beim
/// Öffnen großer Dateien sofort passt. Die genaue Messung folgt kurz danach.
pub fn apply_quick_fit() {
    let Some(ribbon) = dom::qs(".ribbon") else { return };
    let w = dom::win().inner_width().ok().and_then(|v| v.as_f64()).unwrap_or(1280.0);
    let cl = ribbon.class_list();
    for c in ["fit-1", "fit-2", "fit-3", "fit-overflow"] {
        let _ = cl.remove_1(c);
    }
    if w < 1500.0 {
        let _ = cl.add_1("fit-1");
    }
    if w < 900.0 {
        let _ = cl.add_1("fit-2");
    }
    if w < 620.0 {
        let _ = cl.add_1("fit-3");
        let _ = cl.add_1("fit-overflow");
    }
}

pub fn fit_ribbon() {
    let Some(ribbon) = dom::qs(".ribbon") else { return };
    hide_ribbon_more();
    // Put groups that were moved into the "…" menu back into the panel first
    // (the window may have grown again). They come back in reverse order, so
    // insert them in reverse.
    let old_more = dom::qs(".rgroup-more");
    if let (Some(body), Some(panel)) = (dom::el_by_id::<HtmlElement>("ribbon-more-body"), dom::qs(".ribbon-panel")) {
        let mut back = panel_groups(&body);
        back.reverse();
        for g in back {
            match &old_more {
                Some(m) => {
                    let _ = panel.insert_before(&g, Some(m));
                }
                None => {
                    let _ = panel.append_child(&g);
                }
            }
        }
        body.set_inner_html("");
    }
    if let Some(old) = old_more {
        let _ = old.remove();
    }
    let cl = ribbon.class_list();
    for c in ["fit-1", "fit-2", "fit-3", "fit-overflow"] {
        let _ = cl.remove_1(c);
    }
    let over = || dom::qs(".ribbon-panel").map(|p| p.scroll_width() > p.client_width() + 1).unwrap_or(false);
    if !over() {
        return;
    }
    let _ = cl.add_1("fit-1");
    if !over() {
        return;
    }
    let _ = cl.add_1("fit-2");
    if !over() {
        return;
    }
    let _ = cl.add_1("fit-3");
    if !over() {
        return;
    }
    let _ = cl.add_1("fit-overflow");
    let Some(panel) = dom::qs(".ribbon-panel") else { return };
    let Some(more_body) = dom::el_by_id::<HtmlElement>("ribbon-more-body") else { return };
    more_body.set_inner_html("");
    // The "…" button as the last group of the panel.
    let more_holder = match dom::doc().create_element("div") {
        Ok(el) => el,
        Err(_) => return,
    };
    let holder: HtmlElement = match more_holder.dyn_into::<HtmlElement>() {
        Ok(h) => h,
        Err(_) => return,
    };
    let _ = holder.set_class_name("rgroup rgroup-more");
    holder.set_inner_html(
        "<div class=\"rgroup-body\"><button class=\"rbtn keep-focus\" data-action=\"ribbon:more\" title=\"Weitere Gruppen anzeigen\"><span class=\"glyph more-ic\">…</span><span class=\"lbl\">Mehr</span></button></div><div class=\"rgroup-label\">Mehr</div>",
    );
    crate::i18n::localize_element(&holder);
    let _ = panel.append_child(&holder);
    // Move groups from the right into the menu until the ribbon fits.
    loop {
        if panel.scroll_width() <= panel.client_width() + 1 {
            break;
        }
        let movable: Vec<Element> = panel_groups(&panel)
            .into_iter()
            .filter(|g| !g.class_list().contains("rgroup-more"))
            .collect();
        if movable.len() <= 1 {
            break;
        }
        let last = &movable[movable.len() - 1];
        let _ = more_body.append_child(last);
    }
    if more_body.child_element_count() == 0 {
        let _ = holder.remove();
    }
}

// ---------------------------------------------------------------------------
// Event plumbing
// ---------------------------------------------------------------------------

fn element_value(el: &HtmlElement) -> String {
    match el.tag_name().as_str() {
        "INPUT" => {
            let inp = el.dyn_ref::<HtmlInputElement>();
            if inp.map(|i| i.type_() == "checkbox").unwrap_or(false) {
                return if inp.map(|i| i.checked()).unwrap_or(false) { "on".to_string() } else { "off".to_string() };
            }
            inp.map(|i| i.value()).unwrap_or_default()
        }
        "TEXTAREA" => el.dyn_ref::<HtmlTextAreaElement>().map(|i| i.value()).unwrap_or_default(),
        "SELECT" => el.dyn_ref::<HtmlSelectElement>().map(|i| i.value()).unwrap_or_default(),
        _ => String::new(),
    }
}

fn read_file(file: File) {
    let name = file.name();
    if file.size() > strudel_core::MAX_FILE_BYTES as f64 {
        with_app(|app| {
            error_modal(
                app,
                "Datei konnte nicht geöffnet werden",
                &format!("„{name}“ ist zu groß. StrudelOffice öffnet Dateien bis {} MB.", strudel_core::MAX_FILE_BYTES / (1024 * 1024)),
            );
        });
        return;
    }
    let Ok(reader) = FileReader::new() else { return };
    let reader_clone = reader.clone();
    let name_ok = name.clone();
    let onload = Closure::once_into_js(move || {
        let result = reader_clone.result().ok();
        let bytes: Vec<u8> = match result {
            Some(v) if v.is_instance_of::<js_sys::ArrayBuffer>() => js_sys::Uint8Array::new(&v).to_vec(),
            Some(v) => {
                // Ältere Browser oder Textdateien: als Text lesen.
                let text = v.as_string().unwrap_or_default();
                text.into_bytes()
            }
            None => Vec::new(),
        };
        with_app(|app| app.on_file_bytes(&name_ok, &bytes));
    });
    reader.set_onload(Some(onload.unchecked_ref()));
    let name_err = name.clone();
    let onerror = Closure::once_into_js(move || {
        with_app(|app| {
            error_modal(
                app,
                "Datei konnte nicht geöffnet werden",
                &format!("„{name_err}“ konnte nicht gelesen werden. Bitte versuchen Sie es erneut."),
            );
        });
    });
    reader.set_onerror(Some(onerror.unchecked_ref()));
    let _ = reader.read_as_array_buffer(&file);
}

fn handle_file_input(target: &HtmlElement) {
    let Some(input) = target.dyn_ref::<HtmlInputElement>() else { return };
    let Some(files) = input.files() else { return };
    let Some(file) = files.get(0) else { return };
    read_file(file);
    input.set_value("");
}

/// Read a picked image as data URL and hand it to the active program.
fn handle_image_input(target: &HtmlElement) {
    let Some(input) = target.dyn_ref::<HtmlInputElement>() else { return };
    let Some(files) = input.files() else { return };
    let Some(file) = files.get(0) else { return };
    input.set_value("");
    if file.size() > 8.0 * 1024.0 * 1024.0 {
        with_app(|app| error_modal(app, "Bild zu groß", "Bilder bis 8 MB können eingefügt werden."));
        return;
    }
    let Ok(reader) = FileReader::new() else { return };
    let rc = reader.clone();
    let onload = Closure::once_into_js(move || {
        let url = rc.result().ok().and_then(|r| r.as_string()).unwrap_or_default();
        if !url.starts_with("data:image/") {
            with_app(|app| error_modal(app, "Kein Bild", "Die gewählte Datei ist kein Bild. Möglich sind PNG, JPEG, GIF, WebP und BMP."));
            return;
        }
        let img = web_sys::HtmlImageElement::new().ok();
        let Some(img) = img else {
            with_app(|app| deliver_image(app, &url, 0.0, 0.0));
            return;
        };
        let img2 = img.clone();
        let url2 = url.clone();
        let on_img = Closure::once_into_js(move || {
            let w = img2.natural_width() as f32;
            let h = img2.natural_height() as f32;
            with_app(|app| deliver_image(app, &url2, w, h));
        });
        img.set_onload(Some(on_img.unchecked_ref()));
        let url3 = url.clone();
        let on_err = Closure::once_into_js(move || {
            with_app(|app| deliver_image(app, &url3, 0.0, 0.0));
        });
        img.set_onerror(Some(on_err.unchecked_ref()));
        img.set_src(&url);
    });
    reader.set_onload(Some(onload.unchecked_ref()));
    let onerror = Closure::once_into_js(move || {
        with_app(|app| error_modal(app, "Bild konnte nicht gelesen werden", "Bitte versuchen Sie es mit einer anderen Bilddatei."));
    });
    reader.set_onerror(Some(onerror.unchecked_ref()));
    let _ = reader.read_as_data_url(&file);
}

fn deliver_image(app: &mut App, url: &str, w: f32, h: f32) {
    match app.view {
        View::Writer => writer_ui::on_image_loaded(app, url, w, h),
        View::Slides => slides_ui::on_image_loaded(app, url, w, h),
        _ => {}
    }
}

fn hide_ctx_menu() {
    if let Some(menu) = dom::el_by_id::<HtmlElement>("ctx-menu") {
        if !menu.has_attribute("hidden") {
            let _ = menu.set_attribute("hidden", "");
            menu.set_inner_html("");
        }
    }
}

fn ctx_menu_html(items: &[(&str, &str, &str)]) -> String {
    let mut h = String::new();
    for (ic, label, action) in items {
        if *label == "-" {
            h.push_str("<div class=\"ctx-sep\"></div>");
            continue;
        }
        let icon_html = if ic.is_empty() { String::new() } else { icons::icon(ic).to_string() };
        h.push_str(&format!(
            "<button class=\"ctx-item\" data-action=\"{}\"><span class=\"ctx-ic\">{}</span><span>{}</span></button>",
            action, icon_html, label
        ));
    }
    h
}

fn context_items(app: &App) -> Vec<(&'static str, &'static str, &'static str)> {
    match app.view {
        View::Writer => vec![
            ("cut", "Ausschneiden", "writer:cut"),
            ("copy", "Kopieren", "writer:copy"),
            ("", "Einfügen (Strg+V)", "writer:paste"),
            ("", "-", ""),
            ("", "Fett (Strg+B)", "writer:bold"),
            ("", "Kursiv (Strg+I)", "writer:italic"),
            ("", "Unterstrichen (Strg+U)", "writer:underline"),
            ("", "-", ""),
            ("align-left", "Linksbündig", "writer:align:left"),
            ("align-center", "Zentriert", "writer:align:center"),
            ("align-right", "Rechtsbündig", "writer:align:right"),
            ("", "-", ""),
            ("page-break", "Seitenumbruch", "writer:page-break"),
            ("table", "Tabelle einfügen …", "writer:table"),
            ("image", "Bild einfügen …", "writer:image"),
        ],
        View::Calc => vec![
            ("cut", "Ausschneiden", "calc:cut"),
            ("copy", "Kopieren", "calc:copy"),
            ("", "Einfügen (Strg+V)", "calc:paste"),
            ("", "-", ""),
            ("", "Fett (Strg+B)", "calc:bold"),
            ("", "Kursiv (Strg+I)", "calc:italic"),
            ("", "Rahmen (Unterkante)", "calc:border"),
            ("chart", "Diagramm aus Auswahl", "calc:chart"),
            ("trash", "Inhalte löschen (Entf)", "calc:clear"),
            ("", "-", ""),
            ("plus", "Neues Blatt", "calc:sheet:add"),
            ("pencil", "Blatt umbenennen", "calc:sheet:rename"),
        ],
        View::Slides => {
            if app.slides.selected.is_some() {
                vec![
                    ("copy", "Duplizieren (Strg+D)", "slides:obj:dup"),
                    ("trash", "Löschen (Entf)", "slides:obj:del"),
                    ("", "-", ""),
                    ("front", "In den Vordergrund", "slides:obj:front"),
                    ("", "Eine Ebene nach vorn", "slides:obj:forward"),
                    ("", "Eine Ebene nach hinten", "slides:obj:backward"),
                    ("back", "In den Hintergrund", "slides:obj:back"),
                    ("", "-", ""),
                    ("present", "Präsentation starten (F5)", "slides:present:start"),
                ]
            } else {
                vec![
                    ("slide-new", "Neue Folie", "slides:slide:new"),
                    ("notes", "Notizen ein-/ausblenden", "slides:notes"),
                    ("", "-", ""),
                    ("play", "Präsentation von Anfang (F5)", "slides:present:start"),
                    ("present", "Präsentation ab dieser Folie", "slides:present:current"),
                ]
            }
        }
        View::Home => Vec::new(),
    }
}

fn handle_context_menu(ev: &MouseEvent) {
    let Some(target) = ev.target().and_then(|t| t.dyn_into::<Element>().ok()) else { return };
    // Text inputs and editors keep the browser's own menu (cut/copy/paste).
    if target.closest("input, textarea").ok().flatten().is_some() {
        return;
    }
    if dom::qs("#print-root .print-preview").is_some() {
        return;
    }
    ev.prevent_default();
    with_app(|app| {
        // Writer: Rechtsklick auf ein markiertes Wort zeigt die Rechtschreibvorschläge.
        if app.view == View::Writer {
            if let Some(html) = writer_ui::spell_context_menu(app, ev.client_x() as f64, ev.client_y() as f64) {
                if let Some(menu) = dom::el_by_id::<HtmlElement>("ctx-menu") {
                    menu.set_inner_html(&html);
                    let _ = menu.remove_attribute("hidden");
                    let win_w = dom::win().inner_width().ok().and_then(|v| v.as_f64()).unwrap_or(1024.0);
                    let win_h = dom::win().inner_height().ok().and_then(|v| v.as_f64()).unwrap_or(768.0);
                    let mw = menu.offset_width() as f64;
                    let mh = menu.offset_height() as f64;
                    let x = (ev.client_x() as f64).min(win_w - mw - 6.0).max(4.0);
                    let y = (ev.client_y() as f64).min(win_h - mh - 6.0).max(4.0);
                    let _ = menu.set_attribute("style", &format!("left:{x:.0}px;top:{y:.0}px"));
                }
                return;
            }
        }
        let mut items: Vec<(&'static str, &'static str, &'static str)> = Vec::new();
        if app.view == View::Calc {
            // Rechtsklick auf ein Blattregister: eigenes Menü für Blätter.
            if let Some(tab) = target.closest(".sheet-tab").ok().flatten() {
                let idx = tab.get_attribute("data-sheet").and_then(|v| v.parse::<usize>().ok()).unwrap_or(0);
                calc_ui::sheet_ctx_activate(app, idx);
                items = calc_ui::sheet_context_items(app);
            } else if let Some(rh) = target.closest(".calc-rowhead").ok().flatten() {
                let r = rh.get_attribute("data-row").and_then(|v| v.parse::<u32>().ok()).unwrap_or(1);
                items = calc_ui::row_header_context(app, r);
            } else if let Some(ch) = target.closest(".calc-colhead").ok().flatten() {
                let c = ch.get_attribute("data-col").and_then(|v| v.parse::<u32>().ok()).unwrap_or(1);
                items = calc_ui::col_header_context(app, c);
            } else {
                calc_ui::ctx_select(app, &target);
                items = context_items(app);
            }
        } else {
            if app.view == View::Slides && app.slides.mode == slides_ui::PresentMode::Normal {
                slides_ui::ctx_select(app, &target);
            }
            items = context_items(app);
        }
        if items.is_empty() {
            return;
        }
        let Some(menu) = dom::el_by_id::<HtmlElement>("ctx-menu") else { return };
        menu.set_inner_html(&ctx_menu_html(&items));
        crate::i18n::localize_element(&menu);
        let _ = menu.remove_attribute("hidden");
        let win_w = dom::win().inner_width().ok().and_then(|v| v.as_f64()).unwrap_or(1024.0);
        let win_h = dom::win().inner_height().ok().and_then(|v| v.as_f64()).unwrap_or(768.0);
        let mw = menu.offset_width() as f64;
        let mh = menu.offset_height() as f64;
        let x = (ev.client_x() as f64).min(win_w - mw - 6.0).max(4.0);
        let y = (ev.client_y() as f64).min(win_h - mh - 6.0).max(4.0);
        let _ = menu.set_attribute("style", &format!("left:{x:.0}px;top:{y:.0}px"));
    });
}

fn install_listeners() {
    let d = dom::doc();
    let win = dom::win();

    dom::listen::<MouseEvent>(&d, "contextmenu", |ev| {
        handle_context_menu(&ev);
    });

    // Klicks, die ein Klick-Handler selbst auslöst (Dateiauswahl, Download),
    // dürfen den Handler nicht erneut betreten: sonst verschachteln sich
    // Klicks und die Laufzeit meldet „closure invoked recursively“.
    static IN_CLICK: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    struct ClickGuard;
    impl Drop for ClickGuard {
        fn drop(&mut self) {
            IN_CLICK.store(false, std::sync::atomic::Ordering::SeqCst);
        }
    }
    dom::listen::<MouseEvent>(&d, "click", |ev| {
        if IN_CLICK.swap(true, std::sync::atomic::Ordering::SeqCst) {
            return;
        }
        let _guard = ClickGuard;
        let Some(target) = ev.target().and_then(|t| t.dyn_into::<Element>().ok()) else { return };
        let Some(el) = target.closest("[data-action]").ok().flatten() else {
            hide_ctx_menu();
            hide_lang_menu();
            hide_ribbon_more();
            with_app(|app| {
                if app.view == View::Writer {
                    writer_ui::on_page_click(app, &target);
                }
            });
            return;
        };
        let action = el.get_attribute("data-action").unwrap_or_default();
        hide_ctx_menu();
        if action != "lang:menu" {
            hide_lang_menu();
        }
        if action != "ribbon:more" {
            hide_ribbon_more();
        }
        if action.is_empty() || action == "modal:noop" {
            return;
        }
        with_app(|app| app.dispatch(&action));
    });

    dom::listen::<MouseEvent>(&d, "dblclick", |ev| {
        let Some(target) = ev.target().and_then(|t| t.dyn_into::<Element>().ok()) else { return };
        with_app(|app| match app.view {
            View::Calc => calc_ui::on_dblclick(app, &target),
            View::Slides => slides_ui::on_dblclick(app, &target),
            _ => {}
        });
    });

    dom::listen::<MouseEvent>(&d, "mousedown", |ev| {
        let Some(target) = ev.target().and_then(|t| t.dyn_into::<Element>().ok()) else { return };
        if target.closest("#ctx-menu").ok().flatten().is_none() {
            hide_ctx_menu();
        }
        if target.closest("#ribbon-more").ok().flatten().is_none() && target.closest(".rgroup-more").ok().flatten().is_none() {
            hide_ribbon_more();
        }
        // Ribbon buttons must not steal focus from the page or input fields.
        if target.closest(".keep-focus").ok().flatten().is_some() {
            ev.prevent_default();
            return;
        }
        with_app(|app| match app.view {
            View::Calc => {
                if calc_ui::begin_resize(app, &target, ev.client_x() as f64, ev.client_y() as f64) {
                    ev.prevent_default();
                } else if calc_ui::on_shape_mousedown(app, &target, &ev) {
                    // shape selected or drag started
                } else if calc_ui::on_chart_mousedown(app, &target, &ev) {
                    // chart drag started
                } else if calc_ui::on_cell_mousedown(app, &target, &ev) {
                    // selection made on mousedown (click event is skipped)
                }
            }
            View::Slides => {
                if slides_ui::on_timeline_mousedown(app, &target, &ev) {
                    ev.prevent_default();
                } else {
                    slides_ui::on_stage_mousedown(app, &target, &ev);
                }
            }
            View::Writer => {
                if writer_ui::on_mousedown(app, &target, &ev) {
                    ev.prevent_default();
                }
            }
            View::Home => {}
        });
    });

    dom::listen::<MouseEvent>(&win, "mousemove", |ev| {
        with_app(|app| {
            if app.writer.crop_drag.is_some() {
                writer_ui::on_crop_move(app, ev.client_x() as f64, ev.client_y() as f64);
            }
            if app.calc.resize.is_some() {
                calc_ui::on_resize_move(app, ev.client_x() as f64, ev.client_y() as f64);
            } else if app.calc.shape_drag.is_some() {
                calc_ui::on_shape_move(app, ev.client_x() as f64, ev.client_y() as f64);
            } else if app.calc.chart_drag.is_some() {
                calc_ui::on_chart_move(app, ev.client_x() as f64, ev.client_y() as f64);
            } else if app.calc.drag_sel || app.calc.fill.is_some() {
                calc_ui::on_sel_move(app, ev.client_x() as f64, ev.client_y() as f64);
            }
            if app.slides.drag.is_some() {
                slides_ui::on_drag_move(app, ev.client_x() as f64, ev.client_y() as f64);
            }
            if app.slides.tl_drag.is_some() {
                slides_ui::on_timeline_move(app, ev.client_x() as f64);
            }
        });
    });

    dom::listen::<MouseEvent>(&win, "mouseup", |_ev| {
        with_app(|app| {
            if app.writer.crop_drag.is_some() {
                writer_ui::on_crop_end(app);
            }
            if app.calc.resize.is_some() {
                calc_ui::on_resize_end(app);
            }
            if app.calc.shape_drag.is_some() {
                calc_ui::on_shape_end(app);
            }
            if app.calc.chart_drag.is_some() {
                calc_ui::on_chart_end(app);
            }
            if app.calc.drag_sel || app.calc.fill.is_some() {
                calc_ui::on_sel_end(app);
            }
            if app.slides.drag.is_some() {
                slides_ui::on_drag_end(app);
            }
            if app.slides.tl_drag.is_some() {
                slides_ui::on_timeline_end(app);
            }
        });
    });

    dom::listen::<Event>(&d, "input", |ev| {
        let Some(target) = ev.target().and_then(|t| t.dyn_into::<HtmlElement>().ok()) else { return };
        let id = target.id();
        let field = target.get_attribute("data-field").unwrap_or_default();
        let value = element_value(&target);
        with_app(|app| {
            if app.view == View::Writer && id == "w-page" {
                writer_ui::on_page_input(app);
            } else if app.view == View::Writer && field == "w-sp-word" {
                writer_ui::on_change(app, &field, &value);
            } else if app.view == View::Writer && field.starts_with("w-rc-") {
                // Empfängerliste: jede Eingabe sofort im Browser speichern (kein Neuzeichnen).
                writer_ui::on_change(app, &field, &value);
            } else if app.view == View::Writer && matches!(field.as_str(), "w-cmt-draft" | "w-cmt-reply" | "w-cmt-author" | "w-track-author") {
                // Kommentar-Entwurf und Autor: live merken, ohne neu zu zeichnen.
                writer_ui::on_comment_input(app, &field, &value);
            } else if app.view == View::Calc && id == "calc-editor" {
                calc_ui::on_editor_input(app, &value);
            } else if app.view == View::Calc && (id == "calc-find-input" || id == "calc-replace-input") {
                calc_ui::on_find_input(app);
            } else if app.view == View::Slides && field == "sl-notes" {
                slides_ui::on_notes_input(app, &value);
            } else if app.view == View::Slides && field.starts_with("sl-master:") {
                // Folienmaster: Farbwahl sofort live übernehmen.
                slides_ui::on_master_input(app, &field, &value);
            } else if field == "sb-zoom" {
                match app.view {
                    View::Writer => writer_ui::set_zoom_live(app, &value),
                    View::Calc => calc_ui::set_zoom_live(app, &value),
                    View::Slides => slides_ui::set_zoom_live(app, &value),
                    View::Home => {}
                }
            }
        });
    });

    dom::listen::<Event>(&d, "change", |ev| {
        let Some(target) = ev.target().and_then(|t| t.dyn_into::<HtmlElement>().ok()) else { return };
        let id = target.id();
        let field = target.get_attribute("data-field").unwrap_or_default();
        if id == "file-input" {
            handle_file_input(&target);
            return;
        }
        if id == "image-input" {
            handle_image_input(&target);
            return;
        }
        let value = element_value(&target);
        if id == "pp-handout-n" {
            with_app(|app| {
                app.slides.handout_per = match value.trim() {
                    "1" => 1,
                    "2" => 2,
                    "6" => 6,
                    _ => 4,
                };
                app.slides.print_mode = "handout".into();
                print_ui::open(app);
            });
            return;
        }
        with_app(|app| {
            if app.view == View::Calc && id == "calc-editor" {
                calc_ui::on_editor_blur(app);
                return;
            }
            if app.view == View::Calc && id == "calc-find-case" {
                calc_ui::on_find_input(app);
                return;
            }
            match app.view {
                View::Writer => {
                    if field.starts_with("w-") {
                        writer_ui::on_change(app, &field, &value);
                    }
                }
                View::Calc => calc_ui::on_change(app, &field, &value),
                View::Slides => slides_ui::on_change(app, &field, &value),
                View::Home => {}
            }
        });
    });

    dom::listen::<Event>(&d, "selectionchange", |_ev| {
        with_app(|app| {
            if app.view == View::Writer {
                writer_ui::on_selection_change(app);
            }
        });
    });

    dom::listen_capture(&d, "scroll", |ev| {
        let Some(target) = ev.target().and_then(|t| t.dyn_into::<Element>().ok()) else { return };
        if target.id() == "calc-scroll" {
            with_app(|app| {
                if app.view == View::Calc {
                    calc_ui::on_scroll(app);
                }
            });
        }
    });

    dom::listen::<KeyboardEvent>(&d, "keydown", |ev| {
        let target = ev.target().and_then(|t| t.dyn_into::<Element>().ok());
        let target_id = target.as_ref().map(|e| e.id()).unwrap_or_default();
        let target_tag = target.as_ref().map(|e| e.tag_name()).unwrap_or_default();
        if ev.key() == "Escape" && dom::qs("#ctx-menu:not([hidden])").is_some() {
            ev.prevent_default();
            hide_ctx_menu();
            return;
        }
        if ev.key() == "Escape" && dom::qs("#ribbon-more:not([hidden])").is_some() {
            ev.prevent_default();
            hide_ribbon_more();
            return;
        }
        if ev.key() == "Escape" && dom::qs("#lang-menu:not([hidden])").is_some() {
            ev.prevent_default();
            hide_lang_menu();
            return;
        }
        // First-launch language chooser: Enter confirms, Esc does nothing (a
        // choice is required), every other shortcut is ignored behind it.
        if dom::qs("#lang-chooser").is_some() {
            if ev.key() == "Enter" {
                ev.prevent_default();
                with_app(|app| app.dispatch("lang:confirm"));
            } else if ev.key() == "Escape" {
                ev.prevent_default();
            }
            return;
        }
        // Settings dialog: Esc closes it.
        if dom::qs("#settings-dialog").is_some() {
            if ev.key() == "Escape" {
                ev.prevent_default();
                with_app(|app| {
                    app.settings_open = false;
                    render_modal(app);
                });
            }
            return;
        }
        // Suchen-und-Ersetzen-Leiste (Writer): Enter sucht weiter, Umschalt+Enter rückwärts, Esc schließt.
        if target_id == "w-find-input" || target_id == "w-replace-input" {
            let ctrl = ev.ctrl_key() || ev.meta_key();
            let k = ev.key().to_ascii_lowercase();
            if ev.key() == "Enter" {
                ev.prevent_default();
                with_app(|app| {
                    if app.view == View::Writer {
                        writer_ui::find_next(app, ev.shift_key());
                    }
                });
            } else if ev.key() == "Escape" {
                ev.prevent_default();
                with_app(|app| {
                    if app.view == View::Writer {
                        writer_ui::find_close(app);
                    }
                });
            } else if ctrl && (k == "h" || k == "f") {
                ev.prevent_default();
                with_app(|app| {
                    if app.view == View::Writer {
                        writer_ui::find_open(app);
                    }
                });
            } else if ctrl && (k == "s" || k == "o") {
                with_app(|app| {
                    if app.view == View::Writer {
                        writer_ui::on_keydown(app, &ev);
                    }
                });
            }
            return;
        }
        // Suchen-und-Ersetzen-Leiste (Slides): Enter sucht weiter, Umschalt+Enter rückwärts, Esc schließt.
        if target_id == "sl-find-input" || target_id == "sl-replace-input" {
            let ctrl = ev.ctrl_key() || ev.meta_key();
            let k = ev.key().to_ascii_lowercase();
            if ev.key() == "Enter" {
                ev.prevent_default();
                with_app(|app| {
                    if app.view == View::Slides {
                        slides_ui::find_next(app, ev.shift_key());
                    }
                });
            } else if ev.key() == "Escape" {
                ev.prevent_default();
                with_app(|app| {
                    if app.view == View::Slides {
                        slides_ui::find_close(app);
                    }
                });
            } else if ctrl && (k == "h" || k == "f") {
                ev.prevent_default();
                with_app(|app| {
                    if app.view == View::Slides {
                        slides_ui::find_open(app);
                    }
                });
            } else if ctrl && (k == "s" || k == "o") {
                with_app(|app| {
                    if app.view == View::Slides {
                        slides_ui::on_keydown(app, &ev);
                    }
                });
            }
            return;
        }
        // Suchen-und-Ersetzen-Leiste (Calc): Enter sucht weiter, Umschalt+Enter rückwärts, Esc schließt.
        if target_id == "calc-find-input" || target_id == "calc-replace-input" {
            let ctrl = ev.ctrl_key() || ev.meta_key();
            let k = ev.key().to_ascii_lowercase();
            if ev.key() == "Enter" {
                ev.prevent_default();
                with_app(|app| {
                    if app.view == View::Calc {
                        calc_ui::find_next(app, ev.shift_key());
                    }
                });
            } else if ev.key() == "Escape" {
                ev.prevent_default();
                with_app(|app| {
                    if app.view == View::Calc {
                        calc_ui::find_close(app);
                    }
                });
            } else if ctrl && (k == "h" || k == "f") {
                ev.prevent_default();
                with_app(|app| {
                    if app.view == View::Calc {
                        calc_ui::find_open(app);
                    }
                });
            } else if ctrl && (k == "s" || k == "o") {
                with_app(|app| {
                    if app.view == View::Calc {
                        calc_ui::on_keydown(app, &ev);
                    }
                });
            }
            return;
        }
        // Dialog „Text in Spalten“ (Calc): Enter teilt auf, Esc bricht ab.
        if target_id == "tc-delim" || target_id == "tc-custom" {
            if ev.key() == "Enter" {
                ev.prevent_default();
                with_app(|app| {
                    if app.view == View::Calc && app.calc.tc_open {
                        calc_ui::action(app, "tc:ok");
                    }
                });
            } else if ev.key() == "Escape" {
                ev.prevent_default();
                with_app(|app| {
                    if app.view == View::Calc {
                        calc_ui::action(app, "tc:cancel");
                    }
                });
            }
            return;
        }
        if ev.key() == "Escape" && dom::qs("#tc-dialog").is_some() {
            ev.prevent_default();
            with_app(|app| {
                if app.view == View::Calc {
                    calc_ui::action(app, "tc:cancel");
                }
            });
            return;
        }
        // Dialog „Pivot-Tabelle“ (Calc): Enter erstellt die Auswertung, Esc bricht ab.
        if target_id.starts_with("pv-") {
            if ev.key() == "Enter" {
                ev.prevent_default();
                with_app(|app| {
                    if app.view == View::Calc && app.calc.pivot_open {
                        calc_ui::action(app, "pivot:ok");
                    }
                });
            } else if ev.key() == "Escape" {
                ev.prevent_default();
                with_app(|app| {
                    if app.view == View::Calc {
                        calc_ui::action(app, "pivot:cancel");
                    }
                });
            }
            return;
        }
        if ev.key() == "Escape" && dom::qs("#pv-dialog").is_some() {
            ev.prevent_default();
            with_app(|app| {
                if app.view == View::Calc {
                    calc_ui::action(app, "pivot:cancel");
                }
            });
            return;
        }
        // Dialog „Bedingte Formatierung“ (Calc): Enter übernimmt die Regel, Esc schließt.
        if target_id.starts_with("cf-") {
            if ev.key() == "Enter" {
                ev.prevent_default();
                with_app(|app| {
                    if app.view == View::Calc && app.calc.cf_open {
                        let sub = if app.calc.cf_edit.is_some() { "save" } else { "add" };
                        calc_ui::cf_action(app, sub);
                    }
                });
            } else if ev.key() == "Escape" {
                ev.prevent_default();
                with_app(|app| {
                    if app.view == View::Calc {
                        calc_ui::cf_action(app, "close");
                    }
                });
            }
            return;
        }
        if ev.key() == "Escape" && dom::qs("#cf-dialog").is_some() {
            ev.prevent_default();
            with_app(|app| {
                if app.view == View::Calc {
                    calc_ui::cf_action(app, "close");
                }
            });
            return;
        }
        // Dialoge „Empfängerliste“ und „Platzhalter einfügen“ (Writer): Esc schließt, Enter in einem Empfängerfeld übernimmt den Wert.
        // Fenster „Folienmaster“ (Slides): Esc schließt.
        if ev.key() == "Escape" && dom::qs("#sl-master-dialog").is_some() {
            ev.prevent_default();
            with_app(|app| {
                if app.view == View::Slides {
                    slides_ui::action(app, "master:close");
                }
            });
            return;
        }
        if ev.key() == "Escape" && (dom::qs("#w-rc-dialog").is_some() || dom::qs("#w-ph-dialog").is_some()) {
            ev.prevent_default();
            with_app(|app| {
                if app.view == View::Writer {
                    let act = if app.writer.ph_open { "rc:ph:close" } else { "rc:close" };
                    writer_ui::action(app, act);
                }
            });
            return;
        }
        if target_id.starts_with("w-rc-") && ev.key() == "Enter" {
            ev.prevent_default();
            return;
        }
        if target_id == "modal-input" {
            if ev.key() == "Enter" {
                ev.prevent_default();
                with_app(|app| app.confirm_modal());
            } else if ev.key() == "Escape" {
                ev.prevent_default();
                with_app(|app| {
                    app.modal = None;
                    render_modal(app);
                });
            }
            return;
        }
        if ev.key() == "Escape" && dom::qs("#print-root .print-preview").is_some() {
            ev.prevent_default();
            print_ui::close();
            return;
        }
        with_app(|app| {
            if app.modal.is_some() {
                return;
            }
            if app.slides.mode == slides_ui::PresentMode::Present {
                slides_ui::on_keydown(app, &ev);
                return;
            }
            if target_id == "calc-editor" {
                calc_ui::editor_keydown(app, &ev);
                return;
            }
            let ctrl = ev.ctrl_key() || ev.meta_key();
            let k = ev.key().to_ascii_lowercase();
            match app.view {
                View::Writer => {
                    let in_control = matches!(target_tag.as_str(), "SELECT" | "TEXTAREA") || (target_tag == "INPUT");
                    if in_control && !(ctrl && (k == "s" || k == "o")) {
                        return;
                    }
                    writer_ui::on_keydown(app, &ev);
                }
                View::Calc => {
                    if target_id == "calc-formula" || target_id == "calc-namebox" {
                        if ctrl && (k == "s" || k == "o") {
                            calc_ui::on_keydown(app, &ev);
                            return;
                        }
                        // Eingabe in der Formelzeile oder im Namefeld mit Enter übernehmen
                        // und den Fokus zurück aufs Blatt geben (sonst passiert erst beim
                        // Klick woanders etwas).
                        if ev.key() == "Enter" {
                            ev.prevent_default();
                            if target_id == "calc-formula" {
                                calc_ui::formula_bar_enter(app);
                            } else {
                                let value = dom::input_value(&target_id);
                                calc_ui::on_change(app, &target_id, &value);
                                dom::focus_id("calc-scroll");
                            }
                        } else if ev.key() == "Tab" && target_id == "calc-formula" {
                            ev.prevent_default();
                            calc_ui::formula_bar_tab(app, ev.shift_key());
                        } else if ev.key() == "Escape" {
                            ev.prevent_default();
                            calc_ui::cancel_bar_input(app);
                            dom::focus_id("calc-scroll");
                        }
                        return;
                    }
                    if matches!(target_tag.as_str(), "SELECT" | "TEXTAREA") || target_tag == "INPUT" {
                        return;
                    }
                    calc_ui::on_keydown(app, &ev);
                }
                View::Slides => {
                    if target_id == "sl-textedit" {
                        slides_ui::on_keydown(app, &ev);
                        return;
                    }
                    if matches!(target_tag.as_str(), "SELECT" | "TEXTAREA") || target_tag == "INPUT" {
                        if ctrl && (k == "s" || k == "o") {
                            slides_ui::on_keydown(app, &ev);
                        }
                        return;
                    }
                    slides_ui::on_keydown(app, &ev);
                }
                View::Home => {}
            }
        });
    });

    dom::listen::<ClipboardEvent>(&d, "paste", |ev| {
        let Some(target) = ev.target().and_then(|t| t.dyn_into::<Element>().ok()) else { return };
        let id = target.id();
        with_app(|app| match app.view {
            View::Writer => {
                if id == "w-page" {
                    writer_ui::on_paste(app, &ev);
                }
            }
            View::Calc => {
                if id != "calc-editor" && id != "calc-formula" && id != "calc-namebox" {
                    calc_ui::on_paste_event(app, &ev);
                }
            }
            _ => {}
        });
    });

    dom::listen::<ClipboardEvent>(&d, "copy", |ev| {
        let Some(target) = ev.target().and_then(|t| t.dyn_into::<Element>().ok()) else { return };
        let id = target.id();
        with_app(|app| {
            if app.view == View::Calc && id != "calc-editor" && id != "calc-formula" && id != "calc-namebox" {
                calc_ui::on_copy(app, &ev);
            }
        });
    });

    dom::listen::<ClipboardEvent>(&d, "cut", |ev| {
        let Some(target) = ev.target().and_then(|t| t.dyn_into::<Element>().ok()) else { return };
        let id = target.id();
        with_app(|app| {
            if app.view == View::Calc && id != "calc-editor" && id != "calc-formula" && id != "calc-namebox" {
                if calc_ui::on_copy(app, &ev) {
                    let (r, c) = app.calc.sel;
                    calc_ui::action(app, &format!("cell:{r}:{c}"));
                    // Clear after copying: reuse the public action.
                    calc_ui::action(app, "clear");
                    dom::focus_id("calc-scroll");
                }
            }
        });
    });

    dom::listen::<Event>(&win, "resize", |_ev| {
        with_app(|app| {
            if app.view == View::Slides {
                slides_ui::on_resize(app);
            }
            if app.view == View::Writer {
                writer_ui::on_resize(app);
            }
        });
        fit_ribbon();
    });
}

// ---------------------------------------------------------------------------
// Built-in benchmark (used for the performance report; no UI side effects)
// ---------------------------------------------------------------------------

/// Build a workbook with `rows` rows × 5 columns (4 of them formulas), then
/// measure: first evaluation, recalculation after one change, a cached read
/// without changes, saving to JSON and loading it back. Returns a text summary.
#[wasm_bindgen]
pub fn bench_calc(rows: u32) -> String {
    use strudel_core::calc::{Engine, Value, Workbook};
    let t0 = dom::now_ms();
    let mut wb = Workbook::default();
    for r in 1..=rows {
        let a = format!("{}", (r % 97) as f64 * 1.5 + 0.25);
        wb.set_input(0, r, 1, &a);
        wb.set_input(0, r, 2, &format!("=A{r}*2"));
        wb.set_input(0, r, 3, &format!("=A{r}+B{r}"));
        wb.set_input(0, r, 4, &format!("=WENNFEHLER(C{r}/A{r};0)"));
        wb.set_input(0, r, 5, &format!("=RUNDEN(B{r}*1,2;2)"));
    }
    let t_build = dom::now_ms();
    let mut engine = Engine::new();
    let mut sink = 0.0f64;
    let mut read_all = |wb: &Workbook, engine: &mut Engine, sink: &mut f64| {
        for r in 1..=rows {
            for c in 1..=5 {
                if let Ok(Value::Number(n)) = engine.cell_value(wb, 0, r, c) {
                    *sink += n;
                }
            }
        }
    };
    read_all(&wb, &mut engine, &mut sink);
    let t_first = dom::now_ms();
    // One input changes: the cache is cleared and only then is work done again.
    wb.set_input(0, 1, 1, "42");
    engine.invalidate();
    read_all(&wb, &mut engine, &mut sink);
    let t_change = dom::now_ms();
    // Second read with no change: everything comes from the cache.
    read_all(&wb, &mut engine, &mut sink);
    let t_cached = dom::now_ms();
    let json = wb.to_json();
    let t_save = dom::now_ms();
    let loaded = Workbook::from_json(&json).map(|w| w.sheets.iter().map(|s| s.cells.len()).sum::<usize>()).unwrap_or(0);
    let t_load = dom::now_ms();
    format!(
        "{rows} Zeilen · {} Zellen ({} Formeln) · Aufbau {:.0} ms · erstes Rechnen {:.0} ms · Neu rechnen nach 1 Änderung {:.0} ms · Lesen ohne Änderung (Cache) {:.1} ms · Speichern {:.0} ms · Laden {:.0} ms · JSON {} · {} Zellen geladen · Prüfsumme {:.0}",
        rows * 5,
        rows * 4,
        t_build - t0,
        t_first - t_build,
        t_change - t_first,
        t_cached - t_change,
        t_save - t_cached,
        t_load - t_save,
        dom::format_bytes(json.len() as f64),
        loaded,
        sink
    )
}
