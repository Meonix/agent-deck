import { labels } from "../labels";

/** `time` is the transcript record's ISO timestamp. */
export type ChatItem =
  | { kind: "prompt"; key: string; text: string; time?: string }
  | { kind: "reply"; key: string; text: string; time?: string }
  | { kind: "thinking"; key: string; durationMs?: number }
  | { kind: "tool"; key: string; id: string; name: string; arg: string | null; detail?: ToolDetail; time?: string }
  /** `images`: how many supported image blocks the result holds, read with `chatImage`. */
  | { kind: "result"; key: string; toolId: string; text: string; isError: boolean; images: number }
  | { kind: "turnEnd"; key: string; durationMs: number; time?: string };

export type ToolDetail = { question: { text: string; multiSelect: boolean; count: number; options: string[] } };

export type ToolResult = { text: string; isError: boolean; images: number };

export type ChatEntry =
  | Exclude<ChatItem, { kind: "tool" | "result" }>
  | (Extract<ChatItem, { kind: "tool" }> & { result: ToolResult | null });

export type ChatMessage = { reset?: true; items?: ChatItem[]; unreadable?: true };

export type ChatState = { loading: boolean; unreadable: boolean; items: ChatEntry[];
  /** Results whose tool has not arrived yet, by tool id. */
  held: Record<string, { key: string; result: ToolResult }>;
};

/** A running subagent; one known only from a turn's background tasks has type "subagent" and no time. */
export type ActivityAgent = { id: string; type: string; description: string | null; startedAt: number | null };

export type Activity = {
  /** The oldest running main-thread tool; `toolStartedAt` is epoch ms. */
  tool: string | null;
  arg: string | null;
  toolStartedAt: number | null;
  /** The other running main-thread tools. */
  toolsMore: number;
  /** The share of context used, for the Context Ring (SRS-FR-220). */
  context: number | null;
  shells: number;
  /** The number of `agents` rows. */
  subagents: number;
  agents: ActivityAgent[];
  monitors: number;
  workflows: number;
};

export const initialChat: ChatState = { loading: true, unreadable: false, items: [], held: {} };

export function applyChat(state: ChatState, message: ChatMessage): ChatState {
  if (message.unreadable) return { ...state, loading: false, unreadable: true };
  const base: ChatState = message.reset ? { loading: false, unreadable: false, items: [], held: {} } : state;
  const items = [...base.items];
  const held = { ...base.held };
  const keys = new Set(items.map((i) => i.key));
  for (const o of Object.values(held)) keys.add(o.key);
  for (const item of message.items ?? []) {
    if (keys.has(item.key)) continue;
    keys.add(item.key);
    if (item.kind === "result") {
      const result = { text: item.text, isError: item.isError, images: item.images };
      const at = items.findIndex((i) => i.kind === "tool" && i.id === item.toolId);
      if (at >= 0) items[at] = { ...(items[at] as Extract<ChatEntry, { kind: "tool" }>), result };
      else held[item.toolId] = { key: item.key, result };
    } else if (item.kind === "tool") {
      items.push({ ...item, result: held[item.id]?.result ?? null });
      delete held[item.id];
    } else {
      items.push(item);
    }
  }
  return { ...base, items, held };
}

/**
 * The Activity Bar's count parts in order; zero counts are left out. Subagents are counted only in
 * Background: while Running each has its own row (SRS-FR-152, SRS-FR-189).
 */
export function activityParts(activity: Activity, background: boolean): string[] {
  const parts: string[] = [];
  if (activity.shells > 0) parts.push(labels.activity.shells(activity.shells));
  if (background && activity.subagents > 0) parts.push(labels.activity.subagents(activity.subagents));
  if (activity.monitors > 0) parts.push(labels.activity.monitors(activity.monitors));
  if (activity.workflows > 0) parts.push(labels.activity.workflows(activity.workflows));
  return parts;
}
