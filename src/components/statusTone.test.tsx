import { render } from "@testing-library/react";
import { Stash, Check, Approval, History, Running, Alert, Ended, Unknown } from "./icons";
import { describe, expect, it } from "vitest";
import css from "../index.css?raw";
import { markLook, RoundMark } from "./statusTone";

const rule = (selector: string) => css.match(new RegExp(`${selector.replace(/[.>]/g, "\\$&")}\\s*\\{([^}]*)\\}`))?.[1] ?? "";

describe("markLook (CR-020)", () => {
  it("gives each live state its glyph in a 28px slot", () => {
    expect(markLook({ kind: "state", state: "Running" })).toEqual({ round: "state-icon state-icon-busy", Glyph: Running });
    expect(markLook({ kind: "state", state: "Needs Approval" })).toEqual({ round: "state-icon state-icon-app", Glyph: Approval });
    expect(markLook({ kind: "state", state: "Background" })).toEqual({ round: "state-icon state-icon-busy", Glyph: Running });
    expect(markLook({ kind: "state", state: "Done" })).toEqual({ round: "state-icon state-icon-ready", Glyph: Check });
    expect(markLook({ kind: "state", state: "Ready" })).toEqual({ round: "state-icon state-icon-ready", Glyph: Check });
    expect(markLook({ kind: "state", state: "Error" })).toEqual({ round: "state-icon state-icon-err", Glyph: Alert });
  });

  it("draws Interrupted, Ended and an unavailable status as a muted glyph", () => {
    expect(markLook({ kind: "state", state: "Interrupted" })).toEqual({ round: "state-icon state-icon-muted", Glyph: Ended });
    expect(markLook({ kind: "state", state: "Ended" })).toEqual({ round: "state-icon state-icon-muted", Glyph: Ended });
    expect(markLook({ kind: "unavailable" })).toEqual({ round: "state-icon state-icon-muted", Glyph: Unknown });
  });

  it("marks history and stash with a muted icon", () => {
    expect(markLook({ kind: "history" })).toEqual({ Icon: History });
    expect(markLook({ kind: "stashed" })).toEqual({ Icon: Stash });
  });
});

describe("status icon in index.css", () => {
  it("is a 28px slot with no circle behind the glyph", () => {
    expect(rule(".state-icon")).toMatch(/width:\s*var\(--oneui-icon\)/);
    expect(rule(".state-icon")).toMatch(/height:\s*var\(--oneui-icon\)/);
    expect(rule(".state-icon")).not.toMatch(/border-radius|background/);
  });

  it.each([
    [".state-icon-busy", "--busy-foreground"],
    [".state-icon-app", "--approval-foreground"],
    [".state-icon-ready", "--ready-foreground"],
    [".state-icon-err", "--error-foreground"],
    [".state-icon-muted", "--muted-foreground"],
  ])("colours the glyph of %s with var(%s)", (selector, token) => {
    expect(rule(selector)).toMatch(new RegExp(`color:\\s*var\\(${token}\\)`));
    expect(rule(selector)).not.toMatch(/background|border/);
  });
});

describe("RoundMark", () => {
  it("draws a state as a decorative glyph", () => {
    const { container } = render(<RoundMark mark={{ kind: "state", state: "Needs Approval" }} />);
    const mark = container.firstElementChild!;
    expect(mark).toHaveAttribute("aria-hidden", "true");
    expect(mark).toHaveClass("state-icon", "state-icon-app");
    expect(mark.querySelector("svg")).not.toBeNull();
  });

  it("draws Ended as a muted glyph", () => {
    const { container } = render(<RoundMark mark={{ kind: "state", state: "Ended" }} />);
    expect(container.firstElementChild).toHaveClass("state-icon", "state-icon-muted");
    expect(container.querySelector("svg.icon-ended")).not.toBeNull();
  });

  it("keeps the 8px dot when small, for the badge on a maximized pane", () => {
    const { container } = render(<RoundMark mark={{ kind: "state", state: "Error" }} small />);
    expect(container.firstElementChild).toHaveClass("dot", "dot-err");
  });

  it("draws an icon mark muted, with no filled circle, 16px in rows and 14px when small", () => {
    const { container, rerender } = render(<RoundMark mark={{ kind: "stashed" }} />);
    const mark = container.firstElementChild!;
    expect(mark).toHaveAttribute("aria-hidden", "true");
    expect(mark).toHaveClass("text-muted-foreground");
    expect(mark.className).not.toMatch(/(^|\s)(rounded-full|bg-\S+)/);
    expect(mark.querySelector("svg")).toHaveAttribute("width", "16");
    rerender(<RoundMark mark={{ kind: "stashed" }} small />);
    expect(container.querySelector("svg")).toHaveAttribute("width", "14");
  });
});
