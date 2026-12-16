## Context

Hooks reach `StatusTracker`, which drives a five-state machine and sends `{"status"}` to the window. Background tasks are counted beside it, in `PaneActivity`, and never reach the machine. Only the window knows what is on the terminal screen; the backend passes the bytes through.

Measured on 2026-12-17 with Claude Code 2.1.349 on Windows 11, 120×40, against a local fake model:

| What | Result |
| --- | --- |
| Permission, question, plan | All three end with "esc to cancel", in lower case. The plan also shows "Would you like to proceed?" |
| Order | PreToolUse, then PermissionRequest about 0.1 s later, then the dialog; Notification `permission_prompt` only after about 6 s |
| Background subagent | Its PermissionRequest arrived 47 ms after the main Stop and carries `agent_id`; its dialog shows over the finished turn |
| Shell, subagent or monitor ends by itself | UserPromptSubmit with a `<task-notification>` at once, then Stop with `background_tasks: []` |
| Shell stopped in `/tasks` | No hook at all; only the footer loses "· 1 shell" |

Not measured: workflows, macOS, a dialog of a subagent that opens before the main turn ends.

## Goals / Non-Goals

**Goals:** the states of SRS section 5 as facts the backend knows; no approval without a dialog; no approval lost while a dialog waits.

**Non-Goals:** reading the footer for background tasks; a prompt gate; the trust box.

## Decisions

### D1. The backend keeps each pane's screen

`vt100` parses the same bytes the window gets, in a small `PaneScreen` (feed, resize, text). It is read only while a request waits for its dialog or a dialog is open.

*Alternative: the window reports the dialog.* It already reads the screen, so this needs no new crate. Rejected: WebView2 slows timers of a hidden window, so "Cần duyệt" would come late exactly when the user looks elsewhere, and item 49 (the prompt gate in Rust) needs the screen in the backend anyway.

*Cost:* each pane's output is parsed twice. `PaneScreen` keeps no scrollback.

When the screen gets shorter, `vt100` 0.18 pushes rows off the top once the rows under the cursor are used up, as xterm does, so it needs no help. (agent-deck-remote scrolls first because it uses 0.16.) Claude Code redraws after a resize.

### D2. The machine keeps facts, and the state follows from them

Facts: how the process ended, the service error, the open dialog, whether a turn runs, whether background tasks run, whether a turn has finished. The state is the first that holds:

`Ended` / `Interrupted` → `Error` → `Needs Approval` → `Running` → `Background` → `Done` → `Ready`

This replaces the table of five states by signals: "turn finished" has to lead to three states and "answered" to four, which a state alone cannot decide. The test stays a table, the one of SRS section 5, and `since` changes only when the state does.

Two cells the order alone would get wrong are refused at the door: a request while `Error`, and a request while `Done` with nothing running.

When a dialog is answered while neither a turn nor a background task runs, the state is `Ready` or `Done`. SRS section 5 says `Background` there, but `Background` without a background task would break SRS-FR-198.

### D3. A request waits for its dialog

- A hook that may open a dialog adds a request: its reason, its tool call when it names one, and its time. PreToolUse and PermissionRequest of one call carry the same key, so they are dropped together. A Notification names no call, so it only counts when no request waits.
- The screen shows a dialog when its text holds "esc to cancel" or "would you like to proceed?", in lower case and with runs of blanks and line breaks read as one blank. A narrow pane wraps the footer.
- A request whose dialog shows within 10 seconds makes the session `Needs Approval`. An older one is dropped.
- The dialog counts as gone only after the mark was missing for 300 ms. One redraw can reach the backend in several pieces, and a piece without the mark must not end the wait. The sink that feeds the screen starts that one timer, so a hook never starts the 300 ms.
- A request is dropped when its tool call is done or denied, when the main turn ends (the main agent's requests) and on SubagentStop (that subagent's; a denied call of a subagent fires nothing else, measured on 2.1.349). An open dialog then belongs to the next request; with none left the wait is over, even when its words are still on the screen.
- When the dialog is gone, its request is kept as seen until one of those, and opens again if the mark returns: Ctrl+G in a plan clears the screen for the editor, and the plan comes back without a hook (measured on 2.1.349). The 10 seconds of the other requests start then, as their dialogs could not show before. A request without a tool call is dropped with its dialog.
- The price: while an allowed call still runs, a Claude Code panel with "esc to cancel", such as `/model`, reads as `Needs Approval` until it is closed.
- Pressed keys no longer count as an answer. Today Enter on the first of two questions ends the wait although the second one is open.
- The whole screen is searched, not only its last rows: the task list can stand under a dialog. Text of a conversation that holds the same words can therefore stand in for the dialog, but only within 10 seconds of a hook. A missed approval would be worse.

### D4. Background comes from the counts of the Activity Bar

`PaneActivity` sees a hook first and says whether any background task is left; the tracker takes that answer together with the hook. So a Stop with a running shell goes straight to `Background`. One lock covers both, as two subagents can send their hooks at once and the older answer must not arrive last.

A SubagentStop of the last subagent makes the session `Done` for about 0.1 s, until the turn that takes its result starts. This is accepted: nothing is announced on `Done` today.

A task stopped in `/tasks` leaves the session `Background` until its next turn ends. Reading the footer would fix it, but a narrow pane cuts that footer, and a missing "1 shell" would then read as "nothing runs" while the dev server is up.

### D5. Interrupted is the Stopped Card

The tracker sends `Interrupted` on an abnormal exit. In the window any pane with a Stopped Card is `Interrupted`, which also covers panes held at launch. A normal exit whose pane could not be closed stays `Ended`. The exit code lives on the card alone, so the status reasons "exit code n" and "killed" go.

### D6. Order

`folderTree` partitions by "has an approval waiting", sorts each part with `localeCompare` in Vietnamese, ignoring case, and never sorts rows. Rows follow the order of the entries. At launch the entries are put in the order of the Session Book, which is the opening order; today they follow the position of the panes.

### D7. Looks

`Background` uses the blue of `Running`, `Ready` the green of `Done`, `Interrupted` the muted look of `Ended`; the word tells them apart. `StatusPills` follows `design.html`: 28 px high, 12 px text, an 8 px dot, `--approval-bg`, `--error-bg` and `--muted`, wrapping when the numbers are long. It stands between the title and the tree, outside the scrolling part.

The Activity Bar keeps the share of context used in `Background` as in `Running`, until item 54 moves it to the Context Ring.

## Seams for tests

1. `StatusMachine`: the table of SRS section 5.
2. `StatusTracker` with hook events, screen bytes of real dialogs and a given clock.
3. `PaneHooks`: one event through activity and tracker.
4. `statusHighlight.ts`: order, counts, rows.
5. `App` and `WorkspaceSidebar`: words, pills, order after a restart.

## Risks / Trade-offs

- Claude Code changes the words of its footer again → no approval would show. The words live in one place, the fixtures hold 2.1.332 and 2.1.349, and the Settings Page already flags an unchecked version (SRS-FR-187).
- The screen of the backend and the one of the window can differ for a moment after a resize → the mark is looked for again with every output.
- Output is parsed under the tracker's lock, so a hook waits for one chunk at most.

## Migration Plan

None: no stored data holds a state.
