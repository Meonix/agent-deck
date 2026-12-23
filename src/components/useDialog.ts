import { useLayoutEffect, useEffect, useRef, useState } from "react";
import type { PaneRequest, PaneStatus, RequestAnswer, RequestQuestion, SessionsClient } from "../api/sessions";
import { labels } from "../labels";
import type { Strip } from "./ApprovalStrip";
import type { ChatEntry, ChatState } from "./chatState";
import { CODE_MODE_TOOLS, TOOL_OF_TITLE } from "./claudeScreenText";
import { answerSteps, type Choice, type Steps } from "./dialogAnswer";
import { type Dialog, dialogScreen, type Field } from "./dialogScreen";
import { knownState } from "./statusHighlight";
import type { TerminalAdapter } from "./TerminalPane";
import { useToast } from "./Toast";

/** A choice from the strip or a card; an option is named by its label, its key is read from the screen at answer time. */
export type PaneChoice = Exclude<Choice, { kind: "option" }> | { kind: "option"; label: string };

type View = {
  strip: Strip | null;
  question: RequestQuestion | null;
  plan: { text: string | null } | null;
  /** The dialog the strip or card was built from; `none` while nothing shows. */
  dialog: Dialog;
};

const NOTHING: View = { strip: null, question: null, plan: null, dialog: { kind: "none" } };

/** How long each step of a typed answer waits for the screen to show the step before it landed. */
const STEP_WAIT_MS = 2000;

/** SRS-FR-224: a click this soon after a new request number shows is ignored. */
const NEW_NUMBER_GUARD_MS = 500;

type Options = {
  paneId: string;
  /** The session terminal; null when Claude Code never started. */
  adapter: TerminalAdapter | null;
  status: PaneStatus;
  ended: boolean;
  chat: ChatState;
  client: SessionsClient;
  /** The request the session's held hook waits on. */
  request: PaneRequest | null;
};

/**
 * The Approval Strip, Question Card or plan card of one pane, and the answer they give
 * (SRS-FR-163 to SRS-FR-168, SRS-FR-224). A hook request is answered through its hook; the screen is read
 * only for the folder trust dialog and for a tool called from a Code Mode script (A-18).
 */
export function useDialog({ paneId, adapter, status, ended, chat, client, request }: Options) {
  const showToast = useToast();
  const [view, setView] = useState<View>(() => viewOf(readDialog(adapter), status, ended, chat.items));
  const shown = useRef(view);
  shown.current = view;
  const show = (next: View) => setView((prev) => (sameView(prev, next) ? prev : next));

  // Until Claude Code redraws, the answered dialog is still on screen, and a second digit would land on
  // whatever dialog comes next, unseen. So a dialog is answered once, until the screen shows another one.
  const answered = useRef<Dialog | null>(null);
  const writing = useRef(false);
  // A redraw may pass through an unreadable or empty frame, so only another dialog, or an idle screen
  // seen twice running, means the answered one is gone.
  const idleFrames = useRef(0);

  // Once the dialog leaves the screen, answered here or in Term, the strip or card goes (SRS-FR-168).
  useEffect(() => {
    const refresh = () => {
      const dialog = readDialog(adapter);
      idleFrames.current = dialog.kind === "none" ? idleFrames.current + 1 : 0;
      if (answered.current && (isReal(dialog) ? !sameDialog(answered.current, dialog) : idleFrames.current >= 2)) {
        answered.current = null;
      }
      show(viewOf(dialog, status, ended, chat.items));
    };
    refresh();
    if (!adapter) return;
    let frame = 0;
    const stop = adapter.onScreenChange(() => {
      frame ||= requestAnimationFrame(() => {
        frame = 0;
        refresh();
      });
    });
    return () => {
      stop();
      cancelAnimationFrame(frame);
    };
  }, [adapter, status, ended, chat.items]);

  // A pane torn down in the middle of a typed answer writes nothing more.
  const alive = useRef(true);
  useEffect(() => {
    alive.current = true;
    return () => void (alive.current = false);
  }, []);

  const write = (bytes: string) =>
    alive.current ? client.write(paneId, bytes).then(() => true, () => false) : Promise.resolve(false);
  const stopped = () => {
    if (alive.current) showToast(labels.requestChanged);
  };

  /**
   * A digit is one write. A typed answer is three, each sent once the screen shows the one before landed:
   * the digit, the text once the cursor is in the field, then `\r` once the field shows the text.
   */
  async function deliver(adapter: TerminalAdapter, dialog: Dialog, steps: Steps) {
    if (!(await write(steps.key))) {
      // Nothing reached the session, so the same dialog may be answered again.
      answered.current = null;
      return;
    }
    if (steps.text === undefined) return;
    const text = steps.text;

    const inField = await screenShows(adapter, dialog, (d) => hasField(d) && d.cursor === steps.key);
    if (!inField || !hasField(inField)) return stopped();
    const placeholder = inField.field.label;
    if (!(await write(text))) return;

    // A long answer wraps, so its first row is compared as a prefix.
    const typed = await screenShows(
      adapter,
      dialog,
      (d) =>
        hasField(d) &&
        d.cursor === steps.key &&
        d.field.label !== placeholder &&
        collapse(text).startsWith(collapse(d.field.label)),
    );
    if (!typed) return stopped();
    await write("\r");
  }

  /**
   * The trust menu has no digits: the cursor is moved onto the chosen item with an arrow, and Enter is sent
   * only once the screen shows it there, so Enter never lands on the other item.
   */
  async function deliverTrust(adapter: TerminalAdapter, dialog: Extract<Dialog, { kind: "trust" }>, want: "yes" | "no") {
    if (dialog.cursor !== want) {
      if (!(await write(want === "yes" ? "\x1b[B" : "\x1b[A"))) {
        answered.current = null;
        return;
      }
      const moved = await screenShows(adapter, dialog, (d) => d.kind === "trust" && d.cursor === want);
      if (!moved) return stopped();
    }
    if (!(await write("\r"))) answered.current = null;
  }

  // SRS-FR-165: the screen and the status are read again at the click, as the request may have been answered or
  // replaced, or the session may have moved on, since the last frame.
  const answer = (choice: PaneChoice) => {
    if (writing.current || answered.current || !adapter) return;
    const now = viewOf(readDialog(adapter), status, ended, chat.items);
    if (now.dialog.kind === "trust" && (choice.kind === "allow" || choice.kind === "deny")) {
      if (shown.current.dialog.kind !== "trust") {
        showToast(labels.requestChanged);
        show(now);
        return;
      }
      writing.current = true;
      answered.current = now.dialog;
      deliverTrust(adapter, now.dialog, choice.kind === "allow" ? "yes" : "no").finally(() => (writing.current = false));
      return;
    }
    const steps = stepsFor(shown.current.dialog, now.dialog, choice);
    if (steps === null) {
      showToast(labels.requestChanged);
      show(now);
      return;
    }
    writing.current = true;
    answered.current = now.dialog;
    deliver(adapter, now.dialog, steps).finally(() => (writing.current = false));
  };

  const hook = useHookAnswer(paneId, ended ? null : request, client, showToast, alive);
  const onScreen = ended || request === null ? view : NOTHING;
  return {
    strip: onScreen.strip,
    question: onScreen.question,
    plan: onScreen.plan,
    answer,
    /** The Question Card's one answer to a question read off the screen: an option's label, or a typed one. */
    answerQuestion: (text: string) =>
      answer(onScreen.question?.options.some((o) => o.label === text) ? { kind: "option", label: text } : { kind: "other", text }),
    request: hook.request,
    busy: hook.busy,
    send: hook.send,
  };
}

/** Sends the answer of the shown hook request: one at a time, none in the first 500 ms of a new number. */
function useHookAnswer(
  paneId: string,
  request: PaneRequest | null,
  client: SessionsClient,
  notify: (text: string) => void,
  alive: { current: boolean },
) {
  const [answered, setAnswered] = useState<number | null>(null);
  const [sending, setSending] = useState<number | null>(null);
  const sendingRef = useRef<number | null>(null);
  const n = request?.n ?? null;
  const armed = useRef({ n, at: Date.now() });
  const arm = () => {
    if (armed.current.n !== n) armed.current = { n, at: Date.now() };
  };
  useLayoutEffect(arm, [n]);

  const send = async (answer: RequestAnswer) => {
    if (n === null) return;
    // A click can land after the commit of a new number and before its effects run.
    arm();
    if (sendingRef.current !== null || Date.now() - armed.current.at < NEW_NUMBER_GUARD_MS) return;
    sendingRef.current = n;
    setSending(n);
    const outcome = await client.answerRequest(paneId, n, answer);
    sendingRef.current = null;
    if (!alive.current) return;
    setSending(null);
    // The backend sends {"request": null} once the hook has its answer; the strip goes before that.
    if (outcome === "ok") setAnswered(n);
    else notify(outcome === "request_changed" ? labels.requestChanged : labels.answerFailed);
  };

  const shown = request !== null && request.n !== answered ? request : null;
  return { request: shown, busy: shown !== null && sending === shown.n, send };
}

/** A dialog with a field for a typed answer. */
const hasField = (d: Dialog): d is Extract<Dialog, { field: Field }> => d.kind === "question" || d.kind === "plan";

/**
 * The screen once `ok` holds for the same dialog; null when another dialog took its place, or after
 * STEP_WAIT_MS. A frame with no readable dialog may be a redraw in progress, so it is waited through.
 */
function screenShows(adapter: TerminalAdapter, dialog: Dialog, ok: (d: Dialog) => boolean): Promise<Dialog | null> {
  return new Promise((resolve) => {
    let done = false;
    const finish = (result: Dialog | null) => {
      if (done) return;
      done = true;
      clearTimeout(timer);
      stop();
      resolve(result);
    };
    const check = () => {
      const d = dialogScreen(adapter.screen());
      if (sameDialog(dialog, d)) {
        if (ok(d)) finish(d);
      } else if (isReal(d)) finish(null);
    };
    const timer = setTimeout(() => finish(null), STEP_WAIT_MS);
    const stop = adapter.onScreenChange(check);
    check();
  });
}

/** What to write to `fresh`, or null when it is not the dialog the user answered. */
function stepsFor(seen: Dialog, fresh: Dialog, choice: PaneChoice): Steps | null {
  if (!sameDialog(seen, fresh)) return null;
  if (choice.kind !== "option") return answerSteps(fresh, choice);
  // The digit of an option is the one on screen now, found by the label the user chose.
  const key = fresh.kind === "question" ? fresh.options.find((o) => o.label === choice.label)?.key : undefined;
  return key ? answerSteps(fresh, { kind: "option", key }) : null;
}

/** The same request: a permission for the same thing, the same question, or the same plan text. */
function sameDialog(a: Dialog, b: Dialog) {
  return (
    (a.kind === "permission" &&
      b.kind === "permission" &&
      a.title === b.title &&
      a.subject === b.subject &&
      a.command === b.command) ||
    (a.kind === "question" && b.kind === "question" && a.question === b.question) ||
    (a.kind === "trust" && b.kind === "trust" && a.folder === b.folder) ||
    // A plan read in part (null) matches only one still read in part: it is answered by the screen's digits alone.
    (a.kind === "plan" && b.kind === "plan" && a.plan === b.plan)
  );
}

/** A dialog a button can answer, as opposed to none or one that cannot be read. */
const isReal = (d: Dialog) => d.kind === "permission" || d.kind === "question" || d.kind === "plan" || d.kind === "trust";

// A pane whose session never started shows no dialog.
const readDialog = (adapter: TerminalAdapter | null): Dialog => (adapter ? dialogScreen(adapter.screen()) : { kind: "none" });

function viewOf(dialog: Dialog, status: PaneStatus, ended: boolean, items: ChatEntry[]): View {
  if (ended) return NOTHING;
  if (dialog.kind === "trust") {
    // Claude Code asks before any hook runs, so no status stands for it: the screen alone says it is there.
    return {
      ...NOTHING,
      dialog,
      strip: { tool: labels.trustTitle, detail: dialog.folder, allowLabel: labels.trustYes, denyLabel: labels.trustNo },
    };
  }
  // A-18 is not measured: a tool called from a Code Mode script may raise no hook, so its dialog is read off the screen.
  const pending = newestPending(items);
  if (!pending || !isCodeModeTool(pending)) return NOTHING;

  if (dialog.kind === "permission") {
    if (knownState(status) !== "Needs Approval") return NOTHING;
    // The transcript holds the script, not the tool asking, so the dialog's own title names the tool.
    return { ...NOTHING, dialog, strip: { tool: TOOL_OF_TITLE[dialog.title] ?? null, detail: dialog.subject } };
  }
  if (dialog.kind === "question") {
    // With the cursor already in the field (moved there in Term), a digit would be typed into it.
    // Several questions or answers are answered in Term.
    if (dialog.cursor === dialog.field.key || dialog.several) return NOTHING;
    const options = dialog.options.map((o) => ({ label: o.label, description: "" }));
    return { ...NOTHING, dialog, question: { question: dialog.question, header: "", multiSelect: false, options } };
  }
  if (dialog.kind === "plan") {
    // With the cursor already in the feedback field (moved there in Term), a digit would be typed into it.
    if (dialog.cursor === dialog.field.key) return NOTHING;
    // Measured: after feedback, ExitPlanMode's transcript input still held the old plan, so only the screen is read.
    return { ...NOTHING, dialog, plan: { text: dialog.plan } };
  }
  return NOTHING;
}

type ToolEntry = Extract<ChatEntry, { kind: "tool" }>;

/** A Code Mode call whose script runs the tools that ask, so it never names them itself. */
const isCodeModeTool = (tool: ToolEntry) => CODE_MODE_TOOLS.includes(tool.name);

function newestPending(items: ChatEntry[]): ToolEntry | null {
  for (let i = items.length - 1; i >= 0; i--) {
    const item = items[i];
    if (item.kind === "tool" && item.result === null) return item;
  }
  return null;
}

const collapse = (text: string) => text.replace(/\s+/g, " ").trim();

function sameView(a: View, b: View) {
  return JSON.stringify(a) === JSON.stringify(b);
}
