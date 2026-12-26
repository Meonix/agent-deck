import { act, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { MachineReading } from "./api/sessions";
import type { WorkspacesClient } from "./api/workspaces";
import App from "./App";
import { MACHINE_POLL_MS } from "./components/useMachine";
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

const GIB = 2 ** 30;
const share = (used: number, total: number, warn = false) => ({ usedBytes: used * GIB, totalBytes: total * GIB, warn });
function reading(over: Partial<MachineReading> = {}): MachineReading {
  return {
    host: "box",
    drive: "C",
    cpu: { percent: 23, tempC: 61, hot: false },
    memory: share(11, 16),
    disk: share(330, 476),
    ssdTempC: 38,
    ...over,
  };
}

function setup(sessions: FakeSessions) {
  render(<App workspaces={workspacesClient()} sessions={sessions} createTerminal={() => fakeAdapter()} />);
  return { sessions };
}

const card = () => within(screen.getByRole("complementary", { name: labels.sidebar })).findByRole("group", { name: labels.machineTitle });
/** The card once a reading arrived; before that it shows only the loading bars. */
const loaded = () => within(screen.getByRole("complementary", { name: labels.sidebar })).findByRole("group", { name: labels.machineTitle, busy: false });
const row = async (name: string) => (await loaded()).querySelector(`[data-row="${name}"]`) as HTMLElement;

afterEach(() => {
  vi.useRealTimers();
  Object.defineProperty(document, "visibilityState", { configurable: true, get: () => "visible" });
});

describe("Machine Card (SRS-FR-250)", () => {
  it("shows the machine's readings under the Account Card", async () => {
    setup(fakeSessions({ machineReading: vi.fn(async () => reading()) }));
    const machine = await loaded();
    expect(machine).toHaveTextContent(labels.machineTitle);
    expect(machine).toHaveTextContent("box");
    expect(await row("cpu")).toHaveTextContent("CPU61°C·23%");
    expect(await row("memory")).toHaveTextContent("RAM11.0 / 16.0 GB");
    expect(await row("disk")).toHaveTextContent("Ổ C330.0 / 476.0 GB");
    expect(await row("ssd")).toHaveTextContent("SSD38°C");
    const account = screen.getByRole("button", { name: labels.accountCard });
    expect(account.compareDocumentPosition(machine) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
  });

  it("shows loading bars before the first reading", async () => {
    setup(fakeSessions({ machineReading: vi.fn(() => new Promise<MachineReading>(() => {})) }));
    const machine = await card();
    expect(machine).toHaveAttribute("aria-busy", "true");
    expect(machine.querySelectorAll("[data-skeleton]")).toHaveLength(3);
    expect(machine.querySelectorAll("[data-row]")).toHaveLength(0);
  });

  it("shows the load as a dash on the first reading", async () => {
    setup(fakeSessions({ machineReading: vi.fn(async () => reading({ cpu: { percent: null, tempC: 61, hot: false } })) }));
    expect(await row("cpu")).toHaveTextContent("CPU61°C·—");
    expect(await row("memory")).toHaveTextContent("11.0 / 16.0 GB");
  });

  it("reads again every 15 seconds", async () => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
    const machineReading = vi.fn(async () => reading()).mockResolvedValueOnce(reading()).mockResolvedValue(reading({ memory: share(12, 16) }));
    setup(fakeSessions({ machineReading }));
    expect(await row("memory")).toHaveTextContent("11.0 / 16.0 GB");
    await act(async () => void vi.advanceTimersByTime(MACHINE_POLL_MS));
    await waitFor(async () => expect(await row("memory")).toHaveTextContent("12.0 / 16.0 GB"));
  });

  it("does not read while the Sidebar is hidden", async () => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
    const machineReading = vi.fn(async () => reading());
    setup(fakeSessions({ machineReading }));
    await card();
    const user = userEvent.setup({ advanceTimers: vi.advanceTimersByTime });
    await user.click(screen.getByRole("button", { name: labels.hideSidebar }));
    const calls = machineReading.mock.calls.length;
    await act(async () => void vi.advanceTimersByTime(45_000));
    expect(machineReading).toHaveBeenCalledTimes(calls);
  });

  it("does not read while the window is not visible", async () => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
    const machineReading = vi.fn(async () => reading());
    setup(fakeSessions({ machineReading }));
    await card();
    Object.defineProperty(document, "visibilityState", { configurable: true, get: () => "hidden" });
    act(() => void document.dispatchEvent(new Event("visibilitychange")));
    const calls = machineReading.mock.calls.length;
    await act(async () => void vi.advanceTimersByTime(45_000));
    expect(machineReading).toHaveBeenCalledTimes(calls);
  });
});

describe("Missing machine value (SRS-FR-251)", () => {
  it("shows chưa có for the temperatures Windows cannot read, and the other rows", async () => {
    setup(fakeSessions({ machineReading: vi.fn(async () => reading({ cpu: { percent: 23, tempC: null, hot: false }, ssdTempC: null })) }));
    expect(await row("cpu")).toHaveTextContent(`CPU${labels.machineUnknown}·23%`);
    expect(await row("ssd")).toHaveTextContent(`SSD${labels.machineUnknown}`);
    expect(await row("memory")).toHaveTextContent("RAM11.0 / 16.0 GB");
    expect(await row("disk")).toHaveTextContent("Ổ C330.0 / 476.0 GB");
  });

  it("shows chưa có for a disk or memory the machine does not give", async () => {
    setup(fakeSessions({ machineReading: vi.fn(async () => reading({ memory: null, disk: null })) }));
    expect(await row("memory")).toHaveTextContent(`RAM${labels.machineUnknown}`);
    expect(await row("disk")).toHaveTextContent(`Ổ C${labels.machineUnknown}`);
    expect(await row("cpu")).toHaveTextContent("23%");
  });
});

describe("Machine warning colour (SRS-FR-252)", () => {
  it("colours a hot CPU row", async () => {
    setup(fakeSessions({ machineReading: vi.fn(async () => reading({ cpu: { percent: 40, tempC: 86, hot: true } })) }));
    expect(await row("cpu")).toHaveClass("usage-warn");
  });

  it("colours the rows the reading warns about and no other", async () => {
    setup(fakeSessions({ machineReading: vi.fn(async () => reading({ memory: share(14.4, 16, true), disk: share(89, 100) })) }));
    expect(await row("memory")).toHaveClass("usage-warn");
    expect(await row("disk")).not.toHaveClass("usage-warn");
    expect(await row("cpu")).not.toHaveClass("usage-warn");
  });
});
