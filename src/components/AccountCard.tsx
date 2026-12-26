import { useState } from "react";
import { ChevronRight } from "./icons";
import type { Usage, UsageView, UsageWindow } from "../api/sessions";
import { labels } from "../labels";
import { CARD, CARD_BODY, CARD_NAME, CARD_ROW, UsageBar, warnRow } from "./cardParts";
import { ICON } from "./icon";
import { resetText } from "./usageReset";
import { profileName, type ProfilesState } from "./useProfiles";

const FOCUS = "focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring";

/** The Account Card at the Sidebar foot: the active profile, which opens the profile list (SRS-FR-234), and its limits (SRS-FR-244). */
export function AccountCard({ profiles, usage, onOpen }: { profiles: ProfilesState; usage: UsageView | null; onOpen(): void }) {
  const active = profiles.listing?.active;
  return (
    <div className={CARD}>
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
    <div role="group" aria-label={labels.usageTitle} className={CARD_BODY}>
      {rows.length === 0 && <div className="flex min-h-9 items-center text-muted-foreground">{labels.usageNoData}</div>}
      {rows.map(([window, u]) => (
        <div key={window}>
          <button
            aria-expanded={open === window}
            onClick={() => setOpen(open === window ? null : window)}
            className={`${CARD_ROW} w-full text-left ${warnRow(u.warn)} ${FOCUS}`}
          >
            <span className={CARD_NAME}>{labels.usageWindow(window)}</span>
            <UsageBar percent={u.percent} className="min-w-0 flex-1" />
            <span className="w-10 text-right font-semibold">{u.percent}%</span>
          </button>
          {open === window && <div className="pb-1 text-muted-foreground">{labels.usageResetsAt(resetText(window, u.resetsAt))}</div>}
        </div>
      ))}
    </div>
  );
}
