## MODIFIED Requirements

### Requirement: Unfocused panes recede
The system SHALL dim every pane that is not focused, not maximized, and not in Needs Approval or Error, and SHALL show it at full opacity again as soon as it gains focus.

#### Scenario: Focus moves
- **WHEN** the user focuses another pane
- **THEN** the newly focused pane shows at full opacity and the previously focused pane, if it is neither Needs Approval nor Error, is dimmed

#### Scenario: Maximized pane is never dimmed
- **WHEN** a pane is maximized
- **THEN** it shows at full opacity
