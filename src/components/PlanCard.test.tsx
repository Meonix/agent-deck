import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { labels } from "../labels";
import { PlanCard } from "./PlanCard";

describe("PlanCard (SRS-FR-167)", () => {
  const PLAN = "# Kế hoạch\n\n1. Thêm hàm `refresh()`\n2. Viết test";

  function renderPlan(over: { plan?: string | null; busy?: boolean; offerAuto?: boolean } = {}) {
    const onAnswer = vi.fn();
    render(<PlanCard plan={over.plan === undefined ? PLAN : over.plan} busy={over.busy} offerAuto={over.offerAuto} onAnswer={onAnswer} />);
    const card = screen.getByRole("group", { name: labels.planHeading });
    return {
      user: userEvent.setup(),
      onAnswer,
      card,
      feedback: () => within(card).getByRole("textbox", { name: labels.planFeedback }),
      button: (name: string) => within(card).queryByRole("button", { name }),
    };
  }

  it("shows the plan as markdown, then Góp ý, Duyệt · hỏi từng lần and Duyệt · tự động", () => {
    const { card } = renderPlan();
    expect(within(card).getByText(labels.planHeading)).toHaveClass("side-label");
    expect(within(card).getByRole("heading", { name: "Kế hoạch" })).toBeInTheDocument();
    expect(within(card).getAllByRole("listitem").map((li) => li.textContent)).toEqual(["Thêm hàm refresh()", "Viết test"]);
    expect(within(card).getByText("refresh()").tagName).toBe("CODE");
    expect(within(card).getAllByRole("button").map((b) => b.textContent)).toEqual([labels.feedback, labels.approveManual, labels.approveAuto]);
  });

  it("approves in auto mode or asking each time", async () => {
    const { user, button, onAnswer } = renderPlan();
    await user.click(button(labels.approveAuto)!);
    expect(onAnswer).toHaveBeenLastCalledWith({ plan: "auto" });
    await user.click(button(labels.approveManual)!);
    expect(onAnswer).toHaveBeenLastCalledWith({ plan: "manual" });
  });

  it("keeps Góp ý disabled while the feedback is empty, then sends what was typed (SC-7)", async () => {
    const { user, feedback, button, onAnswer } = renderPlan();
    expect(button(labels.feedback)).toBeDisabled();
    await user.type(feedback(), "   ");
    expect(button(labels.feedback)).toBeDisabled();
    await user.clear(feedback());
    await user.type(feedback(), " thêm test ");
    await user.click(button(labels.feedback)!);
    expect(onAnswer).toHaveBeenCalledWith({ plan: "feedback", message: "thêm test" });
    expect(feedback()).toHaveAttribute("maxlength", "4000");
  });

  it("disables every button while an answer is on its way", async () => {
    const { user, feedback, card } = renderPlan({ busy: true });
    await user.type(feedback(), "thêm test");
    expect(within(card).getAllByRole("button").every((b) => (b as HTMLButtonElement).disabled)).toBe(true);
  });

  it("offers no Duyệt · tự động for a plan read off the screen, and points to Term when its text is not all there", () => {
    const { button, card } = renderPlan({ plan: null, offerAuto: false });
    expect(button(labels.approveAuto)).toBeNull();
    expect(button(labels.approveManual)).toBeInTheDocument();
    expect(within(card).getByText(labels.planInTerm)).toBeInTheDocument();
  });
});
