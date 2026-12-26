## Context

CR-027 brings agent-deck-remote's cache cleanup over: `server/src/cache_cleanup.rs` (fixed roots, six groups, keep rules, scan and clear, links never followed) and `web/src/pages/ClearCache.tsx` (dialog with each group's count and size, Xoá vĩnh viễn). Remote clears every group at once and runs on Linux (XDG trash, `/tmp/claude-<uid>` checked by uid). agent-deck has `prompt_files::clear_candidates` (Prompt File folders older than 1 hour whose owning pane is not open) behind the "Dọn file đính kèm" card of `SettingsDialog.tsx`. On this Windows machine Claude Code's temp folder is `%TEMP%\claude\<project hash>\<conversation id>`, the same shape as remote's.

## Goals / Non-Goals

Goals: SRS-FR-179, SRS-FR-180, SRS-FR-233. Non-goals: see proposal.

## Decisions

- **D1 Port.** `cache_cleanup.rs` takes remote's `Roots`, `Keep`, `GROUPS`, `candidates`, `size_of`, `remove`, `config_roots` and their tests; remote's `scan_all` / `clear_all` become `scan(roots, profiles, …)` / `clear(roots, profiles, …, chosen)`. A todo or file history counts as alive when any ready profile's `projects` holds its transcript. The group order is `trash`, `prompt_files`, `claude_tmp`, `shell_snapshots`, `todos`, `file_history`.
- **D2 Platform roots.** `system_roots` on Windows: no trash; temp root `%TEMP%\claude`, accepted when it is a real folder (not a link or junction). macOS: `~/.Trash` as trash; temp root `/tmp/claude-<uid>` with remote's owner-and-mode check. The Trash group is absent from the scan result on Windows, so the window lists only what the backend returns (SRS-FR-233).
- **D3 Prompt Files.** The `prompt_files` group is `prompt_files::clear_candidates` (1 hour, owner pane open), not remote's age-only rule, so the File đính kèm behaviour stays as it is.
- **D4 Keep.** `Keep.conversations` = the conversation of every Session Book entry. `Keep.earliest_created` = the app's launch time: every session the app runs was started after it, and the book keeps no start time.
- **D5 Profiles.** The default profile's config folder plus `config_roots` of every other ready profile.
- **D6 Chosen groups.** `clear` takes the set of chosen group names and only touches those; a name not in `GROUPS` is ignored. Commands: `cache_scan() -> Vec<Total>`, `cache_clear(groups) -> Vec<Cleared>`, both on a blocking thread; a second clear while one runs is refused with `clearing`.
- **D7 Window.** The Settings row "Dọn bộ nhớ" with a Dọn button opens a dialog: "Đang quét…", then one row per returned group with a checkbox (checked), its name and "<n> mục · <size>", and a Tổng line for the checked groups. Huỷ closes; Xoá vĩnh viễn is disabled while nothing checked has an entry. After the clear the dialog closes and the row shows "Đã giải phóng <size>" and, when entries failed, "Không xoá được <n> mục".
- **D8 Labels outside the SRS** (PO confirms at GATE 2): row hint "Xoá vĩnh viễn file tạm của app và Claude Code"; group names "Thùng rác", "File đính kèm", "Thư mục tạm", "Shell snapshot", "Todo", "Lịch sử file"; "Đang quét…"; "Xoá vĩnh viễn những mục đã chọn, không khôi phục được."; "Tổng"; "Không xoá được <n> mục"; "Chưa dọn được, thử lại."; "Đang dọn, đợi một chút.".

## Test seams

- Rust `cache_cleanup.rs`: remote's tests (preview deletes nothing, nothing when no root, trash emptied and counted, a failing entry counted and the rest go, a held conversation's temp folder stays, an old gone one goes, recent files stay, snapshot older than a day and than the launch, living history stays, every profile counted, missing profile folder, a link removed and not followed, linked folder size not counted, old folder with a young nested file stays, unreadable projects keeps history, todo names, entry already gone, no removal through a parent that became a link, a temp root that is a link is skipped); plus: only chosen groups are cleared, Windows roots have no trash, the Prompt File group keeps an open pane's folder.
- Rust `cache_commands.rs`: a second clear while one runs is refused.
- Window `SettingsDialog.test.tsx`: the row opens the dialog with the groups the client returns and calls no clear; unchecking a group leaves it out of `cacheClear`; the freed size and the failed count after a clear; a failed scan or clear shows "Chưa dọn được, thử lại."; Xoá vĩnh viễn disabled when the checked groups are empty.

## Risks / Trade-offs

- [Deletion has no undo] → only the fixed roots, never a path from the window; links never followed; the dialog says it cannot be undone.
- [macOS paths are not checked on a Mac] → they follow remote; the Mac run of BO-06 checks them.
- [Claude Code started outside the app before its launch and running for more than a day] → its shell snapshot may go, as in remote; it is recreated on the next start of that session.
- [A folder under Claude Code's temp root that is not named after a conversation, such as `s/<n>/scratchpad`] → judged by age only: it goes once everything in it is older than 24 h, even while a Session Book session that sits idle may own it.
- [Claude Code changes its folder layout] → a folder that is not shaped as expected is left alone (todo names, temp root checks).
