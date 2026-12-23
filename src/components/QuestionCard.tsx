import { type Ref, useId, useImperativeHandle, useRef, useState } from "react";
import type { RequestQuestion } from "../api/sessions";
import { labels } from "../labels";
import { CARD, CARD_HEADING, CARD_INPUT } from "./cardStyles";

/** Moves the keyboard into the options, from where ↑/↓ choose. */
export type QuestionKeys = { enter(): void };

type Props = {
  /** The hook request's number; null for a question read off the screen (Code Mode). */
  n: number | null;
  questions: RequestQuestion[];
  busy?: boolean;
  /** One answer per question, in order. */
  onSend(answers: string[]): void;
  /** Absent where the question cannot be skipped from here. */
  onSkip?(): void;
  keysRef?: Ref<QuestionKeys>;
};

/** Mirrors MAX_ANSWER_CHARS in src-tauri/src/permission.rs. */
const MAX_ANSWER_CHARS = 2000;

/** `marked` holds option indexes: two options may share a label. */
type Choice = { marked: number[]; other: string };

/** SRS-FR-166: several choices in the order of the options, Khác… last, joined with ", ". */
function answerOf(question: RequestQuestion, { marked, other }: Choice): string {
  const typed = other.trim();
  if (!question.multiSelect) return typed !== "" ? typed : (question.options[marked[0]]?.label ?? "");
  const chosen = question.options.filter((_, i) => marked.includes(i)).map((o) => o.label);
  return (typed !== "" ? [...chosen, typed] : chosen).join(", ");
}

/** The app counts characters, not UTF-16 units. */
function fits(answer: string): boolean {
  return answer !== "" && [...answer].length <= MAX_ANSWER_CHARS;
}

/** The questions Claude Code asks, above the Composer (SRS-FR-166). */
export function QuestionCard({ n, questions, busy = false, onSend, onSkip, keysRef }: Props) {
  const headingId = useId();
  const [choices, setChoices] = useState<Choice[]>(() => questions.map(() => ({ marked: [], other: "" })));
  const change = (index: number, next: Choice) => setChoices((all) => all.map((c, at) => (at === index ? next : c)));
  const answers = questions.map((q, i) => answerOf(q, choices[i]));
  const complete = answers.every(fits);

  const first = useRef<HTMLDivElement>(null);
  useImperativeHandle(keysRef, () => ({
    enter() {
      const inputs = [...(first.current?.querySelectorAll("input") ?? [])];
      (inputs.find((r) => r.checked) ?? inputs[0])?.focus();
      // A typed Khác… stays: choosing an option would empty it.
      const [q, c] = [questions[0], choices[0]];
      if (q && !q.multiSelect && c.marked.length === 0 && c.other === "" && q.options[0]) change(0, { marked: [0], other: "" });
    },
  }));

  return (
    <div role="group" aria-labelledby={headingId} className={CARD}>
      <div id={headingId} className={CARD_HEADING}>
        {n === null ? labels.questionHeading : labels.questionNumber(n)}
      </div>
      <div className="flex max-h-72 flex-col gap-3 overflow-y-auto">
        {questions.map((question, index) => (
          <QuestionBlock
            key={question.question}
            question={question}
            choice={choices[index]}
            optionsRef={index === 0 ? first : undefined}
            onChange={(next) => change(index, next)}
          />
        ))}
      </div>
      <div className="card-actions">
        {onSkip && (
          <button type="button" disabled={busy} onClick={onSkip} className="outline-btn px-3 py-1">
            {labels.skip}
          </button>
        )}
        <button type="button" disabled={busy || !complete} onClick={() => onSend(answers)} className="allow px-3 py-1">
          {labels.send}
        </button>
      </div>
    </div>
  );
}

type BlockProps = {
  question: RequestQuestion;
  choice: Choice;
  optionsRef?: Ref<HTMLDivElement>;
  onChange(next: Choice): void;
};

function QuestionBlock({ question, choice, optionsRef, onChange }: BlockProps) {
  const textId = useId();
  const name = useId();
  const multi = question.multiSelect;
  const toggle = (index: number) =>
    onChange(
      multi
        ? { ...choice, marked: choice.marked.includes(index) ? choice.marked.filter((m) => m !== index) : [...choice.marked, index] }
        : { marked: [index], other: "" },
    );
  const type = (other: string) => onChange({ marked: !multi && other !== "" ? [] : choice.marked, other });

  return (
    <div role="group" aria-labelledby={textId} className="flex flex-col gap-1">
      {question.header !== "" && <span className="chip chip-app w-fit text-[11px]">{question.header}</span>}
      <div id={textId} className="font-medium">
        {question.question}
      </div>
      <div ref={optionsRef} role={multi ? undefined : "radiogroup"} aria-labelledby={multi ? undefined : textId} className="flex flex-col gap-1">
        {question.options.map((option, i) => {
          const on = choice.marked.includes(i);
          const descId = `${name}-${i}`;
          return (
            <label key={i} className={`flex cursor-pointer items-start gap-2 opt px-3 py-1.5 ${on ? "pick-on" : ""}`}>
              <input
                type={multi ? "checkbox" : "radio"}
                name={name}
                value={option.label}
                checked={on}
                aria-label={option.label}
                aria-describedby={option.description !== "" ? descId : undefined}
                // macOS WebKit does not focus a radio on click, and ↑/↓ only reach a focused one.
                onClick={(e) => e.currentTarget.focus()}
                onChange={() => toggle(i)}
                className="mt-0.5 accent-[var(--row-focus)]"
              />
              <span className="min-w-0 flex-1">
                <span className="block">{option.label}</span>
                {option.description !== "" && (
                  <span id={descId} className="sub block text-[12px]">
                    {option.description}
                  </span>
                )}
              </span>
            </label>
          );
        })}
      </div>
      <input
        type="text"
        aria-label={labels.other}
        placeholder={labels.other}
        maxLength={MAX_ANSWER_CHARS}
        value={choice.other}
        onChange={(e) => type(e.target.value)}
        className={CARD_INPUT}
      />
    </div>
  );
}
