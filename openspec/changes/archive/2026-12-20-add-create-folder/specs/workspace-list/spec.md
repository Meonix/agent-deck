## MODIFIED Requirements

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

## ADDED Requirements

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
