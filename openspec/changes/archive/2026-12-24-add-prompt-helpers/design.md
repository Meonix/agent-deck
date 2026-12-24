## Context

The Composer's text is `draft` state in `useComposer`, lost when the pane unmounts. A pane knows its conversation id (`pane.sessionId`, which follows `/clear` through `onSession`) and its workspace (`entry.workspaceId`). Settings live in `settings.json` through `SettingsStore` (`settings.rs`): memory changes only after the file is written, an unreadable file is kept as `.bak`. `SettingsDialog` groups rows with `Group` and saves each choice through the sessions client. Chat builds turns with `buildTurns` (`chatTurns.ts`); a finished turn's `answer` is its last text blocks. The open request of a pane is `dialog.request` / `strip` / `question` / `plan` in `TerminalPane`. Remote sources: `web/src/chat/draftStore.ts`, `nextSteps.ts`, `StepButtons.tsx`, `QuickPromptRow.tsx`, `QuickPromptSheet.tsx`, `MainPage.tsx` `withStep`. No `design/` page covers these parts; they take the look of remote with the app's existing classes (`chip`, `outline-btn`, the Settings `Group`).

## Decisions

### D1 Drafts in localStorage
`draftStore.ts` (ported) keeps each draft as `ad.draft.<conversation id>` → `{"workspaceId", "text"}` in the WebView's localStorage; an empty text removes the key, and a storage error leaves the draft in memory only. `useComposer` reads its starting draft from the store by the pane's conversation id and writes every change through, so a send that reaches the session (draft "") removes it and a refused one keeps it. A keystroke is one `setItem`, no IPC.

### D2 Prune at launch
Once per launch, when `useSessionPanes.reopenPanes` has read the Session Book and reopened the panes, `pruneDrafts` lists the history of each workspace that has drafts (as the stash prune does) and removes a draft whose id is neither in the Session Book nor in that listing. A workspace not in the app's list any more loses its drafts; one that is missing on disk, whose listing fails, or whose listing has an unreadable transcript keeps them.

### D3 Quick Prompts in settings.json
`Settings` gains `quick_prompts: Vec<String>` (`#[serde(default)]`, so an older file still reads). `set_quick_prompts(prompts)` replaces the list through `update` after checking at most 20 and none blank; otherwise it fails with `invalid`. `get_settings` returns it. Older app versions ignore the unknown field.

### D4 One list for chips and Settings
`useQuickPrompts(client)` is a small module store: read once from `getSettings`, replaced by Settings after each successful save, so every pane's chip row and the Settings group show the same list without another read.

### D5 Inserting text
`withStep(draft, text)` (ported): the text alone when the draft is blank, else after the draft on a new line. `useComposer` exposes `onStep(text)`; chips and step buttons both call it, and it puts the caret at the end and focuses the field, as a quote does. Chip and step buttons keep the focus where it is on pointer down.

### D6 Steps
`nextSteps(answer)` is ported unchanged (label regex, ★/○, continuation lines, `Dừng —` / `Dừng,` dropped). `ChatView` takes `onStep` and `stepsOpen` (false while Running or a request is open) and adds a `StepButtons` row after the answer footer of the newest turn when it is finished and `nextSteps` of its answer text is not empty.

### D7 Settings group
`QuickPrompts` in `SettingsDialog`: a field and Thêm, then each prompt with Sửa/Xoá; Sửa swaps the row for a textarea with Lưu/Huỷ. Each action sends the whole new list; buttons are disabled while a save runs; on failure the old list stays and `labels.quickPromptsSaveFailed` shows.

## Test seams

- Rust `SettingsStore`: quick prompts round trip across a reload; 21 and blank refused with the file unchanged; a file without `quickPrompts` reads as empty with the other fields kept.
- Window units: `draftStore` (keep, empty removes, storage throws, prune), `withStep`, `nextSteps` (remote's cases plus the SRS examples).
- Window components with the fake client: `TerminalPane` draft restored on remount by conversation id, refused prompt kept, sent prompt cleared; chip fills without sending; step button appends without sending and only for the newest finished turn with no request and not Running; `SettingsDialog` add, edit, remove, Thêm disabled at 20, failed save; prune at launch through `App` (gone session removed, failing or partly unreadable listing kept).
- Real app with the scratch identifier and the fake model: SC-1 (localStorage across a relaunch), SC-4, SC-5, SC-6.

## Risks

- Drafts live in the WebView's data folder; clearing it, or another identifier, loses them.
- The step parser depends on the reply format of the user's answer frame; an answer in another layout shows no buttons, which is the safe side.
- The relaunch check in the real app depends on the app reopening the session's pane; the harness reads transcripts from `~/.claude`, so the draft is checked in localStorage after the relaunch.
