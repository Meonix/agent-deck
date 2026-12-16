import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import css from "../index.css?raw";
import { StatusPills } from "./StatusPills";

const rule = (selector: string) => css.match(new RegExp(`\\${selector}\\s*\\{([^}]*)\\}`))?.[1] ?? "";

describe("StatusPills (SRS-FR-202)", () => {
  it("shows one pill per state with its count, in the given order", () => {
    render(<StatusPills pills={[{ state: "Needs Approval", n: 2 }, { state: "Error", n: 1 }, { state: "Running", n: 1 }]} />);
    expect(screen.getAllByRole("listitem").map((p) => p.textContent)).toEqual(["2 cần duyệt", "1 lỗi", "1 đang chạy"]);
  });

  it("draws each pill in its state's colours with its dot", () => {
    render(<StatusPills pills={[{ state: "Needs Approval", n: 1 }, { state: "Error", n: 1 }, { state: "Running", n: 1 }]} />);
    const pills = screen.getAllByRole("listitem");
    expect(pills.map((p) => p.className.match(/status-pill-\w+/)?.[0])).toEqual(["status-pill-app", "status-pill-err", "status-pill-busy"]);
    for (const pill of pills) expect(pill.querySelector(".status-pill-dot")).toHaveAttribute("aria-hidden", "true");
  });

  it("shows nothing when there is nothing to report", () => {
    const { container } = render(<StatusPills pills={[]} />);
    expect(container).toBeEmptyDOMElement();
  });

  it.each([
    [".status-pill-app", "--approval-bg", "--approval-foreground", "--approval"],
    [".status-pill-err", "--error-bg", "--error-foreground", "--error"],
    [".status-pill-busy", "--muted", "--busy-foreground", "--busy"],
  ])("takes the colours of %s from the design", (selector, background, text, dot) => {
    expect(rule(selector)).toContain(`background: var(${background})`);
    expect(rule(selector)).toContain(`color: var(${text})`);
    expect(rule(selector)).toContain(`--pill-dot: var(${dot})`);
  });
});
