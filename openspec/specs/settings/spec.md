# settings Specification

## Purpose

The Settings Page: the permission mode and Code Mode that sessions opened afterwards run with, a button that updates Claude Code only when clicked, and clearing old Prompt Files no open pane uses — all without changing the user's own `~/.claude/settings.json`.
## Requirements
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

### Requirement: Default permission mode (SRS-FR-177)
When the user chooses default, auto or acceptEdits as the default permission mode, the system SHALL start every later new or resumed session with that mode and keep the choice across launches.

Traces: SRS-FR-177 ← BR-16 ← BO-05

Labels: Thủ công (default), Tự sửa file (acceptEdits), Auto (auto). The default is default (Thủ công), as in agent-deck-remote (CR-027).

#### Scenario: First launch uses default
- **GIVEN** the user has never chosen a mode and `~/.claude/settings.json` sets `permissions.defaultMode` to `auto`
- **WHEN** the user starts a new session
- **THEN** the session starts in default mode

#### Scenario: Choice kept across launches
- **WHEN** the user chooses Tự sửa file, quits the app, opens it again and starts a new session on `agent-deck`
- **THEN** the session starts in acceptEdits mode

#### Scenario: Resumed session uses the chosen mode
- **GIVEN** the default permission mode is Thủ công
- **WHEN** the user resumes an older session
- **THEN** the session resumes in default mode

#### Scenario: An open pane keeps its mode
- **GIVEN** a pane opened while the mode was Auto
- **WHEN** the user chooses Thủ công
- **THEN** that pane keeps running in auto mode

#### Scenario: Machine-wide settings untouched
- **WHEN** the user changes the mode and starts sessions
- **THEN** `~/.claude/settings.json` is byte-for-byte the same as before

### Requirement: Code Mode setting (SRS-FR-181)
When the user turns Code Mode on or off, the system SHALL start every later new or resumed session with Code Mode in that state and keep the choice across launches.

Traces: SRS-FR-181 ← BR-16 ← BO-05

Code Mode is on by default. It is passed when the session starts and never written to the machine-wide Claude Code settings. Off wins even when the machine-wide settings turn Code Mode on.

#### Scenario: Turn Code Mode off
- **GIVEN** `~/.claude/settings.json` sets `CLAUDE_CODE_EXPERIMENTAL_CODE_MODE` to `1`
- **WHEN** the user turns Code Mode off, quits the app, opens it again and starts a new session
- **THEN** the session runs without Code Mode
- **AND** `~/.claude/settings.json` is unchanged

#### Scenario: On by default
- **GIVEN** the user has never changed Code Mode
- **WHEN** the user starts a new session
- **THEN** the session runs with Code Mode on

#### Scenario: An open pane keeps its Code Mode
- **GIVEN** a pane opened while Code Mode was on
- **WHEN** the user turns Code Mode off
- **THEN** that pane keeps running with Code Mode on

### Requirement: Resume a Code Mode session with Code Mode off (SRS-FR-182)
If the user resumes a session that the system last ran with Code Mode on while Code Mode is off, then the system SHALL show "Bật Code Mode để mở lại" in the pane instead of starting the session.

Traces: SRS-FR-182 ← BR-16 ← BO-05

The system remembers which sessions it last ran with Code Mode on (Code Mode Sessions), across launches. A session started outside the app is not known; Claude Code reports it (SRS-FR-017).

#### Scenario: Blocked resume
- **GIVEN** the session "Sửa Composer" last ran in the app with Code Mode on
- **AND** Code Mode is now off
- **WHEN** the user resumes "Sửa Composer"
- **THEN** the pane shows "Bật Code Mode để mở lại"
- **AND** no Claude Code process starts for that session

#### Scenario: Session run without Code Mode resumes normally
- **GIVEN** the session last ran in the app with Code Mode off
- **AND** Code Mode is off
- **WHEN** the user resumes it
- **THEN** the session starts

#### Scenario: Code Mode turned back on
- **GIVEN** the session "Sửa Composer" last ran in the app with Code Mode on
- **AND** its resume was refused while Code Mode was off
- **WHEN** the user turns Code Mode on and resumes it
- **THEN** the session starts with Code Mode on

### Requirement: Claude Code version (SRS-FR-178)
The system SHALL show on the Settings Page the version of Claude Code in use, marked "đã ghim" when it is the tested version or "chưa test" otherwise.

Traces: SRS-FR-178 ← BR-16 ← BO-05

The version in use is the one SRS-FR-232 chose. When it cannot be read, the page shows why.

#### Scenario: Tested version
- **GIVEN** the sessions run the tested build 2.1.332
- **WHEN** the user opens the Settings Page
- **THEN** it shows "Claude Code 2.1.332 (đã ghim)"

#### Scenario: Untested version
- **GIVEN** there is no tested build and `claude` on PATH reports 2.1.340
- **WHEN** the user opens the Settings Page
- **THEN** it shows "Claude Code 2.1.340 (chưa test)"

#### Scenario: Version cannot be read
- **GIVEN** `claude` cannot be found
- **WHEN** the user opens the Settings Page
- **THEN** it shows "Không tìm thấy Claude Code" and no "đã ghim" or "chưa test"

### Requirement: No automatic update by the app (SRS-FR-186)
The system SHALL start every Claude Code process with its automatic update turned off.

Traces: SRS-FR-186 ← BR-16 ← BO-05

The app sets `DISABLE_AUTOUPDATER=1` in the environment of the processes it starts (sessions and the Home Terminal shell), and never writes Claude Code's machine-wide settings (SRS-NFR-006).

#### Scenario: Session process
- **WHEN** the app starts a session
- **THEN** the Claude Code process has `DISABLE_AUTOUPDATER=1` in its environment
- **AND** `~/.claude/settings.json` is unchanged

#### Scenario: Inherited value replaced
- **GIVEN** the app was started with `DISABLE_AUTOUPDATER=0`
- **WHEN** the app starts a session
- **THEN** the session's environment holds `DISABLE_AUTOUPDATER=1` once

### Requirement: Version differs from the checked version (SRS-FR-187)
While the Claude Code version in use differs from the tested version, the system SHALL show a warning with that version in the main window.

Traces: SRS-FR-187 ← BR-16 ← BO-05

The tested version is 2.1.332. The warning only informs; it blocks no session.

#### Scenario: Version differs
- **GIVEN** the version in use is 2.1.340
- **WHEN** the main window opens
- **THEN** it shows "Claude Code 2.1.340 chưa test"

#### Scenario: Version matches
- **GIVEN** the version in use is 2.1.332
- **WHEN** the main window opens
- **THEN** no "chưa test" warning shows

### Requirement: Edit Quick Prompts (SRS-FR-208)
When the user saves Quick Prompts in Settings, the system SHALL keep up to 20 of them across launches.

Traces: SRS-FR-208 ← BR-12 ← BO-05

The Settings Page has a Lệnh nhanh group: a field with Thêm, and each saved prompt with Sửa and Xoá. Thêm adds the field's text at the end and is disabled while the field is blank or 20 prompts are saved. Sửa edits a prompt in place, with Lưu and Huỷ. Each change is saved at once; the list on screen and the chips change only after the save succeeded, and a failed save says that saving failed and keeps the typed text. A blank prompt is never saved.

#### Scenario: Kept across launches
- **GIVEN** the user added "Chạy test" in Lệnh nhanh
- **WHEN** the app is relaunched
- **THEN** Lệnh nhanh lists "Chạy test" and Chat shows its chip

#### Scenario: At most 20
- **GIVEN** 20 Quick Prompts are saved
- **WHEN** the user types a 21st in the field
- **THEN** Thêm is disabled

#### Scenario: Edit and remove
- **GIVEN** the Quick Prompts "a" and "b"
- **WHEN** the user changes "a" to "c" with Sửa and Lưu, then presses Xoá on "b"
- **THEN** Lệnh nhanh lists only "c", also after a relaunch

#### Scenario: Save fails
- **GIVEN** the settings file cannot be written
- **WHEN** the user presses Thêm with "Chạy test"
- **THEN** Lệnh nhanh shows that saving failed, the list is unchanged and the field still holds "Chạy test"

#### Scenario: Old settings file
- **GIVEN** a `settings.json` written before Quick Prompts existed
- **WHEN** the app reads it
- **THEN** the Quick Prompts are empty and the other settings are kept

### Requirement: Use the tested Claude Code (SRS-FR-232)
When the app starts, the system SHALL run sessions with the installed Claude Code build of the tested version if it exists, else with the claude command on PATH.

Traces: SRS-FR-232 ← BR-16 ← BO-05

The tested build is `<home>/.local/share/claude/versions/<tested version>`, the file Claude Code's native installer keeps per version (A-19).

#### Scenario: Tested build wins over PATH
- **GIVEN** `~/.local/share/claude/versions/2.1.332` exists and `claude` on PATH is 2.1.340
- **WHEN** the user starts a session
- **THEN** the session runs `~/.local/share/claude/versions/2.1.332`

#### Scenario: No tested build
- **GIVEN** `~/.local/share/claude/versions/` holds only 2.1.356
- **WHEN** the user starts a session
- **THEN** the session runs `claude` found on PATH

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

