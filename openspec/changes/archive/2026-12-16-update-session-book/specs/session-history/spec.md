## MODIFIED Requirements

### Requirement: List sessions of a workspace (SRS-FR-007)
When the user chooses + on a workspace row, the system SHALL open the Session Chooser listing every Claude Code session that belongs to that workspace per RULE-02.

Traces: SRS-FR-007 ← BR-02 ← BO-02

The Session Chooser is a 440px modal dialog centred over a dimmed, blurred backdrop. It holds the workspace name and ×, the field "Tên phiên", the button "Mở", the label "Mở lại phiên cũ" and the session rows; focus stays inside and sessions are re-read on every open.

#### Scenario: Three sessions
- **GIVEN** the workspace `agent-deck` has 3 Claude Code sessions started in `/Users/mionix/Project/personal/agent-deck`
- **WHEN** the user chooses + on the row `agent-deck`
- **THEN** the Session Chooser opens in the middle of the window with the header `agent-deck`, the field "Tên phiên", the button "Mở" and 3 session rows
- **AND** the panes keep their size

#### Scenario: + on a workspace inside Folder khác
- **GIVEN** `mokairo` has no open pane and is listed in the open "Folder khác" group
- **WHEN** the user chooses + on the row `mokairo`
- **THEN** the Session Chooser of `mokairo` opens

#### Scenario: Workspace name opens it too
- **GIVEN** the Folder Tree shows the row `agent-deck`
- **WHEN** the user clicks the name `agent-deck`
- **THEN** the Session Chooser of `agent-deck` opens, as with + (additional trigger approved by the PO at GATE 1)
- **AND** the row `agent-deck` is the selected workspace

#### Scenario: Session started in a subfolder
- **GIVEN** a session started in `/Users/mionix/Project/agent-deck/ui`
- **WHEN** the user opens the Session Chooser of the workspace `/Users/mionix/Project/agent-deck`
- **THEN** that session is not in the Session Chooser

#### Scenario: Session created outside the app
- **GIVEN** the user started a new Claude Code session in the folder from a terminal outside agent-deck
- **WHEN** the user opens the Session Chooser of that workspace again
- **THEN** the new session is in the Session Chooser

#### Scenario: Keyboard stays in the chooser
- **GIVEN** the Session Chooser of `agent-deck` is open and a pane is open behind it
- **WHEN** the user presses Tab repeatedly
- **THEN** keyboard focus moves only between the controls of the Session Chooser and never reaches the Sidebar or the pane

#### Scenario: Skeleton while reading
- **GIVEN** the sessions of `agent-deck` are still being read
- **WHEN** the Session Chooser of `agent-deck` opens
- **THEN** it shows skeleton rows and no "Đang tải" text

#### Scenario: No pane open points to +
- **GIVEN** at least one workspace is listed and no pane is open
- **THEN** the pane area reads "Chưa mở phiên nào" and "Bấm + trên dòng folder để mở phiên mới hoặc mở lại phiên cũ."
- **AND** it has no "Mở" button

#### Scenario: One UI backdrop
- **WHEN** the Session Chooser is open
- **THEN** the Sidebar and the panes behind it are dimmed and blurred
- **AND** the dialog has 26px corners and sits in the middle of the window

### Requirement: Show session title and last activity (SRS-FR-008)
The system SHALL show the title per RULE-01 and the last activity time of each session in the Session Chooser.

Traces: SRS-FR-008 ← BR-02 ← BO-02

#### Scenario: Titled session active 2 minutes ago
- **GIVEN** a session whose Claude Code title is "Scaffold Tauri app" and whose last activity was 2 minutes ago
- **THEN** its row in the Session Chooser shows "Scaffold Tauri app" and "2 phút trước"

#### Scenario: Open session shows its name
- **GIVEN** the session "Sửa login" is open in a pane and Claude Code titled its conversation "Fix OAuth redirect loop"
- **WHEN** the user opens the Session Chooser of its workspace
- **THEN** its row reads "Sửa login" (RULE-01)

### Requirement: Empty session history (SRS-FR-010)
If the workspace of the Session Chooser has no session, then the system SHALL show the message "No sessions yet" in the Session Chooser.

Traces: SRS-FR-010 ← BR-02 ← BO-02

#### Scenario: Brand-new folder
- **GIVEN** a workspace where Claude Code has never run
- **WHEN** the user chooses + on its row
- **THEN** the Session Chooser shows "Chưa có phiên nào" under "Mở lại phiên cũ"
- **AND** the field "Tên phiên" and the button "Mở" are still there

### Requirement: Add the new session to the session history (SRS-FR-019)
When a new session starts in a pane, the system SHALL add that session to the Session Chooser of its workspace.

Traces: SRS-FR-019 ← BR-04 ← BO-02

#### Scenario: New session in agent-deck
- **GIVEN** the user started "Sửa login" in the Session Chooser of `agent-deck` and its pane is open
- **WHEN** the user chooses + on the row `agent-deck`
- **THEN** the Session Chooser of `agent-deck` has one more row "Sửa login", at the top, with the chip "Đang mở"

### Requirement: Clear the selection (SRS-FR-076)
When the Session Chooser closes, the system SHALL empty the Session Selection.

Traces: SRS-FR-076 ← BR-08 ← BO-02

#### Scenario: Close and reopen
- **GIVEN** two sessions are ticked in the Session Chooser of `agent-deck`
- **WHEN** the user closes it and chooses + on `agent-deck` again
- **THEN** no row is ticked

#### Scenario: Closed by opening a session
- **GIVEN** two sessions are ticked in the Session Chooser of `agent-deck`
- **WHEN** the user starts a new session and later opens the Session Chooser of `agent-deck` again
- **THEN** no row is ticked
