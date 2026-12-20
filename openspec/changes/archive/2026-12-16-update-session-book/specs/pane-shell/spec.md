## MODIFIED Requirements

### Requirement: Shell outlives an abnormal exit (SRS-FR-064)
While the session in a pane has exited abnormally, the system SHALL keep that pane's Pane Shell running.

Traces: SRS-FR-064 ← BR-05 ← BO-01

#### Scenario: Crash leaves the shell running
- **GIVEN** a pane shows Term and its hidden Pane Shell runs `npm run dev`
- **WHEN** the Claude Code process of that pane is killed
- **THEN** the pane shows a Stopped Card (SRS-FR-028)
- **AND** choosing Shell shows the Pane Shell still running `npm run dev` and accepting input

#### Scenario: /exit ends the shell with the pane
- **GIVEN** a pane whose Pane Shell runs `npm run dev`
- **WHEN** the user types `/exit` in Claude Code
- **THEN** the pane closes and its Pane Shell process has ended (SRS-FR-083)
