use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum State {
    Ready,
    Running,
    #[serde(rename = "Needs Approval")]
    NeedsApproval,
    Background,
    Done,
    Error,
    Interrupted,
    Ended,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Signal {
    PromptSent,
    /// The screen shows a dialog that a hook asked for, with its reason.
    DialogOpened(String),
    DialogClosed,
    TurnFinished,
    /// Whether any background shell, subagent, monitor or workflow still runs.
    BackgroundWork(bool),
    ErrorOccurred(String),
    /// The exit code; `None` after a signal.
    Exited(Option<i32>),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct StatusChange {
    pub state: State,
    pub since: u64,
    pub reason: Option<String>,
}

/// What is known about a session; its state follows from it (SRS section 5).
#[derive(Default)]
struct Facts {
    exit: Option<State>,
    error: Option<String>,
    dialog: Option<String>,
    turn: bool,
    background: bool,
    finished_turn: bool,
}

impl Facts {
    fn state(&self) -> (State, Option<&String>) {
        if let Some(exit) = self.exit {
            (exit, None)
        } else if self.error.is_some() {
            (State::Error, self.error.as_ref())
        } else if self.dialog.is_some() {
            (State::NeedsApproval, self.dialog.as_ref())
        } else if self.turn {
            (State::Running, None)
        } else if self.background {
            (State::Background, None)
        } else if self.finished_turn {
            (State::Done, None)
        } else {
            (State::Ready, None)
        }
    }
}

pub struct StatusMachine {
    facts: Facts,
    shown: StatusChange,
}

impl StatusMachine {
    pub fn new(now: u64) -> Self {
        StatusMachine {
            facts: Facts::default(),
            shown: StatusChange {
                state: State::Ready,
                since: now,
                reason: None,
            },
        }
    }

    pub fn current(&self) -> &StatusChange {
        &self.shown
    }

    /// False in `Done` and `Error`: nothing runs there that could ask.
    pub fn takes_requests(&self) -> bool {
        !matches!(
            self.shown.state,
            State::Done | State::Error | State::Interrupted | State::Ended
        )
    }

    /// Whether the shown state or reason changed. `since` moves only with the state, so the
    /// session row keeps showing when the wait began.
    pub fn apply(&mut self, signal: Signal, now: u64) -> bool {
        let takes_requests = self.takes_requests();
        let facts = &mut self.facts;
        if facts.exit.is_some() {
            return false;
        }
        match signal {
            Signal::PromptSent => {
                facts.turn = true;
                facts.error = None;
            }
            Signal::DialogOpened(reason) if takes_requests => facts.dialog = Some(reason),
            Signal::DialogOpened(_) => {}
            Signal::DialogClosed => facts.dialog = None,
            Signal::TurnFinished => facts.finished_turn |= std::mem::take(&mut facts.turn),
            Signal::BackgroundWork(left) => facts.background = left,
            Signal::ErrorOccurred(reason) => {
                facts.error.get_or_insert(reason);
                facts.dialog = None;
            }
            Signal::Exited(code) => {
                facts.exit = Some(if code == Some(0) {
                    State::Ended
                } else {
                    State::Interrupted
                });
            }
        }
        let (state, reason) = facts.state();
        if state == self.shown.state && reason == self.shown.reason.as_ref() {
            return false;
        }
        let reason = reason.cloned();
        if state != self.shown.state {
            self.shown.since = now;
        }
        self.shown.state = state;
        self.shown.reason = reason;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use State::*;

    fn all() -> [State; 8] {
        [
            Ready,
            Running,
            NeedsApproval,
            Background,
            Done,
            Error,
            Interrupted,
            Ended,
        ]
    }

    /// A machine brought into `state` by signals; `NeedsApproval` with its turn still running.
    fn machine_in(state: State) -> StatusMachine {
        let mut m = StatusMachine::new(1);
        let steps: Vec<Signal> = match state {
            Ready => vec![],
            Running => vec![Signal::PromptSent],
            NeedsApproval => vec![Signal::PromptSent, Signal::DialogOpened("Edit x".into())],
            Background => vec![
                Signal::PromptSent,
                Signal::BackgroundWork(true),
                Signal::TurnFinished,
            ],
            Done => vec![Signal::PromptSent, Signal::TurnFinished],
            Error => vec![Signal::PromptSent, Signal::ErrorOccurred("boom".into())],
            Interrupted => vec![Signal::Exited(None)],
            Ended => vec![Signal::Exited(Some(0))],
        };
        for step in steps {
            m.apply(step, 100);
        }
        assert_eq!(m.current().state, state);
        m
    }

    // SRS section 5; None = "giữ nguyên". `DialogClosed` is its "Approval answered".
    #[test]
    fn transition_table_matches_srs() {
        let k = None;
        let signals = [
            Signal::PromptSent,
            Signal::DialogOpened("Edit a".into()),
            Signal::DialogClosed,
            Signal::TurnFinished,
            Signal::BackgroundWork(false),
            Signal::ErrorOccurred("overloaded".into()),
            Signal::Exited(Some(0)),
            Signal::Exited(Some(3)),
        ];
        #[rustfmt::skip]
        let table: [[Option<State>; 8]; 8] = [
            /* Ready         */ [Some(Running), Some(NeedsApproval), k, k, k, Some(Error), Some(Ended), Some(Interrupted)],
            /* Running       */ [k, Some(NeedsApproval), k, Some(Done), k, Some(Error), Some(Ended), Some(Interrupted)],
            /* NeedsApproval */ [k, k, Some(Running), k, k, Some(Error), Some(Ended), Some(Interrupted)],
            /* Background    */ [Some(Running), Some(NeedsApproval), k, k, Some(Done), Some(Error), Some(Ended), Some(Interrupted)],
            /* Done          */ [Some(Running), k, k, k, k, Some(Error), Some(Ended), Some(Interrupted)],
            /* Error         */ [Some(Running), k, k, k, k, k, Some(Ended), Some(Interrupted)],
            /* Interrupted   */ [k, k, k, k, k, k, k, k],
            /* Ended         */ [k, k, k, k, k, k, k, k],
        ];
        for (from, row) in all().into_iter().zip(table) {
            for (signal, expected) in signals.iter().zip(row) {
                let mut m = machine_in(from);
                let changed = m.apply(signal.clone(), 500);
                let what = format!("{from:?} + {signal:?}");
                assert_eq!(m.current().state, expected.unwrap_or(from), "{what}");
                assert_eq!(m.current().since == 500, expected.is_some(), "{what}");
                if expected.is_some() {
                    assert!(changed, "{what}");
                }
            }
        }
    }

    #[test]
    fn a_finished_turn_is_background_while_work_is_left() {
        let mut m = machine_in(Running);
        m.apply(Signal::BackgroundWork(true), 200);
        assert_eq!(m.current().state, Running);
        m.apply(Signal::TurnFinished, 300);
        assert_eq!(m.current().state, Background);
    }

    #[test]
    fn a_turn_that_ends_under_an_open_dialog_decides_the_state_after_it() {
        for (work, after) in [(true, Background), (false, Done)] {
            let mut m = machine_in(NeedsApproval);
            m.apply(Signal::BackgroundWork(work), 200);
            m.apply(Signal::TurnFinished, 300);
            assert_eq!(m.current().state, NeedsApproval);
            m.apply(Signal::DialogClosed, 400);
            assert_eq!(m.current().state, after);
        }
    }

    #[test]
    fn a_dialog_over_background_work_goes_back_to_it() {
        let mut m = machine_in(Background);
        m.apply(Signal::DialogOpened("Bash curl".into()), 200);
        m.apply(Signal::DialogClosed, 300);
        assert_eq!(m.current().state, Background);
    }

    #[test]
    fn a_prompt_under_an_open_dialog_runs_once_it_is_answered() {
        let mut m = machine_in(Background);
        m.apply(Signal::DialogOpened("Bash curl".into()), 200);
        assert!(!m.apply(Signal::PromptSent, 250));
        m.apply(Signal::DialogClosed, 300);
        assert_eq!(m.current().state, Running);
    }

    #[test]
    fn needs_approval_and_error_carry_their_reason() {
        let mut m = machine_in(Running);
        m.apply(Signal::DialogOpened("Edit src/main.rs".into()), 5);
        assert_eq!(m.current().reason.as_deref(), Some("Edit src/main.rs"));
        m.apply(Signal::ErrorOccurred("overloaded".into()), 6);
        assert_eq!(m.current().reason.as_deref(), Some("overloaded"));
        m.apply(Signal::PromptSent, 7);
        assert_eq!(m.current().reason, None);
    }

    #[test]
    fn the_next_dialog_changes_the_reason_and_keeps_the_start_time() {
        let mut m = machine_in(NeedsApproval);
        assert!(m.apply(Signal::DialogOpened("Bash ls".into()), 900));
        assert_eq!(m.current().since, 100);
        assert_eq!(m.current().reason.as_deref(), Some("Bash ls"));
        assert!(!m.apply(Signal::DialogOpened("Bash ls".into()), 950));
    }

    #[test]
    fn a_second_error_keeps_the_first() {
        let mut m = machine_in(Error);
        assert!(!m.apply(Signal::ErrorOccurred("other".into()), 900));
        assert_eq!(m.current().reason.as_deref(), Some("boom"));
    }

    #[test]
    fn an_exit_has_no_reason() {
        for (code, state) in [
            (Some(0), Ended),
            (Some(3), Interrupted),
            (None, Interrupted),
        ] {
            let mut m = machine_in(Error);
            m.apply(Signal::Exited(code), 900);
            assert_eq!((m.current().state, &m.current().reason), (state, &None));
        }
    }

    #[test]
    fn requests_are_taken_only_where_a_dialog_can_open() {
        let takes = all().map(|s| machine_in(s).takes_requests());
        assert_eq!(takes, [true, true, true, true, false, false, false, false]);
    }
}
