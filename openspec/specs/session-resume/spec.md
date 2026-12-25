# session-resume Specification

## Purpose
TBD - created by archiving change add-session-resume. Update Purpose after archive.
## Requirements
### Requirement: Resume a session (SRS-FR-013)
When the user chooses a session row in the Session Chooser, the system SHALL close the Session Chooser and open a new pane that continues that session in its workspace folder.

Traces: SRS-FR-013 ← BR-03 ← BO-02

There is no separate Resume button: a click on the row, or Enter on it, resumes. The checkbox and the trash icon of the row do not resume.

#### Scenario: Resume "Scaffold Tauri app"
- **GIVEN** the Session Chooser of `agent-deck` lists the session "Scaffold Tauri app", which is not open in any pane
- **WHEN** the user clicks that row
- **THEN** the Session Chooser closes
- **AND** a new pane opens running that session in `/Users/mionix/Project/personal/agent-deck` with its earlier conversation shown and keyboard focus in it
- **AND** typing "tiếp tục" in the pane gets a Claude Code reply in the context of that conversation

#### Scenario: Three actions from launch
- **GIVEN** the app has just started and `agent-deck` is in the Folder Tree
- **WHEN** the user chooses + on `agent-deck` and then the row "Scaffold Tauri app"
- **THEN** the pane of "Scaffold Tauri app" is open and focused after 2 actions (BO-02)

#### Scenario: The resumed session keeps its identity
- **GIVEN** the user resumed the session "Scaffold Tauri app"
- **WHEN** the user opens the Session Chooser of `agent-deck` again
- **THEN** its row carries the chip "Đang mở"
- **AND** no second row for it appears in the Session Chooser
- **AND** it appears once as a Session Row under `agent-deck` in the Folder Tree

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

### Requirement: Reject resuming in a missing workspace (SRS-FR-016)
If the user resumes a session of a `Missing` workspace, then the system SHALL reject the request and show the message "Folder not found".

Traces: SRS-FR-016 ← BR-03 ← BO-02

#### Scenario: Folder renamed after the list was shown
- **GIVEN** the Session Chooser of `mokairo` lists its sessions
- **AND** the folder `mokairo` has since been renamed, so the workspace is `Missing`
- **WHEN** the user clicks one of its session rows
- **THEN** no pane opens
- **AND** the message "Không tìm thấy folder" is shown

### Requirement: Reopen a session of another profile (SRS-FR-240)
When the user resumes a session that belongs to a profile other than the active one, the system SHALL copy its conversation into the active profile before resuming.

Traces: SRS-FR-240 ← BR-17 ← BO-06

The Session Chooser lists the sessions of Mặc định and of every folder under `~/.claude-profiles`; a conversation held by several profiles is one row, from the copy with the newest activity, and deleting it moves every copy to the Trash. Resuming from a row or from a Stopped Card copies only that conversation's transcript, to the same relative path under the active profile's `projects` folder; a file already there is replaced only when it is an earlier part of the copy. The resumed session then runs on the active profile, and the Session Book records that profile.

#### Scenario: Resume a Mặc định session on p2
- **GIVEN** p2 is active and the session "Scaffold Tauri app" was made on Mặc định
- **WHEN** the user chooses its row in the Session Chooser
- **THEN** its transcript is copied into p2's `projects` folder
- **AND** a pane continues the conversation on p2 with its earlier messages shown

#### Scenario: Reopen from a Stopped Card after a switch
- **GIVEN** "Sửa login" stopped on Mặc định and p2 is active
- **WHEN** the user chooses "Mở lại" on its Stopped Card
- **THEN** the conversation is copied into p2 and continues on p2 in the same pane

#### Scenario: Continued again after more work elsewhere
- **GIVEN** p2 holds an earlier copy of the conversation and the session went on in Mặc định
- **WHEN** the user resumes it while p2 is active
- **THEN** p2's copy is replaced by the longer one and the session continues on p2

#### Scenario: The copy would overwrite another conversation
- **GIVEN** p2 holds a file for the same conversation that is not an earlier part of the session's transcript
- **WHEN** the user resumes the session while p2 is active
- **THEN** nothing is written and no session starts
- **AND** the window shows "Không mở được: p2 đã có một bản khác của hội thoại này"

#### Scenario: Same profile, no copy
- **GIVEN** p2 is active and the session was made on p2
- **WHEN** the user resumes it
- **THEN** no file is copied and the session continues on p2

