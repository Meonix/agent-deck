import type { UsageWindow } from "../api/sessions";

const two = (n: number) => String(n).padStart(2, "0");

/** "HH:MM" for the 5-hour window, "HH:MM DD/MM" for the week (design D6). */
export function resetText(window: UsageWindow, resetsAt: number): string {
  const at = new Date(resetsAt * 1000);
  const clock = `${two(at.getHours())}:${two(at.getMinutes())}`;
  return window === "five_hour" ? clock : `${clock} ${two(at.getDate())}/${two(at.getMonth() + 1)}`;
}
