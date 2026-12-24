## ADDED Requirements

### Requirement: Keep drafts (SRS-FR-206)
The system SHALL keep the unsent Composer text of each session across closing its pane and relaunching the app, until it is sent or emptied.

Traces: SRS-FR-206 ← BR-12 ← BO-05

The draft is keyed by the session's conversation id. A prompt the backend refuses stays as the draft. At launch, a draft whose session is in neither the Session Book nor its workspace's history is deleted; a workspace whose history cannot be read, or holds a transcript that cannot be read, keeps its drafts.

#### Scenario: Draft survives a relaunch
- **GIVEN** the user typed "gõ dở" in a session's Composer without sending
- **WHEN** the app is relaunched and the session's pane opens again
- **THEN** the Composer holds "gõ dở"

#### Scenario: Draft survives closing the pane
- **GIVEN** the user typed "gõ dở" in a session's Composer without sending
- **WHEN** the pane is closed and the session is opened again from the history
- **THEN** the Composer holds "gõ dở"

#### Scenario: Refused prompt stays
- **GIVEN** the Composer holds a prompt
- **WHEN** the user sends it and the backend refuses it
- **THEN** the Composer still holds the prompt and it is still kept for the session

#### Scenario: Sent prompt is not kept
- **GIVEN** the Composer holds "chạy test"
- **WHEN** the prompt reaches the session
- **THEN** the Composer is empty and no draft is kept for the session

#### Scenario: Emptied draft is not kept
- **GIVEN** a session with a kept draft
- **WHEN** the user deletes all its text
- **THEN** no draft is kept for the session

#### Scenario: Draft of a gone session
- **GIVEN** a kept draft of a session that is not in the Session Book and not in its workspace's history
- **WHEN** the app launches
- **THEN** the draft is deleted

#### Scenario: History cannot be read
- **GIVEN** a kept draft of a session whose workspace's history cannot be read at launch
- **WHEN** the app launches
- **THEN** the draft is kept

### Requirement: Quick Prompt chips (SRS-FR-207)
While a pane shows Chat, the system SHALL show the Quick Prompts as chips above the Composer that fill the Composer without sending when chosen.

Traces: SRS-FR-207 ← BR-12 ← BO-05

The chips sit in one row that scrolls sideways, in the saved order. A chosen chip's text goes in the Composer as a step does (SRS-FR-209): alone in an empty Composer, else on a new line after the draft; the Composer keeps the focus with the caret at the end. With no Quick Prompts the row is not shown.

#### Scenario: Chip fills the Composer
- **GIVEN** a pane showing Chat with an empty Composer and the Quick Prompt "Chạy test"
- **WHEN** the user presses the chip "Chạy test"
- **THEN** the Composer holds "Chạy test" and nothing is sent

#### Scenario: Chip after a draft
- **GIVEN** the Composer holds "xem"
- **WHEN** the user presses the chip "Chạy test"
- **THEN** the Composer holds "xem" and "Chạy test" on the next line

#### Scenario: No Quick Prompts
- **GIVEN** no Quick Prompt is saved
- **WHEN** a pane shows Chat
- **THEN** no chip row is shown
