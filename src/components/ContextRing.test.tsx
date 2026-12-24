import { render, screen } from "@testing-library/react";
import { useRef } from "react";
import { describe, expect, it, vi } from "vitest";
import css from "../index.css?raw";
import { labels } from "../labels";
import { Composer } from "./Composer";

function Ring({ context, running = false }: { context: number | null; running?: boolean }) {
  const inputRef = useRef<HTMLTextAreaElement>(null);
  return (
    <Composer
      paneId="p1"
      inputRef={inputRef}
      suggest={{ commands: async () => [], files: async () => ({ folder: "a", entries: [] }) }}
      chips={[]}
      onRemoveChip={vi.fn()}
      onPasteFiles={vi.fn()}
      onPick={vi.fn()}
      onClear={vi.fn()}
      value=""
      browsing={false}
      onChange={vi.fn()}
      readiness={{ ready: true }}
      running={running}
      onSend={vi.fn()}
      onStop={vi.fn()}
      onHistory={vi.fn()}
      textSize={1}
      context={context}
    />
  );
}

const ring = (percent: string) => screen.getByText(percent).closest(".ctx-ring") as HTMLElement;

describe("Context ring (SRS-FR-220)", () => {
  it("reads 42% in a 16px ring just before Send", () => {
    render(<Ring context={42} />);
    const shown = ring("42%");
    expect(shown).toHaveClass("ctx-ok");
    const svg = shown.querySelector("svg")!;
    expect(svg).toHaveAttribute("width", "16");
    expect(svg).toHaveAttribute("aria-hidden", "true");
    expect(svg.querySelector("[data-filled]")).toHaveAttribute("stroke-dasharray", "42 100");
    const send = screen.getByRole("button", { name: labels.send });
    expect(shown.compareDocumentPosition(send) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
    expect(shown.nextElementSibling).toBe(send);
  });

  it("sits just before Stop while a turn runs", () => {
    render(<Ring context={42} running />);
    expect(ring("42%").nextElementSibling).toBe(screen.getByRole("button", { name: labels.stop }));
  });

  it("is green under 50%, amber from 50% and red from 80%", () => {
    const { rerender } = render(<Ring context={49} />);
    expect(ring("49%")).toHaveClass("ctx-ok");
    rerender(<Ring context={50} />);
    expect(ring("50%")).toHaveClass("ctx-warn");
    rerender(<Ring context={85} />);
    expect(ring("85%")).toHaveClass("ctx-full");
  });

  it("is hidden until Claude Code reports a share", () => {
    const { container } = render(<Ring context={null} />);
    expect(container.querySelector(".ctx-ring")).toBeNull();
    expect(screen.queryByText(/%$/)).toBeNull();
  });

  it("draws amber and red with the approval and error colours", () => {
    const rule = (selector: string) => css.match(new RegExp(`\\${selector}\\s*\\{([^}]*)\\}`))?.[1] ?? "";
    expect(rule(".ctx-warn")).toMatch(/var\(--approval/);
    expect(rule(".ctx-full")).toMatch(/var\(--error/);
  });
});
