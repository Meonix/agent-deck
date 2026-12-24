import { Stash, Maximize, Minimize, Close } from "./icons";
import { isSideCommand } from "./inputReady";
import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import type { OpenedPane, Panel, PaneRequest, PaneStatus, PaneStream, Readiness, SessionsClient, ShellActivity, ShellStream } from "../api/sessions";
import { labels } from "../labels";
import type { Activity, ChatState } from "./chatState";
import { ActivityBar } from "./ActivityBar";
import { ApprovalStrip } from "./ApprovalStrip";
import { ChatView } from "./ChatView";
import { CodeModeBlocked } from "./CodeModeBlocked";
import { Composer } from "./Composer";
import { PlanCard } from "./PlanCard";
import { QuestionCard, type QuestionKeys } from "./QuestionCard";
import { useDialog } from "./useDialog";
import { PanelCard } from "./PanelCard";
import { QuoteButton } from "./QuoteButton";
import { ICON } from "./icon";
import { mayTakeFocus } from "./paneFocus";
import { ShellArea, ShellFailure } from "./PaneShell";
import { hasHistory, hasSession, type MaximizedBadge, needsUser, shownState } from "./statusHighlight";
import { type Mark, RoundMark, tone } from "./statusTone";
import { type Stopped, StoppedCard } from "./StoppedCard";
import { registerDropTarget } from "./dropTargets";
import { useComposer } from "./useComposer";
import { QuickPromptRow } from "./QuickPromptRow";
import { useQuickPrompts } from "./useQuickPrompts";
import { promptHistory } from "./composerLogic";
import { ViewLayer } from "./ViewLayer";
import { type PaneView, ViewSwitch } from "./ViewSwitch";

const ICON_BTN_BASE =
  "inline-flex size-7 shrink-0 items-center justify-center rounded-md hover:bg-muted hover:text-foreground transition-colors";
const ICON_BTN = `${ICON_BTN_BASE} text-muted-foreground`;
// Below this header width the View Switch drops the running shell command, so its second line fits a pane at the grid's minimum.
const COMPACT_HEADER_PX = 360;
// Below this pane width the View Switch takes a second header line, so the title is never squeezed out (SRS-FR-030).
const TWO_LINE_HEADER_PX = 560;

/** Only the bucket is state, so a drag that keeps the pane in one bucket re-renders nothing. */
type HeaderLayout = "one-line" | "two-lines" | "compact";

function headerLayout(width: number): HeaderLayout {
  // A width of 0 means not laid out yet, not narrow.
  if (width <= 0 || width >= TWO_LINE_HEADER_PX) return "one-line";
  return width < COMPACT_HEADER_PX ? "compact" : "two-lines";
}

export type TerminalSize = { cols: number; rows: number };

/** One terminal row; `dim[i]` is the dim flag of `text[i]`. Trailing whitespace is trimmed. */
export type ScreenLine = { text: string; dim: boolean[] };

export interface TerminalAdapter {
  open(container: HTMLElement): void;
  write(bytes: Uint8Array): void;
  /** Typed and composed (IME) text. Returns a function that removes the listener. */
  onData(cb: (data: string) => void): () => void;
  /** Input that is not text, such as some mouse reports. Returns a function that removes the listener. */
  onBinary(cb: (data: string) => void): () => void;
  focus(): void;
  fit(): TerminalSize;
  /**
   * The rows of the live screen, wherever the user has scrolled; with `above`, up to that many scrollback rows
   * right over it come first (a panel taller than the pane starts there).
   */
  screen(above?: number): ScreenLine[];
  bracketedPaste(): boolean;
  /** The width of the screen in cells. */
  cols(): number;
  /** Called once written output has reached the screen. Returns a function that removes the listener. */
  onScreenChange(cb: () => void): () => void;
  dispose(): void;
}

export type TerminalAdapterFactory = () => TerminalAdapter;

// The adapter and stream belong to the entry, not to a mount: output keeps
// flowing into the terminal even while React remounts the pane.
export type PaneEntry = {
  pane: OpenedPane;
  workspaceId: string;
  workspaceName: string;
  openedAt: number;
  adapter: TerminalAdapter | null;
  stream: PaneStream;
  openedSize: TerminalSize;
  /** Null while its Claude Code runs. */
  stopped: Stopped | null;
  status: PaneStatus;
  /** Whether the Composer may send, as the backend reads the session (SRS-FR-203). */
  input: Readiness;
  chat: ChatState;
  activity: Activity | null;
  /** The hook request the session waits on (SRS-FR-163). */
  request: PaneRequest | null;
  /** The command panel on the session's screen (SRS-FR-221). */
  panel: Panel | null;
  /** Claude Code's prompt suggestion in its empty box (SRS-FR-210). */
  suggestion: string | null;
  /** The session name; Claude Code's own title never replaces it (RULE-01). */
  name: string;
  /** The wait for a first status is over; set once, never cleared. */
  graceOver: boolean;
  shell: ShellEntry | null;
  /** The last attempt to open the shell failed; cleared when the user dismisses it or a shell opens. */
  shellFailed: boolean;
  /** Resumed, or a prompt was sent: the session has a history to resume. */
  prompted: boolean;
  /** Per pane and never saved: every pane opens in Chat (SRS-FR-147). */
  view: PaneView;
  /** Where the pane goes back to when its shell exits (SRS-FR-061). */
  returnView: PaneView;
  /** Prompts sent from this pane's Composer, oldest first (SRS-FR-158). Never saved. */
  sentPrompts: string[];
};

// Like the session's, the shell's adapter outlives a hide: output keeps flowing into it (SRS-FR-057).
export type ShellEntry = {
  adapter: TerminalAdapter;
  stream: ShellStream;
  /** Last answer of the activity poll; null until the first one. */
  activity: ShellActivity | null;
};

type Props = {
  entry: PaneEntry;
  client: SessionsClient;
  focused: boolean;
  maximized: boolean;
  textSize: number;
  /** Other sessions that need the user, shown while this pane is maximized (SRS-FR-044). */
  othersBadge: MaximizedBadge | null;
  onBadge(target: string): void;
  onFocus(paneId: string): void;
  onMaximize(paneId: string): void;
  onRestore(): void;
  /** False while the session has nothing on disk to reopen (SRS-FR-103). */
  canStash: boolean;
  onStash(paneId: string): void;
  onClose(paneId: string): void;
  onChooseView(paneId: string, view: PaneView): void;
  onDismissShellFailure(paneId: string): void;
  /** A prompt from the Composer reached the session and joins the pane's history. */
  onSent(paneId: string, prompt: string): void;
  onReopen(paneId: string): void;
  onDrop(paneId: string): void;
};

export function TerminalPane({
  entry,
  client,
  focused,
  maximized,
  textSize,
  othersBadge,
  onBadge,
  onFocus,
  onMaximize,
  onRestore,
  canStash,
  onStash,
  onClose,
  onChooseView,
  onDismissShellFailure,
  onSent,
  onReopen,
  onDrop,
}: Props) {
  const { pane, workspaceName, adapter, openedSize, stopped, status, input, name, graceOver, shell, shellFailed, view, chat, activity, request, panel, suggestion, sentPrompts } = entry;
  const ended = stopped !== null;
  const paneId = pane.paneId;
  const body = useRef<HTMLDivElement>(null);
  const composer = useRef<HTMLTextAreaElement>(null);
  const card = useRef<HTMLDivElement>(null);
  const questionKeys = useRef<QuestionKeys>(null);
  const endedRef = useRef(ended);
  endedRef.current = ended;
  const header = useRef<HTMLElement>(null);
  const [layout, setLayout] = useState<HeaderLayout>("one-line");
  const lastSize = useRef(openedSize);
  const lastView = useRef(view);
  const refit = useRef<(() => void) | null>(null);

  // A new pane takes the keyboard even from the sidebar it was opened from (SRS-FR-014).
  const placed = useRef(false);
  useEffect(() => {
    const container = body.current;
    if (!adapter || !container) return;
    adapter.open(container);
    lastSize.current = openedSize;
    if (!placed.current) {
      if (lastView.current === "term") adapter.focus();
      else composer.current?.focus();
    }

    // Write and resize failures mean the session is gone; the pane shows that on exit.
    const fit = () => {
      const size = adapter.fit();
      if (size.cols === lastSize.current.cols && size.rows === lastSize.current.rows) return;
      lastSize.current = size;
      if (!endedRef.current) client.resize(paneId, size.cols, size.rows).catch(() => {});
    };
    fit();
    refit.current = fit;
    const send = (data: string) => {
      if (endedRef.current) return;
      client.write(paneId, data).catch(() => {});
    };
    const stopData = adapter.onData(send);
    const stopBinary = adapter.onBinary(send);
    const observer = typeof ResizeObserver === "undefined" ? null : new ResizeObserver(fit);
    observer?.observe(container);
    return () => {
      refit.current = null;
      stopData();
      stopBinary();
      observer?.disconnect();
    };
  }, [adapter, openedSize, client, paneId]);
  useEffect(() => void (placed.current = true), []);

  useEffect(() => {
    const bar = header.current;
    if (!bar || typeof ResizeObserver === "undefined") return;
    const measure = () => setLayout(headerLayout(bar.getBoundingClientRect().width));
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(bar);
    return () => observer.disconnect();
  }, []);

  // SRS-FR-043: fit as soon as the maximized class is committed rather than waiting for the observer.
  const wasMaximized = useRef(maximized);
  useEffect(() => {
    if (wasMaximized.current === maximized) return;
    wasMaximized.current = maximized;
    refit.current?.();
  }, [maximized]);

  // SRS-FR-072: the zoom has landed when the size arrives, and the same pane holds more or fewer cells.
  const lastTextSize = useRef(textSize);
  useEffect(() => {
    if (lastTextSize.current === textSize) return;
    lastTextSize.current = textSize;
    refit.current?.();
  }, [textSize]);

  // Showing Term refits it, as it may have missed an observation while hidden, and gives it the keyboard;
  // showing Chat gives the keyboard to its Composer. After the commit, as a hidden element cannot take focus.
  useEffect(() => {
    if (lastView.current === view) return;
    lastView.current = view;
    if (view === "chat") {
      const target = composer.current ?? card.current;
      if (mayTakeFocus(target)) target?.focus();
      return;
    }
    if (view !== "term") return;
    refit.current?.();
    if (mayTakeFocus(body.current)) adapter?.focus();
  }, [adapter, view]);

  // The Stopped Card and the Composer take each other's place, and the keyboard goes along.
  const wasEnded = useRef(ended);
  useEffect(() => {
    if (wasEnded.current === ended) return;
    wasEnded.current = ended;
    const target = composer.current ?? card.current;
    if (view === "chat" && mayTakeFocus(target)) target?.focus();
  }, [ended, view]);

  const state = shownState(entry);
  // A /btw or /usage sent while the turn ran is not the prompt Esc stops (SRS-FR-188).
  const lastPrompt = useMemo(() => {
    for (let i = chat.items.length - 1; i >= 0; i--) {
      const item = chat.items[i];
      if (item.kind === "prompt" && !isSideCommand(item.text)) return item.text;
    }
    for (let i = sentPrompts.length - 1; i >= 0; i--) if (!isSideCommand(sentPrompts[i])) return sentPrompts[i];
    return null;
  }, [chat.items, sentPrompts]);
  const history = useMemo(() => promptHistory(chat.items), [chat.items]);
  const quickPrompts = useQuickPrompts(client);
  const composerState = useComposer({ paneId, conversationId: pane.sessionId, workspaceId: entry.workspaceId, adapter, state, input, client, history, onSent: (prompt) => onSent(paneId, prompt), inputRef: composer, lastPrompt });
  const dialog = useDialog({ paneId, adapter, status, ended, chat, client, request });
  const asked = dialog.request?.kind === "question" ? dialog.request : null;
  const loadImage = useCallback((toolUseId: string, index: number) => client.chatImage(paneId, toolUseId, index), [client, paneId]);

  // attachPaths is a new function each render; the registration reads the latest through a ref.
  const attachRef = useRef(composerState.attachPaths);
  attachRef.current = composerState.attachPaths;
  const chooseViewRef = useRef(onChooseView);
  chooseViewRef.current = onChooseView;
  useEffect(
    () =>
      registerDropTarget(paneId, (paths) => {
        // The Composer sits in the Chat layer, inert while hidden; the switch is queued before any copy settles.
        chooseViewRef.current(paneId, "chat");
        attachRef.current(paths);
      }),
    [paneId, client],
  );

  // An answered strip or card goes away with the keyboard in it; the keyboard then goes back to the Composer.
  const shownDialog = dialog.request ? dialog.request.kind : dialog.strip ? "strip" : dialog.question ? "question" : dialog.plan ? "plan" : null;
  const focusInDialog = useRef(false);
  const lastDialog = useRef(shownDialog);
  useEffect(() => {
    if (lastDialog.current === shownDialog) return;
    lastDialog.current = shownDialog;
    if (!focusInDialog.current) return;
    focusInDialog.current = false;
    const active = document.activeElement;
    if (!active || active === document.body) composer.current?.focus();
  }, [shownDialog]);

  const neverStarted = !hasSession(entry);
  const unknown = !status.tracked && !ended;
  const badge = neverStarted ? labels.notStarted : unknown && graceOver ? labels.statusUnavailable : null;
  const mark: Mark =
    badge === labels.statusUnavailable
      ? { kind: "unavailable" }
      : neverStarted || unknown
        ? { kind: "history" }
        : { kind: "state", state };
  const attention = !neverStarted && needsUser(state);
  const frame = !attention ? "" : state === "Error" ? "pane-err" : "pane-app";
  const dim = focused || maximized || attention ? "" : "opacity-pane-dim";
  const outline = focused ? "pane-focus" : "";
  const compact = layout === "compact";
  const twoLines = layout !== "one-line";
  const toggleMaximized = () => (maximized ? onRestore() : onMaximize(paneId));
  const headerPressed = useRef(false);

  return (
    <section
      data-pane={paneId}
      aria-label={`${workspaceName} · ${labels.title(name)}`}
      onFocus={() => onFocus(paneId)}
      className={`pane-frame ${frame} ${outline} ${dim} relative flex flex-col min-h-0 min-w-0 rounded-card bg-surface overflow-hidden transition-opacity`}
    >
      <header
        ref={header}
        data-drag-handle
        // dblclick lands on whatever is under the second press, which the first click may have moved there,
        // so both presses must hit this header outside its buttons (SRS-FR-066).
        onMouseDown={(e) => {
          if (e.detail === 1) headerPressed.current = !onButton(e.target);
        }}
        onMouseLeave={() => (headerPressed.current = false)}
        onDoubleClick={(e) => {
          if (headerPressed.current && !onButton(e.target)) toggleMaximized();
        }}
        className="bar flex shrink-0 flex-col font-sans select-none"
      >
        {/* One element tree at every width: the View Switch wraps to the second line by CSS alone, so it keeps
            its focus and its place in the tab order. One line never wraps, so the chips truncate instead. */}
        <div className={`flex ${twoLines ? "flex-wrap" : ""} items-center gap-x-1 pl-3 pr-2 text-[11px] whitespace-nowrap`}>
          <RoundMark mark={mark} />
          {/* Basis 0: the title takes only the room the controls leave, so it gives way first. */}
          <span className="mx-1 flex-1 basis-0 min-w-0 truncate text-[13px] leading-12 font-medium text-foreground">
            <span className="font-normal text-muted-foreground">{workspaceName} ·</span> {labels.title(name)}
          </span>
            {othersBadge && (
              <button
                aria-label={labels.othersBadge(othersBadge.count)}
                onClick={() => onBadge(othersBadge.paneId)}
                className={`inline-flex h-7 shrink-0 items-center gap-1.5 rounded-full pl-2 pr-3 font-medium ${othersBadge.state === "Error" ? "chip-err" : "chip-app"}`}
              >
                <RoundMark mark={{ kind: "state", state: othersBadge.state }} small />
                {labels.othersBadgeText(othersBadge.count)}
              </button>
            )}
            {badge ? (
              <span className="chip chip-idle min-w-0 shrink-[10] truncate">{badge}</span>
            ) : (
              <span className={`min-w-0 shrink-[10] truncate ${tone[state].pill}`}>{labels.state[state]}</span>
            )}
            <ViewSwitch
              view={view}
              shellCommand={shell && view !== "shell" && shell.activity?.busy ? shell.activity.command : null}
              compact={compact}
              className={twoLines ? "order-2 mb-2" : ""}
              onChoose={(v) => onChooseView(paneId, v)}
            />
          <span className="flex shrink-0 items-center gap-1">
            <button
              aria-label={labels.stashSession}
              title={labels.stashSession}
              disabled={!canStash}
              onClick={() => onStash(paneId)}
              className={`${ICON_BTN} disabled:opacity-40 disabled:hover:bg-transparent`}
            >
              <Stash {...ICON} />
            </button>
            <button
              aria-label={maximized ? labels.restorePane : labels.maximizePane}
              title={maximized ? labels.restorePane : labels.maximizePane}
              onClick={toggleMaximized}
              className={ICON_BTN}
            >
              {maximized ? <Minimize {...ICON} /> : <Maximize {...ICON} />}
            </button>
            <button
              aria-label={labels.closePane}
              title={labels.closePane}
              onClick={() => onClose(paneId)}
              className={ICON_BTN}
            >
              <Close {...ICON} />
            </button>
          </span>
          <span data-header-break aria-hidden="true" className={`basis-full ${twoLines ? "order-1" : "hidden"}`} />
        </div>
      </header>
      {/* Every view stays laid out while hidden, so each terminal keeps its size and output (SRS-FR-148),
          and Chat its scroll and open cards. */}
      <div className="relative flex-1 min-h-0 min-w-0">
        <ViewLayer view="chat" shown={view === "chat"} className="flex flex-col bg-surface">
          {stopped ? (
            stopped.obstacle?.kind === "code_mode_off" ? (
              <div ref={card} data-stopped={paneId} tabIndex={-1} className="flex-1 min-h-0 overflow-y-auto p-4 outline-none">
                <CodeModeBlocked />
              </div>
            ) : (
              <StoppedCard
                paneId={paneId}
                name={labels.title(name)}
                stopped={stopped}
                hasHistory={hasHistory(entry)}
                focusRef={card}
                onReopen={() => onReopen(paneId)}
                onDrop={() => onDrop(paneId)}
              />
            )
          ) : (
            <>
              <ChatView
                chat={chat}
                started={pane.started}
                loadImage={loadImage}
                onStep={composerState.onStep}
                stepsOpen={status.state !== "Running" && status.state !== "Needs Approval" && shownDialog === null}
              />
              <ActivityBar state={status.state} activity={activity} />
              {/* Only one dialog is on screen, so at most one of these shows. Removing the focused strip blurs
                  with no relatedTarget, so only a move to another element clears the flag. */}
              <div
                className="contents"
                onFocus={() => (focusInDialog.current = true)}
                onBlur={(e) => {
                  if (e.relatedTarget && !e.currentTarget.contains(e.relatedTarget)) focusInDialog.current = false;
                }}
              >
                {dialog.request?.kind === "permission" && (
                  <ApprovalStrip
                    strip={{ n: dialog.request.n, tool: dialog.request.tool, detail: dialog.request.detail }}
                    busy={dialog.busy}
                    onAllow={() => void dialog.send({ decision: "allow" })}
                    onDeny={() => void dialog.send({ decision: "deny" })}
                  />
                )}
                {dialog.strip && (
                  <ApprovalStrip
                    strip={dialog.strip}
                    onAllow={() => dialog.answer({ kind: "allow" })}
                    onDeny={() => dialog.answer({ kind: "deny" })}
                  />
                )}
                {/* Keyed by the question, so a choice made for one question is not carried to the next. */}
                {dialog.question && (
                  <QuestionCard key={dialog.question.question} n={null} questions={[dialog.question]} onSend={([text]) => dialog.answerQuestion(text)} keysRef={questionKeys} />
                )}
                {asked && (
                  <QuestionCard
                    key={asked.n}
                    n={asked.n}
                    questions={asked.questions}
                    busy={dialog.busy}
                    onSend={(texts) => void dialog.send({ answers: Object.fromEntries(asked.questions.map((q, i) => [q.question, texts[i]])) })}
                    onSkip={() => void dialog.send({ skip: true })}
                    keysRef={questionKeys}
                  />
                )}
                {dialog.plan && (
                  <PlanCard
                    plan={dialog.plan.text}
                    offerAuto={false}
                    onAnswer={(a) => dialog.answer(a.plan === "feedback" ? { kind: "keepPlanning", feedback: a.message } : { kind: "approvePlan" })}
                  />
                )}
                {dialog.request?.kind === "plan" && (
                  <PlanCard key={dialog.request.n} plan={dialog.request.plan} busy={dialog.busy} onAnswer={(a) => void dialog.send(a)} />
                )}
              </div>
              {panel && <PanelCard panel={panel} paneId={paneId} client={client} />}
              <QuoteButton onQuote={composerState.onQuote} />
              <QuickPromptRow prompts={quickPrompts ?? []} onPick={composerState.onStep} />
              <Composer
                paneId={paneId}
                inputRef={composer}
                suggestion={suggestion}
                textSize={textSize}
                onEnterQuestion={dialog.question || asked ? () => questionKeys.current?.enter() : undefined}
                context={activity?.context ?? null}
                {...composerState}
              />
            </>
          )}
        </ViewLayer>
        <ViewLayer view="term" shown={view === "term"} className="flex flex-col">
          {stopped?.obstacle?.kind === "code_mode_off" ? (
            <div className="flex-1 m-3 mt-0">
              <CodeModeBlocked />
            </div>
          ) : !neverStarted ? (
            // FitAddon sizes from the parent of the terminal and ignores that parent's padding,
            // so the padding sits on a wrapper and xterm gets an unpadded container.
            <div className="flex-1 min-h-0 min-w-0 flex m-3 mt-0 rounded-xl bg-term p-2">
              <div ref={body} data-pane-body={paneId} className="flex-1 min-h-0 min-w-0" />
            </div>
          ) : (
            <div className="flex-1 m-3 mt-0 rounded-xl bg-term p-3 font-mono text-xs leading-5 text-foreground">
              <div>{labels.startFailed}</div>
              <div className="mt-5">{labels.startFailedHint}</div>
            </div>
          )}
        </ViewLayer>
        {shell && (
          <ShellArea paneId={paneId} shell={shell} client={client} shown={view === "shell"} maximized={maximized} textSize={textSize} />
        )}
      </div>
      {shellFailed && <ShellFailure onDismiss={() => onDismissShellFailure(paneId)} />}
    </section>
  );
}

function onButton(target: EventTarget) {
  return target instanceof Element && target.closest("button") !== null;
}
