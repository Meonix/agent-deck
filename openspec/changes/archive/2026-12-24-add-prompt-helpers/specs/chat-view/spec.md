## ADDED Requirements

### Requirement: Next-step buttons (SRS-FR-209)
When the final answer of the last finished turn lists steps marked ★ or ○ under a "Recommend" or "Tiếp theo" label and no request is open, the system SHALL show one button per step under that turn.

Traces: SRS-FR-209 ← BR-12 ← BO-05

The label is "Recommend" or "Tiếp theo", plain or in bold, followed by at least two spaces; the steps are the ★/○ lines on it and indented below it, a following deeper-indented line joining the step above. When the answer has several such labels, the last one holding steps counts. A step starting with "Dừng —" gets no button. The buttons show under the newest turn only while it is finished, the session is not Running and no approval, question or plan request is open. Pressing a button adds the step to the Composer on a new line (alone when the Composer is empty), without sending, and gives the Composer the focus.

#### Scenario: Buttons for the steps
- **GIVEN** the newest finished answer ends with "Recommend   ★ /dev-update add-chat-view" and the line "○ /commit" indented under it
- **WHEN** Chat shows the turn
- **THEN** two buttons "/dev-update add-chat-view" and "/commit" show under it, the first marked ★

#### Scenario: Step goes into the Composer
- **GIVEN** those buttons and the Composer holds "xem"
- **WHEN** the user presses "/dev-update add-chat-view"
- **THEN** the Composer holds "xem" and "/dev-update add-chat-view" on the next line, and nothing is sent

#### Scenario: Stop step
- **GIVEN** the newest finished answer has "Tiếp theo   ★ Dừng — chờ duyệt"
- **WHEN** Chat shows the turn
- **THEN** no step button is shown

#### Scenario: Request open
- **GIVEN** the newest finished answer lists steps and an approval request is open
- **WHEN** Chat shows the turn
- **THEN** no step button is shown

#### Scenario: Older turn
- **GIVEN** an older turn's answer lists steps and a newer turn is running
- **WHEN** Chat shows the conversation
- **THEN** no step button is shown
