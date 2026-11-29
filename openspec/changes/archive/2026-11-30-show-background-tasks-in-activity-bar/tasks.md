## 1. Measure (SRS A-17)

- [x] 1.1 In a headless Claude Code 2.1.332 run with a hook dumping `Stop`/`SubagentStop` into the scratchpad, start a Monitor and a workflow (or the closest available) and record their `background_tasks` `type` values; note in design what could not be measured; delete the scratch files — measured: Monitor → "monitor" (live run); workflow → "workflow" read from Claude Code's task-type table (local_workflow), not run

## 2. Counts (chat-view SRS-FR-152, SC-1, SC-4)

- [x] 2.1 `activity.rs` tests: snapshots carry `monitors` and `workflows`; `Stop` sets shells, monitors and workflows from `background_tasks`; a `Stop` with an empty list clears them — RED
- [x] 2.2 `activity.rs`: count the measured types — GREEN
- [x] 2.3 `sessions.test.ts`, `chatState.test.ts`, `labels.test.ts`: the message needs numeric `monitors`/`workflows`; `activityParts` adds "1 monitor", "1 workflow" after the subagent count — RED → GREEN in `sessions.ts`, `chatState.ts`, `labels.ts`

## 3. Idle bar (chat-view SRS-FR-189, SC-2, SC-3)

- [x] 3.1 Replace the ChatView test "renders nothing unless Running" and the App test "drops it on Idle" with: `Idle` with a count shows "42% context · 1 shell" without the busy dot and without a tool; `Idle` with none, `Needs Approval`, `Ended` show nothing — RED
- [x] 3.2 `ActivityBar.tsx`: show while `Idle` with any background count, no tool, idle dot — GREEN
- [x] 3.3 Run `cargo test`, `cargo clippy`, `vitest`, `tsc`
