import { vi } from "vitest";
import { type AnswerOutcome, type BookEntry, type CacheCleared, type CacheTotal, type ChatImage, HOME_SHELL_ID, type Panel, type PanelOutcome, type RememberedPane, type OpenedPane, type PaneRequest, type PaneStatus, type PaneStream, type MachineReading, type Readiness, type SessionsClient, type UsageEvent, type UsageView } from "../api/sessions";
import type { Activity, ChatMessage } from "../components/chatState";
import type { ScreenLine } from "../components/TerminalPane";
import type { TerminalAdapter, TerminalSize } from "../components/TerminalPane";

export type FakeAdapter = TerminalAdapter & {
  size: TerminalSize;
  written: string[];
  container: HTMLElement | null;
  type(data: string): void;
  sendBinary(data: string): void;
  inputWired(): boolean;
  /** Puts `lines` on the screen and fires the screen change, as written output would. */
  showScreen(lines: ScreenLine[]): void;
};

export function fakeAdapter(size: TerminalSize = { cols: 80, rows: 24 }): FakeAdapter {
  let dataCb: ((data: string) => void) | null = null;
  let binaryCb: ((data: string) => void) | null = null;
  const screenCbs = new Set<() => void>();
  const adapter: FakeAdapter = {
    size,
    written: [],
    container: null,
    open: vi.fn((container: HTMLElement) => {
      adapter.container = container;
      // Stands in for xterm's helper textarea, so focus() moves real DOM focus like xterm does.
      const input = document.createElement("textarea");
      input.setAttribute("aria-hidden", "true");
      container.appendChild(input);
    }),
    write: vi.fn((bytes: Uint8Array) => {
      adapter.written.push(new TextDecoder().decode(bytes));
    }),
    onData: vi.fn((cb: (data: string) => void) => {
      dataCb = cb;
      return () => {
        if (dataCb === cb) dataCb = null;
      };
    }),
    onBinary: vi.fn((cb: (data: string) => void) => {
      binaryCb = cb;
      return () => {
        if (binaryCb === cb) binaryCb = null;
      };
    }),
    // jsdom ignores `inert`; a browser does not focus inside it.
    focus: vi.fn(() => {
      if (adapter.container?.closest("[inert]")) return;
      adapter.container?.querySelector("textarea")?.focus();
    }),
    fit: vi.fn(() => ({ ...adapter.size })),
    screen: vi.fn((): ScreenLine[] => []),
    onScreenChange: vi.fn((cb: () => void) => {
      screenCbs.add(cb);
      return () => void screenCbs.delete(cb);
    }),
    bracketedPaste: vi.fn(() => true),
    cols: vi.fn(() => adapter.size.cols),
    dispose: vi.fn(),
    type: (data) => dataCb?.(data),
    sendBinary: (data) => binaryCb?.(data),
    inputWired: () => dataCb !== null,
    showScreen: (lines) => {
      vi.mocked(adapter.screen).mockReturnValue(lines);
      screenCbs.forEach((cb) => cb());
    },
  };
  return adapter;
}

export type FakeStream = PaneStream & {
  emit(text: string): void;
  exit(code: number | null): void;
  status(status: Partial<PaneStatus> & { state: PaneStatus["state"] }): void;
  session(id: string): void;
  chat(message: ChatMessage): void;
  activity(activity: Activity): void;
  input(readiness: Readiness): void;
  request(request: PaneRequest | null): void;
  panel(panel: Panel | null): void;
  suggestion(text: string | null): void;
};

export function fakeStream(): FakeStream {
  let outputCb: ((bytes: Uint8Array) => void) | null = null;
  let exitCb: ((code: number | null) => void) | null = null;
  let statusCb: ((status: PaneStatus) => void) | null = null;
  let sessionCb: ((id: string) => void) | null = null;
  let chatCb: ((message: ChatMessage) => void) | null = null;
  let activityCb: ((activity: Activity) => void) | null = null;
  let inputCb: ((readiness: Readiness) => void) | null = null;
  let requestCb: ((request: PaneRequest | null) => void) | null = null;
  let panelCb: ((panel: Panel | null) => void) | null = null;
  let suggestionCb: ((text: string | null) => void) | null = null;
  return {
    onOutput: (cb) => void (outputCb = cb),
    onExit: (cb) => void (exitCb = cb),
    onStatus: (cb) => void (statusCb = cb),
    onSession: (cb) => void (sessionCb = cb),
    onChat: (cb) => void (chatCb = cb),
    onActivity: (cb) => void (activityCb = cb),
    onInput: (cb) => void (inputCb = cb),
    onRequest: (cb) => void (requestCb = cb),
    onPanel: (cb) => void (panelCb = cb),
    onSuggestion: (cb) => void (suggestionCb = cb),
    dispose: vi.fn(() => {
      suggestionCb = null;
      inputCb = null;
      requestCb = null;
      panelCb = null;
      sessionCb = null;
      outputCb = null;
      exitCb = null;
      statusCb = null;
      chatCb = null;
      activityCb = null;
    }),
    emit: (text) => outputCb?.(new TextEncoder().encode(text)),
    exit: (code) => exitCb?.(code),
    session: (id) => sessionCb?.(id),
    chat: (message) => chatCb?.(message),
    activity: (activity) => activityCb?.(activity),
    input: (readiness) => inputCb?.(readiness),
    request: (request) => requestCb?.(request),
    panel: (panel) => panelCb?.(panel),
    suggestion: (text) => suggestionCb?.(text),
    status: (status) => statusCb?.({ since: Date.now(), reason: null, tracked: true, ...status }),
  };
}

export type FakeSessions = SessionsClient & {
  opened: { pane: OpenedPane; stream: FakeStream }[];
  shells: { paneId: string; stream: FakeStream }[];
  /** The Session Book, kept as the backend keeps it; hand it to the next fake for a relaunch. */
  book: BookEntry[];
  /** The Code Mode setting; off, the backend resumes no session of these tests. */
  codeMode: boolean;
  /** The name a test types for the next new session. */
  nextName(): string;
  /** Sends a usage event as the backend's board does. */
  emitUsage(event: UsageEvent): void;
};

type FakeOptions = {
  started?: boolean;
  /** The names typed for new sessions, in the order they open; the last one repeats. */
  names?: string[] | ((n: number) => string);
  book?: BookEntry[];
  codeMode?: boolean;
};

export function bookEntry(id: string, over: Partial<BookEntry> = {}): BookEntry {
  return { id, name: `Saved ${id}`, workspace: "a", conversation: `c-${id}`, prompted: true, exitedAt: null, ...over };
}

export function fakeSessions(over: Partial<SessionsClient> & FakeOptions = {}) {
  const staged = new Map<string, { name: string; size: number }>();
  const { started = true, names = ["Fix login"], book = [], codeMode = true, ...methods } = over;
  let next = book.length;
  const usageListeners = new Set<(event: UsageEvent) => void>();
  /** A stream whose exits, prompts and session changes reach the book, as they do in the backend. */
  const run = (pane: OpenedPane) => {
    const stream = fakeStream();
    const entry = () => client.book.find((e) => e.id === pane.paneId);
    const inBook = (change: Partial<BookEntry>) => void Object.assign(entry() ?? {}, change);
    const { exit, status, session } = stream;
    stream.exit = (code) => {
      if (code !== 0) inBook({ exitedAt: Date.now() });
      exit(code);
    };
    stream.status = (s) => {
      if (s.state === "Running") inBook({ prompted: true });
      status(s);
    };
    stream.session = (id) => {
      inBook({ conversation: id, prompted: false });
      session(id);
    };
    client.opened.push({ pane, stream });
    return { pane, stream };
  };
  const client: FakeSessions = {
    opened: [],
    shells: [],
    book: [...book],
    codeMode,
    nextName: () => {
      const n = client.opened.length;
      return typeof names === "function" ? names(n + 1) : names[Math.min(n, names.length - 1)];
    },
    open: vi.fn(async (workspaceId: string, name: string, _cols: number, _rows: number, resumeSessionId?: string) => {
      next += 1;
      const kept = [...name].slice(0, 60).join("");
      const prompted = resumeSessionId !== undefined;
      const refused = prompted && !client.codeMode ? "code_mode_off" : null;
      const pane: OpenedPane = { paneId: `p${next}`, sessionId: resumeSessionId ?? `s${next}`, started: started && !refused, name: kept, refused };
      if (started) client.book.push({ id: pane.paneId, name: kept, workspace: workspaceId, conversation: pane.sessionId, prompted, exitedAt: null });
      return run(pane);
    }),
    sessionBook: vi.fn(async () => (client.book = client.book.filter((e) => e.prompted)).map((e) => ({ ...e }))),
    importSessions: vi.fn(async (panes: RememberedPane[]) =>
      panes.map(({ workspaceId, sessionId, title }) => {
        const id = `b-${sessionId}`;
        client.book.push(bookEntry(id, { name: title, workspace: workspaceId, conversation: sessionId }));
        return id;
      }),
    ),
    holdPane: vi.fn(async () => null),
    reopenPane: vi.fn(async (paneId: string) => {
      const entry = client.book.find((e) => e.id === paneId);
      if (!entry) throw "not_found";
      if (!client.codeMode) throw "code_mode_off";
      entry.exitedAt = null;
      return run({ paneId, sessionId: entry.conversation, started: true, name: entry.name, refused: null });
    }),
    write: vi.fn(async () => {}),
    sendPrompt: vi.fn(async () => {}),
    interrupt: vi.fn(async (): Promise<string | null> => null),
    resize: vi.fn(async () => {}),
    close: vi.fn(async (paneId: string) => void (client.book = client.book.filter((e) => e.id !== paneId))),
    listCommands: vi.fn(async () => []),
    listFiles: vi.fn(async () => ({ folder: "", entries: [] })),
    beginPromptFile: vi.fn(async (id: string, name: string) => void staged.set(id, { name, size: 0 })),
    appendPromptFile: vi.fn(async (id: string, bytes: Uint8Array) => {
      const file = staged.get(id)!;
      file.size += bytes.length;
      return file.size;
    }),
    finishPromptFile: vi.fn(async (id: string) => {
      const { name, size } = staged.get(id)!;
      return { path: `/prompt-files/1-0/${name}`, name, size };
    }),
    copyPromptFile: vi.fn(async (_id: string, path: string, _paneId: string, onProgress: (done: number, total: number) => void) => {
      const name = path.split(/[/\\]/).pop() ?? "file";
      onProgress(1, 1);
      return { path: `/prompt-files/1-0/${name}`, name, size: 1 };
    }),
    cancelPromptFile: vi.fn(async () => {}),
    pickFiles: vi.fn(async (): Promise<string[]> => []),
    cacheScan: vi.fn(async (): Promise<CacheTotal[]> => []),
    cacheClear: vi.fn(async (): Promise<CacheCleared[]> => []),
    getSettings: vi.fn(async () => ({ version: 1, permissionMode: "auto" as const, codeMode: true, codeModeSessions: [], quickPrompts: [] as string[] })),
    setPermissionMode: vi.fn(async () => {}),
    setCodeMode: vi.fn(async () => {}),
    setQuickPrompts: vi.fn(async () => {}),
    claudeVersionInfo: vi.fn(async () => ({ installed: "2.1.332", installedError: null, tested: "2.1.332", pinned: true })),
    listProfiles: vi.fn(async () => ({ active: "default", profiles: [{ id: "default", ready: true }] })),
    addProfile: vi.fn(async () => ({ id: "p2", loginCommand: "login p2" })),
    chooseProfile: vi.fn(async () => {}),
    profileLoginCommand: vi.fn(async (id: string) => `login ${id}`),
    usage: vi.fn(async (): Promise<UsageView> => ({ fiveHour: null, week: null })),
    machineReading: vi.fn(async (): Promise<MachineReading> => ({ host: null, drive: null, cpu: { percent: null, tempC: null, hot: false }, memory: null, disk: null, ssdTempC: null })),
    onUsage: vi.fn(async (listener: (event: UsageEvent) => void) => {
      usageListeners.add(listener);
      return () => void usageListeners.delete(listener);
    }),
    emitUsage: (event: UsageEvent) => usageListeners.forEach((listener) => listener(event)),
    list: vi.fn(async () => ({ sessions: [], unreadable: 0 })),
    deleteSession: vi.fn(async () => {}),
    openShell: vi.fn(async (paneId: string) => {
      const stream = fakeStream();
      client.shells.push({ paneId, stream });
      return { stream };
    }),
    openHomeShell: vi.fn(async () => {
      const stream = fakeStream();
      client.shells.push({ paneId: HOME_SHELL_ID, stream });
      return { stream };
    }),
    shellWrite: vi.fn(async () => {}),
    shellResize: vi.fn(async () => {}),
    shellActivity: vi.fn(async () => ({ busy: false, command: null })),
    chatImage: vi.fn(async (): Promise<ChatImage> => ({ ok: false, reason: "not_found" })),
    answerRequest: vi.fn(async (): Promise<AnswerOutcome> => "ok"),
    pressPanel: vi.fn(async (): Promise<PanelOutcome> => "taken"),
    ...methods,
  };
  return client;
}
