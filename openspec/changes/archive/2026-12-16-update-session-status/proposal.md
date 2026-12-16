## Why

CR-027 and CR-029 (SRS v1.26) give the desktop app the session states of agent-deck-remote. Today "Xong lượt" also covers a new session and a session whose dev server or subagent still runs, a crash looks like a service error, and the rows jump when a state changes. A permission request also counts as soon as its hook arrives, so a tool that auto mode allows by itself flashes "Cần duyệt", and a background subagent that asks after the turn is over is never shown. Backlog item 54 builds on these states.

## What Changes

- Eight states instead of five. `Idle` becomes `Ready` ("Sẵn sàng") and `Done` ("Xong lượt"); `Background` ("Chạy nền") and `Interrupted` ("Bị ngắt") are new.
- An abnormal exit is `Interrupted`, no longer `Error`: no red tint, and it no longer counts as needing the user.
- `Needs Approval` needs a hook and the dialog on the screen within 10 seconds. It lasts until the dialog leaves the screen, so a second question or a second waiting subagent is not lost. A request of a background subagent counts too.
- Pills at the top of the Sidebar count the sessions in `Needs Approval`, `Error` and `Running`.
- Workspaces with an approval waiting come first, then the others, each group by name. Session Rows keep the order they were opened in.
- Dropped: `Idle`, the order of rows by urgency, `Error` lifting its workspace, `Error` after a crash, and guessing from a pressed key that a dialog was answered.

Not in this change: the trust box as an approval (backlog item 65), the new Activity Bar layout and the Context Ring (item 54), the prompt gate (item 49), and the Chat buttons that do not recognise the dialogs of Claude Code 2.1.349 (a defect against the current spec, for /dev-bug).

## Success Criteria

- SC-1: open a session → "Sẵn sàng"; send a prompt and let it finish → "Đang chạy", then "Xong lượt".
- SC-2: a prompt that starts a background shell → "Chạy nền" after the turn, "Xong lượt" once the shell ended.
- SC-3: Claude Code 2.1.349 asks for a permission, asks a question, and shows a plan → "Cần duyệt" within 3 seconds each time; answered → no longer "Cần duyệt" within 3 seconds.
- SC-4: a background subagent asks after the turn is over → "Cần duyệt"; answered → "Chạy nền".
- SC-5: kill Claude Code → "Bị ngắt", no tint, grey count.
- SC-6: 2 approvals and 1 running → the pills "2 cần duyệt" and "1 đang chạy", in light and dark as in the design.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `status-board`: new states and pills (SRS-FR-198 to SRS-FR-202), state words (SRS-FR-032), order of the tree (SRS-FR-052); scenarios of SRS-FR-035, SRS-FR-037, SRS-FR-040, SRS-FR-051 and SRS-FR-099.
- `chat-view`: the Activity Bar while `Background` (SRS-FR-189); one scenario of SRS-FR-152.
- `app-theme`, `chat-approval`, `composer`, `pane-shell`, `session-history`, `session-pane`, `session-stash`: scenarios that named `Idle`.

## Impact

- Rust: `status/machine.rs`, `status/signal.rs`, `pane_status.rs`, `activity.rs`, `pane_commands.rs`; a new module for the pane's screen.
- UI: `api/sessions.ts`, `statusHighlight.ts`, `statusTone.tsx`, `ActivityBar.tsx`, `WorkspaceSidebar.tsx`, `inputReady.ts`, `TerminalPane.tsx`, `useSessionPanes.ts`, `labels.ts`; a new `StatusPills.tsx`.
- New Rust dependency: `vt100` (MIT), the crate agent-deck-remote already uses.
- Stored data: none. The states only travel from the backend to the window of the same app.
