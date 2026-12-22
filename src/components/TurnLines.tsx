import { labels } from "../labels";
import { formatElapsed, type TextBlock, type Turn } from "./chatTurns";
import { ICON_SM } from "./icon";
import { ArrowUp, Check, ChevronRight, Copy } from "./icons";
import { useCopy } from "./useCopy";

/** The folded steps of a finished turn (SRS-FR-217); only shown when its time is known. */
export function TurnLine({ durationMs, open, onToggle }: { durationMs: number; open: boolean; onToggle: () => void }) {
  return (
    <button
      type="button"
      aria-expanded={open}
      onClick={onToggle}
      className="tool flex w-full items-center gap-1 py-1 pl-3 text-left text-[12px] hover:text-foreground focus-visible:outline-2 focus-visible:outline-offset-[-2px] focus-visible:outline-[var(--ring)]"
    >
      {labels.chat.workedFor(formatElapsed(durationMs))}
      <ChevronRight {...ICON_SM} className={`shrink-0 transition-transform ${open ? "rotate-90" : ""}`} />
    </button>
  );
}

/** The answer's texts as markdown, joined by a blank line (SRS-FR-218). */
export const markdownOf = (answer: readonly TextBlock[]) => answer.map((block) => block.reply.text).join("\n\n");

function localTime(time: string | undefined): string | null {
  if (time === undefined) return null;
  const date = new Date(time);
  if (Number.isNaN(date.getTime())) return null;
  return [date.getHours(), date.getMinutes()].map((part) => String(part).padStart(2, "0")).join(":");
}

const ICON_BTN = "inline-flex size-6 items-center justify-center rounded-md hover:bg-muted hover:text-foreground focus-visible:outline-2 focus-visible:outline-[var(--ring)]";

/** Under a finished turn's answer: copy it, its time, and back to the turn's prompt (SRS-FR-218). */
export function AnswerFooter({ turn, onToTop }: { turn: Turn; onToTop: () => void }) {
  const { outcome, label, copy } = useCopy(markdownOf(turn.answer));
  const time = localTime(turn.answer[turn.answer.length - 1]?.reply.time);
  const copyName = label ?? labels.chat.copyAnswer;
  return (
    <div className="sub flex items-center gap-1 text-[11px]">
      <button type="button" aria-label={copyName} title={copyName} onClick={copy} className={ICON_BTN}>
        {outcome === "copied" ? <Check {...ICON_SM} /> : <Copy {...ICON_SM} />}
      </button>
      {label && <span>{label}</span>}
      {time && <span>{time}</span>}
      <button type="button" aria-label={labels.chat.toTurnStart} title={labels.chat.toTurnStart} onClick={onToTop} className={ICON_BTN}>
        <ArrowUp {...ICON_SM} />
      </button>
    </div>
  );
}
