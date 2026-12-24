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
- **THEN** the Settings Page opens and shows the default permission mode, Code Mode, the Claude Code version and Dọn file đính kèm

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

### Requirement: Clear Prompt Files (SRS-FR-179)
When the user chooses Dọn file đính kèm, the system SHALL delete every Prompt File older than 1 hour that no open pane uses and show the size freed.

Traces: SRS-FR-179 ← BR-16 ← BO-05

A Prompt File is used by the pane it was pasted or dropped into while that pane is open. A Prompt File stored before the app recorded its pane counts as used by no pane. The card shows how many files and how much space qualify before clearing.

#### Scenario: Clear old unused files
- **GIVEN** 30 Prompt Files, 25 of them older than 1 hour and used by no open pane, 84 MB together
- **WHEN** the user chooses Dọn file đính kèm
- **THEN** those 25 files are deleted and the card shows "Đã giải phóng 84 MB"

#### Scenario: Recent file kept
- **GIVEN** an image pasted into the Composer 10 minutes ago
- **WHEN** the user chooses Dọn file đính kèm
- **THEN** the image is kept

#### Scenario: File of an open pane kept
- **GIVEN** a file dropped 2 hours ago into a pane that is still open
- **WHEN** the user chooses Dọn file đính kèm
- **THEN** the file is kept

#### Scenario: Nothing to clear
- **GIVEN** no Prompt File qualifies
- **WHEN** the user opens the Settings Page
- **THEN** the card shows "Không có file cần dọn" and the Dọn button is disabled

### Requirement: Clear never touches other data (SRS-FR-180)
The system SHALL not delete anything other than Prompt Files when clearing.

Traces: SRS-FR-180 ← BR-16 ← BO-05

#### Scenario: Other data untouched
- **GIVEN** sessions in the Trash, session history and `~/.claude`
- **WHEN** the user chooses Dọn file đính kèm
- **THEN** only Prompt Files are deleted; the Trash, the session history and `~/.claude` are unchanged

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

