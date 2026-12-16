import { labels } from "../labels";
import type { PillState, StatusPill } from "./statusHighlight";

const LOOK: Record<PillState, string> = {
  "Needs Approval": "status-pill-app",
  Error: "status-pill-err",
  Running: "status-pill-busy",
};

/** How many open sessions wait, failed or run, under the Sidebar title (SRS-FR-202). */
export function StatusPills({ pills }: { pills: StatusPill[] }) {
  if (pills.length === 0) return null;
  return (
    <ul aria-label={labels.statusPills} className="flex shrink-0 flex-wrap gap-1.5 px-4 pb-3">
      {pills.map(({ state, n }) => (
        <li key={state} className={`${LOOK[state]} flex h-7 items-center gap-1.5 whitespace-nowrap rounded-full px-3 text-xs font-semibold`}>
          <span aria-hidden="true" className="status-pill-dot size-2 rounded-full" />
          {labels.statusPill(n, state)}
        </li>
      ))}
    </ul>
  );
}
