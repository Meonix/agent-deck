## 1. Settings store (tests first) — seam 1

- [ ] 1.1 RED `src-tauri/src/settings.rs` tests: missing file → `auto` + Code Mode on + no sessions; save/load round trip; corrupt file → `.bak` + defaults; `codeModeSessions` insert, remove, cap at 500 (SRS-FR-177, SRS-FR-181). Verify: `cargo test settings` fails for the missing module.
- [ ] 1.2 Implement `SettingsStore` (D1), add to `AppState`, Tauri commands `get_settings`, `set_permission_mode`, `set_code_mode` registered in `lib.rs` → `cargo test settings` green.

## 2. Session arguments and resume guard (tests first) — seam 2

- [ ] 2.1 RED tests for `session_args` (D2): `--permission-mode` for default/acceptEdits/auto; Code Mode env `"1"`/`"0"` merged into the hook JSON; env-only `--settings` without hooks; resume of a guarded id with Code Mode off → `CodeModeOff`; new session with Code Mode off not guarded (SRS-FR-177, SRS-FR-181, SRS-FR-182). Update the existing exact-args tests in `pane_commands.rs`. Verify: `cargo test session_args` red.
- [ ] 2.2 Implement `session_args`, use it in `PtySpawner::spawn`, record/remove the id after spawn, map `CodeModeOff` → `"code_mode_off"` → `cargo test` green.

## 3. Claude Code version and update (tests first) — seam 3

- [ ] 3.1 RED `src-tauri/src/claude_version.rs` tests with a fake `CommandRunner`: parse installed, latest ok / bad body / curl failure, update failure reason, `AlreadyLatest`, `Updated`, timeout reason (SRS-FR-178, SRS-FR-183, SRS-FR-184, SRS-FR-185). Verify: `cargo test claude_version` red.
- [ ] 3.2 Implement (D4) and the commands `claude_version_info`, `update_claude_code` (busy guard) → `cargo test claude_version` green.

## 4. Clearing Prompt Files (tests first) — seam 4

- [ ] 4.1 RED `prompt_files.rs` tests for `clear_candidates` / `clear` on a temp dir: 1 hour boundary, open-pane file kept, unknown-owner old file deleted, outside file and outward symlink untouched, bytes freed (SRS-FR-179, SRS-FR-180). Verify: red.
- [ ] 4.2 Implement (D5): ownership map in `AppState`, `paneId` on `save_prompt_file`/`copy_prompt_file` and their `SessionsClient` wrappers and callers, commands `prompt_files_summary`, `clear_prompt_files` → `cargo test prompt_files` and `npm test` green.

## 5. Settings dialog (tests first) — seam 5

- [ ] 5.1 RED `src/components/SettingsDialog.test.tsx` (fake client): every behaviour listed under seam 5 in design.md (SRS-FR-145, SRS-FR-177 to SRS-FR-187). Verify: `npx vitest run SettingsDialog` red.
- [ ] 5.2 Implement `SettingsDialog.tsx` per `oneui/design.html#settings*`, Sidebar Cài đặt button, `SessionsClient` methods, labels, `CHECKED_VERSION` → vitest green.

## 6. Resume-blocked message (tests first) — seam 6

- [ ] 6.1 RED: `code_mode_off` renders "Bật Code Mode để mở lại" in `ChatView` and `TerminalPane` (SRS-FR-182). Verify: red.
- [ ] 6.2 Implement per `#settings-resume-blocked` → green; full `npm test`, `cargo test`, `npm run build` green.

## 7. Verify end to end

- [ ] 7.1 Real app on macOS (`qa-verify-after-dev`): SC-1 to SC-6, checking the real Claude Code process arguments (`ps`) and that `~/.claude/settings.json` hash is unchanged before/after; result pasted.

## Workflow follow-up

- Archive the change, update backlog item 45 → `archived`, commit.
