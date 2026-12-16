# session-pane Specification

## Purpose
TBD - created by archiving change add-session-pane. Update Purpose after archive.
## Requirements
### Requirement: Start a new session (SRS-FR-018)
When the user enters a session name and chooses Mở in the Session Chooser, the system SHALL close the Session Chooser and open a new pane that runs a new Claude Code session in that workspace folder.

Traces: SRS-FR-018 ← BR-04 ← BO-02

The field "Tên phiên" and the primary button "Mở" are at the top of the Session Chooser; the field holds keyboard focus when the chooser opens. The empty pane area has neither.

#### Scenario: New session in agent-deck
- **GIVEN** the workspace `agent-deck` is at `/Users/mionix/Project/personal/agent-deck`
- **WHEN** the user chooses + on the row `agent-deck`, types "Sửa login" and chooses "Mở"
- **THEN** the Session Chooser closes
- **AND** a new pane "agent-deck · Sửa login" opens running Claude Code with working folder `/Users/mionix/Project/personal/agent-deck` and keyboard focus in it

#### Scenario: Enter in the name field
- **GIVEN** the user just chose + on the row `agent-deck` and typed "Sửa login"
- **WHEN** the user presses Enter
- **THEN** a new session starts in `agent-deck` as with a click on "Mở"
- **AND** that Enter does not reach the new pane

### Requirement: Reject a new session in a missing workspace (SRS-FR-020)
If the user starts a new session in a `Missing` workspace, then the system SHALL reject the request and show the message "Folder not found".

Traces: SRS-FR-020 ← BR-04 ← BO-02

#### Scenario: Missing workspace
- **GIVEN** the workspace `mokairo` is `Missing`
- **WHEN** the user chooses + on the row `mokairo`, types "Sửa login" and chooses "Mở"
- **THEN** no pane opens
- **AND** the message "Không tìm thấy folder" is shown

### Requirement: Focus the new pane (SRS-FR-014)
When a pane opens, the system SHALL move keyboard focus to that pane.

Traces: SRS-FR-014 ← BR-03 ← BO-02

A pane opens in Chat (SRS-FR-147) and keyboard focus goes to its Composer.

#### Scenario: Typing right after opening
- **WHEN** a new pane opens and the user types without clicking
- **THEN** the pane shows Chat and the typed characters appear in its Composer

### Requirement: Report Claude Code start failure (SRS-FR-017)
If Claude Code cannot be started for a pane, then the system SHALL show the message "Claude Code could not be started" in that pane.

Traces: SRS-FR-017 ← BR-03 ← BO-02

#### Scenario: Claude Code not installed
- **GIVEN** Claude Code cannot be found on the machine
- **WHEN** the user starts a new session
- **THEN** the pane opens and shows "Claude Code could not be started"

### Requirement: Split right by default (SRS-FR-021)
When a new pane opens, the system SHALL split the focused pane and place the new pane to its right.

Traces: SRS-FR-021 ← BR-05 ← BO-01

#### Scenario: Second pane
- **GIVEN** one pane is open and focused
- **WHEN** the user starts another session
- **THEN** two panes are shown side by side and the new pane is on the right

### Requirement: Reflow on resize (SRS-FR-024)
When a pane changes size, the system SHALL fit the session's terminal content to the new pane size.

Traces: SRS-FR-024 ← BR-05 ← BO-01

#### Scenario: Pane narrowed to half
- **WHEN** a pane becomes half as wide (for example because a second pane opened next to it)
- **THEN** the Claude Code input box is redrawn to fit the pane width

### Requirement: Behave like a standard terminal (SRS-FR-025)
The system SHALL render colours, cursor movement, scrolling, text selection, copy, paste and mouse input in each pane the same way the operating system's default terminal does for the same Claude Code session.

Traces: SRS-FR-025 ← BR-05 ← BO-01

This applies in the Term view (CR-016). The reference is Terminal on macOS and Windows Terminal on Windows.

#### Scenario: Same session in a pane and in Terminal.app
- **WHEN** the same Claude Code session is shown in the Term view of an agent-deck pane and in Terminal.app
- **THEN** both show the same colours and selection menus, and scrolling and select-to-copy work the same way

### Requirement: Vietnamese input (SRS-FR-026)
The system SHALL accept Vietnamese text typed through an operating system input method in every pane.

Traces: SRS-FR-026 ← BR-05 ← BO-01

This applies in the Term view and, once it exists, in the Composer (CR-016).

#### Scenario: Telex input
- **WHEN** the user types "sửa lỗi đăng nhập" with the macOS Telex input method in a pane showing Term
- **THEN** the pane receives exactly "sửa lỗi đăng nhập", with no repeated or lost characters

#### Scenario: Raw keys leak through
- **WHEN** the pane shows "ddang nhaap" for typed "đăng nhập"
- **THEN** the requirement is not met

### Requirement: Close pane ends its session (SRS-FR-029)
When the user closes a pane, the system SHALL end the Claude Code session running in that pane.

Traces: SRS-FR-029 ← BR-05 ← BO-01

#### Scenario: Closing an idle pane
- **GIVEN** a pane whose Claude Code session is idle
- **WHEN** the user presses the pane's close button and chooses Close
- **THEN** the pane disappears
- **AND** the Claude Code process of that pane and its child processes have ended

#### Scenario: Close keeps the history
- **GIVEN** the session "Fix login bug" is open in a pane
- **WHEN** the user presses the pane's close button and chooses Close
- **THEN** "Fix login bug" is still listed in the Session Chooser of its workspace, without the chip "Đang mở"

### Requirement: Pane header (SRS-FR-030)
The system SHALL show the workspace name, the session name and the View Switch in the header of each pane.

Traces: SRS-FR-030 ← BR-05 ← BO-01

The header reads, left to right: the status glyph in a 28px slot, "<workspace> · <session name>", the state chip, the View Switch "Chat · Term · Shell · Plan", then the buttons Để dành, Phóng to (Thu về on the Maximized Pane) and ×. When the pane is narrower than 560px the View Switch moves to a second header line, so the name is never squeezed out.

#### Scenario: Named session
- **WHEN** a pane runs the session named "Scaffold Tauri app" in workspace `agent-deck`
- **THEN** the pane header reads "agent-deck · Scaffold Tauri app" with the View Switch "Chat · Term · Shell · Plan"

#### Scenario: Claude Code changes its title
- **GIVEN** a pane "agent-deck · Sửa login"
- **WHEN** Claude Code titles the conversation "Fix OAuth redirect loop"
- **THEN** the pane header still reads "agent-deck · Sửa login" (RULE-01)

#### Scenario: Order of the header controls
- **GIVEN** a pane "agent-deck · Fix login bug" that is not maximized
- **WHEN** the user looks at its header
- **THEN** after the name and the state chip it shows the View Switch, then Để dành, Phóng to and × in that order

#### Scenario: Narrow pane
- **GIVEN** a pane 420px wide running "agent-deck · Fix login bug"
- **WHEN** the user looks at its header
- **THEN** the first line shows the icon, "agent-deck · Fix login bug" (shortened with … if needed), the state chip, Để dành, Phóng to and ×
- **AND** the second line shows the View Switch

### Requirement: Input latency (SRS-NFR-002)
The system SHALL echo a keystroke in the focused pane within 100 ms at the 95th percentile.

Traces: SRS-NFR-002 ← BR-05 ← BO-01

#### Scenario: 200 keystrokes measured
- **WHEN** 200 keystrokes are typed into the focused pane and the time from key to echo is measured
- **THEN** at most 10 of them take longer than 100 ms

### Requirement: Close pane on normal exit (SRS-FR-083)
When the session in a pane exits normally, the system SHALL close that pane and give its space to the remaining panes.

Traces: SRS-FR-083 ← BR-05 ← BO-01

#### Scenario: /exit in the middle pane
- **GIVEN** three panes side by side
- **WHEN** the user types `/exit` in pane 2
- **THEN** pane 2 disappears without a confirmation
- **AND** pane 1 and pane 3 share the freed space
- **AND** the row of that session leaves Active Sessions

#### Scenario: /exit in the only pane
- **GIVEN** one pane
- **WHEN** the user types `/exit` in it
- **THEN** the pane area is empty as before any session was opened

#### Scenario: /exit in the maximized pane
- **GIVEN** pane 1 is maximized over panes 1 and 2
- **WHEN** the user types `/exit` in pane 1
- **THEN** pane 1 closes and pane 2 is shown in the layout

### Requirement: Warn about a busy pane in the Close Dialog (SRS-FR-027)
If the user chooses × on a pane whose session is `Running` or `Needs Approval`, then the system SHALL show the warning "Session is still running." in the Close Dialog.

Traces: SRS-FR-027 ← BR-05 ← BO-01

#### Scenario: Cancel keeps the pane
- **GIVEN** a pane is `Running`
- **WHEN** the user presses the pane's close button
- **THEN** the Close Dialog shows the line "Session is still running."
- **AND** choosing Cancel keeps the pane and its session running

#### Scenario: Close ends the busy session
- **GIVEN** a pane is `Needs Approval` and the Close Dialog shows "Session is still running."
- **WHEN** the user chooses Close
- **THEN** the pane closes and its session ends

#### Scenario: Pane between turns has no warning
- **GIVEN** a pane is `Ready`, `Done` or `Background`
- **WHEN** the user presses the pane's close button
- **THEN** the Close Dialog is shown without the line "Session is still running."

### Requirement: Close Dialog on pane close (SRS-FR-100)
When the user chooses × on a pane header, the system SHALL show the Close Dialog for that pane before closing it.

Traces: SRS-FR-100 ← BR-05 ← BO-01

#### Scenario: Finished pane asks
- **GIVEN** the pane of "Fix login bug" is `Done` and its Pane Shell, if any, waits at its prompt
- **WHEN** the user presses the pane's close button
- **THEN** the dialog `Close "Fix login bug"?` is shown with the buttons Cancel, Close and Close and move to Trash
- **AND** the pane is still open

#### Scenario: Cancel changes nothing
- **GIVEN** the Close Dialog of a pane is shown
- **WHEN** the user chooses Cancel or presses Escape
- **THEN** the dialog closes and the pane and its session keep running

#### Scenario: Stopped pane asks
- **GIVEN** a pane shows a Stopped Card
- **WHEN** the user presses the pane's close button
- **THEN** the Close Dialog is shown

#### Scenario: Session without history cannot be trashed
- **GIVEN** a new session in a pane has no prompt yet
- **WHEN** the user presses the pane's close button
- **THEN** the Close Dialog shows Cancel and Close but not Close and move to Trash

#### Scenario: /exit does not ask
- **WHEN** the user types `/exit` in a pane
- **THEN** the pane closes with no Close Dialog (SRS-FR-083)
- **AND** the session is still listed in the Session Chooser of its workspace

### Requirement: Stopped Card (SRS-FR-028)
When the session in a pane exits abnormally, the system SHALL show in that pane a Stopped Card with the session name, the reason and the actions Mở lại and Bỏ.

Traces: SRS-FR-028 ← BR-05 ← BO-01

The card takes the place of the conversation and the Composer in Chat. A pane on Term switches to Chat; a pane on Shell stays on Shell. The card's header reads "Bị ngắt · HH:mm", with the date when it was not today. Term keeps the last output of the session while the application runs.

#### Scenario: Claude Code is killed
- **GIVEN** the session "Sửa login" runs in a pane that shows Term
- **WHEN** its Claude Code process exits with a non-zero code or from a signal at 09:12
- **THEN** the pane shows Chat with the Stopped Card "Bị ngắt · 09:12", "Phiên này bị ngắt", the name "Sửa login", the reason and the buttons "Bỏ" and "Mở lại"
- **AND** choosing Term shows the earlier output, which can still be scrolled and read

#### Scenario: User exits Claude Code
- **WHEN** the user types `/exit` in a pane
- **THEN** the pane closes (SRS-FR-083) and no Stopped Card is shown

#### Scenario: Typing when the session stops
- **GIVEN** the user is typing in the Composer of a pane
- **WHEN** its Claude Code process is killed and the user presses Enter
- **THEN** that Enter neither reopens nor drops the session
- **AND** the text in the Composer is still there after Mở lại

#### Scenario: Low pane
- **GIVEN** a pane too low to show the whole Stopped Card
- **THEN** the card can be scrolled and both buttons can be reached

