import { describe, expect, it } from "vitest";
import * as screens from "./fixtures/claude-screens";
import { panelText } from "./screenPanel";

describe("panelText", () => {
  it("reads the /btw panel with its lines", () => {
    expect(panelText(screens.panelBtw)).toBe("/btw what is 2+2? answer in one word\n  Bốn\nc to copy · f to fork · Esc to close");
  });

  it("reads the /usage panel from its tabs down", () => {
    const text = panelText(screens.panelUsage)!;
    expect(text.startsWith("Settings  Status   Config   Usage   Stats\n")).toBe(true);
    expect(text).toContain("\nTotal cost:            $0.0041\n");
  });

  it("reads the /btw panel 2.1.332 draws under the prompt echo, with no border", () => {
    expect(panelText(screens.panelBtwLive)).toBe("/btw what is 2+2? one word\n  Bốn\nc to copy · f to fork · Esc to close");
  });

  it("reads a /usage panel taller than the screen from the top row down", () => {
    const text = panelText(screens.panelUsageTall)!;
    expect(text.startsWith("Current session\n")).toBe(true);
    expect(text.endsWith("w to show week · Esc to close")).toBe(true);
  });

  it("reads a tall /usage panel from its top once the scrollback rows over the screen are passed in", () => {
    const text = panelText(screens.panelUsageWithScrollback)!;
    expect(text.startsWith("Settings  Status   Config   Usage   Stats\nSession\nEstimated cost:")).toBe(true);
    expect(text).toContain("\nCurrent session\n");
  });

  it("still finds the panel when a narrowed pane leaves stray cells after its footer", () => {
    const text = panelText(screens.panelUsageNarrowed)!;
    expect(text).toContain("Skills");
    expect(text.split("\n").pop()).toMatch(/Esc to close/);
  });

  it("finds the panel when a narrow pane wraps its footer so the last row is only \"close\"", () => {
    const text = panelText(screens.panelUsageFooterWrapped)!;
    expect(text).toContain("Skills");
    expect(text.endsWith("show week · Esc to\nclose")).toBe(true);
  });

  it("reads the panels of 2.1.349, whose hint is in lower case", () => {
    expect(panelText(screens.btw349)).toBe("/btw what is this\n  All done.\nc to copy · f to fork · esc to close");
    expect(panelText(screens.usage349)).toMatch(/^Settings  Status   Config   Usage   Stats\nSession\n/);
  });

  it.each(["idle", "running", "afterEsc", "permission", "question", "trust", "typed", "afterEscRestored", "plan", "askQuestion", "permission349", "question349", "plan349"] as const)("finds no panel on %s", (name) => {
    expect(panelText(screens[name])).toBeNull();
  });
});
