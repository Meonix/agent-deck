## 1. Backend

- [x] 1.1 `profiles.rs` store: list, add, choose, file load and save, ids (SRS-FR-234, SRS-FR-235, SRS-FR-237)
- [x] 1.2 Readiness: `AuthProbe`, `claude auth status` parse, onboarding field (SRS-FR-236, SRS-NFR-015)
- [x] 1.3 `launcher::profile_env` and `launcher::login_command` (SRS-FR-237, SRS-FR-235)
- [x] 1.4 `profile_share.rs` with junction and copy on Windows, symlinks on Unix (SRS-FR-239)
- [x] 1.5 `transcript_copy.rs` (SRS-FR-240)

## 2. Sessions

- [x] 2.1 Session Book entry `profile`; new sessions on the active profile with its env, shared first, stopped on a share error (SRS-FR-237, SRS-FR-238, SRS-FR-239)
- [x] 2.2 Chat, hold, forget and reopen read the projects folder of the entry's profile (SRS-FR-238)
- [x] 2.3 Session Chooser lists every profile's sessions, newest copy wins; delete trashes every copy (SRS-FR-240)
- [x] 2.4 Resume and reopen of another profile's session copy first, refuse on `copy_exists` (SRS-FR-240)
- [x] 2.5 Tauri commands `list_profiles`, `add_profile`, `choose_profile`, `profile_login_command` registered (SRS-FR-234 to SRS-FR-237)

## 3. Window

- [x] 3.1 Profile calls on `SessionsClient` (`api/sessions.ts`) and fakes
- [x] 3.2 `useHomeTerminal().run(line)` shows the panel and writes once the shell is open (SRS-FR-235)
- [x] 3.3 `AccountCard` at the Sidebar foot (SRS-FR-234)
- [x] 3.4 `ProfileDialog`: states, Dùng, Thêm profile, Đăng nhập, re-read while pending, errors (SRS-FR-234 to SRS-FR-237)
- [x] 3.5 Labels for share and copy errors on open and reopen (SRS-FR-239, SRS-FR-240)

## 4. Verify

- [x] 4.1 Inspection: no code reads `.credentials.json`, the Keychain entry or token values (SRS-NFR-015, SC-7)
- [x] 4.2 Real app with the fake model: SC-1, SC-2, SC-3 states; a Mặc định session still runs; SC-4 to SC-6 as far as a scratch home allows
- [x] 4.3 Review fixes: no overlapping probes, card before the first listing, login into a busy Home Terminal, login error label, Stopped Card wording, typographic quotes in the PowerShell line
