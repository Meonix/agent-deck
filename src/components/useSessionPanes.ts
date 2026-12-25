import { type RefObject, useCallback, useEffect, useRef, useState } from "react";
import { flushSync } from "react-dom";
import type { BookEntry, OpenedPane, PaneStream, Readiness, SessionsClient } from "../api/sessions";
import type { Workspace } from "../api/workspaces";
import { labels, profileRefusal } from "../labels";
import { applyChat, initialChat } from "./chatState";
import { latencyLogEnabled, withLatencyLog } from "./latencyLog";
import { placePanes, readSnapshot, renamePanes, writeLayout } from "./paneSnapshot";
import { SHELL_OPEN_SIZE } from "./PaneShell";
import { type Layout, type Side, type SplitPath, movePane as moveInLayout, paneOrder, removePane, setRatio, splitPane } from "./paneTree";
import { hasSession } from "./statusHighlight";
import type { Obstacle, Stopped } from "./StoppedCard";
import type { PaneEntry, ShellEntry, TerminalAdapter, TerminalAdapterFactory, TerminalSize } from "./TerminalPane";
import { useToast } from "./Toast";
import type { PaneView } from "./ViewSwitch";
import { errorDetail } from "./useWorkspaces";
import { browserDrafts, pruneDrafts } from "./draftStore";

const MAX_SESSIONS = 10;
const SHELL_ACTIVITY_MS = 1_000;
// How long a pane may stay untracked before the UI says its status is unavailable.
const STATUS_GRACE_MS = 5_000;
// Used when the pane area cannot be measured; the pane fits itself right after
// mounting and resizes the session to match.
const FALLBACK_SIZE: TerminalSize = { cols: 80, rows: 24 };

// Pixel sizes of the classes in PaneGrid (p-1 container, p-1 around each pane) and
// TerminalPane (border, header, p-1 around the terminal); keep them in step.
const GRID_PADDING = 8;
const PANE_GAP = 8;
const PANE_BORDER = 1;
const PANE_HEADER = 29;
const BODY_PADDING = 4;
const CHROME_WIDTH = 2 * PANE_BORDER + 2 * BODY_PADDING;
const CHROME_HEIGHT = CHROME_WIDTH + PANE_HEADER;

type PanesState = { entries: PaneEntry[]; layout: Layout | null; focusedId: string | null; maximizedId: string | null };

export type SessionPanes = PanesState & {
  /** 10 sessions have a pane, so no other can open (SRS-FR-192). */
  full: boolean;
  /** False when no pane opened or took focus. */
  newSession(workspace: Workspace, name: string): Promise<boolean>;
  /** False when no pane opened or took focus. */
  resume(workspace: Workspace, session: { id: string; title: string }): Promise<boolean>;
  /** Continues a stopped session in its own pane (SRS-FR-194). */
  reopen(paneId: string): Promise<void>;
  /** False when the session could not be closed; the pane then stays. */
  closePane(paneId: string): Promise<boolean>;
  focusPane(paneId: string): void;
  jumpTo(paneId: string): void;
  maximize(paneId: string): void;
  /** Back to the layout; with a pane id, that pane gets the keyboard once it is no longer inert. */
  restore(jumpToPaneId?: string): void;
  resizeSplit(path: SplitPath, ratio: number): void;
  /** Puts the pane on one side of the target, which it splits in half; the moved pane gets the keyboard. */
  movePane(paneId: string, targetId: string, side: Side): void;
  /** Shell starts the pane's shell when it has none. */
  chooseView(paneId: string, view: PaneView): Promise<void>;
  dismissShellFailure(paneId: string): void;
  /** A prompt reached the session from the pane's Composer (SRS-FR-154, SRS-FR-158). */
  promptSent(paneId: string, prompt: string): void;
  /** Once per launch: gives every session of the Session Book its pane back (SRS-FR-085, SRS-FR-086, SRS-FR-254). */
  reopenPanes(workspaces: Workspace[]): Promise<void>;
  /** Counts for the diagnostic report. */
  diagnostics(): { expectedTerminals: number };
};

const stoppedWith = (stopped: Partial<Stopped>): Stopped => ({ at: null, code: null, opening: false, obstacle: null, ...stopped });

/** What a pane starts with each time Claude Code starts in it. */
const freshRun = () => ({
  stopped: null,
  status: { state: "Ready" as const, since: Date.now(), reason: null, tracked: false },
  input: { ready: false, reason: "unrecognized" } as Readiness,
  chat: initialChat,
  activity: null,
  request: null,
  panel: null,
  suggestion: null,
  graceOver: false,
});

function paneEntry(
  pane: OpenedPane,
  workspace: { id: string; name: string },
  over: Pick<PaneEntry, "adapter" | "stream" | "openedSize" | "prompted"> & Partial<PaneEntry>,
): PaneEntry {
  return {
    pane,
    workspaceId: workspace.id,
    workspaceName: workspace.name,
    name: pane.name,
    openedAt: Date.now(),
    ...freshRun(),
    shell: null,
    shellFailed: false,
    view: "chat",
    returnView: "chat",
    sentPrompts: [],
    ...over,
  };
}

/** The stream of a pane with no process: nothing ever arrives on it. */
const SILENT: PaneStream = {
  onOutput() {},
  onExit() {},
  onStatus() {},
  onSession() {},
  onChat() {},
  onActivity() {},
  onInput() {},
  onRequest() {},
  onPanel() {},
  onSuggestion() {},
  dispose() {},
};

/** Why `reopenPane` refused, as the Stopped Card tells it. */
function obstacleOf(reason: unknown): Obstacle {
  if (reason === "folder_missing" || reason === "conversation_missing" || reason === "code_mode_off") return { kind: reason };
  return { kind: "failed", detail: reason === "start_failed" ? labels.startFailed : (profileRefusal(reason, "reopen") ?? errorDetail(reason)) };
}

export function useSessionPanes(
  client: SessionsClient,
  createTerminal: TerminalAdapterFactory,
  onFolderMissing: () => void,
  paneArea: RefObject<HTMLElement | null>,
): SessionPanes {
  const [layout, setLayout] = useState<PanesState>({ entries: [], layout: null, focusedId: null, maximizedId: null });
  const showToast = useToast();
  /** Settles once the panes being opened right now are on screen; null while none is. */
  const opening = useRef<Promise<void> | null>(null);
  const entries = useRef(layout.entries);
  entries.current = layout.entries;
  const current = useRef(layout);
  current.current = layout;

  const update = useCallback(
    (paneId: string, change: (e: PaneEntry) => Partial<PaneEntry>) =>
      setLayout((l) => ({
        ...l,
        entries: l.entries.map((e) => (e.pane.paneId === paneId ? { ...e, ...change(e) } : e)),
      })),
    [],
  );

  const graceTimers = useRef(new Map<string, ReturnType<typeof setTimeout>>());
  useEffect(() => {
    const graces = graceTimers.current;
    return () => {
      graces.forEach(clearTimeout);
      graces.clear();
    };
  }, []);

  const focusPane = useCallback(
    (paneId: string) => setLayout((l) => (l.focusedId === paneId ? l : { ...l, focusedId: paneId })),
    [],
  );

  // The terminal needs real keyboard focus too: the pane may already be the focused one.
  const focusHolder = useCallback(
    (holder: PaneEntry) => {
      focusPane(holder.pane.paneId);
      shownView(holder)?.focus();
    },
    [focusPane],
  );

  const jumpTo = useCallback(
    (paneId: string) => {
      const entry = entries.current.find((e) => e.pane.paneId === paneId);
      if (entry) focusHolder(entry);
    },
    [focusHolder],
  );

  const closePane = useCallback(
    async (paneId: string) => {
      try {
        await client.close(paneId);
      } catch (e) {
        showToast(`${labels.closeFailed}: ${errorDetail(e)}`);
        return false;
      }
      clearTimeout(graceTimers.current.get(paneId));
      graceTimers.current.delete(paneId);
      const closing = entries.current.find((e) => e.pane.paneId === paneId);
      closing?.stream.dispose();
      closing?.adapter?.dispose();
      closing?.shell?.stream.dispose();
      closing?.shell?.adapter.dispose();
      setLayout((l) => ({
        entries: l.entries.filter((e) => e.pane.paneId !== paneId),
        layout: l.layout && removePane(l.layout, paneId),
        focusedId: l.focusedId === paneId ? null : l.focusedId,
        maximizedId: l.maximizedId === paneId ? null : l.maximizedId,
      }));
      return true;
    },
    [client, showToast],
  );

  /** Starts the session of a new pane; the caller places the entry, then wires it. */
  const startPane = useCallback(
    async (workspace: Workspace, measuring: TerminalAdapter, openedSize: TerminalSize, session: { name: string; resumed?: string }) => {
      const { pane, stream } = await client.open(workspace.id, session.name, openedSize.cols, openedSize.rows, session.resumed);
      const entry = paneEntry(pane, workspace, { adapter: pane.started ? measuring : null, stream, openedSize, prompted: session.resumed !== undefined });
      if (!pane.started) entry.chat = { ...initialChat, loading: false };
      if (pane.refused) entry.stopped = stoppedWith({ obstacle: { kind: pane.refused } });
      return entry;
    },
    [client],
  );

  /** Starts Claude Code again in a pane that runs none; resolves with what changes in its entry. */
  const restartPane = useCallback(
    async ({ pane, stopped }: PaneEntry, size: (measuring: TerminalAdapter) => TerminalSize): Promise<Partial<PaneEntry>> => {
      // A terminal of its own: the last run may have left the old one in any mode.
      const adapter = terminal(createTerminal);
      try {
        const openedSize = size(adapter);
        const started = await client.reopenPane(pane.paneId, openedSize.cols, openedSize.rows);
        return { ...started, adapter, openedSize, ...freshRun() };
      } catch (e) {
        adapter.dispose();
        return { stopped: stoppedWith({ ...stopped, opening: false, obstacle: obstacleOf(e) }) };
      }
    },
    [client, createTerminal],
  );

  // Called after the insert so an exit already queued finds the entry.
  const wirePane = useCallback(
    ({ pane, stream, adapter }: PaneEntry) => {
      if (adapter) stream.onOutput((bytes) => adapter.write(bytes));
      stream.onStatus((next) => {
        // A prompt was sent, so the session now has a history (SRS-FR-103).
        const prompted = next.state === "Running" || next.state === "Needs Approval";
        update(pane.paneId, (e) => ({ status: next, prompted: e.prompted || prompted }));
      });
      stream.onChat((message) => update(pane.paneId, (e) => ({ chat: applyChat(e.chat, message) })));
      stream.onActivity((activity) => update(pane.paneId, () => ({ activity })));
      stream.onInput((input) => update(pane.paneId, () => ({ input })));
      stream.onRequest((request) => update(pane.paneId, () => ({ request })));
      stream.onPanel((panel) => update(pane.paneId, () => ({ panel })));
      stream.onSuggestion((suggestion) => update(pane.paneId, () => ({ suggestion })));
      // After `/clear` the pane holds a new session, with no prompt yet.
      stream.onSession((sessionId) =>
        update(pane.paneId, (e) => (e.pane.sessionId === sessionId ? {} : { pane: { ...e.pane, sessionId }, prompted: false })),
      );
      // SRS-FR-083: a normal exit takes its pane along; any other exit, or a failed close, leaves the
      // Stopped Card (SRS-FR-028). It shows in Chat, so a pane on Term goes there, and one on Shell will.
      const stop = (stopped: Partial<Stopped>) =>
        update(pane.paneId, (e) => ({ stopped: stoppedWith(stopped), panel: null, suggestion: null, view: e.view === "term" ? "chat" : e.view, returnView: "chat" }));
      stream.onExit((code) => {
        if (code !== 0) stop({ at: Date.now(), code });
        else void closePane(pane.paneId).then((closed) => closed || stop({}));
      });
      clearTimeout(graceTimers.current.get(pane.paneId));
      graceTimers.current.set(
        pane.paneId,
        setTimeout(() => update(pane.paneId, () => ({ graceOver: true })), STATUS_GRACE_MS),
      );
    },
    [closePane, update],
  );

  const reopen = useCallback(
    async (paneId: string) => {
      const entry = entries.current.find((e) => e.pane.paneId === paneId);
      if (!entry?.stopped || entry.stopped.opening) return;
      update(paneId, (e) => ({ stopped: e.stopped && { ...e.stopped, opening: true, obstacle: null } }));
      const change = await restartPane(entry, (measuring) => measure(measuring, bodyBox(paneArea.current, paneId)));
      // Closing the pane meanwhile ended the session in the backend, whichever came first there.
      if (!entries.current.some((e) => e.pane.paneId === paneId)) {
        change.stream?.dispose();
        change.adapter?.dispose();
        return;
      }
      if (change.stream) {
        entry.stream.dispose();
        entry.adapter?.dispose();
      }
      update(paneId, () => change);
      if (change.stream) wirePane({ ...entry, ...change });
    },
    [paneArea, restartPane, update, wirePane],
  );

  const openPane = useCallback(
    async (workspace: Workspace, session: { name: string; resumed?: string }): Promise<boolean> => {
      if (workspace.missing) {
        showToast(labels.folderNotFound);
        return false;
      }
      const holder = () => (session.resumed ? entries.current.find((e) => hasSession(e) && e.pane.sessionId === session.resumed) : undefined);
      let held = holder();
      // One at a time: each pane takes its place beside those already there.
      while (!held && opening.current) {
        await opening.current;
        held = holder();
      }
      if (held) {
        focusHolder(held);
        void reopen(held.pane.paneId);
        return true;
      }
      const opened = turn(opening);
      const target = current.current.focusedId;
      // Made before the session so the session starts at the size the pane will have.
      const measuring = terminal(createTerminal);
      let kept = false;
      try {
        const openedSize = measure(measuring, newBodySize(paneArea.current, current.current.layout, target));
        const entry = await startPane(workspace, measuring, openedSize, session);
        kept = entry.pane.started;
        // Rendered at once, so a session waiting its turn sees this pane.
        flushSync(() =>
          setLayout((l) => ({
            entries: [...l.entries, entry],
            layout: splitPane(l.layout, target, entry.pane.paneId, "right"),
            focusedId: entry.pane.paneId,
            // SRS-FR-046: the new pane takes its place in the restored layout.
            maximizedId: null,
          })),
        );
        wirePane(entry);
        return true;
      } catch (e) {
        const open = e === "already_open" ? holder() : undefined;
        if (open) {
          focusHolder(open);
          return true;
        }
        const refusal = profileRefusal(e);
        if (e === "folder_missing") {
          showToast(labels.folderNotFound);
          onFolderMissing();
        } else if (e === "session_limit") {
          showToast(labels.sessionLimit);
        } else if (refusal) {
          showToast(refusal);
        } else {
          const detail = e === "already_open" || e === "invalid_session" || e === "name_invalid" ? "" : errorDetail(e);
          showToast(detail ? `${labels.openFailed}: ${detail}` : labels.openFailed);
        }
        return false;
      } finally {
        if (!kept) measuring.dispose();
        opened();
      }
    },
    [createTerminal, focusHolder, onFolderMissing, paneArea, reopen, showToast, startPane, wirePane],
  );

  // SRS-FR-084: the layout is written down as it changes, so the last one before quitting is kept.
  // Not before the launch has read it, nor once the page goes away and its sessions die.
  const [reopened, setReopened] = useState(false);
  const leaving = useRef(false);
  useEffect(() => {
    const leave = () => (leaving.current = true);
    window.addEventListener("pagehide", leave);
    return () => window.removeEventListener("pagehide", leave);
  }, []);
  useEffect(() => {
    if (reopened && !leaving.current) writeLayout(layout.layout);
  }, [reopened, layout.layout]);

  const reopenStarted = useRef(false);
  const reopenPanes = useCallback(
    async (workspaces: Workspace[]) => {
      if (reopenStarted.current) return;
      reopenStarted.current = true;
      const opened = turn(opening);
      try {
        const remembered = await readLayout(client);
        const book = await client.sessionBook();
        const placed = placePanes(remembered, book.map((e) => e.id));
        const held: PaneEntry[] = [];
        for (const saved of book) {
          const entry = await holdSession(client, saved, workspaces);
          // Each pane fits itself once mounted and resizes its session to match.
          held.push(entry.stopped?.opening ? { ...entry, ...(await restartPane(entry, () => FALLBACK_SIZE)) } : entry);
        }
        const last = paneOrder(placed).pop() ?? null;
        flushSync(() => setLayout({ entries: held, layout: placed, focusedId: last, maximizedId: null }));
        // Each pane took the keyboard as it was mounted, in the order of the book.
        if (last) jumpTo(last);
        held.filter((e) => e.pane.started).forEach(wirePane);
        setReopened(true);
        void pruneDrafts(browserDrafts, {
          workspaces,
          open: book.map((e) => e.conversation),
          // A transcript that cannot be read is not listed, yet its session may still be there.
          list: (id) => client.list(id).then((listing) => (listing.unreadable > 0 ? Promise.reject("unreadable") : listing.sessions.map((row) => row.id))),
        });
      } catch (e) {
        // The layout on disk stays as it is, for the next launch.
        showToast(`${labels.openFailed}: ${errorDetail(e)}`);
      } finally {
        opened();
      }
    },
    [client, jumpTo, restartPane, showToast, wirePane],
  );

  const newSession = useCallback(
    (workspace: Workspace, name: string) => openPane(workspace, { name }),
    [openPane],
  );
  const resume = useCallback(
    (workspace: Workspace, session: { id: string; title: string }) =>
      openPane(workspace, { name: session.title, resumed: session.id }),
    [openPane],
  );
  const movePane = useCallback(
    (paneId: string, targetId: string, side: Side) => {
      setLayout((l) => (l.layout ? { ...l, layout: moveInLayout(l.layout, paneId, targetId, side) } : l));
      jumpTo(paneId);
    },
    [jumpTo],
  );
  const maximize = useCallback(
    (paneId: string) => {
      const entry = entries.current.find((e) => e.pane.paneId === paneId);
      if (!entry) return;
      setLayout((l) => ({ ...l, maximizedId: paneId }));
      // A click on a header button need not focus it, so the keyboard could stay in a pane that is now covered.
      focusHolder(entry);
    },
    [focusHolder],
  );
  const pendingJump = useRef<string | null>(null);
  const restore = useCallback((jumpToPaneId?: string) => {
    pendingJump.current = jumpToPaneId ?? null;
    setLayout((l) => (l.maximizedId === null ? l : { ...l, maximizedId: null }));
  }, []);
  // A covered pane is inert, and focusing inside an inert subtree does nothing, so the jump waits for the commit.
  useEffect(() => {
    if (layout.maximizedId !== null || pendingJump.current === null) return;
    const paneId = pendingJump.current;
    pendingJump.current = null;
    jumpTo(paneId);
  }, [layout.maximizedId, jumpTo]);
  const resizeSplit = useCallback(
    (path: SplitPath, ratio: number) =>
      setLayout((l) => (l.layout ? { ...l, layout: setRatio(l.layout, path, ratio) } : l)),
    [],
  );

  // Per pane while its shell starts: whether to show it once started.
  const shellOpening = useRef(new Map<string, { show: boolean }>());
  const chooseView = useCallback(
    async (paneId: string, view: PaneView) => {
      const entry = entries.current.find((e) => e.pane.paneId === paneId);
      if (!entry) return;
      // Another view chosen while the shell starts: the user no longer waits for it.
      const starting = shellOpening.current.get(paneId);
      if (starting && view !== "shell") starting.show = false;
      // A view that changes takes the keyboard in TerminalPane once it is shown.
      if (entry.view === view) {
        shownView(entry)?.focus();
        return;
      }
      if (view === "term" || view === "chat" || entry.shell) {
        update(paneId, (e) =>
          view === "shell"
            ? // The last answer goes stale while shown; the next hide waits for a new one.
              { view, shell: e.shell && { ...e.shell, activity: null } }
            : { view, returnView: view },
        );
        return;
      }
      if (shellOpening.current.has(paneId)) return;
      const start = { show: true };
      shellOpening.current.set(paneId, start);
      const adapter = createTerminal();
      try {
        const { stream } = await client.openShell(paneId, SHELL_OPEN_SIZE.cols, SHELL_OPEN_SIZE.rows);
        // The pane closed while the shell was starting; closing it ended the shell too.
        if (!entries.current.some((e) => e.pane.paneId === paneId)) {
          stream.dispose();
          adapter.dispose();
          return;
        }
        const shell: ShellEntry = { adapter, stream, activity: null };
        // The pane stays on its view until the shell has started (SRS-FR-055).
        update(paneId, (e) => ({ shell, shellFailed: false, view: start.show ? "shell" : e.view }));
        // Registered after the insert so an exit already queued finds the shell.
        stream.onOutput((bytes) => adapter.write(bytes));
        stream.onExit(() => {
          stream.dispose();
          adapter.dispose();
          update(paneId, (e) =>
            e.shell?.stream === stream ? { shell: null, view: e.view === "shell" ? e.returnView : e.view } : {},
          );
        });
      } catch (e) {
        adapter.dispose();
        // "already_open": a second click got in before the first shell was rendered; that shell stays.
        if (e !== "already_open") update(paneId, () => ({ shellFailed: true }));
      } finally {
        shellOpening.current.delete(paneId);
      }
    },
    [client, createTerminal, update],
  );

  const dismissShellFailure = useCallback((paneId: string) => update(paneId, () => ({ shellFailed: false })), [update]);
  const promptSent = useCallback(
    (paneId: string, prompt: string) => update(paneId, (e) => ({ sentPrompts: [...e.sentPrompts, prompt] })),
    [update],
  );

  // SRS-FR-058: one interval asks for every hidden shell; a failed call keeps the last answer.
  const hiddenShells = layout.entries
    .filter((e) => e.shell && e.view !== "shell")
    .map((e) => e.pane.paneId)
    .join(",");
  useEffect(() => {
    if (!hiddenShells) return;
    let live = true;
    const ask = () => {
      for (const paneId of hiddenShells.split(",")) {
        client.shellActivity(paneId).then(
          (activity) => live && update(paneId, (e) => (e.shell ? { shell: { ...e.shell, activity } } : {})),
          () => {},
        );
      }
    };
    ask();
    const timer = setInterval(ask, SHELL_ACTIVITY_MS);
    return () => {
      live = false;
      clearInterval(timer);
    };
  }, [client, hiddenShells, update]);

  const diagnostics = useCallback(
    () => ({
      expectedTerminals:
        entries.current.filter((e) => e.adapter !== null).length + entries.current.filter((e) => e.shell !== null).length,
    }),
    [],
  );

  return {
    ...layout,
    full: layout.entries.filter(hasSession).length >= MAX_SESSIONS,
    newSession,
    resume,
    reopen,
    closePane,
    focusPane,
    jumpTo,
    maximize,
    restore,
    resizeSplit,
    movePane,
    chooseView,
    dismissShellFailure,
    promptSent,
    reopenPanes,
    diagnostics,
  };
}

/** What takes the keyboard in the view the pane shows; the other layers are inert and cannot take focus. */
function shownView(entry: PaneEntry): { focus(): void } | null {
  if (entry.view === "chat") return chatFocusOf(entry.pane.paneId);
  return entry.view === "shell" ? (entry.shell?.adapter ?? null) : entry.adapter;
}

/** The Composer, or the Stopped Card that stands in its place. */
function chatFocusOf(paneId: string): HTMLElement | null {
  const id = CSS.escape(paneId);
  return document.querySelector<HTMLElement>(`[data-composer="${id}"], [data-stopped="${id}"]`);
}

/** The remembered layout, under the ids of the Session Book; panes of a version without the book are put in it. */
async function readLayout(client: SessionsClient): Promise<Layout | null> {
  const snapshot = readSnapshot();
  if (snapshot?.version !== 1) return snapshot?.layout ?? null;
  const old = paneOrder(snapshot.layout);
  const ids = await client.importSessions(old.map((id) => snapshot.panes[id]));
  return renamePanes(snapshot.layout, Object.fromEntries(old.map((id, i) => [id, ids[i]])));
}

/** A remembered session in its pane, not started; `opening` when it had not exited and can be resumed. */
async function holdSession(client: SessionsClient, saved: BookEntry, workspaces: Workspace[]): Promise<PaneEntry> {
  const obstacle = await client.holdPane(saved.id).then((kind) => kind && { kind }, obstacleOf);
  const workspace = workspaces.find((w) => w.id === saved.workspace) ?? { id: saved.workspace, name: labels.missing };
  const pane: OpenedPane = { paneId: saved.id, sessionId: saved.conversation, started: false, name: saved.name, refused: null };
  return paneEntry(pane, workspace, {
    adapter: null,
    stream: SILENT,
    openedSize: FALLBACK_SIZE,
    prompted: saved.prompted,
    stopped: stoppedWith({ at: saved.exitedAt, opening: saved.exitedAt === null && obstacle === null, obstacle }),
  });
}

/** Fills `busy` until the returned function is called. */
function turn(busy: RefObject<Promise<void> | null>): () => void {
  let settle = () => {};
  busy.current = new Promise<void>((resolve) => (settle = resolve));
  return () => {
    busy.current = null;
    settle();
  };
}

function terminal(createTerminal: TerminalAdapterFactory) {
  const adapter = createTerminal();
  return latencyLogEnabled() ? withLatencyLog(adapter) : adapter;
}

/** Fits the terminal inside an offscreen box as large as the pane's terminal area. */
function measure(adapter: TerminalAdapter, body: { width: number; height: number }): TerminalSize {
  if (body.width === 0 || body.height === 0) return FALLBACK_SIZE;
  const probe = document.createElement("div");
  Object.assign(probe.style, {
    position: "fixed",
    left: "-100000px",
    top: "0",
    visibility: "hidden",
    width: `${body.width}px`,
    height: `${body.height}px`,
  });
  document.body.appendChild(probe);
  try {
    adapter.open(probe);
    return adapter.fit();
  } finally {
    probe.remove();
  }
}

const NO_BOX = { width: 0, height: 0 };

/** The terminal box of a pane on screen. */
function bodyBox(area: HTMLElement | null, paneId: string): { width: number; height: number } {
  const box = [...(area?.querySelectorAll("[data-pane-body]") ?? [])].find((e) => e.getAttribute("data-pane-body") === paneId);
  return box?.getBoundingClientRect() ?? NO_BOX;
}

/** The new pane's terminal box: the whole area for the first pane, else the right half of the target's. */
function newBodySize(area: HTMLElement | null, layout: Layout | null, target: string | null) {
  if (!area) return NO_BOX;
  if (layout === null) {
    const { width, height } = area.getBoundingClientRect();
    return {
      width: Math.max(0, Math.floor(width - 2 * GRID_PADDING - CHROME_WIDTH)),
      height: Math.max(0, Math.floor(height - 2 * GRID_PADDING - CHROME_HEIGHT)),
    };
  }
  const order = paneOrder(layout);
  const id = target !== null && order.includes(target) ? target : order[order.length - 1];
  const { width, height } = bodyBox(area, id);
  if (width === 0 || height === 0) return NO_BOX;
  return { width: Math.max(0, Math.floor((width + CHROME_WIDTH - PANE_GAP) / 2 - CHROME_WIDTH)), height };
}
