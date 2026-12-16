## RENAMED Requirements

- FROM: `### Requirement: Activity Bar while Idle (SRS-FR-189)`
- TO: `### Requirement: Activity Bar while Background (SRS-FR-189)`

## MODIFIED Requirements

### Requirement: Activity Bar (SRS-FR-152)
While a session is `Running`, the system SHALL show in the Activity Bar the tool currently running, the share of context used and the number of background shells, subagents, monitors and workflows.

Traces: SRS-FR-152 ← BR-11 ← BO-05

The strip at the bottom of the Chat view, laid out as `design.html` › `activity()`. A part not known yet or with a count of 0 is left out. Counting rules are in design.md › Activity state.

#### Scenario: Everything known
- **GIVEN** a pane shows Chat and its session is `Running`
- **AND** Claude Code is running Bash `npm test`, has used 42% of its context, has 1 background shell, 2 subagents, 1 monitor and 1 workflow running
- **WHEN** the user looks at the Activity Bar
- **THEN** it reads "Bash npm test · 42% context · 1 shell · 2 subagent · 1 monitor · 1 workflow"

#### Scenario: Zero counts are left out
- **GIVEN** a `Running` session running Read `src/login.ts` with 12% context used and no background shell or subagent
- **WHEN** the user looks at the Activity Bar
- **THEN** it reads "Read src/login.ts · 12% context"

#### Scenario: Context share not reported yet
- **GIVEN** a `Running` session running Bash `npm install` before Claude Code reported any context share
- **WHEN** the user looks at the Activity Bar
- **THEN** it reads "Bash npm install"

#### Scenario: A background shell is stopped
- **GIVEN** the Activity Bar shows "1 shell" for the background shell `npm run dev`
- **WHEN** Claude Code stops that shell with a tool call, or reports it no longer running when its turn ends
- **THEN** the Activity Bar shows no shell count

#### Scenario: Not Running
- **GIVEN** a pane shows Chat and its session is `Ready` or `Done`
- **WHEN** the user looks at the bottom of the Chat view
- **THEN** no Activity Bar is shown

#### Scenario: A subagent finishes
- **GIVEN** the Activity Bar shows "2 subagent"
- **WHEN** one subagent stops
- **THEN** the Activity Bar shows "1 subagent"

#### Scenario: A monitor ends
- **GIVEN** the Activity Bar shows "1 monitor"
- **WHEN** Claude Code reports the monitor no longer running when its turn ends
- **THEN** the Activity Bar shows no monitor count

### Requirement: Activity Bar while Background (SRS-FR-189)
While a session is `Background`, the system SHALL show the Activity Bar with the counts of background shells, subagents, monitors and workflows.

Traces: SRS-FR-189 ← BR-11 ← BO-05

The share of context used stays in front of the counts until the Context Ring takes it over (SRS-FR-220). No tool name is shown, and the dot is the busy dot. A task that ends by itself starts a new turn, so the counts refresh when that turn ends (SRS A-17).

#### Scenario: A background shell outlives the turn
- **GIVEN** a pane shows Chat, its session has used 42% of its context and `npm run dev` runs as a background shell
- **WHEN** the turn ends with the shell still running
- **THEN** the Activity Bar reads "42% context · 1 shell" with no tool name

#### Scenario: Only a monitor is left
- **GIVEN** a `Running` session whose only background task is one monitor, before Claude Code reported any context share
- **WHEN** the turn ends
- **THEN** the Activity Bar reads "1 monitor"

#### Scenario: The last background task ends
- **GIVEN** a session is `Background` and the Activity Bar shows "1 shell"
- **WHEN** Claude Code reports no background task running when its next turn ends
- **THEN** no Activity Bar is shown

#### Scenario: Waiting for approval, interrupted or ended
- **GIVEN** a background shell is still running
- **WHEN** the session is `Needs Approval`, `Interrupted` or `Ended`
- **THEN** no Activity Bar is shown
