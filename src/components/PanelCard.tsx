import { useEffect, useLayoutEffect, useRef, useState } from "react";
import { PANEL_KEYS, type Panel, type PanelKey, type PanelOutcome, type SessionsClient } from "../api/sessions";
import { labels } from "../labels";

const SHOWN: Partial<Record<PanelKey, string>> = { up: "↑", down: "↓", left: "←", right: "→" };

const REFUSED: Record<PanelOutcome, string | null> = {
  taken: null,
  gone: null,
  changed: labels.panelChanged,
  failed: labels.panelFailed,
};

/** Less than a whole view, so the last lines read stay on screen. */
const SCROLL_SHARE = 0.8;
const SCROLL_DIRECTION: Partial<Record<PanelKey, 1 | -1>> = { up: -1, down: 1 };

// Taking focus on press would move the keyboard out of the Composer.
const keepFocus = (event: { preventDefault: () => void }) => event.preventDefault();

/**
 * The command panel Claude Code draws over its input bar, above the Composer in the approval yellow. The panel never
 * reaches the transcript, so without this Chat would show nothing while Claude Code waits on it (SRS-FR-221).
 */
export function PanelCard({ panel: { text, keys }, paneId, client }: { panel: Panel; paneId: string; client: SessionsClient }) {
  const pre = useRef<HTMLPreElement>(null);
  const [overflows, setOverflows] = useState(false);
  const [refusal, setRefusal] = useState<string | null>(null);
  const lastPress = useRef(0);

  const measure = () => {
    if (pre.current) setOverflows(pre.current.scrollHeight > pre.current.clientHeight);
  };
  useLayoutEffect(measure, [text]);
  // A refusal speaks of the panel pressed on; once the text changes it no longer applies.
  useEffect(() => setRefusal(null), [text]);
  useEffect(() => {
    window.addEventListener("resize", measure);
    return () => window.removeEventListener("resize", measure);
  }, []);

  const scrolls = (key: PanelKey) => overflows && !keys.includes(key) && SCROLL_DIRECTION[key] !== undefined;
  const press = async (key: PanelKey) => {
    const direction = SCROLL_DIRECTION[key];
    if (scrolls(key) && direction && pre.current) {
      pre.current.scrollTop = Math.max(0, pre.current.scrollTop + direction * SCROLL_SHARE * pre.current.clientHeight);
      return;
    }
    const press = ++lastPress.current;
    const outcome = await client.pressPanel(paneId, key, text);
    if (press === lastPress.current) setRefusal(REFUSED[outcome]);
  };

  return (
    <div role="group" aria-label={labels.panelGroup} className="strip mx-3 mb-2 flex shrink-0 flex-col gap-2 px-3 py-2 text-[13px]">
      <pre ref={pre} className="max-h-[40vh] overflow-auto whitespace-pre font-mono text-[12px] leading-5">
        {text}
      </pre>
      {refusal && (
        <p role="alert" className="callout-err m-0 px-3 py-2">
          {refusal}
        </p>
      )}
      <div className="strip-actions flex-wrap self-end">
        {PANEL_KEYS.filter((key) => keys.includes(key) || scrolls(key)).map((key) => (
          <button
            key={key}
            type="button"
            aria-label={labels.panelKeys[key]}
            title={labels.panelKeys[key]}
            onPointerDown={keepFocus}
            onClick={() => void press(key)}
            className={`${key === "close" ? "allow" : "deny"} shrink-0 px-3 py-1`}
          >
            {SHOWN[key] ?? labels.panelKeys[key]}
          </button>
        ))}
      </div>
    </div>
  );
}
