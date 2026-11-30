import { labels } from "../labels";

/** Why a pane has no session although the user asked for one; only "code_mode_off" so far. */
export type StartError = "code_mode_off";

/** The error block of a Code Mode session resumed while Code Mode is off (SRS-FR-182). */
export function CodeModeBlocked() {
  return (
    <div className="callout-err p-4 space-y-1">
      <div className="text-[14px] font-medium">{labels.codeModeBlocked}</div>
      <div className="text-[12px]">{labels.codeModeBlockedHint}</div>
    </div>
  );
}
