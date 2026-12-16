## RENAMED Requirements

- FROM: `### Requirement: Show session ended (SRS-FR-028)`
- TO: `### Requirement: Stopped Card (SRS-FR-028)`

## MODIFIED Requirements

### Requirement: Start a new session (SRS-FR-018)
When the user enters a session name and chooses Mở in the Session Chooser, the system SHALL close the Session Chooser and open a new pane that runs a new Claude Code session in that workspace folder.

Traces: SRS-FR-018 ← BR-04 ← BO-02

The field "Tên phiên" and the primary button "Mở" are at the top of the Session Chooser; the field holds keyboard focus when the chooser opens. The empty pane area has neither.

#### Scenario: New session in agent-deck
- **GIVEN** the workspace `agent-deck` is at `/Users/mionix/Project/personal/agent-deck`
- **WHEN** the user chooses + on the row `agent-deck`, types "Sửa login" and chooses "Mở"
- **THEN** the Session Chooser closes
- **AND** a new pane "agent-deck · Sửa login" opens running Claude Code with working folder `/Users/mionix/Project/personal/agent-deck` and keyboard focus in it

#### Scenario: Enter in the name field
- **GIVEN** the user just chose + on the row `agent-deck` and typed "Sửa login"
- **WHEN** the user presses Enter
- **THEN** a new session starts in `agent-deck` as with a click on "Mở"
- **AND** that Enter does not reach the new pane

### Requirement: Reject a new session in a missing workspace (SRS-FR-020)
If the user starts a new session in a `Missing` workspace, then the system SHALL reject the request and show the message "Folder not found".

Traces: SRS-FR-020 ← BR-04 ← BO-02

#### Scenario: Missing workspace
- **GIVEN** the workspace `mokairo` is `Missing`
- **WHEN** the user chooses + on the row `mokairo`, types "Sửa login" and chooses "Mở"
- **THEN** no pane opens
- **AND** the message "Không tìm thấy folder" is shown

### Requirement: Stopped Card (SRS-FR-028)
When the session in a pane exits abnormally, the system SHALL show in that pane a Stopped Card with the session name, the reason and the actions Mở lại and Bỏ.

Traces: SRS-FR-028 ← BR-05 ← BO-01

The card takes the place of the conversation and the Composer in Chat. A pane on Term switches to Chat; a pane on Shell stays on Shell. The card's header reads "Bị ngắt · HH:mm", with the date when it was not today. Term keeps the last output of the session while the application runs.

#### Scenario: Claude Code is killed
- **GIVEN** the session "Sửa login" runs in a pane that shows Term
- **WHEN** its Claude Code process exits with a non-zero code or from a signal at 09:12
- **THEN** the pane shows Chat with the Stopped Card "Bị ngắt · 09:12", "Phiên này bị ngắt", the name "Sửa login", the reason and the buttons "Bỏ" and "Mở lại"
- **AND** choosing Term shows the earlier output, which can still be scrolled and read

#### Scenario: User exits Claude Code
- **WHEN** the user types `/exit` in a pane
- **THEN** the pane closes (SRS-FR-083) and no Stopped Card is shown

#### Scenario: Typing when the session stops
- **GIVEN** the user is typing in the Composer of a pane
- **WHEN** its Claude Code process is killed and the user presses Enter
- **THEN** that Enter neither reopens nor drops the session
- **AND** the text in the Composer is still there after Mở lại

#### Scenario: Low pane
- **GIVEN** a pane too low to show the whole Stopped Card
- **THEN** the card can be scrolled and both buttons can be reached

### Requirement: Pane header (SRS-FR-030)
The system SHALL show the workspace name, the session name and the View Switch in the header of each pane.

Traces: SRS-FR-030 ← BR-05 ← BO-01

The header reads, left to right: the status glyph in a 28px slot, "<workspace> · <session name>", the state chip, the View Switch "Chat · Term · Shell · Plan", then the buttons Để dành, Phóng to (Thu về on the Maximized Pane) and ×. When the pane is narrower than 560px the View Switch moves to a second header line, so the name is never squeezed out.

#### Scenario: Named session
- **WHEN** a pane runs the session named "Scaffold Tauri app" in workspace `agent-deck`
- **THEN** the pane header reads "agent-deck · Scaffold Tauri app" with the View Switch "Chat · Term · Shell · Plan"

#### Scenario: Claude Code changes its title
- **GIVEN** a pane "agent-deck · Sửa login"
- **WHEN** Claude Code titles the conversation "Fix OAuth redirect loop"
- **THEN** the pane header still reads "agent-deck · Sửa login" (RULE-01)

#### Scenario: Order of the header controls
- **GIVEN** a pane "agent-deck · Fix login bug" that is not maximized
- **WHEN** the user looks at its header
- **THEN** after the name and the state chip it shows the View Switch, then Để dành, Phóng to and × in that order

#### Scenario: Narrow pane
- **GIVEN** a pane 420px wide running "agent-deck · Fix login bug"
- **WHEN** the user looks at its header
- **THEN** the first line shows the icon, "agent-deck · Fix login bug" (shortened with … if needed), the state chip, Để dành, Phóng to and ×
- **AND** the second line shows the View Switch

### Requirement: Close Dialog on pane close (SRS-FR-100)
When the user chooses × on a pane header, the system SHALL show the Close Dialog for that pane before closing it.

Traces: SRS-FR-100 ← BR-05 ← BO-01

#### Scenario: Idle pane asks
- **GIVEN** the pane of "Fix login bug" is `Idle` and its Pane Shell, if any, waits at its prompt
- **WHEN** the user presses the pane's close button
- **THEN** the dialog `Close "Fix login bug"?` is shown with the buttons Cancel, Close and Close and move to Trash
- **AND** the pane is still open

#### Scenario: Cancel changes nothing
- **GIVEN** the Close Dialog of a pane is shown
- **WHEN** the user chooses Cancel or presses Escape
- **THEN** the dialog closes and the pane and its session keep running

#### Scenario: Stopped pane asks
- **GIVEN** a pane shows a Stopped Card
- **WHEN** the user presses the pane's close button
- **THEN** the Close Dialog is shown

#### Scenario: Session without history cannot be trashed
- **GIVEN** a new session in a pane has no prompt yet
- **WHEN** the user presses the pane's close button
- **THEN** the Close Dialog shows Cancel and Close but not Close and move to Trash

#### Scenario: /exit does not ask
- **WHEN** the user types `/exit` in a pane
- **THEN** the pane closes with no Close Dialog (SRS-FR-083)
- **AND** the session is still listed in the Session Chooser of its workspace
