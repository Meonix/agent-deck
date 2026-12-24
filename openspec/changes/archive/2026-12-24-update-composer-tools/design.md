## Context

The Composer (`Composer.tsx`, `useComposer.ts`) recalls prompts from `sentPrompts`, the prompts sent from the pane since it opened (`useSessionPanes.ts`). The "/" and "@" menus (`suggestions.ts`, `useSuggestionMenu.ts`) match commands by the start of the name or of the part after ":", and write a chosen path as `@path`. Files are pasted (`save_prompt_file`, raw bytes in one IPC call) or dropped (`copy_prompt_file`, one `fs::copy`), stored as `<prompt-files>/<ms>-<n>/<name>`; the folder name ties a file to the pane that attached it (`prompt_owners`), and Settings clears folders older than an hour (SRS-FR-180). The backend keeps a vt100 screen per pane with each cell's dim flag (`PaneScreen::input_box`) and already pushes `{"input"}` and `{"panel"}` on the pane channel. agent-deck-remote: `server/src/guard.rs` `bar_suggestion`, `web/src/chat/Composer.tsx`, `quote.ts`, `commands.ts` `leadingCommand`.

## Decisions

### D1 History from the conversation
↑/↓ walk the `prompt` items of the pane's Chat (`chat.items`), blanks dropped and a prompt equal to the one before dropped. `historyStep` keeps its walk over that list; ↑ still starts only in an empty Composer (SRS-FR-158's negative example). `sentPrompts` stays only as the fallback for the prompt a Stop hands back.

### D2 Command match
`matchCommands`: names containing the query (case ignored), those starting with it first, each group sorted by name, cut to 8. The trigger stays: a "/" opening any word.

### D3 Quoted mention
`apply` writes a path that holds a space as `@"path"` followed by a space; a quoted folder closes the menu like a file.

### D4 Staged store with progress
Every attach gets an id from `begin_prompt_file(name, paneId, size)`, which refuses over 50 MB, makes the `<ms>-<n>` folder and records the owner. Pasted bytes go in 1 MiB `append_prompt_file` calls (raw body, id in a header); a dropped or picked path is copied by `copy_prompt_file(id, path, onProgress)` in 1 MiB steps, reporting bytes done on a Tauri channel. Both write `<folder>/.part` and `finish_prompt_file(id)` renames it to the final name. `cancel_prompt_file(id)` marks the id, the copy loop stops at its next step, and the folder is removed. The window shows the chip with the percent from the bytes sent or reported. The old one-shot `save_prompt_file` goes.

### D5 Image names
At finish the first 12 bytes decide: png, jpg, gif, webp signatures → `<uuid v4 simple>.<ext>`; anything else keeps the reduced name. `SavedFile.name` stays the name the file came with, for the chip.

### D6 Expiry
`prompt_files::expire(root, now, in_use)` removes `<ms>-<n>` folders older than 7 days whose name is not in use, sharing the walk of `clear_candidates`. A thread started in `setup` runs it at launch and then every hour, with `in_use` from the open panes as Settings does.

### D7 Suggestion on the pane channel
`PaneScreen::suggestion()`: when the input box is empty and one row tall, the dim text after `❯`, unless it starts with `Try "` or with digits and a dot. `StatusTracker` sends `{"suggestion": text | null}` after a feed when it changed, like `{"panel"}`. The window keeps it on the pane entry; the Composer shows it as the placeholder with a Tab button while empty.

### D8 Quote
`MessageView` marks each text block of Claude with `data-text`. Chat listens to `selectionchange`; when both ends of a non-empty selection sit in one such block it shows "Trích vào prompt" above the Composer, and pressing it (keeping the selection with `onMouseDown` preventDefault) adds `quoteOf(text)` (ported) after the draft on a new line, caret at the end.

### D9 Clear and highlight
Xoá prompt (✕) sits inside the field while there is text or a chip: it empties the draft, cancels running attaches and drops the chips. The highlight is a backdrop under the transparent-background textarea that mirrors the text and wraps the leading `/name` in a `mark` when `leadingCommand` (ported) finds it among the built-in and fetched commands; the commands are fetched once per pane, when the text first starts with "/".

### D10 Picker
Đính kèm file calls `open({ multiple: true })` of `@tauri-apps/plugin-dialog` (already a dependency, `dialog:allow-open` already granted); the paths go through D4 like dropped ones.

## Test seams

- Rust `prompt_files`: staged store (append, finish, cancel leaves nothing), copy steps with progress and cancel mid-copy, image names by signature, `expire` (8 days / 6 days / in use), with `tempfile`.
- Rust `prompt_file_commands`: size refusal at begin, unknown id, owner recorded.
- Rust `PaneScreen::suggestion` on recorded or built screens: dim suggestion, `Try "…"` placeholder, typed text, numbered dim text, two-row box.
- Rust `StatusTracker`: `{"suggestion"}` sent on change, not repeated.
- Window units: `historyStep` with the conversation list (dedupe, blanks), `matchCommands` (contains, order, 8), `apply` quoting, `quoteOf`, `leadingCommand`.
- Window components with the fake client: Composer ↑/↓ from Chat prompts, Tab suggestion, Xoá prompt, highlight, Đính kèm file through a fake dialog, progress chip and Huỷ; Chat quote button on a selection inside and outside one answer.
- Real app with the fake model: SC-1, SC-4, SC-5, SC-8, SC-9.

## Risks

- Reading the suggestion relies on Claude Code drawing it dim in its input box; checked on 2.1.357 on Windows only.
- 1 MiB IPC steps for a 50 MB paste are 50 calls; slow machines may show the percent move in steps.
- The owner map lives in memory, so at launch no pane counts as using a file: an 8-day-old file a restored pane still holds in its text is deleted then.
