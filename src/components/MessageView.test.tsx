import { act, fireEvent, render, screen, within } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { labels } from "../labels";
import { PromptView, ReplyView, ThinkingLine } from "./MessageView";

const clipboard = (writeText: (text: string) => Promise<void>) =>
  Object.defineProperty(navigator, "clipboard", { configurable: true, value: { writeText } });

afterEach(() => {
  vi.useRealTimers();
  Reflect.deleteProperty(navigator, "clipboard");
});

describe("Reply markdown (SRS-FR-149)", () => {
  const TABLE_AND_CODE = "| Tên | Số |\n| --- | --- |\n| a | 1 |\n\n```ts\nconst a = 1;\nconst b = 2;\n```";

  it("shows a markdown table as a table and a code block with its language and Copy", () => {
    render(<ReplyView text={TABLE_AND_CODE} />);
    const table = screen.getByRole("table");
    expect(within(table).getByRole("columnheader", { name: "Tên" })).toBeInTheDocument();
    expect(within(table).getByRole("cell", { name: "1" })).toBeInTheDocument();
    expect(screen.getByText("ts")).toBeInTheDocument();
    expect(screen.getByText((_, el) => el?.tagName === "PRE" && el.textContent === "const a = 1;\nconst b = 2;")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: labels.chat.copyCode })).toBeInTheDocument();
  });

  it("puts the code on the clipboard and reads Đã chép for 2 seconds", async () => {
    vi.useFakeTimers();
    const writeText = vi.fn(async () => {});
    clipboard(writeText);
    render(<ReplyView text={TABLE_AND_CODE} />);
    await act(async () => fireEvent.click(screen.getByRole("button", { name: labels.chat.copyCode })));
    expect(writeText).toHaveBeenCalledWith("const a = 1;\nconst b = 2;");
    expect(screen.getByRole("button", { name: labels.chat.copied })).toBeInTheDocument();
    act(() => vi.advanceTimersByTime(1999));
    expect(screen.getByRole("button", { name: labels.chat.copied })).toBeInTheDocument();
    act(() => vi.advanceTimersByTime(1));
    expect(screen.getByRole("button", { name: labels.chat.copyCode })).toBeInTheDocument();
  });

  it("reads Không chép được when the clipboard refuses", async () => {
    clipboard(vi.fn(async () => Promise.reject(new Error("denied"))));
    render(<ReplyView text={"```\nls\n```"} />);
    await act(async () => fireEvent.click(screen.getByRole("button", { name: labels.chat.copyCode })));
    expect(screen.getByRole("button", { name: labels.chat.copyFailed })).toBeInTheDocument();
  });

  it("keeps the line breaks of plain text and adds no formatting", () => {
    const { container } = render(<ReplyView text={"Đã sửa lỗi token hết hạn.\nChạy lại test đã qua."} />);
    const paragraph = screen.getByText((_, el) => el?.tagName === "P" && el.textContent === "Đã sửa lỗi token hết hạn.\nChạy lại test đã qua.");
    expect(paragraph).toHaveClass("whitespace-pre-wrap");
    expect(container.querySelector("strong, em, h1, h2, h3, ul, ol, code, table")).toBeNull();
  });

  it("drops raw HTML", () => {
    const { container } = render(<ReplyView text={"a <b>đậm</b> c"} />);
    expect(container.querySelector("b")).toBeNull();
    expect(container.textContent).not.toContain("<b>");
  });

  it("shows a markdown image as text and loads nothing", () => {
    const { container } = render(<ReplyView text={"![sơ đồ](https://example.com/a.png)"} />);
    expect(container.querySelector("img")).toBeNull();
    expect(screen.getByText(labels.chat.markdownImage("sơ đồ"))).toBeInTheDocument();
  });

  it("shows a link as text with its address on hover, which does not navigate", () => {
    const { container } = render(<ReplyView text={"xem [tài liệu](https://example.com/doc)"} />);
    expect(container.querySelector("a")).toBeNull();
    expect(screen.getByText("tài liệu")).toHaveAttribute("title", "https://example.com/doc");
  });
});

describe("Prompt bubble (SRS-FR-149)", () => {
  it("shows a /command as a chip, then the rest of the prompt", () => {
    render(<PromptView text="/review src/login.ts" />);
    const chip = screen.getByText("/review");
    expect(chip).toHaveClass("cmd-chip");
    const bubble = chip.closest(".bubble")!;
    expect(bubble.textContent).toBe("/review src/login.ts");
    expect(bubble).toHaveClass("whitespace-pre-wrap");
  });

  it("keeps a prompt plain text with no chip when it does not start with a command", () => {
    const { container } = render(<PromptView text={"**sửa** /review\ndòng hai"} />);
    expect(container.querySelector(".cmd-chip, strong")).toBeNull();
    expect(container.querySelector(".bubble")!.textContent).toBe("**sửa** /review\ndòng hai");
  });
});

describe("Thinking line (SRS-FR-149)", () => {
  it("reads Đã nghĩ N giây, at least 1, or Đã nghĩ without a duration", () => {
    const { rerender } = render(<ThinkingLine durationMs={2400} />);
    expect(screen.getByText("Đã nghĩ 2 giây")).toBeInTheDocument();
    rerender(<ThinkingLine durationMs={300} />);
    expect(screen.getByText("Đã nghĩ 1 giây")).toBeInTheDocument();
    rerender(<ThinkingLine />);
    expect(screen.getByText("Đã nghĩ")).toBeInTheDocument();
  });
});
