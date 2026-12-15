## Why

CR-027 (SRS v1.24, 2026-12-10) aligns agent-deck with agent-deck-remote. BR-05 (← BO-01, "Không bỏ sót phiên Claude Code đang chờ duyệt hoặc đang lỗi") ends with "mở một terminal ở thư mục nhà ở đáy cửa sổ": the user stays in the one window that shows every session's state, instead of leaving it for an outside terminal. Today every shell belongs to a pane and starts in that pane's workspace folder. Running `git config --global`, `brew`, `winget` or a quick `ls ~` means opening a pane in some folder first. The remote has a Home Terminal for this: one panel at the bottom of the window, running a shell in the home folder (backlog item 53, SRS-FR-225, SRS-FR-226, SRS-FR-227).

The design approved on 2026-12-10 (`design/agent-deck/cr027/`) also replaces the iris accent with pink #fa82cc. The app imports `design/agent-deck/tokens.css` directly, so the pink tokens are copied there in this change, as the brief says.

## What Changes

- New **Terminal** toggle in the Sidebar foot, next to Cài đặt. The first press starts one shell in the user's home folder (PowerShell in `%USERPROFILE%` on Windows, `$SHELL -l` in `~` on macOS) and shows it in a panel under the Pane Grid. Later presses show or hide that panel (SRS-FR-225).
- Drag the panel's top edge, or press ArrowUp / ArrowDown / Home / End on it, to set its height between 20% and 80% of the window, in 5% steps; default 35%. The height is kept across launches (SRS-FR-226).
- A hidden panel keeps its shell running; showing it again shows the same shell with its output so far (SRS-FR-227).
- If the shell cannot start, the panel area shows "Không khởi động được shell" (the SRS interface table).
- Tokens: `--primary`, `--primary-foreground`, `--accent`, `--accent-foreground`, `--ring`, `--row-focus` and `--selection` take the values of `design/agent-deck/cr027/tokens-pink.css` in light and dark. The contrast test gains the two pairs the pink makes risky. This is a design decision outside the SRS (design.md D6), checked by the token test rather than a Success Criterion.

## Success Criteria

- SC-1: The Home Terminal is hidden. Press Terminal → a panel appears under the Pane Grid; type `pwd` (macOS) or `Get-Location` (Windows) → it prints the home folder.
- SC-2: The panel is at 35%. Focus its top edge and press ArrowUp → 40%; press End → 80%; press Home → 20%. Relaunch the app and show the panel → still 20%.
- SC-3: Run `ping localhost` in the panel, press Terminal to hide it, then press Terminal again → the same shell is shown with ping still printing. The backend received exactly one shell start.
- SC-4: The shell fails to start → the panel shows "Không khởi động được shell".

## Capabilities

### New Capabilities

- `home-terminal`: the Home Terminal panel, its height, and its shell surviving a hide (SRS-FR-225, SRS-FR-226, SRS-FR-227).

### Modified Capabilities

_None._ The token swap changes values, not a requirement: app-theme's contrast requirements still hold, and the contrast test checks them.

## Impact

- Rust: `src-tauri/src/shell.rs` (a reserved shell id for the Home Terminal), `src-tauri/src/pane_commands.rs` (new command `open_home_shell`; `shell_write` and `shell_resize` are reused), `src-tauri/src/lib.rs` (register the command).
- Frontend: `src/api/sessions.ts` (`openHomeShell`), new `src/components/HomeTerminal.tsx` and `src/components/homeTerminalHeight.ts`, `src/components/WorkspaceSidebar.tsx` (Terminal toggle), `src/App.tsx` (panel under the Pane Grid), `src/labels.ts`, plus their tests.
- Tokens: `design/agent-deck/tokens.css`, `src/contrast.test.ts`. Test names and comments that say "iris" are renamed.
- Backlog item 53 depends on item 52, which is not done yet. On Windows, ending the Home Terminal shell when the app quits ends only the shell, not the processes it started, until item 52 lands. Both share `spawn_shell`, so item 52 fixes both at once.
