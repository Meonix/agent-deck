/** Pieces the Account Card and the Máy này card share, so the two stay alike (design cr027). */

export const CARD = "mx-2 shrink-0 rounded-tile bg-muted px-3 text-[13px] text-foreground";
export const CARD_BODY = "border-t border-border/50 py-1";
export const CARD_ROW = "flex min-h-9 items-center gap-3 rounded-tile";
export const CARD_NAME = "w-12 shrink-0";
const FULL = 100;

/** The whole row takes the warning colour (SRS-FR-244, SRS-FR-252). */
export const warnRow = (warn: boolean) => (warn ? "usage-warn px-2" : "");

export function UsageBar({ percent, label, className = "" }: { percent: number; label?: string; className?: string }) {
  return (
    <span
      role="progressbar"
      aria-label={label}
      aria-valuemin={0}
      aria-valuemax={FULL}
      aria-valuenow={Math.round(percent)}
      className={`usage-bar h-1.5 overflow-hidden rounded-full ${className}`}
    >
      <span className="block h-full rounded-full bg-current" style={{ width: `${Math.min(FULL, percent)}%` }} />
    </span>
  );
}
