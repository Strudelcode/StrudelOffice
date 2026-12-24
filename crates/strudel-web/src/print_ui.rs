//! Print preview overlay for Writer, Calc and Slides.
//!
//! The preview shows the same pages that the browser prints: `window.print()`
//! opens the system print dialog where the user can print or choose
//! "Als PDF speichern". A small `@media print` block hides everything except
//! the pages in `#print-root`.

use crate::dom;
use crate::{App, View};
use wasm_bindgen::JsCast;

pub fn open(app: &mut App) {
    let (title, hint, landscape, body) = match app.view {
        View::Writer => {
            let pages = app.writer.doc.paginate().len().max(1);
            (
                format!("{} – Druckvorschau", app.writer.doc.title),
                format!("{pages} Seite(n) · DIN A4 · Ränder, Kopf- und Fußzeile wie im Dokument"),
                false,
                format!("<div class=\"pr-writer\">{}</div>", crate::writer_ui::print_pages(&app.writer.doc)),
            )
        }
        View::Calc => (
            format!("{} – Druckvorschau", app.calc.wb.name),
            "Alle Blätter mit Daten · Spalten- und Zeilenüberschriften, Zahlenformate und Rahmen".to_string(),
            false,
            crate::calc_ui::print_pages(&mut app.calc),
        ),
        View::Slides => (
            format!("{} – Druckvorschau", app.slides.pres.title),
            format!("{} Folie(n) · Querformat · eine Folie pro Seite", app.slides.pres.slides.len()),
            true,
            crate::slides_ui::print_pages(&app.slides),
        ),
        View::Home => return,
    };
    let html = format!(
        r##"<div class="print-preview" role="dialog" aria-label="Druckvorschau">
  <div class="pp-bar">
    <div class="pp-head"><div class="pp-title">{title}</div><div class="pp-sub">{hint}</div></div>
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
