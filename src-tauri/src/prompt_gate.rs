//! Whether a prompt may be written to a session now (SRS-FR-203, SRS-FR-204, RULE-12).

use serde::Serialize;
use serde_json::Value;

use crate::pane_screen::InputBox;
use crate::status::{HookSignal, State};

pub const MAX_PROMPT_BYTES: usize = 65536;
/// How long after a hook that may open a dialog the dialog may still be undrawn.
pub const REQUEST_WINDOW_MS: u64 = 2000;

/// Why a prompt was not written; the window shows its own words for each.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Refusal {
    Empty,
    TooLong,
    ControlCharacter,
    Approval,
    Running,
    Interrupting,
    Unrecognized,
    Ended,
    Busy,
    NotRunning,
}

/// What the window shows in the Composer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Readiness {
    Ready,
    NotReady { reason: Refusal, side_commands: bool },
}

/// The facts the gate reads, taken under one lock with the write.
pub struct Session {
    pub state: State,
    pub input: InputBox,
    pub dialog: bool,
    /// Since the last hook that may open a dialog, if any came.
    pub request_age_ms: Option<u64>,
    pub interrupting: bool,
}

/// Line endings as `\n`, as a typed prompt has them.
pub fn normalise(text: &str) -> String {
    text.replace("\r\n", "\n").replace('\r', "\n")
}

pub fn check_text(text: &str) -> Result<(), Refusal> {
    if text.trim().is_empty() {
        return Err(Refusal::Empty);
    }
    if text.len() > MAX_PROMPT_BYTES {
        return Err(Refusal::TooLong);
    }
    // A pasted Esc could end the bracketed paste early and turn the rest into keys.
    if text.chars().any(|c| c.is_control() && c != '\n' && c != '\t') {
        return Err(Refusal::ControlCharacter);
    }
    Ok(())
}

/// `/btw` with a question, or `/usage`: Claude Code takes them while a turn runs (SRS-FR-188).
pub fn is_side_command(text: &str) -> bool {
    let text = text.trim();
    if text == "/usage" {
        return true;
    }
    text.strip_prefix("/btw").is_some_and(|question| question.starts_with(char::is_whitespace) && !question.trim().is_empty())
}

/// Whether this hook may mean a dialog is about to be drawn: it asks for approval, or is a Notification
/// of no type.
pub fn hook_may_open_dialog(event: &Value, signal: Option<&HookSignal>) -> bool {
    matches!(signal, Some(HookSignal::ApprovalRequested { .. }))
        || (event["hook_event_name"] == "Notification" && event["notification_type"].as_str().is_none())
}

pub fn readiness(session: &Session) -> Readiness {
    let refused = |reason, side_commands| Readiness::NotReady { reason, side_commands };
    if matches!(session.state, State::Ended | State::Interrupted) {
        return refused(Refusal::Ended, false);
    }
    let request_fresh = session.request_age_ms.is_some_and(|age| age < REQUEST_WINDOW_MS);
    if session.state == State::NeedsApproval || session.dialog || request_fresh {
        return refused(Refusal::Approval, false);
    }
    let empty = session.input == InputBox::Empty;
    if session.interrupting || session.state == State::Running {
        return refused(Refusal::Running, empty && !session.interrupting);
    }
    if empty { Readiness::Ready } else { refused(Refusal::Unrecognized, false) }
}

/// `text` as `normalise` gave it.
pub fn gate(text: &str, session: &Session) -> Result<(), Refusal> {
    check_text(text)?;
    match readiness(session) {
        Readiness::Ready => Ok(()),
        Readiness::NotReady { reason: Refusal::Running, .. } if session.interrupting => Err(Refusal::Interrupting),
        Readiness::NotReady { reason: Refusal::Running, side_commands: true } if is_side_command(text) => Ok(()),
        Readiness::NotReady { reason, .. } => Err(reason),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn session(state: &State, input: &InputBox) -> Session {
        Session { state: *state, input: input.clone(), dialog: false, request_age_ms: None, interrupting: false }
    }

    fn may_open_dialog(event: &Value) -> bool {
        hook_may_open_dialog(event, crate::status::signal_of(event, std::path::Path::new("/w")).as_ref())
    }

    fn typed(text: &str) -> InputBox {
        InputBox::Text(text.into())
    }

    fn refused(reason: Refusal, side_commands: bool) -> Readiness {
        Readiness::NotReady { reason, side_commands }
    }

    #[test]
    fn line_endings_become_line_breaks() {
        assert_eq!(normalise("a\r\nb\rc\nd"), "a\nb\nc\nd");
    }

    #[test]
    fn text_is_checked_for_size_and_characters() {
        assert_eq!(check_text("sửa lỗi\n\trồi chạy test\n\tvà báo"), Ok(()));
        assert_eq!(check_text("   \n "), Err(Refusal::Empty));
        assert_eq!(check_text(&"a".repeat(MAX_PROMPT_BYTES)), Ok(()));
        assert_eq!(check_text(&"a".repeat(MAX_PROMPT_BYTES + 1)), Err(Refusal::TooLong));
        // Bytes, not chars: each "ế" takes 3.
        assert_eq!(check_text(&"ế".repeat(MAX_PROMPT_BYTES / 3 + 1)), Err(Refusal::TooLong));
        for text in ["a\x1b[201~b", "a\rb", "a\x00", "a\x7f", "a\u{9b}"] {
            assert_eq!(check_text(text), Err(Refusal::ControlCharacter), "{text:?}");
        }
    }

    #[test]
    fn side_commands_are_btw_with_a_question_and_usage() {
        for text in ["/btw 2+2", "/btw  2+2 bằng mấy\nvà 3+3", "/usage", " /usage "] {
            assert!(is_side_command(text), "{text:?}");
        }
        for text in ["/btw", "/btw  ", "/usage now", "/compact", "chạy lại test", "/btwx 1"] {
            assert!(!is_side_command(text), "{text:?}");
        }
    }

    #[test]
    fn hooks_that_may_open_a_dialog() {
        for event in [
            json!({"hook_event_name": "PermissionRequest", "tool_name": "Bash"}),
            json!({"hook_event_name": "Notification", "notification_type": "permission_prompt"}),
            json!({"hook_event_name": "Notification", "notification_type": "elicitation_dialog"}),
            json!({"hook_event_name": "Notification", "message": "Claude needs your permission"}),
            json!({"hook_event_name": "PreToolUse", "tool_name": "AskUserQuestion"}),
            json!({"hook_event_name": "PreToolUse", "tool_name": "ExitPlanMode"}),
        ] {
            assert!(may_open_dialog(&event), "{event}");
        }
        for event in [
            json!({"hook_event_name": "PreToolUse", "tool_name": "Read"}),
            json!({"hook_event_name": "PostToolUse", "tool_name": "AskUserQuestion"}),
            json!({"hook_event_name": "Stop"}),
            json!({"hook_event_name": "Notification", "notification_type": "idle_prompt", "message": "Claude is waiting for your input"}),
            json!({"hook_event_name": "Notification", "notification_type": "auth_success"}),
            json!({}),
        ] {
            assert!(!may_open_dialog(&event), "{event}");
        }
    }

    #[test]
    fn an_empty_box_between_turns_is_ready() {
        for state in [State::Ready, State::Done, State::Background, State::Error] {
            assert_eq!(readiness(&session(&state, &InputBox::Empty)), Readiness::Ready, "{state:?}");
        }
    }

    #[test]
    fn text_in_the_box_or_no_box_is_unrecognized() {
        for input in [typed("hello"), InputBox::Missing] {
            assert_eq!(readiness(&session(&State::Done, &input)), refused(Refusal::Unrecognized, false), "{input:?}");
        }
    }

    #[test]
    fn a_dialog_or_a_fresh_request_is_approval() {
        let (done, empty) = (State::Done, InputBox::Empty);
        let mut s = session(&done, &empty);
        s.dialog = true;
        assert_eq!(readiness(&s), refused(Refusal::Approval, false));
        s.dialog = false;
        s.request_age_ms = Some(REQUEST_WINDOW_MS - 1);
        assert_eq!(readiness(&s), refused(Refusal::Approval, false));
        s.request_age_ms = Some(REQUEST_WINDOW_MS);
        assert_eq!(readiness(&s), Readiness::Ready);
        let waiting = State::NeedsApproval;
        assert_eq!(readiness(&session(&waiting, &empty)), refused(Refusal::Approval, false));
    }

    #[test]
    fn a_running_turn_takes_side_commands_over_an_empty_box() {
        let running = State::Running;
        assert_eq!(readiness(&session(&running, &InputBox::Empty)), refused(Refusal::Running, true));
        assert_eq!(readiness(&session(&running, &typed("x"))), refused(Refusal::Running, false));
        assert_eq!(gate("/btw 2+2", &session(&running, &InputBox::Empty)), Ok(()));
        assert_eq!(gate("/usage", &session(&running, &InputBox::Empty)), Ok(()));
        assert_eq!(gate("chạy lại test", &session(&running, &InputBox::Empty)), Err(Refusal::Running));
        assert_eq!(gate("/btw 2+2", &session(&running, &typed("x"))), Err(Refusal::Running));
        let mut s = session(&running, &InputBox::Empty);
        s.dialog = true;
        assert_eq!(gate("/btw 2+2", &s), Err(Refusal::Approval));
    }

    #[test]
    fn an_interrupt_in_progress_takes_nothing() {
        let (running, empty) = (State::Running, InputBox::Empty);
        let mut s = session(&running, &empty);
        s.interrupting = true;
        assert_eq!(readiness(&s), refused(Refusal::Running, false));
        assert_eq!(gate("/btw 2+2", &s), Err(Refusal::Interrupting));
    }

    #[test]
    fn an_ended_session_takes_nothing() {
        for state in [State::Ended, State::Interrupted] {
            assert_eq!(readiness(&session(&state, &InputBox::Empty)), refused(Refusal::Ended, false));
            assert_eq!(gate("hi", &session(&state, &InputBox::Empty)), Err(Refusal::Ended));
        }
    }

    #[test]
    fn the_text_is_checked_before_the_session() {
        let ended = State::Ended;
        assert_eq!(gate(" ", &session(&ended, &InputBox::Empty)), Err(Refusal::Empty));
        assert_eq!(gate("a\x1b", &session(&State::Done, &InputBox::Empty)), Err(Refusal::ControlCharacter));
        assert_eq!(gate("chạy lại test", &session(&State::Done, &InputBox::Empty)), Ok(()));
    }

    #[test]
    fn refusals_reach_the_window_as_snake_case() {
        let codes = [
            (Refusal::Empty, "empty"),
            (Refusal::TooLong, "too_long"),
            (Refusal::ControlCharacter, "control_character"),
            (Refusal::Approval, "approval"),
            (Refusal::Running, "running"),
            (Refusal::Interrupting, "interrupting"),
            (Refusal::Unrecognized, "unrecognized"),
            (Refusal::Ended, "ended"),
            (Refusal::Busy, "busy"),
            (Refusal::NotRunning, "not_running"),
        ];
        for (refusal, code) in codes {
            assert_eq!(serde_json::to_value(refusal).unwrap(), code);
        }
    }
}
