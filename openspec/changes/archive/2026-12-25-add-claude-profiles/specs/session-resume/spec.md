## ADDED Requirements

### Requirement: Reopen a session of another profile (SRS-FR-240)
When the user resumes a session that belongs to a profile other than the active one, the system SHALL copy its conversation into the active profile before resuming.

Traces: SRS-FR-240 ← BR-17 ← BO-06

The Session Chooser lists the sessions of Mặc định and of every folder under `~/.claude-profiles`; a conversation held by several profiles is one row, from the copy with the newest activity, and deleting it moves every copy to the Trash. Resuming from a row or from a Stopped Card copies only that conversation's transcript, to the same relative path under the active profile's `projects` folder; a file already there is replaced only when it is an earlier part of the copy. The resumed session then runs on the active profile, and the Session Book records that profile.

#### Scenario: Resume a Mặc định session on p2
- **GIVEN** p2 is active and the session "Scaffold Tauri app" was made on Mặc định
- **WHEN** the user chooses its row in the Session Chooser
- **THEN** its transcript is copied into p2's `projects` folder
- **AND** a pane continues the conversation on p2 with its earlier messages shown

#### Scenario: Reopen from a Stopped Card after a switch
- **GIVEN** "Sửa login" stopped on Mặc định and p2 is active
- **WHEN** the user chooses "Mở lại" on its Stopped Card
- **THEN** the conversation is copied into p2 and continues on p2 in the same pane

#### Scenario: Continued again after more work elsewhere
- **GIVEN** p2 holds an earlier copy of the conversation and the session went on in Mặc định
- **WHEN** the user resumes it while p2 is active
- **THEN** p2's copy is replaced by the longer one and the session continues on p2

#### Scenario: The copy would overwrite another conversation
- **GIVEN** p2 holds a file for the same conversation that is not an earlier part of the session's transcript
- **WHEN** the user resumes the session while p2 is active
- **THEN** nothing is written and no session starts
- **AND** the window shows "Không mở được: p2 đã có một bản khác của hội thoại này"

#### Scenario: Same profile, no copy
- **GIVEN** p2 is active and the session was made on p2
- **WHEN** the user resumes it
- **THEN** no file is copied and the session continues on p2
