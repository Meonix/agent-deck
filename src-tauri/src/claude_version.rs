use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use serde::Serialize;
use tauri::State;

use crate::commands::AppState;
use crate::launcher::{find_claude, is_executable};

const VERSION_TIMEOUT: Duration = Duration::from_secs(10);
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
    /// Set for an added profile: its `CLAUDE_CONFIG_DIR`, and no token variable of the app's environment.
    pub profile: Option<PathBuf>,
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
        if let Some(dir) = &self.profile {
            for key in crate::launcher::PROFILE_AUTH_VARIABLES {
                command.env_remove(key);
            }
            command.env(crate::launcher::CONFIG_DIR_ENV, dir);
        }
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

/// The Claude Code version the screen texts were checked on (SRS-FR-232).
pub const TESTED: &str = "2.1.332";

/// The file Claude Code's native installer keeps for the tested version (A-19).
pub fn tested_build(home: &Path) -> PathBuf {
    home.join(".local").join("share").join("claude").join("versions").join(TESTED)
}

/// The tested build when it is installed, else `claude` as `find_claude` finds it.
pub fn choose(home: Option<&Path>, path: &str) -> Option<PathBuf> {
    home.map(tested_build)
        .filter(|build| is_executable(build))
        .or_else(|| find_claude(path, home))
}

#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct VersionInfo {
    pub installed: Option<String>,
    pub installed_error: Option<String>,
    pub tested: &'static str,
    /// Whether the version in use is the tested one (SRS-FR-178, SRS-FR-187).
    pub pinned: bool,
}

const NOT_FOUND: &str = "Không tìm thấy Claude Code";

pub fn version_info(runner: &dyn CommandRunner, claude: Option<&Path>, home: Option<&Path>) -> VersionInfo {
    let installed = match claude {
        None => Err(NOT_FOUND.to_string()),
        Some(c) if home.is_some_and(|h| tested_build(h) == c) => Ok(TESTED.to_string()),
        Some(c) => installed(runner, c),
    };
    let (installed, installed_error) = match installed {
        Ok(v) => (Some(v), None),
        Err(e) => (None, Some(e)),
    };
    let pinned = installed.as_deref() == Some(TESTED);
    VersionInfo { installed, installed_error, tested: TESTED, pinned }
}

#[tauri::command]
pub async fn claude_version_info(state: State<'_, AppState>) -> Result<VersionInfo, String> {
    let launch = state.launch.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let l = launch.get();
        let home = std::env::home_dir();
        version_info(&SystemRunner { path: l.path.clone(), profile: None }, l.claude.as_deref(), home.as_deref())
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
            profile: None,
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

    fn script(dir: &Path, name: &str) -> std::path::PathBuf {
        std::fs::create_dir_all(dir).unwrap();
        let file = dir.join(name);
        std::fs::write(&file, "#!/bin/sh\necho '9.9.9 (Claude Code)'\n").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        file
    }

    fn claude_name() -> &'static str {
        if cfg!(windows) { "claude.exe" } else { "claude" }
    }

    #[test]
    fn the_tested_build_wins_over_a_newer_claude_on_path() {
        let home = tempfile::tempdir().unwrap();
        let bin = tempfile::tempdir().unwrap();
        let tested = script(&home.path().join(".local").join("share").join("claude").join("versions"), TESTED);
        script(bin.path(), claude_name());
        assert_eq!(choose(Some(home.path()), bin.path().to_str().unwrap()), Some(tested));
    }

    #[test]
    fn without_the_tested_build_claude_on_path_runs() {
        let home = tempfile::tempdir().unwrap();
        let bin = tempfile::tempdir().unwrap();
        script(&home.path().join(".local").join("share").join("claude").join("versions"), "2.1.356");
        let on_path = script(bin.path(), claude_name());
        assert_eq!(choose(Some(home.path()), bin.path().to_str().unwrap()), Some(on_path));
    }

    #[test]
    fn a_folder_named_as_the_tested_version_is_skipped() {
        let home = tempfile::tempdir().unwrap();
        let bin = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(home.path().join(".local").join("share").join("claude").join("versions").join(TESTED)).unwrap();
        let on_path = script(bin.path(), claude_name());
        assert_eq!(choose(Some(home.path()), bin.path().to_str().unwrap()), Some(on_path));
    }

    #[test]
    fn the_tested_build_reports_the_tested_version_without_running() {
        let home = Path::new("/h");
        let fake = Fake::default();
        let info = version_info(&fake, Some(&tested_build(home)), Some(home));
        assert_eq!(info.installed.as_deref(), Some(TESTED));
        assert_eq!(info.tested, TESTED);
        assert!(info.pinned);
        assert!(fake.calls.borrow().is_empty());
    }

    #[test]
    fn another_claude_is_asked_its_version() {
        let fake = Fake::with(vec![ok("2.1.340 (Claude Code)\n")]);
        let info = version_info(&fake, Some(claude()), Some(Path::new("/h")));
        assert_eq!(info.installed.as_deref(), Some("2.1.340"));
        assert_eq!(info.installed_error, None);
        assert!(!info.pinned);
    }

    #[test]
    fn no_claude_says_so() {
        let info = version_info(&Fake::default(), None, None);
        assert_eq!(info.installed, None);
        assert_eq!(info.installed_error.as_deref(), Some(NOT_FOUND));
    }

    #[test]
    fn a_claude_on_path_reporting_the_tested_version_is_pinned() {
        let fake = Fake::with(vec![ok("2.1.332 (Claude Code)\n")]);
        assert!(version_info(&fake, Some(claude()), Some(Path::new("/h"))).pinned);
    }

    /// `None` when the screen fixtures hold a screen captured on `version`, else the failure to report.
    fn missing_capture(fixtures: &str, version: &str) -> Option<String> {
        let banner = format!("Claude Code v{version}");
        (!fixtures.contains(&banner)).then(|| format!("no screen captured on Claude Code {version}: add one to src/components/fixtures/claude-screens.ts before pinning it"))
    }

    fn screen_fixtures() -> String {
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../src/components/fixtures/claude-screens.ts")).unwrap()
    }

    #[test]
    fn the_tested_version_has_captured_screens() {
        if let Some(failure) = missing_capture(&screen_fixtures(), TESTED) {
            panic!("{failure}");
        }
    }

    #[test]
    fn a_version_without_captures_is_reported_by_name() {
        let failure = missing_capture(&screen_fixtures(), "0.0.0").expect("0.0.0 has no captures");
        assert!(failure.contains("0.0.0"), "{failure}");
    }

    #[test]
    fn version_info_serializes_for_the_window() {
        let json = serde_json::to_value(version_info(&Fake::default(), None, None)).unwrap();
        assert_eq!(json, serde_json::json!({"installed": null, "installedError": NOT_FOUND, "tested": TESTED, "pinned": false}));
    }
}
