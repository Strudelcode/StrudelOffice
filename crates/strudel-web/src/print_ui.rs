//! Print preview overlay for Writer, Calc and Slides.
//!
//! The preview shows the same pages that the browser prints: `window.print()`
//! opens the system print dialog where the user can print or choose
//! "Als PDF speichern". A small `@media print` block hides everything except
//! the pages in `#print-root`.

use crate::dom;
use crate::{App, View};
use wasm_bindgen::JsCast;

/// Umschalter in der Druckvorschau von Slides: Folien / Handzettel / Notizen
/// und die Zahl der Folien pro Handzettel-Seite.
fn slides_modes(app: &App) -> String {
    let st = &app.slides;
    let btn = |mode: &str, label: &str, title: &str| -> String {
        format!(
            "<button class=\"pp-mode{}\" data-action=\"print:slides:mode:{mode}\" title=\"{title}\">{label}</button>",
            if st.print_mode == mode { " active" } else { "" }
        )
    };
    let mut opts = String::new();
    for n in [1u32, 2, 4, 6] {
        opts.push_str(&format!("<option value=\"{n}\"{}>{n} Folie(n) pro Seite</option>", if st.handout_per == n { " selected" } else { "" }));
    }
    format!(
        "<div class=\"pp-modes\">{}{}{}<select id=\"pp-handout-n\" class=\"pp-sel\" data-field=\"pp-handout-n\" title=\"Folien pro Handzettel-Seite\">{}</select></div>",
        btn("slides", "Folien", "Eine Folie pro Seite"),
        btn("handout", "Handzettel", "Mehrere Folien als kleine Bilder auf einer Seite"),
        btn("notes", "Notizen", "Eine Folie mit ihrem Notiztext pro Seite"),
        opts
    )
}

pub fn open(app: &mut App) {
    let (title, hint, landscape, body, modes) = match app.view {
        View::Writer => {
            if !app.writer.merge_docs.is_empty() {
                // Fertiger Seriendruck: alle Empfängerdokumente hintereinander drucken.
                let n = app.writer.merge_docs.len();
                let mut body = String::new();
                for (i, doc) in app.writer.merge_docs.iter().enumerate() {
                    let name = crate::writer_ui::merge_display_name(&app.writer.merge_names.get(i).cloned().unwrap_or_default(), i + 1);
                    let head = format!(
                        "{} {} {} {}: {}",
                        crate::i18n::tr("Empfänger"),
                        i + 1,
                        crate::i18n::tr("von"),
                        n,
                        dom::esc(&name)
                    );
                    body.push_str(&format!(
                        "<div class=\"pr-merge-head\">{head}</div><div class=\"pr-writer\">{}</div>",
                        crate::writer_ui::print_pages(doc)
                    ));
                }
                (
                    format!(
                        "{} – {}",
                        app.writer.doc.title,
                        crate::i18n::tr(&format!("Seriendruck ({} Empfänger)", n))
                    ),
                    format!("{n} Dokument(e), eines je Empfänger · Platzhalter durch die Empfängerdaten ersetzt · „Drucken“ druckt alle"),
                    false,
                    body,
                    String::new(),
                )
            } else {
                let pages = app.writer.doc.paginate().len().max(1);
                (
                    format!("{} – {}", app.writer.doc.title, crate::i18n::tr("Druckvorschau")),
                    format!("{pages} Seite(n) · DIN A4 · Ränder, Kopf- und Fußzeile wie im Dokument"),
                    false,
                    format!("<div class=\"pr-writer\">{}</div>", crate::writer_ui::print_pages(&app.writer.doc)),
                    String::new(),
                )
            }
        }
        View::Calc => (
            format!("{} – {}", app.calc.wb.name, crate::i18n::tr("Druckvorschau")),
            "Alle Blätter mit Daten · Spalten- und Zeilenüberschriften, Zahlenformate und Rahmen".to_string(),
            false,
            crate::calc_ui::print_pages(&mut app.calc),
            String::new(),
        ),
        View::Slides => {
            let n = app.slides.pres.slides.len();
            let per = match app.slides.handout_per {
                1 => 1,
                2 => 2,
                6 => 6,
                _ => 4,
            };
            let (label, hint, landscape) = match app.slides.print_mode.as_str() {
                "handout" => (
                    "Handzettel",
                    format!("{n} Folie(n) · Handzettel mit {per} Folie(n) pro Seite · kleine Folienbilder mit Foliennummern"),
                    true,
                ),
                "notes" => ("Notizen", format!("{n} Folie(n) · Notizen · eine Folie mit ihrem Notiztext pro Seite"), false),
                _ => ("Druckvorschau", format!("{n} Folie(n) · Querformat · eine Folie pro Seite"), true),
            };
            (
                format!("{} – {}", app.slides.pres.title, crate::i18n::tr(label)),
                hint,
                landscape,
                crate::slides_ui::print_pages(&app.slides),
                slides_modes(app),
            )
        }
        View::Home => return,
    };
    let html = format!(
        r##"<div class="print-preview" role="dialog" aria-label="Druckvorschau">
  <div class="pp-bar">
    <div class="pp-head"><div class="pp-title" data-i18n="off">{title}</div><div class="pp-sub">{hint}</div></div>
    {modes}
    <div class="pp-actions">
      <button class="btn primary" data-action="print:go">Drucken / Als PDF speichern</button>
      <button class="btn" data-action="print:close">Schließen</button>
    </div>
  </div>
  <div class="pp-scroll"><div class="pp-doc {ls}">{body}</div></div>
  <div class="pp-foot">Tipp: Wählen Sie im Druckdialog als Ziel „Als PDF speichern“, um eine PDF-Datei zu erzeugen. Esc schließt die Vorschau.</div>
</div>"##,
        title = dom::esc(&title),
        hint = dom::esc(&hint),
        modes = modes,
        ls = if landscape { "pp-landscape" } else { "pp-portrait" },
        body = body,
    );
    dom::set_html("print-root", &html);
    if let Some(btn) = dom::qs("#print-root [data-action=\"print:go\"]") {
        if let Some(b) = btn.dyn_ref::<web_sys::HtmlElement>() {
            let _ = b.focus();
        }
    }
}

pub fn close() {
    dom::set_html("print-root", "");
}

pub fn print_now() {
    let _ = dom::win().print();
}
