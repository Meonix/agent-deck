import { act, fireEvent, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useRef, useState } from "react";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { CommandItem, FileEntry, FileList, SavedFile, SessionsClient } from "../api/sessions";
import css from "../index.css?raw";
import { labels } from "../labels";
import { fakeAdapter, fakeSessions } from "../test/fakes";
import { Composer } from "./Composer";
import { useComposer } from "./useComposer";
import { MAX_ATTACH_MB } from "./attachments";
import type { Readiness } from "./inputReady";
import type { SuggestSource } from "./useSuggestionMenu";

const READY: Readiness = { ready: true };
const lockedBy = (reason: "approval" | "unrecognized" | "ended"): Readiness => ({ ready: false, reason });

type Over = {
  value?: string;
  readiness?: Readiness;
  running?: boolean;
  onHistory?: (dir: "up" | "down") => string | null;
  suggest?: SuggestSource;
  textSize?: number;
  notice?: string | null;
  suggestion?: string | null;
};

const NO_SUGGESTIONS: SuggestSource = {
  commands: async () => [],
  files: async () => ({ folder: "agent-deck", entries: [] }),
};

/**
 * A Composer whose value is held like useComposer holds it; `onHistory` answers the recalled text, and the
 * Composer browses while a recalled prompt is shown unedited.
 */
function renderComposer({ value = "", readiness = READY, running = false, onHistory, suggest = NO_SUGGESTIONS, textSize = 1, notice = null, suggestion = null }: Over = {}) {
  const on = { send: vi.fn(), stop: vi.fn(), change: vi.fn(), history: vi.fn(), clear: vi.fn() };
  function Harness({ textSize }: { textSize: number }) {
    const [text, setText] = useState(value);
    const [browsing, setBrowsing] = useState(false);
    const inputRef = useRef<HTMLTextAreaElement>(null);
    return (
      <Composer
        paneId="p1"
        inputRef={inputRef}
        suggest={suggest}
        chips={[]}
        onRemoveChip={vi.fn()}
        onPasteFiles={vi.fn()}
        onPick={vi.fn()}
        value={text}
        browsing={browsing}
        onChange={(t) => {
          on.change(t);
          setBrowsing(false);
          setText(t);
        }}
        readiness={readiness}
        notice={notice}
        running={running}
        onSend={on.send}
        onStop={on.stop}
        suggestion={suggestion}
        onClear={() => {
          on.clear();
          setText("");
        }}
        textSize={textSize}
        onHistory={(dir) => {
          on.history(dir);
          const recalled = onHistory?.(dir);
          if (recalled == null) return;
          setText(recalled);
          setBrowsing(recalled !== "");
        }}
      />
    );
  }
  const { rerender } = render(<Harness textSize={textSize} />);
  return { user: userEvent.setup(), on, setTextSize: (next: number) => rerender(<Harness textSize={next} />) };
}

const box = () => screen.getByRole("textbox", { name: labels.composerLabel });

describe("Composer (SRS-FR-154, SRS-FR-155, SRS-FR-157)", () => {
  it("reads Nhắn cho Claude… and offers Gửi when ready", () => {
    renderComposer();
    expect(box()).toHaveAttribute("placeholder", labels.composerPlaceholder);
    expect(box()).toHaveAttribute("data-composer", "p1");
    expect(box()).toHaveAttribute("rows", "1");
    expect(box()).not.toHaveAttribute("aria-describedby");
    const send = screen.getByRole("button", { name: labels.send });
    expect(send).toHaveClass("send");
    expect(send).not.toHaveAttribute("aria-disabled");
    expect(screen.queryByRole("button", { name: labels.stop })).toBeNull();
  });

  it("clips the field horizontally instead of growing a native scrollbar across the row", () => {
    renderComposer();
    expect(box()).toHaveClass("overflow-x-hidden");
  });

  it.each([
    ["approval", labels.composerLockApproval],
    ["unrecognized", labels.composerLockUnrecognized],
    ["ended", labels.composerLockEnded],
  ] as const)("shows the %s lock as the placeholder and disables send", async (reason, text) => {
    const { user, on } = renderComposer({ value: "chạy lại test", readiness: lockedBy(reason) });
    expect(box()).toHaveAttribute("placeholder", text);
    expect(box()).not.toBeDisabled();
    expect(box()).toHaveAccessibleDescription(text);
    const send = screen.getByRole("button", { name: labels.send });
    expect(send).toHaveClass("send-off");
    expect(send).not.toHaveClass("send");
    expect(send).toHaveAttribute("aria-disabled", "true");
    expect(send).toHaveAccessibleDescription(text);

    await user.click(send);
    await user.type(box(), "{Enter}");
    expect(on.send).not.toHaveBeenCalled();
    expect(box()).toHaveValue("chạy lại test");
  });

  it("shows the lock reason above the field once it holds text, and on Gửi as a tip", () => {
    renderComposer({ value: "chạy lại test", readiness: lockedBy("approval") });
    const reason = screen.getByText(labels.composerLockApproval);
    expect(reason).not.toHaveClass("sr-only");
    expect(reason).toHaveClass("text-[11px]", "truncate");
    expect(screen.getByRole("button", { name: labels.send })).toHaveAttribute("title", labels.composerLockApproval);
    expect(box()).toHaveAccessibleDescription(labels.composerLockApproval);
  });

  it("shows why the backend refused the last send above the field (SRS-FR-204)", () => {
    renderComposer({ value: "chạy lại test", notice: labels.composerTooLong });
    expect(screen.getByText(labels.composerTooLong)).not.toHaveClass("sr-only");
    expect(box()).toHaveAccessibleDescription(labels.composerTooLong);
    expect(box()).toHaveAttribute("placeholder", labels.composerPlaceholder);
  });

  it("keeps the reason to the placeholder while the field is empty", () => {
    renderComposer({ readiness: lockedBy("approval") });
    expect(screen.getByText(labels.composerLockApproval)).toHaveClass("sr-only");
    expect(box()).toHaveAccessibleDescription(labels.composerLockApproval);
  });

  it("shows no reason when ready or running", () => {
    renderComposer({ value: "chạy lại test" });
    expect(screen.queryByText(labels.composerLockApproval)).toBeNull();
    expect(screen.queryByText(labels.composerLockUnrecognized)).toBeNull();
  });

  it("shows no reason line while running", () => {
    renderComposer({ value: "tiếp", readiness: lockedBy("approval"), running: true });
    expect(screen.getByText(labels.composerLockApproval)).toHaveClass("sr-only");
  });

  it("lets the user type ahead while locked", async () => {
    const { user } = renderComposer({ readiness: lockedBy("approval") });
    await user.type(box(), "sau đó");
    expect(box()).toHaveValue("sau đó");
  });

  it("shows Dừng instead of Gửi while running, with the normal placeholder", async () => {
    const { user, on } = renderComposer({ value: "tiếp", readiness: { ready: false, reason: "running", sideCommands: true }, running: true });
    expect(screen.queryByRole("button", { name: labels.send })).toBeNull();
    const stop = screen.getByRole("button", { name: labels.stop });
    expect(stop).toHaveClass("stop");
    expect(box()).toHaveAttribute("placeholder", labels.composerPlaceholder);
    expect(box()).not.toHaveAttribute("aria-describedby");

    await user.type(box(), "{Enter}");
    expect(on.send).not.toHaveBeenCalled();
    await user.click(stop);
    expect(on.stop).toHaveBeenCalledTimes(1);
  });

  it("sends /btw on Enter while running on an empty box (SRS-FR-188)", async () => {
    const { user, on } = renderComposer({ value: "/btw 2+2", readiness: { ready: false, reason: "running", sideCommands: true }, running: true });
    await user.type(box(), "{Enter}");
    expect(on.send).toHaveBeenCalledTimes(1);
  });

  it("keeps /btw while running when Claude Code's box is not empty (SRS-FR-188)", async () => {
    const { user, on } = renderComposer({ value: "/btw 2+2", readiness: { ready: false, reason: "running", sideCommands: false }, running: true });
    await user.type(box(), "{Enter}");
    expect(on.send).not.toHaveBeenCalled();
  });

  it("sends on Enter and on Gửi", async () => {
    const { user, on } = renderComposer({ value: "chạy lại test" });
    await user.type(box(), "{Enter}");
    expect(on.send).toHaveBeenCalledTimes(1);
    expect(box()).toHaveValue("chạy lại test");
    await user.click(screen.getByRole("button", { name: labels.send }));
    expect(on.send).toHaveBeenCalledTimes(2);
  });

  it("adds a line on Shift+Enter", async () => {
    const { user, on } = renderComposer();
    await user.type(box(), "sửa lỗi đăng nhập{Shift>}{Enter}{/Shift}rồi chạy test");
    expect(box()).toHaveValue("sửa lỗi đăng nhập\nrồi chạy test");
    expect(on.send).not.toHaveBeenCalled();
  });

  it("does not send on Enter while an IME is composing", () => {
    const { on } = renderComposer({ value: "tiếng" });
    fireEvent.keyDown(box(), { key: "Enter", isComposing: true });
    fireEvent.keyDown(box(), { key: "Enter", keyCode: 229 });
    expect(on.send).not.toHaveBeenCalled();
  });

  it("marks the field once it holds text", async () => {
    const { user } = renderComposer();
    const field = box().closest(".field")!;
    expect(field).toHaveClass("field");
    expect(field).not.toHaveClass("field-on");
    await user.type(box(), "a");
    expect(field).toHaveClass("field-on");
  });

  describe("height", () => {
    const LINE = 20;
    afterEach(() => vi.restoreAllMocks());

    it("grows with its text up to 8 rows, then scrolls", async () => {
      vi.spyOn(HTMLTextAreaElement.prototype, "scrollHeight", "get").mockImplementation(function (this: HTMLTextAreaElement) {
        return this.value.split("\n").length * LINE;
      });
      const { user } = renderComposer();
      expect(box().style.height).toBe(`${LINE}px`);
      await user.type(box(), "1{Shift>}{Enter}{/Shift}2{Shift>}{Enter}{/Shift}3");
      expect(box().style.height).toBe(`${3 * LINE}px`);
      expect(box().style.overflowY).toBe("hidden");
      for (let i = 4; i <= 10; i++) await user.type(box(), `{Shift>}{Enter}{/Shift}${i}`);
      expect(box().style.height).toBe(`${8 * LINE}px`);
      expect(box().style.overflowY).toBe("auto");
    });

    it("leaves the pill shape once the text runs past one row, so the corners do not cut it", async () => {
      vi.spyOn(HTMLTextAreaElement.prototype, "scrollHeight", "get").mockImplementation(function (this: HTMLTextAreaElement) {
        return this.value.split("\n").length * LINE;
      });
      const { user } = renderComposer();
      const field = box().closest(".field")!;
      expect(field).not.toHaveClass("field-tall");
      await user.type(box(), "1{Shift>}{Enter}{/Shift}2");
      expect(field).toHaveClass("field-tall");
      await user.clear(box());
      expect(field).not.toHaveClass("field-tall");
    });

    it("keeps the pill shape for one row zoomed in", () => {
      vi.spyOn(HTMLTextAreaElement.prototype, "scrollHeight", "get").mockImplementation(() => LINE * 1.5);
      renderComposer({ value: "một dòng", textSize: 1.5 });
      expect(box().parentElement).not.toHaveClass("field-tall");
    });

    it("regrows after the text zoom changes a line's real height, not just after the text changes", () => {
      let zoomedLine = LINE;
      vi.spyOn(HTMLTextAreaElement.prototype, "scrollHeight", "get").mockImplementation(function (this: HTMLTextAreaElement) {
        return this.value.split("\n").length * zoomedLine;
      });
      const { setTextSize } = renderComposer({ value: "một dòng", textSize: 1 });
      expect(box().style.height).toBe(`${LINE}px`);
      // The user zoomed in: a line now renders taller on screen, same text.
      zoomedLine = LINE * 1.5;
      setTextSize(1.5);
      expect(box().style.height).toBe(`${zoomedLine}px`);
    });
  });
});

describe("Composer history (SRS-FR-158)", () => {
  it("asks for an older prompt on ↑ in an empty Composer and walks with ↑ and ↓", async () => {
    const history = ["một", "hai"];
    let position: number | null = null;
    const { user, on } = renderComposer({
      onHistory: (dir) => {
        position = dir === "up" ? (position === null ? 1 : Math.max(0, position - 1)) : position === 1 ? null : 1;
        return position === null ? "" : history[position];
      },
    });
    await user.click(box());
    await user.keyboard("{ArrowUp}");
    expect(box()).toHaveValue("hai");
    await user.keyboard("{ArrowUp}");
    expect(box()).toHaveValue("một");
    await user.keyboard("{ArrowDown}");
    expect(box()).toHaveValue("hai");
    await user.keyboard("{ArrowDown}");
    expect(box()).toHaveValue("");
    expect(on.history.mock.calls.map(([d]) => d)).toEqual(["up", "up", "down", "down"]);
  });

  it("leaves ↑ and ↓ to the caret in text the user typed", async () => {
    const { user, on } = renderComposer({ onHistory: () => "cũ" });
    await user.type(box(), "mới");
    await user.keyboard("{ArrowUp}{ArrowDown}");
    expect(on.history).not.toHaveBeenCalled();
    expect(box()).toHaveValue("mới");
  });

  it("stops browsing once a recalled prompt is edited", async () => {
    const { user, on } = renderComposer({ onHistory: () => "cũ" });
    await user.click(box());
    await user.keyboard("{ArrowUp}");
    expect(box()).toHaveValue("cũ");
    await user.keyboard("!{ArrowUp}");
    expect(on.history).toHaveBeenCalledTimes(1);
    expect(box()).toHaveValue("cũ!");
  });

  it("takes ↑ only on the first row and ↓ only on the last row", async () => {
    const { user, on } = renderComposer({ onHistory: () => "a\nb" });
    await user.click(box());
    await user.keyboard("{ArrowUp}");
    expect(box()).toHaveValue("a\nb");
    // The caret sits at the end, on the last row: ↑ moves it to the first row, it does not recall.
    const area = box() as HTMLTextAreaElement;
    area.setSelectionRange(3, 3);
    fireEvent.keyDown(area, { key: "ArrowUp" });
    expect(on.history).toHaveBeenCalledTimes(1);
    area.setSelectionRange(0, 0);
    fireEvent.keyDown(area, { key: "ArrowDown" });
    expect(on.history).toHaveBeenCalledTimes(1);
    area.setSelectionRange(3, 3);
    fireEvent.keyDown(area, { key: "ArrowDown" });
    expect(on.history).toHaveBeenLastCalledWith("down");
  });
});

const COMMIT: CommandItem = { name: "commit", description: "Group related…", source: "user-skill" };
const file = (path: string): FileEntry => ({ path, dir: path.endsWith("/") });
const COMP_FILES = [file("src/components/PaneGrid.tsx"), file("src/components/"), file("src/comp.ts"), file("README.md")];

function source({ commands = [COMMIT], entries = COMP_FILES }: { commands?: CommandItem[]; entries?: FileEntry[] } = {}) {
  return {
    commands: vi.fn(async () => commands),
    files: vi.fn(async (): Promise<FileList> => ({ folder: "agent-deck", entries })),
  };
}

const menu = () => screen.queryByRole("listbox");
const options = () => within(screen.getByRole("listbox")).getAllByRole("option");
const names = () => options().map((o) => o.querySelector(".font-mono")?.textContent);
const settle = () => act(async () => {});

describe("suggestion menus (SRS-FR-159, SRS-FR-160)", () => {
  it("shows built-ins and fetched commands for /com, with the skill tag", async () => {
    const { user } = renderComposer({ suggest: source() });
    await user.type(box(), "/com");
    const list = await screen.findByRole("listbox", { name: labels.menuCommands });
    expect(list).toHaveClass("menu");
    expect(within(list).getByText(labels.menuCommands)).toHaveClass("side-label");
    expect(names()).toEqual(["/commit", "/compact", "/autocompact"]);
    expect(within(options()[0]).getByText(`${labels.tagSkill} · Group related…`)).toHaveClass("sub");
    expect(within(options()[1]).getByText("Free up context by summarizing the conversation so far")).toHaveClass("sub", "truncate");
    expect(options()[0]).toHaveAttribute("aria-selected", "true");
    expect(options()[0]).toHaveClass("pick-on");
    expect(options()[1]).toHaveAttribute("aria-selected", "false");
    expect(box()).toHaveAttribute("aria-controls", list.id);
    expect(box()).toHaveAttribute("aria-activedescendant", options()[0].id);
    expect(box()).toHaveAttribute("aria-autocomplete", "list");
  });

  it("chooses the highlighted command on Enter without sending", async () => {
    const { user, on } = renderComposer({ suggest: source() });
    await user.type(box(), "/comm");
    await screen.findByRole("listbox");
    await user.keyboard("{Enter}");
    expect(box()).toHaveValue("/commit ");
    expect(on.send).not.toHaveBeenCalled();
    expect(menu()).toBeNull();
    expect(box()).not.toHaveAttribute("aria-activedescendant");
  });

  it("moves the highlight with ↓ and ↑, wrapping, without recalling history", async () => {
    const { user, on } = renderComposer({ suggest: source() });
    await user.type(box(), "/com");
    await screen.findByRole("listbox");
    await user.keyboard("{ArrowUp}");
    expect(options()[2]).toHaveAttribute("aria-selected", "true");
    await user.keyboard("{ArrowDown}");
    expect(options()[0]).toHaveAttribute("aria-selected", "true");
    await user.keyboard("{ArrowDown}");
    expect(options()[1]).toHaveAttribute("aria-selected", "true");
    expect(box()).toHaveAttribute("aria-activedescendant", options()[1].id);
    await user.keyboard("{Enter}");
    expect(box()).toHaveValue("/compact ");
    expect(on.history).not.toHaveBeenCalled();
  });

  it("starts the highlight over when the query changes", async () => {
    const { user } = renderComposer({ suggest: source() });
    await user.type(box(), "/co");
    await screen.findByRole("listbox");
    await user.keyboard("{ArrowDown}m");
    expect(options()[0]).toHaveAttribute("aria-selected", "true");
  });

  it("closes on Esc for that word only", async () => {
    const { user, on } = renderComposer({ suggest: source() });
    await user.type(box(), "/com");
    await screen.findByRole("listbox");
    await user.keyboard("{Escape}");
    expect(menu()).toBeNull();
    expect(box()).toHaveValue("/com");
    await user.type(box(), "p");
    await settle();
    expect(menu()).toBeNull();
    await user.clear(box());
    await user.type(box(), "/");
    expect(await screen.findByRole("listbox")).toBeInTheDocument();
    expect(on.send).not.toHaveBeenCalled();
  });

  it("opens once a Vietnamese IME commits a leading slash, even if change/keyup reported a stale caret (macOS WebKit)", async () => {
    const { user: _user } = renderComposer({ suggest: source() });
    const ta = box() as HTMLTextAreaElement;
    ta.focus();
    fireEvent.compositionStart(ta);
    // WebKit shows the marked "/" but keeps reporting the pre-composition caret until the IME commits it.
    fireEvent.change(ta, { target: { value: "/", selectionStart: 0, selectionEnd: 0 } });
    expect(menu()).toBeNull();
    fireEvent.compositionEnd(ta, { target: { value: "/", selectionStart: 1, selectionEnd: 1 } });
    expect(await screen.findByRole("listbox")).toBeInTheDocument();
  });

  it("opens when the caret moves back into a command word", async () => {
    const { user } = renderComposer({ suggest: source() });
    await user.type(box(), "/com x");
    await settle();
    expect(menu()).toBeNull();
    await user.keyboard("{ArrowLeft}{ArrowLeft}");
    await screen.findByRole("listbox");
    await user.keyboard("{Enter}");
    expect(box()).toHaveValue("/commit x");
  });

  it("adds a line on Shift+Enter while a menu is open", async () => {
    const { user, on } = renderComposer({ suggest: source() });
    await user.type(box(), "/com");
    await screen.findByRole("listbox");
    await user.keyboard("{Shift>}{Enter}{/Shift}");
    expect(box()).toHaveValue("/com\n");
    expect(on.send).not.toHaveBeenCalled();
  });

  it("shows files under File trong <folder> and chooses one with Tab", async () => {
    const { user } = renderComposer({ suggest: source() });
    await user.type(box(), "Xem lại @src/comp");
    const list = await screen.findByRole("listbox", { name: labels.menuFiles("agent-deck") });
    const heading = within(list).getByText(labels.menuFiles("agent-deck"));
    expect(heading).toHaveClass("side-label");
    // A long folder name stays on one line, so the 8 rows fit without scrolling.
    expect(heading).toHaveClass("truncate");
    expect(heading).toHaveAttribute("title", labels.menuFiles("agent-deck"));
    expect(names()).toEqual(["src/comp.ts", "src/components/", "src/components/PaneGrid.tsx"]);
    await user.keyboard("{ArrowDown}{ArrowDown}{Tab}");
    const chosen = "Xem lại @src/components/PaneGrid.tsx ";
    expect(box()).toHaveValue(chosen);
    expect((box() as HTMLTextAreaElement).selectionStart).toBe(chosen.length);
    expect(box()).toHaveFocus();
    expect(menu()).toBeNull();
  });

  it("keeps the menu open on the files under a chosen folder, from the same list", async () => {
    const suggest = source();
    const { user } = renderComposer({ suggest });
    await user.type(box(), "@src/comp");
    await screen.findByRole("listbox");
    await user.keyboard("{ArrowDown}{Enter}");
    expect(box()).toHaveValue("@src/components/");
    expect(names()[0]).toBe("src/components/PaneGrid.tsx");
    expect(names()).not.toContain("src/components/");
    expect(names()).not.toContain("src/comp.ts");
    expect(suggest.files).toHaveBeenCalledTimes(1);
  });

  it("ignores Enter during IME composition while the menu is open", async () => {
    const { user, on } = renderComposer({ suggest: source() });
    await user.type(box(), "/comm");
    await screen.findByRole("listbox");
    fireEvent.keyDown(box(), { key: "Enter", keyCode: 229 });
    expect(box()).toHaveValue("/comm");
    expect(menu()).not.toBeNull();
    expect(on.send).not.toHaveBeenCalled();
  });

  it("chooses a row on click and keeps the focus", async () => {
    const { user } = renderComposer({ suggest: source() });
    await user.type(box(), "/com");
    await screen.findByRole("listbox");
    await user.click(options()[1]);
    expect(box()).toHaveValue("/compact ");
    expect(box()).toHaveFocus();
  });

  it("shows at most 8 files", async () => {
    const entries = Array.from({ length: 20 }, (_, i) => file(`src/f${i}.ts`));
    const { user } = renderComposer({ suggest: source({ entries }) });
    await user.type(box(), "@src");
    await screen.findByRole("listbox");
    expect(options()).toHaveLength(8);
  });

  it("leaves ↑ to history and Enter to sending when no menu shows", async () => {
    const { user, on } = renderComposer({ suggest: source(), onHistory: () => null });
    await user.click(box());
    await user.keyboard("{ArrowUp}");
    expect(on.history).toHaveBeenCalledWith("up");
    await user.type(box(), "/zzz");
    await settle();
    expect(menu()).toBeNull();
    await user.keyboard("{Enter}");
    expect(on.send).toHaveBeenCalledTimes(1);
  });

  it("shows no menu for a recalled prompt, so ↑ keeps walking the history", async () => {
    const { user, on } = renderComposer({ suggest: source(), onHistory: () => "/compact" });
    await user.click(box());
    await user.keyboard("{ArrowUp}");
    await settle();
    expect(box()).toHaveValue("/compact");
    expect(menu()).toBeNull();
    await user.keyboard("{ArrowUp}");
    expect(on.history).toHaveBeenCalledTimes(2);
  });

  it("still shows the built-ins when the commands fail", async () => {
    const suggest = { ...source(), commands: vi.fn(() => Promise.reject<CommandItem[]>(new Error("x"))) };
    const { user } = renderComposer({ suggest });
    await user.type(box(), "/com");
    await screen.findByRole("listbox");
    expect(names()).toEqual(["/compact", "/autocompact"]);
  });

  it("shows no file menu when the files fail", async () => {
    const suggest = { ...source(), files: vi.fn(() => Promise.reject<FileList>(new Error("x"))) };
    const { user } = renderComposer({ suggest });
    await user.type(box(), "@src");
    await settle();
    expect(suggest.files).toHaveBeenCalledTimes(1);
    expect(menu()).toBeNull();
  });

  it("ignores a reply that lands after the menu closed and fetches again next time", async () => {
    const pending: ((items: CommandItem[]) => void)[] = [];
    const commands = vi.fn(() => new Promise<CommandItem[]>((r) => pending.push(r)));
    const { user } = renderComposer({ suggest: { ...source(), commands } });
    // Mid-text, so only the menu asks for commands; the highlight asks for a leading "/" alone.
    await user.type(box(), "x /");
    expect(menu()).toBeNull();
    await user.clear(box());
    await act(async () => pending[0]([COMMIT]));
    expect(menu()).toBeNull();
    await user.type(box(), "x /com");
    await settle();
    expect(commands).toHaveBeenCalledTimes(2);
    expect(menu()).toBeNull();
    await act(async () => pending[1]([]));
    expect(names()).toEqual(["/compact", "/autocompact"]);
  });
});

/** A Composer driven by the real useComposer, over a session the backend reads as Input Ready. */
function renderAttaching(client: SessionsClient = fakeSessions()) {
  const adapter = fakeAdapter();
  function Harness() {
    const inputRef = useRef<HTMLTextAreaElement>(null);
    const state = useComposer({ paneId: "p1", conversationId: "s1", workspaceId: "w", adapter, state: "Ready", input: READY, client, history: [], onSent: () => {}, inputRef });
    return <Composer paneId="p1" inputRef={inputRef} textSize={1} {...state} />;
  }
  render(<Harness />);
  return { user: userEvent.setup(), client };
}

const png = (name: string, bytes = 3) => new File([new Uint8Array(bytes)], name, { type: "image/png" });
const saved = (name: string, size = 3): SavedFile => ({ path: `/prompt-files/1-0/${name}`, name, size });
const paste = (files: File[]) => fireEvent.paste(box(), { clipboardData: { files, getData: () => "" } });
const chipList = () => screen.queryByRole("list", { name: labels.attachments });
const chipTexts = () => (chipList() ? within(chipList()!).getAllByRole("listitem").map((c) => c.textContent) : []);
const settleSaves = () => act(async () => {});
const MIB = 1024 * 1024;

describe("pasting files into the Composer (SRS-FR-161, SRS-FR-162, SRS-FR-214)", () => {
  it("stores a pasted file, inserts its path at the caret and shows its chip", async () => {
    const client = fakeSessions();
    renderAttaching(client);
    expect(paste([png("screenshot.png", 219136)])).toBe(false);
    await settleSaves();
    expect(client.beginPromptFile).toHaveBeenCalledWith(expect.any(String), "screenshot.png", 219136, "p1");
    const id = vi.mocked(client.beginPromptFile).mock.calls[0][0];
    expect(client.appendPromptFile).toHaveBeenCalledWith(id, expect.any(Uint8Array));
    expect(client.finishPromptFile).toHaveBeenCalledWith(id);
    expect(box()).toHaveValue("/prompt-files/1-0/screenshot.png ");
    expect(chipTexts()).toEqual(["screenshot.png · 214 KB"]);
    expect(box()).toHaveFocus();
    expect((box() as HTMLTextAreaElement).selectionStart).toBe("/prompt-files/1-0/screenshot.png ".length);
    expect(within(chipList()!).getByRole("button", { name: labels.removeAttachment("screenshot.png") })).toBeInTheDocument();
  });

  it("lays a chip out on one row, as .chip alone is an inline block", async () => {
    renderAttaching();
    paste([png("screenshot.png")]);
    await settleSaves();
    expect(css).toMatch(/\.chip \{[^}]*display: inline-block/);
    const chip = within(chipList()!).getByRole("listitem");
    expect(chip.style.display).toBe("flex");
    expect(chip.style.alignItems).toBe("center");
  });

  it("stores two pasted files one after the other, in paste order", async () => {
    const answers: ((f: SavedFile) => void)[] = [];
    const client = fakeSessions({ finishPromptFile: vi.fn(() => new Promise<SavedFile>((resolve) => answers.push(resolve))) });
    const { user } = renderAttaching(client);
    await user.type(box(), "xem lỗi trong ");
    paste([png("a.png"), png("b.png")]);
    await settleSaves();
    expect(client.beginPromptFile).toHaveBeenCalledTimes(1);
    await act(async () => answers[0](saved("a.png")));
    expect(box()).toHaveValue("xem lỗi trong /prompt-files/1-0/a.png ");
    expect(client.beginPromptFile).toHaveBeenCalledTimes(2);
    await act(async () => answers[1](saved("b.png")));
    expect(box()).toHaveValue("xem lỗi trong /prompt-files/1-0/a.png /prompt-files/1-0/b.png ");
    expect(chipTexts()).toEqual(["a.png · 3 B", "b.png · 3 B"]);
  });

  it("sends a large file in 1 MiB steps and shows the percent stored with Huỷ (SRS-FR-214)", async () => {
    let release: () => void = () => {};
    const base = fakeSessions();
    const client = fakeSessions({
      appendPromptFile: vi.fn(async (id: string, bytes: Uint8Array) => {
        const done = await base.appendPromptFile(id, bytes);
        if (done === MIB) await new Promise<void>((r) => (release = r));
        return done;
      }),
    });
    const begin = client.beginPromptFile;
    vi.mocked(begin).mockImplementation(base.beginPromptFile);
    vi.mocked(client.finishPromptFile).mockImplementation(base.finishPromptFile);
    renderAttaching(client);
    paste([png("big.bin", 3 * MIB)]);
    await settleSaves();
    expect(chipTexts()).toEqual([`big.bin · 0%${labels.cancelAttach}`]);
    expect(client.appendPromptFile).toHaveBeenCalledTimes(1);
    await act(async () => release());
    await settleSaves();
    expect(client.appendPromptFile).toHaveBeenCalledTimes(3);
    expect(vi.mocked(client.appendPromptFile).mock.calls.map(([, b]) => b.length)).toEqual([MIB, MIB, MIB]);
    expect(box()).toHaveValue("/prompt-files/1-0/big.bin ");
  });

  it("stops an attach with Huỷ: no chip, no path, the store is told (SRS-FR-214)", async () => {
    const client = fakeSessions({ appendPromptFile: vi.fn(() => new Promise<number>(() => {})) });
    const { user } = renderAttaching(client);
    paste([png("big.bin", 2 * MIB)]);
    await settleSaves();
    const id = vi.mocked(client.beginPromptFile).mock.calls[0][0];
    await user.click(within(chipList()!).getByRole("button", { name: labels.cancelAttachOf("big.bin") }));
    expect(client.cancelPromptFile).toHaveBeenCalledWith(id);
    expect(chipList()).toBeNull();
    expect(box()).toHaveValue("");
    expect(client.finishPromptFile).not.toHaveBeenCalled();
  });

  it("tells the store to drop a paste that fails while reading the file", async () => {
    const client = fakeSessions();
    renderAttaching(client);
    const broken = png("gone.png");
    broken.slice = () => ({ arrayBuffer: () => Promise.reject(new Error("NotReadableError")) }) as unknown as Blob;
    paste([broken]);
    await settleSaves();
    await settleSaves();
    const id = vi.mocked(client.beginPromptFile).mock.calls[0][0];
    expect(client.cancelPromptFile).toHaveBeenCalledWith(id);
    expect(chipList()).toBeNull();
  });

  it("stops the attaches still running when the Composer goes away", async () => {
    const client = fakeSessions({ appendPromptFile: vi.fn(() => new Promise<number>(() => {})) });
    const adapter = fakeAdapter();
    function Harness() {
      const inputRef = useRef<HTMLTextAreaElement>(null);
      const state = useComposer({ paneId: "p1", conversationId: "s1", workspaceId: "w", adapter, state: "Ready", input: READY, client, history: [], onSent: () => {}, inputRef });
      return <Composer paneId="p1" inputRef={inputRef} textSize={1} {...state} />;
    }
    const { unmount } = render(<Harness />);
    paste([png("big.bin", 2 * MIB)]);
    await settleSaves();
    const id = vi.mocked(client.beginPromptFile).mock.calls[0][0];
    unmount();
    expect(client.cancelPromptFile).toHaveBeenCalledWith(id);
  });

  it("refuses a file over 50 MB without sending it and shows an error chip", async () => {
    const { user, client } = renderAttaching();
    await user.type(box(), "xem");
    const big = new File(["x"], "video.mov");
    Object.defineProperty(big, "size", { value: 120 * MIB });
    paste([big]);
    await settleSaves();
    expect(client.beginPromptFile).not.toHaveBeenCalled();
    expect(labels.attachTooLarge(MAX_ATTACH_MB)).toBe("File lớn hơn 50 MB");
    expect(chipTexts()).toEqual([`video.mov · ${labels.attachTooLarge(MAX_ATTACH_MB)}`]);
    expect(box()).toHaveValue("xem");
  });

  it("shows an error chip when the store answers too_large and nothing for another failure", async () => {
    const client = fakeSessions({
      beginPromptFile: vi.fn((_id: string, name: string) => Promise.reject(name === "big.png" ? "too_large" : "disk full")),
    });
    renderAttaching(client);
    paste([png("big.png"), png("broken.png")]);
    await settleSaves();
    await settleSaves();
    expect(chipTexts()).toEqual([`big.png · ${labels.attachTooLarge(MAX_ATTACH_MB)}`]);
    expect(box()).toHaveValue("");
  });

  it("removes the path with the × of an ok chip and keeps the other words", async () => {
    const { user } = renderAttaching();
    await user.type(box(), "xem lỗi trong ");
    paste([png("screenshot.png")]);
    await settleSaves();
    expect(box()).toHaveValue("xem lỗi trong /prompt-files/1-0/screenshot.png ");
    await user.click(screen.getByRole("button", { name: labels.removeAttachment("screenshot.png") }));
    expect(box()).toHaveValue("xem lỗi trong ");
    expect(chipList()).toBeNull();
  });

  it("drops an error chip with its ×", async () => {
    const { user } = renderAttaching();
    const big = png("video.mov");
    Object.defineProperty(big, "size", { value: 60 * MIB });
    paste([big]);
    await settleSaves();
    expect(chipTexts()).toHaveLength(1);
    await user.click(screen.getByRole("button", { name: labels.removeAttachment("video.mov") }));
    expect(chipList()).toBeNull();
  });

  it("leaves a plain-text paste to the browser", async () => {
    const { client } = renderAttaching();
    expect(fireEvent.paste(box(), { clipboardData: { files: [], getData: () => "hello" } })).toBe(true);
    await settleSaves();
    expect(client.beginPromptFile).not.toHaveBeenCalled();
    expect(chipList()).toBeNull();
  });

  it("clears the chips once the prompt is sent", async () => {
    const { user, client } = renderAttaching();
    await user.type(box(), "xem ");
    paste([png("screenshot.png")]);
    await settleSaves();
    expect(chipTexts()).toHaveLength(1);
    await user.type(box(), "{Enter}");
    await settleSaves();
    expect(client.sendPrompt).toHaveBeenCalled();
    expect(box()).toHaveValue("");
    expect(chipList()).toBeNull();
  });

  it("drops the chip of a path the user deleted by hand", async () => {
    const { user } = renderAttaching();
    paste([png("screenshot.png")]);
    await settleSaves();
    expect(chipTexts()).toHaveLength(1);
    await user.clear(box());
    await user.type(box(), "khác");
    expect(chipList()).toBeNull();
  });

  it("marks an image with the image icon and another file with the file icon", async () => {
    renderAttaching();
    paste([png("shot.JPEG"), new File(["x"], "notes.txt")]);
    await settleSaves();
    await settleSaves();
    const items = within(chipList()!).getAllByRole("listitem");
    expect(items[0].querySelector("svg.icon-image")).not.toBeNull();
    expect(items[1].querySelector("svg.icon-file")).not.toBeNull();
  });
});

describe("Đính kèm file (SRS-FR-161, SRS-FR-214)", () => {
  it("copies each picked file and inserts its path", async () => {
    const client = fakeSessions({ pickFiles: vi.fn(async () => ["/home/u/log.txt"]) });
    const { user } = renderAttaching(client);
    await user.click(screen.getByRole("button", { name: labels.attachFile }));
    await settleSaves();
    expect(client.copyPromptFile).toHaveBeenCalledWith(expect.any(String), "/home/u/log.txt", "p1", expect.any(Function));
    expect(chipTexts()).toEqual(["log.txt · 1 B"]);
    expect(box()).toHaveValue("/prompt-files/1-0/log.txt ");
    expect(box()).toHaveFocus();
  });

  it("adds nothing when the picker is closed", async () => {
    const { user, client } = renderAttaching();
    await user.click(screen.getByRole("button", { name: labels.attachFile }));
    await settleSaves();
    expect(client.copyPromptFile).not.toHaveBeenCalled();
    expect(chipList()).toBeNull();
    expect(box()).toHaveValue("");
  });

  it("shows the percent a copy reports", async () => {
    const client = fakeSessions({
      pickFiles: vi.fn(async () => ["C:\\v\\demo.mov"]),
      copyPromptFile: vi.fn((_id: string, _p: string, _pane: string, onProgress: (d: number, t: number) => void) => {
        onProgress(40, 100);
        return new Promise<SavedFile>(() => {});
      }),
    });
    const { user } = renderAttaching(client);
    await user.click(screen.getByRole("button", { name: labels.attachFile }));
    await settleSaves();
    expect(chipTexts()).toEqual([`demo.mov · 40%${labels.cancelAttach}`]);
  });
});

describe("Claude's suggestion (SRS-FR-210)", () => {
  const tabButton = () => screen.queryByRole("button", { name: labels.takeSuggestion });

  it("shows the suggestion in the empty field and takes it with the Tab key, sending nothing", async () => {
    const { user, on } = renderComposer({ suggestion: "run the tests" });
    expect(box()).toHaveAttribute("placeholder", "run the tests");
    expect(tabButton()).toBeInTheDocument();
    await user.click(box());
    await user.keyboard("{Tab}");
    expect(box()).toHaveValue("run the tests");
    expect(box()).toHaveFocus();
    expect((box() as HTMLTextAreaElement).selectionStart).toBe("run the tests".length);
    expect(on.send).not.toHaveBeenCalled();
    expect(tabButton()).toBeNull();
  });

  it("takes it with the Tab button too", async () => {
    const { user } = renderComposer({ suggestion: "run the tests" });
    await user.click(tabButton()!);
    expect(box()).toHaveValue("run the tests");
    expect(box()).toHaveFocus();
  });

  it("hides the suggestion once the user types", async () => {
    const { user } = renderComposer({ suggestion: "run the tests" });
    await user.type(box(), "a");
    expect(tabButton()).toBeNull();
    await user.keyboard("{Tab}");
    expect(box()).toHaveValue("a");
  });

  it("leaves Tab alone without a suggestion", async () => {
    const { user } = renderComposer();
    await user.click(box());
    await user.keyboard("{Tab}");
    expect(box()).toHaveValue("");
    expect(tabButton()).toBeNull();
  });
});

describe("Xoá prompt (SRS-FR-212)", () => {
  const clearButton = () => screen.queryByRole("button", { name: labels.clearPrompt });

  it("empties the field and keeps the focus in it", async () => {
    const { user, on } = renderComposer({ value: "abc" });
    await user.click(clearButton()!);
    expect(on.clear).toHaveBeenCalledTimes(1);
    expect(box()).toHaveValue("");
    expect(box()).toHaveFocus();
    expect(clearButton()).toBeNull();
  });

  it("is not there for an empty field", () => {
    renderComposer();
    expect(clearButton()).toBeNull();
  });

  it("drops the attached files with the text", async () => {
    const { user } = renderAttaching();
    await user.type(box(), "xem ");
    paste([png("a.png"), png("b.png")]);
    await settleSaves();
    await settleSaves();
    expect(chipTexts()).toHaveLength(2);
    await user.click(clearButton()!);
    expect(box()).toHaveValue("");
    expect(chipList()).toBeNull();
  });

  it("stops an attach still running", async () => {
    const client = fakeSessions({ appendPromptFile: vi.fn(() => new Promise<number>(() => {})) });
    const { user } = renderAttaching(client);
    paste([png("big.bin", 2 * MIB)]);
    await settleSaves();
    await user.click(clearButton()!);
    expect(client.cancelPromptFile).toHaveBeenCalledTimes(1);
    expect(chipList()).toBeNull();
  });
});

describe("command highlight (SRS-FR-213)", () => {
  const mark = () => document.querySelector("mark.cmd-mark");

  it("marks a known built-in command at the start", async () => {
    const { user } = renderComposer();
    await user.type(box(), "/compact abc");
    await settle();
    expect(mark()).toHaveTextContent(/^\/compact$/);
  });

  it("marks a fetched command once the list arrives", async () => {
    const { user } = renderComposer({ suggest: source() });
    await user.type(box(), "/commit x");
    await settle();
    expect(mark()).toHaveTextContent(/^\/commit$/);
  });

  it("marks a session command recalled with ↑ without opening the menu", async () => {
    const { user } = renderComposer({ suggest: source(), onHistory: () => "/commit x" });
    await user.click(box());
    await user.keyboard("{ArrowUp}");
    await settle();
    expect(box()).toHaveValue("/commit x");
    expect(mark()).toHaveTextContent(/^\/commit$/);
  });

  it("marks nothing for an unknown name or a command later in the text", async () => {
    const { user } = renderComposer();
    await user.type(box(), "/khongco");
    await settle();
    expect(mark()).toBeNull();
    await user.clear(box());
    await user.type(box(), "xem /compact");
    await settle();
    expect(mark()).toBeNull();
  });
});

describe("Composer CSS (design cr016 composer())", () => {
  const rule = (selector: string) => {
    const at = css.indexOf(`${selector} {`);
    return at < 0 ? "" : css.slice(at, css.indexOf("}", at));
  };

  it("draws the field, Gửi, the locked Gửi and Dừng as in the design", () => {
    expect(rule(".field")).toMatch(/background: transparent; border: 0; border-radius: var\(--oneui-radius-pill\); color: var\(--muted-foreground\)/);
    expect(rule(".field-on")).toMatch(/color: var\(--foreground\)/);
    expect(rule(".field-tall")).toMatch(/border-radius: var\(--oneui-radius-group\)/);
    expect(rule(".send-off")).toMatch(/background: var\(--muted\); color: var\(--muted-foreground\); border-radius: 8px/);
    expect(rule(".stop")).toMatch(/background: var\(--error\); color: var\(--error-solid-foreground\); border-radius: 8px/);
  });

  it("draws the suggestion menu as a card", () => {
    expect(rule(".menu")).toMatch(/background: var\(--oneui-surface\); border: 0; border-radius: var\(--oneui-radius-group\)/);
  });
});
