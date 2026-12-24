import { describe, expect, it } from "vitest";
import { historyStep, promptHistory, quoteOf, withQuote, withStep } from "./composerLogic";

describe("withStep (SRS-FR-207, SRS-FR-209)", () => {
  it("puts the text alone in a blank draft", () => {
    expect(withStep("", "Chạy test")).toBe("Chạy test");
    expect(withStep("  \n", "Chạy test")).toBe("Chạy test");
  });

  it("adds it on a new line after the draft", () => {
    expect(withStep("xem", "Chạy test")).toBe("xem\nChạy test");
    expect(withStep("xem\n", "Chạy test")).toBe("xem\nChạy test");
  });
});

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

describe("promptHistory", () => {
  const prompt = (text: string) => ({ kind: "prompt" as const, key: text, text });
  it("keeps the prompts in order, without blanks or a repeat of the one before", () => {
    const items = [prompt("a"), { kind: "reply" as const, key: "t", text: "trả lời" }, prompt("  "), prompt("b"), prompt("b"), prompt("a")];
    expect(promptHistory(items)).toEqual(["a", "b", "a"]);
  });
});

describe("quoteOf (SRS-FR-211)", () => {
  it("marks each line and ends on an empty line", () => {
    expect(quoteOf("dùng junction")).toBe("> dùng junction\n");
    expect(quoteOf("\n  \nmột\r\nhai\n\n")).toBe("> một\n> hai\n");
  });
});

describe("withQuote (SRS-FR-211)", () => {
  it("puts the quote on its own line after the text already there", () => {
    expect(withQuote("", "> a\n")).toBe("> a\n");
    expect(withQuote("xem lại", "> a\n> b\n")).toBe("xem lại\n> a\n> b\n");
    expect(withQuote("xem lại\n", "> a\n")).toBe("xem lại\n> a\n");
  });
});

describe("historyStep when the history shrinks (SRS-FR-158)", () => {
  it("walks from the end of a shorter history instead of past it", () => {
    expect(historyStep(["a"], 5, "up")).toEqual({ text: "a", position: 0 });
    expect(historyStep([], 5, "up")).toBeNull();
  });
});
