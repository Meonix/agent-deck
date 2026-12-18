## MODIFIED Requirements

### Requirement: Send a prompt (SRS-FR-154)
When the user sends a prompt from the Composer while the session is Input Ready, the system SHALL deliver that prompt to the session as if it were typed and submitted in Term.

Traces: SRS-FR-154 ← BR-12 ← BO-05

Input Ready follows RULE-12 (design.md › Input Ready). Enter sends; Shift+Enter adds a line.

#### Scenario: Send between turns
- **GIVEN** a pane whose session is `Ready`, `Done` or `Background` and shows Claude Code's empty input box
- **WHEN** the user types "chạy lại test" in the Composer and presses Enter
- **THEN** the session receives "chạy lại test" as a submitted prompt, exactly as if typed in Term
- **AND** the session turns `Running` and the Composer is empty

#### Scenario: Multi-line Vietnamese prompt
- **GIVEN** the session is Input Ready
- **WHEN** the user types "sửa lỗi đăng nhập", presses Shift+Enter, types "rồi chạy test" and presses Enter
- **THEN** the session receives one prompt of two lines, "sửa lỗi đăng nhập" and "rồi chạy test"

#### Scenario: Long pasted prompt
- **GIVEN** the session is Input Ready
- **WHEN** the user pastes 60 KB of text into the Composer and presses Enter
- **THEN** the session receives the whole text as one submitted prompt

#### Scenario: Empty prompt is not sent
- **GIVEN** the session is Input Ready and the Composer holds only spaces
- **WHEN** the user presses Enter
- **THEN** nothing reaches the session

### Requirement: Never answer a dialog (SRS-FR-156)
If a Claude Code dialog is showing when a prompt is about to be delivered, then the system SHALL keep the prompt in the Composer and not deliver it.

Traces: SRS-FR-156 ← BR-12 ← BO-05

#### Scenario: Dialog appears just before delivery
- **GIVEN** the Composer shows the session as Input Ready and holds "1 thêm test"
- **AND** Claude Code shows its permission dialog before the screen check runs again
- **WHEN** the user presses Enter
- **THEN** no key reaches the session, the dialog is still waiting, and the Composer still holds "1 thêm test"

#### Scenario: Dialog appears between the text and Enter
- **GIVEN** the text of a prompt has reached Claude Code's input box
- **WHEN** a permission dialog shows before Enter is written
- **THEN** no Enter reaches the session and the Composer still holds the prompt

### Requirement: Stop a turn (SRS-FR-157)
While the session is `Running`, the system SHALL show a Stop button in the Composer that interrupts the current turn as Esc does in Term.

Traces: SRS-FR-157 ← BR-12 ← BO-05

#### Scenario: Stop a long command
- **GIVEN** the session is `Running` a long `npm test`
- **WHEN** the user presses Stop in the Composer
- **THEN** the session receives Esc and Claude Code interrupts the turn

#### Scenario: No Stop between turns
- **GIVEN** the session is `Done` or `Background`
- **WHEN** the user looks at the Composer
- **THEN** it shows the send button and no Stop button

#### Scenario: The stopped prompt comes back
- **GIVEN** the session is `Running` "sửa lỗi đăng nhập" and no output has come yet
- **WHEN** the user presses Stop and Claude Code puts the prompt back into its input box
- **THEN** the Composer holds "sửa lỗi đăng nhập", Claude Code's input box is empty and the session is no longer `Running`

#### Scenario: Esc typed in Term
- **GIVEN** the session is `Running` and no output has come yet
- **WHEN** the user presses Esc in Term and Claude Code shows its input box again
- **THEN** the session is no longer `Running`

## ADDED Requirements

### Requirement: Backend prompt gate (SRS-FR-203)
If a prompt reaches a session that is not Input Ready, then the system SHALL refuse it without writing it to the session.

Traces: SRS-FR-203 ← BR-12 ← BO-05

The backend reads the session's screen and hooks itself, under the same lock as the write; `/btw` and `/usage` while `Running` follow SRS-FR-188.

#### Scenario: Dialog open
- **GIVEN** Claude Code shows a permission dialog
- **WHEN** a prompt reaches the backend, from the Composer or any other caller
- **THEN** no character is written to the session and the Composer keeps the text

#### Scenario: Dialog announced but not drawn yet
- **GIVEN** a PermissionRequest hook arrived 1 second ago and the screen still shows the empty input box
- **WHEN** a prompt reaches the backend
- **THEN** it is refused and nothing is written

#### Scenario: Idle notification
- **GIVEN** a Notification hook of type `idle_prompt` arrived and the input box is empty
- **WHEN** "chạy lại test" is sent
- **THEN** the session receives it

#### Scenario: Text typed in Term
- **GIVEN** Claude Code's input box holds "hello" typed in Term
- **WHEN** a prompt reaches the backend
- **THEN** it is refused and "hello" stays in Claude Code's box

### Requirement: Prompt size and characters (SRS-FR-204)
If a prompt is longer than 65536 bytes or contains control characters other than line breaks and tabs, then the system SHALL refuse it and say why.

Traces: SRS-FR-204 ← BR-12 ← BO-05

#### Scenario: Too long
- **GIVEN** the session is Input Ready
- **WHEN** the user pastes 70 KB into the Composer and presses Enter
- **THEN** nothing reaches the session, the Composer keeps the text and reads "Prompt quá 64 KB"

#### Scenario: Control character
- **GIVEN** the session is Input Ready
- **WHEN** the user sends a prompt that holds an Esc character
- **THEN** nothing reaches the session, the Composer keeps the text and reads "Prompt có ký tự điều khiển — xoá đi rồi gửi lại"

#### Scenario: Lines and tabs
- **GIVEN** the session is Input Ready
- **WHEN** the user sends a prompt of 3 lines holding tabs
- **THEN** the session receives it as written

### Requirement: One interrupt at a time (SRS-FR-205)
While an interrupt of a session is in progress, the system SHALL refuse another interrupt of that session.

Traces: SRS-FR-205 ← BR-12 ← BO-05

#### Scenario: Stop pressed twice
- **GIVEN** the session is `Running`
- **WHEN** the user presses Stop twice quickly
- **THEN** the session receives one Esc

#### Scenario: Prompt during an interrupt
- **GIVEN** an interrupt of the session is in progress
- **WHEN** "/btw 2+2" is sent
- **THEN** nothing reaches the session and the Composer keeps it
