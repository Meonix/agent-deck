import { Channel, invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { open } from "@tauri-apps/plugin-dialog";
import type { Activity, ActivityAgent, ChatMessage } from "../components/chatState";

export type OpenedPane = {
  paneId: string;
  sessionId: string;
  started: boolean;
  /** The session name, as the Session Book keeps it. */
  name: string;
  /** Why the session got its pane without being started. */
  refused: "code_mode_off" | null;
};

/** A session of the Session Book; its `id` is also the id of its pane, at every launch (SRS-FR-193). */
export type BookEntry = {
  id: string;
  name: string;
  workspace: string;
  conversation: string;
  prompted: boolean;
  /** When its process exited abnormally; null while it has not. */
  exitedAt: number | null;
};
/** A pane remembered by a version that had no Session Book. */
export type RememberedPane = { workspaceId: string; sessionId: string; title: string };

const STATES = ["Ready", "Running", "Needs Approval", "Background", "Done", "Error", "Interrupted", "Ended"] as const;

export type SessionState = (typeof STATES)[number];

export type PaneStatus = {
  state: SessionState;
  since: number;
  reason: string | null;
  tracked: boolean;
};

/** Why the backend refused a prompt or an interrupt, as Rust's `Refusal` serialises it. */
export type RefusalCode =
  | "empty"
  | "too_long"
  | "control_character"
  | "approval"
  | "running"
  | "interrupting"
  | "unrecognized"
  | "ended"
  | "busy"
  | "not_running";

type LockReason = Extract<RefusalCode, "approval" | "unrecognized" | "ended">;

/** Whether the Composer may send, as the backend reads the session (RULE-12, SRS-FR-203). */
export type Readiness =
  | { ready: true }
  | { ready: false; reason: LockReason }
  /** sideCommands: Claude Code's box is empty, so /btw and /usage may still go (SRS-FR-188). */
  | { ready: false; reason: "running"; sideCommands: boolean };

export type CommandSource =
  | "builtin"
  | "user-skill"
  | "user-command"
  | "workspace-skill"
  | "workspace-command"
  | "plugin";
export type CommandItem = { name: string; description: string; source: CommandSource };
export type FileEntry = { path: string; dir: boolean };
export type FileList = { folder: string; entries: FileEntry[] };
export type SavedFile = { path: string; name: string; size: number };
export type SessionRow = { id: string; title: string; lastActivity: number };
export type SessionListing = { sessions: SessionRow[]; unreadable: number };

/** One image of a tool result as a data URL; "too_large" over 10 MB, "not_found" when the transcript no longer holds it. */
export type ChatImage = { ok: true; url: string } | { ok: false; reason: "too_large" | "not_found" | "failed" };

export type PermissionMode = "default" | "acceptEdits" | "auto";
export type Settings = { version: number; permissionMode: PermissionMode; codeMode: boolean; codeModeSessions: string[]; quickPrompts: string[] };
/** The version the sessions run, or why it could not be read, and the tested one (SRS-FR-178). */
export type VersionInfo = {
  installed: string | null;
  installedError: string | null;
  tested: string;
  /** Whether `installed` is the tested version; decided by the backend. */
  pinned: boolean;
};

/** A question of an AskUserQuestion request, as Claude Code asks it. */
export type RequestQuestion = {
  question: string;
  header: string;
  multiSelect: boolean;
  options: { label: string; description: string }[];
};

/** The request a session waits on through its held `PermissionRequest` hook (SRS-FR-163, RULE-13). */
export type PaneRequest =
  | { n: number; kind: "permission"; tool: string; detail: string | null }
  | { n: number; kind: "question"; tool: string; detail: string | null; questions: RequestQuestion[] }
  | { n: number; kind: "plan"; tool: string; detail: string | null; plan: string };

/** `answers`: each question's text to its answer, several choices joined with ", ". */
export type RequestAnswer =
  | { decision: "allow" | "deny" }
  | { answers: Record<string, string> }
  | { skip: true }
  | { plan: "auto" | "manual" }
  | { plan: "feedback"; message: string };

/** "request_changed": the number is not the waiting request, or the answer does not fit its kind (SRS-FR-165). */
export type AnswerOutcome = "ok" | "request_changed" | "bad_answer" | "not_found" | "failed";

export const PANEL_KEYS = ["up", "down", "left", "right", "space", "enter", "close"] as const;
export type PanelKey = (typeof PANEL_KEYS)[number];
/** The command panel Claude Code draws over its input bar, and the keys it takes in PANEL_KEYS order (SRS-FR-221). */
export type Panel = { text: string; keys: PanelKey[] };
/** "changed": another panel than the one seen, or a dialog may be open; "gone": no panel shows. */
export type PanelOutcome = "taken" | "changed" | "gone" | "failed";

export interface PaneStream {
  onOutput(cb: (bytes: Uint8Array) => void): void;
  onExit(cb: (code: number | null) => void): void;
  onStatus(cb: (status: PaneStatus) => void): void;
  /** The session Claude Code moved the pane to, as after `/clear`. */
  onSession(cb: (sessionId: string) => void): void;
  onChat(cb: (message: ChatMessage) => void): void;
  onActivity(cb: (activity: Activity) => void): void;
  /** Whether the Composer may send, each time the backend's reading changes. */
  onInput(cb: (readiness: Readiness) => void): void;
  /** The waiting hook request, null once none waits. */
  onRequest(cb: (request: PaneRequest | null) => void): void;
  /** The command panel on screen, null once none shows. */
  onPanel(cb: (panel: Panel | null) => void): void;
  /** Claude Code's prompt suggestion in its empty box, null once none shows (SRS-FR-210). */
  onSuggestion(cb: (text: string | null) => void): void;
  dispose(): void;
}

/** A shell sends output and its exit, never a status, a session, a chat or an activity. */
export type ShellStream = Omit<PaneStream, "onStatus" | "onSession" | "onChat" | "onActivity" | "onInput" | "onRequest" | "onPanel" | "onSuggestion">;

/** `default` is ~/.claude; an added profile is `p<n>` under ~/.claude-profiles. */
export const DEFAULT_PROFILE = "default";
export type Profile = { id: string; ready: boolean };
export type ProfileListing = { active: string; profiles: Profile[] };
/** `loginCommand`: null when Claude Code was not found, so there is nothing to run. */
export type AddedProfile = { id: string; loginCommand: string | null };

/** `resetsAt` is in Unix seconds; `warn`: the row takes the warning colour (SRS-FR-244). */
export type Usage = { percent: number; resetsAt: number; warn: boolean };
/** The active profile's limits; null where no report came since launch or the reset time passed (SRS-FR-241, SRS-FR-242). */
export type UsageView = { fiveHour: Usage | null; week: Usage | null };
export type UsageWindow = "five_hour" | "week";
export type UsageWarning = { window: UsageWindow; percent: number; resetsAt: number };
/** `warnings`: the windows warned now, once each (SRS-FR-243). */
export type UsageEvent = { view: UsageView; warnings: UsageWarning[] };
/** Matches `USAGE_EVENT` in src-tauri/src/usage_commands.rs. */
const USAGE_EVENT = "usage";

/** The Home Terminal's shell id; pane ids are UUIDs, so it never names a pane (design D1). */
export const HOME_SHELL_ID = "home";

/** `command`: what the shell runs in its foreground; null while busy means the name could not be read. */
export type ShellActivity = { busy: boolean; command: string | null };

/** A Dọn bộ nhớ group; "trash" only on macOS (SRS-FR-233). */
export type CacheGroup = "trash" | "prompt_files" | "claude_tmp" | "shell_snapshots" | "todos" | "file_history";
export type CacheTotal = { group: CacheGroup; items: number; bytes: number };
/** `failed` counts the entries that could not be deleted. */
export type CacheCleared = CacheTotal & { failed: number };

/** Used and total in bytes; `warn`: the row takes the warning colour from 90% (SRS-FR-252). */
export type MachineShare = { usedBytes: number; totalBytes: number; warn: boolean };
/**
 * The "Máy này" card's numbers; null where the value is not given or needs administrator rights (SRS-FR-251).
 * `cpu.percent` is null on the first reading; `drive` is the Windows system drive letter, null on macOS.
 */
export type MachineReading = {
  host: string | null;
  drive: string | null;
  cpu: { percent: number | null; tempC: number | null; hot: boolean };
  memory: MachineShare | null;
  disk: MachineShare | null;
  ssdTempC: number | null;
};

export interface SessionsClient {
  /**
   * Passing `resumeSessionId` continues that session; rejects with "already_open" while a pane runs it,
   * and with "session_limit" when the Session Book is full.
   */
  open(
    workspaceId: string,
    name: string,
    cols: number,
    rows: number,
    resumeSessionId?: string,
  ): Promise<{ pane: OpenedPane; stream: PaneStream }>;
  write(paneId: string, data: string): Promise<void>;
  /** Rejects with a RefusalCode. */
  sendPrompt(paneId: string, text: string): Promise<void>;
  /** The text Claude Code put back into its box, "" for an empty box, null when the box did not come back.
   *  Rejects with a RefusalCode. */
  interrupt(paneId: string): Promise<string | null>;
  resize(paneId: string, cols: number, rows: number): Promise<void>;
  close(paneId: string): Promise<void>;
  /** The sessions to show at launch. */
  sessionBook(): Promise<BookEntry[]>;
  /** Puts remembered panes in the Session Book; resolves with the id each has there, null for one that cannot be resumed. */
  importSessions(panes: RememberedPane[]): Promise<(string | null)[]>;
  /** Gives a session of the book its pane without starting it, and says what keeps it from being resumed. */
  holdPane(paneId: string): Promise<"folder_missing" | "conversation_missing" | null>;
  /**
   * Resumes the session of a pane that runs none, in that pane.
   * Rejects with "folder_missing", "conversation_missing", "code_mode_off", "start_failed" or an io message.
   */
  reopenPane(paneId: string, cols: number, rows: number): Promise<{ pane: OpenedPane; stream: PaneStream }>;
  /** Commands and skills Claude Code offers after "/", without the built-in ones; rejects with "not_found" or "folder_missing". */
  listCommands(paneId: string): Promise<CommandItem[]>;
  /** The workspace's files for "@"; rejects with "not_found" or "folder_missing". */
  listFiles(paneId: string): Promise<FileList>;
  /** Starts storing pasted bytes as a Prompt File under the window's `id`; rejects with "too_large" or an io message. */
  beginPromptFile(id: string, name: string, size: number, paneId: string): Promise<void>;
  /** Adds one step of the bytes; resolves with the bytes stored so far (SRS-FR-214). */
  appendPromptFile(id: string, bytes: Uint8Array): Promise<number>;
  finishPromptFile(id: string): Promise<SavedFile>;
  /** Copies a dropped or picked file as a Prompt File, telling its progress; rejects with "too_large", "not_a_file",
   * "not_found", "cancelled" or an io message. */
  copyPromptFile(id: string, path: string, paneId: string, onProgress: (done: number, total: number) => void): Promise<SavedFile>;
  /** Stops the attach under `id` and removes what it stored. */
  cancelPromptFile(id: string): Promise<void>;
  /** The paths picked in the system file picker, none when it was closed (SRS-FR-161). */
  pickFiles(): Promise<string[]>;
  /** What Dọn bộ nhớ would delete now, per offered group; deletes nothing (SRS-FR-179, SRS-FR-233). */
  cacheScan(): Promise<CacheTotal[]>;
  /** Deletes the chosen groups for good; rejects "clearing" while another clear runs (SRS-FR-180). */
  cacheClear(groups: CacheGroup[]): Promise<CacheCleared[]>;
  getSettings(): Promise<Settings>;
  /** Applies to sessions opened afterwards (SRS-FR-177). */
  setPermissionMode(mode: PermissionMode): Promise<void>;
  /** Applies to sessions opened afterwards (SRS-FR-181). */
  setCodeMode(on: boolean): Promise<void>;
  /** Replaces the Quick Prompts; rejects "invalid" past 20 or for a blank one (SRS-FR-208). */
  setQuickPrompts(prompts: string[]): Promise<void>;
  claudeVersionInfo(): Promise<VersionInfo>;
  /** Mặc định and every added profile; probes the ones not ready yet, so it can take seconds (SRS-FR-234). */
  listProfiles(): Promise<ProfileListing>;
  /** Makes the next profile's folder; rejects with "save_failed:<reason>" (SRS-FR-235). */
  addProfile(): Promise<AddedProfile>;
  /** Rejects with "profile_not_ready", "profile_not_found" or "save_failed:<reason>" (SRS-FR-237). */
  chooseProfile(id: string): Promise<void>;
  /** The Home Terminal line that logs in on `id`; rejects with "claude_missing" or "profile_not_found". */
  profileLoginCommand(id: string): Promise<string>;
  usage(): Promise<UsageView>;
  /** Reads the machine now (SRS-FR-250). */
  machineReading(): Promise<MachineReading>;
  /** Each new view of the active profile, after a report or after choosing a profile; resolves the unsubscribe. */
  onUsage(listener: (event: UsageEvent) => void): Promise<() => void>;
  /** The workspace's Claude Code sessions, newest first; rejects with "folder_missing". */
  list(workspaceId: string): Promise<SessionListing>;
  /**
   * Moves the session's files to the trash; with `paneId` that pane's session is ended first.
   * Rejects with "not_found" when nothing of it is on disk.
   */
  deleteSession(workspaceId: string, sessionId: string, paneId?: string): Promise<void>;
  /**
   * Starts the pane's shell in its workspace folder; the pane's `close` ends it.
   * Rejects with "not_found", "already_open", "shell_failed" or "folder_missing".
   */
  openShell(paneId: string, cols: number, rows: number): Promise<{ stream: ShellStream }>;
  /**
   * Starts the Home Terminal's shell in the user's home folder; `shellWrite` and `shellResize` reach it as `HOME_SHELL_ID`.
   * Rejects with "already_open", "shell_failed" or "not_found".
   */
  openHomeShell(cols: number, rows: number): Promise<{ stream: ShellStream }>;
  shellWrite(paneId: string, data: string): Promise<void>;
  shellResize(paneId: string, cols: number, rows: number): Promise<void>;
  /** Rejects with "not_found" when the pane has no shell. */
  shellActivity(paneId: string): Promise<ShellActivity>;
  /** The `index`-th image of the result of call `toolUseId` in the pane's transcript (SRS-FR-222). */
  chatImage(paneId: string, toolUseId: string, index: number): Promise<ChatImage>;
  /** Answers request `n` through its held hook; never writes to the terminal (SRS-FR-164). */
  answerRequest(paneId: string, n: number, answer: RequestAnswer): Promise<AnswerOutcome>;
  /** Presses a key of the command panel; `seen` is the panel text shown, checked for Enter and Space (SRS-FR-221). */
  pressPanel(paneId: string, key: PanelKey, seen: string): Promise<PanelOutcome>;
}

type ExitMessage = { exited: number | null };

function asBytes(message: unknown): Uint8Array | null {
  if (message instanceof Uint8Array) return message;
  // Tag check instead of `instanceof`, which fails for a buffer from another realm.
  if (Object.prototype.toString.call(message) === "[object ArrayBuffer]") {
    return new Uint8Array(message as ArrayBuffer);
  }
  if (ArrayBuffer.isView(message)) return new Uint8Array(message.buffer, message.byteOffset, message.byteLength);
  if (Array.isArray(message)) return Uint8Array.from(message as number[]);
  return null;
}

function asExit(value: unknown): ExitMessage | null {
  return value !== null && typeof value === "object" && "exited" in value ? (value as ExitMessage) : null;
}

function asStatus(value: unknown): PaneStatus | null {
  if (value === null || typeof value !== "object" || !("status" in value)) return null;
  const status = (value as { status: unknown }).status;
  if (status === null || typeof status !== "object") return null;
  const { state, since, reason, tracked } = status as Record<string, unknown>;
  const valid =
    typeof state === "string" &&
    (STATES as readonly string[]).includes(state) &&
    typeof since === "number" &&
    (reason === null || typeof reason === "string") &&
    typeof tracked === "boolean";
  return valid ? ({ state, since, reason, tracked } as PaneStatus) : null;
}

function asSession(value: unknown): string | null {
  if (value === null || typeof value !== "object" || !("session" in value)) return null;
  const { session } = value as { session: unknown };
  return typeof session === "string" ? session : null;
}

function field(value: unknown, name: string): Record<string, unknown> | null {
  if (value === null || typeof value !== "object" || !(name in value)) return null;
  const inner = (value as Record<string, unknown>)[name];
  return inner !== null && typeof inner === "object" ? (inner as Record<string, unknown>) : null;
}

function asChat(value: unknown): ChatMessage | null {
  const chat = field(value, "chat");
  if (!chat) return null;
  const out: ChatMessage = {};
  if (chat.reset === true) out.reset = true;
  if (chat.unreadable === true) out.unreadable = true;
  if (Array.isArray(chat.items)) out.items = chat.items as ChatMessage["items"];
  return out;
}

const orNull = (v: unknown, type: "string" | "number") => v === null || typeof v === type;

function isAgent(value: unknown): value is ActivityAgent {
  if (value === null || typeof value !== "object") return false;
  const { id, type, description, startedAt } = value as Record<string, unknown>;
  return typeof id === "string" && typeof type === "string" && orNull(description, "string") && orNull(startedAt, "number");
}

function asActivity(value: unknown): Activity | null {
  const a = field(value, "activity");
  if (!a) return null;
  const valid =
    orNull(a.tool, "string") &&
    orNull(a.arg, "string") &&
    orNull(a.toolStartedAt, "number") &&
    orNull(a.context, "number") &&
    [a.toolsMore, a.shells, a.subagents, a.monitors, a.workflows].every((n) => typeof n === "number") &&
    Array.isArray(a.agents) &&
    a.agents.every(isAgent);
  return valid ? (a as Activity) : null;
}

const isText = (v: unknown) => typeof v === "string";

function isQuestion(value: unknown): value is RequestQuestion {
  if (value === null || typeof value !== "object") return false;
  const { question, header, multiSelect, options } = value as Record<string, unknown>;
  return (
    isText(question) &&
    isText(header) &&
    typeof multiSelect === "boolean" &&
    Array.isArray(options) &&
    options.every((o) => o !== null && typeof o === "object" && isText(o.label) && isText(o.description))
  );
}

/** `{request}` when the message is a request message of the right shape, else undefined. */
function asRequest(value: unknown): { request: PaneRequest | null } | undefined {
  if (value === null || typeof value !== "object" || !("request" in value)) return undefined;
  const r = (value as { request: unknown }).request;
  if (r === null) return { request: null };
  if (typeof r !== "object") return undefined;
  const { n, kind, tool, detail, questions, plan } = r as Record<string, unknown>;
  if (!Number.isInteger(n) || (n as number) < 1 || !isText(tool) || !orNull(detail, "string")) return undefined;
  const valid =
    kind === "permission" ||
    (kind === "question" && Array.isArray(questions) && questions.length > 0 && questions.every(isQuestion)) ||
    (kind === "plan" && isText(plan));
  return valid ? { request: r as PaneRequest } : undefined;
}

const ANSWER_REFUSALS: readonly string[] = ["request_changed", "bad_answer", "not_found"] satisfies AnswerOutcome[];

/** `{panel}` when the message is a panel message of the right shape, else undefined. */
function asPanel(value: unknown): { panel: Panel | null } | undefined {
  if (value === null || typeof value !== "object" || !("panel" in value)) return undefined;
  const p = (value as { panel: unknown }).panel;
  if (p === null) return { panel: null };
  if (typeof p !== "object") return undefined;
  const { text, keys } = p as Record<string, unknown>;
  const valid = isText(text) && Array.isArray(keys) && keys.every((k) => (PANEL_KEYS as readonly unknown[]).includes(k));
  return valid ? { panel: { text, keys } as Panel } : undefined;
}

function asSuggestion(value: unknown): { suggestion: string | null } | undefined {
  if (value === null || typeof value !== "object" || !("suggestion" in value)) return undefined;
  const s = (value as { suggestion: unknown }).suggestion;
  return s === null || typeof s === "string" ? { suggestion: s } : undefined;
}

const PANEL_REFUSALS: Record<string, PanelOutcome> = { no_panel: "gone", panel_changed: "changed" };

const LOCKS: readonly string[] = ["approval", "unrecognized", "ended"] satisfies LockReason[];

function asInput(value: unknown): Readiness | null {
  const input = field(value, "input");
  if (!input) return null;
  const { ready, reason, sideCommands } = input;
  if (ready === true) return { ready: true };
  if (ready !== false) return null;
  if (reason === "running" && typeof sideCommands === "boolean") return { ready: false, reason, sideCommands };
  return typeof reason === "string" && LOCKS.includes(reason) ? ({ ready: false, reason } as Readiness) : null;
}

function safeParse(text: string): unknown {
  try {
    return JSON.parse(text);
  } catch {
    return null;
  }
}

/** Hands each value to the listener, or holds it until one is set. */
function queued<T>() {
  let pending: T[] = [];
  let cb: ((value: T) => void) | null = null;
  return {
    push(value: T) {
      if (cb && pending.length === 0) cb(value);
      else pending.push(value);
    },
    on(next: (value: T) => void) {
      cb = next;
      const held = pending;
      pending = [];
      held.forEach(next);
    },
    clear() {
      cb = null;
      pending = [];
    },
  };
}

// Messages can arrive before `open_pane` resolves and before the pane registers
// its listeners, so everything is queued until a listener takes it.
function createStream(channel: Channel<unknown>): PaneStream {
  let pendingOutput: Uint8Array[] = [];
  let pendingExit: ExitMessage | null = null;
  let outputCb: ((bytes: Uint8Array) => void) | null = null;
  let pendingStatus: PaneStatus[] = [];
  let exitCb: ((code: number | null) => void) | null = null;
  let statusCb: ((status: PaneStatus) => void) | null = null;
  const sessions = queued<string>();
  const chats = queued<ChatMessage>();
  const activities = queued<Activity>();
  const inputs = queued<Readiness>();
  const requests = queued<PaneRequest | null>();
  const panels = queued<Panel | null>();
  const suggestions = queued<string | null>();

  // The exit waits for queued statuses once a status listener exists: the final status precedes it.
  const deliverExit = () => {
    if (pendingExit && exitCb && pendingOutput.length === 0 && (pendingStatus.length === 0 || !statusCb)) {
      const { exited } = pendingExit;
      pendingExit = null;
      exitCb(exited);
    }
  };

  channel.onmessage = (message) => {
    const bytes = asBytes(message);
    if (bytes) {
      if (outputCb && pendingOutput.length === 0) outputCb(bytes);
      else pendingOutput.push(bytes);
      return;
    }
    const value = typeof message === "string" ? safeParse(message) : message;
    const status = asStatus(value);
    if (status) {
      if (statusCb && pendingStatus.length === 0) statusCb(status);
      else pendingStatus.push(status);
      return;
    }
    const session = asSession(value);
    if (session) return sessions.push(session);
    const chat = asChat(value);
    if (chat) return chats.push(chat);
    const activity = asActivity(value);
    if (activity) return activities.push(activity);
    const input = asInput(value);
    if (input) return inputs.push(input);
    const request = asRequest(value);
    if (request) return requests.push(request.request);
    const panel = asPanel(value);
    if (panel) return panels.push(panel.panel);
    const suggestion = asSuggestion(value);
    if (suggestion) return suggestions.push(suggestion.suggestion);
    const exit = asExit(value);
    if (exit) {
      pendingExit = exit;
      deliverExit();
    }
  };

  return {
    onOutput(cb) {
      outputCb = cb;
      const queued = pendingOutput;
      pendingOutput = [];
      queued.forEach(cb);
      deliverExit();
    },
    onExit(cb) {
      exitCb = cb;
      deliverExit();
    },
    onStatus(cb) {
      statusCb = cb;
      const queued = pendingStatus;
      pendingStatus = [];
      queued.forEach(cb);
      deliverExit();
    },
    onSession: sessions.on,
    onChat: chats.on,
    onActivity: activities.on,
    onInput: inputs.on,
    onRequest: requests.on,
    onPanel: panels.on,
    onSuggestion: suggestions.on,
    dispose() {
      inputs.clear();
      requests.clear();
      panels.clear();
      suggestions.clear();
      channel.onmessage = () => {};
      chats.clear();
      activities.clear();
      sessions.clear();
      outputCb = null;
      exitCb = null;
      statusCb = null;
      pendingStatus = [];
      pendingOutput = [];
      pendingExit = null;
    },
  };
}

/** Runs a command that starts a process, with the stream its output arrives on. */
async function start<T>(command: string, args: Record<string, unknown>): Promise<{ answer: T; stream: PaneStream }> {
  const output = new Channel<unknown>();
  const stream = createStream(output);
  try {
    return { answer: await invoke<T>(command, { ...args, output }), stream };
  } catch (e) {
    // The backend may still send `{"exited": null}` on this channel after a failed start.
    stream.dispose();
    throw e;
  }
}

async function startPane(command: string, args: Record<string, unknown>) {
  const { answer, stream } = await start<OpenedPane>(command, args);
  return { pane: answer, stream };
}

export const tauriSessionsClient: SessionsClient = {
  open: (workspaceId, name, cols, rows, resumeSessionId) =>
    startPane("open_pane", { workspaceId, name, cols, rows, resumeSessionId: resumeSessionId ?? null }),
  write: (paneId, data) => invoke<void>("pane_write", { paneId, data }),
  sendPrompt: (paneId, text) => invoke<void>("pane_send_prompt", { paneId, text }),
  interrupt: (paneId) => invoke<string | null>("pane_interrupt", { paneId }),
  resize: (paneId, cols, rows) => invoke<void>("pane_resize", { paneId, cols, rows }),
  close: (paneId) => invoke<void>("close_pane", { paneId }),
  sessionBook: () => invoke<BookEntry[]>("session_book"),
  importSessions: (panes) => invoke<(string | null)[]>("import_sessions", { panes }),
  holdPane: (paneId) => invoke<"folder_missing" | "conversation_missing" | null>("hold_pane", { paneId }),
  reopenPane: (paneId, cols, rows) => startPane("reopen_pane", { paneId, cols, rows }),
  listCommands: (paneId) => invoke<CommandItem[]>("list_commands", { paneId }),
  listFiles: (paneId) => invoke<FileList>("list_files", { paneId }),
  beginPromptFile: (id, name, size, paneId) => invoke<void>("begin_prompt_file", { id, name, size, paneId }),
  appendPromptFile: (id, bytes) => invoke<number>("append_prompt_file", bytes, { headers: { "x-upload-id": encodeURIComponent(id) } }),
  finishPromptFile: (id) => invoke<SavedFile>("finish_prompt_file", { id }),
  copyPromptFile: (id, path, paneId, onProgress) => {
    const progress = new Channel<{ done: number; total: number }>();
    progress.onmessage = (p) => onProgress(p.done, p.total);
    return invoke<SavedFile>("copy_prompt_file", { id, path, paneId, onProgress: progress });
  },
  cancelPromptFile: (id) => invoke<void>("cancel_prompt_file", { id }),
  pickFiles: async () => {
    const picked = await open({ multiple: true, directory: false });
    return picked === null ? [] : Array.isArray(picked) ? picked : [picked];
  },
  cacheScan: () => invoke<CacheTotal[]>("cache_scan"),
  cacheClear: (groups) => invoke<CacheCleared[]>("cache_clear", { groups }),
  getSettings: () => invoke<Settings>("get_settings"),
  setPermissionMode: (mode) => invoke<void>("set_permission_mode", { mode }),
  setCodeMode: (on) => invoke<void>("set_code_mode", { on }),
  setQuickPrompts: (prompts) => invoke<void>("set_quick_prompts", { prompts }),
  claudeVersionInfo: () => invoke<VersionInfo>("claude_version_info"),
  listProfiles: () => invoke<ProfileListing>("list_profiles"),
  addProfile: () => invoke<AddedProfile>("add_profile"),
  chooseProfile: (id) => invoke<void>("choose_profile", { id }),
  profileLoginCommand: (id) => invoke<string>("profile_login_command", { id }),
  usage: () => invoke<UsageView>("usage"),
  machineReading: () => invoke<MachineReading>("machine_reading"),
  onUsage: (listener) => listen<UsageEvent>(USAGE_EVENT, (e) => listener(e.payload)),
  list: (workspaceId) => invoke<SessionListing>("list_sessions", { workspaceId }),
  deleteSession: (workspaceId, sessionId, paneId) =>
    invoke<void>("delete_session", { workspaceId, sessionId, paneId: paneId ?? null }),
  openShell: (paneId, cols, rows) => start("open_shell", { paneId, cols, rows }),
  openHomeShell: (cols, rows) => start("open_home_shell", { cols, rows }),
  shellWrite: (paneId, data) => invoke<void>("shell_write", { paneId, data }),
  shellResize: (paneId, cols, rows) => invoke<void>("shell_resize", { paneId, cols, rows }),
  shellActivity: (paneId) => invoke<ShellActivity>("shell_activity", { paneId }),
  chatImage: (paneId, toolUseId, index) =>
    invoke<string>("chat_image", { paneId, toolUseId, index }).then(
      (url): ChatImage => ({ ok: true, url }),
      (e): ChatImage => ({ ok: false, reason: e === "too_large" || e === "not_found" ? e : "failed" }),
    ),
  answerRequest: (paneId, n, answer) =>
    invoke<void>("answer_request", { paneId, n, answer }).then(
      (): AnswerOutcome => "ok",
      (e): AnswerOutcome => (typeof e === "string" && ANSWER_REFUSALS.includes(e) ? (e as AnswerOutcome) : "failed"),
    ),
  pressPanel: (paneId, key, seen) =>
    invoke<void>("press_panel", { paneId, key, seen }).then(
      (): PanelOutcome => "taken",
      (e): PanelOutcome => (typeof e === "string" ? PANEL_REFUSALS[e] : undefined) ?? "failed",
    ),
};
