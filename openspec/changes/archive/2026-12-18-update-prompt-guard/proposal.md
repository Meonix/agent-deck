## Why

CR-027 (SRS v1.24) moves the prompt gate of agent-deck-remote into the desktop app. Today only the window checks the screen before it writes a prompt, and it writes the text and Enter in one go: any other caller of `pane_write` reaches Claude Code unchecked, and a dialog that opens between the check and the write takes the Enter as an answer. The Composer also drops control characters without a word, and two quick Stops can send two Esc. Backlog item 62 (limit resume) will send prompts through the same gate.

## What Changes

- A prompt goes to the backend as text, not as keys. The backend reads its own copy of the pane's screen and the pane's hooks under the same lock as the write, and refuses a prompt the session cannot take now: a dialog on the screen, a hook that opens a dialog within the last 2 seconds, `Needs Approval`, a running turn (except `/btw` and `/usage`), text in Claude Code's box, a screen it does not recognise, or a session that ended.
- The text is pasted first. Enter follows once Claude Code's box shows it (200 ms after that, 5 s at most), and only if no dialog came up meanwhile.
- A prompt over 65536 bytes, or with control characters other than line breaks and tabs, is refused with a reason: "Prompt quá 64 KB", "Prompt có ký tự điều khiển — xoá đi rồi gửi lại". The Composer no longer strips them silently.
- Stop goes to the backend: one interrupt at a time, Esc only while the session is `Running`, a prompt is refused until the interrupt ends. The backend waits up to 3 seconds for Claude Code's box, ends the turn, empties the box with Ctrl+C when it holds the stopped prompt, and hands that text back to the Composer.
- Esc typed in Term during a turn ends the turn when Claude Code's box comes back, read by the backend.
- The backend tells the window whether the session is Input Ready, and why not, with each change. The window stops reading Claude Code's input box.
- Dropped: the window's own reading of the input box (`inputReadiness`, `barText`), `turnStop.ts`, the command `pane_turn_stopped`, the prompt keys built in the window, the silent removal of control characters.

Kept as they are: keys typed in Term, the answers of the Approval Strip, Question Card and plan card, history, suggestions and attachments. Unlike agent-deck-remote, a running turn still locks a normal prompt (SRS-FR-155) and text typed in Term still locks the Composer (RULE-12): the backend does not clear it.

## Success Criteria

- SC-1: Input Ready session, "chạy lại test" + Enter → one prompt reaches Claude Code; a pasted 60 KB prompt arrives whole.
- SC-2: a permission dialog open → Enter in the Composer writes nothing to the session and the Composer keeps the text; the same through a direct call of the backend command.
- SC-3: 70 KB pasted → "Prompt quá 64 KB", nothing written; a 3-line prompt with tabs is sent.
- SC-4: Stop pressed twice quickly on a running turn → one Esc; the stopped prompt is back in the Composer and Claude Code's box is empty.
- SC-5: Esc typed in Term on a turn stopped before any output → the pane leaves `Running`.
- SC-6: `/btw 2+2` while `Running` → sent; "chạy lại test" while `Running` → refused.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `composer`: SRS-FR-154, SRS-FR-156, SRS-FR-157 changed; SRS-FR-203, SRS-FR-204, SRS-FR-205 added.

## Impact

- Rust: `pane_screen.rs` (input box, running turn, bracketed paste), new `prompt_gate.rs` and `pane_input.rs`, `pane_status.rs` split (dialog requests to `dialog_watch.rs`), `pane_commands.rs` (commands `pane_send_prompt`, `pane_interrupt`; `pane_turn_stopped` goes), `panes.rs`, `pty/session.rs`, `lib.rs`.
- UI: `api/sessions.ts`, `useComposer.ts`, `Composer.tsx`, `inputReady.ts`, `composerLogic.ts`, `dialogAnswer.ts`, `TerminalPane.tsx`, `useSessionPanes.ts`, `labels.ts`, `test/fakes.ts`; `turnStop.ts` goes.
- Callers: only the app's own window calls these commands; nothing outside the repo.
- Stored data: none.
