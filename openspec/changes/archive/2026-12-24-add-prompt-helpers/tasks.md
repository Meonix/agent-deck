## 1. Backend

- [x] 1.1 `settings.rs`: `quickPrompts` field with default, `set_quick_prompts` (at most 20, none blank), command registered (SRS-FR-208)

## 2. Window

- [x] 2.1 `draftStore` and `useComposer` keeping the draft by conversation id; prune at launch in `useSessionPanes` (SRS-FR-206)
- [x] 2.2 `withStep`, `onStep` in `useComposer`; `useQuickPrompts` and the chip row above the Composer in Chat (SRS-FR-207)
- [x] 2.3 Lệnh nhanh group in `SettingsDialog` with Thêm, Sửa, Xoá (SRS-FR-208)
- [x] 2.4 `nextSteps`, `StepButtons` under the newest finished turn when no request is open and not Running (SRS-FR-209)

## 3. Check

- [ ] 3.1 Real app with the scratch identifier and the fake model: SC-1, SC-4, SC-5, SC-6 (SRS-FR-206, SRS-FR-207, SRS-FR-208, SRS-FR-209) — SC-4, SC-5, SC-6 shown; SC-1 shown only in storage: after a real relaunch `ad.draft.<id>` still holds "gõ dở", but the pane shows "Không còn hội thoại" because the harness keeps transcripts outside `~/.claude`, so the Composer after a relaunch is not shown
- [x] 3.2 `npx vitest run`, `npx tsc --noEmit`, `cargo test --lib`, `openspec validate --specs --strict`
