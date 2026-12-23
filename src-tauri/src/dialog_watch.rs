//! Hooks that may open a dialog, waiting for that dialog on the pane's screen (SRS-FR-201).

use crate::pane_screen::PaneScreen;
use crate::status::{ApprovalKey, MAIN_AGENT, Signal, StatusMachine};

/// How long a hook's request waits for its dialog to show (SRS-FR-201).
pub const CONFIRM_MS: u64 = 10_000;
/// How long a dialog must be off the screen to count as answered: one redraw can arrive in pieces.
pub const DIALOG_GONE_MS: u64 = 300;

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

/// The requests of one pane and whether their dialog is open. Each change of state goes to the
/// machine passed in; the methods return whether the state changed.
#[derive(Default)]
pub struct DialogWatch {
    /// Requests whose dialog is awaited or open, oldest first.
    requests: Vec<Request>,
    /// The screen showed the dialog of a request.
    open: bool,
    /// Since when an open dialog is off the screen.
    gone_at: Option<u64>,
    /// Until when an open dialog that left the screen since `take_left` was last asked was on it.
    left: Option<u64>,
}

impl DialogWatch {
    pub fn request(&mut self, reason: String, key: Option<ApprovalKey>, machine: &StatusMachine, now: u64) {
        self.drop_unconfirmed(now);
        // PreToolUse and PermissionRequest can report one call, and a Notification names none:
        // it repeats the request that is already waiting.
        let repeats = self.requests.iter().any(|r| key.is_none() || r.key == key);
        if !repeats && machine.takes_requests() {
            self.requests.push(Request {
                reason,
                key,
                at: now,
                seen: false,
            });
        }
    }

    pub fn tool_done(&mut self, key: &ApprovalKey, machine: &mut StatusMachine, now: u64) -> bool {
        self.drop_requests(machine, now, |r| r.key.as_ref() == Some(key))
    }

    pub fn agent_done(&mut self, agent: &str, machine: &mut StatusMachine, now: u64) -> bool {
        self.drop_requests(machine, now, |r| r.agent() == agent)
    }

    /// A subagent outlives the turn, so its request does too.
    pub fn turn_finished(&mut self, machine: &mut StatusMachine, now: u64) -> bool {
        self.drop_requests(machine, now, |r| r.agent() == MAIN_AGENT)
    }

    /// The request whose dialog is on the screen, or is expected there next.
    fn next_request(&mut self) -> Option<&mut Request> {
        let next = self.requests.iter().position(|r| !r.seen);
        let last = self.requests.len().checked_sub(1);
        next.or(last).map(|i| &mut self.requests[i])
    }

    /// Forgets the requests that are over; the open dialog then belongs to the next one, if any.
    fn drop_requests(&mut self, machine: &mut StatusMachine, now: u64, over: impl Fn(&Request) -> bool) -> bool {
        self.requests.retain(|r| !over(r));
        if !self.open {
            return false;
        }
        match self.next_request().map(|r| r.reason.clone()) {
            Some(reason) => machine.apply(Signal::DialogOpened(reason), now),
            None => self.close(machine, now),
        }
    }

    /// Looks for the dialog that a request waits for.
    pub fn look_for_dialog(&mut self, screen: &PaneScreen, machine: &mut StatusMachine, now: u64) -> bool {
        if self.open {
            return false;
        }
        self.drop_unconfirmed(now);
        let Some(reason) = self.next_request().map(|r| r.reason.clone()) else {
            return false;
        };
        if !machine.takes_requests() || !screen.shows_dialog() {
            return false;
        }
        self.open = true;
        machine.apply(Signal::DialogOpened(reason), now)
    }

    /// Looks whether the open dialog is still there.
    fn look_for_end(&mut self, screen: &PaneScreen, machine: &mut StatusMachine, now: u64) -> bool {
        if screen.shows_dialog() {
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
        self.left = Some(gone_at);
        self.requests.retain(|r| r.key.is_some() || !r.seen);
        // The dialogs of the others could not show before.
        for r in &mut self.requests {
            r.at = now;
        }
        self.close(machine, now)
    }

    pub fn look(&mut self, screen: &PaneScreen, machine: &mut StatusMachine, now: u64) -> bool {
        if self.open {
            self.look_for_end(screen, machine, now)
        } else {
            self.look_for_dialog(screen, machine, now)
        }
    }

    /// An open dialog is off the screen and may be answered once `DIALOG_GONE_MS` passed.
    pub fn leaving(&self) -> bool {
        self.gone_at.is_some()
    }

    /// Until when an open dialog that left the screen since the last call was on it.
    pub fn take_left(&mut self) -> Option<u64> {
        self.left.take()
    }

    fn drop_unconfirmed(&mut self, now: u64) {
        if !self.open {
            self.requests
                .retain(|r| r.seen || now.saturating_sub(r.at) <= CONFIRM_MS);
        }
    }

    fn close(&mut self, machine: &mut StatusMachine, now: u64) -> bool {
        self.open = false;
        self.gone_at = None;
        machine.apply(Signal::DialogClosed, now)
    }

    pub fn forget(&mut self) {
        *self = DialogWatch::default();
    }
}
