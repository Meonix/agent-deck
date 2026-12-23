## Why

BR-12 (BO-05) has the user drive a session from Chat without opening Term. CR-027 adds SRS-FR-221: a command panel Claude Code draws over its input bar (`/model`, `/permissions`, `/btw`, `/usage`) never reaches the transcript, so today Chat shows only the `/btw` and `/usage` panels, reads them in the window, and writes ↑, ↓ and Esc without checking the screen. agent-deck-remote reads every panel with an "Esc to …" hint on its own screen model and checks each key against it before writing.

## What Changes

- The backend reads the command panel off its own screen of the pane, for any panel whose last rows hold "Esc to …" (case ignored), also while a turn runs, and sends it on the pane channel with the keys it takes (SRS-FR-221).
- Chat shows the panel with the keys ↑ ↓ ← → Space Enter Đóng that the panel takes; Đóng is always there (SRS-FR-221).
- A key goes through a new `press_panel` command that checks the screen and writes under the same lock as every other write. Enter and Space go only to the panel the user saw; a second Enter before the first one shows is dropped; "Bảng vừa đổi, bấm lại." when refused (SRS-FR-221).
- A permission, question or plan box is never shown as a panel.

Dropped: reading the panel in the window (`screenPanel.ts`, `usePanel`) and writing its keys with `pane_write`.

## Non-Goals

- The Composer's lock and its reason while a panel shows stay as they are (SRS-FR-155); a panel with "Esc to cancel" still counts as a dialog there. A different reason needs `/ba-change`.
- macOS is not checked in this change; the screens are captured on Windows with Claude Code 2.1.357.

## Success Criteria

- SC-1: `/model` in Term → Chat shows the model list with ↑ ↓ Enter Đóng; ↓ then Enter picks the next model and the panel goes.
- SC-2: `/btw` while a turn runs → its panel shows in Chat; Đóng closes it and the turn goes on.
- SC-3: Enter for a panel that changed since it was shown → nothing is written, "Bảng vừa đổi, bấm lại." shows.
- SC-4: two Enter presses in a row on the same panel → one `\r` is written.
- SC-5: a permission box on screen → no panel card.
- SC-6: a panel longer than the card and taking no ↑ ↓ → ↑ ↓ scroll the card and write nothing.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `chat-view`: SRS-FR-221 added.

## Impact

- Rust: a panel reader ported from agent-deck-remote's `guard.rs`, `pane_screen.rs` (scrollback, cursor state, text), `pane_status.rs` (panel on the pane channel, `press_panel` under the tracker lock), `pane_commands.rs` (`press_panel` command), `lib.rs`.
- Window: `api/sessions.ts`, `PanelCard.tsx`, `TerminalPane.tsx`, `labels.ts`, `test/fakes.ts`; `screenPanel.ts` removed.
