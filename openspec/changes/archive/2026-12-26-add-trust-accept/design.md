## Context

Claude Code stops at its folder trust box in a folder it has not trusted; no hook runs before the box is answered (measured in add-status-board). The app already reads the box off the screen in the window (`dialogScreen.ts` `trust`, `useDialog.ts` `deliverTrust`) and shows it as an Approval Strip with Tin cậy / Thoát; that stays as the fallback. agent-deck-remote answers the box in Rust (`server/src/trust_prompt.rs`): it parses the box's own lines, waits 1 s after the box shows, sends `Down` (`ESC [ B`) at most 3 times with 700 ms between them while "No" is selected, and sends `Enter` once "Yes" has stayed selected for 300 ms, all within 10 s, and logs one line when it gives up. In agent-deck every Claude Code pane has a `StatusTracker` (`pane_status.rs`) that owns the pane's `PaneScreen` (vt100) and is fed every output chunk by `ChannelSink::output`, which also schedules `look_again` when `output` asks for it. Keys reach the pane through `QueuedKeys` (`pane_commands.rs`). GATE 1 chose this Rust side (approach A); CR-032 added the folder rule.

Measured on 2026-12-26, Windows 11, Claude Code 2.1.358 (the installed version; the pinned tested one is 2.1.332), scratch config with onboarding done, scratch folder, no prompt sent: the box is drawn as a rule, "Trust this folder?", the folder path (wrapped with a "│" gutter at 60 columns), "Files here can run code without asking. Learn more", "❯ No, exit" over "  Yes, I trust this folder", and "enter to confirm · esc to cancel". It shows about 0.3 s after spawn; one Down moved the selection to "Yes" within 35 ms. It no longer has remote's heading "Accessing workspace:" nor the question "Is this a project you created or one you trust?", and the footer is lower case, so remote's parser would not match it.

## Goals / Non-Goals

Goals: SRS-FR-197 as baselined in SRS v1.29; same box parsing and pacing as remote; no key ever sent to a screen that is not the trust box. Non-goals: see proposal.

## Decisions

- **D1 Module `trust_accept.rs`**, ported from remote's `trust_prompt.rs`: `parse(screen) -> Option<Found { yes_selected }>`: a title line (`Trust this folder?` or `Accessing workspace:`), below it a footer line equal to `enter to confirm · esc to cancel` ignoring case that is the last line on screen (words quoted in a conversation sit above the input box), and between them the two choices one directly under the other in the box's indentation (`❯ No, exit` / `  No, exit` over `❯ Yes, I trust this folder` / `  Yes, I trust this folder`). Remote's question check is dropped because 2.1.358 has no question line; title, footer and the adjacent pair together still match no other box and `TrustWatch` with `step(screen, now) -> Step { key, wake_in, note }`: the key to write now, in how many ms to step again, and the give-up line (D6). Pacing constants as remote: `WINDOW 10 s`, `SETTLE 1000 ms`, `RETRY 700 ms`, `HOLD 300 ms`, `MAX_DOWNS 3`. Time is passed in (ms), so tests need no clock.
- **D2 The 10 s window** counts from the moment the watch is installed, right after the Claude Code process is spawned. The box must first be seen before the deadline; once Enter is sent, or the deadline passes, the watch is done for the session's life (SC-4).
- **D3 Folder rule** `folder_declares(dir: &Path) -> bool`: `.claude/settings.json` and `.claude/settings.local.json` → object with key `hooks` or `permissions`; `.mcp.json` → `mcpServers` object with at least one entry. A missing file declares nothing; a file that exists but fails to read or parse declares (SRS-FR-197). Read once, when the session is spawned, from the folder the process starts in.
- **D4 Wiring.** `StatusTracker` gets `trust: Option<(TrustWatch, Box<dyn Keys>)>` inside `Tracked`, installed by `PtySpawner` right after a Claude Code process spawns and only when `folder_declares` is false. `output()` feeds the screen as today, then steps the watch on `screen.text()`; a key is written through the pane's `QueuedKeys`. `output` already returns ms to call `look_again`; it also returns the watch's `wake_in` (the next pacing moment) so the box is answered with no further output. `look_again` steps the watch too and now returns the next `wake_in`, so the look-again thread keeps waking while the watch runs (at most the 10 s window). The tracker remembers when the wake-up it asked for comes (`trust_due`) and asks for no other one that would come later, so one look-again loop runs at a time.
- **D5 Window.** The strip reads the box's folder under either title (`TRUST_HEADINGS`, same two as D1), joining a path wrapped onto `│` rows. The strip may show for about 1.3 s before the box goes; once the box leaves the screen `useDialog` drops it as for any dialog. Any key the user sends to the pane (Term or the strip) ends the watch for good, so a user's "Thoát" is never turned back into "Yes"; what the terminal answers by itself (cursor report, focus, attributes, colours) does not count.
- **D6 Give-up note**: when the watch ends without Enter after the box was seen (deadline, write error), one `diag::warn("trust", …)` line: why, Downs sent, what was selected; never the screen text.

## Test seams

- `parse` on fixture screens: the trust box as Claude Code 2.1.358 draws it on Windows at 120 and 60 columns (captured, task 1.1, path replaced), with "Yes" selected, the 2.1.332 layout (existing `trust` fixture), a permission box, the idle screen, a conversation that quotes the box's words.
  bắt: a wrong box recognised, the selected choice read wrong. sót: macOS layout (not measured).
- `TrustWatch::step` with times passed in: no key before 1 s; Down while "No" is selected, not again before 700 ms, never a 4th; Enter after "Yes" held 300 ms, once; nothing when the box first shows at 10 s or later; nothing after done; `wake_in` points at the next pacing moment.
  bắt: double Enter, keys to a box shown late, missing wake-up. sót: Claude Code ignoring a key → the real-app run.
- `folder_declares` on temp folders: none; hooks; permissions in local settings; one MCP server; empty `mcpServers`; only `model`; invalid JSON; a settings path that is a folder (unreadable).
  bắt: a declaring folder auto-trusted. sót: none beyond the three files.
- `StatusTracker` with a recording `Keys`: trust box bytes fed at +2 s → Down…Enter written in order through `output`/`look_again`; no watch installed → nothing written; box at +11 s → nothing.
  bắt: wiring, wake-up through `look_again`. sót: `PtySpawner` install → the real-app run.
- Real app on Windows (scratch config, fake model, no prompt sent): a new scratch folder → box answered, pane "Sẵn sàng"; a scratch folder with `.claude/settings.json` `{"hooks":{}}` → strip "Tin cậy folder này?" stays.

## Risks / Trade-offs

- [Claude Code changes the box's words] → `parse` fails, nothing is sent, the strip shows; the version pin check (`claude_version.rs`) asks for a new fixture on a new version.
- [A key lands after the box went] → keys go only while the box is parsed on the current screen, so a late key can only follow a redraw of the same box.
- [Pacing on a slow machine] → remote's values; 3 Downs over at least 2.4 s fit in the 10 s window.
