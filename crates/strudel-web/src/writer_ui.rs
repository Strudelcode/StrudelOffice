//! Writer front end: ribbon, page view, formatting commands, save/open.
//!
//! The Document model in `strudel-core` is the source of truth. The page is a
//! `contenteditable` element that only provides native text input; every input
//! event re-synchronises the Rust model from the DOM, and every formatting
//! command changes the Rust model and re-renders the page from it.

use crate::dom;
use crate::icons::icon;
use crate::{backstage_html, push_modal, tabs_html, topbar_html, App, View, STORE_WRITER};
use strudel_core::spell::{self, SpellError};
use std::cell::Cell;
use std::sync::atomic::{AtomicU32, Ordering};
use strudel_core::writer::{
    placeholder_text, style_preset, Align, DocShape, Document, FormatPatch, FormatRev, ListKind, MarkRev, Merge, ParaFormatPatch, ParaFormatRev, Paragraph, Recipient, Revision, RevKind, Run, SelectionFormat, Table, DEFAULT_COLOR, format_rev_labels, para_format_labels,
    MERGE_FIELDS, STYLE_PRESETS,
};
use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{Element, HtmlElement, HtmlInputElement, HtmlSelectElement, MouseEvent, Node, Range};

pub const FONTS: &[&str] = &["Calibri", "Calibri Light", "Arial", "Georgia", "Times New Roman", "Courier New", "Verdana", "Segoe UI", "Cambria"];
pub const SIZES: &[f32] = &[8.0, 9.0, 10.0, 11.0, 12.0, 14.0, 16.0, 18.0, 20.0, 22.0, 24.0, 26.0, 28.0, 32.0, 36.0, 40.0, 44.0, 48.0, 54.0, 60.0, 72.0];
const TABS: &[(&str, &str)] = &[
    ("file", "Datei"),
    ("start", "Start"),
    ("insert", "Einfügen"),
    ("draw", "Zeichnen"),
    ("layout", "Layout"),
    ("references", "Verweise"),
    ("move", "Format übertragen"),
    ("review", "Überprüfen"),
    ("sendungen", "Sendungen"),
    ("view", "Ansicht"),
    ("help", "Hilfe"),
];
/// Speichert die Empfängerliste des Seriendrucks im Browser (bis der Nutzer sie ändert).
const STORE_RECIPIENTS: &str = "strudel.writer.recipients";
/// Gemerkter Autor für Kommentare.
const STORE_COMMENT_AUTHOR: &str = "strudel.writer.comment_author";
const STORE_TRACK_AUTHOR: &str = "strudel.writer.track_author";
/// Eigene Wörter der Rechtschreibprüfung (überleben das Neuladen).
const STORE_DICTIONARY: &str = "strudel.writer.dictionary";
static SPELL_GEN: AtomicU32 = AtomicU32::new(0);
static AUTOSAVE_GEN: AtomicU32 = AtomicU32::new(0);

#[derive(Clone)]
pub struct SpellCtx {
    pub word: String,
    pub start: usize,
    pub end: usize,
    pub suggestions: Vec<String>,
}
/// Bis zu dieser Fensterbreite erscheinen Kommentare als Liste unter der Seite.
const COMMENT_NARROW_PX: f64 = 1120.0;

/// Gemerktes Format für „Format übertragen“ (Schrift und Absatz).
#[derive(Clone)]
pub struct PainterFmt {
    pub patch: FormatPatch,
    pub align: Align,
    pub list: ListKind,
}

/// Laufender Zuschnitt-Zug an einem Bildrand (`n`, `s`, `w`, `e` oder Ecke).
#[derive(Clone, Copy)]
pub struct CropDrag {
    pub pi: usize,
    pub ri: usize,
    pub edge: &'static str,
    pub start_x: f64,
    pub start_y: f64,
    pub orig: [f32; 4],
    pub w: f32,
    pub h: f32,
}

pub struct WriterState {
    pub doc: Document,
    /// Flat selection (start, end) in characters.
    pub sel: (usize, usize),
    /// Pending format for the next typed characters when the caret is collapsed.
    pub pending: FormatPatch,
    pub pending_at: Option<(usize, usize)>,
    pub tab: String,
    pub ruler: bool,
    pub zoom: f32,
    pub spellcheck: bool,
    /// Rechtschreibfenster offen, aktuelle Fehlernummer und eigener Wörterbuchtext.
    pub spell_open: bool,
    pub spell_idx: usize,
    pub spell_lang: String,
    pub spell_dict: Vec<String>,
    pub spell_errors: Vec<SpellError>,
    pub spell_ignored_words: Vec<String>,
    pub spell_ignored_at: Vec<(usize, String)>,
    pub spell_word_input: String,
    pub spell_ctx: Option<SpellCtx>,
    pub undo: Vec<(Document, (usize, usize))>,
    pub redo: Vec<(Document, (usize, usize))>,
    pub saved_label: String,
    /// Zwischengespeicherte Statuswerte für schnelles Tippen (nur Anzeige).
    pub stat_pages: Cell<usize>,
    pub stat_words: Cell<usize>,
    pub stat_chars: Cell<usize>,
    pub stat_valid: Cell<bool>,
    /// Nach dem Öffnen einer Datei einmal keine Auswahl setzen (spart Layout).
    pub skip_restore_once: bool,
    /// Suchen-und-Ersetzen-Leiste ist offen.
    pub find_open: bool,
    /// Letzter Suchbegriff und Ersatztext (bleibt beim Neuzeichnen erhalten).
    pub find_query: String,
    pub replace_query: String,
    /// „Format übertragen“: gemerktes Quellformat und dessen Auswahl.
    pub painter: Option<PainterFmt>,
    pub painter_at: Option<(usize, usize)>,
    /// Verkleinerungsfaktor bei schmalem Fenster (Seite passt sich an, 1.0 = volle Größe).
    pub fit: f32,
    /// Ausgewähltes Bild (Absatz, Run-Index) für das Kontextregister „Bild“.
    pub img_sel: Option<(usize, usize)>,
    /// Laufender Zuschnitt-Zug an einem Bildrand.
    pub crop_drag: Option<CropDrag>,
    /// Aktive Tabellenzelle (Tabelle, Zeile, Spalte) für das Kontextregister „Tabelle“.
    pub tbl_sel: Option<(usize, usize, usize)>,
    /// Markierter Tabellenbereich `(Tabelle, r1, c1, r2, c2)`.
    pub tbl_range: Option<(usize, usize, usize, usize, usize)>,
    /// Empfängerliste (bleibt im Browser gespeichert, bis der Nutzer sie ändert).
    pub recipients: Vec<Recipient>,
    /// Dialog „Empfängerliste“ ist offen.
    pub rc_open: bool,
    /// Auswahl „Platzhalter einfügen“ ist offen.
    pub ph_open: bool,
    /// Fertig gestellte Seriendruck-Dokumente (eines je Empfänger) und ihre Anzeigenamen.
    pub merge_docs: Vec<Document>,
    pub merge_names: Vec<String>,
    /// Angezeigtes fertiges Dokument und ob gerade die fertigen Dokumente zu sehen sind.
    pub merge_idx: usize,
    pub merge_view: bool,
    /// Fenster „Seite einrichten“ ist offen.
    pub page_setup_open: bool,
    /// Im Fenster „Seite einrichten“ ist „Eigenes Maß“ gewählt.
    pub ps_custom: bool,
    /// Aktive Fußnote (Fokus in Fußnotentext oder auf einer Marke).
    pub fn_sel: Option<u32>,
    /// Kommentare anzeigen (Kästchen am Rand) und Markup eingefärbt anzeigen.
    pub show_comments: bool,
    pub show_markup: bool,
    /// Autor für neue Kommentare und Antworten (im Browser gemerkt).
    pub comment_author: String,
    /// Änderungen verfolgen (an/aus).
    pub track_changes: bool,
    /// Autor für Versionsmarkierungen (im Browser gemerkt).
    pub track_author: String,
    /// Anzeigeart für Versionsmarkierungen: "all", "final", "original".
    pub track_view: String,
    /// Hervorgehobener Kommentar (Wurzel) und offener Antwort-Entwurf.
    pub cmt_active: Option<u32>,
    pub cmt_reply: Option<u32>,
    pub cmt_reply_draft: String,
    /// Offener Entwurf für einen neuen Kommentar: Ankerbereich und Text.
    pub cmt_new_range: Option<(usize, usize)>,
    pub cmt_draft: String,
}

impl WriterState {
    pub fn load() -> Self {
        let mut doc = dom::storage_get(STORE_WRITER).and_then(|json| Document::from_json(&json).ok()).unwrap_or_else(seed_document);
        if crate::i18n::sync_writer_sample(&mut doc) {
            dom::storage_set(STORE_WRITER, &doc.to_json());
        }
        // Beim ersten Öffnen (noch nichts gespeichert) stehen zwei Beispielzeilen bereit.
        let mut recipients: Vec<Recipient> = dom::storage_get(STORE_RECIPIENTS)
            .and_then(|json| serde_json::from_str::<Vec<Recipient>>(&json).ok())
            .unwrap_or_else(strudel_core::writer::recipient_samples);
        if crate::i18n::sync_recipients_sample(&mut recipients) {
            if let Ok(json) = serde_json::to_string(&recipients) {
                dom::storage_set(STORE_RECIPIENTS, &json);
            }
        }
        Self {
            doc,
            sel: (0, 0),
            pending: FormatPatch::default(),
            pending_at: None,
            tab: "start".to_string(),
            ruler: true,
            zoom: 1.0,
            spellcheck: true,
            spell_open: false,
            spell_idx: 0,
            spell_lang: "Deutsch (Deutschland)".to_string(),
            spell_dict: dom::storage_get(STORE_DICTIONARY).and_then(|j| serde_json::from_str::<Vec<String>>(&j).ok()).unwrap_or_default(),
            spell_errors: Vec::new(),
            spell_ignored_words: Vec::new(),
            spell_ignored_at: Vec::new(),
            spell_word_input: String::new(),
            spell_ctx: None,
            undo: Vec::new(),
            redo: Vec::new(),
            saved_label: "Lokal gespeichert".to_string(),
            stat_pages: Cell::new(1),
            stat_words: Cell::new(0),
            stat_chars: Cell::new(0),
            stat_valid: Cell::new(false),
            skip_restore_once: false,
            find_open: false,
            find_query: String::new(),
            replace_query: String::new(),
            painter: None,
            painter_at: None,
            fit: 1.0,
            img_sel: None,
            crop_drag: None,
            tbl_sel: None,
            tbl_range: None,
            recipients,
            rc_open: false,
            ph_open: false,
            merge_docs: Vec::new(),
            merge_names: Vec::new(),
            merge_idx: 0,
            merge_view: false,
            page_setup_open: false,
            ps_custom: false,
            fn_sel: None,
            show_comments: true,
            show_markup: true,
            comment_author: dom::storage_get(STORE_COMMENT_AUTHOR)
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| "StrudelOffice".to_string()),
            track_changes: false,
            track_author: dom::storage_get(STORE_TRACK_AUTHOR)
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| "StrudelOffice".to_string()),
            track_view: "all".to_string(),
            cmt_active: None,
            cmt_reply: None,
            cmt_reply_draft: String::new(),
            cmt_new_range: None,
            cmt_draft: String::new(),
        }
    }

    /// Re-localize untouched generated content after a language change.
    /// Returns true when the document was replaced.
    pub fn refresh_generated(&mut self) -> bool {
        let recipients_changed = crate::i18n::sync_recipients_sample(&mut self.recipients);
        if recipients_changed && dom::storage_get(STORE_RECIPIENTS).is_some() {
            save_recipients(self);
        }
        let doc_changed = crate::i18n::sync_writer_sample(&mut self.doc);
        if doc_changed {
            self.sel = (0, 0);
            self.pending = FormatPatch::default();
            self.pending_at = None;
            self.undo.clear();
            self.redo.clear();
            self.img_sel = None;
            self.tbl_sel = None;
            self.tbl_range = None;
        }
        if (doc_changed || recipients_changed) && self.merge_view && !self.merge_docs.is_empty() && !self.recipients.is_empty() {
            // Rebuild the finished merge documents in the new language so the
            // merge view stays open with consistent content and default names.
            let template = self.doc.clone();
            self.merge_docs = self.recipients.iter().map(|r| template.fill_merge_fields(r)).collect();
            self.merge_names = self.recipients.iter().map(|r| r.name.trim().to_string()).collect();
            self.merge_idx = self.merge_idx.min(self.merge_docs.len().saturating_sub(1));
        } else if doc_changed {
            self.merge_docs.clear();
            self.merge_names.clear();
            self.merge_idx = 0;
        }
        doc_changed || recipients_changed
    }

    pub fn blank() -> Self {
        let mut st = Self::load();
        st.doc = Document::default();
        st.sel = (0, 0);
        st.pending = FormatPatch::default();
        st.pending_at = None;
        st.find_open = false;
        st.find_query.clear();
        st.replace_query.clear();
        st.painter = None;
        st.painter_at = None;
        st.fit = 1.0;
        st.img_sel = None;
        st.crop_drag = None;
        st.tbl_sel = None;
        st.tbl_range = None;
        st.rc_open = false;
        st.ph_open = false;
        st.merge_docs.clear();
        st.merge_names.clear();
        st.merge_idx = 0;
        st.merge_view = false;
        st.page_setup_open = false;
        st.ps_custom = false;
        st.track_changes = false;
        st.track_view = "all".to_string();
        st.fn_sel = None;
        st.cmt_active = None;
        st.cmt_reply = None;
        st.cmt_reply_draft.clear();
        st.cmt_new_range = None;
        st.cmt_draft.clear();
        st.show_comments = true;
        st.show_markup = true;
        st.spell_open = false;
        st.spell_idx = 0;
        st.spell_errors.clear();
        st.spell_ignored_words.clear();
        st.spell_ignored_at.clear();
        st.spell_word_input.clear();
        st.spell_ctx = None;
        st.undo.clear();
        st.redo.clear();
        st
    }
}

fn find_flat(doc: &Document, needle: &str) -> Option<(usize, usize)> {
    let byte_pos = doc.flat_text().find(needle)?;
    let flat = doc.flat_text();
    let start = flat[..byte_pos].chars().count();
    Some((start, start + needle.chars().count()))
}

pub fn seed_document() -> Document {
    seed_document_in(crate::i18n::current())
}

/// Build the welcome document in `lang` and mark it as generated content.
pub fn seed_document_in(lang: crate::i18n::Language) -> Document {
    let mut doc = Document::default();
    let t = |text: &str| crate::i18n::tr_in(lang, text);
    doc.title = t("Willkommen");
    doc.paragraphs = vec![
        Paragraph {
            runs: vec![Run {
                text: t("Willkommen bei StrudelOffice Writer"),
                font: Some("Calibri Light".into()),
                size: Some(26.0),
                color: Some("#1f3864".into()),
                ..Default::default()
            }],
            style: Some("title".into()),
            ..Default::default()
        },
        Paragraph::new(),
        Paragraph::from_text(&t("Schreiben Sie einfach los – Ihr Dokument wird automatisch in diesem Browser gespeichert. Mit dem Menüband oben formatieren Sie Schrift, Farben, Ausrichtung und Listen.")),
        Paragraph::new(),
        Paragraph { runs: vec![Run::plain(&t("Datei → Speichern lädt das Dokument als Datei herunter."))], list: ListKind::Bullet, ..Default::default() },
        Paragraph { runs: vec![Run::plain(&t("Datei → Öffnen liest eine gespeicherte Datei wieder ein."))], list: ListKind::Bullet, ..Default::default() },
        Paragraph { runs: vec![Run::plain(&t("Formatvorlagen ändern den Stil eines Absatzes mit einem Klick."))], list: ListKind::Bullet, ..Default::default() },
        Paragraph::new(),
        Paragraph {
            runs: vec![Run {
                text: t("Tipp: Markieren Sie ein Wort und klicken Sie auf Fett, Kursiv oder eine Farbe. Bei leerer Auswahl gilt die Formatierung für den nächsten Text, den Sie tippen."),
                italic: true,
                color: Some("#595959".into()),
                ..Default::default()
            }],
            ..Default::default()
        },
    ];
    if let Some((s, e)) = find_flat(&doc, &t("automatisch")) {
        doc.apply_format(s, e, &FormatPatch { bold: Some(true), color: Some(Some("#2b579a".into())), ..Default::default() });
    }
    if let Some((s, e)) = find_flat(&doc, &t("Menüband")) {
        doc.apply_format(s, e, &FormatPatch { underline: Some(true), ..Default::default() });
    }
    doc.normalize();
    doc.i18n_sample = Some(crate::i18n::WRITER_WELCOME_TAG.to_string());
    doc
}

// ---------------------------------------------------------------------------
// HTML rendering
// ---------------------------------------------------------------------------

pub fn font_stack(name: &str) -> String {
    match name {
        "Calibri" => "Calibri, Carlito, 'Segoe UI', sans-serif".into(),
        "Calibri Light" => "'Calibri Light', Calibri, 'Segoe UI Light', 'Segoe UI', sans-serif".into(),
        "Arial" => "Arial, Helvetica, sans-serif".into(),
        "Georgia" => "Georgia, 'Times New Roman', serif".into(),
        "Times New Roman" => "'Times New Roman', Times, serif".into(),
        "Courier New" => "'Courier New', Courier, monospace".into(),
        "Verdana" => "Verdana, Geneva, sans-serif".into(),
        "Segoe UI" => "'Segoe UI', Tahoma, sans-serif".into(),
        "Cambria" => "Cambria, Georgia, serif".into(),
        other => format!("'{}', Calibri, 'Segoe UI', sans-serif", other.replace(['\'', '"', ';', '<', '>'], "")),
    }
}

fn run_style(run: &Run) -> String {
    let mut s = String::new();
    if run.bold {
        s.push_str("font-weight:700;");
    }
    if run.italic {
        s.push_str("font-style:italic;");
    }
    let mut deco = Vec::new();
    if run.underline {
        deco.push("underline");
    }
    if run.strike {
        deco.push("line-through");
    }
    if !deco.is_empty() {
        s.push_str("text-decoration:");
        s.push_str(&deco.join(" "));
        s.push(';');
    }
    if let Some(c) = &run.color {
        if let Some(c) = strudel_core::safety::hex_color(c) {
            s.push_str("color:");
            s.push_str(&c);
            s.push(';');
        }
    }
    if let Some(h) = &run.highlight {
        if let Some(h) = strudel_core::safety::hex_color(h) {
            s.push_str("background-color:");
            s.push_str(&h);
            s.push(';');
        }
    }
    if let Some(f) = &run.font {
        s.push_str("font-family:");
        s.push_str(&font_stack(f));
        s.push(';');
    }
    if let Some(sz) = run.size {
        s.push_str(&format!("font-size:{sz}pt;"));
    }
    s
}

fn sheet_style(doc: &Document, page_index: usize) -> String {
    let (ml, mr) = doc.page.side_margins(page_index);
    format!(
        "width:{}px;min-height:{}px;padding:{}px {}px {}px {}px;font-family:{};font-size:{}pt;",
        doc.page.width,
        doc.page.height,
        doc.page.margin_top,
        mr,
        doc.page.margin_bottom,
        ml,
        font_stack(&doc.font_family),
        doc.font_size
    )
}

fn table_html(t: &Table, ti: usize, editable: bool) -> String {
    let cols = t.cols().max(1);
    let border = t.border_mode();
    let bcls = match border {
        "none" => " b-none",
        "outer" => " b-outer",
        "horizontal" => " b-horiz",
        _ => "",
    };
    let use_thead = t.header && t.repeat_header && t.rows.len() > 1;
    let mut h = format!(
        "<table class=\"w-table{bcls}\" data-table=\"{ti}\" data-header=\"{}\" data-border=\"{border}\" data-repeat=\"{}\"><colgroup>",
        if t.header { "1" } else { "0" },
        if t.repeat_header { "1" } else { "0" }
    );
    for _ in 0..cols {
        h.push_str("<col>");
    }
    h.push_str("</colgroup>");
    if use_thead {
        h.push_str("<thead>");
    } else {
        h.push_str("<tbody>");
    }
    for ri in 0..t.rows.len() {
        if use_thead && ri == 1 {
            h.push_str("</thead><tbody>");
        }
        let header = ri == 0 && t.header;
        let tag = if header || (use_thead && ri == 0) { "th" } else { "td" };
        h.push_str("<tr>");
        let mut ci = 0usize;
        while ci < cols {
            if t.is_covered(ri, ci) {
                ci += 1;
                continue;
            }
            let m = t.merge_at(ri, ci).filter(|m| m.rs > 1 || m.cs > 1);
            let rs = m.map(|m| m.rs.min(t.rows.len() - ri)).unwrap_or(1).max(1);
            let cs = m.map(|m| m.cs.min(cols - ci)).unwrap_or(1).max(1);
            let text = t.cell(ri, ci);
            let ce = if editable { " contenteditable=\"true\"" } else { "" };
            let span = if rs > 1 { format!(" rowspan=\"{rs}\"") } else { String::new() };
            let span = if cs > 1 { format!("{span} colspan=\"{cs}\"") } else { span };
            h.push_str(&format!(
                "<{tag} data-r=\"{ri}\" data-c=\"{ci}\"{span}{ce}>{}</{tag}>",
                dom::esc(text)
            ));
            ci += cs;
        }
        h.push_str("</tr>");
    }
    if use_thead {
        h.push_str("</tbody></table>");
    } else {
        h.push_str("</tbody></table>");
    }
    h
}

/// Markup eines Bildes: Rahmen mit Zuschnitt, Versatz und Umbruch; bei Auswahl Griffe zum Ziehen.
fn image_html(src: &str, run: &Run, pi: usize, ri: usize, is_sel: bool, editable: bool) -> String {
    let w = run.size.unwrap_or(240.0).max(8.0);
    let h_opt = run.image_h.filter(|v| *v > 1.0);
    let crop = run.crop_frac();
    let wrap = run.image_wrap();
    let (dx, dy) = run.image_pos();
    let src_esc = dom::esc(src);
    let mut cls = String::from("w-imgwrap");
    match wrap {
        "squareLeft" => cls.push_str(" wrap-left"),
        "squareRight" => cls.push_str(" wrap-right"),
        "tight" => cls.push_str(" wrap-tight"),
        "behind" => cls.push_str(" wrap-behind"),
        "front" => cls.push_str(" wrap-front"),
        _ => {}
    }
    if is_sel {
        cls.push_str(" sel");
    }
    let (cw, ch) = match h_opt {
        Some(hh) => ((w * (1.0 - crop[0] - crop[2]).max(0.05)).max(4.0), (hh * (1.0 - crop[1] - crop[3]).max(0.05)).max(4.0)),
        None => (w, 0.0),
    };
    let mut st = format!("width:{cw:.1}px;");
    if h_opt.is_some() {
        st.push_str(&format!("height:{ch:.1}px;"));
    }
    if matches!(wrap, "squareLeft" | "squareRight") {
        st.push_str(&format!("margin-left:{}px;margin-top:{}px;", 12.0 + dx, 6.0 + dy));
    } else if wrap == "tight" {
        st.push_str(&format!("margin-left:{}px;margin-top:{}px;", dx, 6.0 + dy));
    } else if wrap == "behind" || wrap == "front" {
        st.push_str(&format!("left:{dx:.1}px;top:{dy:.1}px;"));
    } else if dx.abs() > 0.01 || dy.abs() > 0.01 {
        st.push_str(&format!("position:relative;left:{dx:.1}px;top:{dy:.1}px;"));
    }
    let h_attr = h_opt.map(|v| format!("{v:.1}")).unwrap_or_default();
    let crop_attr = format!("{:.4},{:.4},{:.4},{:.4}", crop[0], crop[1], crop[2], crop[3]);
    let attrs = format!(
        "data-src=\"{s}\" data-w=\"{w:.1}\" data-h=\"{h}\" data-crop=\"{crop}\" data-wrap=\"{wrap}\" data-pos=\"{dx:.1},{dy:.1}\"",
        s = src_esc,
        w = w,
        h = h_attr,
        crop = crop_attr,
        wrap = wrap,
        dx = dx,
        dy = dy
    );
    let mut out = format!("<span class=\"{cls}\" data-action=\"writer:img:sel:{pi}:{ri}\" style=\"{st}\">");
    match h_opt {
        Some(hh) => {
            let img_st = format!("width:{w:.1}px;height:{hh:.1}px;margin-left:{:.1}px;margin-top:{:.1}px;", -crop[0] * w, -crop[1] * hh);
            out.push_str(&format!(
                "<span class=\"w-imgclip\" style=\"width:{cw:.1}px;height:{ch:.1}px;\"><img class=\"w-img\" src=\"{src_esc}\" {attrs} style=\"{img_st}\" alt=\"{alt}\" contenteditable=\"false\" draggable=\"false\"></span>", alt = crate::i18n::tr("Bild")
            ));
            if is_sel && editable {
                for (edge, title) in [
                    ("nw", "Ziehen: oben links zuschneiden"),
                    ("n", "Ziehen: oben zuschneiden"),
                    ("ne", "Ziehen: oben rechts zuschneiden"),
                    ("w", "Ziehen: links zuschneiden"),
                    ("e", "Ziehen: rechts zuschneiden"),
                    ("sw", "Ziehen: unten links zuschneiden"),
                    ("s", "Ziehen: unten zuschneiden"),
                    ("se", "Ziehen: unten rechts zuschneiden"),
                ] {
                    out.push_str(&format!("<span class=\"w-crop-h {edge}\" data-crop=\"{edge}\" title=\"{title}\"></span>", title = crate::i18n::tr(title)));
                }
            }
        }
        None => {
            out.push_str(&format!(
                "<img class=\"w-img\" src=\"{src_esc}\" {attrs} style=\"width:{w:.1}px\" alt=\"{alt}\" contenteditable=\"false\" draggable=\"false\">", alt = crate::i18n::tr("Bild")
            ));
        }
    }
    out.push_str("</span>");
    out
}

fn fmt_rev_attrs(rv: &FormatRev) -> String {
    let mut a = format!(
        " data-fmt-id=\"{}\" data-fmt-author=\"{}\" data-fmt-date=\"{}\"",
        rv.id, dom::esc(&rv.author), dom::esc(&rv.date)
    );
    let o = &rv.old;
    if let Some(v) = o.bold { a.push_str(&format!(" data-fmt-b=\"{}\"", if v { 1 } else { 0 })); }
    if let Some(v) = o.italic { a.push_str(&format!(" data-fmt-i=\"{}\"", if v { 1 } else { 0 })); }
    if let Some(v) = o.underline { a.push_str(&format!(" data-fmt-u=\"{}\"", if v { 1 } else { 0 })); }
    if let Some(v) = o.strike { a.push_str(&format!(" data-fmt-s=\"{}\"", if v { 1 } else { 0 })); }
    if let Some(v) = &o.color { a.push_str(&format!(" data-fmt-c=\"{}\"", dom::esc(v.as_deref().unwrap_or("")))); }
    if let Some(v) = &o.font { a.push_str(&format!(" data-fmt-f=\"{}\"", dom::esc(v.as_deref().unwrap_or("")))); }
    if let Some(v) = o.size { a.push_str(&format!(" data-fmt-sz=\"{}\"", v.map(|x| x.to_string()).unwrap_or_default())); }
    if let Some(v) = &o.highlight { a.push_str(&format!(" data-fmt-h=\"{}\"", dom::esc(v.as_deref().unwrap_or("")))); }
    a
}

fn paragraph_html(doc: &Document, markers: &[Option<String>], i: usize, img_sel: Option<(usize, usize)>, editable: bool, track_view: &str) -> String {
    let p = &doc.paragraphs[i];
    // Originalansicht: alte Ausrichtung/Formatvorlage des Absatzes.
    let align_eff = if track_view == "original" { p.format_rev.as_ref().and_then(|f| f.old.align).unwrap_or(p.align) } else { p.align };
    let mut style = format!("text-align:{};", align_eff.as_str());
    if p.indent > 0 {
        style.push_str(&format!("margin-left:{}px;", p.indent as f32 * 28.0));
    }
    if let Some(c) = &p.border {
        // Absatzrahmen (aus dem Import oder Export).
        if let Some(c) = strudel_core::safety::hex_color(c) {
            style.push_str(&format!("border:1.5px solid {};padding:6px 8px;", c));
        }
    }
    let mut class = "w-p".to_string();
    let mut marker_attr = String::new();
    if let Some(m) = markers.get(i).and_then(|m| m.as_ref()) {
        class.push_str(" w-li");
        style.push_str("padding-left:26px;");
        marker_attr = format!(" data-marker=\"{}\"", dom::esc(m));
    }
    let mut extra = String::new();
    if p.break_before {
        extra.push_str(" data-break=\"1\"");
    }
    if let Some(sid) = &p.style {
        if sid == "toc" {
            class.push_str(" w-toc");
        }
        extra.push_str(&format!(" data-style=\"{}\"", dom::esc(sid)));
    }
    if let Some(fr) = &p.format_rev {
        extra.push_str(&format!(
            " data-pfmt-id=\"{}\" data-pfmt-author=\"{}\" data-pfmt-date=\"{}\"",
            fr.id, dom::esc(&fr.author), dom::esc(&fr.date)
        ));
        if let Some(a) = fr.old.align {
            extra.push_str(&format!(" data-pfmt-align=\"{}\"", a.as_str()));
        }
        if let Some(st) = &fr.old.style {
            extra.push_str(&format!(" data-pfmt-style=\"{}\"", dom::esc(st.as_deref().unwrap_or(""))));
        }
    }
    if let Some(mr) = &p.mark_rev {
        extra.push_str(&format!(
            " data-mark-kind=\"{}\" data-mark-id=\"{}\" data-mark-author=\"{}\" data-mark-date=\"{}\"",
            if mr.kind == RevKind::Ins { "ins" } else { "del" },
            mr.id, dom::esc(&mr.author), dom::esc(&mr.date)
        ));
    }
    // Absatz mit nur verankerten Bildern: keine Zeilenhöhe, damit der Text der
    // Folgeabsätze neben dem Bild beginnt.
    let float_only = !p.runs.is_empty()
        && p.runs.iter().all(|r| {
            r.image.is_some() && r.text.is_empty() && matches!(r.image_wrap(), "squareLeft" | "squareRight" | "tight")
        });
    if float_only {
        class.push_str(" w-float-only");
    }
    // Verzeichnis-Eintrag: Link zur Überschrift, Füllpunkte und Seitenzahl.
    if p.style.as_deref() == Some("toc") {
        if let Some(level) = p.toc_level {
            let target = p.toc_target.unwrap_or(0);
            let page = p.toc_page.unwrap_or(1);
            let text = dom::esc(&p.text());
            let toc_style = format!("text-align:left;margin-left:{:.0}px;", p.indent as f32 * 28.0);
            let meta = if editable {
                format!(" data-toc-level=\"{level}\" data-toc-target=\"{target}\" data-toc-page=\"{page}\" data-toc-text=\"{}\"", dom::esc(&p.text()))
            } else {
                String::new()
            };
            let link_action = if editable { format!(" data-action=\"writer:toc-jump:{target}\" role=\"link\" tabindex=\"0\"") } else { String::new() };
            return format!(
                "<p class=\"w-p w-toc w-toc-entry\" data-style=\"toc\"{meta} style=\"{toc_style}\" contenteditable=\"false\"><a class=\"w-toc-link\"{link_action}><span class=\"w-toc-text\">{text}</span><span class=\"w-toc-dots\"></span><span class=\"w-toc-page\">{page}</span></a></p>"
            );
        }
    }
    let flat_len = p.text().chars().count();
    let mut out = format!("<p class=\"{class}\"{marker_attr}{extra} data-pi=\"{i}\" data-len=\"{flat_len}\" style=\"{style}\">");
    let mut has_content = false;
    for (ri, run) in p.runs.iter().enumerate() {
        if let Some(id) = run.footnote {
            has_content = true;
            let n = doc.footnote_number(id).unwrap_or(0);
            let fn_title = dom::esc(&crate::i18n::tr(&format!("Fußnote {n}")));
            out.push_str(&format!(
                "<sup class=\"w-fnref\" contenteditable=\"false\" data-fn=\"{id}\" title=\"{fn_title}\">{n}</sup>"
            ));
            continue;
        }
        if let Some(src) = &run.image {
            has_content = true;
            out.push_str(&image_html(src, run, i, ri, img_sel == Some((i, ri)), editable));
            continue;
        }
        if run.text.is_empty() {
            // Punkt-Anker: leere Auswahl als unsichtbare Marke an der Cursorstelle.
            if editable && !run.comments.is_empty() {
                let ids = run.comments.iter().map(|c| c.to_string()).collect::<Vec<_>>().join(" ");
                out.push_str(&format!("<span class=\"w-cmt-point\" contenteditable=\"false\" data-comments=\"{}\"></span>", ids));
            }
            continue;
        }
        // Versionsmarkierungen: in "final"/"original" bleiben ausgeblendete
        // Läufe im DOM (nur unsichtbar), damit die Aufzeichnung sie nicht verliert.
        has_content = true;
        let eff_run = if track_view == "original" { run.with_old_format() } else { run.clone() };
        let mut rev_class = String::new();
        let mut rev_attrs = String::new();
        if let Some(fr) = &run.format_rev {
            rev_attrs.push_str(&fmt_rev_attrs(fr));
        }
        if let Some(rv) = &run.revision {
            match (track_view, rv.kind) {
                ("all", strudel_core::writer::RevKind::Ins) => rev_class = "w-ins".to_string(),
                ("all", strudel_core::writer::RevKind::Del) => rev_class = "w-del".to_string(),
                ("final", strudel_core::writer::RevKind::Del) => rev_class = "w-rev-hidden".to_string(),
                ("original", strudel_core::writer::RevKind::Ins) => rev_class = "w-rev-hidden".to_string(),
                _ => {}
            }
            rev_attrs = format!(
                " data-rev-kind=\"{}\" data-rev-id=\"{}\" data-rev-author=\"{}\" data-rev-date=\"{}\"",
                if rv.kind == strudel_core::writer::RevKind::Ins { "ins" } else { "del" },
                rv.id,
                dom::esc(&rv.author),
                dom::esc(&rv.date)
            );
        }
        if editable && !run.comments.is_empty() {
            let ids = run.comments.iter().map(|c| c.to_string()).collect::<Vec<_>>().join(" ");
            out.push_str(&format!(
                "<span class=\"w-cmt-mark {rev_class}\" data-comments=\"{}\"{rev_attrs} style=\"{}\">{}</span>",
                ids,
                run_style(&eff_run),
                dom::esc(&run.text)
            ));
        } else {
            if rev_class.is_empty() {
                out.push_str(&format!("<span{rev_attrs} style=\"{}\">{}</span>", run_style(&eff_run), dom::esc(&run.text)));
            } else {
                out.push_str(&format!("<span class=\"{rev_class}\"{rev_attrs} style=\"{}\">{}</span>", run_style(&eff_run), dom::esc(&run.text)));
            }
        }
    }
    if !has_content {
        out.push_str("<br>");
    }
    if track_view == "all" {
        let mut notes: Vec<String> = Vec::new();
        let mut seen_ids: Vec<u32> = Vec::new();
        for run in &p.runs {
            if let Some(fr) = &run.format_rev {
                if !seen_ids.contains(&fr.id) {
                    seen_ids.push(fr.id);
                    for l in format_rev_labels(run, &doc.font_family, doc.font_size) {
                        if !notes.contains(&l) {
                            notes.push(l);
                        }
                    }
                }
            }
        }
        for l in para_format_labels(p) {
            if !notes.contains(&l) {
                notes.push(l);
            }
        }
        if let Some(mr) = &p.mark_rev {
            notes.push(if mr.kind == RevKind::Ins { "¶ Absatz eingefügt".to_string() } else { "¶ Absatz gelöscht".to_string() });
        }
        if !notes.is_empty() {
            let mut t = String::new();
            for (k, l) in notes.iter().enumerate() {
                if k > 0 { t.push_str(" · "); }
                t.push_str(&crate::i18n::tr(l));
            }
            out.push_str(&format!("<span class=\"w-rev-note\" contenteditable=\"false\">{}</span>", dom::esc(&t)));
        }
    }
    out.push_str("</p>");
    out
}

/// Render the whole document as pages. `editable` makes table cells editable.
pub fn pages_html(doc: &Document, editable: bool, track_view: &str) -> String {
    pages_html_sel(doc, editable, None, track_view)
}

/// Seiten mit hervorgehobenem Bild (Kontextregister „Bild“).
pub fn pages_html_sel(doc: &Document, editable: bool, img_sel: Option<(usize, usize)>, track_view: &str) -> String {
    let markers = doc.list_markers();
    let pages = doc.paginate();
    let total = pages.len().max(1);
    let mut html = String::with_capacity(doc.total_chars() * 3 + 256);
    let ed = if editable { " contenteditable=\"false\"" } else { "" };
    for (pi, page) in pages.iter().enumerate() {
        let class = if page.auto { "w-sheet w-auto" } else { "w-sheet" };
        let (ml, mr) = doc.page.side_margins(pi);
        html.push_str(&format!(
            "<div class=\"{class}\" data-page=\"{}\" data-auto=\"{}\" style=\"{}\">",
            pi + 1,
            if page.auto { 1 } else { 0 },
            sheet_style(doc, pi)
        ));
        if editable {
            // Ränder als Fläche sichtbar machen; der Rahmen umschließt den Satzspiegel.
            html.push_str(&format!(
                "<div class=\"w-mguides\" contenteditable=\"false\"><div class=\"w-mg\" style=\"left:0;top:0;right:0;height:{:.1}px\"></div><div class=\"w-mg\" style=\"left:0;bottom:0;right:0;height:{:.1}px\"></div><div class=\"w-mg\" style=\"left:0;top:0;bottom:0;width:{:.1}px\"></div><div class=\"w-mg\" style=\"right:0;top:0;bottom:0;width:{:.1}px\"></div><div class=\"w-mg-frame\" style=\"left:{:.1}px;right:{:.1}px;top:{:.1}px;bottom:{:.1}px\"></div></div>",
                doc.page.margin_top, doc.page.margin_bottom, ml, mr, ml, mr, doc.page.margin_top, doc.page.margin_bottom
            ));
        }
        let hdr_style = format!(
            "left:{:.1}px;right:{:.1}px;top:{:.1}px",
            ml, mr, doc.page.header_dist
        );
        let ftr_style = format!(
            "left:{:.1}px;right:{:.1}px;bottom:{:.1}px",
            ml, mr, doc.page.footer_dist
        );
        if !doc.header.trim().is_empty() {
            html.push_str(&format!("<div class=\"w-hdr\"{ed} style=\"{hdr_style}\">{}</div>", dom::esc(&doc.header)));
        }
        let mut body = String::new();
        for &idx in &page.paragraphs {
            body.push_str(&paragraph_html(doc, &markers, idx, img_sel, editable, track_view));
            for (ti, t) in doc.tables_after(idx) {
                body.push_str(&table_html(t, ti, editable));
            }
        }
        let cols_css = if doc.columns > 1 {
            format!("column-count:{};column-gap:36px;column-rule:1px solid #d9d7d5;", doc.columns.clamp(1, 4))
        } else {
            String::new()
        };
        let cols_cls = if doc.columns > 1 { " w-cols" } else { "" };
        let fn_reserve = if page.footnotes.is_empty() { 0.0 } else { doc.footnote_area_height(&page.footnotes) };
        html.push_str(&format!(
            "<div class=\"w-body{cols_cls}\" style=\"min-height:{:.0}px;{cols_css}\">{}</div>",
            (doc.usable_height() - fn_reserve - 2.0).max(60.0),
            body
        ));
        // Fußnotenbereich am Seitenende: nur Noten, deren Verweis auf dieser Seite steht.
        if !page.footnotes.is_empty() {
            html.push_str("<div class=\"w-fn-area\" data-page-fn=\"1\"><div class=\"w-fn-sep\"></div>");
            for &id in &page.footnotes {
                if let Some(f) = doc.footnote(id) {
                    let n = doc.footnote_number(id).unwrap_or(0);
                    let ce = if editable { " contenteditable=\"true\"" } else { "" };
                    html.push_str(&format!(
                        "<div class=\"w-fn\" data-fn-id=\"{id}\"><sup class=\"w-fn-num\">{n}</sup><span class=\"w-fn-text\"{ce} data-fn=\"{id}\">{}</span></div>",
                        dom::esc(&f.text)
                    ));
                }
            }
            html.push_str("</div>");
        }
        // Textfelder und Formen an fester Stelle: auf der ersten Seite anzeigen.
        if pi == 0 {
            for tb in &doc.textboxes {
                let mut st = format!(
                    "left:{}px;top:{}px;width:{}px;height:{}px;",
                    tb.x, tb.y, tb.w.max(20.0), tb.h.max(16.0)
                );
                if let Some(c) = &tb.border {
                    if let Some(c) = strudel_core::safety::hex_color(c) {
                        st.push_str(&format!("border:1.5px solid {};", c));
                    }
                }
                if let Some(c) = &tb.fill {
                    if let Some(c) = strudel_core::safety::hex_color(c) {
                        st.push_str(&format!("background:{};", c));
                    }
                }
                let lines = tb.text.split('\n').map(|l| dom::esc(l)).collect::<Vec<_>>().join("<br>");
                let tb_title = dom::esc(&crate::i18n::tr("Textfeld (an fester Stelle)"));
                html.push_str(&format!(
                    "<div class=\"w-tbox\" contenteditable=\"false\" title=\"{tb_title}\" style=\"{st}\">{lines}</div>"
                ));
            }
            for sh in &doc.shapes {
                let mut st = format!(
                    "left:{}px;top:{}px;width:{}px;height:{}px;",
                    sh.x, sh.y, sh.w.max(4.0), sh.h.max(4.0)
                );
                let line = if sh.line.trim().is_empty() { "#2b579a".to_string() } else { strudel_core::safety::hex_color(&sh.line).unwrap_or_else(|| "#2b579a".to_string()) };
                let fill = strudel_core::safety::hex_color(&sh.fill).unwrap_or_default();
                match sh.kind.as_str() {
                    "line" | "arrow" => {
                        st.push_str(&format!("border-top:2px solid {};height:0;", line));
                    }
                    "ellipse" => {
                        if !fill.is_empty() {
                            st.push_str(&format!("background:{};", fill));
                        }
                        st.push_str(&format!("border:1.5px solid {};border-radius:50%;", line));
                    }
                    _ => {
                        if !fill.is_empty() {
                            st.push_str(&format!("background:{};", fill));
                        }
                        st.push_str(&format!("border:1.5px solid {};", line));
                    }
                }
                html.push_str(&format!("<div class=\"w-shape\" contenteditable=\"false\" style=\"{st}\"></div>"));
            }
        }
        if !doc.footer.trim().is_empty() || doc.page_numbers {
            let pg = if doc.page_numbers { crate::i18n::tr(&format!("Seite {} von {}", pi + 1, total)) } else { String::new() };
            html.push_str(&format!(
                "<div class=\"w-ftr\"{ed} style=\"{ftr_style}\"><span class=\"w-ftr-text\">{}</span><span class=\"w-pg\">{pg}</span></div>",
                dom::esc(&doc.footer)
            ));
        }
        html.push_str("</div>");
    }
    html
}

pub fn page_inner_html(doc: &Document) -> String {
    pages_html(doc, true, "all")
}

/// Seiteninhalt für die Bearbeitung mit markiertem Bild.
pub fn page_inner_html_sel(doc: &Document, img_sel: Option<(usize, usize)>) -> String {
    pages_html_sel(doc, true, img_sel, "all")
}

/// Static pages for the print preview / PDF export.
pub fn print_pages(doc: &Document) -> String {
    pages_html(doc, false, "final")
}

// ---------------------------------------------------------------------------
// Kommentare (Randnotizen): Anzeige, Layout, Aktionen
// ---------------------------------------------------------------------------

fn now_iso() -> String {
    js_sys::Date::new_0().to_iso_string().as_string().unwrap_or_default()
}

fn comment_author_of(st: &WriterState) -> String {
    let a = st.comment_author.trim();
    if a.is_empty() { "StrudelOffice".to_string() } else { a.to_string() }
}

fn comment_date_label(date: &str) -> String {
    let t = date.trim();
    if t.len() >= 16 {
        format!("{} {}", &t[..10], &t[11..16])
    } else {
        t.to_string()
    }
}

fn text_lines_html(text: &str) -> String {
    text.split('\n').map(dom::esc).collect::<Vec<_>>().join("<br>")
}

fn comment_root_of(doc: &Document, id: u32) -> Option<u32> {
    doc.comment(id).map(|c| c.parent.unwrap_or(id))
}

/// Kommentar, dessen Anker die Auswahl berührt (für „Kommentar löschen“ ohne aktives Kästchen).
fn comment_at_selection(doc: &Document, sel: (usize, usize)) -> Option<u32> {
    for id in doc.comment_roots() {
        let mut flat = 0usize;
        for p in &doc.paragraphs {
            for r in &p.runs {
                let len = r.char_len();
                if r.comments.contains(&id) {
                    if sel.0 == sel.1 {
                        if sel.0 >= flat && sel.0 <= flat + len {
                            return Some(id);
                        }
                    } else if sel.0 < flat + len && sel.1 > flat {
                        return Some(id);
                    }
                }
                flat += len;
            }
            flat += 1;
        }
    }
    None
}

fn comments_panel_inner(st: &WriterState) -> String {
    let mut html = String::new();
    let mut any = false;
    if let Some((s, e)) = st.cmt_new_range {
        any = true;
        let where_txt = if s == e { "An der Cursorstelle" } else { "Zur markierten Stelle" };
        html.push_str(&format!(
            r##"<div class="w-cmt-card w-cmt-new" id="w-cmt-new" data-cmt="new">
  <div class="w-cmt-head"><span class="w-cmt-num">{neu}</span><span class="w-cmt-author" data-i18n="off">{author}</span><span class="w-cmt-date">{where_txt}</span></div>
  <textarea id="w-cmt-draft" class="w-cmt-input" data-field="w-cmt-draft" rows="3" placeholder="Kommentartext …" aria-label="Kommentartext">{draft}</textarea>
  <div class="w-cmt-actions"><button class="w-cmt-btn primary keep-focus" data-action="writer:comment-save">Speichern</button><button class="w-cmt-btn keep-focus" data-action="writer:comment-cancel">Abbrechen</button></div>
</div>"##,
            author = dom::esc(&comment_author_of(st)),
            where_txt = where_txt,
            draft = dom::esc(&st.cmt_draft),
            neu = crate::i18n::tr("neu"),
        ));
    }
    for id in st.doc.comment_roots() {
        let Some(c) = st.doc.comment(id) else { continue };
        any = true;
        let num = st.doc.comment_number(id).unwrap_or(0);
        let active = if st.cmt_active == Some(id) { " active" } else { "" };
        let done = if c.done { " done" } else { "" };
        html.push_str(&format!(
            r##"<div class="w-cmt-card{active}{done}" id="w-cmt-card-{id}" data-cmt="{id}">
  <div class="w-cmt-head"><span class="w-cmt-num">{num}</span><span class="w-cmt-author" data-i18n="off">{author}</span><span class="w-cmt-date">{date}</span><button class="w-cmt-x keep-focus" data-action="writer:comment-del:{id}" title="Kommentar löschen" aria-label="Kommentar {num} löschen">×</button></div>
  <div class="w-cmt-text" data-i18n="off">{text}</div>"##,
            active = active,
            done = done,
            id = id,
            num = num,
            author = dom::esc(&c.author),
            date = dom::esc(&comment_date_label(&c.date)),
            text = text_lines_html(&c.text),
        ));
        for r in st.doc.comments.iter().filter(|x| x.parent == Some(id)) {
            html.push_str(&format!(
                r##"<div class="w-cmt-reply"><div class="w-cmt-rhead"><b data-i18n="off">{author}</b><span class="w-cmt-date">{date}</span></div><div class="w-cmt-rtext" data-i18n="off">{text}</div></div>"##,
                author = dom::esc(&r.author),
                date = dom::esc(&comment_date_label(&r.date)),
                text = text_lines_html(&r.text),
            ));
        }
        html.push_str(&format!(
            r##"<div class="w-cmt-actions">
    <button class="w-cmt-btn keep-focus" data-action="writer:comment-done:{id}">{done_lbl}</button>
    <button class="w-cmt-btn keep-focus" data-action="writer:comment-reply-open:{id}">Antworten</button>
    <button class="w-cmt-btn keep-focus" data-action="writer:comment-jump:{id}">Zur Stelle</button>
  </div>"##,
            id = id,
            done_lbl = if c.done { "Wieder öffnen" } else { "Erledigt" },
        ));
        if st.cmt_reply == Some(id) {
            html.push_str(&format!(
                r##"<div class="w-cmt-replybox"><textarea id="w-cmt-reply-input" class="w-cmt-input" data-field="w-cmt-reply" rows="2" placeholder="Antwort schreiben …" aria-label="Antworttext">{draft}</textarea><div class="w-cmt-actions"><button class="w-cmt-btn primary keep-focus" data-action="writer:comment-reply-save">Antwort speichern</button><button class="w-cmt-btn keep-focus" data-action="writer:comment-reply-cancel">Abbrechen</button></div></div>"##,
                draft = dom::esc(&st.cmt_reply_draft),
            ));
        }
        html.push_str("</div>");
    }
    if !any {
        html.push_str("<div class=\"w-cmt-empty\">Noch keine Kommentare. Markieren Sie Text oder setzen Sie den Cursor und wählen Sie „Überprüfen → Neuer Kommentar“.</div>");
    }
    html
}

fn comments_panel_html(st: &WriterState) -> String {
    format!("<aside id=\"w-comments\" class=\"w-comments\" aria-label=\"Kommentare\">{}</aside>", comments_panel_inner(st))
}

/// Aktualisiert Kästchen und Verbindungslinien, ohne die Seite neu zu zeichnen.
pub fn sync_comment_view(app: &mut App) {
    {
        let st = &mut app.writer;
        if let Some(id) = st.cmt_active {
            if st.doc.comment(id).is_none() {
                st.cmt_active = None;
            }
        }
        if let Some(id) = st.cmt_reply {
            if st.doc.comment(id).is_none() {
                st.cmt_reply = None;
                st.cmt_reply_draft.clear();
            }
        }
        if let Some((s, e)) = st.cmt_new_range {
            let total = st.doc.total_chars();
            if s > total || e > total {
                let s = s.min(total);
                st.cmt_new_range = Some((s, e.min(total).max(s)));
            }
        }
    }
    if let Some(aside) = dom::el_by_id::<Element>("w-comments") {
        aside.set_inner_html(&comments_panel_inner(&app.writer));
        crate::i18n::localize_element(&aside);
    }
    layout_comments(&app.writer);
}

/// Setzt Kästchen und Linien: breit am rechten Rand mit Kollisionsstapelung,
/// schmal als Liste unter der Seite (ohne Überlappung).
fn layout_comments(st: &WriterState) {
    let Some(work) = dom::qs("#w-work") else { return };
    let Some(aside) = dom::el_by_id::<HtmlElement>("w-comments") else { return };
    let win_w = dom::win().inner_width().ok().and_then(|v| v.as_f64()).unwrap_or(1280.0);
    let narrow = win_w <= COMMENT_NARROW_PX;
    let cls = work.class_list();
    let _ = if narrow { cls.add_1("narrow") } else { cls.remove_1("narrow") };
    let _ = if st.show_comments { cls.remove_1("comments-off") } else { cls.add_1("comments-off") };
    let _ = if st.show_markup { cls.remove_1("no-markup") } else { cls.add_1("no-markup") };
    let svg = dom::el_by_id::<Element>("w-cmt-svg");
    let cards: Vec<Element> = aside
        .query_selector_all(".w-cmt-card")
        .map(|list| (0..list.length()).filter_map(|i| list.item(i)).filter_map(|n| n.dyn_into::<Element>().ok()).collect())
        .unwrap_or_default();
    // Ohne Kommentarkarten ist keine Messung der großen Seite nötig; das spart
    // beim Öffnen großer Dokumente einen vollständigen Layoutdurchlauf.
    if cards.is_empty() && st.cmt_new_range.is_none() && st.cmt_active.is_none() && !narrow && st.show_comments {
        if let Some(s) = &svg {
            if s.child_nodes().length() > 0 {
                s.set_inner_html("");
            }
        }
        let _ = aside.remove_attribute("style");
        return;
    }
    if narrow || !st.show_comments {
        for c in &cards {
            let _ = c.remove_attribute("style");
        }
        if let Some(s) = &svg {
            s.set_inner_html("");
        }
        if narrow {
            let _ = aside.remove_attribute("style");
        }
        return;
    }
    let work_rect = work.get_bounding_client_rect();
    let aside_rect = aside.get_bounding_client_rect();
    struct Slot {
        id: Option<u32>,
        desired: f64,
        height: f64,
        top: f64,
        el: Element,
    }
    let mut slots: Vec<Slot> = Vec::new();
    for c in cards {
        let key = c.get_attribute("data-cmt").unwrap_or_default();
        let id = key.parse::<u32>().ok();
        // Kästchen zuerst messen (feste Breite aus CSS, absolut positioniert).
        let _ = c.set_attribute("style", "top:0px;left:0px;");
        let height = c.dyn_ref::<HtmlElement>().map(|h| h.offset_height() as f64).unwrap_or(90.0).max(20.0);
        let desired = if let Some(id) = id {
            dom::qs(&format!("#w-page [data-comments~=\"{id}\"]"))
                .map(|a| (a.get_bounding_client_rect().top() - aside_rect.top()).max(0.0))
                .unwrap_or(0.0)
        } else {
            0.0
        };
        slots.push(Slot { id, desired, height, top: 0.0, el: c });
    }
    slots.sort_by(|a, b| a.desired.partial_cmp(&b.desired).unwrap_or(std::cmp::Ordering::Equal));
    let mut prev_bottom: Option<f64> = None;
    let mut max_bottom = 0.0f64;
    for s in slots.iter_mut() {
        let mut top = s.desired.max(0.0);
        if let Some(pb) = prev_bottom {
            top = top.max(pb + 8.0);
        }
        s.top = top;
        let _ = s.el.set_attribute("style", &format!("top:{top:.1}px;left:0px;"));
        prev_bottom = Some(top + s.height);
        max_bottom = max_bottom.max(top + s.height);
    }
    let page_h = dom::qs(".w-page-wrap").map(|p| p.get_bounding_client_rect().height()).unwrap_or(0.0);
    let aside_h = page_h.max(max_bottom + 16.0).max(40.0);
    let _ = aside.set_attribute("style", &format!("height:{aside_h:.0}px;"));
    if let Some(svg) = svg {
        let mut paths = String::new();
        for s in &slots {
            let Some(id) = s.id else { continue };
            let Some(anchor) = dom::qs(&format!("#w-page [data-comments~=\"{id}\"]")) else { continue };
            let ar = anchor.get_bounding_client_rect();
            let x1 = ar.right() - work_rect.left();
            let y1 = ar.top() + ar.height() / 2.0 - work_rect.top();
            let x2 = aside_rect.left() - work_rect.left();
            let y2 = aside_rect.top() - work_rect.top() + s.top + 14.0;
            let mid = (x1 + x2) / 2.0;
            let active = st.cmt_active == Some(id);
            let stroke = if active { "#2b579a" } else { "#c9a227" };
            let sw = if active { 2.0 } else { 1.2 };
            paths.push_str(&format!(
                "<path d=\"M{x1:.1} {y1:.1} H{mid:.1} V{y2:.1} H{x2:.1}\" fill=\"none\" stroke=\"{stroke}\" stroke-width=\"{sw}\" opacity=\"{}\"/><circle cx=\"{x1:.1}\" cy=\"{y1:.1}\" r=\"{}\" fill=\"{stroke}\"/>" ,
                if active { 1.0 } else { 0.75 },
                if active { 3.2 } else { 2.2 },
            ));
        }
        svg.set_inner_html(&paths);
    }
}

fn comment_new(app: &mut App) {
    let total = app.writer.doc.total_chars();
    let (s, e) = app.writer.sel;
    let s = s.min(total);
    let e = e.min(total).max(s);
    let st = &mut app.writer;
    st.cmt_new_range = Some((s, e));
    st.cmt_draft.clear();
    st.cmt_reply = None;
    st.cmt_reply_draft.clear();
    st.show_comments = true;
    refresh_chrome(app);
    sync_comment_view(app);
    dom::focus_id("w-cmt-draft");
}

fn comment_save(app: &mut App) {
    let Some((s, e)) = app.writer.cmt_new_range else { return };
    let text = app.writer.cmt_draft.trim().to_string();
    if text.is_empty() {
        dom::toast("Bitte zuerst den Kommentartext eingeben.");
        dom::focus_id("w-cmt-draft");
        return;
    }
    let author = comment_author_of(&app.writer);
    let date = now_iso();
    push_undo(app);
    let id = app.writer.doc.add_comment(s, e, &author, &date, &text);
    let st = &mut app.writer;
    st.cmt_new_range = None;
    st.cmt_draft.clear();
    st.cmt_active = Some(id);
    st.cmt_reply = None;
    st.cmt_reply_draft.clear();
    st.saved_label = "Ungespeicherte Änderung".into();
    autosave(app);
    let sel = app.writer.sel;
    render_page(app, sel);
    refresh_chrome(app);
    let n = app.writer.doc.comment_number(id).unwrap_or(0);
    dom::toast(&format!("Kommentar {n} angelegt (Strg+Z macht es rückgängig)."));
}

fn comment_cancel(app: &mut App) {
    let st = &mut app.writer;
    st.cmt_new_range = None;
    st.cmt_draft.clear();
    refresh_chrome(app);
    sync_comment_view(app);
}

fn comment_delete(app: &mut App, id: Option<u32>) {
    let sel = app.writer.sel;
    let id = id
        .or(app.writer.cmt_active)
        .or_else(|| comment_at_selection(&app.writer.doc, sel));
    let Some(id) = id else {
        dom::toast("Kein Kommentar markiert. Bitte ein Kommentarkästchen oder eine Markierung im Text anklicken.");
        return;
    };
    if app.writer.doc.comment(id).is_none() {
        dom::toast("Der Kommentar wurde nicht gefunden.");
        return;
    }
    push_undo(app);
    if !app.writer.doc.remove_comment(id) {
        app.writer.undo.pop();
        return;
    }
    let st = &mut app.writer;
    if st.cmt_reply == Some(id) || st.cmt_reply.map(|r| st.doc.comment(r).is_none()).unwrap_or(false) {
        st.cmt_reply = None;
        st.cmt_reply_draft.clear();
    }
    st.saved_label = "Ungespeicherte Änderung".into();
    autosave(app);
    let sel = app.writer.sel;
    render_page(app, sel);
    refresh_chrome(app);
    dom::toast("Kommentar gelöscht (Strg+Z macht es rückgängig).");
}

fn comment_done(app: &mut App, id: u32) {
    let Some(c) = app.writer.doc.comment(id).cloned() else { return };
    let next = !c.done;
    push_undo(app);
    if !app.writer.doc.set_comment_done(id, next) {
        app.writer.undo.pop();
        return;
    }
    app.writer.saved_label = "Ungespeicherte Änderung".into();
    autosave(app);
    let sel = app.writer.sel;
    render_page(app, sel);
    dom::toast(if next { "Kommentar als erledigt markiert (Strg+Z macht es rückgängig)." } else { "Kommentar wieder geöffnet (Strg+Z macht es rückgängig)." });
}

fn comment_reply_open(app: &mut App, id: u32) {
    let Some(root) = comment_root_of(&app.writer.doc, id) else { return };
    let st = &mut app.writer;
    st.cmt_active = Some(root);
    st.cmt_reply = Some(root);
    st.cmt_reply_draft.clear();
    st.show_comments = true;
    refresh_chrome(app);
    sync_comment_view(app);
    dom::focus_id("w-cmt-reply-input");
}

fn comment_reply_save(app: &mut App) {
    let Some(parent) = app.writer.cmt_reply else { return };
    let text = app.writer.cmt_reply_draft.trim().to_string();
    if text.is_empty() {
        dom::toast("Bitte zuerst den Antworttext eingeben.");
        dom::focus_id("w-cmt-reply-input");
        return;
    }
    let author = comment_author_of(&app.writer);
    let date = now_iso();
    push_undo(app);
    if app.writer.doc.add_comment_reply(parent, &author, &date, &text).is_none() {
        app.writer.undo.pop();
        return;
    }
    let st = &mut app.writer;
    st.cmt_reply = None;
    st.cmt_reply_draft.clear();
    st.cmt_active = Some(parent);
    st.saved_label = "Ungespeicherte Änderung".into();
    autosave(app);
    let sel = app.writer.sel;
    render_page(app, sel);
    refresh_chrome(app);
    dom::toast("Antwort gespeichert (Strg+Z macht es rückgängig).");
}

fn comment_reply_cancel(app: &mut App) {
    let st = &mut app.writer;
    st.cmt_reply = None;
    st.cmt_reply_draft.clear();
    sync_comment_view(app);
}

fn comment_select(app: &mut App, id: u32) {
    let Some(root) = comment_root_of(&app.writer.doc, id) else { return };
    if app.writer.cmt_active != Some(root) {
        app.writer.cmt_active = Some(root);
        sync_comment_view(app);
    }
}

fn comment_jump(app: &mut App, id: u32) {
    let Some(root) = comment_root_of(&app.writer.doc, id) else { return };
    app.writer.cmt_active = Some(root);
    app.writer.show_comments = true;
    refresh_chrome(app);
    sync_comment_view(app);
    if let Some(el) = dom::qs(&format!("#w-page [data-comments~=\"{root}\"]")) {
        el.scroll_into_view();
    }
}

pub fn on_comment_input(app: &mut App, field: &str, value: &str) {
    match field {
        "w-cmt-draft" => app.writer.cmt_draft = value.to_string(),
        "w-cmt-reply" => app.writer.cmt_reply_draft = value.to_string(),
        "w-cmt-author" => {
            let a = value.trim();
            let a = if a.is_empty() { "StrudelOffice" } else { a };
            app.writer.comment_author = a.to_string();
            dom::storage_set(STORE_COMMENT_AUTHOR, a);
        }
        "w-track-author" => {
            let a = value.trim();
            let a = if a.is_empty() { "StrudelOffice" } else { a };
            app.writer.track_author = a.to_string();
            dom::storage_set(STORE_TRACK_AUTHOR, a);
        }
        _ => {}
    }
}

fn ribbon_panel(st: &WriterState) -> String {
    match st.tab.as_str() {
        "start" => start_panel(st),
        "insert" => insert_panel(),
        "draw" => draw_panel(st),
        "layout" => layout_panel(st),
        "references" => references_panel(st),
        "move" => move_panel(st),
        "review" => review_panel(st),
        "sendungen" => sendungen_panel(st),
        "view" => view_panel(st),
        "help" => help_panel(),
        "pic" => pic_panel(st),
        "table" => table_panel(st),
        _ => String::new(),
    }
}

fn start_panel(st: &WriterState) -> String {
    let mut font_opts = String::new();
    for f in FONTS {
        font_opts.push_str(&format!("<option value=\"{f}\">{f}</option>"));
    }
    let mut size_opts = String::new();
    for s in SIZES {
        size_opts.push_str(&format!("<option value=\"{s}\">{s}</option>"));
    }
    // Formatvorlagen-Galerie: je Vorlage eine kleine Vorschau („Aa“ in der
    // Schrift, Größe und Farbe der Vorlage) mit Namen darunter.
    let mut styles = String::new();
    for preset in STYLE_PRESETS {
        let px = (preset.size_pt * 0.78).clamp(9.0, 21.0);
        styles.push_str(&format!(
            "<button class=\"style-card keep-focus\" data-action=\"writer:style:{id}\" title=\"Formatvorlage {label}: {font}, {size} pt\"><span class=\"style-prev\"><span class=\"style-aa\" style=\"font-family:{fam};color:{color};font-weight:{weight};font-style:{style};font-size:{px:.1}px\">Aa</span></span><span class=\"style-name\">{label}</span></button>",
            id = preset.id,
            label = crate::i18n::tr(preset.label),
            font = preset.font,
            size = preset.size_pt,
            fam = font_stack(preset.font),
            color = preset.color,
            weight = if preset.bold { "700" } else { "400" },
            style = if preset.id == "quote" { "italic" } else { "normal" },
        ));
    }
    let _ = st;
    format!(
        r##"<div class="ribbon-panel">
  <div class="rgroup low"><div class="rgroup-body">
    <button class="rbtn keep-focus" data-action="writer:paste" title="Einfügen (Strg+V)">{paste}<span class="lbl">Einfügen</span></button>
    <div class="rstack">
      <button class="rbtn icon keep-focus" data-action="writer:cut" title="Ausschneiden (Strg+X)">{cut}</button>
      <button class="rbtn icon keep-focus" data-action="writer:copy" title="Kopieren (Strg+C)">{copy}</button>
    </div>
  </div><div class="rgroup-label">Zwischenablage</div></div>

  <div class="rgroup"><div class="rgroup-body">
    <div class="rrow">
      <div class="rrow h">
        <select id="w-font" class="rsel w-font" data-field="w-font" title="Schriftart">{font_opts}</select>
        <select id="w-size" class="rsel w-size" data-field="w-size" title="Schriftgrad">{size_opts}</select>
      </div>
      <div class="rrow h">
        <button class="rbtn icon keep-focus" data-action="writer:bold" title="Fett (Strg+B)"><span class="glyph b">B</span></button>
        <button class="rbtn icon keep-focus" data-action="writer:italic" title="Kursiv (Strg+I)"><span class="glyph i">I</span></button>
        <button class="rbtn icon keep-focus" data-action="writer:underline" title="Unterstrichen (Strg+U)"><span class="glyph u">U</span></button>
        <button class="rbtn icon keep-focus" data-action="writer:strike" title="Durchgestrichen"><span class="glyph s">S</span></button>
        <span class="rsep"></span>
        <label class="colorbtn" title="Textfarbe"><span class="glyph a">A</span><input type="color" id="w-color" data-field="w-color" value="#000000"><span class="colorbar"></span></label>
        <label class="colorbtn hl" title="Texthervorhebung"><span class="glyph hl-ic">▮</span><input type="color" id="w-highlight" data-field="w-highlight" value="#ffff00"><span class="colorbar hlbar"></span></label>
      </div>
    </div>
  </div><div class="rgroup-label">Schriftart</div></div>

  <div class="rgroup"><div class="rgroup-body">
    <div class="rrow h">
      <button class="rbtn icon keep-focus" data-action="writer:list:bullet" title="Aufzählungszeichen">{list_bullet}</button>
      <button class="rbtn icon keep-focus" data-action="writer:list:number" title="Nummerierung">{list_number}</button>
      <span class="rsep"></span>
      <button class="rbtn icon keep-focus" data-action="writer:indent:dec" title="Einzug verkleinern">{indent_dec}</button>
      <button class="rbtn icon keep-focus" data-action="writer:indent:inc" title="Einzug vergrößern">{indent_inc}</button>
    </div>
    <div class="rrow h">
      <button class="rbtn icon keep-focus" data-action="writer:align:left" title="Linksbündig">{align_left}</button>
      <button class="rbtn icon keep-focus" data-action="writer:align:center" title="Zentriert">{align_center}</button>
      <button class="rbtn icon keep-focus" data-action="writer:align:right" title="Rechtsbündig">{align_right}</button>
      <button class="rbtn icon keep-focus" data-action="writer:align:justify" title="Blocksatz">{align_justify}</button>
    </div>
  </div><div class="rgroup-label">Absatz</div></div>

  <div class="rgroup"><div class="rgroup-body"><div class="rstyles">{styles}</div></div><div class="rgroup-label">Formatvorlagen</div></div>

  <div class="rgroup low"><div class="rgroup-body">
    <button class="rbtn keep-focus" data-action="writer:find" title="Suchen und Ersetzen im Dokument öffnen (Strg+H). Hinweis: Strg+F ist im Browser die Seitensuche.">{find}<span class="lbl">Suchen &amp; Ersetzen</span></button>
    <button class="rbtn keep-focus" data-action="writer:undo" title="Rückgängig (Strg+Z)">{undo}<span class="lbl">Rückgängig</span></button>
    <button class="rbtn keep-focus" data-action="writer:redo" title="Wiederholen (Strg+Y)">{redo}<span class="lbl">Wiederholen</span></button>
  </div><div class="rgroup-label">Bearbeiten</div></div>
</div>"##,
        find = icon("search"),
        paste = icon("paste"),
        cut = icon("cut"),
        copy = icon("copy"),
        font_opts = font_opts,
        size_opts = size_opts,
        list_bullet = icon("list-bullet"),
        list_number = icon("list-number"),
        indent_dec = icon("indent-dec"),
        indent_inc = icon("indent-inc"),
        align_left = icon("align-left"),
        align_center = icon("align-center"),
        align_right = icon("align-right"),
        align_justify = icon("align-justify"),
        styles = styles,
        undo = icon("undo"),
        redo = icon("redo"),
    )
}

fn shape_kind_label(kind: &str) -> &'static str {
    match kind {
        "rect" => "Rechteck",
        "ellipse" => "Ellipse",
        "line" => "Linie",
        "arrow" => "Pfeil",
        _ => "Form",
    }
}

/// Registerkarte „Zeichnen“: vorhandene Formen (Rechteck, Ellipse, Linie, Pfeil)
/// an fester Stelle auf der ersten Seite einfügen, Farben wählen, Formen löschen.
fn draw_panel(st: &WriterState) -> String {
    let mut list = String::new();
    for (i, sh) in st.doc.shapes.iter().enumerate() {
        list.push_str(&format!(
            "<div class=\"w-shape-item\"><span class=\"w-shape-name\">{}. {}</span><span class=\"w-shape-pos\">x {:.0} · y {:.0}</span><button class=\"w-shape-del keep-focus\" data-action=\"writer:shape:del:{i}\" title=\"Form löschen\">✕</button></div>",
            i + 1,
            crate::i18n::tr(shape_kind_label(&sh.kind)),
            sh.x,
            sh.y
        ));
    }
    if list.is_empty() {
        list = "<div class=\"hint\">Noch keine Form auf der Seite. Eine Form wird an fester Stelle auf der ersten Seite eingefügt.</div>".to_string();
    }
    format!(
        r##"<div class="ribbon-panel">
  <div class="rgroup"><div class="rgroup-body">
    <button class="rbtn keep-focus" data-action="writer:shape:rect" title="Rechteck auf der ersten Seite einfügen">{rect}<span class="lbl">Rechteck</span></button>
    <button class="rbtn keep-focus" data-action="writer:shape:ellipse" title="Ellipse auf der ersten Seite einfügen">{ell}<span class="lbl">Ellipse</span></button>
    <button class="rbtn keep-focus" data-action="writer:shape:line" title="Linie auf der ersten Seite einfügen">{line}<span class="lbl">Linie</span></button>
    <button class="rbtn keep-focus" data-action="writer:shape:arrow" title="Pfeil auf der ersten Seite einfügen">{arrow}<span class="lbl">Pfeil</span></button>
  </div><div class="rgroup-label">Formen</div></div>
  <div class="rgroup"><div class="rgroup-body">
    <div class="rstack">
      <label class="colorline" title="Füllfarbe der neuen Form"><span>Füllfarbe</span><input type="color" id="w-shape-fill" value="#dbe5f4"></label>
      <label class="colorline" title="Linienfarbe der neuen Form"><span>Linienfarbe</span><input type="color" id="w-shape-line" value="#2b579a"></label>
    </div>
  </div><div class="rgroup-label">Farben</div></div>
  <div class="rgroup low"><div class="rgroup-body"><div class="w-shape-list">{list}</div></div><div class="rgroup-label">Formen auf der Seite</div></div>
</div>"##,
        rect = icon("shape-rect"),
        ell = icon("shape-ellipse"),
        line = icon("shape-line"),
        arrow = icon("shape-arrow"),
        list = list,
    )
}

/// Registerkarte „Format übertragen“: Schrift- und Absatzformat aufnehmen und übertragen.
fn move_panel(st: &WriterState) -> String {
    let active = st.painter.is_some();
    let info = if active {
        "Format gemerkt. Markieren Sie jetzt den Zieltext – beim Markieren wird das Format übernommen. Esc bricht ab."
    } else {
        "So geht es: Quelltext markieren, auf „Format übertragen“ klicken, dann den Zieltext markieren. Esc bricht ab."
    };
    format!(
        r##"<div class="ribbon-panel">
  <div class="rgroup"><div class="rgroup-body">
    <button class="rbtn keep-focus {act}" data-action="writer:painter" title="Format übertragen: Schrift und Absatz der markierten Stelle aufnehmen und auf eine andere Markierung übertragen (Esc bricht ab)">{brush}<span class="lbl">{label}</span></button>
  </div><div class="rgroup-label">Format übertragen</div></div>
  <div class="rgroup"><div class="rgroup-body"><div class="hint">{info}</div></div><div class="rgroup-label">Hinweis</div></div>
  <div class="rgroup low"><div class="rgroup-body"><div class="hint">Übertragen werden Schriftart, Schriftgrad, Fett, Kursiv, Unterstrichen, Durchgestrichen, Schriftfarbe, Textmarkierung sowie Ausrichtung und Listenformat des Absatzes.</div></div><div class="rgroup-label">Was wird übertragen?</div></div>
</div>"##,
        act = if active { "active" } else { "" },
        label = if active { "Format übertragen (aktiv)" } else { "Format übertragen" },
        brush = icon("brush"),
        info = info,
    )
}

/// Registerkarte „Hilfe“: Übersicht der Tastenkürzel.
fn help_panel() -> String {
    let rows = [
        ("Strg+S", "Speichern"),
        ("Strg+Umschalt+S", "Speichern unter …"),
        ("Strg+O", "Datei öffnen"),
        ("Strg+P", "Drucken / PDF-Vorschau"),
        ("Strg+Z / Strg+Y", "Rückgängig / Wiederholen"),
        ("Strg+B / Strg+I / Strg+U", "Fett / Kursiv / Unterstrichen"),
        ("Strg+H", "Suchen und Ersetzen"),
        ("Strg+F", "Suchen (wenn der Browser es zulässt)"),
        ("Tab / Umschalt+Tab", "Aufzählung bzw. Einzug ändern"),
        ("Enter / Umschalt+Enter", "Neuer Absatz / weicher Zeilenumbruch"),
        ("F5", "Präsentation starten (in Slides)"),
        ("Esc", "Auswahl aufheben, Leiste oder Dialog schließen"),
    ];
    let mut items = String::new();
    for (k, v) in rows {
        items.push_str(&format!("<div class=\"w-key-item\"><kbd>{k}</kbd><span>{v}</span></div>"));
    }
    format!(
        r##"<div class="ribbon-panel">
  <div class="rgroup"><div class="rgroup-body"><div class="w-keys">{items}</div></div><div class="rgroup-label">Tastenkürzel im Writer</div></div>
  <div class="rgroup low"><div class="rgroup-body"><div class="hint">Dieselben Kürzel für Speichern, Öffnen, Drucken, Rückgängig und Formatierung gelten auch in Calc und Slides. In Slides öffnet <b>Strg+H</b> ebenfalls Suchen und Ersetzen, <b>F5</b> startet die Präsentation.</div></div><div class="rgroup-label">Hinweis</div></div>
</div>"##,
        items = items,
    )
}

fn insert_panel() -> String {
    let symbols = [("bullet", "•", "Aufzählungspunkt"), ("dash", "–", "Gedankenstrich"), ("emdash", "—", "Geviertstrich"), ("euro", "€", "Euro"), ("section", "§", "Paragraf"), ("copy", "©", "Copyright"), ("reg", "®", "Registriert"), ("tm", "™", "Warenzeichen")];
    let mut sym_btns = String::new();
    for (id, ch, title) in symbols {
        sym_btns.push_str(&format!("<button class=\"rsym keep-focus\" data-action=\"writer:sym:{id}\" title=\"{title}\">{ch}</button>"));
    }
    format!(
        r##"<div class="ribbon-panel">
  <div class="rgroup"><div class="rgroup-body">
    <button class="rbtn keep-focus" data-action="writer:table" title="Tabelle einfügen">{table}<span class="lbl">Tabelle</span></button>
    <button class="rbtn keep-focus" data-action="writer:image" title="Bild von der Festplatte einfügen">{image}<span class="lbl">Bilder</span></button>
    <button class="rbtn keep-focus" data-action="writer:page-break" title="Seitenumbruch einfügen (Strg+Enter)">{brk}<span class="lbl">Seitenumbruch</span></button>
  </div><div class="rgroup-label">Tabellen, Bilder &amp; Umbrüche</div></div>
  <div class="rgroup"><div class="rgroup-body"><div class="rrow h">{sym_btns}</div></div><div class="rgroup-label">Sonderzeichen</div></div>
  <div class="rgroup"><div class="rgroup-body">
    <button class="rbtn keep-focus" data-action="writer:sym:date" title="Aktuelles Datum einfügen">{page}<span class="lbl">Datum</span></button>
    <button class="rbtn keep-focus" data-action="writer:sym:time" title="Aktuelle Uhrzeit einfügen">{page}<span class="lbl">Uhrzeit</span></button>
  </div><div class="rgroup-label">Text</div></div>
</div>"##,
        sym_btns = sym_btns,
        table = icon("table"),
        image = icon("image"),
        brk = icon("page-break"),
        page = icon("page"),
    )
}

fn layout_panel(st: &WriterState) -> String {
    let landscape = st.doc.page.width > st.doc.page.height;
    let a4 = st.doc.page.height == 1123.0 || st.doc.page.width == 1123.0;
    format!(
        r##"<div class="ribbon-panel">
  <div class="rgroup"><div class="rgroup-body">
    <button class="rbtn keep-focus" data-action="writer:margins:normal" title="Seitenränder: 2,54 cm">{margins}<span class="lbl">Normal</span></button>
    <button class="rbtn keep-focus" data-action="writer:margins:narrow" title="Seitenränder: 1,27 cm">{margins}<span class="lbl">Schmal</span></button>
    <button class="rbtn keep-focus" data-action="writer:margins:wide" title="Seitenränder: 3,5 cm">{margins}<span class="lbl">Breit</span></button>
  </div><div class="rgroup-label">Seitenränder</div></div>
  <div class="rgroup"><div class="rgroup-body">
    <button class="rbtn keep-focus {act_p} " data-action="writer:orient:portrait" title="Hochformat">{orient}<span class="lbl">Hochformat</span></button>
    <button class="rbtn keep-focus {act_l}" data-action="writer:orient:landscape" title="Querformat">{orient}<span class="lbl">Querformat</span></button>
  </div><div class="rgroup-label">Ausrichtung</div></div>
  <div class="rgroup"><div class="rgroup-body">
    <button class="rbtn keep-focus {act_a4}" data-action="writer:paper:a4" title="DIN A4">{page}<span class="lbl">A4</span></button>
    <button class="rbtn keep-focus {act_letter}" data-action="writer:paper:letter" title="US Letter">{page}<span class="lbl">Letter</span></button>
  </div><div class="rgroup-label">Papierformat</div></div>
  <div class="rgroup"><div class="rgroup-body">
    <button class="rbtn keep-focus" data-action="writer:page-setup" title="Seite einrichten: Format, Ausrichtung, Ränder, Bundsteg, Spiegelränder, Abstand von Kopf- und Fußzeile">{margins}<span class="lbl">Seite einrichten</span></button>
  </div><div class="rgroup-label">Seite</div></div>
  <div class="rgroup"><div class="rgroup-body">
    <button class="rbtn keep-focus" data-action="writer:header" title="Kopfzeile bearbeiten">{header}<span class="lbl">Kopfzeile</span></button>
    <button class="rbtn keep-focus" data-action="writer:footer" title="Fußzeile bearbeiten">{footer}<span class="lbl">Fußzeile</span></button>
    <button class="rbtn keep-focus {act_pn}" data-action="writer:page-numbers" title="Seitenzahlen ein-/ausblenden">{page}<span class="lbl">Seitenzahl</span></button>
    <button class="rbtn keep-focus" data-action="writer:page-break" title="Seitenumbruch einfügen (Strg+Enter)">{brk}<span class="lbl">Seitenumbruch</span></button>
  </div><div class="rgroup-label">Kopf- und Fußzeile</div></div>
</div>"##,
        margins = icon("margins"),
        orient = icon("orientation"),
        page = icon("page"),
        header = icon("header"),
        footer = icon("footer"),
        brk = icon("page-break"),
        act_p = if landscape { "" } else { "active" },
        act_l = if landscape { "active" } else { "" },
        act_a4 = if a4 { "active" } else { "" },
        act_letter = if a4 { "" } else { "active" },
        act_pn = if st.doc.page_numbers { "active" } else { "" },
    )
}

fn references_panel(st: &WriterState) -> String {
    let entries = st.doc.toc_entries().len();
    let fn_count = st.doc.footnotes.len();
    let active = st
        .fn_sel
        .and_then(|id| st.doc.footnote_number(id))
        .map(|n| format!(" Aktiv: Fußnote {n}."))
        .unwrap_or_default();
    format!(
        r##"<div class="ribbon-panel">
  <div class="rgroup"><div class="rgroup-body">
    <button class="rbtn keep-focus" data-action="writer:footnote" title="Fußnote an der Cursorstelle einfügen: hochgestellte Marke setzen und in den Fußnotenbereich am Seitenende springen">{fnote}<span class="lbl">Fußnote einfügen</span></button>
    <button class="rbtn keep-focus" data-action="writer:footnote-del" title="Fußnote an der Marke bzw. im Fußnotentext löschen; die übrigen werden neu nummeriert">{fndel}<span class="lbl">Fußnote löschen</span></button>
  </div><div class="rgroup-label">Fußnoten ({fn_count})</div></div>
  <div class="rgroup"><div class="rgroup-body">
    <button class="rbtn keep-focus" data-action="writer:toc" title="Inhaltsverzeichnis aus den Formatvorlagen Überschrift 1–3 am Dokumentanfang einfügen">{toc}<span class="lbl">Inhaltsverzeichnis einfügen</span></button>
    <button class="rbtn keep-focus" data-action="writer:toc-update" title="Verzeichnis nach Textänderungen neu berechnen: Einträge und Seitenzahlen aktualisieren">{tocu}<span class="lbl">Verzeichnis aktualisieren</span></button>
  </div><div class="rgroup-label">Inhaltsverzeichnis</div></div>
  <div class="rgroup"><div class="rgroup-body">
    <button class="rbtn keep-focus" data-action="writer:header" title="Kopfzeile bearbeiten">{header}<span class="lbl">Kopfzeile</span></button>
    <button class="rbtn keep-focus" data-action="writer:footer" title="Fußzeile bearbeiten">{footer}<span class="lbl">Fußzeile</span></button>
    <button class="rbtn keep-focus {act_pn}" data-action="writer:page-numbers" title="Seitenzahlen ein-/ausblenden">{page}<span class="lbl">Seitenzahl</span></button>
  </div><div class="rgroup-label">Kopf- und Fußzeile</div></div>
  <div class="rgroup low"><div class="rgroup-body"><div class="hint">{entries} Überschrift(en), {fn_count} Fußnote(n). Das Verzeichnis nutzt die Formatvorlagen „Titel“ und „Überschrift 1“ bis „Überschrift 3“.{active}</div></div><div class="rgroup-label">Hinweis</div></div>
</div>"##,
        fnote = icon("footnote"),
        fndel = icon("trash"),
        toc = icon("toc"),
        tocu = icon("redo"),
        header = icon("header"),
        footer = icon("footer"),
        page = icon("page"),
        entries = entries,
        fn_count = fn_count,
        active = active,
        act_pn = if st.doc.page_numbers { "active" } else { "" },
    )
}

fn review_panel(st: &WriterState) -> String {
    let roots = st.doc.comment_roots();
    format!(
        r##"<div class="ribbon-panel">
  <div class="rgroup"><div class="rgroup-body">
    <div class="rrow"><span class="stat"><b>{words}</b> Wörter</span><span class="stat"><b>{chars}</b> Zeichen</span><span class="stat"><b>{paras}</b> Absätze</span></div>
  </div><div class="rgroup-label">Dokumentstatistik</div></div>
  <div class="rgroup"><div class="rgroup-body">
    <button class="rbtn keep-focus" data-action="writer:comment-new" title="Neuen Kommentar zur markierten Stelle oder an der Cursorstelle anlegen">{cnew}<span class="lbl">Neuer Kommentar</span></button>
    <button class="rbtn keep-focus" data-action="writer:comment-del" title="Markierten Kommentar löschen (Strg+Z macht es rückgängig)">{cdel}<span class="lbl">Kommentar löschen</span></button>
    <button class="rbtn keep-focus {act_show}" data-action="writer:comment-show" title="Kommentarkästchen am Rand ein-/ausblenden">{cshow}<span class="lbl">Kommentare anzeigen</span></button>
    <button class="rbtn keep-focus {act_markup}" data-action="writer:comment-markup" title="Markierung der kommentierten Stellen im Text ein-/ausblenden">{cmark}<span class="lbl">Markup anzeigen</span></button>
  </div><div class="rgroup-label">Kommentare ({n})</div></div>
  <div class="rgroup"><div class="rgroup-body">
    <label class="w-cmt-author-wrap" title="Autor für neue Kommentare und Antworten"><span class="w-cmt-author-lbl">Autor</span><input id="w-cmt-author" class="w-cmt-author-in" data-field="w-cmt-author" type="text" maxlength="60" value="{author}" aria-label="Autor für Kommentare"></label>
  </div><div class="rgroup-label">Kommentar-Autor</div></div>
  <div class="rgroup"><div class="rgroup-body">
    <button class="rbtn keep-focus {act_track}" data-action="writer:track-toggle" title="Änderungen verfolgen ein-/ausschalten">{track}<span class="lbl">Änderungen verfolgen</span></button>
    <button class="rbtn keep-focus {sel_all}" data-action="writer:track-view:all" title="Alle Markierungen anzeigen">{eye}<span class="lbl">Alle Markierungen</span></button>
    <button class="rbtn keep-focus {sel_final}" data-action="writer:track-view:final" title="Endstand ohne Markierungen">{eye}<span class="lbl">Ohne Markierungen</span></button>
    <button class="rbtn keep-focus {sel_orig}" data-action="writer:track-view:original" title="Originalstand">{eye}<span class="lbl">Original</span></button>
  </div><div class="rgroup-label">Änderungen verfolgen</div></div>
  <div class="rgroup"><div class="rgroup-body">
    <button class="rbtn keep-focus" data-action="writer:track-prev" title="Vorherige Änderung">{prev}<span class="lbl">Vorherige</span></button>
    <button class="rbtn keep-focus" data-action="writer:track-next" title="Nächste Änderung">{next}<span class="lbl">Nächste</span></button>
    <button class="rbtn keep-focus" data-action="writer:track-accept" title="Ausgewählte Änderung übernehmen">{acc}<span class="lbl">Übernehmen</span></button>
    <button class="rbtn keep-focus" data-action="writer:track-reject" title="Ausgewählte Änderung ablehnen">{rej}<span class="lbl">Ablehnen</span></button>
    <button class="rbtn keep-focus" data-action="writer:track-accept-all" title="Alle Änderungen übernehmen">{acca}<span class="lbl">Alle übernehmen</span></button>
    <button class="rbtn keep-focus" data-action="writer:track-reject-all" title="Alle Änderungen ablehnen">{reja}<span class="lbl">Alle ablehnen</span></button>
  </div><div class="rgroup-label">Änderungen durchgehen</div></div>
  <div class="rgroup"><div class="rgroup-body">
    <label class="w-cmt-author-wrap" title="Autor für Versionsmarkierungen"><span class="w-cmt-author-lbl">Autor</span><input id="w-track-author" class="w-cmt-author-in" data-field="w-track-author" type="text" maxlength="60" value="{track_author}" aria-label="Autor für Änderungen"></label>
  </div><div class="rgroup-label">Änderungs-Autor</div></div>
  <div class="rgroup"><div class="rgroup-body">
    <button class="rbtn keep-focus" data-action="writer:spell-open" title="Rechtschreibfenster öffnen: Fehler der Reihe nach prüfen, Wörterbuch verwalten">{check}<span class="lbl">Rechtschreibung prüfen …</span></button>
    <button class="rbtn keep-focus {act_spell}" data-action="writer:spellcheck" title="Rote Wellenlinien ein-/ausschalten">{check}<span class="lbl">Wellenlinien</span></button>
  </div><div class="rgroup-label">Prüfung</div></div>
  <div class="rgroup low"><div class="rgroup-body"><div class="hint">Eigene Prüfung für Deutsch und Englisch (Häufigkeitslisten, läuft offline im Browser). In Russisch ist die Prüfung aus – keine roten Wellenlinien. Rechter Mausklick auf ein markiertes Wort zeigt Vorschläge.</div></div><div class="rgroup-label">Hinweis</div></div>
  {collab}
</div>"##,
        words = st.doc.word_count(),
        chars = st.doc.char_count(),
        paras = st.doc.paragraphs.len(),
        check = icon("check"),
        cnew = icon("comment"),
        cdel = icon("trash"),
        cshow = icon("eye"),
        cmark = icon("markup"),
        n = roots.len(),
        author = dom::esc(if st.comment_author.trim().is_empty() { "StrudelOffice" } else { st.comment_author.trim() }),
        act_spell = if st.spellcheck { "active" } else { "" },
        act_show = if st.show_comments { "active" } else { "" },
        act_markup = if st.show_markup { "active" } else { "" },
        act_track = if st.track_changes { "active" } else { "" },
        track = icon("markup"),
        eye = icon("eye"),
        sel_all = if st.track_view == "all" { "active" } else { "" },
        sel_final = if st.track_view == "final" { "active" } else { "" },
        sel_orig = if st.track_view == "original" { "active" } else { "" },
        prev = icon("undo"),
        next = icon("redo"),
        acc = icon("check"),
        rej = icon("trash"),
        acca = icon("check"),
        reja = icon("trash"),
        track_author = dom::esc(if st.track_author.trim().is_empty() { "StrudelOffice" } else { st.track_author.trim() }),
        collab = crate::collab::ribbon_group("writer"),
    )
}

fn view_panel(st: &WriterState) -> String {
    let z = st.zoom;
    let zbtn = |value: f32, label: &str| format!("<button class=\"rbtn icon wide keep-focus{}\" data-action=\"writer:zoom:{}\" title=\"Zoom {label}\">{label}</button>", if (z - value).abs() < 0.01 { " active" } else { "" }, value as i32);
    format!(
        r##"<div class="ribbon-panel">
  <div class="rgroup"><div class="rgroup-body">
    <button class="rbtn keep-focus {act_ruler}" data-action="writer:ruler" title="Lineal ein-/ausblenden">{ruler}<span class="lbl">Lineal</span></button>
  </div><div class="rgroup-label">Anzeigen</div></div>
  <div class="rgroup"><div class="rgroup-body">
    <button class="rbtn icon keep-focus" data-action="writer:zoom-out" title="Verkleinern">{zo}</button>
    <span class="zoom-label">{zoom}%</span>
    <button class="rbtn icon keep-focus" data-action="writer:zoom-in" title="Vergrößern">{zi}</button>
    {z75}{z100}{z125}
    <button class="rbtn keep-focus" data-action="writer:zoom-fit" title="Seitenbreite anpassen">{page}<span class="lbl">Seitenbreite</span></button>
  </div><div class="rgroup-label">Zoom</div></div>
</div>"##,
        act_ruler = if st.ruler { "active" } else { "" },
        ruler = icon("ruler"),
        zo = icon("zoom-out"),
        zi = icon("zoom-in"),
        zoom = (st.zoom * 100.0).round() as i32,
        z75 = zbtn(0.75, "75 %"),
        z100 = zbtn(1.0, "100 %"),
        z125 = zbtn(1.25, "125 %"),
        page = icon("page"),
    )
}

/// Build the whole Writer view into #app.
pub fn render(app: &mut App) {
    let t_render0 = dom::now_ms();
    app.writer.fit = fit_factor(app.writer.doc.page.width);
    if (app.writer.tab == "pic" && app.writer.img_sel.is_none()) || (app.writer.tab == "table" && app.writer.tbl_sel.is_none()) {
        app.writer.tab = "start".to_string();
    }
    let topbar = topbar_html("Writer", &app.writer.doc.title, &app.writer.saved_label, "writer");
    let tabs = tabs_for(&app.writer);
    let (ribbon_body, body) = if app.writer.tab == "file" {
        let info = format!(
            "{} Wörter · {} Zeichen · {} Absätze · automatisch lokal gespeichert",
            app.writer.doc.word_count(),
            app.writer.doc.char_count(),
            app.writer.doc.paragraphs.len()
        );
        (String::new(), backstage_html("writer", &app.writer.doc.title, &info, "Dokument"))
    } else {
        (format!("<div class=\"ribbon-body\">{}</div>", ribbon_panel(&app.writer)), main_html(app))
    };
    dom::root().set_class_name("view-writer");
    let head = format!("{topbar}<div class=\"ribbon\">{tabs}{ribbon_body}</div>");
    let winv = JsValue::from(dom::win());
    let _ = js_sys::Reflect::set(&winv, &JsValue::from_str("__strudelHtmlMs"), &JsValue::from_f64(dom::now_ms() - t_render0));
    let td = dom::now_ms();
    // Erst Kopf und Menüband einsetzen und das Menüband anpassen, bevor der
    // große Seiteninhalt ins DOM kommt. Sonst würde fit_ribbon die ganze Seite
    // vermessen und beim Öffnen eines großen Dokuments viel Zeit kosten.
    dom::root().set_inner_html(&head);
    crate::i18n::localize_element(&dom::root());
    let tf = dom::now_ms();
    let defer_fit = app.writer.skip_restore_once && app.writer.doc.total_chars() > 50_000;
    if defer_fit {
        // Beim Öffnen eines großen Dokuments zuerst die schnelle Näherung;
        // die genaue Messung des Menübands läuft kurz danach (nach dem ersten Bild).
        crate::apply_quick_fit();
        schedule_fit_ribbon_later();
    } else {
        crate::fit_ribbon();
    }
    let _ = js_sys::Reflect::set(&winv, &JsValue::from_str("__strudelFitMs"), &JsValue::from_f64(dom::now_ms() - tf));
    let tbody = dom::now_ms();
    let defer_fit_early = app.writer.skip_restore_once && app.writer.doc.total_chars() > 50_000;
    FAST_OPEN_VIS.store(defer_fit_early, std::sync::atomic::Ordering::SeqCst);
    let _ = dom::root().insert_adjacent_html("beforeend", &body);
    crate::i18n::localize_element(&dom::root());
    if let Some(page) = dom::el_by_id::<HtmlElement>("w-page") {
        mark_many_pages(&page);
    }
    crate::i18n::localize_element(&dom::root());
    let _ = js_sys::Reflect::set(&winv, &JsValue::from_str("__strudelDomMs"), &JsValue::from_f64(dom::now_ms() - td));
    let _ = js_sys::Reflect::set(&winv, &JsValue::from_str("__strudelBodyMs"), &JsValue::from_f64(dom::now_ms() - tbody));
    let ta = dom::now_ms();
    after_render(app);
    let _ = js_sys::Reflect::set(&winv, &JsValue::from_str("__strudelAfterMs"), &JsValue::from_f64(dom::now_ms() - ta));
}

pub fn after_render(app: &mut App) {
    let t_ar = dom::now_ms();
    sync_toolbar(&app.writer);
    let winv = JsValue::from(dom::win());
    let _ = js_sys::Reflect::set(&winv, &JsValue::from_str("__strudelArToolbarMs"), &JsValue::from_f64(dom::now_ms() - t_ar));
    let z = (app.writer.zoom * 100.0).round() as i32;
    if let Some(inp) = dom::el_by_id::<HtmlInputElement>("sb-zoom") {
        inp.set_value(&format!("{z}"));
    }
    let eff = (app.writer.zoom * app.writer.fit * 100.0).round() as i32;
    dom::set_text("sb-zoom-val", &format!("{eff} %"));
    if app.writer.tab != "file" {
        // Restore focus and selection when returning to the page.
        let t1 = dom::now_ms();
        let sel = app.writer.sel;
        if app.writer.skip_restore_once {
            app.writer.skip_restore_once = false;
        } else {
            restore_selection(sel.0, sel.1);
            // Tabellenauswahl erhalten (z. B. beim Wechsel ins Register „Tabelle“).
            if let Some((ti, r, c)) = app.writer.tbl_sel {
                focus_table_cell(ti, r, c);
            }
        }
        let _ = js_sys::Reflect::set(&winv, &JsValue::from_str("__strudelArRestoreMs"), &JsValue::from_f64(dom::now_ms() - t1));
        let t2 = dom::now_ms();
        update_status(&app.writer);
        let _ = js_sys::Reflect::set(&winv, &JsValue::from_str("__strudelArStatusMs"), &JsValue::from_f64(dom::now_ms() - t2));
        let t3 = dom::now_ms();
        layout_comments(&app.writer);
        let _ = js_sys::Reflect::set(&winv, &JsValue::from_str("__strudelArCommentsMs"), &JsValue::from_f64(dom::now_ms() - t3));
        if app.writer.cmt_new_range.is_some() {
            dom::focus_id("w-cmt-draft");
        } else if app.writer.cmt_reply.is_some() {
            dom::focus_id("w-cmt-reply-input");
        }
        let t4 = dom::now_ms();
        refresh_spell_highlights(app);
        let _ = js_sys::Reflect::set(&winv, &JsValue::from_str("__strudelArSpellMs"), &JsValue::from_f64(dom::now_ms() - t4));
        let _ = js_sys::Reflect::set(&winv, &JsValue::from_str("__strudelArTotalMs"), &JsValue::from_f64(dom::now_ms() - t_ar));
    } else {
        clear_spell_highlights();
    }
}

/// Live zoom while the status-bar slider is dragged.
pub fn set_zoom_live(app: &mut App, value: &str) {
    if let Ok(v) = value.trim().parse::<f32>() {
        let z = (v / 100.0).clamp(0.5, 2.0);
        app.writer.zoom = z;
        apply_live_zoom(&app.writer);
    }
}

/// Verkleinerungsfaktor, damit die Seite bei schmalem Fenster ohne waagerechtes
/// Scrollen passt (Lineal und senkrechtes Lineal bleiben sichtbar).
pub fn fit_factor(page_w: f32) -> f32 {
    let ww = dom::win().inner_width().ok().and_then(|v| v.as_f64()).unwrap_or(1280.0) as f32;
    let avail = ww - 84.0;
    if page_w <= 0.0 || avail >= page_w {
        1.0
    } else {
        (avail / page_w).clamp(0.24, 1.0)
    }
}

/// Setzt Zoom (Regler × Anpassung) live auf Seite und waagerechtes Lineal.
fn apply_live_zoom(st: &WriterState) {
    let z = st.zoom * st.fit;
    if let Some(w) = dom::qs(".w-page-wrap") {
        let _ = w.set_attribute("style", &format!("zoom:{z}"));
    }
    if let Some(r) = dom::qs(".w-ruler") {
        let _ = r.set_attribute("style", &format!("width:{}px;zoom:{z}", st.doc.page.width));
    }
    dom::set_text("sb-zoom-val", &format!("{} %", (z * 100.0).round() as i32));
    layout_comments(st);
}

/// Fenstergröße geändert: Seite neu an das Fenster anpassen, ohne neu zu zeichnen.
pub fn on_resize(app: &mut App) {
    if app.view != View::Writer || app.writer.tab == "file" {
        return;
    }
    let fit = fit_factor(app.writer.doc.page.width);
    if (fit - app.writer.fit).abs() > 0.001 {
        app.writer.fit = fit;
        apply_live_zoom(&app.writer);
    } else {
        layout_comments(&app.writer);
    }
}

fn update_status(st: &WriterState) {
    let pages = st.doc.paginate();
    let total = pages.len().max(1);
    let (pi, _) = st.doc.locate(st.sel.0.min(st.doc.total_chars()));
    let current = pages.iter().position(|pg| pg.paragraphs.contains(&pi)).map(|i| i + 1).unwrap_or(1);
    let words = st.doc.word_count();
    let chars = st.doc.char_count();
    st.stat_pages.set(total);
    st.stat_words.set(words);
    st.stat_chars.set(chars);
    st.stat_valid.set(true);
    dom::set_text("sb-writer-left", &format!("Seite {current} von {total} · {words} Wörter · {chars} Zeichen"));
    let label = crate::i18n::proofing_label();
    if crate::i18n::current() == crate::i18n::Language::Ru {
        dom::set_text("sb-writer-lang", &format!("{} {}", label, crate::i18n::tr("· ohne Prüfung")));
    } else {
        dom::set_text("sb-writer-lang", label);
    }
}

fn page_count(st: &WriterState) -> usize {
    st.doc.paginate().len()
}

fn sync_toolbar(st: &WriterState) {
    let sf = effective_format(st);
    let toggle = |action: &str, on: bool| {
        if let Some(el) = dom::qs(&format!("#app [data-action=\"{action}\"]")) {
            let _ = if on { el.class_list().add_1("active") } else { el.class_list().remove_1("active") };
        }
    };
    toggle("writer:bold", sf.bold);
    toggle("writer:italic", sf.italic);
    toggle("writer:underline", sf.underline);
    toggle("writer:strike", sf.strike);
    toggle("writer:list:bullet", sf.list == ListKind::Bullet);
    toggle("writer:list:number", sf.list == ListKind::Number);
    toggle("writer:align:left", sf.align == Align::Left);
    toggle("writer:align:center", sf.align == Align::Center);
    toggle("writer:align:right", sf.align == Align::Right);
    toggle("writer:align:justify", sf.align == Align::Justify);
    // Aktive Formatvorlage: die des Absatzes, in dem der Schreibzeiger steht.
    let (pi, _) = st.doc.locate(st.sel.0.min(st.doc.total_chars()));
    let cur_style = st.doc.paragraphs.get(pi).and_then(|p| p.style.clone());
    for preset in STYLE_PRESETS {
        toggle(&format!("writer:style:{}", preset.id), cur_style.as_deref().unwrap_or("normal") == preset.id);
    }
    if let Some(sel) = dom::el_by_id::<HtmlSelectElement>("w-font") {
        if FONTS.contains(&sf.font.as_str()) {
            sel.set_value(&sf.font);
        }
    }
    if let Some(sel) = dom::el_by_id::<HtmlSelectElement>("w-size") {
        let v = format!("{}", sf.size);
        sel.set_value(&v);
        if sel.value() != v {
            // Size is not in the list: show the nearest entry.
            let nearest = SIZES.iter().cloned().min_by(|a, b| (a - sf.size).abs().partial_cmp(&(b - sf.size).abs()).unwrap_or(std::cmp::Ordering::Equal)).unwrap_or(11.0);
            sel.set_value(&format!("{nearest}"));
        }
    }
    if let Some(inp) = dom::el_by_id::<HtmlInputElement>("w-color") {
        inp.set_value(&norm_hex(&sf.color, "#000000"));
    }
    if let Some(inp) = dom::el_by_id::<HtmlInputElement>("w-highlight") {
        inp.set_value(&norm_hex(sf.highlight.as_deref().unwrap_or("#ffff00"), "#ffff00"));
    }
}

fn norm_hex(value: &str, fallback: &str) -> String {
    let v = value.trim();
    if v.len() == 7 && v.starts_with('#') && v[1..].chars().all(|c| c.is_ascii_hexdigit()) {
        v.to_ascii_lowercase()
    } else if v.len() == 4 && v.starts_with('#') && v[1..].chars().all(|c| c.is_ascii_hexdigit()) {
        let b: Vec<char> = v[1..].chars().collect();
        format!("#{}{}{}{}{}{}", b[0], b[0], b[1], b[1], b[2], b[2]).to_ascii_lowercase()
    } else {
        fallback.to_string()
    }
}

/// Selection format with pending typing format applied.
pub fn effective_format(st: &WriterState) -> SelectionFormat {
    let mut sf = st.doc.selection_format(st.sel.0, st.sel.1);
    let p = &st.pending;
    if let Some(v) = p.bold {
        sf.bold = v;
    }
    if let Some(v) = p.italic {
        sf.italic = v;
    }
    if let Some(v) = p.underline {
        sf.underline = v;
    }
    if let Some(v) = p.strike {
        sf.strike = v;
    }
    if let Some(c) = &p.color {
        sf.color = c.clone().unwrap_or_else(|| DEFAULT_COLOR.to_string());
    }
    if let Some(f) = &p.font {
        sf.font = f.clone().unwrap_or_else(|| st.doc.font_family.clone());
    }
    if let Some(sz) = p.size {
        sf.size = sz.unwrap_or(st.doc.font_size);
    }
    if let Some(h) = &p.highlight {
        sf.highlight = h.clone();
    }
    sf
}

// ---------------------------------------------------------------------------
// DOM <-> model synchronisation (contenteditable page)
// ---------------------------------------------------------------------------

#[derive(Clone)]
struct StyleState {
    bold: bool,
    italic: bool,
    underline: bool,
    strike: bool,
    color: Option<String>,
    font: Option<String>,
    size: Option<f32>,
    highlight: Option<String>,
    revision: Option<strudel_core::writer::Revision>,
    format_rev: Option<FormatRev>,
}

impl StyleState {
    fn from_doc(_doc: &Document) -> Self {
        Self { bold: false, italic: false, underline: false, strike: false, color: None, font: None, size: None, highlight: None, revision: None, format_rev: None }
    }
    fn to_run(&self, text: String) -> Run {
        Run {
            text,
            bold: self.bold,
            italic: self.italic,
            underline: self.underline,
            strike: self.strike,
            color: self.color.clone(),
            font: self.font.clone(),
            size: self.size,
            highlight: self.highlight.clone(),
            revision: self.revision.clone(),
            format_rev: self.format_rev.clone(),
            image: None,
            image_h: None,
            crop: None,
            wrap: None,
            pos: None,
            footnote: None,
            comments: Vec::new(),
        }
    }
}

fn parse_css_color(raw: &str) -> Option<String> {
    let s = raw.trim().to_ascii_lowercase();
    if let Some(hex) = s.strip_prefix('#') {
        if hex.len() == 6 && hex.chars().all(|c| c.is_ascii_hexdigit()) {
            return Some(format!("#{hex}"));
        }
        if hex.len() == 3 && hex.chars().all(|c| c.is_ascii_hexdigit()) {
            let b: Vec<char> = hex.chars().collect();
            return Some(format!("#{}{}{}{}{}{}", b[0], b[0], b[1], b[1], b[2], b[2]));
        }
        return None;
    }
    if let Some(inner) = s.strip_prefix("rgb(").and_then(|v| v.strip_suffix(')')) {
        let parts: Vec<&str> = inner.split([',', ' ']).filter(|p| !p.is_empty()).collect();
        if parts.len() >= 3 {
            let r: u8 = parts[0].parse().ok()?;
            let g: u8 = parts[1].parse().ok()?;
            let b: u8 = parts[2].parse().ok()?;
            return Some(format!("#{r:02x}{g:02x}{b:02x}"));
        }
    }
    match s.as_str() {
        "black" => Some("#000000".into()),
        "white" => Some("#ffffff".into()),
        "red" => Some("#ff0000".into()),
        _ => None,
    }
}

fn apply_css(css: &str, style: &mut StyleState, doc: &Document) {
    for decl in css.split(';') {
        let Some((prop, value)) = decl.split_once(':') else { continue };
        let prop = prop.trim().to_ascii_lowercase();
        let value = value.trim();
        let lv = value.to_ascii_lowercase();
        match prop.as_str() {
            "font-weight" => {
                if lv == "bold" || lv == "bolder" {
                    style.bold = true;
                } else if lv == "normal" || lv == "400" {
                    style.bold = false;
                } else if let Ok(n) = lv.parse::<u32>() {
                    style.bold = n >= 600;
                }
            }
            "font-style" => {
                if lv.contains("italic") || lv.contains("oblique") {
                    style.italic = true;
                } else if lv == "normal" {
                    style.italic = false;
                }
            }
            "text-decoration" | "text-decoration-line" => {
                style.underline = lv.contains("underline");
                style.strike = lv.contains("line-through");
            }
            "color" => {
                style.color = parse_css_color(value).filter(|c| c != DEFAULT_COLOR);
            }
            "background-color" | "background" => {
                if lv == "transparent" || lv.starts_with("rgba(0, 0, 0, 0") || lv == "none" {
                    style.highlight = None;
                } else {
                    style.highlight = parse_css_color(value);
                }
            }
            "font-size" => {
                let pt = if let Some(v) = lv.strip_suffix("pt") {
                    v.trim().parse::<f32>().ok()
                } else if let Some(v) = lv.strip_suffix("px") {
                    v.trim().parse::<f32>().ok().map(|px| px * 0.75)
                } else {
                    None
                };
                if let Some(pt) = pt {
                    let pt = (pt * 100.0).round() / 100.0;
                    style.size = if (pt - doc.font_size).abs() < 0.05 { None } else { Some(pt) };
                }
            }
            "font-family" => {
                let first = value.split(',').next().unwrap_or("").trim().trim_matches(['\'', '"']).to_string();
                if !first.is_empty() {
                    style.font = if first.eq_ignore_ascii_case(&doc.font_family) { None } else { Some(first) };
                }
            }
            _ => {}
        }
    }
}

fn walk_inline(node: &Node, inherited: &StyleState, runs: &mut Vec<Run>, doc: &Document) {
    match node.node_type() {
        Node::TEXT_NODE => {
            let text = node.text_content().unwrap_or_default();
            if !text.is_empty() {
                runs.push(inherited.to_run(text));
            }
        }
        Node::ELEMENT_NODE => {
            let el: Element = node.unchecked_ref::<Element>().clone();
            let tag = el.tag_name();
            if tag == "BR" {
                runs.push(inherited.to_run("\n".into()));
                return;
            }
            if tag == "SUP" {
                let cls = el.get_attribute("class").unwrap_or_default();
                if cls.split_whitespace().any(|c| c == "w-fnref") {
                    if let Some(id) = el.get_attribute("data-fn").and_then(|v| v.parse::<u32>().ok()) {
                        runs.push(Run { footnote: Some(id), ..Default::default() });
                    }
                    return;
                }
            }
            if tag == "IMG" {
                if let Some(src) = el.get_attribute("data-src").or_else(|| el.get_attribute("src")) {
                    let w = el.get_attribute("data-w").and_then(|v| v.parse::<f32>().ok()).unwrap_or(240.0);
                    let mut run = Run::image(src, w);
                    run.image_h = el.get_attribute("data-h").and_then(|v| v.parse::<f32>().ok()).filter(|v| *v > 1.0);
                    if let Some(c) = el.get_attribute("data-crop") {
                        let p: Vec<f32> = c.split(',').filter_map(|v| v.trim().parse::<f32>().ok()).collect();
                        if p.len() == 4 && p.iter().any(|v| *v > 0.0005) {
                            run.crop = Some([p[0], p[1], p[2], p[3]]);
                        }
                    }
                    if let Some(wrap) = el.get_attribute("data-wrap") {
                        if matches!(wrap.as_str(), "squareLeft" | "squareRight" | "tight" | "behind" | "front") {
                            run.wrap = Some(wrap);
                        }
                    }
                    if let Some(p) = el.get_attribute("data-pos") {
                        let v: Vec<f32> = p.split(',').filter_map(|x| x.trim().parse::<f32>().ok()).collect();
                        if v.len() == 2 && (v[0].abs() > 0.01 || v[1].abs() > 0.01) {
                            run.pos = Some([v[0], v[1]]);
                        }
                    }
                    runs.push(run);
                }
                return;
            }
            if el.get_attribute("class").unwrap_or_default().split_whitespace().any(|c| c == "w-rev-note") {
                return;
            }
            // Kommentarmarken: data-comments (Leerzeichen-getrennt) an alle
            // Text-Läufe im Element hängen; Punkt-Anker sind leere Läufe.
            let cmt_ids: Vec<u32> = el
                .get_attribute("data-comments")
                .map(|v| v.split_whitespace().filter_map(|x| x.parse::<u32>().ok()).collect())
                .unwrap_or_default();
            if tag == "SPAN" && el.get_attribute("class").unwrap_or_default().split_whitespace().any(|c| c == "w-cmt-point") {
                if !cmt_ids.is_empty() {
                    runs.push(Run { comments: cmt_ids, ..Default::default() });
                }
                return;
            }
            let cmt_start = runs.len();
            let mut style = inherited.clone();
            match tag.as_str() {
                "B" | "STRONG" => style.bold = true,
                "I" | "EM" => style.italic = true,
                "U" => style.underline = true,
                "S" | "STRIKE" | "DEL" => style.strike = true,
                _ => {}
            }
            if let Some(css) = el.get_attribute("style") {
                apply_css(&css, &mut style, doc);
            }
            if let Some(kind) = el.get_attribute("data-rev-kind") {
                let id = el.get_attribute("data-rev-id").and_then(|v| v.parse::<u32>().ok()).unwrap_or(0);
                let author = el.get_attribute("data-rev-author").unwrap_or_default();
                let date = el.get_attribute("data-rev-date").unwrap_or_default();
                let rk = if kind == "ins" { RevKind::Ins } else { RevKind::Del };
                style.revision = Some(Revision { kind: rk, id, author, date });
            }
            if let Some(id) = el.get_attribute("data-fmt-id").and_then(|v| v.parse::<u32>().ok()) {
                let mut oldp = FormatPatch::default();
                if let Some(v) = el.get_attribute("data-fmt-b") { oldp.bold = Some(v == "1"); }
                if let Some(v) = el.get_attribute("data-fmt-i") { oldp.italic = Some(v == "1"); }
                if let Some(v) = el.get_attribute("data-fmt-u") { oldp.underline = Some(v == "1"); }
                if let Some(v) = el.get_attribute("data-fmt-s") { oldp.strike = Some(v == "1"); }
                if let Some(v) = el.get_attribute("data-fmt-c") { oldp.color = Some(if v.is_empty() { None } else { Some(v) }); }
                if let Some(v) = el.get_attribute("data-fmt-f") { oldp.font = Some(if v.is_empty() { None } else { Some(v) }); }
                if let Some(v) = el.get_attribute("data-fmt-sz") { oldp.size = Some(if v.is_empty() { None } else { v.parse::<f32>().ok() }); }
                if let Some(v) = el.get_attribute("data-fmt-h") { oldp.highlight = Some(if v.is_empty() { None } else { Some(v) }); }
                style.format_rev = Some(FormatRev {
                    id,
                    author: el.get_attribute("data-fmt-author").unwrap_or_default(),
                    date: el.get_attribute("data-fmt-date").unwrap_or_default(),
                    old: oldp,
                });
            }
            let children = el.child_nodes();
            for i in 0..children.length() {
                if let Some(child) = children.item(i) {
                    walk_inline(&child, &style, runs, doc);
                }
            }
            if !cmt_ids.is_empty() {
                for r in &mut runs[cmt_start..] {
                    if r.text.is_empty() {
                        continue;
                    }
                    for id in &cmt_ids {
                        if !r.comments.contains(id) {
                            r.comments.push(*id);
                        }
                    }
                }
            }
        }
        _ => {}
    }
}

fn finish_paragraph(p: &mut Paragraph, doc: &Document) {
    // Trailing line breaks come from browser placeholders (<br>) - drop them.
    loop {
        match p.runs.last_mut() {
            Some(run) if run.text.ends_with('\n') => {
                run.text.pop();
                if run.text.is_empty() {
                    p.runs.pop();
                }
            }
            _ => break,
        }
    }
    for run in &mut p.runs {
        if let Some(c) = &run.color {
            if c.eq_ignore_ascii_case(DEFAULT_COLOR) {
                run.color = None;
            }
        }
        if let Some(sz) = run.size {
            if (sz - doc.font_size).abs() < 0.05 {
                run.size = None;
            }
        }
        if let Some(f) = &run.font {
            if f.eq_ignore_ascii_case(&doc.font_family) {
                run.font = None;
            }
        }
    }
    p.normalize();
}

/// Farbe eines CSS-Rahmenwerts wie `1.5px solid #c0504d` oder `1px solid rgb(192, 80, 77)`.
fn parse_border_color(value: &str) -> Option<String> {
    let v = value.trim();
    if v.eq_ignore_ascii_case("none") || v.starts_with("0") {
        return None;
    }
    if let Some(i) = v.find('#') {
        let hex = v[i..].split([' ', ';']).next().unwrap_or("");
        return parse_css_color(hex);
    }
    if let Some(i) = v.find("rgb(") {
        let rest = &v[i..];
        if let Some(j) = rest.find(')') {
            return parse_css_color(&rest[..=j]);
        }
    }
    None
}

fn parse_paragraph(el: &Element, doc: &Document) -> Paragraph {
    let mut p = Paragraph::new();
    if let Some(css) = el.get_attribute("style") {
        for decl in css.split(';') {
            let Some((prop, value)) = decl.split_once(':') else { continue };
            match prop.trim().to_ascii_lowercase().as_str() {
                "text-align" => {
                    p.align = match value.trim() {
                        "center" => Align::Center,
                        "right" => Align::Right,
                        "justify" => Align::Justify,
                        _ => Align::Left,
                    }
                }
                "margin-left" => {
                    if let Some(px) = value.trim().strip_suffix("px").and_then(|v| v.trim().parse::<f32>().ok()) {
                        p.indent = ((px / 28.0).round() as i32).clamp(0, 4) as u8;
                    }
                }
                // Absatzrahmen nicht verlieren, wenn der Browser den Absatz
                // nach einer Eingabe neu einliest (z. B. Rahmen aus .docx).
                "border" | "border-color" | "border-top" | "border-top-color" => {
                    if let Some(c) = parse_border_color(value) {
                        p.border = Some(c);
                    }
                }
                _ => {}
            }
        }
    }
    if let Some(marker) = el.get_attribute("data-marker") {
        let m = marker.trim();
        p.list = if m.is_empty() || m == "•" {
            if m.is_empty() {
                ListKind::None
            } else {
                ListKind::Bullet
            }
        } else {
            ListKind::Number
        };
    }
    if el.get_attribute("data-break").as_deref() == Some("1") {
        p.break_before = true;
    }
    if let Some(sid) = el.get_attribute("data-style") {
        if !sid.is_empty() {
            p.style = Some(sid);
        }
    }
    if let Some(id) = el.get_attribute("data-pfmt-id").and_then(|v| v.parse::<u32>().ok()) {
        let mut old = ParaFormatPatch::default();
        if let Some(a) = el.get_attribute("data-pfmt-align") {
            old.align = Some(match a.as_str() {
                "center" => Align::Center,
                "right" => Align::Right,
                "justify" => Align::Justify,
                _ => Align::Left,
            });
        }
        if let Some(st) = el.get_attribute("data-pfmt-style") {
            old.style = Some(if st.is_empty() { None } else { Some(st) });
        }
        p.format_rev = Some(ParaFormatRev {
            id,
            author: el.get_attribute("data-pfmt-author").unwrap_or_default(),
            date: el.get_attribute("data-pfmt-date").unwrap_or_default(),
            old,
        });
    }
    if let Some(id) = el.get_attribute("data-mark-id").and_then(|v| v.parse::<u32>().ok()) {
        let kind = if el.get_attribute("data-mark-kind").as_deref() == Some("del") { RevKind::Del } else { RevKind::Ins };
        p.mark_rev = Some(MarkRev {
            kind,
            id,
            author: el.get_attribute("data-mark-author").unwrap_or_default(),
            date: el.get_attribute("data-mark-date").unwrap_or_default(),
            old_paras: Vec::new(),
        });
    }
    let style = StyleState::from_doc(doc);
    let children = el.child_nodes();
    for i in 0..children.length() {
        if let Some(child) = children.item(i) {
            if child.node_type() == Node::TEXT_NODE {
                let text = child.text_content().unwrap_or_default();
                if !text.is_empty() {
                    p.runs.push(style.to_run(text));
                }
            } else {
                walk_inline(&child, &style, &mut p.runs, doc);
            }
        }
    }
    finish_paragraph(&mut p, doc);
    p
}

fn push_sheet_blocks(body: &Element, sheet_marker: Option<bool>, blocks: &mut Vec<(Element, Option<bool>)>) {
    let cc = body.child_nodes();
    let mut first = true;
    for i in 0..cc.length() {
        let Some(n) = cc.item(i) else { continue };
        if n.node_type() != Node::ELEMENT_NODE {
            continue;
        }
        let el: Element = n.unchecked_into();
        let tag = el.tag_name();
        if tag != "P" && tag != "DIV" && tag != "TABLE" {
            continue;
        }
        blocks.push((el, if first { sheet_marker } else { None }));
        first = false;
    }
}

/// Read paragraphs and tables from the editable page (all sheets, in order).
fn parse_page(page: &HtmlElement, doc: &Document) -> (Vec<Paragraph>, Vec<Table>) {
    let mut blocks: Vec<(Element, Option<bool>)> = Vec::new();
    let children = page.child_nodes();
    for i in 0..children.length() {
        let Some(node) = children.item(i) else { continue };
        if node.node_type() != Node::ELEMENT_NODE {
            continue;
        }
        let el: Element = node.unchecked_into();
        let cls = el.get_attribute("class").unwrap_or_default();
        let has = |name: &str| cls.split_whitespace().any(|c| c == name);
        if has("w-sheet") {
            let auto = el.get_attribute("data-auto").as_deref() == Some("1");
            if let Ok(bodies) = el.query_selector_all(".w-body") {
                for bi in 0..bodies.length() {
                    let Some(body) = bodies.item(bi).and_then(|n| n.dyn_into::<Element>().ok()) else { continue };
                    push_sheet_blocks(&body, if bi == 0 { Some(auto) } else { None }, &mut blocks);
                }
            }
        } else if has("w-body") {
            push_sheet_blocks(&el, None, &mut blocks);
        } else if el.tag_name() == "P" || el.tag_name() == "DIV" || el.tag_name() == "TABLE" {
            blocks.push((el, None));
        }
    }
    let mut paras: Vec<Paragraph> = Vec::new();
    let mut tables: Vec<Table> = Vec::new();
    for (el, sheet_marker) in blocks {
        let tag = el.tag_name();
        if tag == "TABLE" {
            let mut rows: Vec<Vec<String>> = Vec::new();
            let mut merges: Vec<Merge> = Vec::new();
            if let Ok(trs) = el.query_selector_all("tr") {
                for ti in 0..trs.length() {
                    let Some(tn) = trs.item(ti) else { continue };
                    let tr: Element = tn.unchecked_into();
                    let mut row: Vec<String> = Vec::new();
                    if let Ok(cells) = tr.query_selector_all("th,td") {
                        for ci in 0..cells.length() {
                            if let Some(cn) = cells.item(ci) {
                                let ce: Element = cn.unchecked_into();
                                let text = ce.text_content().unwrap_or_default();
                                let rs = ce.get_attribute("rowspan").and_then(|v| v.parse::<usize>().ok()).unwrap_or(1).clamp(1, 50);
                                let cs = ce.get_attribute("colspan").and_then(|v| v.parse::<usize>().ok()).unwrap_or(1).clamp(1, 20);
                                let col = row.len();
                                let r_idx = rows.len();
                                row.push(text.trim_end_matches('\n').to_string());
                                for _ in 1..cs {
                                    row.push(String::new());
                                }
                                if rs > 1 || cs > 1 {
                                    merges.push(Merge { r: r_idx, c: col, rs, cs });
                                }
                            }
                        }
                    }
                    if !row.is_empty() {
                        rows.push(row);
                    }
                }
            }
            if !rows.is_empty() {
                let header = el.get_attribute("data-header").as_deref() != Some("0");
                let border = match el.get_attribute("data-border").as_deref() {
                    Some("none") => "none",
                    Some("outer") => "outer",
                    Some("horizontal") => "horizontal",
                    _ => "",
                }
                .to_string();
                let repeat_header = el.get_attribute("data-repeat").as_deref() == Some("1");
                let mut t = Table { after: paras.len().saturating_sub(1), rows, header, merges, border, repeat_header };
                t.clamp_merges();
                tables.push(t);
            }
            continue;
        }
        let mut p = if el.get_attribute("data-toc-level").is_some() {
            // Verzeichnis-Eintrag: Text und Metadaten aus den Datenattributen,
            // damit Seitenzahl und Sprungziel erhalten bleiben.
            let level = el.get_attribute("data-toc-level").and_then(|v| v.parse::<u8>().ok()).unwrap_or(1);
            Paragraph {
                runs: vec![Run::plain(el.get_attribute("data-toc-text").unwrap_or_default())],
                style: Some("toc".to_string()),
                indent: level.min(3),
                toc_level: Some(level),
                toc_target: el.get_attribute("data-toc-target").and_then(|v| v.parse::<usize>().ok()),
                toc_page: el.get_attribute("data-toc-page").and_then(|v| v.parse::<u32>().ok()),
                ..Default::default()
            }
        } else {
            parse_paragraph(&el, doc)
        };
        if let Some(auto) = sheet_marker {
            if !paras.is_empty() && !auto {
                p.break_before = true;
            }
        }
        paras.push(p);
    }
    (paras, tables)
}

fn node_is_br(node: &Node) -> bool {
    node.node_type() == Node::ELEMENT_NODE && node.node_name() == "BR"
}

/// Text length of a DOM node inside a paragraph (BR counts as one character).
fn text_len_node(node: &Node) -> usize {
    match node.node_type() {
        Node::TEXT_NODE => node.text_content().map(|t| t.chars().count()).unwrap_or(0),
        Node::ELEMENT_NODE => {
            // <br> is only used as a placeholder inside empty paragraphs and
            // has no equivalent character in the flat document text.
            if node_is_br(node) {
                return 0;
            }
            // Fußnotenmarken haben wie im Modell keine Zeichen.
            if let Ok(el) = node.clone().dyn_into::<Element>() {
                let cls = el.get_attribute("class").unwrap_or_default();
                // Fußnotenmarken und die Seitenzahl/Füllpunkte der
                // Verzeichnis-Einträge stehen nicht im Modelltext.
                if cls
                    .split_whitespace()
                    .any(|c| c == "w-fnref" || c == "w-toc-page" || c == "w-toc-dots" || c == "w-cmt-point" || c == "w-rev-note")
                {
                    return 0;
                }
            }
            let children = node.child_nodes();
            let mut len = 0;
            for i in 0..children.length() {
                if let Some(c) = children.item(i) {
                    len += text_len_node(&c);
                }
            }
            len
        }
        _ => 0,
    }
}

fn point_offset_rec(node: &Node, target: &Node, offset: u32, acc: &mut usize) -> bool {
    if node.is_same_node(Some(target)) {
        match node.node_type() {
            Node::TEXT_NODE => {
                let len = text_len_node(node);
                *acc += (offset as usize).min(len);
            }
            Node::ELEMENT_NODE => {
                let children = node.child_nodes();
                for i in 0..offset.min(children.length()) {
                    if let Some(c) = children.item(i) {
                        *acc += text_len_node(&c);
                    }
                }
            }
            _ => {}
        }
        return true;
    }
    if node.node_type() == Node::TEXT_NODE || node_is_br(node) {
        return false;
    }
    let children = node.child_nodes();
    for i in 0..children.length() {
        let Some(c) = children.item(i) else { continue };
        if c.is_same_node(Some(target)) || c.contains(Some(target)) {
            return point_offset_rec(&c, target, offset, acc);
        }
        *acc += text_len_node(&c);
    }
    false
}

/// All paragraph elements of the document in reading order (across all pages).
fn paragraph_nodes(page: &HtmlElement) -> Vec<(Node, usize)> {
    let mut out = Vec::new();
    let len_of = |el: &Element, fallback: &Node| -> usize {
        el.get_attribute("data-len")
            .and_then(|v| v.parse::<usize>().ok())
            .unwrap_or_else(|| text_len_node(fallback))
    };
    let children = page.child_nodes();
    for i in 0..children.length() {
        let Some(node) = children.item(i) else { continue };
        if node.node_type() != Node::ELEMENT_NODE {
            continue;
        }
        let el: Element = node.clone().unchecked_into();
        let cls = el.get_attribute("class").unwrap_or_default();
        let has = |name: &str| cls.split_whitespace().any(|c| c == name);
        if has("w-sheet") || has("w-body") {
            let bodies: Vec<Element> = if has("w-sheet") {
                el.query_selector_all(".w-body").ok().map(|l| (0..l.length()).filter_map(|i| l.item(i)).filter_map(|n| n.dyn_into::<Element>().ok()).collect()).unwrap_or_default()
            } else {
                vec![el]
            };
            for b in bodies {
                let cc = b.child_nodes();
                for j in 0..cc.length() {
                    let Some(ch) = cc.item(j) else { continue };
                    if ch.node_type() != Node::ELEMENT_NODE {
                        continue;
                    }
                    let ce: Element = ch.clone().unchecked_into();
                    let tag = ce.tag_name();
                    if tag == "P" || tag == "DIV" {
                        let len = len_of(&ce, &ch);
                        out.push((ch, len));
                    }
                }
            }
        } else {
            let tag = el.tag_name();
            if tag == "P" || tag == "DIV" {
                let len = len_of(&el, &node);
                out.push((node, len));
            }
        }
    }
    out
}

fn dom_point_offset(page: &HtmlElement, node: &Node, offset: u32) -> Option<usize> {
    let paras = paragraph_nodes(page);
    if paras.is_empty() {
        return Some(0);
    }
    let doc = dom::doc();
    let mut flat = 0usize;
    let mut total = 0usize;
    for (p, len) in &paras {
        let len = *len;
        let start = flat;
        total = start + len;
        flat += len + 1;
        let Ok(r) = doc.create_range() else { continue };
        r.select_node_contents(p);
        let cmp = r.compare_point(node, offset).ok()?; // -1 before, 0 inside, 1 after
        if cmp < 0 {
            return Some(start);
        }
        if cmp == 0 {
            let mut acc = 0usize;
            if point_offset_rec(p, node, offset, &mut acc) {
                return Some(start + acc);
            }
            return Some(start);
        }
    }
    Some(total)
}

fn node_in_table(node: &Node) -> bool {
    let start: Option<Element> = match node.node_type() {
        Node::TEXT_NODE => node.parent_element(),
        Node::ELEMENT_NODE => node.unchecked_ref::<Element>().parent_element(),
        _ => None,
    };
    let mut cur = start;
    while let Some(e) = cur {
        let cls = e.get_attribute("class").unwrap_or_default();
        if cls.split_whitespace().any(|c| c == "w-table") {
            return true;
        }
        let tag = e.tag_name();
        if tag == "P" || tag == "DIV" || tag == "BODY" {
            return false;
        }
        cur = e.parent_element();
    }
    false
}

/// Liegt der Knoten im Fußnotenbereich (nicht im Seitentext)?
fn node_in_footnote(node: &Node) -> bool {
    let mut cur: Option<Element> = match node.node_type() {
        Node::TEXT_NODE => node.parent_element(),
        Node::ELEMENT_NODE => Some(node.unchecked_ref::<Element>().clone()),
        _ => None,
    };
    while let Some(e) = cur {
        let cls = e.get_attribute("class").unwrap_or_default();
        if cls.split_whitespace().any(|c| c == "w-fn-area" || c == "w-fn-text") {
            return true;
        }
        if e.tag_name() == "BODY" {
            return false;
        }
        cur = e.parent_element();
    }
    false
}

/// Fußnoten-Kennung eines DOM-Knotens (Marke oder Fußnotentext).
fn fn_id_from_node(node: &Node) -> Option<u32> {
    let mut cur: Option<Element> = match node.node_type() {
        Node::TEXT_NODE => node.parent_element(),
        Node::ELEMENT_NODE => Some(node.unchecked_ref::<Element>().clone()),
        _ => None,
    };
    while let Some(e) = cur {
        let cls = e.get_attribute("class").unwrap_or_default();
        if cls.split_whitespace().any(|c| c == "w-fn-text" || c == "w-fnref") {
            if let Some(id) = e.get_attribute("data-fn").and_then(|v| v.parse::<u32>().ok()) {
                return Some(id);
            }
        }
        if e.tag_name() == "BODY" || e.tag_name() == "P" {
            break;
        }
        cur = e.parent_element();
    }
    None
}

fn selection_fn_id() -> Option<u32> {
    let sel = dom::win().get_selection().ok()??;
    let anchor = sel.anchor_node()?;
    if let Some(id) = fn_id_from_node(&anchor) {
        return Some(id);
    }
    let focus = sel.focus_node()?;
    fn_id_from_node(&focus)
}

fn selection_in_fn_text() -> Option<u32> {
    let sel = dom::win().get_selection().ok()??;
    let node = sel.anchor_node()?;
    let mut cur: Option<Element> = match node.node_type() {
        Node::TEXT_NODE => node.parent_element(),
        Node::ELEMENT_NODE => Some(node.unchecked_ref::<Element>().clone()),
        _ => None,
    };
    while let Some(e) = cur {
        let cls = e.get_attribute("class").unwrap_or_default();
        if cls.split_whitespace().any(|c| c == "w-fn-text") {
            return e.get_attribute("data-fn").and_then(|v| v.parse::<u32>().ok());
        }
        if e.tag_name() == "BODY" {
            break;
        }
        cur = e.parent_element();
    }
    None
}

/// Current selection as flat character offsets, if it is inside the page text
/// (selections inside table cells are handled by the browser and return None).
pub fn page_selection(page: &HtmlElement) -> Option<(usize, usize)> {
    let win = dom::win();
    let sel = win.get_selection().ok()??;
    if sel.range_count() == 0 {
        return None;
    }
    let range: Range = sel.get_range_at(0).ok()?;
    let anchor = sel.anchor_node()?;
    let focus = sel.focus_node()?;
    if !page.contains(Some(&anchor)) || !page.contains(Some(&focus)) {
        return None;
    }
    if node_in_table(&anchor) || node_in_table(&focus) {
        return None;
    }
    if node_in_footnote(&anchor) || node_in_footnote(&focus) {
        return None;
    }
    let start = dom_point_offset(page, &range.start_container().ok()?, range.start_offset().unwrap_or(0))?;
    let end = dom_point_offset(page, &range.end_container().ok()?, range.end_offset().unwrap_or(0))?;
    Some(if start <= end { (start, end) } else { (end, start) })
}

fn point_in_node(node: &Node, mut off: usize) -> (Node, u32) {
    if node.node_type() == Node::TEXT_NODE {
        let len = text_len_node(node);
        return (node.clone(), off.min(len) as u32);
    }
    if node_is_br(node) {
        return (node.clone(), 0);
    }
    let children = node.child_nodes();
    for i in 0..children.length() {
        let Some(c) = children.item(i) else { continue };
        let len = text_len_node(&c);
        if len == 0 {
            continue;
        }
        if off <= len {
            return point_in_node(&c, off);
        }
        off -= len;
    }
    (node.clone(), 0)
}

fn locate_dom_point(page: &HtmlElement, flat: usize) -> (Node, u32) {
    let paras = paragraph_nodes(page);
    let mut remaining = flat;
    for (p, len) in &paras {
        let len = *len;
        if remaining <= len {
            return point_in_node(p, remaining);
        }
        remaining -= len + 1;
    }
    if let Some((p, len)) = paras.last() {
        return point_in_node(p, *len);
    }
    (page.clone().into(), 0)
}

/// Put the browser selection at the flat character range and focus the page.
fn restore_selection(start: usize, end: usize) {
    let Some(page) = dom::el_by_id::<HtmlElement>("w-page") else { return };
    let _ = page.focus();
    let (sn, so) = locate_dom_point(&page, start);
    let (en, eo) = locate_dom_point(&page, end.max(start));
    let Ok(range) = dom::doc().create_range() else { return };
    if range.set_start(&sn, so).is_err() || range.set_end(&en, eo).is_err() {
        return;
    }
    if let Ok(Some(sel)) = dom::win().get_selection().map(|s| s) {
        let _ = sel.remove_all_ranges();
        let _ = sel.add_range(&range);
    }
}

/// Re-render the page from the model and restore the selection.
static FAST_OPEN_VIS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn mark_many_pages(page: &HtmlElement) {
    // Nur unmittelbar beim Öffnen eines großen Dokuments außerhalb des
    // Sichtbereichs nicht mitlayouten; danach wird die Seite wieder normal
    // aufgebaut, damit Textsuche und Seitenmessungen den ganzen Inhalt sehen.
    let many = FAST_OPEN_VIS.load(std::sync::atomic::Ordering::SeqCst)
        && page.query_selector_all(".w-sheet").map(|l| l.length()).unwrap_or(0) > 4;
    let cl = page.class_list();
    let _ = if many { cl.add_1("w-many") } else { cl.remove_1("w-many") };
}

fn render_page(app: &mut App, sel: (usize, usize)) {
    let view_doc = tracked_view_doc(&app.writer.doc, &app.writer.track_view);
    let html = pages_html_sel(&view_doc, true, app.writer.img_sel, &app.writer.track_view);
    if let Some(page) = dom::el_by_id::<HtmlElement>("w-page") {
        page.set_inner_html(&html);
        mark_many_pages(&page);
    }
    app.writer.sel = (sel.0.min(app.writer.doc.total_chars()), sel.1.min(app.writer.doc.total_chars()));
    sync_comment_view(app);
    restore_selection(app.writer.sel.0, app.writer.sel.1);
    sync_toolbar(&app.writer);
    update_status(&app.writer);
    refresh_spell_highlights(app);
}

pub fn autosave(app: &App) {
    dom::storage_set(STORE_WRITER, &app.writer.doc.to_json());
    crate::collab::touch();
}

/// Genauere Menüband-Anpassung etwas später (einmalig 150 ms nach dem Öffnen).
fn schedule_fit_ribbon_later() {
    let cb = Closure::once_into_js(move || {
        FAST_OPEN_VIS.store(false, std::sync::atomic::Ordering::SeqCst);
        if let Some(page) = dom::el_by_id::<HtmlElement>("w-page") {
            let _ = page.class_list().remove_1("w-many");
        }
        crate::fit_ribbon();
    });
    let _ = dom::win().set_timeout_with_callback_and_timeout_and_arguments_0(cb.unchecked_ref(), 500);
}

/// Bei sehr großen Dokumenten wird der lokale Entwurf während schnellen
/// Tippens leicht verzögert gespeichert; kleine Dokumente bleiben sofort.
fn schedule_autosave_large() {
    let gen = AUTOSAVE_GEN.fetch_add(1, Ordering::SeqCst) + 1;
    let cb = Closure::once_into_js(move || {
        if AUTOSAVE_GEN.load(Ordering::SeqCst) == gen {
            crate::with_app(|app| autosave(app));
        }
    });
    let _ = dom::win().set_timeout_with_callback_and_timeout_and_arguments_0(cb.unchecked_ref(), 140);
}

// ---------------------------------------------------------------------------
// Event handlers
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// Rechtschreibprüfung (offline, eigene Wortliste + eigenes Wörterbuch)
// ---------------------------------------------------------------------------

fn save_dictionary(st: &WriterState) {
    if let Ok(json) = serde_json::to_string(&st.spell_dict) {
        dom::storage_set(STORE_DICTIONARY, &json);
    }
}

fn set_spell_highlight_js(ranges: js_sys::Array) {
    let f = js_sys::Function::new_with_args(
        "ranges",
        "if (window.CSS && CSS.highlights) { if (ranges.length) { CSS.highlights.set('wspell', new Highlight(...ranges)); } else { CSS.highlights.delete('wspell'); } }",
    );
    let _ = f.call1(&JsValue::NULL, &ranges);
}

fn clear_spell_highlights() {
    set_spell_highlight_js(js_sys::Array::new());
}

/// Aktualisiert die roten Wellenlinien (CSS Custom Highlight API) und die
/// Fehlerliste. Das DOM wird nicht verändert, deshalb bleibt der Schreibzeiger
/// beim Tippen stehen und die Darstellung kostet keinen Neuaufbau der Seite.
#[derive(Clone, Copy, PartialEq, Eq)]
enum SpellMode {
    Full,
    VisibleKeepAfter,
    VisibleDropAfter,
}

/// Liefert den Absatzbereich, der im Writer-Fenster sichtbar ist (mit kleinem
/// Rand). Für große Dokumente wird nur dieser Bereich geprüft.
fn visible_para_range(app: &App) -> Option<(usize, usize)> {
    let n = app.writer.doc.paragraphs.len();
    if n == 0 {
        return None;
    }
    let f = js_sys::Function::new_with_args(
        "",
        r#"var page=document.getElementById('w-page');var sc=document.getElementById('w-scroll');
if(!page||!sc)return null;
var list=page.querySelectorAll('.w-p[data-pi]');var len=list.length;
if(!len)return null;
var sr=sc.getBoundingClientRect();var margin=140;
var top=sr.top-margin,bottom=sr.bottom+margin;
function rect(i){return list[i].getBoundingClientRect();}
var lo=0,hi=len;while(lo<hi){var m=(lo+hi)>>1;if(rect(m).bottom<top)lo=m+1;else hi=m;}
var first=lo;
lo=0;hi=len;while(lo<hi){var m=(lo+hi)>>1;if(rect(m).top<=bottom)lo=m+1;else hi=m;}
var last=lo-1;
if(first>=len||last<0||last<first)return null;
var a=parseInt(list[first].getAttribute('data-pi'),10),b=parseInt(list[last].getAttribute('data-pi'),10);
if(isNaN(a)||isNaN(b))return null;return [a,b];"#,
    );
    if let Ok(res) = f.call0(&JsValue::NULL) {
        if !res.is_null() {
            if let Ok(arr) = res.dyn_into::<js_sys::Array>() {
                if let (Some(a), Some(b)) = (arr.get(0).as_f64(), arr.get(1).as_f64()) {
                    let a = (a.max(0.0) as usize).min(n - 1);
                    let b = (b.max(0.0) as usize).min(n - 1);
                    if a <= b {
                        return Some((a, b));
                    }
                }
            }
        }
    }
    // Rückfall: um den Schreibzeiger herum prüfen.
    let (sp, _) = app.writer.doc.locate(app.writer.sel.0.min(app.writer.doc.total_chars()));
    Some((sp.saturating_sub(3), (sp + 3).min(n - 1)))
}

/// Aktualisiert die roten Wellenlinien (CSS Custom Highlight API) und die
/// Fehlerliste. Das DOM wird nicht verändert, deshalb bleibt der Schreibzeiger
/// beim Tippen stehen und die Darstellung kostet keinen Neuaufbau der Seite.
pub fn refresh_spell_highlights(app: &mut App) {
    refresh_spell_highlights_impl(app, SpellMode::Full);
}

/// Prüft nur die sichtbaren Absätze; Fehler außerhalb bleiben bei unverändertem
/// Dokument (Scrollen) erhalten und werden beim Tippen nach dem Bearbeitungspunkt
/// verworfen, damit keine veralteten Offsets stehen bleiben.
pub fn refresh_spell_highlights_visible(app: &mut App) {
    refresh_spell_highlights_impl(app, SpellMode::VisibleDropAfter);
}

fn refresh_spell_highlights_visible_scroll(app: &mut App) {
    refresh_spell_highlights_impl(app, SpellMode::VisibleKeepAfter);
}

fn refresh_spell_highlights_impl(app: &mut App, mode: SpellMode) {
    let t0 = dom::now_ms();
    let lang = crate::i18n::current();
    // Deutsch und Englisch werden geprüft; Russisch bleibt vorerst aus.
    let spellcheck = app.writer.spellcheck && spell::is_supported(lang);
    let winv = JsValue::from(dom::win());
    if !spellcheck {
        app.writer.spell_errors.clear();
        clear_spell_highlights();
        let _ = js_sys::Reflect::set(&winv, &JsValue::from_str("__strudelSpellMs"), &JsValue::from_f64(dom::now_ms() - t0));
        let _ = js_sys::Reflect::set(&winv, &JsValue::from_str("__strudelSpellErrors"), &JsValue::from_f64(0.0));
        let _ = js_sys::Reflect::set(&winv, &JsValue::from_str("__strudelSpellScope"), &JsValue::from_str("off"));
        let _ = js_sys::Reflect::set(&winv, &JsValue::from_str("__strudelSpellParas"), &JsValue::from_f64(0.0));
        return;
    }
    let doc = &app.writer.doc;
    let nparas = doc.paragraphs.len();
    let (mut errs, scope, checked_paras) = match mode {
        SpellMode::Full => (
            spell::check_document_in(lang, doc, &app.writer.spell_dict, &app.writer.spell_ignored_words),
            "full",
            nparas,
        ),
        SpellMode::VisibleDropAfter | SpellMode::VisibleKeepAfter => {
            let (start, end) = visible_para_range(app).unwrap_or((0, nparas.saturating_sub(1)));
            let fresh = spell::check_paragraph_range_in(
                lang,
                doc,
                start,
                end,
                &app.writer.spell_dict,
                &app.writer.spell_ignored_words,
            );
            // Fehler vor dem sichtbaren Bereich hatten unveränderte Offsets;
            // beim Scrollen bleiben auch die Fehler danach gültig. Beim Tippen
            // werden Fehler nach dem Bereich verworfen (Offsets könnten sich
            // verschoben haben) und beim nächsten Sichtbarwerden neu geprüft.
            let mut merged: Vec<SpellError> = app
                .writer
                .spell_errors
                .iter()
                .filter(|e| {
                    let (pi, _) = doc.locate(e.start.min(doc.total_chars()));
                    pi < start || (mode == SpellMode::VisibleKeepAfter && pi > end)
                })
                .cloned()
                .collect();
            merged.extend(fresh);
            merged.sort_by_key(|e| e.start);
            (merged, "visible", end.saturating_sub(start) + 1)
        }
    };
    if !app.writer.spell_ignored_at.is_empty() {
        let ignored_at = &app.writer.spell_ignored_at;
        errs.retain(|e| {
            let wl = e.word.to_lowercase();
            !ignored_at.iter().any(|(s, w)| *s == e.start && *w == wl)
        });
    }
    let core_ms = dom::now_ms() - t0;
    app.writer.spell_errors = errs.clone();
    let _ = js_sys::Reflect::set(&winv, &JsValue::from_str("__strudelSpellMs"), &JsValue::from_f64(core_ms));
    let _ = js_sys::Reflect::set(&winv, &JsValue::from_str("__strudelSpellCoreMs"), &JsValue::from_f64(core_ms));
    let _ = js_sys::Reflect::set(&winv, &JsValue::from_str("__strudelSpellErrors"), &JsValue::from_f64(errs.len() as f64));
    let _ = js_sys::Reflect::set(&winv, &JsValue::from_str("__strudelSpellScope"), &JsValue::from_str(scope));
    let _ = js_sys::Reflect::set(&winv, &JsValue::from_str("__strudelSpellParas"), &JsValue::from_f64(checked_paras as f64));
    let tmap = dom::now_ms();
    let Some(page) = dom::el_by_id::<HtmlElement>("w-page") else {
        clear_spell_highlights();
        return;
    };
    let d = dom::doc();
    let mut ranges = js_sys::Array::new();
    // Schneller Weg: jeden Fehler direkt über seinen Absatz (data-pi) finden.
    // Das vermeidet das Durchsuchen aller Absätze samt Textlängenberechnung.
    let mut fast_ok = true;
    for err in &errs {
        let (pi, _) = app.writer.doc.locate(err.start);
        let base = app.writer.doc.para_range(pi).0;
        let local_start = err.start.saturating_sub(base);
        let local_end = err.end.saturating_sub(base);
        let Some(pnode) = page.query_selector(&format!(".w-p[data-pi=\"{pi}\"]")).ok().flatten() else {
            fast_ok = false;
            break;
        };
        let node: &Node = pnode.unchecked_ref();
        let (sn, so) = point_in_node(node, local_start);
        let (en, eo) = point_in_node(node, local_end);
        let Ok(r) = d.create_range() else { continue };
        if r.set_start(&sn, so).is_ok() && r.set_end(&en, eo).is_ok() {
            ranges.push(&JsValue::from(r));
        }
    }
    if !fast_ok {
        // Rückfallweg für Absätze ohne data-pi (z. B. Verzeichnis-Einträge).
        ranges = js_sys::Array::new();
        let paras = paragraph_nodes(&page);
        let mut err_idx = 0usize;
        let mut flat = 0usize;
        for (pnode, len) in &paras {
            let len = *len;
            let p_end = flat + len;
            while err_idx < errs.len() && errs[err_idx].end <= p_end {
                let err = &errs[err_idx];
                err_idx += 1;
                if err.start < flat {
                    continue;
                }
                let (sn, so) = point_in_node(pnode, err.start - flat);
                let (en, eo) = point_in_node(pnode, err.end.saturating_sub(flat).min(len));
                let Ok(r) = d.create_range() else { continue };
                if r.set_start(&sn, so).is_ok() && r.set_end(&en, eo).is_ok() {
                    ranges.push(&JsValue::from(r));
                }
            }
            flat = p_end + 1;
        }
    }
    set_spell_highlight_js(ranges);
    let map_ms = dom::now_ms() - tmap;
    let total_ms = dom::now_ms() - t0;
    let _ = js_sys::Reflect::set(&winv, &JsValue::from_str("__strudelSpellMapMs"), &JsValue::from_f64(map_ms));
    let _ = js_sys::Reflect::set(&winv, &JsValue::from_str("__strudelSpellMs"), &JsValue::from_f64(total_ms));
    if mode == SpellMode::Full {
        let _ = js_sys::Reflect::set(&winv, &JsValue::from_str("__strudelSpellFullMs"), &JsValue::from_f64(total_ms));
        let _ = js_sys::Reflect::set(&winv, &JsValue::from_str("__strudelSpellFullCoreMs"), &JsValue::from_f64(core_ms));
        let _ = js_sys::Reflect::set(&winv, &JsValue::from_str("__strudelSpellFullMapMs"), &JsValue::from_f64(map_ms));
    } else {
        let _ = js_sys::Reflect::set(&winv, &JsValue::from_str("__strudelSpellVisibleMs"), &JsValue::from_f64(total_ms));
    }
}

/// Prüft nach einer kurzen Schreibpause. Während schnellen Tippens läuft kein
/// vollständiger Durchlauf; der Schreibzeiger wird nie angefasst.
fn schedule_spell_refresh_kind(typing: bool) {
    let gen = SPELL_GEN.fetch_add(1, Ordering::SeqCst) + 1;
    let cb = Closure::once_into_js(move || {
        if SPELL_GEN.load(Ordering::SeqCst) == gen {
            crate::with_app(|app| {
                if app.view == View::Writer {
                    if typing {
                        refresh_spell_highlights_visible(app);
                    } else {
                        refresh_spell_highlights_visible_scroll(app);
                    }
                    if app.writer.spell_open {
                        render_spell_ui(app);
                    }
                }
            });
        }
    });
    let _ = dom::win().set_timeout_with_callback_and_timeout_and_arguments_0(cb.unchecked_ref(), 180);
}

/// Nach einer Tipppause: nur sichtbare Absätze prüfen.
fn schedule_spell_refresh() {
    schedule_spell_refresh_kind(true);
}

/// Nach dem Scrollen: sichtbare Absätze prüfen, Dokument ist unverändert.
pub fn on_writer_scroll(app: &mut App) {
    if app.view != View::Writer || app.writer.tab == "file" {
        return;
    }
    if app.writer.spellcheck && spell::is_supported(crate::i18n::current()) {
        schedule_spell_refresh_kind(false);
    }
}

fn spell_flat_at_client(page: &HtmlElement, x: f64, y: f64) -> Option<usize> {
    let f = js_sys::Function::new_with_args(
        "x, y",
        "var r = document.caretRangeFromPoint ? document.caretRangeFromPoint(x, y) : null; return r ? [r.startContainer, r.startOffset] : null;",
    );
    let res = f.call2(&JsValue::NULL, &JsValue::from_f64(x), &JsValue::from_f64(y)).ok()?;
    let arr: js_sys::Array = res.dyn_into().ok()?;
    let node: Node = arr.get(0).dyn_into().ok()?;
    let off = arr.get(1).as_f64().unwrap_or(0.0) as u32;
    if !page.contains(Some(&node)) || node_in_table(&node) || node_in_footnote(&node) {
        return None;
    }
    dom_point_offset(page, &node, off)
}

fn spell_suggestions(word: &str, dict: &[String], limit: usize) -> Vec<String> {
    spell::suggestions_in(crate::i18n::current(), word, dict, limit)
}

fn spell_find_word_ranges(doc: &Document, word: &str) -> Vec<(usize, usize)> {
    spell::find_word_ranges_in(crate::i18n::current(), doc, word)
}

fn spell_ctx_html(ctx: &SpellCtx) -> String {
    let mut h = String::new();
    h.push_str(&format!("<div class=\"ctx-title\">{}</div>", crate::i18n::tr("Rechtschreibung")));
    if ctx.suggestions.is_empty() {
        h.push_str(&format!("<div class=\"ctx-note\">{}</div>", crate::i18n::tr("Keine Vorschläge")));
    } else {
        for (i, s) in ctx.suggestions.iter().enumerate() {
            h.push_str(&format!(
                "<button class=\"ctx-item ctx-sug\" data-action=\"writer:spell:ctx:rep:{i}\"><span class=\"ctx-ic\">{}</span><span>{}</span></button>",
                icon("check"),
                dom::esc(s)
            ));
        }
    }
    h.push_str("<div class=\"ctx-sep\"></div>");
    h.push_str(&format!(
        "<button class=\"ctx-item\" data-action=\"writer:spell:ctx:all\"><span class=\"ctx-ic\">{}</span><span>{}</span></button>",
        icon("redo"),
        crate::i18n::tr("Alle ersetzen")
    ));
    h.push_str(&format!(
        "<button class=\"ctx-item\" data-action=\"writer:spell:ctx:add\"><span class=\"ctx-ic\">{}</span><span>{}</span></button>",
        icon("save"),
        crate::i18n::tr("Zum Wörterbuch hinzufügen")
    ));
    h.push_str(&format!(
        "<button class=\"ctx-item\" data-action=\"writer:spell:ctx:ignore\"><span class=\"ctx-ic\">{}</span><span>{}</span></button>",
        icon("close"),
        crate::i18n::tr("Ignorieren")
    ));
    h
}

/// Rechtsklick auf ein markiertes Wort: liefert das fertige Kontextmenü.
pub fn spell_context_menu(app: &mut App, x: f64, y: f64) -> Option<String> {
    if app.writer.merge_view {
        return None;
    }
    let page = dom::el_by_id::<HtmlElement>("w-page")?;
    let flat = spell_flat_at_client(&page, x, y)?;
    let st = &mut app.writer;
    let err = st
        .spell_errors
        .iter()
        .find(|e| flat >= e.start && flat < e.end)
        .or_else(|| st.spell_errors.iter().find(|e| flat == e.end))
        .cloned()?;
    let sug = spell_suggestions(&err.word, &st.spell_dict, 3);
    let ctx = SpellCtx { word: err.word, start: err.start, end: err.end, suggestions: sug };
    let html = spell_ctx_html(&ctx);
    st.spell_ctx = Some(ctx);
    Some(html)
}

fn current_spell_error(st: &WriterState) -> Option<SpellError> {
    if st.spell_errors.is_empty() {
        return None;
    }
    let idx = st.spell_idx.min(st.spell_errors.len() - 1);
    st.spell_errors.get(idx).cloned()
}

fn set_spell_input_for_current(st: &mut WriterState) {
    st.spell_word_input = current_spell_error(st)
        .and_then(|e| spell_suggestions(&e.word, &st.spell_dict, 3).into_iter().next())
        .unwrap_or_default();
}

fn spell_step_after(app: &mut App, old_idx: usize) {
    let st = &mut app.writer;
    let len = st.spell_errors.len();
    st.spell_idx = if len == 0 { 0 } else { old_idx.min(len - 1) };
    set_spell_input_for_current(st);
    render_spell_ui(app);
}

fn spell_dialog_html(st: &WriterState) -> String {
    let len = st.spell_errors.len();
    let idx = if len == 0 { 0 } else { st.spell_idx.min(len - 1) };
    let cur = current_spell_error(st);
    let count = if len == 0 { "Fehler 0 von 0".to_string() } else { format!("Fehler {} von {}", idx + 1, len) };
    let lang_opts = [
        "Deutsch (Deutschland)",
        "Deutsch (Österreich)",
        "Deutsch (Schweiz)",
        "English (United States)",
        "English (United Kingdom)",
        "Русский (Россия)",
    ]
        .iter()
        .map(|l| format!("<option value=\"{l}\" data-i18n=\"off\"{}>{l}</option>", if *l == st.spell_lang { " selected" } else { "" }))
        .collect::<String>();
    let spell_on = spell::is_supported(crate::i18n::current());
    let mut main = String::new();
    if let Some(err) = &cur {
        let sug = spell_suggestions(&err.word, &st.spell_dict, 3);
        let sug_btns = if sug.is_empty() {
            "<span class=\"w-sp-nosug\">Keine Vorschläge</span>".to_string()
        } else {
            sug.iter()
                .enumerate()
                .map(|(i, s)| {
                    format!(
                        "<button class=\"w-sp-sug keep-focus\" data-action=\"writer:spell:sug:{i}\" title=\"Vorschlag in das Feld übernehmen\">{}</button>",
                        dom::esc(s)
                    )
                })
                .collect::<String>()
        };
        main.push_str(&format!(
            r##"  <div class="w-sp-current"><span>Nicht im Wörterbuch:</span><input id="w-sp-word" class="w-sp-in w-sp-word" data-field="w-sp-word" type="text" value="{}" spellcheck="false" autocomplete="off" aria-label="Wort oder Ersatz"></div>
  <div class="w-sp-sugs"><span class="w-sp-lbl">Vorschläge:</span>{}</div>
  <div class="w-sp-actions">
    <button class="btn primary keep-focus" data-action="writer:spell:change" title="Aktuelles Wort durch den Feldtext ersetzen">Ändern</button>
    <button class="btn keep-focus" data-action="writer:spell:change-all" title="Alle Vorkommen dieses Wortes ersetzen">Ändern alle</button>
    <button class="btn keep-focus" data-action="writer:spell:ignore" title="Dieses Vorkommen überspringen">Ignorieren</button>
    <button class="btn keep-focus" data-action="writer:spell:ignore-all" title="Alle Vorkommen dieses Wortes überspringen">Ignorieren alle</button>
    <button class="btn keep-focus" data-action="writer:spell:add" title="Dieses Wort in das eigene Wörterbuch aufnehmen">Hinzufügen</button>
  </div>
  <div class="w-sp-nav">
    <button class="btn keep-focus" data-action="writer:spell:prev" title="Vorheriger Fehler">‹ Zurück</button>
    <button class="btn keep-focus" data-action="writer:spell:next" title="Nächster Fehler">Weiter ›</button>
  </div>"##,
            dom::esc(&st.spell_word_input),
            sug_btns
        ));
    } else if !spell_on {
        main.push_str("<p id=\"w-sp-off\" class=\"w-sp-empty w-sp-off\">Die Rechtschreibprüfung ist für Deutsch und Englisch verfügbar. In Russisch sind die roten Wellenlinien aus.</p>");
    } else {
        main.push_str("<p id=\"w-sp-empty\" class=\"w-sp-empty\">Keine Rechtschreibfehler gefunden.</p>");
    }
    let mut dict = String::new();
    if st.spell_dict.is_empty() {
        dict.push_str("<span class=\"w-sp-dict-empty\">Noch keine eigenen Wörter. Mit „Hinzufügen“ wird das aktuelle Wort gespeichert.</span>");
    } else {
        for (i, w) in st.spell_dict.iter().enumerate() {
            dict.push_str(&format!(
                "<span class=\"w-sp-chip\" data-word=\"{}\">{}<button class=\"w-sp-chip-del keep-focus\" data-action=\"writer:spell:dict-del:{i}\" title=\"„{}“ aus dem Wörterbuch löschen\" aria-label=\"Wort löschen\">×</button></span>",
                dom::esc(w),
                dom::esc(w),
                dom::esc(w)
            ));
        }
    }
    format!(
        r##"<div class="modal-backdrop" data-action="writer:spell:close">
  <div id="w-spell-dialog" class="modal w-sp-dialog" data-action="modal:noop" role="dialog" aria-label="Rechtschreibung prüfen">
    <h3>Rechtschreibung prüfen</h3>
    <div class="w-sp-head">
      <span id="w-sp-count" class="w-sp-count">{count}</span>
      <label class="w-sp-lang"><span>Eigene Sprache / Wörterbuchsprache</span><select id="w-sp-lang" class="w-sp-in" data-field="w-sp-lang">{lang_opts}</select></label>
    </div>
{main}
    <div class="w-sp-dict">
      <div class="w-sp-dict-head">Eigenes Wörterbuch ({n})</div>
      <div class="w-sp-dict-list" id="w-sp-dict-list">{dict}</div>
    </div>
    <div class="w-sp-foot"><span class="w-sp-hint">Eigene Wörter liegen nur lokal im Browser (strudel.writer.dictionary).</span><button class="btn primary keep-focus" data-action="writer:spell:close">Schließen</button></div>
  </div>
</div>"##,
        count = count,
        lang_opts = lang_opts,
        main = main,
        n = st.spell_dict.len(),
        dict = dict,
    )
}

/// Zeichnet das Rechtschreibfenster in `#modal-root` (leert es, wenn zu).
pub fn render_spell_ui(app: &App) {
    if app.modal.is_some() {
        return;
    }
    if app.writer.spell_open {
        dom::set_html("modal-root", &spell_dialog_html(&app.writer));
    } else {
        dom::set_html("modal-root", "");
    }
}

fn spell_open(app: &mut App) {
    app.writer.spell_lang = crate::i18n::proofing_label().to_string();
    if app.writer.tab == "file" {
        app.writer.tab = "review".to_string();
    } else {
        app.writer.tab = "review".to_string();
    }
    refresh_spell_highlights(app);
    let st = &mut app.writer;
    let errs = st.spell_errors.clone();
    if errs.is_empty() {
        st.spell_idx = 0;
        st.spell_word_input.clear();
    } else {
        let pos = st.sel.0;
        st.spell_idx = errs.iter().position(|e| e.start >= pos).unwrap_or(0);
        set_spell_input_for_current(st);
    }
    st.spell_open = true;
    render(app);
    render_spell_ui(app);
}

fn spell_add_word(app: &mut App, word: &str) {
    let w = word.trim();
    if w.is_empty() {
        return;
    }
    let lower = w.to_lowercase();
    if app.writer.spell_dict.iter().any(|d| d.to_lowercase() == lower) {
        return;
    }
    app.writer.spell_dict.push(w.to_string());
    save_dictionary(&app.writer);
    refresh_spell_highlights(app);
    dom::toast(&format!("„{w}“ wurde zum Wörterbuch hinzugefügt."));
}

fn spell_replace_all_word(app: &mut App, old_word: &str, repl: &str) -> usize {
    if repl.trim().is_empty() || repl.trim() == old_word {
        return 0;
    }
    let ranges = spell_find_word_ranges(&app.writer.doc, old_word);
    if ranges.is_empty() {
        return 0;
    }
    push_undo(app);
    let mut changed = false;
    let mut n = 0usize;
    for (s, e) in ranges.iter().rev() {
        if app.writer.doc.replace_range(*s, *e, repl) {
            changed = true;
            n += 1;
        }
    }
    if !changed {
        app.writer.undo.pop();
        return 0;
    }
    app.writer.doc.normalize();
    app.writer.saved_label = "Ungespeicherte Änderung".into();
    app.writer.sel = (0, 0);
    app.writer.pending = FormatPatch::default();
    app.writer.pending_at = None;
    render_page(app, (0, 0));
    autosave(app);
    n
}

fn spell_replace_one(app: &mut App, start: usize, end: usize, repl: &str, old_word: &str) -> bool {
    let repl = repl.trim();
    if repl.is_empty() || repl == old_word {
        return false;
    }
    push_undo(app);
    let changed = app.writer.doc.replace_range(start, end, repl);
    if !changed {
        app.writer.undo.pop();
        return false;
    }
    app.writer.doc.normalize();
    app.writer.saved_label = "Ungespeicherte Änderung".into();
    let pos = (start + repl.chars().count()).min(app.writer.doc.total_chars());
    app.writer.sel = (pos, pos);
    app.writer.pending = FormatPatch::default();
    app.writer.pending_at = None;
    render_page(app, (pos, pos));
    autosave(app);
    true
}

fn spell_ctx_action(app: &mut App, sub: &str) {
    let Some(ctx) = app.writer.spell_ctx.clone() else { return };
    if sub == "add" {
        spell_add_word(app, &ctx.word);
        if app.writer.spell_open {
            spell_step_after(app, app.writer.spell_idx);
        }
        return;
    }
    if sub == "ignore" {
        app.writer.spell_ignored_at.push((ctx.start, ctx.word.to_lowercase()));
        refresh_spell_highlights(app);
        if app.writer.spell_open {
            spell_step_after(app, app.writer.spell_idx);
        }
        return;
    }
    let repl = match sub {
        "all" => ctx.suggestions.first().cloned().unwrap_or_default(),
        _ => {
            let Some(rest) = sub.strip_prefix("rep:") else { return };
            let Ok(i) = rest.parse::<usize>() else { return };
            ctx.suggestions.get(i).cloned().unwrap_or_default()
        }
    };
    if repl.is_empty() {
        dom::toast("Kein Vorschlag vorhanden.");
        return;
    }
    if sub == "all" {
        let n = spell_replace_all_word(app, &ctx.word, &repl);
        if n > 0 {
            dom::toast(&format!("{n} Vorkommen von „{}“ durch „{repl}“ ersetzt – mit Strg+Z rückgängig zu machen.", ctx.word));
        }
        return;
    }
    if spell_replace_one(app, ctx.start, ctx.end, &repl, &ctx.word) {
        dom::toast(&format!("„{}“ durch „{repl}“ ersetzt – mit Strg+Z rückgängig zu machen.", ctx.word));
    }
}

fn spell_action(app: &mut App, sub: &str) {
    if let Some(ctxsub) = sub.strip_prefix("ctx:") {
        spell_ctx_action(app, ctxsub);
        return;
    }
    match sub {
        "close" => {
            app.writer.spell_open = false;
            render(app);
            render_spell_ui(app);
            dom::focus_id("w-page");
        }
        "prev" | "next" => {
            let st = &mut app.writer;
            let len = st.spell_errors.len();
            if len > 0 {
                if sub == "prev" {
                    st.spell_idx = if st.spell_idx == 0 { len - 1 } else { st.spell_idx - 1 };
                } else {
                    st.spell_idx = (st.spell_idx + 1) % len;
                }
                set_spell_input_for_current(st);
            }
            render_spell_ui(app);
        }
        s if s.starts_with("sug:") => {
            let i = s.trim_start_matches("sug:").parse::<usize>().unwrap_or(0);
            let val = current_spell_error(&app.writer)
                .and_then(|e| spell_suggestions(&e.word, &app.writer.spell_dict, 3).get(i).cloned());
            if let Some(v) = val {
                app.writer.spell_word_input = v;
                render_spell_ui(app);
            }
        }
        "change" => {
            let Some(err) = current_spell_error(&app.writer) else { return };
            let old_idx = app.writer.spell_idx;
            let mut repl = dom::input_value("w-sp-word").trim().to_string();
            if repl.is_empty() {
                repl = spell_suggestions(&err.word, &app.writer.spell_dict, 3).into_iter().next().unwrap_or_default();
            }
            app.writer.spell_word_input = repl.clone();
            if spell_replace_one(app, err.start, err.end, &repl, &err.word) {
                dom::toast(&format!("„{}“ durch „{repl}“ ersetzt – mit Strg+Z rückgängig zu machen.", err.word));
            }
            spell_step_after(app, old_idx);
        }
        "change-all" => {
            let Some(err) = current_spell_error(&app.writer) else { return };
            let old_idx = app.writer.spell_idx;
            let mut repl = dom::input_value("w-sp-word").trim().to_string();
            if repl.is_empty() {
                repl = spell_suggestions(&err.word, &app.writer.spell_dict, 3).into_iter().next().unwrap_or_default();
            }
            let n = spell_replace_all_word(app, &err.word, &repl);
            if n > 0 {
                dom::toast(&format!("{n} Vorkommen von „{}“ durch „{repl}“ ersetzt – mit Strg+Z rückgängig zu machen.", err.word));
            }
            spell_step_after(app, old_idx);
        }
        "ignore" => {
            let Some(err) = current_spell_error(&app.writer) else { return };
            let old_idx = app.writer.spell_idx;
            app.writer.spell_ignored_at.push((err.start, err.word.to_lowercase()));
            refresh_spell_highlights(app);
            spell_step_after(app, old_idx);
        }
        "ignore-all" => {
            let Some(err) = current_spell_error(&app.writer) else { return };
            let old_idx = app.writer.spell_idx;
            let lw = err.word.to_lowercase();
            if !app.writer.spell_ignored_words.iter().any(|w| *w == lw) {
                app.writer.spell_ignored_words.push(lw);
            }
            refresh_spell_highlights(app);
            spell_step_after(app, old_idx);
        }
        "add" => {
            let Some(err) = current_spell_error(&app.writer) else { return };
            let old_idx = app.writer.spell_idx;
            spell_add_word(app, &err.word);
            spell_step_after(app, old_idx);
        }
        s if s.starts_with("dict-del:") => {
            let i = s.trim_start_matches("dict-del:").parse::<usize>().unwrap_or(usize::MAX);
            if i < app.writer.spell_dict.len() {
                let w = app.writer.spell_dict.remove(i);
                save_dictionary(&app.writer);
                refresh_spell_highlights(app);
                spell_step_after(app, app.writer.spell_idx);
                dom::toast(&format!("„{w}“ aus dem Wörterbuch gelöscht."));
            }
        }
        _ => {}
    }
}

/// Nächstes Absatz-Element (`.w-p`) um einen DOM-Punkt, nur innerhalb der Seite.
fn closest_para_element(node: &Node, page: &HtmlElement) -> Option<Element> {
    let start: Option<Element> = match node.node_type() {
        Node::TEXT_NODE => node.parent_element(),
        Node::ELEMENT_NODE => node.dyn_ref::<Element>().cloned().or_else(|| node.parent_element()),
        _ => None,
    };
    let mut cur = start;
    while let Some(e) = cur {
        if e.class_list().contains("w-p") {
            let n: &Node = e.unchecked_ref();
            if page.contains(Some(n)) {
                return Some(e);
            }
            return None;
        }
        if e.id() == "w-page" {
            return None;
        }
        cur = e.parent_element();
    }
    None
}

/// Schneller Abgleich für normales Tippen: nur der Absatz der Auswahl wird aus
/// dem DOM gelesen und im Modell ersetzt. Kein Neuaufbau der Seite, keine
/// Suche über alle Absätze. Enter/Löschen über Absatzgrenzen, Track Changes,
/// schwebende Formate und Tabellen laufen weiter über den vollständigen Weg.
fn try_fast_paragraph_input(app: &mut App, page: &HtmlElement) -> bool {
    if app.writer.track_changes || !app.writer.pending.is_empty() {
        return false;
    }
    let win = dom::win();
    let Ok(Some(sel)) = win.get_selection() else { return false };
    let (Some(anchor), Some(focus)) = (sel.anchor_node(), sel.focus_node()) else { return false };
    let (Some(pa), Some(pf)) = (closest_para_element(&anchor, page), closest_para_element(&focus, page)) else { return false };
    if !pa.is_same_node(Some(&pf)) || node_in_table(&anchor) || node_in_footnote(&anchor) {
        return false;
    }
    let Some(pi) = pa.get_attribute("data-pi").and_then(|v| v.parse::<usize>().ok()) else { return false };
    if pi >= app.writer.doc.paragraphs.len() {
        return false;
    }
    let dom_paras = page.query_selector_all(".w-p").map(|l| l.length()).unwrap_or(0) as usize;
    if dom_paras != app.writer.doc.paragraphs.len() {
        return false;
    }
    // Nach Enter kann der Browser eine Absatzmarke samt altem data-pi
    // dupliziert haben; dann ist der volle DOM-Abgleich mit Neuaufbau nötig.
    let same_pi = page
        .query_selector_all(&format!(".w-p[data-pi=\"{pi}\"]"))
        .map(|l| l.length())
        .unwrap_or(0);
    if same_pi != 1 {
        return false;
    }
    let t0 = dom::now_ms();
    let newp = parse_paragraph(&pa, &app.writer.doc);
    let pa_node: &Node = pa.unchecked_ref();
    let mut a_off = 0usize;
    let mut f_off = 0usize;
    if !point_offset_rec(pa_node, &anchor, sel.anchor_offset(), &mut a_off)
        || !point_offset_rec(pa_node, &focus, sel.focus_offset(), &mut f_off)
    {
        return false;
    }
    let oldp = &app.writer.doc.paragraphs[pi];
    let old_len = oldp.text_len();
    let old_words = oldp.text().split_whitespace().count();
    let new_len = newp.text_len();
    let new_words = newp.text().split_whitespace().count();
    let base = app.writer.doc.para_range(pi).0;
    // Seite des Absatzes direkt aus dem DOM (keine Seiteneinteilung über das ganze Dokument).
    let mut page_no = 1usize;
    let mut anc = pa.parent_element();
    while let Some(e) = anc {
        if e.class_list().contains("w-sheet") {
            page_no = e.get_attribute("data-page").and_then(|v| v.parse().ok()).unwrap_or(1);
            break;
        }
        if e.id() == "w-page" { break; }
        anc = e.parent_element();
    }
    let st = &mut app.writer;
    let had_selection = st.sel.0 != st.sel.1;
    let flat_len = newp.text_len();
    let _ = pa.set_attribute("data-len", &flat_len.to_string());
    st.doc.paragraphs[pi] = newp;
    let total = st.doc.total_chars();
    if total == 0 {
        // Leeres Dokument: alte Ignorier-Markierungen gelten nicht für neuen Text.
        st.spell_ignored_words.clear();
        st.spell_ignored_at.clear();
    }
    let lo = base + a_off.min(f_off);
    let hi = base + a_off.max(f_off);
    st.sel = (lo.min(total), hi.min(total));
    st.spell_ctx = None;
    st.saved_label = "Lokal gespeichert".to_string();
    let big = st.doc.total_chars() > 50_000;
    if big {
        schedule_autosave_large();
    } else {
        autosave(app);
    }
    let winv = JsValue::from(dom::win());
    let _ = js_sys::Reflect::set(&winv, &JsValue::from_str("__strudelFastParseMs"), &JsValue::from_f64(dom::now_ms() - t0));
    let ts = dom::now_ms();
    let st = &mut app.writer;
    if st.stat_valid.get() {
        let chars = st.stat_chars.get().saturating_add(new_len).saturating_sub(old_len);
        let words = st.stat_words.get().saturating_add(new_words).saturating_sub(old_words);
        st.stat_chars.set(chars);
        st.stat_words.set(words);
        let total_pages = st.stat_pages.get().max(page_no).max(1);
        dom::set_text("sb-writer-left", &format!("Seite {page_no} von {total_pages} · {words} Wörter · {chars} Zeichen"));
    } else {
        update_status(&app.writer);
    }
    // Beim einfachen Weitertippen (Auswahl eingeklappt) bleibt das Format am
    // Schreibzeiger unverändert; das Menüband muss nicht neu abgeglichen werden.
    if had_selection || !app.writer.stat_valid.get() {
        sync_toolbar(&app.writer);
    }
    let _ = js_sys::Reflect::set(&winv, &JsValue::from_str("__strudelFastStatusMs"), &JsValue::from_f64(dom::now_ms() - ts));
    schedule_spell_refresh();
    true
}

pub fn dom_paras_numbered(page: &HtmlElement) -> bool {
    let Ok(list) = page.query_selector_all(".w-p") else { return false };
    for i in 0..list.length() {
        let Some(el) = list.item(i).and_then(|n| n.dyn_into::<Element>().ok()) else { return false };
        if el.get_attribute("data-pi").and_then(|v| v.parse::<usize>().ok()) != Some(i as usize) {
            return false;
        }
    }
    true
}

pub fn on_page_input(app: &mut App) {
    // Fertig gestellte Seriendruck-Dokumente sind nur zur Ansicht (Schreibschutz).
    if app.writer.merge_view {
        return;
    }
    let Some(page) = dom::el_by_id::<HtmlElement>("w-page") else { return };
    // Eingabe im Fußnotentext: nur die Fußnoten aus dem DOM übernehmen; der
    // Seitentext bleibt unangetastet.
    if let Some(id) = selection_in_fn_text() {
        if let Ok(list) = page.query_selector_all(".w-fn-text") {
            for i in 0..list.length() {
                if let Some(n) = list.item(i) {
                    if let Ok(el) = n.dyn_into::<Element>() {
                        let fid = el.get_attribute("data-fn").and_then(|v| v.parse::<u32>().ok());
                        let text = el.text_content().unwrap_or_default();
                        let text = text.trim_end_matches('\n').to_string();
                        if let Some(fid) = fid {
                            if let Some(f) = app.writer.doc.footnotes.iter_mut().find(|f| f.id == fid) {
                                f.text = text;
                            }
                        }
                    }
                }
            }
        }
        let st = &mut app.writer;
        st.fn_sel = Some(id);
        st.doc.normalize();
        st.saved_label = "Lokal gespeichert".to_string();
        autosave(app);
        return;
    }
    if try_fast_paragraph_input(app, &page) {
        return;
    }
    let old_doc = app.writer.doc.clone();
    let numbered = dom_paras_numbered(&page);
    let (mut paras, tables) = parse_page(&page, &old_doc);
    if paras.is_empty() {
        paras.push(Paragraph::new());
    }
    // Absatzmarken-Schnappschuss aus dem alten Dokument übernehmen (die DOM-
    // Attribute tragen nur Art, Kennung, Autor und Datum).
    for p in &mut paras {
        if let Some(mr) = p.mark_rev.as_mut() {
            if mr.old_paras.is_empty() {
                if let Some(op) = old_doc.paragraphs.iter().find(|q| q.mark_rev.as_ref().map(|m| m.id == mr.id).unwrap_or(false)) {
                    if let Some(om) = &op.mark_rev {
                        mr.old_paras = om.old_paras.clone();
                    }
                }
            }
        }
    }
    let before = app.writer.sel;
    let mut after = page_selection(&page).unwrap_or(app.writer.sel);
    let track = app.writer.track_changes;
    let st = &mut app.writer;
    st.doc.paragraphs = paras;
    st.doc.tables = tables;
    let mut need_render = !numbered;
    if track && apply_track_changes_on_input(st, &old_doc, before, &mut after) {
        need_render = true;
    }
    // Die Vorlage hat sich geändert: fertige Seriendruck-Dokumente sind veraltet.
    if !st.merge_docs.is_empty() {
        st.merge_docs.clear();
        st.merge_names.clear();
        st.merge_idx = 0;
    }
    if !st.pending.is_empty() && before.0 == before.1 && after.0 == after.1 && after.0 > before.0 {
        let patch = st.pending.clone();
        if track {
            let id = st.doc.rev_next;
            let date = now_iso();
            let author = track_author_of(st);
            if st.doc.apply_format_tracked(before.0, after.0, &patch, &author, &date, id) {
                st.doc.rev_next = id + 1;
            }
        } else {
            st.doc.apply_format(before.0, after.0, &patch);
        }
        need_render = true;
    }
    st.doc.normalize();
    if st.doc.total_chars() == 0 {
        // Leeres Dokument: alte Ignorier-Markierungen gelten nicht für neuen Text.
        st.spell_ignored_words.clear();
        st.spell_ignored_at.clear();
    }
    // Typing can fill a page: rebuild the sheets when the page count changed
    // so a new page appears right while typing (like in Word).
    let dom_sheets = page.query_selector_all(".w-sheet").map(|l| l.length()).unwrap_or(1) as usize;
    if dom_sheets != st.doc.paginate().len() && st.pending.is_empty() {
        need_render = true;
    }
    let total = st.doc.total_chars();
    st.sel = (after.0.min(total), after.1.min(total));
    if !st.pending.is_empty() {
        st.pending_at = Some(st.sel);
    }
    st.saved_label = "Lokal gespeichert".to_string();
    if st.doc.total_chars() > 50_000 && !need_render {
        schedule_autosave_large();
    } else {
        autosave(app);
    }
    if need_render {
        render_page(app, after);
    } else {
        update_status(&app.writer);
        sync_toolbar(&app.writer);
        schedule_spell_refresh();
    }
}

fn track_author_of(st: &WriterState) -> String {
    let a = st.track_author.trim();
    if a.is_empty() { "StrudelOffice".to_string() } else { a.to_string() }
}

fn flat_rev_kinds(doc: &Document) -> Vec<Option<RevKind>> {
    let mut out = Vec::new();
    for (pi, p) in doc.paragraphs.iter().enumerate() {
        for r in &p.runs {
            let k = r.revision.as_ref().map(|v| v.kind);
            for _ in 0..r.char_len() {
                out.push(k);
            }
        }
        if pi + 1 < doc.paragraphs.len() {
            out.push(None);
        }
    }
    out
}

fn adjacent_rev(doc: &Document, pos: usize, kind: RevKind, author: &str) -> Option<(u32, String)> {
    let mut flat = 0usize;
    for p in &doc.paragraphs {
        for r in &p.runs {
            let len = r.char_len();
            if let Some(rv) = &r.revision {
                if rv.kind == kind && rv.author == author && flat <= pos && pos <= flat + len {
                    return Some((rv.id, rv.date.clone()));
                }
            }
            flat += len;
        }
        flat += 1;
    }
    None
}

fn apply_track_changes_on_input(st: &mut WriterState, old_doc: &Document, before: (usize, usize), after: &mut (usize, usize)) -> bool {
    // Enter: Browser legt einen neuen Absatz an. Die neue Absatzmarke wird
    // erfasst; der alte Absatz bleibt als Schnappschuss für „Ablehnen“.
    if st.doc.paragraphs.len() == old_doc.paragraphs.len() + 1 {
        let mut split_at: Option<usize> = None;
        for i in 0..old_doc.paragraphs.len() {
            let combined = format!("{}{}", st.doc.paragraphs[i].text(), st.doc.paragraphs[i + 1].text());
            let mut ok = true;
            let mut ni = 0usize;
            for oi in 0..old_doc.paragraphs.len() {
                if oi == i {
                    if combined != old_doc.paragraphs[oi].text() {
                        ok = false;
                        break;
                    }
                    ni += 2;
                } else {
                    if st.doc.paragraphs.get(ni).map(|p| p.text() == old_doc.paragraphs[oi].text()).unwrap_or(false) {
                        ni += 1;
                    } else {
                        ok = false;
                        break;
                    }
                }
            }
            if ok && ni == st.doc.paragraphs.len() {
                split_at = Some(i);
                break;
            }
        }
        if let Some(i) = split_at {
            let id = st.doc.rev_next;
            let date = now_iso();
            let author = track_author_of(st);
            let old_p = old_doc.paragraphs[i].clone();
            if let Some(p2) = st.doc.paragraphs.get_mut(i + 1) {
                p2.mark_rev = Some(MarkRev { kind: RevKind::Ins, id, author, date, old_paras: vec![old_p] });
            }
            st.doc.rev_next = id + 1;
            st.doc.normalize();
            return true;
        }
    }
    // Absatz gelöscht (Rücktaste am Absatzanfang): der Browser führt zwei
    // Absätze zusammen. Wir behalten den alten Absatzstand für „Ablehnen“ und
    // markieren die gelöschte Absatzmarke mit ¶.
    if st.doc.paragraphs.len() + 1 == old_doc.paragraphs.len() && old_doc.paragraphs.len() >= 2 {
        let mut merge_at: Option<usize> = None;
        for i in 0..old_doc.paragraphs.len() - 1 {
            let combined = format!("{}{}", old_doc.paragraphs[i].text(), old_doc.paragraphs[i + 1].text());
            let mut ok = st.doc.paragraphs.len() == old_doc.paragraphs.len() - 1;
            if !ok { break; }
            // Alle Absätze außer i/i+1 müssen in Text und Anzahl passen.
            let mut ni = 0usize;
            for oi in 0..old_doc.paragraphs.len() {
                if oi == i {
                    if st.doc.paragraphs.get(ni).map(|p| p.text() == combined).unwrap_or(false) {
                        ni += 1;
                    } else {
                        ok = false;
                        break;
                    }
                } else if oi == i + 1 {
                    continue;
                } else if st.doc.paragraphs.get(ni).map(|p| p.text() == old_doc.paragraphs[oi].text()).unwrap_or(false) {
                    ni += 1;
                } else {
                    ok = false;
                    break;
                }
            }
            if ok && ni == st.doc.paragraphs.len() {
                merge_at = Some(i);
                break;
            }
        }
        if let Some(i) = merge_at {
            let id = st.doc.rev_next;
            let date = now_iso();
            let author = track_author_of(st);
            let first = old_doc.paragraphs[i].clone();
            let second = old_doc.paragraphs[i + 1].clone();
            let mut merged = first.clone();
            merged.runs.extend(second.runs.clone());
            merged.mark_rev = Some(MarkRev {
                kind: RevKind::Del,
                id,
                author,
                date,
                old_paras: vec![first, second],
            });
            merged.normalize();
            let mut paras = old_doc.paragraphs.clone();
            paras.splice(i..=i + 1, vec![merged]);
            for (k, t) in old_doc.tables.iter().enumerate() {
                // Tabellenpositionen nach dem Zusammenführen beibehalten.
                let _ = (k, t);
            }
            st.doc.paragraphs = paras;
            st.doc.rev_next = id + 1;
            let total = st.doc.total_chars();
            after.0 = after.0.min(total);
            after.1 = after.1.min(total);
            return true;
        }
    }
    let old_text: String = old_doc.flat_text();
    let new_text: String = st.doc.flat_text();
    if old_text == new_text {
        return false;
    }
    let old_chars: Vec<char> = old_text.chars().collect();
    let new_chars: Vec<char> = new_text.chars().collect();
    let (prefix, del_end, ins_end) = if before.0 < before.1 {
        // Markierter Text wurde ersetzt oder gelöscht: die alte Auswahl ist
        // genau der gelöschte Bereich, der neue Text steht an ihrer Stelle.
        let bs = before.0.min(old_chars.len());
        let be = before.1.min(old_chars.len());
        let ie = after.0.max(bs).min(new_chars.len());
        (bs, be, ie)
    } else {
        let mut prefix = 0usize;
        while prefix < old_chars.len() && prefix < new_chars.len() && old_chars[prefix] == new_chars[prefix] {
            prefix += 1;
        }
        let mut suffix = 0usize;
        while suffix < old_chars.len().saturating_sub(prefix) && suffix < new_chars.len().saturating_sub(prefix)
            && old_chars[old_chars.len() - 1 - suffix] == new_chars[new_chars.len() - 1 - suffix]
        {
            suffix += 1;
        }
        (prefix, old_chars.len().saturating_sub(suffix), new_chars.len().saturating_sub(suffix))
    };
    let del_text: String = old_chars[prefix..del_end].iter().collect();
    let ins_text: String = new_chars[prefix..ins_end].iter().collect();
    // Absatzmarken sind nicht Teil dieses Zuschnitts ("nur Text"): reine
    // Zeilenumbruch-Änderungen werden nicht als Versionsmarkierung erfasst.
    if del_text.chars().all(|c| c == '\n') && ins_text.chars().all(|c| c == '\n') {
        return false;
    }
    // Bereits eingefügte Zeichen, die gelöscht wurden, werden entfernt (nicht als
    // Löschung markiert): die Einfügung verschwindet einfach.
    let old_kinds = flat_rev_kinds(old_doc);
    let kept_del: String = (prefix..del_end)
        .filter(|i| old_kinds.get(*i).copied().flatten() != Some(RevKind::Ins))
        .map(|i| old_chars[i])
        .collect();
    let del_text = kept_del;
    let author = track_author_of(st);
    let ins_len = ins_text.chars().count();
    let del_len = del_text.chars().count();
    // Gelöschten Text zuerst wieder einfügen und als Löschung markieren.
    if del_len > 0 {
        st.doc.replace_range(prefix, prefix, &del_text);
        let (id, date) = match adjacent_rev(&st.doc, prefix, RevKind::Del, &author)
            .or_else(|| adjacent_rev(&st.doc, prefix + del_len, RevKind::Del, &author))
        {
            Some(v) => v,
            None => {
                let id = st.doc.rev_next;
                st.doc.rev_next += 1;
                (id, now_iso())
            }
        };
        st.doc.apply_revision(prefix, prefix + del_len, RevKind::Del, &author, &date, id);
    }
    // Cursorposition anpassen: der wieder eingefügte gelöschte Text schiebt
    // den Caret um `del_len` Zeichen nach hinten.
    if del_len > 0 {
        if after.0 >= prefix {
            after.0 += del_len;
        }
        if after.1 >= prefix {
            after.1 += del_len;
        }
    }
    // Eingefügten Text markieren (bereits im Dokument vorhanden).
    if ins_len > 0 {
        let ins_start = prefix + del_len;
        let (id, date) = match adjacent_rev(&st.doc, ins_start, RevKind::Ins, &author) {
            Some(v) => v,
            None => {
                let id = st.doc.rev_next;
                st.doc.rev_next += 1;
                (id, now_iso())
            }
        };
        st.doc.apply_revision(ins_start, ins_start + ins_len, RevKind::Ins, &author, &date, id);
    }
    true
}

pub fn on_selection_change(app: &mut App) {
    if app.view != View::Writer || app.writer.tab == "file" {
        return;
    }
    // Kontextregister „Tabelle“: aktive Zelle und markierten Bereich merken.
    let now_fn = selection_fn_id();
    if app.writer.fn_sel != now_fn {
        app.writer.fn_sel = now_fn;
    }
    let info = table_selection_info();
    let mut now_cell = info.as_ref().and_then(|x| x.0);
    let mut now_range = info.as_ref().and_then(|x| x.1);
    // Fokus in einem Tabellen-Feld des Menübands (Rahmen-Auswahl, Kopfzeile):
    // die Tabellenauswahl bleibt erhalten, auch wenn der Browser sie beim
    // Fokuswechsel nicht mehr als Dokumentauswahl meldet.
    if now_cell.is_none() && app.writer.tbl_sel.is_some() {
        let fid = dom::doc().active_element().map(|e| e.id()).unwrap_or_default();
        if matches!(fid.as_str(), "w-tbl-border" | "w-tbl-header" | "w-tbl-repeat") {
            now_cell = app.writer.tbl_sel;
            now_range = app.writer.tbl_range;
        }
    }
    if app.writer.tbl_sel != now_cell || app.writer.tbl_range != now_range {
        let was_cell = app.writer.tbl_sel.is_some();
        let multi = |r: Option<(usize, usize, usize, usize, usize)>| r.map(|(_, r1, c1, r2, c2)| r1 != r2 || c1 != c2).unwrap_or(false);
        let changed_panel = was_cell != now_cell.is_some() || multi(app.writer.tbl_range) != multi(now_range);
        app.writer.tbl_sel = now_cell;
        app.writer.tbl_range = now_range;
        if changed_panel {
            if now_cell.is_none() && app.writer.tab == "table" {
                app.writer.tab = "start".to_string();
            }
            refresh_chrome(app);
        }
    }
    let Some(page) = dom::el_by_id::<HtmlElement>("w-page") else { return };
    let Some((s, e)) = page_selection(&page) else { return };
    let st = &mut app.writer;
    let changed = st.sel != (s, e);
    st.sel = (s, e);
    if let Some(at) = st.pending_at {
        if at != (s, e) {
            st.pending = FormatPatch::default();
            st.pending_at = None;
            sync_toolbar(st);
        }
    } else if changed {
        sync_toolbar(st);
    }
    // „Format übertragen“: Sobald ein anderer Text markiert ist, Format übernehmen.
    let painter = st.painter.clone();
    let pat = st.painter_at;
    if changed && s < e {
        if let Some(pf) = painter {
            if pat != Some((s, e)) {
                apply_painter_to(app, pf, (s, e));
            }
        }
    }
}

pub fn on_paste(app: &mut App, ev: &web_sys::ClipboardEvent) {
    if app.view != View::Writer || app.writer.tab == "file" {
        return;
    }
    let Some(clip) = ev.clipboard_data() else { return };
    let Ok(text) = clip.get_data("text/plain") else { return };
    ev.prevent_default();
    insert_plain_text(&text);
    let _ = app;
}

fn insert_text_command(text: &str) {
    let _ = dom::exec_command("insertText", text);
}

pub fn insert_plain_text(text: &str) {
    let normalized = text.replace("\r\n", "\n").replace('\r', "\n");
    let lines: Vec<&str> = normalized.split('\n').collect();
    if let Some(page) = dom::el_by_id::<HtmlElement>("w-page") {
        let _ = page.focus();
    }
    for (i, line) in lines.iter().enumerate() {
        if i > 0 {
            let _ = dom::exec_command("insertParagraph", "");
        }
        if !line.is_empty() {
            insert_text_command(line);
        }
    }
}

fn insert_at_caret(app: &mut App, text: &str) {
    if app.writer.tab == "file" {
        return;
    }
    insert_plain_text(text);
}

fn push_undo(app: &mut App) {
    let st = &mut app.writer;
    st.undo.push((st.doc.clone(), st.sel));
    if st.undo.len() > 60 {
        st.undo.remove(0);
    }
    st.redo.clear();
}

fn toggle_inline(app: &mut App, which: &str) {
    let sf = effective_format(&app.writer);
    let patch = match which {
        "bold" => FormatPatch { bold: Some(!sf.bold), ..Default::default() },
        "italic" => FormatPatch { italic: Some(!sf.italic), ..Default::default() },
        "underline" => FormatPatch { underline: Some(!sf.underline), ..Default::default() },
        "strike" => FormatPatch { strike: Some(!sf.strike), ..Default::default() },
        _ => return,
    };
    apply_patch(app, patch);
}

pub fn apply_patch(app: &mut App, patch: FormatPatch) {
    if patch.is_empty() {
        return;
    }
    let (s, e) = app.writer.sel;
    let total = app.writer.doc.total_chars();
    let (s, e) = (s.min(total), e.min(total));
    if s == e {
        // Collapsed caret: remember the style for the next typed characters.
        let st = &mut app.writer;
        st.pending.merge(&patch);
        st.pending_at = Some((s, e));
        sync_toolbar(st);
        return;
    }
    push_undo(app);
    let track = app.writer.track_changes;
    let changed = if track {
        let id = app.writer.doc.rev_next;
        let date = now_iso();
        let author = track_author_of(&app.writer);
        let ch = app.writer.doc.apply_format_tracked(s, e, &patch, &author, &date, id);
        if ch {
            app.writer.doc.rev_next = id + 1;
        }
        ch
    } else {
        app.writer.doc.apply_format(s, e, &patch)
    };
    if changed {
        let st = &mut app.writer;
        st.pending = FormatPatch::default();
        st.pending_at = None;
        st.saved_label = "Ungespeicherte Änderung".to_string();
        render_page(app, (s, e));
        autosave(app);
    } else {
        app.writer.undo.pop();
    }
}

const CM_PX: f32 = strudel_core::writer::CM;

fn fmt_cm(px: f32) -> String {
    format!("{:.2}", px / CM_PX)
}

fn parse_cm(text: &str) -> Option<f32> {
    text.trim().replace(',', ".").parse::<f32>().ok()
}

/// Erkennt das Papierformat aus Breite/Höhe (Ausrichtung bleibt offen).
fn page_format_of(p: &strudel_core::writer::PageSetup) -> &'static str {
    let mut w = p.width / CM_PX * 10.0;
    let mut h = p.height / CM_PX * 10.0;
    if w > h {
        std::mem::swap(&mut w, &mut h);
    }
    let near = |a: f32, b: f32, tol: f32| (a - b).abs() <= tol;
    if near(w, 210.0, 3.0) && near(h, 297.0, 3.0) {
        "a4"
    } else if near(w, 148.0, 2.0) && near(h, 210.0, 2.0) {
        "a5"
    } else if near(w, 215.9, 3.0) && near(h, 279.4, 3.0) {
        "letter"
    } else {
        "custom"
    }
}

/// Übernahme der Felder aus „Seite einrichten“ (alle Längen in cm).
fn page_setup_change(app: &mut App, field: &str, value: &str) {
    let key = field.trim_start_matches("w-ps-");
    let mut changed = true;
    match key {
        "format" => match value {
            "custom" => {
                app.writer.ps_custom = true;
                changed = false;
            }
            v => {
                let cur = app.writer.doc.page.clone();
                let landscape = cur.width > cur.height;
                let mut base = match v {
                    "a5" => strudel_core::writer::PageSetup::a5(),
                    "letter" => strudel_core::writer::PageSetup::letter(),
                    _ => strudel_core::writer::PageSetup::a4(),
                };
                base.margin_top = cur.margin_top;
                base.margin_bottom = cur.margin_bottom;
                base.margin_left = cur.margin_left;
                base.margin_right = cur.margin_right;
                base.gutter = cur.gutter;
                base.mirror = cur.mirror;
                base.header_dist = cur.header_dist;
                base.footer_dist = cur.footer_dist;
                if landscape {
                    base = base.landscape();
                }
                push_undo(app);
                app.writer.doc.page = base;
                app.writer.ps_custom = false;
            }
        },
        "orient" => {
            push_undo(app);
            let p = &app.writer.doc.page;
            app.writer.doc.page = if value == "landscape" { p.clone().landscape() } else { p.clone().portrait() };
        }
        "w" | "h" => {
            if let Some(cm) = parse_cm(value) {
                let px = (cm.clamp(5.0, 60.0)) * CM_PX;
                push_undo(app);
                if key == "w" {
                    app.writer.doc.page.width = px;
                } else {
                    app.writer.doc.page.height = px;
                }
                app.writer.ps_custom = true;
            } else {
                changed = false;
            }
        }
        "top" | "bottom" | "left" | "right" => {
            if let Some(cm) = parse_cm(value) {
                let px = (cm.clamp(0.0, 15.0)) * CM_PX;
                push_undo(app);
                let p = &mut app.writer.doc.page;
                match key {
                    "top" => p.margin_top = px,
                    "bottom" => p.margin_bottom = px,
                    "left" => p.margin_left = px,
                    _ => p.margin_right = px,
                }
            } else {
                changed = false;
            }
        }
        "gutter" => {
            if let Some(cm) = parse_cm(value) {
                push_undo(app);
                app.writer.doc.page.gutter = (cm.clamp(0.0, 5.0)) * CM_PX;
            } else {
                changed = false;
            }
        }
        "mirror" => {
            push_undo(app);
            app.writer.doc.page.mirror = value == "1" || value == "on";
        }
        "header" | "footer" => {
            if let Some(cm) = parse_cm(value) {
                let px = (cm.clamp(0.0, 10.0)) * CM_PX;
                push_undo(app);
                if key == "header" {
                    app.writer.doc.page.header_dist = px;
                } else {
                    app.writer.doc.page.footer_dist = px;
                }
            } else {
                changed = false;
            }
        }
        _ => changed = false,
    }
    if changed {
        app.writer.saved_label = "Ungespeicherte Änderung".into();
        autosave(app);
    }
    render(app);
    render_page_setup_ui(app);
}

pub fn on_change(app: &mut App, field: &str, value: &str) {
    if field == "w-sp-word" {
        app.writer.spell_word_input = value.to_string();
        return;
    }
    if field == "w-sp-lang" {
        app.writer.spell_lang = value.to_string();
        return;
    }
    if field.starts_with("w-ps-") {
        page_setup_change(app, field, value);
        return;
    }
    match field {
        "w-font" => {
            let font = value.trim();
            if font.is_empty() {
                return;
            }
            apply_patch(app, FormatPatch { font: Some(Some(font.to_string())), ..Default::default() });
        }
        "w-size" => {
            if let Ok(size) = value.trim().parse::<f32>() {
                if size >= 4.0 {
                    apply_patch(app, FormatPatch { size: Some(Some(size)), ..Default::default() });
                }
            }
        }
        "w-cmt-author" => {
            on_comment_input(app, "w-cmt-author", value);
        }
        "w-track-author" => {
            on_comment_input(app, "w-track-author", value);
        }
        "w-color" => {
            let color = norm_hex(value, "#000000");
            let reset = color == DEFAULT_COLOR;
            apply_patch(app, FormatPatch { color: Some(if reset { None } else { Some(color) }), ..Default::default() });
        }
        "w-highlight" => {
            let color = norm_hex(value, "#ffff00");
            apply_patch(app, FormatPatch { highlight: Some(Some(color)), ..Default::default() });
        }
        "sb-zoom" => {
            if let Ok(v) = value.trim().parse::<f32>() {
                app.writer.zoom = (v / 100.0).clamp(0.5, 2.0);
                render(app);
            }
        }
        "w-find-input" => app.writer.find_query = value.to_string(),
        "w-replace-input" => app.writer.replace_query = value.to_string(),
        "w-img-w" | "w-img-h" | "w-img-x" | "w-img-y" | "w-img-l" | "w-img-r" | "w-img-t" | "w-img-b" | "w-img-wrap" => {
            pic_field_change(app, field, value);
        }
        "w-tbl-border" | "w-tbl-header" | "w-tbl-repeat" => {
            tbl_field_change(app, field, value);
        }
        f if f.starts_with("w-rc-") => {
            // Empfängerliste: Feld `w-rc-<Zeile>-<Feld>` (name, street, plz, city, salutation).
            if let Some((idx, key)) = f.trim_start_matches("w-rc-").split_once('-') {
                if let Ok(i) = idx.parse::<usize>() {
                    if let Some(r) = app.writer.recipients.get_mut(i) {
                        match key {
                            "name" => r.name = value.to_string(),
                            "street" => r.street = value.to_string(),
                            "plz" => r.plz = value.to_string(),
                            "city" => r.city = value.to_string(),
                            "salutation" => r.salutation = value.to_string(),
                            _ => {}
                        }
                        save_recipients(&app.writer);
                    }
                }
            }
        }
        _ => {}
    }
}

fn apply_align(app: &mut App, align: Align) {
    let (s, e) = {
        let st = &app.writer;
        let total = st.doc.total_chars();
        (st.sel.0.min(total), st.sel.1.min(total))
    };
    // Collapsed selection applies to the whole paragraph.
    let (s, e) = if s == e {
        let (pi, _) = app.writer.doc.locate(s);
        app.writer.doc.para_range(pi)
    } else {
        (s, e)
    };
    push_undo(app);
    let track = app.writer.track_changes;
    let changed = if track {
        let id = app.writer.doc.rev_next;
        let date = now_iso();
        let author = track_author_of(&app.writer);
        let ch = app.writer.doc.set_alignment_tracked(s, e, align, &author, &date, id);
        if ch {
            app.writer.doc.rev_next = id + 1;
        }
        ch
    } else {
        app.writer.doc.set_alignment(s, e, align)
    };
    if changed {
        app.writer.saved_label = "Ungespeicherte Änderung".into();
        render_page(app, (s, e));
        autosave(app);
    } else {
        app.writer.undo.pop();
    }
}

fn apply_list(app: &mut App, kind: ListKind) {
    let (s, e) = {
        let st = &app.writer;
        let total = st.doc.total_chars();
        (st.sel.0.min(total), st.sel.1.min(total))
    };
    push_undo(app);
    if app.writer.doc.toggle_list(s, e, kind) {
        app.writer.saved_label = "Ungespeicherte Änderung".into();
        render_page(app, (s, e));
        autosave(app);
    } else {
        app.writer.undo.pop();
    }
}

fn apply_indent(app: &mut App, delta: i8) {
    let (s, e) = {
        let st = &app.writer;
        let total = st.doc.total_chars();
        (st.sel.0.min(total), st.sel.1.min(total))
    };
    push_undo(app);
    if app.writer.doc.change_indent(s, e, delta) {
        app.writer.saved_label = "Ungespeicherte Änderung".into();
        render_page(app, (s, e));
        autosave(app);
    } else {
        app.writer.undo.pop();
    }
}

fn apply_style(app: &mut App, id: &str) {
    let Some(preset) = style_preset(id) else { return };
    let patch = strudel_core::writer::preset_patch(preset, &app.writer.doc);
    let (s, e) = {
        let st = &app.writer;
        let total = st.doc.total_chars();
        (st.sel.0.min(total), st.sel.1.min(total))
    };
    let (s, e) = if s == e {
        let (pi, _) = app.writer.doc.locate(s);
        app.writer.doc.para_range(pi)
    } else {
        (s, e)
    };
    let collapsed_pi = if s == e { Some(app.writer.doc.locate(s).0) } else { None };
    let new_style = if id == "normal" { None } else { Some(id.to_string()) };
    if app.writer.track_changes {
        let was_empty = collapsed_pi.map(|pi| app.writer.doc.paragraphs[pi].is_empty()).unwrap_or(false);
        push_undo(app);
        let rid = app.writer.doc.rev_next;
        let date = now_iso();
        let author = track_author_of(&app.writer);
        let style_changed = app.writer.doc.set_style_tracked(s, e, new_style.clone(), &author, &date, rid, collapsed_pi);
        let fmt_changed = app.writer.doc.apply_format_tracked(s, e, &patch, &author, &date, rid);
        let changed = style_changed || fmt_changed;
        if was_empty && collapsed_pi.is_some() && !changed {
            app.writer.undo.pop();
            dom::toast("Der Absatz ist leer – bitte zuerst Text schreiben.");
            return;
        }
        if changed {
            app.writer.doc.rev_next = rid + 1;
            app.writer.doc.normalize();
            app.writer.saved_label = "Ungespeicherte Änderung".into();
            render_page(app, (s, e));
            autosave(app);
        } else {
            app.writer.undo.pop();
        }
        return;
    }
    let style_changed = {
        let doc = &mut app.writer.doc;
        let mut changed = false;
        for i in 0..doc.paragraphs.len() {
            let (ps, pe) = doc.para_range(i);
            let touched = match collapsed_pi {
                Some(pi) => pi == i,
                None => pe > s && ps < e,
            };
            if touched && doc.paragraphs[i].style != new_style {
                doc.paragraphs[i].style = new_style.clone();
                changed = true;
            }
        }
        changed
    };
    if s == e && app.writer.doc.paragraphs.get(collapsed_pi.unwrap_or(0)).map(|p| p.is_empty()).unwrap_or(true) && !style_changed {
        dom::toast("Der Absatz ist leer – bitte zuerst Text schreiben.");
        return;
    }
    push_undo(app);
    let fmt_changed = app.writer.doc.apply_format(s, e, &patch);
    if fmt_changed || style_changed {
        app.writer.doc.normalize();
        app.writer.saved_label = "Ungespeicherte Änderung".into();
        render_page(app, (s, e));
        autosave(app);
    } else {
        app.writer.undo.pop();
    }
}

fn undo(app: &mut App) {
    if crate::collab::intercept_undo(app, false) {
        return;
    }
    if app.writer.merge_view {
        return;
    }
    let Some((doc, sel)) = app.writer.undo.pop() else { return };
    let current = (std::mem::replace(&mut app.writer.doc, doc), app.writer.sel);
    app.writer.redo.push(current);
    app.writer.pending = FormatPatch::default();
    app.writer.pending_at = None;
    app.writer.fn_sel = None;
    app.writer.saved_label = "Ungespeicherte Änderung".into();
    render_page(app, sel);
    refresh_chrome(app);
    // Tabellenauswahl auch nach Rückgängig/Wiederholen erhalten.
    if let Some((ti, r, c)) = app.writer.tbl_sel {
        focus_table_cell(ti, r, c);
        refresh_chrome(app);
    }
    autosave(app);
}

fn redo(app: &mut App) {
    if crate::collab::intercept_undo(app, true) {
        return;
    }
    if app.writer.merge_view {
        return;
    }
    let Some((doc, sel)) = app.writer.redo.pop() else { return };
    let current = (std::mem::replace(&mut app.writer.doc, doc), app.writer.sel);
    app.writer.undo.push(current);
    app.writer.fn_sel = None;
    app.writer.saved_label = "Ungespeicherte Änderung".into();
    render_page(app, sel);
    refresh_chrome(app);
    if let Some((ti, r, c)) = app.writer.tbl_sel {
        focus_table_cell(ti, r, c);
        refresh_chrome(app);
    }
    autosave(app);
}

/// "Speichern" (Strg+S): schreibt das Dokument als .docx.
pub fn save_file(app: &mut App) {
    save_with(app, "docx");
}

/// Schreibt das Dokument im gewählten Format: "docx" (Office Open XML, für
/// andere Büroprogramme) oder "json" (StrudelOffice-Datei .strudel.json).
pub fn save_with(app: &mut App, format: &str) {
    autosave(app);
    let base = sanitize_filename(&app.writer.doc.title);
    app.writer.saved_label = "Lokal gespeichert".into();
    if format == "json" {
        let filename = format!("{base}.strudel.json");
        dom::download(&filename, "application/json", &app.writer.doc.to_json());
        dom::toast(&format!("„{filename}“ wurde als StrudelOffice-Datei (.strudel.json) in den Download-Ordner gespeichert."));
    } else {
        let bytes = strudel_core::docx::export_docx(&app.writer.doc);
        let filename = format!("{base}.docx");
        dom::download_bytes(&filename, strudel_core::MIME_DOCX, &bytes);
        let notes = strudel_core::docx::export_notes(&app.writer.doc);
        let extra = if notes.is_empty() {
            String::new()
        } else {
            format!(" Nicht exportiert: {}.", notes.join("; "))
        };
        dom::toast(&format!("„{filename}“ wurde als Writer-Dokument (.docx) in den Download-Ordner gespeichert.{extra}"));
    }
}

/// "Speichern unter": Dateiname und Format wählen, dann herunterladen.
pub fn ask_save_as(app: &mut App) {
    let title = app.writer.doc.title.clone();
    push_modal(
        app,
        crate::Modal {
            title: "Speichern unter".into(),
            message: "Wählen Sie Namen und Format. Als Writer-Dokument (.docx) können Sie die Datei in anderen Büroprogrammen öffnen; als StrudelOffice-Datei (.strudel.json) nur in StrudelOffice.".into(),
            input: Some(title),
            formats: vec![
                ("docx".into(), "Writer-Dokument (.docx) – für andere Büroprogramme".into()),
                ("json".into(), "StrudelOffice-Datei (.strudel.json) – nur für StrudelOffice".into()),
            ],
            placeholder: "Dateiname".into(),
            confirm_label: "Speichern".into(),
            action: "do:save-as".into(),
            cancel: true,
            danger: false,
        },
    );
}

pub fn do_save_as(app: &mut App, value: &str, format: &str) {
    let base = value.trim().trim_end_matches(".docx").trim_end_matches(".strudel.json").trim_end_matches(".json").trim();
    if base.is_empty() {
        return;
    }
    app.writer.doc.title = base.chars().take(80).collect();
    app.writer.tab = "start".into();
    save_with(app, format);
    render(app);
}

/// A .docx file was imported: take over the document and say what was simplified.
pub fn on_imported(app: &mut App, name: &str, mut doc: Document, note: &str) {
    doc.normalize();
    doc.i18n_sample = Some(crate::i18n::USER_CONTENT_TAG.to_string());
    let st = &mut app.writer;
    st.doc = doc;
    st.sel = (0, 0);
    st.pending = FormatPatch::default();
    st.pending_at = None;
    st.undo.clear();
    st.redo.clear();
    st.rc_open = false;
    st.ph_open = false;
    st.merge_docs.clear();
    st.merge_names.clear();
    st.merge_idx = 0;
    st.merge_view = false;
    st.cmt_active = None;
    st.cmt_reply = None;
    st.cmt_reply_draft.clear();
    st.cmt_new_range = None;
    st.cmt_draft.clear();
    st.show_comments = true;
    st.show_markup = true;
    st.spell_open = false;
    st.spell_idx = 0;
    st.spell_errors.clear();
    st.spell_ignored_words.clear();
    st.spell_ignored_at.clear();
    st.spell_word_input.clear();
    st.spell_ctx = None;
    st.skip_restore_once = true;
    st.tab = "start".to_string();
    st.saved_label = "Lokal gespeichert".to_string();
    let big_doc = st.doc.total_chars() > 50_000;
    let ts = dom::now_ms();
    if big_doc {
        schedule_autosave_large();
    } else {
        autosave(app);
    }
    let tr = dom::now_ms();
    render(app);
    let winv = JsValue::from(dom::win());
    let _ = js_sys::Reflect::set(&winv, &JsValue::from_str("__strudelSaveMs"), &JsValue::from_f64(tr - ts));
    let _ = js_sys::Reflect::set(&winv, &JsValue::from_str("__strudelRenderMs"), &JsValue::from_f64(dom::now_ms() - tr));
    dom::toast(&format!("„{name}“ importiert. {note}"));
}

pub fn on_file_loaded(app: &mut App, name: &str, content: &str) {
    match Document::from_json(content) {
        Ok(mut doc) => {
            doc.normalize();
            let st = &mut app.writer;
            st.doc = doc;
            st.sel = (0, 0);
            st.pending = FormatPatch::default();
            st.pending_at = None;
            st.undo.clear();
            st.redo.clear();
            st.rc_open = false;
            st.ph_open = false;
            st.merge_docs.clear();
            st.merge_names.clear();
            st.merge_idx = 0;
            st.merge_view = false;
            st.cmt_active = None;
            st.cmt_reply = None;
            st.cmt_reply_draft.clear();
            st.cmt_new_range = None;
            st.cmt_draft.clear();
            st.show_comments = true;
            st.show_markup = true;
            st.spell_open = false;
            st.spell_idx = 0;
            st.spell_errors.clear();
            st.spell_ignored_words.clear();
            st.spell_ignored_at.clear();
            st.spell_word_input.clear();
            st.spell_ctx = None;
            st.skip_restore_once = true;
            st.tab = "start".to_string();
            st.saved_label = "Lokal gespeichert".to_string();
            let big_doc = st.doc.total_chars() > 50_000;
            if big_doc {
                schedule_autosave_large();
            } else {
                autosave(app);
            }
            render(app);
            dom::toast(&format!("„{name}“ wurde geöffnet."));
        }
        Err(e) => crate::error_modal(app, "Datei konnte nicht geöffnet werden", &format!("„{name}“ konnte nicht geöffnet werden.\n\n{e}")),
    }
}

pub fn sanitize_filename(name: &str) -> String {
    let cleaned: String = name.chars().map(|c| if matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') { '_' } else { c }).collect();
    let trimmed = cleaned.trim().trim_matches('.').to_string();
    if trimmed.is_empty() {
        "Dokument".to_string()
    } else {
        trimmed
    }
}

fn today_string() -> String {
    let d = js_sys::Date::new_0();
    format!("{}.{}.{}", d.get_date(), d.get_month() + 1, d.get_full_year())
}

fn time_string() -> String {
    let d = js_sys::Date::new_0();
    format!("{:02}:{:02}", d.get_hours(), d.get_minutes())
}

// ---------------------------------------------------------------------------
// Actions
// ---------------------------------------------------------------------------

/// Dokument für die Anzeigeart: „original“ stellt die Absatzmarken von vor
/// der Änderung wieder her, „final“ blendet nur die Marken aus.
fn tracked_view_doc(doc: &Document, view: &str) -> Document {
    let mut d = doc.clone();
    if view == "original" {
        let old = std::mem::take(&mut d.paragraphs);
        let mut out: Vec<Paragraph> = Vec::with_capacity(old.len());
        for mut p in old {
            if let Some(mr) = p.mark_rev.take() {
                match mr.kind {
                    RevKind::Ins => {
                        if let Some(prev) = out.last_mut() {
                            prev.runs.append(&mut p.runs);
                            prev.normalize();
                        } else {
                            out.push(p);
                        }
                        continue;
                    }
                    RevKind::Del => {
                        if mr.old_paras.is_empty() {
                            out.push(p);
                        } else {
                            out.extend(mr.old_paras);
                        }
                        continue;
                    }
                }
            }
            out.push(p);
        }
        d.paragraphs = out;
    } else if view == "final" {
        for p in &mut d.paragraphs {
            p.mark_rev = None;
        }
    }
    d
}

fn revision_ranges(st: &WriterState) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut flat = 0usize;
    for p in &st.doc.paragraphs {
        let ps = flat;
        let pe = flat + p.text_len();
        if p.format_rev.is_some() || p.mark_rev.is_some() {
            out.push((ps, pe.max(ps + 1)));
        }
        for r in &p.runs {
            let len = r.char_len();
            if (r.revision.is_some() || r.format_rev.is_some()) && len > 0 {
                out.push((flat, flat + len));
            }
            flat += len;
        }
        if p.format_rev.is_some() || p.mark_rev.is_some() {
            // Schon oben eingetragen.
        }
        flat += 1;
    }
    out.sort_by_key(|r| r.0);
    out.dedup();
    out
}

fn track_jump(app: &mut App, forward: bool) {
    let cur = app.writer.sel.0;
    let ranges = revision_ranges(&app.writer);
    if ranges.is_empty() {
        dom::toast("Keine Änderung vorhanden.");
        return;
    }
    let target = if forward {
        ranges.iter().find(|(s, _)| *s > cur).or_else(|| ranges.first())
    } else {
        ranges.iter().rev().find(|(s, _)| *s < cur).or_else(|| ranges.last())
    };
    if let Some(&(s, e)) = target {
        app.writer.sel = (s, e);
        render_page(app, app.writer.sel);
    }
}

fn track_next(app: &mut App) {
    track_jump(app, true);
}

fn track_prev(app: &mut App) {
    track_jump(app, false);
}

fn track_accept_one(app: &mut App) {
    push_undo(app);
    let off = app.writer.sel.0;
    if app.writer.doc.accept_revision_at(off) {
        app.writer.saved_label = "Ungespeicherte Änderung".into();
        autosave(app);
        render(app);
        dom::toast("Änderung übernommen.");
    } else {
        dom::toast("Keine Änderung an dieser Stelle.");
    }
}

fn track_reject_one(app: &mut App) {
    push_undo(app);
    let off = app.writer.sel.0;
    if app.writer.doc.reject_revision_at(off) {
        app.writer.saved_label = "Ungespeicherte Änderung".into();
        autosave(app);
        render(app);
        dom::toast("Änderung abgelehnt.");
    } else {
        dom::toast("Keine Änderung an dieser Stelle.");
    }
}

pub fn action(app: &mut App, rest: &str) {
    if let Some(tab) = rest.strip_prefix("tab:") {
        if (tab == "pic" && app.writer.img_sel.is_none()) || (tab == "table" && app.writer.tbl_sel.is_none()) {
            return;
        }
        app.writer.tab = tab.to_string();
        if tab == "file" {
            app.writer.pending = FormatPatch::default();
            app.writer.pending_at = None;
        }
        // Ein laufendes „Format übertragen“ endet beim Wechsel der Registerkarte.
        app.writer.painter = None;
        app.writer.painter_at = None;
        render(app);
        return;
    }
    if let Some(sub) = rest.strip_prefix("spell:") {
        spell_action(app, sub);
        return;
    }
    if let Some(sub) = rest.strip_prefix("rc:") {
        rc_action(app, sub);
        return;
    }
    match rest {
        "new" => {
            app.writer = WriterState::blank();
            autosave(app);
            render(app);
            dom::toast("Neues, leeres Dokument.");
        }
        "save" => save_file(app),
        "save-as" => ask_save_as(app),
        "open" => dom::pick_file(".json,.strudel,application/json"),
        "bold" => toggle_inline(app, "bold"),
        "italic" => toggle_inline(app, "italic"),
        "underline" => toggle_inline(app, "underline"),
        "strike" => toggle_inline(app, "strike"),
        "highlight-none" => {
            let patch = FormatPatch { highlight: Some(None), ..Default::default() };
            if app.writer.sel.0 == app.writer.sel.1 {
                let st = &mut app.writer;
                st.pending.merge(&patch);
                st.pending_at = Some(st.sel);
                sync_toolbar(st);
            } else {
                apply_patch(app, patch);
            }
        }
        "table" => ask_table(app),
        "image" => dom::pick_image(),
        "page-break" => insert_page_break_action(app),
        "header" => ask_header_footer(app, true),
        "footer" => ask_header_footer(app, false),
        "page-numbers" => toggle_page_numbers(app),
        "toc" => insert_toc_action(app),
        "toc-update" => update_toc_action(app),
        "footnote" => insert_footnote_action(app),
        "footnote-del" => delete_footnote_action(app),
        "comment-new" => comment_new(app),
        "comment-del" => comment_delete(app, None),
        "comment-save" => comment_save(app),
        "comment-cancel" => comment_cancel(app),
        "comment-reply-save" => comment_reply_save(app),
        "comment-reply-cancel" => comment_reply_cancel(app),
        "comment-show" => {
            app.writer.show_comments = !app.writer.show_comments;
            refresh_chrome(app);
            sync_comment_view(app);
        }
        "comment-markup" => {
            app.writer.show_markup = !app.writer.show_markup;
            refresh_chrome(app);
            sync_comment_view(app);
        }
        "track-toggle" => {
            app.writer.track_changes = !app.writer.track_changes;
            render(app);
        }
        "track-view:all" => {
            app.writer.track_view = "all".to_string();
            render(app);
        }
        "track-view:final" => {
            app.writer.track_view = "final".to_string();
            render(app);
        }
        "track-view:original" => {
            app.writer.track_view = "original".to_string();
            render(app);
        }
        "track-prev" => track_prev(app),
        "track-next" => track_next(app),
        "track-accept" => track_accept_one(app),
        "track-reject" => track_reject_one(app),
        "track-accept-all" => {
            push_undo(app);
            app.writer.doc.accept_all_revisions();
            app.writer.saved_label = "Ungespeicherte Änderung".into();
            autosave(app);
            render(app);
            dom::toast("Alle Änderungen übernommen.");
        }
        "track-reject-all" => {
            push_undo(app);
            app.writer.doc.reject_all_revisions();
            app.writer.saved_label = "Ungespeicherte Änderung".into();
            autosave(app);
            render(app);
            dom::toast("Alle Änderungen abgelehnt.");
        }
        "undo" => undo(app),
        "redo" => redo(app),
        "find" => find_open(app),
        "find-next" => find_next(app, false),
        "find-prev" => find_next(app, true),
        "find-close" => find_close(app),
        "replace-one" => replace_one(app),
        "replace-all" => replace_all(app),
        "copy" => {
            dom::focus_id("w-page");
            let ok = dom::exec_command("copy", "");
            if !ok {
                dom::toast("Bitte Text markieren und Strg+C drücken.");
            }
        }
        "cut" => {
            dom::focus_id("w-page");
            let ok = dom::exec_command("cut", "");
            if !ok {
                dom::toast("Bitte Text markieren und Strg+X drücken.");
            }
        }
        "paste" => {
            dom::focus_id("w-page");
            dom::toast("Bitte mit Strg+V einfügen – der Browser erlaubt das Einfügen nur über die Tastatur.");
        }
        "ruler" => {
            app.writer.ruler = !app.writer.ruler;
            render(app);
        }
        "spellcheck" => {
            app.writer.spellcheck = !app.writer.spellcheck;
            if app.writer.spellcheck {
                refresh_spell_highlights(app);
            } else {
                clear_spell_highlights();
            }
            render(app);
        }
        "spell-open" => spell_open(app),
        "zoom-in" => {
            app.writer.zoom = (app.writer.zoom + 0.1).min(2.0);
            render(app);
        }
        "zoom-out" => {
            app.writer.zoom = (app.writer.zoom - 0.1).max(0.5);
            render(app);
        }
        "zoom-fit" => {
            app.writer.zoom = 1.0;
            render(app);
            dom::toast("Seitenbreite angepasst – bei schmalem Fenster wird die Seite verkleinert dargestellt.");
        }
        "painter" => toggle_painter(app),
        "img:reset-crop" => {
            if pic_edit(app, |r| r.crop = None) {
                dom::toast("Zuschnitt auf 0 % zurückgesetzt.");
            }
        }
        "img:pos-reset" => {
            pic_edit(app, |r| r.pos = None);
        }
        "img:del" => {
            let Some((pi, ri)) = app.writer.img_sel else { return };
            push_undo(app);
            if let Some(p) = app.writer.doc.paragraphs.get_mut(pi) {
                if ri < p.runs.len() && p.runs[ri].image.is_some() {
                    p.runs.remove(ri);
                }
                if p.runs.is_empty() {
                    p.runs.push(Run::plain(""));
                }
                p.normalize();
            }
            app.writer.img_sel = None;
            app.writer.crop_drag = None;
            if app.writer.tab == "pic" {
                app.writer.tab = "start".to_string();
            }
            app.writer.saved_label = "Ungespeicherte Änderung".into();
            autosave(app);
            render(app);
            dom::toast("Bild gelöscht (Strg+Z macht es rückgängig).");
        }
        _ => {
            if let Some(v) = rest.strip_prefix("toc-jump:") {
                if let Ok(target) = v.parse::<usize>() {
                    toc_jump_action(app, target);
                }
            } else if let Some(v) = rest.strip_prefix("comment-del:") {
                if let Ok(id) = v.parse::<u32>() {
                    comment_delete(app, Some(id));
                }
            } else if let Some(v) = rest.strip_prefix("comment-done:") {
                if let Ok(id) = v.parse::<u32>() {
                    comment_done(app, id);
                }
            } else if let Some(v) = rest.strip_prefix("comment-reply-open:") {
                if let Ok(id) = v.parse::<u32>() {
                    comment_reply_open(app, id);
                }
            } else if let Some(v) = rest.strip_prefix("comment-select:") {
                if let Ok(id) = v.parse::<u32>() {
                    comment_select(app, id);
                }
            } else if let Some(v) = rest.strip_prefix("comment-jump:") {
                if let Ok(id) = v.parse::<u32>() {
                    comment_jump(app, id);
                }
            } else if let Some(kind) = rest.strip_prefix("tbl:") {
                tbl_action(app, kind);
            } else if let Some(v) = rest.strip_prefix("img:sel:") {
                pic_select(app, v);
            } else if let Some(kind) = rest.strip_prefix("shape:") {
                writer_shape_action(app, kind);
            } else if let Some(v) = rest.strip_prefix("zoom:") {
                if let Ok(z) = v.parse::<f32>() {
                    app.writer.zoom = z.clamp(0.5, 2.0);
                    render(app);
                }
            } else if let Some(a) = rest.strip_prefix("align:") {
                apply_align(app, match a {
                    "center" => Align::Center,
                    "right" => Align::Right,
                    "justify" => Align::Justify,
                    _ => Align::Left,
                });
            } else if let Some(l) = rest.strip_prefix("list:") {
                apply_list(app, if l == "number" { ListKind::Number } else { ListKind::Bullet });
            } else if let Some(d) = rest.strip_prefix("indent:") {
                apply_indent(app, if d == "inc" { 1 } else { -1 });
            } else if let Some(id) = rest.strip_prefix("style:") {
                apply_style(app, id);
            } else if let Some(id) = rest.strip_prefix("sym:") {
                let text = match id {
                    "bullet" => "•",
                    "dash" => "–",
                    "emdash" => "—",
                    "euro" => "€",
                    "section" => "§",
                    "copy" => "©",
                    "reg" => "®",
                    "tm" => "™",
                    "date" => {
                        let t = today_string();
                        insert_at_caret(app, &t);
                        return;
                    }
                    "time" => {
                        let t = time_string();
                        insert_at_caret(app, &t);
                        return;
                    }
                    _ => "",
                };
                if !text.is_empty() {
                    insert_at_caret(app, text);
                }
            } else if rest == "page-setup" {
                app.writer.page_setup_open = true;
                render(app);
                render_page_setup_ui(app);
            } else if rest == "ps:close" {
                app.writer.page_setup_open = false;
                render(app);
                render_page_setup_ui(app);
            } else if rest == "ps:default" {
                push_undo(app);
                app.writer.doc.page = strudel_core::writer::PageSetup::standard();
                app.writer.ps_custom = false;
                app.writer.saved_label = "Ungespeicherte Änderung".into();
                autosave(app);
                render(app);
                render_page_setup_ui(app);
            } else if let Some(m) = rest.strip_prefix("margins:") {
                let px = match m {
                    "narrow" => 48.0,
                    "wide" => 130.0,
                    _ => 96.0,
                };
                push_undo(app);
                app.writer.doc.page = app.writer.doc.page.clone().with_margins(px);
                render_page(app, app.writer.sel);
                render(app);
                autosave(app);
            } else if let Some(o) = rest.strip_prefix("orient:") {
                push_undo(app);
                app.writer.doc.page = if o == "landscape" { app.writer.doc.page.clone().landscape() } else { app.writer.doc.page.clone().portrait() };
                render(app);
                autosave(app);
            } else if let Some(p) = rest.strip_prefix("paper:") {
                push_undo(app);
                let landscape = app.writer.doc.page.width > app.writer.doc.page.height;
                let margins = app.writer.doc.page.margin_left;
                let mut page = if p == "letter" { strudel_core::writer::PageSetup::letter() } else { strudel_core::writer::PageSetup::a4() };
                page = page.with_margins(margins);
                if landscape {
                    page = page.landscape();
                }
                app.writer.doc.page = page;
                render(app);
                autosave(app);
            }
        }
    }
}

/// Schaltet „Format übertragen“ um: Quellformat der Markierung aufnehmen oder abbrechen.
fn toggle_painter(app: &mut App) {
    if app.writer.tab == "file" {
        return;
    }
    if app.writer.painter.is_some() {
        app.writer.painter = None;
        app.writer.painter_at = None;
        render(app);
        dom::toast("Format übertragen abgebrochen.");
        return;
    }
    let (s, e) = app.writer.sel;
    if s >= e {
        dom::toast("Bitte zuerst den Quelltext markieren, dessen Format übertragen werden soll.");
        return;
    }
    let sf = effective_format(&app.writer);
    let patch = FormatPatch {
        bold: Some(sf.bold),
        italic: Some(sf.italic),
        underline: Some(sf.underline),
        strike: Some(sf.strike),
        color: Some(if sf.color == DEFAULT_COLOR { None } else { Some(sf.color.clone()) }),
        font: Some(if sf.font == app.writer.doc.font_family { None } else { Some(sf.font.clone()) }),
        size: Some(if (sf.size - app.writer.doc.font_size).abs() < 0.01 { None } else { Some(sf.size) }),
        highlight: Some(sf.highlight.clone()),
    };
    app.writer.painter = Some(PainterFmt { patch, align: sf.align, list: sf.list });
    app.writer.painter_at = Some((s, e));
    render(app);
    dom::toast("Format übernommen – jetzt den Zieltext markieren (Esc bricht ab).");
}

/// Überträgt das gemerkte Schrift- und Absatzformat auf die Markierung `sel`.
fn apply_painter_to(app: &mut App, pf: PainterFmt, sel: (usize, usize)) {
    app.writer.painter = None;
    app.writer.painter_at = None;
    let (s, e) = sel;
    push_undo(app);
    let char_changed = app.writer.doc.apply_format(s, e, &pf.patch);
    let align_changed = app.writer.doc.set_alignment(s, e, pf.align);
    let cur_list = app.writer.doc.selection_format(s, e).list;
    let list_changed = if cur_list != pf.list {
        let kind = if pf.list != ListKind::None { pf.list } else { cur_list };
        app.writer.doc.toggle_list(s, e, kind)
    } else {
        false
    };
    let changed = char_changed || align_changed || list_changed;
    if !changed {
        app.writer.undo.pop();
    } else {
        app.writer.pending = FormatPatch::default();
        app.writer.pending_at = None;
        app.writer.saved_label = "Ungespeicherte Änderung".into();
        autosave(app);
    }
    render(app);
    dom::toast(if changed { "Format übertragen." } else { "Das Format war bereits identisch." });
}

/// „Zeichnen“: Form einfügen oder die Form mit Index `del:N` löschen.
fn writer_shape_action(app: &mut App, kind: &str) {
    if app.writer.tab == "file" {
        return;
    }
    if let Some(idx) = kind.strip_prefix("del:").and_then(|v| v.parse::<usize>().ok()) {
        if app.writer.doc.shapes.get(idx).is_some() {
            push_undo(app);
            app.writer.doc.shapes.remove(idx);
            app.writer.saved_label = "Ungespeicherte Änderung".into();
            autosave(app);
            render(app);
            dom::toast("Form gelöscht.");
        }
        return;
    }
    let (w, h) = match kind {
        "rect" => (160.0, 90.0),
        "ellipse" => (130.0, 90.0),
        "line" => (180.0, 12.0),
        "arrow" => (180.0, 16.0),
        _ => return,
    };
    let fill = dom::el_by_id::<HtmlInputElement>("w-shape-fill").map(|i| i.value()).unwrap_or_else(|| "#dbe5f4".into());
    let line = dom::el_by_id::<HtmlInputElement>("w-shape-line").map(|i| i.value()).unwrap_or_else(|| "#2b579a".into());
    let n = app.writer.doc.shapes.len() as f32;
    let off = (n % 6.0) * 22.0;
    let (x, y) = (96.0 + off, 96.0 + off);
    push_undo(app);
    app.writer.doc.shapes.push(DocShape {
        kind: kind.to_string(),
        x,
        y,
        w,
        h,
        fill: if kind == "line" || kind == "arrow" { String::new() } else { fill },
        line,
    });
    app.writer.saved_label = "Ungespeicherte Änderung".into();
    autosave(app);
    render(app);
    dom::toast(&format!("{} auf der ersten Seite eingefügt (x {:.0}, y {:.0}).", shape_kind_label(kind), x, y));
}

fn ask_table(app: &mut App) {
    push_modal(
        app,
        crate::Modal {
            title: "Tabelle einfügen".into(),
            message: "Wie viele Zeilen und Spalten soll die Tabelle haben?\\nBeispiel: 3 x 3".into(),
            input: Some("3 x 3".into()),
            placeholder: "Zeilen x Spalten".into(),
            confirm_label: "Einfügen".into(),
            action: "do:table".into(),
            formats: Vec::new(),
            cancel: true,
            danger: false,
        },
    );
}

fn ask_header_footer(app: &mut App, header: bool) {
    let cur = if header { app.writer.doc.header.clone() } else { app.writer.doc.footer.clone() };
    push_modal(
        app,
        crate::Modal {
            title: if header { "Kopfzeile".into() } else { "Fußzeile".into() },
            message: if header {
                "Text der Kopfzeile – erscheint oben auf jeder Seite.\\nLeer lassen entfernt die Kopfzeile.".into()
            } else {
                "Text der Fußzeile – erscheint unten auf jeder Seite.\\nLeer lassen entfernt die Fußzeile.".into()
            },
            input: Some(cur),
            placeholder: if header { "z. B. Projektbericht 2026".into() } else { "z. B. Vertraulich".into() },
            confirm_label: "Übernehmen".into(),
            action: if header { "do:header".into() } else { "do:footer".into() },
            formats: Vec::new(),
            cancel: true,
            danger: false,
        },
    );
}

fn insert_page_break_action(app: &mut App) {
    let (s, e) = app.writer.sel;
    let total = app.writer.doc.total_chars();
    let (s, e) = (s.min(total), e.min(total));
    push_undo(app);
    let caret = app.writer.doc.insert_page_break(e);
    app.writer.doc.normalize();
    app.writer.pending = FormatPatch::default();
    app.writer.pending_at = None;
    app.writer.saved_label = "Ungespeicherte Änderung".into();
    render_page(app, (caret, caret));
    autosave(app);
    let _ = s;
    dom::toast("Seitenumbruch eingefügt – der folgende Absatz beginnt auf einer neuen Seite.");
}

fn insert_paragraph_action(app: &mut App) {
    if app.writer.merge_view {
        return;
    }
    let (_, e) = app.writer.sel;
    let total = app.writer.doc.total_chars();
    let off = e.min(total);
    push_undo(app);
    let old_doc = app.writer.doc.clone();
    let (pi, _) = old_doc.locate(off);
    let old_p = old_doc.paragraphs.get(pi).cloned().unwrap_or_default();
    app.writer.doc.insert_paragraph_break(off);
    if app.writer.track_changes {
        let id = app.writer.doc.rev_next;
        let date = now_iso();
        let author = track_author_of(&app.writer);
        if let Some(p2) = app.writer.doc.paragraphs.get_mut(pi + 1) {
            p2.mark_rev = Some(MarkRev { kind: RevKind::Ins, id, author, date, old_paras: vec![old_p] });
        }
        app.writer.doc.rev_next = id + 1;
    }
    app.writer.doc.normalize();
    app.writer.pending = FormatPatch::default();
    app.writer.pending_at = None;
    app.writer.saved_label = "Ungespeicherte Änderung".into();
    let caret = app.writer.doc.para_range((pi + 1).min(app.writer.doc.paragraphs.len().saturating_sub(1))).0;
    render_page(app, (caret, caret));
    autosave(app);
}

fn insert_table_action(app: &mut App, rows: usize, cols: usize) {
    let (s, _) = app.writer.sel;
    push_undo(app);
    app.writer.doc.insert_table_at(s, rows, cols);
    app.writer.doc.normalize();
    app.writer.saved_label = "Ungespeicherte Änderung".into();
    render_page(app, app.writer.sel);
    autosave(app);
    dom::toast(&format!("Tabelle mit {rows} × {cols} Zellen eingefügt – klicken Sie in eine Zelle, um zu schreiben."));
}

fn toggle_page_numbers(app: &mut App) {
    push_undo(app);
    app.writer.doc.page_numbers = !app.writer.doc.page_numbers;
    app.writer.saved_label = "Ungespeicherte Änderung".into();
    render_page(app, app.writer.sel);
    autosave(app);
    dom::toast(if app.writer.doc.page_numbers {
        "Seitenzahlen eingeblendet – unten rechts auf jeder Seite."
    } else {
        "Seitenzahlen ausgeblendet."
    });
}

fn insert_toc_action(app: &mut App) {
    rebuild_toc_action(app, "Inhaltsverzeichnis eingefügt");
}

fn update_toc_action(app: &mut App) {
    rebuild_toc_action(app, "Inhaltsverzeichnis aktualisiert");
}

fn rebuild_toc_action(app: &mut App, label: &str) {
    push_undo(app);
    let n = app.writer.doc.update_toc();
    app.writer.doc.normalize();
    let caret = if n < app.writer.doc.paragraphs.len() { app.writer.doc.para_range(n).0 } else { app.writer.doc.total_chars() };
    app.writer.pending = FormatPatch::default();
    app.writer.pending_at = None;
    app.writer.fn_sel = None;
    app.writer.saved_label = "Ungespeicherte Änderung".into();
    render_page(app, (caret, caret));
    refresh_chrome(app);
    autosave(app);
    dom::toast(&format!("{label} ({} Einträge).", app.writer.doc.toc_entries().len()));
}

fn focus_footnote_text(id: u32, at_end: bool) {
    let Some(page) = dom::el_by_id::<HtmlElement>("w-page") else { return };
    let Ok(Some(el)) = page.query_selector(&format!(".w-fn-text[data-fn=\"{id}\"]")) else { return };
    let Ok(el) = el.dyn_into::<HtmlElement>() else { return };
    let _ = el.focus();
    if let Ok(range) = dom::doc().create_range() {
        let _ = range.select_node_contents(&el);
        if at_end {
            // DOM: collapse() ohne Argument faltet ans Ende.
            let _ = range.collapse();
        }
        if let Ok(Some(sel)) = dom::win().get_selection().map(|s| s) {
            let _ = sel.remove_all_ranges();
            let _ = sel.add_range(&range);
        }
    }
    el.scroll_into_view();
}

fn insert_footnote_action(app: &mut App) {
    let total = app.writer.doc.total_chars();
    let at = app.writer.sel.1.min(total);
    push_undo(app);
    let (id, caret) = app.writer.doc.insert_footnote(at);
    app.writer.doc.normalize();
    app.writer.pending = FormatPatch::default();
    app.writer.pending_at = None;
    app.writer.fn_sel = Some(id);
    app.writer.saved_label = "Ungespeicherte Änderung".into();
    render_page(app, (caret, caret));
    refresh_chrome(app);
    focus_footnote_text(id, true);
    autosave(app);
    let n = app.writer.doc.footnote_number(id).unwrap_or(1);
    dom::toast(&format!("Fußnote {n} eingefügt – schreiben Sie den Text im Fußnotenbereich am Seitenende."));
}

fn delete_footnote_action(app: &mut App) {
    let id = app.writer.fn_sel.or_else(|| app.writer.doc.footnote_near(app.writer.sel.0));
    let Some(id) = id else {
        dom::toast("Keine Fußnote gefunden – klicken Sie auf eine Fußnotenmarke oder in den Fußnotentext.");
        return;
    };
    let n = app.writer.doc.footnote_number(id).unwrap_or(0);
    push_undo(app);
    if !app.writer.doc.remove_footnote(id) {
        app.writer.undo.pop();
        return;
    }
    app.writer.doc.normalize();
    app.writer.fn_sel = None;
    app.writer.saved_label = "Ungespeicherte Änderung".into();
    render_page(app, app.writer.sel);
    refresh_chrome(app);
    autosave(app);
    dom::toast(&format!("Fußnote {n} gelöscht – die übrigen Fußnoten sind neu nummeriert (Strg+Z macht es rückgängig)."));
}

fn toc_jump_action(app: &mut App, target: usize) {
    let Some(p) = app.writer.doc.paragraphs.get(target) else { return };
    if !matches!(p.style.as_deref(), Some("title" | "h1" | "h2" | "h3")) {
        return;
    }
    let start = app.writer.doc.para_range(target).0;
    app.writer.sel = (start, start);
    restore_selection(start, start);
    if let Some(el) = dom::qs(&format!("#w-page .w-p[data-pi=\"{target}\"]")) {
        if let Some(h) = el.dyn_ref::<HtmlElement>() {
            h.scroll_into_view();
        }
    }
}

/// Called when the image picker returned a file (data URL).
pub fn on_image_loaded(app: &mut App, data_url: &str, natural_w: f32, natural_h: f32) {
    if app.view != View::Writer || !data_url.starts_with("data:image/") {
        return;
    }
    let total = app.writer.doc.total_chars();
    let s = app.writer.sel.1.min(total);
    let (pi, _) = app.writer.doc.locate(s);
    let usable = app.writer.doc.page.width - app.writer.doc.page.margin_left - app.writer.doc.page.margin_right;
    let w = if natural_w > 1.0 { natural_w.min(480.0).min(usable) } else { 320.0 };
    let h = if natural_w > 1.0 && natural_h > 1.0 { Some((w * natural_h / natural_w).max(8.0)) } else { None };
    push_undo(app);
    let mut new_idx = None;
    if let Some(p) = app.writer.doc.paragraphs.get_mut(pi) {
        let mut run = Run::image(data_url, w);
        run.image_h = h;
        p.runs.push(run);
        p.normalize();
        new_idx = p.runs.iter().rposition(|r| r.image.is_some());
    }
    app.writer.saved_label = "Ungespeicherte Änderung".into();
    app.writer.img_sel = new_idx.map(|ri| (pi, ri));
    if let Some((_, ri)) = app.writer.img_sel {
        let _ = ri;
        autosave(app);
        let scroll = dom::el_by_id::<HtmlElement>("w-scroll").map(|s| (s.scroll_left(), s.scroll_top())).unwrap_or((0, 0));
        render(app);
        if let Some(s) = dom::el_by_id::<HtmlElement>("w-scroll") {
            s.set_scroll_left(scroll.0);
            s.set_scroll_top(scroll.1);
        }
        dom::toast("Bild eingefügt und markiert – im Register „Bild“ oder an den Griffen zuschneiden und einstellen.");
    } else {
        render_page(app, app.writer.sel);
        autosave(app);
        dom::toast("Bild eingefügt – es steht am Ende des aktuellen Absatzes.");
    }
}

/// Dialog results for Writer (table, header, footer).
pub fn do_modal(app: &mut App, action: &str, value: &str) {
    match action {
        "do:header" | "do:footer" => {
            let header = action == "do:header";
            push_undo(app);
            let text = value.trim().to_string();
            let empty = text.is_empty();
            if header {
                app.writer.doc.header = text;
            } else {
                app.writer.doc.footer = text;
            }
            app.writer.saved_label = "Ungespeicherte Änderung".into();
            render_page(app, app.writer.sel);
            autosave(app);
            dom::toast(match (header, empty) {
                (true, true) => "Kopfzeile entfernt.",
                (true, false) => "Kopfzeile gesetzt – sie erscheint oben auf jeder Seite.",
                (false, true) => "Fußzeile entfernt.",
                (false, false) => "Fußzeile gesetzt – sie erscheint unten auf jeder Seite.",
            });
        }
        "do:table" => {
            if let Some((rows, cols)) = parse_table_size(value) {
                insert_table_action(app, rows, cols);
            } else {
                dom::toast("Bitte Zeilen und Spalten angeben, z. B. „3 x 3“ (1–50 Zeilen, 1–12 Spalten).");
            }
        }
        _ => {}
    }
}

fn parse_table_size(text: &str) -> Option<(usize, usize)> {
    let parts: Vec<&str> = text
        .split(|c: char| c == 'x' || c == 'X' || c == '×' || c == '*' || c == ',' || c.is_whitespace())
        .filter(|p| !p.is_empty())
        .collect();
    if parts.len() != 2 {
        return None;
    }
    let r: usize = parts[0].parse().ok()?;
    let c: usize = parts[1].parse().ok()?;
    if r == 0 || c == 0 || r > 50 || c > 12 {
        return None;
    }
    Some((r, c))
}

/// Keyboard shortcuts for Writer. Returns true when the key was handled.
pub fn on_keydown(app: &mut App, ev: &web_sys::KeyboardEvent) -> bool {
    let ctrl = ev.ctrl_key() || ev.meta_key();
    let key = ev.key();
    let k = key.to_ascii_lowercase();
    if key == "Escape" && app.writer.img_sel.is_some() {
        ev.prevent_default();
        app.writer.img_sel = None;
        app.writer.crop_drag = None;
        if app.writer.tab == "pic" {
            app.writer.tab = "start".to_string();
        }
        refresh_chrome(app);
        let sel = app.writer.sel;
        render_page(app, sel);
        return true;
    }
    if key == "Escape" && app.writer.painter.is_some() {
        ev.prevent_default();
        toggle_painter(app);
        return true;
    }
    // In Tabellenzellen ziehen Tab, Umschalt+Tab und Enter weiter (wie in
    // einer Tabellenkalkulation): Tab = nächste Zelle, Enter = Zelle darunter.
    if app.writer.tab != "file" && !ctrl && !ev.alt_key() {
        if key == "Tab" {
            if table_cell_move(app, if ev.shift_key() { "prev" } else { "next" }) {
                ev.prevent_default();
                return true;
            }
        } else if key == "Enter" && !ev.shift_key() {
            if table_cell_move(app, "down") {
                ev.prevent_default();
                return true;
            }
        }
    }
    if ctrl && !ev.alt_key() {
        match k.as_str() {
            "s" => {
                ev.prevent_default();
                if ev.shift_key() {
                    ask_save_as(app);
                } else {
                    save_file(app);
                }
                return true;
            }
            "o" => {
                ev.prevent_default();
                dom::pick_file(".json,.strudel,application/json");
                return true;
            }
            "z" if !app.writer.undo.is_empty() => {
                ev.prevent_default();
                if ev.shift_key() {
                    redo(app);
                } else {
                    undo(app);
                }
                return true;
            }
            "y" if !app.writer.redo.is_empty() => {
                ev.prevent_default();
                redo(app);
                return true;
            }
            "b" if app.writer.tab != "file" => {
                ev.prevent_default();
                toggle_inline(app, "bold");
                return true;
            }
            "i" if app.writer.tab != "file" => {
                ev.prevent_default();
                toggle_inline(app, "italic");
                return true;
            }
            "u" if app.writer.tab != "file" => {
                ev.prevent_default();
                toggle_inline(app, "underline");
                return true;
            }
            "p" => {
                ev.prevent_default();
                crate::print_ui::open(app);
                return true;
            }
            // Strg+H: Suchen und Ersetzen im Dokument (Ersatz für Strg+F).
            "h" if app.writer.tab != "file" => {
                ev.prevent_default();
                find_open(app);
                return true;
            }
            // Strg+F: soll im Dokument suchen. Lässt der Browser das zu, öffnet
            // sich unsere Leiste; in Chromium kann zusätzlich die Seitensuche
            // erscheinen (Hinweis steht in der Leiste).
            "f" if app.writer.tab != "file" => {
                ev.prevent_default();
                find_open(app);
                return true;
            }
            // Strg+Pos1 / Strg+Ende: immer in den Text der ersten bzw. letzten
            // Seite springen. Ohne das setzt der Browser den Schreibzeiger bei
            // Dokumenten mit Textfeld/Form am Seitenende außerhalb der Seite ab.
            "home" | "end" if app.writer.tab != "file" => {
                ev.prevent_default();
                let target = if k == "home" { 0 } else { app.writer.doc.total_chars() };
                app.writer.pending = FormatPatch::default();
                app.writer.pending_at = None;
                app.writer.sel = (target, target);
                restore_selection(target, target);
                update_status(&app.writer);
                return true;
            }
            "enter" if app.writer.tab != "file" && !ev.shift_key() && !ev.alt_key() => {
                ev.prevent_default();
                insert_paragraph_action(app);
                return true;
            }
            _ => {}
        }
    }
    if k == "f12" {
        ev.prevent_default();
        ask_save_as(app);
        return true;
    }
    if k == "escape" && app.writer.tab == "file" {
        app.writer.tab = "start".into();
        render(app);
        return true;
    }
    false
}

/// Move the caret between table cells: `"next"` / `"prev"` (Tab, Shift+Tab)
/// or `"down"` (Enter, same column in the next row). At the last cell/row a
/// new row with the same number of cells is added, like in common word
/// processors. Returns false when the caret is not inside a table cell.
fn table_cell_move(app: &mut App, how: &str) -> bool {
    let Some(sel) = dom::win().get_selection().ok().flatten() else { return false };
    let Some(anchor) = sel.anchor_node() else { return false };
    let mut cur: Option<Element> = match anchor.dyn_into::<Element>() {
        Ok(e) => Some(e),
        Err(n) => n.parent_element(),
    };
    let mut cell: Option<Element> = None;
    while let Some(e) = cur {
        let tag = e.tag_name();
        if tag == "TH" || tag == "TD" {
            cell = Some(e);
            break;
        }
        if tag == "TABLE" || tag == "BODY" {
            break;
        }
        cur = e.parent_element();
    }
    let Some(cell) = cell else { return false };
    let Ok(Some(table)) = cell.closest("table") else { return false };
    let cells_of = |t: &Element| -> Vec<Element> {
        t.query_selector_all("th,td")
            .map(|l| (0..l.length()).filter_map(|i| l.item(i)).filter_map(|n| n.dyn_into::<Element>().ok()).collect())
            .unwrap_or_default()
    };
    let list = cells_of(&table);
    if list.is_empty() {
        return false;
    }
    let Some(idx) = list.iter().position(|c| c.is_same_node(Some(&cell))) else { return false };
    let cols = table
        .query_selector("tr")
        .ok()
        .flatten()
        .map(|r| cells_of(&r).len())
        .unwrap_or(1)
        .max(1);
    let mut want: Option<usize> = match how {
        "prev" => Some(if idx == 0 { list.len() - 1 } else { idx - 1 }),
        "next" => Some(idx + 1),
        _ => {
            let row = idx / cols;
            let col = idx % cols;
            let rows = (list.len() + cols - 1) / cols;
            if row + 1 < rows {
                Some((row + 1) * cols + col)
            } else {
                None
            }
        }
    };
    if want.map(|w| w >= list.len()).unwrap_or(true) {
        // Neue Zeile am Ende der Tabelle anfügen (Index der Tabelle merken,
        // weil ein Neuzeichnen die DOM-Knoten ersetzen kann).
        let tables: Vec<Element> = dom::qs("#w-page")
            .map(|p| p.query_selector_all(".w-table").map(|l| (0..l.length()).filter_map(|i| l.item(i)).filter_map(|n| n.dyn_into::<Element>().ok()).collect()).unwrap_or_default())
            .unwrap_or_default();
        let table_idx = tables.iter().position(|t| t.is_same_node(Some(&table)));
        let Ok(tr) = dom::doc().create_element("tr") else { return true };
        for _ in 0..cols {
            let Ok(td) = dom::doc().create_element("td") else { continue };
            let _ = td.set_attribute("contenteditable", "true");
            let _ = tr.append_child(&td);
        }
        if table.append_child(&tr).is_err() {
            return true;
        }
        on_page_input(app);
        let list2 = dom::qs("#w-page")
            .map(|p| p.query_selector_all(".w-table").map(|l| (0..l.length()).filter_map(|i| l.item(i)).filter_map(|n| n.dyn_into::<Element>().ok()).collect::<Vec<_>>()).unwrap_or_default())
            .unwrap_or_default();
        let table2 = table_idx.and_then(|i| list2.get(i)).cloned();
        let cells2 = table2.as_ref().map(|t| cells_of(t)).unwrap_or_default();
        let new_idx = if how == "down" {
            (idx / cols + 1) * cols + (idx % cols)
        } else {
            idx + 1
        };
        want = Some(new_idx.min(cells2.len().saturating_sub(1)));
        if let Some(t) = &table2 {
            let list3 = cells_of(t);
            return caret_to_cell(list3.get(want.unwrap_or(0)));
        }
        return caret_to_cell(list.first());
    }
    caret_to_cell(list.get(want.unwrap_or(0)))
}

fn caret_to_cell(target: Option<&Element>) -> bool {
    let Some(target) = target else { return true };
    let Ok(range) = dom::doc().create_range() else { return true };
    let end = target.child_nodes().length();
    if range.set_start(target, end).is_err() || range.set_end(target, end).is_err() {
        return true;
    }
    range.collapse();
    if let Ok(Some(sel)) = dom::win().get_selection().map(|s| s) {
        let _ = sel.remove_all_ranges();
        let _ = sel.add_range(&range);
    }
    true
}

/// Show the rename dialog for the document title.
pub fn ask_rename(app: &mut App) {
    let title = app.writer.doc.title.clone();
    push_modal(
        app,
        crate::Modal {
            title: "Dokument umbenennen".into(),
            message: "Geben Sie einen neuen Namen für das Dokument ein.".into(),
            input: Some(title),
            placeholder: "Dokumentname".into(),
            confirm_label: "Umbenennen".into(),
            action: "do:rename".into(),
            formats: Vec::new(),
            cancel: true,
            danger: false,
        },
    );
}

pub fn do_rename(app: &mut App, value: &str) {
    let name = value.trim();
    if name.is_empty() {
        return;
    }
    app.writer.doc.title = name.chars().take(80).collect();
    app.writer.tab = "start".into();
    render(app);
    autosave(app);
}

/// Called for "Datei → Schließen" and app launcher while in Writer.
pub fn flush(app: &App) {
    autosave(app);
}

pub fn status_html() -> String {
    r##"<div class="statusbar"><div class="sb-left"><span id="sb-writer-left" class="sb-item">Seite 1 von 1</span></div><div class="sb-spacer"></div><div class="sb-right"><button class="sb-btn active" data-action="writer:view:pages" title="Seitenlayout">Seitenlayout</button><button class="sb-btn" data-action="writer:zoom-fit" title="Seitenbreite anpassen">Seitenbreite</button><span class="sb-sep"></span><button class="sb-btn" data-action="writer:zoom-out" title="Verkleinern (Strg+Mausrad)">−</button><input type="range" id="sb-zoom" class="sb-zoom" data-field="sb-zoom" min="50" max="200" step="10" value="100" title="Zoom" aria-label="Zoom"><button class="sb-btn" data-action="writer:zoom-in" title="Vergrößern">+</button><span id="sb-zoom-val" class="sb-item sb-zoomval">100 %</span><span class="sb-sep"></span><span id="sb-writer-lang" class="sb-item">Deutsch (Deutschland)</span></div></div>"##.to_string()
}

pub fn main_html(app: &App) -> String {
    let st = &app.writer;
    let zf = st.zoom * st.fit;
    // Seriendruck: Fertig gestellte Dokumente werden anstelle der Vorlage angezeigt.
    let merge_n = st.merge_docs.len();
    let viewing_merge = st.merge_view && merge_n > 0;
    let midx = st.merge_idx.min(merge_n.saturating_sub(1));
    let tracked_doc = if viewing_merge { None } else { Some(tracked_view_doc(&st.doc, &st.track_view)) };
    let view_doc = if viewing_merge { &st.merge_docs[midx] } else { tracked_doc.as_ref().unwrap() };
    let merge_bar = if viewing_merge {
        let name = st.merge_names.get(midx).cloned().unwrap_or_default();
        let name = merge_display_name(&name, midx + 1);
        let who = if name.is_empty() { String::new() } else { format!(" · {}", dom::esc(&name)) };
        format!(
            "<div class=\"w-merge-bar\"><span class=\"w-merge-info\"><b>Seriendruck</b> · Empfänger {} von {}<span class=\"w-merge-who\">{}</span></span><span class=\"w-merge-sp\"></span><button class=\"btn keep-focus\" data-action=\"writer:rc:prev\"{} title=\"Vorheriger Empfänger\">◀ Zurück</button><button class=\"btn keep-focus\" data-action=\"writer:rc:next\"{} title=\"Nächster Empfänger\">Weiter ▶</button><button class=\"btn keep-focus\" data-action=\"writer:rc:exit\" title=\"Zurück zur Vorlage mit den Platzhaltern\">Zur Vorlage</button></div>",
            midx + 1,
            merge_n,
            who,
            if midx == 0 { " disabled" } else { "" },
            if midx + 1 >= merge_n { " disabled" } else { "" },
        )
    } else {
        String::new()
    };
    let ruler = if st.ruler {
        let (ml, mr) = view_doc.page.side_margins(0);
        let rright = view_doc.page.width - mr;
        format!(
            "<div class=\"w-ruler-row\"><div class=\"w-ruler\" style=\"width:{}px;zoom:{zf}\"><div class=\"w-rband\" style=\"left:0;width:{}px\"></div><div class=\"w-rband\" style=\"left:{}px;width:{}px\"></div><div class=\"w-rmark\" style=\"left:{}px\"></div><div class=\"w-rmark right\" style=\"left:{}px\"></div></div></div>",
            view_doc.page.width, ml, rright, mr, ml, rright
        )
    } else {
        String::new()
    };
    // Senkrechtes Lineal: so hoch wie die erste Seite, mit grauen Bändern für
    // oberen und unteren Seitenrand und Marken an den Rändern des Textbereichs.
    let vruler = if st.ruler {
        let p = &view_doc.page;
        format!(
            "<div id=\"w-vruler\" class=\"w-vruler\" title=\"Senkrechtes Lineal: grau = Seitenrand oben/unten (je {} mm), weiß = Textbereich\" style=\"height:{:.0}px\"><div class=\"w-vband top\" style=\"height:{:.0}px\"></div><div class=\"w-vband bottom\" style=\"top:{:.0}px;height:{:.0}px\"></div><div class=\"w-vmark\" style=\"top:{:.0}px\"></div><div class=\"w-vmark\" style=\"top:{:.0}px\"></div></div>",
            (p.margin_top / 96.0 * 25.4).round() as i32,
            p.height,
            p.margin_top,
            p.height - p.margin_bottom,
            p.margin_bottom,
            p.margin_top,
            p.height - p.margin_bottom
        )
    } else {
        String::new()
    };
    let find_bar = if st.find_open { find_bar_html(st) } else { String::new() };
    let comments = comments_panel_html(st);
    let narrow = dom::win().inner_width().ok().and_then(|v| v.as_f64()).unwrap_or(1280.0) <= COMMENT_NARROW_PX;
    let work_cls = format!(
        "w-work{}{}{}",
        if narrow { " narrow" } else { "" },
        if st.show_comments { "" } else { " comments-off" },
        if st.show_markup { "" } else { " no-markup" }
    );
    format!(
        r##"<div class="app-body">
  <div class="writer-main">
    {ruler}
    {find_bar}
    {merge_bar}
    <div class="w-scroll" id="w-scroll">
      <div id="w-work" class="{work_cls}">
        <div class="w-page-wrap{painting}" style="zoom:{zoom}">
          {vruler}
          <div id="w-page" class="w-pages" contenteditable="{ed}" spellcheck="{spell}">{inner}</div>
        </div>
        {comments}
        <svg id="w-cmt-svg" class="w-cmt-svg" aria-hidden="true"></svg>
      </div>
    </div>
  </div>
  {status}
</div>
"##,
        ruler = ruler,
        find_bar = find_bar,
        vruler = vruler,
        zoom = zf,
        merge_bar = merge_bar,
        work_cls = work_cls,
        comments = comments,
        painting = if st.painter.is_some() && !viewing_merge { " painting" } else { "" },
        ed = if viewing_merge { "false" } else { "true" },
        spell = "false",
        inner = pages_html_sel(view_doc, true, if viewing_merge { None } else { st.img_sel }, &st.track_view),
        status = status_html(),
    )
}

// ---------------------------------------------------------------------------
// Kontextregister „Bild“: Zuschneiden, Größe, Position, Umbruch
// ---------------------------------------------------------------------------

/// Registerkarten inklusive Kontextregister „Bild“, solange ein Bild markiert ist.
fn tabs_for(st: &WriterState) -> String {
    let mut tabs = tabs_html("writer", TABS, &st.tab);
    let mut ctx = String::new();
    if st.img_sel.is_some() && st.tab != "file" {
        let act = if st.tab == "pic" { " active" } else { "" };
        ctx.push_str(&format!(
            "<button class=\"rtab ctx keep-focus{act}\" data-action=\"writer:tab:pic\" title=\"Bildwerkzeuge: Zuschneiden, Größe, Position, Umbruch\">Bild</button>"
        ));
    }
    if st.tbl_sel.is_some() && st.tab != "file" {
        let act = if st.tab == "table" { " active" } else { "" };
        ctx.push_str(&format!(
            "<button class=\"rtab ctx keep-focus{act}\" data-action=\"writer:tab:table\" title=\"Tabellenwerkzeuge: Zeilen, Spalten, Verbinden, Rahmen, Kopfzeile\">Tabelle</button>"
        ));
    }
    if !ctx.is_empty() {
        ctx.push_str("<div class=\"ribbon-tabs-spacer\">");
        tabs = tabs.replacen("<div class=\"ribbon-tabs-spacer\">", &ctx, 1);
    }
    tabs
}

/// Zeichnet nur Titelleiste und Menüband neu (Seite und Auswahl bleiben unberührt).
fn refresh_chrome(app: &mut App) {
    if (app.writer.tab == "pic" && app.writer.img_sel.is_none()) || (app.writer.tab == "table" && app.writer.tbl_sel.is_none()) {
        app.writer.tab = "start".to_string();
    }
    let tabs = tabs_for(&app.writer);
    let body = if app.writer.tab == "file" {
        String::new()
    } else {
        format!("<div class=\"ribbon-body\">{}</div>", ribbon_panel(&app.writer))
    };
    if let Some(r) = dom::qs(".ribbon") {
        r.set_inner_html(&format!("{tabs}{body}"));
        crate::i18n::localize_element(&r);
    }
    crate::fit_ribbon();
    sync_toolbar(&app.writer);
}

// ---------------------------------------------------------------------------
// Kontextregister „Tabelle“: Zeilen/Spalten, Verbinden/Teilen, Rahmen, Kopfzeile
// ---------------------------------------------------------------------------

fn tbl_col_name(mut c: usize) -> String {
    let mut s = String::new();
    loop {
        s.insert(0, (b'A' + (c % 26) as u8) as char);
        if c < 26 {
            break;
        }
        c = c / 26 - 1;
    }
    s
}

/// Zelle (td/th) der Writer-Tabelle, in der der DOM-Knoten liegt.
fn closest_table_cell(node: &Node) -> Option<Element> {
    let el: Element = match node.node_type() {
        Node::TEXT_NODE => node.parent_element()?,
        Node::ELEMENT_NODE => node.unchecked_ref::<Element>().clone(),
        _ => return None,
    };
    let cell = el.closest("td,th").ok().flatten()?;
    cell.closest("table.w-table").ok().flatten()?;
    cell.closest("#w-page").ok().flatten()?;
    Some(cell)
}

fn table_cell_coords(cell: &Element) -> Option<(usize, usize, usize)> {
    let table = cell.closest("table.w-table").ok().flatten()?;
    let ti = table.get_attribute("data-table").and_then(|v| v.parse::<usize>().ok()).unwrap_or(0);
    if let (Some(r), Some(c)) = (
        cell.get_attribute("data-r").and_then(|v| v.parse::<usize>().ok()),
        cell.get_attribute("data-c").and_then(|v| v.parse::<usize>().ok()),
    ) {
        return Some((ti, r, c));
    }
    // Fallback für Zeilen, die per Tab direkt im DOM angehängt wurden.
    let tr = cell.parent_element().filter(|p| p.tag_name() == "TR")?;
    let trs = table.query_selector_all("tr").ok()?;
    let mut r: Option<usize> = None;
    for i in 0..trs.length() {
        if let Some(t) = trs.item(i) {
            if t.is_same_node(Some(tr.unchecked_ref::<Node>())) {
                r = Some(i as usize);
                break;
            }
        }
    }
    let mut c = 0usize;
    let mut prev = cell.previous_element_sibling();
    while let Some(p) = prev {
        if p.tag_name() == "TD" || p.tag_name() == "TH" {
            c += 1;
        }
        prev = p.previous_element_sibling();
    }
    Some((ti, r?, c))
}

/// Aktive Zelle (Tabelle, Zeile, Spalte) und markierter Bereich aus der Browser-Auswahl.
fn table_selection_info() -> Option<(Option<(usize, usize, usize)>, Option<(usize, usize, usize, usize, usize)>)> {
    let sel = dom::win().get_selection().ok().flatten()?;
    let anchor = sel.anchor_node()?;
    let ac = closest_table_cell(&anchor)?;
    let (ta, ar, acol) = table_cell_coords(&ac)?;
    let mut range = None;
    if let Some(focus) = sel.focus_node() {
        if let Some(fc) = closest_table_cell(&focus) {
            if let Some((tf, fr, fcol)) = table_cell_coords(&fc) {
                if tf == ta {
                    range = Some((ta, ar.min(fr), acol.min(fcol), ar.max(fr), acol.max(fcol)));
                }
            }
        }
    }
    Some((Some((ta, ar, acol)), range))
}

fn table_panel(st: &WriterState) -> String {
    let Some((ti, r, c)) = st.tbl_sel else { return String::new() };
    let Some(t) = st.doc.tables.get(ti) else { return String::new() };
    let rows = t.rows.len();
    let cols = t.cols().max(1);
    let border = t.border_mode();
    let multi = st
        .tbl_range
        .map(|(_, r1, c1, r2, c2)| r1 != r2 || c1 != c2)
        .unwrap_or(false);
    let merged_cell = t.merge_covering(r, c).map(|m| m.rs > 1 || m.cs > 1).unwrap_or(false);
    let border_on = border != "none";
    let range_txt = match st.tbl_range {
        Some((_, r1, c1, r2, c2)) if r1 != r2 || c1 != c2 => format!(" · Bereich {}{}:{}{}", tbl_col_name(c1), r1 + 1, tbl_col_name(c2), r2 + 1),
        _ => String::new(),
    };
    format!(
        r##"<div class="ribbon-panel">
  <div class="rgroup"><div class="rgroup-body"><div class="hint">Tabelle <b>{rows} × {cols}</b> · Zelle <b>{cell}</b>{range_txt}. Befehle wirken auf die aktuelle Zelle bzw. den markierten Bereich.</div></div><div class="rgroup-label">Tabelle</div></div>
  <div class="rgroup"><div class="rgroup-body"><div class="rrow">
    <button class="rbtn sm keep-focus" data-action="writer:tbl:row-above" title="Zeile oberhalb der aktuellen Zelle einfügen">Zeile oben</button>
    <button class="rbtn sm keep-focus" data-action="writer:tbl:row-below" title="Zeile unterhalb der aktuellen Zelle einfügen">Zeile unten</button>
    <button class="rbtn sm keep-focus" data-action="writer:tbl:col-left" title="Spalte links der aktuellen Zelle einfügen">Spalte links</button>
    <button class="rbtn sm keep-focus" data-action="writer:tbl:col-right" title="Spalte rechts der aktuellen Zelle einfügen">Spalte rechts</button>
  </div></div><div class="rgroup-label">Einfügen</div></div>
  <div class="rgroup"><div class="rgroup-body"><div class="rrow">
    <button class="rbtn sm keep-focus" data-action="writer:tbl:merge" title="Markierte Zellen zu einer Zelle verbinden" data-dis="merge"{merge_dis}>Zelle verbinden</button>
    <button class="rbtn sm keep-focus" data-action="writer:tbl:split" title="Verbundene Zelle wieder teilen"{split_dis}>Zelle teilen</button>
  </div></div><div class="rgroup-label">Verbinden</div></div>
  <div class="rgroup"><div class="rgroup-body"><div class="rrow">
    <button class="rbtn sm keep-focus{act_border}" data-action="writer:tbl:border" title="Rahmenlinien der Tabelle an- oder ausschalten">Rahmen an/aus</button>
    <label class="w-pic-l"><input type="checkbox" id="w-tbl-repeat" data-field="w-tbl-repeat"{rep_chk}> Kopfzeile wiederholen</label>
  </div></div><div class="rgroup-label">Format</div></div>
  <div class="rgroup low"><div class="rgroup-body"><div class="rrow">
    <button class="rbtn sm keep-focus" data-action="writer:tbl:row-del" title="Aktuelle Zeile löschen"{rowdel_dis}>Zeile löschen</button>
    <button class="rbtn sm keep-focus" data-action="writer:tbl:col-del" title="Aktuelle Spalte löschen"{coldel_dis}>Spalte löschen</button>
  </div></div><div class="rgroup-label">Löschen</div></div>
</div>"##,
        rows = rows,
        cols = cols,
        cell = format!("{}{}", tbl_col_name(c), r + 1),
        range_txt = range_txt,
        merge_dis = if multi { "" } else { " disabled" },
        split_dis = if merged_cell { "" } else { " disabled" },
        rowdel_dis = if rows > 1 { "" } else { " disabled" },
        coldel_dis = if cols > 1 { "" } else { " disabled" },
        act_border = if border_on { " active" } else { "" },
        rep_chk = if t.repeat_header { " checked" } else { "" },
    )
}

fn focus_table_cell(ti: usize, r: usize, c: usize) {
    let Some(table) = dom::qs(&format!("#w-page table.w-table[data-table=\"{ti}\"]")) else { return };
    let sel = format!("td[data-r=\"{r}\"][data-c=\"{c}\"],th[data-r=\"{r}\"][data-c=\"{c}\"]");
    if let Ok(Some(cell)) = table.query_selector(&sel) {
        caret_to_cell(Some(&cell));
    }
}

/// Ändert die aktive Tabelle (mit Rückgängig-Schritt, Speichern, Neuzeichnen).
fn tbl_edit<F: FnOnce(&mut Table)>(app: &mut App, f: F) -> bool {
    let Some((ti, r, c)) = app.writer.tbl_sel else { return false };
    if app.writer.doc.tables.get(ti).is_none() {
        return false;
    }
    push_undo(app);
    if let Some(t) = app.writer.doc.tables.get_mut(ti) {
        f(t);
        t.clamp_merges();
    }
    app.writer.saved_label = "Ungespeicherte Änderung".into();
    let sel = app.writer.sel;
    render_page(app, sel);
    autosave(app);
    focus_table_cell(ti, r, c);
    refresh_chrome(app);
    true
}

fn tbl_field_change(app: &mut App, field: &str, value: &str) {
    let on = matches!(value, "on" | "true" | "1" | "checked");
    match field {
        "w-tbl-border" => {
            let b = match value {
                "none" | "outer" | "horizontal" => value.to_string(),
                _ => String::new(),
            };
            if tbl_edit(app, |t| t.border = b) {
                dom::toast("Rahmen der Tabelle geändert.");
            }
        }
        "w-tbl-header" => {
            if tbl_edit(app, |t| {
                t.header = on;
                if !on {
                    t.repeat_header = false;
                }
            }) {
                dom::toast(if on { "Kopfzeile eingeschaltet." } else { "Kopfzeile ausgeschaltet." });
            }
        }
        "w-tbl-repeat" => {
            if tbl_edit(app, |t| {
                t.repeat_header = on;
                if on {
                    t.header = true;
                }
            }) {
                dom::toast(if on {
                    "Kopfzeile wird beim Druck auf jeder Seite wiederholt."
                } else {
                    "Kopfzeile wird nicht mehr wiederholt."
                });
            }
        }
        _ => {}
    }
}

fn tbl_action(app: &mut App, kind: &str) {
    let Some((ti, r, c)) = app.writer.tbl_sel else { return };
    let Some(src) = app.writer.doc.tables.get(ti).cloned() else { return };
    let (r0, c0, r1, c1) = app
        .writer
        .tbl_range
        .map(|(_, r0, c0, r1, c1)| (r0, c0, r1, c1))
        .unwrap_or((r, c, r, c));
    let mut t = src;
    let mut focus_r = r;
    let mut focus_c = c;
    let msg: &str;
    match kind {
        "row-above" => {
            focus_r = t.insert_row(r);
            msg = "Zeile eingefügt.";
        }
        "row-below" => {
            focus_r = t.insert_row(r + 1);
            msg = "Zeile eingefügt.";
        }
        "col-left" => {
            focus_c = t.insert_col(c);
            msg = "Spalte eingefügt.";
        }
        "col-right" => {
            focus_c = t.insert_col(c + 1);
            msg = "Spalte eingefügt.";
        }
        "row-del" => {
            if !t.delete_row(r) {
                dom::toast("Die letzte Zeile kann nicht gelöscht werden.");
                return;
            }
            focus_r = r.min(t.rows.len().saturating_sub(1));
            msg = "Zeile gelöscht.";
        }
        "col-del" => {
            if !t.delete_col(c) {
                dom::toast("Die letzte Spalte kann nicht gelöscht werden.");
                return;
            }
            focus_c = c.min(t.cols().saturating_sub(1));
            msg = "Spalte gelöscht.";
        }
        "merge" => {
            if r0 == r1 && c0 == c1 {
                dom::toast("Bitte mehrere Zellen markieren (Bereich in der Tabelle auswählen), dann verbinden.");
                return;
            }
            if !t.merge_range(r0, c0, r1, c1) {
                return;
            }
            focus_r = r0;
            focus_c = c0;
            msg = "Zellen verbunden.";
        }
        "split" => {
            if !t.split_at(r, c) {
                dom::toast("Diese Zelle ist nicht verbunden.");
                return;
            }
            msg = "Zelle geteilt.";
        }
        "border" => {
            if t.border_mode() == "none" {
                t.border = String::new();
                msg = "Rahmen eingeschaltet.";
            } else {
                t.border = "none".to_string();
                msg = "Rahmen ausgeschaltet.";
            }
        }
        _ => return,
    }
    push_undo(app);
    if let Some(slot) = app.writer.doc.tables.get_mut(ti) {
        *slot = t;
    }
    app.writer.saved_label = "Ungespeicherte Änderung".into();
    app.writer.tbl_sel = Some((ti, focus_r, focus_c));
    app.writer.tbl_range = Some((ti, focus_r, focus_c, focus_r, focus_c));
    autosave(app);
    let sel = app.writer.sel;
    render_page(app, sel);
    focus_table_cell(ti, focus_r, focus_c);
    refresh_chrome(app);
    dom::toast(&format!("{msg} (Strg+Z macht es rückgängig.)"));
}

fn pic_panel(st: &WriterState) -> String {
    let Some((pi, ri)) = st.img_sel else { return String::new() };
    let Some(run) = st.doc.paragraphs.get(pi).and_then(|p| p.runs.get(ri)).filter(|r| r.image.is_some()) else {
        return String::new();
    };
    let w = run.size.unwrap_or(240.0).round() as i32;
    let h_val = run.image_h.filter(|v| *v > 1.0).map(|v| format!("{v:.0}")).unwrap_or_default();
    let c = run.crop_frac();
    let pc = |v: f32| (v * 100.0).round() as i32;
    let (dx, dy) = run.image_pos();
    let wrap = run.image_wrap();
    let opt = |val: &str, label: &str| {
        format!("<option value=\"{val}\"{}>{label}</option>", if wrap == val { " selected" } else { "" })
    };
    format!(
        r##"<div class="ribbon-panel">
  <div class="rgroup"><div class="rgroup-body"><div class="hint">Bild markiert: Ziehen Sie die Griffe am Bildrand, um direkt zuzuschneiden. Werte in Prozent bzw. Pixel; Änderungen gelten sofort.</div></div><div class="rgroup-label">Bild</div></div>
  <div class="rgroup"><div class="rgroup-body"><div class="rrow">
    <label class="w-pic-l">Links <input type="number" id="w-img-l" class="w-pic-in" data-field="w-img-l" min="0" max="90" step="1" value="{cl}"> %</label>
    <label class="w-pic-l">Rechts <input type="number" id="w-img-r" class="w-pic-in" data-field="w-img-r" min="0" max="90" step="1" value="{cr}"> %</label>
    <label class="w-pic-l">Oben <input type="number" id="w-img-t" class="w-pic-in" data-field="w-img-t" min="0" max="90" step="1" value="{ct}"> %</label>
    <label class="w-pic-l">Unten <input type="number" id="w-img-b" class="w-pic-in" data-field="w-img-b" min="0" max="90" step="1" value="{cb}"> %</label>
    <button class="rbtn sm keep-focus" data-action="writer:img:reset-crop" title="Zuschnitt auf 0 % zurücksetzen">Zuschnitt 0</button>
  </div></div><div class="rgroup-label">Zuschneiden</div></div>
  <div class="rgroup"><div class="rgroup-body"><div class="rrow">
    <label class="w-pic-l">Breite <input type="number" id="w-img-w" class="w-pic-in" data-field="w-img-w" min="8" max="900" step="4" value="{w}"> px</label>
    <label class="w-pic-l">Höhe <input type="number" id="w-img-h" class="w-pic-in" data-field="w-img-h" min="8" max="4000" step="4" value="{h}" placeholder="auto"> px</label>
  </div></div><div class="rgroup-label">Größe</div></div>
  <div class="rgroup"><div class="rgroup-body"><div class="rrow">
    <label class="w-pic-l">X <input type="number" id="w-img-x" class="w-pic-in" data-field="w-img-x" step="2" value="{dx}"> px</label>
    <label class="w-pic-l">Y <input type="number" id="w-img-y" class="w-pic-in" data-field="w-img-y" step="2" value="{dy}"> px</label>
    <button class="rbtn sm keep-focus" data-action="writer:img:pos-reset" title="Versatz auf 0 setzen">0 / 0</button>
  </div></div><div class="rgroup-label">Position</div></div>
  <div class="rgroup"><div class="rgroup-body"><div class="rrow">
    <select id="w-img-wrap" class="rsel" data-field="w-img-wrap" title="Wie der Text um das Bild fließt">{o_inline}{o_left}{o_right}{o_tight}{o_behind}{o_front}</select>
  </div></div><div class="rgroup-label">Umbruch</div></div>
  <div class="rgroup low"><div class="rgroup-body"><div class="rrow">
    <button class="rbtn sm keep-focus" data-action="writer:img:del" title="Bild löschen">{trash}<span class="lbl">Bild löschen</span></button>
  </div></div><div class="rgroup-label">Bild</div></div>
</div>"##,
        cl = pc(c[0]),
        cr = pc(c[2]),
        ct = pc(c[1]),
        cb = pc(c[3]),
        w = w,
        h = h_val,
        dx = dx.round() as i32,
        dy = dy.round() as i32,
        o_inline = opt("inline", "Im Text"),
        o_left = opt("squareLeft", "Quadrat links (Text rechts)"),
        o_right = opt("squareRight", "Quadrat rechts (Text links)"),
        o_tight = opt("tight", "Eng (Text direkt neben dem Bild)"),
        o_behind = opt("behind", "Hinter dem Text"),
        o_front = opt("front", "Vor dem Text"),
        trash = icon("trash"),
    )
}

fn set_pic_value(id: &str, val: &str) {
    if let Some(i) = dom::el_by_id::<HtmlInputElement>(id) {
        i.set_value(val);
    }
}

/// Schreibt die Werte des markierten Bildes zurück in die Felder des Registers „Bild“.
fn sync_pic_fields(app: &App) {
    let Some((pi, ri)) = app.writer.img_sel else { return };
    let Some(run) = app.writer.doc.paragraphs.get(pi).and_then(|p| p.runs.get(ri)) else { return };
    let c = run.crop_frac();
    set_pic_value("w-img-l", &format!("{}", (c[0] * 100.0).round() as i32));
    set_pic_value("w-img-r", &format!("{}", (c[2] * 100.0).round() as i32));
    set_pic_value("w-img-t", &format!("{}", (c[1] * 100.0).round() as i32));
    set_pic_value("w-img-b", &format!("{}", (c[3] * 100.0).round() as i32));
    set_pic_value("w-img-w", &format!("{:.0}", run.size.unwrap_or(240.0)));
    if let Some(h) = run.image_h.filter(|v| *v > 1.0) {
        set_pic_value("w-img-h", &format!("{h:.0}"));
    }
    let (dx, dy) = run.image_pos();
    set_pic_value("w-img-x", &format!("{dx:.0}"));
    set_pic_value("w-img-y", &format!("{dy:.0}"));
    if let Some(sel) = dom::el_by_id::<HtmlSelectElement>("w-img-wrap") {
        let _ = sel.set_value(run.image_wrap());
    }
}

/// Wendet eine Änderung am markierten Bild an (mit Rückgängig-Schritt, Speichern, Neuzeichnen).
fn pic_edit<F: FnOnce(&mut Run)>(app: &mut App, f: F) -> bool {
    let Some((pi, ri)) = app.writer.img_sel else { return false };
    let ok = app.writer.doc.paragraphs.get(pi).and_then(|p| p.runs.get(ri)).map(|r| r.image.is_some()).unwrap_or(false);
    if !ok {
        return false;
    }
    push_undo(app);
    if let Some(run) = app.writer.doc.paragraphs.get_mut(pi).and_then(|p| p.runs.get_mut(ri)) {
        f(run);
    }
    app.writer.saved_label = "Ungespeicherte Änderung".into();
    let sel = app.writer.sel;
    render_page(app, sel);
    autosave(app);
    sync_pic_fields(app);
    true
}

fn pic_field_change(app: &mut App, field: &str, value: &str) {
    let num = |v: &str| v.trim().replace(',', ".").parse::<f32>().ok();
    match field {
        "w-img-wrap" => {
            let w = match value {
                "squareLeft" | "squareRight" | "tight" | "behind" | "front" => Some(value.to_string()),
                _ => None,
            };
            pic_edit(app, |r| r.wrap = w);
        }
        "w-img-w" => {
            if let Some(v) = num(value) {
                let v = v.clamp(8.0, 900.0);
                pic_edit(app, |r| {
                    let old = r.size.unwrap_or(240.0).max(1.0);
                    match r.image_h.filter(|h| *h > 1.0) {
                        Some(h) => {
                            r.size = Some(v);
                            r.image_h = Some((h * v / old).clamp(8.0, 4000.0));
                        }
                        None => r.size = Some(v),
                    }
                });
            }
        }
        "w-img-h" => {
            if let Some(v) = num(value) {
                let v = v.clamp(8.0, 4000.0);
                pic_edit(app, |r| match r.image_h.filter(|h| *h > 1.0) {
                    Some(h) => {
                        let old = r.size.unwrap_or(240.0).max(1.0);
                        r.size = Some((old * v / h).clamp(8.0, 900.0));
                        r.image_h = Some(v);
                    }
                    None => r.image_h = Some(v),
                });
            }
        }
        "w-img-x" => {
            if let Some(v) = num(value) {
                let v = v.clamp(-2000.0, 4000.0);
                pic_edit(app, |r| {
                    let (_, dy) = r.image_pos();
                    r.pos = Some([v, dy]);
                });
            }
        }
        "w-img-y" => {
            if let Some(v) = num(value) {
                let v = v.clamp(-2000.0, 6000.0);
                pic_edit(app, |r| {
                    let (dx, _) = r.image_pos();
                    r.pos = Some([dx, v]);
                });
            }
        }
        "w-img-l" | "w-img-r" | "w-img-t" | "w-img-b" => {
            if let Some(v) = num(value) {
                let f = (v / 100.0).clamp(0.0, 0.9);
                pic_edit(app, |r| {
                    let mut c = r.crop_frac();
                    let maxsum = 0.92f32;
                    match field {
                        "w-img-l" => c[0] = f.min(maxsum - c[2]),
                        "w-img-r" => c[2] = f.min(maxsum - c[0]),
                        "w-img-t" => c[1] = f.min(maxsum - c[3]),
                        _ => c[3] = f.min(maxsum - c[1]),
                    }
                    r.crop = Some(c);
                });
            }
        }
        _ => {}
    }
}

/// Klick auf ein Bild im Dokument: Bild markieren und Kontextregister „Bild“ zeigen.
fn pic_select(app: &mut App, v: &str) {
    let mut parts = v.split(':');
    let (Some(pi), Some(ri)) = (parts.next().and_then(|x| x.parse::<usize>().ok()), parts.next().and_then(|x| x.parse::<usize>().ok())) else {
        return;
    };
    let valid = app.writer.doc.paragraphs.get(pi).and_then(|p| p.runs.get(ri)).map(|r| r.image.is_some()).unwrap_or(false);
    if !valid || app.writer.img_sel == Some((pi, ri)) {
        return;
    }
    app.writer.img_sel = Some((pi, ri));
    let scroll = dom::el_by_id::<HtmlElement>("w-scroll").map(|s| (s.scroll_left(), s.scroll_top())).unwrap_or((0, 0));
    render(app);
    if let Some(s) = dom::el_by_id::<HtmlElement>("w-scroll") {
        s.set_scroll_left(scroll.0);
        s.set_scroll_top(scroll.1);
    }
}

/// Klick auf die Seite außerhalb eines Bildes: Bildmarkierung und Griffe entfernen.
pub fn on_page_click(app: &mut App, target: &Element) {
    if app.view != View::Writer {
        return;
    }
    // Klick auf ein Kommentarkästchen hebt es hervor; Klick auf eine Markierung
    // im Text hebt das zugehörige Kästchen hervor.
    if let Some(card) = target.closest(".w-cmt-card").ok().flatten() {
        if let Some(id) = card.get_attribute("data-cmt").and_then(|v| v.parse::<u32>().ok()) {
            comment_select(app, id);
        }
        return;
    }
    if let Some(mark) = target.closest(".w-cmt-mark,.w-cmt-point").ok().flatten() {
        if let Some(ids) = mark.get_attribute("data-comments") {
            if let Some(id) = ids.split_whitespace().next().and_then(|v| v.parse::<u32>().ok()) {
                comment_select(app, id);
            }
        }
        return;
    }
    // Klick auf Fußnotenmarke oder Fußnotentext merkt die aktive Fußnote.
    if let Some(el) = target.closest(".w-fnref,.w-fn-text").ok().flatten() {
        if let Some(id) = el.get_attribute("data-fn").and_then(|v| v.parse::<u32>().ok()) {
            app.writer.fn_sel = Some(id);
        }
    }
    if app.writer.img_sel.is_none() {
        return;
    }
    if target.closest(".w-imgwrap").ok().flatten().is_some() {
        return;
    }
    // Nur Klicks in die Seite heben die Bildmarkierung auf; Klicks ins Menüband nicht.
    if target.closest("#w-page").ok().flatten().is_none() {
        return;
    }
    app.writer.img_sel = None;
    app.writer.crop_drag = None;
    if app.writer.tab == "pic" {
        app.writer.tab = "start".to_string();
    }
    refresh_chrome(app);
    if let Some(page) = dom::el_by_id::<HtmlElement>("w-page") {
        if let Ok(list) = page.query_selector_all(".w-crop-h") {
            for i in 0..list.length() {
                if let Some(n) = list.item(i) {
                    if let Some(p) = n.parent_node() {
                        let _ = p.remove_child(&n);
                    }
                }
            }
        }
        if let Ok(list) = page.query_selector_all(".w-imgwrap.sel") {
            for i in 0..list.length() {
                if let Some(n) = list.item(i) {
                    if let Ok(el) = n.dyn_into::<Element>() {
                        let _ = el.class_list().remove_1("sel");
                    }
                }
            }
        }
    }
}

/// Mousedown in Writer: Griff am markierten Bild startet den Zuschnitt-Zug.
pub fn on_mousedown(app: &mut App, target: &Element, ev: &MouseEvent) -> bool {
    if app.view != View::Writer || app.writer.tab == "file" {
        return false;
    }
    let Some(h) = target.closest(".w-crop-h").ok().flatten() else { return false };
    let edge = match h.get_attribute("data-crop").as_deref() {
        Some("n") => "n",
        Some("s") => "s",
        Some("w") => "w",
        Some("e") => "e",
        Some("nw") => "nw",
        Some("ne") => "ne",
        Some("sw") => "sw",
        Some("se") => "se",
        _ => return false,
    };
    let Some((pi, ri)) = app.writer.img_sel else { return false };
    let Some(run) = app.writer.doc.paragraphs.get(pi).and_then(|p| p.runs.get(ri)) else { return false };
    let w = run.size.unwrap_or(240.0).max(8.0);
    let Some(hh) = run.image_h.filter(|v| *v > 1.0) else { return false };
    let orig = run.crop_frac();
    push_undo(app);
    app.writer.crop_drag = Some(CropDrag { pi, ri, edge, start_x: ev.client_x() as f64, start_y: ev.client_y() as f64, orig, w, h: hh });
    dom::toast("Bildrand ziehen: Bild wird zugeschnitten (Strg+Z macht es rückgängig).");
    true
}

pub fn on_crop_move(app: &mut App, client_x: f64, client_y: f64) {
    let Some(d) = app.writer.crop_drag else { return };
    let z = (app.writer.zoom * app.writer.fit).max(0.05) as f64;
    let dx = ((client_x - d.start_x) / z) as f32;
    let dy = ((client_y - d.start_y) / z) as f32;
    let mut c = d.orig;
    let maxsum = 0.92f32;
    if d.edge.contains('e') {
        c[2] = (d.orig[2] + dx / d.w).clamp(0.0, maxsum - d.orig[0]);
    }
    if d.edge.contains('w') {
        c[0] = (d.orig[0] + dx / d.w).clamp(0.0, maxsum - d.orig[2]);
    }
    if d.edge.contains('s') {
        c[3] = (d.orig[3] + dy / d.h).clamp(0.0, maxsum - d.orig[1]);
    }
    if d.edge.contains('n') {
        c[1] = (d.orig[1] + dy / d.h).clamp(0.0, maxsum - d.orig[3]);
    }
    if let Some(run) = app.writer.doc.paragraphs.get_mut(d.pi).and_then(|p| p.runs.get_mut(d.ri)) {
        run.crop = Some(c);
    }
    let sel = app.writer.sel;
    render_page(app, sel);
    sync_pic_fields(app);
}

pub fn on_crop_end(app: &mut App) {
    let Some(d) = app.writer.crop_drag.take() else { return };
    let changed = app.writer.doc.paragraphs.get(d.pi).and_then(|p| p.runs.get(d.ri)).map(|r| r.crop_frac() != d.orig).unwrap_or(false);
    if changed {
        app.writer.saved_label = "Ungespeicherte Änderung".into();
        autosave(app);
        dom::toast("Bildzuschnitt geändert (Strg+Z macht es rückgängig).");
    }
    let sel = app.writer.sel;
    render_page(app, sel);
    sync_pic_fields(app);
}

// ---------------------------------------------------------------------------
// Suchen und Ersetzen
// ---------------------------------------------------------------------------

fn find_bar_html(st: &WriterState) -> String {
    format!(
        r##"<div class="w-find" id="w-find" role="search" aria-label="Suchen und Ersetzen">
  <div class="w-find-row">
    <label class="w-find-lbl" for="w-find-input">Suchen</label>
    <input id="w-find-input" class="w-find-in" type="text" value="{q}" placeholder="Text im Dokument suchen" spellcheck="false" autocomplete="off">
    <button class="w-find-btn keep-focus" data-action="writer:find-next" title="Nächster Treffer (Enter im Suchfeld)">Weitersuchen</button>
    <button class="w-find-btn keep-focus" data-action="writer:find-prev" title="Vorheriger Treffer (Umschalt+Enter)">Zurück</button>
    <button class="w-find-x keep-focus" data-action="writer:find-close" title="Leiste schließen (Esc)">✕</button>
  </div>
  <div class="w-find-row">
    <label class="w-find-lbl" for="w-replace-input">Ersetzen</label>
    <input id="w-replace-input" class="w-find-in" type="text" value="{r}" placeholder="Neuer Text (leer = löschen)" spellcheck="false" autocomplete="off">
    <button class="w-find-btn keep-focus" data-action="writer:replace-one" title="Aktuellen Treffer ersetzen und zum nächsten springen">Ersetzen</button>
    <button class="w-find-btn keep-focus" data-action="writer:replace-all" title="Alle Treffer im Dokument ersetzen (mit Strg+Z rückgängig)">Alle ersetzen</button>
    <label class="w-find-chk" title="Groß- und Kleinschreibung beachten"><input type="checkbox" id="w-find-case"> Groß/Klein</label>
    <span id="w-find-info" class="w-find-info" aria-live="polite"></span>
  </div>
  <div class="w-find-hint">Kürzel: <b>Strg+H</b> öffnet Suchen und Ersetzen im Dokument · <b>Enter</b> sucht weiter · <b>Esc</b> schließt. <b>Strg+F</b> gehört im Browser der Seitensuche; wenn der Browser es zulässt, öffnet es ebenfalls diese Leiste.</div>
</div>"##,
        q = dom::esc(&st.find_query),
        r = dom::esc(&st.replace_query),
    )
}

/// Öffnet die Leiste „Suchen und Ersetzen“ und setzt den Schreibzeiger ins Suchfeld.
pub fn find_open(app: &mut App) {
    if app.writer.tab == "file" {
        app.writer.tab = "start".to_string();
    }
    let was_open = app.writer.find_open;
    app.writer.find_open = true;
    if !was_open || dom::qs("#w-find").is_none() {
        render(app);
    }
    dom::focus_id("w-find-input");
    if let Some(inp) = dom::el_by_id::<HtmlInputElement>("w-find-input") {
        let _ = inp.select();
    }
}

/// Schließt die Leiste; der Schreibzeiger kehrt ins Dokument zurück.
pub fn find_close(app: &mut App) {
    if !app.writer.find_open {
        return;
    }
    app.writer.find_open = false;
    mark_hit(false);
    render(app);
    dom::focus_id("w-page");
}

fn find_case() -> bool {
    dom::el_by_id::<HtmlInputElement>("w-find-case").map(|i| i.checked()).unwrap_or(false)
}

fn find_needle(app: &mut App) -> String {
    if dom::qs("#w-find-input").is_some() {
        let v = dom::input_value("w-find-input");
        app.writer.find_query = v.clone();
        v
    } else {
        app.writer.find_query.clone()
    }
}

fn find_replacement(app: &mut App) -> String {
    if dom::qs("#w-replace-input").is_some() {
        let v = dom::input_value("w-replace-input");
        app.writer.replace_query = v.clone();
        v
    } else {
        app.writer.replace_query.clone()
    }
}

fn fold_chars(s: &str, case: bool) -> Vec<char> {
    s.chars().map(|c| if case { c } else { c.to_lowercase().next().unwrap_or(c) }).collect()
}

/// Alle Treffer von `needle` im flachen Text (nicht überlappend, Zeichenpositionen).
fn find_matches(doc: &Document, needle: &str, case: bool) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let hay = fold_chars(&doc.flat_text(), case);
    let nd = fold_chars(needle, case);
    if nd.is_empty() || hay.len() < nd.len() {
        return out;
    }
    let mut i = 0usize;
    while i + nd.len() <= hay.len() {
        if hay[i..i + nd.len()] == nd[..] {
            out.push((i, i + nd.len()));
            i += nd.len();
        } else {
            i += 1;
        }
    }
    out
}

/// Scrollt den Treffer in den sichtbaren Bereich der Seite.
fn scroll_to_selection() {
    let Some(sel) = dom::win().get_selection().ok().flatten() else { return };
    let Some(node) = sel.focus_node() else { return };
    let el = match node.dyn_into::<Element>() {
        Ok(e) => Some(e),
        Err(n) => n.parent_element(),
    };
    if let Some(el) = el {
        if let Ok(el) = el.dyn_into::<HtmlElement>() {
            el.scroll_into_view();
        }
    }
}

/// Hebt den aktuellen Treffer sichtbar hervor (CSS Custom Highlight), auch
/// wenn der Fokus im Suchfeld bleibt und die Textauswahl dort nicht mehr gilt.
fn mark_hit(on: bool) {
    let js = if on {
        "(function(){try{var s=window.getSelection();if(!s||!s.rangeCount)return;var r=s.getRangeAt(0);if(!r||r.collapsed)return;if(!window.Highlight||!window.CSS||!CSS.highlights)return;CSS.highlights.set('so-find',new Highlight(r.cloneRange()));}catch(e){}})()"
    } else {
        "(function(){try{if(window.CSS&&CSS.highlights)CSS.highlights.delete('so-find');}catch(e){}})()"
    };
    let _ = js_sys::eval(js);
}

/// Nächster (oder mit `backwards` vorheriger) Treffer; springt am Ende wieder nach vorn.
pub fn find_next(app: &mut App, backwards: bool) {
    if app.writer.tab == "file" {
        return;
    }
    mark_hit(false);
    let needle = find_needle(app);
    if needle.is_empty() {
        dom::toast("Bitte zuerst einen Suchbegriff eingeben.");
        dom::focus_id("w-find-input");
        return;
    }
    let case = find_case();
    let matches = find_matches(&app.writer.doc, &needle, case);
    if matches.is_empty() {
        dom::set_text("w-find-info", "0 Treffer");
        dom::toast(&format!("„{needle}“ wurde im Dokument nicht gefunden."));
        return;
    }
    let (s0, e0) = app.writer.sel;
    let hit = if !backwards {
        let from = s0.max(e0);
        matches.iter().find(|(s, _)| *s >= from).or_else(|| matches.first()).copied()
    } else {
        let from = s0.min(e0);
        matches.iter().rev().find(|(_, e)| *e <= from).or_else(|| matches.last()).copied()
    };
    if let Some((s, e)) = hit {
        app.writer.sel = (s, e);
        app.writer.pending = FormatPatch::default();
        app.writer.pending_at = None;
        restore_selection(s, e);
        scroll_to_selection();
        mark_hit(true);
        update_status(&app.writer);
        let idx = matches.iter().position(|m| *m == (s, e)).map(|i| i + 1).unwrap_or(1);
        dom::set_text("w-find-info", &format!("Treffer {idx} von {}", matches.len()));
        // Der Schreibzeiger bleibt im Suchfeld, damit Enter sofort weitersucht.
        dom::focus_id("w-find-input");
    }
}

/// Ersetzt den aktuellen Treffer (oder sucht zuerst den nächsten) und springt dann weiter.
pub fn replace_one(app: &mut App) {
    if app.writer.tab == "file" {
        return;
    }
    let needle = find_needle(app);
    if needle.is_empty() {
        dom::toast("Bitte zuerst einen Suchbegriff eingeben.");
        dom::focus_id("w-find-input");
        return;
    }
    let repl = find_replacement(app);
    let case = find_case();
    let (s, e) = app.writer.sel;
    let (a, b) = (s.min(e), s.max(e));
    let is_hit = a < b && {
        let flat: Vec<char> = app.writer.doc.flat_text().chars().collect();
        b <= flat.len() && fold_chars(&flat[a..b].iter().collect::<String>(), case) == fold_chars(&needle, case)
    };
    if !is_hit {
        find_next(app, false);
        return;
    }
    push_undo(app);
    let changed = app.writer.doc.replace_range(a, b, &repl);
    if !changed {
        app.writer.undo.pop();
        return;
    }
    app.writer.doc.normalize();
    app.writer.saved_label = "Ungespeicherte Änderung".into();
    let new_pos = (a + repl.chars().count()).min(app.writer.doc.total_chars());
    app.writer.sel = (new_pos, new_pos);
    render_page(app, (new_pos, new_pos));
    autosave(app);
    find_next(app, false);
}

/// Ersetzt alle Treffer im Dokument (ein Rückgängig-Schritt).
pub fn replace_all(app: &mut App) {
    if app.writer.tab == "file" {
        return;
    }
    let needle = find_needle(app);
    if needle.is_empty() {
        dom::toast("Bitte zuerst einen Suchbegriff eingeben.");
        dom::focus_id("w-find-input");
        return;
    }
    let repl = find_replacement(app);
    let case = find_case();
    let matches = find_matches(&app.writer.doc, &needle, case);
    if matches.is_empty() {
        dom::set_text("w-find-info", "0 Treffer");
        dom::toast(&format!("„{needle}“ wurde im Dokument nicht gefunden."));
        return;
    }
    push_undo(app);
    let mut changed = false;
    // Von hinten nach vorn ersetzen, damit die Positionen der übrigen Treffer stimmen.
    for (s, e) in matches.iter().rev() {
        changed |= app.writer.doc.replace_range(*s, *e, &repl);
    }
    if !changed {
        app.writer.undo.pop();
        return;
    }
    app.writer.doc.normalize();
    app.writer.saved_label = "Ungespeicherte Änderung".into();
    render_page(app, (0, 0));
    autosave(app);
    mark_hit(false);
    dom::set_text("w-find-info", &format!("{} Ersetzung(en) vorgenommen", matches.len()));
    dom::toast(&format!("{} Ersetzung(en) vorgenommen – mit Strg+Z rückgängig zu machen.", matches.len()));
}

// ---------------------------------------------------------------------------
// Register „Sendungen“: Seriendruck mit Empfängerliste und Platzhaltern
// ---------------------------------------------------------------------------

/// Speichert die Empfängerliste im Browser (localStorage), damit sie bis zur nächsten Änderung bleibt.
fn save_recipients(st: &WriterState) {
    if let Ok(json) = serde_json::to_string(&st.recipients) {
        dom::storage_set(STORE_RECIPIENTS, &json);
    }
}

fn sendungen_panel(st: &WriterState) -> String {
    let n = st.recipients.len();
    let status = if st.merge_view && !st.merge_docs.is_empty() {
        format!(
            "Fertig gestellt: {} Dokument(e), angezeigt wird Empfänger {} von {}.",
            st.merge_docs.len(),
            st.merge_idx.min(st.merge_docs.len() - 1) + 1,
            st.merge_docs.len()
        )
    } else if !st.merge_docs.is_empty() {
        format!("Fertig gestellt: {} Dokument(e). „Drucken“ druckt alle.", st.merge_docs.len())
    } else if n == 0 {
        "Die Empfängerliste ist leer. „Empfängerliste“ öffnet die Tabelle zum Anlegen von Empfängern.".to_string()
    } else if n == 1 {
        "1 Empfänger in der Liste. „Empfängerliste“ öffnet die Tabelle zum Bearbeiten.".to_string()
    } else {
        format!("{n} Empfänger in der Liste. „Seriendruck fertig stellen“ erzeugt ein Dokument je Empfänger.")
    };
    format!(
        r##"<div class="ribbon-panel">
  <div class="rgroup"><div class="rgroup-body">
    <button class="rbtn keep-focus" data-action="writer:rc:list" title="Empfängerliste öffnen: Anrede, Name, Straße, PLZ und Ort bearbeiten">{list}<span class="lbl">Empfängerliste</span></button>
    <button class="rbtn keep-focus" data-action="writer:rc:finish" title="Platzhalter durch die Empfängerdaten ersetzen und für jeden Empfänger ein Dokument erzeugen">{finish}<span class="lbl">Seriendruck fertig stellen</span></button>
    <button class="rbtn keep-focus" data-action="writer:rc:print" title="Fertigen Seriendruck drucken: Druckvorschau mit einem Dokument je Empfänger">{print}<span class="lbl">Drucken</span></button>
  </div><div class="rgroup-label">Seriendruck</div></div>
  <div class="rgroup"><div class="rgroup-body">
    <button class="rbtn keep-focus" data-action="writer:rc:ph:open" title="Platzhalter wie «Name» oder «Ort» an der Cursorstelle einfügen">{ph}<span class="lbl">Platzhalter einfügen</span></button>
  </div><div class="rgroup-label">Platzhalter</div></div>
  <div class="rgroup low"><div class="rgroup-body"><div class="hint">{status}</div></div><div class="rgroup-label">Status</div></div>
</div>"##,
        list = icon("list-bullet"),
        finish = icon("page"),
        print = icon("print"),
        ph = icon("page"),
        status = dom::esc(&status),
    )
}

fn rc_action(app: &mut App, sub: &str) {
    match sub {
        "list" => {
            app.writer.ph_open = false;
            app.writer.rc_open = true;
            render_sendungen_ui(app);
        }
        "close" => {
            app.writer.rc_open = false;
            render(app);
            render_sendungen_ui(app);
        }
        "add" => {
            app.writer.recipients.push(Recipient::default());
            save_recipients(&app.writer);
            render(app);
            render_sendungen_ui(app);
            let i = app.writer.recipients.len() - 1;
            dom::focus_id(&format!("w-rc-{i}-salutation"));
        }
        "ph:open" => {
            app.writer.rc_open = false;
            app.writer.ph_open = true;
            render_sendungen_ui(app);
        }
        "ph:close" => {
            app.writer.ph_open = false;
            render_sendungen_ui(app);
        }
        "finish" => merge_finish(app),
        "prev" => {
            if app.writer.merge_view && app.writer.merge_idx > 0 {
                app.writer.merge_idx -= 1;
                render(app);
            }
        }
        "next" => {
            if app.writer.merge_view && app.writer.merge_idx + 1 < app.writer.merge_docs.len() {
                app.writer.merge_idx += 1;
                render(app);
            }
        }
        "exit" => {
            if app.writer.merge_view {
                app.writer.merge_view = false;
                render(app);
            }
        }
        "print" => {
            if app.writer.merge_docs.is_empty() {
                dom::toast("Noch kein fertiger Seriendruck. Bitte zuerst „Seriendruck fertig stellen“ wählen.");
            } else {
                crate::print_ui::open(app);
            }
        }
        other => {
            if let Some(key) = other.strip_prefix("ph:insert:") {
                insert_placeholder(app, key);
            } else if let Some(i) = other.strip_prefix("del:").and_then(|v| v.parse::<usize>().ok()) {
                if i < app.writer.recipients.len() {
                    app.writer.recipients.remove(i);
                    save_recipients(&app.writer);
                    render(app);
                    render_sendungen_ui(app);
                }
            }
        }
    }
}

/// Setzt einen Platzhalter wie «Name» als normalen Text an der Cursorstelle ein.
fn insert_placeholder(app: &mut App, key: &str) {
    if !MERGE_FIELDS.contains(&key) || app.writer.tab == "file" {
        return;
    }
    if app.writer.merge_view {
        dom::toast("Der Seriendruck ist fertig gestellt und nur zur Ansicht. Mit „Zur Vorlage“ zurückkehren, um Platzhalter zu ändern.");
        return;
    }
    app.writer.ph_open = false;
    app.writer.rc_open = false;
    render_sendungen_ui(app);
    let text = crate::i18n::tr(&placeholder_text(key));
    // Schreibzeiger im Dokument: aktuelle Auswahl auf der Seite hat Vorrang vor der gemerkten Position.
    let sel = dom::el_by_id::<HtmlElement>("w-page").and_then(|p| page_selection(&p)).unwrap_or(app.writer.sel);
    let (s, e) = (sel.0.min(sel.1), sel.0.max(sel.1));
    push_undo(app);
    let changed = app.writer.doc.replace_range(s, e, &text);
    if !changed {
        app.writer.undo.pop();
        return;
    }
    app.writer.doc.normalize();
    let caret = s + text.chars().count();
    app.writer.pending = FormatPatch::default();
    app.writer.pending_at = None;
    app.writer.saved_label = "Lokal gespeichert".into();
    render_page(app, (caret, caret));
    autosave(app);
    dom::toast(&format!("Platzhalter {text} an der Cursorstelle eingefügt. Strg+Z macht es rückgängig."));
}

/// Display name of a merge document: an empty recipient name gets the
/// localized default name for its position; user-entered names stay unchanged.
pub fn merge_display_name(name: &str, position: usize) -> String {
    if name.trim().is_empty() {
        return crate::i18n::tr(&format!("Empfänger {position}"));
    }
    name.to_string()
}

/// Erzeugt für jeden Empfänger ein Dokument mit eingesetzten Werten und zeigt das erste an.
fn merge_finish(app: &mut App) {
    if app.writer.recipients.is_empty() {
        dom::toast("Die Empfängerliste ist leer. Bitte zuerst Empfänger anlegen („Empfängerliste“).");
        return;
    }
    let template = app.writer.doc.clone();
    let docs: Vec<Document> = app.writer.recipients.iter().map(|r| template.fill_merge_fields(r)).collect();
    let names: Vec<String> = app.writer.recipients.iter().map(|r| r.name.trim().to_string()).collect();
    let n = docs.len();
    let st = &mut app.writer;
    st.rc_open = false;
    st.ph_open = false;
    st.merge_docs = docs;
    st.merge_names = names;
    st.merge_idx = 0;
    st.merge_view = true;
    st.tab = "sendungen".to_string();
    render(app);
    render_sendungen_ui(app);
    dom::toast(&format!(
        "Seriendruck fertig gestellt: {n} Dokument(e). Mit „Zurück“/„Weiter“ blättern, mit „Drucken“ alle drucken."
    ));
}

fn placeholder_dialog_html() -> String {
    let mut btns = String::new();
    for key in MERGE_FIELDS {
        btns.push_str(&format!(
            "<button class=\"ph-opt keep-focus\" data-action=\"writer:rc:ph:insert:{key}\" title=\"Feld {key} als Platzhalter an der Cursorstelle einfügen\">«{key}»</button>"
        ));
    }
    format!(
        r##"<div class="modal-backdrop" data-action="writer:rc:ph:close">
  <div id="w-ph-dialog" class="modal w-ph-dialog" data-action="modal:noop" role="dialog" aria-label="Platzhalter einfügen">
    <h3>Platzhalter einfügen</h3>
    <p class="cf-sub">Ein Klick setzt den Platzhalter an der Cursorstelle als normalen Text ein. Mit „Rückgängig“ (Strg+Z) ist er wieder entfernt.</p>
    <div class="ph-list">{btns}</div>
    <div class="ph-foot"><span class="ph-hint">Die Felder stammen aus der Empfängerliste.</span><button class="btn keep-focus" data-action="writer:rc:ph:close">Schließen</button></div>
  </div>
</div>"##,
        btns = btns,
    )
}

fn recipients_dialog_html(st: &WriterState) -> String {
    let n = st.recipients.len();
    let mut rows = String::new();
    for (i, r) in st.recipients.iter().enumerate() {
        let inp = |key: &str, val: &str, ph: &str| {
            format!(
                "<input id=\"w-rc-{i}-{key}\" class=\"rc-in\" type=\"text\" data-field=\"w-rc-{i}-{key}\" value=\"{}\" placeholder=\"{ph}\" spellcheck=\"false\" autocomplete=\"off\">",
                dom::esc(val)
            )
        };
        rows.push_str(&format!(
            "<tr><td class=\"rc-nr\">{nr}</td><td>{salutation}</td><td>{name}</td><td>{street}</td><td>{plz}</td><td>{city}</td><td><button class=\"cf-mini danger keep-focus\" data-action=\"writer:rc:del:{i}\" title=\"Empfänger {nr} löschen\">Löschen</button></td></tr>",
            nr = i + 1,
            salutation = inp("salutation", &r.salutation, "Anrede"),
            name = inp("name", &r.name, "Name"),
            street = inp("street", &r.street, "Straße und Hausnummer"),
            plz = inp("plz", &r.plz, "PLZ"),
            city = inp("city", &r.city, "Ort"),
        ));
    }
    if rows.is_empty() {
        rows = "<tr><td colspan=\"7\" class=\"rc-empty\">Noch keine Empfänger. Mit „Zeile hinzufügen“ einen Empfänger anlegen.</td></tr>".to_string();
    }
    format!(
        r##"<div class="modal-backdrop" data-action="writer:rc:close">
  <div id="w-rc-dialog" class="modal w-rc-dialog" data-action="modal:noop" role="dialog" aria-label="Empfängerliste">
    <h3>Empfängerliste</h3>
    <p class="cf-sub">{n} Empfänger. Die Liste bleibt im Browser gespeichert, bis Sie sie ändern.</p>
    <div class="rc-scroll"><table class="rc-table">
      <thead><tr><th class="rc-nr">#</th><th>Anrede</th><th>Name</th><th>Straße</th><th>PLZ</th><th>Ort</th><th></th></tr></thead>
      <tbody>{rows}</tbody>
    </table></div>
    <div class="cf-actions"><button class="btn keep-focus" data-action="writer:rc:add" title="Neue Zeile am Ende der Liste anhängen">Zeile hinzufügen</button><button class="btn primary keep-focus" data-action="writer:rc:close">Schließen</button></div>
  </div>
</div>"##,
        n = n,
        rows = rows,
    )
}

/// Zeichnet die Sendungen-Dialoge („Empfängerliste“ oder „Platzhalter einfügen“) in `#modal-root`;
/// beim Schließen wird `#modal-root` geleert.
pub fn render_sendungen_ui(app: &App) {
    if app.modal.is_some() {
        return;
    }
    if app.writer.rc_open {
        dom::set_html("modal-root", &recipients_dialog_html(&app.writer));
    } else if app.writer.ph_open {
        dom::set_html("modal-root", &placeholder_dialog_html());
    } else {
        dom::set_html("modal-root", "");
    }
}


/// Fenster „Seite einrichten“ (Register „Layout“).
fn page_setup_dialog_html(st: &WriterState) -> String {
    let p = &st.doc.page;
    let fmt = if st.ps_custom { "custom" } else { page_format_of(p) };
    let opt = |val: &str, cur: &str, label: &str| format!("<option value=\"{val}\"{}>{label}</option>", if val == cur { " selected" } else { "" });
    let landscape = p.width > p.height;
    let formats = format!(
        "{}{}{}{}",
        opt("a4", fmt, "A4 (21 × 29,7 cm)"),
        opt("a5", fmt, "A5 (14,8 × 21 cm)"),
        opt("letter", fmt, "US Letter (21,6 × 27,9 cm)"),
        opt("custom", fmt, "Eigenes Maß")
    );
    let orients = format!("{}{}", opt("portrait", if landscape { "landscape" } else { "portrait" }, "Hochformat"), opt("landscape", if landscape { "landscape" } else { "portrait" }, "Querformat"));
    let mirror = format!("{}{}", opt("0", if p.mirror { "1" } else { "0" }, "Nein"), opt("1", if p.mirror { "1" } else { "0" }, "Ja"));
    let (l_lbl, r_lbl) = if p.mirror { ("Innen", "Außen") } else { ("Links", "Rechts") };
    let num = |id: &str, label: &str, px: f32| {
        format!(
            "<label class=\"w-ps-field\"><span>{label}</span><span class=\"w-ps-unit\"><input type=\"number\" id=\"{id}\" class=\"w-ps-in\" data-field=\"{id}\" min=\"0\" max=\"60\" step=\"0.1\" value=\"{}\" spellcheck=\"false\" autocomplete=\"off\"><span>cm</span></span></label>",
            fmt_cm(px)
        )
    };
    format!(
        r##"<div class="modal-backdrop" data-action="writer:ps:close">
  <div id="w-ps-dialog" class="modal w-ps-dialog" data-action="modal:noop" role="dialog" aria-label="Seite einrichten">
    <h3>Seite einrichten</h3>
    <p class="w-ps-sub">Änderungen werden sofort auf der Seite, am Lineal und an den Rändern übernommen. Bei Spiegelrändern gilt „Innen“ für die Bindung (Bundsteg kommt innen dazu), „Außen“ für die Außenkante; die breite Seite wechselt wie im Buch.</p>
    <div class="w-ps-grid">
      <div class="w-ps-section">Papier und Ausrichtung</div>
      <label class="w-ps-field"><span>Seitenformat</span><select id="w-ps-format" class="w-ps-in" data-field="w-ps-format">{formats}</select></label>
      <label class="w-ps-field"><span>Ausrichtung</span><select id="w-ps-orient" class="w-ps-in" data-field="w-ps-orient">{orients}</select></label>
      {w}{h}
      <div class="w-ps-section">Seitenränder und Bundsteg</div>
      {top}{bottom}
      {left}{right}
      {gutter}
      <label class="w-ps-field"><span>Spiegelränder (innen/außen)</span><select id="w-ps-mirror" class="w-ps-in" data-field="w-ps-mirror">{mirror}</select></label>
      <div class="w-ps-section">Kopf- und Fußzeile</div>
      {hdr}{ftr}
    </div>
    <div class="w-ps-actions">
      <button class="btn keep-focus" data-action="writer:ps:default" title="A4 hoch mit 2,5 cm Rändern rundum, ohne Bundsteg und ohne Spiegelränder">Standard wiederherstellen</button>
      <button class="btn primary keep-focus" data-action="writer:ps:close">Schließen</button>
    </div>
  </div>
</div>"##,
        formats = formats,
        orients = orients,
        mirror = mirror,
        w = num("w-ps-w", "Breite (eigenes Maß)", p.width),
        h = num("w-ps-h", "Höhe (eigenes Maß)", p.height),
        top = num("w-ps-top", "Oben", p.margin_top),
        bottom = num("w-ps-bottom", "Unten", p.margin_bottom),
        left = num("w-ps-left", l_lbl, p.margin_left),
        right = num("w-ps-right", r_lbl, p.margin_right),
        gutter = num("w-ps-gutter", "Bundsteg", p.gutter),
        hdr = num("w-ps-header", "Abstand Kopfzeile zur Blattkante", p.header_dist),
        ftr = num("w-ps-footer", "Abstand Fußzeile zur Blattkante", p.footer_dist),
    )
}

/// Zeichnet das Fenster „Seite einrichten“ in `#modal-root` (leert es, wenn zu).
pub fn render_page_setup_ui(app: &App) {
    if app.modal.is_some() {
        return;
    }
    if app.writer.page_setup_open {
        dom::set_html("modal-root", &page_setup_dialog_html(&app.writer));
    } else {
        dom::set_html("modal-root", "");
    }
}
