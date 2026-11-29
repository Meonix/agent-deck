import type { SessionsClient } from "../api/sessions";
import { barText } from "./inputReady";
import type { TerminalAdapter } from "./TerminalPane";

/** How long a stop waits for Claude Code to show its idle box again. */
const STOP_WAIT_MS = 3000;
/** The box is read once more after it first shows, as the stopped prompt may be drawn a frame later. */
const SETTLE_MS = 150;

/** The text in Claude Code's idle box once the turn has stopped; null if it does not show within STOP_WAIT_MS. */
function idleBarText(adapter: TerminalAdapter): Promise<string | null> {
  return new Promise((resolve) => {
    let done = false;
    let settle = 0;
    const finish = (text: string | null) => {
      if (done) return;
      done = true;
      clearTimeout(timer);
      clearTimeout(settle);
      stop();
      resolve(text);
    };
    const check = () => {
      if (settle || barText(adapter.screen(), adapter.cols()) === null) return;
      settle = window.setTimeout(() => finish(barText(adapter.screen(), adapter.cols())), SETTLE_MS);
    };
    const timer = window.setTimeout(() => finish(null), STOP_WAIT_MS);
    const stop = adapter.onScreenChange(check);
    check();
  });
}

/**
 * Once Esc has gone to a running turn: waits for Claude Code's idle box, then tells the backend the turn ended.
 * Stopped before any output, Claude Code puts the prompt back into its box and writes no interrupt to the
 * transcript and fires no Stop hook (measured on 2.1.332), so the pane would stay Running, its Composer locked.
 * Resolves with the text in the box, or null when it never showed.
 */
export async function afterEsc(client: SessionsClient, paneId: string, adapter: TerminalAdapter): Promise<string | null> {
  const inBox = await idleBarText(adapter);
  if (inBox !== null) await client.turnStopped(paneId).catch(() => {});
  return inBox;
}

/** Esc to a running turn, then {@link afterEsc}. */
export async function stopTurn(client: SessionsClient, paneId: string, adapter: TerminalAdapter): Promise<string | null> {
  await client.write(paneId, "\x1b");
  return afterEsc(client, paneId, adapter);
}
