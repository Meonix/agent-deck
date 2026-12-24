import type { ChatItem } from "./chatState";

/** The prompts of the conversation, oldest first: blanks left out, a repeat of the one before kept once (SRS-FR-158). */
export function promptHistory(items: readonly ChatItem[]): string[] {
  const out: string[] = [];
  for (const item of items) {
    if (item.kind !== "prompt" || item.text.trim() === "" || out[out.length - 1] === item.text) continue;
    out.push(item.text);
  }
  return out;
}

export type HistoryPosition = number | null; // index into history (oldest first); null = not browsing

/** One ↑ ("up") or ↓ ("down") step. Returns null when the step changes nothing. */
export function historyStep(
  history: readonly string[],
  position: HistoryPosition,
  dir: "up" | "down",
): { position: HistoryPosition; text: string } | null {
  if (dir === "up") {
    // The history can shrink mid-walk, as after `/clear`.
    const next = position === null ? history.length - 1 : Math.min(position, history.length) - 1;
    return next < 0 ? null : { position: next, text: history[next] };
  }
  if (position === null) return null;
  const next = position + 1;
  return next >= history.length ? { position: null, text: "" } : { position: next, text: history[next] };
}

const LEADING_BLANK_LINES = /^(?:[^\S\n]*\r?\n)+/;
const TRAILING_BLANK_LINES = /(?:\r?\n[^\S\n]*)+$/;

/** A passage as a markdown quote, ending on an empty line for the caret (SRS-FR-211). */
export function quoteOf(passage: string): string {
  const trimmed = passage.replace(LEADING_BLANK_LINES, "").replace(TRAILING_BLANK_LINES, "");
  return `${trimmed.split(/\r?\n/).map((line) => `> ${line}`).join("\n")}\n`;
}

/** `text` alone in a blank draft, else on its own line after the draft (agent-deck-remote MainPage). */
export function withStep(draft: string, text: string): string {
  if (draft.trim() === "") return text;
  return draft.endsWith("\n") ? draft + text : `${draft}\n${text}`;
}

/** The draft with `quote` on its own line after the text already there. */
export function withQuote(draft: string, quote: string): string {
  return draft === "" || draft.endsWith("\n") ? draft + quote : `${draft}\n${quote}`;
}
