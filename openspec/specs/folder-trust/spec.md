# folder-trust Specification

## Purpose
TBD - created by archiving change add-trust-accept. Update Purpose after archive.
## Requirements
### Requirement: Accept folder trust (SRS-FR-197)
When Claude Code shows its folder trust prompt within 10 seconds after a session starts and the session's folder declares no hooks, permissions or MCP servers, the system SHALL accept it once.

Traces: SRS-FR-197 ← BR-04

The box is recognised on the pane's screen by its title ("Trust this folder?" since Claude Code 2.1.358, "Accessing workspace:" before), the footer "enter to confirm · esc to cancel" in either letter case, and between them the two choices "No, exit" directly over "Yes, I trust this folder". The system moves the selection to "Yes" with Down, at most three times, and sends Enter once while "Yes" is selected. A folder declares hooks, permissions or MCP servers when its `.claude/settings.json` or `.claude/settings.local.json` has a `hooks` or `permissions` key, or its `.mcp.json` has at least one server; a file that exists but cannot be read counts as declaring. A box the system does not answer shows as the Approval Strip "Tin cậy folder này?".

#### Scenario: New folder
- **GIVEN** a session opened in a folder Claude Code has not trusted, with no `.claude` settings and no `.mcp.json`
- **WHEN** the trust box shows 2 seconds after the start with "No, exit" selected
- **THEN** the system sends Down until "Yes, I trust this folder" is selected, then Enter once
- **AND** the session reaches "Sẵn sàng" with no key from the user

#### Scenario: Box after 10 seconds
- **GIVEN** a session in a folder that declares nothing
- **WHEN** the trust box first shows 11 seconds after the start
- **THEN** no key is sent and the Approval Strip "Tin cậy folder này?" shows

#### Scenario: Folder with hooks
- **GIVEN** a folder whose `.claude/settings.json` has a `hooks` key
- **WHEN** the trust box shows 2 seconds after the start
- **THEN** no key is sent and the Approval Strip "Tin cậy folder này?" shows

#### Scenario: Folder with permissions in the local settings
- **GIVEN** a folder whose `.claude/settings.local.json` has a `permissions` key
- **WHEN** the trust box shows
- **THEN** no key is sent

#### Scenario: Folder with an MCP server
- **GIVEN** a folder whose `.mcp.json` lists one server
- **WHEN** the trust box shows
- **THEN** no key is sent

#### Scenario: Settings that cannot be read
- **GIVEN** a folder whose `.claude/settings.json` is not valid JSON
- **WHEN** the trust box shows
- **THEN** no key is sent

#### Scenario: Settings without hooks or permissions
- **GIVEN** a folder whose `.claude/settings.json` has only a `model` key and whose `.mcp.json` lists no server
- **WHEN** the trust box shows 2 seconds after the start
- **THEN** the system accepts it once

#### Scenario: Box of Claude Code 2.1.358
- **GIVEN** a session in a folder that declares nothing
- **WHEN** the screen shows "Trust this folder?", the folder path, "❯ No, exit" over "  Yes, I trust this folder" and "enter to confirm · esc to cancel"
- **THEN** the system accepts it once

#### Scenario: Another box
- **GIVEN** a session in a folder that declares nothing
- **WHEN** a tool permission box shows within 10 seconds of the start
- **THEN** no key is sent

#### Scenario: Enter only once
- **GIVEN** the system has sent Enter to the trust box of a session
- **WHEN** a screen with the trust box shows again in that session
- **THEN** no further key is sent

