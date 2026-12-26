import { render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import type { CacheCleared, CacheGroup, CacheTotal, VersionInfo } from "../api/sessions";
import type { WorkspacesClient } from "../api/workspaces";
import App from "../App";
import { labels } from "../labels";
import { fakeAdapter, fakeSessions } from "../test/fakes";
import { formatSize } from "./attachments";
import { SettingsDialog } from "./SettingsDialog";
import { quickPromptsOf } from "./useQuickPrompts";

const info = (over: Partial<VersionInfo> = {}): VersionInfo => ({
  installed: "2.1.332",
  installedError: null,
  tested: "2.1.332",
  pinned: true,
  ...over,
});

function deferred<T>() {
  let resolve!: (value: T) => void;
  const promise = new Promise<T>((r) => (resolve = r));
  return { promise, resolve };
}

const dialog = () => screen.getByRole("dialog", { name: labels.settings });

function renderDialog(over: Parameters<typeof fakeSessions>[0] = {}) {
  const client = fakeSessions({ claudeVersionInfo: vi.fn(async () => info()), ...over });
  const onClose = vi.fn();
  render(<SettingsDialog client={client} onClose={onClose} />);
  return { client, onClose };
}

const workspaces = (): WorkspacesClient => ({
  list: vi.fn(async () => []),
  pickFolder: vi.fn(async () => null),
  add: vi.fn(async () => ({ outcome: "added" as const, id: "w" })),
  remove: vi.fn(async () => ({ ok: true as const })),
  createFolder: vi.fn(async () => ({ ok: true as const, id: "x" })),
});

describe("Settings button and dialog (SRS-FR-145)", () => {
  it("opens from Cài đặt at the Sidebar foot and closes with Esc, focus back on the button", async () => {
    const user = userEvent.setup();
    const sessions = fakeSessions();
    render(<App workspaces={workspaces()} sessions={sessions} createTerminal={() => fakeAdapter()} />);
    const sidebar = screen.getByRole("complementary", { name: labels.sidebar });
    const button = within(sidebar).getByRole("button", { name: labels.settings });
    expect(screen.queryByRole("dialog", { name: labels.settings })).toBeNull();

    await user.click(button);
    expect(dialog()).toBeInTheDocument();
    expect(within(dialog()).getByText(labels.settingsApplyLater)).toBeInTheDocument();
    expect(await within(dialog()).findByRole("radio", { name: /Auto/ })).toBeChecked();
    expect(within(dialog()).getByRole("switch", { name: labels.codeMode })).toBeInTheDocument();
    expect(within(dialog()).getByText(labels.cacheHeading)).toBeInTheDocument();

    await user.keyboard("{Escape}");
    expect(screen.queryByRole("dialog", { name: labels.settings })).toBeNull();
    expect(button).toHaveFocus();
  });

  it("closes with ×", async () => {
    const user = userEvent.setup();
    const { onClose } = renderDialog();
    await user.click(within(dialog()).getByRole("button", { name: labels.close }));
    expect(onClose).toHaveBeenCalled();
  });
});

describe("Default permission mode (SRS-FR-177)", () => {
  it("shows the saved mode and saves a new choice at once", async () => {
    const user = userEvent.setup();
    const { client } = renderDialog({
      getSettings: vi.fn(async () => ({ version: 1, permissionMode: "default" as const, codeMode: true, codeModeSessions: [], quickPrompts: [] })),
    });
    expect(await screen.findByRole("radio", { name: new RegExp(labels.permissionModes.default) })).toBeChecked();
    await user.click(screen.getByRole("radio", { name: new RegExp(labels.permissionModes.acceptEdits) }));
    expect(client.setPermissionMode).toHaveBeenCalledWith("acceptEdits");
    expect(screen.getByRole("radio", { name: new RegExp(labels.permissionModes.acceptEdits) })).toBeChecked();
  });

  it("goes back to the saved mode when saving fails", async () => {
    const user = userEvent.setup();
    renderDialog({ setPermissionMode: vi.fn(async () => Promise.reject("io")) });
    const auto = await screen.findByRole("radio", { name: new RegExp(labels.permissionModes.auto) });
    await user.click(screen.getByRole("radio", { name: new RegExp(labels.permissionModes.default) }));
    await waitFor(() => expect(auto).toBeChecked());
    expect(screen.getByRole("alert")).toHaveTextContent(labels.saveSettingFailed);
  });

  it("keeps a newer choice when an older save fails late", async () => {
    const user = userEvent.setup();
    const first = deferred<void>();
    let call = 0;
    const save = vi.fn(() => (++call === 1 ? first.promise.then(() => Promise.reject("io")) : Promise.resolve()));
    renderDialog({ setPermissionMode: save });
    await screen.findByRole("radio", { name: new RegExp(labels.permissionModes.auto) });
    await user.click(screen.getByRole("radio", { name: new RegExp(labels.permissionModes.default) }));
    const accept = screen.getByRole("radio", { name: new RegExp(labels.permissionModes.acceptEdits) });
    await user.click(accept);
    first.resolve();
    await new Promise((r) => setTimeout(r, 20));
    expect(accept).toBeChecked();
  });

  it("says when the settings cannot be read", async () => {
    renderDialog({ getSettings: vi.fn(async () => Promise.reject("io")) });
    expect(await screen.findByRole("alert")).toHaveTextContent(labels.loadSettingsFailed);
  });
});

describe("Code Mode (SRS-FR-181)", () => {
  it("is on by default and turning it off calls the client", async () => {
    const user = userEvent.setup();
    const { client } = renderDialog();
    const toggle = screen.getByRole("switch", { name: labels.codeMode });
    await waitFor(() => expect(toggle).toHaveAttribute("aria-checked", "true"));
    await user.click(toggle);
    expect(client.setCodeMode).toHaveBeenCalledWith(false);
    expect(toggle).toHaveAttribute("aria-checked", "false");
  });

  it("does not show off while the settings load", () => {
    renderDialog({ getSettings: vi.fn(() => new Promise<never>(() => {})) });
    const toggle = screen.getByRole("switch", { name: labels.codeMode });
    expect(toggle).not.toHaveAttribute("aria-checked", "false");
    expect(toggle).not.toHaveAttribute("aria-checked", "true");
    expect(toggle).toHaveAttribute("aria-busy", "true");
  });

  it("turns back on", async () => {
    const user = userEvent.setup();
    const { client } = renderDialog({
      getSettings: vi.fn(async () => ({ version: 1, permissionMode: "auto" as const, codeMode: false, codeModeSessions: [], quickPrompts: [] })),
    });
    const toggle = screen.getByRole("switch", { name: labels.codeMode });
    await waitFor(() => expect(toggle).toHaveAttribute("aria-checked", "false"));
    await user.click(toggle);
    expect(client.setCodeMode).toHaveBeenCalledWith(true);
  });
});

describe("Claude Code version (SRS-FR-178)", () => {
  it("marks the tested version as pinned", async () => {
    renderDialog();
    expect(await within(dialog()).findByText("Claude Code 2.1.332 (đã ghim)")).toBeInTheDocument();
  });

  it("marks another version as untested", async () => {
    renderDialog({ claudeVersionInfo: vi.fn(async () => info({ installed: "2.1.340", pinned: false })) });
    expect(await within(dialog()).findByText("Claude Code 2.1.340 (chưa test)")).toBeInTheDocument();
  });

  it("shows why the version cannot be read, with no mark", async () => {
    renderDialog({ claudeVersionInfo: vi.fn(async () => info({ installed: null, installedError: "Không tìm thấy Claude Code", pinned: false })) });
    expect(await within(dialog()).findByText("Không tìm thấy Claude Code")).toBeInTheDocument();
    expect(within(dialog()).queryByText(/đã ghim|chưa test/)).toBeNull();
  });

  it("offers no update and no latest version (CR-027)", async () => {
    renderDialog();
    await within(dialog()).findByText("Claude Code 2.1.332 (đã ghim)");
    expect(within(dialog()).queryByRole("button", { name: /Update/ })).toBeNull();
    expect(within(dialog()).queryByText(/Mới nhất/)).toBeNull();
  });
});

describe("Dọn bộ nhớ (SRS-FR-179, SRS-FR-180, SRS-FR-233)", () => {
  const MB = 1024 * 1024;
  const windowsGroups = (): CacheTotal[] => [
    { group: "prompt_files", items: 3, bytes: 120 * MB },
    { group: "claude_tmp", items: 2, bytes: 40 * MB },
    { group: "shell_snapshots", items: 1, bytes: 2048 },
    { group: "todos", items: 0, bytes: 0 },
    { group: "file_history", items: 4, bytes: 5 * MB },
  ];
  const cleanDialog = () => screen.getByRole("dialog", { name: labels.cacheHeading });
  const box = (group: CacheGroup) => within(cleanDialog()).getByRole("checkbox", { name: new RegExp(labels.cacheGroups[group]) });
  const deleteButton = () => within(cleanDialog()).getByRole("button", { name: labels.deleteForever });

  async function openCleaner(over: Parameters<typeof fakeSessions>[0] = {}) {
    const user = userEvent.setup();
    const rendered = renderDialog({ cacheScan: vi.fn(async () => windowsGroups()), ...over });
    await user.click(within(dialog()).getByRole("button", { name: labels.clearCache }));
    return { user, ...rendered };
  }

  it("lists each group the backend offers with its size and deletes nothing", async () => {
    const { user, client } = await openCleaner();
    expect(await within(cleanDialog()).findByText(labels.cacheItems(3, formatSize(120 * MB)))).toBeInTheDocument();
    expect(within(cleanDialog()).getByText(labels.cacheItems(2, formatSize(40 * MB)))).toBeInTheDocument();
    expect(within(cleanDialog()).getAllByRole("checkbox")).toHaveLength(5);
    expect(within(cleanDialog()).queryByText(labels.cacheGroups.trash)).toBeNull();
    expect(box("prompt_files")).toBeChecked();
    await user.click(within(cleanDialog()).getByRole("button", { name: labels.cancel }));
    expect(screen.queryByRole("dialog", { name: labels.cacheHeading })).toBeNull();
    expect(dialog()).toBeInTheDocument();
    expect(client.cacheClear).not.toHaveBeenCalled();
  });

  it("shows Thùng rác first when the backend offers it", async () => {
    await openCleaner({ cacheScan: vi.fn(async () => [{ group: "trash" as const, items: 1, bytes: 10 }, ...windowsGroups()]) });
    await within(cleanDialog()).findByText(labels.cacheGroups.trash);
    expect(within(cleanDialog()).getAllByRole("checkbox")[0]).toHaveAccessibleName(new RegExp(labels.cacheGroups.trash));
  });

  it("deletes only the checked groups, then shows the space freed", async () => {
    const cacheClear = vi.fn(async () => [
      { group: "prompt_files" as const, items: 3, bytes: 120 * MB, failed: 0 },
      { group: "claude_tmp" as const, items: 2, bytes: 40 * MB, failed: 0 },
    ]);
    const { user } = await openCleaner({ cacheClear });
    await within(cleanDialog()).findByText(labels.cacheItems(3, formatSize(120 * MB)));
    await user.click(box("shell_snapshots"));
    await user.click(box("todos"));
    await user.click(box("file_history"));
    expect(within(cleanDialog()).getByText(formatSize(160 * MB))).toBeInTheDocument();
    await user.click(deleteButton());
    expect(cacheClear).toHaveBeenCalledWith(["prompt_files", "claude_tmp"]);
    await waitFor(() => expect(screen.queryByRole("dialog", { name: labels.cacheHeading })).toBeNull());
    expect(within(dialog()).getByText(labels.freed(formatSize(160 * MB)))).toBeInTheDocument();
    expect(within(dialog()).queryByText(labels.notCleared(0))).toBeNull();
  });

  it("says how many entries could not be deleted", async () => {
    const cacheClear = vi.fn(async () => [{ group: "claude_tmp" as const, items: 1, bytes: 2048, failed: 1 }]);
    const { user } = await openCleaner({ cacheClear });
    await within(cleanDialog()).findByText(labels.cacheItems(3, formatSize(120 * MB)));
    await user.click(deleteButton());
    expect(await within(dialog()).findByText(labels.notCleared(1))).toBeInTheDocument();
    expect(within(dialog()).getByText(labels.freed(formatSize(2048)))).toBeInTheDocument();
  });

  it("keeps Xoá vĩnh viễn disabled while the checked groups hold nothing", async () => {
    const { user } = await openCleaner({ cacheScan: vi.fn(async () => [{ group: "claude_tmp" as const, items: 2, bytes: 40 }, { group: "todos" as const, items: 0, bytes: 0 }]) });
    await within(cleanDialog()).findByText(labels.cacheItems(2, formatSize(40)));
    expect(deleteButton()).toBeEnabled();
    await user.click(box("claude_tmp"));
    expect(deleteButton()).toBeDisabled();
  });

  it("asks to try again when the scan fails", async () => {
    await openCleaner({ cacheScan: vi.fn(async () => Promise.reject("io")) });
    expect(await within(cleanDialog()).findByRole("alert")).toHaveTextContent(labels.cacheFailed);
    expect(deleteButton()).toBeDisabled();
  });

  it("keeps the dialog open and asks to try again when the clear fails", async () => {
    const { user } = await openCleaner({ cacheClear: vi.fn(async () => Promise.reject("io")) });
    await within(cleanDialog()).findByText(labels.cacheItems(3, formatSize(120 * MB)));
    await user.click(deleteButton());
    expect(await within(cleanDialog()).findByRole("alert")).toHaveTextContent(labels.cacheFailed);
  });

  it("says a clear is already running", async () => {
    const { user } = await openCleaner({ cacheClear: vi.fn(async () => Promise.reject("clearing")) });
    await within(cleanDialog()).findByText(labels.cacheItems(3, formatSize(120 * MB)));
    await user.click(deleteButton());
    expect(await within(cleanDialog()).findByRole("alert")).toHaveTextContent(labels.cacheBusy);
  });

  it("keeps the dialog while a clear runs: Huỷ disabled, Esc ignored", async () => {
    const pending = deferred<CacheCleared[]>();
    const { user } = await openCleaner({ cacheClear: vi.fn(() => pending.promise) });
    await within(cleanDialog()).findByText(labels.cacheItems(3, formatSize(120 * MB)));
    await user.click(deleteButton());
    expect(within(cleanDialog()).getByRole("button", { name: labels.cancel })).toBeDisabled();
    await user.keyboard("{Escape}");
    expect(cleanDialog()).toBeInTheDocument();
    pending.resolve([{ group: "todos", items: 1, bytes: 1, failed: 0 }]);
    await waitFor(() => expect(screen.queryByRole("dialog", { name: labels.cacheHeading })).toBeNull());
  });

  it("closes only the cleanup dialog on Esc", async () => {
    const { user } = await openCleaner();
    await within(cleanDialog()).findByText(labels.cacheItems(3, formatSize(120 * MB)));
    await user.keyboard("{Escape}");
    expect(screen.queryByRole("dialog", { name: labels.cacheHeading })).toBeNull();
    expect(dialog()).toBeInTheDocument();
  });
});

describe("Lệnh nhanh (SRS-FR-208)", () => {
  const settings = (quickPrompts: string[]) => vi.fn(async () => ({ version: 1, permissionMode: "auto" as const, codeMode: true, codeModeSessions: [], quickPrompts }));
  const group = () => within(dialog()).getByRole("group", { name: labels.quickPrompts });
  const field = () => within(group()).getByRole("textbox", { name: labels.newQuickPrompt });
  const add = () => within(group()).getByRole("button", { name: labels.addQuickPrompt });

  it("adds a prompt at the end, saves the whole list and shares it with the chips", async () => {
    const { client } = renderDialog({ getSettings: settings(["duyệt"]) });
    const user = userEvent.setup();
    await within(group()).findByText("duyệt");
    expect(add()).toBeDisabled();
    await user.type(field(), "Chạy test");
    await user.click(add());
    expect(client.setQuickPrompts).toHaveBeenCalledWith(["duyệt", "Chạy test"]);
    await within(group()).findByText("Chạy test");
    expect(field()).toHaveValue("");
    expect(quickPromptsOf(client).get()).toEqual(["duyệt", "Chạy test"]);
  });

  it("disables Thêm once 20 are saved", async () => {
    const twenty = Array.from({ length: 20 }, (_, i) => `p${i}`);
    renderDialog({ getSettings: settings(twenty) });
    await within(group()).findByText("p19");
    await userEvent.setup().type(field(), "thứ 21");
    expect(add()).toBeDisabled();
  });

  it("edits a prompt in place and removes another", async () => {
    const { client } = renderDialog({ getSettings: settings(["a", "b"]) });
    const user = userEvent.setup();
    await user.click(await within(group()).findByRole("button", { name: labels.editQuickPrompt("a") }));
    const edit = within(group()).getByRole("textbox", { name: labels.quickPromptField });
    expect(edit).toHaveValue("a");
    await user.clear(edit);
    await user.type(edit, "c");
    await user.click(within(group()).getByRole("button", { name: labels.saveQuickPrompt }));
    expect(client.setQuickPrompts).toHaveBeenLastCalledWith(["c", "b"]);
    await user.click(await within(group()).findByRole("button", { name: labels.removeQuickPrompt("b") }));
    expect(client.setQuickPrompts).toHaveBeenLastCalledWith(["c"]);
    await waitFor(() => expect(within(group()).queryByText("b")).not.toBeInTheDocument());
    expect(within(group()).getByText("c")).toBeInTheDocument();
  });

  it("keeps the list and the typed text when saving fails", async () => {
    const { client } = renderDialog({ getSettings: settings(["duyệt"]), setQuickPrompts: vi.fn(async () => Promise.reject("io")) });
    const user = userEvent.setup();
    await within(group()).findByText("duyệt");
    await user.type(field(), "Chạy test");
    await user.click(add());
    expect(await within(group()).findByRole("alert")).toHaveTextContent(labels.quickPromptsSaveFailed);
    expect(field()).toHaveValue("Chạy test");
    expect(within(group()).getAllByRole("listitem").map((li) => li.textContent)).toEqual([expect.stringContaining("duyệt")]);
    expect(quickPromptsOf(client).get()).toEqual(["duyệt"]);
  });
});
