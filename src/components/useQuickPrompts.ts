import { useEffect, useSyncExternalStore } from "react";
import type { SessionsClient } from "../api/sessions";

/** Mirrors MAX_QUICK_PROMPTS in settings.rs, which refuses more (SRS-FR-208). */
export const MAX_QUICK_PROMPTS = 20;

/** The Quick Prompts shared by every pane's chips and the Settings group; null until read (SRS-FR-207, SRS-FR-208). */
export type QuickPromptList = {
  get(): readonly string[] | null;
  set(prompts: readonly string[]): void;
  subscribe(listener: () => void): () => void;
  /** Reads the list from Settings once. */
  load(): void;
};

function quickPromptList(client: SessionsClient): QuickPromptList {
  let prompts: readonly string[] | null = null;
  let asked = false;
  const listeners = new Set<() => void>();
  const list: QuickPromptList = {
    get: () => prompts,
    set(next) {
      prompts = next;
      listeners.forEach((listener) => listener());
    },
    subscribe(listener) {
      listeners.add(listener);
      return () => listeners.delete(listener);
    },
    load() {
      if (asked) return;
      asked = true;
      client.getSettings().then(
        (settings) => prompts === null && list.set(settings.quickPrompts ?? []),
        () => (asked = false),
      );
    },
  };
  return list;
}

const lists = new WeakMap<SessionsClient, QuickPromptList>();

export function quickPromptsOf(client: SessionsClient): QuickPromptList {
  let list = lists.get(client);
  if (!list) lists.set(client, (list = quickPromptList(client)));
  return list;
}

export function useQuickPrompts(client: SessionsClient): readonly string[] | null {
  const list = quickPromptsOf(client);
  useEffect(() => list.load(), [list]);
  return useSyncExternalStore(list.subscribe, list.get);
}
