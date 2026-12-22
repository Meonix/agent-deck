## 1. Rust

- [x] 1.1 `transcript.rs`: `time`, `thinking` with duration, `turnEnd` with duration, result `images` count (SRS-FR-149, SRS-FR-217, SRS-FR-218, SRS-FR-222)
- [x] 1.2 Image reader + `chat_image` command, 10 MB limit (SRS-FR-222)
- [x] 1.3 `activity.rs`: oldest tool with start time and `toolsMore`, subagent rows (SRS-FR-152, SRS-FR-189)

## 2. Window logic

- [x] 2.1 `chatState` new kinds; `chatTurns.ts` `buildTurns`, `groupSentence`, `formatElapsed`; labels (SRS-FR-216, SRS-FR-217)

## 3. Window views

- [x] 3.1 Install `react-markdown`, `remark-gfm`, `virtua`; message view: markdown, code copy, command chip, thinking line; delete the "renders no markdown" test (SRS-FR-149)
- [x] 3.2 Steps view: group line, call lines, results (SRS-FR-216)
- [x] 3.3 Chat list on `virtua`: turn fold, held turns, answer footer, "Về tin mới nhất" (SRS-FR-217, SRS-FR-218, SRS-FR-219)
- [x] 3.4 Images in an opened call and the full-screen viewer (SRS-FR-222)
- [x] 3.5 Context ring in the Composer; Activity Bar without context, with seconds, "+N" and subagent rows (SRS-FR-220, SRS-FR-152, SRS-FR-189)

## 4. Check

- [x] 4.1 Real app with the scratch identifier and the fake model: SC-1 to SC-7
- [x] 4.2 `npx vitest run`, `npx tsc --noEmit`, `cargo test --lib`, `openspec validate --specs --strict`
