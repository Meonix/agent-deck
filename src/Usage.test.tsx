import { act, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import css from "./index.css?raw";
import type { UsageView } from "./api/sessions";
import type { WorkspacesClient } from "./api/workspaces";
import App from "./App";
import { fakeAdapter, fakeSessions, type FakeSessions } from "./test/fakes";
import { labels } from "./labels";

function workspacesClient(): WorkspacesClient {
  return {
    list: vi.fn(async () => [{ id: "a", name: "agent-deck", path: "/p/agent-deck", missing: false }]),
    pickFolder: vi.fn(async () => null),
    add: vi.fn(async () => ({ outcome: "added" as const, id: "x" })),
    remove: vi.fn(async () => ({ ok: true as const })),
    createFolder: vi.fn(async () => ({ ok: true as const, id: "x" })),
  };
}

const secs = (d: Date) => Math.floor(d.getTime() / 1000);
const two = (n: number) => String(n).padStart(2, "0");
/** The first `hour`:`minute` at least `days` days ahead that is still to come, so a reset never lies in the past. */
function nextAt(hour: number, minute: number, days = 0): Date {
  const at = new Date();
  at.setDate(at.getDate() + days);
  at.setHours(hour, minute, 0, 0);
  if (at.getTime() <= Date.now()) at.setDate(at.getDate() + 1);
  return at;
}
const FIVE_RESET = secs(nextAt(14, 30));
const WEEK_AT = nextAt(9, 5, 7);
const WEEK_RESET = secs(WEEK_AT);
const WEEK_TEXT = `09:05 ${two(WEEK_AT.getDate())}/${two(WEEK_AT.getMonth() + 1)}`;
const view = (five: number | null, week: number | null): UsageView => ({
  fiveHour: five === null ? null : { percent: five, resetsAt: FIVE_RESET, warn: five >= 80 },
  week: week === null ? null : { percent: week, resetsAt: WEEK_RESET, warn: week >= 80 },
});

function setup(sessions: FakeSessions = fakeSessions()) {
  render(<App workspaces={workspacesClient()} sessions={sessions} createTerminal={() => fakeAdapter()} />);
  return { user: userEvent.setup(), sessions };
}

const usage = () => within(screen.getByRole("complementary", { name: labels.sidebar })).findByRole("group", { name: labels.usageTitle });
const row = async (name: RegExp) => within(await usage()).findByRole("button", { name });

describe("Usage windows (SRS-FR-241)", () => {
  it("shows both windows of the active profile", async () => {
    setup(fakeSessions({ usage: vi.fn(async () => view(34, 61)) }));
    expect(await row(/^5 giờ/)).toHaveTextContent("5 giờ34%");
    expect(await row(/^Tuần/)).toHaveTextContent("Tuần61%");
  });

  it("shows the reset time when a row is chosen", async () => {
    const { user } = setup(fakeSessions({ usage: vi.fn(async () => view(34, 61)) }));
    await user.click(await row(/^5 giờ/));
    expect(within(await usage()).getByText(labels.usageResetsAt("14:30"))).toBeInTheDocument();
    await user.click(await row(/^Tuần/));
    expect(within(await usage()).getByText(labels.usageResetsAt(WEEK_TEXT))).toBeInTheDocument();
    expect(within(await usage()).queryByText(labels.usageResetsAt("14:30"))).toBeNull();
    await user.click(await row(/^Tuần/));
    expect(within(await usage()).queryByText(labels.usageResetsAt(WEEK_TEXT))).toBeNull();
  });

  it("takes each new view the backend sends", async () => {
    const sessions = fakeSessions({ usage: vi.fn(async () => view(34, null)) });
    setup(sessions);
    await row(/^5 giờ/);
    act(() => sessions.emitUsage({ view: view(40, 2), warnings: [] }));
    expect(await row(/^5 giờ/)).toHaveTextContent("40%");
    expect(await row(/^Tuần/)).toHaveTextContent("2%");
  });

  it("keeps a newer event over a slower first answer", async () => {
    let answer: (v: UsageView) => void = () => {};
    const sessions = fakeSessions({ usage: vi.fn(() => new Promise<UsageView>((resolve) => (answer = resolve))) });
    setup(sessions);
    await vi.waitFor(() => expect(sessions.onUsage).toHaveBeenCalled());
    await act(async () => {});
    act(() => sessions.emitUsage({ view: view(82, null), warnings: [] }));
    await act(async () => answer(view(61, null)));
    expect(await row(/^5 giờ/)).toHaveTextContent("82%");
  });

  it("drops a passed window even when asking again fails", async () => {
    const soon = Math.floor(Date.now() / 1000) + 3;
    const usageCall = vi.fn(async (): Promise<UsageView> => ({ fiveHour: { percent: 90, resetsAt: soon, warn: true }, week: null }));
    setup(fakeSessions({ usage: usageCall }));
    await row(/^5 giờ/);
    usageCall.mockRejectedValue("failed");
    expect(await within(await usage()).findByText(labels.usageNoData, {}, { timeout: 8000 })).toBeInTheDocument();
  }, 12_000);

  it("asks again once a reset time has passed, so the window goes away", async () => {
    const soon = Math.floor(Date.now() / 1000) + 3;
    const first: UsageView = { fiveHour: { percent: 90, resetsAt: soon, warn: true }, week: null };
    const usageCall = vi.fn(async () => first);
    setup(fakeSessions({ usage: usageCall }));
    await row(/^5 giờ/);
    usageCall.mockResolvedValue(view(null, null));
    expect(await within(await usage()).findByText(labels.usageNoData, {}, { timeout: 8000 })).toBeInTheDocument();
  }, 12_000);
});

describe("No usage data (SRS-FR-242)", () => {
  it("shows Chưa có số liệu until a session reports", async () => {
    setup();
    expect(await within(await usage()).findByText(labels.usageNoData)).toBeInTheDocument();
    expect(within(await usage()).queryByRole("button")).toBeNull();
  });
});

describe("Usage warning (SRS-FR-243)", () => {
  it("shows one toast for a warning the backend sends", async () => {
    const sessions = fakeSessions();
    setup(sessions);
    await usage();
    act(() => sessions.emitUsage({ view: view(80, null), warnings: [{ window: "five_hour", percent: 80, resetsAt: FIVE_RESET }] }));
    expect(await screen.findByRole("alert")).toHaveTextContent("Đã dùng 80% hạn mức 5 giờ · đặt lại lúc 14:30");
  });

  it("names both windows when both are warned at once", async () => {
    const sessions = fakeSessions();
    setup(sessions);
    await usage();
    act(() =>
      sessions.emitUsage({
        view: view(85, 90),
        warnings: [
          { window: "five_hour", percent: 85, resetsAt: FIVE_RESET },
          { window: "week", percent: 90, resetsAt: WEEK_RESET },
        ],
      }),
    );
    const toast = await screen.findByRole("alert");
    expect(toast).toHaveTextContent(labels.usageWarning("five_hour", 85, "14:30"));
    expect(toast).toHaveTextContent(labels.usageWarning("week", 90, WEEK_TEXT));
  });

  it("shows no toast for a new view without warnings", async () => {
    const sessions = fakeSessions();
    setup(sessions);
    await usage();
    act(() => sessions.emitUsage({ view: view(90, null), warnings: [] }));
    await row(/^5 giờ/);
    expect(screen.queryByRole("alert")).toBeNull();
  });
});

describe("Account Card usage (SRS-FR-244)", () => {
  it("puts a row in the warning colour when the backend flags it", async () => {
    const flagged: UsageView = { fiveHour: { percent: 82, resetsAt: FIVE_RESET, warn: false }, week: { percent: 82, resetsAt: WEEK_RESET, warn: true } };
    setup(fakeSessions({ usage: vi.fn(async () => flagged) }));
    expect(await row(/^Tuần/)).toHaveClass("usage-warn");
    expect(await row(/^5 giờ/)).not.toHaveClass("usage-warn");
  });

  it("fills each bar to its share", async () => {
    setup(fakeSessions({ usage: vi.fn(async () => view(34, 61)) }));
    const bar = within(await row(/^5 giờ/)).getByRole("progressbar");
    expect(bar).toHaveAttribute("aria-valuenow", "34");
  });

  it("draws the warning row with the approval colours", () => {
    const rule = (selector: string) => css.match(new RegExp(`\\${selector}\\s*\\{([^}]*)\\}`))?.[1] ?? "";
    expect(rule(".usage-warn")).toMatch(/var\(--approval-bg\)/);
    expect(rule(".usage-warn")).toMatch(/var\(--approval-foreground\)/);
  });

  it("keeps the profile row opening the profile list", async () => {
    const { user } = setup();
    await user.click(await screen.findByRole("button", { name: labels.accountCard }));
    expect(screen.getByRole("dialog", { name: labels.accountTitle })).toBeInTheDocument();
  });
});
