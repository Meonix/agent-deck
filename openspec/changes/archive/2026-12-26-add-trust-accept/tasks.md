## 1. Backend

- [x] 1.1 Capture the trust box of the installed Claude Code (2.1.358, Windows) in a scratch config and folder, no prompt sent; add it as a fixture
- [x] 1.2 `trust_accept.rs`: `parse` and `TrustWatch::step` with remote's pacing and the 10 s window (SRS-FR-197)
- [x] 1.3 `folder_declares`: hooks, permissions, MCP servers, unreadable files (SRS-FR-197)
- [x] 1.4 Wire the watch into `StatusTracker` (`output`, `look_again`, wake-up) and install it from `PtySpawner` only when the folder declares nothing; give-up diagnostics line (SRS-FR-197)

## 2. Verify

- [x] 2.1 Real app on Windows: a new scratch folder is trusted with no key from the user; a folder with hooks keeps the Approval Strip
