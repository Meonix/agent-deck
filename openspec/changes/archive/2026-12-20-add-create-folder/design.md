## Context

The workspace list lives in Rust (`workspace::WorkspaceList`, saved by `WorkspaceStore`); the window adds a folder through `add_workspace`, which checks the path and calls `add_and_save`. The Folder Menu (`FolderMenu.tsx`) is rendered by `WorkspaceSidebar` for every workspace row. agent-deck-remote has a create-folder rule (`server/src/workspace/create.rs`) tied to its browse root; it differs from SRS-FR-229 (it refuses leading dots, not reserved names), so it is read, not copied. design/ has no drawing of this dialog; it reuses the look of ConfirmDialog and the "Tên phiên" field of the Session Chooser.

## Goals / Non-Goals

**Goals:** SRS-FR-143, SRS-FR-228, SRS-FR-229 as written. **Non-Goals:** see proposal.

## Decisions

### D1 One Rust command checks, creates and adds
`create_workspace_folder(parent, name)` in `commands.rs`: the parent must pass `validate_folder`, `workspace::create::create_folder(parent, name)` checks the name and calls `fs::create_dir`, then `add_and_save` adds the new path. Errors go back as strings: `empty_name`, `name_taken`, `bad_char`, `bad_end`, `reserved_name`; anything else is the system's message. `create_dir` never overwrites and fails with `AlreadyExists` on any entry of that name, which becomes `name_taken`.
Alternative: check the name in TypeScript and create through the Tauri fs plugin. Rejected at GATE 1: the rule would sit in the window and the app would need a write permission it does not have.

### D2 The name rule is one pure function
`check_name(name) -> Result<(), NameError>` in `workspace/create.rs`, order: empty, forbidden character, ends with dot or space, reserved. It does not touch the disk; `name_taken` comes only from `create_dir`, so there is no check-then-create race.

### D3 The dialog belongs to the Sidebar
`WorkspaceSidebar` holds which workspace the dialog is for and renders `CreateFolderDialog` (fixed scrim over the window). It owns "Folder khác" too, so on success it opens that group and the new row, selected by `useWorkspaces`, is in sight. Focus: the field on open (`useModalFocus`), ⋯ of the parent on close.

### D4 The window keeps the reason codes in one map
`tauriWorkspacesClient.createFolder` returns `{ ok: true, id } | { ok: false, reason, message? }` like `remove`; `CreateFolderDialog` maps each reason to its label and shows "Không tạo được folder: <message>" for the rest.

## Test seams

- Rust `workspace::create::check_name`: every SRS-FR-229 reason, reserved names in any case and with an extension, ordinary names ("demo", "a.b", "dự án", "CONsole") accepted.
- Rust `workspace::create::create_folder` on a temp dir: creates the folder; a folder or a file of that name → `name_taken` and nothing changed; a bad name creates nothing.
- Rust `commands::create_and_add` (the command body without Tauri state): the new path is in the list and saved.
- Window, through `App` with a fake `WorkspacesClient` (as the other sidebar tests): menu items; Tạo / Enter calls `createFolder(parent path, name)`; success closes the dialog and shows the new row selected; each reason shows its text and keeps the dialog; Huỷ / Esc returns focus to ⋯.
- Real app (scratch identifier, folder in the scratchpad): SC-1 to SC-3.

## Risks / Trade-offs

- [The list save fails after the folder was made] → the folder stays on disk, not in the list, and the error is shown; adding it with Thêm folder works. Removing a folder the user may already use is worse than leaving it.
- [Windows-only reserved names refused on macOS] → the SRS asks for one rule everywhere; a folder made on a Mac stays usable on Windows.
