## 1. Backend

- [x] 1.1 `cache_cleanup.rs`: port remote's groups, roots, keep rules, scan and clear with its tests; Windows roots without trash (SRS-FR-179, SRS-FR-180, SRS-FR-233)
- [x] 1.2 Clear only the chosen groups; File đính kèm group from `prompt_files::clear_candidates` (SRS-FR-180)
- [x] 1.3 `cache_commands.rs`: `cache_scan`, `cache_clear` with the Session Book, launch time and ready profiles; refuse a second clear; drop `prompt_files_summary` and `clear_prompt_files` (SRS-FR-179, SRS-FR-180)

## 2. Window

- [x] 2.1 `cacheScan` and `cacheClear` on `SessionsClient` and fakes, replacing the Prompt File calls
- [x] 2.2 Settings row "Dọn bộ nhớ" and its dialog: groups with checkboxes, sizes, Tổng, Xoá vĩnh viễn, freed and failed counts; old card, labels and tests removed (SRS-FR-145, SRS-FR-179, SRS-FR-180, SRS-FR-233)

## 3. Verify

- [ ] 3.1 Real app on Windows with a scratch home and temp folder: the dialog lists 5 groups, a chosen group is cleared and the others stay
