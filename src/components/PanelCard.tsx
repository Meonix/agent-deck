import { useEffect, useState } from "react";
import type { SessionsClient } from "../api/sessions";
import { labels } from "../labels";
import { panelText } from "./screenPanel";
import type { TerminalAdapter } from "./TerminalPane";

/** How far into the scrollback a panel taller than the pane is followed up to its top. */
const PANEL_REACH = 200;

const KEYS = { up: "\x1b[A", down: "\x1b[B", close: "\x1b" } as const;
type PanelKey = keyof typeof KEYS;

/** The panel Claude Code draws over its input bar (`/btw`, `/usage`), read off the screen per frame; null when none shows. */
export function usePanel(adapter: TerminalAdapter | null, ended: boolean): string | null {
  const [text, setText] = useState<string | null>(null);
  useEffect(() => {
    if (!adapter || ended) {
      setText(null);
      return;
    }
    const refresh = () => setText(panelText(adapter.screen(PANEL_REACH)));
    refresh();
    let frame = 0;
    const stop = adapter.onScreenChange(() => {
      frame ||= requestAnimationFrame(() => {
        frame = 0;
        refresh();
      });
    });
    return () => {
      stop();
      cancelAnimationFrame(frame);
    };
  }, [adapter, ended]);
  return text;
}

/**
 * The `/btw` or `/usage` panel above the Composer, in the approval yellow as agent-deck-remote shows it. The panel
 * never reaches the transcript, so without this Chat would show nothing while Claude Code waits on it.
 */
export function PanelCard({ text, paneId, client }: { text: string; paneId: string; client: SessionsClient }) {
  const press = (key: PanelKey) => void client.write(paneId, KEYS[key]).catch(() => {});
  return (
    <div role="group" aria-label={labels.panelGroup} className="strip mx-3 mb-2 flex shrink-0 flex-col gap-2 px-3 py-2 text-[13px]">
      <pre className="max-h-[40vh] overflow-auto whitespace-pre font-mono text-[12px] leading-5">{text}</pre>
      <div className="strip-actions self-end">
        <button type="button" aria-label={labels.panelUp} title={labels.panelUp} onClick={() => press("up")} className="deny shrink-0 px-3 py-1">
          ↑
        </button>
        <button type="button" aria-label={labels.panelDown} title={labels.panelDown} onClick={() => press("down")} className="deny shrink-0 px-3 py-1">
          ↓
        </button>
        <button type="button" onClick={() => press("close")} className="allow shrink-0 px-3 py-1">
          {labels.panelClose}
        </button>
      </div>
    </div>
  );
}
