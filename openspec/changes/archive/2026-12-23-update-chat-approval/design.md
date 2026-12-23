## Context

Today `hooks.rs` gives every hook a command that posts its payload and prints nothing ("No answer is read"). `dialog_watch.rs` waits up to 10 s for a hook's dialog on screen (SRS-FR-201). In the window, `useDialog.ts` reads the dialog off the screen (`dialogScreen.ts`), builds the strip, the Question Card or the plan card, and answers with keys (`dialogAnswer.ts`) through the pane's input.

agent-deck-remote (`server/src/permission.rs`, `server/src/hooks.rs`, `web/src/chat/ApprovalStrip.tsx`, `QuestionCard.tsx`) holds the `PermissionRequest` hook open and writes Claude Code's decision as the hook's output. Its spike (`docs/superpowers/spikes/add-chat-approval/results.md`, Linux) and this item's spike on Windows (Claude Code 2.1.355, ConPTY, fake model) measured:

- An allow or deny printed 6 s after `PermissionRequest`, with the dialog on screen, is honoured. `AskUserQuestion` comes through `PermissionRequest` too.
- Esc in Term ends the hook command 0.15 s later: its connection closes.
- `1` in Term runs the tool; the hook is not ended, and `PostToolUse`/`PostToolUseFailure` follow.
- Code Mode cannot be turned on through a base URL, so a tool called from a Code Mode script was not measured (A-18).

## Goals / Non-Goals

**Goals:** SRS-FR-163, 164, 165, 166, 167, 168, 223, 224 as written. **Non-Goals:** see proposal.

## Decisions

### D1 The hook holds and prints
Only `PermissionRequest` changes: `curl.exe -sf -m 86340 -X POST --data-binary '@-' <url>; exit 0` with `timeout` 86400, as agent-deck-remote. `-f` prints nothing on an HTTP error, so an unknown token (404), a withdrawn request or a dead app leaves the dialog for Term. Every other hook stays post-only. The token stays in the URL path; an answer is only ever written on the connection that token's hook opened (RULE-13).

### D2 One desk per pane
A `PermissionDesk` per pane: numbers from 1, never reused; at most one waiting request; a newer request replaces the older, whose hook gets an empty 200. A held connection waits on a channel and polls every 250 ms whether its client is still there; a closed client withdraws the request. Withdraw also on `PostToolUse`, `PostToolUseFailure`, `PermissionDenied` of the same call (`PermissionRequest` carries no `tool_use_id`, so the call is matched by `agent_id`, `tool_name` and `tool_input`), and on any `UserPromptSubmit`, `Stop`, `StopFailure`, `SessionEnd` (SRS-FR-223), on the dialog leaving the screen after it was seen (`dialog_watch.rs`, covers "No" in Term; a dialog counts as seen for a request only when it shows at least `DIALOG_GONE_MS` after the request opened, so the previous call's dialog leaving does not withdraw it), and when the pane's process exits. Answer bodies as agent-deck-remote: allow, deny with a message, question answers in `updatedInput.answers`, plan `manual` (`setMode` `default`: a bare allow returns to the mode before plan mode, measured as `acceptEdits`) / `auto` (`setMode` `auto`) / feedback (deny with the message). A held connection does not count against the 2 s request deadline.

### D3 Wire
Pane channel: `{"request": {"n", "kind": "permission"|"question"|"plan", "tool", "detail", "questions"?, "plan"?}}` or `{"request": null}`, sent on change and when the window subscribes. Command `answer_request(paneId, n, answer)` with `answer` `{"decision":"allow"|"deny"}`, `{"answers":{question: text}}`, `{"skip":true}` or `{"plan":"auto"|"manual"}` / `{"plan":"feedback","message"}`; errors `request_changed` (stale number or wrong kind), `bad_answer`, `not_found`.

### D4 Window
`useDialog` shows the desk's request when there is one. The screen path stays only when the pending tool is a Code Mode tool (`CODE_MODE_TOOLS`), as today. The strip reads "Cần duyệt #<n> · <tool>" with the detail in monospace (Bash's whole command, otherwise the field Chat's tool line shows, through `tool_arg`); clicks within 500 ms of a new number are ignored; both buttons are disabled while an answer is in flight; `request_changed` shows "Yêu cầu đã đổi". The Question Card and the plan card port agent-deck-remote's, with the SRS labels; the plan renders with the chat's markdown view.

## Test seams

- Rust `PermissionDesk`: numbering, replace, each withdrawal trigger, answer bodies, wrong-kind answers (unit, no socket).
- Hook server: a held `PermissionRequest` gets the answer printed; a closed client withdraws; an unknown token gets 404 empty; other hooks keep the 2 s deadline (loopback sockets, as the existing tests).
- `hook_settings_value`: the `PermissionRequest` command and timeout; the other hooks unchanged.
- Window: fake sessions client emits `request` events and records `answerRequest` calls; fake clock for the 500 ms rule; no key reaches `writeInput` for a hook request.
- Real app with the scratch identifier and the fake model (mock with `BASHX`, `ASKMUL`): SC-1 to SC-6. SC-7 needs plan mode in the fake model; if it cannot be driven, it is said so.

## Risks / Trade-offs

- [A process that takes the hook port while the app is down could print an allow] → accepted in CR-027 (BRD risk): the token keeps panes apart; a dead app gives 404 or no listener, and curl prints nothing.
- [A-18: a Code Mode tool may not raise `PermissionRequest`] → Code Mode tools keep the screen path until measured.
- [A held connection uses a thread] → one per pane at a time; `MAX_CONNECTIONS` 64 still bounds the server.
