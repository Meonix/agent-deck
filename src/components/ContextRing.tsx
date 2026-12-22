import { contextTone } from "./chatTurns";

const FULL = 100;
const RING_PX = 16;
const STROKE_PX = 2;
const CENTER_PX = RING_PX / 2;
const RADIUS_PX = CENTER_PX - STROKE_PX / 2;

/** The share of context used, as a ring and its percentage (SRS-FR-220). */
export function ContextRing({ percent }: { percent: number }) {
  const shown = Math.floor(percent);
  const filled = Math.min(Math.max(shown, 0), FULL);
  const circle = { cx: CENTER_PX, cy: CENTER_PX, r: RADIUS_PX, fill: "none", strokeWidth: STROKE_PX };
  return (
    <span className={`ctx-ring ctx-${contextTone(shown)} inline-flex shrink-0 items-center gap-1 text-[11px] tabular-nums`}>
      <svg aria-hidden="true" width={RING_PX} height={RING_PX} className="-rotate-90">
        <circle {...circle} className="ctx-track" />
        {filled > 0 && <circle {...circle} data-filled={filled} pathLength={FULL} strokeDasharray={`${filled} ${FULL}`} strokeLinecap="round" />}
      </svg>
      {`${shown}%`}
    </span>
  );
}
