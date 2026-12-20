## Context

The UI owns everything about open panes today. `paneSnapshot.ts` writes the layout and `{workspaceId, sessionId, title}` per pane to localStorage; `useSessionPanes` resumes them at launch and polls each pane's title every 10 seconds. The backend `PaneRegistry` knows running panes only, under ids that are new at every launch.

Facts this design rests on:

- A pane without a process is already a legal registry state (`process: None`), and the Pane Shell is keyed by pane id, not by session.
- Closing a pane, reloading the page and quitting the app all take panes out of the registry before ending their processes, yet each ended process still reports an exit, usually with a non-zero code.
- `/clear` moves a pane to a new conversation; `SessionFollower` sees it through the hooks.
- A new session has no conversation file before its first prompt, so it cannot be resumed.
- agent-deck-remote has the same book (`server/src/session_book.rs`) and card (`web/src/pages/StoppedCard.tsx`), used as the model.

## Goals / Non-Goals

**Goals:** one owner for what a session is called and whether it can continue; a crashed session is one click from continuing; an update loses no pane.

**Non-Goals:** the trust prompt, `Interrupted`, profiles, the 4-session chooser. Until item 48, the Session Row of a stopped session keeps today's words, "Lỗi" after a crash and "Đã kết thúc" after a relaunch.

## Decisions

### D1: The backend owns the book, the UI keeps the layout
`SessionBook` is app state in Rust and writes `sessions.json`:

```json
{ "version": 1, "sessions": [
  { "id": "<uuid>", "name": "Sửa login", "workspace": "<workspace id>", "conversation": "<uuid>",
    "prompted": true, "exitedAt": null } ] }
```

`exitedAt` (ms) says both that the process had exited and when, so the card can show the time after a relaunch. The layout refers to the entry `id`, not to the conversation, because the conversation changes on `/clear` and the two files are written by different processes.
*Alternative:* keep it all in localStorage. Rejected: SRS-FR-193 asks for the app data folder, and the backend is the side that sees exits and `/clear` even when the UI is busy.

### D2: A pane id outlives its process
`hold_pane(entry)` registers a pane with no process. `reopen_pane(pane)` starts Claude Code in an existing pane whose process is absent or has ended, under the same pane id. Launch is then "hold every remembered entry, reopen those with `exitedAt: null`", and Mở lại is the same `reopen_pane`. The Pane Shell survives because its key did not change, removing a workspace is refused because the pane is in the registry, and the fake `blocked-…` ids of Code Mode panes go away.

The pane id **is** the entry id: `open_pane` gives a new pane the id its entry gets, and `hold_pane` and `reopen_pane` take that one id. The layout on disk therefore holds pane ids that mean the same at every launch, and the UI maps nothing.
*Alternative:* close the pane and open another in its place. Rejected: it ends the Pane Shell, against SRS-FR-194's "same pane" and SRS-FR-064.

`reopen_pane` checks, in this order, the workspace (`folder_missing`), the conversation file (`conversation_missing`) and Code Mode (`code_mode_off`), then starts (`start_failed`). A session that never had a prompt has no file to miss: it starts as new (`--session-id`) under the same conversation id and name. If the folder of conversations cannot be read, the check is skipped and Claude Code decides.

### D3: Only a live run may mark an entry as exited
Each start gives the entry a run number; an exit counts only if its run is still the current one. Close removes the entry first; quit and reload clear the run numbers before any process is ended. So killing every process at quit marks nothing. A normal exit (code 0) marks nothing either: the UI closes the pane, which removes the entry.

### D4: `prompted` decides what is forgotten
It turns true on resume and on the first `UserPromptSubmit` hook, and false again when `/clear` moves the conversation. At launch an entry that is not `prompted` and has no conversation file is dropped silently (SRS-FR-084); a `prompted` one without a file gets the card "Không còn hội thoại" (SRS-FR-086).

### D5: Names and the limit are checked in both places
The chooser checks the name and the count first, so it can stay open with what was typed. The backend checks again and answers `name_required`, `name_too_long`, `name_invalid` (control characters) or `session_limit`. Characters are Unicode code points on both sides. A resumed title is trimmed and cut to 60. The count is of book entries; launch and migration skip the limit.

### D6: Migration by snapshot version
A version 1 `adOpenPanes` means the panes are not in the book yet. The UI sends them to `import_sessions`, which returns their entry ids and changes nothing for a conversation it already holds, then writes the layout as version 2. An entry with no place in the layout opens to the right of the others with an equal share of the width, so no session can count toward the limit unseen.

Panes open one at a time. A session started while the launch, or another start, is still going waits for it, so the name typed in the chooser is never lost.

### D7: The card takes the place of Chat only
Chat shows the card instead of the conversation and the Composer. Term keeps the last output while the app runs, because it often holds the reason of a crash. Shell is untouched. The sentence that promises the conversation is left out for a session without a prompt. The typed draft lives above the Composer component and comes back after Mở lại. The card takes no button focus when it appears, so an Enter meant for the Composer cannot press one.

The Code Mode block takes the place of Chat in the same way, so it hides the Composer too. A pane held at launch without being started has no terminal, so its Term is empty. Mở lại gives the new run a terminal of its own; the old one, with its output, stays until that start has succeeded. A pane showing Term when its session stops goes to Chat, where the card is; one showing Shell stays there.

The design mock also shows "hoạt động cuối 09:10". It is left out: SRS-FR-028 does not ask for it, and after a relaunch it would need another read of the conversation file.

### D8: A book that cannot be used never blocks the app
Unusable file → renamed to `sessions.json.bad`, one warning. If even the rename fails, the book works in memory and is not written, so the bad file is not overwritten. A failed write is logged and the session goes on. Log lines carry no name and no path of a workspace.

## Test seams

Tests go through these and nothing below them:

1. `SessionBook` against a temporary folder (Rust).
2. `PaneRegistry` with the existing `FakeSpawner` (Rust).
3. The pane commands' blocking functions, as the existing `pane_commands` tests do (Rust).
4. `<App>` with the fake `SessionsClient` of `src/test/fakes.ts` (UI), plus `paneSnapshot.ts` on its own.

## Risks / Trade-offs

- [Every new session now needs a typed name] → SRS-FR-190; the field has the focus and Enter starts.
- [Windows sign-out or shutdown may end Claude Code before the app quits, so panes come back as Stopped Cards] → Not measured. One click continues each; today such panes are lost.
- [After `/clear` with no prompt, a quit forgets the session and its name] → It has no conversation to continue, the same as a new session without a prompt.
- [Without hooks `prompted` stays false] → The conversation file decides alone; only the "Không còn hội thoại" card is lost in that case.
- [Going back to the previous app version] → It ignores version 2 and starts with no panes; the conversations are still in the chooser.
- [macOS is compiled and tested only in CI, which runs on master] → The change has no platform code of its own.
