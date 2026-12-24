import { type RefObject, useEffect, useLayoutEffect, useMemo, useRef, useState } from "react";
import type { Readiness, RefusalCode, SessionState, SessionsClient } from "../api/sessions";
import { labels } from "../labels";
import { type HistoryPosition, historyStep, withQuote, withStep } from "./composerLogic";
import { browserDrafts } from "./draftStore";
import { canSend } from "./inputReady";
import type { TerminalAdapter } from "./TerminalPane";
import { useAttachments } from "./useAttachments";
import type { SuggestSource } from "./useSuggestionMenu";

type Options = {
  paneId: string;
  /** The conversation the draft is kept under (SRS-FR-206). */
  conversationId: string;
  workspaceId: string;
  /** The session terminal; null when Claude Code never started. */
  adapter: TerminalAdapter | null;
  /** "Ended" once the session ended, else its status. */
  state: SessionState;
  /** The readiness the backend reads last (SRS-FR-203). */
  input: Readiness;
  client: SessionsClient;
  /** The prompts of the session's conversation, oldest first (SRS-FR-158). */
  history: readonly string[];
  /** The prompt reached the session and joins the history. */
  onSent(prompt: string): void;
  /** The Composer's textarea: attached paths go in at its caret. */
  inputRef: RefObject<HTMLTextAreaElement | null>;
  /** The newest prompt in Chat, line breaks kept: what a stopped turn hands back when Claude Code's box stays empty. */
  lastPrompt?: string | null;
};

/** What the Composer says for the refusals the user can fix in the text (SRS-FR-204). */
const NOTICES: Partial<Record<RefusalCode, string>> = {
  too_long: labels.composerTooLong,
  control_character: labels.composerControlCharacter,
};

const ENDED: Readiness = { ready: false, reason: "ended" };

const collapse = (text: string) => text.replace(/\s+/g, " ").trim();

/** A long paste Claude Code shows folded, as `[Pasted text #1 +18 lines]`; the prompt itself is not on screen. */
const FOLDED_PASTE = /\[Pasted text #\d+(?: \+\d+ lines)?\]/;

/**
 * The Composer's state and actions for one pane (SRS-FR-154 to SRS-FR-158). The draft is local state, so a
 * keystroke re-renders this pane only; the pane stays mounted across view switches, so the draft survives them.
 */
export function useComposer({ paneId, conversationId, workspaceId, adapter, state, input, client, history, onSent, inputRef, lastPrompt = null }: Options) {
  const [draft, setDraft] = useState(() => browserDrafts.read(conversationId));
  // After /clear the pane's draft moves to the new conversation.
  const keptUnder = useRef(conversationId);
  useEffect(() => {
    if (keptUnder.current !== conversationId) browserDrafts.remove(keptUnder.current);
    keptUnder.current = conversationId;
    browserDrafts.write(conversationId, workspaceId, draft);
  }, [conversationId, workspaceId, draft]);
  // A pane whose session never started, or has ended, has nothing to send to.
  const readiness = !adapter || state === "Ended" ? ENDED : input;
  // Why the backend refused the last send; it goes once the text changes.
  const [notice, setNotice] = useState<string | null>(null);

  // Where ↑/↓ stand in the history; null once the user edits, so ↑ and ↓ go back to moving the caret.
  const [position, setPosition] = useState<HistoryPosition>(null);
  const onChange = (text: string) => {
    setPosition(null);
    setNotice(null);
    setDraft(text);
  };
  const onHistory = (dir: "up" | "down") => {
    const step = historyStep(history, position, dir);
    if (!step) return;
    setNotice(null);
    setPosition(step.position);
    setDraft(step.text);
  };

  // Until the backend answers, the readiness may still read ready, so a second Enter would send twice.
  const sending = useRef(false);
  // SRS-FR-156, SRS-FR-203: the backend checks the session again and refuses, so a refused prompt stays.
  const onSend = () => {
    if (sending.current || draft.trim() === "" || !canSend(readiness, draft)) return;
    const sent = draft;
    sending.current = true;
    client
      .sendPrompt(paneId, sent)
      .then(
        () => {
          setPosition(null);
          // Text typed while the prompt was being delivered is a new prompt, not the one sent.
          setDraft((current) => (current === sent ? "" : current));
          attachments.clear();
          onSent(sent.replace(/\r\n?/g, "\n"));
        },
        (code) => setNotice(NOTICES[String(code) as RefusalCode] ?? null),
      )
      .finally(() => (sending.current = false));
  };

  const running = state === "Running";
  // Esc stops the turn as in Term, and the stopped prompt comes back into the Composer, as agent-deck-remote does:
  // the backend takes it out of Claude Code's box. A turn stopped after a tool ran leaves the box empty; Chat's
  // last prompt stands in.
  const stopping = useRef(false);
  const lastPromptRef = useRef(lastPrompt);
  lastPromptRef.current = lastPrompt;
  const onStop = () => {
    if (!running || stopping.current) return;
    stopping.current = true;
    client
      .interrupt(paneId)
      .then((inBox) => {
        if (inBox === null) return;
        const last = lastPromptRef.current;
        const back =
          inBox === "" || (FOLDED_PASTE.test(inBox) && last !== null) || (last !== null && collapse(last) === collapse(inBox))
            ? last
            : inBox;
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

  // A quote leaves the caret at the end of the draft, in the field.
  const caretToEnd = useRef(false);
  useLayoutEffect(() => {
    const el = inputRef.current;
    if (!caretToEnd.current || !el || el.value !== draft) return;
    caretToEnd.current = false;
    el.focus();
    el.setSelectionRange(draft.length, draft.length);
  });
  const onQuote = (quote: string) => {
    setPosition(null);
    setNotice(null);
    caretToEnd.current = true;
    setDraft((current) => withQuote(current, quote));
  };
  // A Quick Prompt or a next step goes in without sending (SRS-FR-207, SRS-FR-209).
  const onStep = (text: string) => {
    setPosition(null);
    setNotice(null);
    caretToEnd.current = true;
    setDraft((current) => withStep(current, text));
  };

  const attachments = useAttachments({ client, paneId, draft, setDraft, inputRef, onInsert: () => setPosition(null) });

  return {
    value: draft,
    onChange,
    readiness,
    notice,
    running,
    onSend,
    onStop,
    onHistory,
    browsing: position !== null,
    suggest,
    onQuote,
    onStep,
    onClear: () => {
      onChange("");
      attachments.dropAll();
    },
    attachPaths: attachments.attachPaths,
    onPick: attachments.pick,
    chips: attachments.chips,
    onRemoveChip: attachments.onRemoveChip,
    onPasteFiles: attachments.onPasteFiles,
  };
}
