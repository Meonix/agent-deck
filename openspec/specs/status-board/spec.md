# status-board Specification

## Purpose
TBD - created by archiving change add-status-board. Update Purpose after archive.
## Requirements
### Requirement: Status update latency (SRS-FR-034)
When a session open in a pane changes state, the system SHALL update every Status Highlight of that session within 3 seconds.

Traces: SRS-FR-034 ← BR-06 ← BO-01

#### Scenario: Permission prompt shown
- **GIVEN** a pane of the selected folder is `Running`
- **WHEN** Claude Code shows a permission prompt at 14:02:00
- **THEN** its session row and its folder row show the `Needs Approval` highlight before 14:02:03

### Requirement: Ignore inapplicable status signals (SRS-FR-035)
If a status signal does not apply to the current state of a session per the table in SRS section 5, then the system SHALL keep the session in its current state.

Traces: SRS-FR-035 ← BR-06 ← BO-01

#### Scenario: Turn finished after the session ended
- **GIVEN** the session in a pane is `Ended`
- **WHEN** a "turn finished" signal arrives for it
- **THEN** the session stays `Ended` and its row has no Status Highlight

#### Scenario: Approval requested after the turn is over
- **GIVEN** a pane is `Done` and no background task runs
- **WHEN** an approval request arrives for it
- **THEN** the session stays `Done`

#### Scenario: Prompt sent while waiting for approval
- **GIVEN** a pane is `Needs Approval`
- **WHEN** a "prompt sent" signal arrives for it
- **THEN** the session stays `Needs Approval`

### Requirement: Report unavailable status (SRS-FR-036)
If the system cannot track the state of a session open in a pane, then the system SHALL show `Status unavailable` in the header of that pane.

Traces: SRS-FR-036 ← BR-06 ← BO-01

#### Scenario: No status signal from Claude Code
- **GIVEN** a pane is open and Claude Code has sent no status signal for it since it started
- **WHEN** 5 seconds have passed since the pane opened
- **THEN** the pane header shows `Status unavailable`
- **AND** neither its session row nor its folder row has a Status Highlight

#### Scenario: Signals start later
- **GIVEN** a pane header shows `Status unavailable`
- **WHEN** Claude Code sends its first status signal for that session
- **THEN** the header shows the session state instead

### Requirement: No machine-wide Claude Code configuration change (SRS-NFR-006)
The system SHALL NOT change the user's machine-wide Claude Code settings.

Traces: SRS-NFR-006 ← BRD §8 constraint

The hooks and the status line the app uses for status tracking, Chat and the Activity Bar are passed to each session it launches through the inline `--settings` argument and are never written to a settings file. The user's own status line settings are only read, so the app's status line can run the user's command and show its text.

#### Scenario: Settings untouched after use
- **GIVEN** the Claude Code settings files under `~/.claude/` before the app is used
- **WHEN** the user opens panes, works in them and closes them
- **THEN** those settings files are byte-for-byte the same as before

#### Scenario: The user's status line still shows
- **GIVEN** the user's Claude Code settings set a status line command that prints "main · 3 files"
- **WHEN** a pane runs a session and the user looks at Term
- **THEN** the session terminal shows "main · 3 files" in its status line
- **AND** the user's settings files are byte-for-byte the same as before

#### Scenario: No user status line
- **GIVEN** the user's Claude Code settings set no status line
- **WHEN** a pane runs a session
- **THEN** the session terminal shows no status line text from the app

### Requirement: Highlight session rows (SRS-FR-032)
While a session is open in a pane, the system SHALL show on its Session Row the status dot and status word of its state and, when the state is `Needs Approval` or `Error`, tint the whole row with that state's colour.

Traces: SRS-FR-032 ← BR-06 ← BO-01

The state follows RULE-03 to RULE-08 and the transition table in SRS section 5; a pane starts in `Ready`.

#### Scenario: Eight states on eight rows
- **GIVEN** eight panes are open, one session in each of `Running`, `Background`, `Needs Approval`, `Error`, `Done`, `Ready`, `Interrupted` and `Ended`
- **WHEN** the Folder Tree shows their Session Rows
- **THEN** their status words read "Đang chạy", "Chạy nền", "Cần duyệt", "Lỗi", "Xong lượt", "Sẵn sàng", "Bị ngắt" and "Đã kết thúc"
- **AND** the `Running` and `Background` rows have a blue status glyph, `Needs Approval` a yellow one, `Error` a red one, `Done` and `Ready` a green one, `Interrupted` and `Ended` a muted one
- **AND** only the `Needs Approval` row has the light yellow tint and only the `Error` row the light red tint

#### Scenario: Running is blue, not green
- **GIVEN** a pane is `Running`
- **WHEN** its Session Row is shown
- **THEN** the row shows the `--busy-foreground` status glyph and no `--running-bg` background
- **AND** green (`--running`) is left to the `Done` and `Ready` glyphs

#### Scenario: A failing command does not make the session an error
- **GIVEN** a pane is `Running`
- **WHEN** Claude Code runs `npm test`, the command fails, and Claude Code goes on working
- **THEN** the session stays `Running`
- **AND** its Session Row still shows "Đang chạy" without the red tint (RULE-06)

#### Scenario: Service error stops the turn
- **GIVEN** a pane is `Running`
- **WHEN** Claude Code stops the turn because of an `overloaded` service error
- **THEN** the session is `Error` and its Session Row shows "Lỗi" with the red tint

#### Scenario: Session exits abnormally
- **GIVEN** a pane is `Done`
- **WHEN** its Claude Code process exits with a non-zero code
- **THEN** the session is `Interrupted` and its Session Row shows "Bị ngắt" without a tint (RULE-06)

#### Scenario: Error left by a new prompt
- **GIVEN** a pane is `Error`
- **WHEN** the user sends a new prompt in that pane
- **THEN** the session is `Running` and its Session Row shows "Đang chạy" without a tint (RULE-08)

#### Scenario: Error left by closing the pane
- **GIVEN** a pane is `Error`
- **WHEN** the user closes that pane
- **THEN** its Session Row is gone from the Folder Tree (RULE-08)

#### Scenario: Question to the user counts as approval
- **GIVEN** a pane is `Running`
- **WHEN** Claude Code asks the user to choose an option
- **THEN** the session is `Needs Approval` and its Session Row shows "Cần duyệt" with the yellow tint (A-06)

#### Scenario: Highlighted row keeps its Live mark
- **GIVEN** the session "Scaffold Tauri app" is open in a pane
- **WHEN** it changes to `Needs Approval`
- **THEN** its Session Row in the Folder Tree shows "Cần duyệt" with the yellow tint
- **AND** its row in the Session Chooser still shows "Đang mở", without a highlight (SRS-FR-012)

### Requirement: Status detail line (SRS-FR-033)
While a Session Row shows the Status Highlight of `Needs Approval` or `Error`, the system SHALL show below the session title the time the session entered that state and the reason of that state.

Traces: SRS-FR-033 ← BR-06 ← BO-01

#### Scenario: Row waiting for an edit
- **GIVEN** the session "Scaffold Tauri app" is open in a pane
- **WHEN** it asks at 14:02 for permission to edit `src/main.rs`
- **THEN** its Session Row shows "Cần duyệt" and the line "14:02 · Edit src/main.rs"

#### Scenario: Row for a service error
- **GIVEN** the session "Research PTY crates" is open in a pane
- **WHEN** it stops at 13:40 with the error type `overloaded`
- **THEN** its Session Row shows "Lỗi" and the line "13:40 · overloaded"

#### Scenario: Running row has no detail line
- **GIVEN** a session is open in a pane
- **WHEN** it is `Running`
- **THEN** its Session Row shows "Đang chạy" and no "<time> · <reason>" line

#### Scenario: No reason given
- **GIVEN** a session is open in a pane
- **WHEN** it enters `Error` at 13:40 without a reason
- **THEN** its detail line is "13:40"

### Requirement: Workspace status (SRS-FR-040)
The system SHALL show on each workspace row the number of its sessions in `Needs Approval` or `Error`, in the colour of the most urgent of them, or else the number of its open sessions in grey.

Traces: SRS-FR-040 ← BR-06 ← BO-01

The order of urgency is `Error`, then `Needs Approval`. The workspace row itself is not tinted.

#### Scenario: Error and approval counted together in red
- **GIVEN** `mokairo` has 1 session `Error`, 1 `Needs Approval` and 2 `Running` open in panes
- **WHEN** the Folder Tree shows the row `mokairo`
- **THEN** the row shows the count "2" in the `Error` colour

#### Scenario: Only approvals, in yellow
- **GIVEN** `agent-deck` is selected and `mokairo` has 1 pane `Running`
- **WHEN** a second pane of `mokairo` changes to `Needs Approval`
- **THEN** the row `mokairo` shows the count "1" in the `Needs Approval` colour

#### Scenario: Nothing needs the user, grey count of open sessions
- **GIVEN** `agent-deck` has 2 sessions open in panes, both `Done`
- **WHEN** the Folder Tree shows the row `agent-deck`
- **THEN** the row shows the count "2" in grey

#### Scenario: Running sessions only
- **GIVEN** `agent-deck` has 1 session `Running` and 1 `Done` open in panes
- **WHEN** the Folder Tree shows the row `agent-deck`
- **THEN** the row shows the count "2" in grey

### Requirement: Maximized pane status badge (SRS-FR-044)
While a pane is maximized and at least one other session open in a pane is `Needs Approval` or `Error`, the system SHALL show in the header of the Maximized Pane a badge with the number of those sessions. The badge has the `Error` colour if at least one of them is `Error`, else the `Needs Approval` colour.

Traces: SRS-FR-044 ← BR-06 ← BO-01

#### Scenario: Another pane asks for approval
- **GIVEN** pane 1 is maximized and pane 3 is `Running`
- **WHEN** pane 3 changes to `Needs Approval` at 14:02:00
- **THEN** the header of pane 1 shows the badge "1 need you" in the `Needs Approval` colour before 14:02:03

#### Scenario: Error wins the colour
- **GIVEN** pane 1 is maximized, pane 2 is `Needs Approval` and pane 3 is `Error`
- **THEN** the header of pane 1 shows the badge "2 need you" in the `Error` colour

#### Scenario: Only running sessions
- **GIVEN** pane 1 is maximized and the other panes are `Running`
- **THEN** the header of pane 1 shows no badge

#### Scenario: The maximized pane itself is not counted
- **GIVEN** pane 1 is maximized and `Needs Approval`, and no other pane needs the user
- **THEN** the header of pane 1 shows no badge

### Requirement: Jump from the maximized badge (SRS-FR-045)
When the user clicks the status badge of the Maximized Pane, the system SHALL restore the layout and move keyboard focus to the pane of the most urgent other session. `Error` comes before `Needs Approval`; within the same state the session that entered it first comes first.

Traces: SRS-FR-045 ← BR-07 ← BO-01

#### Scenario: Error before an older approval
- **GIVEN** pane 1 is maximized, pane 2 is `Needs Approval` since 14:00 and pane 3 is `Error` since 14:05
- **WHEN** the user clicks the badge
- **THEN** the previous layout shows again and pane 3 has keyboard focus

#### Scenario: Oldest approval first
- **GIVEN** pane 1 is maximized, pane 2 is `Needs Approval` since 14:05 and pane 3 is `Needs Approval` since 14:00
- **WHEN** the user clicks the badge
- **THEN** pane 3 has keyboard focus

### Requirement: Focused session row mark (SRS-FR-099)
While a pane has the Focus Outline, the system SHALL show the Row Focus Mark on the row of that pane's session in the Folder Tree.

Traces: SRS-FR-099 ← BR-05 ← BO-01

The Row Focus Mark is a 3px iris bar on the left edge of the Session Row. Only one row has it at a time; it shows in every state, `Done` and `Interrupted` included, and the row's Status Highlight stays.

#### Scenario: Two finished panes
- **GIVEN** two panes are open and both sessions are `Done`
- **WHEN** the user clicks into pane 2
- **THEN** the Session Row of the session in pane 2 shows the iris bar on its left edge
- **AND** the Session Row of the session in pane 1 does not

#### Scenario: Focused pane that needs approval
- **GIVEN** the session in pane 1 is `Needs Approval`
- **WHEN** pane 1 has the Focus Outline
- **THEN** the Session Row of that session keeps the light yellow tint and "Cần duyệt"
- **AND** shows the iris bar on its left edge

#### Scenario: Jump from the Folder Tree
- **GIVEN** two panes are open and pane 2 has the Focus Outline
- **WHEN** the user clicks the Session Row of the session in pane 1
- **THEN** the Session Row of the session in pane 1 shows the Row Focus Mark
- **AND** the Session Row of the session in pane 2 does not

#### Scenario: No pane focused
- **GIVEN** no pane has the Focus Outline
- **WHEN** the Folder Tree lists Session Rows
- **THEN** no row shows the Row Focus Mark

### Requirement: Row Focus Mark contrast
The system SHALL draw the Row Focus Mark in a colour with a contrast ratio of at least 3:1 against the Sidebar background, the selected-row background and every Session Row tint, in both light and dark themes.

Traces: SRS-FR-099 ← BR-05 ← BO-01

#### Scenario: Measured mark colour
- **GIVEN** the `--row-focus` token in light and dark
- **WHEN** its contrast is measured against `--oneui-surface`, the hover background `--muted`, `--approval-bg` and `--error-bg` of the same theme
- **THEN** every ratio is at least 3:1

### Requirement: Status word contrast (SRS-NFR-014)
The system SHALL show every status word and status-tinted row with a text contrast of at least 4.5:1 in both light and dark themes.

Traces: SRS-NFR-014 ← BR-06 ← BO-01

#### Scenario: Measured status colours
- **GIVEN** the tokens of `design/agent-deck/tokens.css` in `:root` and in `.dark`
- **WHEN** `--busy-foreground` and `--ready-foreground` are measured against `--card` and `--section-active`, and `--approval-foreground`, `--error-foreground` and `--running-foreground` against `--approval-bg`, `--error-bg` and `--running-bg`
- **THEN** every ratio is at least 4.5:1

### Requirement: Jump to pane from the Folder Tree (SRS-FR-037)
When the user clicks a Session Row in the Folder Tree, the system SHALL move keyboard focus to the pane of that session.

Traces: SRS-FR-037 ← BR-07 ← BO-01

#### Scenario: Answer an approval from its row
- **GIVEN** the Session Row "Scaffold Tauri app" shows "Cần duyệt" and another pane has keyboard focus
- **WHEN** the user clicks that row
- **THEN** the pane of "Scaffold Tauri app" is focused
- **AND** pressing `1` sends `1` to that session, choosing "Yes" in its permission prompt

#### Scenario: Row reached with the keyboard
- **GIVEN** a Session Row has keyboard focus
- **WHEN** the user presses Enter
- **THEN** the pane of that session is focused, as with a click
- **AND** that Enter does not reach the terminal

#### Scenario: Row without a tint jumps too
- **GIVEN** the Session Row "Refactor API client" is `Done`, without a tint, and another pane has keyboard focus
- **WHEN** the user clicks that row
- **THEN** the pane of "Refactor API client" is focused

#### Scenario: Chooser row of an open session
- **GIVEN** "Refactor API client" is open in a pane and another pane has keyboard focus
- **WHEN** the user clicks its "Đang mở" row in the Session Chooser
- **THEN** the Session Chooser closes and the pane of "Refactor API client" is focused, without a second pane (SRS-FR-015)

### Requirement: List open sessions in the Folder Tree (SRS-FR-051)
The system SHALL list every session open in a pane as a Session Row under the row of its workspace in the Folder Tree.

Traces: SRS-FR-051 ← BR-06 ← BO-01

#### Scenario: Two folders
- **GIVEN** `agent-deck` has the session "Scaffold Tauri app" open in a pane and `mokairo` has "Fix login bug" open in a pane
- **WHEN** the Folder Tree is shown
- **THEN** the Session Row "Scaffold Tauri app" is under the row `agent-deck`
- **AND** the Session Row "Fix login bug" is under the row `mokairo`
- **AND** no Session Row repeats its workspace name

#### Scenario: Old session not open
- **GIVEN** the session "Init repo" of `agent-deck` is not open in any pane
- **WHEN** the Folder Tree is shown
- **THEN** there is no Session Row "Init repo"

#### Scenario: Session interrupted in its pane
- **GIVEN** the pane of a session shows a Stopped Card
- **WHEN** the Folder Tree is shown
- **THEN** its Session Row stays under its workspace, showing "Bị ngắt", until the pane is closed or the session reopened

### Requirement: Order the Folder Tree (SRS-FR-052)
The system SHALL order the Folder Tree with workspaces that have a session in `Needs Approval` first, then the other workspaces with an open session, each group by workspace name, and keep the Session Rows of a workspace in the order the sessions were opened.

Traces: SRS-FR-052 ← BR-06 ← BO-01

Names are compared without case, as Vietnamese text; two workspaces of the same name keep their Workspace List order. The group "Folder khác" keeps its own order (SRS-FR-141).

#### Scenario: Workspace that needs approval goes first
- **GIVEN** `api` has a session in `Needs Approval`, and `web` and `app` have one `Running` session each
- **WHEN** the Folder Tree is shown
- **THEN** the order is `api`, `app`, `web`

#### Scenario: An error does not lift its workspace
- **GIVEN** `app` has a `Running` session and `web` a session in `Error`
- **WHEN** the Folder Tree is shown
- **THEN** `app` comes before `web`

#### Scenario: Rows stay where they were opened
- **GIVEN** `app` has two sessions, "Sửa login" opened before "Thêm export CSV"
- **WHEN** "Thêm export CSV" changes to `Error`, or to `Needs Approval`
- **THEN** its Session Row stays below the Session Row of "Sửa login"

#### Scenario: Same order after a restart
- **GIVEN** "Sửa login" was opened before "Thêm export CSV", and the user moved the pane of "Thêm export CSV" to the left of the other
- **WHEN** the application starts again
- **THEN** the Session Row of "Sửa login" is still above the one of "Thêm export CSV"

#### Scenario: Untracked pane
- **GIVEN** the state of a pane cannot be tracked (SRS-FR-036)
- **WHEN** the Folder Tree is shown
- **THEN** its Session Row keeps its place and has no status tint

### Requirement: Collapse a workspace (SRS-FR-142)
When the user chooses the chevron of a workspace row, the system SHALL hide or show the Session Rows under it.

Traces: SRS-FR-142 ← BR-06 ← BO-01

#### Scenario: Fold and unfold
- **GIVEN** `agent-deck` has 2 Session Rows
- **WHEN** the user chooses the chevron of `agent-deck`
- **THEN** the 2 Session Rows are hidden and the row `agent-deck` still shows the count "2"
- **AND** choosing the chevron again shows the 2 Session Rows again

#### Scenario: Folding does not close panes
- **GIVEN** `agent-deck` has 2 panes open
- **WHEN** the user folds `agent-deck`
- **THEN** both panes stay open and keep running

#### Scenario: Folded workspace still shows who needs the user
- **GIVEN** `mokairo` is folded and has 2 `Running` sessions
- **WHEN** one of them changes to `Needs Approval`
- **THEN** the row `mokairo` shows the count "1" in the `Needs Approval` colour (SRS-FR-040)

#### Scenario: Unfolded again at launch
- **GIVEN** the user folded `agent-deck` and quit the application with its panes open
- **WHEN** the application starts and reopens those panes
- **THEN** the Session Rows of `agent-deck` are shown

### Requirement: Background status (SRS-FR-198)
While a session is not running a turn and at least one background shell, subagent, monitor or workflow is still running, the system SHALL show the session as `Background`.

Traces: SRS-FR-198 ← BR-06 ← BO-01

A session that waits for approval is `Needs Approval` instead (SRS-FR-201), and one whose turn stopped on a service error is `Error`. Claude Code reports its background tasks in its hooks (SRS A-17). It reports nothing when the user stops a task in Claude Code's own `/tasks` panel, so that session stays `Background` until its next turn ends.

#### Scenario: A shell outlives the turn
- **GIVEN** a `Running` session that started `npm run dev` as a background shell
- **WHEN** the turn finishes
- **THEN** the session is `Background` and its Session Row shows "Chạy nền"

#### Scenario: Only a monitor is left
- **GIVEN** a `Running` session with one monitor running
- **WHEN** the turn finishes
- **THEN** the session is `Background`

#### Scenario: Nothing left in the background
- **GIVEN** a `Running` session with no background task
- **WHEN** the turn finishes
- **THEN** the session is `Done`

#### Scenario: The background task ends by itself
- **GIVEN** a `Background` session with one background shell
- **WHEN** that shell ends and Claude Code runs the turn that takes its result
- **THEN** the session is `Running` during that turn and `Done` after it

#### Scenario: Prompt while Background
- **GIVEN** a `Background` session
- **WHEN** the user sends a prompt
- **THEN** the session is `Running`

### Requirement: Ready and Done (SRS-FR-199)
The system SHALL show a session that has not finished any turn as `Ready` and a session whose last turn finished as `Done`.

Traces: SRS-FR-199 ← BR-06 ← BO-01

"Finished" counts the turns since Claude Code started in the pane. A turn the user stops with Esc is finished too.

#### Scenario: New session
- **GIVEN** the user just opened the session "Sửa login" and sent no prompt
- **WHEN** its Session Row is shown
- **THEN** it reads "Sẵn sàng"

#### Scenario: First turn finished
- **GIVEN** a `Ready` session
- **WHEN** the user sends a prompt and Claude Code finishes the turn
- **THEN** the Session Row reads "Xong lượt"

#### Scenario: Turn stopped by the user
- **GIVEN** a `Running` session with no background task
- **WHEN** the user stops the turn with Esc
- **THEN** the session is `Done`

#### Scenario: Reopened session
- **GIVEN** a session on a Stopped Card
- **WHEN** the user chooses Mở lại and Claude Code starts
- **THEN** the session is `Ready`

### Requirement: Interrupted status (SRS-FR-200)
While a session is shown on a Stopped Card because its process ended abnormally or its pane could not be reopened, the system SHALL show the session as `Interrupted`.

Traces: SRS-FR-200 ← BR-06 ← BO-01

`Interrupted` does not count as needing the user: no tint, no coloured count on the workspace row, no badge on a Maximized Pane.

#### Scenario: Claude Code crashes
- **GIVEN** `agent-deck` has one open session, "Sửa login", which is `Running`
- **WHEN** its Claude Code process is killed
- **THEN** its Session Row shows "Bị ngắt" without a tint
- **AND** the row `agent-deck` shows the count "1" in grey

#### Scenario: Crash after a service error
- **GIVEN** a session in `Error`
- **WHEN** its Claude Code process is killed
- **THEN** its Session Row shows "Bị ngắt"

#### Scenario: Session that cannot be reopened at launch
- **GIVEN** the folder of a remembered session is gone
- **WHEN** the application starts
- **THEN** its Session Row shows "Bị ngắt"

### Requirement: Approval needs the screen (SRS-FR-201)
When a hook reports a request that may open a dialog, the system SHALL show the session as `Needs Approval` only after the screen shows that dialog within 10 seconds.

Traces: SRS-FR-201 ← BR-06 ← BO-01

The hooks are PermissionRequest, Notification of a permission prompt or an elicitation dialog, and PreToolUse of AskUserQuestion or ExitPlanMode, from the main agent or a subagent. The screen shows the dialog when it holds "esc to cancel" or "would you like to proceed?", in any case and also when wrapped over two rows. The session leaves `Needs Approval` when the dialog leaves the screen, when the tool call it asked about is done or denied, when the turn or the subagent that asked ends, on a service error, or when the process exits. A dialog that comes back while its tool call still waits, as a plan does after Ctrl+G opened it in an editor, counts again without a new hook. It then goes to `Running` while a turn runs, else to the state of SRS-FR-198 or SRS-FR-199.

#### Scenario: Dialog drawn after the hook
- **GIVEN** a `Running` session
- **WHEN** a PermissionRequest hook arrives and 1 second later the screen shows "esc to cancel"
- **THEN** the session is `Running` during that second and `Needs Approval` after it

#### Scenario: Older wording
- **GIVEN** a Claude Code version that draws "Esc to cancel"
- **WHEN** it asks for permission
- **THEN** the session is `Needs Approval`

#### Scenario: Plan waiting for approval
- **GIVEN** a `Running` session in plan mode
- **WHEN** Claude Code shows its plan with "Would you like to proceed?"
- **THEN** the session is `Needs Approval` with the reason "Kế hoạch"

#### Scenario: Hook without a dialog
- **GIVEN** a `Running` session in auto mode
- **WHEN** a PermissionRequest hook arrives and Claude Code runs the tool without asking
- **THEN** the session never is `Needs Approval`

#### Scenario: Dialog too late
- **GIVEN** a hook whose dialog did not show within 10 seconds
- **WHEN** the screen later shows "esc to cancel" for another reason
- **THEN** the session does not become `Needs Approval`

#### Scenario: Plan edited in an editor
- **GIVEN** a session is `Needs Approval` for a plan
- **WHEN** the user opens the plan with Ctrl+G and closes the editor a minute later
- **THEN** the session is `Needs Approval` again once the plan is back on the screen

#### Scenario: Words of a dialog in the conversation
- **GIVEN** a session is `Needs Approval` and the conversation on the screen holds "would you like to proceed?"
- **WHEN** the user denies the request and the turn ends with those words still on the screen
- **THEN** the session is `Done`

#### Scenario: Idle notification
- **GIVEN** a `Done` session
- **WHEN** Claude Code sends its idle notification
- **THEN** the session stays `Done`

#### Scenario: Several questions in one dialog
- **GIVEN** a session is `Needs Approval` for a dialog with two questions
- **WHEN** the user answers the first question and the dialog shows the second
- **THEN** the session stays `Needs Approval`

#### Scenario: Background subagent asks after the turn
- **GIVEN** a `Background` session whose subagent still runs
- **WHEN** that subagent asks to run `curl` and its dialog shows
- **THEN** the session is `Needs Approval`
- **AND** it is `Background` again once the user answered and the subagent goes on

#### Scenario: Turn finishes while a subagent's dialog is open
- **GIVEN** a session is `Needs Approval` for the dialog of a background subagent
- **WHEN** the main turn finishes with the dialog still on the screen
- **THEN** the session stays `Needs Approval`

#### Scenario: Dialog redrawn
- **GIVEN** a session is `Needs Approval`
- **WHEN** Claude Code redraws the same dialog, as after a resize
- **THEN** the session stays `Needs Approval` with the same start time

### Requirement: Status pills (SRS-FR-202)
While at least one open session is `Needs Approval`, `Error` or `Running`, the system SHALL show at the top of the Sidebar one pill per such state with its count.

Traces: SRS-FR-202 ← BR-06 ← BO-01

The pills stand under the title in the order `Needs Approval`, `Error`, `Running`, as `design/agent-deck/cr027/design.html` › Status Pill. `Background` is not counted.

#### Scenario: Two approvals and one running
- **GIVEN** two open sessions are `Needs Approval` and one is `Running`
- **WHEN** the Sidebar is shown
- **THEN** it shows the pills "2 cần duyệt" and "1 đang chạy" and no pill for `Error`

#### Scenario: All three states
- **GIVEN** one open session in each of `Running`, `Error` and `Needs Approval`
- **WHEN** the Sidebar is shown
- **THEN** the pills read "1 cần duyệt", "1 lỗi", "1 đang chạy" in that order

#### Scenario: Nothing to report
- **GIVEN** every open session is `Done`, `Ready`, `Background` or `Interrupted`
- **WHEN** the Sidebar is shown
- **THEN** no pill is shown

#### Scenario: Folded workspace still counts
- **GIVEN** `mokairo` is folded and its only session is `Needs Approval`
- **WHEN** the Sidebar is shown
- **THEN** it shows the pill "1 cần duyệt"

### Requirement: Close a session from its row (SRS-FR-231)
When the user chooses × on a Session Row and confirms, the system SHALL end that session and close its pane.

Traces: SRS-FR-231 ← BR-05 ← BO-01

The × sits at the right end of every Session Row in the muted colour, with the accessible name "Đóng phiên <title>". It asks through the Close Dialog of that pane (SRS-FR-100), with the same warnings and choices as the × in the pane header.

#### Scenario: Close from the row
- **GIVEN** the pane "Sửa login" is open and `Done`
- **WHEN** the user chooses × on the Session Row "Sửa login" and Close in the Close Dialog
- **THEN** the pane closes, its session ends and the row leaves the Folder Tree

#### Scenario: Cancel
- **GIVEN** the pane "Sửa login" is open and `Running`
- **WHEN** the user chooses × on its Session Row
- **THEN** the Close Dialog of "Sửa login" shows "Session is still running."
- **AND** after Cancel the pane is still open and `Running`

#### Scenario: The row still jumps
- **GIVEN** two panes are open and pane 1 has focus
- **WHEN** the user chooses the title of the Session Row of pane 2
- **THEN** pane 2 has focus and no Close Dialog is shown

