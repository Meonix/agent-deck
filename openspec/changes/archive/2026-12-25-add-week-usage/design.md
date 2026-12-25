## Context

CR-027 brings agent-deck-remote's usage over: `server/src/usage.rs` (`UsageStore`: per profile and window, never down within a window, reset-ahead bound, hidden after reset), `push/usage_warning.rs` (`usage-warned.json`, once per window within one hour of tolerance, warning level 80) and `web/src/pages/Usage.tsx` (rows with a bar, press for the reset time). In agent-deck each session's status line already posts Claude Code's status line input to the app (`hooks::status_line_command`); `activity::StatusLineSink` reads `context_window.used_percentage` from it for the pane. Since item 60 the spawner knows the session's profile (`RunProfile`). The UI follows `design/agent-deck/cr027/design.html` (Account Card: profile row, then "5 giờ" and "Tuần" rows; "Chưa có số liệu"; toast "Đã dùng 80% hạn mức 5 giờ · đặt lại lúc 14:30"). Claude Code 2.1.358 reads the `anthropic-ratelimit-unified-5h-*` and `-7d-*` response headers; whether it fills `rate_limits` under an API key login is not known yet (SC-6).

## Goals / Non-Goals

Goals: SRS-FR-241 to SRS-FR-244. Non-goals: see proposal.

## Decisions

- **D1 Store.** `usage.rs` ports `Window`, `UsageReport` (`used_percentage` alias), `Usage` and `UsageStore`, with two changes found in review: reset times within one hour count as one window, as the warnings already do, and a reset time with a fraction is read as whole seconds. `UsageStore::on_status_line(profile, input, now)` reads `input.rate_limits.five_hour` and `.seven_day` straight from Claude Code's input, since agent-deck posts that input unchanged.
- **D2 Feed.** `RunProfile` gains the profile id. The status line sink of a pane calls the activity as today and then the usage board with the pane's profile. One store for the app, in `AppState`.
- **D3 Warnings.** `UsageWarnings` ports remote's file and keys (`five_hour`, `week` for Mặc định; `p2/five_hour` for an added profile), but `due` takes the active profile only.
- **D4 Board.** `UsageBoard` holds the store, the warnings, `Profiles` and an `UsageOut` (Tauri: `app.emit("usage", view)`; tests: a recorder). `view()` = `{fiveHour, week}` of the active profile, each `{percent, resetsAt, warn}` or null; `warn` is set at 80% in Rust, so the row colour and the warning share one threshold. After a report from the active profile, and after `choose_profile`, it sends `{view, warnings}`, where `warnings` are the windows due. Command `usage` returns the view for the first paint.
- **D5 Window.** `SessionsClient.usage()` and `onUsage(cb)` (Tauri `listen("usage")`). `useUsage` keeps the view, shows each warning with `useToast`, and asks again when the earliest reset time passes so a passed window disappears. `AccountCard` becomes a box: the profile row button as today, then the usage rows or "Chưa có số liệu" once the first answer came; nothing before it. A row is a button with the name, a bar and the percent; choosing it toggles "Đặt lại lúc …" under it. A row with `warn`: `bg-approval-bg text-approval-foreground`, the bar fill in the current colour.
- **D6 Labels outside the SRS** (PO confirms at GATE 2): "5 giờ", "Tuần", "Đặt lại lúc <HH:MM>" (5 giờ) and "Đặt lại lúc <HH:MM DD/MM>" (Tuần), "Đã dùng <n>% hạn mức 5 giờ · đặt lại lúc <HH:MM>", "Đã dùng <n>% hạn mức tuần · đặt lại lúc <HH:MM DD/MM>".

## Test seams

- Rust `usage.rs`: remote's store tests (rounding, never down, new window, late report, reset passed, reset too far, two profiles), reading Claude Code's `rate_limits` input; warnings: once per window, same window within an hour, next window, restart from the file, unreadable file, only the active profile; board: report from the active profile sends view and warnings, from another profile sends nothing, choosing sends the new view with its due warnings.
- Rust `pane_commands.rs`: a status line post on a p2 session lands under p2.
- Window: Account Card rows, "Chưa có số liệu", warning colour from `warn`, reset time on choosing a row, toast once per event warning, a new view from `onUsage`, a passed window disappears.

## Risks / Trade-offs

- [Claude Code may send no `rate_limits` under an API key login] → unit tests use payloads in remote's shape; SC-6 tries rate-limit headers from the fake model and says so if Claude Code ignores them.
- [Two sessions of one profile report different numbers in one window] → the higher one wins, as in remote.
- [A report of a closed session's last state comes late] → same rule: within one window it cannot lower the number.
- [A warning is remembered before the window shows it] → a report at launch before the window listens loses that window's toast; panes start from the window, so this needs a session already reporting.
- [Two reports at once] → the board sends while it holds the warnings lock, so the window gets them in the order they were kept; the window drops a `usage` answer asked for before a newer event.
