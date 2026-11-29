## Why

CR-025 (approved 2026-11-30, SRS v1.22, BRD v7.3) lets the Composer send `/btw` and `/usage` while a turn runs. Claude Code accepts both during a turn (`/btw` asks a side question without interrupting it), but the Composer locks every send while the session is `Running`, so the user has to switch to Term.

## What Changes

- While the session is `Running`, shows no dialog and Claude Code's input box is empty, Enter in the Composer sends `/btw <question>` or `/usage` (SRS-FR-188).
- Every other prompt stays locked while `Running` (SRS-FR-155); a dialog still keeps the command in the Composer (SRS-FR-156).
- The Stop button stays where the Send button would be (SRS-FR-157).

## Success Criteria

- SC-1: Running, empty box, "/btw 2+2 bằng mấy" + Enter → the session receives exactly that line; the Composer empties.
- SC-2: Running, empty box, "/usage" + Enter → the session receives "/usage".
- SC-3: Running, "chạy lại test", "/compact" or a bare "/btw" + Enter → nothing reaches the session.
- SC-4: Running with a permission dialog, or with text typed in Term's box, "/usage" + Enter → nothing reaches the session.

## Capabilities

### New Capabilities

_None._

### Modified Capabilities

- `composer`: Lock the Composer (SRS-FR-155) points to the new exception; new requirement Side commands while Running (SRS-FR-188).

## Impact

- `src/components/inputReady.ts` (readiness while `Running`, side-command check), `src/components/useComposer.ts` (`onSend`), `src/components/Composer.tsx` (Enter while running), their tests.
