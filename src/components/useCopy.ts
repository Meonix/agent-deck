import { useEffect, useRef, useState } from "react";
import { labels } from "../labels";

// SRS-FR-149 and SRS-FR-218: the outcome shows for 2 seconds.
const SHOWN_MS = 2000;
const OUTCOME = { copied: labels.chat.copied, failed: labels.chat.copyFailed } as const;

/** Copies `text`; `label` says how it went for a moment, and is null the rest of the time. */
export function useCopy(text: string) {
  const [outcome, setOutcome] = useState<keyof typeof OUTCOME | null>(null);
  const timer = useRef<ReturnType<typeof setTimeout>>(undefined);
  useEffect(() => () => clearTimeout(timer.current), []);
  const show = (next: keyof typeof OUTCOME) => {
    setOutcome(next);
    clearTimeout(timer.current);
    timer.current = setTimeout(() => setOutcome(null), SHOWN_MS);
  };
  const copy = async () => {
    try {
      await navigator.clipboard.writeText(text);
      show("copied");
    } catch {
      show("failed");
    }
  };
  return { outcome, label: outcome && OUTCOME[outcome], copy };
}
