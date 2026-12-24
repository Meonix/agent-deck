import { act, fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { labels } from "../labels";
import { QuoteButton } from "./QuoteButton";

function renderChat() {
  const onQuote = vi.fn();
  render(
    <div>
      <div data-text="">
        <p>dùng junction</p>
        <p>rồi chạy lại</p>
      </div>
      <div data-text="">
        <p>câu khác</p>
      </div>
      <div data-testid="prompt">xem lỗi build</div>
      <QuoteButton onQuote={onQuote} />
    </div>,
  );
  return onQuote;
}

/** Selects from `start` to `end` the way a drag does, then lets the document announce it. */
function select(start: Node, startOffset: number, end: Node, endOffset: number) {
  act(() => {
    document.getSelection()!.setBaseAndExtent(start, startOffset, end, endOffset);
    document.dispatchEvent(new Event("selectionchange"));
  });
}

const textOf = (content: string) => screen.getByText(content).firstChild!;
const button = () => screen.queryByRole("button", { name: labels.quoteSelection });

describe("Trích vào prompt (SRS-FR-211)", () => {
  it("quotes a selection inside one answer of Claude", () => {
    const onQuote = renderChat();
    select(textOf("dùng junction"), 0, textOf("dùng junction"), "dùng junction".length);
    fireEvent.click(button()!);
    expect(onQuote).toHaveBeenCalledWith("> dùng junction\n");
    expect(button()).toBeNull();
  });

  it("offers nothing for a prompt, a run across two answers or an empty selection", () => {
    renderChat();
    select(textOf("xem lỗi build"), 0, textOf("xem lỗi build"), 3);
    expect(button()).toBeNull();
    select(textOf("rồi chạy lại"), 0, textOf("câu khác"), 3);
    expect(button()).toBeNull();
    select(textOf("dùng junction"), 2, textOf("dùng junction"), 2);
    expect(button()).toBeNull();
  });

  it("shows only in the pane whose answer is selected", () => {
    render(
      <div>
        <div data-view="chat" data-testid="one">
          <div data-text="">ở ô một</div>
          <QuoteButton onQuote={vi.fn()} />
        </div>
        <div data-view="chat" data-testid="two">
          <div data-text="">ở ô hai</div>
          <QuoteButton onQuote={vi.fn()} />
        </div>
      </div>,
    );
    select(textOf("ở ô một"), 0, textOf("ở ô một"), 4);
    expect(screen.getAllByRole("button", { name: labels.quoteSelection })).toHaveLength(1);
    expect(screen.getByTestId("one")).toContainElement(button());
  });

  it("follows a new selection after a press on the button that was let go elsewhere", () => {
    const onQuote = renderChat();
    select(textOf("dùng junction"), 0, textOf("dùng junction"), 4);
    fireEvent.mouseDown(button()!);
    fireEvent.mouseUp(document.body);
    select(textOf("rồi chạy lại"), 0, textOf("rồi chạy lại"), 3);
    fireEvent.click(button()!);
    expect(onQuote).toHaveBeenCalledWith("> rồi\n");
  });

  it("goes once the selection is cleared", () => {
    renderChat();
    select(textOf("dùng junction"), 0, textOf("dùng junction"), 4);
    expect(button()).not.toBeNull();
    act(() => {
      document.getSelection()!.removeAllRanges();
      document.dispatchEvent(new Event("selectionchange"));
    });
    expect(button()).toBeNull();
  });
});
