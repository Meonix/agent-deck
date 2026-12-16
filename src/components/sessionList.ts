import type { SessionRow } from "../api/sessions";
import { labels } from "../labels";

export type ListedSession = SessionRow & { live: boolean };
/** A session that has a pane; `title` is its session name, `live` is false on a Stopped Card. */
export type OpenSession = { sessionId: string; workspaceId: string; title: string; openedAt: number; live: boolean };

const MINUTE = 60_000;
const HOUR = 60 * MINUTE;

/** Relative last-activity label, as in the design ("2 giờ trước", "hôm qua"). */
export function formatWhen(ms: number, now: number): string {
  const ago = Math.max(0, now - ms);
  if (ago < MINUTE) return labels.justNow;
  if (ago < HOUR) return labels.minutesAgo(Math.floor(ago / MINUTE));
  if (ago < 24 * HOUR) return labels.hoursAgo(Math.floor(ago / HOUR));
  const then = new Date(ms);
  const days = Math.round((startOfDay(new Date(now)) - startOfDay(then)) / (24 * HOUR));
  // A 25-hour day (DST) can put a same-day time over 24 h ago.
  if (days <= 0) return labels.hoursAgo(Math.floor(ago / HOUR));
  if (days === 1) return labels.yesterday;
  if (days < 7) return labels.daysAgo(days);
  if (days < 14) return labels.lastWeek;
  return calendarDate(then, now);
}

function calendarDate(then: Date, now: number): string {
  const [day, month] = [then.getDate(), then.getMonth() + 1];
  return then.getFullYear() === new Date(now).getFullYear() ? labels.date(day, month) : labels.dateWithYear(day, month, then.getFullYear());
}

/** The time of day, with the date when it was not today. */
export function formatClock(ms: number, now: number): string {
  const then = new Date(ms);
  const clock = [then.getHours(), then.getMinutes()].map((n) => String(n).padStart(2, "0")).join(":");
  return startOfDay(then) === startOfDay(new Date(now)) ? clock : `${clock} ${calendarDate(then, now)}`;
}

function startOfDay(date: Date): number {
  return new Date(date.getFullYear(), date.getMonth(), date.getDate()).getTime();
}

/**
 * The scanned sessions plus the ones open in panes of this workspace: those are `Live`
 * (SRS-FR-012), and one Claude Code has not written to disk yet still gets its row (SRS-FR-019).
 * A session that has a pane shows its name in place of the title (RULE-01).
 */
export function mergeSessions(scanned: SessionRow[], open: OpenSession[], workspaceId: string): ListedSession[] {
  const here = new Map(open.filter((o) => o.workspaceId === workspaceId).map((o) => [o.sessionId, o]));
  const rows: ListedSession[] = scanned.map((row) => {
    const pane = here.get(row.id);
    return { ...row, title: pane?.title ?? row.title, live: pane?.live ?? false };
  });
  const known = new Set(scanned.map((row) => row.id));
  for (const pane of here.values()) {
    if (pane.live && !known.has(pane.sessionId)) {
      rows.push({ id: pane.sessionId, title: pane.title, lastActivity: pane.openedAt, live: true });
    }
  }
  return rows.sort((a, b) => b.lastActivity - a.lastActivity);
}
