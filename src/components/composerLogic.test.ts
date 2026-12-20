import { describe, expect, it } from "vitest";
import { historyStep } from "./composerLogic";

describe("historyStep", () => {
  const h = ["a", "b"];

  it("walks up to older prompts and stops at the oldest", () => {
    expect(historyStep(h, null, "up")).toEqual({ position: 1, text: "b" });
    expect(historyStep(h, 1, "up")).toEqual({ position: 0, text: "a" });
    expect(historyStep(h, 0, "up")).toBeNull();
  });

  it("does nothing on empty history", () => {
    expect(historyStep([], null, "up")).toBeNull();
  });

  it("walks down and leaves browsing past the newest", () => {
    expect(historyStep(h, 0, "down")).toEqual({ position: 1, text: "b" });
    expect(historyStep(h, 1, "down")).toEqual({ position: null, text: "" });
    expect(historyStep(h, null, "down")).toBeNull();
  });
});
