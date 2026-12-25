import { useEffect, useRef, useState } from "react";
import { HOME_SHELL_ID, type SessionsClient, type ShellStream } from "../api/sessions";
import { labels } from "../labels";
import {
  dragHeight,
  HOME_TERMINAL_HEIGHT_KEY,
  keyHeight,
  MAX_HOME_TERMINAL_HEIGHT,
  MIN_HOME_TERMINAL_HEIGHT,
  storedHeight,
} from "./homeTerminalHeight";
import { SHELL_OPEN_SIZE, useShellTerminal } from "./PaneShell";
import type { TerminalAdapter, TerminalAdapterFactory } from "./TerminalPane";

type HomeShell = { adapter: TerminalAdapter; stream: ShellStream };

function readHeight(): number {
  try {
    return storedHeight(localStorage.getItem(HOME_TERMINAL_HEIGHT_KEY));
  } catch {
    return storedHeight(null);
  }
}

function storeHeight(height: number) {
  try {
    localStorage.setItem(HOME_TERMINAL_HEIGHT_KEY, String(height));
  } catch {
    // Not kept for the next launch; this one still has the height.
  }
}

export type HomeTerminalState = ReturnType<typeof useHomeTerminal>;

/** The Home Terminal: one shell in the home folder, kept running while hidden (SRS-FR-225 to SRS-FR-227). */
export function useHomeTerminal(client: SessionsClient, createTerminal: TerminalAdapterFactory) {
  // Every launch starts hidden with no shell.
  const [shown, setShown] = useState(false);
  const [shell, setShell] = useState<HomeShell | null>(null);
  const [failed, setFailed] = useState(false);
  const [height, setHeight] = useState(readHeight);
  // While the panel has the keyboard, no pane has it, so none keeps the Focus Outline (SRS-FR-087).
  const [hasFocus, setHasFocus] = useState(false);
  const toggleButton = useRef<HTMLButtonElement>(null);
  const panel = useRef<HTMLElement>(null);
  const opening = useRef(false);
  /** A line asked for before the shell opened, written once it has. */
  const queued = useRef<string | null>(null);

  const hide = () => {
    // A hidden panel cannot keep the keyboard (design D5).
    if (panel.current?.contains(document.activeElement)) toggleButton.current?.focus();
    setShown(false);
  };

  const start = async () => {
    if (opening.current) return;
    opening.current = true;
    const adapter = createTerminal();
    try {
      const { stream } = await client.openHomeShell(SHELL_OPEN_SIZE.cols, SHELL_OPEN_SIZE.rows);
      setShell({ adapter, stream });
      setFailed(false);
      setShown(true);
      const line = queued.current;
      queued.current = null;
      if (line !== null) void client.shellWrite(HOME_SHELL_ID, line);
      stream.onOutput((bytes) => adapter.write(bytes));
      stream.onExit(() => {
        hide();
        stream.dispose();
        adapter.dispose();
        setShell(null);
      });
    } catch (e) {
      adapter.dispose();
      queued.current = null;
      // "already_open": a second press got in before the first shell was rendered; that shell stays.
      if (e !== "already_open") {
        setFailed(true);
        setShown(true);
      }
    } finally {
      opening.current = false;
    }
  };

  // With no live shell, the press starts one; after a failure that is the retry.
  const toggle = () => {
    if (!shell) void start();
    else if (shown) hide();
    else setShown(true);
  };

  /** Shows the panel and runs `line` in its shell, starting the shell first when there is none (SRS-FR-235). */
  const run = (line: string) => {
    setShown(true);
    if (shell) {
      void client.shellWrite(HOME_SHELL_ID, `${line}\r`);
      return;
    }
    queued.current = `${line}\r`;
    void start();
  };

  const resize = (next: number) => {
    if (next === height) return;
    setHeight(next);
    storeHeight(next);
  };

  return { shown, shell, failed, height, hasFocus, setHasFocus, toggle, run, resize, toggleButton, panel };
}

type Props = {
  home: HomeTerminalState;
  client: SessionsClient;
  textSize: number;
  /** A maximized pane is drawn over the panel; keep keyboard focus out of it. */
  covered: boolean;
};

/** The panel under the Pane Grid; hidden rather than unmounted, so the terminal keeps its buffer (design D4). */
export function HomeTerminal({ home, client, textSize, covered }: Props) {
  const { shown, shell, height, resize, panel, setHasFocus } = home;
  return (
    <section
      ref={panel}
      aria-label={labels.terminal}
      hidden={!shown}
      inert={covered}
      onFocus={() => setHasFocus(true)}
      onBlur={(e) => {
        if (!e.currentTarget.contains(e.relatedTarget)) setHasFocus(false);
      }}
      style={{ height: `${height}vh` }}
      className="flex shrink-0 flex-col overflow-hidden rounded-card bg-surface"
    >
      <HeightEdge height={height} onResize={resize} />
      {shell ? (
        <HomeShellArea adapter={shell.adapter} client={client} shown={shown} textSize={textSize} />
      ) : (
        <div className="mx-2 mb-2 callout-err px-3 py-1.5 text-xs">{labels.shellFailed}</div>
      )}
    </section>
  );
}

function HeightEdge({ height, onResize }: { height: number; onResize(height: number): void }) {
  const dragging = useRef(false);
  return (
    <div
      role="separator"
      aria-orientation="horizontal"
      aria-label={labels.resizeTerminal}
      aria-valuemin={MIN_HOME_TERMINAL_HEIGHT}
      aria-valuemax={MAX_HOME_TERMINAL_HEIGHT}
      aria-valuenow={height}
      tabIndex={0}
      onKeyDown={(e) => {
        const next = keyHeight(height, e.key);
        if (next === null) return;
        e.preventDefault();
        onResize(next);
      }}
      onPointerDown={(e) => {
        e.preventDefault();
        dragging.current = true;
        e.currentTarget.setPointerCapture?.(e.pointerId);
      }}
      onPointerMove={(e) => {
        // From the panel's bottom, which sits a canvas gap above the window's.
        const bottom = e.currentTarget.parentElement?.getBoundingClientRect().bottom ?? window.innerHeight;
        if (dragging.current) onResize(dragHeight(e.clientY, bottom, window.innerHeight));
      }}
      onPointerUp={(e) => {
        dragging.current = false;
        e.currentTarget.releasePointerCapture?.(e.pointerId);
      }}
      onPointerCancel={() => (dragging.current = false)}
      onLostPointerCapture={() => (dragging.current = false)}
      className="flex h-3 shrink-0 cursor-row-resize touch-none select-none justify-center pt-1 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-inset focus-visible:ring-ring"
    >
      <span className="h-1 w-10 rounded-full bg-border" />
    </div>
  );
}

type ShellAreaProps = { adapter: TerminalAdapter; client: SessionsClient; shown: boolean; textSize: number };

function HomeShellArea({ adapter, client, shown, textSize }: ShellAreaProps) {
  const box = useRef<HTMLDivElement>(null);
  const refit = useShellTerminal(adapter, client, HOME_SHELL_ID, box);

  useEffect(() => {
    refit.current?.();
  }, [refit, textSize]);

  // Showing gives the shell the keyboard; after the commit, as a hidden element cannot take focus.
  useEffect(() => {
    if (!shown) return;
    refit.current?.();
    adapter.focus();
  }, [adapter, refit, shown]);

  return (
    // Padding on a wrapper: FitAddon ignores the padding of the terminal's parent.
    <div className="flex flex-1 min-h-0 min-w-0 mx-2 mb-2 rounded-xl bg-term p-2">
      <div ref={box} className="flex-1 min-h-0 min-w-0" />
    </div>
  );
}
