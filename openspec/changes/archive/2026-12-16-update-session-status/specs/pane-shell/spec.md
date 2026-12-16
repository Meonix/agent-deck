## MODIFIED Requirements

### Requirement: Warn about a busy shell in the Close Dialog (SRS-FR-063)
If the user chooses × on a pane whose Pane Shell is running a command, then the system SHALL show the warning "A command is still running in the shell." in the Close Dialog.

Traces: SRS-FR-063 ← BR-05 ← BO-01

#### Scenario: Busy hidden shell warns
- **GIVEN** the session is `Done` and the hidden Pane Shell runs `npm run dev`
- **WHEN** the user presses the pane's close button
- **THEN** the Close Dialog shows the line "A command is still running in the shell."
- **AND** choosing Cancel keeps the pane and the shell running

#### Scenario: Shell at its prompt has no warning
- **GIVEN** the session is `Done` and the Pane Shell waits at its prompt
- **WHEN** the user presses the pane's close button
- **THEN** the Close Dialog is shown without the line "A command is still running in the shell."

#### Scenario: Busy session and busy shell share one dialog
- **GIVEN** the session is `Running` and the Pane Shell runs `npm run dev`
- **WHEN** the user presses the pane's close button
- **THEN** exactly one dialog appears
- **AND** it shows both "Session is still running." and "A command is still running in the shell."
