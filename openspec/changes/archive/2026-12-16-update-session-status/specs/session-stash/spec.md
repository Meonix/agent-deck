## MODIFIED Requirements

### Requirement: Stash a pane (SRS-FR-104)
When the user chooses Stash on a pane that is not busy, the system SHALL close that pane and add its session to Stashed Sessions.

Traces: SRS-FR-104 ← BR-03 ← BO-02

#### Scenario: Stash a finished pane
- **GIVEN** the pane of "Fix login bug" in `mokairo` is `Done` and its shell runs no command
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
