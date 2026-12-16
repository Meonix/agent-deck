use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;
use serde_json::Value;

use crate::pane_screen::PaneScreen;
use crate::status::{
    ApprovalKey, HookSignal, MAIN_AGENT, Signal, StatusChange, StatusMachine, signal_of,
};

/// How long a hook's request waits for its dialog to show (SRS-FR-201).
const CONFIRM_MS: u64 = 10_000;
/// How long a dialog must be off the screen to count as answered: one redraw can arrive in pieces.
pub const DIALOG_GONE_MS: u64 = 300;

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

/// A hook that may have opened a dialog.
struct Request {
    reason: String,
    /// The tool call it asks about, when its hook named one.
    key: Option<ApprovalKey>,
    /// When its wait for the dialog began.
    at: u64,
    /// Its dialog was on the screen and left: answered, or behind the editor that ctrl+g opens.
    seen: bool,
}

impl Request {
    fn agent(&self) -> &str {
        self.key.as_ref().map_or(MAIN_AGENT, |k| &k.agent)
    }
}

struct Tracked {
    machine: StatusMachine,
    screen: PaneScreen,
    /// Requests whose dialog is awaited or open, oldest first.
    requests: Vec<Request>,
    /// The screen showed the dialog of a request.
    dialog_open: bool,
    /// Since when an open dialog is off the screen.
    gone_at: Option<u64>,
    /// A hook request or the exit has reached this pane (D5).
    tracked: bool,
    /// `{"exited"}` has been sent; later hooks are dropped.
    finished: bool,
    /// The user closed the pane: hooks are dropped and the exit sends no status (D4).
    closed: bool,
}

impl Tracked {
    fn silent(&self) -> bool {
        self.finished || self.closed
    }

    fn apply(&mut self, signal: HookSignal, now: u64) -> bool {
        match signal {
            HookSignal::ApprovalRequested { reason, key } => {
                self.request(reason, key, now);
                false
            }
            HookSignal::ToolDone(key) => self.drop_requests(now, |r| r.key.as_ref() == Some(&key)),
            HookSignal::AgentDone(agent) => self.drop_requests(now, |r| r.agent() == agent),
            HookSignal::Apply(signal) => {
                let mut changed = false;
                match signal {
                    // A subagent outlives the turn, so its request does too.
                    Signal::TurnFinished => {
                        changed = self.drop_requests(now, |r| r.agent() == MAIN_AGENT);
                    }
                    Signal::ErrorOccurred(_) => self.forget_dialog(),
                    _ => {}
                }
                self.machine.apply(signal, now) | changed
            }
        }
    }

    fn request(&mut self, reason: String, key: Option<ApprovalKey>, now: u64) {
        self.drop_unconfirmed(now);
        // PreToolUse and PermissionRequest can report one call, and a Notification names none:
        // it repeats the request that is already waiting.
        let repeats = self.requests.iter().any(|r| key.is_none() || r.key == key);
        if !repeats && self.machine.takes_requests() {
            self.requests.push(Request {
                reason,
                key,
                at: now,
                seen: false,
            });
        }
    }

    /// The request whose dialog is on the screen, or is expected there next.
    fn next_request(&mut self) -> Option<&mut Request> {
        let next = self.requests.iter().position(|r| !r.seen);
        let last = self.requests.len().checked_sub(1);
        next.or(last).map(|i| &mut self.requests[i])
    }

    /// Forgets the requests that are over; the open dialog then belongs to the next one, if any.
    fn drop_requests(&mut self, now: u64, over: impl Fn(&Request) -> bool) -> bool {
        self.requests.retain(|r| !over(r));
        if !self.dialog_open {
            return false;
        }
        match self.next_request().map(|r| r.reason.clone()) {
            Some(reason) => self.machine.apply(Signal::DialogOpened(reason), now),
            None => self.close_dialog(now),
        }
    }

    /// Looks for the dialog that a request waits for.
    fn look_for_dialog(&mut self, now: u64) -> bool {
        if self.dialog_open {
            return false;
        }
        self.drop_unconfirmed(now);
        let Some(reason) = self.next_request().map(|r| r.reason.clone()) else {
            return false;
        };
        if !self.machine.takes_requests() || !self.screen.shows_dialog() {
            return false;
        }
        self.dialog_open = true;
        self.machine.apply(Signal::DialogOpened(reason), now)
    }

    /// Looks whether the open dialog is still there.
    fn look_for_end(&mut self, now: u64) -> bool {
        if self.screen.shows_dialog() {
            self.gone_at = None;
            return false;
        }
        let gone_at = *self.gone_at.get_or_insert(now);
        if now.saturating_sub(gone_at) < DIALOG_GONE_MS {
            return false;
        }
        if let Some(shown) = self.next_request() {
            shown.seen = true;
        }
        self.requests.retain(|r| r.key.is_some() || !r.seen);
        // The dialogs of the others could not show before.
        for r in &mut self.requests {
            r.at = now;
        }
        self.close_dialog(now)
    }

    fn look(&mut self, now: u64) -> bool {
        if self.dialog_open {
            self.look_for_end(now)
        } else {
            self.look_for_dialog(now)
        }
    }

    fn drop_unconfirmed(&mut self, now: u64) {
        if !self.dialog_open {
            self.requests
                .retain(|r| r.seen || now.saturating_sub(r.at) <= CONFIRM_MS);
        }
    }

    fn close_dialog(&mut self, now: u64) -> bool {
        self.dialog_open = false;
        self.gone_at = None;
        self.machine.apply(Signal::DialogClosed, now)
    }

    fn forget_dialog(&mut self) {
        self.requests.clear();
        self.dialog_open = false;
        self.gone_at = None;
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
                requests: Vec::new(),
                dialog_open: false,
                gone_at: None,
                tracked: false,
                finished: false,
                closed: false,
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
        let mut changed = inner.machine.apply(Signal::BackgroundWork(background), now);
        if let Some(signal) = signal {
            changed |= inner.apply(signal, now);
        }
        // Only output and `look_again` end a wait: a hook starts no timer.
        changed |= inner.look_for_dialog(now);
        if changed || first {
            self.send(&inner);
        }
    }

    /// Output of the pane's process. True when a dialog left the screen: call `look_again`
    /// after `DIALOG_GONE_MS`, as no more output may follow.
    pub fn output(&self, bytes: &[u8], now: u64) -> bool {
        let mut inner = self.inner.lock().unwrap();
        if inner.silent() {
            return false;
        }
        inner.screen.feed(bytes);
        let was_gone = inner.gone_at.is_some();
        if inner.look(now) {
            self.send(&inner);
        }
        !was_gone && inner.gone_at.is_some()
    }

    pub fn look_again(&self, now: u64) {
        let mut inner = self.inner.lock().unwrap();
        if !inner.silent() && inner.look(now) {
            self.send(&inner);
        }
    }

    pub fn resize(&self, cols: u16, rows: u16) {
        self.inner.lock().unwrap().screen.resize(cols, rows);
    }

    /// Sends the final status, if the exit changes it, then `{"exited": code}`.
    pub fn exited(&self, code: Option<i32>, now: u64) {
        let mut inner = self.inner.lock().unwrap();
        if inner.finished {
            return;
        }
        inner.finished = true;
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
    }

    pub fn close_by_user(&self) {
        self.inner.lock().unwrap().closed = true;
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
    }

    impl Pane {
        fn new() -> Self {
            let out = Outbox::default();
            Pane {
                t: StatusTracker::new("/work/proj".into(), Box::new(out.clone()), (120, 40), 1000),
                out,
                now: Cell::new(1000),
                background: Cell::new(false),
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

        fn take(&self) -> Vec<Value> {
            self.out
                .0
                .lock()
                .unwrap()
                .drain(..)
                .map(|s| serde_json::from_str(&s).unwrap())
                .collect()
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
}
