## Why

BR-11 (BO-05) has the user follow and drive a session from Chat. CR-027 (SRS v1.24) asks for Chat to work as in agent-deck-remote: today it shows every tool call as its own card, replies as plain text, no thinking, no turns, the share of context inside the Activity Bar and the newest running tool only. A long turn is a wall of cards and the final answer is hard to find.

## What Changes

- Replies render as GitHub-flavoured markdown; code blocks have a copy button; a prompt that starts with /command shows that command as a chip; thinking shows "Đã nghĩ N giây" (SRS-FR-149). Long conversations draw only the rows in view.
- Consecutive tool calls, results and thinking between two texts of Claude are one closed group that counts the calls by kind, e.g. "Chạy 3 lệnh, đọc 2 file" (SRS-FR-216).
- A finished turn folds its steps into "Làm trong 2m 10s" above its final answer (SRS-FR-217).
- Each final answer has a copy button, its time and a button back to the start of the turn (SRS-FR-218).
- "Về tin mới nhất" shows while the list is not at its end (SRS-FR-219).
- The share of context moves out of the Activity Bar into a ring with its percentage in the Composer (SRS-FR-220, SRS-FR-152, SRS-FR-189).
- The Activity Bar shows the oldest running tool with its seconds and "+N" other tools, and one row per running subagent (SRS-FR-152).
- Opening a tool call whose result has images shows them, with full-screen zoom; an image over 10 MB says "Ảnh quá 10 MB" (SRS-FR-222).
- Rust sends what this needs: the time of each entry, thinking with its duration, the end of each turn with its duration, the image count of each result, start times of running tools, subagent rows; a new command reads one image of a result.
- New packages, the ones agent-deck-remote uses: `react-markdown`, `remark-gfm`, `virtua`.

Dropped: one card per tool call, plain-text replies, the context share in the Activity Bar, the newest-tool-only Activity Bar, "[ảnh]" in place of an image, the 40px follow distance.

## Non-Goals

- Links in markdown do not open: the webview has no opener, and a click must not navigate the app. They show as text with the address on hover. → /ba-change if links should open in the browser.
- Subagent rows carry no token count (agent-deck-remote reads it from the terminal footer).
- Handoff, next-step buttons, quoting and phone layouts of agent-deck-remote (other backlog items or out of scope).
- The ring's "used/size" popup of agent-deck-remote.

## Success Criteria

- SC-1: a reply with a markdown table shows a table; its code block has a copy button that puts the code on the clipboard.
- SC-2: 3 Bash calls then Read a.ts, b.ts, a.ts between two texts → one closed line "Chạy 3 lệnh, đọc 2 file"; opening it lists the 6 calls.
- SC-3: a turn that took 130 s and has finished shows "Làm trong 2m 10s" above its answer, which has a copy button, its time and "Về đầu lượt".
- SC-4: scrolled up → "Về tin mới nhất" shows; at the end it does not.
- SC-5: 42% context → the Composer shows a ring "42%"; the Activity Bar has no context part.
- SC-6: three running tools, the oldest Bash `npm test` started 12 s ago → the Activity Bar reads "Bash npm test · 12s · +2".
- SC-7: opening the Read of a PNG shows the image; the image opens full screen and closes with Esc.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `chat-view`: SRS-FR-149, SRS-FR-152, SRS-FR-189 changed; SRS-FR-216, SRS-FR-217, SRS-FR-218, SRS-FR-219, SRS-FR-222 added.
- `composer`: SRS-FR-220 added.

## Impact

- Rust: `transcript.rs` (ChatItem fields and kinds, image reading), `activity.rs` (tool order, start times, subagent rows), a new `chat_image` command in `pane_commands.rs`, `lib.rs`.
- UI: `chatState.ts`, `ChatView.tsx` split into list, message, steps, turn and image parts, `ActivityBar.tsx`, `Composer.tsx`, `labels.ts`, `index.css`, `api/sessions.ts`, their tests. `useDialog.ts` keeps reading `ChatEntry` tool entries.
- package.json: `react-markdown` ^10.1.0, `remark-gfm` ^4.0.1, `virtua` ^0.54.2.
