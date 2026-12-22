import { act, fireEvent, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { ChatImage } from "../api/sessions";
import { labels } from "../labels";
import { stubLayout } from "../test/layout";
import type { ChatEntry, ChatState } from "./chatState";
import { ChatView } from "./ChatView";

const settle = (ms = 50) => act(async () => void (await new Promise((resolve) => setTimeout(resolve, ms))));
const chat = (items: ChatEntry[]): ChatState => ({ loading: false, unreadable: false, items, held: {} });
const call = (name: string, arg: string | null, images: number): ChatEntry => ({
  kind: "tool",
  key: "k1",
  id: "t1",
  name,
  arg,
  result: { text: "", isError: false, images },
});
const URL_1 = "data:image/png;base64,AAAA";

beforeEach(() => stubLayout());
afterEach(() => {
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
});

async function opened(entry: ChatEntry, load: (toolUseId: string, index: number) => Promise<ChatImage>) {
  const user = userEvent.setup();
  render(<ChatView chat={chat([entry])} loadImage={load} />);
  await settle();
  await user.click(screen.getByRole("button", { name: entry.kind === "tool" && entry.arg ? `${entry.name} ${entry.arg}` : "Bash" }));
  return user;
}

describe("Images in an opened call (SRS-FR-222)", () => {
  it("loads the image only when the call is opened, saying Đang tải ảnh meanwhile", async () => {
    let answer: (image: ChatImage) => void = () => {};
    const load = vi.fn(() => new Promise<ChatImage>((resolve) => (answer = resolve)));
    const user = userEvent.setup();
    render(<ChatView chat={chat([call("Read", "/tmp/shot.png", 1)])} loadImage={load} />);
    await settle();
    expect(load).not.toHaveBeenCalled();
    await user.click(screen.getByRole("button", { name: "Read /tmp/shot.png" }));
    expect(load).toHaveBeenCalledWith("t1", 0);
    expect(screen.getByText(labels.chat.imageLoading)).toBeInTheDocument();
    await act(async () => answer({ ok: true, url: URL_1 }));
    const button = screen.getByRole("button", { name: labels.chat.viewImage("shot.png") });
    expect(within(button).getByRole("img", { name: "shot.png" })).toHaveAttribute("src", URL_1);
    expect(screen.queryByText(labels.chat.imageLoading)).toBeNull();
    expect(screen.queryByText(labels.chat.emptyResult)).toBeNull();
  });

  it("reads an image once, however often its call is closed and opened again", async () => {
    const load = vi.fn(async (): Promise<ChatImage> => ({ ok: true, url: URL_1 }));
    const user = await opened(call("Read", "/tmp/shot.png", 1), load);
    await screen.findByRole("button", { name: labels.chat.viewImage("shot.png") });
    await user.click(screen.getByRole("button", { name: "Read /tmp/shot.png" }));
    await user.click(screen.getByRole("button", { name: "Read /tmp/shot.png" }));
    expect(await screen.findByRole("button", { name: labels.chat.viewImage("shot.png") })).toBeInTheDocument();
    expect(load).toHaveBeenCalledTimes(1);
  });

  it("names an image Ảnh N when the call's argument is not an image file", async () => {
    await opened(call("Bash", "chụp màn hình", 2), async () => ({ ok: true, url: URL_1 }));
    expect(await screen.findByRole("button", { name: labels.chat.viewImage("Ảnh 1") })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: labels.chat.viewImage("Ảnh 2") })).toBeInTheDocument();
  });

  it.each([
    ["too_large", labels.chat.imageTooLarge],
    ["not_found", labels.chat.imageGone],
    ["failed", labels.chat.imageFailed],
  ] as const)("says why an image is not shown: %s", async (reason, text) => {
    await opened(call("Read", "shot.png", 1), async () => ({ ok: false, reason }));
    expect(await screen.findByText(text)).toBeInTheDocument();
    expect(screen.queryByRole("img")).toBeNull();
  });

  it("says Không mở được ảnh when the image cannot be read", async () => {
    await opened(call("Read", "shot.png", 1), () => Promise.reject(new Error("ipc")));
    expect(await screen.findByText(labels.chat.imageFailed)).toBeInTheDocument();
  });

  it("says Không mở được ảnh when the image does not decode", async () => {
    await opened(call("Read", "shot.png", 1), async () => ({ ok: true, url: URL_1 }));
    fireEvent.error(await screen.findByRole("img", { name: "shot.png" }));
    expect(screen.getByText(labels.chat.imageFailed)).toBeInTheDocument();
  });
});

describe("Full-screen image viewer (SRS-FR-222)", () => {
  async function viewer() {
    const user = await opened(call("Read", "shot.png", 1), async () => ({ ok: true, url: URL_1 }));
    const thumb = await screen.findByRole("button", { name: labels.chat.viewImage("shot.png") });
    await user.click(thumb);
    const dialog = screen.getByRole("dialog", { name: "shot.png" });
    const image = within(dialog).getByRole("img", { name: "shot.png" });
    const stage = within(dialog).getByTestId("image-stage");
    Object.defineProperties(stage, { clientWidth: { value: 300 }, clientHeight: { value: 200 } });
    Object.defineProperties(image, { offsetWidth: { value: 200 }, offsetHeight: { value: 100 }, naturalWidth: { value: 400 } });
    fireEvent.load(image);
    return { user, thumb, dialog, image, stage };
  }
  const scale = (image: HTMLElement) => Number(/scale\(([\d.]+)\)/.exec(image.style.transform)?.[1]);

  it("opens full screen with Đóng, Thu nhỏ and Phóng to, and Esc closes it with focus back on the image", async () => {
    const { user, thumb, dialog } = await viewer();
    expect(dialog).toHaveAttribute("aria-modal", "true");
    for (const name of [labels.chat.viewerClose, labels.chat.zoomOut, labels.chat.zoomIn]) expect(within(dialog).getByRole("button", { name })).toBeInTheDocument();
    await user.keyboard("{Escape}");
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(thumb).toHaveFocus();
  });

  it("closes with Đóng", async () => {
    const { user, dialog } = await viewer();
    await user.click(within(dialog).getByRole("button", { name: labels.chat.viewerClose }));
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("zooms by 2 with Phóng to and back with Thu nhỏ, which is off when fitted", async () => {
    const { user, dialog, image } = await viewer();
    const out = within(dialog).getByRole("button", { name: labels.chat.zoomOut });
    expect(out).toBeDisabled();
    await user.click(within(dialog).getByRole("button", { name: labels.chat.zoomIn }));
    expect(scale(image)).toBe(2);
    await user.click(out);
    expect(scale(image)).toBe(1);
  });

  it("zooms with the wheel and moves a zoomed image by dragging", async () => {
    const { stage, image } = await viewer();
    fireEvent.wheel(stage, { deltaY: -200, clientX: 0, clientY: 0 });
    expect(scale(image)).toBeGreaterThan(1);
    fireEvent.wheel(stage, { deltaY: 5000 });
    expect(scale(image)).toBe(1);
    fireEvent.click(within(screen.getByRole("dialog")).getByRole("button", { name: labels.chat.zoomIn }));
    fireEvent.pointerDown(stage, { pointerId: 1, clientX: 100, clientY: 100 });
    fireEvent.pointerMove(stage, { pointerId: 1, clientX: 130, clientY: 100 });
    fireEvent.pointerUp(stage, { pointerId: 1, clientX: 130, clientY: 100 });
    expect(image.style.transform).toContain("translate(30px, 0px)");
  });
});
