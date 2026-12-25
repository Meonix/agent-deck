## Why

BR-17 (BO-06): the user adds several Claude profiles and chooses the one new sessions use, and the app never reads or keeps login data. CR-027 brings this over from agent-deck-remote (`profiles.rs`, `profile_share.rs`, `transcript_copy.rs`). Today every session runs on `~/.claude`, so a second Claude account means quitting the app and logging in again.

## What Changes

- A minimal Account Card at the foot of the Sidebar, above Terminal and Cài đặt, shows the active profile ("Mặc định · sẵn sàng"); choosing it opens the dialog "Tài khoản Claude" (SRS-FR-234).
- The dialog lists Mặc định (`~/.claude`) and every added profile (`~/.claude-profiles/p<n>`) with "sẵn sàng" or "chưa đăng nhập" (SRS-FR-234).
- Thêm profile creates the next `p<n>` folder and runs `claude` with that folder as `CLAUDE_CONFIG_DIR` in the Home Terminal for the user to log in (SRS-FR-235).
- A profile is ready only when `claude auth status` run with its folder reports `loggedIn` and its `.claude.json` reports onboarding done (SRS-FR-236).
- Dùng on a ready profile makes every new session start with `CLAUDE_CONFIG_DIR` of that profile and without ANTHROPIC_API_KEY, ANTHROPIC_AUTH_TOKEN, CLAUDE_CODE_OAUTH_TOKEN (SRS-FR-237).
- A running session keeps the profile it started with; the Session Book remembers each session's profile (SRS-FR-238).
- Before a session starts on an added profile, its folder gets links to the skills, `settings.json` and plugin lists of `~/.claude`: symlinks on macOS, junctions for folders and copies for json files on Windows (SRS-FR-239).
- Resuming a session of another profile copies its conversation into the active profile first, and refuses when the copy would overwrite a different conversation (SRS-FR-240).
- No code reads `.credentials.json`, the Keychain entry or a token value (SRS-NFR-015).

## Non-Goals

- Renaming or removing a profile (remote has Gỡ and a free label); the SRS names neither → /ba-change if wanted. A profile is named by its id (p2, p3…), as in the SRS examples.
- Usage bars on the Account Card and "Chưa có số liệu" (SRS-FR-241 to SRS-FR-244, backlog item 61).
- Naming a session's profile on Session Rows or panes; the SRS names no such mark.
- Cleaning the profile folders' caches (backlog item 63).
- Background claude runs: agent-deck has none today (the version probe runs `claude --version`, which reads no account). New ones must build their environment through `profile_env`.
- Checking a profile's login again once it was ready.
- macOS is not run in this change; its symlink branch is covered by unit tests that run only on Unix.

## Success Criteria

- SC-1: no `profiles.json` → the Account Card shows "Mặc định · sẵn sàng" and the dialog lists only "Mặc định · sẵn sàng" with the chip "Đang dùng".
- SC-2: Thêm profile → `~/.claude-profiles/p2` exists, the Home Terminal is shown and runs Claude Code with `CLAUDE_CONFIG_DIR` of p2 and none of the three token variables, and the dialog lists "p2 · chưa đăng nhập" without Dùng.
- SC-3: `claude auth status` for p2 reports `"loggedIn": true` and p2's `.claude.json` holds `"hasCompletedOnboarding": true` → the dialog lists "p2 · sẵn sàng" with Dùng; either one false → "chưa đăng nhập".
- SC-4: after Dùng on p2, a new session's process has `CLAUDE_CONFIG_DIR` = p2's folder and none of the three token variables; a session started earlier keeps its environment and its Chat keeps reading its own transcript.
- SC-5: before a session starts on p2, `p2/skills/<name>` resolves to `~/.claude/skills/<name>` for every shared skill and `p2/settings.json` holds the bytes of `~/.claude/settings.json` (Windows copy); p2's `.credentials.json` and `.claude.json` are unchanged. A link that cannot be made → the session does not start and the reason is shown.
- SC-6: p2 active, the user resumes a session of Mặc định → its transcript is copied to the same relative path under p2's `projects` and the session runs on p2; when p2 already holds a different file for that conversation → nothing is written and the reason is shown.
- SC-7: `rg -n "credentials|Claude Code-credentials|oauthAccount|accessToken" src-tauri/src src` finds no code that reads them.

## Capabilities

### New Capabilities

- `claude-profiles`: SRS-FR-234, SRS-FR-235, SRS-FR-236, SRS-FR-237, SRS-FR-238, SRS-FR-239, SRS-NFR-015.

### Modified Capabilities

- `session-resume`: SRS-FR-240 added.

## Impact

- Rust, new: `profiles.rs` (store, readiness probe, commands), `profile_share.rs`, `transcript_copy.rs`.
- Rust, changed: `launcher.rs` (`profile_env`, login command), `session_book.rs` (entry `profile`), `pane_commands.rs` (spawn env, projects folder per session, reopen copy), `session_commands.rs` and `session_list.rs` (sessions of every profile), `session_trash.rs` (every copy), `lib.rs`. New dependency `junction` on Windows.
- Window: `api/profiles.ts`, `AccountCard.tsx`, `ProfileDialog.tsx`, `WorkspaceSidebar.tsx`, `App.tsx`, `HomeTerminal.tsx` (run a command once its shell is open), Session Chooser resume, `labels.ts`, `test/fakes.ts`.
- Data: new `profiles.json` in the app data folder; `sessions.json` entries gain `profile` (absent → Mặc định); new folders under `~/.claude-profiles`.
