//! The one request a pane can have waiting — a tool permission, a question or a plan, all raised
//! by the `PermissionRequest` hook — and the hook connection that carries its answer.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, Weak};
use std::time::Duration;

use serde::Serialize;
use serde_json::{Value, json};

use crate::dialog_watch::DIALOG_GONE_MS;
use crate::pane_status::StatusOut;
use crate::transcript::tool_arg;

pub const ALLOW_BODY: &str = r#"{"hookSpecificOutput":{"hookEventName":"PermissionRequest","decision":{"behavior":"allow"}}}"#;
pub const DENY_BODY: &str = r#"{"hookSpecificOutput":{"hookEventName":"PermissionRequest","decision":{"behavior":"deny","message":"Denied in Agent Deck."}}}"#;
const SKIPPED: &str = "The user skipped the question.";

const MAX_ANSWER_CHARS: usize = 2000;
const MAX_FEEDBACK_CHARS: usize = 4000;

/// An answer from the window, checked only for its shape; the desk checks it against the waiting request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer {
    Allow,
    Deny,
    /// Question text to answer text.
    Answers(BTreeMap<String, String>),
    Skip,
    Plan(PlanChoice),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanChoice {
    Auto,
    Manual,
    Feedback(String),
}

impl Answer {
    /// None for a malformed answer.
    pub fn parse(value: &Value) -> Option<Answer> {
        let fields = value.as_object()?;
        let only = |key: &str| fields.len() == 1 && fields.contains_key(key);
        if only("decision") {
            return match fields["decision"].as_str()? {
                "allow" => Some(Answer::Allow),
                "deny" => Some(Answer::Deny),
                _ => None,
            };
        }
        if only("skip") {
            return (fields["skip"] == true).then_some(Answer::Skip);
        }
        if only("answers") {
            let given = fields["answers"]
                .as_object()
                .filter(|given| !given.is_empty())?;
            let answers = given
                .iter()
                .map(|(question, answer)| {
                    let answer = answer.as_str().filter(|a| fits_text(a, MAX_ANSWER_CHARS))?;
                    Some((question.clone(), answer.to_string()))
                })
                .collect::<Option<_>>()?;
            return Some(Answer::Answers(answers));
        }
        let choice = match fields.get("plan")?.as_str()? {
            "auto" if only("plan") => PlanChoice::Auto,
            "manual" if only("plan") => PlanChoice::Manual,
            "feedback" if fields.len() == 2 => {
                let message = fields
                    .get("message")?
                    .as_str()
                    .filter(|m| fits_text(m, MAX_FEEDBACK_CHARS))?;
                PlanChoice::Feedback(message.to_string())
            }
            _ => return None,
        };
        Some(Answer::Plan(choice))
    }

    fn fits(&self, kind: &Kind) -> bool {
        match (self, kind) {
            (Answer::Allow | Answer::Deny, Kind::Permission) => true,
            (Answer::Skip, Kind::Question { .. }) => true,
            (Answer::Answers(given), Kind::Question { questions }) => {
                given.len() == questions.len()
                    && questions.iter().all(|q| given.contains_key(&q.question))
            }
            (Answer::Plan(_), Kind::Plan { .. }) => true,
            _ => false,
        }
    }

    /// A bare allow does not close the plan dialog, so a plan always gets its `tool_input` back.
    fn body(&self, tool_input: &Value) -> String {
        let decision = match self {
            Answer::Allow => return ALLOW_BODY.to_string(),
            Answer::Deny => return DENY_BODY.to_string(),
            Answer::Skip => json!({"behavior": "deny", "message": SKIPPED}),
            Answer::Answers(given) => {
                let mut input = tool_input.as_object().cloned().unwrap_or_default();
                input.insert("answers".to_string(), json!(given));
                json!({"behavior": "allow", "updatedInput": input})
            }
            // Measured: a bare allow returns to the mode before plan mode, which may not ask.
            Answer::Plan(PlanChoice::Manual) => json!({
                "behavior": "allow",
                "updatedInput": tool_input,
                "updatedPermissions": [{"type": "setMode", "mode": "default", "destination": "session"}],
            }),
            Answer::Plan(PlanChoice::Auto) => json!({
                "behavior": "allow",
                "updatedInput": tool_input,
                "updatedPermissions": [{"type": "setMode", "mode": "auto", "destination": "session"}],
            }),
            Answer::Plan(PlanChoice::Feedback(message)) => {
                json!({"behavior": "deny", "message": message})
            }
        };
        json!({"hookSpecificOutput": {"hookEventName": "PermissionRequest", "decision": decision}})
            .to_string()
    }
}

fn fits_text(text: &str, max_chars: usize) -> bool {
    !text.trim().is_empty() && text.chars().count() <= max_chars
}

/// What the window may show of a request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RequestView {
    pub n: u64,
    #[serde(flatten)]
    pub kind: Kind,
    pub tool: String,
    pub detail: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Kind {
    Permission,
    Question { questions: Vec<Question> },
    Plan { plan: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Question {
    pub question: String,
    pub header: String,
    pub multi_select: bool,
    pub options: Vec<QuestionOption>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct QuestionOption {
    pub label: String,
    pub description: String,
}

/// Reads only the hook payload, never the screen or the transcript. None for a question or plan
/// whose payload cannot be shown: it stays in Term.
fn describe(event: &Value, workspace: &Path) -> Option<(Kind, String, Option<String>)> {
    let tool = event["tool_name"].as_str().unwrap_or("unknown");
    let input = &event["tool_input"];
    let text = |key: &str| input[key].as_str();
    let (kind, detail) = match tool {
        "AskUserQuestion" => (
            Kind::Question {
                questions: questions(&input["questions"])?,
            },
            None,
        ),
        "ExitPlanMode" => (
            Kind::Plan {
                plan: text("plan")?.to_string(),
            },
            None,
        ),
        "Bash" => (Kind::Permission, text("command").map(str::to_string)),
        _ => (Kind::Permission, tool_arg(tool, input, workspace)),
    };
    Some((kind, tool.to_string(), detail))
}

/// Question texts are the keys of the answers, so they must be unique; options without a label are left out.
fn questions(list: &Value) -> Option<Vec<Question>> {
    let entries = list.as_array().filter(|entries| !entries.is_empty())?;
    let mut questions: Vec<Question> = Vec::with_capacity(entries.len());
    for entry in entries {
        let text = entry["question"].as_str().filter(|text| !text.is_empty())?;
        if questions.iter().any(|q| q.question == text) {
            return None;
        }
        let options: Vec<QuestionOption> = entry["options"]
            .as_array()?
            .iter()
            .filter_map(|option| {
                let label = option["label"]
                    .as_str()
                    .filter(|label| !label.trim().is_empty())?;
                let description = option["description"].as_str().unwrap_or_default();
                Some(QuestionOption {
                    label: label.to_string(),
                    description: description.to_string(),
                })
            })
            .collect();
        if options.is_empty() {
            return None;
        }
        questions.push(Question {
            question: text.to_string(),
            header: entry["header"].as_str().unwrap_or_default().to_string(),
            multi_select: entry["multiSelect"].as_bool().unwrap_or(false),
            options,
        });
    }
    Some(questions)
}

/// An answer handed to the held hook connection; `written` tells the answerer whether it got there.
pub struct Delivery {
    pub body: String,
    written: Sender<bool>,
}

impl Delivery {
    pub fn written(self, ok: bool) {
        let _ = self.written.send(ok);
    }
}

pub enum Wake {
    Answer(Delivery),
    Withdrawn,
    Waiting,
}

/// Held by the connection of a `PermissionRequest` hook. Dropping it withdraws its request.
pub struct Waiter {
    answers: Receiver<Delivery>,
    desk: Weak<Shared>,
    n: u64,
}

impl Waiter {
    /// Blocks for at most `slice`.
    pub fn wait(&self, slice: Duration) -> Wake {
        match self.answers.recv_timeout(slice) {
            Ok(delivery) => Wake::Answer(delivery),
            Err(RecvTimeoutError::Timeout) => Wake::Waiting,
            Err(RecvTimeoutError::Disconnected) => Wake::Withdrawn,
        }
    }
}

impl Drop for Waiter {
    fn drop(&mut self) {
        if let Some(desk) = self.desk.upgrade() {
            desk.withdraw_if(|w| w.view.n == self.n);
        }
    }
}

/// The number is not the waiting request's, or the answer does not fit its kind (SRS-FR-165).
#[derive(Debug, PartialEq, Eq)]
pub struct RequestChanged;

struct Waiting {
    view: RequestView,
    /// With `tool_name` and `tool_input`, tells its call: `PermissionRequest` has no `tool_use_id`.
    agent_id: Value,
    tool_name: Value,
    /// The base of a question's or plan's `updatedInput`.
    tool_input: Value,
    opened_at: u64,
    delivery: Sender<Delivery>,
}

struct State {
    next: u64,
    waiting: Option<Waiting>,
    /// The pane's process ended: nothing opens and nothing is sent any more.
    closed: bool,
}

struct Shared {
    state: Mutex<State>,
    workspace: PathBuf,
    out: Arc<dyn StatusOut>,
}

impl Shared {
    /// Sent under the lock, so the window's view never disagrees with the desk.
    fn put(&self, state: &mut State, waiting: Option<Waiting>) {
        state.waiting = waiting;
        self.send(state);
    }

    fn send(&self, state: &State) {
        if !state.closed {
            let view = state.waiting.as_ref().map(|w| &w.view);
            self.out.send_json(json!({ "request": view }).to_string());
        }
    }

    fn withdraw_if(&self, wanted: impl FnOnce(&Waiting) -> bool) {
        let mut state = self.state.lock().unwrap();
        if state.waiting.as_ref().is_some_and(wanted) {
            self.put(&mut state, None);
        }
    }
}

/// One pane's requests (SRS-FR-163): numbered from 1, never reused, at most one waiting.
pub struct PermissionDesk(Arc<Shared>);

impl PermissionDesk {
    pub fn new(workspace: &Path, out: Arc<dyn StatusOut>) -> Self {
        PermissionDesk(Arc::new(Shared {
            state: Mutex::new(State {
                next: 1,
                waiting: None,
                closed: false,
            }),
            workspace: workspace.to_path_buf(),
            out,
        }))
    }

    /// The next request; the one waiting before it is withdrawn, so its hook prints nothing.
    pub fn open(&self, event: &Value, now: u64) -> Option<Waiter> {
        let (kind, tool, detail) = describe(event, &self.0.workspace)?;
        let mut state = self.0.state.lock().unwrap();
        if state.closed {
            return None;
        }
        let n = state.next;
        state.next += 1;
        let (delivery, answers) = mpsc::channel();
        let view = RequestView {
            n,
            kind,
            tool,
            detail,
        };
        self.0.put(
            &mut state,
            Some(Waiting {
                view,
                agent_id: event["agent_id"].clone(),
                tool_name: event["tool_name"].clone(),
                tool_input: event["tool_input"].clone(),
                opened_at: now,
                delivery,
            }),
        );
        Some(Waiter {
            answers,
            desk: Arc::downgrade(&self.0),
            n,
        })
    }

    /// Only the waiting request, once, with an answer of its kind. The receiver says whether the
    /// hook's connection took the answer.
    pub fn answer(&self, n: u64, answer: Answer) -> Result<Receiver<bool>, RequestChanged> {
        let mut state = self.0.state.lock().unwrap();
        let fits = state
            .waiting
            .as_ref()
            .is_some_and(|w| w.view.n == n && answer.fits(&w.view.kind));
        if !fits {
            return Err(RequestChanged);
        }
        let waiting = state.waiting.take().expect("checked above");
        self.0.put(&mut state, None);
        let (written, result) = mpsc::channel();
        let body = answer.body(&waiting.tool_input);
        waiting
            .delivery
            .send(Delivery { body, written })
            .map_err(|_| RequestChanged)?;
        Ok(result)
    }

    pub fn withdraw(&self) {
        self.0.withdraw_if(|_| true);
    }

    /// A tool hook of the waiting request's own call; another call's leaves it waiting.
    pub fn call_ended(&self, event: &Value) {
        self.0.withdraw_if(|w| {
            event["agent_id"] == w.agent_id
                && event["tool_name"] == w.tool_name
                && event["tool_input"] == w.tool_input
        });
    }

    /// The dialog on the screen until `shown_until` left: answered in Term, the "No" option included.
    /// It is this request's only when it showed `DIALOG_GONE_MS` after the request opened, as the
    /// previous call's dialog can take that long to leave.
    pub fn dialog_left(&self, shown_until: u64) {
        self.0
            .withdraw_if(|w| shown_until.saturating_sub(w.opened_at) >= DIALOG_GONE_MS);
    }

    pub fn close(&self) {
        let mut state = self.0.state.lock().unwrap();
        if state.waiting.is_some() {
            self.0.put(&mut state, None);
        }
        state.closed = true;
    }

    /// For a window that just subscribed to the pane.
    pub fn send_current(&self) {
        self.0.send(&self.0.state.lock().unwrap());
    }

    pub fn current(&self) -> Option<RequestView> {
        self.0
            .state
            .lock()
            .unwrap()
            .waiting
            .as_ref()
            .map(|w| w.view.clone())
    }
}

#[cfg(test)]
pub(crate) mod test_support {
    use std::sync::Mutex;

    use super::*;

    /// Collects what the desk sends on the pane channel.
    #[derive(Default)]
    pub struct Sent(pub Mutex<Vec<Value>>);

    impl StatusOut for Sent {
        fn send_json(&self, json: String) {
            self.0
                .lock()
                .unwrap()
                .push(serde_json::from_str(&json).unwrap());
        }
    }

    impl Sent {
        pub fn take(&self) -> Vec<Value> {
            std::mem::take(&mut *self.0.lock().unwrap())
        }
    }

    pub fn desk() -> (PermissionDesk, Arc<Sent>) {
        let sent = Arc::new(Sent::default());
        (
            PermissionDesk::new(Path::new(WORKSPACE), sent.clone()),
            sent,
        )
    }

    #[cfg(windows)]
    pub const WORKSPACE: &str = r"C:\w\app";
    #[cfg(not(windows))]
    pub const WORKSPACE: &str = "/w/app";

    pub fn request(tool: &str, input: Value) -> Value {
        json!({"hook_event_name": "PermissionRequest", "tool_name": tool, "tool_input": input})
    }

    pub fn bash(command: &str) -> Value {
        request("Bash", json!({"command": command}))
    }

    /// "Dùng thư viện nào?" (zod, yup) and the multiple choice "Chạy test ở đâu?" (local, ci).
    pub fn two_questions() -> Value {
        json!({"questions": [
            {"question": "Dùng thư viện nào?", "header": "Thư viện", "options": [{"label": "zod", "description": "schema"}, {"label": "yup"}]},
            {"question": "Chạy test ở đâu?", "multiSelect": true, "options": [{"label": "local", "description": ""}, {"label": "ci"}]},
        ]})
    }

    /// Plays the hook connection: waits for the answer, reports the write as `write_ok` and
    /// hands back the body, or None for a withdrawn request.
    pub fn serve(waiter: Waiter, write_ok: bool) -> mpsc::Receiver<Option<String>> {
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            loop {
                match waiter.wait(Duration::from_millis(20)) {
                    Wake::Waiting => {}
                    Wake::Withdrawn => return tx.send(None).unwrap(),
                    Wake::Answer(delivery) => {
                        let body = delivery.body.clone();
                        delivery.written(write_ok);
                        return tx.send(Some(body)).unwrap();
                    }
                }
            }
        });
        rx
    }
}

#[cfg(test)]
mod tests {
    use super::test_support::*;
    use super::*;

    fn got(waiter: &Waiter) -> Wake {
        waiter.wait(Duration::from_millis(50))
    }

    fn n_of(desk: &PermissionDesk) -> Option<u64> {
        desk.current().map(|v| v.n)
    }

    fn parse(answer: Value) -> Answer {
        Answer::parse(&answer).unwrap_or_else(|| panic!("not an answer: {answer}"))
    }

    fn decision(decision: Value) -> Value {
        json!({"hookSpecificOutput": {"hookEventName": "PermissionRequest", "decision": decision}})
    }

    /// Opens `event` as #1, answers it and hands back the body its hook printed.
    fn delivered(event: Value, answer: Value) -> Value {
        let (desk, _) = desk();
        let served = serve(desk.open(&event, 0).unwrap(), true);
        desk.answer(1, parse(answer)).expect("accepted");
        let body = served
            .recv_timeout(Duration::from_secs(2))
            .unwrap()
            .expect("answered");
        serde_json::from_str(&body).unwrap()
    }

    fn path(relative: &str) -> String {
        relative
            .split('/')
            .fold(PathBuf::from(WORKSPACE), |p, part| p.join(part))
            .to_string_lossy()
            .into_owned()
    }

    #[test]
    fn numbers_start_at_1_per_desk_and_are_never_reused() {
        let (a, _) = desk();
        let (b, _) = desk();
        let first = a.open(&bash("one"), 0).unwrap();
        let _other = b.open(&bash("other"), 0).unwrap();
        assert_eq!((n_of(&a), n_of(&b)), (Some(1), Some(1)));
        a.answer(1, Answer::Allow).unwrap();
        drop(first);
        let _second = a.open(&bash("two"), 0).unwrap();
        assert_eq!(n_of(&a), Some(2));
        a.withdraw();
        let _third = a.open(&bash("three"), 0).unwrap();
        assert_eq!(n_of(&a), Some(3));
    }

    #[test]
    fn a_bash_request_shows_its_whole_command() {
        let (desk, sent) = desk();
        let _w = desk.open(&bash("rm -rf dist\necho done"), 0).unwrap();
        let expected = json!({"request": {"n": 1, "kind": "permission", "tool": "Bash", "detail": "rm -rf dist\necho done"}});
        assert_eq!(sent.take(), [expected]);
    }

    #[test]
    fn a_file_tool_shows_its_path_relative_to_the_workspace() {
        let (desk, _) = desk();
        for (tool, field) in [
            ("Write", "file_path"),
            ("Edit", "file_path"),
            ("MultiEdit", "file_path"),
            ("Read", "file_path"),
            ("NotebookEdit", "notebook_path"),
        ] {
            let _w = desk
                .open(
                    &request(
                        tool,
                        json!({field: path("src/main.rs"), "content": "secret"}),
                    ),
                    0,
                )
                .unwrap();
            let view = desk.current().unwrap();
            let expected = Path::new("src")
                .join("main.rs")
                .to_string_lossy()
                .into_owned();
            assert_eq!(
                (view.tool.as_str(), view.detail),
                (tool, Some(expected)),
                "{tool}"
            );
        }
        let outside = if cfg!(windows) {
            r"D:\elsewhere\a.txt"
        } else {
            "/elsewhere/a.txt"
        };
        let _w = desk
            .open(&request("Edit", json!({"file_path": outside})), 0)
            .unwrap();
        assert_eq!(desk.current().unwrap().detail.as_deref(), Some(outside));
    }

    #[test]
    fn a_search_or_fetch_shows_what_it_looks_for() {
        let (desk, _) = desk();
        for (tool, input, expected) in [
            (
                "WebFetch",
                json!({"url": "https://x.dev/a"}),
                "https://x.dev/a",
            ),
            ("WebSearch", json!({"query": "tauri hooks"}), "tauri hooks"),
            ("Grep", json!({"pattern": "fn main"}), "fn main"),
            ("Glob", json!({"pattern": "src/**/*.rs"}), "src/**/*.rs"),
        ] {
            let _w = desk.open(&request(tool, input), 0).unwrap();
            assert_eq!(
                desk.current().unwrap().detail.as_deref(),
                Some(expected),
                "{tool}"
            );
        }
    }

    #[test]
    fn other_tools_and_missing_fields_have_no_detail() {
        let (desk, sent) = desk();
        let mut held = Vec::new();
        for event in [
            request("TodoWrite", json!({"todos": []})),
            request("Bash", json!({"command": 7})),
            json!({"hook_event_name": "PermissionRequest"}),
        ] {
            held.push(desk.open(&event, 0).unwrap());
            assert_eq!(desk.current().unwrap().detail, None, "{event}");
        }
        assert_eq!(
            sent.take().last().unwrap()["request"],
            json!({"n": 3, "kind": "permission", "tool": "unknown", "detail": null})
        );
    }

    #[test]
    fn a_question_carries_every_question_with_header_options_and_multiple_choice() {
        let (desk, sent) = desk();
        let _w = desk
            .open(&request("AskUserQuestion", two_questions()), 0)
            .unwrap();
        let expected = json!({"request": {"n": 1, "kind": "question", "tool": "AskUserQuestion", "detail": null, "questions": [
            {"question": "Dùng thư viện nào?", "header": "Thư viện", "multiSelect": false,
             "options": [{"label": "zod", "description": "schema"}, {"label": "yup", "description": ""}]},
            {"question": "Chạy test ở đâu?", "header": "", "multiSelect": true,
             "options": [{"label": "local", "description": ""}, {"label": "ci", "description": ""}]},
        ]}});
        assert_eq!(sent.take(), [expected]);
    }

    #[test]
    fn a_plan_carries_its_text() {
        let (desk, sent) = desk();
        let _w = desk
            .open(
                &request("ExitPlanMode", json!({"plan": "# Plan\n1. Viết test"})),
                0,
            )
            .unwrap();
        let expected = json!({"request": {"n": 1, "kind": "plan", "tool": "ExitPlanMode", "detail": null, "plan": "# Plan\n1. Viết test"}});
        assert_eq!(sent.take(), [expected]);
    }

    #[test]
    fn a_malformed_question_or_plan_opens_nothing() {
        let opts = json!([{"label": "a"}]);
        let questions = [
            json!({}),
            json!({"questions": []}),
            json!({"questions": [{"question": "Q?"}]}),
            json!({"questions": [{"question": "Q?", "options": [{"label": " "}]}]}),
            json!({"questions": [{"options": opts}]}),
            json!({"questions": [{"question": "Q?", "options": opts}, {"question": "Q?", "options": opts}]}),
        ];
        let (desk, sent) = desk();
        for input in questions {
            assert!(
                desk.open(&request("AskUserQuestion", input.clone()), 0)
                    .is_none(),
                "{input}"
            );
        }
        for input in [json!({}), json!({"plan": 7})] {
            assert!(
                desk.open(&request("ExitPlanMode", input.clone()), 0)
                    .is_none(),
                "{input}"
            );
        }
        assert_eq!(desk.current(), None);
        assert!(sent.take().is_empty());
    }

    #[test]
    fn a_newer_request_replaces_the_older_whose_hook_gets_nothing() {
        let (desk, sent) = desk();
        let old = desk.open(&bash("old"), 0).unwrap();
        let new = desk.open(&bash("new"), 0).unwrap();
        assert!(matches!(got(&old), Wake::Withdrawn));
        assert!(matches!(got(&new), Wake::Waiting));
        assert_eq!(desk.answer(1, Answer::Allow).err(), Some(RequestChanged));
        assert_eq!(n_of(&desk), Some(2));
        let ns: Vec<Value> = sent
            .take()
            .iter()
            .map(|m| m["request"]["n"].clone())
            .collect();
        assert_eq!(ns, [json!(1), json!(2)]);
    }

    #[test]
    fn answering_hands_the_body_to_the_hook_and_clears_the_request() {
        for (answer, body) in [(Answer::Allow, ALLOW_BODY), (Answer::Deny, DENY_BODY)] {
            let (desk, sent) = desk();
            let served = serve(desk.open(&bash("x"), 0).unwrap(), true);
            let written = desk.answer(1, answer).expect("current");
            assert_eq!(
                served
                    .recv_timeout(Duration::from_secs(2))
                    .unwrap()
                    .as_deref(),
                Some(body)
            );
            assert_eq!(written.recv_timeout(Duration::from_secs(2)), Ok(true));
            assert_eq!(desk.current(), None);
            assert_eq!(sent.take().last().unwrap(), &json!({"request": null}));
        }
    }

    #[test]
    fn the_allow_and_deny_bodies_are_claude_codes_decisions() {
        assert_eq!(
            serde_json::from_str::<Value>(ALLOW_BODY).unwrap(),
            decision(json!({"behavior": "allow"}))
        );
        assert_eq!(
            serde_json::from_str::<Value>(DENY_BODY).unwrap(),
            decision(json!({"behavior": "deny", "message": "Denied in Agent Deck."}))
        );
    }

    #[test]
    fn a_failed_write_is_reported() {
        let (desk, _) = desk();
        let served = serve(desk.open(&bash("x"), 0).unwrap(), false);
        let written = desk.answer(1, Answer::Allow).unwrap();
        served.recv_timeout(Duration::from_secs(2)).unwrap();
        assert_eq!(written.recv_timeout(Duration::from_secs(2)), Ok(false));
    }

    #[test]
    fn only_the_first_answer_counts() {
        let (desk, _) = desk();
        let waiter = desk.open(&bash("x"), 0).unwrap();
        assert!(desk.answer(1, Answer::Deny).is_ok());
        assert_eq!(desk.answer(1, Answer::Allow).err(), Some(RequestChanged));
        let Wake::Answer(delivery) = got(&waiter) else {
            panic!("no answer")
        };
        assert_eq!(delivery.body, DENY_BODY);
    }

    #[test]
    fn a_stale_or_unknown_number_is_refused_and_the_request_keeps_waiting() {
        let (desk, _) = desk();
        let _old = desk.open(&bash("x"), 0).unwrap();
        let waiter = desk.open(&bash("y"), 0).unwrap();
        for stale in [0, 1, 3, u64::MAX] {
            assert_eq!(
                desk.answer(stale, Answer::Allow).err(),
                Some(RequestChanged),
                "{stale}"
            );
        }
        assert!(matches!(got(&waiter), Wake::Waiting));
        assert_eq!(n_of(&desk), Some(2));
    }

    #[test]
    fn an_answer_of_the_wrong_kind_is_refused_and_the_request_keeps_waiting() {
        let cases = [
            (
                bash("ls"),
                vec![
                    json!({"skip": true}),
                    json!({"plan": "auto"}),
                    json!({"answers": {"Dùng thư viện nào?": "zod"}}),
                ],
            ),
            (
                request("AskUserQuestion", two_questions()),
                vec![
                    json!({"decision": "allow"}),
                    json!({"decision": "deny"}),
                    json!({"plan": "manual"}),
                ],
            ),
            (
                request("ExitPlanMode", json!({"plan": "P"})),
                vec![
                    json!({"decision": "allow"}),
                    json!({"decision": "deny"}),
                    json!({"skip": true}),
                ],
            ),
        ];
        for (event, answers) in cases {
            let (desk, _) = desk();
            let waiter = desk.open(&event, 0).unwrap();
            for answer in answers {
                assert_eq!(
                    desk.answer(1, parse(answer.clone())).err(),
                    Some(RequestChanged),
                    "{answer}"
                );
                assert_eq!(n_of(&desk), Some(1), "{answer}");
            }
            assert!(matches!(got(&waiter), Wake::Waiting));
        }
    }

    #[test]
    fn answers_must_answer_exactly_the_questions_asked() {
        let (desk, _) = desk();
        let _w = desk
            .open(&request("AskUserQuestion", two_questions()), 0)
            .unwrap();
        for answers in [
            json!({"Dùng thư viện nào?": "zod"}),
            json!({"Dùng thư viện nào?": "zod", "Chạy test ở đâu?": "ci", "Khác?": "x"}),
            json!({"Dùng thư viện nào?": "zod", "Chạy ở đâu?": "ci"}),
        ] {
            assert_eq!(
                desk.answer(1, parse(json!({"answers": answers}))).err(),
                Some(RequestChanged),
                "{answers}"
            );
        }
        assert_eq!(n_of(&desk), Some(1));
    }

    #[test]
    fn answers_reach_the_hook_as_the_tool_input_plus_answers() {
        let got = delivered(
            request("AskUserQuestion", two_questions()),
            json!({"answers": {"Dùng thư viện nào?": "valibot", "Chạy test ở đâu?": "local, ci"}}),
        );
        let mut input = two_questions();
        input["answers"] =
            json!({"Dùng thư viện nào?": "valibot", "Chạy test ở đâu?": "local, ci"});
        assert_eq!(
            got,
            decision(json!({"behavior": "allow", "updatedInput": input}))
        );
    }

    #[test]
    fn skip_denies_the_question() {
        let got = delivered(
            request("AskUserQuestion", two_questions()),
            json!({"skip": true}),
        );
        assert_eq!(
            got,
            decision(json!({"behavior": "deny", "message": "The user skipped the question."}))
        );
    }

    #[test]
    fn plan_choices_reach_the_hook_in_claude_codes_format() {
        let plan = || request("ExitPlanMode", json!({"plan": "P"}));
        assert_eq!(
            delivered(plan(), json!({"plan": "manual"})),
            decision(json!({
                "behavior": "allow",
                "updatedInput": {"plan": "P"},
                "updatedPermissions": [{"type": "setMode", "mode": "default", "destination": "session"}],
            }))
        );
        assert_eq!(
            delivered(plan(), json!({"plan": "auto"})),
            decision(json!({
                "behavior": "allow",
                "updatedInput": {"plan": "P"},
                "updatedPermissions": [{"type": "setMode", "mode": "auto", "destination": "session"}],
            }))
        );
        assert_eq!(
            delivered(plan(), json!({"plan": "feedback", "message": "thêm test"})),
            decision(json!({"behavior": "deny", "message": "thêm test"}))
        );
    }

    #[test]
    fn answer_shapes_parse() {
        assert_eq!(
            Answer::parse(&json!({"decision": "allow"})),
            Some(Answer::Allow)
        );
        assert_eq!(
            Answer::parse(&json!({"decision": "deny"})),
            Some(Answer::Deny)
        );
        assert_eq!(Answer::parse(&json!({"skip": true})), Some(Answer::Skip));
        assert_eq!(
            Answer::parse(&json!({"plan": "auto"})),
            Some(Answer::Plan(PlanChoice::Auto))
        );
        assert_eq!(
            Answer::parse(&json!({"plan": "manual"})),
            Some(Answer::Plan(PlanChoice::Manual))
        );
        assert_eq!(
            Answer::parse(&json!({"plan": "feedback", "message": "thêm test"})),
            Some(Answer::Plan(PlanChoice::Feedback("thêm test".into())))
        );
        let longest = "é".repeat(2000);
        let answers = Answer::parse(&json!({"answers": {"Q?": "a \"b\"\n}", "R?": longest}}));
        let expected = BTreeMap::from([
            ("Q?".to_string(), "a \"b\"\n}".to_string()),
            ("R?".to_string(), longest),
        ]);
        assert_eq!(answers, Some(Answer::Answers(expected)));
        assert!(Answer::parse(&json!({"plan": "feedback", "message": "x".repeat(4000)})).is_some());
    }

    #[test]
    fn malformed_answers_do_not_parse() {
        for bad in [
            json!(null),
            json!("allow"),
            json!({}),
            json!({"decision": "maybe"}),
            json!({"decision": true}),
            json!({"decision": "allow", "skip": true}),
            json!({"skip": false}),
            json!({"answers": {}}),
            json!({"answers": []}),
            json!({"answers": {"Q?": ""}}),
            json!({"answers": {"Q?": "  "}}),
            json!({"answers": {"Q?": 1}}),
            json!({"answers": {"Q?": "x".repeat(2001)}}),
            json!({"plan": "later"}),
            json!({"plan": "feedback"}),
            json!({"plan": "feedback", "message": " "}),
            json!({"plan": "feedback", "message": "x".repeat(4001)}),
            json!({"plan": "auto", "message": "x"}),
        ] {
            assert_eq!(Answer::parse(&bad), None, "{bad}");
        }
    }

    #[test]
    fn withdrawing_tells_the_hook_and_the_window_and_later_answers_are_refused() {
        let (desk, sent) = desk();
        let waiter = desk.open(&bash("x"), 0).unwrap();
        sent.take();
        desk.withdraw();
        assert!(matches!(got(&waiter), Wake::Withdrawn));
        assert_eq!(desk.answer(1, Answer::Allow).err(), Some(RequestChanged));
        assert_eq!(sent.take(), [json!({"request": null})]);
    }

    #[test]
    fn withdrawing_with_nothing_waiting_sends_nothing() {
        let (desk, sent) = desk();
        desk.withdraw();
        desk.dialog_left(DIALOG_GONE_MS);
        assert!(sent.take().is_empty());
    }

    #[test]
    fn a_hook_connection_that_goes_away_withdraws_only_its_own_request() {
        let (desk, sent) = desk();
        drop(desk.open(&bash("a"), 0).unwrap());
        assert_eq!(desk.current(), None);
        assert_eq!(sent.take().last().unwrap(), &json!({"request": null}));

        let old = desk.open(&bash("b"), 0).unwrap();
        let _new = desk.open(&bash("c"), 0).unwrap();
        drop(old);
        assert_eq!(n_of(&desk), Some(3));
    }

    #[test]
    fn the_dialog_leaving_withdraws_only_once_it_showed_dialog_gone_ms_after_the_request() {
        let (desk, _) = desk();
        let waiter = desk.open(&bash("x"), 1000).unwrap();
        desk.dialog_left(900);
        desk.dialog_left(1000 + DIALOG_GONE_MS - 1);
        assert_eq!(n_of(&desk), Some(1), "the previous call's dialog");
        desk.dialog_left(1000 + DIALOG_GONE_MS);
        assert_eq!(desk.current(), None);
        assert!(matches!(got(&waiter), Wake::Withdrawn));
    }

    #[test]
    fn a_closed_desk_withdraws_opens_nothing_and_sends_nothing_more() {
        let (desk, sent) = desk();
        let waiter = desk.open(&bash("x"), 0).unwrap();
        sent.take();
        desk.close();
        assert!(matches!(got(&waiter), Wake::Withdrawn));
        assert_eq!(sent.take(), [json!({"request": null})]);
        assert!(desk.open(&bash("y"), 0).is_none());
        desk.withdraw();
        desk.send_current();
        assert!(sent.take().is_empty());
    }

    #[test]
    fn a_waiter_outliving_its_desk_is_withdrawn() {
        let (desk, _) = desk();
        let waiter = desk.open(&bash("a"), 0).unwrap();
        drop(desk);
        assert!(matches!(got(&waiter), Wake::Withdrawn));
    }

    #[test]
    fn a_new_subscriber_gets_the_current_request() {
        let (desk, sent) = desk();
        desk.send_current();
        assert_eq!(sent.take(), [json!({"request": null})]);
        let _w = desk.open(&bash("ls"), 0).unwrap();
        sent.take();
        desk.send_current();
        assert_eq!(
            sent.take(),
            [json!({"request": {"n": 1, "kind": "permission", "tool": "Bash", "detail": "ls"}})]
        );
    }
}
