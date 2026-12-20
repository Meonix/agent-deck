## Context

The View Switch lists `plan` as a pane view that is shown disabled (`UNAVAILABLE`, `isAvailable`), and `chooseView` ignores it. The Folder Menu shows Xem file disabled. The Session Chooser renders every merged row (`mergeSessions`) in one scrolling list with the selection footer below it. A Session Row is one button that jumps to its pane. agent-deck-remote shows 4 old sessions and "Xem thêm <n> phiên" (`OldConversations.tsx`, `FIRST_ROWS = 4`) and a × "Đóng phiên <name>" on each session row of its folder tree (`FolderTree.tsx`).

## Goals / Non-Goals

**Goals:** no control for a dropped feature; the newest sessions first in reach; close a session from the Sidebar with the same safeguards as from its pane.

**Non-Goals:** Tạo folder con (item 51); the server cap "Đang hiện n / total" of agent-deck-remote, as the app reads every session itself.

## Decisions

### D1 Plan leaves the type

`PaneView` becomes `"chat" | "term" | "shell"`, so the compiler finds every place that handled Plan. `isAvailable`, `UNAVAILABLE` and the compact filter go: with three items the compact header shows them all.

### D2 Four rows, then the rest

The Session Chooser shows the first 4 rows of the merged list, which is ordered newest first (SRS-FR-009), and a "Xem thêm <n> phiên" button under them while rows are hidden. Choosing it shows every row until the chooser closes. "Chọn tất cả" shows every row too, so the rows it ticks can be seen before "Xoá đã chọn". The skeleton keeps its 4 rows.

### D3 × on the Session Row

The row gets a second button after the jump button, named "Đóng phiên <title>", always shown in the muted colour, as in `design/agent-deck/cr027/design.html`. It calls the same close request as the × in the pane header, so the Close Dialog decides what happens (SRS-FR-100) and the pane's warnings stay.

## Risks / Trade-offs

- Rows past the fourth need one more click → the count is in the button, and the order puts the session the user likely wants first.
- A × on every row can be hit by mistake → it only opens the Close Dialog; nothing ends before the user confirms.
