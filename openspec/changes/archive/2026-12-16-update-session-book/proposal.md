## Why

CR-027 and CR-028 (SRS v1.25) bring the Session Book of agent-deck-remote to the desktop app. Today a session has no name of its own, a crashed session leaves a dead pane that reads "Phiên đã kết thúc" and is forgotten at the next launch, and a session that cannot be resumed at launch disappears behind a toast. Backlog items 48 and 50 build on this one.

## What Changes

- A new session needs a name of 1 to 60 characters. **BREAKING** (UI): the button "Phiên mới" becomes the field "Tên phiên" and the button "Mở".
- The session name replaces Claude Code's title wherever the app shows an open or stashed session, and it no longer changes by itself. The 10-second title polling goes away.
- A Session Book, `sessions.json` in the app data folder, keeps each session's name, workspace, conversation id and whether its process had exited. It holds at most 10 sessions.
- A pane whose session exits abnormally shows a Stopped Card with "Mở lại" and "Bỏ" instead of "Phiên đã kết thúc".
- Stopped panes, and panes that cannot be resumed at launch, keep their place across launches and show the Stopped Card. The toast "<k> phiên không mở lại được" goes away.
- Panes remembered by the previous version move into the book at the first launch.

Not in this change: accepting the folder trust prompt (backlog item 65), the state `Interrupted` (item 48), the chooser's 4 recent sessions (item 50), the profile of a session (item 60).

## Success Criteria

- SC-1: start "Sửa login", send a prompt, quit, start again → the pane is in its place, still named "Sửa login", and continues the conversation.
- SC-2: kill the Claude Code process of a pane whose Shell runs a command → Stopped Card; "Mở lại" continues the same conversation in the same pane and the command in the Shell is still running.
- SC-3: the same kill, then quit and start again → the card is still there and no Claude Code process starts by itself.
- SC-4: delete the folder of a remembered session → its pane shows "Không còn folder" with only "Bỏ".
- SC-5: with 10 sessions in the book, the eleventh is refused with "Đã đủ 10 phiên".
- SC-6: the first launch after the update loses none of the remembered panes.

## Capabilities

### New Capabilities

- `session-book`: session names, the limit of 10, keeping the book, and reopening or dropping a stopped session (SRS-FR-190 to SRS-FR-196).

### Modified Capabilities

- `session-pane`: start by name (SRS-FR-018, SRS-FR-020), Stopped Card (SRS-FR-028), session name in the header (SRS-FR-030), Close Dialog wording (SRS-FR-100).
- `pane-restore`: stopped panes are remembered (SRS-FR-084, SRS-FR-254), only sessions that had not exited are resumed (SRS-FR-085), a failed one keeps its pane (SRS-FR-086).
- `session-history`: the chooser has a name field, and an open session shows its name (SRS-FR-007, SRS-FR-008, SRS-FR-010, SRS-FR-019, SRS-FR-076).
- `session-resume`: a row whose session is on a Stopped Card reopens it in its pane (SRS-FR-015).
- `session-stash`: the name is kept (SRS-FR-104, SRS-FR-108).
- `composer`: the card takes the Composer's place (SRS-FR-155).
- `pane-shell`, `pane-views`, `app-shell`, `workspace-list`: wording and one scenario each (SRS-FR-064, SRS-FR-147, SRS-NFR-008, SRS-FR-006).
- `diagnostics`: no title timers left to check.

## Impact

- Rust: new `session_book.rs`; `panes.rs`, `pane_commands.rs`, `lib.rs`, `commands.rs`, `watchdog.rs`, `session_title.rs`. The command `pane_title` is removed, `open_pane` takes a name, and `session_book`, `import_sessions`, `hold_pane` and `reopen_pane` are new.
- UI: `useSessionPanes.ts`, `paneSnapshot.ts`, `SessionChooser.tsx`, `TerminalPane.tsx`, `App.tsx`, `labels.ts`; new `StoppedCard.tsx`.
- Stored data: new `sessions.json`; the localStorage layout `adOpenPanes` goes to version 2. An older version of the app ignores both and starts with no panes.
- No new dependency. Claude Code's own files are only read.
