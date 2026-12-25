## Why

BR-18 (BO-06): the user sees how much of the 5-hour and the weekly Claude limit the active profile has used, and is told once when a limit reaches 80%. CR-027 brings this over from agent-deck-remote (`server/src/usage.rs`, `push/usage_warning.rs`, `web/src/pages/Usage.tsx`), where the warning is a push notification; here it is a warning inside the app. Today the Account Card shows only the profile, so the user learns of a limit when a turn stops.

## What Changes

- Every session's status line report, which already reaches the app, is read for `rate_limits.five_hour` and `rate_limits.seven_day` (`used_percentage`, `resets_at`) and kept per profile of that session (SRS-FR-241).
- Within one window a number never goes down; a report of a newer window replaces it; a reset time further ahead than the window plus one hour (5-hour) or one day (week) is ignored; a window whose reset time has passed is no longer shown (SRS-FR-241).
- The Account Card shows under the profile row one row per window of the active profile, "5 giờ 34%" and "Tuần 61%", each with a bar; choosing a row shows "Đặt lại lúc <time>" (SRS-FR-241, SRS-FR-244).
- With no report for the active profile since the app started, the card shows "Chưa có số liệu" (SRS-FR-242).
- A row at 80% or more takes the warning colour (SRS-FR-244).
- When a window of the active profile reaches 80%, the app shows one warning toast for that window; a window is warned once per profile and period, remembered across launches (SRS-FR-243).

## Non-Goals

- Keeping the numbers across launches (option C at GATE 1, not chosen): after a restart the card shows "Chưa có số liệu" until a session reports.
- Warnings or rows for a profile that is not active; its numbers are kept and appear when it becomes active.
- Push or system notifications (remote's push); other windows Claude Code may send (Opus, Sonnet, overage).
- The Limit Card and scheduled resume (backlog item 62), the Máy này card (item 64).
- macOS is not run in this change.

## Success Criteria

- SC-1: a session on the active profile reports `five_hour` 34.4% and `seven_day` 61% → the card shows "5 giờ 34%" and "Tuần 61%"; choosing "5 giờ" shows "Đặt lại lúc" with its reset time.
- SC-2: within the same window a later report of 25% keeps 40%; a report with the next reset time replaces 90% with 2%.
- SC-3: no report since launch for the active profile → the card shows "Chưa có số liệu"; a report from a p2 session while Mặc định is active leaves the card at "Chưa có số liệu".
- SC-4: the 5-hour window reaches 80% → one toast; 90% in the same window → none; after a restart, 85% in that window → none; the next window at 80% → one toast.
- SC-5: Tuần 82% → the Tuần row in the warning colour; 79% → the normal colour.
- SC-6: real app with the fake model: whether Claude Code 2.1.358 puts `rate_limits` into the status line input when the model answers with rate-limit headers under an API key login, and the card then shows the numbers; if it does not, this is reported as not proven on the real app.

## Capabilities

### New Capabilities

- `week-usage`: SRS-FR-241, SRS-FR-242, SRS-FR-243, SRS-FR-244.

### Modified Capabilities

None.

## Impact

- Rust, new: `usage.rs` (store, warnings, the board that tells the window).
- Rust, changed: `activity.rs` or `pane_commands.rs` (the status line sink also feeds the usage store with the session's profile), `profile_commands.rs` (choosing a profile tells the window its usage), `lib.rs` (state, command `usage`, event `usage`).
- Window: `api/sessions.ts` (`usage`, `onUsage`), `AccountCard.tsx`, a `useUsage` hook, `labels.ts`, `test/fakes.ts`.
- Data: new `usage-warned.json` in the app data folder.
