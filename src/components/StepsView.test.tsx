import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useState } from "react";
import { describe, expect, it } from "vitest";
import { labels } from "../labels";
import type { ToolResult } from "./chatState";
import type { Call, Step } from "./chatTurns";
import { StepsView } from "./StepsView";

const call = (id: string, name: string, arg: string | null, result: ToolResult | null = { text: `out ${id}`, isError: false, images: 0 }): Call => ({
  kind: "tool",
  key: `k${id}`,
  id,
  name,
  arg,
  result,
});

function Steps({ steps }: { steps: Step[] }) {
  const [open, setOpen] = useState<ReadonlySet<string>>(new Set());
  const toggle = (...keys: string[]) =>
    setOpen((now) => new Set(now.has(keys[0]) ? [...now].filter((key) => !keys.includes(key)) : [...now, ...keys]));
  return <StepsView blockKey="steps:1" steps={steps} open={open} toggle={toggle} />;
}

describe("Steps view (SRS-FR-216)", () => {
  it("shows three commands and two files as one closed line that opens to the six calls", async () => {
    const user = userEvent.setup();
    const steps = [call("1", "Bash", "ls"), call("2", "Bash", "pwd"), call("3", "Bash", "npm test"), call("4", "Read", "a.ts"), call("5", "Read", "b.ts"), call("6", "Read", "a.ts")];
    render(<Steps steps={steps} />);
    const line = screen.getByRole("button", { name: "Chạy 3 lệnh, đọc 2 file" });
    expect(line).toHaveAttribute("aria-expanded", "false");
    expect(line).toHaveClass("tool");
    expect(screen.getAllByRole("button")).toHaveLength(1);
    await user.click(line);
    expect(line).toHaveAttribute("aria-expanded", "true");
    const calls = screen.getAllByRole("button").slice(1);
    expect(calls.map((b) => b.textContent)).toEqual(["Bash ls", "Bash pwd", "Bash npm test", "Read a.ts", "Read b.ts", "Read a.ts"]);
    await user.click(calls[3]);
    expect(screen.getByText("out 4").tagName).toBe("PRE");
    await user.click(line);
    expect(screen.queryByText("out 4")).toBeNull();
  });

  it("shows a single call's own line and no group line", () => {
    render(<Steps steps={[call("1", "Read", "src/login.ts")]} />);
    const line = screen.getByRole("button", { name: "Read src/login.ts" });
    expect(within(line).getByText("src/login.ts")).toHaveClass("font-mono");
    expect(screen.getAllByRole("button")).toHaveLength(1);
  });

  it("adds N lỗi to a group with a failed call", () => {
    render(<Steps steps={[call("1", "Bash", "ls"), call("2", "Bash", "false", { text: "exit 1", isError: true, images: 0 })]} />);
    const line = screen.getByRole("button", { name: /^Chạy 2 lệnh/ });
    expect(within(line).getByText("Chạy 2 lệnh")).toBeInTheDocument();
    expect(within(line).getByText(labels.chat.errors(1))).toHaveClass("w-err");
  });

  it("opens a call to its result, says Không có chữ nào when empty and shows an error in red", async () => {
    const user = userEvent.setup();
    const { unmount } = render(<Steps steps={[call("1", "Bash", "true", { text: "", isError: false, images: 0 })]} />);
    await user.click(screen.getByRole("button", { name: "Bash true" }));
    expect(screen.getByText(labels.chat.emptyResult)).toBeInTheDocument();
    unmount();
    render(<Steps steps={[call("2", "Read", "x.ts", { text: "File does not exist.", isError: true, images: 0 })]} />);
    await user.click(screen.getByRole("button", { name: "Read x.ts" }));
    expect(screen.getByText("File does not exist.")).toHaveClass("w-err");
  });

  it("spins on a call still running, alone or in a group", () => {
    const { unmount } = render(<Steps steps={[call("1", "Bash", "cargo build", null)]} />);
    const line = screen.getByRole("button", { name: `Bash cargo build ${labels.toolRunning}` });
    expect(line.querySelector("svg.icon-spinner.animate-spin")).not.toBeNull();
    unmount();
    render(<Steps steps={[call("1", "Bash", "ls"), call("2", "Bash", "cargo build", null)]} />);
    expect(screen.getByRole("button", { name: `Chạy 2 lệnh ${labels.toolRunning}` }).querySelector("svg.icon-spinner")).not.toBeNull();
  });

  it("shows thinking alone as its line, and inside a group once opened", async () => {
    const user = userEvent.setup();
    const { unmount } = render(<Steps steps={[{ kind: "thinking", key: "t", durationMs: 2400 }]} />);
    expect(screen.getByText("Đã nghĩ 2 giây")).toBeInTheDocument();
    unmount();
    render(<Steps steps={[{ kind: "thinking", key: "t", durationMs: 2400 }, call("1", "Bash", "ls"), call("2", "Grep", "login")]} />);
    expect(screen.queryByText("Đã nghĩ 2 giây")).toBeNull();
    await user.click(screen.getByRole("button", { name: "Chạy 1 lệnh, tìm 1 lần" }));
    expect(screen.getByText("Đã nghĩ 2 giây")).toBeInTheDocument();
  });

  it("draws an icon by tool family on each call line", async () => {
    const user = userEvent.setup();
    const names = ["Read", "Edit", "MultiEdit", "Write", "NotebookEdit", "Bash", "Grep", "Glob", "WebFetch", "WebSearch", "Agent", "Task", "TodoWrite"];
    render(<Steps steps={names.map((name, n) => call(String(n), name, null))} />);
    await user.click(screen.getAllByRole("button")[0]);
    const icons = screen.getAllByRole("button").slice(1).map((b) => b.querySelector("svg")?.getAttribute("class") ?? "");
    expect(icons.map((c) => /icon-([a-z-]+)/.exec(c)?.[1])).toEqual([
      "file-text", "edit", "edit", "file-plus", "file-plus", "terminal",
      "search", "search", "search", "search", "agent", "agent", "tool",
    ]);
  });
});
