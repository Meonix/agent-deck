## 1. Windows tests for the process tree (pane-shell SRS-FR-062, SC-2 to SC-4)

- [x] 1.1 `src-tauri/src/shell.rs`: Windows test that closing the shell ends a process with its own console; RED against an edit that ends only the shell and against a job object without its kill flag, revert (GREEN)
- [x] 1.2 `src-tauri/src/shell.rs`: Windows test that typing `exit` ends the same kind of process; RED against a job object without its kill flag, revert (GREEN)

## 2. Checks

- [x] 2.1 Real app on Windows: hidden Pane Shell runs `npm run dev`, close the pane with × and confirm → the port stops answering and no process of the tree is left (SC-1)
- [x] 2.2 Run `cargo test`, `npx vitest run`, `npx tsc --noEmit`, `openspec validate --specs --strict` and `openspec validate update-pane-shell-tree --strict`
