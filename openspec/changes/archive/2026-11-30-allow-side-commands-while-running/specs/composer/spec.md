## MODIFIED Requirements

### Requirement: Lock the Composer (SRS-FR-155)
While the session of a pane is not Input Ready, the system SHALL disable sending from the Composer and show why.

Traces: SRS-FR-155 ← BR-12 ← BO-05

The user can still type in the Composer and in Term while it is locked. While the session is `Running`, `/btw` and `/usage` are the exception (SRS-FR-188).

#### Scenario: Waiting for approval
- **GIVEN** Claude Code shows its permission dialog in a pane
- **WHEN** the user looks at the Composer
- **THEN** the send button is disabled and the Composer reads "Claude Code đang chờ duyệt"

#### Scenario: Screen not recognised
- **GIVEN** the session's screen does not match Claude Code's known input box layout
- **WHEN** the user looks at the Composer
- **THEN** the send button is disabled and the Composer reads "Không nhận ra màn hình Claude Code — gõ ở Term"

#### Scenario: Text typed in Term
- **GIVEN** the user typed "hello" in Claude Code's input box in Term without submitting
- **WHEN** the user looks at the Composer
- **THEN** sending is disabled with "Không nhận ra màn hình Claude Code — gõ ở Term"

#### Scenario: Enter while locked
- **GIVEN** the Composer is locked and holds "chạy lại test"
- **WHEN** the user presses Enter
- **THEN** nothing reaches the session and the Composer still holds "chạy lại test"

#### Scenario: Session ended
- **GIVEN** the session of a pane has ended
- **WHEN** the user looks at the Composer
- **THEN** sending is disabled and the Composer reads "Phiên đã kết thúc"

#### Scenario: Running locks a normal prompt
- **GIVEN** the session is `Running` and Claude Code's input box is empty
- **WHEN** the user types "chạy lại test" in the Composer and presses Enter
- **THEN** nothing reaches the session and the Composer still holds "chạy lại test"

## ADDED Requirements

### Requirement: Side commands while Running (SRS-FR-188)
While the session of a pane is `Running`, shows no Claude Code dialog and its input box is empty, the system SHALL let the user send a `/btw` or `/usage` command from the Composer.

Traces: SRS-FR-188 ← BR-12 ← BO-05

Enter sends as in SRS-FR-154; the Stop button stays (SRS-FR-157). `/btw` needs a question after it.

#### Scenario: Side question while a turn runs
- **GIVEN** the session is `Running` `npm test` and Claude Code's input box is empty
- **WHEN** the user types "/btw 2+2 bằng mấy" in the Composer and presses Enter
- **THEN** the session receives "/btw 2+2 bằng mấy" as a submitted line, exactly as if typed in Term
- **AND** the Composer is empty and the turn keeps running

#### Scenario: Usage while a turn runs
- **GIVEN** the session is `Running` and Claude Code's input box is empty
- **WHEN** the user types "/usage" and presses Enter
- **THEN** the session receives "/usage" as a submitted line

#### Scenario: Other commands stay locked
- **GIVEN** the session is `Running` and Claude Code's input box is empty
- **WHEN** the user types "/compact" or "/btw" with no question and presses Enter
- **THEN** nothing reaches the session and the Composer still holds the text

#### Scenario: Dialog while a turn runs
- **GIVEN** the session is `Running` and Claude Code shows its permission dialog
- **WHEN** the user types "/usage" and presses Enter
- **THEN** no key reaches the session and the Composer still holds "/usage"

#### Scenario: Text typed in Term while a turn runs
- **GIVEN** the session is `Running` and the user typed "hello" in Claude Code's input box in Term
- **WHEN** the user types "/usage" in the Composer and presses Enter
- **THEN** nothing reaches the session
