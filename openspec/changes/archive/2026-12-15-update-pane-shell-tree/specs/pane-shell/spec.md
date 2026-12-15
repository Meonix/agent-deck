## MODIFIED Requirements

### Requirement: Close pane ends its shell (SRS-FR-062)
When the user closes a pane, the system SHALL end the Pane Shell process of that pane and every process it started.

Traces: SRS-FR-062 ← BR-05 ← BO-01

#### Scenario: Hidden shell ends with its pane
- **GIVEN** a hidden Pane Shell runs `npm run dev`
- **WHEN** the user closes the pane and confirms
- **THEN** the shell process and `npm run dev` end, and `localhost:1420` stops answering

#### Scenario: A process with its own console ends with the pane
- **GIVEN** the app runs on Windows
- **AND** the user ran `Start-Process ping -ArgumentList '-t','127.0.0.1' -WindowStyle Hidden` in the Pane Shell
- **WHEN** the user closes the pane
- **THEN** that `ping` process ends

#### Scenario: Deleting an open session ends its shell
- **GIVEN** the session of a pane with a Pane Shell is deleted (SRS-FR-049)
- **WHEN** the pane closes
- **THEN** the shell process of that pane and every process it started end
