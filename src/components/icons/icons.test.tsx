import { render } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import * as Icons from ".";

const all = Object.entries(Icons).filter(([name]) => /^[A-Z]/.test(name)) as [string, Icons.IconComponent][];

describe("agent-deck icon set", () => {
  it.each(all)("%s draws a Hugeicons stroke glyph on the 24 grid in currentColor", (_, Icon) => {
    const svg = render(<Icon />).container.querySelector("svg")!;
    expect(svg).toHaveAttribute("viewBox", "0 0 24 24");
    const shapes = svg.querySelectorAll("path, circle, rect, line, polyline");
    expect(shapes.length).toBeGreaterThan(0);
    shapes.forEach((shape) => expect(shape.getAttribute("stroke") ?? shape.getAttribute("fill")).toBe("currentColor"));
  });

  it("takes size, strokeWidth and a class name, and keeps its own kebab class", () => {
    const svg = render(<Icons.Alert size={16} strokeWidth={2} className="shrink-0" aria-hidden />).container.querySelector("svg")!;
    expect(svg.querySelector("path")).toHaveAttribute("stroke-width", "2");
    expect(svg).toHaveAttribute("width", "16");
    expect(svg).toHaveAttribute("height", "16");
    expect(svg).toHaveAttribute("aria-hidden", "true");
    expect(svg).toHaveClass("icon", "icon-alert", "shrink-0");
  });
});
