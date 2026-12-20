## Why

CR-027 (SRS v1.24) makes the Sidebar and the Session Chooser work as in agent-deck-remote and drops Plan and the Files View. The pane header still shows a disabled Plan item and the Folder Menu a disabled Xem file item, both for features that will not be built. The Session Chooser lists every old session at once, so a folder with many sessions pushes "Chọn tất cả" and the newest rows apart, and an open session can only be closed from its pane.

## What Changes

- View Switch: Chat, Term and Shell only; Plan goes (SRS-FR-146).
- Folder Menu: Chép đường dẫn and Bỏ folder; Xem file goes (SRS-FR-143). Tạo folder con comes with backlog item 51 (SRS-FR-228).
- Session Chooser: the 4 newest sessions, then a "Xem thêm <n> phiên" button that shows the rest (SRS-FR-230, SRS-FR-007). "Chọn tất cả" also shows the rest, so no ticked row is out of sight (SRS-FR-075).
- Session Row: a × button that opens the Close Dialog of that session's pane, as the × in the pane header does (SRS-FR-231).
- Dropped: the `plan` pane view and the "Chưa có" title of items not built yet, the View Switch style for a disabled item, the disabled Xem file item, their labels and tests.

Kept as they are: the Plan Card that answers Claude Code's ExitPlanMode dialog, the Close Dialog and its choices, how sessions are read and ordered.

## Success Criteria

- SC-1: a pane header shows Chat, Term, Shell and nothing else.
- SC-2: ⋯ on a workspace row shows Chép đường dẫn and Bỏ folder only.
- SC-3: a workspace with 6 sessions → the Session Chooser shows 4 rows and "Xem thêm 2 phiên"; choosing it shows 6 rows.
- SC-4: × on the Session Row of an open session → the Close Dialog of its pane; Close → the pane closes and the row leaves the Folder Tree.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `pane-views`: SRS-FR-146 changed.
- `session-pane`: SRS-FR-030 changed (View Switch without Plan).
- `pane-shell`: SRS-FR-061 changed (no Plan in the view a closed shell returns to).
- `workspace-list`: SRS-FR-143 changed.
- `session-history`: SRS-FR-007, SRS-FR-075 changed; SRS-FR-230 added.
- `status-board`: SRS-FR-231 added.

## Impact

- UI: `ViewSwitch.tsx`, `useSessionPanes.ts`, `TerminalPane.tsx`, `FolderMenu.tsx`, `SessionChooser.tsx`, `WorkspaceSidebar.tsx`, `App.tsx`, `labels.ts`, their tests.
- Rust: none.
- Callers: only the app's own window; the pane view is not stored, so no saved data holds `plan`.
