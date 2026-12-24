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

Labels: Thủ công (default), Tự sửa file (acceptEdits), Auto (auto). The default is auto.

#### Scenario: First launch uses auto
- **GIVEN** the user has never chosen a mode and `~/.claude/settings.json` sets `permissions.defaultMode` to `default`
- **WHEN** the user starts a new session
- **THEN** the session starts in auto mode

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
The system SHALL show the version of Claude Code in use on the Settings Page.

Traces: SRS-FR-178 ← BR-16 ← BO-05

#### Scenario: Version in use
- **GIVEN** the Claude Code the app launches reports `2.1.332 (Claude Code)`
- **WHEN** the user opens the Settings Page
- **THEN** it shows "Đang dùng 2.1.332"

### Requirement: Latest Claude Code version (SRS-FR-183)
The system SHALL show the latest released version of Claude Code next to the version in use on the Settings Page.

Traces: SRS-FR-183 ← BR-16 ← BO-05

The latest version is the latest release channel of Claude Code. While it is being read the card says so; if it cannot be read the card shows "Không lấy được bản mới nhất" and Update ngay stays available.

#### Scenario: Latest is newer
- **GIVEN** the version in use is 2.1.332 and the latest release is 2.1.340
- **WHEN** the user opens the Settings Page
- **THEN** it shows "Đang dùng 2.1.332 · Mới nhất 2.1.340"

#### Scenario: Latest cannot be read
- **GIVEN** the machine is offline
- **WHEN** the user opens the Settings Page
- **THEN** it shows "Đang dùng 2.1.332" and "Không lấy được bản mới nhất"

### Requirement: Update Claude Code (SRS-FR-184)
When the user chooses Update ngay, the system SHALL update Claude Code to the latest released version and show the version in use afterwards.

Traces: SRS-FR-184 ← BR-16 ← BO-05

While the update runs, the button is locked. Open panes keep running the old version; sessions opened afterwards use the new one.

#### Scenario: Update to a newer version
- **GIVEN** the version in use is 2.1.332 and the latest is 2.1.340
- **WHEN** the user chooses Update ngay and the update finishes
- **THEN** the card shows "Đang dùng 2.1.340"

#### Scenario: Already the latest
- **GIVEN** the version in use is the latest
- **WHEN** the user chooses Update ngay
- **THEN** the card shows "Đã là bản mới nhất" and the version is unchanged

### Requirement: Update failure (SRS-FR-185)
If updating Claude Code fails, then the system SHALL show the reason on the Settings Page and leave the version in use unchanged.

Traces: SRS-FR-185 ← BR-16 ← BO-05

The system does not retry by itself.

#### Scenario: Offline update
- **GIVEN** the machine is offline and the version in use is 2.1.332
- **WHEN** the user chooses Update ngay
- **THEN** the card shows the reason the update failed
- **AND** it still shows "Đang dùng 2.1.332"
- **AND** no second update attempt starts until the user chooses Update ngay again

### Requirement: No automatic update by the app (SRS-FR-186)
The system SHALL not update Claude Code unless the user chooses Update ngay.

Traces: SRS-FR-186 ← BR-16 ← BO-05

#### Scenario: Newer version available at launch
- **GIVEN** a newer Claude Code version is released
- **WHEN** the user opens the app and the Settings Page
- **THEN** the app does not run an update and only shows "Mới nhất <version>"

### Requirement: Version differs from the checked version (SRS-FR-187)
While the Claude Code version in use differs from the version the screen patterns were checked on, the system SHALL show "Khác bản đã kiểm <version>" on the Settings Page.

Traces: SRS-FR-187 ← BR-16 ← BO-05

The checked version is 2.1.332. The chip only informs; it blocks neither sessions nor Update ngay.

#### Scenario: Version differs
- **GIVEN** the version in use is 2.1.340
- **WHEN** the user opens the Settings Page
- **THEN** it shows "Khác bản đã kiểm 2.1.332"

#### Scenario: Version matches
- **GIVEN** the version in use is 2.1.332
- **WHEN** the user opens the Settings Page
- **THEN** no "Khác bản đã kiểm" chip shows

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

