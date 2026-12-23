# chat-approval Specification

## Purpose

The Approval Strip, the Question Card and plan approval of a pane: Claude Code's permission requests, multiple-choice questions and plan-mode exits answered with buttons, while Term keeps working for the same dialogs.
## Requirements
### Requirement: Approval Strip (SRS-FR-163)
While a session is waiting on a permission hook, the system SHALL show in the Approval Strip of its pane "Cần duyệt #<n> · <tool>", its command or file in monospace and the buttons Cho phép and Từ chối.

Traces: SRS-FR-163 ← BR-13 ← BO-05

The request comes from the `PermissionRequest` hook held open (RULE-13), not from the screen. A tool called from a Code Mode script keeps reading the screen (A-18). Numbers start at 1 for each session and never repeat.

#### Scenario: Bash command
- **GIVEN** Claude Code asks permission to run `rm -rf dist` and it is the session's third request
- **WHEN** the pane shows Chat
- **THEN** the Approval Strip reads "Cần duyệt #3 · Bash" with `rm -rf dist` in monospace and the buttons Cho phép and Từ chối

#### Scenario: File edit
- **GIVEN** Claude Code asks permission to edit `src/main.rs` in the workspace
- **WHEN** the pane shows Chat
- **THEN** the Approval Strip reads "Cần duyệt #<n> · Edit" with `src/main.rs`

#### Scenario: No strip without a request
- **GIVEN** the session's request was withdrawn (SRS-FR-223)
- **WHEN** the pane shows Chat
- **THEN** no Approval Strip is shown

### Requirement: Answer a permission (SRS-FR-164)
When the user chooses Cho phép or Từ chối in the Approval Strip, the system SHALL send that decision as the reply of the waiting hook of request #<n>.

Traces: SRS-FR-164 ← BR-13 ← BO-05

Before CR-027 the answer was typed as keys into the terminal; now no key is written for a hook request.

#### Scenario: Allow
- **GIVEN** the Approval Strip "Cần duyệt #3 · Bash" for `npm install`
- **WHEN** the user chooses Cho phép
- **THEN** the hook of #3 replies allow and Claude Code runs `npm install`
- **AND** the Approval Strip disappears

#### Scenario: Deny
- **GIVEN** the Approval Strip for `touch b.txt`
- **WHEN** the user chooses Từ chối
- **THEN** the hook replies deny, Claude Code does not run the command and `b.txt` is not created

#### Scenario: No key is typed
- **GIVEN** the Approval Strip of a hook request
- **WHEN** the user chooses Cho phép or Từ chối
- **THEN** nothing is written to the terminal

### Requirement: Stale answer (SRS-FR-165)
If request #<n> has already been answered, withdrawn or replaced when the user chooses, then the system SHALL discard the choice and show "Yêu cầu đã đổi".

Traces: SRS-FR-165 ← BR-13 ← BO-05

#### Scenario: Answered in Term first
- **GIVEN** the Approval Strip of #3 is still shown after the user allowed #3 in Term
- **WHEN** the user chooses Cho phép
- **THEN** nothing is sent and the pane shows "Yêu cầu đã đổi"

#### Scenario: Replaced by another request
- **GIVEN** the window still shows #3, and #4 has replaced it
- **WHEN** the user chooses Cho phép for #3
- **THEN** #4 is not answered and the pane shows "Yêu cầu đã đổi"

### Requirement: Question Card (SRS-FR-166)
While a session asks the user to choose among options, the system SHALL show a Question Card "Câu hỏi #<n>" with every question, its header, each option with its description, single or multiple choice as asked, a "Khác…" field per question and the buttons Bỏ qua and Gửi.

Traces: SRS-FR-166 ← BR-13 ← BO-05

The answers go through the hook (RULE-13). The ↓ key still moves from the Composer into the options. A Code Mode tool keeps the screen path (A-18).

#### Scenario: Two questions, the second multiple choice
- **GIVEN** Claude Code asks "Dùng thư viện nào?" (zod, yup) and "Chạy test ở đâu?" (local, ci) with multiple choice
- **WHEN** the user chooses zod, then local and ci, and Gửi
- **THEN** Claude Code receives "zod" for the first question and "local, ci" for the second

#### Scenario: Answer in Khác
- **GIVEN** the Question Card for "Dùng thư viện nào?"
- **WHEN** the user types "valibot" in its "Khác…" field and chooses Gửi
- **THEN** Claude Code receives "valibot" for that question

#### Scenario: Skip
- **GIVEN** a Question Card
- **WHEN** the user chooses Bỏ qua
- **THEN** Claude Code receives that the user did not choose

#### Scenario: A question left unanswered
- **GIVEN** a Question Card with two questions and only the first answered
- **WHEN** the user looks at Gửi
- **THEN** Gửi is disabled

### Requirement: Plan approval (SRS-FR-167)
While a session asks to leave plan mode, the system SHALL show its plan as markdown with the buttons Duyệt · tự động, Duyệt · hỏi từng lần and Góp ý, the last with a feedback field.

Traces: SRS-FR-167 ← BR-13 ← BO-05

#### Scenario: Approve in auto mode
- **GIVEN** the plan card is shown
- **WHEN** the user chooses Duyệt · tự động
- **THEN** Claude Code leaves plan mode in auto mode and edits files without asking

#### Scenario: Approve asking each time
- **GIVEN** the plan card is shown
- **WHEN** the user chooses Duyệt · hỏi từng lần
- **THEN** Claude Code leaves plan mode and still asks before each edit

#### Scenario: Feedback
- **GIVEN** the plan card is shown
- **WHEN** the user types "thêm test" and chooses Góp ý
- **THEN** Claude Code receives "thêm test" and stays in plan mode

#### Scenario: Feedback is required
- **GIVEN** the plan card with an empty feedback field
- **WHEN** the user looks at Góp ý
- **THEN** it is disabled

### Requirement: Answer in Term still works (SRS-FR-168)
While a request is shown in the Approval Strip or a Question Card, the system SHALL let the user answer it in Term instead, and remove the strip or card once answered.

Traces: SRS-FR-168 ← BR-13 ← BO-05

Answering in Term withdraws the waiting request (SRS-FR-223).

#### Scenario: Allow in Term
- **GIVEN** the Approval Strip is shown
- **WHEN** the user chooses Term and presses `1`
- **THEN** the tool runs and the Approval Strip disappears

#### Scenario: Esc in Term
- **GIVEN** the Approval Strip or a Question Card is shown
- **WHEN** the user presses Esc in Term
- **THEN** the strip or card disappears

### Requirement: Withdraw a stale request (SRS-FR-223)
When a later tool, Stop or SessionEnd hook arrives for a session, the system SHALL withdraw that session's waiting request.

Traces: SRS-FR-223 ← BR-13 ← BO-05

Later hooks: `PostToolUse`, `PostToolUseFailure` and `PermissionDenied` of the same call (same agent, tool name and input), and any `UserPromptSubmit`, `Stop`, `StopFailure`, `SessionEnd`. A tool hook of another call, such as a `Read` running beside the waiting `Bash` or a subagent's tool, leaves the request waiting. The request is also withdrawn when its hook connection closes, when its dialog leaves the screen after it was seen, when a newer request replaces it and when the session's process ends. A withdrawn request's hook prints nothing, so its dialog stays for Term.

#### Scenario: Allowed in Term first
- **GIVEN** request #3 is waiting
- **WHEN** the user allows it in Term and `PostToolUse` arrives
- **THEN** #3 is withdrawn and the Approval Strip disappears

#### Scenario: Another call's tool hook
- **GIVEN** request #3 for a Bash call is waiting
- **WHEN** `PostToolUse` arrives for a Read call, or for a tool of a subagent
- **THEN** #3 is still waiting and the Approval Strip stays

#### Scenario: Hook connection closed
- **GIVEN** request #3 is waiting
- **WHEN** its hook connection closes
- **THEN** #3 is withdrawn

#### Scenario: Session ends
- **GIVEN** request #3 is waiting
- **WHEN** the session's process exits
- **THEN** #3 is withdrawn and no connection stays held

#### Scenario: Unknown token
- **WHEN** a `PermissionRequest` hook arrives on a token no pane registered
- **THEN** it gets 404 with an empty body and the hook prints nothing

### Requirement: Ignore taps on a new request (SRS-FR-224)
When a new request number appears on the Approval Strip, the system SHALL ignore clicks on its buttons for 500 ms.

Traces: SRS-FR-224 ← BR-13 ← BO-05

#### Scenario: Click after 600 ms
- **GIVEN** #3 appeared on the Approval Strip
- **WHEN** the user chooses Cho phép 600 ms later
- **THEN** #3 is answered

#### Scenario: Click after 200 ms
- **GIVEN** #3 replaced #2 on the Approval Strip
- **WHEN** the user chooses Cho phép 200 ms later
- **THEN** nothing is answered

