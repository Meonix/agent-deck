# pane-restore Specification

## Purpose
TBD - created by archiving change add-pane-restore. Update Purpose after archive.
## Requirements
### Requirement: Remember open panes (SRS-FR-084)
The system SHALL keep the session of every open pane and the pane layout between application launches.

Traces: SRS-FR-084 ← BR-03 ← BO-02

#### Scenario: Stopped pane is remembered
- **GIVEN** three panes, and pane 3 shows a Stopped Card
- **WHEN** the user quits the application
- **THEN** all three panes are remembered with their positions and ratios

#### Scenario: New session without a prompt is not remembered
- **GIVEN** a pane with a new session to which the user has sent no prompt
- **WHEN** the user quits the application and starts it again
- **THEN** that pane is not reopened, its space goes to the panes next to it and its session is no longer in the Session Book

#### Scenario: Panes remembered by an earlier version
- **GIVEN** the previous version of the application remembered two panes side by side, "Fix login bug" and a session whose title has 75 characters
- **WHEN** this version starts for the first time
- **THEN** both panes are reopened at their positions and both sessions are in the Session Book
- **AND** they are named "Fix login bug" and the first 60 characters of that title

### Requirement: Reopen panes at launch (SRS-FR-085)
When the application starts, the system SHALL resume each remembered session that had not exited in a pane at its remembered position and size.

Traces: SRS-FR-085 ← BR-03 ← BO-02

#### Scenario: Two panes at 30/70
- **GIVEN** the user quit with panes 1 and 2 side by side at 30/70
- **WHEN** the application starts
- **THEN** both sessions are resumed in two panes side by side at 30/70 with no user action
- **AND** no pane is maximized and no Pane Shell is open

#### Scenario: Quitting does not stop a session
- **GIVEN** two sessions are running
- **WHEN** the user quits the application, which ends both processes, and starts it again
- **THEN** both sessions are resumed and neither shows a Stopped Card

#### Scenario: More than 10 panes from an earlier version
- **GIVEN** the previous version remembered 12 panes
- **WHEN** this version starts
- **THEN** all 12 sessions are resumed

### Requirement: Report panes not reopened (SRS-FR-086)
If a remembered session cannot be resumed at launch, then the system SHALL open its pane with a Stopped Card that gives the reason.

Traces: SRS-FR-086 ← BR-03 ← BO-02

A session that Code Mode keeps from resuming shows the Code Mode block instead (SRS-FR-182).

#### Scenario: Folder of one pane is missing
- **GIVEN** three panes were remembered and the folder of pane 2 is now `Missing`
- **WHEN** the application starts
- **THEN** panes 1 and 3 are resumed and all three panes keep their positions
- **AND** pane 2 shows a Stopped Card with "Không còn folder" and only "Bỏ"

#### Scenario: Session deleted outside the app
- **GIVEN** the session of pane 1 was moved to the Trash outside agent-deck
- **WHEN** the application starts
- **THEN** pane 1 shows a Stopped Card with "Không còn hội thoại" and only "Bỏ"

#### Scenario: Claude Code cannot be started
- **GIVEN** one pane was remembered and Claude Code can no longer be found on the machine
- **WHEN** the application starts
- **THEN** the pane shows a Stopped Card with "Không mở lại được", the reason and the buttons "Bỏ" and "Thử lại"

### Requirement: Keep a stopped pane across launches (SRS-FR-254)
When the application starts, the system SHALL show each remembered session that had exited on a Stopped Card at its remembered position and size.

Traces: SRS-FR-254 ← BR-03 ← BO-02

#### Scenario: Interrupted session after a relaunch
- **GIVEN** the session "Sửa login" was interrupted at 09:12 in the right one of two panes
- **WHEN** the user quits the application and starts it again on the same day
- **THEN** the right pane shows the Stopped Card "Bị ngắt · 09:12" for "Sửa login" with "Bỏ" and "Mở lại"
- **AND** no Claude Code process was started for "Sửa login"
- **AND** its Session Row is under its workspace in the Folder Tree

