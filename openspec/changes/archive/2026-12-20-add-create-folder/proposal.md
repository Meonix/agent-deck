## Why

BR-01 (BO-02: get back to work in an old session fast) has the user add, remove, choose and create working folders. CR-027 put Tạo folder con in the Folder Menu (SRS-FR-143) and added SRS-FR-228 and SRS-FR-229, but the app can only add a folder that already exists: a new project needs a trip to Explorer first.

## What Changes

- Folder Menu: Tạo folder con joins Chép đường dẫn and Bỏ folder (SRS-FR-143).
- Tạo folder con opens a small dialog "Tạo folder trong <workspace>" with a "Tên folder" field and Huỷ / Tạo. A valid name creates the folder inside that workspace's folder and adds it as a workspace, selected and in sight (SRS-FR-228).
- A bad name is refused with the reason under the field, and nothing is created (SRS-FR-229):
  - empty → "Nhập tên folder"
  - already there → "Đã có folder tên này"
  - holds one of / \ : * ? " < > | → "Tên không được chứa / \ : * ? " < > |"
  - ends with a dot or a space → "Tên không được kết thúc bằng dấu chấm hay khoảng trắng"
  - a reserved Windows name (CON, PRN, AUX, NUL, COM1–COM9, LPT1–LPT9, any case, with or without an extension) → "Tên này Windows dành riêng"
- The rule is checked in Rust, the same on Windows and macOS.

## Non-Goals

- A name that starts with a dot or a space, or holds a control character: the SRS says nothing; the operating system decides, and a refusal shows as "Không tạo được folder: <detail>". → /ba-change if a rule is wanted.
- Opening a session in the new folder, creating nested folders in one go, renaming or deleting folders.
- Tạo folder con on a `Missing` workspace gets no special case: the parent is gone, so it fails as "Không tạo được folder".

## Success Criteria

- SC-1: ⋯ on a workspace row shows Tạo folder con, Chép đường dẫn and Bỏ folder.
- SC-2: Tạo folder con on `Project`, name "demo", Tạo → the folder `Project\demo` exists on disk, and the row `demo` is in the Folder Tree, selected.
- SC-3: names "CON", "a:b", "x." and an existing folder name each leave the dialog open with their reason, and no folder is created.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `workspace-list`: SRS-FR-143 changed; SRS-FR-228 and SRS-FR-229 added.

## Impact

- Rust: new `workspace/create.rs` (name rule, create), a `create_workspace_folder` command in `commands.rs`, registered in `lib.rs`.
- UI: `api/workspaces.ts`, `useWorkspaces.ts`, `FolderMenu.tsx`, `WorkspaceSidebar.tsx`, a new `CreateFolderDialog.tsx`, `labels.ts`, their tests.
- Writes to disk: one new empty folder, only inside a folder already in the workspace list.
