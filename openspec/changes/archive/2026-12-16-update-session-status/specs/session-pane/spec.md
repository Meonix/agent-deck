## MODIFIED Requirements

### Requirement: Warn about a busy pane in the Close Dialog (SRS-FR-027)
If the user chooses × on a pane whose session is `Running` or `Needs Approval`, then the system SHALL show the warning "Session is still running." in the Close Dialog.

Traces: SRS-FR-027 ← BR-05 ← BO-01

#### Scenario: Cancel keeps the pane
- **GIVEN** a pane is `Running`
- **WHEN** the user presses the pane's close button
- **THEN** the Close Dialog shows the line "Session is still running."
- **AND** choosing Cancel keeps the pane and its session running

#### Scenario: Close ends the busy session
- **GIVEN** a pane is `Needs Approval` and the Close Dialog shows "Session is still running."
- **WHEN** the user chooses Close
- **THEN** the pane closes and its session ends

#### Scenario: Pane between turns has no warning
- **GIVEN** a pane is `Ready`, `Done` or `Background`
- **WHEN** the user presses the pane's close button
- **THEN** the Close Dialog is shown without the line "Session is still running."

### Requirement: Close Dialog on pane close (SRS-FR-100)
When the user chooses × on a pane header, the system SHALL show the Close Dialog for that pane before closing it.

Traces: SRS-FR-100 ← BR-05 ← BO-01

#### Scenario: Finished pane asks
- **GIVEN** the pane of "Fix login bug" is `Done` and its Pane Shell, if any, waits at its prompt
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
