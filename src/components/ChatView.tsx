import { type ReactNode, useLayoutEffect, useMemo, useRef, useState } from "react";
import { VList, type VListHandle } from "virtua";
import type { ChatImage } from "../api/sessions";
import { labels } from "../labels";
import type { ImageSource } from "./CallImages";
import type { ChatState } from "./chatState";
import { type Block, buildTurns, foldable, type Turn } from "./chatTurns";
import { ICON } from "./icon";
import { Alert, ArrowDown } from "./icons";
import { ImageViewer } from "./ImageViewer";
import { PromptView, ReplyView } from "./MessageView";
import { nextSteps } from "./nextSteps";
import { StepButtons } from "./StepButtons";
import { StepsView } from "./StepsView";
import { AnswerFooter, TurnLine } from "./TurnLines";

// SRS-FR-219: within this distance of its end the list counts as at its end and follows new entries.
const FOLLOW_PX = 24;

type Row = { key: string; turn: string; node: ReactNode; startsTurn?: boolean };

const NONE: ReadonlySet<string> = new Set();

/** The conversation of a pane's session as turns, drawing only the rows in view (SRS-FR-149, SRS-FR-216 to SRS-FR-219). */
type Props = {
  chat: ChatState;
  started?: boolean;
  /** Reads one image of a tool result (SRS-FR-222); without it images are not shown. */
  loadImage?: (toolUseId: string, index: number) => Promise<ChatImage>;
  /** Takes the text of a next-step button (SRS-FR-209); without it no button is shown. */
  onStep?: (text: string) => void;
  /** False while the session runs or a request is open: the buttons wait. */
  stepsOpen?: boolean;
};

/** Rows leave the list as they scroll away; an image read once is not read again unless it failed. */
function cached(load: (toolUseId: string, index: number) => Promise<ChatImage>) {
  const seen = new Map<string, Promise<ChatImage>>();
  return (toolUseId: string, index: number) => {
    const key = `${toolUseId}:${index}`;
    const hit = seen.get(key);
    if (hit) return hit;
    const read = load(toolUseId, index).then((image) => {
      if (!image.ok && image.reason === "failed") seen.delete(key);
      return image;
    });
    read.catch(() => seen.delete(key));
    seen.set(key, read);
    return read;
  };
}

export function ChatView({ chat, started = true, loadImage, onStep, stepsOpen = true }: Props) {
  const list = useRef<VListHandle>(null);
  const pinned = useRef(true);
  const checking = useRef<number | null>(null);
  const [away, setAway] = useState(false);
  const [open, setOpen] = useState(NONE);
  const turns = useMemo(() => buildTurns(chat.items), [chat.items]);
  const [viewing, setViewing] = useState<{ url: string; name: string } | null>(null);
  const images = useMemo<ImageSource | undefined>(() => loadImage && { load: cached(loadImage), view: (url, name) => setViewing({ url, name }) }, [loadImage]);

  // A turn that finishes while the user reads above keeps its shape, so the text does not move under them.
  const [held, setHeld] = useState(NONE);
  const newest = turns[turns.length - 1];
  const live = newest && !newest.finished ? newest.key : null;
  const [wasLive, setWasLive] = useState(live);
  if (wasLive !== live) {
    setWasLive(live);
    if (wasLive !== null && away) setHeld(new Set([...held, wasLive]));
  }

  // virtua keeps heights by row number, so after rows are put in between its total is wrong until they are measured
  // again; the place is read two frames after the last change of a height (agent-deck-remote ChatList).
  const checkPlace = () => {
    if (checking.current !== null) cancelAnimationFrame(checking.current);
    checking.current = requestAnimationFrame(() => {
      checking.current = requestAnimationFrame(() => {
        checking.current = null;
        onScroll();
      });
    });
  };

  const toggle = (...keys: string[]) => {
    if (!open.has(keys[0])) pinned.current = false;
    setOpen((now) => new Set(now.has(keys[0]) ? [...now].filter((key) => !keys.includes(key)) : [...now, ...keys]));
    checkPlace();
  };

  const blockRow = (turn: Turn) => (block: Block): Row => ({
    key: block.key,
    turn: turn.key,
    node: block.kind === "text" ? <ReplyView text={block.reply.text} quotable /> : <StepsView blockKey={block.key} steps={block.steps} open={open} toggle={toggle} images={images} />,
  });

  const stepsRow = (turn: Turn): Row[] => {
    if (!onStep || !stepsOpen || turn !== newest) return [];
    const steps = nextSteps(turn.answer.map((block) => block.reply.text).join("\n"));
    return steps.length > 0 ? [{ key: `steps:${turn.key}`, turn: turn.key, node: <StepButtons steps={steps} onStep={onStep} /> }] : [];
  };

  const turnRows = (turn: Turn): Row[] => {
    const prompt: Row[] = turn.prompt ? [{ key: turn.key, turn: turn.key, node: <PromptView text={turn.prompt.text} />, startsTurn: true }] : [];
    const toRow = blockRow(turn);
    if (!turn.finished || held.has(turn.key) || turn.answer.length === 0) return [...prompt, ...turn.blocks.map(toRow)];
    const footer: Row = { key: `answer:${turn.key}`, turn: turn.key, node: <AnswerFooter turn={turn} onToTop={() => toTop(turn.key)} /> };
    const below = [footer, ...stepsRow(turn)];
    if (!foldable(turn)) return [...prompt, ...turn.blocks.map(toRow), ...below];
    const line = `line:${turn.key}`;
    return [
      ...prompt,
      { key: line, turn: turn.key, node: <TurnLine durationMs={turn.durationMs} open={open.has(line)} onToggle={() => toggle(line)} /> },
      ...(open.has(line) ? turn.before.map(toRow) : []),
      ...turn.answer.map(toRow),
      ...below,
    ];
  };

  const rows = turns.flatMap(turnRows);
  const latest = useRef(rows);
  latest.current = rows;

  const toBottom = () => {
    const count = latest.current.length;
    if (count > 0) list.current?.scrollToIndex(count - 1, { align: "end" });
  };

  const toTop = (turnKey: string) => {
    pinned.current = false;
    list.current?.scrollToIndex(latest.current.findIndex((row) => row.turn === turnKey), { align: "start" });
    // At the end nothing scrolls, so no scroll event would pin the list again.
    checkPlace();
  };

  const toNewest = () => {
    pinned.current = true;
    setAway(false);
    toBottom();
  };

  useLayoutEffect(() => {
    if (pinned.current) toBottom();
  }, [rows.length]);

  const onResize = () => {
    if (checking.current !== null) checkPlace();
    if (pinned.current) toBottom();
  };

  const onScroll = () => {
    const handle = list.current;
    if (!handle) return;
    const near = handle.scrollSize - handle.scrollOffset - handle.viewportSize <= FOLLOW_PX;
    if (near && checking.current !== null) return;
    pinned.current = near;
    setAway(!near);
    if (near) setHeld(NONE);
  };

  return (
    <div className="relative flex min-h-0 flex-1 flex-col">
      <div
        role="log"
        aria-label={labels.chatLog}
        aria-live="polite"
        aria-busy={chat.loading || undefined}
        tabIndex={-1}
        className="flex min-h-0 flex-1 flex-col text-[13px] text-foreground outline-none"
      >
        {!started ? (
          <div className="p-4 font-mono text-xs leading-5">
            <div>{labels.startFailed}</div>
            <div className="mt-5">{labels.startFailedHint}</div>
          </div>
        ) : chat.unreadable ? (
          <div className="m-4 callout-err px-3 py-2 text-[12px] flex gap-2">
            <Alert {...ICON} />
            {labels.chatUnreadable}
          </div>
        ) : chat.loading ? (
          <div className="flex flex-col gap-3 p-4">
            <div className="skel self-end h-8 w-1/2 rounded-[15px]" />
            <div className="skel h-3 w-3/4 rounded" />
            <div className="skel h-3 w-2/3 rounded" />
            <div className="skel h-3 w-1/2 rounded" />
          </div>
        ) : rows.length > 0 ? (
          <VList ref={list} className="min-h-0 flex-1" onScroll={onScroll} onResize={onResize}>
            {rows.map((row) => (
              <div key={row.key} className={`min-w-0 px-4 ${row.startsTurn ? "pt-3 pb-1.5" : "py-1"}`}>
                {row.node}
              </div>
            ))}
          </VList>
        ) : null}
      </div>
      {viewing && <ImageViewer src={viewing.url} name={viewing.name} onClose={() => setViewing(null)} />}
      {away && (
        <button
          type="button"
          aria-label={labels.chat.toNewest}
          title={labels.chat.toNewest}
          onClick={toNewest}
          className="to-newest absolute right-3 bottom-3 flex size-8 items-center justify-center rounded-full"
        >
          <ArrowDown {...ICON} />
        </button>
      )}
    </div>
  );
}
