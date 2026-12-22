## Context

Chat today: `transcript.rs` tails the transcript and sends `ChatItem`s (prompt, reply, tool, result) over the pane channel (`pane_chat.rs`, chunks of 500); `chatState.applyChat` keeps a flat `ChatEntry[]` with results joined to their calls; `ChatView` draws one bubble, text or `ToolCard` per entry. `activity.rs` builds the Activity Bar from hook events and the status line. `useDialog.ts` reads the tool entries to spot a pending dialog.

agent-deck-remote does the same job in `web/src/chat` (`turns.ts` buildTurns, `StepsView`, `TurnLines`, `MessageView`, `CallImages`, `ImageViewer`, `ContextRing`, `ChatList` on `virtua`), fed by its server's `transcript.rs`. This change ports that behaviour, the SRS wording winning where the two differ.

## Goals / Non-Goals

**Goals:** SRS-FR-149, 152, 189, 216, 217, 218, 219, 220, 222 as written. **Non-Goals:** see proposal.

## Decisions

### D1 Rust sends facts, the window builds turns
`ChatItem` gains `time` (the record's ISO timestamp) on prompt, reply and tool; a `thinking` item with `durationMs` (the record's `thinkingDurationMs`); a `turnEnd` item with `durationMs` from `system`/`turn_duration` records; `images` (count of supported image blocks) on result. Grouping, folding and labels are pure TypeScript (`chatTurns.ts`: `buildTurns`, `groupSentence`, `formatElapsed`), as in agent-deck-remote, so they are tested without a transcript. `ChatEntry` keeps its tool entries, so `useDialog` does not change.

### D2 Turns, groups, answers (agent-deck-remote `turns.ts`)
A turn starts at a prompt (output before any prompt starts a turn with none). Thinking and tool calls following each other join one steps block; a text starts a new block. The answer is the text blocks after the last block with a call. A turn is finished at its `turnEnd` or the next prompt. Fold when finished, with a tool call before the answer, an answer and a known time (Rust sends a time on every prompt and reply, so a missing time means a damaged record), and not held; held = it finished while the list was scrolled up, cleared at the end.

### D3 Markdown
`react-markdown` 10 + `remark-gfm`, no raw HTML, components override `img` (text "[ảnh: alt]"), `a` (a span with `title` = href, no navigation) and `pre`/`code` (code block with language and Copy). User prompts stay plain text with the command chip.

### D4 Virtual list
`virtua` `VList`, one row per prompt, steps block, folded turn line, answer text and answer footer; follow the end within 24px; "Về đầu lượt" scrolls to the prompt row's index; "Về tin mới nhất" to the last index. Tests run in jsdom, which has no layout: a test helper gives the scroller and each row a fixed height through a fake `ResizeObserver` and keeps `scrollTop`, as agent-deck-remote's `web/src/test/layout.ts` does.

### D5 Activity
`Tool` keeps `started_at` (epoch ms); the snapshot sends the oldest tool, `toolStartedAt`, `toolsMore`, and `agents: [{id, type, description, startedAt}]` from SubagentStart (`agent_type`) with the description of the first running main-thread Agent/Task call of that `subagent_type` not yet taken; subagents known only from `background_tasks` have type "subagent", no time. Counts of shells, monitors, workflows stay; `subagents` count stays for Background. The window ticks seconds once a second from `startedAt`.

### D6 Context ring
The status line's `used_percentage` (already parsed) feeds `ContextRing` in the Composer; thresholds 50 / 80 from agent-deck-remote `ContextRing.tsx`; the Activity Bar drops its context part.

### D7 Images
New command `chat_image(paneId, toolUseId, index)` re-reads the pane's transcript, finds the `tool_result` of that call, decodes its n-th image block (png, jpeg, gif, webp) and returns a data URL; over 10 485 760 bytes → `too_large`, not there → `not_found`. The viewer is a full-screen layer with Đóng / Thu nhỏ / Phóng to (×2), wheel zoom, drag to pan, Esc.

## Test seams

- Rust `transcript` parse of fixture lines: `time`, `thinking` + duration, `turnEnd` + duration, `images` count; existing parse tests stay.
- Rust image reader (transcript path, call id, index) → bytes / `too_large` / `not_found`.
- Rust `Activity::apply_hook` + snapshot: oldest tool, start time, `toolsMore`, agent rows with description, Background counts.
- TS pure: `buildTurns`, `groupSentence`, `formatElapsed`, `contextTone`; `applyChat` with the new kinds.
- RTL on `ChatView` with `ChatState` fixtures: markdown, code copy, chip, thinking, group, single call, fold, answer footer, newest button, images (fake image loader), viewer.
- RTL on `ActivityBar` (fake clock) and `Composer` ring.
- Real app with the fake model: SC-1 to SC-7 where the fake model can produce them.

## Risks / Trade-offs

- [`virtua` in jsdom draws no rows] → the D4 layout helper; App-level tests that read Chat text use it too.
- [Bundle grows with react-markdown] → same as agent-deck-remote; acceptable for a desktop app.
- [Description matched by subagent type may pick the wrong Agent call when two of one type start together] → both rows then show one of the two descriptions; the type and time stay right.
- [Claude Code drops `turn_duration` or `thinkingDurationMs` in a later version] → turns fall back to prompt-to-answer time, thinking to "Đã nghĩ".
