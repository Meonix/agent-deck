# session-book Specification

## Purpose
TBD - created by archiving change update-session-book. Update Purpose after archive.
## Requirements
### Requirement: Session name required (SRS-FR-190)
When the user starts a new session, the system SHALL require a session name of 1 to 60 characters before starting it.

Traces: SRS-FR-190 ← BR-04 ← BO-02

Spaces around the name are dropped before it is counted. Two sessions may have the same name.

#### Scenario: Empty name
- **GIVEN** the field "Tên phiên" is empty or holds only spaces
- **THEN** "Mở" is disabled and Enter starts nothing

#### Scenario: Name on the Session Row
- **WHEN** the user types "Sửa login" and chooses "Mở"
- **THEN** the session starts and its Session Row reads "Sửa login"

#### Scenario: 61 characters
- **WHEN** the user types a name of 61 characters
- **THEN** the Session Chooser shows "Tên tối đa 60 ký tự", "Mở" is disabled and Enter starts nothing

#### Scenario: 60 Vietnamese characters
- **WHEN** the user types a name of 60 characters with Vietnamese marks and chooses "Mở"
- **THEN** the session starts with that name

### Requirement: Name a resumed session (SRS-FR-191)
When the user resumes a session from the Session Chooser, the system SHALL name it by its conversation title cut to 60 characters.

Traces: SRS-FR-191 ← BR-03 ← BO-02

A session reopened from Stashed Sessions keeps the name it was stashed with.

#### Scenario: Short title
- **WHEN** the user resumes "Scaffold Tauri app" from the Session Chooser
- **THEN** its pane and its Session Row are named "Scaffold Tauri app"

#### Scenario: Long title
- **GIVEN** a session whose title has 75 characters
- **WHEN** the user resumes it from the Session Chooser
- **THEN** its name is the first 60 characters of the title

### Requirement: Session limit (SRS-FR-192)
If the user starts or resumes a session while 10 sessions are in the Session Book, then the system SHALL refuse it and show "Đã đủ 10 phiên".

Traces: SRS-FR-192 ← BR-04 ← BO-02

Sessions on a Stopped Card count; Stashed Sessions do not. Focusing a session that is already open, and Mở lại on a Stopped Card, add no session and are never refused.

#### Scenario: Eleventh session
- **GIVEN** 10 sessions are in the Session Book and the user typed "Sửa login" in the Session Chooser
- **WHEN** the user chooses "Mở"
- **THEN** no pane opens, "Đã đủ 10 phiên" is shown and the Session Chooser stays open with "Sửa login" in the field

#### Scenario: Room after closing a pane
- **GIVEN** 10 sessions are in the Session Book
- **WHEN** the user closes one pane and then starts a new session
- **THEN** the session starts

#### Scenario: Stashed session at the limit
- **GIVEN** 10 sessions are in the Session Book and "Fix login bug" is in Stashed Sessions
- **WHEN** the user clicks the row "Fix login bug"
- **THEN** no pane opens, "Đã đủ 10 phiên" is shown and the row stays in Stashed Sessions

### Requirement: Keep the Session Book (SRS-FR-193)
The system SHALL keep the Session Book (session name, workspace, conversation id, whether the process had exited) in the app data folder across launches.

Traces: SRS-FR-193 ← BR-03 ← BO-02

A session is in the book from its start until its pane closes: by ×, by a normal exit, by Stash or by Bỏ. The conversation id follows `/clear`.

#### Scenario: Name after a relaunch
- **GIVEN** the user named a session "Sửa login" and sent it a prompt
- **WHEN** the user quits the application and starts it again
- **THEN** its pane is still named "Sửa login"

#### Scenario: Relaunch after /clear
- **GIVEN** the user typed `/clear` in the session "Sửa login" and then sent a prompt
- **WHEN** the user quits the application and starts it again
- **THEN** "Sửa login" continues the conversation started after `/clear`

#### Scenario: Unreadable book
- **GIVEN** `sessions.json` is not valid
- **WHEN** the application starts
- **THEN** the file is kept as `sessions.json.bad`, one warning is logged and the application starts with an empty Session Book and no pane
- **AND** the warning holds no session name

#### Scenario: Book cannot be written
- **GIVEN** the app data folder cannot be written
- **WHEN** the user starts a session
- **THEN** the session starts and an error is logged

### Requirement: Reopen a stopped session (SRS-FR-194)
When the user chooses Mở lại on a Stopped Card, the system SHALL resume the same conversation in the same pane with the same session name.

Traces: SRS-FR-194 ← BR-03 ← BO-02

Choosing the session's row in the Session Chooser while it is on a Stopped Card does the same.

#### Scenario: Killed in the middle of a turn
- **GIVEN** Claude Code was killed while "Sửa login" was `Running`
- **WHEN** the user chooses "Mở lại" on its Stopped Card
- **THEN** the card shows "Đang mở lại…" with both buttons disabled
- **AND** the pane, still named "Sửa login" and in the same place, then shows the same conversation in Chat with keyboard focus in its Composer

#### Scenario: Stopped before the first prompt
- **GIVEN** Claude Code exited abnormally in "Sửa login" before its first prompt
- **WHEN** the user chooses "Mở lại"
- **THEN** Claude Code starts in the same pane, still named "Sửa login", with an empty conversation

#### Scenario: Pane Shell keeps running
- **GIVEN** the Pane Shell of a pane with a Stopped Card runs `npm run dev`
- **WHEN** the user chooses "Mở lại"
- **THEN** `npm run dev` keeps running in that pane's Shell

#### Scenario: Reopening fails
- **GIVEN** Claude Code can no longer be found on the machine
- **WHEN** the user chooses "Mở lại"
- **THEN** the card shows "Không mở lại được" with the reason and the buttons "Bỏ" and "Thử lại"

#### Scenario: Chosen in the Session Chooser
- **GIVEN** "Sửa login" is on a Stopped Card in pane 2
- **WHEN** the user clicks its row in the Session Chooser
- **THEN** it is reopened in pane 2 and no new pane opens

### Requirement: Drop a stopped session (SRS-FR-195)
When the user chooses Bỏ on a Stopped Card, the system SHALL remove the session from the Session Book and close its pane.

Traces: SRS-FR-195 ← BR-03 ← BO-02

#### Scenario: Drop
- **GIVEN** "Sửa login" is on a Stopped Card
- **WHEN** the user chooses "Bỏ"
- **THEN** its pane closes and the session is no longer in the Session Book
- **AND** no file of the conversation is deleted and the session is still in the Session Chooser

#### Scenario: Busy Pane Shell asks first
- **GIVEN** the Pane Shell of a pane with a Stopped Card runs `npm run dev`
- **WHEN** the user chooses "Bỏ"
- **THEN** a dialog shows "Shell vẫn đang chạy một lệnh."
- **AND** choosing "Huỷ" keeps the pane and `npm run dev` running

### Requirement: Stopped session that cannot reopen (SRS-FR-196)
If a stopped session cannot be resumed because its workspace or its conversation history is missing, then the system SHALL show the reason on the Stopped Card and offer only Bỏ.

Traces: SRS-FR-196 ← BR-03 ← BO-02

#### Scenario: Folder deleted
- **GIVEN** "Sửa login" is on a Stopped Card and its folder has been deleted
- **WHEN** the user chooses "Mở lại", or starts the application
- **THEN** the card shows "Không còn folder" and only "Bỏ"

#### Scenario: Conversation deleted
- **GIVEN** "Sửa login" is on a Stopped Card and its conversation file is gone
- **WHEN** the user chooses "Mở lại", or starts the application
- **THEN** the card shows "Không còn hội thoại" and only "Bỏ"

