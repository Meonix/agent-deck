For each task: first delete the tests of the dropped behaviour, then a failing test, then the code.

## 1. Dropped controls

- [x] 1.1 `ViewSwitch.tsx`, `useSessionPanes.ts`, `TerminalPane.tsx`, `labels.ts`: `PaneView` without `plan`; delete `isAvailable`, `UNAVAILABLE`, the compact filter, `labels.views.plan`, `labels.viewNotReady` and the Plan tests of `ViewSwitch.test.tsx`, `App.test.tsx`, `labels.test.ts` (D1)
- [x] 1.2 `FolderMenu.tsx`, `labels.ts`: delete the Xem file item, `labels.viewFiles`, the `FolderOpen` icon if unused, and the Xem file tests of `WorkspaceSidebar.test.tsx`, `labels.test.ts`

## 2. Sidebar and Session Chooser

- [x] 2.1 `SessionChooser.tsx`, `labels.ts`: 4 rows, "Xem thêm <n> phiên", focus on the fifth row, reset on close; "Chọn tất cả" shows every row (D2)
- [x] 2.2 `WorkspaceSidebar.tsx`, `App.tsx`: × "Đóng phiên <title>" on each Session Row, opening the pane's Close Dialog (D3)

## 3. Checks

- [x] 3.1 Real app on Windows with its own data folder and the local fake model, no prompt sent with the user's account: SC-1 to SC-4
- [x] 3.2 `npx vitest run`, `npx tsc --noEmit`, `cargo test --lib`, `openspec validate --specs --strict`, `openspec validate update-sidebar-chooser --strict`
- [x] 3.3 Every item of the leftover list of GATE 1 is closed: no `"plan"` pane view, `isAvailable`, `viewNotReady`, `viewFiles` left in `src`
