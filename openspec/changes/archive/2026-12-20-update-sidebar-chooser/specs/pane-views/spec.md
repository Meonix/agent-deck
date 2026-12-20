## MODIFIED Requirements

### Requirement: View Switch (SRS-FR-146)
When the user chooses Chat, Term or Shell in the View Switch of a pane, the system SHALL show that view in the pane body.

Traces: SRS-FR-146 ← BR-05 ← BO-01

The View Switch is a segmented pill in the pane header with the items "Chat", "Term" and "Shell" in that order; the item of the view shown is filled. Each pane has its own view. The items are buttons with their names as accessible names, grouped under one accessible group name, with exactly one item marked as pressed. Choosing an item moves keyboard focus into the view shown: the Composer for Chat, the terminal for Term and Shell. The view is not kept between application launches (SRS section 3, Pane).

#### Scenario: Choose Term
- **GIVEN** the pane "agent-deck · Fix login bug" shows Shell
- **WHEN** the user chooses Term in its View Switch
- **THEN** the pane body shows the terminal of its Claude Code session
- **AND** the Term item is filled and keyboard focus is in the session terminal

#### Scenario: Each pane has its own view
- **GIVEN** panes 1 and 2 both show Term
- **WHEN** the user switches pane 1 to Shell
- **THEN** pane 2 still shows Term

#### Scenario: Three items and no Plan
- **GIVEN** a pane is open
- **WHEN** the user looks at its View Switch, also in a narrow pane
- **THEN** it shows "Chat", "Term" and "Shell" in that order and no "Plan"
- **AND** no item is marked disabled

#### Scenario: Choose Chat
- **GIVEN** the pane "agent-deck · Fix login bug" shows Term
- **WHEN** the user chooses Chat in its View Switch
- **THEN** the pane body shows the Chat view of its session
- **AND** the Chat item is filled and the session terminal is hidden but still running
- **AND** keyboard focus is in its Composer

#### Scenario: Keyboard
- **GIVEN** keyboard focus is on the Shell item of a pane showing Term
- **WHEN** the user presses Enter
- **THEN** the pane shows Shell and keyboard focus is in the Pane Shell

#### Scenario: View is not kept between launches
- **GIVEN** pane 1 shows Shell when the user quits the application
- **WHEN** the application starts and reopens pane 1 (SRS-FR-085)
- **THEN** pane 1 shows Chat and has no Pane Shell (SRS-FR-147)
