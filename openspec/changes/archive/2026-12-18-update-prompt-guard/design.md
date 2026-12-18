## Context

The window reads Claude Code's input box from xterm (`inputReady.ts`) and writes `ESC[200~ text ESC[201~ \r` through `pane_write`, which passes any bytes on. The backend already keeps a `vt100` copy of each pane's screen in `StatusTracker` (item 48) and sees every hook. agent-deck-remote checks prompts in its server (`guard.rs`, `live_session.rs`).

Measured on 2026-12-17 and 2026-12-18 with Claude Code 2.1.349 on Windows 11 against a local fake model:

| What | Result |
| --- | --- |
| Text and Enter in one write | 13 B to 66 KB all arrive whole; the current way loses nothing |
| Paste, 250-300 ms, then Enter | Arrives as typed, also with `@notes.md`, `@not` and `/comp` menus open; `/comp` runs `/compact` either way |
| Pane 16 columns wide, turn running | The footer is cut to `⏸ manual  ·`: no "esc to interrupt"; the progress line `✢ Sketching…` sits right above the box |
| Esc on a turn with no output yet | Claude Code puts the prompt back into its box; no Stop hook |

Not measured: macOS, Linux, the 16 s Stop seen once in a very narrow pane.

## Goals / Non-Goals

**Goals:** one reader of the input box, in the backend; no prompt written past a dialog; reasons the user can act on.

**Non-Goals:** queueing prompts during a turn, clearing text typed in Term (both differ from agent-deck-remote on purpose, SRS-FR-155, RULE-12); the gate for Quick Prompt and limit resume (items 59, 62 use it later).

## Decisions

### D1 Readiness from the backend

`StatusTracker` reads the box after each chunk of output and each status change, and sends `{"input": {"ready": true}}` or `{"input": {"ready": false, "reason": …, "sideCommands": bool}}` when the reading changes. Reasons: `approval`, `running`, `unrecognized`, `ended`; during an interrupt `running` with `sideCommands: false`. The window shows it and does not read the screen. Until the first message a pane reads `unrecognized`.

### D2 The box reader

`PaneScreen` reads cells, with their dim flag: the last `❯` row under a `─` rule at least half the width, its continuation rows indented two spaces, closed by a second rule. Empty means every cell after `❯` is blank or dim (the placeholder and a suggestion are dim). A turn shows while a row holds "esc to interrupt", or a progress line (glyph, word, `…`) sits in the 2 rows above the box, past rows of the turn only. The progress line rules come from agent-deck-remote with its fixes: a reply row (`●`), a prompt echo (`❯`), a task row, a bullet and a cut tool result (`│`) ending in `…` are not progress lines. Dialog words stay in `pane_screen.rs`.

### D3 The gate (`prompt_gate.rs`, pure)

In order: text (empty, over 65536 bytes after CRLF → LF, a control character other than `\n` and `\t`), then session (ended, interrupt in progress, `Needs Approval`, a dialog on the screen, a request hook in the last 2 s, a running turn unless `/btw <question>` or `/usage` over an empty box, a box that is not empty or not found). Request hooks: PermissionRequest, PreToolUse of AskUserQuestion and ExitPlanMode, a Notification of `permission_prompt`, `elicitation_dialog` or no type; `idle_prompt` is not one (agent-deck-remote 28a60c2).

### D4 Delivery

`pane_send_prompt(paneId, text)` runs off the command thread. Under the tracker's lock: gate, then the paste is queued to the process; without bracketed paste only one line goes, as typed text. Then it waits until Claude Code's box shows text and 200 ms more, polling every 25 ms: Claude Code draws a paste only once it took all of it in, and an Enter written before that becomes a line of the paste (measured on 2.1.352: 65 KB of lines drawn after 55 ms, 60 KB on one line after 2 s, while output came earlier). No text in the box within 5 s → no Enter, refused as `unrecognized`. Under the lock again: a dialog on the screen or a request hook since the paste → refused as `approval`, no Enter; else `\r`. A second prompt while one is delivered → `busy`. Errors reach the window as these codes: `empty`, `too_long`, `control_character`, `approval`, `running`, `interrupting`, `unrecognized`, `ended`, `busy`.

### D5 Interrupt

`pane_interrupt(paneId)` → the text Claude Code put back, `""`, or null. Under the lock: refused while another runs (`interrupting`) or the state is not `Running` (`not_running`); else Esc. Every 100 ms for up to 3 s it reads the box; once a box shows with no turn, it reads again 150 ms later. Then, under the lock: the turn ends (as a Stop hook would), and a box that still holds that text gets Ctrl+C. The window keeps choosing what goes back to the Composer (Chat's last prompt for an empty or folded box).

### D6 Esc typed in Term

`pane_write` of a lone Esc while `Running` starts a 3 s watch in the tracker; the first idle box seen for 150 ms ends the turn. No Ctrl+C: the user is typing in Term.

### D7 Splitting `pane_status.rs`

The requests and their dialog wait move to `dialog_watch.rs`; the tracker keeps the machine, the screen and the messages. Behaviour unchanged, tests move with it.

## Seams for tests

1. `PaneScreen`: recorded 2.1.349 output and hand-made screens → box text, empty, turn.
2. `prompt_gate`: pure inputs → refusal.
3. `PaneInput` with a fake process and a given clock: delivery order, Enter held back, interrupt once.
4. `useComposer` / `App`: fake client rejects with codes; readiness from the stream.

## Risks / Trade-offs

- A dialog that opens in the 200 ms between paste and Enter leaves the text in Claude Code's box; the Composer keeps it too, and the pane reads `unrecognized` until the user clears the box in Term.
- A screen read in the middle of a redraw can say `unrecognized` for a moment; the gate reads it again when the prompt is sent.
- Each prompt takes about 0.2 s longer to reach Claude Code.
- Claude Code changes its box → every prompt is refused as `unrecognized`, never sent past a dialog. The words live in `pane_screen.rs`.

## Migration Plan

None: no stored data.
