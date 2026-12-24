import { labels } from "../labels";
import { BEST, OTHER, type NextStep } from "./nextSteps";

/** The next steps of Claude's last answer as buttons that hand their text to the Composer (SRS-FR-209). */
export function StepButtons({ steps, onStep }: { steps: readonly NextStep[]; onStep: (text: string) => void }) {
  return (
    <div role="group" aria-label={labels.nextSteps} className="flex flex-col items-start gap-2 py-1">
      {steps.map((step, index) => (
        <button
          key={index}
          type="button"
          className={`next-step ${step.best ? "next-step-best" : ""}`}
          // Pressing keeps the keyboard in the Composer.
          onMouseDown={(e) => e.preventDefault()}
          onClick={() => onStep(step.text)}
        >
          <span aria-hidden="true">{step.best ? BEST : OTHER}</span>
          <span className="min-w-0 break-words">{step.text}</span>
        </button>
      ))}
    </div>
  );
}
