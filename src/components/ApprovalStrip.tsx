import { Approval } from "./icons";
import { labels } from "../labels";
import { ICON } from "./icon";

/** The tool asking for permission, when known, and its command or file. */
export type Strip = {
  /** The hook request's number; absent for a dialog read off the screen (Code Mode, folder trust). */
  n?: number;
  tool: string | null;
  detail: string | null;
  /** Button words other than Cho phép / Từ chối, e.g. the folder trust dialog's. */
  allowLabel?: string;
  denyLabel?: string;
};

type Props = { strip: Strip; busy?: boolean; onAllow(): void; onDeny(): void };

const DETAIL = "max-h-20 min-w-0 overflow-y-auto whitespace-pre-wrap break-all font-mono";

/** A pending tool permission above the Composer (SRS-FR-163, SRS-FR-164). */
export function ApprovalStrip({ strip, busy = false, onAllow, onDeny }: Props) {
  return (
    <div role="group" aria-label={labels.permissionGroup} className="strip mx-3 mb-2 flex shrink-0 items-start gap-2 px-3 py-2 text-[13px]">
      <Approval {...ICON} className="mt-1 shrink-0" />
      {/* All of what is approved shows, its lines kept: up to four rows, then it scrolls. */}
      {strip.n !== undefined ? (
        <span className="flex min-w-0 flex-1 flex-col gap-0.5 leading-5 py-0.5">
          <b>{labels.needsApproval(strip.n, strip.tool ?? "")}</b>
          {strip.detail !== null && (
            <span title={strip.detail} className={DETAIL}>
              {strip.detail}
            </span>
          )}
        </span>
      ) : (
        <span className="flex min-w-0 flex-1 items-start gap-1 leading-5 py-0.5">
          {strip.tool && (
            <span className="shrink-0">
              <b>{strip.tool}</b> ·{" "}
            </span>
          )}
          <span title={strip.detail ?? undefined} className={`${DETAIL} flex-1`}>
            {strip.detail}
          </span>
        </span>
      )}
      <div className="strip-actions">
        <button type="button" disabled={busy} onClick={onDeny} className="deny shrink-0 px-3 py-1">
          {strip.denyLabel ?? labels.deny}
        </button>
        <button type="button" disabled={busy} onClick={onAllow} className="allow shrink-0 px-3 py-1">
          {strip.allowLabel ?? labels.allow}
        </button>
      </div>
    </div>
  );
}
