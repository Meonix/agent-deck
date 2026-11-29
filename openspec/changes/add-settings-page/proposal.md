## Why

CR-016 BO-05 is "work with a session without typing in the terminal". BR-16 (CR-024) asks that the user picks the default permission mode and turns Code Mode on or off for sessions, sees the Claude Code version in use and updates it with a button, and clears the prompt attachments the app keeps. Today the user edits `~/.claude/settings.json` by hand to change the mode and Code Mode, and runs `claude update` in a terminal. Backlog item 45 (SRS v1.21: SRS-FR-145, SRS-FR-177 to SRS-FR-187).

## What Changes

- A Settings button at the foot of the Sidebar opens the Settings Page, a centred two-column dialog (SRS-FR-145, `design/agent-deck/oneui/design.html` › `#settings`).
- Default permission mode: Thủ công (`default`), Tự sửa file (`acceptEdits`), Auto (`auto`); default Auto. Every later new or resumed session starts with that mode; open panes keep theirs (SRS-FR-177).
- Code Mode on or off, default on. Every later new or resumed session starts with Code Mode in that state (SRS-FR-181).
- Resuming a session the app last ran with Code Mode on, while Code Mode is off, shows "Bật Code Mode để mở lại" in the pane instead of starting it (SRS-FR-182).
- The Claude Code card shows the version in use and the latest released version (SRS-FR-178, SRS-FR-183), an Update ngay button (SRS-FR-184), the failure reason when an update fails (SRS-FR-185), and the chip "Khác bản đã kiểm 2.1.332" while the version in use differs (SRS-FR-187). The app never updates Claude Code by itself (SRS-FR-186).
- Dọn file đính kèm deletes every Prompt File older than 1 hour that no open pane uses and shows the size freed; nothing else is deleted (SRS-FR-179, SRS-FR-180).
- The choices are kept across launches in the app's own data folder. The machine-wide Claude Code settings (`~/.claude/settings.json`) are never written (SRS-NFR-006).

## Non-Goals

- An option "follow my Claude Code settings" (no flag passed). The SRS lists three modes only; that needs `/ba-change`.
- Turning off Claude Code's own background updater, or pinning a version. Out of scope in the BRD; it would need the machine-wide settings.
- Warning before resuming a Code Mode session that was started outside the app. The app only knows sessions it ran (SRS-FR-182 Giải thích); Claude Code reports the rest (SRS-FR-017).
- `plan`, `dontAsk` and `bypassPermissions` modes. Not in SRS-FR-177.
- Windows (ConPTY) behaviour is verified later, at the user's request. This change is built and verified on macOS.

## Success Criteria

- SC-1: With nothing chosen yet, a new session's command line carries `--permission-mode auto` and Code Mode `"1"`, whatever `~/.claude/settings.json` says; the file is byte-for-byte unchanged afterwards.
- SC-2: After choosing Tự sửa file and turning Code Mode off, quitting and relaunching the app, a new session starts with `--permission-mode acceptEdits` and Code Mode `"0"`; a pane opened before the change keeps its old mode.
- SC-3: With Code Mode off, resuming a session the app last ran with Code Mode on shows "Bật Code Mode để mở lại" in the pane and no Claude Code process starts.
- SC-4: The Settings Page shows "Đang dùng 2.1.332 · Mới nhất <latest>", and "Không lấy được bản mới nhất" when the latest version cannot be read.
- SC-5: Update ngay when already on the latest version shows "Đã là bản mới nhất"; a failed update shows its reason and keeps the version in use.
- SC-6: With 3 Prompt Files older than 1 hour (one of them attached in an open pane) and one 10 minutes old, Dọn file đính kèm deletes 2 files and shows the size freed; the other two remain.

## Capabilities

### New Capabilities

- `settings`: the Settings Page and the choices it holds — Settings button, default permission mode, Code Mode, resume guard, Claude Code version and update, clearing Prompt Files.

### Modified Capabilities

None.

## Impact

- Backend:
  - New `src-tauri/src/settings.rs`: `SettingsStore` (`<app data>/settings.json`, same pattern as `workspace/store.rs`) holding permission mode, Code Mode and Code Mode Sessions.
  - `pane_commands.rs` `PtySpawner::spawn`: adds `--permission-mode` and the Code Mode env to the inline `--settings`; refuses a resume per SRS-FR-182.
  - New `src-tauri/src/claude_version.rs`: `claude --version`, latest version via `curl` (already used by hooks), `claude update`.
  - `prompt_files.rs`: clear old unowned Prompt Files; `save_prompt_file` / `copy_prompt_file` take the pane id.
  - New Tauri commands registered in `lib.rs`. No new crate.
- Frontend: new `SettingsDialog.tsx`, Settings button in `WorkspaceSidebar.tsx`, `SessionsClient` methods, the `code_mode_off` message in `ChatView.tsx` / `TerminalPane.tsx`, new labels in `labels.ts`.
