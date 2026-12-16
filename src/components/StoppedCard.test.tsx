import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { labels } from "../labels";
import { type Obstacle, StoppedCard, type Stopped } from "./StoppedCard";

const at = new Date(2026, 11, 12, 9, 12).getTime();

function show(over: Partial<Stopped> = {}) {
  vi.spyOn(Date, "now").mockReturnValue(new Date(2026, 11, 12, 14, 0).getTime());
  const on = { reopen: vi.fn(), drop: vi.fn() };
  const stopped: Stopped = { at, code: 1, opening: false, obstacle: null, ...over };
  render(<StoppedCard paneId="p1" name="Sửa login" stopped={stopped} hasHistory onReopen={on.reopen} onDrop={on.drop} />);
  return on;
}
const card = () => screen.getByRole("group", { name: labels.stoppedTitle });
const buttons = () => within(card()).getAllByRole("button").map((b) => b.textContent);

describe("StoppedCard (SRS-FR-028, SRS-FR-194 to SRS-FR-196)", () => {
  it("names the session, says when and how it stopped, and offers Bỏ and Mở lại", async () => {
    const on = show();
    expect(within(card()).getByText("Bị ngắt · 09:12")).toBeInTheDocument();
    expect(within(card()).getByText("Phiên này bị ngắt")).toBeInTheDocument();
    expect(within(card()).getByText("Sửa login")).toBeInTheDocument();
    expect(card()).toHaveTextContent("Claude Code thoát bất thường (mã thoát 1) lúc 09:12.");
    expect(buttons()).toEqual(["Bỏ", "Mở lại"]);

    await userEvent.click(screen.getByRole("button", { name: "Mở lại" }));
    await userEvent.click(screen.getByRole("button", { name: "Bỏ" }));
    expect(on.reopen).toHaveBeenCalledTimes(1);
    expect(on.drop).toHaveBeenCalledTimes(1);
  });

  it("gives no time when none is known", () => {
    show({ at: null, code: null });
    expect(within(card()).getByText("Bị ngắt")).toBeInTheDocument();
    expect(card()).not.toHaveTextContent("thoát bất thường");
  });

  it("locks both buttons while it reopens", () => {
    show({ opening: true });
    expect(buttons()).toEqual(["Bỏ", "Đang mở lại…"]);
    for (const button of within(card()).getAllByRole("button")) expect(button).toBeDisabled();
  });

  it.each<[Obstacle["kind"], string]>([
    ["folder_missing", "Không còn folder"],
    ["conversation_missing", "Không còn hội thoại"],
  ])("offers only Bỏ for %s", (kind, reason) => {
    show({ obstacle: { kind } as Obstacle });
    expect(within(card()).getByText("Không mở lại được")).toBeInTheDocument();
    expect(card()).toHaveTextContent(reason);
    expect(buttons()).toEqual(["Bỏ"]);
  });

  it("says why reopening failed and offers Thử lại", () => {
    show({ obstacle: { kind: "failed", detail: "Không khởi động được Claude Code" } });
    expect(within(card()).getByRole("alert")).toHaveTextContent("Không mở lại được: Không khởi động được Claude Code");
    expect(buttons()).toEqual(["Bỏ", "Thử lại"]);
  });
});
