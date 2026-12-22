import { act, render, screen, within } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { ActivityBar } from "./ActivityBar";
import type { Activity } from "./chatState";

const NOW = new Date(2026, 10, 1, 9, 0, 0).getTime();
const IDLE: Activity = { tool: null, arg: null, toolStartedAt: null, toolsMore: 0, context: null, shells: 0, subagents: 0, agents: [], monitors: 0, workflows: 0 };
const BASH: Activity = { ...IDLE, tool: "Bash", arg: "npm test", toolStartedAt: NOW - 12_000, toolsMore: 2, context: 42 };
const bar = () => screen.getByRole("status");
const toolLine = () => bar().querySelector("[data-tool]");
const agentRows = () => [...bar().querySelectorAll("[data-agent]")].map((row) => row.textContent);

beforeEach(() => vi.useFakeTimers({ now: NOW }));
afterEach(() => vi.useRealTimers());

describe("Activity Bar while Running (SRS-FR-152)", () => {
  it("reads the oldest tool with its seconds and the others, the seconds counting up", () => {
    render(<ActivityBar state="Running" activity={BASH} />);
    expect(toolLine()?.textContent).toBe("Bash npm test · 12s · +2");
    expect(within(bar()).getByText("npm test")).toHaveClass("font-mono");
    expect(bar().querySelector(".dot.dot-busy")).not.toBeNull();
    act(() => vi.advanceTimersByTime(1000));
    expect(toolLine()?.textContent).toBe("Bash npm test · 13s · +2");
  });

  it("leaves +N out when the tool runs alone, and shows the counts and no share of context", () => {
    render(<ActivityBar state="Running" activity={{ ...BASH, tool: "Read", arg: "src/login.ts", toolStartedAt: NOW - 3000, toolsMore: 0, shells: 1, monitors: 1, workflows: 1 }} />);
    expect(toolLine()?.textContent).toBe("Read src/login.ts · 3s");
    expect(within(bar()).getByText("1 shell · 1 monitor · 1 workflow")).toBeInTheDocument();
    expect(bar().textContent).not.toMatch(/%|context/);
  });

  it("shows the tool alone when its argument and start are not known", () => {
    render(<ActivityBar state="Running" activity={{ ...IDLE, tool: "Read" }} />);
    expect(toolLine()?.textContent).toBe("Read");
  });

  it("shows no tool line and no seconds when no tool runs", () => {
    render(<ActivityBar state="Running" activity={{ ...IDLE, shells: 1 }} />);
    expect(toolLine()).toBeNull();
    expect(bar().textContent).toBe("1 shell");
  });

  it("shows one row per subagent with its type, description and time, which goes when it stops", () => {
    const explore = { id: "a1", type: "Explore", description: "Tìm chỗ gọi login", startedAt: NOW - 65_000 };
    const { rerender } = render(<ActivityBar state="Running" activity={{ ...IDLE, subagents: 1, agents: [explore] }} />);
    expect(agentRows()).toEqual(["Explore Tìm chỗ gọi login · 1m 5s"]);
    expect(bar().textContent).not.toContain("1 subagent");
    act(() => vi.advanceTimersByTime(1000));
    expect(agentRows()).toEqual(["Explore Tìm chỗ gọi login · 1m 6s"]);
    rerender(<ActivityBar state="Running" activity={{ ...IDLE, subagents: 2, agents: [{ ...explore, description: null }, { id: "b", type: "subagent", description: null, startedAt: null }] }} />);
    expect(agentRows()).toEqual(["Explore · 1m 6s", "subagent"]);
    rerender(<ActivityBar state="Running" activity={IDLE} />);
    expect(agentRows()).toEqual([]);
  });

  it("shows just the busy dot before the first snapshot", () => {
    render(<ActivityBar state="Running" activity={null} />);
    expect(bar().textContent).toBe("");
    expect(bar().querySelector(".dot.dot-busy")).not.toBeNull();
  });
});

describe("Activity Bar while Background (SRS-FR-189)", () => {
  it("shows only the counts, subagents included, with the busy dot", () => {
    const explore = { id: "a1", type: "Explore", description: "Tìm", startedAt: NOW };
    render(<ActivityBar state="Background" activity={{ ...BASH, shells: 1, subagents: 2, agents: [explore], monitors: 1 }} />);
    expect(bar().textContent).toBe("1 shell · 2 subagent · 1 monitor");
    expect(toolLine()).toBeNull();
    expect(agentRows()).toEqual([]);
    expect(bar().querySelector(".dot.dot-busy")).not.toBeNull();
  });

  it("renders nothing in any other state, whatever still runs", () => {
    for (const state of ["Ready", "Done", "Needs Approval", "Error", "Interrupted", "Ended"] as const) {
      const { container, unmount } = render(<ActivityBar state={state} activity={{ ...BASH, shells: 1 }} />);
      expect(container).toBeEmptyDOMElement();
      unmount();
    }
  });
});
