import { type Dispatch, type RefObject, type SetStateAction, useEffect, useLayoutEffect, useRef, useState } from "react";
import type { SavedFile, SessionsClient } from "../api/sessions";
import type { Chip } from "./AttachmentChips";
import { insertPaths, removePath, tooLarge } from "./attachments";

type Options = {
  client: SessionsClient;
  /** The pane whose Composer this is; clearing keeps its Prompt Files while it is open. */
  paneId: string;
  draft: string;
  setDraft: Dispatch<SetStateAction<string>>;
  /** The Composer's textarea: attached paths go in at its caret. */
  inputRef: RefObject<HTMLTextAreaElement | null>;
  /** Paths went into the draft, so it is no longer a recalled prompt. */
  onInsert(): void;
};

type Entry =
  | { id: string; kind: "busy"; name: string; done: number; total: number }
  | { id: string; kind: "ok"; name: string; size: number; path: string }
  | { id: string; kind: "error"; name: string };

type Progress = (done: number, total: number) => void;

/** Pasted bytes go to the backend in steps this big, so the chip can show the percent stored (SRS-FR-214). */
const STEP = 1024 * 1024;

const baseName = (path: string) => path.split(/[/\\]/).pop() || path;

/** The files attached to a Composer's draft and their chips (SRS-FR-161, SRS-FR-162, SRS-FR-214). */
export function useAttachments({ client, paneId, draft, setDraft, inputRef, onInsert }: Options) {
  const [entries, setEntries] = useState<Entry[]>([]);
  // One file is stored at a time, in the order given; Huỷ ends the wait on its own file at once.
  const queue = useRef<Promise<void>>(Promise.resolve());
  const stops = useRef(new Map<string, () => void>());
  const cancelled = useRef(new Set<string>());
  const live = (id: string) => !cancelled.current.has(id);

  // Where the caret goes once the draft holding the attached paths is in the textarea.
  const pendingCaret = useRef<number | null>(null);
  useLayoutEffect(() => {
    const el = inputRef.current;
    const at = pendingCaret.current;
    if (!el || at === null || el.value !== draft) return;
    pendingCaret.current = null;
    el.setSelectionRange(at, at);
    el.focus();
  });

  const update = (id: string, next: Entry | null) =>
    setEntries((prev) => (next ? prev.map((e) => (e.id === id ? next : e)) : prev.filter((e) => e.id !== id)));

  const insert = (path: string) => {
    onInsert();
    const el = inputRef.current;
    setDraft((current) => {
      const at = el && el.value === current ? el.selectionStart : current.length;
      const next = insertPaths(current, at, [path]);
      pendingCaret.current = next.caret;
      return next.text;
    });
  };

  const run = (name: string, total: number, store: (id: string, progress: Progress) => Promise<SavedFile>) => {
    const id = crypto.randomUUID();
    setEntries((prev) => [...prev, { id, kind: "busy", name, done: 0, total }]);
    queue.current = queue.current.then(async () => {
      if (!live(id)) return;
      const stopped = new Promise<never>((_, reject) => stops.current.set(id, () => reject("cancelled")));
      try {
        const progress: Progress = (done, all) => live(id) && update(id, { id, kind: "busy", name, done, total: all });
        const saved = await Promise.race([store(id, progress), stopped]);
        if (!live(id)) return;
        update(id, { id, kind: "ok", name: saved.name, size: saved.size, path: saved.path });
        insert(saved.path);
      } catch (reason) {
        if (!live(id)) return;
        update(id, reason === "too_large" ? { id, kind: "error", name } : null);
        // A failure in the window leaves the backend's upload open.
        if (reason !== "cancelled") void client.cancelPromptFile(id).catch(() => {});
      } finally {
        stops.current.delete(id);
      }
    });
  };

  const cancel = (id: string) => {
    cancelled.current.add(id);
    stops.current.get(id)?.();
    update(id, null);
    void client.cancelPromptFile(id).catch(() => {});
  };

  // Attaches still running when the pane closes are stopped, so no copy is left without its pane.
  const entriesRef = useRef(entries);
  entriesRef.current = entries;
  const clientRef = useRef(client);
  clientRef.current = client;
  useEffect(
    () => () => {
      for (const e of entriesRef.current) if (e.kind === "busy") void clientRef.current.cancelPromptFile(e.id).catch(() => {});
    },
    [],
  );

  const onPasteFiles = (files: File[]) => {
    for (const file of files) {
      const name = file.name || "file";
      if (tooLarge(file.size)) {
        setEntries((prev) => [...prev, { id: crypto.randomUUID(), kind: "error", name }]);
        continue;
      }
      run(name, file.size, async (id, progress) => {
        await client.beginPromptFile(id, name, file.size, paneId);
        for (let at = 0; at < file.size; at += STEP) {
          if (!live(id)) throw "cancelled";
          const done = await client.appendPromptFile(id, new Uint8Array(await file.slice(at, at + STEP).arrayBuffer()));
          progress(done, file.size);
        }
        if (!live(id)) throw "cancelled";
        return client.finishPromptFile(id);
      });
    }
  };

  /** Dropped or picked paths, copied by the backend. */
  const attachPaths = (paths: string[]) => {
    for (const path of paths) run(baseName(path), 0, (id, progress) => client.copyPromptFile(id, path, paneId, progress));
  };

  const pick = () => {
    void client.pickFiles().then(attachPaths, () => {});
  };

  // A path the user deleted by hand loses its chip; the index of each chip points back into `entries`.
  const shown = entries.flatMap((e): { entry: Entry; chip: Chip }[] => {
    if (e.kind === "error") return [{ entry: e, chip: { kind: "error", name: e.name } }];
    if (e.kind === "busy") return [{ entry: e, chip: { kind: "busy", name: e.name, percent: e.total > 0 ? Math.floor((e.done * 100) / e.total) : 0 } }];
    return draft.includes(e.path) ? [{ entry: e, chip: { kind: "ok", name: e.name, size: e.size, path: e.path } }] : [];
  });
  const chips = shown.map((s) => s.chip);
  const onRemoveChip = (index: number) => {
    const entry = shown[index]?.entry;
    if (!entry) return;
    if (entry.kind === "busy") return cancel(entry.id);
    if (entry.kind === "ok") setDraft(removePath(draft, entry.path));
    update(entry.id, null);
  };

  /** After a send: the chips of stored and refused files go, attaches still running go on. */
  const clear = () => setEntries((prev) => prev.filter((e) => e.kind === "busy"));

  /** Xoá prompt: every chip goes and running attaches stop (SRS-FR-212). */
  const dropAll = () => {
    entries.filter((e) => e.kind === "busy").forEach((e) => cancel(e.id));
    setEntries([]);
  };

  return { attachPaths, pick, chips, onRemoveChip, onPasteFiles, clear, dropAll };
}
