## Context

On Windows `PtySession` assigns the shell to a job object with `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`. `ProcessKiller::end` closes the job, both on `close()` and when the shell exits by itself. Closing a pane, reloading the page, quitting the app and replacing an exited shell all end there.

Measured on Windows 11 on 2026-12-15 with the app's own PTY code in a scratch crate, PowerShell as the shell. "Control" is the same code ending only the shell process.

| Shell runs | Ended by | App code | Control |
| --- | --- | --- | --- |
| `npm run dev` (cmd, node, cmd, node) | close | all ended, port 1420 closed | all ended, port 1420 closed |
| `Start-Process ping … -WindowStyle Hidden` | close | ended | `ping` left running |
| same `ping` | `exit` | ended | `ping` left running |

## Goals / Non-Goals

**Goals:**
- Tests that fail if the job object stops ending the whole tree.

**Non-Goals:**
- Any change to how processes are ended, on either platform.

## Decisions

- **Test with a process that has its own console, not `npm run dev`.** The control shows that processes sharing the shell's console end anyway, so an `npm run dev` test would pass with the job object broken.
- **Put the tests in `shell.rs`, through `spawn_shell`.** The macOS tests for the same two cases live there, and both the Pane Shell and the Home Terminal start through it. Testing `PtySession` directly would miss the input queue in between.
- **The test answers the console's cursor query (`ESC[6n`).** ConPTY holds the shell back until the terminal replies; xterm.js does this in the app.
- **Show RED by breaking the code.** The behaviour already exists, so the tests pass at once. Each is run against a job object without its kill flag, and the close test also against an edit that ends only the shell; the edits are then reverted. The close runs on its own thread, because without the kill flag it waits for a shell that never ends and the test would hang instead of fail.
- **Test `exit` too, without a new scenario.** SRS-FR-062 covers closing a pane only. On `exit` the app already ends what the shell started, and the macOS tests hold that; the Windows test keeps the two platforms equal.

## Risks / Trade-offs

- [A window opened from the shell on Windows, such as an editor, also ends with the pane] → This is what SRS-FR-062 asks for, and it is how the app already behaves.
- [On macOS a process that starts its own session with `setsid` is outside the shell's session and stays] → Known limit, read from the code and not measured. CR-027 only asks for the Windows tree; closing this gap needs a separate change.
- [A process started through a service, such as Task Scheduler or WMI, is not in the job] → Accepted: the shell did not start it.
