//! A pane's Activity Bar state, fed by its hook events and its status line input,
//! sent as `{"activity"}` on the pane channel on every change (SRS-FR-152).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use serde_json::{Value, json};

use crate::hooks::{HookReply, HookSink};
use crate::pane_status::{StatusOut, now_ms};
use crate::transcript::tool_arg;
use crate::usage::UsageFeed;

/// The task type of a subagent in Stop's `background_tasks`.
const SUBAGENT: &str = "subagent";

struct Tool {
    id: String,
    name: String,
    arg: Option<String>,
    /// Epoch ms of its PreToolUse.
    started_at: u64,
    /// The subagent type an Agent or Task call asks for, and its description.
    starts: Option<(String, Option<String>)>,
}

/// A running subagent, one Activity Bar row (SRS-FR-152).
struct Agent {
    id: String,
    kind: String,
    description: Option<String>,
    started_at: Option<u64>,
    /// The main-thread call whose description the row took, so another row cannot take it.
    call: Option<String>,
}

pub struct Activity {
    cwd: PathBuf,
    /// The main thread's tools still running, oldest first: one message can start several at once.
    tools: Vec<Tool>,
    context: Option<u8>,
    shells: BTreeSet<String>,
    agents: Vec<Agent>,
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
            agents: Vec::new(),
            monitors: BTreeSet::new(),
            workflows: BTreeSet::new(),
        }
    }

    /// The `{"activity"}` message when the event, arriving at `now` (epoch ms), changed it.
    pub fn apply_hook(&mut self, event: &Value, now: u64) -> Option<Value> {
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
                if main_thread && !self.tools.iter().any(|t| t.id == tool_use_id) {
                    let starts = match name {
                        // The Agent tool starts a general-purpose agent when no type is given.
                        "Agent" | "Task" => Some((
                            input["subagent_type"].as_str().unwrap_or("general-purpose").to_string(),
                            input["description"].as_str().map(str::to_string),
                        )),
                        _ => None,
                    };
                    self.tools.push(Tool {
                        id: tool_use_id.to_string(),
                        name: name.to_string(),
                        arg: tool_arg(name, input, &self.cwd),
                        started_at: now,
                        starts,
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
                    let kind = event["agent_type"].as_str().unwrap_or(SUBAGENT);
                    self.start_agent(id, kind, now);
                }
            }
            "SubagentStop" => {
                if let Some(id) = event["agent_id"].as_str() {
                    self.agents.retain(|a| a.id != id);
                }
                // Its list still holds the subagent that is stopping, so its subagents are not read.
                self.set_background(event, false);
            }
            "SessionStart" if event["source"] == "clear" => {
                self.tools.clear();
                self.agents.clear();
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

    fn start_agent(&mut self, id: &str, kind: &str, now: u64) {
        if self.agents.iter().any(|a| a.id == id) {
            return;
        }
        let call = self.tools.iter().find(|t| {
            t.starts.as_ref().is_some_and(|(asked, _)| asked == kind)
                && !self.agents.iter().any(|a| a.call.as_deref() == Some(t.id.as_str()))
        });
        self.agents.push(Agent {
            id: id.to_string(),
            kind: kind.to_string(),
            description: call.and_then(|t| t.starts.as_ref()?.1.clone()),
            started_at: Some(now),
            call: call.map(|t| t.id.clone()),
        });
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
            let subagents = running(SUBAGENT);
            self.agents.retain(|a| subagents.contains(&a.id));
            for id in subagents {
                if !self.agents.iter().any(|a| a.id == id) {
                    self.agents.push(Agent {
                        id,
                        kind: SUBAGENT.to_string(),
                        description: None,
                        started_at: None,
                        call: None,
                    });
                }
            }
        }
    }

    fn has_background(&self) -> bool {
        !self.agents.is_empty()
            || [&self.shells, &self.monitors, &self.workflows]
                .iter()
                .any(|tasks| !tasks.is_empty())
    }

    fn changed_from(&self, before: Value) -> Option<Value> {
        let now = self.snapshot();
        (now != before).then_some(now)
    }

    fn snapshot(&self) -> Value {
        let tool = self.tools.first();
        let agents: Vec<Value> = self
            .agents
            .iter()
            .map(|a| {
                json!({"id": a.id, "type": a.kind, "description": a.description,
                       "startedAt": a.started_at})
            })
            .collect();
        json!({"activity": {
            "tool": tool.map(|t| t.name.clone()),
            "arg": tool.and_then(|t| t.arg.clone()),
            "toolStartedAt": tool.map(|t| t.started_at),
            "toolsMore": self.tools.len().saturating_sub(1),
            "context": self.context,
            "shells": self.shells.len(),
            "subagents": self.agents.len(),
            "agents": agents,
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
        if let Some(message) = state.apply_hook(event, now_ms()) {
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
pub struct StatusLineSink {
    activity: Arc<PaneActivity>,
    usage: UsageFeed,
}

impl StatusLineSink {
    pub fn new(activity: Arc<PaneActivity>, usage: UsageFeed) -> Self {
        StatusLineSink { activity, usage }
    }
}

impl HookSink for StatusLineSink {
    fn hook(&self, event: Value) -> HookReply {
        self.activity.status_line(&event);
        self.usage.board.on_status_line(&self.usage.profile, &event, crate::profile_share::unix_now());
        HookReply::Done
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const T0: u64 = 1_000_000;

    fn activity() -> Activity {
        Activity::new(Path::new("/w"))
    }

    /// A snapshot with the running tool `(name, arg, started at)`, the number of other running
    /// tools and the subagent rows.
    fn snap(
        tool: Option<(&str, Option<&str>, u64)>,
        more: usize,
        context: Option<u8>,
        shells: usize,
        agents: Value,
    ) -> Option<Value> {
        Some(json!({"activity": {
            "tool": tool.map(|t| t.0), "arg": tool.and_then(|t| t.1),
            "toolStartedAt": tool.map(|t| t.2), "toolsMore": more,
            "context": context, "shells": shells,
            "subagents": agents.as_array().unwrap().len(), "agents": agents,
            "monitors": 0, "workflows": 0,
        }}))
    }

    fn idle(context: Option<u8>, shells: usize) -> Option<Value> {
        snap(None, 0, context, shells, json!([]))
    }

    fn agent(id: &str, kind: &str, description: Option<&str>, started_at: Option<u64>) -> Value {
        json!({"id": id, "type": kind, "description": description, "startedAt": started_at})
    }

    fn agents(a: &Activity) -> Value {
        a.snapshot()["activity"]["agents"].clone()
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

    fn agent_call(id: &str, kind: &str, description: &str) -> Value {
        pre(id, "Agent", json!({"subagent_type": kind, "description": description, "prompt": "p"}))
    }

    fn subagent_start(id: &str, kind: &str) -> Value {
        event("SubagentStart", json!({"agent_id": id, "agent_type": kind}))
    }

    #[test]
    fn pre_tool_use_sets_the_tool_and_its_post_clears_it() {
        let mut a = activity();
        assert_eq!(
            a.apply_hook(&npm_test(), T0),
            snap(Some(("Bash", Some("npm test"), T0)), 0, None, 0, json!([]))
        );
        let done = post(
            "toolu_1",
            json!({"stdout": "ok", "stderr": "", "interrupted": false}),
        );
        assert_eq!(a.apply_hook(&done, T0 + 1), idle(None, 0));
    }

    #[test]
    fn post_of_another_tool_keeps_the_running_one() {
        let mut a = activity();
        a.apply_hook(&npm_test(), T0);
        assert_eq!(a.apply_hook(&post("toolu_other", json!({})), T0 + 1), None);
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
            a.apply_hook(&npm_test(), T0);
            assert_eq!(a.apply_hook(&ending, T0 + 1), idle(None, 0), "{ending}");
        }
    }

    // Measured on 2.1.332: two Bash calls in one message both start before either posts.
    #[test]
    fn the_oldest_running_tool_is_shown_with_the_count_of_the_others() {
        let mut a = activity();
        a.apply_hook(&npm_test(), T0);
        a.apply_hook(&pre("toolu_b", "Read", json!({"file_path": "/w/a.ts"})), T0 + 5);
        assert_eq!(
            a.apply_hook(&pre("toolu_c", "Read", json!({"file_path": "/w/b.ts"})), T0 + 7),
            snap(Some(("Bash", Some("npm test"), T0)), 2, None, 0, json!([]))
        );
        assert_eq!(
            a.apply_hook(&post("toolu_c", json!({})), T0 + 8),
            snap(Some(("Bash", Some("npm test"), T0)), 1, None, 0, json!([]))
        );
        assert_eq!(
            a.apply_hook(&post("toolu_1", json!({})), T0 + 9),
            snap(Some(("Read", Some("a.ts"), T0 + 5)), 0, None, 0, json!([]))
        );
        assert_eq!(a.apply_hook(&post("toolu_b", json!({})), T0 + 10), idle(None, 0));
    }

    #[test]
    fn a_repeated_pre_tool_use_keeps_the_start_time() {
        let mut a = activity();
        a.apply_hook(&npm_test(), T0);
        assert_eq!(a.apply_hook(&npm_test(), T0 + 9), None);
    }

    // A subagent's own tools carry its agent_id; the main thread is still running its Agent call.
    #[test]
    fn a_subagents_tools_leave_the_main_tool_shown() {
        let mut a = activity();
        a.apply_hook(&pre("toolu_agent", "Agent", json!({"description": "Review the diff"})), T0);
        a.apply_hook(&event("SubagentStart", json!({"agent_id": "a1"})), T0);
        let mut inner = pre("toolu_sub", "Bash", json!({"command": "sleep 2"}));
        inner["agent_id"] = json!("a1");
        assert_eq!(a.apply_hook(&inner, T0 + 1), None);
        let mut inner_done = post("toolu_sub", json!({}));
        inner_done["agent_id"] = json!("a1");
        assert_eq!(a.apply_hook(&inner_done, T0 + 2), None);
        let shown = a.snapshot();
        assert_eq!(shown["activity"]["tool"], "Agent");
        assert_eq!(shown["activity"]["toolsMore"], 0);
        assert_eq!(shown["activity"]["subagents"], 1);
    }

    #[test]
    fn a_background_shell_a_subagent_starts_is_counted() {
        let mut a = activity();
        let mut started = post("toolu_sub", json!({"backgroundTaskId": "bg1"}));
        started["agent_id"] = json!("a1");
        assert_eq!(a.apply_hook(&started, T0), idle(None, 1));
    }

    #[test]
    fn tool_arg_is_the_same_as_on_chat_cards() {
        let mut a = activity();
        let read = pre("toolu_2", "Read", json!({"file_path": "/w/src/login.ts"}));
        assert_eq!(
            a.apply_hook(&read, T0),
            snap(Some(("Read", Some("src/login.ts"), T0)), 0, None, 0, json!([]))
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
        a.apply_hook(&started, T0);
        let posted = post(
            "toolu_3",
            json!({"stdout": "", "stderr": "", "interrupted": false, "backgroundTaskId": "bg08ys50j"}),
        );
        assert_eq!(a.apply_hook(&posted, T0 + 1), idle(None, 1));

        let kill = pre("toolu_4", "KillShell", json!({"shell_id": "bg08ys50j"}));
        assert_eq!(
            a.apply_hook(&kill, T0 + 2),
            snap(Some(("KillShell", None, T0 + 2)), 0, None, 0, json!([]))
        );
    }

    #[test]
    fn task_stop_and_bash_id_also_stop_a_known_shell() {
        for key in ["bash_id", "task_id"] {
            let mut a = activity();
            a.apply_hook(&post("t", json!({"backgroundTaskId": "bg1"})), T0);
            let stop = pre("t2", "TaskStop", json!({key: "bg1"}));
            assert_eq!(
                a.apply_hook(&stop, T0).unwrap()["activity"]["shells"],
                0,
                "{key}"
            );
        }
    }

    #[test]
    fn reading_a_shells_output_keeps_the_count() {
        for (tool, key) in [("BashOutput", "bash_id"), ("TaskOutput", "task_id")] {
            let mut a = activity();
            a.apply_hook(&post("t", json!({"backgroundTaskId": "bg1"})), T0);
            let read = pre("t2", tool, json!({key: "bg1"}));
            assert_eq!(
                a.apply_hook(&read, T0).unwrap()["activity"]["shells"],
                1,
                "{tool}"
            );
        }
    }

    #[test]
    fn stopping_an_unknown_shell_keeps_the_count() {
        let mut a = activity();
        a.apply_hook(&post("t", json!({"backgroundTaskId": "bg1"})), T0);
        let stop = pre("t2", "KillShell", json!({"shell_id": "bg-other"}));
        assert_eq!(a.apply_hook(&stop, T0).unwrap()["activity"]["shells"], 1);
    }

    #[test]
    fn stop_sets_shells_from_its_running_shell_tasks() {
        let mut a = activity();
        a.apply_hook(&post("t", json!({"backgroundTaskId": "bg-old"})), T0);
        let stop = event(
            "Stop",
            json!({"background_tasks": [
                {"id": "bg08ys50j", "type": "shell", "status": "running", "command": "npm run dev"},
                {"id": "bg2", "type": "shell", "status": "running", "command": "tail -f log"},
                {"id": "bg3", "type": "shell", "status": "completed"},
                {"id": "a1", "type": "agent", "status": "running"},
            ]}),
        );
        assert_eq!(a.apply_hook(&stop, T0), idle(None, 2));

        let later = event("Stop", json!({"background_tasks": []}));
        assert_eq!(a.apply_hook(&later, T0), idle(None, 0));
    }

    #[test]
    fn stop_without_background_tasks_keeps_the_shells() {
        let mut a = activity();
        a.apply_hook(&post("t", json!({"backgroundTaskId": "bg1"})), T0);
        assert_eq!(a.apply_hook(&event("Stop", json!({})), T0), None);
    }

    #[test]
    fn each_running_subagent_is_a_row_from_start_to_stop() {
        let mut a = activity();
        assert_eq!(
            a.apply_hook(&subagent_start("a1", "Explore"), T0),
            snap(None, 0, None, 0, json!([agent("a1", "Explore", None, Some(T0))]))
        );
        assert_eq!(
            a.apply_hook(&subagent_start("a2", "Plan"), T0 + 3),
            snap(None, 0, None, 0, json!([
                agent("a1", "Explore", None, Some(T0)),
                agent("a2", "Plan", None, Some(T0 + 3))
            ]))
        );
        let stop = event(
            "SubagentStop",
            json!({"agent_id": "a1", "agent_type": "Explore", "background_tasks": [
                {"id": "bg1", "type": "shell", "status": "running"},
            ]}),
        );
        assert_eq!(
            a.apply_hook(&stop, T0 + 4),
            snap(None, 0, None, 1, json!([agent("a2", "Plan", None, Some(T0 + 3))]))
        );
    }

    #[test]
    fn a_subagent_row_takes_the_description_of_the_agent_call_of_its_type() {
        let mut a = activity();
        a.apply_hook(&agent_call("toolu_a", "Explore", "Tìm chỗ gọi login"), T0);
        a.apply_hook(&subagent_start("a1", "Explore"), T0 + 1);
        assert_eq!(
            agents(&a),
            json!([agent("a1", "Explore", Some("Tìm chỗ gọi login"), Some(T0 + 1))])
        );
    }

    #[test]
    fn task_calls_give_their_description_too() {
        let mut a = activity();
        let task = pre("toolu_t", "Task", json!({"subagent_type": "Plan", "description": "Lên kế hoạch"}));
        a.apply_hook(&task, T0);
        a.apply_hook(&subagent_start("a1", "Plan"), T0);
        assert_eq!(agents(&a)[0]["description"], "Lên kế hoạch");
    }

    #[test]
    fn two_calls_of_one_type_give_one_description_each_in_order() {
        let mut a = activity();
        a.apply_hook(&agent_call("toolu_a", "Explore", "A"), T0);
        a.apply_hook(&agent_call("toolu_b", "Explore", "B"), T0);
        for id in ["a1", "a2", "a3"] {
            a.apply_hook(&subagent_start(id, "Explore"), T0 + 1);
        }
        assert_eq!(
            agents(&a),
            json!([
                agent("a1", "Explore", Some("A"), Some(T0 + 1)),
                agent("a2", "Explore", Some("B"), Some(T0 + 1)),
                agent("a3", "Explore", None, Some(T0 + 1))
            ])
        );
    }

    #[test]
    fn an_agent_call_of_another_type_gives_no_description() {
        let mut a = activity();
        a.apply_hook(&agent_call("toolu_a", "Plan", "A"), T0);
        a.apply_hook(&pre("toolu_b", "Agent", json!({"description": "B"})), T0);
        a.apply_hook(&subagent_start("a1", "Explore"), T0);
        assert_eq!(agents(&a), json!([agent("a1", "Explore", None, Some(T0))]));
    }

    #[test]
    fn an_agent_call_without_a_type_describes_a_general_purpose_subagent() {
        let mut a = activity();
        a.apply_hook(&pre("toolu_b", "Agent", json!({"description": "B"})), T0);
        a.apply_hook(&subagent_start("a1", "general-purpose"), T0);
        assert_eq!(agents(&a), json!([agent("a1", "general-purpose", Some("B"), Some(T0))]));
    }

    #[test]
    fn a_taken_call_freed_by_its_subagents_stop_is_taken_again() {
        let mut a = activity();
        a.apply_hook(&agent_call("toolu_a", "Explore", "A"), T0);
        a.apply_hook(&subagent_start("a1", "Explore"), T0);
        a.apply_hook(&event("SubagentStop", json!({"agent_id": "a1"})), T0 + 1);
        a.apply_hook(&subagent_start("a2", "Explore"), T0 + 2);
        assert_eq!(agents(&a), json!([agent("a2", "Explore", Some("A"), Some(T0 + 2))]));
    }

    #[test]
    fn a_row_keeps_its_description_after_its_agent_call_returns() {
        let mut a = activity();
        a.apply_hook(&agent_call("toolu_a", "Explore", "A"), T0);
        a.apply_hook(&subagent_start("a1", "Explore"), T0);
        a.apply_hook(&post("toolu_a", json!({"status": "async_launched"})), T0 + 1);
        assert_eq!(agents(&a), json!([agent("a1", "Explore", Some("A"), Some(T0))]));
    }

    #[test]
    fn a_subagent_known_only_from_stop_has_no_type_description_or_time() {
        let mut a = activity();
        a.apply_hook(&agent_call("toolu_a", "Explore", "A"), T0);
        a.apply_hook(&subagent_start("a1", "Explore"), T0);
        let stop = event(
            "Stop",
            json!({"background_tasks": [
                {"id": "a1", "type": "subagent", "status": "running"},
                {"id": "a9", "type": "subagent", "status": "running"},
            ]}),
        );
        a.apply_hook(&stop, T0 + 1);
        assert_eq!(
            agents(&a),
            json!([
                agent("a1", "Explore", Some("A"), Some(T0)),
                agent("a9", "subagent", None, None)
            ])
        );
        assert_eq!(a.snapshot()["activity"]["subagents"], 2);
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
        a.apply_hook(&stop, T0);
        assert_eq!(counts(&a), [1, 2, 1, 1]);
        a.apply_hook(&event("Stop", json!({"background_tasks": []})), T0);
        assert_eq!(counts(&a), [0, 0, 0, 0]);
    }

    #[test]
    fn a_monitor_and_a_workflow_count_from_their_launch() {
        let mut a = activity();
        let mut monitor = post("toolu_m", json!({"taskId": "m1", "timeoutMs": 60000, "persistent": false}));
        monitor["tool_name"] = json!("Monitor");
        a.apply_hook(&monitor, T0);
        let mut workflow = post("toolu_w", json!({"status": "async_launched", "taskId": "w1", "taskType": "local_workflow"}));
        workflow["tool_name"] = json!("Workflow");
        a.apply_hook(&workflow, T0);
        assert_eq!(counts(&a), [0, 0, 1, 1]);
        a.apply_hook(&pre("toolu_k", "TaskStop", json!({"task_id": "m1"})), T0);
        assert_eq!(counts(&a), [0, 0, 0, 1]);
    }

    #[test]
    fn subagent_stop_keeps_the_subagent_count_its_own_list_still_holds() {
        let mut a = activity();
        a.apply_hook(&event("SubagentStart", json!({"agent_id": "a1"})), T0);
        let stop = event(
            "SubagentStop",
            json!({"agent_id": "a1", "background_tasks": [{"id": "a1", "type": "subagent", "status": "running"}]}),
        );
        a.apply_hook(&stop, T0);
        assert_eq!(counts(&a), [0, 0, 0, 0]);
    }

    #[test]
    fn status_line_sets_the_rounded_context_share() {
        let mut a = activity();
        let input = |used: Value| json!({"session_id": "s1", "context_window": {"used_percentage": used, "context_window_size": 200000}});
        assert_eq!(a.apply_status_line(&input(json!(41.6))), idle(Some(42), 0));
        assert_eq!(a.apply_status_line(&input(Value::Null)), None);
        assert_eq!(a.apply_status_line(&json!({})), None);
        assert_eq!(a.apply_status_line(&input(json!(12.2))), idle(Some(12), 0));
    }

    #[test]
    fn session_start_after_clear_drops_the_tools_subagents_and_context() {
        let mut a = activity();
        a.apply_status_line(&json!({"context_window": {"used_percentage": 41.6}}));
        a.apply_hook(&post("t", json!({"backgroundTaskId": "bg1"})), T0);
        a.apply_hook(&subagent_start("a1", "Explore"), T0);
        a.apply_hook(&npm_test(), T0);
        a.apply_hook(&pre("toolu_2", "Read", json!({"file_path": "/w/a.ts"})), T0);

        let clear = event("SessionStart", json!({"source": "clear"}));
        assert_eq!(a.apply_hook(&clear, T0 + 1), idle(None, 1));
    }

    #[test]
    fn session_start_of_another_source_changes_nothing() {
        let mut a = activity();
        a.apply_hook(&npm_test(), T0);
        assert_eq!(
            a.apply_hook(&event("SessionStart", json!({"source": "resume"})), T0),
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
        assert_eq!(a.apply_hook(&event("UserPromptSubmit", json!({})), T0), None);
        assert!(a.apply_hook(&npm_test(), T0).is_some());
        assert_eq!(a.apply_hook(&npm_test(), T0), None);
        assert_eq!(a.apply_hook(&event("Notification", json!({})), T0), None);
    }

    #[derive(Clone, Default)]
    struct Outbox(Arc<Mutex<Vec<String>>>);

    impl StatusOut for Outbox {
        fn send_json(&self, json: String) {
            self.0.lock().unwrap().push(json);
        }
    }

    #[test]
    fn a_status_line_also_reaches_the_usage_board_under_the_sessions_profile() {
        use crate::profile_share::unix_now;
        let board = crate::usage::quiet_board("p2");
        let pane = Arc::new(PaneActivity::new(Path::new("/w"), Arc::new(Outbox::default())));
        let status = StatusLineSink::new(pane, UsageFeed { board: board.clone(), profile: "p2".into() });
        let resets_at = unix_now() + 3600;
        status.hook(json!({"rate_limits": {"seven_day": {"used_percentage": 61, "resets_at": resets_at}}}));
        assert_eq!(board.view(unix_now()).week.map(|u| (u.percent, u.resets_at)), Some((61, resets_at)));
    }

    #[test]
    fn pane_activity_sends_each_change_once_on_the_channel() {
        let out = Outbox::default();
        let pane = Arc::new(PaneActivity::new(Path::new("/w"), Arc::new(out.clone())));
        let status = StatusLineSink::new(pane.clone(), UsageFeed { board: crate::usage::quiet_board("default"), profile: "default".into() });

        let before = now_ms();
        pane.hook(&npm_test());
        pane.hook(&npm_test());
        status.hook(json!({"context_window": {"used_percentage": 41.6}}));
        let after = now_ms();

        let sent: Vec<Value> = out
            .0
            .lock()
            .unwrap()
            .iter()
            .map(|m| serde_json::from_str(m).unwrap())
            .collect();
        let at = sent[0]["activity"]["toolStartedAt"].as_u64().unwrap();
        assert!((before..=after).contains(&at), "{at}");
        assert_eq!(
            sent,
            [
                snap(Some(("Bash", Some("npm test"), at)), 0, None, 0, json!([])).unwrap(),
                snap(Some(("Bash", Some("npm test"), at)), 0, Some(42), 0, json!([])).unwrap(),
            ]
        );
    }
}
