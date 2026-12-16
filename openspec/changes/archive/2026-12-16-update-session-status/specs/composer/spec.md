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

#### Scenario: Empty prompt is not sent
- **GIVEN** the session is Input Ready and the Composer holds only spaces
- **WHEN** the user presses Enter
- **THEN** nothing reaches the session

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
