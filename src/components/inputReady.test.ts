import { describe, expect, it } from "vitest";
import * as screens from "./fixtures/claude-screens";
import { barText, canSend, inputReadiness } from "./inputReady";

// The fixtures were captured at 120 columns.
const COLS = 120;
const ready = { ready: true };
const locked = (reason: string) => ({ ready: false, reason });

describe("inputReadiness (RULE-12)", () => {
  it("is ended when the session ended, whatever the screen shows", () => {
    expect(inputReadiness(screens.idle, "Ended", COLS)).toEqual(locked("ended"));
    expect(inputReadiness(screens.idle, "Interrupted", COLS)).toEqual(locked("ended"));
  });

  it("waits for approval while the state says so, whatever the screen shows", () => {
    expect(inputReadiness(screens.idle, "Needs Approval", COLS)).toEqual(locked("approval"));
  });

  it.each(["permission", "question", "trust"] as const)("waits for approval on the %s dialog", (name) => {
    expect(inputReadiness(screens[name], "Done", COLS)).toEqual(locked("approval"));
    expect(inputReadiness(screens[name], "Running", COLS)).toEqual(locked("approval"));
  });

  // The Composer locks on every dialog the Approval Strip and the cards read, even with its cursor row and footer gone.
  it.each(["plan", "writeDialog", "editDialog"] as const)("waits for approval on the %s dialog", (name) => {
    const bare = screens[name].filter((l) => !/^\s*❯ \d+\. |Esc to cancel|ctrl\+g to edit/.test(l.text));
    expect(inputReadiness(screens[name], "Done", COLS)).toEqual(locked("approval"));
    expect(inputReadiness(bare, "Done", COLS)).toEqual(locked("approval"));
  });

  it("waits for approval on the dialog words of 2.1.349, without a cursor row", () => {
    for (const footer of [" tab to amend · esc to cancel", " enter to confirm · esc to cancel", "  ↑/↓ to navigate · enter to select"]) {
      const screen = [...screens.idle.slice(0, 5), { text: footer, dim: [] }];
      expect(inputReadiness(screen, "Done", COLS)).toEqual(locked("approval"));
    }
  });

  // SRS-FR-188: while a turn runs, /btw and /usage may go when Claude Code's box is empty.
  it("is running while a turn runs, allowing side commands on an empty box", () => {
    expect(inputReadiness(screens.running, "Running", COLS)).toEqual({ ready: false, reason: "running", sideCommands: true });
  });

  it("allows no side commands while a turn runs and the box holds text or is not recognised", () => {
    expect(inputReadiness(screens.typed, "Running", COLS)).toEqual({ ready: false, reason: "running", sideCommands: false });
    expect(inputReadiness(screens.noBox, "Running", COLS)).toEqual({ ready: false, reason: "running", sideCommands: false });
  });

  it("is ready on the placeholder or on a bare ❯", () => {
    for (const state of ["Ready", "Done", "Background"] as const) expect(inputReadiness(screens.idle, state, COLS)).toEqual(ready);
    expect(inputReadiness(screens.afterEsc, "Done", COLS)).toEqual(ready);
    expect(inputReadiness(screens.running, "Done", COLS)).toEqual(ready);
  });

  it("does not recognise a box holding typed text", () => {
    expect(inputReadiness(screens.typed, "Done", COLS)).toEqual(locked("unrecognized"));
  });

  it("reads the bottom-most box, not the ones echoed above it", () => {
    expect(inputReadiness(screens.readyBoxAboveTyped, "Done", COLS)).toEqual(locked("unrecognized"));
  });

  it("waits for approval on a dialog below the live box", () => {
    expect(inputReadiness(screens.dialogBelowBox, "Done", COLS)).toEqual(locked("approval"));
  });

  it("ignores dialog words above the live box", () => {
    expect(inputReadiness(screens.dialogTextAboveBox, "Done", COLS)).toEqual(ready);
  });

  it("does not recognise a screen without a box", () => {
    expect(inputReadiness(screens.noBox, "Done", COLS)).toEqual(locked("unrecognized"));
  });

  it("does not take rows shorter than half the width as rules", () => {
    expect(inputReadiness(screens.shortRules, "Done", COLS)).toEqual(locked("unrecognized"));
  });

  it("reads the screen in the Error state too", () => {
    expect(inputReadiness(screens.idle, "Error", COLS)).toEqual(ready);
  });

  it("reads continuation rows before the closing rule", () => {
    expect(inputReadiness(screens.emptyContinuation, "Done", COLS)).toEqual(ready);
    expect(inputReadiness(screens.dimContinuation, "Done", COLS)).toEqual(ready);
    expect(inputReadiness(screens.typedContinuation, "Done", COLS)).toEqual(locked("unrecognized"));
  });

  it("measures the rules against the terminal's columns, not the longest row's code units", () => {
    // NFD Vietnamese and stacked marks take one cell per base letter but many code units.
    const marks = { text: "a" + "\u0301".repeat(300), dim: Array(301).fill(false) };
    expect(inputReadiness([marks, ...screens.idle], "Done", COLS)).toEqual(ready);
  });
});

describe("barText", () => {
  it("reads the prompt Esc put back into the box, its rows kept", () => {
    expect(barText(screens.afterEscRestored, COLS)).toBe("sửa lỗi đăng nhập\nrồi chạy test");
  });

  it("is empty on the placeholder or a bare ❯", () => {
    expect(barText(screens.idle, COLS)).toBe("");
    expect(barText(screens.afterEsc, COLS)).toBe("");
  });

  it("is null while the turn still runs, on a dialog, or with no box", () => {
    expect(barText(screens.running, COLS)).toBeNull();
    expect(barText(screens.permission, COLS)).toBeNull();
    expect(barText(screens.trust, COLS)).toBeNull();
    expect(barText(screens.noBox, COLS)).toBeNull();
  });
});

describe("canSend (SRS-FR-154, SRS-FR-155, SRS-FR-188)", () => {
  const running = (sideCommands: boolean) => ({ ready: false, reason: "running", sideCommands }) as const;

  it("sends any text when ready", () => {
    expect(canSend({ ready: true }, "chạy lại test")).toBe(true);
  });

  it.each(["/btw 2+2 bằng mấy", "/usage", " /usage ", "/btw  hỏi\nthêm"])("sends %j while a turn runs on an empty box", (text) => {
    expect(canSend(running(true), text)).toBe(true);
  });

  // A control character is dropped on sending, so it does not count as the question.
  it.each(["/btw", "/btw   ", "/btw \x01", "/btwx 2", "/usagex", "/usage now", "/compact", "chạy lại test"])("keeps %j while a turn runs", (text) => {
    expect(canSend(running(true), text)).toBe(false);
  });

  it("keeps a side command when the box is not empty, or on any other lock", () => {
    expect(canSend(running(false), "/usage")).toBe(false);
    expect(canSend({ ready: false, reason: "approval" }, "/usage")).toBe(false);
    expect(canSend({ ready: false, reason: "ended" }, "/usage")).toBe(false);
  });
});
