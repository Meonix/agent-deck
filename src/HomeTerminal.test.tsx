import { act, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import type { WorkspacesClient } from "./api/workspaces";
import App from "./App";
import type { TerminalSize } from "./components/TerminalPane";
import { HOME_TERMINAL_HEIGHT_KEY } from "./components/homeTerminalHeight";
import { startSession } from "./test/chooser";
import { fakeAdapter, fakeSessions, type FakeAdapter, type FakeSessions } from "./test/fakes";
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

/** `size`: what every terminal made fits to. */
function setup(sessions: FakeSessions = fakeSessions(), size?: TerminalSize) {
  const adapters: FakeAdapter[] = [];
  const createTerminal = vi.fn(() => {
    const a = fakeAdapter(size);
    adapters.push(a);
    return a;
  });
  const app = () => <App workspaces={workspacesClient()} sessions={sessions} createTerminal={createTerminal} />;
  const view = render(app());
  return { user: userEvent.setup(), sessions, adapters, createTerminal, view, app };
}

const toggle = () =>
  within(screen.getByRole("complementary", { name: labels.sidebar })).getByRole("button", { name: labels.terminal });
// By its label: a hidden panel is out of the accessibility tree, so role queries cannot find it.
const panel = () => document.querySelector<HTMLElement>(`section[aria-label="${labels.terminal}"]`);
const separator = () => screen.getByRole("separator", { name: labels.resizeTerminal });

/** + on "agent-deck", a name, then "Mở"; resolves the new pane. */
async function openPane(user: ReturnType<typeof userEvent.setup>) {
  const sidebar = within(screen.getByRole("complementary", { name: labels.sidebar }));
  const other = await sidebar.findByRole("button", { name: labels.otherFolders(1) });
  if (other.getAttribute("aria-expanded") === "false") await user.click(other);
  await user.click(sidebar.getByRole("button", { name: labels.openChooser("agent-deck") }));
  startSession(screen.getByRole("dialog", { name: "agent-deck" }));
  return within(await screen.findByTestId("pane-grid")).getAllByRole("region")[0];
}

async function showTerminal(user: ReturnType<typeof userEvent.setup>) {
  await user.click(toggle());
  await vi.waitFor(() => expect(panel()).toBeVisible());
}

describe("Home Terminal panel (SRS-FR-225)", () => {
  it("starts hidden with no shell, and Terminal shows one shell in the panel with the keyboard", async () => {
    const { user, sessions, adapters } = setup(fakeSessions(), { cols: 120, rows: 18 });
    expect(toggle()).toHaveAttribute("aria-pressed", "false");
    expect(panel()).toBeNull();
    expect(sessions.openHomeShell).not.toHaveBeenCalled();

    await showTerminal(user);
    expect(sessions.openHomeShell).toHaveBeenCalledTimes(1);
    expect(sessions.openHomeShell).toHaveBeenCalledWith(80, 24);
    expect(toggle()).toHaveAttribute("aria-pressed", "true");
    const [shell] = adapters;
    expect(panel()).toContainElement(shell.container);
    expect(panel()).toContainElement(document.activeElement as HTMLElement);
    expect(sessions.shellResize).toHaveBeenCalledWith("home", 120, 18);
    shell.type("ls\r");
    shell.sendBinary("\x1b[M #!");
    expect(sessions.shellWrite).toHaveBeenNthCalledWith(1, "home", "ls\r");
    expect(sessions.shellWrite).toHaveBeenNthCalledWith(2, "home", "\x1b[M #!");
  });

  it("hides the panel on the second press without a second shell", async () => {
    const { user, sessions } = setup();
    await showTerminal(user);
    await user.click(toggle());
    expect(panel()).not.toBeVisible();
    expect(toggle()).toHaveAttribute("aria-pressed", "false");
    expect(sessions.openHomeShell).toHaveBeenCalledTimes(1);
  });

  it("shows Không khởi động được shell when the shell fails, and the next press tries again", async () => {
    const sessions = fakeSessions();
    const open = sessions.openHomeShell;
    sessions.openHomeShell = vi.fn().mockRejectedValueOnce("shell_failed").mockImplementation(open);
    const { user, adapters } = setup(sessions);
    await user.click(toggle());
    expect(await within(panel()!).findByText(labels.shellFailed)).toBeVisible();
    expect(toggle()).toHaveAttribute("aria-pressed", "true");
    expect(adapters[0].dispose).toHaveBeenCalled();

    await user.click(toggle());
    await vi.waitFor(() => expect(panel()).toContainElement(adapters[1].container));
    expect(sessions.openHomeShell).toHaveBeenCalledTimes(2);
    expect(screen.queryByText(labels.shellFailed)).not.toBeInTheDocument();
  });

  it("starts one shell when Terminal is pressed twice while it starts", async () => {
    const sessions = fakeSessions();
    const open = sessions.openHomeShell;
    let release = () => {};
    sessions.openHomeShell = vi.fn(async (cols: number, rows: number) => {
      await new Promise<void>((resolve) => (release = resolve));
      return open(cols, rows);
    });
    const { user } = setup(sessions);
    await user.click(toggle());
    await user.click(toggle());
    await act(async () => release());
    await vi.waitFor(() => expect(panel()).toBeVisible());
    expect(sessions.openHomeShell).toHaveBeenCalledTimes(1);
  });

  it("hides the panel when the shell exits, gives the keyboard to Terminal, and the next press starts a new shell", async () => {
    const { user, sessions, adapters } = setup();
    await showTerminal(user);
    const { stream } = sessions.shells[0];
    act(() => stream.exit(0));
    expect(panel()).toBeNull();
    expect(toggle()).toHaveAttribute("aria-pressed", "false");
    expect(toggle()).toHaveFocus();
    expect(stream.dispose).toHaveBeenCalled();
    expect(adapters[0].dispose).toHaveBeenCalled();

    await showTerminal(user);
    expect(sessions.openHomeShell).toHaveBeenCalledTimes(2);
  });
});

describe("Home Terminal under a maximized pane", () => {
  it("is inert while a pane is maximized, so the keyboard cannot reach the hidden shell, and not after restore", async () => {
    const { user } = setup();
    const pane = await openPane(user);
    await showTerminal(user);
    expect(panel()).not.toHaveAttribute("inert");

    await user.click(within(pane).getByRole("button", { name: labels.maximizePane }));
    expect(panel()).toHaveAttribute("inert");

    await user.click(within(pane).getByRole("button", { name: labels.restorePane }));
    expect(panel()).not.toHaveAttribute("inert");
  });

  it("takes the Focus Outline and the Row Focus Mark off the pane while it has the keyboard, and the pane gets them back (SRS-FR-087)", async () => {
    const { user } = setup();
    const pane = await openPane(user);
    const row = () =>
      within(screen.getByRole("complementary", { name: labels.sidebar })).getByRole("listitem", { current: "location" });
    expect(pane).toHaveClass("pane-focus");
    expect(row()).toBeInTheDocument();

    await showTerminal(user);
    expect(panel()).toContainElement(document.activeElement as HTMLElement);
    expect(pane).not.toHaveClass("pane-focus");
    expect(within(screen.getByRole("complementary", { name: labels.sidebar })).queryByRole("listitem", { current: "location" })).toBeNull();

    await user.click(within(pane).getByRole("textbox", { name: labels.composerLabel }));
    expect(pane).toHaveClass("pane-focus");
    expect(row()).toBeInTheDocument();
  });
});

describe("Resize the Home Terminal (SRS-FR-226)", () => {
  it("opens at 35% and moves by ArrowUp, End and Home within 20% to 80%", async () => {
    const { user } = setup();
    await showTerminal(user);
    expect(separator()).toHaveAttribute("aria-orientation", "horizontal");
    expect(separator()).toHaveAttribute("aria-valuemin", "20");
    expect(separator()).toHaveAttribute("aria-valuemax", "80");
    expect(separator()).toHaveAttribute("aria-valuenow", "35");
    expect(panel()!.style.height).toBe("35vh");

    separator().focus();
    await user.keyboard("{ArrowUp}");
    expect(separator()).toHaveAttribute("aria-valuenow", "40");
    expect(panel()!.style.height).toBe("40vh");
    expect(localStorage.getItem(HOME_TERMINAL_HEIGHT_KEY)).toBe("40");

    await user.keyboard("{End}");
    expect(separator()).toHaveAttribute("aria-valuenow", "80");
    const save = vi.spyOn(Storage.prototype, "setItem");
    await user.keyboard("{ArrowUp}");
    expect(separator()).toHaveAttribute("aria-valuenow", "80");
    expect(save).not.toHaveBeenCalledWith(HOME_TERMINAL_HEIGHT_KEY, expect.anything());
    save.mockRestore();
    await user.keyboard("{Home}");
    expect(separator()).toHaveAttribute("aria-valuenow", "20");
    expect(localStorage.getItem(HOME_TERMINAL_HEIGHT_KEY)).toBe("20");
  });

  it("keeps the height across a relaunch", async () => {
    const { user, view, app } = setup();
    await showTerminal(user);
    separator().focus();
    await user.keyboard("{ArrowUp}");
    view.unmount();

    render(app());
    expect(panel()).toBeNull();
    await showTerminal(user);
    expect(separator()).toHaveAttribute("aria-valuenow", "40");
  });
});

describe("Home Terminal keeps running (SRS-FR-227)", () => {
  it("writes output that arrives while hidden into the same terminal, shown again without a second shell", async () => {
    const { user, sessions, adapters, createTerminal } = setup();
    await showTerminal(user);
    const [shell] = adapters;
    await user.click(toggle());
    expect(panel()).not.toBeVisible();

    act(() => sessions.shells[0].stream.emit("Reply from ::1"));
    expect(shell.written).toEqual(["Reply from ::1"]);

    vi.mocked(shell.focus).mockClear();
    await user.click(toggle());
    expect(panel()).toBeVisible();
    expect(panel()).toContainElement(shell.container);
    expect(shell.focus).toHaveBeenCalled();
    expect(shell.open).toHaveBeenCalledTimes(1);
    expect(createTerminal).toHaveBeenCalledTimes(1);
    expect(sessions.openHomeShell).toHaveBeenCalledTimes(1);
  });
});
