//! A pane's Activity Bar state, fed by its hook events and its status line input,
//! sent as `{"activity"}` on the pane channel on every change (SRS-FR-152).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use serde_json::{Value, json};

use crate::hooks::HookSink;
use crate::pane_status::StatusOut;
use crate::transcript::tool_arg;

struct Tool {
    id: String,
    name: String,
    arg: Option<String>,
}

pub struct Activity {
    cwd: PathBuf,
    /// The main thread's tools still running, oldest first: one message can start several at once.
    tools: Vec<Tool>,
    context: Option<u8>,
    shells: BTreeSet<String>,
    subagents: BTreeSet<String>,
    monitors: BTreeSet<String>,
    workflows: BTreeSet<String>,
}

impl Activity {
    pub fn new(cwd: &Path) -> Self {
        Activity {
            cwd: cwd.to_path_buf(),
            tools: Vec::new(),
            context: None,
            shells: BTreeSet::new(),
            subagents: BTreeSet::new(),
            monitors: BTreeSet::new(),
            workflows: BTreeSet::new(),
        }
    }

    /// The `{"activity"}` message when the event changed it.
    pub fn apply_hook(&mut self, event: &Value) -> Option<Value> {
        let before = self.snapshot();
        let tool_use_id = event["tool_use_id"].as_str().unwrap_or_default();
        // A subagent's own tools run under the main thread's Agent call, which stays the one shown.
        let main_thread = event["agent_id"].is_null();
        match event["hook_event_name"].as_str().unwrap_or_default() {
            "PreToolUse" => {
                let input = &event["tool_input"];
                let name = event["tool_name"].as_str().unwrap_or_default();
                // BashOutput and TaskOutput name a shell too, but only read it.
                if matches!(name, "KillShell" | "TaskStop") {
                    for key in ["shell_id", "bash_id", "task_id"] {
                        if let Some(id) = input[key].as_str() {
                            self.shells.remove(id);
                            self.monitors.remove(id);
                            self.workflows.remove(id);
                        }
                    }
                }
                if main_thread {
                    self.tools.retain(|t| t.id != tool_use_id);
                    self.tools.push(Tool {
                        id: tool_use_id.to_string(),
                        name: name.to_string(),
                        arg: tool_arg(name, input, &self.cwd),
                    });
                }
            }
            "PostToolUse" | "PostToolUseFailure" | "PermissionDenied" => {
                let response = &event["tool_response"];
                if let Some(id) = response["backgroundTaskId"].as_str() {
                    self.shells.insert(id.to_string());
                }
                if let Some(id) = response["taskId"].as_str() {
                    match event["tool_name"].as_str() {
                        Some("Monitor") => self.monitors.insert(id.to_string()),
                        Some("Workflow") => self.workflows.insert(id.to_string()),
                        _ => false,
                    };
                }
                self.tools.retain(|t| t.id != tool_use_id);
            }
            "UserPromptSubmit" | "StopFailure" => self.tools.clear(),
            "Stop" => {
                self.tools.clear();
                self.set_background(event, true);
            }
            "SubagentStart" => {
                if let Some(id) = event["agent_id"].as_str() {
                    self.subagents.insert(id.to_string());
                }
            }
            "SubagentStop" => {
                if let Some(id) = event["agent_id"].as_str() {
                    self.subagents.remove(id);
                }
                // Its list still holds the subagent that is stopping, so its subagents are not read.
                self.set_background(event, false);
            }
            "SessionStart" if event["source"] == "clear" => {
                self.tools.clear();
                self.subagents.clear();
                self.context = None;
            }
            _ => {}
        }
        self.changed_from(before)
    }

    /// The `{"activity"}` message when the status line input changed it.
    pub fn apply_status_line(&mut self, input: &Value) -> Option<Value> {
        let before = self.snapshot();
        if let Some(used) = input["context_window"]["used_percentage"].as_f64() {
            self.context = Some(used.round().clamp(0.0, 100.0) as u8);
        }
        self.changed_from(before)
    }

    /// A task that ended by itself is only dropped here: no hook fires for it (SRS A-17).
    fn set_background(&mut self, event: &Value, with_subagents: bool) {
        let Some(tasks) = event["background_tasks"].as_array() else {
            return;
        };
        let running = |kind: &str| -> BTreeSet<String> {
            tasks
                .iter()
                .filter(|t| t["type"] == kind && t["status"] == "running")
                .filter_map(|t| t["id"].as_str().map(str::to_string))
                .collect()
        };
        self.shells = running("shell");
        self.monitors = running("monitor");
        self.workflows = running("workflow");
        if with_subagents {
            self.subagents = running("subagent");
        }
    }

    fn has_background(&self) -> bool {
        [
            &self.shells,
            &self.subagents,
            &self.monitors,
            &self.workflows,
        ]
        .iter()
        .any(|tasks| !tasks.is_empty())
    }

    fn changed_from(&self, before: Value) -> Option<Value> {
        let now = self.snapshot();
        (now != before).then_some(now)
    }

    fn snapshot(&self) -> Value {
        let tool = self.tools.last();
        json!({"activity": {
            "tool": tool.map(|t| t.name.clone()),
            "arg": tool.and_then(|t| t.arg.clone()),
            "context": self.context,
            "shells": self.shells.len(),
            "subagents": self.subagents.len(),
            "monitors": self.monitors.len(),
            "workflows": self.workflows.len(),
        }})
    }
}

/// Ties a pane's `Activity` to its channel; sending under the lock keeps the order.
pub struct PaneActivity {
    state: Mutex<Activity>,
    out: Arc<dyn StatusOut>,
}

impl PaneActivity {
    pub fn new(cwd: &Path, out: Arc<dyn StatusOut>) -> Self {
        PaneActivity {
            state: Mutex::new(Activity::new(cwd)),
            out,
        }
    }

    /// Whether any background task is left after the event.
    pub fn hook(&self, event: &Value) -> bool {
        let mut state = self.state.lock().unwrap();
        if let Some(message) = state.apply_hook(event) {
            self.out.send_json(message.to_string());
        }
        state.has_background()
    }

    pub fn status_line(&self, input: &Value) {
        let mut state = self.state.lock().unwrap();
        if let Some(message) = state.apply_status_line(input) {
            self.out.send_json(message.to_string());
        }
    }
}

/// The sink of a pane's status line token: its input has no `hook_event_name`.
pub struct StatusLineSink(pub Arc<PaneActivity>);

impl HookSink for StatusLineSink {
    fn hook(&self, event: Value) {
        self.0.status_line(&event);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn activity() -> Activity {
        Activity::new(Path::new("/w"))
    }

    fn snap(
        tool: Option<&str>,
        arg: Option<&str>,
        context: Option<u8>,
        shells: usize,
        subagents: usize,
    ) -> Option<Value> {
        Some(json!({"activity": {
            "tool": tool, "arg": arg, "context": context,
            "shells": shells, "subagents": subagents, "monitors": 0, "workflows": 0,
        }}))
    }

    fn counts(a: &Activity) -> [u64; 4] {
        let s = a.snapshot();
        ["shells", "subagents", "monitors", "workflows"].map(|k| s["activity"][k].as_u64().unwrap())
    }

    fn pre(id: &str, name: &str, input: Value) -> Value {
        json!({
            "hook_event_name": "PreToolUse",
            "session_id": "s1",
            "transcript_path": "/p/s1.jsonl",
            "tool_name": name,
            "tool_input": input,
            "tool_use_id": id,
        })
    }

    fn post(id: &str, response: Value) -> Value {
        json!({
            "hook_event_name": "PostToolUse",
            "session_id": "s1",
            "transcript_path": "/p/s1.jsonl",
            "tool_name": "Bash",
            "tool_use_id": id,
            "tool_response": response,
        })
    }

    fn event(name: &str, extra: Value) -> Value {
        let mut event = json!({"hook_event_name": name, "session_id": "s1"});
        for (k, v) in extra.as_object().unwrap() {
            event[k] = v.clone();
        }
        event
    }

    fn npm_test() -> Value {
        pre(
            "toolu_1",
            "Bash",
            json!({"command": "npm test", "description": "Run the tests"}),
        )
    }

    #[test]
    fn pre_tool_use_sets_the_tool_and_its_post_clears_it() {
        let mut a = activity();
        assert_eq!(
            a.apply_hook(&npm_test()),
            snap(Some("Bash"), Some("npm test"), None, 0, 0)
        );
        let done = post(
            "toolu_1",
            json!({"stdout": "ok", "stderr": "", "interrupted": false}),
        );
        assert_eq!(a.apply_hook(&done), snap(None, None, None, 0, 0));
    }

    #[test]
    fn post_of_another_tool_keeps_the_running_one() {
        let mut a = activity();
        a.apply_hook(&npm_test());
        assert_eq!(a.apply_hook(&post("toolu_other", json!({}))), None);
    }

    #[test]
    fn failure_denial_prompt_and_stop_clear_the_tool() {
        for ending in [
            event(
                "PostToolUseFailure",
                json!({"tool_use_id": "toolu_1", "error": "x"}),
            ),
            event("PermissionDenied", json!({"tool_use_id": "toolu_1"})),
            event("UserPromptSubmit", json!({"prompt": "next"})),
            event("Stop", json!({})),
            event("StopFailure", json!({})),
        ] {
            let mut a = activity();
            a.apply_hook(&npm_test());
            assert_eq!(
                a.apply_hook(&ending),
                snap(None, None, None, 0, 0),
                "{ending}"
            );
        }
    }

    // Measured on 2.1.332: two Bash calls in one message both start before either posts.
    #[test]
    fn the_last_started_tool_still_running_is_shown_when_a_later_one_ends() {
        let mut a = activity();
        a.apply_hook(&pre("toolu_a", "Bash", json!({"command": "sleep 3"})));
        a.apply_hook(&pre("toolu_b", "Bash", json!({"command": "sleep 1"})));
        assert_eq!(
            a.apply_hook(&post("toolu_b", json!({}))),
            snap(Some("Bash"), Some("sleep 3"), None, 0, 0)
        );
        assert_eq!(
            a.apply_hook(&post("toolu_a", json!({}))),
            snap(None, None, None, 0, 0)
        );
    }

    // A subagent's own tools carry its agent_id; the main thread is still running its Agent call.
    #[test]
    fn a_subagents_tools_leave_the_main_tool_shown() {
        let mut a = activity();
        a.apply_hook(&pre("toolu_agent", "Agent", json!({"description": "Review the diff"})));
        a.apply_hook(&event("SubagentStart", json!({"agent_id": "a1"})));
        let mut inner = pre("toolu_sub", "Bash", json!({"command": "sleep 2"}));
        inner["agent_id"] = json!("a1");
        assert_eq!(a.apply_hook(&inner), None);
        let mut inner_done = post("toolu_sub", json!({}));
        inner_done["agent_id"] = json!("a1");
        assert_eq!(a.apply_hook(&inner_done), None);
        let shown = a.snapshot();
        assert_eq!(shown["activity"]["tool"], "Agent");
        assert_eq!(shown["activity"]["subagents"], 1);
    }

    #[test]
    fn a_background_shell_a_subagent_starts_is_counted() {
        let mut a = activity();
        let mut started = post("toolu_sub", json!({"backgroundTaskId": "bg1"}));
        started["agent_id"] = json!("a1");
        assert_eq!(a.apply_hook(&started), snap(None, None, None, 1, 0));
    }

    #[test]
    fn tool_arg_is_the_same_as_on_chat_cards() {
        let mut a = activity();
        let read = pre("toolu_2", "Read", json!({"file_path": "/w/src/login.ts"}));
        assert_eq!(
            a.apply_hook(&read),
            snap(Some("Read"), Some("src/login.ts"), None, 0, 0)
        );
    }

    #[test]
    fn background_shell_is_counted_until_a_tool_stops_it() {
        let mut a = activity();
        let started = pre(
            "toolu_3",
            "Bash",
            json!({"command": "npm run dev", "run_in_background": true}),
        );
        a.apply_hook(&started);
        let posted = post(
            "toolu_3",
            json!({"stdout": "", "stderr": "", "interrupted": false, "backgroundTaskId": "bg08ys50j"}),
        );
        assert_eq!(a.apply_hook(&posted), snap(None, None, None, 1, 0));

        let kill = pre("toolu_4", "KillShell", json!({"shell_id": "bg08ys50j"}));
        assert_eq!(
            a.apply_hook(&kill),
            snap(Some("KillShell"), None, None, 0, 0)
        );
    }

    #[test]
    fn task_stop_and_bash_id_also_stop_a_known_shell() {
        for key in ["bash_id", "task_id"] {
            let mut a = activity();
            a.apply_hook(&post("t", json!({"backgroundTaskId": "bg1"})));
            let stop = pre("t2", "TaskStop", json!({key: "bg1"}));
            assert_eq!(
                a.apply_hook(&stop).unwrap()["activity"]["shells"],
                0,
                "{key}"
            );
        }
    }

    #[test]
    fn reading_a_shells_output_keeps_the_count() {
        for (tool, key) in [("BashOutput", "bash_id"), ("TaskOutput", "task_id")] {
            let mut a = activity();
            a.apply_hook(&post("t", json!({"backgroundTaskId": "bg1"})));
            let read = pre("t2", tool, json!({key: "bg1"}));
            assert_eq!(
                a.apply_hook(&read).unwrap()["activity"]["shells"],
                1,
                "{tool}"
            );
        }
    }

    #[test]
    fn stopping_an_unknown_shell_keeps_the_count() {
        let mut a = activity();
        a.apply_hook(&post("t", json!({"backgroundTaskId": "bg1"})));
        let stop = pre("t2", "KillShell", json!({"shell_id": "bg-other"}));
        assert_eq!(a.apply_hook(&stop).unwrap()["activity"]["shells"], 1);
    }

    #[test]
    fn stop_sets_shells_from_its_running_shell_tasks() {
        let mut a = activity();
        a.apply_hook(&post("t", json!({"backgroundTaskId": "bg-old"})));
        let stop = event(
            "Stop",
            json!({"background_tasks": [
                {"id": "bg08ys50j", "type": "shell", "status": "running", "command": "npm run dev"},
                {"id": "bg2", "type": "shell", "status": "running", "command": "tail -f log"},
                {"id": "bg3", "type": "shell", "status": "completed"},
                {"id": "a1", "type": "agent", "status": "running"},
            ]}),
        );
        assert_eq!(a.apply_hook(&stop), snap(None, None, None, 2, 0));

        let later = event("Stop", json!({"background_tasks": []}));
        assert_eq!(a.apply_hook(&later), snap(None, None, None, 0, 0));
    }

    #[test]
    fn stop_without_background_tasks_keeps_the_shells() {
        let mut a = activity();
        a.apply_hook(&post("t", json!({"backgroundTaskId": "bg1"})));
        assert_eq!(a.apply_hook(&event("Stop", json!({}))), None);
    }

    #[test]
    fn subagents_are_counted_from_start_to_stop() {
        let mut a = activity();
        let start = |id: &str| {
            event(
                "SubagentStart",
                json!({"agent_id": id, "agent_type": "Explore"}),
            )
        };
        assert_eq!(a.apply_hook(&start("a1")), snap(None, None, None, 0, 1));
        assert_eq!(a.apply_hook(&start("a2")), snap(None, None, None, 0, 2));
        let stop = event(
            "SubagentStop",
            json!({"agent_id": "a1", "agent_type": "Explore", "background_tasks": [
                {"id": "bg1", "type": "shell", "status": "running"},
            ]}),
        );
        assert_eq!(a.apply_hook(&stop), snap(None, None, None, 1, 1));
    }

    // Measured on 2.1.332: a Monitor posts its taskId and Stop lists it with type "monitor";
    // a workflow is "workflow" (local_workflow in Claude Code's task-type table).
    #[test]
    fn stop_sets_every_background_count_from_its_running_tasks() {
        let mut a = activity();
        let stop = event(
            "Stop",
            json!({"background_tasks": [
                {"id": "b1", "type": "shell", "status": "running"},
                {"id": "a1", "type": "subagent", "status": "running"},
                {"id": "a2", "type": "subagent", "status": "running"},
                {"id": "m1", "type": "monitor", "status": "running"},
                {"id": "w1", "type": "workflow", "status": "running"},
                {"id": "w2", "type": "workflow", "status": "completed"},
            ]}),
        );
        a.apply_hook(&stop);
        assert_eq!(counts(&a), [1, 2, 1, 1]);
        a.apply_hook(&event("Stop", json!({"background_tasks": []})));
        assert_eq!(counts(&a), [0, 0, 0, 0]);
    }

    #[test]
    fn a_monitor_and_a_workflow_count_from_their_launch() {
        let mut a = activity();
        let mut monitor = post("toolu_m", json!({"taskId": "m1", "timeoutMs": 60000, "persistent": false}));
        monitor["tool_name"] = json!("Monitor");
        a.apply_hook(&monitor);
        let mut workflow = post("toolu_w", json!({"status": "async_launched", "taskId": "w1", "taskType": "local_workflow"}));
        workflow["tool_name"] = json!("Workflow");
        a.apply_hook(&workflow);
        assert_eq!(counts(&a), [0, 0, 1, 1]);
        a.apply_hook(&pre("toolu_k", "TaskStop", json!({"task_id": "m1"})));
        assert_eq!(counts(&a), [0, 0, 0, 1]);
    }

    #[test]
    fn subagent_stop_keeps_the_subagent_count_its_own_list_still_holds() {
        let mut a = activity();
        a.apply_hook(&event("SubagentStart", json!({"agent_id": "a1"})));
        let stop = event(
            "SubagentStop",
            json!({"agent_id": "a1", "background_tasks": [{"id": "a1", "type": "subagent", "status": "running"}]}),
        );
        a.apply_hook(&stop);
        assert_eq!(counts(&a), [0, 0, 0, 0]);
    }

    #[test]
    fn status_line_sets_the_rounded_context_share() {
        let mut a = activity();
        let input = |used: Value| json!({"session_id": "s1", "context_window": {"used_percentage": used, "context_window_size": 200000}});
        assert_eq!(
            a.apply_status_line(&input(json!(41.6))),
            snap(None, None, Some(42), 0, 0)
        );
        assert_eq!(a.apply_status_line(&input(Value::Null)), None);
        assert_eq!(a.apply_status_line(&json!({})), None);
        assert_eq!(
            a.apply_status_line(&input(json!(12.2))),
            snap(None, None, Some(12), 0, 0)
        );
    }

    #[test]
    fn session_start_after_clear_drops_the_tool_subagents_and_context() {
        let mut a = activity();
        a.apply_status_line(&json!({"context_window": {"used_percentage": 41.6}}));
        a.apply_hook(&post("t", json!({"backgroundTaskId": "bg1"})));
        a.apply_hook(&event("SubagentStart", json!({"agent_id": "a1"})));
        a.apply_hook(&npm_test());

        let clear = event("SessionStart", json!({"source": "clear"}));
        assert_eq!(a.apply_hook(&clear), snap(None, None, None, 1, 0));
    }

    #[test]
    fn session_start_of_another_source_changes_nothing() {
        let mut a = activity();
        a.apply_hook(&npm_test());
        assert_eq!(
            a.apply_hook(&event("SessionStart", json!({"source": "resume"}))),
            None
        );
    }

    #[test]
    fn any_background_task_left_is_told() {
        let pane = PaneActivity::new(Path::new("/w"), Arc::new(Nowhere));
        let stop = |tasks: Value| event("Stop", json!({"background_tasks": tasks}));
        for kind in ["shell", "subagent", "monitor", "workflow"] {
            let task = json!([{"id": "t", "type": kind, "status": "running"}]);
            assert!(pane.hook(&stop(task)), "{kind}");
            assert!(pane.hook(&npm_test()), "{kind}");
            assert!(!pane.hook(&stop(json!([]))), "{kind}");
        }
    }

    struct Nowhere;

    impl StatusOut for Nowhere {
        fn send_json(&self, _json: String) {}
    }

    #[test]
    fn a_snapshot_is_sent_only_on_change() {
        let mut a = activity();
        assert_eq!(a.apply_hook(&event("UserPromptSubmit", json!({}))), None);
        assert!(a.apply_hook(&npm_test()).is_some());
        assert_eq!(a.apply_hook(&npm_test()), None);
        assert_eq!(a.apply_hook(&event("Notification", json!({}))), None);
    }

    #[derive(Clone, Default)]
    struct Outbox(Arc<Mutex<Vec<String>>>);

    impl StatusOut for Outbox {
        fn send_json(&self, json: String) {
            self.0.lock().unwrap().push(json);
        }
    }

    #[test]
    fn pane_activity_sends_each_change_once_on_the_channel() {
        let out = Outbox::default();
        let pane = Arc::new(PaneActivity::new(Path::new("/w"), Arc::new(out.clone())));
        let status = StatusLineSink(pane.clone());

        pane.hook(&npm_test());
        pane.hook(&npm_test());
        status.hook(json!({"context_window": {"used_percentage": 41.6}}));

        let sent: Vec<Value> = out
            .0
            .lock()
            .unwrap()
            .iter()
            .map(|m| serde_json::from_str(m).unwrap())
            .collect();
        assert_eq!(
            sent,
            [
                snap(Some("Bash"), Some("npm test"), None, 0, 0).unwrap(),
                snap(Some("Bash"), Some("npm test"), Some(42), 0, 0).unwrap(),
            ]
        );
    }
}
