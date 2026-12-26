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
pub fn refresh_spell_highlights(app: &mut App) {
    let (spellcheck, dict, ignored_words, ignored_at, doc) = {
        let st = &app.writer;
        (st.spellcheck, st.spell_dict.clone(), st.spell_ignored_words.clone(), st.spell_ignored_at.clone(), st.doc.clone())
    };
    let mut errs = spell::check_document(&doc, &dict, &ignored_words);
    if !ignored_at.is_empty() {
        errs.retain(|e| {
            let wl = e.word.to_lowercase();
            !ignored_at.iter().any(|(s, w)| *s == e.start && *w == wl)
        });
    }
    app.writer.spell_errors = errs.clone();
    if !spellcheck {
        clear_spell_highlights();
        return;
    }
    let Some(page) = dom::el_by_id::<HtmlElement>("w-page") else {
        clear_spell_highlights();
        return;
    };
    let d = dom::doc();
    let ranges = js_sys::Array::new();
    for err in &errs {
        let Some((sn, so)) = locate_dom_point(&page, err.start) else { continue };
        let Some((en, eo)) = locate_dom_point(&page, err.end) else { continue };
        let Ok(r) = d.create_range() else { continue };
        if r.set_start(&sn, so).is_ok() && r.set_end(&en, eo).is_ok() {
            ranges.push(&JsValue::from(r));
        }
    }
    set_spell_highlight_js(ranges);
}

/// Prüft nach einer kurzen Schreibpause. Während schnellen Tippens läuft kein
/// vollständiger Durchlauf; der Schreibzeiger wird nie angefasst.
fn schedule_spell_refresh() {
    let gen = SPELL_GEN.fetch_add(1, Ordering::SeqCst) + 1;
    let cb = Closure::once_into_js(move || {
        if SPELL_GEN.load(Ordering::SeqCst) == gen {
            crate::with_app(|app| {
                if app.view == View::Writer {
                    refresh_spell_highlights(app);
                    if app.writer.spell_open {
                        render_spell_ui(app);
                    }
                }
            });
        }
    });
    let _ = dom::win().set_timeout_with_callback_and_timeout_and_arguments_0(cb.unchecked_ref(), 180);
}

fn spell_flat_at_client(page: &HtmlElement, x: f64, y: f64) -> Option<usize> {
    let f = js_sys::Function::new_with_args(
        "x",
        "y",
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

fn spell_ctx_html(ctx: &SpellCtx) -> String {
    let mut h = String::new();
    h.push_str("<div class=\"ctx-title\">Rechtschreibung</div>");
    if ctx.suggestions.is_empty() {
        h.push_str("<div class=\"ctx-note\">Keine Vorschläge</div>");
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
        "<button class=\"ctx-item\" data-action=\"writer:spell:ctx:all\"><span class=\"ctx-ic\">{}</span><span>Alle ersetzen</span></button>",
        icon("redo")
    ));
    h.push_str(&format!(
        "<button class=\"ctx-item\" data-action=\"writer:spell:ctx:add\"><span class=\"ctx-ic\">{}</span><span>Zum Wörterbuch hinzufügen</span></button>",
        icon("save")
    ));
    h.push_str(&format!(
        "<button class=\"ctx-item\" data-action=\"writer:spell:ctx:ignore\"><span class=\"ctx-ic\">{}</span><span>Ignorieren</span></button>",
        icon("close")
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
    let sug = spell::suggestions(&err.word, &st.spell_dict, 3);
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
        .and_then(|e| spell::suggestions(&e.word, &st.spell_dict, 3).into_iter().next())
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
    let lang_opts = ["Deutsch (Deutschland)", "Deutsch (Österreich)", "Deutsch (Schweiz)"]
        .iter()
        .map(|l| format!("<option value=\"{l}\"{}>{l}</option>", if *l == st.spell_lang { " selected" } else { "" }))
        .collect::<String>();
    let mut main = String::new();
    if let Some(err) = &cur {
        let sug = spell::suggestions(&err.word, &st.spell_dict, 3);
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
    } else {
        main.push_str("<p id=\"w-sp-empty\" class=\"w-sp-empty\">Keine Rechtschreibfehler gefunden.</p>");
    }
    let mut dict = String::new();
    if st.spell_dict.is_empty() {
        dict.push_str("<span class=\"w-sp-dict-empty\">Noch keine eigenen Wörter. Mit „Hinzufügen“ wird das aktuelle Wort gespeichert.</span>");
    } else {
        for (i, w) in st.spell_dict.iter().enumerate() {
            dict.push_str(&format!(
                "<span class=\"w-sp-chip\" data-word=\"{}\">{}<button class=\"w-sp-chip-del keep-focus\" data-action=\"writer:spell:dict-del:{i}\" title=\"„{}\“ aus dem Wörterbuch löschen\" aria-label=\"Wort löschen\">×</button></span>",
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
    let ranges = spell::find_word_ranges(&app.writer.doc, old_word);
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
                .and_then(|e| spell::suggestions(&e.word, &app.writer.spell_dict, 3).get(i).cloned());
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
                repl = spell::suggestions(&err.word, &app.writer.spell_dict, 3).into_iter().next().unwrap_or_default();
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
                repl = spell::suggestions(&err.word, &app.writer.spell_dict, 3).into_iter().next().unwrap_or_default();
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

