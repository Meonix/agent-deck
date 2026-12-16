For each task: first delete the tests of the dropped behaviour, then a failing test, then the code.

## 1. States in the backend

- [x] 1.1 `machine.rs`: facts and the eight states; the SRS section 5 table as test; delete the tests for `Idle`, for `Error` after an exit and for exit reasons (D2, D5; seam 1)
- [x] 1.2 `activity.rs` and `PaneHooks`: whether a background task is left goes to the tracker with each hook (D4; seam 3)

## 2. Approval needs the screen

- [x] 2.1 `PaneScreen` on `vt100`: feed, resize without losing the bottom, text (D1)
- [x] 2.2 Fixtures of the 2.1.349 permission, question, plan and subagent dialogs, and the 2.1.332 permission dialog
- [x] 2.3 `signal.rs`: ExitPlanMode asks with the reason "Plan" (SRS-FR-201)
- [x] 2.4 `pane_status.rs`: requests, the 10 seconds, the 300 ms, several requests; delete the answer-key tests and `is_answer_key` (D3; seam 2)
- [x] 2.5 Wire output, resize and the timer in `pane_commands.rs` (D3; seam 3)

## 3. States in the window

- [x] 3.1 `api/sessions.ts`, `labels.ts`, `statusTone.tsx`: the eight states, their words and looks; the reasons "killed" and "exit code" go (D5, D7; seam 5)
- [x] 3.2 `statusHighlight.ts`: `Interrupted` for a Stopped Card, an untracked pane without a tint, order of folders and rows; delete the urgency order tests (D5, D6; seam 4)
- [x] 3.3 `useSessionPanes.ts`: a pane starts in `Ready`; rows keep the opening order after a restart (D6; seam 5)
- [x] 3.4 `ActivityBar.tsx`, `inputReady.ts`, `TerminalPane.tsx`: `Background` and `Interrupted` (SRS-FR-189)
- [x] 3.5 `StatusPills.tsx` in the Sidebar (SRS-FR-202, D7; seam 5)

## 4. Checks

- [x] 4.1 Real app on Windows with its own data folder and the local fake model, no prompt sent with the user's account: SC-1 to SC-6
- [x] 4.2 Compare the pills and the rows with `design/agent-deck/cr027/design.html`, light and dark
- [x] 4.3 `cargo test`, `npx vitest run`, `npx tsc --noEmit`, `openspec validate --specs --strict`, `openspec validate update-session-status --strict`
- [x] 4.4 Every item of the leftover list of GATE 1 is closed: no state `Idle`, no urgency order, no answer-key guess left in `src`, `src-tauri/src`
