import type { RememberedPane } from "../api/sessions";
import { type Layout, paneOrder, removePane } from "./paneTree";

const STORAGE_KEY = "adOpenPanes";
const VERSION = 2;

/** The layout alone: what each pane holds is in the Session Book, under the same ids. */
export type Snapshot = { version: typeof VERSION; layout: Layout };
/** Written by versions without a Session Book; its pane ids were new at every launch. */
export type OldSnapshot = { version: 1; layout: Layout; panes: Record<string, RememberedPane> };

/** The layout of the sessions `ids`: the space of the others goes to their neighbours, one without a place goes to the right. */
export function placePanes(layout: Layout | null, ids: string[]): Layout | null {
  let placed = layout;
  for (const id of paneOrder(layout)) {
    if (!ids.includes(id)) placed = placed && removePane(placed, id);
  }
  const shown = paneOrder(placed);
  for (const id of ids) {
    if (shown.includes(id)) continue;
    // One share of the width for each pane, so a long row keeps no pane too narrow to see.
    const ratio = shown.length / (shown.length + 1);
    placed = placed ? { split: "right", ratio, first: placed, second: { pane: id } } : { pane: id };
    shown.push(id);
  }
  return placed;
}

/** Gives the panes their new ids; one whose id is null, or already given to another pane, is left out. */
export function renamePanes(layout: Layout, ids: Record<string, string | null>): Layout | null {
  const given = new Set<string>();
  const rename = (node: Layout): Layout | null => {
    if ("pane" in node) {
      const id = ids[node.pane];
      if (!id || given.has(id)) return null;
      given.add(id);
      return { pane: id };
    }
    const first = rename(node.first);
    const second = rename(node.second);
    if (first === null) return second;
    return second === null ? first : { ...node, first, second };
  };
  return rename(layout);
}

export function readSnapshot(): Snapshot | OldSnapshot | null {
  try {
    const raw = localStorage.getItem(STORAGE_KEY);
    if (raw === null) return null;
    const value = JSON.parse(raw) as Snapshot | OldSnapshot;
    const ids = paneOrder(value.layout);
    if (ids.length === 0) return null;
    if (value.version === VERSION) return value;
    return value.version === 1 && ids.every((id) => id in value.panes) ? value : null;
  } catch {
    return null;
  }
}

export function writeLayout(layout: Layout | null) {
  try {
    if (layout) localStorage.setItem(STORAGE_KEY, JSON.stringify({ version: VERSION, layout } satisfies Snapshot));
    else localStorage.removeItem(STORAGE_KEY);
  } catch {
    // Not kept for the next launch; the panes of this one are unaffected.
  }
}
