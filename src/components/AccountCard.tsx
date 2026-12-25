import { ChevronRight } from "./icons";
import { labels } from "../labels";
import { ICON } from "./icon";
import { profileName, type ProfilesState } from "./useProfiles";

const FOCUS = "focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring";

/** The Account Card at the Sidebar foot: the active profile; choosing it opens the profile list (SRS-FR-234). */
export function AccountCard({ profiles, onOpen }: { profiles: ProfilesState; onOpen(): void }) {
  const active = profiles.listing?.active;
  return (
    <button
      aria-label={labels.accountCard}
      onClick={onOpen}
      className={`mx-2 flex min-h-10 shrink-0 items-center gap-2 rounded-tile bg-muted px-3 text-left text-[13px] text-foreground hover:opacity-80 ${FOCUS}`}
    >
      <span aria-hidden="true" className="size-2.5 shrink-0 rounded-full bg-primary" />
      <span className="min-w-0 flex-1 truncate">{active === undefined ? labels.accountTitle : labels.profileLine(profileName({ id: active }), true)}</span>
      <ChevronRight {...ICON} />
    </button>
  );
}
