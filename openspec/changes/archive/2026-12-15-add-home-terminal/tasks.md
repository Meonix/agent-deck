## 1. Tokens (D6)

- [x] 1.1 In `src/contrast.test.ts`: a test that the seven accent tokens of `tokens.css` equal those of `cr027/tokens-pink.css` in light and dark (RED on iris), and the pairs `--primary-foreground`/`--primary` and `--accent-foreground`/`--accent` in `PAIRS`; then copy the pink values into `design/agent-deck/tokens.css` (GREEN); rename "iris" in test names and comments to "accent"

## 2. Backend shell in the home folder (D1, SRS-FR-225, SRS-FR-227)

- [x] 2.1 `PaneId::home()` in `shell.rs`; Rust test: the registry opens a home shell in the given home path through the fake spawner, beside a pane's shell, and `write`/`resize` reach it
- [x] 2.2 `open_home_shell` command in `pane_commands.rs` using `home_dir()` and `PtyShellSpawner`, registered in `lib.rs`; `cargo test` + `cargo build`

## 3. Height logic (D3, SRS-FR-226)

- [x] 3.1 `src/components/homeTerminalHeight.ts` with `clampHeight`, `keyHeight`, `storedHeight`, `dragHeight`, test first

## 4. Panel and toggle (D2, D4, D5, SRS-FR-225, SRS-FR-226, SRS-FR-227)

- [x] 4.1 `openHomeShell(cols, rows)` on `SessionsClient` (Tauri client and the test fake)
- [x] 4.2 RTL tests in `src/HomeTerminal.test.tsx`: toggle shows/hides with one shell start, failure text, ArrowUp/End/Home on the separator with localStorage and remount, output while hidden reaches the same adapter
- [x] 4.3 `useHomeTerminal` + `HomeTerminal` component, Terminal toggle in `WorkspaceSidebar` foot, `<main>` column layout in `App.tsx`, `labels.terminal` and the separator label

## 5. Verify

- [x] 5.1 `npm test`, `npm run build`, `cargo test` in `src-tauri`; `openspec validate add-home-terminal --strict`
- [x] 5.2 Run `tauri dev`: open the panel, `ls` shows the home folder, drag the edge, hide and show with `ping` running, relaunch keeps the height; screenshot against `cr027/design.html#final`
