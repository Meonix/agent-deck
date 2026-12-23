import { act, fireEvent, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { PanelKey, PanelOutcome } from "../api/sessions";
import { labels } from "../labels";
import { fakeSessions } from "../test/fakes";
import { PanelCard } from "./PanelCard";

const BTW = "/btw what is 2+2? answer in one word\n  Four\n↑/↓ to scroll · c to copy · f to fork · Esc to close";
const USAGE = "Settings  Status   Config   Usage   Stats\nCurrent week (all models)\nEsc to close";
const CARD_HEIGHT = 200;

const group = () => screen.getByRole("group", { name: labels.panelGroup });
const buttons = () => within(group()).getAllByRole("button").map((button) => button.getAttribute("aria-label"));

function card(text: string, keys: PanelKey[], outcome: PanelOutcome = "taken") {
  const client = fakeSessions();
  vi.mocked(client.pressPanel).mockResolvedValue(outcome);
  const view = render(<PanelCard panel={{ text, keys }} paneId="p1" client={client} />);
  const pressed = () => vi.mocked(client.pressPanel).mock.calls;
  return { client, view, pressed };
}

/** jsdom lays nothing out, so the text's height is given. */
function textHeight(height: number) {
  vi.spyOn(HTMLElement.prototype, "scrollHeight", "get").mockReturnValue(height);
  vi.spyOn(HTMLElement.prototype, "clientHeight", "get").mockReturnValue(CARD_HEIGHT);
}

describe("PanelCard (SRS-FR-221)", () => {
  afterEach(() => vi.restoreAllMocks());

  it("shows the panel text and only the keys the panel takes, in key order", () => {
    card(BTW, ["close", "down", "up"]);
    const pre = within(group()).getByText(/Four/);
    expect(pre.tagName).toBe("PRE");
    expect(pre.textContent).toBe(BTW);
    expect(group()).toHaveClass("strip");
    expect(buttons()).toEqual(["Cuộn lên", "Cuộn xuống", "Đóng"]);
  });

  it("presses each key of the pane, with the text seen", async () => {
    const user = userEvent.setup();
    const { pressed } = card(BTW, ["up", "down", "left", "right", "space", "enter", "close"]);
    expect(buttons()).toEqual(["Cuộn lên", "Cuộn xuống", "Sang trái", "Sang phải", "Space", "Enter", "Đóng"]);
    for (const name of buttons()) await user.click(within(group()).getByRole("button", { name: name! }));
    expect(pressed()).toEqual(["up", "down", "left", "right", "space", "enter", "close"].map((key) => ["p1", key, BTW]));
  });

  it("Scroll a long panel: ↑ ↓ move the text of the card and press nothing", async () => {
    textHeight(CARD_HEIGHT * 4);
    const user = userEvent.setup();
    const { pressed } = card(USAGE, ["left", "right", "close"]);
    expect(buttons()).toEqual(["Cuộn lên", "Cuộn xuống", "Sang trái", "Sang phải", "Đóng"]);
    const pre = within(group()).getByText(/Current week/);
    await user.click(screen.getByRole("button", { name: "Cuộn xuống" }));
    expect(pre.scrollTop).toBeGreaterThan(CARD_HEIGHT / 2);
    expect(pre.scrollTop).toBeLessThan(CARD_HEIGHT);
    await user.click(screen.getByRole("button", { name: "Cuộn lên" }));
    expect(pre.scrollTop).toBe(0);
    expect(pressed()).toEqual([]);
  });

  it("a panel that takes ↑ ↓ gets them even when its text overflows", async () => {
    textHeight(CARD_HEIGHT * 4);
    const user = userEvent.setup();
    const { pressed } = card(USAGE, ["down", "close"]);
    await user.click(screen.getByRole("button", { name: "Cuộn xuống" }));
    expect(pressed()).toEqual([["p1", "down", USAGE]]);
  });

  it("nothing to scroll: a short text has no arrows until it no longer fits", () => {
    textHeight(CARD_HEIGHT);
    const { view, client } = card(USAGE, ["close"]);
    expect(buttons()).toEqual(["Đóng"]);
    textHeight(CARD_HEIGHT + 1);
    fireEvent(window, new Event("resize"));
    expect(buttons()).toEqual(["Cuộn lên", "Cuộn xuống", "Đóng"]);
    textHeight(CARD_HEIGHT);
    view.rerender(<PanelCard panel={{ text: "/btw 2+2?", keys: ["close"] }} paneId="p1" client={client} />);
    expect(buttons()).toEqual(["Đóng"]);
  });

  it("The panel changed: says so until a key is taken", async () => {
    const user = userEvent.setup();
    const { client } = card(BTW, ["enter", "close"], "changed");
    await user.click(screen.getByRole("button", { name: "Enter" }));
    expect(await within(group()).findByRole("alert")).toHaveTextContent("Bảng vừa đổi, bấm lại.");
    vi.mocked(client.pressPanel).mockResolvedValue("taken");
    await user.click(screen.getByRole("button", { name: "Enter" }));
    expect(screen.queryByRole("alert")).not.toBeInTheDocument();
  });

  it("The panel changed: the refusal goes when the panel text changes", async () => {
    const user = userEvent.setup();
    const { client, view } = card(BTW, ["enter", "close"], "changed");
    await user.click(screen.getByRole("button", { name: "Enter" }));
    expect(await within(group()).findByRole("alert")).toHaveTextContent("Bảng vừa đổi, bấm lại.");
    view.rerender(<PanelCard panel={{ text: USAGE, keys: ["enter", "close"] }} paneId="p1" client={client} />);
    expect(screen.queryByRole("alert")).not.toBeInTheDocument();
  });

  it("an answer that comes late does not cover the answer to the last key", async () => {
    const user = userEvent.setup();
    const { client } = card(BTW, ["up", "down", "close"]);
    let answerFirst: (outcome: PanelOutcome) => void = () => {};
    vi.mocked(client.pressPanel).mockReturnValueOnce(new Promise((resolve) => (answerFirst = resolve)));
    await user.click(screen.getByRole("button", { name: "Cuộn lên" }));
    await user.click(screen.getByRole("button", { name: "Cuộn xuống" }));
    await act(async () => answerFirst("changed"));
    expect(screen.queryByRole("alert")).not.toBeInTheDocument();
  });

  it("says the key was not sent, and nothing when the panel is already gone", async () => {
    const user = userEvent.setup();
    const { client } = card(BTW, ["right", "close"], "gone");
    await user.click(screen.getByRole("button", { name: "Sang phải" }));
    expect(screen.queryByRole("alert")).not.toBeInTheDocument();
    vi.mocked(client.pressPanel).mockResolvedValue("failed");
    await user.click(screen.getByRole("button", { name: "Sang phải" }));
    expect(await screen.findByRole("alert")).toHaveTextContent("Không gửi được phím.");
  });

  it("a press keeps the keyboard where it is", () => {
    card(BTW, ["enter", "close"]);
    for (const button of within(group()).getAllByRole("button")) expect(fireEvent.pointerDown(button)).toBe(false);
  });
});
