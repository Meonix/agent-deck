## Why

BR-16 (BO-05) lets the user see the Claude Code version in use, with the app running the tested build and never updating it by itself. CR-027 (BO-06) brings this over from agent-deck-remote: Claude Code updates itself in the background, and a new build can change the screens the app reads (CR-029 had to follow 2.1.349). Today the app runs whatever `claude` is on PATH, lets Claude Code update itself, offers an Update ngay button, and shows the version mismatch only on the Settings Page. CR-027 also makes Thủ công (default) the default permission mode, as remote does, instead of Auto.

## What Changes

- **BREAKING** The default permission mode is default (Thủ công) instead of auto for a user who never chose one (SRS-FR-177).
- Sessions run with the installed build of the tested version (2.1.332) when it exists, else with `claude` on PATH (SRS-FR-232).
- Every process the app starts gets `DISABLE_AUTOUPDATER=1`; Claude Code's machine-wide settings stay untouched (SRS-FR-186).
- The Settings Page shows "Claude Code <v> (đã ghim)" on the tested version and "Claude Code <v> (chưa test)" otherwise (SRS-FR-178).
- While the version in use differs from the tested one, the main window shows "Claude Code <v> chưa test" (SRS-FR-187).
- **BREAKING** The latest version line, Update ngay and its failure note are removed (SRS-FR-183, SRS-FR-184, SRS-FR-185 deleted).

## Non-Goals

- Installing or downloading the tested build; the app only uses it when it is already installed.
- A main-window warning when the version in use cannot be read; the Settings Page shows the reason as today. The SRS names no warning for that case → /ba-change if wanted.
- Closing or hiding the main-window warning; the SRS names no such control.
- Changing a permission mode the user already saved.
- macOS is not checked in this change.

## Success Criteria

- SC-1: settings.json absent, new session → Claude Code starts with `--permission-mode default`.
- SC-2: `<home>/.local/share/claude/versions/2.1.332` present and a newer `claude` on PATH → sessions start that file; the Settings Page shows "Claude Code 2.1.332 (đã ghim)"; no warning in the main window.
- SC-3: no tested build, PATH `claude` reports 2.1.340 → sessions start the PATH `claude`; Settings shows "Claude Code 2.1.340 (chưa test)"; the main window shows "Claude Code 2.1.340 chưa test".
- SC-4: every session process and the Home Terminal shell get `DISABLE_AUTOUPDATER=1`; `~/.claude/settings.json` is unchanged.
- SC-5: the Settings Page has no Update ngay button and no "Mới nhất" text.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `settings`: SRS-FR-177, SRS-FR-178, SRS-FR-186, SRS-FR-187 modified; SRS-FR-183, SRS-FR-184, SRS-FR-185 removed; SRS-FR-232 added.

## Impact

- Rust: `claude_version.rs` (tested build choice, version info with `tested`, update and latest code removed), `pane_commands.rs` (`launch_for` uses the choice), `launcher.rs` (`session_env` sets `DISABLE_AUTOUPDATER`), `settings.rs` (default mode), `lib.rs` (command list).
- Window: `api/sessions.ts` (`VersionInfo`, `updateClaudeCode` removed), `SettingsDialog.tsx` (version card), new `ClaudeVersionWarning.tsx` in `App.tsx`, `claudeScreenText.ts` (`CHECKED_VERSION` moves to Rust), `labels.ts`, `test/fakes.ts`.
- Data: none; a saved `permissionMode` keeps its value.
