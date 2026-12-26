# machine-card Specification

## Purpose
TBD - created by archiving change add-machine-metrics. Update Purpose after archive.
## Requirements
### Requirement: Machine Card (SRS-FR-250)
While the Sidebar is shown, the system SHALL show a "Máy này" card with CPU load, memory use, system disk use and CPU and SSD temperatures, refreshed every 15 seconds.

Traces: SRS-FR-250 ← BR-20 ← BO-06

The card sits under the Account Card at the Sidebar foot, with the host name beside "Máy này". The CPU row shows the temperature and the load since the previous reading; RAM and the system disk show used / total in GB (2^30 bytes, one decimal) over a bar. The disk row is named after the Windows system drive ("Ổ C"). The machine is read only when the window asks, every 15 seconds while the Sidebar is shown and the window is visible.

#### Scenario: Card with its readings
- **GIVEN** a reading of CPU 61 °C at 23%, memory 11 of 16 GB, system disk C: 330 of 476 GB
- **WHEN** the Sidebar is shown
- **THEN** the card under the Account Card shows "Máy này", "61°C", "23%", "RAM", "11.0 / 16.0 GB", "Ổ C" and "330.0 / 476.0 GB"

#### Scenario: Refreshed every 15 seconds
- **GIVEN** the card shows memory 11.0 / 16.0 GB
- **WHEN** 15 seconds pass and the next reading has memory 12 of 16 GB
- **THEN** the card shows "12.0 / 16.0 GB" without any action

#### Scenario: Not read while hidden
- **GIVEN** the Sidebar is hidden, or the window is not visible
- **WHEN** 15 seconds pass
- **THEN** the machine is not read

#### Scenario: First reading has no load yet
- **WHEN** the first reading after the app starts arrives
- **THEN** the CPU load shows "—" and the other values show

### Requirement: Missing machine value (SRS-FR-251)
If a machine value cannot be read without administrator rights, then the system SHALL show "chưa có" for it.

Traces: SRS-FR-251 ← BR-20 ← BO-06

On Windows the temperatures need administrator rights (A-20), so the app does not read them. On macOS a temperature no sensor gives without administrator rights shows "chưa có".

#### Scenario: Windows without administrator rights
- **GIVEN** the app runs on Windows
- **WHEN** the card shows
- **THEN** the CPU temperature and "SSD" show "chưa có" and the load, RAM and disk rows still show

#### Scenario: A value the machine does not give
- **GIVEN** the system disk cannot be read
- **WHEN** the card shows
- **THEN** the disk row shows "chưa có" and the other rows show

### Requirement: Machine warning colour (SRS-FR-252)
When CPU temperature reaches 85 °C or memory or disk use reaches 90%, the system SHALL show that bar in the warning colour.

Traces: SRS-FR-252 ← BR-20 ← BO-06

The whole row takes the warning colour, as an Account Card usage row does from 80%.

#### Scenario: Hot CPU
- **GIVEN** a CPU temperature of 86 °C
- **WHEN** the card shows
- **THEN** the CPU row is in the warning colour

#### Scenario: Memory at 90%
- **GIVEN** memory used is 90% of the total and the disk 89%
- **WHEN** the card shows
- **THEN** the RAM row is in the warning colour and the disk row is not

#### Scenario: Below the threshold
- **GIVEN** memory used is 89% of the total
- **WHEN** the card shows
- **THEN** the RAM row uses the normal colour

