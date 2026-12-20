## ADDED Requirements

### Requirement: Show more sessions (SRS-FR-230)
The system SHALL show the 4 most recent sessions of the workspace in the Session Chooser and a "Xem thêm <n> phiên" button that shows the rest.

Traces: SRS-FR-230 ← BR-02 ← BO-02

The rows follow the order of SRS-FR-009; open sessions count among them. Once shown, the rest stays shown until the Session Chooser closes.

#### Scenario: Twelve sessions
- **GIVEN** the workspace `agent-deck` has 12 sessions
- **WHEN** the user opens its Session Chooser
- **THEN** it shows the 4 newest session rows and the button "Xem thêm 8 phiên"

#### Scenario: Show the rest
- **GIVEN** the Session Chooser of `agent-deck` shows 4 of its 12 sessions
- **WHEN** the user chooses "Xem thêm 8 phiên"
- **THEN** it shows all 12 rows and no "Xem thêm" button
- **AND** keyboard focus is on the fifth row

#### Scenario: Four or fewer
- **GIVEN** the workspace `notes` has 4 sessions
- **WHEN** the user opens its Session Chooser
- **THEN** it shows 4 rows and no "Xem thêm" button

#### Scenario: Reopened
- **GIVEN** the user showed all 12 rows of `agent-deck` and closed the Session Chooser
- **WHEN** the user opens it again
- **THEN** it shows 4 rows and "Xem thêm 8 phiên"

## MODIFIED Requirements

### Requirement: List sessions of a workspace (SRS-FR-007)
When the user chooses + on a workspace row, the system SHALL open the Session Chooser listing every Claude Code session that belongs to that workspace per RULE-02.

Traces: SRS-FR-007 ← BR-02 ← BO-02

The Session Chooser is a 440px modal dialog centred over a dimmed, blurred backdrop. It holds the workspace name and ×, the field "Tên phiên", the button "Mở", the label "Mở lại phiên cũ" and the session rows, the 4 newest first (SRS-FR-230); focus stays inside and sessions are re-read on every open.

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

### Requirement: Select all sessions (SRS-FR-075)
When the user chooses Select all, the system SHALL add every session listed in the Session Chooser to the Session Selection.

Traces: SRS-FR-075 ← BR-08 ← BO-02

Rows hidden behind "Xem thêm" count as listed; choosing "Chọn tất cả" shows them, so every ticked row is in sight before "Xoá đã chọn".

#### Scenario: Select all from one
- **GIVEN** the Session Chooser lists 5 sessions and 1 is ticked
- **WHEN** the user chooses "Chọn tất cả"
- **THEN** the Session Chooser shows "Xoá đã chọn (5)"

#### Scenario: Select all with hidden rows
- **GIVEN** the Session Chooser of `agent-deck` shows 4 of its 12 sessions and 1 is ticked
- **WHEN** the user chooses "Chọn tất cả"
- **THEN** it shows all 12 rows, each ticked, and "Xoá đã chọn (12)"
