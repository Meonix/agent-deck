import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import css from "../index.css?raw";
import { labels } from "../labels";
import { ApprovalStrip, type Strip } from "./ApprovalStrip";

function renderStrip(strip: Strip = { tool: "Bash", detail: "npm install" }, busy = false) {
  const on = { allow: vi.fn(), deny: vi.fn() };
  render(<ApprovalStrip strip={strip} busy={busy} onAllow={on.allow} onDeny={on.deny} />);
  return { on, group: screen.getByRole("group", { name: labels.permissionGroup }) };
}

describe("ApprovalStrip (SRS-FR-163)", () => {
  it("reads the tool and its command, then Từ chối and Cho phép", () => {
    const { group } = renderStrip();
    expect(group).toHaveTextContent("Bash · npm install");
    expect(within(group).getByText("Bash").tagName).toBe("B");
    expect(within(group).getByText("npm install")).toHaveClass("font-mono");
    expect(within(group).getAllByRole("button").map((b) => b.textContent)).toEqual([labels.deny, labels.allow]);
  });

  it("answers with Cho phép and Từ chối", async () => {
    const user = userEvent.setup();
    const { on, group } = renderStrip();
    await user.click(within(group).getByRole("button", { name: labels.allow }));
    expect(on.allow).toHaveBeenCalledTimes(1);
    await user.click(within(group).getByRole("button", { name: labels.deny }));
    expect(on.deny).toHaveBeenCalledTimes(1);
  });

  it("shows a multi-line command whole: its lines kept, up to four rows, the whole of it in the title", () => {
    const { group } = renderStrip({ tool: "Bash", detail: "echo one\ntouch d.txt" });
    const detail = within(group).getByText((_, el) => el?.textContent === "echo one\ntouch d.txt");
    expect(detail).toHaveClass("font-mono", "whitespace-pre-wrap", "max-h-20", "overflow-y-auto");
    expect(detail).toHaveAttribute("title", "echo one\ntouch d.txt");
  });

  it("shows only the command when the tool is unknown", () => {
    const { group } = renderStrip({ tool: null, detail: "touch a.txt" });
    expect(group).toHaveTextContent(/^touch a\.txt/);
    expect(group).not.toHaveTextContent("·");
  });

  it("does not take the keyboard when it appears", () => {
    const input = document.createElement("textarea");
    document.body.appendChild(input);
    input.focus();
    renderStrip();
    expect(input).toHaveFocus();
    input.remove();
  });
});

describe("ApprovalStrip of a hook request (SRS-FR-163, SRS-FR-224)", () => {
  it("reads Cần duyệt #3 · Bash, then the command in monospace on its own row", () => {
    const { group } = renderStrip({ n: 3, tool: "Bash", detail: "rm -rf dist" });
    expect(within(group).getByText("Cần duyệt #3 · Bash").tagName).toBe("B");
    expect(within(group).getByText("rm -rf dist")).toHaveClass("font-mono", "whitespace-pre-wrap");
    expect(within(group).getAllByRole("button").map((b) => b.textContent)).toEqual([labels.deny, labels.allow]);
  });

  it("shows no detail row for a tool with nothing to show", () => {
    const { group } = renderStrip({ n: 7, tool: "WebFetch", detail: null });
    expect(group).toHaveTextContent(/^Cần duyệt #7 · WebFetch/);
    expect(group.querySelector(".font-mono")).toBeNull();
  });

  it("disables both buttons while an answer is on its way", () => {
    const { group } = renderStrip({ n: 3, tool: "Bash", detail: "ls" }, true);
    expect(within(group).getAllByRole("button").every((b) => (b as HTMLButtonElement).disabled)).toBe(true);
  });
});

describe("Approval CSS (design cr016 strip())", () => {
  const rule = (selector: string) => {
    const at = css.indexOf(`${selector} {`);
    return at < 0 ? "" : css.slice(at, css.indexOf("}", at));
  };

  it("draws the strip and Từ chối in the approval colours, Cho phép in primary", () => {
    expect(rule(".strip")).toMatch(/background: var\(--approval-bg\); color: var\(--approval-foreground\)/);
    expect(rule(".strip")).not.toMatch(/border-top/);
    expect(rule(".deny")).toMatch(/color: var\(--approval-foreground\)/);
    expect(rule(".allow")).toMatch(/background: var\(--primary\); color: var\(--primary-foreground\); border-radius: 22px/);
  });
});
