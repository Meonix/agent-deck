# week-usage Specification

## Purpose
TBD - created by archiving change add-week-usage. Update Purpose after archive.
## Requirements
### Requirement: Usage windows (SRS-FR-241)
The system SHALL show for the active profile the used share and reset time of the 5-hour and the weekly usage window, from the newest status line report.

Traces: SRS-FR-241 ← BR-18 ← BO-06

The numbers come from `rate_limits.five_hour` and `rate_limits.seven_day` of the status line input of each session, kept for that session's profile. A share is rounded to a whole percent from 0 to 100. Within one window, identified by its reset time give or take one hour, the share never goes down; a report with a reset time more than one hour later replaces the window. A reset time more than six hours ahead (5-hour) or eight days ahead (week) is ignored. A window whose reset time has passed is not shown. Choosing a row shows "Đặt lại lúc <HH:MM>" for 5 giờ and "Đặt lại lúc <HH:MM DD/MM>" for Tuần.

#### Scenario: Both windows reported
- **GIVEN** Mặc định is active
- **WHEN** a session on Mặc định reports five_hour 34.4% and seven_day 61%
- **THEN** the Account Card shows "5 giờ 34%" and "Tuần 61%"

#### Scenario: Reset time on choosing a row
- **GIVEN** the card shows "5 giờ 34%" with a reset time of 14:30
- **WHEN** the user chooses that row
- **THEN** it shows "Đặt lại lúc 14:30"

#### Scenario: An older number of the same window
- **GIVEN** the weekly window shows 40%
- **WHEN** a session reports 25% with the same reset time
- **THEN** the card still shows "Tuần 40%"

#### Scenario: A new window
- **GIVEN** the weekly window shows 90%
- **WHEN** a session reports 2% with a later reset time
- **THEN** the card shows "Tuần 2%"

#### Scenario: A reset time too far ahead
- **WHEN** a session reports a weekly reset time more than eight days ahead
- **THEN** the report changes nothing

### Requirement: No usage data (SRS-FR-242)
If no usage report has arrived for the active profile, the system SHALL show "Chưa có số liệu" instead of a number.

Traces: SRS-FR-242 ← BR-18 ← BO-06

Numbers are kept only while the app runs.

#### Scenario: Nothing reported since launch
- **GIVEN** the app has just started
- **WHEN** no session on the active profile has reported
- **THEN** the Account Card shows "Chưa có số liệu"

#### Scenario: Another profile's numbers are not shown
- **GIVEN** Mặc định is active and has no report
- **WHEN** a session on p2 reports five_hour 50%
- **THEN** the Account Card still shows "Chưa có số liệu"
- **AND** after the user makes p2 active the card shows "5 giờ 50%"

### Requirement: Usage warning (SRS-FR-243)
When a usage window of the active profile reaches 80%, the system SHALL show one in-app warning for that window.

Traces: SRS-FR-243 ← BR-18 ← BO-06

The warning is a toast "Đã dùng <n>% hạn mức 5 giờ · đặt lại lúc <HH:MM>" or "Đã dùng <n>% hạn mức tuần · đặt lại lúc <HH:MM DD/MM>". Each profile and window is warned once per period; the reset time of the last warned period is kept in `usage-warned.json` in the app data folder, and a reset time within one hour of it counts as the same period. A window that is already at 80% or more when its profile becomes active is warned then.

#### Scenario: Reaching 80%
- **GIVEN** the 5-hour window of the active profile shows 78%
- **WHEN** a session reports 80% in the same window
- **THEN** one toast says "Đã dùng 80% hạn mức 5 giờ · đặt lại lúc 14:30"

#### Scenario: Higher in the same window
- **GIVEN** the 5-hour window was warned at 80%
- **WHEN** a session reports 90% in the same window
- **THEN** no toast is shown

#### Scenario: After a restart
- **GIVEN** the 5-hour window was warned and the app restarted
- **WHEN** a session reports 85% in the same window
- **THEN** no toast is shown

#### Scenario: The next window
- **GIVEN** the last 5-hour window was warned
- **WHEN** a session reports 80% with the next reset time
- **THEN** one toast is shown

### Requirement: Account Card usage (SRS-FR-244)
The system SHALL show at the bottom of the Sidebar an Account Card with the active profile and one bar per usage window, in the warning colour from 80%.

Traces: SRS-FR-244 ← BR-18 ← BO-06

The profile row keeps opening the profile list (SRS-FR-234). Each usage row holds the name, a bar filled to its share and the share; a row at 80% or more takes the warning background and text colour.

#### Scenario: Weekly window over the threshold
- **WHEN** the weekly window shows 82%
- **THEN** the row "Tuần 82%" is in the warning colour

#### Scenario: Below the threshold
- **WHEN** the weekly window shows 79%
- **THEN** the row "Tuần 79%" is in the normal colour

