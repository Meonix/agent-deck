import { act, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";
import { fakeAdapter, fakeSessions, fakeStream, type FakeAdapter } from "../test/fakes";
import css from "../index.css?raw";
import type { Stopped } from "./StoppedCard";
import { TerminalPane, type PaneEntry } from "./TerminalPane";
import { labels } from "../labels";
import { initialChat } from "./chatState";
import { stubLayout } from "../test/layout";

function entry(adapter: FakeAdapter | null, over: Partial<PaneEntry> = {}): PaneEntry {
  return {
    pane: { paneId: "p1", sessionId: "s1", started: adapter !== null, name: "Sửa login", refused: null },
    workspaceId: "w",
    openedAt: 1,
    workspaceName: "agent-deck",
    adapter,
    stream: fakeStream(),
    openedSize: { cols: 80, rows: 24 },
    stopped: null,
    name: "Sửa login",
    graceOver: false,
    status: { state: "Ready", since: 1, reason: null, tracked: false },
    input: { ready: true },
    chat: initialChat,
    activity: null,
    request: null,
    panel: null,
    suggestion: null,
    shell: null,
    shellFailed: false,
    prompted: false,
    view: "term",
    returnView: "term",
    sentPrompts: [],
    ...over,
  };
}

function renderPane(e: PaneEntry, client = fakeSessions(), on = { focus: vi.fn(), close: vi.fn() }, focused = true) {
  const view = render(
    <TerminalPane entry={e} client={client} focused={focused} maximized={false} textSize={1} othersBadge={null} onBadge={vi.fn()} onMaximize={vi.fn()} onRestore={vi.fn()} canStash onStash={vi.fn()} onFocus={on.focus} onClose={on.close} onChooseView={vi.fn()} onDismissShellFailure={vi.fn()} onSent={vi.fn()} onReopen={vi.fn()} onDrop={vi.fn()} />,
  );
  return { client, on, view };
}

const crashed: Stopped = { at: 1, code: 1, opening: false, obstacle: null };

const flush = () => act(async () => {});
/** The Term layer of the only pane, which keeps the session's output. */
const termLayer = () => document.querySelector<HTMLElement>("[data-view=term]")!;
const rule = (selector: string) => css.match(new RegExp(`(?:^|[\\s}])${selector.replace(/\./g, "\\.")}\\s*\\{([^}]*)\\}`))?.[1] ?? "";

/** Returns a function that fires every observer callback, as a layout change would. */
function stubResizeObserver() {
  const callbacks: (() => void)[] = [];
  vi.stubGlobal(
    "ResizeObserver",
    class {
      constructor(cb: () => void) {
        callbacks.push(cb);
      }
      observe() {}
      disconnect() {}
    },
  );
  return () => callbacks.forEach((cb) => cb());
}

afterEach(() => {
  vi.useRealTimers();
  vi.unstubAllGlobals();
});

describe("TerminalPane (5.3)", () => {
  it("opens the terminal in the pane body and focuses it", async () => {
    const adapter = fakeAdapter();
    renderPane(entry(adapter));
    await flush();
    expect(adapter.open).toHaveBeenCalledWith(expect.any(HTMLElement));
    expect(adapter.focus).toHaveBeenCalled();
  });

  it("sends typed input to the session", async () => {
    const adapter = fakeAdapter();
    const { client } = renderPane(entry(adapter));
    await flush();
    adapter.type("hi\r");
    expect(client.write).toHaveBeenCalledWith("p1", "hi\r");
  });

  it("resizes the session when the terminal size changes on a resize observation", async () => {
    const observe = stubResizeObserver();
    const adapter = fakeAdapter({ cols: 80, rows: 24 });
    const { client } = renderPane(entry(adapter));
    await flush();
    expect(client.resize).not.toHaveBeenCalled();

    adapter.size = { cols: 132, rows: 40 };
    act(() => observe());
    expect(client.resize).toHaveBeenCalledWith("p1", 132, 40);

    act(() => observe());
    expect(client.resize).toHaveBeenCalledTimes(1);
  });

  it("fits right after opening and resizes when the pane differs from the opened size", async () => {
    const adapter = fakeAdapter({ cols: 100, rows: 30 });
    const { client } = renderPane(entry(adapter));
    await flush();
    expect(client.resize).toHaveBeenCalledWith("p1", 100, 30);
  });

  it("explains a start failure and takes no input", async () => {
    renderPane(entry(null));
    await flush();
    for (const view of ["term", "chat"]) {
      const layer = document.querySelector<HTMLElement>(`[data-view="${view}"]`)!;
      expect(within(layer).getByText(labels.startFailed)).toBeInTheDocument();
      expect(within(layer).getByText(labels.startFailedHint)).toBeInTheDocument();
    }
    expect(screen.getByText(labels.notStarted)).toBeInTheDocument();
  });

  it("shows the Code Mode blocked message in Chat and Term, not the generic failure (SRS-FR-182)", async () => {
    renderPane(entry(null, { stopped: { at: null, code: null, opening: false, obstacle: { kind: "code_mode_off" } } }));
    await flush();
    for (const view of ["term", "chat"]) {
      const layer = document.querySelector<HTMLElement>(`[data-view="${view}"]`)!;
      expect(within(layer).getByText(labels.codeModeBlocked)).toBeInTheDocument();
      expect(within(layer).getByText(labels.codeModeBlockedHint)).toBeInTheDocument();
      expect(within(layer).queryByText(labels.startFailed)).not.toBeInTheDocument();
    }
  });

  it("keeps the terminal and its output once the session has stopped", async () => {
    const adapter = fakeAdapter();
    const { client, view } = renderPane(entry(adapter));
    await flush();
    view.rerender(
      <TerminalPane entry={entry(adapter, { stopped: crashed })} client={client} focused maximized={false} textSize={1} othersBadge={null} onBadge={vi.fn()} onMaximize={vi.fn()} onRestore={vi.fn()} canStash onStash={vi.fn()} onFocus={vi.fn()} onClose={vi.fn()} onChooseView={vi.fn()} onDismissShellFailure={vi.fn()} onSent={vi.fn()} onReopen={vi.fn()} onDrop={vi.fn()} />,
    );
    expect(termLayer()).toContainElement(adapter.container);
    expect(screen.getByText(labels.state.Interrupted)).toBeInTheDocument();
    expect(adapter.dispose).not.toHaveBeenCalled();
    adapter.type("x");
    expect(client.write).not.toHaveBeenCalled();
  });

  it("refits an ended terminal without resizing the gone session", async () => {
    const observe = stubResizeObserver();
    const adapter = fakeAdapter();
    const { client } = renderPane(entry(adapter, { stopped: crashed }));
    await flush();
    adapter.size = { cols: 132, rows: 40 };
    act(() => observe());
    expect(adapter.fit).toHaveBeenCalledTimes(2);
    expect(client.resize).not.toHaveBeenCalled();
  });

  it("opens xterm in a container without padding, so the fit matches the visible area", async () => {
    const adapter = fakeAdapter();
    renderPane(entry(adapter));
    await flush();
    expect(adapter.container).not.toBeNull();
    expect(adapter.container!.className).not.toMatch(/(^|\s)p[xytrbl]?-/);
  });

  it("sends binary input such as mouse reports to the session, until it ends", async () => {
    const adapter = fakeAdapter();
    const { client, view } = renderPane(entry(adapter));
    await flush();
    adapter.sendBinary("\x1b[M #!");
    expect(client.write).toHaveBeenCalledWith("p1", "\x1b[M #!");
    view.rerender(
      <TerminalPane entry={entry(adapter, { stopped: crashed })} client={client} focused maximized={false} textSize={1} othersBadge={null} onBadge={vi.fn()} onMaximize={vi.fn()} onRestore={vi.fn()} canStash onStash={vi.fn()} onFocus={vi.fn()} onClose={vi.fn()} onChooseView={vi.fn()} onDismissShellFailure={vi.fn()} onSent={vi.fn()} onReopen={vi.fn()} onDrop={vi.fn()} />,
    );
    adapter.sendBinary("\x1b[M #!");
    expect(client.write).toHaveBeenCalledTimes(1);
  });

  it("asks the parent to close it from the close button", async () => {
    const user = userEvent.setup();
    const { on } = renderPane(entry(fakeAdapter()));
    await user.click(screen.getByRole("button", { name: labels.closePane }));
    expect(on.close).toHaveBeenCalledWith("p1");
  });

  it("shows the state chip with the state name", () => {
    renderPane(entry(fakeAdapter(), { status: { state: "Running", since: 1, reason: null, tracked: true } }));
    expect(screen.getByText(labels.state["Running"])).toBeInTheDocument();
  });

  it("shows the session name in the header", () => {
    renderPane(entry(fakeAdapter(), { name: "Fix login" }));
    expect(screen.getByRole("region", { name: "agent-deck · Fix login" })).toBeInTheDocument();
  });

  it("shows Status unavailable once the grace period is over for an untracked pane", () => {
    renderPane(entry(fakeAdapter(), { graceOver: true }));
    expect(screen.getByText(labels.statusUnavailable)).toBeInTheDocument();
    expect(screen.queryByText(labels.state["Ready"])).not.toBeInTheDocument();
  });

  it("prefers Not started, then Bị ngắt, over Status unavailable", () => {
    const first = renderPane(entry(null, { graceOver: true }));
    expect(screen.getByText(labels.notStarted)).toBeInTheDocument();
    expect(screen.queryByText(labels.statusUnavailable)).not.toBeInTheDocument();
    first.view.unmount();
    renderPane(entry(fakeAdapter(), { graceOver: true, stopped: crashed }));
    expect(screen.getByText(labels.state.Interrupted, { selector: "span.chip" })).toBeInTheDocument();
    expect(screen.queryByText(labels.statusUnavailable)).not.toBeInTheDocument();
  });

  it("shows Bị ngắt without a frame on a Stopped Card, whatever state came before (SRS-FR-200)", () => {
    for (const state of ["Interrupted", "Error"] as const) {
      const { view } = renderPane(entry(fakeAdapter(), { stopped: crashed, status: { state, since: 1, reason: null, tracked: true } }));
      expect(screen.getByText(labels.state.Interrupted, { selector: "span.chip" })).toBeInTheDocument();
      expect(screen.getByRole("region")).not.toHaveClass("pane-err");
      view.unmount();
    }
  });

  it("shows Đã kết thúc on the pane of a normal exit that could not be closed", () => {
    renderPane(entry(fakeAdapter(), { stopped: crashed, status: { state: "Ended", since: 1, reason: null, tracked: true } }));
    expect(screen.getByText(labels.state.Ended, { selector: "span.chip" })).toBeInTheDocument();
    expect(screen.getByRole("region")).not.toHaveClass("pane-err");
  });

  it("frames only a Needs Approval or Error pane, and only while its status is tracked", () => {
    const at = (status: PaneEntry["status"]) => {
      const { view } = renderPane(entry(fakeAdapter(), { status }), undefined, undefined, false);
      const cls = screen.getByRole("region").className.split(/\s+/);
      view.unmount();
      return cls;
    };
    const s = (state: PaneEntry["status"]["state"], tracked = true) => ({ state, since: 1, reason: null, tracked });
    expect(at(s("Needs Approval"))).toContain("pane-app");
    expect(at(s("Error"))).toContain("pane-err");
    for (const cls of [at(s("Running")), at(s("Ready")), at(s("Needs Approval", false))]) {
      expect(cls).not.toContain("pane-app");
      expect(cls).not.toContain("pane-err");
    }
  });

  it("puts the Focus Outline on the focused pane only (SRS-FR-087)", () => {
    const at = (state: PaneEntry["status"]["state"], focused: boolean) => {
      const status = { state, since: 1, reason: null, tracked: true };
      const { view } = renderPane(entry(fakeAdapter(), { status }), undefined, undefined, focused);
      const cls = screen.getByRole("region").className.split(/\s+/);
      view.unmount();
      return cls;
    };
    expect(at("Ready", true)).toContain("pane-focus");
    expect(at("Ready", false)).not.toContain("pane-focus");
    expect(at("Needs Approval", true)).toEqual(expect.arrayContaining(["pane-app", "pane-focus"]));
    expect(at("Error", false)).not.toContain("pane-focus");
  });
});

describe("Command panel (SRS-FR-221)", () => {
  const MODEL = "Select model\n❯ 1. Default\n  2. Opus\nEnter to confirm · Esc to exit";
  const card = () => screen.queryByRole("group", { name: labels.panelGroup });

  it("shows the pane's panel above the Composer and presses its keys through the client", async () => {
    const user = userEvent.setup();
    const { client } = renderPane(entry(fakeAdapter(), { view: "chat", panel: { text: MODEL, keys: ["up", "down", "enter", "close"] } }));
    await flush();
    expect(card()).toHaveTextContent("2. Opus");
    const composer = screen.getByRole("textbox", { name: labels.composerLabel });
    expect(card()!.compareDocumentPosition(composer) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
    await user.click(within(card()!).getByRole("button", { name: "Enter" }));
    expect(client.pressPanel).toHaveBeenCalledWith("p1", "enter", MODEL);
    expect(client.write).not.toHaveBeenCalled();
  });

  it("shows no card without a panel", async () => {
    renderPane(entry(fakeAdapter(), { view: "chat", panel: null }));
    await flush();
    expect(card()).toBeNull();
  });
});

describe("Pane frames in index.css (app-theme)", () => {
  const rule = (selector: string) => css.match(new RegExp(`${selector.replace(/\./g, "\\.")}\\s*\\{([^}]*)\\}`))?.[1] ?? "";

  it("draws the Needs Approval and Error frames as a 2px inset line with no glow", () => {
    expect(rule(".pane-app::after")).toMatch(/inset 0 0 0 2px var\(--approval\)/);
    expect(rule(".pane-err::after")).toMatch(/inset 0 0 0 2px var\(--error\)/);
    expect(css).not.toMatch(/approval-glow/);
  });

  it("draws the Focus Outline as a 2px --ring outline outside the card (SRS-FR-087)", () => {
    expect(rule(".pane-focus")).toMatch(/outline:\s*2px solid var\(--ring\)/);
    expect(rule(".pane-focus")).toMatch(/outline-offset:\s*2px/);
    expect(css).not.toMatch(/\.pane-focus[^{]*::after/);
  });

  it("rounds the attention ring with the card", () => {
    expect(rule(".pane-frame::after")).toMatch(/border-radius:\s*inherit/);
  });
});

describe("TerminalPane attention and dimming (app-theme)", () => {
  const classes = (state: PaneEntry["status"]["state"], focused: boolean, maximized = false) => {
    const status = { state, since: 1, reason: null, tracked: true };
    const view = render(
      <TerminalPane entry={entry(fakeAdapter(), { status })} client={fakeSessions()} focused={focused} maximized={maximized} textSize={1} othersBadge={null} onBadge={vi.fn()} onMaximize={vi.fn()} onRestore={vi.fn()} canStash onStash={vi.fn()} onFocus={vi.fn()} onClose={vi.fn()} onChooseView={vi.fn()} onDismissShellFailure={vi.fn()} onSent={vi.fn()} onReopen={vi.fn()} onDrop={vi.fn()} />,
    );
    const cls = screen.getByRole("region").className.split(/\s+/);
    view.unmount();
    return cls;
  };

  it("frames a Needs Approval pane with no glow, and an Error pane", () => {
    expect(classes("Needs Approval", false)).toContain("pane-app");
    expect(classes("Needs Approval", false).join(" ")).not.toMatch(/glow/);
    expect(classes("Error", false)).toContain("pane-err");
  });

  it("dims a pane that is neither focused, maximized, Needs Approval nor Error", () => {
    expect(classes("Running", false)).toContain("opacity-pane-dim");
    expect(classes("Ready", false)).toContain("opacity-pane-dim");
    expect(classes("Running", true)).not.toContain("opacity-pane-dim");
    expect(classes("Needs Approval", false)).not.toContain("opacity-pane-dim");
    expect(classes("Error", false)).not.toContain("opacity-pane-dim");
    expect(classes("Running", false, true)).not.toContain("opacity-pane-dim");
  });
});

describe("TerminalPane header in a narrow pane", () => {
  it("never shrinks the buttons and lets the chip truncate first", () => {
    renderPane(entry(fakeAdapter()));
    for (const name of [labels.maximizePane, labels.closePane]) {
      expect(screen.getByRole("button", { name })).toHaveClass("shrink-0");
    }
    expect(screen.getByText(labels.state["Ready"])).toHaveClass("min-w-0", "truncate");
  });
});

describe("No Target Box (CR-015)", () => {
  it("shows no Session target box, whatever goal the entry carries", () => {
    for (const goal of ["Fix resume", null]) {
      const { view } = renderPane({ ...entry(fakeAdapter()), goal } as unknown as PaneEntry);
      expect(screen.queryByRole("textbox", { name: "Session target" })).toBeNull();
      view.unmount();
    }
  });
});

describe("No Progress Tracking (CR-015)", () => {
  it("shows no tracking prompt, Track progress button or Progress strip, whatever the entry carries", () => {
    const stray = { tracking: "unset", checkpoints: [], collapsed: false, updating: false, failed: false };
    const on = { ...stray, tracking: "on", checkpoints: [{ summary: "Read the log", result: "", done: false, startedAt: "09:12" }] };
    for (const progress of [stray, on]) {
      const { view } = renderPane({ ...entry(fakeAdapter()), progress } as unknown as PaneEntry);
      expect(screen.queryByText("Track progress for this session?")).toBeNull();
      expect(screen.queryByRole("button", { name: "Track progress" })).toBeNull();
      expect(screen.queryByRole("region", { name: "Progress" })).toBeNull();
      view.unmount();
    }
  });
});

describe("TerminalPane header", () => {
  it("names every state as a pill chip in that state's colours (SRS-NFR-014, CR-020)", () => {
    const look = (state: PaneEntry["status"]["state"]) => {
      const { view } = renderPane(entry(fakeAdapter(), { status: { state, since: 1, reason: null, tracked: true } }));
      const cls = screen.getByText(labels.state[state]).className.split(/\s+/);
      view.unmount();
      return cls;
    };
    expect(look("Needs Approval")).toEqual(expect.arrayContaining(["chip", "chip-app"]));
    expect(look("Error")).toEqual(expect.arrayContaining(["chip", "chip-err"]));
    expect(look("Running")).toEqual(expect.arrayContaining(["chip", "chip-busy"]));
    expect(look("Background")).toEqual(expect.arrayContaining(["chip", "chip-busy"]));
    for (const state of ["Ready", "Done"] as const) expect(look(state)).toEqual(expect.arrayContaining(["chip", "chip-ready"]));
    for (const state of ["Interrupted", "Ended"] as const) expect(look(state)).toEqual(expect.arrayContaining(["chip", "chip-idle"]));
  });

  it("draws the chips as pills and the header with no border or fill of its own on the card (CR-020)", () => {
    expect(rule(".chip")).toMatch(/border-radius:\s*var\(--oneui-radius-pill\)/);
    expect(rule(".chip-busy")).toMatch(/background:\s*var\(--accent\);\s*color:\s*var\(--busy-foreground\)/);
    expect(rule(".chip-ready")).toMatch(/background:\s*var\(--running-bg\);\s*color:\s*var\(--ready-foreground\)/);
    expect(rule(".bar")).toMatch(/background:\s*transparent/);
    expect(rule(".bar")).not.toMatch(/border/);
  });

  const header = () => screen.getByRole("region").querySelector("header")!;
  const mark = () => header().querySelector("[aria-hidden='true']")!;

  it("sets the header text in the UI font, not the terminal one (Fonts work offline)", () => {
    renderPane(entry(fakeAdapter()));
    expect(header()).toHaveClass("font-sans");
    expect(header()).not.toHaveClass("font-mono");
  });

  it("leads the header with the status icon, or a muted one when the status is unavailable", () => {
    const status = (state: PaneEntry["status"]["state"], tracked = true) => ({ state, since: 1, reason: null, tracked });
    const { view } = renderPane(entry(fakeAdapter(), { status: status("Needs Approval") }));
    expect(header().firstElementChild?.firstElementChild).toBe(mark());
    expect(mark()).toHaveClass("state-icon", "state-icon-app");
    view.unmount();
    renderPane(entry(fakeAdapter(), { graceOver: true, status: status("Running", false) }));
    expect(mark()).toHaveClass("state-icon", "state-icon-muted");
  });
});

describe("Pane header with View Switch (SRS-FR-030)", () => {
  const header = () => screen.getByRole("region").querySelector("header")!;
  const viewSwitch = () => within(header()).getByRole("group", { name: labels.viewSwitch });
  const before = (a: Element, b: Element) => (a.compareDocumentPosition(b) & Node.DOCUMENT_POSITION_FOLLOWING) !== 0;

  it("reads the title, then the state chip, the View Switch, Để dành, Phóng to and × in that order", () => {
    renderPane(entry(fakeAdapter(), { name: "Scaffold Tauri app", status: { state: "Running", since: 1, reason: null, tracked: true } }));
    expect(header()).toHaveTextContent(/^agent-deck · Scaffold Tauri app/);
    const order = [
      screen.getByText(labels.state["Running"]),
      viewSwitch(),
      screen.getByRole("button", { name: labels.stashSession }),
      screen.getByRole("button", { name: labels.maximizePane }),
      screen.getByRole("button", { name: labels.closePane }),
    ];
    for (let i = 1; i < order.length; i++) expect(before(order[i - 1], order[i])).toBe(true);
  });

  it("lets the title give way first, then the state chip, then the View Switch, never the buttons", () => {
    renderPane(entry(fakeAdapter()));
    expect(screen.getByText(/^agent-deck ·/).parentElement).toHaveClass("flex-1", "basis-0", "min-w-0", "truncate");
    expect(screen.getByText(labels.state["Ready"])).toHaveClass("min-w-0", "shrink-[10]", "truncate");
    expect(viewSwitch()).toHaveClass("min-w-0");
    expect(viewSwitch()).not.toHaveClass("shrink-0");
  });

  it("keeps Chat, Term, Shell, Để dành, Phóng to and × in a narrow header", async () => {
    const observe = stubResizeObserver();
    renderPane(entry(fakeAdapter()));
    await flush();
    const width = vi.spyOn(header(), "getBoundingClientRect");
    const items = () => within(viewSwitch()).getAllByRole("button").map((b) => b.textContent);

    width.mockReturnValue(new DOMRect(0, 0, 250, 40));
    act(() => observe());
    expect(items()).toEqual([labels.views.chat, labels.views.term, labels.views.shell]);
    for (const name of [labels.stashSession, labels.maximizePane, labels.closePane]) {
      expect(within(header()).getByRole("button", { name })).toBeInTheDocument();
    }

    width.mockReturnValue(new DOMRect(0, 0, 600, 40));
    act(() => observe());
    expect(items()).toEqual(["Chat", "Term", "Shell"]);
  });

  it("moves the View Switch to a second header line below 560px (CR-020)", async () => {
    const observe = stubResizeObserver();
    renderPane(entry(fakeAdapter(), { name: "Fix login bug" }));
    await flush();
    const width = vi.spyOn(header(), "getBoundingClientRect");
    const close = () => within(header()).getByRole("button", { name: labels.closePane });

    const lineBreak = () => header().querySelector("[data-header-break]")!;

    width.mockReturnValue(new DOMRect(0, 0, 420, 88));
    act(() => observe());
    expect(lineBreak()).toHaveClass("basis-full", "order-1");
    expect(lineBreak().parentElement).toHaveClass("flex-wrap");
    expect(lineBreak()).not.toHaveClass("hidden");
    expect(viewSwitch()).toHaveClass("order-2");
    expect(within(viewSwitch()).getAllByRole("button").map((b) => b.textContent)).toEqual(["Chat", "Term", "Shell"]);
    for (const name of [labels.stashSession, labels.maximizePane, labels.closePane]) {
      expect(within(header()).getByRole("button", { name }).parentElement).toBe(close().parentElement);
    }

    width.mockReturnValue(new DOMRect(0, 0, 600, 48));
    act(() => observe());
    expect(lineBreak()).toHaveClass("hidden");
    expect(lineBreak().parentElement).not.toHaveClass("flex-wrap");
    expect(viewSwitch()).not.toHaveClass("order-2");
  });

  it("keeps the View Switch, its place in the tab order and the focus in it across 560px (CR-020)", async () => {
    const observe = stubResizeObserver();
    renderPane(entry(fakeAdapter()));
    await flush();
    const width = vi.spyOn(header(), "getBoundingClientRect");
    const close = () => within(header()).getByRole("button", { name: labels.closePane });
    const wide = viewSwitch();
    const chat = within(wide).getByRole("button", { name: labels.views.chat });
    chat.focus();

    width.mockReturnValue(new DOMRect(0, 0, 420, 88));
    act(() => observe());
    expect(viewSwitch()).toBe(wide);
    expect(chat).toHaveFocus();
    expect(before(viewSwitch(), close())).toBe(true);

    width.mockReturnValue(new DOMRect(0, 0, 600, 48));
    act(() => observe());
    expect(viewSwitch()).toBe(wide);
    expect(chat).toHaveFocus();
  });

  it("shows Term pressed on a new pane", () => {
    renderPane(entry(fakeAdapter()));
    expect(within(viewSwitch()).getByRole("button", { name: labels.views.term })).toHaveAttribute("aria-pressed", "true");
  });
});

describe("Shell view focus", () => {
  function paneWith(view: "term" | "shell", adapter: FakeAdapter, shellAdapter: FakeAdapter, client = fakeSessions()) {
    const e = entry(adapter, { view, shell: { adapter: shellAdapter, stream: fakeStream(), activity: null } });
    return (
      <TerminalPane entry={e} client={client} focused maximized={false} textSize={1} othersBadge={null} onBadge={vi.fn()} onMaximize={vi.fn()} onRestore={vi.fn()} canStash onStash={vi.fn()} onFocus={vi.fn()} onClose={vi.fn()} onChooseView={vi.fn()} onDismissShellFailure={vi.fn()} onSent={vi.fn()} onReopen={vi.fn()} onDrop={vi.fn()} />
    );
  }

  // No user path shows Shell without an action in its own pane today; this guards the effect directly.
  it("leaves the keyboard in another pane when Shell is shown", async () => {
    const adapter = fakeAdapter();
    const shellAdapter = fakeAdapter();
    const client = fakeSessions();
    const other = document.body.appendChild(document.createElement("section"));
    other.setAttribute("data-pane", "p2");
    const elsewhere = other.appendChild(document.createElement("textarea"));
    try {
      const { rerender } = render(paneWith("term", adapter, shellAdapter, client));
      await flush();
      elsewhere.focus();
      rerender(paneWith("shell", adapter, shellAdapter, client));
      await flush();
      expect(elsewhere).toHaveFocus();
    } finally {
      other.remove();
    }
  });
});

describe("Pane body on the card (CR-020)", () => {
  const layer = (v: string) => document.querySelector<HTMLElement>(`[data-view=${v}]`)!;

  it("lays Chat straight on the card, so the Composer block stands out from it", () => {
    renderPane(entry(fakeAdapter(), { view: "chat" }));
    expect(layer("chat")).toHaveClass("bg-surface");
    expect(layer("chat")).not.toHaveClass("bg-background");
  });

  it("insets the Term terminal on the terminal colour with a 12px margin and no top margin", () => {
    renderPane(entry(fakeAdapter()));
    const well = document.querySelector("[data-pane-body]")!.parentElement!;
    expect(well).toHaveClass("bg-term", "m-3", "mt-0", "rounded-xl");
    expect(well).not.toHaveClass("bg-background");
  });

  it("insets the start failure the same way", () => {
    renderPane(entry(null));
    const well = within(layer("term")).getByText(labels.startFailed).parentElement!;
    expect(well).toHaveClass("bg-term", "m-3", "mt-0", "rounded-xl");
    expect(well).not.toHaveClass("bg-background");
  });

  it("insets the Shell terminal the same way", () => {
    const e = entry(fakeAdapter(), { view: "shell", shell: { adapter: fakeAdapter(), stream: fakeStream(), activity: null } });
    renderPane(e);
    expect(layer("shell")).not.toHaveClass("bg-background");
    expect(layer("shell").firstElementChild).toHaveClass("bg-term", "m-3", "mt-0", "rounded-xl");
  });

  it("exposes the terminal token as bg-term", () => {
    expect(css).toMatch(/--color-term:\s*var\(--oneui-term\)/);
  });
});

describe("Trích vào prompt in the pane (SRS-FR-211)", () => {
  it("adds a selected line of Claude's answer to the Composer after its text, sending nothing", async () => {
    stubLayout();
    const chat = { loading: false, unreadable: false, held: {}, items: [
      { kind: "prompt" as const, key: "u1", text: "sửa lỗi" },
      { kind: "reply" as const, key: "a1", text: "dùng junction" },
    ] };
    const { client } = renderPane(entry(fakeAdapter(), { view: "chat", chat }));
    const box = screen.getByRole("textbox", { name: labels.composerLabel });
    const user = userEvent.setup();
    await user.type(box, "xem lại");
    const text = screen.getByText("dùng junction").firstChild!;
    act(() => {
      document.getSelection()!.setBaseAndExtent(text, 0, text, "dùng junction".length);
      document.dispatchEvent(new Event("selectionchange"));
    });
    await user.click(screen.getByRole("button", { name: labels.quoteSelection }));
    expect(box).toHaveValue("xem lại\n> dùng junction\n");
    expect(box).toHaveFocus();
    expect((box as HTMLTextAreaElement).selectionStart).toBe("xem lại\n> dùng junction\n".length);
    expect(client.sendPrompt).not.toHaveBeenCalled();
  });
});

describe("Keep drafts (SRS-FR-206)", () => {
  const box = () => screen.getByRole("textbox", { name: labels.composerLabel });

  it("gives a session its unsent text back when its pane opens again", async () => {
    const { view } = renderPane(entry(fakeAdapter(), { view: "chat" }));
    await userEvent.setup().type(box(), "gõ dở");
    view.unmount();
    renderPane(entry(fakeAdapter(), { view: "chat" }));
    expect(box()).toHaveValue("gõ dở");
  });

  it("keeps it by conversation, so another session's pane starts empty", async () => {
    const { view } = renderPane(entry(fakeAdapter(), { view: "chat" }));
    await userEvent.setup().type(box(), "gõ dở");
    view.unmount();
    const other = entry(fakeAdapter(), { view: "chat" });
    renderPane({ ...other, pane: { ...other.pane, paneId: "p2", sessionId: "s2" } });
    expect(box()).toHaveValue("");
  });

  it("keeps a prompt the backend refuses", async () => {
    const client = fakeSessions({ sendPrompt: vi.fn(async () => Promise.reject("too_long")) });
    const { view } = renderPane(entry(fakeAdapter(), { view: "chat" }), client);
    const user = userEvent.setup();
    await user.type(box(), "dài quá");
    await user.keyboard("{Control>}{Enter}{/Control}");
    await flush();
    expect(client.sendPrompt).toHaveBeenCalled();
    view.unmount();
    renderPane(entry(fakeAdapter(), { view: "chat" }));
    expect(box()).toHaveValue("dài quá");
  });

  it("keeps nothing once the prompt reached the session", async () => {
    const { client, view } = renderPane(entry(fakeAdapter(), { view: "chat" }));
    const user = userEvent.setup();
    await user.type(box(), "chạy test");
    await user.keyboard("{Control>}{Enter}{/Control}");
    await flush();
    expect(client.sendPrompt).toHaveBeenCalledWith("p1", "chạy test");
    expect(box()).toHaveValue("");
    view.unmount();
    renderPane(entry(fakeAdapter(), { view: "chat" }));
    expect(box()).toHaveValue("");
    expect(Object.keys(localStorage).filter((k) => k.startsWith("ad.draft."))).toEqual([]);
  });
});

describe("Quick Prompt chips (SRS-FR-207)", () => {
  const box = () => screen.getByRole("textbox", { name: labels.composerLabel });
  const settingsWith = (quickPrompts: string[]) =>
    fakeSessions({ getSettings: vi.fn(async () => ({ version: 1, permissionMode: "auto" as const, codeMode: true, codeModeSessions: [], quickPrompts })) });

  it("fills the empty Composer with the chosen prompt without sending it", async () => {
    const { client } = renderPane(entry(fakeAdapter(), { view: "chat" }), settingsWith(["Chạy test", "duyệt"]));
    const row = await screen.findByRole("group", { name: labels.quickPrompts });
    await userEvent.setup().click(within(row).getByRole("button", { name: "Chạy test" }));
    expect(box()).toHaveValue("Chạy test");
    expect(box()).toHaveFocus();
    expect(client.sendPrompt).not.toHaveBeenCalled();
  });

  it("adds the prompt on a new line after the draft", async () => {
    renderPane(entry(fakeAdapter(), { view: "chat" }), settingsWith(["Chạy test"]));
    const user = userEvent.setup();
    await user.type(box(), "xem");
    await user.click(await screen.findByRole("button", { name: "Chạy test" }));
    expect(box()).toHaveValue("xem\nChạy test");
  });

  it("shows no row without Quick Prompts", async () => {
    const { client } = renderPane(entry(fakeAdapter(), { view: "chat" }));
    await vi.waitFor(() => expect(client.getSettings).toHaveBeenCalled());
    await flush();
    expect(screen.queryByRole("group", { name: labels.quickPrompts })).not.toBeInTheDocument();
  });
});

describe("Next-step buttons in the pane (SRS-FR-209)", () => {
  const box = () => screen.getByRole("textbox", { name: labels.composerLabel });
  const items = [
    { kind: "prompt" as const, key: "u1", text: "làm tiếp" },
    { kind: "reply" as const, key: "a1", text: "Recommend   ★ /dev-update add-chat-view" },
    { kind: "turnEnd" as const, key: "e1", durationMs: 1000 },
  ];
  const chat = { loading: false, unreadable: false, held: {}, items };

  it("adds the step on a new line after the draft without sending", async () => {
    stubLayout();
    const { client } = renderPane(entry(fakeAdapter(), { view: "chat", chat }));
    const user = userEvent.setup();
    await user.type(box(), "xem");
    const steps = await screen.findByRole("group", { name: labels.nextSteps });
    await user.click(within(steps).getByRole("button"));
    expect(box()).toHaveValue("xem\n/dev-update add-chat-view");
    expect(box()).toHaveFocus();
    expect(client.sendPrompt).not.toHaveBeenCalled();
  });

  it("shows no step while an approval is open", async () => {
    stubLayout();
    renderPane(entry(fakeAdapter(), { view: "chat", chat, request: { kind: "permission", n: 1, tool: "Bash", detail: "ls" } as PaneEntry["request"] }));
    await flush();
    expect(screen.queryByRole("group", { name: labels.nextSteps })).not.toBeInTheDocument();
  });

  it("shows no step while the session waits for an approval", async () => {
    stubLayout();
    renderPane(entry(fakeAdapter(), { view: "chat", chat, status: { state: "Needs Approval", since: 1, reason: null, tracked: false } }));
    await flush();
    expect(screen.queryByRole("group", { name: labels.nextSteps })).not.toBeInTheDocument();
  });

  it("shows no step while the session runs", async () => {
    stubLayout();
    renderPane(entry(fakeAdapter(), { view: "chat", chat, status: { state: "Running", since: 1, reason: null, tracked: false } }));
    await flush();
    expect(screen.queryByRole("group", { name: labels.nextSteps })).not.toBeInTheDocument();
  });
});
