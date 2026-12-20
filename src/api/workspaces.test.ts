import { beforeEach, describe, expect, it, vi } from "vitest";

const invoke = vi.hoisted(() => vi.fn());
vi.mock("@tauri-apps/api/core", () => ({ invoke }));
vi.mock("@tauri-apps/plugin-dialog", () => ({ open: vi.fn() }));

import { tauriWorkspacesClient } from "./workspaces";

beforeEach(() => {
  invoke.mockReset();
});

describe("tauriWorkspacesClient.createFolder (SRS-FR-228, SRS-FR-229)", () => {
  it("sends parent and name and returns the new workspace id", async () => {
    invoke.mockResolvedValue({ outcome: "added", id: "w1" });
    await expect(tauriWorkspacesClient.createFolder("D:\\Project", "demo")).resolves.toEqual({ ok: true, id: "w1" });
    expect(invoke).toHaveBeenCalledWith("create_workspace_folder", { parent: "D:\\Project", name: "demo" });
  });

  it.each(["empty_name", "name_taken", "bad_char", "bad_end", "reserved_name"])("passes the reason %s on", async (reason) => {
    invoke.mockRejectedValue(reason);
    await expect(tauriWorkspacesClient.createFolder("/p", "x")).resolves.toEqual({ ok: false, reason });
  });

  it("says only that it failed when the parent folder is gone, without the raw code", async () => {
    invoke.mockRejectedValue("invalid_folder");
    await expect(tauriWorkspacesClient.createFolder("/gone", "x")).resolves.toEqual({ ok: false, reason: "failed" });
  });

  it("turns any other refusal into failed with the system's message", async () => {
    invoke.mockRejectedValue("Access is denied. (os error 5)");
    await expect(tauriWorkspacesClient.createFolder("/p", "x")).resolves.toEqual({
      ok: false,
      reason: "failed",
      message: "Access is denied. (os error 5)",
    });
  });
});
