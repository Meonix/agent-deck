import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { act } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import css from "../index.css?raw";
import { labels } from "../labels";
import { type ChatEntry, type ChatState } from "./chatState";
import { ChatView } from "./ChatView";
import { scrollTop, scrollViewportTo, stubLayout } from "../test/layout";

const chat = (items: ChatEntry[], over: Partial<ChatState> = {}): ChatState => ({ loading: false, unreadable: false, items, held: {}, ...over });

const PROMPT: ChatEntry = { kind: "prompt", key: "u1:0", text: "sửa lỗi đăng nhập" };
const READ: ChatEntry = {
  kind: "tool",
  key: "a1:0",
  id: "t1",
  name: "Read",
  arg: "src/login.ts",
  result: { text: "export function login() {}", isError: false, images: 0 },
};
const REPLY: ChatEntry = { kind: "reply", key: "a2:0", text: "Đã sửa lỗi token hết hạn.\nChạy lại test đã qua." };

const log = () => screen.getByRole("log", { name: labels.chatLog });
const viewport = () => log().querySelector<HTMLElement>('[style*="overflow-y: auto"]')!;
// virtua applies measurements and scrolls on a timer, so a test waits a moment before it looks.
const settle = (ms = 50) => act(async () => void (await new Promise((resolve) => setTimeout(resolve, ms))));

beforeEach(() => stubLayout());
afterEach(() => {
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
});

describe("Chat view (SRS-FR-149)", () => {
  it("is a polite log that can take focus", async () => {
    render(<ChatView chat={chat([])} />);
    await settle();
    expect(log()).toHaveAttribute("aria-live", "polite");
    expect(log()).toHaveAttribute("tabindex", "-1");
  });

  it("shows the prompt bubble, the tool card and the reply in order", async () => {
    render(<ChatView chat={chat([PROMPT, READ, REPLY])} />);
    await settle();
    const bubble = within(log()).getByText(PROMPT.text);
    expect(bubble).toHaveClass("bubble", "ml-auto", "max-w-[70%]");
    const card = within(log()).getByRole("button", { name: "Read src/login.ts" });
    expect(card).toHaveClass("tool");
    expect(card).toHaveAttribute("aria-expanded", "false");
    expect(within(card).getByText("src/login.ts")).toHaveClass("font-mono");
    const reply = within(log()).getByText((_, el) => el?.tagName === "P" && el.textContent === REPLY.text);
    expect(bubble.compareDocumentPosition(card) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
    expect(card.compareDocumentPosition(reply) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
  });

  it("renders a reply as markdown and keeps the line breaks of plain text", async () => {
    render(<ChatView chat={chat([{ kind: "reply", key: "r", text: "**đậm**\ndòng hai" }, { kind: "reply", key: "r2", text: "dòng một\ndòng hai" }])} />);
    await settle();
    expect(within(log()).getByText("đậm").tagName).toBe("STRONG");
    const plain = within(log()).getByText((_, el) => el?.tagName === "P" && el.textContent === "dòng một\ndòng hai");
    expect(plain).toHaveClass("whitespace-pre-wrap");
  });

  it("shows the thinking line before the reply and not the thinking text", async () => {
    render(<ChatView chat={chat([PROMPT, { kind: "thinking", key: "th", durationMs: 2400 }, REPLY])} />);
    await settle();
    const thought = within(log()).getByText("Đã nghĩ 2 giây");
    const reply = within(log()).getByText(/Đã sửa lỗi token hết hạn/);
    expect(thought.compareDocumentPosition(reply) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
  });

  it("shows a /command prompt with its chip", async () => {
    render(<ChatView chat={chat([{ kind: "prompt", key: "u", text: "/review src/login.ts" }])} />);
    await settle();
    expect(within(log()).getByText("/review")).toHaveClass("cmd-chip");
  });

  it("opens a tool card to show its result", async () => {
    const user = userEvent.setup();
    render(<ChatView chat={chat([READ])} />);
    await settle();
    expect(screen.queryByText("export function login() {}")).toBeNull();
    const card = screen.getByRole("button", { name: "Read src/login.ts" });
    await user.click(card);
    expect(card).toHaveAttribute("aria-expanded", "true");
    const result = screen.getByText("export function login() {}");
    expect(result.tagName).toBe("PRE");
    expect(result).not.toHaveClass("w-err");
    await user.click(card);
    expect(card).toHaveAttribute("aria-expanded", "false");
    expect(screen.queryByText("export function login() {}")).toBeNull();
  });

  it("shows an error result in red", async () => {
    const user = userEvent.setup();
    const failed: ChatEntry = { ...READ, result: { text: "File does not exist.", isError: true, images: 0 } };
    render(<ChatView chat={chat([failed])} />);
    await settle();
    await user.click(screen.getByRole("button", { name: "Read src/login.ts" }));
    expect(screen.getByText("File does not exist.")).toHaveClass("w-err");
  });

  it("spins on a call without a result", async () => {
    const running: ChatEntry = { kind: "tool", key: "b", id: "t2", name: "Bash", arg: "cargo build", result: null };
    render(<ChatView chat={chat([running])} />);
    await settle();
    const card = screen.getByRole("button", { name: `Bash cargo build ${labels.toolRunning}` });
    expect(card.querySelector("svg.icon-spinner")).not.toBeNull();
  });

  it("groups the calls between two texts into one closed line (SRS-FR-216)", async () => {
    const bash = (n: number): ChatEntry => ({ kind: "tool", key: `b${n}`, id: `b${n}`, name: "Bash", arg: `cmd ${n}`, result: { text: "", isError: false, images: 0 } });
    render(<ChatView chat={chat([PROMPT, bash(1), bash(2), REPLY])} />);
    await settle();
    expect(within(log()).getByRole("button", { name: "Chạy 2 lệnh" })).toHaveAttribute("aria-expanded", "false");
    expect(within(log()).queryByRole("button", { name: "Bash cmd 1" })).toBeNull();
  });

  it("shows skeleton bars and no Đang tải text while loading", async () => {
    render(<ChatView chat={chat([], { loading: true })} />);
    await settle();
    expect(log().querySelectorAll(".skel")).toHaveLength(4);
    expect(log()).toHaveAttribute("aria-busy", "true");
    expect(screen.queryByText(/Đang tải/)).toBeNull();
  });

  it("is empty and shows no error for a conversation without entries", async () => {
    render(<ChatView chat={chat([])} />);
    await settle();
    expect(log()).toBeEmptyDOMElement();
    expect(log()).not.toHaveAttribute("aria-busy", "true");
  });
});

describe("Unreadable conversation (SRS-FR-153)", () => {
  it("shows Không đọc được hội thoại, xem ở Term with the alert icon", async () => {
    render(<ChatView chat={chat([PROMPT], { unreadable: true })} />);
    await settle();
    const callout = within(log()).getByText(labels.chatUnreadable);
    expect(callout).toHaveClass("callout-err");
    expect(callout.querySelector("svg")).toHaveClass("icon-alert");
    expect(screen.queryByText(PROMPT.text)).toBeNull();
  });
});

describe("Chat list (SRS-FR-149, SRS-FR-219)", () => {
  const say = (n: number): ChatEntry => ({ kind: "reply", key: `m${n}`, text: `tin ${n}` });
  const many = (count: number) => Array.from({ length: count }, (_, n) => say(n));
  const shown = () => log().querySelectorAll(".md-body").length;
  const newest = () => screen.queryByRole("button", { name: labels.chat.toNewest });

  it("draws only the rows in view of a long conversation, the newest ones", async () => {
    render(<ChatView chat={chat(many(200))} />);
    await settle();
    expect(shown()).toBeGreaterThan(0);
    expect(shown()).toBeLessThan(200);
    expect(screen.getByText("tin 199")).toBeInTheDocument();
    expect(screen.queryByText("tin 0")).toBeNull();
  });

  it("follows new entries at the end, with no Về tin mới nhất", async () => {
    const { rerender } = render(<ChatView chat={chat(many(200))} />);
    await settle();
    rerender(<ChatView chat={chat(many(201))} />);
    await settle();
    expect(screen.getByText("tin 200")).toBeInTheDocument();
    expect(newest()).toBeNull();
  });

  it("stays where it is when scrolled up and Về tin mới nhất brings the newest into view", async () => {
    const { rerender } = render(<ChatView chat={chat(many(200))} />);
    await settle();
    await settle(400);
    await act(async () => scrollViewportTo(viewport(), 1000));
    await settle();
    const button = newest()!;
    expect(button).toBeInTheDocument();
    rerender(<ChatView chat={chat(many(201))} />);
    await settle();
    expect(scrollTop(viewport())).toBe(1000);
    expect(screen.queryByText("tin 200")).toBeNull();
    await userEvent.setup().click(button);
    await settle();
    expect(screen.getByText("tin 200")).toBeInTheDocument();
    expect(newest()).toBeNull();
  });

  it("counts as at the end within 24px", async () => {
    render(<ChatView chat={chat(many(50))} />);
    await settle();
    await settle(400);
    const end = scrollTop(viewport());
    await act(async () => scrollViewportTo(viewport(), end - 24));
    await settle();
    expect(newest()).toBeNull();
    await act(async () => scrollViewportTo(viewport(), end - 25));
    await settle();
    expect(newest()).toBeInTheDocument();
  });
});

describe("Turns (SRS-FR-217, SRS-FR-218)", () => {
  const at = (minute: number) => new Date(2026, 10, 1, 9, minute).toISOString();
  const read = (arg: string): ChatEntry => ({ kind: "tool", key: `r:${arg}`, id: `r:${arg}`, name: "Read", arg, result: { text: `nội dung ${arg}`, isError: false, images: 0 } });
  const ASK: ChatEntry = { kind: "prompt", key: "u1", text: "sửa login", time: at(0) };
  const FIRST: ChatEntry = { kind: "reply", key: "a1", text: "Tôi đọc trước.", time: at(0) };
  const ANSWER: ChatEntry = { kind: "reply", key: "a2", text: "**Xong.** Đã sửa `login.ts`.", time: at(2) };
  const END: ChatEntry = { kind: "turnEnd", key: "e1", durationMs: 130_000 };
  const WORK = [ASK, FIRST, read("a.ts"), read("b.ts"), ANSWER];
  const show = async (items: ChatEntry[]) => {
    const view = render(<ChatView chat={chat(items)} />);
    await settle();
    return view;
  };
  const copy = () => screen.queryByRole("button", { name: labels.chat.copyAnswer });

  it("folds a finished turn into Làm trong 2m 10s above its answer, and opening it shows the steps", async () => {
    const user = userEvent.setup();
    await show([...WORK, END]);
    const line = screen.getByRole("button", { name: "Làm trong 2m 10s" });
    expect(line).toHaveAttribute("aria-expanded", "false");
    expect(screen.getByText("sửa login").compareDocumentPosition(line) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
    expect(line.compareDocumentPosition(screen.getByText("Xong.")) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
    expect(screen.queryByText("Tôi đọc trước.")).toBeNull();
    expect(screen.queryByText("Đọc 2 file")).toBeNull();
    await user.click(line);
    await settle();
    expect(screen.getByText("Tôi đọc trước.")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Đọc 2 file" })).toBeInTheDocument();
    await user.click(line);
    await settle();
    expect(screen.queryByText("Tôi đọc trước.")).toBeNull();
  });

  it("shows the steps of a turn still running, with no fold and no answer tools", async () => {
    await show(WORK);
    expect(screen.getByText("Tôi đọc trước.")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Đọc 2 file" })).toBeInTheDocument();
    expect(screen.queryByText(/Làm trong/)).toBeNull();
    expect(copy()).toBeNull();
  });

  it("does not fold a turn with no known time; the next prompt finishes it with the prompt-to-answer time", async () => {
    const untimed = WORK.map((entry) => ("time" in entry ? { ...entry, time: undefined } : entry));
    const { unmount } = await show([...untimed, { kind: "prompt", key: "u2", text: "tiếp" }]);
    expect(screen.getByRole("button", { name: "Đọc 2 file" })).toBeInTheDocument();
    expect(screen.queryByText(/Làm trong/)).toBeNull();
    unmount();
    await show([...WORK, { kind: "prompt", key: "u2", text: "tiếp", time: at(3) }]);
    expect(screen.getByRole("button", { name: "Làm trong 2m 0s" })).toBeInTheDocument();
  });

  it("does not fold a turn with no tool call, and still gives its answer the answer tools", async () => {
    await show([ASK, ANSWER, END]);
    expect(screen.queryByText(/Làm trong/)).toBeNull();
    expect(copy()).toBeInTheDocument();
  });

  it("copies the answer as markdown, reads Đã chép, and shows the answer's local time", async () => {
    const writeText = vi.fn(async () => {});
    Object.defineProperty(navigator, "clipboard", { configurable: true, value: { writeText } });
    const MORE: ChatEntry = { kind: "reply", key: "a3", text: "Chạy lại test đã qua.", time: at(2) };
    await show([...WORK, MORE, END]);
    expect(screen.getByText("09:02")).toBeInTheDocument();
    await act(async () => copy()!.click());
    expect(writeText).toHaveBeenCalledWith("**Xong.** Đã sửa `login.ts`.\n\nChạy lại test đã qua.");
    expect(screen.getByRole("button", { name: labels.chat.copied })).toBeInTheDocument();
    expect(screen.getByText(labels.chat.copied)).toBeVisible();
    Reflect.deleteProperty(navigator, "clipboard");
  });

  it("Về đầu lượt puts the turn's prompt at the top of the list", async () => {
    stubLayout(400, (element) => (element.textContent?.includes("Xong.") ? 900 : 50));
    const before = Array.from({ length: 4 }, (_, n): ChatEntry => ({ kind: "reply", key: `o${n}`, text: `cũ ${n}` }));
    await show([...before, ...WORK, END]);
    await settle(400);
    const bottom = scrollTop(viewport());
    const buttons = screen.getAllByRole("button", { name: labels.chat.toTurnStart });
    await act(async () => buttons[buttons.length - 1].click());
    await settle(400);
    // Above the prompt: the four earlier replies and the answer tools of their turn.
    expect(scrollTop(viewport())).toBe(5 * 50);
    expect(bottom).toBeGreaterThan(5 * 50);
    expect(screen.getByRole("button", { name: labels.chat.toNewest })).toBeInTheDocument();
  });

  it("keeps a turn that finished while scrolled up open until the list is back at its end", async () => {
    const long = Array.from({ length: 60 }, (_, n): ChatEntry => ({ kind: "reply", key: `s${n}`, text: `bước ${n}` }));
    const live = [ASK, ...long, read("a.ts")];
    const { rerender } = render(<ChatView chat={chat(live)} />);
    await settle();
    await settle(400);
    await act(async () => scrollViewportTo(viewport(), 500));
    await settle();
    expect(screen.getByText("bước 10")).toBeInTheDocument();
    rerender(<ChatView chat={chat([...live, ANSWER, END])} />);
    await settle();
    expect(screen.getByText("bước 10")).toBeInTheDocument();
    expect(screen.queryByText(/Làm trong/)).toBeNull();
    await userEvent.setup().click(screen.getByRole("button", { name: labels.chat.toNewest }));
    await settle(400);
    expect(screen.getByRole("button", { name: "Làm trong 2m 10s" })).toBeInTheDocument();
  });
});

describe("Chat look in index.css (CR-016)", () => {
  const rule = (selector: string) => css.match(new RegExp(`${selector.replace(/[.>]/g, "\\$&")}\\s*\\{([^}]*)\\}`))?.[1] ?? "";

  it("draws the bubble, the tool card and the context share as in the design", () => {
    expect(rule(".bubble")).toMatch(/background:\s*var\(--primary\)/);
    expect(rule(".bubble")).toMatch(/color:\s*var\(--primary-foreground\)/);
    expect(rule(".bubble")).toMatch(/border-radius:\s*15px/);
    expect(rule(".tool")).toMatch(/color:\s*var\(--muted-foreground\)/);
    expect(rule(".tool")).toMatch(/border-left:\s*2px solid var\(--border\)/);
    expect(rule(".ctx-ok")).toMatch(/color:\s*var\(--ctx-ok\)/);
    expect(rule(".dot-busy")).toMatch(/background:\s*var\(--busy\)/);
  });
});

describe("Next-step buttons (SRS-FR-209)", () => {
  const ASK: ChatEntry = { kind: "prompt", key: "u1:0", text: "làm tiếp" };
  const answer = (text: string, key = "a1:0"): ChatEntry => ({ kind: "reply", key, text });
  const END: ChatEntry = { kind: "turnEnd", key: "e1", durationMs: 1000 };
  const STEPS = "Xong.\n\nRecommend   ★ /dev-update add-chat-view\n            ○ /commit";
  const group = () => screen.queryByRole("group", { name: labels.nextSteps });
  const show = async (items: ChatEntry[], over: { stepsOpen?: boolean } = {}) => {
    const onStep = vi.fn();
    render(<ChatView chat={chat(items)} onStep={onStep} stepsOpen={over.stepsOpen ?? true} />);
    await settle();
    return onStep;
  };

  beforeEach(() => stubLayout());

  it("shows one button per step under the newest finished turn, and a press hands its text over", async () => {
    const onStep = await show([ASK, answer(STEPS), END]);
    const buttons = within(group()!).getAllByRole("button");
    expect(buttons.map((b) => b.textContent)).toEqual(["★/dev-update add-chat-view", "○/commit"]);
    await userEvent.setup().click(buttons[0]);
    expect(onStep).toHaveBeenCalledWith("/dev-update add-chat-view");
  });

  it("gives a stop step no button", async () => {
    await show([ASK, answer("Tiếp theo   ★ Dừng — chờ duyệt"), END]);
    expect(group()).not.toBeInTheDocument();
  });

  it("shows none while a request is open or the session runs", async () => {
    await show([ASK, answer(STEPS), END], { stepsOpen: false });
    expect(group()).not.toBeInTheDocument();
  });

  it("shows them for a turn that finished while the user read above, once back at the end", async () => {
    const long = Array.from({ length: 60 }, (_, n): ChatEntry => ({ kind: "reply", key: `s${n}`, text: `bước ${n}` }));
    const live = [ASK, ...long];
    const { rerender } = render(<ChatView chat={chat(live)} onStep={vi.fn()} />);
    await settle();
    await settle(400);
    await act(async () => scrollViewportTo(viewport(), 500));
    await settle();
    rerender(<ChatView chat={chat([...live, answer(STEPS, "a9:0"), END])} onStep={vi.fn()} />);
    await settle();
    // The finished turn keeps its shape while the user reads above.
    expect(group()).toBeNull();
    await userEvent.setup().click(screen.getByRole("button", { name: labels.chat.toNewest }));
    await settle(400);
    expect(group()).toBeInTheDocument();
  });

  it("shows none for an older turn while a newer one runs", async () => {
    await show([ASK, answer(STEPS), END, { kind: "prompt", key: "u2:0", text: "tiếp" }]);
    expect(group()).not.toBeInTheDocument();
  });
});
