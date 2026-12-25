import { useEffect, useRef, useState } from "react";
import type { SessionsClient, Usage, UsageView } from "../api/sessions";
import { labels } from "../labels";
import { useToast } from "./Toast";
import { resetText } from "./usageReset";

const current = (u: Usage | null) => (u && u.resetsAt * 1000 > Date.now() ? u : null);

/** The active profile's limits; `null` until the first answer. Warnings become toasts (SRS-FR-241, SRS-FR-243). */
export function useUsage(client: SessionsClient): UsageView | null {
  const [view, setView] = useState<UsageView | null>(null);
  const [listening, setListening] = useState(false);
  const [asked, setAsked] = useState(0);
  // Counts events, so an answer asked for before one is dropped as older.
  const events = useRef(0);
  const showToast = useToast();

  useEffect(() => {
    let alive = true;
    let off: (() => void) | undefined;
    client
      .onUsage((event) => {
        if (!alive) return;
        events.current += 1;
        setView(event.view);
        const warned = event.warnings.map((w) => labels.usageWarning(w.window, w.percent, resetText(w.window, w.resetsAt)));
        if (warned.length > 0) showToast(warned.join(". "));
      })
      .then(
        (unlisten) => (alive ? (off = unlisten) : unlisten()),
        () => {},
      )
      .finally(() => alive && setListening(true));
    return () => {
      alive = false;
      off?.();
    };
  }, [client, showToast]);

  useEffect(() => {
    if (!listening) return;
    let alive = true;
    const seen = events.current;
    client.usage().then((next) => alive && events.current === seen && setView(next), () => {});
    return () => void (alive = false);
  }, [client, listening, asked]);

  const shown = view && { fiveHour: current(view.fiveHour), week: current(view.week) };
  // The backend drops a window whose reset time passed; ask again then.
  const nextReset = Math.min(...[shown?.fiveHour, shown?.week].map((u) => u?.resetsAt ?? Infinity));
  useEffect(() => {
    if (!Number.isFinite(nextReset)) return;
    const timer = setTimeout(() => setAsked((n) => n + 1), Math.max(0, nextReset * 1000 - Date.now()) + 500);
    return () => clearTimeout(timer);
  }, [nextReset]);

  return shown;
}
