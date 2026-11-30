import { type RefObject, useEffect, useMemo, useRef, useState } from "react";
import type { SessionState, SessionsClient } from "../api/sessions";
import { type HistoryPosition, historyStep, normalisePrompt, sendPrompt } from "./composerLogic";
import { canSend, inputReadiness, type Readiness } from "./inputReady";
import { stopTurn } from "./turnStop";
import type { TerminalAdapter } from "./TerminalPane";
import { useAttachments } from "./useAttachments";
import type { SuggestSource } from "./useSuggestionMenu";

type Options = {
  paneId: string;
  /** The session terminal; null when Claude Code never started. */
  adapter: TerminalAdapter | null;
  /** "Ended" once the session ended, else its status. */
  state: SessionState;
  client: SessionsClient;
  /** Prompts sent from this pane, oldest first (SRS-FR-158). */
  sentPrompts: readonly string[];
  /** The prompt reached the session and joins the history. */
  onSent(prompt: string): void;
  /** The Composer's textarea: attached paths go in at its caret. */
  inputRef: RefObject<HTMLTextAreaElement | null>;
  /** The newest prompt in Chat, line breaks kept: what a stopped turn hands back when Claude Code's box stays empty. */
  lastPrompt?: string | null;
};

const collapse = (text: string) => text.replace(/\s+/g, " ").trim();

/** A long paste Claude Code shows folded, as `[Pasted text #1 +18 lines]`; the prompt itself is not on screen. */
const FOLDED_PASTE = /\[Pasted text #\d+(?: \+\d+ lines)?\]/;

/**
 * The Composer's state and actions for one pane (SRS-FR-154 to SRS-FR-158). The draft is local state, so a
 * keystroke re-renders this pane only; the pane stays mounted across view switches, so the draft survives them.
 */
export function useComposer({ paneId, adapter, state, client, sentPrompts, onSent, inputRef, lastPrompt = null }: Options) {
  const [draft, setDraft] = useState("");

  // RULE-12 is read from the session terminal's screen: per frame of output, and on each status change.
  const [readiness, setReadiness] = useState(() => readinessOf(adapter, state));
  const showReadiness = (next: Readiness) => setReadiness((prev) => (sameReadiness(prev, next) ? prev : next));
  useEffect(() => {
    const refresh = () => showReadiness(readinessOf(adapter, state));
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
  }, [adapter, state]);

  // Where ↑/↓ stand in the history; null once the user edits, so ↑ and ↓ go back to moving the caret.
  const [position, setPosition] = useState<HistoryPosition>(null);
  const onChange = (text: string) => {
    setPosition(null);
    setDraft(text);
  };
  const onHistory = (dir: "up" | "down") => {
    const step = historyStep(sentPrompts, position, dir);
    if (!step) return;
    setPosition(step.position);
    setDraft(step.text);
  };

  // Until the write lands the screen may still show the empty box, so a second Enter would send twice.
  const sending = useRef(false);
  // SRS-FR-156: the screen is read again at the moment of sending, as a dialog may have appeared since the last frame.
  const onSend = () => {
    if (sending.current) return;
    const now = readinessOf(adapter, state);
    showReadiness(now);
    if (!canSend(now, draft) || !adapter) return;
    const delivery = sendPrompt(draft, adapter.bracketedPaste());
    if (!delivery.ok) {
      if (delivery.reason === "unrecognized") showReadiness({ ready: false, reason: "unrecognized" });
      return;
    }
    const sent = draft;
    sending.current = true;
    // A failed write leaves the prompt in the Composer.
    client
      .write(paneId, delivery.bytes)
      .then(
        () => {
          setPosition(null);
          // Text typed while the write was pending is a new prompt, not the one sent.
          setDraft((current) => (current === sent ? "" : current));
          attachments.clear();
          onSent(normalisePrompt(sent));
        },
        () => {},
      )
      .finally(() => (sending.current = false));
  };

  const running = state === "Running";
  // Esc stops the turn as in Term, and the stopped prompt comes back into the Composer, as agent-deck-remote does:
  // Claude Code puts it back into its own box, from where it is moved here (Ctrl+C empties that box, so the
  // Composer can send again). A turn stopped after a tool ran leaves the box empty; Chat's last prompt stands in.
  const stopping = useRef(false);
  const lastPromptRef = useRef(lastPrompt);
  lastPromptRef.current = lastPrompt;
  const onStop = () => {
    if (!running || stopping.current) return;
    if (!adapter) {
      client.write(paneId, "\x1b").catch(() => {});
      return;
    }
    stopping.current = true;
    stopTurn(client, paneId, adapter)
      .then((inBox) => {
        if (inBox === null) return;
        const last = lastPromptRef.current;
        const back =
          inBox === "" || (FOLDED_PASTE.test(inBox) && last !== null) || (last !== null && collapse(last) === collapse(inBox))
            ? last
            : inBox;
        if (inBox !== "") client.write(paneId, "\x03").catch(() => {});
        if (back) {
          setPosition(null);
          // A draft typed while the turn ran is the user's own; the stopped prompt does not replace it.
          setDraft((current) => (current === "" ? back : current));
        }
      })
      .catch(() => {})
      .finally(() => (stopping.current = false));
  };

  // Stable, so a re-render does not count as a new source for the menus.
  const suggest = useMemo<SuggestSource>(
    () => ({ commands: () => client.listCommands(paneId), files: () => client.listFiles(paneId) }),
    [client, paneId],
  );

  const attachments = useAttachments({ client, paneId, draft, setDraft, inputRef, onInsert: () => setPosition(null) });

  return {
    value: draft,
    onChange,
    readiness,
    running,
    onSend,
    onStop,
    onHistory,
    browsing: position !== null,
    suggest,
    attach: attachments.attach,
    chips: attachments.chips,
    onRemoveChip: attachments.onRemoveChip,
    onPasteFiles: attachments.onPasteFiles,
  };
}

// A pane whose session never started has nothing to send to.
function readinessOf(adapter: TerminalAdapter | null, state: SessionState): Readiness {
  return adapter ? inputReadiness(adapter.screen(), state, adapter.cols()) : { ready: false, reason: "ended" };
}

function sameReadiness(a: Readiness, b: Readiness) {
  if (a.ready || b.ready) return a.ready === b.ready;
  return a.reason === b.reason && (a.reason !== "running" || b.reason !== "running" || a.sideCommands === b.sideCommands);
}
