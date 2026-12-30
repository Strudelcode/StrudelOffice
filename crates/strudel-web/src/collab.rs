//! Shared document sessions inside one browser (P12).
//!
//! Two or more tabs/windows in the same browser join a session over a
//! `BroadcastChannel`. No server, no network, no third-party library. Only
//! small changed units (paragraph, cell, slide object) travel; state snapshots
//! are used once when a window joins. Presence (colour dot, abbreviation and
//! cursor position) is exchanged in the same channel.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use js_sys::Reflect;
use serde_json::{json, Value};
use strudel_core::collab as core_collab;
use strudel_core::i18n::Lang;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::HtmlElement;

use crate::dom;
use crate::i18n;
use crate::{with_app, App, View};

const CHANNEL_NAME: &str = "strudeloffice-collab";
const COLORS: [&str; 8] = ["#d13438", "#0078d4", "#107c10", "#8764b8", "#c239b3", "#ca5010", "#038387", "#7a7574"];
const ABBR_ALPHABET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
const DEFAULT_COLOR: &str = "#0078d4";
const MAX_PEERS: usize = 32;
const MAX_OFFERS: usize = 16;
const MAX_PEER_LIST: usize = 32;
/// Largest ordinary collab message (patch/presence/state_begin). Snapshots
/// travel in `SC|` chunks, so no regular message may exceed this bound.
const MAX_INBOUND_MESSAGE_BYTES: usize = CHUNK_BYTES + 64 * 1024;

#[derive(Clone, Debug)]
struct PeerInfo {
    abbr: String,
    color: String,
    cursor: Value,
    /// Milliseconds (wall clock) of the last heartbeat/presence/patch.
    last_seen: u64,
}

#[derive(Clone, Debug)]
struct SessionInfo {
    id: String,
    app: String,
    host: String,
}

#[derive(Clone)]
struct State {
    channel: Option<JsValue>,
    me_id: String,
    abbr: String,
    color: String,
    session: Option<SessionInfo>,
    peers: BTreeMap<String, PeerInfo>,
    /// sid -> (app, host peer id, host info) from a broadcast hello answer.
    offers: BTreeMap<String, (String, String, PeerInfo)>,
    /// Last ended session: (code, app). Shown as "Sitzung beendet".
    ended: Option<(String, String)>,
    join_error: Option<String>,
    pending_join: Option<(String, String)>,
    /// sid, app, role beim automatischen Wiederverbinden nach F5.
    pending_resume: Option<(String, String, String)>,
    loading: bool,
    load_percent: u32,
    my_role: String,
    last_sent: core_collab::Units,
    last_cursor: Option<String>,
}

#[derive(Clone)]
struct PendingLoad {
    sid: String,
    app: String,
    host: String,
    from: String,
    host_info: PeerInfo,
    peer_list: Vec<Value>,
    role: String,
    is_resume: bool,
    total_bytes: usize,
    chunk_count: usize,
    chunks: Vec<String>,
    received: Vec<bool>,
    received_chunks: usize,
    received_bytes: usize,
}

#[derive(Default)]
struct UndoStacks {
    undo: Vec<core_collab::LocalStep>,
    redo: Vec<core_collab::LocalStep>,
}

thread_local! {
    static STATE: RefCell<Option<State>> = const { RefCell::new(None) };
    static REMOTE_APPLY: Cell<bool> = const { Cell::new(false) };
    static SYNC_GEN: Cell<u32> = const { Cell::new(0) };
    static PRESENCE_GEN: Cell<u32> = const { Cell::new(0) };
    static PENDING_GEN: Cell<u32> = const { Cell::new(0) };
    static LOAD_GEN: Cell<u32> = const { Cell::new(0) };
    static LEAVE_GEN: Cell<u32> = const { Cell::new(0) };
    static UNDO_STACKS: RefCell<UndoStacks> = const { RefCell::new(UndoStacks { undo: Vec::new(), redo: Vec::new() }) };
    static PENDING_LOAD: RefCell<Option<PendingLoad>> = const { RefCell::new(None) };
    static FINISH_LOAD: RefCell<Option<PendingLoad>> = const { RefCell::new(None) };
    static HB_GEN: Cell<u32> = const { Cell::new(0) };
    static HB_LAST: Cell<u64> = const { Cell::new(0) };
    static STALL_GEN: Cell<u32> = const { Cell::new(0) };
    static TRANSFER_GEN: Cell<u32> = const { Cell::new(0) };
}

const CHUNK_BYTES: usize = 1024 * 1024;
const LOAD_STALL_MS: u32 = 15000;

const RESUME_KEY: &str = "strudel.collab.resume";

fn now_ms_u64() -> u64 {
    dom::now_ms().max(0.0) as u64
}

fn loading_label(percent: u32) -> String {
    let p = percent.min(100).to_string();
    strudel_core::i18n::format_template(i18n::current(), "Stand wird geladen … {} %", &[&p])
}

fn update_progress_ui(kind: &str, percent: u32) {
    let pct = percent.min(100);
    modify_state(|s| {
        s.load_percent = pct;
    });
    let label = loading_label(pct);
    if let Some(el) = dom::el_by_id::<HtmlElement>("collab-status") {
        el.set_text_content(Some(&label));
    }
    if let Some(el) = dom::el_by_id::<HtmlElement>("tb-collab-loading") {
        el.set_text_content(Some(&label));
    }
    let _ = kind;
}

fn rand_chars(n: usize) -> String {
    let mut s = String::new();
    for _ in 0..n {
        let r = js_sys::Math::random();
        let idx = ((r * ABBR_ALPHABET.len() as f64) as usize) % ABBR_ALPHABET.len();
        s.push(ABBR_ALPHABET[idx] as char);
    }
    s
}

fn state_init() {
    STATE.with(|c| {
        let mut b = c.borrow_mut();
        if b.is_none() {
            // Stabile Fenster-Kennung pro Tab: bleibt ueber F5 erhalten, damit
            // beim Wiederverbinden kein alter Peer-Eintrag zurueckbleibt.
            let peer_key = "strudel.collab.peer";
            let existing = session_storage()
                .and_then(|st| st.get_item(peer_key).ok().flatten())
                .filter(|x| x.len() >= 4 && x.len() <= 40);
            let me_id = match existing {
                Some(id) => id,
                None => {
                    let id = format!("{}-{}", rand_chars(4), rand_chars(4));
                    if let Some(st) = session_storage() {
                        let _ = st.set_item(peer_key, &id);
                    }
                    id
                }
            };
            *b = Some(State {
                channel: None,
                me_id,
                abbr: rand_chars(2),
                color: COLORS[(js_sys::Math::random() * COLORS.len() as f64) as usize % COLORS.len()].to_string(),
                session: None,
                peers: BTreeMap::new(),
                offers: BTreeMap::new(),
                ended: None,
                join_error: None,
                pending_join: None,
                pending_resume: None,
                loading: false,
                load_percent: 0,
                my_role: "guest".to_string(),
                last_sent: BTreeMap::new(),
                last_cursor: None,
            });
        }
    });
}

/// Light snapshot for reading metadata. `last_sent` is intentionally left
/// empty: cloning a 100k-cell unit map on every message or heartbeat would be
/// very expensive and no caller of this snapshot needs it.
fn snapshot_state() -> State {
    state_init();
    STATE.with(|c| {
        let b = c.borrow();
        let st = b.as_ref().expect("collab state initialised");
        State {
            channel: st.channel.clone(),
            me_id: st.me_id.clone(),
            abbr: st.abbr.clone(),
            color: st.color.clone(),
            session: st.session.clone(),
            peers: st.peers.clone(),
            offers: st.offers.clone(),
            ended: st.ended.clone(),
            join_error: st.join_error.clone(),
            pending_join: st.pending_join.clone(),
            pending_resume: st.pending_resume.clone(),
            loading: st.loading,
            load_percent: st.load_percent,
            my_role: st.my_role.clone(),
            last_sent: core_collab::Units::new(),
            last_cursor: st.last_cursor.clone(),
        }
    })
}

fn modify_state(f: impl FnOnce(&mut State)) {
    state_init();
    STATE.with(|c| {
        if let Ok(mut b) = c.try_borrow_mut() {
            if let Some(st) = b.as_mut() {
                f(st);
            }
        }
    });
}

fn session_storage() -> Option<web_sys::Storage> {
    dom::win().session_storage().ok().flatten()
}

fn save_resume(app: &str, sid: &str, role: &str, ended: bool) {
    if let Some(st) = session_storage() {
        let _ = st.set_item(RESUME_KEY, &core_collab::encode_resume(app, sid, role, ended));
    }
}

fn load_resume() -> Option<core_collab::ResumeEntry> {
    let st = session_storage()?;
    let text = st.get_item(RESUME_KEY).ok().flatten()?;
    core_collab::decode_resume(&text)
}

fn clear_resume() {
    if let Some(st) = session_storage() {
        let _ = st.remove_item(RESUME_KEY);
    }
    STATE.with(|c| {
        if let Ok(mut b) = c.try_borrow_mut() {
            if let Some(s) = b.as_mut() {
                s.pending_resume = None;
            }
        }
    });
}

fn clear_undo_stacks() {
    let _ = UNDO_STACKS.try_with(|u| {
        if let Ok(mut b) = u.try_borrow_mut() {
            b.undo.clear();
            b.redo.clear();
        }
    });
}

fn reset_native_undo_inner(app: &mut App, kind: &str) {
    match kind {
        core_collab::KIND_WRITER => {
            app.writer.undo.clear();
            app.writer.redo.clear();
        }
        core_collab::KIND_CALC => {
            app.calc.undo.clear();
            app.calc.redo.clear();
        }
        core_collab::KIND_SLIDES => {
            app.slides.undo.clear();
            app.slides.redo.clear();
        }
        _ => {}
    }
}

fn kind_of(view: View) -> Option<&'static str> {
    match view {
        View::Writer => Some(core_collab::KIND_WRITER),
        View::Calc => Some(core_collab::KIND_CALC),
        View::Slides => Some(core_collab::KIND_SLIDES),
        View::Home => None,
    }
}

fn current_kind() -> Option<&'static str> {
    let mut out = None;
    with_app(|app| out = kind_of(app.view));
    out
}

fn model_value(app: &App, kind: &str) -> Value {
    match kind {
        core_collab::KIND_WRITER => serde_json::to_value(&app.writer.doc).unwrap_or(Value::Null),
        core_collab::KIND_CALC => serde_json::to_value(&app.calc.wb).unwrap_or(Value::Null),
        core_collab::KIND_SLIDES => serde_json::to_value(&app.slides.pres).unwrap_or(Value::Null),
        _ => Value::Null,
    }
}

/// Fast unit snapshot straight from the current typed model.
fn units_now(app: &App, kind: &str) -> core_collab::Units {
    match kind {
        core_collab::KIND_CALC => core_collab::calc_units_from_workbook(&app.calc.wb),
        _ => core_collab::split(kind, &model_value(app, kind)),
    }
}

fn current_model(kind: &str) -> Option<Value> {
    let mut out = None;
    with_app(|app| out = Some(model_value(app, kind)));
    out
}

fn local_cursor(app: &App, kind: &str) -> Value {
    match kind {
        core_collab::KIND_WRITER => {
            let sel = app.writer.sel.0.min(app.writer.doc.total_chars());
            let mut acc = 0usize;
            let mut pi = 0usize;
            let mut off = 0usize;
            for (i, p) in app.writer.doc.paragraphs.iter().enumerate() {
                let len = p.text().chars().count();
                if sel <= acc + len || i + 1 == app.writer.doc.paragraphs.len() {
                    pi = i;
                    off = sel.saturating_sub(acc);
                    break;
                }
                acc += len + 1;
            }
            json!({"app":"writer","p":pi+1,"o":off})
        }
        core_collab::KIND_CALC => {
            let si = app.calc.wb.sheet_index();
            json!({"app":"calc","row":app.calc.sel.0,"col":app.calc.sel.1,"sheet":si})
        }
        core_collab::KIND_SLIDES => json!({"app":"slides","slide":app.slides.active+1,"object":app.slides.selected}),
        _ => Value::Null,
    }
}

fn current_cursor(kind: &str) -> Value {
    let mut out = Value::Null;
    with_app(|app| out = local_cursor(app, kind));
    out
}

// ---------------------------------------------------------------------------
// BroadcastChannel transport
// ---------------------------------------------------------------------------

fn ensure_channel() {
    state_init();
    let has = STATE.with(|c| c.borrow().as_ref().map(|s| s.channel.is_some()).unwrap_or(false));
    if has {
        return;
    }
    let Ok(ctor) = Reflect::get(&js_sys::global(), &JsValue::from_str("BroadcastChannel")) else {
        return;
    };
    let Ok(ctor_fn) = ctor.dyn_into::<js_sys::Function>() else {
        return;
    };
    let args = js_sys::Array::of1(&JsValue::from_str(CHANNEL_NAME));
    let Ok(ch) = Reflect::construct(&ctor_fn, &args) else {
        return;
    };
    let on_msg = Closure::wrap(Box::new(move |ev: JsValue| {
        let Ok(data) = Reflect::get(&ev, &JsValue::from_str("data")) else {
            return;
        };
        if let Some(text) = data.as_string() {
            on_text_message(&text);
        }
    }) as Box<dyn FnMut(JsValue)>);
    let func: &js_sys::Function = on_msg.as_ref().unchecked_ref();
    let _ = Reflect::set(&ch, &JsValue::from_str("onmessage"), func);
    on_msg.forget();
    modify_state(|st| st.channel = Some(ch));
}

fn send_text(text: &str) {
    ensure_channel();
    let st = snapshot_state();
    let Some(ch) = st.channel else { return };
    let Ok(post) = Reflect::get(&ch, &JsValue::from_str("postMessage")) else {
        return;
    };
    let Ok(f) = post.dyn_into::<js_sys::Function>() else {
        return;
    };
    let _ = f.call1(&ch, &JsValue::from_str(text));
}

fn send_raw(v: &Value) {
    send_text(&v.to_string());
}

fn me_info(st: &State) -> Value {
    let mut cursor = Value::Null;
    with_app(|app| {
        if let Some(kind) = kind_of(app.view) {
            cursor = local_cursor(app, kind);
        }
    });
    json!({"from": st.me_id, "abbr": st.abbr, "color": st.color, "cursor": cursor})
}

fn send_offer() {
    let st = snapshot_state();
    let Some(sess) = st.session.clone() else { return };
    let mut msg = me_info(&st);
    msg["t"] = json!("offer");
    msg["app"] = json!(sess.app);
    msg["sid"] = json!(sess.id);
    send_raw(&msg);
}

fn send_hello(kind: &str) {
    let st = snapshot_state();
    let mut msg = me_info(&st);
    msg["t"] = json!("hello");
    msg["app"] = json!(kind);
    send_raw(&msg);
}

fn send_presence_now() {
    let st = snapshot_state();
    let Some(sess) = st.session.clone() else { return };
    let cursor = current_cursor(&sess.app);
    let mut msg = json!({
        "t":"presence", "app":sess.app, "sid":sess.id,
        "from":st.me_id, "abbr":st.abbr, "color":st.color, "cursor":cursor
    });
    modify_state(|s| {
        s.last_cursor = if cursor.is_null() { None } else { Some(cursor.to_string()) };
    });
    let _ = &mut msg;
    send_raw(&msg);
}

fn broadcast_leave_or_end(kind: &str, ended_code: Option<&str>) {
    let st = snapshot_state();
    let Some(sess) = st.session.clone() else { return };
    let t = if ended_code.is_some() { "end" } else { "leave" };
    let mut msg = json!({"t":t, "app":sess.app, "sid":sess.id, "from":st.me_id});
    if let Some(code) = ended_code {
        msg["code"] = json!(code);
    }
    send_raw(&msg);
    let _ = kind;
}

// ---------------------------------------------------------------------------
// Public hooks called from the rest of the UI
// ---------------------------------------------------------------------------

pub fn init() {
    state_init();
    ensure_channel();
    let win = dom::win();
    let before = Closure::wrap(Box::new(|| {
        let st = snapshot_state();
        if let Some(sess) = st.session {
            let msg = json!({"t":"leave", "app":sess.app, "sid":sess.id, "from":st.me_id});
            send_raw(&msg);
        }
    }) as Box<dyn FnMut()>);
    let _ = win.add_event_listener_with_callback("pagehide", before.as_ref().unchecked_ref());
    before.forget();
    let before2 = Closure::wrap(Box::new(|| {
        let st = snapshot_state();
        if let Some(sess) = st.session {
            let msg = json!({"t":"leave", "app":sess.app, "sid":sess.id, "from":st.me_id});
            send_raw(&msg);
        }
    }) as Box<dyn FnMut()>);
    let _ = win.add_event_listener_with_callback("beforeunload", before2.as_ref().unchecked_ref());
    before2.forget();
}

/// After a reload: resume the session remembered in sessionStorage, or show
/// "Sitzung beendet" when the stored session had already ended.
pub fn boot_restore() {
    state_init();
    ensure_channel();
    let Some(entry) = load_resume() else { return };
    let view = match entry.app.as_str() {
        core_collab::KIND_WRITER => View::Writer,
        core_collab::KIND_CALC => View::Calc,
        core_collab::KIND_SLIDES => View::Slides,
        _ => {
            clear_resume();
            return;
        }
    };
    if entry.ended {
        modify_state(|s| {
            s.session = None;
            s.peers.clear();
            s.loading = false;
            s.load_percent = 0;
            s.pending_resume = None;
            s.ended = Some((entry.sid.clone(), entry.app.clone()));
        });
        clear_resume();
        with_app(|app| {
            reset_native_undo_inner(app, &entry.app);
            app.open_view(view);
        });
        return;
    }
    if !core_collab::can_resume(&entry, &entry.app) {
        clear_resume();
        return;
    }
    clear_undo_stacks();
    modify_state(|s| {
        s.session = Some(SessionInfo {
            id: entry.sid.clone(),
            app: entry.app.clone(),
            host: String::new(),
        });
        s.peers.clear();
        s.offers.clear();
        s.ended = None;
        s.join_error = None;
        s.pending_join = None;
        s.pending_resume = Some((entry.sid.clone(), entry.app.clone(), entry.role.clone()));
        s.my_role = entry.role.clone();
        s.loading = true;
        s.load_percent = 0;
        s.last_sent.clear();
        s.last_cursor = None;
    });
    // Zielansicht oeffnen; der Titelbalken zeigt sofort "Stand wird geladen".
    with_app(|app| {
        reset_native_undo_inner(app, &entry.app);
        app.open_view(view);
    });
    let st = snapshot_state();
    let mut msg = me_info(&st);
    msg["t"] = json!("resume");
    msg["app"] = json!(entry.app);
    msg["sid"] = json!(entry.sid);
    msg["role"] = json!(entry.role);
    send_raw(&msg);
    let fail_sid = entry.sid.clone();
    let fail_app = entry.app.clone();
    let gen = PENDING_GEN.with(|g| {
        let n = g.get().wrapping_add(1);
        g.set(n);
        n
    });
    let cb = Closure::once_into_js(move || {
        if PENDING_GEN.with(|g| g.get()) != gen {
            return;
        }
        let still = snapshot_state()
            .pending_resume
            .as_ref()
            .map(|(s, a, _)| s == &fail_sid && a == &fail_app)
            .unwrap_or(false);
        if !still {
            return;
        }
        modify_state(|s| {
            s.session = None;
            s.peers.clear();
            s.loading = false;
            s.load_percent = 0;
            s.pending_resume = None;
            s.last_sent.clear();
            s.ended = Some((fail_sid.clone(), fail_app.clone()));
        });
        clear_undo_stacks();
        clear_resume();
        with_app(|app| {
            reset_native_undo_inner(app, &fail_app);
            app.render();
        });
        dom::toast(&i18n::tr("Sitzung beendet"));
    });
    let _ = dom::win().set_timeout_with_callback_and_timeout_and_arguments_0(cb.unchecked_ref(), 3000);
}

/// Called from every autosave() of Writer/Calc/Slides. Schedules a 120 ms
/// debounce; serialization happens only in the timer, never in the keystroke.
pub fn touch() {
    if REMOTE_APPLY.get() {
        return;
    }
    let active = snapshot_state().session.is_some();
    if !active {
        return;
    }
    let gen = SYNC_GEN.with(|g| {
        let n = g.get().wrapping_add(1);
        g.set(n);
        n
    });
    let cb = Closure::once_into_js(move || {
        if SYNC_GEN.with(|g| g.get()) == gen {
            flush_sync();
        }
    });
    let _ = dom::win().set_timeout_with_callback_and_timeout_and_arguments_0(cb.unchecked_ref(), 120);
}

fn flush_sync() {
    with_app(|app| {
        flush_sync_app(app);
    });
}

fn flush_sync_app(app: &mut App) {
    if REMOTE_APPLY.get() {
        return;
    }
    let st = snapshot_state();
    let Some(sess) = st.session else { return };
    if st.loading || st.pending_resume.is_some() {
        return;
    }
    if kind_of(app.view) != Some(sess.app.as_str()) {
        return;
    }
    let units = units_now(app, &sess.app);
    let computed = STATE.with(|c| {
        let b = c.borrow();
        let s = b.as_ref()?;
        let changes = core_collab::diff(&s.last_sent, &units);
        if changes.is_empty() {
            return Some((changes, None));
        }
        let step = core_collab::step_from_diff(&s.last_sent, &changes);
        Some((changes, Some(step)))
    });
    let Some((changes, step_opt)) = computed else { return };
    if changes.is_empty() {
        return;
    }
    // Eigenen Schritt fuer sicheres Rueckgaengig merken.
    let step = step_opt.expect("step for non-empty changes");
    let _ = UNDO_STACKS.try_with(|u| {
        if let Ok(mut b) = u.try_borrow_mut() {
            if !step.changes.is_empty() {
                b.undo.push(step.clone());
                b.redo.clear();
            }
        }
    });
    modify_state(|s| {
        s.last_sent = units;
    });
    let msg = json!({
        "t":"patch", "app":sess.app, "sid":sess.id, "from":st.me_id,
        "abbr":st.abbr, "color":st.color, "changes":changes
    });
    send_raw(&msg);
}

/// Collaborative undo/redo called at the top of the native undo()/redo().
/// Returns true while a session is active (native stacks are not used then).
pub fn intercept_undo(app: &mut App, redo: bool) -> bool {
    let st = snapshot_state();
    let Some(sess) = st.session else { return false };
    if kind_of(app.view) != Some(sess.app.as_str()) {
        return false;
    }
    if st.loading || st.pending_resume.is_some() {
        return true;
    }
    // Offene lokale Aenderung zuerst als eigenen Schritt erfassen.
    if !redo {
        flush_sync_app(app);
    }
    loop {
        let step_opt = UNDO_STACKS
            .try_with(|u| {
                let mut b = u.try_borrow_mut().ok()?;
                if redo { b.redo.pop() } else { b.undo.pop() }
            })
            .ok()
            .flatten();
        let Some(step) = step_opt else { break };
        let current_units = units_now(app, &sess.app);
        let changes = if redo {
            core_collab::safe_reapply(&current_units, &step)
        } else {
            core_collab::safe_revert(&current_units, &step)
        };
        if changes.is_empty() {
            // Alle Stellen inzwischen fremd geaendert: Schritt ueberspringen.
            continue;
        }
        let merged = core_collab::join(&sess.app, &core_collab::apply_units(&current_units, &changes));
        REMOTE_APPLY.set(true);
        let ok = apply_model_value_to_app(app, &sess.app, &merged);
        REMOTE_APPLY.set(false);
        if !ok {
            break;
        }
        // last_sent nur an den geaenderten Einheiten nachziehen.
        let new_units = core_collab::apply_units(&current_units, &changes);
        modify_state(|s| {
            for c in &changes {
                match new_units.get(&c.key) {
                    Some(v) => {
                        s.last_sent.insert(c.key.clone(), v.clone());
                    }
                    None => {
                        s.last_sent.remove(&c.key);
                    }
                }
            }
        });
        let _ = UNDO_STACKS.try_with(|u| {
            if let Ok(mut b) = u.try_borrow_mut() {
                if redo {
                    b.undo.push(step);
                } else {
                    b.redo.push(step);
                }
            }
        });
        let st2 = snapshot_state();
        let msg = json!({
            "t":"patch", "app":sess.app, "sid":sess.id, "from":st2.me_id,
            "abbr":st2.abbr, "color":st2.color, "changes":changes
        });
        send_raw(&msg);
        return true;
    }
    true
}

fn presence_touch() {
    if REMOTE_APPLY.get() {
        return;
    }
    let check = snapshot_state();
    if check.session.is_none() || check.loading || check.pending_resume.is_some() {
        return;
    }
    let gen = PRESENCE_GEN.with(|g| {
        let n = g.get().wrapping_add(1);
        g.set(n);
        n
    });
    let cb = Closure::once_into_js(move || {
        if PRESENCE_GEN.with(|g| g.get()) != gen {
            return;
        }
        let st = snapshot_state();
        let Some(sess) = st.session else { return };
        let cursor = current_cursor(&sess.app);
        if st.last_cursor.as_deref() == Some(cursor.to_string().as_str()) {
            return;
        }
        let msg = json!({
            "t":"presence", "app":sess.app, "sid":sess.id,
            "from":st.me_id, "abbr":st.abbr, "color":st.color, "cursor":cursor
        });
        modify_state(|s| s.last_cursor = Some(cursor.to_string()));
        send_raw(&msg);
    });
    let _ = dom::win().set_timeout_with_callback_and_timeout_and_arguments_0(cb.unchecked_ref(), 80);
}

/// Called after every full render of the app.
pub fn presence_changed() {
    presence_touch();
}

pub fn after_render(app: &App) {
    if app.view == View::Home {
        update_cursor_overlay(&[]);
        return;
    }
    let kind = match kind_of(app.view) {
        Some(k) => k,
        None => return,
    };
    update_cursor_overlay_for(kind);
    presence_touch();
}

/// Navigation to the start screen ends an active session quietly.
pub fn leave_on_nav() {
    let st = snapshot_state();
    if st.session.is_some() {
        broadcast_leave_or_end("", Some("nav"));
        reset_session(false, None);
    }
    clear_resume();
}

fn reset_session(show_ended: bool, code: Option<String>) {
    modify_state(|s| {
        let ended = if show_ended {
            s.session.as_ref().map(|sess| (sess.id.clone(), sess.app.clone()))
        } else {
            None
        };
        s.session = None;
        s.peers.clear();
        s.offers.clear();
        s.last_sent.clear();
        s.last_cursor = None;
        s.pending_join = None;
        s.pending_resume = None;
        s.loading = false;
        s.load_percent = 0;
        s.join_error = None;
        s.ended = match ended {
            Some((sid, app)) => Some((code.unwrap_or(sid), app)),
            None => None,
        };
    });
    stop_heartbeat_loop();
    PENDING_LOAD.with(|p| { let _ = p.try_borrow_mut().map(|mut b| b.take()); });
    FINISH_LOAD.with(|p| { let _ = p.try_borrow_mut().map(|mut b| b.take()); });
    TRANSFER_GEN.with(|g| g.set(g.get().wrapping_add(1)));
}

/// End locally (toggle off): send `end` to peers, show normal state here.
fn end_locally_by_user() {
    let st = snapshot_state();
    if st.session.is_some() {
        broadcast_leave_or_end("", None);
    }
    reset_session(false, None);
    clear_resume();
    clear_undo_stacks();
}

fn leave_msg_from_remote() {
    // A peer ended the session: show "Sitzung beendet", switch off.
    let st = snapshot_state();
    if let Some(sess) = st.session.as_ref() {
        save_resume(&sess.app, &sess.id, &st.my_role, true);
    }
    reset_session(true, None);
    clear_undo_stacks();
    dom::toast(&i18n::tr("Sitzung beendet"));
}

// ---------------------------------------------------------------------------
// Dialog / ribbon / topbar HTML
// ---------------------------------------------------------------------------

fn esc(s: &str) -> String {
    dom::esc(s)
}

pub fn ribbon_group(kind: &str) -> String {
    let st = snapshot_state();
    let active = st.session.as_ref().map(|s| s.app == kind).unwrap_or(false);
    let cls = if active { " active" } else { "" };
    let pressed = if active { "true" } else { "false" };
    format!(
        r##"<div class="rgroup collab-group"><div class="rgroup-body">
    <button class="rbtn keep-focus" data-action="collab:open" title="Zusammenarbeiten: Sitzung im selben Browser teilen oder beitreten"><span class="glyph">⇄</span><span class="lbl">Zusammenarbeiten</span></button>
    <button class="rbtn keep-focus collab-toggle{cls}" data-action="collab:toggle" id="collab-share-btn" aria-pressed="{pressed}" title="Sitzung teilen: Dieses Fenster mit anderen Fenstern im selben Browser verbinden"><span class="glyph collab-switch-glyph">◉</span><span class="lbl">Sitzung teilen</span></button>
  </div><div class="rgroup-label">Zusammenarbeiten</div></div>"##,
        cls = cls,
        pressed = pressed,
    )
}

fn col_letters(mut c: u32) -> String {
    let mut s = String::new();
    while c > 0 {
        c -= 1;
        s.insert(0, (b'A' + (c % 26) as u8) as char);
        c /= 26;
    }
    if s.is_empty() { s.push('A'); }
    s
}

fn cell_addr(r: u32, c: u32) -> String {
    format!("{}{}", col_letters(c), r.max(1))
}

fn position_label(cursor: &Value) -> String {
    let lang = i18n::current();
    match cursor.get("app").and_then(|v| v.as_str()) {
        Some("writer") => {
            let p = cursor.get("p").and_then(|v| v.as_u64()).unwrap_or(1);
            let o = cursor.get("o").and_then(|v| v.as_u64()).unwrap_or(0);
            strudel_core::i18n::format_template(lang, "Absatz {} · Zeichen {}", &[&p.to_string(), &o.to_string()])
        }
        Some("calc") => {
            let r = cursor.get("row").and_then(|v| v.as_u64()).unwrap_or(1);
            let c = cursor.get("col").and_then(|v| v.as_u64()).unwrap_or(1);
            strudel_core::i18n::format_template(lang, "Zelle {}", &[&cell_addr(r as u32, c as u32)])
        }
        Some("slides") => {
            let s = cursor.get("slide").and_then(|v| v.as_u64()).unwrap_or(1);
            strudel_core::i18n::format_template(lang, "Folie {}", &[&s.to_string()])
        }
        _ => String::new(),
    }
}

fn topbar_collab_inner(kind: &str) -> String {
    let st = snapshot_state();
    let mut html = String::new();
    let ended = st.ended.as_ref().filter(|(_, app)| app == kind).map(|(c, _)| c.clone());
    if let Some(_code) = ended {
        html.push_str(&format!(
            "<span class=\"tb-collab-session ended\" id=\"tb-collab-session\" data-action=\"collab:open\" title=\"{t}\">{t}</span>",
            t = esc(&i18n::tr("Sitzung beendet"))
        ));
    } else if let Some(sess) = st.session.as_ref().filter(|s| s.app == kind) {
        let label = strudel_core::i18n::format_template(i18n::current(), "Sitzung {}", &[&sess.id]);
        html.push_str(&format!(
            "<span class=\"tb-collab-session\" id=\"tb-collab-session\" data-action=\"collab:open\" title=\"{t}\"><span class=\"tb-collab-live\"></span>{label}</span>",
            t = esc(&i18n::tr("Zusammenarbeiten")),
            label = esc(&label)
        ));
        if st.loading {
            html.push_str(&format!(
                "<span class=\"tb-collab-loading\" id=\"tb-collab-loading\">{}</span>",
                esc(&loading_label(st.load_percent))
            ));
        }
        if !st.peers.is_empty() {
            html.push_str("<span class=\"tb-collab-peers\" id=\"tb-collab-peers\">");
            for (id, p) in &st.peers {
                let pos = position_label(&p.cursor);
                let title = if pos.is_empty() { p.abbr.clone() } else { format!("{} · {}", p.abbr, pos) };
                html.push_str(&format!(
                    "<span class=\"tb-peer\" data-peer=\"{id}\" title=\"{title}\"><span class=\"tb-peer-dot\" style=\"background:{color}\"></span><span class=\"tb-peer-abbr\">{abbr}</span><span class=\"tb-peer-pos\">{pos}</span></span>",
                    id = esc(id),
                    title = esc(&title),
                    color = esc(&p.color),
                    abbr = esc(&p.abbr),
                    pos = esc(&pos),
                ));
            }
            html.push_str("</span>");
        }
    }
    html
}

pub fn topbar_html(kind: &str) -> String {
    if kind == "home" {
        return String::new();
    }
    let inner = topbar_collab_inner(kind);
    format!("<div class=\"tb-collab\" id=\"tb-collab\">{inner}</div>")
}

fn peers_html(kind: &str) -> String {
    let st = snapshot_state();
    if st.session.as_ref().map(|s| s.app == kind).unwrap_or(false) {
        let mut html = String::new();
        for (_id, p) in &st.peers {
            let pos = position_label(&p.cursor);
            html.push_str(&format!(
                "<div class=\"collab-peer-row\"><span class=\"collab-dot\" style=\"background:{color}\"></span><b>{abbr}</b><span class=\"collab-peer-pos\">{pos}</span></div>",
                color = esc(&p.color), abbr = esc(&p.abbr), pos = esc(&pos)
            ));
        }
        if html.is_empty() {
            html.push_str(&format!("<div class=\"hint\">{}</div>", esc(&i18n::tr("Noch kein anderes Fenster beigetreten."))));
        }
        html
    } else {
        String::new()
    }
}

pub fn dialog_html(app: &App) -> String {
    let st = snapshot_state();
    let kind = kind_of(app.view).unwrap_or("");
    let sess = st.session.as_ref().filter(|s| s.app == kind);
    let ended = st.ended.as_ref().filter(|(_, a)| a == kind).map(|(c, _)| c.clone());
    let loading = st.loading || st.pending_join.is_some() || st.pending_resume.is_some();
    let (status_cls, status) = if loading {
        ("loading", loading_label(st.load_percent))
    } else if let Some(sess) = sess {
        let label = strudel_core::i18n::format_template(i18n::current(), "Sitzung geteilt: Code {}", &[&sess.id]);
        ("active", label)
    } else if ended.is_some() {
        ("ended", i18n::tr("Sitzung beendet"))
    } else {
        ("idle", i18n::tr("Keine Sitzung aktiv."))
    };
    let pressed = if sess.is_some() || loading { "true" } else { "false" };
    let toggle_cls = if sess.is_some() || loading { "btn primary collab-toggle active" } else { "btn collab-toggle" };
    let active_section = if loading {
        String::new()
    } else if let Some(sess) = sess {
        format!(
            r##"<div class="collab-code-card">
  <div class="collab-code-label">{lbl}</div>
  <div class="collab-code" id="collab-code-badge">{code}</div>
  <div class="hint">{hint}</div>
</div>
<div class="collab-peers-block">
  <div class="collab-code-label">{members}</div>
  {peers}
</div>
<div class="collab-row"><button class="btn keep-focus" data-action="collab:leave" id="collab-leave-btn">{leave}</button></div>"##,
            lbl = esc(&i18n::tr("Sitzungskennung")),
            code = esc(&sess.id),
            hint = esc(&i18n::tr("Mit anderen Fenstern im selben Browser teilen. Kein Server, kein Netzwerk.")),
            members = esc(&i18n::tr("Mitglieder")),
            peers = peers_html(kind),
            leave = esc(&i18n::tr("Sitzung beenden")),
        )
    } else {
        let mut offers = String::new();
        for (sid, (app, _host, info)) in &st.offers {
            if app != kind {
                continue;
            }
            let label = strudel_core::i18n::format_template(i18n::current(), "Sitzung {} beitreten", &[sid]);
            offers.push_str(&format!(
                "<button class=\"btn keep-focus collab-offer\" data-action=\"collab:join-offer:{sid}\"><span class=\"collab-dot\" style=\"background:{color}\"></span>{label}</button>",
                sid = esc(sid), color = esc(&info.color), label = esc(&label)
            ));
        }
        let err = st.join_error.as_ref().map(|m| format!("<div class=\"collab-error\" id=\"collab-error\">{}</div>", esc(m))).unwrap_or_default();
        format!(
            r##"<div class="collab-join-row">
  <label for="collab-code" class="collab-code-label">{enter}</label>
  <div class="collab-join-line">
    <input id="collab-code" class="collab-code-input" type="text" maxlength="8" placeholder="{ph}" spellcheck="false" autocomplete="off" aria-label="{enter}">
    <button class="btn primary keep-focus" data-action="collab:join" id="collab-join-btn">{join}</button>
  </div>
  {err}
</div>
<div id="collab-offer-slot" class="collab-offer-slot">{offers}</div>"##,
            enter = esc(&i18n::tr("Code eingeben")),
            ph = esc(&i18n::tr("z. B. K7QF")),
            join = esc(&i18n::tr("Beitreten")),
            err = err,
            offers = offers,
        )
    };
    format!(
        r##"<div class="modal-backdrop" data-action="collab:close">
  <div class="modal collab-modal" data-action="modal:noop" id="collab-dialog">
    <h3>{title}</h3>
    <div id="collab-status" class="collab-status {status_cls}">{status}</div>
    <div class="collab-row">
      <button class="{toggle_cls} keep-focus" data-action="collab:toggle" id="collab-dialog-toggle" aria-pressed="{pressed}">{toggle}</button>
    </div>
    {body}
    <div class="collab-device-hint" id="collab-device-hint">{device_hint}</div>
    <div class="modal-actions">
      <button class="btn keep-focus" data-action="collab:close" id="collab-close-btn">{close}</button>
    </div>
  </div>
</div>"##,
        title = esc(&i18n::tr("Zusammenarbeiten")),
        status_cls = status_cls,
        status = esc(&status),
        toggle_cls = toggle_cls,
        pressed = pressed,
        toggle = esc(&i18n::tr("Sitzung teilen")),
        body = active_section,
        device_hint = esc(&i18n::tr("Eine Sitzung gilt nur im selben Browser auf demselben Gerät.")),
        close = esc(&i18n::tr("Schließen")),
    )
}

// ---------------------------------------------------------------------------
// Cursor overlay + titlebar refresh
// ---------------------------------------------------------------------------

const CURSOR_JS: &str = r#"
var peers = JSON.parse(peersJson);
var old = document.getElementById('collab-cursors');
if (!old) {
  old = document.createElement('div');
  old.id = 'collab-cursors';
  document.body.appendChild(old);
}
old.innerHTML = '';
function safeColor(c) { return /^#[0-9a-fA-F]{6}$/.test(c || '') ? c : '#0078d4'; }
function idx(v) { v = Number(v); return Number.isFinite(v) ? Math.max(0, Math.floor(v)) : -1; }
function addMarker(rect, peer, box) {
  if (!rect) return;
  var color = safeColor(peer.color);
  var d = document.createElement('div');
  d.className = 'collab-cursor' + (box ? ' collab-cursor-box' : '');
  d.setAttribute('data-peer', peer.abbr || '');
  d.style.left = rect.left + 'px';
  d.style.top = rect.top + 'px';
  d.style.background = color;
  d.style.borderColor = color;
  if (box) { d.style.width = rect.width + 'px'; d.style.height = rect.height + 'px'; }
  else { d.style.height = Math.max(rect.height, 20) + 'px'; }
  var tag = document.createElement('span');
  tag.className = 'collab-cursor-tag';
  tag.style.background = color;
  tag.textContent = peer.abbr || '';
  d.appendChild(tag);
  old.appendChild(d);
}
peers.forEach(function (p) {
  try {
  if (p.app === 'writer') {
    var pi = idx(p.p) - 1;
    if (pi < 0) return;
    var para = document.querySelector('#w-page .w-p[data-pi="' + pi + '"]');
    if (!para) return;
    var w = document.createTreeWalker(para, NodeFilter.SHOW_TEXT, null);
    var n, acc = 0, target = null, off = 0;
    var po = idx(p.o);
    if (po < 0) return;
    while ((n = w.nextNode())) {
      var l = n.nodeValue.length;
      if (po <= acc + l) { target = n; off = po - acc; break; }
      acc += l;
    }
    if (!target) return;
    var range = document.createRange();
    try { range.setStart(target, off); range.collapse(true); } catch (e) { return; }
    var rect = range.getBoundingClientRect();
    if (rect && (rect.height > 0 || rect.left > 0)) addMarker(rect, p, false);
  } else if (p.app === 'calc') {
    var row = idx(p.row), col = idx(p.col);
    if (row < 1 || col < 1) return;
    var cell = document.querySelector('.calc-cell[data-action="calc:cell:' + row + ':' + col + '"]');
    if (cell) addMarker(cell.getBoundingClientRect(), p, true);
  } else if (p.app === 'slides') {
    var obj = null;
    var objId = (p.object === null || p.object === undefined) ? -1 : idx(p.object);
    if (objId >= 0) obj = document.querySelector('#sl-canvas .sl-obj[data-object="' + objId + '"]');
    if (!obj) obj = document.getElementById('sl-stage');
    if (obj) addMarker(obj.getBoundingClientRect(), p, true);
  }
  } catch (e) {}
});
"#;

thread_local! {
    static CURSOR_FN: RefCell<Option<js_sys::Function>> = const { RefCell::new(None) };
}

fn update_cursor_overlay(peers: &[Value]) {
    let json = serde_json::to_string(peers).unwrap_or_else(|_| "[]".to_string());
    let f = CURSOR_FN.with(|c| {
        let mut b = c.borrow_mut();
        if b.is_none() {
            *b = js_sys::Function::new_with_args("peersJson", CURSOR_JS).into();
        }
        b.clone()
    });
    if let Some(f) = f {
        let _ = f.call1(&JsValue::NULL, &JsValue::from_str(&json));
    }
}

fn update_cursor_overlay_for(kind: &str) {
    let st = snapshot_state();
    let mut list = Vec::new();
    if let Some(sess) = st.session.as_ref().filter(|s| s.app == kind) {
        let _ = sess;
        for p in st.peers.values() {
            let c = &p.cursor;
            if c.is_null() || c.get("app").and_then(|v| v.as_str()).is_none() {
                continue;
            }
            let mut obj = c.clone();
            if let Some(m) = obj.as_object_mut() {
                m.insert("color".into(), json!(p.color));
                m.insert("abbr".into(), json!(p.abbr));
            }
            list.push(obj);
        }
    }
    update_cursor_overlay(&list);
}

fn refresh_titlebar_only(kind: &str) {
    if let Some(root) = dom::el_by_id::<HtmlElement>("tb-collab") {
        let inner = topbar_collab_inner(kind);
        root.set_inner_html(&inner);
    }
}

fn refresh_titlebar_for(kind: &str) {
    refresh_titlebar_only(kind);
    update_cursor_overlay_for(kind);
}

fn schedule_cursor_overlay(kind: &str, delay: u32) {
    let kind = kind.to_string();
    let cb = Closure::once_into_js(move || {
        update_cursor_overlay_for(&kind);
    });
    let _ = dom::win().set_timeout_with_callback_and_timeout_and_arguments_0(cb.unchecked_ref(), delay as i32);
}

fn refresh_after_session_change(kind: &str) {
    // Full redraw of the active app turns the ribbon switch on/off, adds the
    // titlebar badge and re-renders the modal dialog if it is open.
    let active = snapshot_state().session.as_ref().map(|s| s.app == kind).unwrap_or(false);
    if !active {
        clear_undo_stacks();
    }
    let mut did = false;
    with_app(|app| {
        if !active {
            reset_native_undo_inner(app, kind);
        }
        if kind_of(app.view) == Some(kind) {
            app.render();
            did = true;
        } else if app.collab_open {
            crate::render_modal(app);
        }
    });
    if !did {
        refresh_titlebar_for(kind);
    }
}

// ---------------------------------------------------------------------------
// Applying remote data to the local models
// ---------------------------------------------------------------------------

fn install_writer_doc(app: &mut App, mut doc: strudel_core::writer::Document) {
    doc.sanitize_untrusted();
    let max = doc.total_chars();
    app.writer.doc = doc;
    app.writer.sel = (app.writer.sel.0.min(max), app.writer.sel.1.min(max));
    app.writer.pending = Default::default();
    app.writer.pending_at = None;
    crate::writer_ui::autosave(app);
}

fn install_calc_wb(app: &mut App, mut wb: strudel_core::calc::Workbook) {
    wb.sanitize_untrusted();
    if wb.sheets.is_empty() {
        wb.sheets.push(strudel_core::calc::Sheet::new(&strudel_core::i18n::t("Tabelle1")));
    }
    if wb.active >= wb.sheets.len() {
        wb.active = 0;
    }
    app.calc.wb = wb;
    app.calc.editing = None;
    app.calc.anchor = app.calc.sel;
    app.calc.drag_sel = false;
    app.calc.fill = None;
    app.calc.engine.invalidate();
    crate::calc_ui::autosave(app);
}

fn install_slides_pres(app: &mut App, mut pres: strudel_core::slides::Presentation) {
    pres.sanitize_untrusted();
    if pres.slides.is_empty() {
        pres = strudel_core::slides::Presentation::default();
    }
    let old_sel = app.slides.selected;
    app.slides.pres = pres;
    let max_slide = app.slides.pres.slides.len().saturating_sub(1);
    app.slides.active = app.slides.active.min(max_slide);
    app.slides.selected = old_sel.filter(|id| app.slides.pres.find_object(app.slides.active, *id).is_some());
    app.slides.editing = None;
    app.slides.drag = None;
    crate::slides_ui::autosave(app);
}

fn apply_model_value_to_app(app: &mut App, kind: &str, model: &Value) -> bool {
    if model.is_null() {
        return false;
    }
    let applied = match kind {
        core_collab::KIND_WRITER => match serde_json::from_value::<strudel_core::writer::Document>(model.clone()) {
            Ok(doc) => {
                install_writer_doc(app, doc);
                true
            }
            Err(_) => false,
        },
        core_collab::KIND_CALC => match serde_json::from_value::<strudel_core::calc::Workbook>(model.clone()) {
            Ok(wb) => {
                install_calc_wb(app, wb);
                true
            }
            Err(_) => false,
        },
        core_collab::KIND_SLIDES => match serde_json::from_value::<strudel_core::slides::Presentation>(model.clone()) {
            Ok(pres) => {
                install_slides_pres(app, pres);
                true
            }
            Err(_) => false,
        },
        _ => false,
    };
    if applied && app.view != View::Home && kind_of(app.view) == Some(kind) {
        app.render();
    }
    applied
}

/// Parse one raw JSON snapshot directly into the model (one piece, no Value tree).
fn apply_model_json_to_app(app: &mut App, kind: &str, text: &str) -> bool {
    match kind {
        core_collab::KIND_WRITER => match serde_json::from_str::<strudel_core::writer::Document>(text) {
            Ok(doc) => {
                install_writer_doc(app, doc);
                true
            }
            Err(_) => false,
        },
        core_collab::KIND_CALC => match serde_json::from_str::<strudel_core::calc::Workbook>(text) {
            Ok(wb) => {
                install_calc_wb(app, wb);
                true
            }
            Err(_) => false,
        },
        core_collab::KIND_SLIDES => match serde_json::from_str::<strudel_core::slides::Presentation>(text) {
            Ok(pres) => {
                install_slides_pres(app, pres);
                true
            }
            Err(_) => false,
        },
        _ => false,
    }
}

fn apply_model(kind: &str, model: &Value, _changes_for_last_sent: Option<&[core_collab::Change]>) -> bool {
    let mut ok = false;
    REMOTE_APPLY.set(true);
    with_app(|app| {
        ok = apply_model_value_to_app(app, kind, model);
    });
    REMOTE_APPLY.set(false);
    ok
}

fn apply_remote_units_to_app(app: &mut App, kind: &str, changes: &[core_collab::Change]) -> bool {
    if changes.is_empty() {
        return false;
    }
    let base_units = units_now(app, kind);
    let new_units = core_collab::apply_units(&base_units, changes);
    let merged = core_collab::join(kind, &new_units);
    REMOTE_APPLY.set(true);
    let ok = apply_model_value_to_app(app, kind, &merged);
    REMOTE_APPLY.set(false);
    if ok {
        modify_state(|st| {
            for c in changes {
                match new_units.get(&c.key) {
                    Some(v) => {
                        st.last_sent.insert(c.key.clone(), v.clone());
                    }
                    None => {
                        st.last_sent.remove(&c.key);
                    }
                }
            }
        });
    }
    ok
}

fn apply_remote_units(kind: &str, changes: &[core_collab::Change]) -> bool {
    let mut ok = false;
    with_app(|app| {
        ok = apply_remote_units_to_app(app, kind, changes);
    });
    ok
}

fn model_json_now(kind: &str) -> Option<String> {
    let mut out = None;
    with_app(|app| {
        out = match kind {
            core_collab::KIND_WRITER => serde_json::to_string(&app.writer.doc).ok(),
            core_collab::KIND_CALC => serde_json::to_string(&app.calc.wb).ok(),
            core_collab::KIND_SLIDES => serde_json::to_string(&app.slides.pres).ok(),
            _ => None,
        };
    });
    out
}

fn send_state_to(app_kind: &str, sid: &str, target: &str, host: &str) {
    let Some(model_json) = model_json_now(app_kind) else { return };
    let ranges = core_collab::text_chunk_ranges(&model_json, CHUNK_BYTES);
    let total_bytes = model_json.len();
    let cur = snapshot_state();
    let peers: Vec<Value> = cur
        .peers
        .iter()
        .map(|(id, p)| json!({"id":id, "abbr":p.abbr, "color":p.color, "cursor":p.cursor}))
        .collect();
    let begin = json!({
        "t":"state_begin", "app":app_kind, "sid":sid, "to":target,
        "from":cur.me_id, "abbr":cur.abbr, "color":cur.color,
        "cursor":current_cursor(app_kind),
        "host": host, "chunks": ranges.len(), "total_bytes": total_bytes, "peers": peers
    });
    send_raw(&begin);
    TRANSFER_GEN.with(|g| g.set(g.get().wrapping_add(1)));
    let still_active = snapshot_state()
        .session
        .as_ref()
        .map(|s| s.id == sid && s.app == app_kind)
        .unwrap_or(false);
    if !still_active {
        return;
    }
    // Post all chunks at once. Timers in a background tab are throttled, which
    // made the transfer needlessly slow; BroadcastChannel delivers the chunks
    // as separate tasks, so the receiver keeps updating its progress display.
    for (idx, (s0, e0)) in ranges.iter().enumerate() {
        let msg = format!("SC|{}|{}|{}|{}", sid, target, idx, &model_json[*s0..*e0]);
        send_text(&msg);
    }
}

fn wanted_load(st: &State, sid: &str, app: &str) -> (bool, bool) {
    let pending_resume_match = st
        .pending_resume
        .as_ref()
        .map(|(s, a, _)| s == sid && a == app)
        .unwrap_or(false);
    let wanted = st
        .pending_join
        .as_ref()
        .map(|(s, a)| s == sid && a == app)
        .unwrap_or(false)
        || pending_resume_match
        || st.session.as_ref().map(|s| s.id == sid && s.app == app).unwrap_or(false);
    (wanted, pending_resume_match)
}

fn arm_stall_timeout(sid: &str, app: &str, is_resume: bool) {
    let sid = sid.to_string();
    let app = app.to_string();
    let gen = STALL_GEN.with(|g| {
        let n = g.get().wrapping_add(1);
        g.set(n);
        n
    });
    let cb = Closure::once_into_js(move || {
        if STALL_GEN.with(|g| g.get()) != gen {
            return;
        }
        let load = PENDING_LOAD.with(|p| {
            let mut b = p.try_borrow_mut().ok()?;
            let same = b.as_ref().map(|l| l.sid == sid && l.app == app).unwrap_or(false);
            if same { b.take() } else { None }
        });
        if let Some(load) = load {
            fail_pending_load(load);
        } else {
            let _ = is_resume;
        }
    });
    let _ = dom::win().set_timeout_with_callback_and_timeout_and_arguments_0(cb.unchecked_ref(), LOAD_STALL_MS as i32);
}

fn begin_pending_state(load: PendingLoad) {
    let kind = load.app.clone();
    let sid = load.sid.clone();
    let is_resume = load.is_resume;
    PENDING_LOAD.with(|p| {
        if let Ok(mut b) = p.try_borrow_mut() {
            *b = Some(load);
        }
    });
    PENDING_GEN.with(|g| g.set(g.get().wrapping_add(1)));
    LOAD_GEN.with(|g| g.set(g.get().wrapping_add(1)));
    modify_state(|s| {
        s.loading = true;
        s.load_percent = 0;
        s.join_error = None;
    });
    with_app(|app| {
        if app.collab_open {
            crate::render_modal(app);
        }
    });
    refresh_titlebar_for(&kind);
    arm_stall_timeout(&sid, &kind, is_resume);
}

fn fail_pending_load(load: PendingLoad) {
    PENDING_LOAD.with(|p| { let _ = p.try_borrow_mut().map(|mut b| b.take()); });
    FINISH_LOAD.with(|p| { let _ = p.try_borrow_mut().map(|mut b| b.take()); });
    STALL_GEN.with(|g| g.set(g.get().wrapping_add(1)));
    LOAD_GEN.with(|g| g.set(g.get().wrapping_add(1)));
    let app_kind = load.app.clone();
    if load.is_resume {
        modify_state(|s| {
            s.session = None;
            s.peers.clear();
            s.loading = false;
            s.load_percent = 0;
            s.pending_resume = None;
            s.last_sent.clear();
            s.ended = Some((load.sid.clone(), load.app.clone()));
        });
        clear_resume();
        clear_undo_stacks();
        with_app(|app| {
            reset_native_undo_inner(app, &app_kind);
            app.render();
        });
        dom::toast(&i18n::tr("Sitzung beendet"));
    } else {
        modify_state(|s| {
            s.loading = false;
            s.load_percent = 0;
            s.pending_join = None;
            s.join_error = Some(i18n::tr("Sitzung nicht gefunden. Bitte Code prüfen."));
        });
        with_app(|app| {
            if app.collab_open {
                crate::render_modal(app);
            } else {
                app.render();
            }
        });
    }
}

fn schedule_parse_pending_load() {
    let gen = LOAD_GEN.with(|g| {
        let n = g.get().wrapping_add(1);
        g.set(n);
        n
    });
    STALL_GEN.with(|g| g.set(g.get().wrapping_add(1)));
    let cb = Closure::once_into_js(move || {
        if LOAD_GEN.with(|g| g.get()) == gen {
            parse_pending_load();
        }
    });
    let _ = dom::win().set_timeout_with_callback_and_timeout_and_arguments_0(cb.unchecked_ref(), 30);
}

fn schedule_finish_pending_load() {
    let gen = LOAD_GEN.with(|g| {
        let n = g.get().wrapping_add(1);
        g.set(n);
        n
    });
    let cb = Closure::once_into_js(move || {
        if LOAD_GEN.with(|g| g.get()) == gen {
            finish_pending_load();
        }
    });
    let _ = dom::win().set_timeout_with_callback_and_timeout_and_arguments_0(cb.unchecked_ref(), 25);
}

fn parse_pending_load() {
    let Some(load) = PENDING_LOAD.with(|p| p.try_borrow_mut().ok().and_then(|mut b| b.take())) else { return };
    let app_kind = load.app.clone();
    let model_json = load.chunks.concat();
    let mut ok = false;
    with_app(|app| {
        REMOTE_APPLY.set(true);
        ok = apply_model_json_to_app(app, &app_kind, &model_json);
        REMOTE_APPLY.set(false);
    });
    if !ok {
        fail_pending_load(load);
        return;
    }
    modify_state(|s| {
        s.session = Some(SessionInfo {
            id: load.sid.clone(),
            app: app_kind.clone(),
            host: load.host.clone(),
        });
        s.peers.clear();
        if load.from != s.me_id {
            s.peers.insert(load.from.clone(), load.host_info.clone());
        }
        for pv in load.peer_list.iter().take(MAX_PEER_LIST) {
            if let Some(id) = pv.get("id").and_then(|x| x.as_str()) {
                if id == s.me_id {
                    continue;
                }
                insert_peer(s, id, peer_from_msg(pv));
            }
        }
        s.pending_join = None;
        s.pending_resume = None;
        s.join_error = None;
        s.ended = None;
        s.last_cursor = None;
        s.my_role = load.role.clone();
        s.loading = true;
        s.load_percent = 96;
    });
    update_progress_ui(&app_kind, 96);
    FINISH_LOAD.with(|f| {
        if let Ok(mut b) = f.try_borrow_mut() {
            *b = Some(load);
        }
    });
    schedule_finish_pending_load();
}

fn finish_pending_load() {
    let Some(load) = FINISH_LOAD.with(|p| p.try_borrow_mut().ok().and_then(|mut b| b.take())) else { return };
    let app_kind = load.app.clone();
    clear_undo_stacks();
    with_app(|app| {
        app.collab_open = false;
        reset_native_undo_inner(app, &app_kind);
        REMOTE_APPLY.set(true);
        if app.view == View::Home || kind_of(app.view) != Some(app_kind.as_str()) {
            if app.view != View::Home {
                app.render();
            }
        } else {
            app.render();
        }
        REMOTE_APPLY.set(false);
    });
    let mut units = core_collab::Units::new();
    with_app(|app| {
        units = units_now(app, &app_kind);
    });
    modify_state(|s| {
        s.last_sent = units;
        s.loading = false;
        s.load_percent = 100;
        s.last_cursor = None;
    });
    save_resume(&app_kind, &load.sid, &load.role, false);
    start_heartbeat_loop();
    send_presence_now();
    refresh_titlebar_only(&app_kind);
    schedule_cursor_overlay(&app_kind, 60);
}

// ---------------------------------------------------------------------------
// Heartbeat (presence liveness)
// ---------------------------------------------------------------------------

fn schedule_hb_tick(gen: u32, delay: u32) {
    let cb = Closure::once_into_js(move || {
        if HB_GEN.with(|g| g.get()) == gen {
            hb_tick(gen);
        }
    });
    let _ = dom::win().set_timeout_with_callback_and_timeout_and_arguments_0(cb.unchecked_ref(), delay as i32);
}

fn hb_tick(gen: u32) {
    let st = snapshot_state();
    let Some(sess) = st.session else { return };
    if st.loading || st.pending_resume.is_some() {
        schedule_hb_tick(gen, 500);
        return;
    }
    let now = now_ms_u64();
    if core_collab::heartbeat_due(HB_LAST.get(), now, core_collab::HEARTBEAT_INTERVAL_MS) {
        HB_LAST.set(now);
        let cursor = current_cursor(&sess.app);
        let msg = json!({
            "t":"beat", "app":sess.app, "sid":sess.id,
            "from":st.me_id, "abbr":st.abbr, "color":st.color, "cursor":cursor
        });
        send_raw(&msg);
    }
    expire_stale_peers(&sess.app, &sess.id);
    schedule_hb_tick(gen, 1000);
}

fn start_heartbeat_loop() {
    let gen = HB_GEN.with(|g| {
        let n = g.get().wrapping_add(1);
        g.set(n);
        n
    });
    HB_LAST.set(now_ms_u64().saturating_sub(core_collab::HEARTBEAT_INTERVAL_MS));
    schedule_hb_tick(gen, 20);
}

fn stop_heartbeat_loop() {
    HB_GEN.with(|g| g.set(g.get().wrapping_add(1)));
}

fn refresh_presence_ui(kind: &str) {
    refresh_titlebar_for(kind);
    with_app(|app| {
        if app.collab_open && kind_of(app.view) == Some(kind) {
            crate::render_modal(app);
        }
    });
}

fn expire_stale_peers(kind: &str, sid: &str) {
    let st = snapshot_state();
    let Some(sess) = st.session.as_ref() else { return };
    if sess.app != kind || sess.id != sid {
        return;
    }
    let seen: BTreeMap<String, u64> = st.peers.iter().map(|(k, p)| (k.clone(), p.last_seen)).collect();
    let stale = core_collab::stale_peers(&seen, now_ms_u64(), core_collab::HEARTBEAT_TIMEOUT_MS);
    if stale.is_empty() {
        return;
    }
    modify_state(|s| {
        for id in &stale {
            s.peers.remove(id);
        }
    });
    refresh_presence_ui(kind);
}

// ---------------------------------------------------------------------------
// Incoming messages
// ---------------------------------------------------------------------------

/// Peer labels are short plain text; drop control characters and clip.
fn clean_abbr(raw: Option<&str>) -> String {
    let s: String = raw.unwrap_or("??").chars().filter(|c| !c.is_control()).take(8).collect();
    let trimmed = s.trim();
    if trimmed.is_empty() { "??".to_string() } else { trimmed.to_string() }
}

/// Peer colors reach inline styles and CSSOM, so accept only hex colors.
fn clean_peer_color(raw: Option<&str>) -> String {
    raw.and_then(strudel_core::safety::hex_color)
        .unwrap_or_else(|| DEFAULT_COLOR.to_string())
}

/// Keep only the cursor fields the overlay understands, as bounded integers.
fn clean_cursor(raw: Option<&Value>) -> Value {
    let Some(obj) = raw.and_then(|v| v.as_object()) else { return Value::Null };
    let Some(app) = obj.get("app").and_then(|v| v.as_str()) else { return Value::Null };
    let keys: &[(&str, u64)] = match app {
        "writer" => &[("p", 1_000_000), ("o", 10_000_000)],
        "calc" => &[("row", 1_000_000), ("col", 100_000), ("sheet", 100_000)],
        "slides" => &[("slide", 100_000), ("object", 1_000_000_000)],
        _ => return Value::Null,
    };
    let mut out = serde_json::Map::new();
    out.insert("app".to_string(), Value::String(app.to_string()));
    for (k, max) in keys {
        if let Some(n) = obj.get(*k).and_then(|v| v.as_u64()) {
            out.insert((*k).to_string(), Value::from(n.min(*max)));
        }
    }
    Value::Object(out)
}

fn peer_from_msg(v: &Value) -> PeerInfo {
    PeerInfo {
        abbr: clean_abbr(v.get("abbr").and_then(|x| x.as_str())),
        color: clean_peer_color(v.get("color").and_then(|x| x.as_str())),
        cursor: clean_cursor(v.get("cursor")),
        last_seen: now_ms_u64(),
    }
}

/// Add or update a peer without letting message floods grow the map.
fn insert_peer(s: &mut State, id: &str, info: PeerInfo) {
    if s.peers.contains_key(id) {
        s.peers.insert(id.to_string(), info);
    } else if s.peers.len() < MAX_PEERS {
        s.peers.insert(id.to_string(), info);
    }
}

fn on_text_message(text: &str) {
    if text.starts_with("SC|") {
        on_chunk_message(text);
    } else {
        on_message(text);
    }
}

fn on_chunk_message(text: &str) {
    let mut it = text.splitn(5, '|');
    if it.next() != Some("SC") {
        return;
    }
    let sid = it.next().unwrap_or("").to_string();
    let to = it.next().unwrap_or("");
    let idx: usize = it.next().and_then(|x| x.parse().ok()).unwrap_or(usize::MAX);
    let data = it.next().unwrap_or("");
    if data.len() > CHUNK_BYTES {
        return;
    }
    let st = snapshot_state();
    if to != st.me_id {
        return;
    }
    let info = PENDING_LOAD.with(|p| {
        let mut b = p.try_borrow_mut().ok()?;
        let load = b.as_mut()?;
        if load.sid != sid || idx >= load.chunk_count || load.received[idx] {
            return None;
        }
        if load.received_bytes.saturating_add(data.len()) > load.total_bytes {
            return None;
        }
        load.chunks[idx] = data.to_string();
        load.received[idx] = true;
        load.received_chunks += 1;
        load.received_bytes += data.len();
        let total = load.total_bytes.max(1);
        let pct = core_collab::progress_percent(load.received_bytes, total).min(95);
        let done = load.received_chunks >= load.chunk_count;
        Some((load.app.clone(), pct, done))
    });
    let Some((app, pct, done)) = info else { return };
    update_progress_ui(&app, pct);
    if done {
        schedule_parse_pending_load();
    }
}

fn on_message(text: &str) {
    if text.len() > MAX_INBOUND_MESSAGE_BYTES {
        return;
    }
    let Ok(v) = serde_json::from_str::<Value>(text) else { return };
    let t = v.get("t").and_then(|x| x.as_str()).unwrap_or("");
    let app = v.get("app").and_then(|x| x.as_str()).unwrap_or("").to_string();
    let sid = v.get("sid").and_then(|x| x.as_str()).unwrap_or("").to_string();
    let from = v.get("from").and_then(|x| x.as_str()).unwrap_or("").to_string();
    let st = snapshot_state();
    if from.is_empty() || from == st.me_id {
        return;
    }
    match t {
        "hello" => {
            // One deterministic active window answers discovery.
            if let Some(sess) = st.session.as_ref() {
                if sess.app == app && !st.loading && st.pending_resume.is_none() {
                    let min = st.peers.keys().chain(std::iter::once(&st.me_id)).min();
                    if min == Some(&st.me_id) {
                        send_offer();
                    }
                }
            }
        }
        "offer" => {
            if !core_collab::valid_app(&app) || !core_collab::valid_sid(&sid) {
                return;
            }
            let info = peer_from_msg(&v);
            let still_offer = st.session.is_none() || st.session.as_ref().map(|s| s.id != sid).unwrap_or(true);
            if still_offer && (st.offers.contains_key(&sid) || st.offers.len() < MAX_OFFERS) {
                modify_state(|s| {
                    s.offers.insert(sid.clone(), (app.clone(), from.clone(), info));
                });
                // Refresh the offer slot without replacing the code input.
                if let Some(slot) = dom::el_by_id::<HtmlElement>("collab-offer-slot") {
                    let kind = current_kind().unwrap_or("");
                    let cur = snapshot_state();
                    let mut html = String::new();
                    for (sid2, (app2, _host, info2)) in &cur.offers {
                        if app2 != kind {
                            continue;
                        }
                        let label = strudel_core::i18n::format_template(i18n::current(), "Sitzung {} beitreten", &[sid2]);
                        html.push_str(&format!(
                            "<button class=\"btn keep-focus collab-offer\" data-action=\"collab:join-offer:{sid}\"><span class=\"collab-dot\" style=\"background:{color}\"></span>{label}</button>",
                            sid = esc(sid2), color = esc(&info2.color), label = esc(&label)
                        ));
                    }
                    slot.set_inner_html(&html);
                }
            }
        }
        "join" => {
            let Some(sess) = st.session.clone() else { return };
            if sess.app != app || sess.id != sid || st.loading || st.pending_resume.is_some() {
                return;
            }
            if !st.peers.contains_key(&from) && st.peers.len() >= MAX_PEERS {
                return;
            }
            let responder = st.peers.keys().chain(std::iter::once(&st.me_id)).min() == Some(&st.me_id);
            let info = peer_from_msg(&v);
            modify_state(|s| {
                insert_peer(s, &from, info);
            });
            if responder {
                let host = if sess.host.is_empty() { st.me_id.clone() } else { sess.host.clone() };
                send_state_to(&sess.app, &sess.id, &from, &host);
            }
            refresh_after_session_change(&sess.app);
        }
        "resume" => {
            let Some(sess) = st.session.clone() else { return };
            if sess.app != app || sess.id != sid || st.loading || st.pending_resume.is_some() {
                return;
            }
            let responder = st
                .peers
                .keys()
                .filter(|k| k.as_str() != from)
                .chain(std::iter::once(&st.me_id))
                .min()
                == Some(&st.me_id);
            let is_host_role = v.get("role").and_then(|x| x.as_str()) == Some("host");
            if !st.peers.contains_key(&from) && st.peers.len() >= MAX_PEERS && !is_host_role {
                return;
            }
            let info = peer_from_msg(&v);
            modify_state(|s| {
                // Host nach Neuladen: alte Kennung ersetzen, damit kein Geist im Peer-Liste bleibt.
                if is_host_role {
                    let old_host = s.session.as_ref().map(|c| c.host.clone()).unwrap_or_default();
                    if old_host != from {
                        s.peers.remove(&old_host);
                    }
                    if let Some(cur) = s.session.as_mut() {
                        cur.host = from.clone();
                    }
                } else if !s.peers.contains_key(&sess.host) {
                    if let Some(cur) = s.session.as_mut() {
                        cur.host = from.clone();
                    }
                }
                insert_peer(s, &from, info);
            });
            if responder {
                let host = snapshot_state().session.map(|s| s.host).unwrap_or_else(|| st.me_id.clone());
                send_state_to(&sess.app, &sess.id, &from, &host);
            }
            refresh_titlebar_for(&sess.app);
        }
        "state_begin" => {
            let to = v.get("to").and_then(|x| x.as_str()).unwrap_or("");
            if to != st.me_id || !core_collab::valid_app(&app) || !core_collab::valid_sid(&sid) {
                return;
            }
            let (wanted, pending_resume_match) = wanted_load(&st, &sid, &app);
            if !wanted {
                return;
            }
            let chunks_n_u64 = v.get("chunks").and_then(|x| x.as_u64()).unwrap_or(0);
            let total_bytes_u64 = v.get("total_bytes").and_then(|x| x.as_u64()).unwrap_or(0);
            if total_bytes_u64 == 0 || total_bytes_u64 > strudel_core::MAX_FILE_BYTES as u64 {
                return;
            }
            let max_chunks = ((total_bytes_u64 + CHUNK_BYTES as u64 - 1) / CHUNK_BYTES as u64 + 1).min(64);
            if chunks_n_u64 == 0 || chunks_n_u64 > max_chunks {
                return;
            }
            let chunks_n = chunks_n_u64 as usize;
            let total_bytes = total_bytes_u64 as usize;
            let host_info = peer_from_msg(&v);
            let peer_list: Vec<Value> = v
                .get("peers")
                .and_then(|x| x.as_array())
                .map(|a| a.iter().take(MAX_PEER_LIST).cloned().collect())
                .unwrap_or_default();
            let host = v
                .get("host")
                .and_then(|x| x.as_str())
                .filter(|x| !x.is_empty())
                .unwrap_or(&from)
                .to_string();
            let responder = if from.is_empty() { host.clone() } else { from.clone() };
            let role = st
                .pending_resume
                .as_ref()
                .map(|(_, _, r)| r.clone())
                .unwrap_or_else(|| "guest".to_string());
            begin_pending_state(PendingLoad {
                sid: sid.clone(),
                app: app.clone(),
                host,
                from: responder,
                host_info,
                peer_list,
                role,
                is_resume: pending_resume_match,
                total_bytes: total_bytes.max(1),
                chunk_count: chunks_n,
                chunks: vec![String::new(); chunks_n],
                received: vec![false; chunks_n],
                received_chunks: 0,
                received_bytes: 0,
            });
        }
        "state" => {
            // Fallback for a complete snapshot in one message (older sender).
            let to = v.get("to").and_then(|x| x.as_str()).unwrap_or("");
            if to != st.me_id || !core_collab::valid_app(&app) || !core_collab::valid_sid(&sid) {
                return;
            }
            let (wanted, pending_resume_match) = wanted_load(&st, &sid, &app);
            if !wanted {
                return;
            }
            let Some(model_json) = v
                .get("model_json")
                .and_then(|x| x.as_str())
                .map(|x| x.to_string())
                .or_else(|| v.get("model").map(|m| m.to_string()))
            else {
                return;
            };
            let host_info = peer_from_msg(&v);
            let peer_list: Vec<Value> = v
                .get("peers")
                .and_then(|x| x.as_array())
                .map(|a| a.iter().take(MAX_PEER_LIST).cloned().collect())
                .unwrap_or_default();
            let host = v
                .get("host")
                .and_then(|x| x.as_str())
                .filter(|x| !x.is_empty())
                .unwrap_or(&from)
                .to_string();
            let responder = if from.is_empty() { host.clone() } else { from.clone() };
            let role = st
                .pending_resume
                .as_ref()
                .map(|(_, _, r)| r.clone())
                .unwrap_or_else(|| "guest".to_string());
            if model_json.len() > MAX_INBOUND_MESSAGE_BYTES {
                return;
            }
            let len = model_json.len().max(1);
            begin_pending_state(PendingLoad {
                sid: sid.clone(),
                app: app.clone(),
                host,
                from: responder,
                host_info,
                peer_list,
                role,
                is_resume: pending_resume_match,
                total_bytes: len,
                chunk_count: 1,
                chunks: vec![model_json],
                received: vec![true],
                received_chunks: 1,
                received_bytes: len,
            });
            update_progress_ui(&app, 95);
            schedule_parse_pending_load();
        }
        "patch" => {
            let Some(sess) = st.session.clone() else { return };
            if sess.app != app || sess.id != sid {
                return;
            }
            let Ok(changes) = serde_json::from_value::<Vec<core_collab::Change>>(v.get("changes").cloned().unwrap_or(Value::Null)) else {
                return;
            };
            // Track sender presence with the patch as well.
            let info = peer_from_msg(&v);
            if info.cursor.is_null() {
                modify_state(|s| {
                    if let Some(p) = s.peers.get_mut(&from) {
                        p.abbr = info.abbr.clone();
                        p.color = info.color.clone();
                        p.last_seen = info.last_seen;
                    }
                });
            } else if st.peers.contains_key(&from) || st.peers.len() < MAX_PEERS {
                modify_state(|s| {
                    insert_peer(s, &from, info);
                });
            }
            let ok = apply_remote_units(&app, &changes);
            if ok {
                refresh_titlebar_for(&app);
            }
        }
        "beat" => {
            let Some(sess) = st.session.clone() else { return };
            if sess.app != app || sess.id != sid || st.loading || st.pending_resume.is_some() {
                return;
            }
            if !st.peers.contains_key(&from) && st.peers.len() >= MAX_PEERS {
                return;
            }
            let info = peer_from_msg(&v);
            let was_new = !st.peers.contains_key(&from);
            let old_cursor = st.peers.get(&from).map(|p| p.cursor.to_string());
            let cursor_changed = old_cursor.as_deref() != Some(info.cursor.to_string().as_str());
            let now = now_ms_u64();
            modify_state(|s| {
                if let Some(p) = s.peers.get_mut(&from) {
                    p.abbr = info.abbr.clone();
                    p.color = info.color.clone();
                    p.cursor = info.cursor.clone();
                    p.last_seen = now;
                } else {
                    insert_peer(s, &from, info);
                }
            });
            if was_new {
                send_presence_now();
            }
            if was_new || cursor_changed {
                refresh_presence_ui(&app);
            }
        }
        "presence" => {
            let Some(sess) = st.session.clone() else { return };
            if sess.app != app || sess.id != sid {
                return;
            }
            if !st.peers.contains_key(&from) && st.peers.len() >= MAX_PEERS {
                return;
            }
            let info = peer_from_msg(&v);
            let changed = st.peers.get(&from).map(|p| p.abbr.clone()) != Some(info.abbr.clone())
                || st.peers.get(&from).map(|p| p.cursor.clone()) != Some(info.cursor.clone());
            modify_state(|s| {
                if let Some(p) = s.peers.get_mut(&from) {
                    p.abbr = info.abbr.clone();
                    p.color = info.color.clone();
                    p.cursor = info.cursor.clone();
                    p.last_seen = info.last_seen;
                } else {
                    insert_peer(s, &from, info);
                }
            });
            if changed {
                refresh_presence_ui(&app);
            }
        }
        "leave" => {
            let Some(sess) = st.session.clone() else { return };
            if sess.app != app || sess.id != sid {
                return;
            }
            modify_state(|s| {
                s.peers.remove(&from);
            });
            let still_has_peers = !snapshot_state().peers.is_empty();
            if !still_has_peers {
                // Kurze Gnadenfrist: ein Neuladen (F5) schickt sofort "resume".
                let gen = LEAVE_GEN.with(|g| {
                    let n = g.get().wrapping_add(1);
                    g.set(n);
                    n
                });
                let grace_app = sess.app.clone();
                let grace_sid = sess.id.clone();
                let cb = Closure::once_into_js(move || {
                    if LEAVE_GEN.with(|g| g.get()) != gen {
                        return;
                    }
                    let cur = snapshot_state();
                    let same = cur
                        .session
                        .as_ref()
                        .map(|s| s.id == grace_sid && s.app == grace_app)
                        .unwrap_or(false);
                    if same && cur.peers.is_empty() && !cur.loading && cur.pending_resume.is_none() {
                        leave_msg_from_remote();
                        refresh_after_session_change(&grace_app);
                    }
                });
                let _ = dom::win().set_timeout_with_callback_and_timeout_and_arguments_0(cb.unchecked_ref(), 520);
            } else {
                refresh_titlebar_for(&app);
            }
        }
        "end" => {
            let Some(sess) = st.session.clone() else { return };
            if sess.app != app || sess.id != sid {
                return;
            }
            leave_msg_from_remote();
            refresh_after_session_change(&sess.app);
        }
        _ => {}
    }
}

// ---------------------------------------------------------------------------
// User actions
// ---------------------------------------------------------------------------

fn start_session(app: &mut App) {
    let Some(kind) = kind_of(app.view) else { return };
    ensure_channel();
    let units = units_now(app, kind);
    let code = loop {
        let c = rand_chars(4);
        let st = snapshot_state();
        if st.session.as_ref().map(|s| s.id != c).unwrap_or(true) {
            break c;
        }
    };
    let me_id = snapshot_state().me_id;
    modify_state(|s| {
        s.session = Some(SessionInfo { id: code.clone(), app: kind.to_string(), host: me_id });
        s.peers.clear();
        s.offers.clear();
        s.ended = None;
        s.join_error = None;
        s.pending_join = None;
        s.pending_resume = None;
        s.loading = false;
        s.load_percent = 0;
        s.my_role = "host".to_string();
        s.last_sent = units;
        s.last_cursor = None;
    });
    clear_undo_stacks();
    reset_native_undo_inner(app, kind);
    save_resume(kind, &code, "host", false);
    send_offer();
    send_presence_now();
    start_heartbeat_loop();
    app.render();
}

fn join_with_code(app: &mut App, raw: &str) {
    let Some(kind) = kind_of(app.view) else { return };
    let code = raw.trim().to_ascii_uppercase();
    if code.is_empty() {
        modify_state(|s| s.join_error = Some(i18n::tr("Bitte einen Sitzungscode eingeben.")));
        crate::render_modal(app);
        return;
    }
    ensure_channel();
    modify_state(|s| {
        s.pending_join = Some((code.clone(), kind.to_string()));
        s.join_error = None;
        s.ended = None;
        s.load_percent = 0;
    });
    let st = snapshot_state();
    let mut msg = me_info(&st);
    msg["t"] = json!("join");
    msg["app"] = json!(kind);
    msg["sid"] = json!(code);
    send_raw(&msg);
    crate::render_modal(app);
    let gen = PENDING_GEN.with(|g| {
        let n = g.get().wrapping_add(1);
        g.set(n);
        n
    });
    let fail_code = code.clone();
    let cb = Closure::once_into_js(move || {
        if PENDING_GEN.with(|g| g.get()) != gen {
            return;
        }
        let still = snapshot_state().pending_join.map(|(c, _)| c == fail_code).unwrap_or(false);
        if still {
            modify_state(|s| {
                s.pending_join = None;
                s.join_error = Some(i18n::tr("Sitzung nicht gefunden. Bitte Code prüfen."));
            });
            with_app(|a| {
                if a.collab_open {
                    crate::render_modal(a);
                }
            });
        }
    });
    // Grosse Arbeitsmappen brauchen beim Snapshot ueber BroadcastChannel
    // etwas laenger; erst nach 6 s gilt eine Sitzung als nicht gefunden.
    let _ = dom::win().set_timeout_with_callback_and_timeout_and_arguments_0(cb.unchecked_ref(), 6000);
}

pub fn action(app: &mut App, rest: &str) {
    let sub = rest.strip_prefix("collab:").unwrap_or(rest);
    match sub {
        "open" => {
            app.collab_open = true;
            if let Some(kind) = kind_of(app.view) {
                send_hello(kind);
            }
            crate::render_modal(app);
        }
        "close" => {
            app.collab_open = false;
            crate::render_modal(app);
        }
        "toggle" => {
            let active = snapshot_state().session.is_some();
            if active {
                app.collab_open = false;
                if let Some(k) = kind_of(app.view) {
                    reset_native_undo_inner(app, k);
                }
                end_locally_by_user();
                app.render();
            } else {
                start_session(app);
                crate::render_modal(app);
            }
        }
        "leave" => {
            app.collab_open = false;
            if let Some(k) = kind_of(app.view) {
                reset_native_undo_inner(app, k);
            }
            end_locally_by_user();
            app.render();
        }
        "join" => {
            let code = dom::input_value("collab-code");
            join_with_code(app, &code);
        }
        _ => {
            if let Some(sid) = sub.strip_prefix("join-offer:") {
                join_with_code(app, sid);
            }
        }
    }
}
