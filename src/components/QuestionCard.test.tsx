import { act, fireEvent, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { createRef } from "react";
import { describe, expect, it, vi } from "vitest";
import type { RequestQuestion } from "../api/sessions";
import { labels } from "../labels";
import { QuestionCard, type QuestionKeys } from "./QuestionCard";

const LIB: RequestQuestion = {
  question: "Dùng thư viện nào?",
  header: "Thư viện",
  multiSelect: false,
  options: [
    { label: "zod", description: "Schema trước, type sau" },
    { label: "yup", description: "" },
  ],
};
const WHERE: RequestQuestion = {
  question: "Chạy test ở đâu?",
  header: "Test",
  multiSelect: true,
  options: [
    { label: "local", description: "" },
    { label: "ci", description: "" },
  ],
};

function renderCard(questions = [LIB, WHERE], over: { n?: number | null; busy?: boolean; skip?: boolean } = {}) {
  const on = { send: vi.fn(), skip: vi.fn() };
  const n = over.n === undefined ? 4 : over.n;
  render(<QuestionCard n={n} questions={questions} busy={over.busy} onSend={on.send} onSkip={over.skip === false ? undefined : on.skip} />);
  const card = screen.getByRole("group", { name: n === null ? labels.questionHeading : labels.questionNumber(n) });
  const question = (text: string) => within(card).getByRole("group", { name: text });
  return {
    user: userEvent.setup(),
    on,
    card,
    question,
    option: (q: string, name: string) => within(question(q)).getByRole(within(question(q)).queryAllByRole("checkbox").length ? "checkbox" : "radio", { name }),
    other: (q: string) => within(question(q)).getByRole("textbox", { name: labels.other }),
    send: () => within(card).getByRole("button", { name: labels.send }),
    skip: () => within(card).queryByRole("button", { name: labels.skip }),
  };
}

describe("QuestionCard (SRS-FR-166)", () => {
  it("shows Câu hỏi #4 with every question, its header, each option with its description, Khác…, Bỏ qua and Gửi", () => {
    const { card, question, other, send, skip } = renderCard();
    expect(within(card).getByText(labels.questionNumber(4))).toHaveClass("side-label");
    expect(within(question(LIB.question)).getByText("Thư viện")).toBeInTheDocument();
    expect(within(question(WHERE.question)).getByText("Test")).toBeInTheDocument();
    expect(within(question(LIB.question)).getAllByRole("radio").map((r) => r.getAttribute("value"))).toEqual(["zod", "yup"]);
    expect(within(question(WHERE.question)).getAllByRole("checkbox").map((r) => r.getAttribute("value"))).toEqual(["local", "ci"]);
    expect(within(question(LIB.question)).getByRole("radio", { name: "zod" })).toHaveAccessibleDescription("Schema trước, type sau");
    expect(other(LIB.question)).toHaveAttribute("placeholder", labels.other);
    expect(other(WHERE.question)).toHaveAttribute("placeholder", labels.other);
    expect(skip()).toBeEnabled();
    expect(send()).toBeDisabled();
  });

  it("keeps Gửi disabled until every question has an answer", async () => {
    const { user, option, send } = renderCard();
    await user.click(option(LIB.question, "zod"));
    expect(send()).toBeDisabled();
    await user.click(option(WHERE.question, "ci"));
    expect(send()).toBeEnabled();
    await user.click(option(WHERE.question, "ci"));
    expect(send()).toBeDisabled();
  });

  it("sends each question's answer, several choices joined with a comma in the order of the options (SC-5)", async () => {
    const { user, option, send, on } = renderCard();
    await user.click(option(LIB.question, "zod"));
    await user.click(option(WHERE.question, "ci"));
    await user.click(option(WHERE.question, "local"));
    await user.click(send());
    expect(on.send).toHaveBeenCalledWith(["zod", "local, ci"]);
  });

  it("answers a single choice with Khác… alone, and adds Khác… to the choices of a multiple choice", async () => {
    const { user, option, other, send, on } = renderCard();
    await user.click(option(LIB.question, "zod"));
    await user.type(other(LIB.question), "valibot");
    expect(option(LIB.question, "zod")).not.toBeChecked();
    await user.click(option(WHERE.question, "local"));
    await user.type(other(WHERE.question), "e2e");
    expect(option(WHERE.question, "local")).toBeChecked();
    await user.click(send());
    expect(on.send).toHaveBeenCalledWith(["valibot", "local, e2e"]);

    await user.click(option(LIB.question, "yup"));
    expect(other(LIB.question)).toHaveValue("");
  });

  it("toggles two options of the same label on their own", async () => {
    const twins = (multiSelect: boolean): RequestQuestion => ({
      question: multiSelect ? "Bật gì?" : "Chọn gì?",
      header: "",
      multiSelect,
      options: [
        { label: "cache", description: "đọc" },
        { label: "cache", description: "ghi" },
      ],
    });
    const { user, question, send, on } = renderCard([twins(false), twins(true)]);
    const [radioRead, radioWrite] = within(question("Chọn gì?")).getAllByRole("radio");
    const [boxRead, boxWrite] = within(question("Bật gì?")).getAllByRole("checkbox");
    await user.click(radioWrite);
    expect(radioRead).not.toBeChecked();
    expect(radioWrite).toBeChecked();
    await user.click(boxRead);
    expect(boxRead).toBeChecked();
    expect(boxWrite).not.toBeChecked();
    await user.click(boxWrite);
    await user.click(boxRead);
    expect(boxRead).not.toBeChecked();
    expect(boxWrite).toBeChecked();
    await user.click(send());
    expect(on.send).toHaveBeenCalledWith(["cache", "cache"]);
  });

  it("keeps Gửi disabled while an answer is over 2000 characters, as the app refuses it", async () => {
    const { user, option, other, send } = renderCard([WHERE]);
    fireEvent.change(other(WHERE.question), { target: { value: "x".repeat(2000) } });
    expect(send()).toBeEnabled();
    await user.click(option(WHERE.question, "ci"));
    expect(send()).toBeDisabled();
  });

  it("takes no Khác… of spaces only as an answer", async () => {
    const { user, other, send } = renderCard([LIB]);
    await user.type(other(LIB.question), "   ");
    expect(send()).toBeDisabled();
  });

  it("skips with Bỏ qua", async () => {
    const { user, skip, on } = renderCard();
    await user.click(skip()!);
    expect(on.skip).toHaveBeenCalledTimes(1);
    expect(on.send).not.toHaveBeenCalled();
  });

  it("disables Bỏ qua and Gửi while an answer is on its way", () => {
    const { skip, send } = renderCard([LIB], { busy: true });
    expect(skip()).toBeDisabled();
    expect(send()).toBeDisabled();
  });

  it("heads a question read off the screen with Claude Code hỏi, with no Bỏ qua", () => {
    const { skip } = renderCard([LIB], { n: null, skip: false });
    expect(skip()).toBeNull();
  });

  it("gives a clicked option the keyboard, so ↑/↓ go on from it where a click alone does not focus a radio", async () => {
    const { user, option } = renderCard([LIB]);
    // Unlike user.click, fireEvent.click moves no focus, as in macOS WebKit.
    fireEvent.click(option(LIB.question, "zod"));
    expect(option(LIB.question, "zod")).toHaveFocus();
    await user.keyboard("{ArrowDown}");
    expect(option(LIB.question, "yup")).toBeChecked();
    await user.keyboard("{ArrowUp}");
    expect(option(LIB.question, "zod")).toBeChecked();
  });

  it("moves the keyboard into the first question's options, choosing the first one, and keeps a typed Khác…", async () => {
    const keys = createRef<QuestionKeys>();
    const { rerender } = render(<QuestionCard n={4} questions={[LIB, WHERE]} onSend={vi.fn()} keysRef={keys} />);
    act(() => keys.current!.enter());
    expect(screen.getByRole("radio", { name: "zod" })).toHaveFocus();
    expect(screen.getByRole("radio", { name: "zod" })).toBeChecked();
    rerender(<QuestionCard key="next" n={5} questions={[LIB]} onSend={vi.fn()} keysRef={keys} />);
    const other = screen.getByRole("textbox", { name: labels.other });
    await userEvent.type(other, "valibot");
    act(() => keys.current!.enter());
    expect(screen.getByRole("radio", { name: "zod" })).toHaveFocus();
    expect(other).toHaveValue("valibot");
  });

  it("does not take the keyboard when it appears", () => {
    const input = document.createElement("textarea");
    document.body.appendChild(input);
    input.focus();
    renderCard();
    expect(input).toHaveFocus();
    input.remove();
  });
});
