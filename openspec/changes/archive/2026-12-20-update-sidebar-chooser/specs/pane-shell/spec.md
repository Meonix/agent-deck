## MODIFIED Requirements

### Requirement: Shell exits (SRS-FR-061)
When the Pane Shell's process exits, the system SHALL close the Pane Shell.

Traces: SRS-FR-061 ← BR-05 ← BO-01

A pane that showed the Pane Shell returns to the view it showed before Shell, Chat or Term.

#### Scenario: exit returns to the previous view
- **GIVEN** a pane switched from Term to Shell
- **WHEN** the user types `exit` in the Pane Shell
- **THEN** the pane shows Term and the Shell item reads "Shell" with no command name

#### Scenario: Hidden shell exits
- **GIVEN** a pane shows Term and has a hidden Pane Shell
- **WHEN** the shell process exits, for example because it is killed
- **THEN** the pane keeps showing Term and the Shell item reads "Shell"

#### Scenario: A new shell after exit
- **GIVEN** the Pane Shell of a pane has exited
- **WHEN** the user chooses Shell
- **THEN** a new Pane Shell opens without the old output
