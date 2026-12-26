import { ChevronLeft, ChevronRight, Alert } from "./components/icons";
import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { HOME_SHELL_ID, type SessionsClient } from "./api/sessions";
import type { WorkspacesClient } from "./api/workspaces";
import type { ZoomClient } from "./api/zoom";
import { ConfirmDialog } from "./components/ConfirmDialog";
import { HomeTerminal, useHomeTerminal } from "./components/HomeTerminal";
import { PaneGrid } from "./components/PaneGrid";
import { SessionChooser } from "./components/SessionChooser";
import { SettingsDialog } from "./components/SettingsDialog";
import { TerminalPane, type PaneEntry, type TerminalAdapterFactory } from "./components/TerminalPane";
import { ToastProvider, useToast } from "./components/Toast";
import { folderTree, hasHistory, hasSession, maximizedBadge } from "./components/statusHighlight";
import { useSessionChooser } from "./components/useSessionChooser";
import { useSessionPanes } from "./components/useSessionPanes";
import { useSidebarToggle } from "./components/useSidebarToggle";
import type { StashedSession } from "./components/stash";
import { useStash } from "./components/useStash";
import { useTextZoom } from "./components/useTextZoom";
import { useWorkspaces } from "./components/useWorkspaces";
import { mergeSessions, type OpenSession } from "./components/sessionList";
import { ICON, ICON_SM } from "./components/icon";
import { useMinuteClock, useSessionList } from "./components/useSessionList";
import { WorkspaceSidebar } from "./components/WorkspaceSidebar";
import { ClaudeVersionWarning } from "./components/ClaudeVersionWarning";
import { AccountCard } from "./components/AccountCard";
import { ProfileDialog } from "./components/ProfileDialog";
import { useProfiles } from "./components/useProfiles";
import { useUsage } from "./components/useUsage";
import { useMachine } from "./components/useMachine";
import { MachineCard } from "./components/MachineCard";
import { countTerminals, type DiagClient } from "./diagnostics";
import { labels } from "./labels";

type Deps = {
  workspaces: WorkspacesClient;
  sessions: SessionsClient;
  createTerminal: TerminalAdapterFactory;
  diag?: DiagClient;
  zoom?: ZoomClient;
  /** Picks Cmd rather than Ctrl for the Zoom shortcut. */
  mac?: boolean;
};

const REPORT_MS = 60_000;

function App(deps: Deps) {
  const textSize = useTextZoom(deps.zoom, deps.mac ?? false);
  return (
    <div className="h-screen relative flex flex-col bg-background text-foreground font-sans">
      <ToastProvider>
        <Workbench {...deps} textSize={textSize} />
      </ToastProvider>
    </div>
  );
}

function Workbench({ workspaces: workspacesClient, sessions, createTerminal: makeTerminal, diag, mac, textSize }: Deps & { textSize: number }) {
  const terminals = useMemo(() => countTerminals(makeTerminal), [makeTerminal]);
  const createTerminal = terminals.factory;
  const workspaces = useWorkspaces(workspacesClient);
  const { refresh } = workspaces;
  const paneArea = useRef<HTMLDivElement>(null);
  const panes = useSessionPanes(
    sessions,
    createTerminal,
    () => void refresh().catch(() => {}),
    paneArea,
  );
  const { diagnostics } = panes;
  const { reopenPanes } = panes;
  useEffect(() => {
    if (workspaces.items) void reopenPanes(workspaces.items);
  }, [reopenPanes, workspaces.items]);
  useEffect(() => {
    if (!diag) return;
    const timer = setInterval(() => {
      void diag.report({ terminals: terminals.live(), ...diagnostics() }).catch(() => {});
    }, REPORT_MS);
    return () => clearInterval(timer);
  }, [diag, diagnostics, terminals]);
  const chooser = useSessionChooser(workspaces.items, workspaces.select);
  const chooserWorkspace = chooser.workspace;

  const showToast = useToast();
  /** Says so when no session can be added; one that already has a pane adds none (SRS-FR-192). */
  const refusedFull = (sessionId?: string) => {
    if (!panes.full || openSessions.some((o) => o.sessionId === sessionId)) return false;
    showToast(labels.sessionLimit);
    return true;
  };

  const newSession = (name: string) => {
    // Refused before the chooser closes, so what was typed is still there.
    if (refusedFull()) return;
    const workspace = chooserWorkspace;
    chooser.leave(async () => workspace !== null && panes.newSession(workspace, name));
  };

  const resume = (workspaceId: string, row: { id: string; title: string }) => {
    if (refusedFull(row.id)) return;
    const workspace = workspaces.items?.find((w) => w.id === workspaceId);
    chooser.leave(async () => workspace !== undefined && panes.resume(workspace, row));
  };

  const openSessions: OpenSession[] = panes.entries
    .filter(hasSession)
    .map((e) => ({ sessionId: e.pane.sessionId, workspaceId: e.workspaceId, title: e.name, openedAt: e.openedAt, live: isLive(e) }));
  const chooserId = chooserWorkspace?.id ?? null;
  const openHere = openSessions
    .filter((o) => o.workspaceId === chooserId)
    .map((o) => o.sessionId)
    .sort()
    .join(",");
  const [reloads, setReloads] = useState(0);
  const sessionList = useSessionList(sessions, chooserWorkspace, chooser.opens, openHere, reloads);
  const now = useMinuteClock();
  const othersBadge = panes.maximizedId === null ? null : maximizedBadge(panes.entries, panes.maximizedId);

  // `shell`: what the shell answered when × was clicked, null when it ran nothing. `drop`: Bỏ asks, not ×.
  const [closing, setClosing] = useState<{ paneId: string; shell: { command: string | null } | null; drop?: boolean } | null>(null);
  const closingEntry = panes.entries.find((e) => e.pane.paneId === closing?.paneId);
  useEffect(() => {
    if (closing !== null && closingEntry === undefined) setClosing(null);
  }, [closing, closingEntry]);
  const cancelClose = useCallback(() => setClosing(null), []);
  // Only the latest × or Stash may open its dialog: an older shell answer can come back after a newer click.
  const closeRequests = useRef(0);
  /** What the pane's shell runs, null when it runs nothing; undefined once a newer request has started. */
  const busyShell = async (paneId: string) => {
    const request = ++closeRequests.current;
    const entry = panes.entries.find((e) => e.pane.paneId === paneId);
    // "not_found": the shell is already gone. Any other failure warns, the safer side.
    const activity = entry?.shell
      ? await sessions.shellActivity(paneId).catch((e) => (e === "not_found" ? null : { busy: true, command: null }))
      : null;
    if (request !== closeRequests.current) return undefined;
    return activity?.busy ? { command: activity.command } : null;
  };
  const requestClose = async (paneId: string) => {
    const shell = await busyShell(paneId);
    if (shell !== undefined) setClosing({ paneId, shell });
  };
  const closeOnly = (paneId: string) => {
    setClosing(null);
    void panes.closePane(paneId);
  };
  const requestDrop = async (paneId: string) => {
    const shell = await busyShell(paneId);
    if (shell) setClosing({ paneId, shell, drop: true });
    else if (shell === null) closeOnly(paneId);
  };
  const closeAndTrash = (entry: PaneEntry) => {
    const { paneId, sessionId } = entry.pane;
    // The Delete already running moves the history; this one only has to close the pane.
    if (inFlight.current.has(sessionId)) return closeOnly(paneId);
    setClosing(null);
    void confirmDelete({ workspaceId: entry.workspaceId, id: sessionId, title: entry.name, paneId, live: isLive(entry) });
  };

  const stash = useStash();
  const [stashing, setStashing] = useState<{ paneId: string; shell: { command: string | null } | null } | null>(null);
  const stashingEntry = panes.entries.find((e) => e.pane.paneId === stashing?.paneId);
  useEffect(() => {
    if (stashing !== null && stashingEntry === undefined) setStashing(null);
  }, [stashing, stashingEntry]);
  const cancelStash = useCallback(() => setStashing(null), []);
  // SRS-FR-104: the row is added only once the pane is closed; a failed close keeps the pane and says why.
  const stashPane = async (entry: PaneEntry) => {
    setStashing(null);
    const { paneId, sessionId } = entry.pane;
    if (!(await panes.closePane(paneId))) return;
    stash.add({ sessionId, workspaceId: entry.workspaceId, workspaceName: entry.workspaceName, title: entry.name, stashedAt: Date.now() });
  };
  const requestStash = async (paneId: string) => {
    const shell = await busyShell(paneId);
    const entry = panes.entries.find((e) => e.pane.paneId === paneId);
    if (shell === undefined || !entry) return;
    if (shell || (!entry.stopped && isBusy(entry))) setStashing({ paneId, shell });
    else void stashPane(entry);
  };

  // SRS-FR-108: a Missing folder is refused inside resume, so its row stays like any other failed open.
  const reopenStashed = (row: StashedSession) => {
    if (refusedFull(row.sessionId)) return;
    const workspace = workspaces.items?.find((w) => w.id === row.workspaceId);
    if (workspace) void panes.resume(workspace, { id: row.sessionId, title: row.title });
    else showToast(labels.folderNotFound);
  };
  // SRS-FR-109: whatever opened it, a session that has a pane is no longer put aside.
  const { remove: unstash } = stash;
  const openIds = openSessions.map((o) => o.sessionId).join(",");
  useEffect(() => {
    if (openIds) openIds.split(",").forEach(unstash);
  }, [openIds, unstash]);
  // SRS-FR-112: once per launch, rows whose history was trashed outside the app go; a folder that cannot answer keeps its rows.
  const pruned = useRef(false);
  const { items: stashed, prune } = stash;
  useEffect(() => {
    if (pruned.current || !workspaces.items) return;
    pruned.current = true;
    const asked = new Set(stashed.map((row) => row.workspaceId));
    for (const w of workspaces.items) {
      if (!asked.has(w.id) || w.missing) continue;
      sessions.list(w.id).then(
        (listing) => prune(w.id, listing.sessions.map((row) => row.id)),
        () => {},
      );
    }
  }, [workspaces.items, stashed, sessions, prune]);

  const [deleting, setDeleting] = useState<Deleting | null>(null);
  // A second Delete while the first still waits for its session to end would move files Claude Code may still write.
  const inFlight = useRef(new Set<string>());
  const cancelDelete = useCallback(() => setDeleting(null), []);
  const target = (workspaceId: string, row: { id: string; title: string }): Deleting => {
    const pane = panes.entries.find((e) => e.pane.sessionId === row.id && hasSession(e));
    return { workspaceId, ...row, paneId: pane?.pane.paneId ?? null, live: pane !== undefined && isLive(pane) };
  };
  const requestDelete = (workspaceId: string, row: { id: string; title: string }) => {
    if (deletingSelection || inFlight.current.has(row.id)) return;
    setDeleting(target(workspaceId, row));
  };
  /** True when nothing of the session is left on disk. */
  const deleteOne = async ({ workspaceId, id, paneId, live }: Deleting): Promise<boolean> => {
    if (inFlight.current.has(id)) return false;
    inFlight.current.add(id);
    let error: unknown = null;
    try {
      await sessions.deleteSession(workspaceId, id, live && paneId ? paneId : undefined);
    } catch (e) {
      error = e;
    } finally {
      inFlight.current.delete(id);
    }
    // "not_found": nothing of it is on disk, so there is nothing left to keep in the list.
    const gone = error === null || error === "not_found";
    if (gone) unstash(id);
    // The backend ended a live pane's session before moving anything, so that pane goes unless it ran another
    // session. A stopped one goes only with its history.
    if (paneId && (live ? error !== "wrong_pane" : gone)) await panes.closePane(paneId);
    return gone;
  };
  const confirmDelete = async (deleting: Deleting) => {
    setDeleting(null);
    if (await deleteOne(deleting)) setReloads((n) => n + 1);
    else showToast(labels.deleteFailed);
  };

  const [deletingMany, setDeletingMany] = useState<Deleting[] | null>(null);
  const [deletingSelection, setDeletingSelection] = useState(false);
  const cancelDeleteMany = useCallback(() => setDeletingMany(null), []);
  const requestDeleteMany = (workspaceId: string, ids: string[]) => {
    // A delete already running would make its session count as not deleted.
    if (deletingSelection || inFlight.current.size > 0) return;
    const rows = sessionList.kind === "ready" ? mergeSessions(sessionList.listing.sessions, openSessions, workspaceId) : [];
    setDeletingMany(rows.filter((r) => ids.includes(r.id)).map((r) => target(workspaceId, r)));
  };
  // One at a time, so two deletes never close panes or move files at the same moment (SRS-FR-078).
  const confirmDeleteMany = async (targets: Deleting[]) => {
    setDeletingMany(null);
    setDeletingSelection(true);
    // Closed or reopened meanwhile: a fresh chooser starts with nothing ticked (SRS-FR-076).
    const keepTicked = chooser.selectLater();
    const kept: string[] = [];
    for (const t of targets) if (!(await deleteOne(t))) kept.push(t.id);
    setDeletingSelection(false);
    setReloads((n) => n + 1);
    keepTicked(kept);
    if (kept.length > 0) showToast(labels.deletedSome(targets.length - kept.length, targets.length));
  };

  const dialog = deleting ? (
    <ConfirmDialog
      title={deleting.live ? labels.closeAndTrashTitle(labels.title(deleting.title)) : labels.trashTitle(labels.title(deleting.title))}
      detail={deleting.live ? labels.endsSession : labels.restoreHint}
      action={deleting.live ? labels.closeAndMove : labels.moveToTrash}
      danger
      onCancel={cancelDelete}
      onConfirm={() => void confirmDelete(deleting)}
    />
  ) : deletingMany ? (
    <ConfirmDialog
      {...deleteManyText(deletingMany)}
      danger
      onCancel={cancelDeleteMany}
      onConfirm={() => void confirmDeleteMany(deletingMany)}
    />
  ) : stashing && stashingEntry ? (
    <ConfirmDialog
      title={labels.stashTitle(labels.title(stashingEntry.name))}
      detail={closeWarnings(!stashingEntry.stopped && isBusy(stashingEntry), stashing.shell)}
      action={labels.stash}
      onConfirm={() => void stashPane(stashingEntry)}
      onCancel={cancelStash}
    />
  ) : closing?.drop && closingEntry ? (
    <ConfirmDialog
      title={labels.dropTitle(labels.title(closingEntry.name))}
      detail={closeWarnings(false, closing.shell)}
      action={labels.drop}
      onConfirm={() => closeOnly(closingEntry.pane.paneId)}
      onCancel={cancelClose}
    />
  ) : closing && closingEntry ? (
    <ConfirmDialog
      title={labels.closeTitle(labels.title(closingEntry.name))}
      detail={closeWarnings(!closingEntry.stopped && isBusy(closingEntry), closing.shell)}
      {...(hasHistory(closingEntry)
        ? {
            action: labels.closeAndTrash,
            danger: true,
            extra: { label: labels.close, onChoose: () => closeOnly(closingEntry.pane.paneId) },
            onConfirm: () => closeAndTrash(closingEntry),
          }
        : { action: labels.close, onConfirm: () => closeOnly(closingEntry.pane.paneId) })}
      onCancel={cancelClose}
    />
  ) : null;
  const [settingsOpen, setSettingsOpen] = useState(false);
  const closeSettings = useCallback(() => setSettingsOpen(false), []);
  const [accountOpen, setAccountOpen] = useState(false);
  const closeAccount = useCallback(() => setAccountOpen(false), []);
  const profiles = useProfiles(sessions);
  const usage = useUsage(sessions);
  // Hidden under a dialog, the Sidebar would take the opener that closing hands focus back to.
  const sidebar = useSidebarToggle(mac ?? false, chooserWorkspace !== null || dialog !== null || settingsOpen || accountOpen);
  const home = useHomeTerminal(sessions, createTerminal);
  const machine = useMachine(sessions, sidebar.shown);
  // The dialog closes so the login screen in the Home Terminal can take the keyboard.
  const login = async (line: string) => {
    if (home.shell) {
      const activity = await sessions.shellActivity(HOME_SHELL_ID).catch(() => null);
      if (activity?.busy) throw `terminal_busy:${activity.command ?? ""}`;
    }
    setAccountOpen(false);
    home.run(line);
  };
  const outlinedId = home.hasFocus ? null : panes.focusedId;

  return (
    <div className={`flex-1 min-h-0 relative grid gap-oneui p-oneui bg-canvas ${gridColumns(sidebar.shown)}`}>
      <WorkspaceSidebar
        hidden={!sidebar.shown}
        workspaces={workspaces}
        tree={folderTree(panes.entries, workspaces.items ?? [], stash.items)}
        focusedPaneId={outlinedId}
        onJump={panes.jumpTo}
        onClosePane={(paneId) => void requestClose(paneId)}
        onReopen={reopenStashed}
        onUnstash={stash.remove}
        onOpenChooser={chooser.open}
        onOpenSettings={() => setSettingsOpen(true)}
        terminalShown={home.shown}
        onToggleTerminal={home.toggle}
        terminalToggle={home.toggleButton}
        covered={panes.maximizedId !== null}
        accountCard={<AccountCard profiles={profiles} usage={usage} onOpen={() => setAccountOpen(true)} />}
        machineCard={<MachineCard reading={machine} />}
      />
      {/* After the Sidebar, so Tab reaches its rows first; absolute, so it takes no grid column. */}
      <SidebarToggle shown={sidebar.shown} covered={panes.maximizedId !== null} onToggle={sidebar.toggle} />
      <main className="flex min-h-0 min-w-0 flex-col gap-oneui">
        <ClaudeVersionWarning client={sessions} />
        {/* The new pane's size is measured on this box, so the Home Terminal's height is not counted. */}
        <div ref={paneArea} className="min-h-0 flex-1">
          {panes.layout ? (
            <PaneGrid
              layout={panes.layout}
              maximizedId={panes.maximizedId}
              onResize={panes.resizeSplit}
              onMove={panes.movePane}
              panes={panes.entries.map((entry) => ({
                id: entry.pane.paneId,
                node: (
                  <TerminalPane
                    entry={entry}
                    client={sessions}
                    focused={entry.pane.paneId === outlinedId}
                    maximized={entry.pane.paneId === panes.maximizedId}
                    textSize={textSize}
                    othersBadge={entry.pane.paneId === panes.maximizedId ? othersBadge : null}
                    onBadge={panes.restore}
                    onFocus={panes.focusPane}
                    onMaximize={panes.maximize}
                    onRestore={panes.restore}
                    canStash={hasHistory(entry)}
                    onStash={(paneId) => void requestStash(paneId)}
                    onClose={(paneId) => void requestClose(paneId)}
                    onChooseView={(paneId, view) => void panes.chooseView(paneId, view)}
                    onDismissShellFailure={panes.dismissShellFailure}
                    onSent={panes.promptSent}
                    onReopen={(paneId) => void panes.reopen(paneId)}
                    onDrop={(paneId) => void requestDrop(paneId)}
                  />
                ),
              }))}
            />
          ) : workspaces.items === null ? null : workspaces.items.length === 0 ? (
            <CenteredState
              title={labels.noFolders}
              hint={labels.noFoldersHint}
              action={{ label: labels.addFolder, onClick: () => void workspaces.addFolder() }}
            />
          ) : (
            <CenteredState title={labels.noPanes} hint={labels.noPanesHint} />
          )}
        </div>
        {(home.shell || home.failed) && <HomeTerminal home={home} client={sessions} textSize={textSize} covered={panes.maximizedId !== null} />}
      </main>
      {chooserWorkspace && (
        <SessionChooser
          workspaceName={chooserWorkspace.name}
          sessions={sessionList}
          openSessions={openSessions}
          now={now}
          onNewSession={newSession}
          blocked={dialog !== null}
          returnFocusTo={chooser.opener}
          onResume={resume}
          onDelete={requestDelete}
          onClose={chooser.dismiss}
          selected={chooser.selection}
          onSelect={chooser.setSelection}
          onDeleteSelected={requestDeleteMany}
          deletingSelection={deletingSelection}
        />
      )}
      {settingsOpen && <SettingsDialog client={sessions} onClose={closeSettings} />}
      {accountOpen && <ProfileDialog client={sessions} profiles={profiles} onLogin={login} onClose={closeAccount} />}
      {dialog}
    </div>
  );
}

/** `paneId`: the pane of this session, live or stopped; `live`: its session still runs. */
type Deleting = { workspaceId: string; id: string; title: string; paneId: string | null; live: boolean };

// The SRS fixes the plural wording, also for one session (SRS-FR-077).
function deleteManyText(targets: Deleting[]) {
  const open = targets.filter((d) => d.live).length;
  const n = targets.length;
  return open > 0
    ? {
        title: labels.closeAndTrashManyTitle(open, n),
        detail: labels.endsSessions,
        action: labels.closeAndMove,
      }
    : { title: labels.trashManyTitle(n), detail: labels.restoreHint, action: labels.moveToTrash };
}

type CenteredStateProps = { title: string; hint: string; action?: { label: string; onClick(): void } };

/** A session that is being reopened may already run. */
const isLive = ({ stopped }: PaneEntry) => stopped === null || stopped.opening;

function closeWarnings(sessionBusy: boolean, shell: { command: string | null } | null) {
  if (!sessionBusy && !shell) return null;
  return (
    <div className="callout-err flex gap-2 px-3 py-2">
      <Alert {...ICON} className="mt-0.5 shrink-0" />
      <div>
        {sessionBusy && <p>{labels.sessionBusy}</p>}
        {shell && <p>{labels.shellBusy}</p>}
        {shell && (
          <p>
            {shell.command ? (
              <>
                <span className="font-mono">{shell.command}</span> {labels.commandStops}
              </>
            ) : (
              labels.shellCommandStops
            )}
          </p>
        )}
      </div>
    </div>
  );
}

function isBusy({ status }: PaneEntry): boolean {
  return status.tracked && (status.state === "Running" || status.state === "Needs Approval");
}

function CenteredState({ title, hint, action }: CenteredStateProps) {
  return (
    <div className="h-full flex items-center justify-center p-2 rounded-card bg-surface">
      <div className="text-center space-y-2 max-w-sm">
        <div className="text-base font-medium text-foreground">{title}</div>
        <div className="text-sm text-muted-foreground">{hint}</div>
        {action && (
          <button onClick={action.onClick} className="send mt-2 text-sm font-medium px-4 py-2 hover:opacity-90 transition-opacity">
            {action.label}
          </button>
        )}
      </div>
    </div>
  );
}

export default App;

function gridColumns(sidebarShown: boolean): string {
  return sidebarShown ? "grid-cols-[var(--sidebar-w)_1fr]" : "grid-cols-[1fr]";
}

// Below the maximized pane's z-10, which covers it (SRS-FR-088). Shown, it straddles the Sidebar card's right edge; hidden, it fills the canvas gap left of the panes.
function SidebarToggle({ shown, covered, onToggle }: { shown: boolean; covered: boolean; onToggle(): void }) {
  return (
    <button
      onClick={onToggle}
      inert={covered}
      aria-label={shown ? labels.hideSidebar : labels.showSidebar}
      aria-expanded={shown}
      className={`absolute top-1/2 -translate-y-1/2 z-[5] h-10 flex items-center justify-center rounded-full border border-border bg-card text-muted-foreground hover:text-foreground transition-colors ${shown ? "w-4 left-[calc(var(--oneui-gap)+var(--sidebar-w))] -translate-x-1/2" : "left-0 w-oneui rounded-l-none border-l-0"}`}
    >
      {shown ? <ChevronLeft {...ICON_SM} /> : <ChevronRight {...ICON_SM} />}
    </button>
  );
}
