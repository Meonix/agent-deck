export const DRAFT_KEY_PREFIX = "ad.draft.";

export type DraftStorage = Pick<Storage, "length" | "key" | "getItem" | "setItem" | "removeItem">;

type Kept = { workspaceId: string; text: string };

/** The unsent Composer text of each session, by conversation id (SRS-FR-206). */
export interface DraftStore {
  read(conversationId: string): string;
  /** An empty text removes the draft. */
  write(conversationId: string, workspaceId: string, text: string): void;
  kept(): { conversationId: string; workspaceId: string }[];
  remove(conversationId: string): void;
}

// Reading the storage object itself can throw too, so every use goes through here (agent-deck-remote draftStore).
function attempt<T>(action: () => T, fallback: T): T {
  try {
    return action();
  } catch {
    return fallback;
  }
}

function parse(raw: string | null): Kept | null {
  if (raw === null) return null;
  const value = attempt<unknown>(() => JSON.parse(raw), null);
  if (typeof value !== "object" || value === null) return null;
  const { workspaceId, text } = value as Record<string, unknown>;
  return typeof workspaceId === "string" && typeof text === "string" ? { workspaceId, text } : null;
}

export function draftStore(storage: () => DraftStorage): DraftStore {
  // What the storage refused stays here for this launch.
  const memory = new Map<string, Kept>();
  const keyOf = (id: string) => DRAFT_KEY_PREFIX + id;
  const stored = (id: string) => parse(attempt(() => storage().getItem(keyOf(id)), null));
  const ids = () =>
    attempt(() => {
      const found: string[] = [];
      const kept = storage();
      for (let i = 0; i < kept.length; i += 1) {
        const key = kept.key(i);
        if (key?.startsWith(DRAFT_KEY_PREFIX)) found.push(key.slice(DRAFT_KEY_PREFIX.length));
      }
      return found;
    }, []);
  const remove = (id: string) => {
    memory.delete(id);
    attempt(() => storage().removeItem(keyOf(id)), undefined);
  };
  return {
    read: (id) => (memory.get(id) ?? stored(id))?.text ?? "",
    write(id, workspaceId, text) {
      if (text === "") return remove(id);
      const kept = { workspaceId, text };
      const saved = attempt(() => {
        storage().setItem(keyOf(id), JSON.stringify(kept));
        return true;
      }, false);
      if (saved) memory.delete(id);
      else memory.set(id, kept);
    },
    kept() {
      const all = new Map<string, string>();
      for (const id of ids()) {
        const kept = stored(id);
        if (kept) all.set(id, kept.workspaceId);
      }
      memory.forEach((kept, id) => all.set(id, kept.workspaceId));
      return [...all].map(([conversationId, workspaceId]) => ({ conversationId, workspaceId }));
    },
    remove,
  };
}

export const browserDrafts = draftStore(() => window.localStorage);

type PruneInput = {
  workspaces: readonly { id: string; missing: boolean }[];
  /** The conversations of the open panes. */
  open: readonly string[];
  /** The session ids of a workspace's history. */
  list(workspaceId: string): Promise<string[]>;
};

/** Removes the drafts of sessions in neither the open panes nor their workspace's history; a history that cannot be read keeps its drafts. */
export async function pruneDrafts(drafts: DraftStore, { workspaces, open, list }: PruneInput): Promise<void> {
  const openIds = new Set(open);
  const known = new Map(workspaces.map((w) => [w.id, w]));
  const byWorkspace = new Map<string, string[]>();
  for (const { conversationId, workspaceId } of drafts.kept()) {
    if (openIds.has(conversationId)) continue;
    if (!known.has(workspaceId)) drafts.remove(conversationId);
    else byWorkspace.set(workspaceId, [...(byWorkspace.get(workspaceId) ?? []), conversationId]);
  }
  await Promise.all(
    [...byWorkspace].map(async ([workspaceId, ids]) => {
      if (known.get(workspaceId)!.missing) return;
      const listed = await list(workspaceId).then((found) => new Set(found), () => null);
      if (listed) ids.filter((id) => !listed.has(id)).forEach(drafts.remove);
    }),
  );
}
