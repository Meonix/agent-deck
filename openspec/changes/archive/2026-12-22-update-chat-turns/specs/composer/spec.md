## ADDED Requirements

### Requirement: Context ring (SRS-FR-220)
The system SHALL show the share of context used as a ring with its percentage in the Composer.

Traces: SRS-FR-220 ← BR-11 ← BO-05

A 16px ring with "N%" sits just before Stop and Send. The share comes from Claude Code's status line input. The ring is green under 50%, amber from 50% and red from 80%. It is hidden until Claude Code has reported a share, and after `/clear` until it reports again.

#### Scenario: Forty-two percent
- **GIVEN** Claude Code reported 42% of the context used
- **WHEN** the user looks at the Composer
- **THEN** a ring reads "42%" next to Send

#### Scenario: Nearly full
- **WHEN** Claude Code reports 85%
- **THEN** the ring reads "85%" in red

#### Scenario: Not reported yet
- **GIVEN** a new session before Claude Code reported any share
- **WHEN** the user looks at the Composer
- **THEN** no ring is shown
