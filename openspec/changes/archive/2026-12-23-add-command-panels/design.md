## Context

Chat today shows only the `/btw` and `/usage` panels (`PanelCard.tsx`, `screenPanel.ts`): the window reads xterm's screen each frame, matches "esc to close", and writes ↑, ↓ and Esc with `pane_write` unchecked. agent-deck-remote (`server/src/guard.rs`, `live_session.rs`, `web/src/chat/PanelCard.tsx`) reads any "Esc to …" panel on its own vt100 screen, pushes `{text, keys}`, and takes keys through `POST /panel`, checked under the session lock. The backend here already keeps a vt100 screen per pane (`PaneScreen`, scrollback 0) inside `StatusTracker`, whose lock also covers Composer writes (`paste`, `enter`).

## Decisions

### D1 Read the panel in the backend
Port agent-deck-remote's panel reader into a `panel` module: `command_panel` (rows under the last rule or the `❯ /btw` echo, indent ≥ 2, "Esc to " in the last 3 rows, case ignored since 2.1.349 writes lower case), `bordered_panel`, the asking-box test that keeps permission, question and plan boxes out, the area above a live input bar (cursor hidden, no "esc to interrupt"), and `panel_keys`. `PaneScreen` gets a scrollback of 200 rows so a panel taller than the pane keeps its top, plus the cursor state. Alternative kept out: extending `screenPanel.ts` (two readers of one screen drift).

### D2 Push on the pane channel
`StatusTracker::output` reads the panel after each feed and sends `{"panel": {"text", "keys"}}` or `{"panel": null}` when it changes, and on subscribe, like `{"input": …}`. `keys` is a subset of `["up","down","left","right","space","enter","close"]` in that order.

### D3 `press_panel(paneId, key, seen?)`
Under the tracker lock: no panel, or a close still settling → `no_panel`; a waiting hook request, a `PermissionRequest` under 2 s old, an asking box, Enter/Space whose `seen` differs from the panel, or a key while an Enter on the same panel is under 1 s old (`PANEL_KEY_SETTLE`) → `panel_changed`; else write `ESC[A` `ESC[B` `ESC[D` `ESC[C` `" "` `\r` `ESC` and record the key. After Esc above a live bar a second Esc within 1 s is refused, since it would stop the turn. A write error → `failed`. Keys typed in Term (`pane_write`) record the time too, so a stale Enter from Chat is refused.

### D4 Window
`PanelCard` ports agent-deck-remote's: buttons in key order filtered by `keys`; ↑ ↓ scroll the card when it overflows and the panel does not take them; refusal texts "Bảng vừa đổi, bấm lại." (`panel_changed`) and "Không gửi được phím." (`failed`), nothing for `no_panel`; pressing keeps the Composer's focus. `screenPanel.ts` and `usePanel` go.

## Test seams

- Rust `panel` module on captured 2.1.357 screens (`/model`, `/permissions`, `/btw` idle and running, `/usage`) and on the existing permission, question and plan recordings: text, keys, cut panel, no panel for dialogs.
- `StatusTracker::press_panel` with a fake `Keys` and clock: bytes per key, `no_panel`, `panel_changed` (seen differs, double Enter, waiting request, recent `PermissionRequest`), Esc settle above a live bar, Term key recorded.
- Pane channel: `{"panel": …}` sent on change and on subscribe, not repeated.
- `press_panel` command error codes through `pane_commands`.
- Window: `sessions.ts` `onPanel`/`pressPanel`; `PanelCard` with the fake client (buttons shown, scroll fallback, refusal texts, latest press wins); `TerminalPane` shows the card from the channel.

## Risks

- Claude Code redraws panels differently across versions; the reader is checked on 2.1.357 only (macOS not checked).
- Scrollback 200 rows per pane costs memory per pane (about 200 × columns cells).
