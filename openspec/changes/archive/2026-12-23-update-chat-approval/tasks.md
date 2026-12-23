## 1. Rust

- [x] 1.1 `PermissionDesk`: numbers, one waiting request, replace, withdraw triggers, answer bodies and kinds (SRS-FR-163, SRS-FR-164, SRS-FR-165, SRS-FR-223)
- [x] 1.2 Hook server holds `PermissionRequest` and writes the answer; closed client withdraws; the `PermissionRequest` hook command and timeout; drop "No answer is read" (SRS-FR-164, SRS-FR-223)
- [x] 1.3 Pane wiring: request on the pane channel, `answer_request` command, withdraw on later hooks, dialog gone and process exit (SRS-FR-165, SRS-FR-168, SRS-FR-223)

## 2. Window

- [x] 2.1 Sessions client: request event and `answerRequest`; fakes; labels (SRS-FR-163, SRS-FR-165)
- [x] 2.2 `useDialog` and the strip: hook request first, screen path only for Code Mode tools, "Cần duyệt #<n> · <tool>", 500 ms rule, "Yêu cầu đã đổi"; delete the tests that expect keys for a strip answer first (SRS-FR-163, SRS-FR-164, SRS-FR-165, SRS-FR-224)
- [x] 2.3 Question Card: every question, header, descriptions, multiple choice, "Khác…" per question, Bỏ qua (SRS-FR-166)
- [x] 2.4 Plan card: markdown, Duyệt · tự động, Duyệt · hỏi từng lần, Góp ý (SRS-FR-167)

## 3. Check

- [x] 3.1 Real app with the scratch identifier and the fake model: SC-1 to SC-7 where the fake model can drive them (SRS-FR-168)
- [x] 3.2 `npx vitest run`, `npx tsc --noEmit`, `cargo test --lib`, `openspec validate --specs --strict`
