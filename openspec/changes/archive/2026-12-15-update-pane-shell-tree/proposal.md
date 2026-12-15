## Why

CR-027 (approved 2026-12-10, SRS v1.24) extends SRS-FR-062: closing a pane ends its Pane Shell "and every process it started", on Windows the whole process tree. The `pane-shell` spec still promises only the shell process, and no test covers Windows.

## What Changes

- The requirement "Close pane ends its shell (SRS-FR-062)" also covers every process the Pane Shell started.
- New Windows tests prove it with a process that has its own console, which survives when only the shell is ended.
- No runtime code changes. `src-tauri/src/pty/session.rs` already puts the shell in a job object that ends every member when the pane closes; a measurement on 2026-12-15 confirmed it (see `design.md`).

This corrects the archived `add-home-terminal` change, whose proposal and design say that on Windows only the shell ends and its child processes stay. That was never measured and is wrong.

## Success Criteria

- SC-1: Windows, a Pane Shell runs `npm run dev`, the pane closes → `localhost:1420` stops answering and no process of the shell's tree is left.
- SC-2: Windows, the shell started a process with its own hidden console, the shell closes → that process ends.
- SC-3: Windows, same process, the user types `exit` → that process ends.
- SC-4: The tests for SC-2 and SC-3 fail when only the shell process is ended.

## Capabilities

### New Capabilities

_None._

### Modified Capabilities

- `pane-shell`: Close pane ends its shell (SRS-FR-062) covers every process the shell started.

## Impact

- `src-tauri/src/shell.rs`: tests only.
- The Home Terminal shares `spawn_shell`, so the same tests cover it.
- No API, dependency or stored-data change.
