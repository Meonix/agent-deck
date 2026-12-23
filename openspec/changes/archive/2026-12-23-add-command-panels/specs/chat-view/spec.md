## ADDED Requirements

### Requirement: Command panels in Chat (SRS-FR-221)
While Claude Code shows a command panel with an "Esc to …" hint, the system SHALL show that panel in Chat with the keys ↑ ↓ ← → Space Enter and Đóng.

Traces: SRS-FR-221 ← BR-12 ← BO-05

A command panel is drawn over or in place of the input bar, every row indented at least two spaces, its last rows holding "Esc to " in any case. A permission, question or plan box is not a panel. The panel shows also while a turn runs. Only the keys the panel takes are shown: ↑ ↓ for a list or a hint naming them, ← → for tabs or a hint naming them, Space and Enter when the hint or a list offers them; Đóng always. Each key is checked against the screen before it is written; Enter and Space carry the panel text the user saw.

#### Scenario: Pick a model
- **GIVEN** the user typed `/model` in Term and Claude Code shows its model list
- **WHEN** the user opens Chat
- **THEN** the list shows with ↑, ↓, Enter and Đóng
- **WHEN** the user presses ↓ then Enter
- **THEN** the session receives `ESC [ B` then `\r` and the panel leaves Chat when it leaves the screen

#### Scenario: Panel while a turn runs
- **GIVEN** the session is `Running` and the user sent `/btw 2+2 bằng mấy`
- **WHEN** Claude Code draws the answer panel above the live input bar
- **THEN** Chat shows the panel
- **WHEN** the user presses Đóng
- **THEN** the session receives one Esc and the turn goes on

#### Scenario: The panel changed
- **GIVEN** Chat shows panel A
- **WHEN** the screen shows panel B and the user presses Enter on A
- **THEN** nothing is written and "Bảng vừa đổi, bấm lại." shows

#### Scenario: Double Enter
- **WHEN** the user presses Enter twice on the same panel before the first one changes the screen
- **THEN** one `\r` is written and the second press shows "Bảng vừa đổi, bấm lại."

#### Scenario: No panel any more
- **WHEN** the user presses a key after the panel left the screen
- **THEN** nothing is written and the card goes

#### Scenario: A dialog is not a panel
- **GIVEN** Claude Code shows a permission box ending in "Esc to cancel"
- **THEN** Chat shows no panel card

#### Scenario: Key while a request waits
- **GIVEN** a panel shows and a permission request waits on the Approval Strip
- **WHEN** the user presses Enter on the panel
- **THEN** nothing is written and "Bảng vừa đổi, bấm lại." shows

#### Scenario: Scroll a long panel
- **GIVEN** a panel taller than the card that takes no ↑ ↓
- **WHEN** the user presses ↓
- **THEN** the card scrolls and nothing is written
