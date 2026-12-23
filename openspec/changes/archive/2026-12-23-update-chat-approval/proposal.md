## Why

BR-13 (BO-05) has the user answer Claude Code's permission requests, questions and plan exits from Chat. CR-027 (SRS v1.24, RULE-13) asks for this to work as in agent-deck-remote: today the app reads the dialog off the terminal screen and answers it by typing keys, which breaks whenever Claude Code changes its dialog text, covers one single-choice question only, and offers two plan choices. agent-deck-remote holds the `PermissionRequest` hook open and answers it with Claude Code's JSON decision.

## What Changes

- The `PermissionRequest` hook holds its connection until the user answers; the answer goes back as the hook's JSON decision, never as keys (SRS-FR-163, SRS-FR-164). This drops the safety decision "No answer is read" in `hooks.rs` (RULE-13, BRD risk accepted in CR-027).
- Each request gets a number per session, "Cần duyệt #<n> · <tool>", its command or file in monospace (SRS-FR-163).
- A choice for a request already answered, withdrawn or replaced is dropped with "Yêu cầu đã đổi" (SRS-FR-165).
- The Question Card shows every question with its header, each option with its description, single or multiple choice, a "Khác…" field per question, and Bỏ qua and Gửi (SRS-FR-166).
- Plan approval shows the plan as markdown with Duyệt · tự động, Duyệt · hỏi từng lần and Góp ý with a feedback field (SRS-FR-167).
- Answering in Term still works: the waiting request is withdrawn by the next tool, Stop or SessionEnd hook, by its hook connection closing, or by its dialog leaving the screen (SRS-FR-168, SRS-FR-223).
- Clicks on the strip's buttons are ignored for 500 ms after a new number shows (SRS-FR-224).
- A tool called from a Code Mode script keeps today's screen reading and keys (A-18 not measured).

Dropped: reading the permission, question and plan dialogs off the screen and answering them with keys, except for Code Mode tools; "Yêu cầu đã thay đổi"; the plan buttons Duyệt kế hoạch and Tiếp tục lên kế hoạch; the single-question limit of the Question Card.

## Non-Goals

- Measuring A-18 (does `PermissionRequest` run for a tool called from a Code Mode script): the fake model cannot turn Code Mode on, and macOS is not at hand. Until it is measured, Code Mode tools keep the screen path.
- The "No" option pressed in Term while the hook is held is not measured on Windows; its strip goes when the dialog leaves the screen.
- Other dialogs (trust, MCP, resume) stay on the screen path of SRS-FR-201.

## Success Criteria

- SC-1: Claude Code asks to run `curl …` → the strip reads "Cần duyệt #1 · Bash" with the command in monospace; no key is typed into the terminal when the user chooses.
- SC-2: Cho phép → the tool runs; Từ chối → it does not run and Claude reads the denial.
- SC-3: the user presses `1` in Term → the strip goes; a later click on the old strip shows "Yêu cầu đã đổi" and sends nothing.
- SC-4: Esc in Term while the strip shows → the strip goes.
- SC-5: a question box with two questions, the second multi-select → one card "Câu hỏi #<n>" with both; Gửi gives Claude Code both answers; Bỏ qua gives none.
- SC-6: a click 200 ms after #2 replaced #1 sends nothing; 600 ms after, it answers #2.
- SC-7: a plan exit → the plan as markdown and the three buttons; Góp ý "thêm test" keeps plan mode.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `chat-approval`: SRS-FR-163, SRS-FR-164, SRS-FR-165, SRS-FR-166, SRS-FR-167, SRS-FR-168 changed; SRS-FR-223, SRS-FR-224 added.

## Impact

- Rust: `hooks.rs` (the `PermissionRequest` hook holds its connection, prints the answer), a new permission desk per pane (numbers, the waiting request, answer bodies, withdrawal), `pane_commands.rs` (an `answer_request` command, the request on the pane channel), `dialog_watch.rs` (dialog gone withdraws).
- Window: `api/sessions.ts`, `useDialog.ts`, `ApprovalStrip.tsx`, `QuestionCard.tsx`, `PlanCard.tsx`, `labels.ts`; `dialogScreen.ts`, `dialogAnswer.ts` and `claudeScreenText.ts` stay for Code Mode tools.
- Sessions already running from an older build keep their old hook settings, which only post.
