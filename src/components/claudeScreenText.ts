/**
 * Claude Code's own words that the app reads off the terminal screen (measured on 2.1.332 and
 * 2.1.349). When Claude Code rewords a dialog, this is the one place to change.
 */

/** The Claude Code version these patterns were checked on; the Settings Page flags any other (SRS-FR-187). */
export const CHECKED_VERSION = "2.1.332";

/** The question above a permission's menu: a command, a new file, or an edit. */
export const PERMISSION_QUESTION = /^\s*Do you want to (proceed|create .+|make this edit to .+)\?$/;
/** The footer under a permission's menu; 2.1.349 writes its footers in lower case. */
export const PERMISSION_FOOTER = /esc to cancel/i;
/** The footer under an AskUserQuestion menu. */
export const QUESTION_FOOTER = /enter to select/i;
/** A box mark on a question's header row: one per question, plus ✔ on the Submit tab when several are asked. */
export const QUESTION_TAB_MARK = /[☐☒✔]/g;
/** The header row of a question up to 2.1.332. */
export const QUESTION_HEADER = /^\s*☐ /;
/** The header row of a question on 2.1.349: "Ask · Pick" for one, "Ask  Pick   Test   Submit" for several. */
export const ASK_HEADER = /^\s*Ask( · | {2})/;
/** The start of the footer under a question on 2.1.349; what follows depends on the item under the cursor. */
export const ASK_FOOTER = "↑/↓ to navigate";
/** An option drawn with a check box, as a question that takes several answers draws them. */
export const CHECKBOX_OPTION = /^\[.\]\s/;
/** The tools a Code Mode turn shows in the transcript while a script inside them calls AskUserQuestion. */
export const CODE_MODE_TOOLS = ["REPL", "Poll"];
/** The question above an ExitPlanMode menu. */
export const PLAN_QUESTION = "Would you like to proceed?";
/** The row right above the fenced plan. */
export const PLAN_HEADING = "Here is Claude's plan:";

/** A permission's first and last menu items. */
export const YES_LABEL = "Yes";
export const NO_LABEL = "No";
/** A question's field for a typed answer, before anything is typed into it: up to 2.1.332, and on 2.1.349. */
export const OTHER_LABEL = "Type something.";
export const ASK_OTHER_LABEL = "Type something else";
/** The item under that field up to 2.1.332. */
export const CHAT_LABEL = "Chat about this";
export const APPROVE_PLAN_LABEL = "Yes, manually approve edits";
/** The plan's field for feedback, before anything is typed into it. */
export const KEEP_PLANNING_LABEL = "Tell Claude what to change";

/** The trust dialog Claude Code opens on a folder it has not been trusted in: its two items and the row above the path. */
export const TRUST_YES_LABEL = "Yes, I trust this folder";
export const TRUST_NO_LABEL = "No, exit";
export const TRUST_HEADING = "Accessing workspace:";

/** Words that mean some dialog is on screen, whether or not a button can answer it. */
const DIALOG_WORDS = [PERMISSION_FOOTER, /enter to confirm/i, QUESTION_FOOTER, /Do you want to proceed\?/, /Would you like to proceed\?/];

/** Whether a row holds dialog words, PERMISSION_QUESTION included. */
export const hasDialogWords = (text: string) => DIALOG_WORDS.some((w) => w.test(text)) || PERMISSION_QUESTION.test(text);

/** What follows the title of a permission dialog that a subagent opened. */
export const AGENT_TITLE = / · from .+$/;

/** The tool a permission dialog's title names, for when Chat has no pending tool yet. */
export const TOOL_OF_TITLE: Record<string, string> = { "Bash command": "Bash", "Create file": "Write", "Edit file": "Edit" };
