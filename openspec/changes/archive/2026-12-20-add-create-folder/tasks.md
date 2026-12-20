## 1. Rust

- [x] 1.1 `workspace/create.rs`: `check_name` and `create_folder` with their unit tests (SRS-FR-229, SRS-FR-228)
- [x] 1.2 `create_workspace_folder` command (`create_and_add` + test), registered in `lib.rs` (SRS-FR-228)

## 2. Window

- [x] 2.1 `createFolder` in `api/workspaces.ts` and `useWorkspaces`; labels (SRS-FR-228, SRS-FR-229)
- [x] 2.2 Tạo folder con in the Folder Menu and `CreateFolderDialog` in the Sidebar, with App tests (SRS-FR-143, SRS-FR-228, SRS-FR-229)

## 3. Check

- [x] 3.1 Real app with the scratch identifier and the fake model: SC-1, SC-2, SC-3
- [x] 3.2 `npx vitest run`, `npx tsc --noEmit`, `cargo test --lib`, `openspec validate --specs --strict`
