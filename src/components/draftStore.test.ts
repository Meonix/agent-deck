import { describe, expect, it, vi } from "vitest";
import { DRAFT_KEY_PREFIX, draftStore, pruneDrafts, type DraftStorage } from "./draftStore";

function memoryStorage(): DraftStorage & { data: Map<string, string> } {
  const data = new Map<string, string>();
  return {
    data,
    get length() {
      return data.size;
    },
    key: (i) => [...data.keys()][i] ?? null,
    getItem: (k) => data.get(k) ?? null,
    setItem: (k, v) => void data.set(k, v),
    removeItem: (k) => void data.delete(k),
  };
}

describe("draftStore (SRS-FR-206)", () => {
  it("keeps a draft by conversation id for a later store on the same storage", () => {
    const storage = memoryStorage();
    draftStore(() => storage).write("c1", "w1", "gõ dở");
    expect(draftStore(() => storage).read("c1")).toBe("gõ dở");
    expect(draftStore(() => storage).read("c2")).toBe("");
  });

  it("removes the draft once it is empty", () => {
    const storage = memoryStorage();
    const drafts = draftStore(() => storage);
    drafts.write("c1", "w1", "x");
    drafts.write("c1", "w1", "");
    expect(storage.data.size).toBe(0);
    expect(drafts.read("c1")).toBe("");
  });

  it("keeps the draft in memory when the storage refuses it", () => {
    const storage = memoryStorage();
    storage.setItem = () => {
      throw new Error("quota");
    };
    const drafts = draftStore(() => storage);
    drafts.write("c1", "w1", "x");
    expect(drafts.read("c1")).toBe("x");
  });

  it("ignores a kept value it cannot read", () => {
    const storage = memoryStorage();
    storage.setItem(DRAFT_KEY_PREFIX + "c1", "{not json");
    expect(draftStore(() => storage).read("c1")).toBe("");
  });
});

describe("pruneDrafts (SRS-FR-206)", () => {
  it("removes drafts of sessions in neither the open panes nor their workspace's history", async () => {
    const storage = memoryStorage();
    const drafts = draftStore(() => storage);
    drafts.write("listed", "w1", "a");
    drafts.write("gone", "w1", "b");
    drafts.write("open", "w1", "c");
    drafts.write("unread", "w2", "d");
    drafts.write("missing", "w3", "e");
    drafts.write("removed", "w4", "f");
    const list = vi.fn(async (workspaceId: string) => {
      if (workspaceId === "w2") throw new Error("no");
      return ["listed"];
    });
    await pruneDrafts(drafts, {
      workspaces: [
        { id: "w1", missing: false },
        { id: "w2", missing: false },
        { id: "w3", missing: true },
      ],
      open: ["open"],
      list,
    });
    const fresh = draftStore(() => storage);
    expect(["listed", "gone", "open", "unread", "missing", "removed"].filter((id) => fresh.read(id) !== "")).toEqual([
      "listed",
      "open",
      "unread",
      "missing",
    ]);
    expect(list).toHaveBeenCalledTimes(2);
  });
});
