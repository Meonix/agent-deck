## MODIFIED Requirements

### Requirement: Approval Strip (SRS-FR-163)
While a session is `Needs Approval` for a tool permission, the system SHALL show in the Approval Strip of its pane the tool name, its command or file, and the buttons Cho phép and Từ chối.

Traces: SRS-FR-163 ← BR-13 ← BO-05

The strip sits above the Composer in Chat and follows `design.html` › `strip()`. It shows only while Claude Code's permission dialog is on the session's screen (design.md › Reading the dialog).

#### Scenario: Bash command
- **GIVEN** Claude Code asks permission to run `npm install`
- **WHEN** the pane shows Chat
- **THEN** the Approval Strip reads "Bash · npm install" with the buttons Cho phép and Từ chối

#### Scenario: File edit
- **GIVEN** Claude Code asks permission to edit `src/main.rs` in the workspace
- **WHEN** the pane shows Chat
- **THEN** the Approval Strip reads "Edit · src/main.rs"

#### Scenario: No strip without a request
- **GIVEN** a session that is `Done` or `Running` with no dialog on its screen
- **WHEN** the pane shows Chat
- **THEN** no Approval Strip is shown
