import { describe, expect, it } from "vitest";
import type { PaneStatus, SessionState } from "../api/sessions";
import type { Workspace } from "../api/workspaces";
import type { StashedSession } from "./stash";
import { folderTree, maximizedBadge, needsUser, shownState } from "./statusHighlight";
import type { Stopped } from "./StoppedCard";
import type { PaneEntry } from "./TerminalPane";
import { initialChat } from "./chatState";

const crashed: Stopped = { at: 1, code: 1, opening: false, obstacle: null };

function e(id: string, workspaceId: string, status: Partial<PaneStatus>, sessionId = `s${id}`, stopped: Stopped | null = null): PaneEntry {
  return {
    pane: { paneId: id, sessionId, started: true, name: "", refused: null },
    workspaceId,
    openedAt: 1,
    workspaceName: `ws-${workspaceId}`,
    adapter: null,
    stream: {} as PaneEntry["stream"],
    openedSize: { cols: 80, rows: 24 },
    stopped,
    name: `title-${id}`,
    graceOver: false,
    status: { state: "Ready", since: 1, reason: null, tracked: true, ...status },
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
  };
}

describe("shownState", () => {
  const shown = (state: SessionState, tracked: boolean, stopped: Stopped | null = null) =>
    shownState({ status: { state, since: 1, reason: null, tracked }, stopped });

  it("is the status's state while tracked, and Ready while not (SRS-FR-036)", () => {
    expect(shown("Running", true)).toBe("Running");
    expect(shown("Running", false)).toBe("Ready");
    expect(shown("Error", false)).toBe("Ready");
  });

  it("is Interrupted on a Stopped Card, whatever state came before (SRS-FR-200)", () => {
    expect(shown("Error", true, crashed)).toBe("Interrupted");
    expect(shown("Interrupted", true, crashed)).toBe("Interrupted");
    expect(shown("Ready", false, crashed)).toBe("Interrupted");
  });

  it("stays Ended when the pane of a normal exit could not be closed", () => {
    expect(shown("Ended", true, crashed)).toBe("Ended");
  });
});

describe("needsUser", () => {
  it("is true for Error and Needs Approval only", () => {
    const states: SessionState[] = ["Running", "Background", "Needs Approval", "Error", "Done", "Ready", "Interrupted", "Ended"];
    expect(states.filter(needsUser)).toEqual(["Needs Approval", "Error"]);
  });
});

describe("maximizedBadge (1.1)", () => {
  it("counts the other sessions that need the user and takes the Error colour if any", () => {
    const badge = maximizedBadge(
      [
        e("1", "w", { state: "Needs Approval" }),
        e("2", "w", { state: "Needs Approval", since: 200 }),
        e("3", "v", { state: "Error", since: 500 }),
        e("4", "w", { state: "Running" }),
        e("5", "w", { state: "Error", tracked: false }),
        e("6", "w", { state: "Interrupted" }),
      ],
      "1",
    );
    expect(badge).toEqual({ count: 2, state: "Error", paneId: "3" });
  });

  it("uses the Needs Approval colour and the session waiting longest when nothing failed", () => {
    const badge = maximizedBadge(
      [
        e("1", "w", { state: "Running" }),
        e("2", "w", { state: "Needs Approval", since: 1405 }),
        e("3", "w", { state: "Needs Approval", since: 1400 }),
      ],
      "1",
    );
    expect(badge).toEqual({ count: 2, state: "Needs Approval", paneId: "3" });
  });

  it("is null when only the maximized pane or running sessions need nothing", () => {
    expect(maximizedBadge([e("1", "w", { state: "Needs Approval" }), e("2", "w", { state: "Running" })], "1")).toBeNull();
  });

});

const w = (id: string, missing = false): Workspace => ({ id, name: id, path: `/p/${id}`, missing });

describe("folderTree", () => {
  const LIST = [w("agent-deck"), w("mokairo"), w("notes")];
  const tree = (entries: PaneEntry[], workspaces = LIST, stashed: StashedSession[] = []) => folderTree(entries, workspaces, stashed);
  const order = (entries: PaneEntry[], workspaces = LIST) => tree(entries, workspaces).open.map((n) => n.workspace.id);
  const titles = (entries: PaneEntry[]) => tree(entries).open[0].rows.map((r) => r.title);

  describe("rows and order (1.1)", () => {
    it("nests each session under its workspace, with no workspace name on the row (SRS-FR-051)", () => {
      const unstarted = e("3", "agent-deck", {});
      unstarted.pane.started = false;
      const { open } = tree([e("1", "agent-deck", {}), e("2", "mokairo", {}), unstarted]);
      expect(open.map((n) => [n.workspace.id, n.rows.map((r) => r.paneId)])).toEqual([
        ["agent-deck", ["1"]],
        ["mokairo", ["2"]],
      ]);
      expect(open[0].rows[0]).not.toHaveProperty("workspaceName");
    });

    it("keeps a session interrupted in its pane until the pane is closed (SRS-FR-051)", () => {
      const { open } = tree([e("1", "agent-deck", { state: "Interrupted" }, "s1", crashed)]);
      expect(open[0].rows.map((r) => r.state)).toEqual(["Interrupted"]);
    });

    it("shows a session whose pane was held at launch without being started (SRS-FR-254)", () => {
      const held = e("1", "agent-deck", { tracked: false }, "s1", crashed);
      held.pane.started = false;
      expect(tree([held]).open[0].rows.map((r) => r.state)).toEqual(["Interrupted"]);
    });

    it("puts workspaces with a session in Needs Approval first, each group by name (SRS-FR-052)", () => {
      const list = [w("web"), w("app"), w("api")];
      const running = [e("1", "web", { state: "Running" }), e("2", "app", { state: "Running" })];
      expect(order([...running, e("3", "api", { state: "Needs Approval" })], list)).toEqual(["api", "app", "web"]);
      expect(order([...running, e("3", "web", { state: "Needs Approval" })], list)).toEqual(["web", "app"]);
    });

    it("does not lift a workspace for an Error (SRS-FR-052)", () => {
      expect(order([e("1", "web", { state: "Error" }), e("2", "app", { state: "Running" })], [w("web"), w("app")])).toEqual(["app", "web"]);
    });

    it("compares names without case, as Vietnamese text, and keeps the Workspace List order of equal names", () => {
      const list = [w("đọc"), w("Zalo"), w("dev"), w("api"), { ...w("2"), name: "API" }, w("e")];
      expect(order(list.map(({ id }) => e(id, id, {})), list)).toEqual(["api", "2", "dev", "đọc", "e", "Zalo"]);
    });

    it("keeps the rows in the order the sessions were opened, whatever their states (SRS-FR-052)", () => {
      for (const state of ["Error", "Needs Approval"] as const) {
        expect(titles([e("1", "agent-deck", { state: "Done", since: 9 }), e("2", "agent-deck", { state, since: 1 })])).toEqual(["title-1", "title-2"]);
      }
    });

    it("keeps an untracked pane in its place, as Ready and without highlight (SRS-FR-036)", () => {
      const { open } = tree([e("1", "agent-deck", { state: "Error", tracked: false }), e("2", "agent-deck", { state: "Running", since: 5 })]);
      expect(open[0].rows.map((r) => [r.title, r.state, r.highlighted])).toEqual([
        ["title-1", "Ready", false],
        ["title-2", "Running", false],
      ]);
      expect(order([e("1", "mokairo", { state: "Needs Approval", tracked: false }), e("2", "agent-deck", {})])).toEqual(["agent-deck", "mokairo"]);
    });

    it("highlights Needs Approval and Error rows and keeps their time and reason (SRS-FR-032, SRS-FR-033)", () => {
      const { open } = tree([e("1", "agent-deck", { state: "Error", since: 9, reason: "overloaded" }), e("2", "agent-deck", { state: "Running" })]);
      expect(open[0].rows[0]).toMatchObject({ state: "Error", since: 9, reason: "overloaded", highlighted: true });
      expect(open[0].rows[1].highlighted).toBe(false);
    });
  });

  describe("count (1.2, SRS-FR-040)", () => {
    const count = (entries: PaneEntry[]) => tree(entries).open[0].count;

    it("counts Error and Needs Approval together in the Error colour", () => {
      expect(
        count([
          e("1", "agent-deck", { state: "Error" }),
          e("2", "agent-deck", { state: "Needs Approval" }),
          e("3", "agent-deck", { state: "Running" }),
          e("4", "agent-deck", { state: "Running" }),
        ]),
      ).toEqual({ n: 2, tone: "Error" });
    });

    it("takes the Needs Approval colour when only approvals wait", () => {
      expect(count([e("1", "agent-deck", { state: "Needs Approval" }), e("2", "agent-deck", { state: "Running" })])).toEqual({
        n: 1,
        tone: "Needs Approval",
      });
    });

    it("counts the open sessions in grey when nothing needs the user", () => {
      expect(count([e("1", "agent-deck", { state: "Done" }), e("2", "agent-deck", { state: "Done" })])).toEqual({ n: 2, tone: "grey" });
      expect(count([e("1", "agent-deck", { state: "Running" }), e("2", "agent-deck", { state: "Done" })])).toEqual({ n: 2, tone: "grey" });
    });

    it("counts an untracked pane only in the grey number", () => {
      const untracked = () => e("1", "agent-deck", { state: "Error", tracked: false });
      expect(count([untracked(), e("2", "agent-deck", { state: "Needs Approval" })])).toEqual({ n: 1, tone: "Needs Approval" });
      expect(count([untracked(), e("2", "agent-deck", { state: "Done" })])).toEqual({ n: 2, tone: "grey" });
    });
  });

  describe("pills (SRS-FR-202)", () => {
    const pills = (entries: PaneEntry[], workspaces = LIST) => tree(entries, workspaces).pills;

    it("counts the sessions in Needs Approval, Error and Running, in that order", () => {
      const states = ["Running", "Error", "Needs Approval", "Needs Approval"] as const;
      expect(pills(states.map((state, i) => e(`${i}`, i % 2 ? "notes" : "mokairo", { state })))).toEqual([
        { state: "Needs Approval", n: 2 },
        { state: "Error", n: 1 },
        { state: "Running", n: 1 },
      ]);
    });

    it("leaves out a state no session is in, and counts no other state", () => {
      const quiet = (["Done", "Ready", "Background", "Interrupted"] as const).map((state, i) => e(`q${i}`, "notes", { state }));
      expect(pills(quiet)).toEqual([]);
      expect(pills([...quiet, e("1", "notes", { state: "Running" })])).toEqual([{ state: "Running", n: 1 }]);
    });

    it("counts a session whose folder left the Workspace List", () => {
      expect(pills([e("1", "gone", { state: "Error" })])).toEqual([{ state: "Error", n: 1 }]);
    });
  });

  describe("Other Folders and stash (1.3)", () => {
    it("puts every workspace with no started pane in other, in Workspace List order, Missing included (SRS-FR-141)", () => {
      const unstarted = e("2", "notes", {});
      unstarted.pane.started = false;
      const list = [w("agent-deck"), w("gone", true), w("mokairo"), w("notes")];
      expect(tree([], list).other.map((x) => x.id)).toEqual(["agent-deck", "gone", "mokairo", "notes"]);
      expect(tree([], list).open).toEqual([]);
      expect(tree([e("1", "mokairo", {}), unstarted], list).other.map((x) => x.id)).toEqual(["agent-deck", "gone", "notes"]);
    });

    it("keeps the newest-first order of the stash list (SRS-FR-106)", () => {
      const row = (id: string, stashedAt: number): StashedSession => ({
        sessionId: id,
        workspaceId: "mokairo",
        workspaceName: "mokairo",
        title: id,
        stashedAt,
      });
      const stashed = [row("newer", 2), row("older", 1)];
      expect(tree([], LIST, stashed).stash).toEqual(stashed);
    });
  });

});
