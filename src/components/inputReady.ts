import type { Readiness } from "../api/sessions";
import { hasDialogWords } from "./claudeScreenText";
import type { ScreenLine } from "./TerminalPane";

export type { Readiness };

// The commands Claude Code takes while a turn runs; /btw needs a question after it.
const SIDE_COMMAND = /^\/btw\s+\S[\s\S]*$|^\/usage$/;

/** `text` is /btw with a question or /usage, which Claude Code takes while a turn runs. */
export const isSideCommand = (text: string) => SIDE_COMMAND.test(text.trim());

/** Whether the Composer may send `text` now (SRS-FR-154, SRS-FR-155, SRS-FR-188). */
export function canSend(readiness: Readiness, text: string): boolean {
  if (readiness.ready) return true;
  return readiness.reason === "running" && readiness.sideCommands && isSideCommand(text);
}

const CHOICE_ROW = /^\s*❯ \d+\. /;

export const isDialogRow = ({ text }: ScreenLine) => CHOICE_ROW.test(text) || hasDialogWords(text);
