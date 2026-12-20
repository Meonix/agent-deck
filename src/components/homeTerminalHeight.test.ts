import { describe, expect, it } from "vitest";
import { clampHeight, dragHeight, keyHeight, storedHeight } from "./homeTerminalHeight";

describe("clampHeight (SRS-FR-226)", () => {
  it("rounds and keeps the height within 20 to 80", () => {
    expect(clampHeight(35.4)).toBe(35);
    expect(clampHeight(35.6)).toBe(36);
    expect(clampHeight(5)).toBe(20);
    expect(clampHeight(95)).toBe(80);
  });
});

describe("keyHeight (SRS-FR-226)", () => {
  it("moves 5 points per arrow and stops at the limits", () => {
    expect(keyHeight(35, "ArrowUp")).toBe(40);
    expect(keyHeight(35, "ArrowDown")).toBe(30);
    expect(keyHeight(80, "ArrowUp")).toBe(80);
    expect(keyHeight(20, "ArrowDown")).toBe(20);
  });

  it("jumps to the limits on Home and End", () => {
    expect(keyHeight(35, "Home")).toBe(20);
    expect(keyHeight(35, "End")).toBe(80);
  });

  it("ignores other keys", () => {
    expect(keyHeight(35, "a")).toBeNull();
    expect(keyHeight(35, "ArrowLeft")).toBeNull();
  });
});

describe("storedHeight (SRS-FR-226)", () => {
  it("reads a stored number and clamps it", () => {
    expect(storedHeight("50")).toBe(50);
    expect(storedHeight("10")).toBe(20);
    expect(storedHeight("200")).toBe(80);
  });

  it("falls back to 35 for anything else", () => {
    for (const raw of [null, "", "abc", "NaN", "Infinity"]) expect(storedHeight(raw)).toBe(35);
  });
});

describe("dragHeight (SRS-FR-226)", () => {
  it("turns the pointer's distance above the panel's bottom into a share of the window", () => {
    expect(dragHeight(500, 1000, 1000)).toBe(50);
    expect(dragHeight(650, 1000, 1000)).toBe(35);
    expect(dragHeight(638, 988, 1000)).toBe(35);
  });

  it("stops at 20 and 80", () => {
    expect(dragHeight(990, 1000, 1000)).toBe(20);
    expect(dragHeight(10, 1000, 1000)).toBe(80);
  });
});
