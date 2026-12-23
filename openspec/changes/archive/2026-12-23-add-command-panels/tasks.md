## 1. Rust

- [x] 1.1 Capture 2.1.357 screens on Windows with the fake model (`/model`, `/permissions`, `/btw` idle and running, `/usage`) as fixtures
- [x] 1.2 `panel` module: text, keys, cut panel with scrollback, above a live bar, no panel for asking boxes; `PaneScreen` scrollback and cursor (SRS-FR-221)
- [x] 1.3 `press_panel` on the tracker and as a command; `{"panel": …}` on the pane channel; Term keys recorded (SRS-FR-221)

## 2. Window

- [x] 2.1 Sessions client `onPanel` / `pressPanel`; fakes; labels (SRS-FR-221)
- [x] 2.2 `PanelCard` port; delete `screenPanel.ts`, `usePanel` and their tests first (SRS-FR-221)

## 3. Check

- [x] 3.1 Real app with the scratch identifier and the fake model: SC-1 to SC-6 (SRS-FR-221)
- [x] 3.2 `npx vitest run`, `npx tsc --noEmit`, `cargo test --lib`, `openspec validate --specs --strict`
