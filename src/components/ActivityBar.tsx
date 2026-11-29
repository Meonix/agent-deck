import type { SessionState } from "../api/sessions";
import { type Activity, activityParts } from "./chatState";

const NONE: Activity = { tool: null, arg: null, context: null, shells: 0, subagents: 0, monitors: 0, workflows: 0 };

const hasBackgroundWork = (a: Activity) => a.shells + a.subagents + a.monitors + a.workflows > 0;

/** What a running session is doing, or the background work an Idle one still has, under the Chat log (SRS-FR-152, SRS-FR-189). */
export function ActivityBar({ state, activity }: { state: SessionState; activity: Activity | null }) {
  const running = state === "Running";
  if (!running && !(state === "Idle" && activity && hasBackgroundWork(activity))) return null;
  // No tool runs between turns, whatever the last snapshot said.
  const a = running ? (activity ?? NONE) : { ...activity!, tool: null, arg: null };
  const counts = activityParts(a);
  return (
    <div role="status" className="sub flex h-7 shrink-0 items-center gap-3 px-3 text-[11px]">
      <span className={running ? "dot dot-busy" : "dot dot-ready"} />
      {a.tool && (
        <span className="min-w-0 truncate">
          {a.tool}
          {a.arg && (
            <>
              {" "}
              <span className="font-mono">{a.arg}</span>
            </>
          )}
        </span>
      )}
      <span className="flex-1" />
      {/* The gap parts the two sides on screen; a reader hears the SRS wording. */}
      {a.tool && counts.length > 0 && <span className="sr-only"> · </span>}
      {counts.length > 0 && (
        <span className="shrink-0 whitespace-nowrap">
          {counts.map((text, i) => (
            <span key={text}>
              {i > 0 && " · "}
              <span className={i === 0 && a.context !== null ? "ctx-ok" : undefined}>{text}</span>
            </span>
          ))}
        </span>
      )}
    </div>
  );
}
