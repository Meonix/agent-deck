/** The Home Terminal's height as a share of the window: limits, keys, drag and the stored value (SRS-FR-226). */

export const HOME_TERMINAL_HEIGHT_KEY = "agent-deck.homeTerminalHeight";
export const DEFAULT_HOME_TERMINAL_HEIGHT = 35;

export const MIN_HOME_TERMINAL_HEIGHT = 20;
export const MAX_HOME_TERMINAL_HEIGHT = 80;
const STEP = 5;

export function clampHeight(n: number): number {
  return Math.min(MAX_HOME_TERMINAL_HEIGHT, Math.max(MIN_HOME_TERMINAL_HEIGHT, Math.round(n)));
}

export function keyHeight(current: number, key: string): number | null {
  if (key === "ArrowUp") return clampHeight(current + STEP);
  if (key === "ArrowDown") return clampHeight(current - STEP);
  if (key === "Home") return MIN_HOME_TERMINAL_HEIGHT;
  if (key === "End") return MAX_HOME_TERMINAL_HEIGHT;
  return null;
}

export function storedHeight(raw: string | null): number {
  const n = Number(raw);
  if (raw === null || raw === "" || !Number.isFinite(n)) return DEFAULT_HOME_TERMINAL_HEIGHT;
  return clampHeight(n);
}

/** `bottom`: where the panel ends; the height still counts as a share of the whole window. */
export function dragHeight(pointerY: number, bottom: number, windowHeight: number): number {
  return clampHeight(((bottom - pointerY) / windowHeight) * 100);
}
