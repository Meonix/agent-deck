## MODIFIED Requirements

### Requirement: Close and move to Trash (SRS-FR-101)
When the user chooses Close and move to Trash in the Close Dialog, the system SHALL close that pane and then move that session's history to the operating system's trash.

Traces: SRS-FR-101 ← BR-08 ← BO-02

#### Scenario: Finished session trashed on close
- **GIVEN** the session "Fix login bug" is `Done` in a pane
- **WHEN** the user presses the pane's close button and chooses "Đóng và chuyển vào Thùng rác"
- **THEN** the pane disappears and its session has ended
- **AND** "Fix login bug" is no longer listed in the Session Chooser of its workspace and its history is in the trash
- **AND** no "Chuyển … vào Thùng rác?" dialog was shown

#### Scenario: Running session trashed on close
- **GIVEN** a pane is `Running` and its Close Dialog shows "Phiên vẫn đang chạy."
- **WHEN** the user chooses "Đóng và chuyển vào Thùng rác"
- **THEN** the session ends, the pane closes and the history is moved to the trash
