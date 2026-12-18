export type HistoryPosition = number | null; // index into history (oldest first); null = not browsing

/** One ↑ ("up") or ↓ ("down") step. Returns null when the step changes nothing. */
export function historyStep(
  history: readonly string[],
  position: HistoryPosition,
  dir: "up" | "down",
): { position: HistoryPosition; text: string } | null {
  if (dir === "up") {
    const next = position === null ? history.length - 1 : position - 1;
    return next < 0 ? null : { position: next, text: history[next] };
  }
  if (position === null) return null;
  const next = position + 1;
  return next >= history.length ? { position: null, text: "" } : { position: next, text: history[next] };
}
