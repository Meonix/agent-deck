## 1. Measure

- [x] 1.1 Start an extension-less `versions/<v>` file as a session on Windows through the PTY spawner (A-19); record the result in design.md

## 2. Backend

- [x] 2.1 Delete the latest/update code and its tests, then `choose` the tested build and `claude_version_info` with `tested` (SRS-FR-232, SRS-FR-178; remove SRS-FR-183, SRS-FR-184, SRS-FR-185)
- [x] 2.2 `session_env` sets `DISABLE_AUTOUPDATER=1` (SRS-FR-186)
- [x] 2.3 `Settings::default` permission mode default (SRS-FR-177)

## 3. Window

- [x] 3.1 Delete Update ngay, the latest line, the chip and their tests and labels; show "(đã ghim)" / "(chưa test)" (SRS-FR-178)
- [x] 3.2 `ClaudeVersionWarning` in the main window (SRS-FR-187)

## 4. Verify

- [x] 4.1 Real app with the fake model: new session runs `--permission-mode default` with `DISABLE_AUTOUPDATER=1`; Settings and main window show the version marks (SC-1 to SC-5). Shown 2026-12-25 on Windows 11 with Claude Code 2.1.358 on PATH: SC-1, SC-3 (exe `~/.local/bin/claude.exe`), SC-4 (a Bash step in the session printed `AU=1`), SC-5. SC-2 shown only by unit tests and the A-19 spawn check: 2.1.332 is not installed on this machine
