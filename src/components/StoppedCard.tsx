import { type RefObject, useRef } from "react";
import { labels } from "../labels";
import { Ended, Reopen } from "./icons";
import { ICON } from "./icon";
import { formatClock } from "./sessionList";

/** What keeps a stopped session from being resumed; `failed` may work on another try. */
export type Obstacle =
  | { kind: "folder_missing" | "conversation_missing" | "code_mode_off" }
  | { kind: "failed"; detail: string };

/** A session whose pane runs no Claude Code. */
export type Stopped = {
  /** When Claude Code exited abnormally; null when it did not, or that is not known. */
  at: number | null;
  /** Its exit code; null after a signal and after a relaunch. */
  code: number | null;
  /** It is being resumed right now. */
  opening: boolean;
  obstacle: Obstacle | null;
};

type Props = {
  paneId: string;
  name: string;
  stopped: Stopped;
  /** It had a prompt, so there is a conversation to come back to. */
  hasHistory: boolean;
  /** Takes the keyboard in place of the Composer, so an Enter meant for the Composer presses no button. */
  focusRef?: RefObject<HTMLDivElement | null>;
  onReopen(): void;
  onDrop(): void;
};

const BUTTON = "rounded-pill flex h-11 min-w-28 flex-1 items-center justify-center gap-2 text-[14px] font-semibold transition-opacity";
const FOCUS = "focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[var(--ring)]";

/** Stands in Chat for a session that stopped: what happened, Mở lại and Bỏ (SRS-FR-028, SRS-FR-194 to SRS-FR-196). */
export function StoppedCard({ paneId, name, stopped: { at, code, opening, obstacle }, hasHistory, focusRef, onReopen, onDrop }: Props) {
  const own = useRef<HTMLDivElement>(null);
  const box = focusRef ?? own;
  const when = at === null ? null : formatClock(at, Date.now());
  const lost =
    obstacle?.kind === "folder_missing" ? labels.folderLost : obstacle?.kind === "conversation_missing" ? labels.conversationLost : null;
  const kept = hasHistory && !lost;
  const reopen = () => {
    // The button is about to be disabled, and a disabled button drops the keyboard on the page.
    box.current?.focus();
    onReopen();
  };
  return (
    <div ref={box} data-stopped={paneId} tabIndex={-1} className="flex min-h-0 flex-1 overflow-y-auto p-3 outline-none">
      <div role="group" aria-label={labels.stoppedTitle} className="m-auto w-full max-w-[400px] overflow-hidden rounded-[20px] border border-border bg-surface">
        <div className="flex min-h-9 items-center gap-2 bg-muted px-5 py-2 text-[12px] leading-5 font-semibold text-muted-foreground">
          <span aria-hidden="true" className="dot dot-ended" />
          {labels.interrupted(when)}
        </div>
        <div className="space-y-2 p-5 pb-4 text-[14px] text-muted-foreground">
          <div className="flex items-center gap-2 text-[15px] font-semibold text-foreground">
            <Ended {...ICON} aria-hidden="true" className="shrink-0" />
            {lost ? labels.cannotReopen : labels.stoppedTitle}
          </div>
          {(when || kept) && (
            <p>
              {when && labels.stoppedReason(when, code)} {kept && labels.conversationKept}
            </p>
          )}
          <p className="break-words text-[12px]">{name}</p>
          {lost && (
            <p className="rounded-xl bg-muted px-3 py-2 text-foreground">
              {lost}. {labels.dropHint}
            </p>
          )}
          {obstacle?.kind === "failed" && (
            <p role="alert" className="callout-err break-words px-3 py-2">
              {labels.cannotReopen}: {obstacle.detail}
            </p>
          )}
        </div>
        <div className="flex flex-wrap gap-2 p-5 pt-0">
          <button type="button" disabled={opening} onClick={onDrop} className={`${BUTTON} ${FOCUS} bg-muted text-foreground hover:opacity-80 disabled:opacity-50`}>
            {labels.drop}
          </button>
          {!lost && (
            <button
              type="button"
              disabled={opening}
              onClick={reopen}
              className={`${BUTTON} ${FOCUS} bg-primary text-primary-foreground hover:opacity-90 disabled:opacity-70`}
            >
              <Reopen {...ICON} aria-hidden="true" className={opening ? "animate-spin motion-reduce:animate-none" : undefined} />
              {opening ? labels.reopening : obstacle ? labels.retry : labels.reopen}
            </button>
          )}
        </div>
      </div>
    </div>
  );
}
