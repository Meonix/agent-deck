import { afterEach, describe, expect, it } from "vitest";
import type { Layout } from "./paneTree";
import { placePanes, readSnapshot, renamePanes, writeLayout } from "./paneSnapshot";

// 1 | (2 over 3), 30/70, the right side 40/60.
const three: Layout = {
  split: "right",
  ratio: 0.3,
  first: { pane: "1" },
  second: { split: "down", ratio: 0.4, first: { pane: "2" }, second: { pane: "3" } },
};

describe("placePanes (SRS-FR-084, SRS-FR-085)", () => {
  it("keeps the layout when every pane is in the Session Book", () => {
    expect(placePanes(three, ["3", "1", "2"])).toEqual(three);
  });

  it("gives the space of a forgotten pane to its neighbours, keeping the other ratios", () => {
    expect(placePanes(three, ["1", "3"])).toEqual({ split: "right", ratio: 0.3, first: { pane: "1" }, second: { pane: "3" } });
    expect(placePanes(three, [])).toBeNull();
  });

  it("puts a session with no place to the right of the others", () => {
    expect(placePanes({ pane: "1" }, ["1", "2"])).toEqual({ split: "right", ratio: 0.5, first: { pane: "1" }, second: { pane: "2" } });
    expect(placePanes(null, ["1"])).toEqual({ pane: "1" });
  });

  it("gives sessions with no place the same width, however many there are", () => {
    expect(placePanes(null, ["1", "2", "3"])).toEqual({
      split: "right",
      ratio: 2 / 3,
      first: { split: "right", ratio: 0.5, first: { pane: "1" }, second: { pane: "2" } },
      second: { pane: "3" },
    });
  });
});

describe("renamePanes", () => {
  it("gives each pane its id in the Session Book and leaves out the ones without", () => {
    expect(renamePanes(three, { "1": "a", "2": null, "3": "c" })).toEqual({ split: "right", ratio: 0.3, first: { pane: "a" }, second: { pane: "c" } });
    expect(renamePanes({ pane: "1" }, { "1": null })).toBeNull();
  });

  it("keeps one pane when two held the same session", () => {
    expect(renamePanes(three, { "1": "a", "2": "a", "3": "c" })).toEqual({ split: "right", ratio: 0.3, first: { pane: "a" }, second: { pane: "c" } });
  });
});

describe("readSnapshot / writeLayout", () => {
  afterEach(() => localStorage.clear());

  it("reads back what it wrote, and nothing after a null write", () => {
    writeLayout(three);
    expect(readSnapshot()).toEqual({ version: 2, layout: three });
    writeLayout(null);
    expect(readSnapshot()).toBeNull();
  });

  it("reads the panes an earlier version remembered", () => {
    const old = { version: 1, layout: { pane: "1" }, panes: { "1": { workspaceId: "w", sessionId: "s1", title: "Fix login" } } };
    localStorage.setItem("adOpenPanes", JSON.stringify(old));
    expect(readSnapshot()).toEqual(old);
  });

  it("ignores missing, broken, incomplete and unknown-version data", () => {
    expect(readSnapshot()).toBeNull();
    const broken = [
      "{not json",
      JSON.stringify({ version: 3, layout: { pane: "1" } }),
      JSON.stringify({ version: 2 }),
      JSON.stringify({ version: 1, layout: { pane: "1" }, panes: {} }),
    ];
    for (const raw of broken) {
      localStorage.setItem("adOpenPanes", raw);
      expect(readSnapshot()).toBeNull();
    }
  });
});
