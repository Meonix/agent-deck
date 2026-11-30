## Context

See proposal.md › Why. UI: `design/agent-deck/oneui/design.html` › `#settings`, `#settings-loading`, `#settings-error`, `#settings-done`, `#settings-empty`, `#settings-resume-blocked`, `#settings-narrow` (design-ui, 2026-11-30). This document does not copy its layout or tokens.

Current state:
- Every session (new and resume) is spawned in one place, `PtySpawner::spawn` (`src-tauri/src/pane_commands.rs:468`). Today it passes an inline `--settings <json>` holding only hooks and the status line, and only when the hook server started (`:507`), then `--resume <id>` or `--session-id <id>`. No `--permission-mode`.
- The environment is the app's own, filtered by `launcher::session_env` (`launcher.rs:188`); the shell's exported vars do not reach a Finder-launched app.
- `~/.claude/settings.json` on the dev machine sets `permissions.defaultMode: "auto"` and `env.CLAUDE_CODE_EXPERIMENTAL_CODE_MODE: "1"`.
- App preferences that Rust needs are stored as JSON in the app data folder (`workspace/store.rs`: atomic write via `.tmp` + rename, corrupt file moved to `.bak`).
- Prompt Files live in `<app data>/prompt-files/<ms>-<counter>/<name>`; nothing deletes them; the backend does not know which pane a file belongs to.
- The claude binary path is resolved once at startup (`LaunchLookup`, cached). The app never reads the Claude Code version.

Claude Code facts this design relies on (code.claude.com/docs, read 2026-11-29):
- `--permission-mode <mode>` wins over `permissions.defaultMode` in any settings file, also on `--resume` (docs/en/permission-modes, docs/en/sessions).
- `--settings` keys win over user and project settings, merged key by key; it is not restored on resume and must be passed again (docs/en/settings, docs/en/sessions).
- `CLAUDE_CODE_EXPERIMENTAL_CODE_MODE`: "With a `0` in one place, Code Mode stays off even if you set `1` in another"; a Code Mode session refuses to resume with Code Mode off (docs/en/code-mode).
- `claude update` updates now and prints "Claude Code is up to date (<v>)" when already latest; `https://downloads.claude.ai/claude-code-releases/latest` returns the latest version as plain text (measured 2026-11-29: `2.1.332`).

## Goals / Non-Goals

Goals: the seams below are the only places behaviour is decided; everything else is wiring.

Non-Goals: see proposal.md › Non-Goals. Also: no settings sync between machines; no migration of the old dev-machine settings into the app.

## Decisions

### D1. Settings live in Rust, in `<app data>/settings.json`
`SettingsStore` (new `settings.rs`) follows `WorkspaceStore`: `{version, permissionMode, codeMode, codeModeSessions}`; missing file → defaults (`auto`, `true`, empty); corrupt file → moved to `.bak`, defaults. Held in `AppState` behind a `Mutex`, read by `PtySpawner` at spawn time.
- Why over localStorage (approach B, rejected at GATE 1): pane restore and the resume guard (SRS-FR-182) both go through `open_pane`; deciding in Rust keeps one source of truth.
- Why over `tauri-plugin-store` (approach C): a new dependency for what the repo already does in 50 lines.
- `codeModeSessions` is a set of session ids; capped at the 500 most recent to stay small (a session id is 36 bytes).

### D2. One place builds the Claude Code arguments
A pure function `session_args(settings, hooks_json: Option<Value>, session_id, resume) -> Result<Vec<String>, OpenError>` replaces the inline pushes in `PtySpawner::spawn`:
- always `--permission-mode <mode>`;
- always one `--settings <json>`: the hook JSON when the hook server runs, plus `"env": {"CLAUDE_CODE_EXPERIMENTAL_CODE_MODE": "1" | "0"}`. Without hooks the JSON holds only `env`.
- resume + Code Mode off + id in `codeModeSessions` → `Err(OpenError::CodeModeOff)`; nothing is spawned.
- after a successful spawn: Code Mode on → insert the id; off → remove it.
- Why env inside `--settings` and not the process env: the docs say a settings-file `env` entry replaces the inherited value in most sessions, so a process-env `0` might lose to the user's `"1"`; `--settings` outranks user settings and a `0` anywhere turns Code Mode off.

### D3. The pane shows `code_mode_off`
`open_error` maps `OpenError::CodeModeOff` to `"code_mode_off"`. `ChatView` and `TerminalPane` render the error block of `#settings-resume-blocked` ("Bật Code Mode để mở lại" + one explaining line) instead of the generic "Không khởi động được Claude Code".

### D4. Claude Code version and update through a runner seam
New `claude_version.rs` with a `CommandRunner` trait (real: `std::process::Command`; tests: a fake returning canned stdout/stderr/status):
- `installed(runner, claude_path)` runs `claude --version`, parses the leading `x.y.z`.
- `latest(runner)` runs `curl -fsS -m 5 https://downloads.claude.ai/claude-code-releases/latest` (the `CURL` constant hooks already use: `curl.exe` on Windows); a body that is not `x.y.z` is an error. CSP blocks network from the webview, so this stays in Rust.
- `update(runner, claude_path)` runs `claude update`; non-zero exit → `Err(reason)` where reason is the last non-empty stderr line (or stdout); zero exit → re-read `installed`; equal to the version before → `AlreadyLatest`, else `Updated(v)`.
- Tauri commands `claude_version_info` (installed + latest, run in parallel on blocking threads) and `update_claude_code`. A second `update_claude_code` while one runs returns `busy`; the UI also locks the button.
- `CHECKED_VERSION = "2.1.332"` lives in the frontend next to the screen patterns it describes (`claudeScreenText.ts`), and the chip compares against it.

### D5. Prompt File ownership in memory, clearing by folder age
- `save_prompt_file` and `copy_prompt_file` take a new `paneId` argument; the backend records `folder → pane` in a `Mutex<HashMap>` in `AppState`. Nothing is persisted: after a relaunch no pane is open, so every file is "used by no open pane" — consistent with SRS-FR-179 Giải thích.
- `prompt_files::clear_candidates(root, now, in_use)` lists folders under `root` whose name starts with an epoch-ms older than 1 hour and whose pane is not open (pane ids from `PaneRegistry`). `clear` deletes only those folders, only direct children of `root`, never following symlinks out of `root`, and returns the bytes freed.
- `prompt_files_summary` (count + bytes) feeds the card before clearing; `clear_prompt_files` returns bytes freed.

### D6. Frontend
- `SettingsDialog.tsx` (two columns ≥ 960 px window width, one column below), opened from a Cài đặt button added to the Sidebar foot next to Thêm folder; focus handled with the existing `useModalFocus`.
- `SessionsClient` gains `getSettings`, `setPermissionMode`, `setCodeMode`, `claudeVersionInfo`, `updateClaudeCode`, `promptFilesSummary`, `clearPromptFiles`; `savePromptFile`/`copyPromptFile` gain `paneId`.
- New labels in `labels.ts` (SRS Bảng nhãn, CR-024).

## Seams to test (approve at GATE 2)

1. `SettingsStore` (Rust unit): defaults, round trip, corrupt → `.bak`, `codeModeSessions` insert/remove/cap. — SRS-FR-177, SRS-FR-181.
2. `session_args` (Rust unit, pure): mode flag for each mode; env `"1"`/`"0"` merged into the hook JSON and alone without hooks; `CodeModeOff` on a guarded resume; new session with Code Mode off is not guarded; existing arg tests (`pane_commands.rs` ~1054, ~1094) updated. — SRS-FR-177, SRS-FR-181, SRS-FR-182.
3. `claude_version` (Rust unit with a fake runner): parse `2.1.332 (Claude Code)`; bad latest body → error; update non-zero → reason; update to same version → `AlreadyLatest`; to newer → `Updated`. — SRS-FR-178, SRS-FR-183, SRS-FR-184, SRS-FR-185.
4. `prompt_files::clear_candidates` / `clear` (Rust unit on a temp dir): age boundary at 1 hour, open-pane file kept, unknown-owner old file deleted, a sibling file outside `prompt-files` and a symlink pointing outside untouched, bytes freed summed. — SRS-FR-179, SRS-FR-180.
5. `SettingsDialog` (RTL with a fake `SessionsClient`): opens from the Sidebar button, Esc closes; radio and toggle call the client; version line, "Không lấy được bản mới nhất", chip shown iff ≠ 2.1.332; Update ngay locked while running, "Đã là bản mới nhất", failure reason; Dọn disabled when nothing qualifies, "Đã giải phóng <size>"; no client call ever updates without a click. — SRS-FR-145, SRS-FR-177 to SRS-FR-187.
6. Pane error rendering (RTL): `code_mode_off` shows "Bật Code Mode để mở lại" in Chat and Term. — SRS-FR-182.

Not tested by unit: the real `claude`/`curl` processes and Claude Code honouring the flags — verified end to end (task 7).

## Risks / Trade-offs

- [Code Mode is experimental and may change or vanish (A-16)] → only one env name in one place (`session_args`); if Claude Code drops it, the toggle becomes a no-op, nothing breaks.
- [`claude update` may need a while or a TTY prompt] → run with stdin closed and a 5-minute timeout; timeout → failure reason "Hết thời gian chờ".
- [An update changes screen wording and breaks Input Ready (A-14)] → the user chose a manual button only (CR-024); the chip warns after the update.
- [Resuming a session from before this change that ran with Code Mode, while Code Mode is off] → not in `codeModeSessions`, so Claude Code refuses and the pane shows the generic start error (proposal Non-Goals).
- [Dev machine's `defaultMode: "auto"` hides whether the flag works] → SC-1 tests with `default` written in a temporary `CLAUDE_CONFIG_DIR`, not the real file.

## Migration Plan

None: a missing `settings.json` means defaults (auto, Code Mode on), which match the dev machine's current behaviour. Rollback = remove the file.
