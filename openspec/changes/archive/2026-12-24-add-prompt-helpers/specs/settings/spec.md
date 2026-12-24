## ADDED Requirements

### Requirement: Edit Quick Prompts (SRS-FR-208)
When the user saves Quick Prompts in Settings, the system SHALL keep up to 20 of them across launches.

Traces: SRS-FR-208 ← BR-12 ← BO-05

The Settings Page has a Lệnh nhanh group: a field with Thêm, and each saved prompt with Sửa and Xoá. Thêm adds the field's text at the end and is disabled while the field is blank or 20 prompts are saved. Sửa edits a prompt in place, with Lưu and Huỷ. Each change is saved at once; the list on screen and the chips change only after the save succeeded, and a failed save says that saving failed and keeps the typed text. A blank prompt is never saved.

#### Scenario: Kept across launches
- **GIVEN** the user added "Chạy test" in Lệnh nhanh
- **WHEN** the app is relaunched
- **THEN** Lệnh nhanh lists "Chạy test" and Chat shows its chip

#### Scenario: At most 20
- **GIVEN** 20 Quick Prompts are saved
- **WHEN** the user types a 21st in the field
- **THEN** Thêm is disabled

#### Scenario: Edit and remove
- **GIVEN** the Quick Prompts "a" and "b"
- **WHEN** the user changes "a" to "c" with Sửa and Lưu, then presses Xoá on "b"
- **THEN** Lệnh nhanh lists only "c", also after a relaunch

#### Scenario: Save fails
- **GIVEN** the settings file cannot be written
- **WHEN** the user presses Thêm with "Chạy test"
- **THEN** Lệnh nhanh shows that saving failed, the list is unchanged and the field still holds "Chạy test"

#### Scenario: Old settings file
- **GIVEN** a `settings.json` written before Quick Prompts existed
- **WHEN** the app reads it
- **THEN** the Quick Prompts are empty and the other settings are kept
