## 1. Side commands while Running (composer SRS-FR-188, SRS-FR-155, SC-1 to SC-4)

- [x] 1.1 `src/components/inputReady.test.ts`: replace "is running while a turn runs" with tests that a `Running` screen with an empty box reports side commands allowed, one with typed text or no recognised box does not, a dialog still reads approval; `canSend(readiness, text)` accepts "/btw 2+2", "/usage", " /usage " and rejects "/btw", "/btwx", "/compact", "chạy lại test" while `Running`, and accepts any text when ready — RED
- [x] 1.2 `src/components/inputReady.ts`: while `Running`, read the box as for Idle and carry `sideCommands` on the running readiness; add `canSend` — GREEN
- [x] 1.3 `src/components/Composer.test.tsx`: running with side commands allowed, "/usage" + Enter calls send, "tiếp" + Enter does not; running without side commands, "/usage" + Enter does not — RED; `Composer.tsx` uses `canSend(readiness, value)` — GREEN
- [x] 1.4 `useComposer.ts` `onSend` re-reads the screen and checks `canSend(now, draft)` (SC-4 dialog just before delivery); App-level test: running pane, "/btw 2+2" + Enter writes "/btw 2+2\r" (or its bracketed form) — RED → GREEN
- [x] 1.5 Run the full test suite and `tsc`
