## Context

CR-027 brings remote's `claude_version.rs` choice over. Today `launch_for` (pane_commands.rs) takes `find_claude(path, home)`, `claude_version.rs` reads the version in use and the latest release and runs `claude update`, and `SettingsDialog`'s ClaudeCodeCard shows both with Update ngay and a "Khác bản đã kiểm" chip against `CHECKED_VERSION` in `claudeScreenText.ts`. Measured on this Windows machine: the native installer keeps `%USERPROFILE%\.local\share\claude\versions\<v>` as a file with no extension (2.1.356 to 2.1.358 here, no 2.1.332).

## Goals / Non-Goals

Goals: SRS-FR-177, 178, 186, 187, 232; remove 183 to 185. Non-goals: see proposal.

## Decisions

- **D1 Choice at launch.** `claude_version::choose(home, path) -> Option<PathBuf>`: the tested file when `is_executable` holds, else `find_claude`. `launch_for` stores it in `Launch.claude`, so the session spawn and the version info read the same program. `TESTED = "2.1.332"` lives in `claude_version.rs`; `CHECKED_VERSION` in TS goes, the window gets the value from the backend.
- **D2 Version info.** `claude_version_info` returns `{installed, installedError, tested, pinned}`. When `Launch.claude` is the tested file the version is `TESTED` without running it (remote does the same); else `installed()` probes `--version` as today. `pinned` (`installed == TESTED`) is decided once in the backend and read by both the Settings card and the warning. A test fails when `src/components/fixtures/claude-screens.ts` holds no screen captured on `TESTED`, as remote's `tests/claude_fixtures.rs` does.
- **D3 Autoupdate off.** `session_env` overrides `DISABLE_AUTOUPDATER` with `1` like PATH/TERM, so every session and the Home Terminal shell (which uses `session_env` too) get it; a `claude` typed in that shell does not update either. Sessions also get it in the inline `--settings` `env`, as Code Mode does, since that outranks an `env` block in the user's own settings.
- **D4 Main-window warning.** `ClaudeVersionWarning` at the top of `<main>` in App reads `claudeVersionInfo` once at mount and renders a `role="status"` line "Claude Code <v> chưa test" only when `installed` is known and differs from `tested`. A failed or unreadable read renders nothing.
- **D5 Settings card.** ClaudeCodeCard shows `labels.claudeVersion(v, pinned)` → "Claude Code <v> (đã ghim)" / "(chưa test)", or `installedError`. UpdateStore, UpdateNote, Update ngay, the latest line and their labels are deleted.
- **D6 Default mode.** `Settings::default().permission_mode = Default`. A file that already holds `permissionMode` keeps it (serde reads the value).

## Test seams

- Rust: `choose` with a temp home (tested file present / absent / a directory instead of a file) and a temp PATH; `session_env` with and without an inherited `DISABLE_AUTOUPDATER`; `Settings::default`; `version_info` built from a `Launch` holding the tested path (no probe) and from a fake runner.
- Window: SettingsDialog with a fake `claudeVersionInfo`; `ClaudeVersionWarning` in App with a fake client; no Update ngay text anywhere.
- Real app: the session's `--permission-mode` and env on launch (fake model), and the spawn of an extension-less versions file on Windows.

## Risks / Trade-offs

- [Windows may refuse to start a file with no `.exe` extension] → measured 2026-12-25 on Windows 11 with `versions/2.1.356`: `std::process::Command` prints "2.1.356 (Claude Code)", and `PtySession::spawn` starts it under ConPTY (it answers with the terminal's cursor query). No fallback needed.
- [The tested 2.1.332 is not installed on this machine, so the warning always shows here] → expected by SRS-FR-187; the screen texts already follow 2.1.349 (CR-029).
