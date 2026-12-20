import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";

export type Workspace = { id: string; name: string; path: string; missing: boolean };
export type AddResult = { outcome: "added" | "alreadyPresent"; id: string };
export type RemoveResult =
  | { ok: true }
  | { ok: false; reason: "has_open_panes" | "not_found" | "io"; message?: string };

/** The codes `workspace::create` sends for a refused name (SRS-FR-229). */
const NAME_REASONS = ["empty_name", "name_taken", "bad_char", "bad_end", "reserved_name"] as const;
export type CreateFolderReason = (typeof NAME_REASONS)[number] | "failed";
export type CreateFolderResult = { ok: true; id: string } | { ok: false; reason: CreateFolderReason; message?: string };

export interface WorkspacesClient {
  list(): Promise<Workspace[]>;
  pickFolder(): Promise<string | null>;
  add(path: string): Promise<AddResult>;
  remove(id: string): Promise<RemoveResult>;
  /** Tạo folder con: makes `name` inside `parent` and adds it as a workspace (SRS-FR-228). */
  createFolder(parent: string, name: string): Promise<CreateFolderResult>;
}

export const tauriWorkspacesClient: WorkspacesClient = {
  list: () => invoke<Workspace[]>("list_workspaces"),

  async pickFolder() {
    const picked = await open({ directory: true, multiple: false });
    return typeof picked === "string" ? picked : null;
  },

  add: (path) => invoke<AddResult>("add_workspace", { path }),

  async createFolder(parent, name) {
    try {
      const added = await invoke<AddResult>("create_workspace_folder", { parent, name });
      return { ok: true, id: added.id };
    } catch (e) {
      const message = String(e);
      if ((NAME_REASONS as readonly string[]).includes(message)) return { ok: false, reason: message as CreateFolderReason };
      // `invalid_folder`: the parent is gone (a Missing workspace); the code means nothing to the user.
      return message === "invalid_folder" ? { ok: false, reason: "failed" } : { ok: false, reason: "failed", message };
    }
  },

  async remove(id) {
    try {
      await invoke<void>("remove_workspace", { id });
      return { ok: true };
    } catch (e) {
      const message = String(e);
      if (message === "has_open_panes" || message === "not_found") {
        return { ok: false, reason: message };
      }
      return { ok: false, reason: "io", message };
    }
  },
};
