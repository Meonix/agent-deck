## Why

BR-04: a session opened in a folder Claude Code has not seen stops at Claude Code's folder trust box until the user answers it. SRS-FR-197 (CR-028, CR-032) asks the app to accept that box once when it shows within 10 seconds of the start, as agent-deck-remote's `trust_prompt.rs` does, except for a folder that declares hooks, permissions or MCP servers: there the box stays for the user, as the Approval Strip "Tin cậy folder này?" the app already shows.

## What Changes

- New Rust module `trust_accept.rs`, after remote's `trust_prompt.rs`: recognises the trust box on the pane's own virtual screen, in both the 2.1.332 layout and the 2.1.358 one (title "Trust this folder?", lower-case footer, no question line), then sends `Down` (at most 3) until "Yes, I trust this folder" is selected and `Enter` once, paced so Claude Code is listening. Only within 10 seconds of the session's start.
- `folder_declares(dir)`: the folder declares hooks, permissions or MCP when `.claude/settings.json` or `.claude/settings.local.json` has a `hooks` or `permissions` key, or `.mcp.json` has at least one server; a file that exists but cannot be read or parsed counts as declaring.
- Each Claude Code session (opened, resumed or reopened) gets the watch only when its folder declares nothing; the pane's output and its `look_again` timer drive it, and it writes through the pane's own keys.
- Giving up without `Enter` leaves one diagnostics line (why, how many `Down`), never the screen.
- A trust box the app does not answer shows as today: Approval Strip with Tin cậy / Thoát.

## Non-Goals

- Changing the Approval Strip for the trust box, or its labels.
- Trusting a folder ahead of time by writing Claude Code's own config.
- Reading hooks or MCP from the user's own `~/.claude` settings or from parent folders; only the session's folder decides (SRS-FR-197).
- The macOS screen of the box: not measured here; a different layout is not recognised, so nothing is sent and the strip shows.
- Home Terminal and Pane Shell: they run no Claude Code session.

## Success Criteria

- SC-1: a session opened in a new folder with no hooks, permissions or MCP reaches "Sẵn sàng" with no key from the user; one `Enter` was written.
- SC-2: a session in a folder whose `.claude/settings.json` has `hooks` gets no key; the Approval Strip "Tin cậy folder này?" shows.
- SC-3: a trust box that first shows 10 seconds or more after the start gets no key.
- SC-4: a permission box or any other screen gets no key, and `Enter` is never written twice in one session.

## Capabilities

### New Capabilities

- `folder-trust`: answering Claude Code's folder trust box at session start (SRS-FR-197).

### Modified Capabilities

None.

## Impact

- Rust: new `src-tauri/src/trust_accept.rs`; `pane_status.rs` (`StatusTracker` holds the watch, `output` and `look_again` step it); `pane_commands.rs` (`PtySpawner` installs it after spawn with the pane's `QueuedKeys`); `lib.rs`.
- Fixture: the trust box as Claude Code 2.1.358 draws it on Windows, captured in a scratch config with no prompt sent.
- Window: `claudeScreenText.ts`/`dialogScreen.ts` read the folder of the 2.1.358 box for the strip (heading "Trust this folder?", path wrapped under `│`).
