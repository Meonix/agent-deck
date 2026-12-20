## ADDED Requirements

### Requirement: Close a session from its row (SRS-FR-231)
When the user chooses × on a Session Row and confirms, the system SHALL end that session and close its pane.

Traces: SRS-FR-231 ← BR-05 ← BO-01

The × sits at the right end of every Session Row in the muted colour, with the accessible name "Đóng phiên <title>". It asks through the Close Dialog of that pane (SRS-FR-100), with the same warnings and choices as the × in the pane header.

#### Scenario: Close from the row
- **GIVEN** the pane "Sửa login" is open and `Done`
- **WHEN** the user chooses × on the Session Row "Sửa login" and Close in the Close Dialog
- **THEN** the pane closes, its session ends and the row leaves the Folder Tree

#### Scenario: Cancel
- **GIVEN** the pane "Sửa login" is open and `Running`
- **WHEN** the user chooses × on its Session Row
- **THEN** the Close Dialog of "Sửa login" shows "Session is still running."
- **AND** after Cancel the pane is still open and `Running`

#### Scenario: The row still jumps
- **GIVEN** two panes are open and pane 1 has focus
- **WHEN** the user chooses the title of the Session Row of pane 2
- **THEN** pane 2 has focus and no Close Dialog is shown
