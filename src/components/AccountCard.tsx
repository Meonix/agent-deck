import { useState } from "react";
import { ChevronRight } from "./icons";
import type { Usage, UsageView, UsageWindow } from "../api/sessions";
import { labels } from "../labels";
import { ICON } from "./icon";
import { resetText } from "./usageReset";
import { profileName, type ProfilesState } from "./useProfiles";

const FOCUS = "focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring";

/** The Account Card at the Sidebar foot: the active profile, which opens the profile list (SRS-FR-234), and its limits (SRS-FR-244). */
export function AccountCard({ profiles, usage, onOpen }: { profiles: ProfilesState; usage: UsageView | null; onOpen(): void }) {
  const active = profiles.listing?.active;
  return (
    <div className="mx-2 shrink-0 rounded-tile bg-muted px-3 text-[13px] text-foreground">
      <button
        aria-label={labels.accountCard}
        onClick={onOpen}
        className={`flex min-h-10 w-full items-center gap-2 text-left hover:opacity-80 ${FOCUS}`}
      >
        <span aria-hidden="true" className="size-2.5 shrink-0 rounded-full bg-primary" />
        <span className="min-w-0 flex-1 truncate">{active === undefined ? labels.accountTitle : labels.profileLine(profileName({ id: active }), true)}</span>
        <ChevronRight {...ICON} />
      </button>
      {usage && <UsageRows usage={usage} />}
    </div>
  );
}

function UsageRows({ usage }: { usage: UsageView }) {
  const [open, setOpen] = useState<UsageWindow | null>(null);
  const rows = ([["five_hour", usage.fiveHour], ["week", usage.week]] as const).filter(
    (entry): entry is readonly [UsageWindow, Usage] => entry[1] !== null,
  );
  return (
    <div role="group" aria-label={labels.usageTitle} className="border-t border-border/50 py-1">
      {rows.length === 0 && <div className="flex min-h-9 items-center text-muted-foreground">{labels.usageNoData}</div>}
      {rows.map(([window, u]) => (
        <div key={window}>
          <button
            aria-expanded={open === window}
            onClick={() => setOpen(open === window ? null : window)}
            className={`flex min-h-9 w-full items-center gap-3 rounded-tile text-left ${u.warn ? "usage-warn px-2" : ""} ${FOCUS}`}
          >
            <span className="w-12 shrink-0">{labels.usageWindow(window)}</span>
            <span
              role="progressbar"
              aria-valuemin={0}
              aria-valuemax={100}
              aria-valuenow={u.percent}
              className="usage-bar h-1.5 min-w-0 flex-1 overflow-hidden rounded-full"
            >
              <span className="block h-full rounded-full bg-current" style={{ width: `${u.percent}%` }} />
            </span>
            <span className="w-10 text-right font-semibold">{u.percent}%</span>
          </button>
          {open === window && <div className="pb-1 text-muted-foreground">{labels.usageResetsAt(resetText(window, u.resetsAt))}</div>}
        </div>
      ))}
    </div>
  );
}
