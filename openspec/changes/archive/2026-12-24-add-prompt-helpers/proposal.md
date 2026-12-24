## Why

BR-12 (BO-05) has the user drive a session from the Composer without opening Term, keeping unsent drafts and inserting quick prompts and the next steps Claude Code proposes without sending them. CR-027 (BO-06) brings these over from agent-deck-remote as SRS-FR-206 to SRS-FR-209. Today the Composer's text lives only in the pane's memory, so closing the pane or the app loses it; there are no saved prompts; and a step Claude lists under "Recommend" has to be retyped.

## What Changes

- The unsent Composer text of each session is kept under its conversation id across closing the pane and relaunching the app, until it is sent or emptied; a refused prompt keeps it; drafts of sessions no longer in the Session Book or the history go at launch (SRS-FR-206).
- While a pane shows Chat, the Quick Prompts show as chips above the Composer; choosing one puts its text in the Composer without sending (SRS-FR-207).
- Settings gets a Lệnh nhanh group to add, edit and remove Quick Prompts, at most 20, kept across launches in `settings.json` (SRS-FR-208).
- Under the newest finished turn, when its answer lists ★/○ steps under "Recommend" or "Tiếp theo" and no request is open, Chat shows one button per step; pressing it adds the step to the Composer on a new line without sending; a step starting with "Dừng —" gets no button (SRS-FR-209).

## Non-Goals

- Reordering Quick Prompts; a prompt goes to the end when added.
- No length limit on a Quick Prompt beyond the prompt rules applied when it is sent (SRS-FR-204); the SRS names none.
- Adding a 21st prompt is prevented by disabling Thêm (SRS-FR-208); no separate refusal message as remote has.
- A draft is not copied between sessions: after `/clear` the pane's draft is kept under the new conversation id.
- Remote's handoff button (`askHandoff`) is out; SRS-FR-209 names only the step buttons.
- macOS is not checked in this change.

## Success Criteria

- SC-1: "gõ dở" typed in a session's Composer, app relaunched, the session's pane reopened → the Composer holds "gõ dở".
- SC-2: a prompt the backend refuses → the Composer still holds it; a prompt sent → the Composer is empty and nothing is kept for the session.
- SC-3: a draft of a session that is in neither the Session Book nor its workspace's history → gone after the next launch.
- SC-4: Quick Prompt "Chạy test" saved → a chip "Chạy test" above the Composer in Chat; pressing it → the Composer holds "Chạy test", nothing is sent.
- SC-5: "Chạy test" added, app relaunched → the chip is still there; with 20 prompts saved → Thêm is disabled.
- SC-6: the newest finished answer ends with "Recommend   ★ /dev-update add-chat-view" and "○ /commit" → two buttons under it; pressing the first with "xem" in the Composer → the Composer holds "xem" and "/dev-update add-chat-view" on the next line, nothing is sent.
- SC-7: a step "Dừng — chờ duyệt" → no button for it; an approval open → no step buttons.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `composer`: SRS-FR-206, SRS-FR-207 added.
- `settings`: SRS-FR-208 added.
- `chat-view`: SRS-FR-209 added.

## Impact

- Rust: `settings.rs` (`quickPrompts` field, `set_quick_prompts` command), `lib.rs` (command registration).
- Window: `api/sessions.ts` (Settings type, `setQuickPrompts`), new `draftStore.ts`, `useComposer.ts` (draft from the store, step insertion), `TerminalPane.tsx` (chips, steps), `useSessionPanes.ts` (draft prune at launch), new `useQuickPrompts.ts`, `QuickPromptRow.tsx`, `nextSteps.ts`, `StepButtons.tsx`, `ChatView.tsx`, `SettingsDialog.tsx`, `labels.ts`, `index.css`, `test/fakes.ts`.
- Data: `settings.json` gains `quickPrompts`; WebView localStorage gains `ad.draft.<conversation id>` keys.
