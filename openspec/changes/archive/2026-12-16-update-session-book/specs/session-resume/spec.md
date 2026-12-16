## MODIFIED Requirements

### Requirement: Focus an already open session (SRS-FR-015)
If the user resumes a session that is already open in a pane, then the system SHALL focus the existing pane without opening a second pane.

Traces: SRS-FR-015 ← BR-03 ← BO-02

#### Scenario: Resume a session open in pane 2
- **GIVEN** "Scaffold Tauri app" is open in pane 2 of 3 panes
- **WHEN** the user clicks its "Đang mở" row in the Session Chooser
- **THEN** the Session Chooser closes and pane 2 has keyboard focus
- **AND** there are still 3 panes

#### Scenario: Session on a Stopped Card
- **GIVEN** "Scaffold Tauri app" is on a Stopped Card in pane 2 of 3 panes
- **WHEN** the user clicks its row in the Session Chooser
- **THEN** pane 2 has keyboard focus and reopens the session (SRS-FR-194)
- **AND** there are still 3 panes
