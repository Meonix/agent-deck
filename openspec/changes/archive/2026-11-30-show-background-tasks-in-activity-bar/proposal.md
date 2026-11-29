## Why

CR-026 (approved 2026-11-30, SRS v1.23) asks the Activity Bar to stay visible while a session is `Idle` with background work still running, and to count monitors and workflows too. Today the bar hides as soon as the turn ends, so a background `npm run dev`, a background subagent, a Monitor or a workflow running on is invisible in Chat.

## What Changes

- The Activity Bar counts background monitors and workflows next to shells and subagents (SRS-FR-152), from the `background_tasks` Claude Code sends on `Stop` and `SubagentStop`; the type names are measured on 2.1.332 first (SRS A-17).
- While `Idle` with any of these counts above 0, the bar shows the context share and the counts, without a tool name and without the busy dot (SRS-FR-189).
- `Needs Approval` and ended sessions still show no bar.

## Success Criteria

- SC-1: Running, 1 shell, 2 subagents, 1 monitor, 1 workflow, 42% → "Bash npm test · 42% context · 1 shell · 2 subagent · 1 monitor · 1 workflow".
- SC-2: Turn ends with a background shell running → `Idle` bar "42% context · 1 shell", no busy dot.
- SC-3: `Idle` with no background task, `Needs Approval`, or ended → no bar.
- SC-4: A `Stop` listing no background task clears every count.

## Capabilities

### New Capabilities

_None._

### Modified Capabilities

- `chat-view`: Activity Bar (SRS-FR-152) counts monitors and workflows; new requirement Activity Bar while Idle (SRS-FR-189).

## Impact

- `src-tauri/src/activity.rs` (counts from `background_tasks`, new `monitors`/`workflows` fields), `src/api/sessions.ts` (message check), `src/components/chatState.ts`, `src/components/ActivityBar.tsx`, `src/labels.ts`, their tests.
