## MODIFIED Requirements

### Requirement: Stash a pane (SRS-FR-104)
When the user chooses Stash on a pane that is not busy, the system SHALL close that pane and add its session to Stashed Sessions.

Traces: SRS-FR-104 ← BR-03 ← BO-02

#### Scenario: Stash an idle pane
- **GIVEN** the pane of "Fix login bug" in `mokairo` is `Idle` and its shell runs no command
- **WHEN** the user chooses Stash on it
- **THEN** the pane closes without the Close Dialog
- **AND** Stashed Sessions has the row "Fix login bug · mokairo"

#### Scenario: History is kept
- **GIVEN** the user stashed "Fix login bug"
- **WHEN** the user opens the Session Chooser of `mokairo`
- **THEN** "Fix login bug" is still listed

#### Scenario: The name is kept
- **GIVEN** the session in a pane is named "Sửa login" and Claude Code titled its conversation "Fix OAuth redirect loop"
- **WHEN** the user chooses Stash on it
- **THEN** Stashed Sessions has the row "Sửa login · mokairo" and the session is no longer in the Session Book

### Requirement: Reopen a stashed session (SRS-FR-108)
When the user chooses a row in Stashed Sessions, the system SHALL resume that session in a new pane.

Traces: SRS-FR-108 ← BR-03 ← BO-02

#### Scenario: Reopen
- **GIVEN** "Fix login bug · mokairo" is in Stashed Sessions
- **WHEN** the user clicks that row
- **THEN** a new pane resumes "Fix login bug" in `mokairo`

#### Scenario: Missing workspace
- **GIVEN** `mokairo` is `Missing` and "Fix login bug · mokairo" is in Stashed Sessions
- **WHEN** the user clicks that row
- **THEN** no pane opens, the message "Folder not found" shows
- **AND** the row stays in Stashed Sessions

#### Scenario: Reopened under its name
- **GIVEN** "Sửa login · mokairo" is in Stashed Sessions and Claude Code titled its conversation "Fix OAuth redirect loop"
- **WHEN** the user clicks that row
- **THEN** the new pane is named "Sửa login" (SRS-FR-191)
