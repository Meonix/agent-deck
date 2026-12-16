## MODIFIED Requirements

### Requirement: Default view (SRS-FR-147)
When a pane opens, the system SHALL show it in Chat.

Traces: SRS-FR-147 ← BR-05 ← BO-01

Keyboard focus goes to the pane's Composer. This holds for new, resumed and reopened panes; the view is not kept between launches.

#### Scenario: New session opens in Chat
- **WHEN** the user starts a new session in `agent-deck`
- **THEN** the new pane shows Chat and keyboard focus is in its Composer

#### Scenario: Reopened pane shows Chat
- **GIVEN** pane 1 showed Term when the user quit the application
- **WHEN** the application starts and reopens pane 1 (SRS-FR-085)
- **THEN** pane 1 shows Chat
