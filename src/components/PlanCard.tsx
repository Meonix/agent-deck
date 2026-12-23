import { useId, useState } from "react";
import type { RequestAnswer } from "../api/sessions";
import { labels } from "../labels";
import { CARD, CARD_HEADING, CARD_INPUT } from "./cardStyles";
import { ReplyView } from "./MessageView";

export type PlanAnswer = Extract<RequestAnswer, { plan: string }>;

/** Mirrors MAX_FEEDBACK_CHARS in src-tauri/src/permission.rs. */
const MAX_FEEDBACK_CHARS = 4000;

type Props = {
  /** Null when not all of a plan read off the screen is there. */
  plan: string | null;
  busy?: boolean;
  /** False for a plan read off the screen, whose auto mode item the app does not read. */
  offerAuto?: boolean;
  onAnswer(answer: PlanAnswer): void;
};

/** An ExitPlanMode request above the Composer (SRS-FR-167). */
export function PlanCard({ plan, busy = false, offerAuto = true, onAnswer }: Props) {
  const [feedback, setFeedback] = useState("");
  const headingId = useId();
  const message = feedback.trim();
  return (
    <div role="group" aria-labelledby={headingId} className={CARD}>
      <div id={headingId} className={CARD_HEADING}>
        {labels.planHeading}
      </div>
      {plan === null ? (
        <div className="sub text-[12px]">{labels.planInTerm}</div>
      ) : (
        <div className="max-h-60 overflow-auto [&>.md-body]:max-w-full">
          <ReplyView text={plan} />
        </div>
      )}
      <input
        type="text"
        aria-label={labels.planFeedback}
        placeholder={labels.planFeedback}
        maxLength={MAX_FEEDBACK_CHARS}
        value={feedback}
        onChange={(e) => setFeedback(e.target.value)}
        className={CARD_INPUT}
      />
      <div className="card-actions">
        <button type="button" disabled={busy || message === ""} onClick={() => onAnswer({ plan: "feedback", message })} className="outline-btn px-3 py-1">
          {labels.feedback}
        </button>
        <button type="button" disabled={busy} onClick={() => onAnswer({ plan: "manual" })} className="allow px-3 py-1">
          {labels.approveManual}
        </button>
        {offerAuto && (
          <button type="button" disabled={busy} onClick={() => onAnswer({ plan: "auto" })} className="allow px-3 py-1">
            {labels.approveAuto}
          </button>
        )}
      </div>
    </div>
  );
}
