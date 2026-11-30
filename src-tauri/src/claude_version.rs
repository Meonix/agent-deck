use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use serde::Serialize;
use tauri::State;

use crate::commands::AppState;
use crate::hooks::CURL;

const LATEST_URL: &str = "https://downloads.claude.ai/claude-code-releases/latest";
const VERSION_TIMEOUT: Duration = Duration::from_secs(10);
const LATEST_TIMEOUT: Duration = Duration::from_secs(8);
const UPDATE_TIMEOUT: Duration = Duration::from_secs(5 * 60);
const TIMEOUT_REASON: &str = "Hết thời gian chờ";

pub struct Output {
    pub success: bool,
    pub stdout: String,
    pub stderr: String,
}

pub enum RunError {
    Timeout,
    Spawn(String),
}

pub trait CommandRunner {
    fn run(&self, program: &str, args: &[&str], timeout: Duration) -> Result<Output, RunError>;
}

/// Runs real processes with stdin closed; a child that outlives `timeout` is killed.
pub struct SystemRunner {
    pub path: String,
}

impl CommandRunner for SystemRunner {
    fn run(&self, program: &str, args: &[&str], timeout: Duration) -> Result<Output, RunError> {
        let mut command = Command::new(program);
        command
            .args(args)
            .env("PATH", &self.path)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            command.creation_flags(CREATE_NO_WINDOW);
        }
        let mut child = command
            .spawn()
            .map_err(|e| RunError::Spawn(e.to_string()))?;
        // Drained on threads so a chatty child cannot block on a full pipe.
        let drain = |pipe: Option<Box<dyn Read + Send>>| {
            std::thread::spawn(move || {
                let mut buf = Vec::new();
                if let Some(mut p) = pipe {
                    let _ = p.read_to_end(&mut buf);
                }
                String::from_utf8_lossy(&buf).into_owned()
            })
        };
        let out = drain(child.stdout.take().map(|p| Box::new(p) as _));
        let err = drain(child.stderr.take().map(|p| Box::new(p) as _));
        let deadline = Instant::now() + timeout;
        let status = loop {
            match child.try_wait() {
                Ok(Some(status)) => break status,
                Ok(None) if Instant::now() >= deadline => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(RunError::Timeout);
                }
                Ok(None) => std::thread::sleep(Duration::from_millis(50)),
                Err(e) => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(RunError::Spawn(e.to_string()));
                }
            }
        };
        // A grandchild can keep the pipes open after the child exited, so the wait is bounded.
        let collect = |handle: std::thread::JoinHandle<String>| {
            while !handle.is_finished() && Instant::now() < deadline {
                std::thread::sleep(Duration::from_millis(10));
            }
            if handle.is_finished() {
                handle.join().unwrap_or_default()
            } else {
                String::new()
            }
        };
        Ok(Output {
            success: status.success(),
            stdout: collect(out),
            stderr: collect(err),
        })
    }
}

fn is_version(text: &str) -> bool {
    let parts: Vec<&str> = text.split('.').collect();
    parts.len() == 3
        && parts
            .iter()
            .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
}

fn failure_reason(out: &Output) -> String {
    let last = |text: &str| {
        text.lines()
            .map(str::trim)
            .rfind(|l| !l.is_empty())
            .map(str::to_string)
    };
    last(&out.stderr)
        .or_else(|| last(&out.stdout))
        .unwrap_or_else(|| "Lệnh thất bại".to_string())
}

fn run_error_reason(e: RunError) -> String {
    match e {
        RunError::Timeout => TIMEOUT_REASON.to_string(),
        RunError::Spawn(m) => m,
    }
}

pub fn installed(runner: &dyn CommandRunner, claude: &Path) -> Result<String, String> {
    let program = claude.to_string_lossy();
    let out = runner
        .run(&program, &["--version"], VERSION_TIMEOUT)
        .map_err(run_error_reason)?;
    if !out.success {
        return Err(failure_reason(&out));
    }
    out.stdout
        .split_whitespace()
        .next()
        .filter(|v| is_version(v))
        .map(str::to_string)
        .ok_or_else(|| format!("Không đọc được phiên bản: {}", out.stdout.trim()))
}

pub fn latest(runner: &dyn CommandRunner) -> Result<String, String> {
    let out = runner
        .run(CURL, &["-fsS", "-m", "5", LATEST_URL], LATEST_TIMEOUT)
        .map_err(run_error_reason)?;
    if !out.success {
        return Err(failure_reason(&out));
    }
    let body = out.stdout.trim();
    if is_version(body) {
        Ok(body.to_string())
    } else {
        Err("Phản hồi không phải số phiên bản".to_string())
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum UpdateOutcome {
    Updated(String),
    AlreadyLatest(String),
}

pub fn update(runner: &dyn CommandRunner, claude: &Path) -> Result<UpdateOutcome, String> {
    let before = installed(runner, claude)?;
    let program = claude.to_string_lossy();
    let out = runner
        .run(&program, &["update"], UPDATE_TIMEOUT)
        .map_err(run_error_reason)?;
    if !out.success {
        return Err(failure_reason(&out));
    }
    let after = installed(runner, claude)?;
    Ok(if after == before {
        UpdateOutcome::AlreadyLatest(after)
    } else {
        UpdateOutcome::Updated(after)
    })
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VersionInfo {
    pub installed: Option<String>,
    pub installed_error: Option<String>,
    pub latest: Option<String>,
    pub latest_error: Option<String>,
}

#[derive(Serialize, Debug, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum UpdateResult {
    Updated { version: String },
    AlreadyLatest { version: String },
    Failed { reason: String },
    Busy,
}

const NOT_FOUND: &str = "Không tìm thấy Claude Code";

fn split<T>(r: Result<T, String>) -> (Option<T>, Option<String>) {
    match r {
        Ok(v) => (Some(v), None),
        Err(e) => (None, Some(e)),
    }
}

#[tauri::command]
pub async fn claude_version_info(state: State<'_, AppState>) -> Result<VersionInfo, String> {
    let launch = state.launch.clone();
    let (claude, path) = tauri::async_runtime::spawn_blocking(move || {
        let l = launch.get();
        (l.claude.clone(), l.path.clone())
    })
    .await
    .map_err(|e| e.to_string())?;
    let latest_path = path.clone();
    let installed_task = tauri::async_runtime::spawn_blocking(move || match claude {
        Some(c) => installed(&SystemRunner { path }, &c),
        None => Err(NOT_FOUND.to_string()),
    });
    let latest_task =
        tauri::async_runtime::spawn_blocking(move || latest(&SystemRunner { path: latest_path }));
    let (installed, latest) = (installed_task.await, latest_task.await);
    let flatten = |r: Result<Result<String, String>, _>| match r {
        Ok(v) => v,
        Err(e) => Err(format!("{e}")),
    };
    let (installed, installed_error) = split(flatten(installed));
    let (latest, latest_error) = split(flatten(latest));
    Ok(VersionInfo {
        installed,
        installed_error,
        latest,
        latest_error,
    })
}

static UPDATING: AtomicBool = AtomicBool::new(false);

struct UpdateGuard<'a>(&'a AtomicBool);

impl<'a> UpdateGuard<'a> {
    fn acquire(flag: &'a AtomicBool) -> Option<Self> {
        (!flag.swap(true, Ordering::SeqCst)).then_some(UpdateGuard(flag))
    }
}

impl Drop for UpdateGuard<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}

fn run_update(
    flag: &AtomicBool,
    runner: &dyn CommandRunner,
    claude: Option<&Path>,
) -> UpdateResult {
    let Some(_guard) = UpdateGuard::acquire(flag) else {
        return UpdateResult::Busy;
    };
    let Some(claude) = claude else {
        return UpdateResult::Failed {
            reason: NOT_FOUND.to_string(),
        };
    };
    match update(runner, claude) {
        Ok(UpdateOutcome::Updated(version)) => UpdateResult::Updated { version },
        Ok(UpdateOutcome::AlreadyLatest(version)) => UpdateResult::AlreadyLatest { version },
        Err(reason) => UpdateResult::Failed { reason },
    }
}

#[tauri::command]
pub async fn update_claude_code(state: State<'_, AppState>) -> Result<UpdateResult, String> {
    let launch = state.launch.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let l = launch.get();
        run_update(
            &UPDATING,
            &SystemRunner {
                path: l.path.clone(),
            },
            l.claude.as_deref(),
        )
    })
    .await
    .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::collections::VecDeque;

    use super::*;

    #[cfg(unix)]
    #[test]
    fn system_runner_returns_when_a_grandchild_keeps_the_pipe_open() {
        let runner = SystemRunner {
            path: std::env::var("PATH").unwrap_or_default(),
        };
        let started = Instant::now();
        let out = runner.run(
            "/bin/sh",
            &["-c", "sleep 20 & echo done"],
            Duration::from_secs(1),
        );
        assert!(started.elapsed() < Duration::from_secs(5));
        assert!(out.is_ok_and(|o| o.success));
    }

    type Canned = Result<Output, RunError>;

    #[derive(Default)]
    struct Fake {
        replies: RefCell<VecDeque<Canned>>,
        calls: RefCell<Vec<String>>,
    }

    impl Fake {
        fn with(replies: Vec<Canned>) -> Self {
            Fake {
                replies: RefCell::new(replies.into()),
                calls: RefCell::default(),
            }
        }
    }

    impl CommandRunner for Fake {
        fn run(&self, program: &str, args: &[&str], _: Duration) -> Canned {
            self.calls
                .borrow_mut()
                .push(format!("{program} {}", args.join(" ")));
            self.replies
                .borrow_mut()
                .pop_front()
                .expect("unexpected command")
        }
    }

    fn ok(stdout: &str) -> Canned {
        Ok(Output {
            success: true,
            stdout: stdout.into(),
            stderr: String::new(),
        })
    }

    fn fail(stderr: &str) -> Canned {
        Ok(Output {
            success: false,
            stdout: String::new(),
            stderr: stderr.into(),
        })
    }

    fn claude() -> &'static Path {
        Path::new("/bin/claude")
    }

    #[test]
    fn installed_reads_the_leading_version() {
        let fake = Fake::with(vec![ok("2.1.332 (Claude Code)\n")]);
        assert_eq!(installed(&fake, claude()), Ok("2.1.332".to_string()));
        assert_eq!(fake.calls.borrow()[0], "/bin/claude --version");
    }

    #[test]
    fn installed_rejects_unparsable_output() {
        let fake = Fake::with(vec![ok("hello\n")]);
        assert!(installed(&fake, claude()).is_err());
    }

    #[test]
    fn latest_accepts_a_plain_version() {
        let fake = Fake::with(vec![ok("2.1.340\n")]);
        assert_eq!(latest(&fake), Ok("2.1.340".to_string()));
        let call = fake.calls.borrow()[0].clone();
        assert!(call.contains("-fsS -m 5 https://downloads.claude.ai/claude-code-releases/latest"));
    }

    #[test]
    fn latest_rejects_a_bad_body() {
        let fake = Fake::with(vec![ok("<html>Not found</html>")]);
        assert!(latest(&fake).is_err());
    }

    #[test]
    fn latest_reports_a_curl_failure() {
        let fake = Fake::with(vec![fail("curl: (6) Could not resolve host\n")]);
        assert_eq!(
            latest(&fake),
            Err("curl: (6) Could not resolve host".to_string())
        );
    }

    #[test]
    fn update_failure_reason_is_the_last_stderr_line() {
        let fake = Fake::with(vec![
            ok("2.1.332 (Claude Code)"),
            fail("warn\n\nnetwork down\n\n"),
        ]);
        assert_eq!(update(&fake, claude()), Err("network down".to_string()));
    }

    #[test]
    fn update_failure_falls_back_to_stdout() {
        let bad = Ok(Output {
            success: false,
            stdout: "no way\n".into(),
            stderr: String::new(),
        });
        let fake = Fake::with(vec![ok("2.1.332 (Claude Code)"), bad]);
        assert_eq!(update(&fake, claude()), Err("no way".to_string()));
    }

    #[test]
    fn update_to_the_same_version_is_already_latest() {
        let fake = Fake::with(vec![
            ok("2.1.332 (Claude Code)"),
            ok("Claude Code is up to date (2.1.332)"),
            ok("2.1.332 (Claude Code)"),
        ]);
        assert_eq!(
            update(&fake, claude()),
            Ok(UpdateOutcome::AlreadyLatest("2.1.332".to_string()))
        );
    }

    #[test]
    fn update_to_a_newer_version_is_updated() {
        let fake = Fake::with(vec![
            ok("2.1.332 (Claude Code)"),
            ok("Updated"),
            ok("2.1.340 (Claude Code)"),
        ]);
        assert_eq!(
            update(&fake, claude()),
            Ok(UpdateOutcome::Updated("2.1.340".to_string()))
        );
    }

    #[test]
    fn update_timeout_has_its_own_reason() {
        let fake = Fake::with(vec![ok("2.1.332 (Claude Code)"), Err(RunError::Timeout)]);
        assert_eq!(
            update(&fake, claude()),
            Err("Hết thời gian chờ".to_string())
        );
    }

    #[test]
    fn run_update_without_claude_fails_clearly() {
        let fake = Fake::default();
        assert_eq!(
            run_update(&AtomicBool::new(false), &fake, None),
            UpdateResult::Failed {
                reason: NOT_FOUND.to_string()
            }
        );
    }

    #[test]
    fn a_second_update_while_one_runs_is_busy() {
        let flag = AtomicBool::new(false);
        let guard = UpdateGuard::acquire(&flag).expect("free");
        assert_eq!(
            run_update(&flag, &Fake::default(), Some(claude())),
            UpdateResult::Busy
        );
        drop(guard);
        let fake = Fake::with(vec![ok("2.1.332"), ok(""), ok("2.1.332")]);
        assert_eq!(
            run_update(&flag, &fake, Some(claude())),
            UpdateResult::AlreadyLatest {
                version: "2.1.332".to_string()
            }
        );
    }

    #[test]
    fn results_serialize_for_the_frontend() {
        let json = serde_json::to_string(&UpdateResult::AlreadyLatest {
            version: "1.2.3".into(),
        })
        .unwrap();
        assert_eq!(json, r#"{"kind":"alreadyLatest","version":"1.2.3"}"#);
        assert_eq!(
            serde_json::to_string(&UpdateResult::Busy).unwrap(),
            r#"{"kind":"busy"}"#
        );
    }
}
