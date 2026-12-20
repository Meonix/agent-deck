# workspace-list Specification

## Purpose
TBD - created by archiving change add-workspace-list. Update Purpose after archive.
## Requirements
### Requirement: Add workspace (SRS-FR-001)
When the user selects a folder in the folder picker, the system SHALL add that folder to the Workspace List.

Traces: SRS-FR-001 ← BR-01 ← BO-02

#### Scenario: Folder chosen in the picker is added
- **WHEN** the user opens the folder picker and chooses `/Users/mionix/Project/mokairo`
- **THEN** the Workspace List contains a new entry named `mokairo` for that path

#### Scenario: Picker cancelled
- **WHEN** the user opens the folder picker and presses Cancel
- **THEN** the Workspace List is unchanged

### Requirement: Persist workspace list (SRS-FR-002)
The system SHALL keep the Workspace List across application restarts.

Traces: SRS-FR-002 ← BR-01 ← BO-02

#### Scenario: List survives a restart in the same order
- **GIVEN** the Workspace List contains `mokairo` then `agent-deck`
- **WHEN** the user quits the application and opens it again
- **THEN** the Workspace List contains `mokairo` then `agent-deck`, in that order

### Requirement: Reject duplicate workspace (SRS-FR-003)
If the user adds a folder that is already in the Workspace List, then the system SHALL select the existing entry without adding a second entry.

Traces: SRS-FR-003 ← BR-01 ← BO-02

#### Scenario: Adding the same folder twice
- **GIVEN** the Workspace List already contains `/Users/mionix/Project/mokairo`
- **WHEN** the user adds `/Users/mionix/Project/mokairo` again
- **THEN** the Workspace List still has exactly one entry for that path
- **AND** that entry is the selected workspace

### Requirement: Remove workspace (SRS-FR-004)
When the user chooses Bỏ folder in the Folder Menu of a workspace, the system SHALL delete that workspace from the Workspace List without deleting any Claude Code session history of its folder.

Traces: SRS-FR-004 ← BR-01 ← BO-02

#### Scenario: Removing a workspace keeps the folder and its history
- **GIVEN** the Workspace List contains `mokairo` and the folder `mokairo` has Claude Code session history on disk
- **WHEN** the user chooses Bỏ folder in the Folder Menu of `mokairo`
- **THEN** `mokairo` is no longer in the Folder Tree
- **AND** the folder and every Claude Code session history file of it are unchanged on disk

#### Scenario: Adding the folder again finds its sessions
- **GIVEN** `mokairo` has 12 sessions and the user removed it with Bỏ folder
- **WHEN** the user adds `mokairo` again with "Thêm folder" and selects it
- **THEN** its 12 sessions are listed again

### Requirement: Mark missing workspace (SRS-FR-005)
If the folder of a workspace no longer exists, then the system SHALL mark that workspace as `Missing` in the Workspace List.

Traces: SRS-FR-005 ← BR-01 ← BO-02

#### Scenario: Folder renamed outside the app
- **GIVEN** the Workspace List contains `mokairo`
- **WHEN** the folder `mokairo` is renamed to `mokairo-old` outside the app and the app is opened
- **THEN** the entry `mokairo` shows the label `Missing`

### Requirement: Reject removing a workspace with open panes (SRS-FR-006)
If the user removes a workspace that has an open pane, then the system SHALL reject the removal and show the message "Close the open sessions of this folder first".

Traces: SRS-FR-006 ← BR-01 ← BO-02

#### Scenario: Workspace still has open panes
- **GIVEN** the workspace `mokairo` has 2 open panes
- **WHEN** the user chooses Remove on `mokairo`
- **THEN** `mokairo` stays in the Workspace List
- **AND** the message "Close the open sessions of this folder first" is shown

#### Scenario: Pane on a Stopped Card
- **GIVEN** the only pane of `mokairo` shows a Stopped Card, also after a relaunch
- **WHEN** the user chooses Remove on `mokairo`
- **THEN** `mokairo` stays in the Workspace List and the same message is shown

### Requirement: Add Folder after the Folder Tree
The system SHALL show "Thêm folder" as a row right after the last group of the Folder Tree, and SHALL put it after every row of the Folder Tree in the keyboard tab order.

Traces: SRS-FR-001 ← BR-01 ← BO-02

#### Scenario: After the stash group
- **GIVEN** `agent-deck` has an open session, `mokairo` has none, and one session is stashed
- **WHEN** the Folder Tree is shown
- **THEN** the rows read `agent-deck` with its Session Row, "Folder khác (1)", "Để dành (1)" with its row, then "Thêm folder"

#### Scenario: Scrolls with the tree
- **GIVEN** the Folder Tree is taller than the Sidebar
- **WHEN** the user scrolls the Sidebar to the top
- **THEN** "Thêm folder" is scrolled out of view with the end of the tree
- **AND** scrolling to the bottom shows it right after the last group

#### Scenario: Last in tab order
- **GIVEN** the Workspace List contains `alpha` and there are no open or stashed sessions
- **WHEN** the user tabs past the "Folder khác (1)" group
- **THEN** "Thêm folder" has focus

### Requirement: Other Folders (SRS-FR-141)
While a workspace has no session open in a pane, the system SHALL list it in the group "Folder khác (<n>)" at the end of the Folder Tree, collapsed by default unless no workspace has a session open in a pane.

Traces: SRS-FR-141 ← BR-01 ← BO-02

#### Scenario: Idle workspaces folded away
- **GIVEN** the Workspace List contains `agent-deck`, `mokairo` and `notes`, and only `agent-deck` has a pane open
- **WHEN** the Folder Tree is shown
- **THEN** it has the row `agent-deck` with its Session Row, then the collapsed group "Folder khác (2)"
- **AND** opening that group shows `mokairo` and `notes`

#### Scenario: Opening a session takes the workspace out of the group
- **GIVEN** the Folder Tree shows "Folder khác (2)" holding `mokairo` and `notes`
- **WHEN** the user opens a session of `mokairo` in a pane
- **THEN** `mokairo` is a workspace row of its own with its Session Row
- **AND** the group reads "Folder khác (1)"

#### Scenario: Nothing open, the group starts open (CR-017)
- **GIVEN** the Workspace List contains three workspaces and no pane is open
- **WHEN** the Folder Tree is shown
- **THEN** "Folder khác (3)" is expanded and shows all three workspaces

#### Scenario: The user's fold is kept while nothing is open
- **GIVEN** no pane is open and the user collapsed "Folder khác (3)"
- **WHEN** the Folder Tree re-renders without any pane opening
- **THEN** the group stays collapsed

#### Scenario: Closing the last pane opens the group again
- **GIVEN** `agent-deck` has the only open pane and "Folder khác (2)" is collapsed
- **WHEN** that pane closes
- **THEN** "Folder khác (3)" is expanded

#### Scenario: Above the stash group
- **GIVEN** `notes` has no open pane and one session is stashed
- **WHEN** the Folder Tree is shown
- **THEN** "Folder khác (1)" comes before "Để dành (1)"

### Requirement: Folder Menu (SRS-FR-143)
When the user chooses ⋯ on a workspace row, the system SHALL show the Folder Menu with Tạo folder con, Chép đường dẫn and Bỏ folder.

Traces: SRS-FR-143 ← BR-01 ← BO-02

#### Scenario: Menu of a workspace with open sessions
- **GIVEN** `mokairo` has a pane open
- **WHEN** the user chooses ⋯ on the row `mokairo`
- **THEN** the Folder Menu shows the three items Tạo folder con, Chép đường dẫn and Bỏ folder
- **AND** it has no item Xem file

#### Scenario: Menu of a workspace in Folder khác
- **GIVEN** the group "Folder khác (1)" is open and holds `notes`
- **WHEN** the user chooses ⋯ on the row `notes`
- **THEN** the Folder Menu shows Tạo folder con, Chép đường dẫn and Bỏ folder for `notes`

#### Scenario: Bỏ folder on a workspace with open panes
- **GIVEN** `mokairo` has 2 open panes
- **WHEN** the user chooses Bỏ folder in its Folder Menu
- **THEN** `mokairo` stays in the Folder Tree
- **AND** the message "Đóng các phiên đang mở của folder này trước" is shown (SRS-FR-006)

### Requirement: Copy workspace path (SRS-FR-144)
When the user chooses Chép đường dẫn in the Folder Menu, the system SHALL copy the absolute path of that workspace folder to the clipboard.

Traces: SRS-FR-144 ← BR-01 ← BO-02

#### Scenario: Paste the copied path
- **GIVEN** the workspace `mokairo` is the folder `/Users/mionix/Project/mokairo`
- **WHEN** the user chooses Chép đường dẫn in its Folder Menu and pastes into a terminal
- **THEN** the pasted text is `/Users/mionix/Project/mokairo`

#### Scenario: Copying does not change the tree
- **GIVEN** `mokairo` is in the Folder Tree
- **WHEN** the user chooses Chép đường dẫn in its Folder Menu
- **THEN** the menu closes and `mokairo` and its Session Rows are unchanged

### Requirement: Create a folder (SRS-FR-228)
When the user chooses Tạo folder and enters a valid name, the system SHALL create that folder in the chosen parent folder and add it as a workspace.

Traces: SRS-FR-228 ← BR-01 ← BO-02

Tạo folder con in the Folder Menu opens the dialog "Tạo folder trong <workspace>" with the field "Tên folder", focused, and the buttons Huỷ and Tạo; the parent is that workspace's folder. Tạo or Enter submits. Huỷ, Esc or a click outside closes the dialog and focus returns to ⋯. The new workspace is selected and "Folder khác" opens so its row is in sight.

#### Scenario: Create demo in Project
- **GIVEN** the workspace `Project` at `D:\Project` and no folder `D:\Project\demo`
- **WHEN** the user chooses Tạo folder con on `Project`, types "demo" and chooses Tạo
- **THEN** the folder `D:\Project\demo` exists
- **AND** the row `demo` is in the Folder Tree, selected, and the dialog is closed

#### Scenario: Cancel creates nothing
- **GIVEN** the dialog "Tạo folder trong Project" with "demo" typed
- **WHEN** the user presses Esc
- **THEN** the dialog closes, no folder is created and focus is on ⋯ of `Project`

#### Scenario: The disk refuses
- **GIVEN** the workspace `Project` whose folder cannot be written
- **WHEN** the user creates "demo" in it
- **THEN** the dialog stays open and shows "Không tạo được folder" with the system's reason
- **AND** the workspace list is unchanged

### Requirement: Reject a bad folder name (SRS-FR-229)
If a new folder name is empty, already exists, contains / \ : * ? " < > |, ends with a dot or a space, or is a reserved Windows name, then the system SHALL refuse it and say why.

Traces: SRS-FR-229 ← BR-01 ← BO-02

The reason shows under the field and the dialog stays open with the name kept. Reserved names are CON, PRN, AUX, NUL, COM1 to COM9 and LPT1 to LPT9 in any letter case, alone or before a dot ("con.txt"). The rule is the same on every operating system. Reasons: "Nhập tên folder", "Đã có folder tên này", "Tên không được chứa / \ : * ? " < > |", "Tên không được kết thúc bằng dấu chấm hay khoảng trắng", "Tên này Windows dành riêng".

#### Scenario: Reserved name
- **WHEN** the user creates a folder named "CON"
- **THEN** no folder is created and the dialog says "Tên này Windows dành riêng"

#### Scenario: Forbidden character
- **WHEN** the user creates a folder named "a:b"
- **THEN** no folder is created and the dialog says "Tên không được chứa / \ : * ? " < > |"

#### Scenario: Trailing dot
- **WHEN** the user creates a folder named "x."
- **THEN** no folder is created and the dialog says "Tên không được kết thúc bằng dấu chấm hay khoảng trắng"

#### Scenario: Name already there
- **GIVEN** `D:\Project` already holds a folder or a file named "demo"
- **WHEN** the user creates "demo" in `Project`
- **THEN** nothing on disk changes and the dialog says "Đã có folder tên này"

#### Scenario: Empty name
- **WHEN** the user chooses Tạo with the field empty
- **THEN** no folder is created and the dialog says "Nhập tên folder"

