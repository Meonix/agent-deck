For each task: first delete the tests of the dropped behaviour, then a failing test, then the code.

## 1. Backend reading

- [x] 1.1 `pane_status.rs`: requests and their dialog wait move to `dialog_watch.rs`; their tests stay on the tracker, no behaviour change (D7)
- [x] 1.2 Fixtures of 2.1.352, the version installed by then: idle box, typed box, running turn and the prompt back after Esc at 120 and 16 columns, a finished turn; the 2.1.349 permission dialog
- [x] 1.3 `pane_screen.rs`: the input box (empty, text, none), a running turn with the progress line rules and fixes of agent-deck-remote, bracketed paste (D2; seam 1)

## 2. Gate, delivery, interrupt

- [x] 2.1 `prompt_gate.rs`: text checks and the session checks, `/btw` and `/usage`, request hooks without `idle_prompt` (D3; seam 2)
- [x] 2.2 Tracker: readiness and `{"input"}` messages on change; the time of the last request hook (D1)
- [x] 2.3 `pane_input.rs`: delivery, paste then Enter, Enter held back on a dialog, `busy` (D4; seam 3)
- [x] 2.4 `pane_input.rs`: interrupt once, wait for the box, end the turn, Ctrl+C, text back (D5; seam 3)
- [x] 2.5 Esc typed in Term ends the turn (D6); delete `pane_turn_stopped` and `turn_stopped`
- [x] 2.6 Commands `pane_send_prompt`, `pane_interrupt` in `pane_commands.rs` and `lib.rs`

## 3. Window

- [x] 3.1 `api/sessions.ts`, `test/fakes.ts`: `sendPrompt`, `interrupt`, `onInput`; delete `turnStopped`
- [x] 3.2 `useComposer.ts`, `Composer.tsx`, `labels.ts`: readiness from the stream, send and Stop through the backend, the two text reasons; delete the window's box reading, `turnStop.ts`, `sendPrompt`, `normalisePrompt` (moved to `dialogAnswer.ts` for typed answers) and their tests (seam 4)
- [x] 3.3 `TerminalPane.tsx`: no `afterEsc`

## 4. Checks

- [x] 4.1 Real app on Windows with its own data folder and the local fake model, no prompt sent with the user's account: SC-1 to SC-6, also in a 16-column pane
- [x] 4.2 `cargo test`, `npx vitest run`, `npx tsc --noEmit`, `openspec validate --specs --strict`, `openspec validate update-prompt-guard --strict`
- [x] 4.3 Every item of the leftover list of GATE 1 is closed: no `inputReadiness`, `barText`, `turnStop`, `turnStopped`, `pane_turn_stopped`, `sendPrompt` of the window left in `src`, `src-tauri/src`
