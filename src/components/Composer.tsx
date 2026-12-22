import { Send, Stop } from "./icons";
import { type RefObject, useId, useLayoutEffect, useRef, useState } from "react";
import { labels } from "../labels";
import { AttachmentChips, type Chip } from "./AttachmentChips";
import { ContextRing } from "./ContextRing";
import { ICON } from "./icon";
import { canSend as allowed, type Readiness } from "./inputReady";
import { SuggestionMenu } from "./SuggestionMenu";
import { type SuggestSource, useSuggestionMenu } from "./useSuggestionMenu";

// Matches the textarea's leading-5; it grows to MAX_ROWS rows and scrolls beyond.
const ROW_PX = 20;
const MAX_ROWS = 8;
// From this many rows the field leaves the pill shape, whose round ends would cut into the text.
const TALL_ROWS = 2;

const LOCK = {
  approval: labels.composerLockApproval,
  unrecognized: labels.composerLockUnrecognized,
  ended: labels.composerLockEnded,
} as const;

type Props = {
  paneId: string;
  value: string;
  onChange(value: string): void;
  readiness: Readiness;
  /** Why the backend refused the last send, until the text changes (SRS-FR-204). */
  notice?: string | null;
  running: boolean;
  onSend(): void;
  onStop(): void;
  /** ↑ asks for the next older prompt, ↓ for the next newer one (SRS-FR-158). */
  onHistory(dir: "up" | "down"): void;
  /** ↓ in an empty field moves the keyboard into the Question Card; absent while none shows. */
  onEnterQuestion?(): void;
  /** The text is a recalled prompt the user has not edited, so ↑ and ↓ keep walking the history. */
  browsing: boolean;
  /** The pane focuses the Composer through it when it opens or Chat is chosen. */
  inputRef: RefObject<HTMLTextAreaElement | null>;
  /** The lists behind the "/" and "@" menus (SRS-FR-159, SRS-FR-160). */
  suggest: SuggestSource;
  /** The files attached to the draft (SRS-FR-161, SRS-FR-162). */
  chips: Chip[];
  onRemoveChip(index: number): void;
  /** Files pasted into the field; a paste without files stays a text paste. */
  onPasteFiles(files: File[]): void;
  /** The window's Text Size (SRS-FR-068 to SRS-FR-071): a line's real height changes with it. */
  textSize: number;
  /** The share of context used; null until Claude Code reports one (SRS-FR-220). */
  context?: number | null;
};

/** The pane's prompt input under the Chat log (SRS-FR-154 to SRS-FR-162). */
export function Composer({ paneId, value, onChange, readiness, notice = null, running, onSend, onStop, onHistory, onEnterQuestion, browsing, inputRef: area, suggest, chips, onRemoveChip, onPasteFiles, textSize, context = null }: Props) {
  const reasonId = useId();

  // The caret counts only for the text the user typed or chose: a recalled prompt or a cleared draft opens
  // no menu, so ↑/↓ keep walking the history.
  const [typed, setTyped] = useState<{ value: string; caret: number } | null>(null);
  const caret = !browsing && typed?.value === value ? typed.caret : 0;
  const track = (el: HTMLTextAreaElement) => {
    if (typed?.value === el.value && typed.caret === el.selectionStart) return;
    setTyped({ value: el.value, caret: el.selectionStart });
  };
  const pendingCaret = useRef<number | null>(null);
  const { menu, onKey, choose } = useSuggestionMenu(suggest, value, caret, (next) => {
    pendingCaret.current = next.caret;
    setTyped({ value: next.text, caret: next.caret });
    onChange(next.text);
  });
  useLayoutEffect(() => {
    const el = area.current;
    const at = pendingCaret.current;
    if (!el || at === null || el.value !== value) return;
    pendingCaret.current = null;
    el.setSelectionRange(at, at);
    el.focus();
  });
  // Running is not a lock: the Composer shows Stop instead of a reason.
  const lock = readiness.ready || readiness.reason === "running" ? null : LOCK[readiness.reason];
  const canSend = allowed(readiness, value);
  const [tall, setTall] = useState(false);

  useLayoutEffect(() => {
    const el = area.current;
    if (!el) return;
    el.style.height = "auto";
    const height = el.scrollHeight;
    el.style.height = `${Math.min(Math.max(height, ROW_PX), MAX_ROWS * ROW_PX)}px`;
    el.style.overflowY = height > MAX_ROWS * ROW_PX ? "auto" : "hidden";
    // A row's rendered height scales with Text Size.
    setTall(height >= TALL_ROWS * ROW_PX * textSize);
    // A line's rendered height changes with Text Size, so a zoom alone must regrow the field (SRS-FR-068).
  }, [area, value, textSize]);

  const press = (action: () => void) => {
    action();
    area.current?.focus();
  };

  // The placeholder says why sending is locked only while the field is empty; with text the reason gets its own line.
  const reason = notice ?? lock;
  const reasonShown = notice !== null || (lock !== null && value !== "" && !running);

  return (
    <div className="mx-3 mb-2 shrink-0 rounded-group bg-canvas px-3 py-2">
      {reason && (
        <div id={reasonId} className={reasonShown ? "mb-1 truncate text-[11px] text-muted-foreground" : "sr-only"}>
          {reason}
        </div>
      )}
      <AttachmentChips chips={chips} onRemove={onRemoveChip} />
      <div className="flex items-center gap-2">
        <div className={`field ${value ? "field-on" : ""} ${tall ? "field-tall" : ""} relative flex min-w-0 flex-1 px-3 py-1.5`}>
          {menu && <SuggestionMenu menu={menu} choose={choose} />}
          <textarea
            ref={area}
            rows={1}
            data-composer={paneId}
            aria-label={labels.composerLabel}
            aria-describedby={reason ? reasonId : undefined}
            placeholder={lock ?? labels.composerPlaceholder}
            aria-autocomplete="list"
            aria-controls={menu ? menu.id : undefined}
            aria-activedescendant={menu ? `${menu.id}-${menu.active}` : undefined}
            value={value}
            onChange={(e) => {
              track(e.target);
              onChange(e.target.value);
            }}
            onPaste={(e) => {
              const files = [...e.clipboardData.files];
              if (files.length === 0) return;
              e.preventDefault();
              onPasteFiles(files);
            }}
            // Key and mouse moves of the caret, not onSelect: that one follows document selectionchange,
            // which also fires when focus leaves a closing pane.
            onKeyUp={(e) => track(e.currentTarget)}
            onMouseUp={(e) => track(e.currentTarget)}
            // Safari/WebKit (macOS) reports a stale caret on the keyup/change that lands marked IME text; the
            // caret only settles once the composition (e.g. Vietnamese Telex) commits.
            onCompositionEnd={(e) => track(e.currentTarget)}
            onKeyDown={(e) => {
              // Keys that end a Vietnamese IME composition only commit the word.
              const composing = e.nativeEvent.isComposing || e.keyCode === 229;
              if (!composing && onKey(e)) return;
              // Esc stops a running turn, as it does in Term (the suggestion menu took it first when open).
              if (e.key === "Escape" && !composing && running) {
                e.preventDefault();
                onStop();
                return;
              }
              if (e.key === "Enter" && !e.shiftKey) {
                if (composing) return;
                e.preventDefault();
                if (canSend) onSend();
                return;
              }
              if (e.shiftKey || e.altKey || e.ctrlKey || e.metaKey) return;
              const el = e.currentTarget;
              const onFirstRow = !el.value.slice(0, el.selectionStart).includes("\n");
              const onLastRow = !el.value.slice(el.selectionEnd).includes("\n");
              if (e.key === "ArrowUp" && onFirstRow && (el.value === "" || browsing)) {
                e.preventDefault();
                onHistory("up");
              } else if (e.key === "ArrowDown" && onLastRow && browsing) {
                e.preventDefault();
                onHistory("down");
              } else if (e.key === "ArrowDown" && el.value === "" && onEnterQuestion) {
                e.preventDefault();
                onEnterQuestion();
              }
            }}
            // overflow-x-hidden: a zoomed-in placeholder can outgrow the field's width before it wraps,
            // and the field is one row tall — without this the field draws its native horizontal
            // scrollbar, an unstyled solid bar, right across the row (SRS-FR-068).
            className="block min-w-0 flex-1 resize-none overflow-x-hidden bg-transparent text-[13px] leading-5 outline-none placeholder:text-muted-foreground"
          />
        </div>
        {context !== null && <ContextRing percent={context} />}
        {running ? (
          <button type="button" aria-label={labels.stop} title={labels.stop} onClick={() => press(onStop)} className="stop flex size-8 shrink-0 items-center justify-center">
            <Stop {...ICON} />
          </button>
        ) : (
          <button
            type="button"
            aria-label={labels.send}
            title={lock ?? labels.send}
            aria-disabled={canSend ? undefined : true}
            aria-describedby={lock ? reasonId : undefined}
            onClick={() => press(() => canSend && onSend())}
            className={`${canSend ? "send" : "send-off"} flex size-8 shrink-0 items-center justify-center`}
          >
            <Send {...ICON} />
          </button>
        )}
      </div>
    </div>
  );
}
