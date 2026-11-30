import { render } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import * as Icons from ".";

const all = Object.entries(Icons).filter(([name]) => /^[A-Z]/.test(name)) as [string, Icons.IconComponent][];

describe("agent-deck icon set", () => {
  it.each(all)("%s draws a Phosphor glyph in currentColor", (_, Icon) => {
    const svg = render(<Icon />).container.querySelector("svg")!;
    expect(svg).toHaveAttribute("viewBox", "0 0 256 256");
    expect(svg).toHaveAttribute("fill", "currentColor");
    expect(svg.querySelector("path")).not.toBeNull();
  });

  it("takes size and a class name, and keeps its own kebab class", () => {
    const svg = render(<Icons.Alert size={16} className="shrink-0" aria-hidden />).container.querySelector("svg")!;
    expect(svg).toHaveAttribute("width", "16");
    expect(svg).toHaveAttribute("height", "16");
    expect(svg).toHaveAttribute("aria-hidden", "true");
    expect(svg).toHaveClass("icon", "icon-alert", "shrink-0");
  });
});
