## MODIFIED Requirements

### Requirement: Warn on suspected leaks and loops
The system SHALL write a `WARN` line when app memory grows across 10 samples in a row, when app CPU stays above 90 % for 30 seconds, when a pane's process is still alive 5 seconds after its pane closed, or when the UI's terminals do not match the open panes.

#### Scenario: Busy loop
- **GIVEN** the app's CPU has been above 90 % for 30 seconds
- **THEN** one `WARN` line names the suspected busy loop with the CPU figures, and no new one is written until CPU has dropped below 90 %

#### Scenario: Process survives its pane
- **WHEN** a pane is closed and its process is still running 5 seconds later
- **THEN** a `WARN` line names the pane and the surviving process id
