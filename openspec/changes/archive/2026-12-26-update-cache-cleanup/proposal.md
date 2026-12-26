## Why

BR-16 (BO-05): the user clears the app's and Claude Code's temporary files from the Settings Page. CR-027 replaced the old "Dọn file đính kèm" card, which clears only Prompt Files, with agent-deck-remote's cache cleanup (`server/src/cache_cleanup.rs`, `web/src/pages/ClearCache.tsx`): the user sees the size of each group first and deletes for good only what they chose (SRS-FR-179, SRS-FR-180); Windows has no Thùng rác group (SRS-FR-233). The code today still does what the old spec says.

## What Changes

- **BREAKING (UI)**: the Settings card "Dọn file đính kèm" becomes the row "Dọn bộ nhớ"; its button opens a dialog instead of clearing at once.
- The dialog scans and shows each group with its item count and size, deleting nothing: File đính kèm, Thư mục tạm, Shell snapshot, Todo, Lịch sử file, and on macOS Thùng rác (SRS-FR-179, SRS-FR-233).
- Each group has a checkbox, all checked when the dialog opens; Xoá vĩnh viễn deletes the checked groups for good and the row shows "Đã giải phóng <size>", plus how many entries could not be deleted (SRS-FR-180).
- What may still be in use stays: Prompt Files younger than 1 hour or of an open pane; Claude Code data younger than 24 hours or of a conversation in the Session Book; todos and file history of a conversation that still has a transcript (SRS-FR-180, A-15).
- The Claude Code groups cover the config folder of every ready profile; links are deleted as links and never followed (SRS-FR-180).

## Non-Goals

- Emptying the Windows Recycle Bin or a drive's trash (SRS-FR-233).
- Other Claude Code folders (`projects`, `plugins`, `statsig`, logs), the Session Trash, the app's own settings.
- Changing the 7-day expiry of Prompt Files (SRS-FR-253).
- Running on macOS in this change: the macOS temp folder and `~/.Trash` follow remote and are not checked on a Mac.

## Success Criteria

- SC-1: opening Dọn bộ nhớ on Windows lists 5 groups with their sizes and deletes nothing; the same scan with a trash root lists 6 (macOS).
- SC-2: with File đính kèm and Thư mục tạm checked and the rest unchecked, Xoá vĩnh viễn deletes only those two groups and the row shows "Đã giải phóng 160 MB" for 120 MB + 40 MB.
- SC-3: a Prompt File of an open pane, a 2-hour-old Claude Code temp folder, and the 3-day-old temp folder and todo of a Session Book conversation are all kept.
- SC-4: a link inside a group is removed as a link; its target is untouched and its size is not counted.
- SC-5: an entry that cannot be deleted is counted, the rest still go, and the row shows "Không xoá được 1 mục".

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `settings`: SRS-FR-145 (the Settings Page lists Dọn bộ nhớ), SRS-FR-179, SRS-FR-180; adds SRS-FR-233.

## Impact

- Rust, new: `cache_cleanup.rs` (port of remote: groups, roots per platform, keep rules, scan, clear); commands `cache_scan`, `cache_clear` in a new `cache_commands.rs`.
- Rust, changed: `prompt_file_commands.rs` loses `prompt_files_summary` and `clear_prompt_files`; the File đính kèm group reuses `prompt_files::clear_candidates`; `lib.rs` registers the commands.
- Window: `api/sessions.ts` and `test/fakes.ts` (`cacheScan`, `cacheClear` replace `promptFilesSummary`, `clearPromptFiles`), `SettingsDialog.tsx` (row and dialog), `labels.ts`.
- Deletes for good, with no undo, under `%TEMP%\claude` (Windows) or `/tmp/claude-<uid>` (macOS), `<config>/shell-snapshots`, `todos`, `file-history`, the app's `prompt-files`, and `~/.Trash` (macOS).
