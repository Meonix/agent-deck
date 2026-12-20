## MODIFIED Requirements

### Requirement: Folder Menu (SRS-FR-143)
When the user chooses ⋯ on a workspace row, the system SHALL show the Folder Menu with Chép đường dẫn and Bỏ folder.

Traces: SRS-FR-143 ← BR-01 ← BO-02

Tạo folder con joins the menu with backlog item 51 (SRS-FR-228).

#### Scenario: Menu of a workspace with open sessions
- **GIVEN** `mokairo` has a pane open
- **WHEN** the user chooses ⋯ on the row `mokairo`
- **THEN** the Folder Menu shows the two items Chép đường dẫn and Bỏ folder
- **AND** it has no item Xem file

#### Scenario: Menu of a workspace in Folder khác
- **GIVEN** the group "Folder khác (1)" is open and holds `notes`
- **WHEN** the user chooses ⋯ on the row `notes`
- **THEN** the Folder Menu shows Chép đường dẫn and Bỏ folder for `notes`

#### Scenario: Bỏ folder on a workspace with open panes
- **GIVEN** `mokairo` has 2 open panes
- **WHEN** the user chooses Bỏ folder in its Folder Menu
- **THEN** `mokairo` stays in the Folder Tree
- **AND** the message "Đóng các phiên đang mở của folder này trước" is shown (SRS-FR-006)

#### Scenario: Closed with Esc
- **GIVEN** the Folder Menu of `mokairo` is open
- **WHEN** the user presses Esc
- **THEN** the menu closes, nothing is removed or copied, and focus returns to the ⋯ of `mokairo`
