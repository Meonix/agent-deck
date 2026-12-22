import { useEffect, useState } from "react";
import type { SessionState } from "../api/sessions";
import { type Activity, activityParts } from "./chatState";
import { formatElapsed } from "./chatTurns";

const NONE: Activity = {
  tool: null,
  arg: null,
  toolStartedAt: null,
  toolsMore: 0,
  context: null,
  shells: 0,
  subagents: 0,
  agents: [],
  monitors: 0,
  workflows: 0,
};

// SRS-FR-152: the seconds count up while the tool runs.
const TICK_MS = 1000;

function useNow(ticking: boolean): number {
  const [now, setNow] = useState(() => Date.now());
  useEffect(() => {
    if (!ticking) return;
    setNow(Date.now());
    const timer = setInterval(() => setNow(Date.now()), TICK_MS);
    return () => clearInterval(timer);
  }, [ticking]);
  return now;
}

/** What a running session is doing, or the background work left after its turn, under the Chat log (SRS-FR-152, SRS-FR-189). */
export function ActivityBar({ state, activity }: { state: SessionState; activity: Activity | null }) {
  const known = activity ?? NONE;
  const running = state === "Running";
  // No tool runs and no subagent row shows between turns, whatever the last snapshot said.
  const tool = running ? known.tool : null;
  const agents = running ? known.agents : [];
  const now = useNow((tool !== null && known.toolStartedAt !== null) || agents.some((agent) => agent.startedAt !== null));
  if (!running && state !== "Background") return null;
  const counts = activityParts(known, !running);
  const seconds = known.toolStartedAt === null ? null : Math.max(0, Math.floor((now - known.toolStartedAt) / 1000));
  return (
    <div role="status" className="sub flex shrink-0 flex-col px-3 text-[11px]">
      <div className="flex h-7 items-center gap-3">
        <span className="dot dot-busy" />
        {tool && (
          <span data-tool className="min-w-0 truncate">
            {tool}
            {known.arg && (
              <>
                {" "}
                <span className="font-mono">{known.arg}</span>
              </>
            )}
            {seconds !== null && ` · ${seconds}s`}
            {known.toolsMore > 0 && ` · +${known.toolsMore}`}
          </span>
        )}
        <span className="flex-1" />
        {/* The gap parts the two sides on screen; a reader hears the SRS wording. */}
        {tool && counts.length > 0 && <span className="sr-only"> · </span>}
        {counts.length > 0 && <span className="shrink-0 whitespace-nowrap">{counts.join(" · ")}</span>}
      </div>
      {agents.map((agent) => (
        <div key={agent.id} data-agent className="-mt-1 flex h-6 min-w-0 items-center pl-5">
          <span className="min-w-0 truncate">
            {agent.type}
            {agent.description && ` ${agent.description}`}
            {agent.startedAt !== null && ` · ${formatElapsed(now - agent.startedAt)}`}
          </span>
        </div>
      ))}
    </div>
  );
}
