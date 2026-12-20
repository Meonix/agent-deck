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

#### Scenario: Session stopped
- **GIVEN** the session of a pane is on a Stopped Card
- **WHEN** the user looks at Chat
- **THEN** the card takes the place of the Composer, so nothing can be sent (SRS-FR-028)

#### Scenario: Running locks a normal prompt
- **GIVEN** the session is `Running` and Claude Code's input box is empty
- **WHEN** the user types "chạy lại test" in the Composer and presses Enter
- **THEN** nothing reaches the session and the Composer still holds "chạy lại test"
