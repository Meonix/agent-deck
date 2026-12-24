## MODIFIED Requirements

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

## REMOVED Requirements

### Requirement: Latest Claude Code version (SRS-FR-183)
**Reason**: Deleted (CR-027): the app runs the tested build and never updates it, so the latest release is not shown.
**Migration**: None; the Settings Page shows only the version in use (SRS-FR-178).

### Requirement: Update Claude Code (SRS-FR-184)
**Reason**: Deleted (CR-027): Update ngay is removed; the app runs the tested build (SRS-FR-232).
**Migration**: The user updates Claude Code outside the app if they want to; the main window then warns about the untested version (SRS-FR-187).

### Requirement: Update failure (SRS-FR-185)
**Reason**: Deleted (CR-027) with Update ngay.
**Migration**: None.

## ADDED Requirements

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
