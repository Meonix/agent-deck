import { describe, expect, it } from "vitest";
import { labels } from "../labels";
import { formatClock, formatWhen, mergeSessions } from "./sessionList";

describe("formatWhen", () => {
  const now = new Date(2026, 9, 16, 14, 0).getTime();
  const at = (y: number, m: number, d: number, h: number, min = 0) => new Date(y, m, d, h, min).getTime();

  it("labels recent times like the design", () => {
    expect(formatWhen(now - 20_000, now)).toBe(labels.justNow);
    expect(formatWhen(now - 2 * 60_000, now)).toBe(labels.minutesAgo(2));
    expect(formatWhen(now - 59 * 60_000, now)).toBe(labels.minutesAgo(59));
    expect(formatWhen(now - 60 * 60_000, now)).toBe(labels.hoursAgo(1));
    expect(formatWhen(at(2026, 9, 15, 15), now)).toBe(labels.hoursAgo(23));
    expect(formatWhen(at(2026, 9, 15, 9), now)).toBe(labels.yesterday);
    expect(formatWhen(at(2026, 9, 13, 9), now)).toBe(labels.daysAgo(3));
    expect(formatWhen(at(2026, 9, 7, 9), now)).toBe(labels.lastWeek);
    expect(formatWhen(at(2026, 9, 2, 9), now)).toBe(labels.date(2, 10));
    expect(formatWhen(at(2025, 11, 30, 9), now)).toBe(labels.dateWithYear(30, 12, 2025));
  });

  it("says hours, not yesterday, for a time earlier the same day (the branch a 25-hour DST day needs)", () => {
    const longDay = new Date(2026, 9, 25, 23, 50).getTime();
    expect(formatWhen(new Date(2026, 9, 25, 0, 10).getTime(), longDay)).toMatch(new RegExp(`^${labels.hoursAgo(0).replace("0", "\\d+")}$`));
  });

  it("treats a time in the future as now", () => {
    expect(formatWhen(now + 5_000, now)).toBe(labels.justNow);
  });
});

describe("formatClock", () => {
  const now = new Date(2026, 11, 12, 14, 0).getTime();

  it("is the time of day, with the date when it was not today", () => {
    expect(formatClock(new Date(2026, 11, 12, 9, 12).getTime(), now)).toBe("09:12");
    expect(formatClock(new Date(2026, 11, 11, 23, 5).getTime(), now)).toBe("23:05 11/12");
    expect(formatClock(new Date(2025, 11, 12, 9, 12).getTime(), now)).toBe("09:12 12/12/2025");
  });
});

describe("mergeSessions", () => {
  const scanned = [
    { id: "b", title: "Scaffold Tauri app", lastActivity: 300 },
    { id: "a", title: "Init repo", lastActivity: 100 },
  ];

  it("keeps the scan order and marks sessions open in a pane as Live", () => {
    const rows = mergeSessions(scanned, [{ sessionId: "a", workspaceId: "w", title: "Init repo", openedAt: 50, live: true }], "w");
    expect(rows.map((r) => [r.id, r.title, r.live])).toEqual([
      ["b", "Scaffold Tauri app", false],
      ["a", "Init repo", true],
    ]);
  });

  it("adds a new pane session missing from the scan, newest first, with its name", () => {
    const rows = mergeSessions(scanned, [{ sessionId: "n", workspaceId: "w", title: "Fix login", openedAt: 400, live: true }], "w");
    expect(rows.map((r) => [r.id, r.title, r.lastActivity, r.live])).toEqual([
      ["n", "Fix login", 400, true],
      ["b", "Scaffold Tauri app", 300, false],
      ["a", "Init repo", 100, false],
    ]);
  });

  it("ignores panes of other workspaces and shows an open session's name (RULE-01)", () => {
    const rows = mergeSessions(
      scanned,
      [
        { sessionId: "x", workspaceId: "other", title: "Elsewhere", openedAt: 999, live: true },
        { sessionId: "b", workspaceId: "w", title: "Sửa login", openedAt: 1, live: true },
      ],
      "w",
    );
    expect(rows.map((r) => [r.id, r.title])).toEqual([
      ["b", "Sửa login"],
      ["a", "Init repo"],
    ]);
  });

  it("names a stopped session without marking it open, and adds no row for one that is not on disk", () => {
    const stopped = (sessionId: string) => ({ sessionId, workspaceId: "w", title: "Sửa login", openedAt: 1, live: false });
    expect(mergeSessions(scanned, [stopped("b"), stopped("gone")], "w").map((r) => [r.id, r.title, r.live])).toEqual([
      ["b", "Sửa login", false],
      ["a", "Init repo", false],
    ]);
  });
});
