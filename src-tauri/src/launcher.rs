use std::path::{Path, PathBuf};

pub const PATH_MARKER: &str = "__AD__";

/// Text between the first pair of `PATH_MARKER` in `output`, if any and non-empty.
pub fn parse_login_path(output: &str) -> Option<String> {
    let start = output.find(PATH_MARKER)? + PATH_MARKER.len();
    let len = output[start..].find(PATH_MARKER)?;
    let path = &output[start..start + len];
    (!path.is_empty()).then(|| path.to_string())
}

/// PATH as seen by the user's interactive login shell, so a Finder launch finds
/// `~/.local/bin`. Returns `fallback` on any failure.
pub fn login_shell_path(fallback: &str) -> String {
    login_shell_path_with(std::env::var("SHELL").ok().as_deref(), fallback)
}

#[cfg(unix)]
pub fn login_shell_path_with(shell: Option<&str>, fallback: &str) -> String {
    use std::io::Read;
    use std::os::unix::process::CommandExt;
    use std::process::{Command, Stdio};
    use std::sync::mpsc;
    use std::time::{Duration, Instant};

    let Some(shell) = shell.filter(|s| !s.is_empty()) else {
        return fallback.to_string();
    };
    let deadline = Instant::now() + Duration::from_secs(3);
    let script = format!("printf \"{PATH_MARKER}%s{PATH_MARKER}\" \"$PATH\"");
    let mut command = Command::new(shell);
    // `-i` too: installers often add `~/.local/bin` only in `~/.zshrc`, which
    // a login shell skips unless it is also interactive.
    command
        .args(["-i", "-l", "-c", &script])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    // In a session of its own the interactive shell has no controlling terminal
    // to take over from a terminal-launched app, and its group can be killed.
    unsafe {
        command.pre_exec(|| {
            if libc::setsid() == -1 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
    let Ok(mut child) = command.spawn() else {
        return fallback.to_string();
    };
    let Some(mut stdout) = child.stdout.take() else {
        stop(&mut child);
        return fallback.to_string();
    };

    // Read on a thread: a grandchild may keep the pipe open past the kill, and
    // the timeout must not wait for it.
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let mut buf = String::new();
        let _ = stdout.read_to_string(&mut buf);
        let _ = tx.send(buf);
    });
    let Ok(output) = rx.recv_timeout(deadline.saturating_duration_since(Instant::now())) else {
        stop(&mut child);
        return fallback.to_string();
    };
    loop {
        match child.try_wait() {
            Ok(Some(status)) if status.success() => {
                return parse_login_path(&output).unwrap_or_else(|| fallback.to_string());
            }
            Ok(Some(_)) => return fallback.to_string(),
            Ok(None) if Instant::now() < deadline => {
                std::thread::sleep(Duration::from_millis(10));
            }
            _ => {
                stop(&mut child);
                return fallback.to_string();
            }
        }
    }
}

/// Kills the shell with everything it started, then reaps it.
#[cfg(unix)]
fn stop(child: &mut std::process::Child) {
    // Not reaped yet, so the group id cannot have been reused.
    unsafe { libc::killpg(child.id() as libc::pid_t, libc::SIGKILL) };
    let _ = child.kill();
    let _ = child.wait();
}

#[cfg(not(unix))]
pub fn login_shell_path_with(_shell: Option<&str>, fallback: &str) -> String {
    fallback.to_string()
}

/// First entry of `path` containing an executable file `name`.
pub fn find_in_path(name: &str, path: &str) -> Option<PathBuf> {
    let names: Vec<String> = if cfg!(windows) {
        vec![
            name.to_string(),
            format!("{name}.exe"),
            format!("{name}.cmd"),
        ]
    } else {
        vec![name.to_string()]
    };
    std::env::split_paths(path)
        .filter(|dir| !dir.as_os_str().is_empty())
        .flat_map(|dir| names.iter().map(move |n| dir.join(n)))
        .find(|candidate| is_executable(candidate))
}

/// `claude` on `path`, else in the directories its installers use, for a
/// PATH that lacks them.
pub fn find_claude(path: &str, home: Option<&Path>) -> Option<PathBuf> {
    find_in_path("claude", path).or_else(|| {
        let dirs = std::env::join_paths(install_dirs(home)).ok()?;
        find_in_path("claude", dirs.to_str()?)
    })
}

#[cfg(unix)]
fn install_dirs(home: Option<&Path>) -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = home
        .map(|h| vec![h.join(".local/bin"), h.join(".claude/local")])
        .unwrap_or_default();
    dirs.extend(["/opt/homebrew/bin", "/usr/local/bin"].map(PathBuf::from));
    dirs
}

#[cfg(not(unix))]
fn install_dirs(home: Option<&Path>) -> Vec<PathBuf> {
    home.map(|h| vec![h.join(".local").join("bin")])
        .unwrap_or_default()
}

#[cfg(unix)]
pub(crate) fn is_executable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    path.metadata()
        .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}

#[cfg(not(unix))]
pub(crate) fn is_executable(path: &Path) -> bool {
    path.is_file()
}

/// Set by a Claude Code session or a terminal that launched the app; passed on,
/// they would make `claude` think it runs nested or inside that terminal, or
/// switch its colours off although the pane renders them.
const INHERITED_ONLY: [&str; 10] = [
    "CLAUDECODE",
    "CLAUDE_CODE_ENTRYPOINT",
    "CLAUDE_CODE_CHILD_SESSION",
    "CLAUDE_CODE_EXECPATH",
    "CLAUDE_CODE_SSE_PORT",
    "CLAUDE_PID",
    "TERM_SESSION_ID",
    "NO_COLOR",
    "FORCE_COLOR",
    STATUS_LINE_ENV,
];
const INHERITED_ONLY_PREFIXES: [&str; 6] = [
    "CLAUDE_CODE_SESSION_",
    "CLAUDE_CODE_MESSAGING_",
    "TERM_PROGRAM",
    "ITERM_",
    "VSCODE_",
    "npm_",
];

fn is_inherited_only(key: &str) -> bool {
    INHERITED_ONLY.contains(&key) || INHERITED_ONLY_PREFIXES.iter().any(|p| key.starts_with(p))
}

/// Set to `1` for every process the app starts (SRS-FR-186).
pub const AUTOUPDATER_ENV: &str = "DISABLE_AUTOUPDATER";

/// What would override a profile's own login if the app's environment held it (SRS-FR-237).
pub const PROFILE_AUTH_VARIABLES: [&str; 3] = ["ANTHROPIC_API_KEY", "ANTHROPIC_AUTH_TOKEN", "CLAUDE_CODE_OAUTH_TOKEN"];
pub const CONFIG_DIR_ENV: &str = "CLAUDE_CONFIG_DIR";

/// The environment of a process on an added profile: its own config folder and none of the
/// token variables. `None` is the default profile, whose environment stays as it is.
pub fn profile_env(mut env: Vec<(String, String)>, config_dir: Option<&Path>) -> Vec<(String, String)> {
    let Some(config_dir) = config_dir else { return env };
    env.retain(|(key, _)| key != CONFIG_DIR_ENV && !PROFILE_AUTH_VARIABLES.contains(&key.as_str()));
    env.push((CONFIG_DIR_ENV.to_string(), config_dir.display().to_string()));
    env
}

/// The line the Home Terminal runs so the user logs in on a profile (SRS-FR-235).
pub fn login_command(claude: &Path, config_dir: &Path) -> String {
    if cfg!(windows) { powershell_login_command(claude, config_dir) } else { unix_login_command(claude, config_dir) }
}

fn sh_quote(text: &str) -> String {
    format!("'{}'", text.replace('\'', r"'\''"))
}

fn unix_login_command(claude: &Path, config_dir: &Path) -> String {
    let unset: String = PROFILE_AUTH_VARIABLES.iter().map(|v| format!("-u {v} ")).collect();
    format!("env {unset}{CONFIG_DIR_ENV}={} {}", sh_quote(&config_dir.display().to_string()), sh_quote(&claude.display().to_string()))
}

/// PowerShell also reads the typographic single quotes as quote marks.
fn ps_quote(text: &str) -> String {
    let mut quoted = String::from("'");
    for c in text.chars() {
        quoted.push(c);
        if matches!(c, '\'' | '\u{2018}' | '\u{2019}' | '\u{201A}' | '\u{201B}') {
            quoted.push(c);
        }
    }
    quoted.push('\'');
    quoted
}

/// A child PowerShell, so the Home Terminal's own shell keeps its environment.
fn powershell_login_command(claude: &Path, config_dir: &Path) -> String {
    let removed: Vec<String> = PROFILE_AUTH_VARIABLES.iter().map(|v| format!("Env:{v}")).collect();
    let inner = format!(
        "$env:{CONFIG_DIR_ENV}={}; Remove-Item {} -ErrorAction Ignore; & {}",
        ps_quote(&config_dir.display().to_string()),
        removed.join(","),
        ps_quote(&claude.display().to_string())
    );
    format!("powershell.exe -NoLogo -NoProfile -Command {}", ps_quote(&inner))
}

/// The user's own status line command, run by the app's status line wrapper.
pub const STATUS_LINE_ENV: &str = "AGENT_DECK_STATUSLINE";

/// Environment for a session: `base` without what only the launching context
/// set, with PATH/TERM/COLORTERM and DISABLE_AUTOUPDATER=1 (SRS-FR-186) set, plus `LANG` only when no locale variable
/// is present, and `STATUS_LINE_ENV` when the user has a status line.
pub fn session_env(
    base: &[(String, String)],
    resolved_path: &str,
    status_line: Option<&str>,
) -> Vec<(String, String)> {
    const OVERRIDDEN: [&str; 4] = ["PATH", "TERM", "COLORTERM", AUTOUPDATER_ENV];
    let mut env: Vec<(String, String)> = base
        .iter()
        .filter(|(k, _)| !OVERRIDDEN.contains(&k.as_str()) && !is_inherited_only(k))
        .cloned()
        .collect();
    let has_locale = env
        .iter()
        .any(|(k, _)| matches!(k.as_str(), "LANG" | "LC_ALL" | "LC_CTYPE"));
    env.push(("PATH".into(), resolved_path.into()));
    env.push(("TERM".into(), "xterm-256color".into()));
    env.push(("COLORTERM".into(), "truecolor".into()));
    env.push((AUTOUPDATER_ENV.into(), "1".into()));
    if !has_locale {
        env.push(("LANG".into(), "en_US.UTF-8".into()));
    }
    if let Some(command) = status_line {
        env.push((STATUS_LINE_ENV.into(), command.into()));
    }
    env
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(unix)]
    use std::fs;
    #[cfg(unix)]
    use std::time::{Duration, Instant};

    #[test]
    fn parse_extracts_between_markers_ignoring_noise() {
        assert_eq!(
            parse_login_path("motd\n__AD__/a:/b__AD__\n"),
            Some("/a:/b".to_string())
        );
    }

    #[test]
    fn parse_without_markers_is_none() {
        assert_eq!(parse_login_path("/a:/b"), None);
        assert_eq!(parse_login_path("__AD__/a:/b"), None);
    }

    #[test]
    fn parse_empty_between_markers_is_none() {
        assert_eq!(parse_login_path("x__AD____AD__y"), None);
    }

    #[test]
    fn login_shell_missing_shell_returns_fallback() {
        assert_eq!(login_shell_path_with(None, "/fb"), "/fb");
        assert_eq!(
            login_shell_path_with(Some("/nonexistent/shell"), "/fb"),
            "/fb"
        );
    }

    #[cfg(unix)]
    #[test]
    fn login_shell_real_shell_returns_path() {
        let p = login_shell_path_with(Some("/bin/sh"), "/fb");
        assert!(!p.is_empty());
        assert_ne!(p, "/fb");
    }

    #[cfg(unix)]
    #[test]
    fn login_shell_timeout_returns_fallback() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let fake = dir.path().join("slowsh");
        fs::write(&fake, "#!/bin/sh\nexec sleep 10\n").unwrap();
        fs::set_permissions(&fake, fs::Permissions::from_mode(0o755)).unwrap();
        let start = Instant::now();
        let p = login_shell_path_with(fake.to_str(), "/fb");
        assert_eq!(p, "/fb");
        assert!(start.elapsed() < Duration::from_secs(5));
    }

    #[cfg(unix)]
    fn fake_shell(dir: &std::path::Path, body: &str) -> PathBuf {
        use std::os::unix::fs::PermissionsExt;
        let shell = dir.join("fakesh");
        fs::write(&shell, format!("#!/bin/sh\n{body}")).unwrap();
        fs::set_permissions(&shell, fs::Permissions::from_mode(0o755)).unwrap();
        shell
    }

    /// `~/.local/bin` is often added only in `~/.zshrc`, which a login shell
    /// reads only when it is also interactive.
    #[cfg(unix)]
    #[test]
    fn login_shell_runs_interactive_so_rc_files_count() {
        let dir = tempfile::tempdir().unwrap();
        let shell = fake_shell(
            dir.path(),
            "for a in \"$@\"; do [ \"$a\" = -i ] && printf '__AD__/rc/bin__AD__'; done\nexit 0\n",
        );
        assert_eq!(login_shell_path_with(shell.to_str(), "/fb"), "/rc/bin");
    }

    #[cfg(unix)]
    #[test]
    fn login_shell_deadline_covers_a_shell_that_outlives_its_output() {
        let dir = tempfile::tempdir().unwrap();
        let shell = fake_shell(dir.path(), "printf '__AD__/x__AD__'\nexec >&-\nsleep 10\n");
        let start = Instant::now();
        let p = login_shell_path_with(shell.to_str(), "/fb");
        assert_eq!(p, "/fb");
        assert!(
            start.elapsed() < Duration::from_millis(3500),
            "{:?}",
            start.elapsed()
        );
    }

    #[cfg(unix)]
    #[test]
    fn find_claude_prefers_the_path() {
        let bin = tempfile::tempdir().unwrap();
        let home = tempfile::tempdir().unwrap();
        make_file(bin.path(), "claude", 0o755);
        fs::create_dir_all(home.path().join(".local/bin")).unwrap();
        make_file(&home.path().join(".local/bin"), "claude", 0o755);
        assert_eq!(
            find_claude(bin.path().to_str().unwrap(), Some(home.path())),
            Some(bin.path().join("claude"))
        );
    }

    #[cfg(unix)]
    #[test]
    fn find_claude_probes_known_install_dirs_in_order() {
        let home = tempfile::tempdir().unwrap();
        let local_bin = home.path().join(".local/bin");
        let claude_local = home.path().join(".claude/local");
        fs::create_dir_all(&local_bin).unwrap();
        fs::create_dir_all(&claude_local).unwrap();
        make_file(&claude_local, "claude", 0o755);
        assert_eq!(
            find_claude("", Some(home.path())),
            Some(claude_local.join("claude"))
        );
        make_file(&local_bin, "claude", 0o755);
        assert_eq!(
            find_claude("", Some(home.path())),
            Some(local_bin.join("claude"))
        );
    }

    #[cfg(windows)]
    #[test]
    fn find_claude_probes_the_native_install_dir_on_windows() {
        let home = tempfile::tempdir().unwrap();
        let local_bin = home.path().join(".local").join("bin");
        std::fs::create_dir_all(&local_bin).unwrap();
        std::fs::write(local_bin.join("claude.exe"), "").unwrap();
        assert_eq!(
            find_claude("", Some(home.path())),
            Some(local_bin.join("claude.exe"))
        );
    }

    #[cfg(unix)]
    fn make_file(dir: &std::path::Path, name: &str, mode: u32) {
        use std::os::unix::fs::PermissionsExt;
        let f = dir.join(name);
        fs::write(&f, "#!/bin/sh\n").unwrap();
        fs::set_permissions(&f, fs::Permissions::from_mode(mode)).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn find_in_path_picks_first_dir_with_executable() {
        let a = tempfile::tempdir().unwrap();
        let b = tempfile::tempdir().unwrap();
        make_file(b.path(), "claude", 0o755);
        let path = std::env::join_paths([a.path(), b.path()]).unwrap();
        assert_eq!(
            find_in_path("claude", path.to_str().unwrap()),
            Some(b.path().join("claude"))
        );
    }

    #[cfg(unix)]
    #[test]
    fn find_in_path_skips_non_executable() {
        let a = tempfile::tempdir().unwrap();
        make_file(a.path(), "claude", 0o644);
        assert_eq!(find_in_path("claude", a.path().to_str().unwrap()), None);
    }

    #[test]
    fn find_in_path_empty_path_is_none() {
        assert_eq!(find_in_path("claude", ""), None);
    }

    fn get<'a>(env: &'a [(String, String)], k: &str) -> Option<&'a str> {
        env.iter().find(|(n, _)| n == k).map(|(_, v)| v.as_str())
    }

    fn pair(k: &str, v: &str) -> (String, String) {
        (k.to_string(), v.to_string())
    }

    #[test]
    fn session_env_adds_defaults() {
        let env = session_env(&[pair("HOME", "/h")], "/p", None);
        assert_eq!(get(&env, "PATH"), Some("/p"));
        assert_eq!(get(&env, "TERM"), Some("xterm-256color"));
        assert_eq!(get(&env, "COLORTERM"), Some("truecolor"));
        assert_eq!(get(&env, "LANG"), Some("en_US.UTF-8"));
        assert_eq!(get(&env, "HOME"), Some("/h"));
    }

    #[test]
    fn session_env_keeps_existing_locale() {
        let env = session_env(&[pair("LC_ALL", "vi_VN.UTF-8")], "/p", None);
        assert_eq!(get(&env, "LC_ALL"), Some("vi_VN.UTF-8"));
        assert_eq!(get(&env, "LANG"), None);
    }

    #[test]
    fn session_env_drops_colour_switches_of_the_launching_context() {
        let base = [pair("NO_COLOR", "1"), pair("FORCE_COLOR", "0")];
        let env = session_env(&base, "/p", None);
        assert_eq!(get(&env, "NO_COLOR"), None);
        assert_eq!(get(&env, "FORCE_COLOR"), None);
        assert_eq!(get(&env, "COLORTERM"), Some("truecolor"));
    }

    #[test]
    fn session_env_drops_what_the_parent_terminal_and_claude_set() {
        let leaked = [
            "CLAUDECODE",
            "CLAUDE_CODE_ENTRYPOINT",
            "CLAUDE_CODE_SESSION_ID",
            "CLAUDE_CODE_SESSION_ACCESS_TOKEN",
            "CLAUDE_CODE_CHILD_SESSION",
            "CLAUDE_CODE_MESSAGING_SOCKET",
            "CLAUDE_CODE_EXECPATH",
            "CLAUDE_CODE_SSE_PORT",
            "CLAUDE_PID",
            "TERM_PROGRAM",
            "TERM_PROGRAM_VERSION",
            "TERM_SESSION_ID",
            "ITERM_SESSION_ID",
            "ITERM_PROFILE",
            "VSCODE_PID",
            "VSCODE_GIT_IPC_HANDLE",
            "npm_config_prefix",
            "npm_lifecycle_event",
        ];
        let kept = [
            "CLAUDE_CODE_USE_BEDROCK",
            "CLAUDE_CODE_MAX_OUTPUT_TOKENS",
            "ANTHROPIC_API_KEY",
            "ANTHROPIC_BASE_URL",
            "HOME",
            "SHELL",
            "NPM_TOKEN",
        ];
        let base: Vec<_> = leaked.iter().chain(&kept).map(|k| pair(k, "v")).collect();
        let env = session_env(&base, "/p", None);
        for k in leaked {
            assert_eq!(get(&env, k), None, "{k} leaked");
        }
        for k in kept {
            assert_eq!(get(&env, k), Some("v"), "{k} dropped");
        }
    }

    #[test]
    fn an_added_profile_gets_its_folder_and_no_token() {
        let base = [pair("HOME", "/h"), pair("ANTHROPIC_API_KEY", "k"), pair("ANTHROPIC_AUTH_TOKEN", "t"), pair("CLAUDE_CODE_OAUTH_TOKEN", "o"), pair("CLAUDE_CONFIG_DIR", "/elsewhere")];
        let env = profile_env(base.to_vec(), Some(Path::new("/h/.claude-profiles/p2")));
        assert_eq!(get(&env, "CLAUDE_CONFIG_DIR"), Some(Path::new("/h/.claude-profiles/p2").display().to_string().as_str()));
        assert_eq!(env.iter().filter(|(k, _)| k == "CLAUDE_CONFIG_DIR").count(), 1);
        for gone in PROFILE_AUTH_VARIABLES {
            assert_eq!(get(&env, gone), None, "{gone}");
        }
        assert_eq!(get(&env, "HOME"), Some("/h"));
    }

    #[test]
    fn the_default_profile_keeps_the_environment() {
        let base = vec![pair("ANTHROPIC_API_KEY", "k"), pair("CLAUDE_CONFIG_DIR", "/elsewhere")];
        assert_eq!(profile_env(base.clone(), None), base);
    }

    #[test]
    fn the_unix_login_command_runs_claude_with_the_profile_and_no_token() {
        let line = unix_login_command(Path::new("/usr/bin/claude"), Path::new("/h/it's/p2"));
        assert_eq!(
            line,
            r#"env -u ANTHROPIC_API_KEY -u ANTHROPIC_AUTH_TOKEN -u CLAUDE_CODE_OAUTH_TOKEN CLAUDE_CONFIG_DIR='/h/it'\''s/p2' '/usr/bin/claude'"#
        );
    }

    #[test]
    fn a_powershell_quote_doubles_every_single_quote_mark() {
        assert_eq!(ps_quote("O\u{2019}Brien \u{2018}x' "), "'O\u{2019}\u{2019}Brien \u{2018}\u{2018}x'' '");
    }

    #[test]
    fn the_powershell_login_command_runs_claude_in_a_child_shell() {
        let line = powershell_login_command(Path::new(r"C:\bin\claude.exe"), Path::new(r"C:\Users\o'k\.claude-profiles\p2"));
        assert_eq!(
            line,
            r#"powershell.exe -NoLogo -NoProfile -Command '$env:CLAUDE_CONFIG_DIR=''C:\Users\o''''k\.claude-profiles\p2''; Remove-Item Env:ANTHROPIC_API_KEY,Env:ANTHROPIC_AUTH_TOKEN,Env:CLAUDE_CODE_OAUTH_TOKEN -ErrorAction Ignore; & ''C:\bin\claude.exe'''"#
        );
    }

    #[test]
    fn automatic_update_is_off_even_when_the_app_was_started_with_it_on() {
        let env = session_env(&[pair("DISABLE_AUTOUPDATER", "0")], "/p", None);
        let values: Vec<_> = env.iter().filter(|(k, _)| k == "DISABLE_AUTOUPDATER").map(|(_, v)| v.as_str()).collect();
        assert_eq!(values, ["1"]);
        assert_eq!(get(&session_env(&[], "/p", None), "DISABLE_AUTOUPDATER"), Some("1"));
    }

    #[test]
    fn session_env_replaces_existing_path() {
        let env = session_env(&[pair("PATH", "/old")], "/new", None);
        assert_eq!(env.iter().filter(|(k, _)| k == "PATH").count(), 1);
        assert_eq!(get(&env, "PATH"), Some("/new"));
    }

    #[test]
    fn session_env_passes_the_users_status_line_only_when_there_is_one() {
        let inherited = [pair("AGENT_DECK_STATUSLINE", "stale")];
        let env = session_env(&inherited, "/p", Some("sh ~/.claude/statusline.sh"));
        assert_eq!(
            env.iter()
                .filter(|(k, _)| k == "AGENT_DECK_STATUSLINE")
                .count(),
            1
        );
        assert_eq!(
            get(&env, "AGENT_DECK_STATUSLINE"),
            Some("sh ~/.claude/statusline.sh")
        );
        let env = session_env(&inherited, "/p", None);
        assert_eq!(get(&env, "AGENT_DECK_STATUSLINE"), None);
    }
}
