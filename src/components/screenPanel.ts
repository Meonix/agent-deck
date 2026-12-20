import type { ScreenLine } from "./TerminalPane";

/**
 * The last row of every panel (`/btw`, `/usage`, measured on 2.1.322, 2.1.332 and 2.1.349). A pane narrowed while
 * the panel shows keeps cells of the wider draw at its right edge, so stray single characters may follow the hint.
 */
const CLOSE_HINT = /esc to close(?:\s+\S)*$/i;
/** How many rows a wrapped footer may take in the narrowest pane. */
const FOOTER_ROWS = 4;
/** The border some renderers draw over a panel. */
const PANEL_BORDER = /^\s*▔{10}/;
const RULE = /^─+$/;
/** The echo of the prompt that opened the panel, or the input box's prompt row. */
const PROMPT_ROW = /^❯/;

/**
 * The text of the panel Claude Code draws in place of its input box (`/btw`, `/usage`): the rows from just under
 * its border, a rule or the prompt echo, down to its "… Esc to close" row, blank rows dropped and the common indent
 * removed. A panel taller than the pane starts at the top of the screen. null when no panel shows. A panel never
 * reaches the transcript, so Chat reads it off the screen.
 */
export function panelText(screen: ScreenLine[]): string | null {
  const rows = screen.map((line) => line.text.trimEnd());
  let footer = rows.length - 1;
  while (footer >= 0 && rows[footer].trim() === "") footer--;
  // A narrow pane wraps the footer, splitting the hint itself ("… Esc to" / "close"), so its last rows are read as one.
  const footerText = rows
    .slice(0, footer + 1)
    .filter((row) => row.trim() !== "")
    .slice(-FOOTER_ROWS)
    .map((row) => row.trim())
    .join(" ");
  if (footer < 0 || !CLOSE_HINT.test(footerText)) return null;
  let start = footer;
  while (start > 0) {
    const above = rows[start - 1];
    if (PANEL_BORDER.test(above) || RULE.test(above.trim()) || PROMPT_ROW.test(above)) break;
    start--;
  }
  const body = rows.slice(start, footer + 1).filter((row) => row.trim() !== "");
  const indent = Math.min(...body.map((row) => row.length - row.replace(/^ +/, "").length));
  return body.map((row) => row.slice(indent)).join("\n");
}
