## 1. Backend

- [x] 1.1 `usage.rs` store from Claude Code's status line input (SRS-FR-241, SRS-FR-242)
- [x] 1.2 `UsageWarnings` with `usage-warned.json`, active profile only (SRS-FR-243)
- [x] 1.3 `UsageBoard`: view, event `usage`, command `usage`, after `choose_profile` (SRS-FR-241, SRS-FR-243)
- [x] 1.4 Pane status line sink feeds the board with the session's profile (SRS-FR-241)

## 2. Window

- [x] 2.1 `usage` and `onUsage` on `SessionsClient` and fakes
- [x] 2.2 `useUsage`: view, toast per warning, refresh after a reset (SRS-FR-241, SRS-FR-243)
- [x] 2.3 Account Card usage rows, "Chưa có số liệu", warning colour, reset time (SRS-FR-241, SRS-FR-242, SRS-FR-244)

## 3. Verify

- [x] 3.1 Real app with the fake model sending rate-limit headers (SC-6), other SCs as far as it reaches — ran: Claude Code 2.1.358 on an API key sends no `rate_limits` in the status line input even with the headers, so the card stayed at "Chưa có số liệu"; SC-1 to SC-5 are shown by unit tests only
