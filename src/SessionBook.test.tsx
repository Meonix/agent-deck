import { act, cleanup, createEvent, fireEvent, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { BookEntry } from "./api/sessions";
import type { Workspace, WorkspacesClient } from "./api/workspaces";
import App from "./App";
import { readSnapshot, writeLayout } from "./components/paneSnapshot";
import type { Layout } from "./components/paneTree";
import { labels } from "./labels";
import { nameField, openButton, startSession } from "./test/chooser";
import { bookEntry, fakeAdapter, fakeSessions, type FakeAdapter, type FakeSessions } from "./test/fakes";

type User = ReturnType<typeof userEvent.setup>;
const ws = (id: string, name: string, missing = false): Workspace => ({ id, name, path: `/p/${name}`, missing });
const AGENT_DECK = [ws("a", "agent-deck")];
const GRID = new DOMRect(0, 0, 1200, 800);

function workspacesClient(items: Workspace[]): WorkspacesClient {
  return {
    list: vi.fn(async () => [...items]),
    pickFolder: vi.fn(async () => null),
    add: vi.fn(async () => ({ outcome: "added" as const, id: "x" })),
    remove: vi.fn(async () => ({ ok: true as const })),
    createFolder: vi.fn(async () => ({ ok: true as const, id: "x" })),
  };
}

function setup(sessions: FakeSessions = fakeSessions(), items = AGENT_DECK) {
  const adapters: FakeAdapter[] = [];
  const createTerminal = vi.fn(() => {
    const a = fakeAdapter();
    adapters.push(a);
    return a;
  });
  render(<App workspaces={workspacesClient(items)} sessions={sessions} createTerminal={createTerminal} />);
  return { user: userEvent.setup(), sessions, adapters };
}

const sidebar = () => within(screen.getByRole("complementary", { name: labels.sidebar }));
const chooser = () => screen.getByRole("dialog", { name: "agent-deck" });
const panes = () => screen.queryAllByRole("region");
const pane = (name: string, folder = "agent-deck") => screen.getByRole("region", { name: `${folder} · ${name}` });
const findPane = (name: string, folder = "agent-deck") => screen.findByRole("region", { name: `${folder} · ${name}` });
const card = (name: string, folder?: string) => within(pane(name, folder)).getByRole("group", { name: labels.stoppedTitle });
const cardButtons = (name: string, folder?: string) => within(card(name, folder)).getAllByRole("button").map((b) => b.textContent);
const composer = (name: string) => within(pane(name)).getByRole("textbox", { name: labels.composerLabel });
const view = (name: string, item: string) =>
  within(within(pane(name)).getByRole("group", { name: labels.viewSwitch })).getByRole("button", { name: new RegExp(`^${item}`) });
const rectOf = (name: string, folder?: string) => {
  const { left, top, width, height } = pane(name, folder).parentElement!.style;
  return [left, top, width, height].map((v) => Math.round(parseFloat(v)));
};

async function openChooser(user: User) {
  const plus = await vi.waitFor(() => {
    const other = sidebar().queryByRole("button", { name: /^Folder khác/ });
    if (other?.getAttribute("aria-expanded") === "false") fireEvent.click(other);
    return sidebar().getByRole("button", { name: labels.openChooser("agent-deck") });
  });
  await user.click(plus);
  return chooser();
}

async function openNamed(user: User, name: string) {
  startSession(await openChooser(user), name);
  return findPane(name);
}

/** Opens one pane named "Sửa login" that already had a prompt. */
async function openOne(sessions = fakeSessions()) {
  const ctx = setup(sessions);
  await openNamed(ctx.user, "Sửa login");
  const { stream } = sessions.opened[0];
  act(() => stream.status({ state: "Running" }));
  return { ...ctx, stream };
}

const side = (first: string, second: string, ratio = 0.5): Layout => ({ split: "right", ratio, first: { pane: first }, second: { pane: second } });

/** The app started with this Session Book and layout. */
function launch(book: BookEntry[], layout: Layout | null, over: Parameters<typeof fakeSessions>[0] = {}, items = AGENT_DECK) {
  writeLayout(layout);
  return setup(fakeSessions({ ...over, book }), items);
}

/** The next call of this client method waits until the returned function is called. */
function holdNext(method: FakeSessions["open"] | FakeSessions["reopenPane"]) {
  const mock = vi.mocked(method as (...args: unknown[]) => Promise<unknown>);
  const answer = mock.getMockImplementation()!;
  let go: () => void = () => {};
  mock.mockImplementationOnce(async (...args) => {
    await new Promise<void>((r) => (go = r));
    return answer(...args);
  });
  return () => act(async () => go());
}

afterEach(() => vi.restoreAllMocks());

describe("Session name (SRS-FR-190, SRS-FR-191)", () => {
  it("starts the session under the typed name, without the spaces around it", async () => {
    const { user, sessions } = setup();
    startSession(await openChooser(user), "  Sửa login ");
    await findPane("Sửa login");
    expect(sessions.open).toHaveBeenCalledWith("a", "Sửa login", 80, 24, undefined);
    expect(sidebar().getByText("Sửa login")).toBeInTheDocument();
  });

  it("keeps Mở disabled, and Enter without effect, while the name is empty", async () => {
    const { user, sessions } = setup();
    const dialog = await openChooser(user);
    for (const name of ["", "   "]) {
      fireEvent.change(nameField(dialog), { target: { value: name } });
      expect(openButton(dialog)).toBeDisabled();
      fireEvent.keyDown(nameField(dialog), { key: "Enter" });
    }
    expect(chooser()).toBeInTheDocument();
    expect(sessions.open).not.toHaveBeenCalled();
  });

  it("refuses 61 characters with Tên tối đa 60 ký tự", async () => {
    const { user, sessions } = setup();
    const dialog = await openChooser(user);
    fireEvent.change(nameField(dialog), { target: { value: "ế".repeat(61) } });
    expect(within(dialog).getByText("Tên tối đa 60 ký tự")).toBeInTheDocument();
    expect(nameField(dialog)).toBeInvalid();
    expect(openButton(dialog)).toBeDisabled();
    fireEvent.keyDown(nameField(dialog), { key: "Enter" });
    expect(sessions.open).not.toHaveBeenCalled();
  });

  it.each(["ế", "👍"])("takes 60 characters of %s", async (character) => {
    const { user } = setup();
    await openNamed(user, character.repeat(60));
  });

  it("starts on Enter, which does not reach the new pane", async () => {
    const { user, sessions } = setup();
    await openChooser(user);
    await user.keyboard("Sửa login{Enter}");
    await findPane("Sửa login");
    expect(sessions.open).toHaveBeenCalledTimes(1);
    expect(composer("Sửa login")).toHaveFocus();
    expect(composer("Sửa login")).toHaveValue("");
    expect(sessions.write).not.toHaveBeenCalled();
  });

  it("leaves the Enter that ends a Vietnamese composition to the keyboard", async () => {
    const { user, sessions } = setup();
    const field = nameField(await openChooser(user));
    fireEvent.change(field, { target: { value: "Sửa" } });
    const enter = createEvent.keyDown(field, { key: "Enter", isComposing: true });
    fireEvent(field, enter);
    expect(enter.defaultPrevented).toBe(false);
    expect(sessions.open).not.toHaveBeenCalled();
  });

  it("opens both sessions when the second is named before the first has started", async () => {
    const { user, sessions } = setup();
    const go = holdNext(sessions.open);
    startSession(await openChooser(user), "Sửa login");
    startSession(await openChooser(user), "Viết SRS");
    await go();
    await findPane("Viết SRS");
    expect(rectOf("Sửa login")).toEqual([0, 0, 50, 100]);
    expect(sessions.open).toHaveBeenCalledTimes(2);
  });

  it("gives a session chosen twice while another starts one pane", async () => {
    const row = { sessionId: "old", workspaceId: "a", workspaceName: "agent-deck", title: "Fix login bug", stashedAt: 1 };
    localStorage.setItem("adStashedSessions", JSON.stringify({ version: 1, sessions: [row] }));
    const list = vi.fn(async () => ({ sessions: [{ id: "old", title: "Fix login bug", lastActivity: 1 }], unreadable: 0 }));
    const { user, sessions } = setup(fakeSessions({ list }));
    const go = holdNext(sessions.open);
    startSession(await openChooser(user), "Sửa login");
    const stashed = within(sidebar().getByRole("list", { name: labels.stashedSessions })).getByRole("button", { name: /^Fix login bug/ });
    await user.click(stashed);
    await user.click(stashed);
    await go();
    await findPane("Fix login bug");
    await act(async () => {});
    expect(panes()).toHaveLength(2);
    expect(sessions.open).toHaveBeenCalledTimes(2);
    expect(screen.queryByRole("alert")).not.toBeInTheDocument();
  });

  it("names a resumed session by its title, as the Session Book cut it", async () => {
    const title = "Đ".repeat(75);
    const list = vi.fn(async () => ({ sessions: [{ id: "old", title, lastActivity: 1 }], unreadable: 0 }));
    const { user } = setup(fakeSessions({ list }));
    await user.click(await within(await openChooser(user)).findByRole("button", { name: new RegExp(`^${title}`) }));
    await findPane("Đ".repeat(60));
  });

  it("shows the name, not Claude Code's title, on the chooser row of an open session (RULE-01)", async () => {
    const list = vi.fn(async () => ({ sessions: [{ id: "s1", title: "Fix OAuth redirect loop", lastActivity: 1 }], unreadable: 0 }));
    const { user } = await openOne(fakeSessions({ list }));
    const dialog = await openChooser(user);
    expect(await within(dialog).findByText("Sửa login")).toBeInTheDocument();
    expect(within(dialog).queryByText("Fix OAuth redirect loop")).not.toBeInTheDocument();
  });

  it("stashes a session under its name and reopens it under that name (SRS-FR-104, SRS-FR-108)", async () => {
    const { user, sessions, stream } = await openOne();
    act(() => stream.status({ state: "Done" }));
    await user.click(within(pane("Sửa login")).getByRole("button", { name: labels.stashSession }));
    await vi.waitFor(() => expect(panes()).toHaveLength(0));
    expect(sessions.book).toEqual([]);

    await user.click(within(sidebar().getByRole("list", { name: labels.stashedSessions })).getByRole("button", { name: /^Sửa login/ }));
    await findPane("Sửa login");
    expect(sessions.open).toHaveBeenLastCalledWith("a", "Sửa login", 80, 24, "s1");
  });
});

describe("10 sessions at most (SRS-FR-192)", () => {
  const ten = () => Array.from({ length: 10 }, (_, i) => bookEntry(`b${i}`));
  const full = async (over: Parameters<typeof fakeSessions>[0] = {}) => {
    const ctx = launch(ten(), null, over);
    await vi.waitFor(() => expect(panes()).toHaveLength(10));
    return ctx;
  };

  it("refuses the 11th session and keeps the chooser open with what was typed", async () => {
    const { user, sessions } = await full();
    const dialog = await openChooser(user);
    startSession(dialog, "Sửa login");
    expect(await screen.findByRole("alert")).toHaveTextContent("Đã đủ 10 phiên");
    expect(nameField(chooser())).toHaveValue("Sửa login");
    expect(sessions.open).not.toHaveBeenCalled();
  });

  it("has room again once a pane is closed, and counts a Stopped Card", async () => {
    const { user, sessions } = await full();
    act(() => sessions.opened[0].stream.exit(1));
    startSession(await openChooser(user), "Sửa login");
    expect(await screen.findByRole("alert")).toHaveTextContent("Đã đủ 10 phiên");
    await user.click(within(chooser()).getByRole("button", { name: labels.close }));

    await user.click(within(card("Saved b0")).getByRole("button", { name: labels.drop }));
    await vi.waitFor(() => expect(panes()).toHaveLength(9));
    await openNamed(user, "Sửa login");
  });

  it("still goes to a session that is already open", async () => {
    const list = vi.fn(async () => ({ sessions: [{ id: "c-b3", title: "x", lastActivity: 1 }, { id: "other", title: "Khác", lastActivity: 1 }], unreadable: 0 }));
    const { user, sessions } = await full({ list });
    await openChooser(user);
    // The 10 open sessions come first; Khác is behind Xem thêm (SRS-FR-230).
    await user.click(await within(chooser()).findByRole("button", { name: /^Xem thêm/ }));
    await user.click(within(chooser()).getByRole("button", { name: /^Khác/ }));
    expect(await screen.findByRole("alert")).toHaveTextContent("Đã đủ 10 phiên");
    await user.click(within(chooser()).getByRole("button", { name: /^Saved b3/ }));
    expect(composer("Saved b3")).toHaveFocus();
    expect(sessions.open).not.toHaveBeenCalled();
  });

  it("keeps the row of a stashed session that finds no room", async () => {
    const row = { sessionId: "old", workspaceId: "a", workspaceName: "agent-deck", title: "Fix login bug", stashedAt: 1 };
    localStorage.setItem("adStashedSessions", JSON.stringify({ version: 1, sessions: [row] }));
    const list = vi.fn(async () => ({ sessions: [{ id: "old", title: "Fix login bug", lastActivity: 1 }], unreadable: 0 }));
    const { user, sessions } = await full({ list });
    await user.click(within(sidebar().getByRole("list", { name: labels.stashedSessions })).getByRole("button", { name: /^Fix login bug/ }));
    expect(await screen.findByRole("alert")).toHaveTextContent("Đã đủ 10 phiên");
    expect(sessions.open).not.toHaveBeenCalled();
    expect(sidebar().getByText("Fix login bug")).toBeInTheDocument();
  });

  it("says so too when the backend refuses", async () => {
    const { user } = setup(fakeSessions({ open: vi.fn(async () => Promise.reject("session_limit")) }));
    startSession(await openChooser(user), "Sửa login");
    const toast = await screen.findByRole("alert");
    expect(toast).toHaveTextContent("Đã đủ 10 phiên");
    expect(toast).not.toHaveTextContent("session_limit");
  });
});

describe("Launch (SRS-FR-084 to SRS-FR-086, SRS-FR-254)", () => {
  function relaunch(last: FakeSessions) {
    cleanup();
    return setup(fakeSessions({ book: last.book }));
  }

  it("resumes every session in its place, under its name, unmaximized and without a shell", async () => {
    const first = setup();
    await openNamed(first.user, "Sửa login");
    await openNamed(first.user, "Viết SRS");
    for (const { stream } of first.sessions.opened) act(() => stream.status({ state: "Running" }));
    vi.spyOn(screen.getByTestId("pane-grid"), "getBoundingClientRect").mockReturnValue(GRID);
    const divider = screen.getByRole("separator");
    fireEvent.pointerDown(divider, { clientX: 600, pointerId: 1 });
    fireEvent.pointerMove(divider, { clientX: 360, pointerId: 1 });
    fireEvent.pointerUp(divider, { clientX: 360, pointerId: 1 });
    await first.user.click(view("Sửa login", labels.views.shell));
    await first.user.click(within(pane("Viết SRS")).getByRole("button", { name: labels.maximizePane }));

    const { sessions } = relaunch(first.sessions);

    await findPane("Viết SRS");
    expect(vi.mocked(sessions.reopenPane).mock.calls.map(([id]) => id)).toEqual(["p1", "p2"]);
    expect(sessions.open).not.toHaveBeenCalled();
    expect(sessions.openShell).not.toHaveBeenCalled();
    expect(rectOf("Sửa login")).toEqual([0, 0, 30, 100]);
    expect(rectOf("Viết SRS")).toEqual([30, 0, 70, 100]);
    expect(pane("Viết SRS")).toHaveClass("pane-focus");
    expect(screen.queryByText(labels.stoppedTitle)).not.toBeInTheDocument();
    expect(screen.queryByRole("alert")).not.toBeInTheDocument();
  });

  it("lists the rows in the order the sessions were opened, not in their places (SRS-FR-052)", async () => {
    launch([bookEntry("b1", { name: "Sửa login" }), bookEntry("b2", { name: "Thêm export CSV" })], side("b2", "b1"));
    await findPane("Thêm export CSV");
    const rows = ["Sửa login", "Thêm export CSV"].map((name) => sidebar().getByText(name));
    expect(rows[0].compareDocumentPosition(rows[1]) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
    // The pane at the right end of the layout still takes the focus.
    expect(pane("Sửa login")).toHaveClass("pane-focus");
  });

  it("starts a session in Ready, and holds one that cannot be resumed as Bị ngắt (SRS-FR-199, SRS-FR-200)", async () => {
    launch([bookEntry("b1", { name: "Sửa login" }), bookEntry("b2", { name: "Cũ", exitedAt: 5 })], side("b1", "b2"));
    await findPane("Cũ");
    expect(sidebar().getByText("Sẵn sàng")).toBeInTheDocument();
    expect(sidebar().getByText("Bị ngắt")).toBeInTheDocument();
  });

  it("continues the conversation started by /clear", async () => {
    const first = await openOne();
    act(() => first.stream.session("after-clear"));
    act(() => first.stream.status({ state: "Running" }));
    const { sessions } = relaunch(first.sessions);
    await findPane("Sửa login");
    expect(sessions.opened[0].pane.sessionId).toBe("after-clear");
  });

  it("forgets a new session without a prompt and gives its space away", async () => {
    const first = await openOne();
    await openNamed(first.user, "Chưa hỏi gì");
    relaunch(first.sessions);
    await findPane("Sửa login");
    expect(panes()).toHaveLength(1);
    expect(rectOf("Sửa login")).toEqual([0, 0, 100, 100]);
  });

  it("shows a session that had stopped on its card, in its place, and starts nothing for it", async () => {
    const at = new Date().setHours(9, 12, 0, 0);
    const { sessions } = launch([bookEntry("x"), bookEntry("y", { exitedAt: at })], side("x", "y", 0.3));
    await findPane("Saved y");
    expect(card("Saved y")).toHaveTextContent("Bị ngắt · 09:12");
    expect(cardButtons("Saved y")).toEqual(["Bỏ", "Mở lại"]);
    expect(rectOf("Saved y")).toEqual([30, 0, 70, 100]);
    expect(vi.mocked(sessions.reopenPane).mock.calls.map(([id]) => id)).toEqual(["x"]);
    expect(sessions.holdPane).toHaveBeenCalledWith("y");
    expect(sidebar().getByText("Saved y")).toBeInTheDocument();
  });

  it("keeps the pane of a missing folder and of a lost conversation, each with its reason and only Bỏ", async () => {
    const holdPane = vi.fn(async (id: string) => (id === "y" ? ("folder_missing" as const) : id === "z" ? ("conversation_missing" as const) : null));
    const book = [bookEntry("x"), bookEntry("y", { workspace: "b" }), bookEntry("z")];
    const layout: Layout = { split: "right", ratio: 0.5, first: { pane: "x" }, second: { split: "right", ratio: 0.5, first: { pane: "y" }, second: { pane: "z" } } };
    const { sessions } = launch(book, layout, { holdPane }, [...AGENT_DECK, ws("b", "mokairo", true)]);
    await findPane("Saved x");
    expect(card("Saved y", "mokairo")).toHaveTextContent("Không còn folder");
    expect(cardButtons("Saved y", "mokairo")).toEqual(["Bỏ"]);
    expect(card("Saved z")).toHaveTextContent("Không còn hội thoại");
    expect(cardButtons("Saved z")).toEqual(["Bỏ"]);
    expect([rectOf("Saved x"), rectOf("Saved y", "mokairo"), rectOf("Saved z")]).toEqual([[0, 0, 50, 100], [50, 0, 25, 100], [75, 0, 25, 100]]);
    expect(sessions.reopenPane).toHaveBeenCalledTimes(1);
    expect(screen.queryByRole("alert")).not.toBeInTheDocument();
  });

  it("says Không mở lại được with Thử lại when Claude Code does not start", async () => {
    const { user, sessions } = launch([bookEntry("x")], { pane: "x" }, {});
    vi.mocked(sessions.reopenPane).mockRejectedValueOnce("start_failed");
    await findPane("Saved x");
    expect(card("Saved x")).toHaveTextContent(`Không mở lại được: ${labels.startFailed}`);
    expect(cardButtons("Saved x")).toEqual(["Bỏ", "Thử lại"]);
    await user.click(within(card("Saved x")).getByRole("button", { name: labels.retry }));
    await vi.waitFor(() => expect(composer("Saved x")).toHaveFocus());
  });

  it("names the profile when the conversation cannot be copied to it (SRS-FR-240)", async () => {
    const { sessions } = launch([bookEntry("x")], { pane: "x" }, {});
    vi.mocked(sessions.reopenPane).mockRejectedValueOnce("copy_exists:p2");
    await findPane("Saved x");
    expect(card("Saved x")).toHaveTextContent("Không mở lại được: p2 đã có một bản khác của hội thoại này");
    expect(cardButtons("Saved x")).toEqual(["Bỏ", "Thử lại"]);
  });

  it("shows the Code Mode block for a session Code Mode keeps from resuming (SRS-FR-182)", async () => {
    launch([bookEntry("x")], { pane: "x" }, { codeMode: false });
    await findPane("Saved x");
    expect(screen.getAllByText(labels.codeModeBlocked)).toHaveLength(2);
    expect(screen.queryByText(labels.stoppedTitle)).not.toBeInTheDocument();
  });

  it("puts a session with no remembered place to the right of the others", async () => {
    launch([bookEntry("x"), bookEntry("new")], { pane: "x" });
    await findPane("Saved new");
    expect([rectOf("Saved x"), rectOf("Saved new")]).toEqual([[0, 0, 50, 100], [50, 0, 50, 100]]);
  });

  it("resumes more than 10 sessions", async () => {
    launch(Array.from({ length: 12 }, (_, i) => bookEntry(`b${i}`)), null);
    await vi.waitFor(() => expect(panes()).toHaveLength(12));
  });

  it("opens a session named while the others are still reopening, to their right", async () => {
    const sessions = fakeSessions({ book: [bookEntry("x")] });
    const go = holdNext(sessions.reopenPane);
    writeLayout({ pane: "x" });
    const { user } = setup(sessions);
    startSession(await openChooser(user), "Sửa login");
    expect(sessions.open).not.toHaveBeenCalled();

    await go();
    await findPane("Sửa login");
    expect([rectOf("Saved x"), rectOf("Sửa login")]).toEqual([[0, 0, 50, 100], [50, 0, 50, 100]]);
    expect(composer("Sửa login")).toHaveFocus();
  });

  describe("panes an earlier version remembered", () => {
    const old = {
      version: 1,
      layout: { split: "right", ratio: 0.3, first: { pane: "1" }, second: { pane: "2" } },
      panes: {
        "1": { workspaceId: "a", sessionId: "c1", title: "Fix login bug" },
        "2": { workspaceId: "a", sessionId: "c2", title: "Viết SRS" },
      },
    };
    beforeEach(() => localStorage.setItem("adOpenPanes", JSON.stringify(old)));

    it("takes them into the Session Book and reopens them in their places", async () => {
      const { sessions } = setup();
      await findPane("Viết SRS");
      expect(sessions.importSessions).toHaveBeenCalledWith([old.panes["1"], old.panes["2"]]);
      expect(rectOf("Fix login bug")).toEqual([0, 0, 30, 100]);
      await vi.waitFor(() => expect(readSnapshot()).toEqual({ version: 2, layout: side("b-c1", "b-c2", 0.3) }));
    });

    it("keeps them as they were when the backend does not answer", async () => {
      setup(fakeSessions({ importSessions: vi.fn(async () => Promise.reject("io")) }));
      expect(await screen.findByRole("alert")).toHaveTextContent(labels.openFailed);
      expect(JSON.parse(localStorage.getItem("adOpenPanes")!)).toEqual(old);
    });

    it("waits for the folder list", async () => {
      const client = workspacesClient([]);
      client.list = vi.fn(() => new Promise<Workspace[]>(() => {}));
      const sessions = fakeSessions();
      render(<App workspaces={client} sessions={sessions} createTerminal={() => fakeAdapter()} />);
      await act(async () => {});
      expect(sessions.importSessions).not.toHaveBeenCalled();
      expect(JSON.parse(localStorage.getItem("adOpenPanes")!)).toEqual(old);
    });
  });
});

describe("Stopped Card in a pane (SRS-FR-028)", () => {
  it.each([1, null])("takes the place of the conversation after exit %s, from Term too, and Term keeps the output", async (code) => {
    const { user, stream, adapters, sessions } = await openOne();
    act(() => stream.emit("Done."));
    await user.click(view("Sửa login", labels.views.term));
    act(() => stream.exit(code));

    expect(card("Sửa login")).toHaveTextContent("Sửa login");
    expect(cardButtons("Sửa login")).toEqual(["Bỏ", "Mở lại"]);
    expect(view("Sửa login", labels.views.chat)).toHaveAttribute("aria-pressed", "true");
    expect(within(pane("Sửa login")).queryByRole("log")).not.toBeInTheDocument();
    expect(within(pane("Sửa login")).queryByRole("textbox", { name: labels.composerLabel })).not.toBeInTheDocument();
    expect(sessions.close).not.toHaveBeenCalled();

    await user.click(view("Sửa login", labels.views.term));
    expect(adapters[0].written).toEqual(["Done."]);
    expect(adapters[0].dispose).not.toHaveBeenCalled();
    adapters[0].type("x");
    expect(sessions.write).not.toHaveBeenCalled();
  });

  it("neither reopens nor drops on the Enter being typed, and keeps the draft for after Mở lại", async () => {
    const { user, stream, sessions } = await openOne();
    await user.type(composer("Sửa login"), "chạy lại test");
    act(() => stream.exit(1));
    expect(pane("Sửa login")).toContainElement(document.activeElement as HTMLElement);
    await user.keyboard("{Enter}");
    expect(sessions.reopenPane).not.toHaveBeenCalled();
    expect(sessions.close).not.toHaveBeenCalled();

    await user.click(within(card("Sửa login")).getByRole("button", { name: labels.reopen }));
    await vi.waitFor(() => expect(composer("Sửa login")).toHaveValue("chạy lại test"));
  });

  it("shows the card without a time when the pane of a normal exit cannot be closed", async () => {
    const { sessions, stream } = await openOne();
    vi.mocked(sessions.close).mockRejectedValueOnce("io");
    act(() => stream.exit(0));
    expect(await screen.findByRole("alert")).toHaveTextContent(labels.closeFailed);
    expect(card("Sửa login")).not.toHaveTextContent("thoát bất thường");
  });

  it("promises no conversation to a session that stopped before its first prompt", async () => {
    const { user, sessions } = setup();
    await openNamed(user, "Sửa login");
    act(() => sessions.opened[0].stream.exit(1));
    expect(card("Sửa login")).not.toHaveTextContent(labels.conversationKept);
    expect(cardButtons("Sửa login")).toEqual(["Bỏ", "Mở lại"]);
  });

  it("stays, with its session, when the conversation cannot be moved to the Trash (SRS-FR-102)", async () => {
    const { user, sessions, stream } = await openOne(fakeSessions({ deleteSession: vi.fn(async () => Promise.reject("locked")) }));
    act(() => stream.exit(1));
    await user.click(within(pane("Sửa login")).getByRole("button", { name: labels.closePane }));
    await user.click(within(screen.getByRole("dialog")).getByRole("button", { name: labels.closeAndTrash }));
    expect(await screen.findByRole("alert")).toHaveTextContent(labels.deleteFailed);
    await act(async () => {});
    expect(cardButtons("Sửa login")).toEqual(["Bỏ", "Mở lại"]);
    expect(sessions.book).toHaveLength(1);
  });

  it("asks before × closes it (SRS-FR-100)", async () => {
    const { user, stream } = await openOne();
    act(() => stream.exit(1));
    await user.click(within(pane("Sửa login")).getByRole("button", { name: labels.closePane }));
    expect(screen.getByRole("dialog")).toHaveAccessibleName(labels.closeTitle("Sửa login"));
  });
});

describe("Mở lại (SRS-FR-194, SRS-FR-196)", () => {
  async function stopped(sessions = fakeSessions()) {
    const ctx = await openOne(sessions);
    act(() => ctx.stream.exit(1));
    return ctx;
  }
  const reopen = (user: User) => user.click(within(card("Sửa login")).getByRole("button", { name: labels.reopen }));

  it("locks the card, then continues in the same pane with the keyboard in the Composer", async () => {
    const { user, sessions, stream, adapters } = await stopped();
    const answer = vi.mocked(sessions.reopenPane).getMockImplementation()!;
    let go: () => void = () => {};
    vi.mocked(sessions.reopenPane).mockImplementationOnce(async (...args) => {
      await new Promise<void>((r) => (go = r));
      return answer(...args);
    });

    await reopen(user);
    expect(cardButtons("Sửa login")).toEqual(["Bỏ", "Đang mở lại…"]);
    for (const button of within(card("Sửa login")).getAllByRole("button")) expect(button).toBeDisabled();

    await act(async () => go());
    expect(screen.queryByText(labels.stoppedTitle)).not.toBeInTheDocument();
    expect(panes()).toHaveLength(1);
    expect(sessions.reopenPane).toHaveBeenCalledWith("p1", 80, 24);
    expect(sessions.open).toHaveBeenCalledTimes(1);
    expect(composer("Sửa login")).toHaveFocus();
    expect(stream.dispose).toHaveBeenCalled();

    // The new run has a terminal of its own.
    const again = sessions.opened[1].stream;
    act(() => again.emit("Welcome back"));
    expect(adapters[0].dispose).toHaveBeenCalled();
    expect(adapters[1].written).toEqual(["Welcome back"]);
    act(() => again.input({ ready: true }));
    await user.type(composer("Sửa login"), "tiếp tục{Enter}");
    await vi.waitFor(() => expect(sessions.sendPrompt).toHaveBeenCalledWith("p1", "tiếp tục"));

    act(() => again.exit(1));
    expect(cardButtons("Sửa login")).toEqual(["Bỏ", "Mở lại"]);
  });

  it("leaves nothing behind when its pane is closed meanwhile", async () => {
    const { user, sessions, adapters } = await stopped();
    const answer = vi.mocked(sessions.reopenPane).getMockImplementation()!;
    let go: () => void = () => {};
    vi.mocked(sessions.reopenPane).mockImplementationOnce(async (...args) => {
      const reopened = await answer(...args);
      await new Promise<void>((r) => (go = r));
      return reopened;
    });
    await reopen(user);
    await user.click(within(pane("Sửa login")).getByRole("button", { name: labels.closePane }));
    await user.click(within(screen.getByRole("dialog")).getByRole("button", { name: labels.close }));
    await vi.waitFor(() => expect(panes()).toHaveLength(0));
    await act(async () => go());
    expect(adapters[1].dispose).toHaveBeenCalled();
    expect(sessions.opened[1].stream.dispose).toHaveBeenCalled();
  });

  it("ends the session that is reopening before its conversation goes to the Trash", async () => {
    const { user, sessions } = await stopped();
    const go = holdNext(sessions.reopenPane);
    await reopen(user);
    await user.click(within(pane("Sửa login")).getByRole("button", { name: labels.closePane }));
    await user.click(within(screen.getByRole("dialog")).getByRole("button", { name: labels.closeAndTrash }));
    expect(sessions.deleteSession).toHaveBeenCalledWith("a", "s1", "p1");
    await go();
  });

  it("does not take the keyboard from another pane", async () => {
    const { user, sessions } = await stopped();
    await openNamed(user, "Viết SRS");
    const answer = vi.mocked(sessions.reopenPane).getMockImplementation()!;
    let go: () => void = () => {};
    vi.mocked(sessions.reopenPane).mockImplementationOnce(async (...args) => {
      await new Promise<void>((r) => (go = r));
      return answer(...args);
    });
    await reopen(user);
    await user.click(composer("Viết SRS"));
    await act(async () => go());
    expect(composer("Viết SRS")).toHaveFocus();
  });

  it("leaves the Pane Shell running", async () => {
    const { user, sessions } = await openOne();
    await user.click(view("Sửa login", labels.views.shell));
    await vi.waitFor(() => expect(sessions.shells).toHaveLength(1));
    act(() => sessions.opened[0].stream.exit(1));
    expect(view("Sửa login", labels.views.shell)).toHaveAttribute("aria-pressed", "true");
    await user.click(view("Sửa login", labels.views.chat));
    await reopen(user);
    await vi.waitFor(() => expect(composer("Sửa login")).toHaveFocus());
    expect(sessions.shells[0].stream.dispose).not.toHaveBeenCalled();
    expect(sessions.openShell).toHaveBeenCalledTimes(1);
  });

  it.each([
    ["folder_missing", "Không còn folder"],
    ["conversation_missing", "Không còn hội thoại"],
  ])("offers only Bỏ when it meets %s", async (code, reason) => {
    const { user, sessions } = await stopped();
    vi.mocked(sessions.reopenPane).mockRejectedValueOnce(code);
    await reopen(user);
    expect(card("Sửa login")).toHaveTextContent(reason);
    expect(cardButtons("Sửa login")).toEqual(["Bỏ"]);
  });

  it("keeps the last output in Term when reopening fails", async () => {
    const { user, sessions, adapters } = await stopped();
    vi.mocked(sessions.reopenPane).mockRejectedValueOnce("start_failed");
    await reopen(user);
    expect(cardButtons("Sửa login")).toEqual(["Bỏ", "Thử lại"]);
    expect(adapters[0].dispose).not.toHaveBeenCalled();
    expect(adapters[1].dispose).toHaveBeenCalled();
  });

  it("reopens in its pane when its row in the Session Chooser is chosen (SRS-FR-015)", async () => {
    const list = vi.fn(async () => ({ sessions: [{ id: "s1", title: "x", lastActivity: 1 }], unreadable: 0 }));
    const { user, sessions } = await stopped(fakeSessions({ list }));
    const row = await within(await openChooser(user)).findByRole("button", { name: /^Sửa login/ });
    expect(row).not.toHaveTextContent(labels.live);
    await user.click(row);
    await vi.waitFor(() => expect(composer("Sửa login")).toHaveFocus());
    expect(panes()).toHaveLength(1);
    expect(sessions.reopenPane).toHaveBeenCalledTimes(1);
    expect(sessions.open).toHaveBeenCalledTimes(1);
  });
});

describe("Bỏ (SRS-FR-195)", () => {
  it("closes the pane and forgets the session without deleting its conversation", async () => {
    const { user, sessions, stream } = await openOne();
    act(() => stream.exit(1));
    await user.click(within(card("Sửa login")).getByRole("button", { name: labels.drop }));
    await vi.waitFor(() => expect(panes()).toHaveLength(0));
    expect(sessions.book).toEqual([]);
    expect(sessions.deleteSession).not.toHaveBeenCalled();
    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
  });

  it("asks first when the Pane Shell runs a command", async () => {
    const { user, sessions, stream } = await openOne(fakeSessions({ shellActivity: vi.fn(async () => ({ busy: true, command: "npm run dev" })) }));
    await user.click(view("Sửa login", labels.views.shell));
    await vi.waitFor(() => expect(sessions.shells).toHaveLength(1));
    act(() => stream.exit(1));
    await user.click(view("Sửa login", labels.views.chat));
    const drop = () => user.click(within(card("Sửa login")).getByRole("button", { name: labels.drop }));

    await drop();
    const dialog = await screen.findByRole("dialog");
    expect(dialog).toHaveTextContent("Shell vẫn đang chạy một lệnh.");
    expect(within(dialog).getAllByRole("button").map((b) => b.textContent)).toEqual([labels.cancel, labels.drop]);
    await user.click(within(dialog).getByRole("button", { name: labels.cancel }));
    expect(sessions.close).not.toHaveBeenCalled();

    await drop();
    await user.click(within(await screen.findByRole("dialog")).getByRole("button", { name: labels.drop }));
    await vi.waitFor(() => expect(panes()).toHaveLength(0));
  });
});
