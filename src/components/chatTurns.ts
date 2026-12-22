import { labels } from "../labels";
import type { ChatEntry } from "./chatState";

export type Prompt = Extract<ChatEntry, { kind: "prompt" }>;
export type Reply = Extract<ChatEntry, { kind: "reply" }>;
export type Call = Extract<ChatEntry, { kind: "tool" }>;
export type Thinking = Extract<ChatEntry, { kind: "thinking" }>;
export type Step = Call | Thinking;

export type TextBlock = { kind: "text"; key: string; reply: Reply };
/** Thinking and tool calls following each other, between two texts (SRS-FR-216). */
export type StepsBlock = { kind: "steps"; key: string; steps: Step[] };
export type Block = TextBlock | StepsBlock;

export type Turn = {
  key: string;
  /** Null for output that came before any prompt or after a turn end. */
  prompt: Prompt | null;
  blocks: Block[];
  /** The texts after the last block with a call; empty when the turn stops at a call. */
  answer: TextBlock[];
  /** The blocks that are not the answer. */
  before: Block[];
  finished: boolean;
  /** The duration Claude Code recorded, else prompt time to the last answer's time (SRS-FR-217). */
  durationMs: number | null;
};

const isBlank = (text: string) => text.trim() === "";

export const isWork = (block: Block) => block.kind === "steps" && block.steps.some((step) => step.kind === "tool");

export const callsOf = (block: Block): Call[] =>
  block.kind === "steps" ? block.steps.filter((step): step is Call => step.kind === "tool") : [];

function addStep(turn: Turn, step: Step) {
  const last = turn.blocks[turn.blocks.length - 1];
  if (last?.kind === "steps") last.steps.push(step);
  else turn.blocks.push({ kind: "steps", key: `steps:${step.key}`, steps: [step] });
}

function elapsed(from: string | undefined, to: string | undefined): number | null {
  if (from === undefined || to === undefined) return null;
  const ms = Date.parse(to) - Date.parse(from);
  return Number.isNaN(ms) || ms < 0 ? null : ms;
}

/** Reads the conversation as turns: a prompt, what Claude did and said, and how the turn ended (agent-deck-remote `turns.ts`). */
export function buildTurns(entries: readonly ChatEntry[]): Turn[] {
  const turns: Turn[] = [];
  const recorded = new Map<Turn, number>();
  let open: Turn | null = null;

  const start = (key: string, prompt: Prompt | null): Turn => {
    const turn: Turn = { key: `turn:${key}`, prompt, blocks: [], answer: [], before: [], finished: false, durationMs: null };
    turns.push(turn);
    return turn;
  };

  for (const entry of entries) {
    switch (entry.kind) {
      case "turnEnd":
        if (open) {
          open.finished = true;
          recorded.set(open, entry.durationMs);
        }
        open = null;
        break;
      case "prompt":
        if (isBlank(entry.text)) break;
        if (open) open.finished = true;
        open = start(entry.key, entry);
        break;
      case "reply":
        if (isBlank(entry.text)) break;
        (open ??= start(entry.key, null)).blocks.push({ kind: "text", key: entry.key, reply: entry });
        break;
      case "thinking":
      case "tool":
        addStep((open ??= start(entry.key, null)), entry);
    }
  }

  for (const turn of turns) {
    const lastWork = turn.blocks.reduce((last, block, index) => (isWork(block) ? index : last), -1);
    const isAnswer = (block: Block, index: number): block is TextBlock => index > lastWork && block.kind === "text";
    turn.answer = turn.blocks.filter(isAnswer);
    turn.before = turn.blocks.filter((block, index) => !isAnswer(block, index));
    const last = turn.answer[turn.answer.length - 1];
    turn.durationMs = recorded.get(turn) ?? elapsed(turn.prompt?.time, last?.reply.time);
  }
  return turns;
}

/** A finished turn folds its steps above its answer; one with no calls, no answer or no known time does not (SRS-FR-217). */
export const foldable = (turn: Turn): turn is Turn & { durationMs: number } =>
  turn.finished && turn.answer.length > 0 && turn.before.some(isWork) && turn.durationMs !== null;

type ToolKind = keyof typeof labels.chat.groupKinds;

const KIND_OF_TOOL: ReadonlyMap<string, ToolKind> = new Map([
  ["Bash", "command"],
  ["Read", "read"],
  ["Edit", "edit"],
  ["MultiEdit", "edit"],
  ["Write", "edit"],
  ["NotebookEdit", "edit"],
  ["Grep", "search"],
  ["Glob", "search"],
  ["WebSearch", "web"],
  ["WebFetch", "web"],
  ["Agent", "agent"],
  ["Task", "agent"],
]);

const kindOf = (name: string): ToolKind => KIND_OF_TOOL.get(name) ?? "other";

/** What a group of calls did, by kind in order of first use: "Chạy 3 lệnh, đọc 2 file" (SRS-FR-216). */
export function groupSentence(calls: readonly Call[]): string {
  const counted = new Map<ToolKind, Set<string>>();
  for (const call of calls) {
    const kind = kindOf(call.name);
    const isFile = kind === "read" || kind === "edit";
    const seen = counted.get(kind) ?? new Set<string>();
    counted.set(kind, seen.add(isFile && call.arg ? call.arg : call.id));
  }
  const sentence = [...counted].map(([kind, seen]) => labels.chat.groupKinds[kind](seen.size)).join(", ");
  return sentence.charAt(0).toUpperCase() + sentence.slice(1);
}

export const failedCount = (calls: readonly Call[]) => calls.filter((call) => call.result?.isError).length;

/** A call's own line: its tool and argument. */
export const toolLine = (call: Call) => (call.arg ? `${call.name} ${call.arg}` : call.name);

/** "45s", or "2m 10s" from a minute on (SRS-FR-217). */
export function formatElapsed(ms: number): string {
  const seconds = Math.max(0, Math.floor(ms / 1000));
  return seconds < 60 ? `${seconds}s` : `${Math.floor(seconds / 60)}m ${seconds % 60}s`;
}

// Thresholds from agent-deck-remote ContextRing.tsx, as SRS-FR-220 words them.
export function contextTone(percent: number): "ok" | "warn" | "full" {
  if (percent >= 80) return "full";
  if (percent >= 50) return "warn";
  return "ok";
}

/** "Đã nghĩ N giây", at least 1, or "Đã nghĩ" when the transcript gives no duration (SRS-FR-149). */
export const thinkingLabel = (durationMs?: number) =>
  labels.chat.thought(durationMs === undefined ? undefined : Math.max(1, Math.round(durationMs / 1000)));
