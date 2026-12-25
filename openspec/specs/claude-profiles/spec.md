# claude-profiles Specification

## Purpose
TBD - created by archiving change add-claude-profiles. Update Purpose after archive.
## Requirements
### Requirement: Profile list (SRS-FR-234)
The system SHALL list the built-in profile Mặc định and each added profile with whether it is ready.

Traces: SRS-FR-234 ← BR-17 ← BO-06

Mặc định uses `~/.claude`; an added profile uses `~/.claude-profiles/<id>` with ids `p2`, `p3`… and is named by its id. The Account Card at the foot of the Sidebar, above Terminal and Cài đặt, shows the active profile; choosing it opens the dialog "Tài khoản Claude" with the list. The active profile carries the chip "Đang dùng". Mặc định is always ready.

#### Scenario: Only the built-in profile
- **GIVEN** no profile was ever added
- **WHEN** the user chooses the Account Card
- **THEN** the dialog "Tài khoản Claude" lists one row "Mặc định · sẵn sàng" with the chip "Đang dùng"
- **AND** the Account Card shows "Mặc định · sẵn sàng"

#### Scenario: An added profile not logged in yet
- **GIVEN** the user added p2 and has not logged in on it
- **WHEN** the dialog lists the profiles
- **THEN** it shows "Mặc định · sẵn sàng" and "p2 · chưa đăng nhập"

#### Scenario: Unreadable profile file
- **GIVEN** `profiles.json` in the app data folder is not valid
- **WHEN** the application starts
- **THEN** the list holds only Mặc định, which is active, and one warning is logged

### Requirement: Add a profile (SRS-FR-235)
When the user adds a profile, the system SHALL create its config folder and open a terminal with that profile selected for the user to log in.

Traces: SRS-FR-235 ← BR-17 ← BO-06

The terminal is the Home Terminal: it is shown and runs Claude Code with `CLAUDE_CONFIG_DIR` of the new profile and without ANTHROPIC_API_KEY, ANTHROPIC_AUTH_TOKEN and CLAUDE_CODE_OAUTH_TOKEN, in a child process, so the shell itself keeps its environment. A profile that is not ready has the button "Đăng nhập", which does the same again. An id is never given twice, even when its folder already exists.

#### Scenario: Add p2
- **GIVEN** only Mặc định exists
- **WHEN** the user chooses "Thêm profile"
- **THEN** the folder `~/.claude-profiles/p2` exists
- **AND** the Home Terminal is shown and runs Claude Code with `CLAUDE_CONFIG_DIR` of p2, where the user types `/login`
- **AND** the list shows "p2 · chưa đăng nhập"

#### Scenario: A leftover folder is skipped
- **GIVEN** `~/.claude-profiles/p2` exists but no profile is listed
- **WHEN** the user chooses "Thêm profile"
- **THEN** the new profile is p3 and the folder p2 is left as it is

#### Scenario: The folder cannot be made
- **GIVEN** `~/.claude-profiles` cannot be written
- **WHEN** the user chooses "Thêm profile"
- **THEN** no profile is added and the dialog shows "Không tạo được profile" with the reason

### Requirement: Profile readiness (SRS-FR-236)
The system SHALL mark a profile ready only when Claude Code reports it logged in and onboarded.

Traces: SRS-FR-236 ← BR-17 ← BO-06

Logged in: `claude auth status` run with the profile's `CLAUDE_CONFIG_DIR`, without the three token variables, prints JSON with `"loggedIn": true` within 10 seconds. Onboarded: the profile's `.claude.json` has `"hasCompletedOnboarding": true`; no other field of it is read. A profile that is not ready is checked again each time the list is read, and every 5 seconds while the dialog is open; a ready profile stays ready.

#### Scenario: Logged in and onboarded
- **GIVEN** the user finished `/login` and the first screens in the terminal of p2
- **WHEN** the dialog reads the list
- **THEN** it shows "p2 · sẵn sàng" with the button "Dùng"

#### Scenario: Folder made but no login
- **GIVEN** p2 was added and `claude auth status` reports `"loggedIn": false`
- **WHEN** the dialog reads the list
- **THEN** it shows "p2 · chưa đăng nhập" without "Dùng"

#### Scenario: Logged in but not onboarded
- **GIVEN** `claude auth status` for p2 reports `"loggedIn": true` and p2's `.claude.json` has no `hasCompletedOnboarding`
- **WHEN** the dialog reads the list
- **THEN** it shows "p2 · chưa đăng nhập"

#### Scenario: Claude Code cannot run
- **GIVEN** `claude auth status` cannot start, prints no JSON or runs over 10 seconds
- **WHEN** the dialog reads the list
- **THEN** p2 shows "chưa đăng nhập"

### Requirement: Active profile (SRS-FR-237)
When the user chooses a ready profile, the system SHALL start every new session and every background claude run with that profile.

Traces: SRS-FR-237 ← BR-17 ← BO-06

For an added profile the process gets `CLAUDE_CONFIG_DIR` of its folder and none of ANTHROPIC_API_KEY, ANTHROPIC_AUTH_TOKEN, CLAUDE_CODE_OAUTH_TOKEN; for Mặc định the environment stays as before. The choice is kept across launches. The system never switches the profile by itself and never suggests a switch.

#### Scenario: Choose p2
- **GIVEN** p2 is ready and Mặc định is active
- **WHEN** the user chooses "Dùng" on p2 and then opens a new session
- **THEN** the session's Claude Code process has `CLAUDE_CONFIG_DIR` of p2 and none of the three token variables
- **AND** p2 carries the chip "Đang dùng" and the Account Card shows "p2 · sẵn sàng"

#### Scenario: The app was started with a token
- **GIVEN** the application was started with ANTHROPIC_API_KEY set and p2 is active
- **WHEN** a new session starts
- **THEN** its process has no ANTHROPIC_API_KEY

#### Scenario: Back to Mặc định
- **GIVEN** p2 is active
- **WHEN** the user chooses "Dùng" on Mặc định and opens a new session
- **THEN** the session runs with the environment the application gives sessions without a profile

#### Scenario: Kept across launches
- **GIVEN** p2 is active
- **WHEN** the user quits and starts the application again
- **THEN** the Account Card shows "p2 · sẵn sàng"

#### Scenario: A profile that is not ready cannot be chosen
- **GIVEN** p3 is not ready
- **WHEN** the window asks to make p3 active
- **THEN** the active profile does not change

### Requirement: Session stays on its profile (SRS-FR-238)
The system SHALL keep a running session on the profile it started with until it ends.

Traces: SRS-FR-238 ← BR-17 ← BO-06

The Session Book remembers each session's profile; a book entry without one is Mặc định. Chat, the Stopped Card and the Session Book read the transcript from the projects folder of the session's own profile.

#### Scenario: Switch while a session runs
- **GIVEN** "Sửa login" runs on Mặc định
- **WHEN** the user chooses "Dùng" on p2
- **THEN** "Sửa login" keeps running with its environment and its Chat keeps showing new replies

#### Scenario: Relaunch after a switch
- **GIVEN** "Sửa login" was started on Mặc định and p2 became active afterwards
- **WHEN** the user quits and starts the application again
- **THEN** the Session Book still holds "Sửa login" with the profile Mặc định

### Requirement: Share the owner setup (SRS-FR-239)
Before starting a session on an added profile, the system SHALL link the skills, settings.json and plugin lists of ~/.claude into that profile's folder.

Traces: SRS-FR-239 ← BR-17 ← BO-06

Shared: each skill in `~/.claude/skills` except hidden ones, `synced` and `.trash`; `settings.json`; `plugins/installed_plugins.json` and `plugins/known_marketplaces.json`. macOS links each with a symlink; Windows links a folder with a junction and copies a json file. Login files and `.claude.json` are not touched. A file of the profile that is not a link and not the last copy the app made is moved aside as `<name>.before-share-<seconds>` before it is replaced. Nothing is written outside the profile's folder, and a profile folder that lies inside `~/.claude` or holds it shares nothing. The share also runs when the profile is added; a failure there is only logged.

#### Scenario: A new skill is visible
- **GIVEN** p2 is active and the user added the skill folder `~/.claude/skills/review`
- **WHEN** a session starts on p2
- **THEN** `p2/skills/review` leads to `~/.claude/skills/review`

#### Scenario: Settings follow the owner
- **GIVEN** `~/.claude/settings.json` changed since the last session on p2
- **WHEN** a session starts on p2
- **THEN** p2's `settings.json` has the content of `~/.claude/settings.json`

#### Scenario: The profile's own file is kept aside
- **GIVEN** p2's `settings.json` was changed inside p2 since the app last copied it
- **WHEN** a session starts on p2
- **THEN** that file is kept as `settings.json.before-share-<seconds>` and `settings.json` has the owner's content

#### Scenario: Login files untouched
- **GIVEN** p2 holds `.credentials.json` and `.claude.json`
- **WHEN** a session starts on p2
- **THEN** both files are byte for byte unchanged

#### Scenario: A removed skill goes away
- **GIVEN** `p2/skills/old` leads to `~/.claude/skills/old` and the user deleted `~/.claude/skills/old`
- **WHEN** a session starts on p2
- **THEN** `p2/skills/old` no longer exists

#### Scenario: Sharing fails
- **GIVEN** a link into p2 cannot be made
- **WHEN** the user opens a session while p2 is active
- **THEN** no session starts and the window shows "Không mở được phiên trên p2: chưa link được cấu hình" with the reason

### Requirement: No login token access (SRS-NFR-015)
The system SHALL not read, store or send any Claude login token.

Traces: SRS-NFR-015 ← BR-17 ← BO-06

#### Scenario: Inspection
- **GIVEN** the source of the application and its data files
- **WHEN** they are searched for `.credentials.json`, the Keychain entry "Claude Code-credentials" and token values
- **THEN** no code reads, keeps or sends any of them; login is known only from `claude auth status`

