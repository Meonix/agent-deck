## Context

Every shell today is a Pane Shell. `ShellRegistry` (`src-tauri/src/shell.rs`) keys one shell per `PaneId`. `open_shell` looks up the pane's workspace folder and spawns the platform shell there through `PtyShellSpawner`. `shell_write` and `shell_resize` only take a `PaneId`. On quit, `take_all_processes` drains the registry. On the client, `useSessionPanes.chooseView` creates an xterm adapter with `createTerminal`, calls `client.openShell`, and routes output into the adapter. `ShellArea` (`PaneShell.tsx`) mounts the adapter, fits it, and keeps it alive while hidden.

The UI is settled in `design/agent-deck/cr027/design.html` (layout A, version 2) and in `design/agent-deck/brief.md` › "Đã chốt cho CR-027": the Home Terminal is a card under the Pane Grid that never covers the Sidebar, 35% by default. The Terminal toggle sits in the Sidebar foot next to Cài đặt and uses `--accent` while on. Tokens, layout and states come from there and are not copied here.

## Goals / Non-Goals

**Goals:**
- SRS-FR-225, SRS-FR-226 and SRS-FR-227 as written.
- Reuse the Pane Shell machinery, so item 52 (Windows process tree) fixes the Home Terminal too.
- Apply the pink tokens approved at the design gate.

**Non-Goals** (the SRS is silent; each one goes to `/ba-change` if the PO wants it specified):
- "Đang mở shell…" while the shell starts, and a "Thử lại" button after a failure. Both are strings proposed by the design, not in the SRS. Pressing Terminal again after a failure is the retry.
- What happens when the user types `exit`. Interim behaviour, mirroring SRS-FR-061 for the Pane Shell: the panel hides, and the next press of Terminal starts a new shell.
- A busy-shell warning on quit, and ending the shell's process tree on Windows (item 52).
- Opening the Home Terminal by a keyboard shortcut, and remembering across launches whether the panel was shown. Every launch starts with the panel hidden and no shell.

## Decisions

### D1 — The Home Terminal is a shell under a reserved id in `ShellRegistry`
`PaneId`s are canonical UUIDs (`panes.rs`), so `PaneId("home")` can never collide with a pane. A new command, `open_home_shell(cols, rows, output)`, spawns through the same `PtyShellSpawner` with `cwd = app.path().home_dir()`. The client reuses `shell_write` and `shell_resize` with `paneId: "home"`. `take_all_processes` already ends it on quit.
*Alternative:* a separate registry and command set (option B at GATE 1). Rejected: about 150 duplicated lines, and item 52 would have to fix two places.
*Guard:* `close_pane` only ever takes the shell of a pane id it was given, and nothing passes `"home"` there.

### D2 — Client state lives in a `useHomeTerminal` hook in `HomeTerminal.tsx`
State: `{ shown, shell: { adapter, stream } | null, failed, height }`. The first `toggle()` with no live shell calls `client.openHomeShell` and shows the panel once it resolves. A rejection sets `failed`. Later toggles flip `shown` only. Hiding keeps the adapter and the stream (SRS-FR-227), the same way `ShellArea` keeps a hidden Pane Shell. On exit: dispose the shell and set `shown = false` (the interim behaviour above). The adapter comes from the same `createTerminal` factory as the panes, so the theme colours (app-theme) and the Text Size (SRS-FR-068) match.

### D3 — Height is a pure module, `homeTerminalHeight.ts`
- `clampHeight(n)` → 20 to 80, rounded to an integer.
- `keyHeight(current, key)` → ArrowUp +5, ArrowDown −5, Home 20, End 80, any other key `null`.
- `storedHeight(raw)` → a valid number from localStorage, or 35.
- `dragHeight(pointerY, windowHeight)` → `clampHeight((windowHeight − pointerY) / windowHeight × 100)`.

It is saved under the localStorage key `agent-deck.homeTerminalHeight`, the same way `useTextZoom` saves the Text Size. The panel height is `<h>vh`, because the SRS measures it as a share of the window.

### D4 — Layout
`<main>` becomes a column: the Pane Grid area (`flex-1 min-h-0`), then `HomeTerminal` when shown. The panel is a rounded `bg-surface` card holding a `bg-term` inset for the shell, with a top edge `role="separator"` and `aria-orientation="horizontal"`, `aria-valuemin=20`, `aria-valuemax=80`, `aria-valuenow=<h>`, `tabIndex=0`, `aria-label="Đổi chiều cao Terminal"`. A maximized pane is `fixed inset-0 z-10`, so it covers the panel as it covers the Sidebar; the shell keeps running per D2. Hidden panels use the `hidden` attribute, not unmounting, so xterm keeps its buffer.

### D5 — Terminal toggle in the Sidebar foot
The foot row `justify-end` becomes Terminal then Cài đặt, styled like the Cài đặt button, with `aria-pressed` and `bg-accent text-accent-foreground` while shown. The label is `labels.terminal = "Terminal"`, the SRS term. Hiding the panel while focus is inside it moves focus to the toggle.

### D6 — Pink tokens go into `tokens.css`
The seven tokens in light and dark take the values of `cr027/tokens-pink.css`, which were measured at the design gate. The token test pairs still pass: in light, `--row-focus` is at least 3.59:1 on its backgrounds, and `--muted-foreground` on `--accent` is 5.13:1. Two pairs are added to `PAIRS` in `contrast.test.ts`: `--primary-foreground` on `--primary` (white on pink would be 2.30:1, so text on buttons is dark), and `--accent-foreground` on `--accent`. `tokens-pink.css` stays in `design/` as the record. Test names and comments saying "iris" become "accent".

## Test seams (approve at GATE 2)

| Requirement | Seam | Test |
| --- | --- | --- |
| SRS-FR-225 home folder, platform shell | `ShellRegistry::open` with `PaneId::home()` and the fake spawner; real `spawn_shell` in a temp folder | Rust unit test: the spawner gets the home path and `"home"` coexists with a pane's shell. Rust PTY test, unix only like the existing ones: `pwd` prints the temp folder |
| SRS-FR-225 toggle, failure | `<App>` with the fake `SessionsClient` and terminal factory (as `PaneShell.test.tsx` does) | RTL: Terminal → `openHomeShell` called once, panel visible, `aria-pressed=true`. Terminal again → panel hidden. Rejection → "Không khởi động được shell" |
| SRS-FR-226 keys, limits, default | `homeTerminalHeight.ts` | Vitest unit tests on `keyHeight`, `clampHeight`, `storedHeight`, `dragHeight` |
| SRS-FR-226 persistence and wiring | `<App>` | RTL: ArrowUp on the separator → `aria-valuenow` 40 and localStorage holds 40; remount → 40 |
| SRS-FR-227 | `<App>` | RTL: show → hide → show; `openHomeShell` called once; output written while hidden reaches the same adapter |
| D6 tokens | `contrast.test.ts` | The two new pairs, and the existing pairs, in light and dark |

Not tested automatically: the drag gesture in a real window, and PowerShell in `%USERPROFILE%` on Windows. Both are checked by hand in `tauri dev`.

## Risks / Trade-offs

- [The Home Terminal ends only the shell on Windows quit, not its child processes] → The same gap Pane Shells have until item 52. A shared `spawn_shell` means one fix covers both.
- [80% leaves about 140px for the panes, so cards inside panes get covered (design brief, known gap)] → Accepted at GATE 5 of the design; panes scroll their content.
- [`vh` ignores the Text Size zoom] → Intended: the SRS measures the panel against the window, not the text.
- [The pink `--ring` on its track is 2.84:1 in light, under 3:1 (design brief, known gap)] → Accepted at GATE 2 of the design, and only used for bar fill, which this change does not draw.
