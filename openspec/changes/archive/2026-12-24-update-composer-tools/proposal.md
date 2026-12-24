## Why

BR-12 (BO-05) has the user drive a session from the Composer without opening Term. CR-027 rebuilds the Composer after agent-deck-remote: SRS-FR-158 to SRS-FR-161 change, and SRS-FR-210 to SRS-FR-215 and SRS-FR-253 are new. Today ↑ recalls only prompts sent from the pane since it opened, "/" matches only names that start with the typed text, "@" inserts a path with a space unquoted, files can only be pasted or dropped, an attach shows no progress and cannot be stopped, a pasted image keeps whatever name it came with, and Prompt Files stay until the user clears them in Settings.

## What Changes

- ↑ and ↓ in an empty Composer walk the prompts of the session's conversation, newest first, blanks left out and a prompt repeated right after itself kept once (SRS-FR-158).
- "/" suggests up to 8 commands whose name contains the typed text, names starting with it first, each with its description (SRS-FR-159). The menu keeps opening on a "/" that starts any word, as the code does today.
- "@" writes a path holding a space as `@"path"` (SRS-FR-160).
- A button Đính kèm file opens the system file picker; picked files are stored like dropped ones (SRS-FR-161).
- While a file is attached its chip shows the percent done and a Huỷ that stops it and leaves no copy (SRS-FR-214).
- An image is stored as `<32 hex digits>.<png|jpg|gif|webp>` by its first bytes (SRS-FR-215).
- A Prompt File is deleted 7 days after it was saved, at launch and every hour, unless an open pane still uses it (SRS-FR-253).
- Tab in an empty Composer takes the dim prompt suggestion Claude Code shows in its input box; the backend reads it off its screen and sends it on the pane channel (SRS-FR-210).
- Text selected in one answer of Claude in Chat gets a button Trích vào prompt that adds it as a `> ` quote to the Composer (SRS-FR-211).
- A button Xoá prompt empties the Composer and drops its attached files (SRS-FR-212).
- A known /command at the start of the Composer is highlighted (SRS-FR-213).

Dropped: the per-pane history of sent prompts as the source of ↑ and ↓ (the list itself stays for the prompt a Stop hands back); matching a command only by the start of its name or of the part after ":".

## Non-Goals

- SRS-FR-159 says "at the start of the Composer"; the PO chose (2026-12-24) to keep the menu on any word, as agent-deck-remote and the code do. The SRS wording goes through `/ba-change` after this change.
- ↑ with text in the Composer keeps moving the caret (SRS-FR-158); remote's walk from a typed draft is not taken.
- Send stays enabled while a file is being attached; SRS says nothing about it.
- The 1-hour rule of clearing Prompt Files from Settings (SRS-FR-180) stays.
- The touch-screen "Prompt đã gửi" sheet of remote is out: agent-deck runs on a laptop.
- macOS is not checked in this change.

## Success Criteria

- SC-1: a session with 3 prompts, app relaunched, ↑ in the empty Composer → the 3rd prompt; ↑ → the 2nd; ↓ → the 3rd.
- SC-2: "/rev" → at most 8 rows, `/review` before `/pr-review`, each with its description; "/zzz" → no menu.
- SC-3: choosing the file `docs/báo cáo.md` from "@" → the Composer holds `@"docs/báo cáo.md" `.
- SC-4: Đính kèm file, pick `log.txt` → chip "log.txt", the prompt holds the copy's path; closing the picker → nothing added.
- SC-5: attaching a 40 MB file → its chip shows a percent; Huỷ → chip gone and no copy left on disk.
- SC-6: a PNG named `a.jpg` → stored as `<32 hex>.png`.
- SC-7: a Prompt File saved 8 days ago that no open pane uses → gone after the next launch; one an open pane uses → kept by the hourly check.
- SC-8: Claude Code shows the suggestion "run the tests" → Tab in the empty Composer → the Composer holds "run the tests", nothing is sent.
- SC-9: "dùng junction" selected in an answer → Trích vào prompt → the Composer holds "> dùng junction" and an empty line, nothing is sent.
- SC-10: text and 2 chips → Xoá prompt → empty Composer, no chip; an empty Composer shows no Xoá prompt.
- SC-11: "/review abc" → "/review" highlighted; "/khongco" → nothing highlighted.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `composer`: SRS-FR-158, SRS-FR-159, SRS-FR-160, SRS-FR-161 modified; SRS-FR-210, SRS-FR-211, SRS-FR-212, SRS-FR-213, SRS-FR-214, SRS-FR-215, SRS-FR-253 added.

## Impact

- Rust: `prompt_files.rs` (image names, expiry, partial store), `prompt_file_commands.rs` (staged store with progress and cancel), `pane_screen.rs` (suggestion), `pane_status.rs` (`{"suggestion": …}` on the pane channel), `lib.rs` (expiry at launch and hourly, new commands).
- Window: `api/sessions.ts`, `Composer.tsx`, `useComposer.ts`, `composerLogic.ts`, `suggestions.ts`, `useSuggestionMenu.ts`, `useAttachments.ts`, `attachments.ts`, `AttachmentChips.tsx`, `TerminalPane.tsx`, `ChatView.tsx` / `MessageView.tsx` (quote), `labels.ts`, `test/fakes.ts`.
