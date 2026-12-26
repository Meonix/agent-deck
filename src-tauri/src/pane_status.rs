use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;
use serde_json::Value;

use crate::dialog_watch::DIALOG_GONE_MS;
#[cfg(test)]
use crate::dialog_watch::CONFIRM_MS;
use crate::dialog_watch::DialogWatch;
use crate::pane_screen::PaneScreen;
use crate::panel::{PanelArea, PanelKey, PanelRefusal, PanelTop, holds_tab_key, panel_keys, shows_asking_box};
use crate::permission::PermissionDesk;
use crate::pane_screen::InputBox;
use crate::prompt_gate::{REQUEST_WINDOW_MS, Readiness, Refusal, Session, gate, hook_may_open_dialog, readiness};
use crate::status::{HookSignal, Signal, State, StatusChange, StatusMachine, signal_of};
use crate::trust_accept::TrustWatch;

/// How long after an Esc the input box coming back means the turn stopped.
pub const STOP_WATCH_MS: u64 = 3000;
/// How long the box must stay back: one redraw can arrive in pieces.
pub const STOP_SETTLE_MS: u64 = 150;
/// How long a key may take to show in the panel's text.
pub const PANEL_KEY_SETTLE_MS: u64 = 1000;
const PASTE_START: &[u8] = b"\x1b[200~";
const PASTE_END: &[u8] = b"\x1b[201~";
const ESC: &[u8] = b"\x1b";
const CTRL_C: &[u8] = b"\x03";

/// Where a pane's keys go.
pub trait Keys: Send + Sync {
    fn write(&self, bytes: &[u8]) -> std::io::Result<()>;
}

/// The pane's message stream: status changes and, last, `{"exited": code}`.
pub trait StatusOut: Send + Sync {
    fn send_json(&self, json: String);
}

/// One pane's state machine, fed by its hook events, its screen and its process exit.
///
/// It is the pane's single ordered writer: every message is sent while its own
/// (leaf) lock is held, so a status can never overtake or follow the exit.
pub struct StatusTracker {
    inner: Mutex<Tracked>,
    workspace: PathBuf,
    out: Box<dyn StatusOut>,
}

struct Tracked {
    machine: StatusMachine,
    screen: PaneScreen,
    dialogs: DialogWatch,
    /// A hook request or the exit has reached this pane (D5).
    tracked: bool,
    /// `{"exited"}` has been sent; later hooks are dropped.
    finished: bool,
    /// The user closed the pane: hooks are dropped and the exit sends no status (D4).
    closed: bool,
    /// When the last hook came that may open a dialog (SRS-FR-203).
    request_at: Option<u64>,
    /// An interrupt from the Composer is in progress (SRS-FR-205).
    interrupting: bool,
    /// Output came after that interrupt's Esc, so the screen shows Claude Code's answer to it.
    esc_answered: bool,
    /// The readiness the window was told last.
    input_sent: Option<Readiness>,
    /// Until when an Esc typed in Term may have stopped the turn.
    stop_watch: Option<u64>,
    /// Since when the input box is back during that watch.
    stop_back_at: Option<u64>,
    /// The pane's hook requests, told when their dialog leaves the screen and when the pane ends.
    desk: Option<Arc<PermissionDesk>>,
    /// The command panel the window was told last (SRS-FR-221).
    panel_sent: Option<Option<String>>,
    /// The prompt suggestion the window was told last (SRS-FR-210).
    suggestion_sent: Option<Option<String>>,
    /// The input box has shown once; before that a box on screen belongs to the start of Claude Code.
    bar_seen: bool,
    panel_key: Option<SentPanelKey>,
    panel_top: PanelTop,
    /// Set by an Esc to the panel until the next output: the screen may still show a panel that is gone.
    panel_closing: bool,
    /// When a panel above a live input box was last sent its Esc.
    panel_closed_at: Option<u64>,
    /// Answers the folder trust box at the start, through the pane's keys (SRS-FR-197).
    trust: Option<(TrustWatch, Box<dyn Keys>)>,
    /// When the look-again already asked for by the trust watch comes.
    trust_due: Option<u64>,
}

/// The last key written while a panel showed, and the panel as it was then.
struct SentPanelKey {
    shown: String,
    at: u64,
    enter: bool,
}

impl Tracked {
    fn silent(&self) -> bool {
        self.finished || self.closed
    }

    fn step_trust(&mut self, now: u64) -> Option<u64> {
        let (watch, keys) = self.trust.as_mut()?;
        let step = watch.step(&self.screen.text(), now);
        let failed = step.key.and_then(|key| keys.write(key).err()).map(|_| watch.write_failed());
        if let Some(note) = step.note.or(failed) {
            crate::diag::warn("trust", &note);
        }
        if watch.done() {
            self.trust = None;
            return None;
        }
        let at = now + step.wake_in?;
        match self.trust_due {
            Some(due) if due > now && due <= at => None,
            _ => {
                self.trust_due = Some(at);
                step.wake_in
            }
        }
    }

    fn apply(&mut self, signal: HookSignal, now: u64) -> bool {
        let Tracked { machine, dialogs, .. } = self;
        match signal {
            HookSignal::ApprovalRequested { reason, key } => {
                dialogs.request(reason, key, machine, now);
                false
            }
            HookSignal::ToolDone(key) => dialogs.tool_done(&key, machine, now),
            HookSignal::AgentDone(agent) => dialogs.agent_done(&agent, machine, now),
            HookSignal::Apply(signal) => {
                let mut changed = false;
                match signal {
                    Signal::TurnFinished => changed = dialogs.turn_finished(machine, now),
                    Signal::ErrorOccurred(_) => dialogs.forget(),
                    _ => {}
                }
                machine.apply(signal, now) | changed
            }
        }
    }

    fn look_for_dialog(&mut self, now: u64) -> bool {
        let changed = self.dialogs.look_for_dialog(&self.screen, &mut self.machine, now);
        self.tell_desk();
        changed
    }

    fn look(&mut self, now: u64) -> bool {
        let changed = self.dialogs.look(&self.screen, &mut self.machine, now);
        self.tell_desk();
        changed
    }

    /// SRS-FR-223: a dialog that left was answered in Term, the "No" option included.
    fn tell_desk(&mut self) {
        let Some(desk) = &self.desk else { return };
        if let Some(shown_until) = self.dialogs.take_left() {
            desk.dialog_left(shown_until);
        }
    }

    fn close_desk(&self) {
        if let Some(desk) = &self.desk {
            desk.close();
        }
    }

    /// Ends the turn once the input box has been back for `STOP_SETTLE_MS` after an Esc typed in Term: a turn
    /// stopped before any output fires no Stop hook. Also hands back when to look again.
    fn watch_stop(&mut self, now: u64) -> (bool, Option<u64>) {
        let Some(until) = self.stop_watch else { return (false, None) };
        if now > until || self.machine.current().state != State::Running {
            self.stop_watch = None;
            return (false, None);
        }
        if !self.box_is_back() {
            self.stop_back_at = None;
            return (false, None);
        }
        let back_at = *self.stop_back_at.get_or_insert(now);
        let waited = now.saturating_sub(back_at);
        if waited < STOP_SETTLE_MS {
            return (false, Some(STOP_SETTLE_MS - waited));
        }
        self.stop_watch = None;
        (self.apply(HookSignal::Apply(Signal::TurnFinished), now), None)
    }

    /// Claude Code's input box shows and no turn does.
    fn box_is_back(&self) -> bool {
        self.screen.input_box() != InputBox::Missing && !self.screen.shows_turn()
    }

    /// The facts the gate reads; `now` is given when a prompt is being sent.
    fn session(&self, now: Option<u64>) -> Session {
        Session {
            state: self.machine.current().state,
            input: self.screen.input_box(),
            dialog: self.screen.shows_dialog(),
            request_age_ms: now.and_then(|now| self.request_at.map(|at| now.saturating_sub(at))),
            interrupting: self.interrupting,
        }
    }

    /// The readiness the Composer shows; a fresh request hook only refuses a prompt being sent.
    fn readiness(&self) -> Readiness {
        readiness(&self.session(None))
    }

    fn panel_area(&self) -> PanelArea {
        PanelArea::of(&self.screen.text(), self.screen.cursor_hidden())
    }

    /// The panel on screen, none before the first input box.
    fn panel(&self, area: &PanelArea) -> Option<String> {
        if !self.bar_seen {
            return None;
        }
        area.panel(self.panel_top.rows())
    }

    /// Above a live box the next tab leaves rows of this one in the history.
    fn forget_top_of_tab(&mut self, area: &PanelArea) {
        if area.is_above_bar() {
            let history = self.screen.scrolled_rows();
            self.panel_top.forget(history);
        }
    }
}

impl StatusTracker {
    /// `cols` and `rows` are the size the pane's process starts with.
    pub fn new(
        workspace: PathBuf,
        out: Box<dyn StatusOut>,
        (cols, rows): (u16, u16),
        now: u64,
    ) -> Self {
        StatusTracker {
            inner: Mutex::new(Tracked {
                machine: StatusMachine::new(now),
                screen: PaneScreen::new(cols, rows),
                dialogs: DialogWatch::default(),
                tracked: false,
                finished: false,
                closed: false,
                request_at: None,
                interrupting: false,
                input_sent: None,
                esc_answered: false,
                stop_watch: None,
                stop_back_at: None,
                desk: None,
                panel_sent: None,
                suggestion_sent: None,
                bar_seen: false,
                panel_key: None,
                panel_top: PanelTop::default(),
                panel_closing: false,
                panel_closed_at: None,
                trust: None,
                trust_due: None,
            }),
            workspace,
            out,
        }
    }

    /// `background`: whether any background task is left after this event (SRS-FR-198).
    pub fn hook(&self, event: &Value, background: bool, now: u64) {
        let signal = signal_of(event, &self.workspace);
        let mut inner = self.inner.lock().unwrap();
        if inner.silent() {
            return;
        }
        let first = !inner.tracked;
        inner.tracked = true;
        if hook_may_open_dialog(event, signal.as_ref()) {
            inner.request_at = Some(now);
        }
        let mut changed = inner.machine.apply(Signal::BackgroundWork(background), now);
        if let Some(signal) = signal {
            changed |= inner.apply(signal, now);
        }
        // Only output and `look_again` end a wait: a hook starts no timer.
        changed |= inner.look_for_dialog(now);
        if changed || first {
            self.send(&inner);
        }
        self.send_input(&mut inner);
    }

    /// Output of the pane's process. Hands back in how many ms to call `look_again`, as no more output may
    /// follow: a dialog left the screen, or the input box came back after an Esc.
    pub fn output(&self, bytes: &[u8], now: u64) -> Option<u64> {
        let mut inner = self.inner.lock().unwrap();
        if inner.silent() {
            return None;
        }
        inner.screen.feed(bytes);
        inner.esc_answered = true;
        inner.panel_closing = false;
        let was_gone = inner.dialogs.leaving();
        let (stopped, settle) = inner.watch_stop(now);
        if inner.look(now) | stopped {
            self.send(&inner);
        }
        self.send_input(&mut inner);
        self.send_panel(&mut inner);
        self.send_suggestion(&mut inner);
        let trust = inner.step_trust(now);
        let dialog = (!was_gone && inner.dialogs.leaving()).then_some(DIALOG_GONE_MS);
        dialog.into_iter().chain(settle).chain(trust).min()
    }

    /// From `now`, the session's trust box is answered through `keys` (SRS-FR-197).
    pub fn watch_trust(&self, keys: Box<dyn Keys>, now: u64) {
        self.inner.lock().unwrap().trust = Some((TrustWatch::new(now), keys));
    }

    /// An Esc typed in Term: while a turn runs it may stop it.
    pub fn esc_typed(&self, now: u64) {
        let mut inner = self.inner.lock().unwrap();
        if !inner.silent() && inner.machine.current().state == State::Running {
            inner.stop_watch = Some(now + STOP_WATCH_MS);
            inner.stop_back_at = None;
        }
    }

    /// Hands back in how many ms to look again while the trust box is being answered.
    pub fn look_again(&self, now: u64) -> Option<u64> {
        let mut inner = self.inner.lock().unwrap();
        if inner.silent() {
            return None;
        }
        let (stopped, _) = inner.watch_stop(now);
        if inner.look(now) | stopped {
            self.send(&inner);
        }
        self.send_input(&mut inner);
        inner.step_trust(now)
    }

    pub fn resize(&self, cols: u16, rows: u16) {
        let mut inner = self.inner.lock().unwrap();
        let changed = inner.screen.size() != (cols, rows);
        inner.screen.resize(cols, rows);
        if changed {
            // Claude Code draws a panel again only as far as the resized screen shows.
            let history = inner.screen.scrolled_rows();
            inner.panel_top.forget(history);
        }
        if !inner.silent() {
            self.send_input(&mut inner);
        }
    }

    /// Sends the final status, if the exit changes it, then `{"exited": code}`.
    pub fn exited(&self, code: Option<i32>, now: u64) {
        let mut inner = self.inner.lock().unwrap();
        if inner.finished {
            return;
        }
        inner.finished = true;
        inner.close_desk();
        if !inner.closed {
            inner.tracked = true;
            if inner.machine.apply(Signal::Exited(code), now) {
                self.send(&inner);
            }
        }
        self.out.send_json(exit_json(code));
    }

    /// The transcript shows the user stopped the turn, which fires no Stop hook.
    pub fn turn_interrupted(&self, now: u64) {
        let mut inner = self.inner.lock().unwrap();
        if inner.silent() {
            return;
        }
        if inner.apply(HookSignal::Apply(Signal::TurnFinished), now) {
            self.send(&inner);
        }
        self.send_input(&mut inner);
    }

    /// Checks `text` against the screen and the hooks and writes it as one paste, under one lock.
    pub fn paste(&self, text: &str, keys: &dyn Keys, now: u64) -> Result<(), Refusal> {
        let inner = self.inner.lock().unwrap();
        if inner.silent() {
            return Err(Refusal::Ended);
        }
        gate(text, &inner.session(Some(now)))?;
        let bytes = if inner.screen.bracketed_paste() {
            [PASTE_START, text.as_bytes(), PASTE_END].concat()
        } else if text.contains('\n') {
            // Without bracketed paste a line break would submit early.
            return Err(Refusal::Unrecognized);
        } else {
            text.as_bytes().to_vec()
        };
        keys.write(&bytes).map_err(|_| Refusal::Ended)
    }

    /// Claude Code's box holds text: a paste shows there only once Claude Code took all of it in.
    pub fn box_holds_text(&self) -> bool {
        matches!(self.inner.lock().unwrap().screen.input_box(), InputBox::Text(_))
    }

    /// Enter for the paste made at `pasted_at`, unless a dialog showed or was asked for since (SRS-FR-156),
    /// or a stop began (SRS-FR-205).
    pub fn enter(&self, pasted_at: u64, keys: &dyn Keys) -> Result<(), Refusal> {
        let inner = self.inner.lock().unwrap();
        if inner.silent() {
            return Err(Refusal::Ended);
        }
        if inner.interrupting {
            return Err(Refusal::Interrupting);
        }
        if inner.screen.shows_dialog() || inner.request_at.is_some_and(|at| at >= pasted_at) {
            return Err(Refusal::Approval);
        }
        keys.write(b"\r").map_err(|_| Refusal::Ended)
    }

    /// Esc to a running turn, unless an interrupt is in progress (SRS-FR-205).
    pub fn start_interrupt(&self, keys: &dyn Keys) -> Result<(), Refusal> {
        let mut inner = self.inner.lock().unwrap();
        if inner.silent() {
            return Err(Refusal::Ended);
        }
        if inner.interrupting {
            return Err(Refusal::Interrupting);
        }
        if inner.machine.current().state != State::Running {
            return Err(Refusal::NotRunning);
        }
        keys.write(ESC).map_err(|_| Refusal::Ended)?;
        inner.interrupting = true;
        inner.esc_answered = false;
        self.send_input(&mut inner);
        Ok(())
    }

    /// Claude Code's input box, once no turn shows on a screen drawn after the Esc.
    pub fn box_back(&self) -> Option<InputBox> {
        let inner = self.inner.lock().unwrap();
        (inner.esc_answered && inner.box_is_back()).then(|| inner.screen.input_box())
    }

    /// Ends the interrupt. With the box back the turn is over: Claude Code fires no Stop hook for a turn
    /// stopped before any output. Ctrl+C empties the box of the prompt it put back.
    pub fn finish_interrupt(&self, back: Option<&str>, keys: &dyn Keys, now: u64) {
        let mut inner = self.inner.lock().unwrap();
        inner.interrupting = false;
        if inner.silent() {
            return;
        }
        if let Some(text) = back {
            if inner.apply(HookSignal::Apply(Signal::TurnFinished), now) {
                self.send(&inner);
            }
            let still = inner.box_is_back() && inner.screen.input_box() == InputBox::Text(text.to_string());
            if !text.is_empty() && still {
                let _ = keys.write(CTRL_C);
            }
        }
        self.send_input(&mut inner);
    }

    /// Writes `key` only while a panel shows and no tool dialog is announced. Enter and Space need the panel the
    /// user saw, with every earlier key shown in it. A second Esc would stop a running turn: after one the panel counts
    /// as gone until the next output, and while a turn runs or above a live box, where output never stops, for
    /// `PANEL_KEY_SETTLE_MS`.
    pub fn press_panel(&self, key: &PanelKey, keys: &dyn Keys, now: u64) -> Result<(), PanelRefusal> {
        let mut inner = self.inner.lock().unwrap();
        if inner.silent() {
            return Err(PanelRefusal::NoPanel);
        }
        let closing = inner.panel_closing || inner.panel_closed_at.is_some_and(|at| now.saturating_sub(at) < PANEL_KEY_SETTLE_MS);
        if !inner.bar_seen || closing {
            return Err(PanelRefusal::NoPanel);
        }
        // Checked before the panel, which a box that asks never is.
        if shows_asking_box(&inner.screen.text()) {
            return Err(PanelRefusal::PanelChanged);
        }
        let area = inner.panel_area();
        let Some(shown) = inner.panel(&area) else { return Err(PanelRefusal::NoPanel) };
        let request = inner.desk.as_ref().is_some_and(|desk| desk.current().is_some())
            || inner.request_at.is_some_and(|at| now.saturating_sub(at) < REQUEST_WINDOW_MS);
        let pending = inner.panel_key.as_ref().filter(|sent| sent.shown == shown && now.saturating_sub(sent.at) < PANEL_KEY_SETTLE_MS);
        let refused = match key {
            PanelKey::Enter { seen } | PanelKey::Space { seen } => *seen != shown || pending.is_some(),
            _ => pending.is_some_and(|sent| sent.enter),
        };
        if request || refused {
            return Err(PanelRefusal::PanelChanged);
        }
        keys.write(key.bytes()).map_err(|_| PanelRefusal::Failed)?;
        if matches!(key, PanelKey::Left | PanelKey::Right) {
            inner.forget_top_of_tab(&area);
        }
        inner.panel_key = Some(SentPanelKey { shown, at: now, enter: matches!(key, PanelKey::Enter { .. }) });
        if *key == PanelKey::Close {
            inner.panel_closing = true;
            let running = inner.machine.current().state == State::Running;
            inner.panel_closed_at = (running || area.is_above_bar()).then_some(now);
        }
        Ok(())
    }

    /// Keys typed in Term, so a key from Chat waits for them to show as it waits for its own.
    pub fn keys_typed(&self, data: &[u8], now: u64) {
        let mut inner = self.inner.lock().unwrap();
        if inner.silent() {
            return;
        }
        if !crate::trust_accept::terminal_reply(data) {
            // The user answers the trust box from here on.
            inner.trust = None;
        }
        let tab = holds_tab_key(data);
        if tab || data == ESC {
            let area = inner.panel_area();
            if tab {
                inner.forget_top_of_tab(&area);
            } else if area.is_above_bar() {
                inner.panel_closed_at = Some(now);
            }
        }
        if let Some(Some(shown)) = inner.panel_sent.clone() {
            inner.panel_key = Some(SentPanelKey { shown, at: now, enter: data.contains(&b'\r') });
        }
    }

    pub fn close_by_user(&self) {
        let mut inner = self.inner.lock().unwrap();
        inner.closed = true;
        inner.close_desk();
    }

    pub fn watch_desk(&self, desk: Arc<PermissionDesk>) {
        self.inner.lock().unwrap().desk = Some(desk);
    }

    pub fn desk(&self) -> Option<Arc<PermissionDesk>> {
        self.inner.lock().unwrap().desk.clone()
    }

    fn send_input(&self, inner: &mut Tracked) {
        let now = inner.readiness();
        if inner.input_sent != Some(now) {
            inner.input_sent = Some(now);
            self.out.send_json(input_json(now));
        }
    }

    /// The panel the window shows; a box that asks is never one.
    fn send_panel(&self, inner: &mut Tracked) {
        if !inner.bar_seen && inner.screen.input_box() != InputBox::Missing {
            inner.bar_seen = true;
        }
        let area = inner.panel_area();
        if area.is_cut() {
            let history = inner.screen.scrolled_rows();
            inner.panel_top.follow(history, &area);
        }
        let text = inner.screen.text();
        let now = inner.panel(&area).filter(|_| !shows_asking_box(&text));
        if inner.panel_sent.as_ref() != Some(&now) {
            self.out.send_json(panel_json(now.as_deref()));
            inner.panel_sent = Some(now);
        }
    }

    fn send_suggestion(&self, inner: &mut Tracked) {
        let now = inner.screen.suggestion();
        if inner.suggestion_sent.as_ref() != Some(&now) {
            self.out.send_json(serde_json::json!({ "suggestion": now }).to_string());
            inner.suggestion_sent = Some(now);
        }
    }

    fn send(&self, inner: &Tracked) {
        self.out
            .send_json(status_json(inner.machine.current(), inner.tracked));
    }
}

#[derive(Serialize)]
struct StatusMessage<'a> {
    status: StatusBody<'a>,
}

#[derive(Serialize)]
struct StatusBody<'a> {
    #[serde(flatten)]
    change: &'a StatusChange,
    tracked: bool,
}

fn status_json(change: &StatusChange, tracked: bool) -> String {
    let message = StatusMessage {
        status: StatusBody { change, tracked },
    };
    serde_json::to_string(&message).expect("status serializes")
}

fn input_json(readiness: Readiness) -> String {
    let input = match readiness {
        Readiness::Ready => serde_json::json!({ "ready": true }),
        Readiness::NotReady { reason, side_commands } => {
            serde_json::json!({ "ready": false, "reason": reason, "sideCommands": side_commands })
        }
    };
    serde_json::json!({ "input": input }).to_string()
}

fn panel_json(text: Option<&str>) -> String {
    let panel = text.map(|text| serde_json::json!({ "text": text, "keys": panel_keys(text) }));
    serde_json::json!({ "panel": panel }).to_string()
}

pub fn exit_json(code: Option<i32>) -> String {
    serde_json::json!({ "exited": code }).to_string()
}

pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::status::State;
    use serde_json::json;
    use std::cell::Cell;
    use std::sync::Arc;

    #[derive(Clone, Default)]
    struct Outbox(Arc<Mutex<Vec<String>>>);

    impl StatusOut for Outbox {
        fn send_json(&self, json: String) {
            self.0.lock().unwrap().push(json);
        }
    }

    const PERMISSION: &str =
        " Do you want to proceed?\r\n ❯ 1. Yes\r\n   2. No\r\n\r\n tab to amend · esc to cancel";
    const WORKING: &str = "✢ Choreographing…\r\n\r\n❯\r\n  ⏸ manual mode on · esc to interrupt";

    /// A tracker with a clock, a screen and a count of background tasks the test sets.
    struct Pane {
        t: StatusTracker,
        out: Outbox,
        now: Cell<u64>,
        background: Cell<bool>,
        inputs: std::cell::RefCell<Vec<Value>>,
        panels: std::cell::RefCell<Vec<Value>>,
        suggestions: std::cell::RefCell<Vec<Value>>,
    }

    impl Pane {
        fn new() -> Self {
            let out = Outbox::default();
            Pane {
                t: StatusTracker::new("/work/proj".into(), Box::new(out.clone()), (120, 40), 1000),
                out,
                now: Cell::new(1000),
                background: Cell::new(false),
                inputs: Default::default(),
                panels: Default::default(),
                suggestions: Default::default(),
            }
        }

        /// Running, with nothing left to read.
        fn running() -> Self {
            let p = Pane::new();
            p.prompt();
            p.shows(WORKING);
            p.take();
            p
        }

        /// Waiting on the dialog of agent A, which edits `src/main.rs`.
        fn waiting() -> Self {
            let p = Pane::running();
            p.tool("PermissionRequest", Some("A"), "Edit", edit_main());
            p.shows(PERMISSION);
            assert_eq!(p.states(), ["Needs Approval"]);
            p
        }

        fn hook(&self, event: Value) {
            self.t.hook(&event, self.background.get(), self.now.get());
        }

        fn named(&self, name: &str) {
            self.hook(json!({"hook_event_name": name}));
        }

        fn prompt(&self) {
            self.named("UserPromptSubmit");
        }

        fn tool(&self, name: &str, agent: Option<&str>, tool: &str, input: Value) {
            let mut event =
                json!({"hook_event_name": name, "tool_name": tool, "tool_input": input});
            if let Some(agent) = agent {
                event["agent_id"] = json!(agent);
            }
            self.hook(event);
        }

        fn notification(&self, kind: &str) {
            self.hook(json!({"hook_event_name": "Notification", "notification_type": kind, "message": "Claude needs your permission"}));
        }

        /// Redraws the whole screen; true when the pane wants to be looked at again.
        fn shows(&self, text: &str) -> bool {
            self.t
                .output(format!("\x1b[2J\x1b[H{text}").as_bytes(), self.now.get())
                .is_some()
        }

        fn wait(&self, ms: u64) {
            self.now.set(self.now.get() + ms);
        }

        /// The dialog leaves the screen and stays away.
        fn answered(&self) {
            assert!(self.shows(WORKING));
            self.wait(DIALOG_GONE_MS);
            self.t.look_again(self.now.get());
        }

        /// The status and exit messages; the input and panel messages are kept for `inputs` and `panels`.
        fn take(&self) -> Vec<Value> {
            let sent: Vec<Value> = self.out.0.lock().unwrap().drain(..).map(|s| serde_json::from_str(&s).unwrap()).collect();
            let (inputs, rest): (Vec<Value>, Vec<Value>) = sent.into_iter().partition(|m: &Value| m.get("input").is_some());
            let (panels, rest): (Vec<Value>, Vec<Value>) = rest.into_iter().partition(|m: &Value| m.get("panel").is_some());
            let (suggestions, rest) = rest.into_iter().partition(|m: &Value| m.get("suggestion").is_some());
            self.inputs.borrow_mut().extend::<Vec<Value>>(inputs);
            self.panels.borrow_mut().extend::<Vec<Value>>(panels);
            self.suggestions.borrow_mut().extend::<Vec<Value>>(suggestions);
            rest
        }

        fn suggestions(&self) -> Vec<Value> {
            self.take();
            self.suggestions.borrow_mut().drain(..).map(|m| m["suggestion"].clone()).collect()
        }

        fn panels(&self) -> Vec<Value> {
            self.take();
            self.panels.borrow_mut().drain(..).map(|m| m["panel"].clone()).collect()
        }

        fn inputs(&self) -> Vec<Value> {
            self.take();
            self.inputs.borrow_mut().drain(..).map(|m| m["input"].clone()).collect()
        }

        fn feed(&self, recorded: &[u8]) {
            recorded.chunks(256).for_each(|chunk| {
                self.t.output(chunk, self.now.get());
            });
        }

        fn states(&self) -> Vec<String> {
            self.take()
                .iter()
                .map(|m| m["status"]["state"].as_str().unwrap_or("-").to_string())
                .collect()
        }
    }

    const NOTHING: [&str; 0] = [];

    fn edit_main() -> Value {
        json!({"file_path": "/work/proj/src/main.rs", "old_string": "a", "new_string": "b"})
    }

    #[test]
    fn the_suggestion_is_sent_on_each_change_only() {
        let rule = "─".repeat(120);
        let screen = |input: &str| format!("● Done.\r\n{rule}\r\n{input}\r\n{rule}\r\n  ⏸ manual mode on");
        let p = Pane::new();
        p.shows(&screen("❯ \x1b[2mrun the tests\x1b[0m"));
        assert_eq!(p.suggestions(), [json!("run the tests")]);
        p.shows(&screen("❯ \x1b[2mrun the tests\x1b[0m"));
        assert_eq!(p.suggestions(), Vec::<Value>::new());
        p.shows(&screen("❯ \x1b[2mTry \"fix lint errors\"\x1b[0m"));
        assert_eq!(p.suggestions(), [Value::Null]);
    }

    #[test]
    fn message_has_the_exact_shape() {
        let change = StatusChange {
            state: State::NeedsApproval,
            since: 1760000000000,
            reason: Some("Edit src/main.rs".into()),
        };
        assert_eq!(
            status_json(&change, true),
            r#"{"status":{"state":"Needs Approval","since":1760000000000,"reason":"Edit src/main.rs","tracked":true}}"#
        );
        let change = StatusChange {
            state: State::Ready,
            since: 5,
            reason: None,
        };
        assert_eq!(
            status_json(&change, false),
            r#"{"status":{"state":"Ready","since":5,"reason":null,"tracked":false}}"#
        );
    }

    #[test]
    fn a_hook_change_is_sent_once_with_its_time() {
        let p = Pane::new();
        p.wait(500);
        p.prompt();
        p.wait(500);
        p.prompt();
        assert_eq!(
            p.take(),
            [
                json!({"status": {"state": "Running", "since": 1500, "reason": null, "tracked": true}})
            ]
        );
    }

    #[test]
    fn first_hook_marks_the_pane_tracked_even_without_a_change() {
        let p = Pane::new();
        p.named("SessionStart");
        assert_eq!(
            p.take(),
            [json!({"status": {"state": "Ready", "since": 1000, "reason": null, "tracked": true}})]
        );
        p.named("SessionStart");
        assert_eq!(p.states(), NOTHING);
    }

    #[test]
    fn a_turn_ends_in_done_or_in_background_while_a_task_is_left() {
        let p = Pane::running();
        p.named("Stop");
        assert_eq!(p.states(), ["Done"]);

        let p = Pane::running();
        p.background.set(true);
        p.named("Stop");
        assert_eq!(p.states(), ["Background"]);
        // The task ended by itself, which starts the turn that reads its result.
        p.prompt();
        p.background.set(false);
        p.named("Stop");
        assert_eq!(p.states(), ["Running", "Done"]);
    }

    /// F-I2: after a denied dialog or an Esc interrupt only `idle_prompt` follows.
    #[test]
    fn idle_prompt_finishes_a_turn_and_changes_nothing_after_it() {
        let p = Pane::running();
        p.notification("idle_prompt");
        assert_eq!(p.states(), ["Done"]);
        p.notification("idle_prompt");
        assert_eq!(p.states(), NOTHING);
    }

    /// An interrupt ends the turn at once; `idle_prompt` comes only after a minute.
    #[test]
    fn an_interrupt_finishes_the_turn() {
        let p = Pane::running();
        p.t.turn_interrupted(2000);
        assert_eq!(p.states(), ["Done"]);
        p.t.turn_interrupted(3000);
        assert_eq!(p.states(), NOTHING);
    }

    /// SRS-FR-223: a hook request is withdrawn when its own dialog leaves the screen.
    mod desk {
        use super::*;
        use crate::permission::PermissionDesk;
        use crate::permission::test_support::Sent;

        fn watched(p: &Pane) -> Arc<PermissionDesk> {
            let desk = Arc::new(PermissionDesk::new(std::path::Path::new("/work/proj"), Arc::new(Sent::default())));
            p.t.watch_desk(desk.clone());
            desk
        }

        /// Opens a Bash request on the desk and tells the tracker, as the pane's hook sink does.
        fn request(p: &Pane, desk: &PermissionDesk, command: &str) -> crate::permission::Waiter {
            let event = json!({"hook_event_name": "PermissionRequest", "tool_name": "Bash", "tool_input": {"command": command}});
            let waiter = desk.open(&event, p.now.get()).unwrap();
            p.hook(event);
            waiter
        }

        fn n_of(desk: &PermissionDesk) -> Option<u64> {
            desk.current().map(|v| v.n)
        }

        #[test]
        fn the_previous_calls_dialog_leaving_leaves_the_request_that_replaced_it() {
            let p = Pane::running();
            let desk = watched(&p);
            let _first = request(&p, &desk, "a");
            p.shows(PERMISSION);
            p.wait(50);
            let _second = request(&p, &desk, "b");

            p.wait(DIALOG_GONE_MS - 1);
            p.answered();
            assert_eq!(n_of(&desk), Some(2), "the old dialog left before the new one could show");

            p.shows(PERMISSION);
            p.answered();
            assert_eq!(n_of(&desk), None);
        }

        #[test]
        fn a_dialog_drawn_at_once_and_answered_later_withdraws_its_request() {
            let p = Pane::running();
            let desk = watched(&p);
            let _waiter = request(&p, &desk, "a");
            p.wait(50);
            p.shows(PERMISSION);
            p.wait(5_000);
            p.answered();
            assert_eq!(n_of(&desk), None);
        }
    }

    mod approval {
        use super::*;

        #[test]
        fn a_request_waits_for_its_dialog() {
            let p = Pane::running();
            p.tool("PermissionRequest", None, "Edit", edit_main());
            assert_eq!(p.states(), NOTHING);
            p.wait(1000);
            p.shows(PERMISSION);
            assert_eq!(
                p.take(),
                [
                    json!({"status": {"state": "Needs Approval", "since": 2000, "reason": "Edit src/main.rs", "tracked": true}})
                ]
            );
        }

        #[test]
        fn a_dialog_already_on_the_screen_confirms_the_request_at_once() {
            let p = Pane::running();
            p.shows(PERMISSION);
            assert_eq!(p.states(), NOTHING);
            p.notification("permission_prompt");
            assert_eq!(p.states(), ["Needs Approval"]);
        }

        #[test]
        fn a_question_a_plan_and_an_elicitation_wait_for_their_dialogs() {
            let p = Pane::running();
            p.tool(
                "PreToolUse",
                None,
                "AskUserQuestion",
                json!({"questions": []}),
            );
            p.shows("  ↑/↓ to navigate · enter to select · esc to cancel");
            assert_eq!(p.take()[0]["status"]["reason"], "Question");

            let p = Pane::running();
            p.tool("PreToolUse", None, "ExitPlanMode", json!({"plan": "1. x"}));
            p.tool(
                "PermissionRequest",
                None,
                "ExitPlanMode",
                json!({"plan": "1. x"}),
            );
            p.shows(" Would you like to proceed?");
            assert_eq!(p.take()[0]["status"]["reason"], "Plan");

            let p = Pane::running();
            p.notification("elicitation_dialog");
            p.shows(" Esc to cancel");
            assert_eq!(p.states(), ["Needs Approval"]);
        }

        #[test]
        fn a_tool_that_runs_without_asking_never_needs_approval() {
            let p = Pane::running();
            p.tool("PermissionRequest", None, "Edit", edit_main());
            p.shows(WORKING);
            p.tool("PostToolUse", None, "Edit", edit_main());
            p.shows(PERMISSION);
            assert_eq!(p.states(), NOTHING);
        }

        #[test]
        fn a_dialog_after_ten_seconds_is_not_the_requested_one() {
            for (late, states) in [(CONFIRM_MS, 1), (CONFIRM_MS + 1, 0)] {
                let p = Pane::running();
                p.tool("PermissionRequest", None, "Edit", edit_main());
                p.wait(late);
                p.shows(PERMISSION);
                assert_eq!(p.states().len(), states, "{late}");
            }
        }

        #[test]
        fn a_dialog_nobody_asked_for_changes_nothing() {
            let p = Pane::running();
            p.shows(PERMISSION);
            assert_eq!(p.states(), NOTHING);
        }

        #[test]
        fn an_answered_dialog_returns_to_running() {
            let p = Pane::waiting();
            p.answered();
            assert_eq!(p.states(), ["Running"]);
        }

        #[test]
        fn a_redraw_in_pieces_keeps_the_wait_and_its_start() {
            let p = Pane::waiting();
            assert!(p.shows(""));
            // Only the first piece without the dialog asks for another look.
            assert!(!p.shows(" Bash command"));
            p.wait(DIALOG_GONE_MS - 1);
            p.t.look_again(p.now.get());
            p.shows(PERMISSION);
            p.wait(5000);
            p.t.look_again(p.now.get());
            // The next time it leaves, the full time counts again.
            assert!(p.shows(""));
            p.t.look_again(p.now.get());
            assert_eq!(p.states(), NOTHING);
        }

        #[test]
        fn the_second_question_of_a_dialog_keeps_the_wait() {
            let p = Pane::running();
            p.tool(
                "PreToolUse",
                None,
                "AskUserQuestion",
                json!({"questions": [1, 2]}),
            );
            p.shows("  Dùng thư viện nào?\r\n  ↑/↓ to navigate · enter to select · esc to cancel");
            p.take();
            p.wait(5000);
            p.shows("  Chạy test ở đâu?\r\n  ↑/↓ to navigate · enter to select · esc to cancel");
            p.wait(5000);
            p.t.look_again(p.now.get());
            assert_eq!(p.states(), NOTHING);
        }

        #[test]
        fn the_call_it_asked_about_ends_the_wait() {
            for name in ["PostToolUse", "PostToolUseFailure", "PermissionDenied"] {
                let p = Pane::waiting();
                // Key fields in another order are the same tool call.
                let input = json!({"new_string": "b", "old_string": "a", "file_path": "/work/proj/src/main.rs"});
                p.tool(name, Some("A"), "Edit", input);
                assert_eq!(p.states(), ["Running"], "{name}");
            }
        }

        /// F-I1: other agents' tool events leave an open dialog alone.
        #[test]
        fn other_calls_do_not_end_the_wait() {
            let p = Pane::waiting();
            let read = json!({"file_path": "/work/proj/README.md"});
            p.tool("PreToolUse", Some("B"), "Read", read.clone());
            p.tool("PostToolUse", Some("B"), "Read", read.clone());
            p.tool("PostToolUseFailure", Some("B"), "Read", read);
            p.tool("PostToolUse", None, "Edit", edit_main());
            p.tool("PermissionDenied", Some("B"), "Edit", edit_main());
            assert_eq!(p.states(), NOTHING);
        }

        #[test]
        fn the_next_waiting_request_takes_over_the_open_dialog() {
            let p = Pane::waiting();
            p.wait(60_000);
            p.tool(
                "PermissionRequest",
                Some("B"),
                "Bash",
                json!({"command": "ls"}),
            );
            p.wait(60_000);
            p.tool("PostToolUse", Some("A"), "Edit", edit_main());
            assert_eq!(
                p.take(),
                [
                    json!({"status": {"state": "Needs Approval", "since": 1000, "reason": "Bash ls", "tracked": true}})
                ]
            );
            p.answered();
            assert_eq!(p.states(), ["Running"]);
        }

        #[test]
        fn a_call_that_ends_before_any_dialog_leaves_the_next_request_waiting() {
            let p = Pane::running();
            p.tool("PermissionRequest", Some("A"), "Edit", edit_main());
            p.tool(
                "PermissionRequest",
                Some("B"),
                "Bash",
                json!({"command": "ls"}),
            );
            p.tool("PostToolUse", Some("A"), "Edit", edit_main());
            assert_eq!(p.states(), NOTHING);
            p.shows(PERMISSION);
            assert_eq!(p.take()[0]["status"]["reason"], "Bash ls");
        }

        #[test]
        fn another_call_leaves_a_dialog_that_outlived_the_turn() {
            let p = Pane::waiting();
            p.background.set(true);
            p.named("Stop");
            p.tool("PostToolUse", Some("B"), "Edit", edit_main());
            assert_eq!(p.states(), NOTHING);
        }

        #[test]
        fn a_notification_of_a_known_request_adds_none() {
            let p = Pane::waiting();
            p.wait(6000);
            p.notification("permission_prompt");
            p.tool("PostToolUse", Some("A"), "Edit", edit_main());
            assert_eq!(p.states(), ["Running"]);
        }

        /// Measured on 2.1.349: ctrl+g clears the screen, and the plan is drawn again without a hook.
        #[test]
        fn a_dialog_that_comes_back_from_the_editor_waits_again() {
            let p = Pane::running();
            let plan = json!({"plan": "1. x"});
            p.tool("PreToolUse", None, "ExitPlanMode", plan.clone());
            p.tool("PermissionRequest", None, "ExitPlanMode", plan.clone());
            p.shows(" Would you like to proceed?");
            p.answered();
            assert_eq!(p.states(), ["Needs Approval", "Running"]);

            p.shows(" Would you like to proceed?");
            assert_eq!(p.take()[0]["status"]["reason"], "Plan");
            p.answered();
            p.wait(60_000);
            p.shows(" Would you like to proceed?");
            assert_eq!(p.states(), ["Running", "Needs Approval"]);

            p.answered();
            p.tool("PostToolUse", None, "ExitPlanMode", plan);
            p.shows(PERMISSION);
            assert_eq!(p.states(), ["Running"]);
        }

        #[test]
        fn a_request_is_over_with_its_turn_or_its_agent() {
            for (agent, end) in [
                (None, json!({"hook_event_name": "Stop"})),
                (
                    Some("A"),
                    json!({"hook_event_name": "SubagentStop", "agent_id": "A"}),
                ),
            ] {
                let p = Pane::running();
                p.tool("PermissionRequest", agent, "Edit", edit_main());
                p.shows(PERMISSION);
                p.answered();
                p.hook(end);
                p.prompt();
                p.take();
                p.shows(PERMISSION);
                assert_eq!(p.states(), NOTHING, "{agent:?}");
            }
        }

        #[test]
        fn another_agents_end_leaves_the_wait() {
            let p = Pane::waiting();
            p.hook(json!({"hook_event_name": "SubagentStop", "agent_id": "B"}));
            assert_eq!(p.states(), NOTHING);
            p.hook(json!({"hook_event_name": "SubagentStop", "agent_id": "A"}));
            assert_eq!(p.states(), ["Running"]);
        }

        #[test]
        fn a_request_without_a_call_is_over_with_its_dialog() {
            let p = Pane::running();
            p.notification("elicitation_dialog");
            p.shows(PERMISSION);
            p.answered();
            p.shows(PERMISSION);
            assert_eq!(p.states(), ["Needs Approval", "Running"]);
        }

        #[test]
        fn the_next_dialog_may_come_long_after_its_request() {
            let p = Pane::waiting();
            let ls = json!({"command": "ls"});
            p.tool("PermissionRequest", Some("B"), "Bash", ls);
            p.wait(60_000);
            p.answered();
            assert_eq!(p.states(), ["Running"]);
            p.wait(CONFIRM_MS - DIALOG_GONE_MS);
            p.shows(PERMISSION);
            assert_eq!(p.take()[0]["status"]["reason"], "Bash ls");
        }

        /// The conversation can hold the words of a dialog, and they stay on the screen.
        #[test]
        fn words_left_on_the_screen_do_not_outlive_the_turn() {
            let ends: [fn(&Pane); 3] = [
                |p| p.named("Stop"),
                |p| p.notification("idle_prompt"),
                |p| p.t.turn_interrupted(p.now.get()),
            ];
            for end in ends {
                for keyed in [true, false] {
                    let p = Pane::running();
                    if keyed {
                        p.tool("PermissionRequest", None, "Edit", edit_main());
                    } else {
                        p.notification("permission_prompt");
                    }
                    p.shows(PERMISSION);
                    p.take();
                    end(&p);
                    assert_eq!(p.states(), ["Done"]);
                    p.shows(PERMISSION);
                    assert_eq!(p.states(), NOTHING);
                }
            }
        }

        #[test]
        fn a_hook_after_the_dialog_was_cut_off_still_leaves_another_look() {
            let p = Pane::waiting();
            p.shows(&format!("{PERMISSION}{}", "\r\n".repeat(20)));
            p.t.resize(120, 5);
            p.named("SessionStart");
            assert!(p.shows(WORKING));
        }

        #[test]
        fn a_background_subagent_asks_after_the_turn() {
            let p = Pane::running();
            p.background.set(true);
            p.named("Stop");
            p.tool(
                "PermissionRequest",
                Some("A"),
                "Bash",
                json!({"command": "curl"}),
            );
            p.shows(PERMISSION);
            p.answered();
            assert_eq!(p.states(), ["Background", "Needs Approval", "Background"]);
        }

        #[test]
        fn a_subagents_request_outlives_the_turn_and_the_main_agents_does_not() {
            for (agent, states) in [
                (Some("A"), vec!["Background", "Needs Approval"]),
                (None, vec!["Background"]),
            ] {
                let p = Pane::running();
                p.background.set(true);
                p.tool("PermissionRequest", agent, "Edit", edit_main());
                p.named("Stop");
                p.shows(PERMISSION);
                assert_eq!(p.states(), states, "{agent:?}");
            }
        }

        #[test]
        fn a_turn_that_finishes_under_the_dialog_keeps_the_wait() {
            let p = Pane::waiting();
            p.background.set(true);
            p.named("Stop");
            assert_eq!(p.states(), NOTHING);
            p.answered();
            assert_eq!(p.states(), ["Background"]);
        }

        #[test]
        fn a_request_is_not_taken_in_done_or_error() {
            for end in ["Stop", "StopFailure"] {
                let p = Pane::running();
                p.named(end);
                p.take();
                p.tool("PermissionRequest", None, "Edit", edit_main());
                p.shows(PERMISSION);
                assert_eq!(p.states(), NOTHING, "{end}");
                // Nor is it kept for the next turn.
                p.prompt();
                assert_eq!(p.states(), ["Running"], "{end}");
            }
        }

        #[test]
        fn a_service_error_ends_the_wait() {
            let p = Pane::waiting();
            p.hook(json!({"hook_event_name": "StopFailure", "error": "overloaded"}));
            p.prompt();
            p.shows(PERMISSION);
            assert_eq!(p.states(), ["Error", "Running"]);
            p.tool("PermissionRequest", None, "Edit", edit_main());
            assert_eq!(p.states(), ["Needs Approval"]);
        }

        #[test]
        fn a_request_left_over_in_done_waits_for_the_next_turn() {
            let p = Pane::running();
            p.tool("PermissionRequest", Some("A"), "Edit", edit_main());
            p.named("Stop");
            p.shows(PERMISSION);
            assert_eq!(p.states(), ["Done"]);
            p.prompt();
            assert_eq!(p.states(), ["Needs Approval"]);
        }

        #[test]
        fn a_prompt_while_waiting_keeps_the_wait() {
            let p = Pane::waiting();
            p.prompt();
            assert_eq!(p.states(), NOTHING);
        }

        #[test]
        fn the_dialog_is_still_seen_after_a_resize() {
            let p = Pane::waiting();
            p.t.resize(120, 60);
            // More rows than the 40 the pane started with.
            p.shows(&format!(" esc to cancel{}", "\r\n".repeat(50)));
            p.wait(5000);
            p.t.look_again(p.now.get());
            assert_eq!(p.states(), NOTHING);
        }
    }

    mod esc_in_term {
        use super::*;

        fn back(text: &str) -> String {
            let rule = "─".repeat(120);
            format!("{rule}\r\n❯ {text}\r\n{rule}\r\n  ⏸ manual mode on")
        }

        const TURN: &str = "✢ Sketching…\r\n────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────\r\n❯\r\n────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────\r\n  ⏸ manual mode on · esc to interrupt";

        #[test]
        fn the_box_back_for_a_moment_ends_the_turn() {
            let p = Pane::running();
            p.t.esc_typed(p.now.get());
            assert!(p.shows(&back("go")));
            assert_eq!(p.states(), NOTHING);
            p.wait(STOP_SETTLE_MS);
            p.t.look_again(p.now.get());
            assert_eq!(p.states(), ["Done"]);
        }

        #[test]
        fn a_turn_still_drawn_keeps_running() {
            let p = Pane::running();
            p.t.esc_typed(p.now.get());
            p.shows(TURN);
            p.wait(STOP_SETTLE_MS);
            p.t.look_again(p.now.get());
            assert_eq!(p.states(), NOTHING);
        }

        #[test]
        fn the_box_three_seconds_later_is_not_the_stop() {
            let p = Pane::running();
            p.t.esc_typed(p.now.get());
            p.wait(STOP_WATCH_MS + 1);
            p.shows(&back(""));
            p.wait(STOP_SETTLE_MS);
            p.t.look_again(p.now.get());
            assert_eq!(p.states(), NOTHING);
        }

        #[test]
        fn esc_between_turns_watches_nothing() {
            let p = Pane::new();
            p.prompt();
            p.named("Stop");
            p.take();
            p.t.esc_typed(p.now.get());
            assert!(!p.shows(&back("")));
        }
    }

    mod input {
        use super::*;

        const IDLE: &[u8] = include_bytes!("fixtures/claude-2.1.352/idle.bin");
        const TYPED: &[u8] = include_bytes!("fixtures/claude-2.1.352/typed.bin");
        const RUNNING: &[u8] = include_bytes!("fixtures/claude-2.1.352/running.bin");
        const DIALOG: &[u8] = include_bytes!("fixtures/claude-2.1.349/permission.bin");

        fn ready() -> Value {
            json!({"ready": true})
        }

        fn not(reason: &str, side_commands: bool) -> Value {
            json!({"ready": false, "reason": reason, "sideCommands": side_commands})
        }

        #[test]
        fn an_empty_box_is_ready_once() {
            let p = Pane::new();
            p.feed(IDLE);
            assert_eq!(p.inputs().last(), Some(&ready()));
            p.feed(IDLE);
            assert_eq!(p.inputs(), Vec::<Value>::new());
        }

        #[test]
        fn text_in_the_box_is_unrecognized() {
            let p = Pane::new();
            p.feed(TYPED);
            assert_eq!(p.inputs().last(), Some(&not("unrecognized", false)));
        }

        #[test]
        fn a_running_turn_takes_side_commands() {
            let p = Pane::new();
            p.prompt();
            p.feed(RUNNING);
            assert_eq!(p.inputs().last(), Some(&not("running", true)));
            p.named("Stop");
            assert_eq!(p.inputs().last(), Some(&ready()));
        }

        #[test]
        fn a_dialog_is_approval() {
            let p = Pane::new();
            p.feed(DIALOG);
            assert_eq!(p.inputs().last(), Some(&not("approval", false)));
        }

        #[test]
        fn a_turn_the_transcript_shows_stopped_is_ready() {
            let p = Pane::new();
            p.prompt();
            p.feed(RUNNING);
            p.inputs();
            p.t.turn_interrupted(2000);
            assert_eq!(p.inputs().last(), Some(&ready()));
        }

        #[test]
        fn nothing_after_the_exit() {
            let p = Pane::new();
            p.t.exited(Some(0), 2000);
            p.feed(IDLE);
            assert_eq!(p.inputs(), Vec::<Value>::new());
        }
    }


    /// SRS-FR-221: the command panel on the pane channel, and its keys checked against the screen.
    mod panel {
        use super::*;
        use crate::panel::{PanelKey, PanelRefusal};
        use crate::permission::test_support;

        const IDLE: &[u8] = include_bytes!("fixtures/claude-2.1.352/idle.bin");
        const USAGE: &[u8] = include_bytes!("fixtures/claude-2.1.357/panel-usage.bin");
        const MODEL: &[u8] = include_bytes!("fixtures/claude-2.1.357/panel-model-classic.bin");
        const BTW_RUNNING: &[u8] = include_bytes!("fixtures/claude-2.1.357/panel-btw-running.bin");
        const BTW: &[u8] = include_bytes!("fixtures/claude-2.1.357/panel-btw.bin");
        const ESC: &[u8] = b"\x1b";
        const LIST: &str = "────────────\r\n  Pick one\r\n  ❯ a\r\n    b\r\n  Enter to confirm · Esc to cancel";

        #[derive(Default)]
        struct Written {
            bytes: Mutex<Vec<Vec<u8>>>,
            broken: bool,
        }

        impl Keys for Written {
            fn write(&self, bytes: &[u8]) -> std::io::Result<()> {
                if self.broken {
                    return Err(std::io::ErrorKind::BrokenPipe.into());
                }
                self.bytes.lock().unwrap().push(bytes.to_vec());
                Ok(())
            }
        }

        impl Written {
            fn take(&self) -> Vec<Vec<u8>> {
                std::mem::take(&mut *self.bytes.lock().unwrap())
            }
        }

        /// A pane that showed `recorded` and the text of the panel it sent last.
        fn open(recorded: &[u8]) -> (Pane, String) {
            let p = Pane::new();
            p.feed(recorded);
            let text = p.panels().last().and_then(|panel| panel["text"].as_str().map(str::to_string));
            (p, text.expect("a panel was sent"))
        }

        fn press(p: &Pane, keys: &Written, key: &str, seen: Option<&str>) -> Result<(), PanelRefusal> {
            let key = PanelKey::parse(key, seen.map(str::to_string)).expect("a key");
            p.t.press_panel(&key, keys, p.now.get())
        }

        fn redraw(p: &Pane) {
            p.t.output(b"\x1b[?25l", p.now.get());
        }

        #[test]
        fn the_panel_is_sent_first_and_then_on_each_change_only() {
            let p = Pane::new();
            p.feed(USAGE);
            let sent = p.panels();
            assert_eq!(sent.first(), Some(&Value::Null), "first of all");
            let last = sent.last().expect("the usage panel");
            assert!(last["text"].as_str().unwrap().starts_with("Settings  Status   Config   Usage   Stats\n"), "{last}");
            assert_eq!(last["keys"], json!(["left", "right", "close"]));
            redraw(&p);
            assert_eq!(p.panels(), Vec::<Value>::new());
            p.shows(WORKING);
            assert_eq!(p.panels(), [Value::Null]);
        }

        #[test]
        fn no_panel_before_the_first_input_box() {
            let p = Pane::new();
            p.shows(LIST);
            assert_eq!(p.panels(), [Value::Null]);
            assert_eq!(press(&p, &Written::default(), "close", None), Err(PanelRefusal::NoPanel));
            p.feed(IDLE);
            p.shows(LIST);
            assert_eq!(p.panels().last(), Some(&json!({"text": "Pick one\n❯ a\n  b\nEnter to confirm · Esc to cancel", "keys": ["up", "down", "enter", "close"]})));
        }

        #[test]
        fn each_key_writes_its_bytes() {
            for (key, bytes) in [("up", b"\x1b[A".as_slice()), ("down", b"\x1b[B"), ("left", b"\x1b[D"), ("right", b"\x1b[C"), ("space", b" "), ("enter", b"\r"), ("close", ESC)] {
                let (p, text) = open(MODEL);
                let keys = Written::default();
                assert_eq!(press(&p, &keys, key, Some(&text)), Ok(()), "{key}");
                assert_eq!(keys.take(), [bytes], "{key}");
            }
        }

        #[test]
        fn a_key_without_a_panel_writes_nothing() {
            let p = Pane::new();
            p.feed(IDLE);
            let keys = Written::default();
            assert_eq!(press(&p, &keys, "close", None), Err(PanelRefusal::NoPanel));
            assert_eq!(press(&p, &keys, "enter", Some("Pick one")), Err(PanelRefusal::NoPanel));
            assert!(keys.take().is_empty());
        }

        #[test]
        fn enter_or_space_on_another_panel_than_the_one_seen_is_refused() {
            let (p, text) = open(MODEL);
            let keys = Written::default();
            for key in ["enter", "space"] {
                assert_eq!(press(&p, &keys, key, Some(&format!("{text}\nmore"))), Err(PanelRefusal::PanelChanged), "{key}");
            }
            assert!(keys.take().is_empty());
        }

        #[test]
        fn a_second_enter_before_the_first_shows_is_refused() {
            let (p, text) = open(MODEL);
            let keys = Written::default();
            assert_eq!(press(&p, &keys, "enter", Some(&text)), Ok(()));
            assert_eq!(press(&p, &keys, "enter", Some(&text)), Err(PanelRefusal::PanelChanged));
            p.wait(PANEL_KEY_SETTLE_MS - 1);
            assert_eq!(press(&p, &keys, "down", None), Err(PanelRefusal::PanelChanged));
            p.wait(1);
            assert_eq!(press(&p, &keys, "enter", Some(&text)), Ok(()));
            assert_eq!(keys.take(), [b"\r", b"\r"]);
        }

        #[test]
        fn enter_waits_for_an_arrow_to_show_but_arrows_do_not() {
            let (p, text) = open(MODEL);
            let keys = Written::default();
            assert_eq!(press(&p, &keys, "down", None), Ok(()));
            assert_eq!(press(&p, &keys, "down", None), Ok(()));
            assert_eq!(press(&p, &keys, "enter", Some(&text)), Err(PanelRefusal::PanelChanged));
            assert_eq!(keys.take(), [b"\x1b[B", b"\x1b[B"]);
        }

        #[test]
        fn no_key_goes_while_a_request_waits_or_was_just_asked_for() {
            let (p, text) = open(MODEL);
            let (desk, _) = test_support::desk();
            let desk = Arc::new(desk);
            p.t.watch_desk(desk.clone());
            let waiter = desk.open(&test_support::bash("ls"), p.now.get());
            let keys = Written::default();
            assert_eq!(press(&p, &keys, "close", None), Err(PanelRefusal::PanelChanged));
            drop(waiter);
            desk.withdraw();
            assert_eq!(press(&p, &keys, "down", None), Ok(()));
            p.wait(PANEL_KEY_SETTLE_MS);
            p.tool("PermissionRequest", None, "Bash", json!({"command": "ls"}));
            assert_eq!(press(&p, &keys, "enter", Some(&text)), Err(PanelRefusal::PanelChanged));
            p.wait(crate::prompt_gate::REQUEST_WINDOW_MS);
            assert_eq!(press(&p, &keys, "enter", Some(&text)), Ok(()));
            assert_eq!(keys.take(), [b"\x1b[B".as_slice(), b"\r"]);
        }

        #[test]
        fn an_asking_box_is_never_sent_and_takes_no_key() {
            let p = Pane::new();
            p.feed(IDLE);
            p.panels();
            p.shows("────────────\r\n  Do you want to proceed?\r\n  ❯ 1. Yes\r\n    2. No\r\n  Esc to cancel");
            assert_eq!(p.panels(), Vec::<Value>::new());
            assert_eq!(press(&p, &Written::default(), "close", None), Err(PanelRefusal::PanelChanged));
        }

        #[test]
        fn after_a_close_the_panel_counts_as_gone_until_the_next_output() {
            let (p, _) = open(USAGE);
            let keys = Written::default();
            assert_eq!(press(&p, &keys, "close", None), Ok(()));
            assert_eq!(press(&p, &keys, "close", None), Err(PanelRefusal::NoPanel));
            redraw(&p);
            assert_eq!(press(&p, &keys, "close", None), Ok(()));
            assert_eq!(keys.take(), [ESC, ESC]);
        }

        /// The spinner of a running turn draws before Claude Code has read the Esc, and a second Esc stops the turn.
        #[test]
        fn above_a_live_bar_a_second_close_waits_a_second() {
            let (p, _) = open(BTW_RUNNING);
            let keys = Written::default();
            assert_eq!(press(&p, &keys, "close", None), Ok(()));
            redraw(&p);
            p.wait(PANEL_KEY_SETTLE_MS - 1);
            for key in ["close", "down"] {
                assert_eq!(press(&p, &keys, key, None), Err(PanelRefusal::NoPanel), "{key}");
            }
            p.wait(1);
            assert_eq!(press(&p, &keys, "close", None), Ok(()));
            assert_eq!(keys.take(), [ESC, ESC]);
        }

        /// The fullscreen renderer borders the panel, and the spinner still draws before the Esc is read.
        #[test]
        fn in_a_running_turn_a_second_close_waits_a_second_under_a_border_too() {
            let p = Pane::running();
            p.feed(BTW);
            assert!(p.panels().last().is_some_and(|panel| !panel.is_null()), "a panel was sent");
            let keys = Written::default();
            assert_eq!(press(&p, &keys, "close", None), Ok(()));
            redraw(&p);
            p.wait(PANEL_KEY_SETTLE_MS - 1);
            assert_eq!(press(&p, &keys, "close", None), Err(PanelRefusal::NoPanel));
            p.wait(1);
            assert_eq!(press(&p, &keys, "close", None), Ok(()));
            assert_eq!(keys.take(), [ESC, ESC]);
        }

        #[test]
        fn a_key_that_cannot_be_written_failed() {
            let (p, _) = open(USAGE);
            let keys = Written { broken: true, ..Default::default() };
            assert_eq!(press(&p, &keys, "close", None), Err(PanelRefusal::Failed));
        }

        #[test]
        fn keys_typed_in_term_count_as_pressed() {
            let (p, text) = open(MODEL);
            p.t.keys_typed(b"\r", p.now.get());
            let keys = Written::default();
            assert_eq!(press(&p, &keys, "enter", Some(&text)), Err(PanelRefusal::PanelChanged));
            assert_eq!(press(&p, &keys, "down", None), Err(PanelRefusal::PanelChanged));
            let (p, _) = open(BTW_RUNNING);
            p.t.keys_typed(ESC, p.now.get());
            redraw(&p);
            assert_eq!(press(&p, &keys, "close", None), Err(PanelRefusal::NoPanel));
            assert!(keys.take().is_empty());
        }

        #[test]
        fn an_ended_pane_takes_no_key() {
            let (p, _) = open(USAGE);
            p.t.exited(Some(0), p.now.get());
            assert_eq!(press(&p, &Written::default(), "close", None), Err(PanelRefusal::NoPanel));
        }

        /// Above a live box Claude Code leaves rows of the tab before in the history.
        #[test]
        fn another_tab_above_a_live_box_drops_the_rows_of_the_tab_before() {
            let typed: [Option<&[u8]>; 3] = [None, Some(b"\x1b[C"), Some(b"\x1bOC")];
            for keys_typed in typed {
                let p = Pane::new();
                p.t.resize(60, 7);
                let rule = "─".repeat(60);
                p.shows(&format!("\x1b[?25l{rule}\r\n  Tab A\r\n  one\r\n  two\r\n  ←/→ to switch · esc to close\r\n{rule}\r\n❯\r\n{rule}\r\n  ⏸ manual mode on"));
                let text = |p: &Pane| p.panels().last().map(|panel| panel["text"].clone());
                assert_eq!(text(&p), Some(json!("Tab A\none\ntwo\n←/→ to switch · esc to close")));
                match keys_typed {
                    None => assert_eq!(press(&p, &Written::default(), "right", None), Ok(())),
                    Some(bytes) => p.t.keys_typed(bytes, p.now.get()),
                }
                redraw(&p);
                assert_eq!(text(&p), Some(json!("one\ntwo\n←/→ to switch · esc to close")), "{keys_typed:?}");
            }
        }

        #[test]
        fn a_resize_drops_the_rows_of_a_tall_panel_that_scrolled_off() {
            let p = Pane::new();
            p.feed(IDLE);
            p.t.resize(60, 6);
            p.shows("────────────\r\n  Title\r\n  a\r\n  b\r\n  c\r\n  d\r\n  e\r\n  Enter to confirm · Esc to cancel");
            let text = |p: &Pane| p.panels().last().map(|panel| panel["text"].clone());
            assert_eq!(text(&p), Some(json!("Title\na\nb\nc\nd\ne\nEnter to confirm · Esc to cancel")));
            p.t.resize(60, 6);
            redraw(&p);
            assert_eq!(text(&p), None, "the same size again");
            p.t.resize(61, 6);
            redraw(&p);
            assert_eq!(text(&p), Some(json!("a\nb\nc\nd\ne\nEnter to confirm · Esc to cancel")));
        }
    }

    #[test]
    fn exit_code_zero_ends_the_session() {
        let p = Pane::running();
        p.t.exited(Some(0), 2000);
        assert_eq!(
            p.take(),
            [
                json!({"status": {"state": "Ended", "since": 2000, "reason": null, "tracked": true}}),
                json!({"exited": 0})
            ]
        );
    }

    /// F-M2: the app saw the exit, so an untracked pane's crash shows too.
    #[test]
    fn an_abnormal_exit_interrupts_even_an_untracked_pane() {
        for code in [None, Some(3)] {
            let p = Pane::new();
            p.t.exited(code, 2000);
            assert_eq!(
                p.take(),
                [
                    json!({"status": {"state": "Interrupted", "since": 2000, "reason": null, "tracked": true}}),
                    json!({"exited": code})
                ]
            );
        }
    }

    /// RULE-08 / R3: nothing may follow `{"exited"}`, or a finished pane would
    /// come back highlighted.
    #[test]
    fn nothing_is_sent_after_the_exit() {
        let p = Pane::waiting();
        p.t.exited(Some(0), 2000);
        p.take();
        p.prompt();
        assert!(!p.shows(WORKING));
        p.t.look_again(9000);
        p.t.turn_interrupted(9000);
        p.t.exited(None, 9000);
        assert_eq!(p.take(), Vec::<Value>::new());
    }

    /// F-M3: a pane the user closed must not flash a status on its way out.
    #[test]
    fn a_pane_closed_by_the_user_sends_only_the_exit() {
        let p = Pane::waiting();
        p.t.close_by_user();
        p.named("Stop");
        assert!(!p.shows(WORKING));
        p.t.look_again(9000);
        p.t.exited(None, 9000);
        assert_eq!(p.take(), [json!({"exited": null})]);
        p.t.exited(None, 9500);
        assert_eq!(p.take(), Vec::<Value>::new());
    }

    #[test]
    fn exit_message_is_json_with_the_code() {
        assert_eq!(exit_json(Some(7)), r#"{"exited":7}"#);
        assert_eq!(exit_json(None), r#"{"exited":null}"#);
    }

    #[test]
    fn now_ms_is_unix_milliseconds() {
        let now = now_ms();
        assert!(now > 1_700_000_000_000 && now < 4_000_000_000_000, "{now}");
    }
    mod trust {
        use super::*;
        use crate::trust_accept::{DOWN, ENTER};

        const BOX: &[u8] = include_bytes!("fixtures/claude-2.1.358/trust.bin");
        const BOX_YES: &[u8] = include_bytes!("fixtures/claude-2.1.358/trust-yes.bin");

        #[derive(Clone, Default)]
        struct Sent(Arc<Mutex<Vec<Vec<u8>>>>);

        impl Keys for Sent {
            fn write(&self, bytes: &[u8]) -> std::io::Result<()> {
                self.0.lock().unwrap().push(bytes.to_vec());
                Ok(())
            }
        }

        fn watched() -> (Pane, Sent) {
            let p = Pane::new();
            let sent = Sent::default();
            p.t.watch_trust(Box::new(sent.clone()), p.now.get());
            (p, sent)
        }

        /// Redraws the whole screen with a recording.
        fn feed(p: &Pane, bytes: &[u8]) -> Option<u64> {
            p.t.output(&[b"\x1b[2J\x1b[H", bytes].concat(), p.now.get())
        }

        #[test]
        fn the_box_is_answered_through_output_and_look_again() {
            let (p, sent) = watched();
            p.wait(2_000);
            let wake = feed(&p, BOX).expect("a wake-up for the settle");
            p.wait(wake);
            assert_eq!(p.t.look_again(p.now.get()), Some(700), "Down is retried unless the screen answers");
            p.wait(40);
            let hold = feed(&p, BOX_YES).expect("a wake-up for the hold");
            p.wait(hold);
            p.t.look_again(p.now.get());
            assert_eq!(*sent.0.lock().unwrap(), vec![DOWN.to_vec(), ENTER.to_vec()]);
        }

        #[test]
        fn one_wake_up_is_asked_for_at_a_time() {
            let (p, _) = watched();
            p.wait(2_000);
            assert_eq!(feed(&p, BOX), Some(1_000));
            p.wait(100);
            assert_eq!(feed(&p, BOX), None, "the wake-up asked for already comes first");
        }

        #[test]
        fn a_key_from_the_user_ends_the_watch() {
            let (p, sent) = watched();
            p.wait(2_000);
            feed(&p, BOX);
            p.t.keys_typed(b"\x1b[12;1R", p.now.get());
            p.wait(1_000);
            assert_eq!(p.t.look_again(p.now.get()), Some(700), "a cursor report is not the user");
            p.wait(40);
            feed(&p, BOX_YES);
            p.t.keys_typed(b"\x1b[A", p.now.get());
            p.wait(300);
            assert_eq!(p.t.look_again(p.now.get()), None);
            assert_eq!(*sent.0.lock().unwrap(), vec![DOWN.to_vec()], "no Enter after the user's own key");
        }

        #[test]
        fn a_box_after_the_window_gets_no_key() {
            let (p, sent) = watched();
            p.wait(11_000);
            feed(&p, BOX);
            p.wait(2_000);
            p.t.look_again(p.now.get());
            assert!(sent.0.lock().unwrap().is_empty());
        }

        #[test]
        fn without_a_watch_the_box_gets_nothing_to_look_again_for() {
            let p = Pane::new();
            p.wait(2_000);
            assert_eq!(feed(&p, BOX), None);
        }
    }

}
