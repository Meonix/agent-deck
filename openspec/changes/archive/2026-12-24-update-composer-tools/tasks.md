## 1. Rust

- [x] 1.1 `prompt_files`: staged store (begin, append, copy steps with progress, finish, cancel), image names by signature, `expire`; commands `begin_prompt_file`, `append_prompt_file`, `copy_prompt_file`, `finish_prompt_file`, `cancel_prompt_file`; delete `save_prompt_file` and its tests first (SRS-FR-161, SRS-FR-214, SRS-FR-215)
- [x] 1.2 Expiry thread at launch and hourly (SRS-FR-253)
- [x] 1.3 `PaneScreen::suggestion` and `{"suggestion"}` on the pane channel (SRS-FR-210)

## 2. Window

- [x] 2.1 ↑/↓ from the conversation's prompts; delete the per-pane history tests first (SRS-FR-158)
- [x] 2.2 Command match by contains, at most 8; delete the prefix-only tests first; `@"path"` for paths with a space (SRS-FR-159, SRS-FR-160)
- [x] 2.3 Sessions client for the staged store; Đính kèm file through the dialog; progress chip with Huỷ (SRS-FR-161, SRS-FR-214)
- [x] 2.4 Tab takes the suggestion; Xoá prompt; highlight of a known command (SRS-FR-210, SRS-FR-212, SRS-FR-213)
- [x] 2.5 Trích vào prompt in Chat (SRS-FR-211)

## 3. Check

- [ ] 3.1 Real app with the scratch identifier and the fake model: SC-1, SC-4, SC-5, SC-8, SC-9 (SRS-FR-158, SRS-FR-161, SRS-FR-210, SRS-FR-211, SRS-FR-214) — SC-1 (without relaunch), SC-4, SC-5, SC-6, SC-9 shown; SC-8 not shown: Claude Code with the fake model draws no suggestion
- [x] 3.2 `npx vitest run`, `npx tsc --noEmit`, `cargo test --lib`, `openspec validate --specs --strict`
