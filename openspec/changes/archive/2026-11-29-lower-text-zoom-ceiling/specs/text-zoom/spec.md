## MODIFIED Requirements

### Requirement: Increase text size (SRS-FR-068)
When the user presses the Zoom shortcut to enlarge, the system SHALL increase the Text Size by 10 percentage points, up to 150%.

Traces: SRS-FR-068 ← BR-05 ← BO-01

#### Scenario: Enlarge twice
- **GIVEN** the Text Size is 100%
- **WHEN** the user presses the Zoom shortcut to enlarge twice
- **THEN** the Text Size is 120% for the whole window

#### Scenario: Reach the upper limit
- **GIVEN** the Text Size is 140%
- **WHEN** the user presses the Zoom shortcut to enlarge
- **THEN** the Text Size is 150%

#### Scenario: Upper limit
- **GIVEN** the Text Size is 150%
- **WHEN** the user presses the Zoom shortcut to enlarge
- **THEN** the Text Size stays 150%

#### Scenario: Shortcut while a pane has focus
- **GIVEN** a pane has keyboard focus
- **WHEN** the user presses the Zoom shortcut to enlarge
- **THEN** the Text Size grows by 10 percentage points
- **AND** the pane does not receive the key

#### Scenario: Ctrl on macOS goes to the terminal
- **GIVEN** the app runs on macOS and a pane has keyboard focus
- **WHEN** the user presses Ctrl −
- **THEN** the Text Size does not change
- **AND** the pane receives the key
