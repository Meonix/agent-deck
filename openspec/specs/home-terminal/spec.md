# home-terminal Specification

## Purpose
TBD - created by archiving change add-home-terminal. Update Purpose after archive.
## Requirements
### Requirement: Home Terminal panel (SRS-FR-225)
When the user chooses Terminal in the Sidebar, the system SHALL show or hide a bottom panel running one shell in the user's home folder.

Traces: SRS-FR-225 ← BR-05 ← BO-01

The shell is PowerShell in `%USERPROFILE%` on Windows and the user's login shell (`$SHELL -l`) in `~` on macOS. It belongs to no pane and no session. The panel sits under the Pane Grid and never covers the Sidebar. The Terminal toggle reports whether the panel is shown. Showing the panel gives its shell the keyboard.

#### Scenario: First press opens a shell in the home folder
- **GIVEN** the Home Terminal has never been shown since launch
- **WHEN** the user chooses Terminal in the Sidebar
- **THEN** a panel appears under the Pane Grid with a shell prompt
- **AND** typing `ls` and Enter lists the home folder

#### Scenario: Second press hides the panel
- **GIVEN** the Home Terminal panel is shown
- **WHEN** the user chooses Terminal again
- **THEN** the panel is no longer visible and the Pane Grid takes its height back

#### Scenario: Default shell of the platform
- **GIVEN** the app runs on Windows
- **WHEN** the Home Terminal starts its shell
- **THEN** it runs PowerShell in `%USERPROFILE%`
- **AND** on macOS it runs the user's login shell in `~`

#### Scenario: Shell fails to start
- **GIVEN** the shell cannot be started
- **WHEN** the user chooses Terminal
- **THEN** the panel shows "Không khởi động được shell"

### Requirement: Resize the Home Terminal (SRS-FR-226)
When the user drags the panel edge or presses ArrowUp, ArrowDown, Home or End on it, the system SHALL set the panel height between 20% and 80% of the window and keep it across launches.

Traces: SRS-FR-226 ← BR-05 ← BO-01

ArrowUp and ArrowDown change the height by 5 percentage points. Home sets 20%, End sets 80%. A panel never resized opens at 35%.

#### Scenario: ArrowUp grows the panel by 5%
- **GIVEN** the Home Terminal panel is shown at 35% of the window
- **WHEN** the user focuses its top edge and presses ArrowUp
- **THEN** the panel is 40% of the window

#### Scenario: End and Home jump to the limits
- **GIVEN** the Home Terminal panel is shown at 40%
- **WHEN** the user presses End on its top edge
- **THEN** the panel is 80% of the window
- **AND** pressing Home then makes it 20%

#### Scenario: Height stays within the limits
- **GIVEN** the panel is at 80%
- **WHEN** the user presses ArrowUp or drags the edge above 80%
- **THEN** the panel stays at 80%

#### Scenario: Height survives a relaunch
- **GIVEN** the user set the panel to 20% and quit the app
- **WHEN** the user launches the app and chooses Terminal
- **THEN** the panel opens at 20% of the window

### Requirement: Home Terminal keeps running (SRS-FR-227)
While the Home Terminal is hidden, the system SHALL keep its shell running.

Traces: SRS-FR-227 ← BR-05 ← BO-01

Showing the panel again shows the same shell, with the output it printed while hidden. It does not start a second shell.

#### Scenario: Hidden shell keeps running
- **GIVEN** the Home Terminal runs `ping localhost`
- **WHEN** the user chooses Terminal to hide the panel, then chooses Terminal again
- **THEN** the panel shows the same shell with ping still printing
- **AND** only one shell was started

