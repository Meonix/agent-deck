import type { ReactNode } from "react";
import { labels } from "../labels";
import { CallImages, type ImageSource } from "./CallImages";
import { type Call, failedCount, groupSentence, type Step, type Thinking } from "./chatTurns";
import { ICON_SM } from "./icon";
import { Agent, ChevronRight, Edit, FilePlus, FileText, Search, Spinner, Terminal, Tool, type IconComponent } from "./icons";
import { ThinkingLine } from "./MessageView";

const FAMILY: Record<string, IconComponent> = {
  Read: FileText,
  Edit: Edit,
  MultiEdit: Edit,
  Write: FilePlus,
  NotebookEdit: FilePlus,
  Bash: Terminal,
  Grep: Search,
  Glob: Search,
  WebFetch: Search,
  WebSearch: Search,
  Agent: Agent,
  Task: Agent,
};

const iconOf = (call: Call) => FAMILY[call.name] ?? Tool;

/** Which lines are open, kept above the rows, which virtua mounts and unmounts as they scroll. */
export type Opening = {
  open: ReadonlySet<string>;
  /** Opens or closes all the keys, by whether the first is open. */
  toggle: (...keys: string[]) => void;
  /** Without it a result's images are not shown. */
  images?: ImageSource;
};

function Line({ icon: Icon, open, onToggle, running, children }: { icon: IconComponent; open: boolean; onToggle: () => void; running: boolean; children: ReactNode }) {
  return (
    <button
      type="button"
      aria-expanded={open}
      onClick={onToggle}
      className="tool flex w-full min-w-0 items-center gap-2 py-1 pl-3 text-left text-[12px] hover:text-foreground focus-visible:outline-2 focus-visible:outline-offset-[-2px] focus-visible:outline-[var(--ring)]"
    >
      <Icon {...ICON_SM} className="shrink-0" />
      <span className="min-w-0 truncate">{children}</span>
      {running && (
        <>
          {" "}
          <span className="sr-only">{labels.toolRunning}</span>
          <Spinner {...ICON_SM} className="shrink-0 animate-spin" />
        </>
      )}
      <ChevronRight {...ICON_SM} className={`shrink-0 transition-transform ${open ? "rotate-90" : ""}`} />
    </button>
  );
}

function CallLine({ call, thinking = [], open, toggle, images, blockKey }: Opening & { call: Call; thinking?: Thinking[]; blockKey?: string }) {
  const shown = open.has(call.key);
  const result = call.result;
  // An image result with no text has nothing to say above its images.
  const imagesOnly = images !== undefined && (result?.images ?? 0) > 0 && result?.text === "";
  return (
    <div className="min-w-0">
      <Line icon={iconOf(call)} open={shown} onToggle={() => (blockKey ? toggle(call.key, blockKey) : toggle(call.key))} running={result === null}>
        <span>{call.name}</span>
        {call.arg && (
          <>
            {" "}
            <span className="font-mono">{call.arg}</span>
          </>
        )}
      </Line>
      {shown && (
        <div className="ml-3 min-w-0 pl-3">
          {thinking.map((step) => (
            <ThinkingLine key={step.key} durationMs={step.durationMs} />
          ))}
          {result && !imagesOnly && (
            <pre className={`mt-1 max-h-80 overflow-auto font-mono text-[12px] leading-5 whitespace-pre-wrap break-words ${result.isError ? "w-err" : ""}`}>
              {result.text || labels.chat.emptyResult}
            </pre>
          )}
          {images && <CallImages call={call} source={images} />}
        </div>
      )}
    </div>
  );
}

/** What Claude did between two texts: one line for the group, or the call's own line when it is alone (SRS-FR-216). */
export function StepsView({ blockKey, steps, ...opening }: Opening & { blockKey: string; steps: readonly Step[] }) {
  const calls = steps.filter((step): step is Call => step.kind === "tool");
  const thinking = steps.filter((step): step is Thinking => step.kind === "thinking");
  if (calls.length === 0) return thinking.map((step) => <ThinkingLine key={step.key} durationMs={step.durationMs} />);
  // The group's key goes with the call's, so the call stays open when a second one joins it.
  if (calls.length === 1) return <CallLine call={calls[0]} thinking={thinking} blockKey={blockKey} {...opening} />;
  const shown = opening.open.has(blockKey);
  const failed = failedCount(calls);
  return (
    <div className="min-w-0">
      <Line icon={iconOf(calls[0])} open={shown} onToggle={() => opening.toggle(blockKey)} running={calls.some((call) => call.result === null)}>
        <span>{groupSentence(calls)}</span>
        {failed > 0 && (
          <>
            {" "}
            <span className="w-err font-medium">{labels.chat.errors(failed)}</span>
          </>
        )}
      </Line>
      {shown && (
        <div className="ml-3 min-w-0 pl-2">
          {steps.map((step) =>
            step.kind === "tool" ? <CallLine key={step.key} call={step} {...opening} /> : <ThinkingLine key={step.key} durationMs={step.durationMs} />,
          )}
        </div>
      )}
    </div>
  );
}
