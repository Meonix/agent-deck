## MODIFIED Requirements

### Requirement: Reject removing a workspace with open panes (SRS-FR-006)
If the user removes a workspace that has an open pane, then the system SHALL reject the removal and show the message "Close the open sessions of this folder first".

Traces: SRS-FR-006 ← BR-01 ← BO-02

#### Scenario: Workspace still has open panes
- **GIVEN** the workspace `mokairo` has 2 open panes
- **WHEN** the user chooses Remove on `mokairo`
- **THEN** `mokairo` stays in the Workspace List
- **AND** the message "Close the open sessions of this folder first" is shown

#### Scenario: Pane on a Stopped Card
- **GIVEN** the only pane of `mokairo` shows a Stopped Card, also after a relaunch
- **WHEN** the user chooses Remove on `mokairo`
- **THEN** `mokairo` stays in the Workspace List and the same message is shown
