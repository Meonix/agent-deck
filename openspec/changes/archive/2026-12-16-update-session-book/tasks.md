## 1. Session Book in the backend (session-book SRS-FR-190 to SRS-FR-193)

- [x] 1.1 `session_book.rs`: load and save `sessions.json`, unreadable file kept as `.bad` with one warning, unwritable folder tolerated (seam 1)
- [x] 1.2 Names (trim, 1 to 60 characters, no control characters), a title cut to 60, the limit of 10, import without the limit and without duplicates (seam 1)
- [x] 1.3 Run numbers, `exitedAt`, `/clear` and `prompted`; entries to forget at launch (D3, D4; seam 1)

## 2. Panes that outlive their process (D2)

- [x] 2.1 `PaneRegistry`: hold a pane without a process, start a process again in the same pane, refuse while one runs (seam 2)
- [x] 2.2 Commands `session_book`, `import_sessions`, `hold_pane`, `reopen_pane` with their error codes; `open_pane` takes a name and fills the book (seam 3)
- [x] 2.3 Close removes the entry; quit and reload mark nothing; an abnormal exit marks it (seam 3)

## 3. Layout and launch in the UI (pane-restore)

- [x] 3.1 `paneSnapshot.ts` version 2 keyed by entry id; delete the test that leaves out ended panes
- [x] 3.2 Launch: hold, then reopen what had not exited; migration from version 1; delete the three "sessions could not be reopened" tests and the toast (seam 4)

## 4. Session Chooser and names

- [x] 4.1 Field "Tên phiên" and "Mở" with its errors and focus; delete the "Phiên mới" tests (seam 4)
- [x] 4.2 "Đã đủ 10 phiên" from the chooser and from Stashed Sessions (seam 4)
- [x] 4.3 The session name in the header, rows, dialogs and stash; remove title polling, `pane_title`, `session_title()` and the title timers of the diagnostic report, with their tests (seam 4)

## 5. Stopped Card (session-pane SRS-FR-028, session-book SRS-FR-194 to SRS-FR-196)

- [x] 5.1 `StoppedCard.tsx` in its five states, in place of Chat's content; delete the "Session ended" tests and labels (seam 4)
- [x] 5.2 Mở lại in the same pane, its failures, and the same from the Session Chooser; the Code Mode block uses a held pane (seam 4)
- [x] 5.3 Bỏ, asking first when the Pane Shell is busy (seam 4)

## 6. Checks

- [x] 6.1 Real app on Windows with its own data folder and a scratch workspace: SC-1 to SC-6. This sends one or two short prompts with the user's Claude account
- [x] 6.2 Compare the card in all states with `design/agent-deck/cr027/design.html`, light and dark
- [x] 6.3 `cargo test`, `npx vitest run`, `npx tsc --noEmit`, `openspec validate --specs --strict`, `openspec validate update-session-book --strict`
- [x] 6.4 Every item of the leftover list of GATE 1 is closed: no "Phiên mới", "Session ended", "reopenFailed" or title polling left in `src`, `src-tauri/src`
