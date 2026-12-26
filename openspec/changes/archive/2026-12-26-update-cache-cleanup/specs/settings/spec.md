## RENAMED Requirements

- FROM: `### Requirement: Clear Prompt Files (SRS-FR-179)`
- TO: `### Requirement: Show cleanup groups (SRS-FR-179)`
- FROM: `### Requirement: Clear never touches other data (SRS-FR-180)`
- TO: `### Requirement: Delete chosen cleanup groups (SRS-FR-180)`

## MODIFIED Requirements

### Requirement: Settings button (SRS-FR-145)
The system SHALL show a Settings button at the bottom of the Sidebar that opens the Settings Page.

Traces: SRS-FR-145 ← BR-16 ← BO-05

The Settings Page is a dialog over the window; Esc or × closes it. A change takes effect as soon as it is chosen; there is no Save button.

#### Scenario: Open the Settings Page
- **WHEN** the user presses Cài đặt at the bottom of the Sidebar
- **THEN** the Settings Page opens and shows the default permission mode, Code Mode, the Claude Code version and Dọn bộ nhớ

#### Scenario: Close with Esc
- **GIVEN** the Settings Page is open
- **WHEN** the user presses Esc
- **THEN** the Settings Page closes and the panes are as before

### Requirement: Show cleanup groups (SRS-FR-179)
When the user chooses Dọn bộ nhớ, the system SHALL show the size of each cleanup group before deleting anything.

Traces: SRS-FR-179 ← BR-16 ← BO-05

The groups: File đính kèm (Prompt Files), Thư mục tạm (Claude Code's temp folder), Shell snapshot, Todo, Lịch sử file, and Thùng rác on macOS only (SRS-FR-233). Each shows how many entries and how much space a clear would delete now, by the rules of SRS-FR-180.

#### Scenario: Sizes before deleting
- **GIVEN** 120 MB of Prompt Files and 40 MB of Claude Code temp folders that may go
- **WHEN** the user chooses Dọn bộ nhớ
- **THEN** the dialog lists "File đính kèm" with 120 MB and "Thư mục tạm" with 40 MB, and every other group with its size

#### Scenario: Opening deletes nothing
- **WHEN** the user opens Dọn bộ nhớ and closes it with Huỷ
- **THEN** no file is deleted

### Requirement: Delete chosen cleanup groups (SRS-FR-180)
When the user confirms Xoá vĩnh viễn, the system SHALL delete the chosen cleanup groups except files a session in the Session Book may still use, and show the space freed.

Traces: SRS-FR-180 ← BR-16 ← BO-05

Every group is checked when the dialog opens. Kept: a Prompt File younger than 1 hour or used by an open pane; Claude Code data younger than 24 hours (A-15), and its temp folder of a conversation in the Session Book; a shell snapshot newer than the app's launch; the todos and file history of a conversation in the Session Book or with a transcript in a profile's `projects`. Shell snapshots, todos and file history are cleared in the config folder of every ready profile. A link is deleted as a link and never followed; a folder that is a link is not walked. An entry that cannot be deleted is counted and the rest still go. Nothing outside these groups is deleted.

#### Scenario: Only the chosen groups
- **GIVEN** the dialog lists File đính kèm 120 MB and Thư mục tạm 40 MB
- **WHEN** the user keeps those two checked, unchecks the others and confirms Xoá vĩnh viễn
- **THEN** only those groups are deleted and the Settings Page shows "Đã giải phóng 160 MB"

#### Scenario: File of an open pane kept
- **GIVEN** a Prompt File dropped 2 hours ago into a pane that is still open
- **WHEN** the user clears File đính kèm
- **THEN** the file is kept

#### Scenario: Recent Claude Code data kept
- **GIVEN** a Claude Code temp folder written 2 hours ago
- **WHEN** the user clears Thư mục tạm
- **THEN** the folder is kept

#### Scenario: Data of a Session Book conversation kept
- **GIVEN** a 3-day-old temp folder and a todo of the conversation of a session in the Session Book
- **WHEN** the user clears Thư mục tạm and Todo
- **THEN** both are kept

#### Scenario: A link is not followed
- **GIVEN** a link in Claude Code's temp folder that points to a folder outside it
- **WHEN** the user clears Thư mục tạm
- **THEN** the link is removed and the folder it pointed to is unchanged

#### Scenario: An entry that cannot be deleted
- **GIVEN** one old temp folder cannot be deleted
- **WHEN** the user clears Thư mục tạm
- **THEN** the other entries are deleted and the Settings Page shows "Không xoá được 1 mục" after the space freed

#### Scenario: Nothing to clear
- **GIVEN** every group is empty
- **WHEN** the user opens Dọn bộ nhớ
- **THEN** Xoá vĩnh viễn is disabled

## ADDED Requirements

### Requirement: No Trash group on Windows (SRS-FR-233)
Where the app runs on Windows, the system SHALL not offer the Thùng rác group in Dọn bộ nhớ.

Traces: SRS-FR-233 ← BR-16 ← BO-05

Windows empties a whole drive's Recycle Bin at once; it cannot delete single items.

#### Scenario: Windows has five groups
- **GIVEN** the app runs on Windows
- **WHEN** the user opens Dọn bộ nhớ
- **THEN** the dialog lists 5 groups and no Thùng rác

#### Scenario: macOS has six groups
- **GIVEN** the app runs on macOS
- **WHEN** the user opens Dọn bộ nhớ
- **THEN** the dialog lists 6 groups, Thùng rác first
