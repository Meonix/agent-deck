export interface NextStep {
  text: string;
  /** Marked `★`: the one Claude recommends. */
  best: boolean;
}

const LABEL = /^(\s*)(\*\*|)(?:Recommend|Tiếp theo)\2\s{2,}(.*)$/;
export const BEST = "★";
export const OTHER = "○";
/** How a finished flow says there is nothing left to pick. */
const STOP = /^Dừng(?: —|,)/;

const indentOf = (line: string) => line.length - line.trimStart().length;

/** The steps Claude's answer names under its last label that holds any, in text or in a code block (agent-deck-remote nextSteps). */
export function nextSteps(answer: string): NextStep[] {
  let found: NextStep[] = [];
  let steps: NextStep[] = [];
  let labelIndent: number | null = null;
  for (const line of answer.split(/\r?\n/)) {
    const label = LABEL.exec(line);
    if (label) {
      labelIndent = label[1].length;
      steps = [];
    } else if (labelIndent === null || line.trim() === "" || indentOf(line) <= labelIndent) {
      labelIndent = null;
      continue;
    }
    const content = (label ? label[3] : line).trim();
    const marker = [BEST, OTHER].find((mark) => content.startsWith(mark));
    if (marker) {
      steps.push({ text: content.slice(marker.length).trim(), best: marker === BEST });
      found = steps;
    } else if (steps.length > 0) {
      steps[steps.length - 1].text += ` ${content}`;
    }
  }
  return found.filter((step) => step.text !== "" && !STOP.test(step.text));
}
