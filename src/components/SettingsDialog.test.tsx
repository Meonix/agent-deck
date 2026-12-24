import { render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import type { UpdateResult, VersionInfo } from "../api/sessions";
import type { WorkspacesClient } from "../api/workspaces";
import App from "../App";
import { labels } from "../labels";
import { fakeAdapter, fakeSessions } from "../test/fakes";
import { formatSize } from "./attachments";
import { CHECKED_VERSION } from "./claudeScreenText";
import { SettingsDialog } from "./SettingsDialog";
import { quickPromptsOf } from "./useQuickPrompts";

const info = (over: Partial<VersionInfo> = {}): VersionInfo => ({
  installed: "2.1.332",
  installedError: null,
  latest: "2.1.340",
  latestError: null,
  ...over,
});

function deferred<T>() {
  let resolve!: (value: T) => void;
  const promise = new Promise<T>((r) => (resolve = r));
  return { promise, resolve };
}

const dialog = () => screen.getByRole("dialog", { name: labels.settings });
const updateButton = () => within(dialog()).getByRole("button", { name: /Update ngay|Đang update/ });
const clearButton = () => within(dialog()).getByRole("button", { name: labels.clearFiles });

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
    expect(within(dialog()).getByText(labels.clearFilesHeading)).toBeInTheDocument();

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

describe("Claude Code version (SRS-FR-178, SRS-FR-183, SRS-FR-187)", () => {
  it("shows the version in use and the latest", async () => {
    renderDialog();
    expect(await screen.findByText(labels.versionLine("2.1.332", "2.1.340"))).toBeInTheDocument();
    expect(screen.getByText("Đang dùng 2.1.332 · Mới nhất 2.1.340")).toBeInTheDocument();
  });

  it("says when the latest cannot be read and keeps Update ngay available", async () => {
    renderDialog({ claudeVersionInfo: vi.fn(async () => info({ latest: null, latestError: "offline" })) });
    expect(await screen.findByText(labels.latestFailed)).toBeInTheDocument();
    expect(screen.getByText("Đang dùng 2.1.332")).toBeInTheDocument();
    expect(updateButton()).toBeEnabled();
  });

  it("locks Update ngay while the versions are being read", async () => {
    const pending = deferred<VersionInfo>();
    renderDialog({ claudeVersionInfo: vi.fn(() => pending.promise) });
    expect(updateButton()).toBeDisabled();
    pending.resolve(info());
    await waitFor(() => expect(updateButton()).toBeEnabled());
  });

  it("shows why the version in use cannot be read", async () => {
    renderDialog({ claudeVersionInfo: vi.fn(async () => info({ installed: null, installedError: "Không tìm thấy Claude Code" })) });
    expect(await screen.findByText("Không tìm thấy Claude Code")).toBeInTheDocument();
    expect(screen.queryByText(new RegExp(labels.versionDiffers(CHECKED_VERSION)))).toBeNull();
  });

  it("shows the chip while the version in use differs from the checked one", async () => {
    expect(CHECKED_VERSION).toBe("2.1.332");
    renderDialog({ claudeVersionInfo: vi.fn(async () => info({ installed: "2.1.340" })) });
    expect(await screen.findByText("Khác bản đã kiểm 2.1.332")).toBeInTheDocument();
  });

  it("shows no chip on the checked version", async () => {
    renderDialog();
    await screen.findByText(labels.versionLine("2.1.332", "2.1.340"));
    expect(screen.queryByText(/Khác bản đã kiểm/)).toBeNull();
  });
});

describe("Update Claude Code (SRS-FR-184, SRS-FR-185, SRS-FR-186)", () => {
  it("never updates without a click", async () => {
    const { client } = renderDialog();
    await screen.findByText(labels.versionLine("2.1.332", "2.1.340"));
    await new Promise((r) => setTimeout(r, 20));
    expect(client.updateClaudeCode).not.toHaveBeenCalled();
  });

  it("locks the button while the update runs, then shows the new version", async () => {
    const user = userEvent.setup();
    const pending = deferred<UpdateResult>();
    const { client } = renderDialog({ updateClaudeCode: vi.fn(() => pending.promise) });
    await waitFor(() => expect(updateButton()).toBeEnabled());
    await user.click(updateButton());
    expect(updateButton()).toBeDisabled();
    expect(updateButton()).toHaveTextContent(labels.updating);
    await user.click(updateButton());
    expect(client.updateClaudeCode).toHaveBeenCalledTimes(1);

    pending.resolve({ kind: "updated", version: "2.1.340" });
    expect(await screen.findByText(labels.versionLine("2.1.340", "2.1.340"))).toBeInTheDocument();
    expect(screen.getByText(labels.updatedTo("2.1.340"))).toBeInTheDocument();
    expect(screen.getByText(labels.versionDiffers(CHECKED_VERSION))).toBeInTheDocument();
    expect(updateButton()).toBeEnabled();
  });

  it("says when it is already the latest and keeps the version", async () => {
    const user = userEvent.setup();
    renderDialog({ updateClaudeCode: vi.fn(async () => ({ kind: "alreadyLatest" as const, version: "2.1.332" })) });
    await waitFor(() => expect(updateButton()).toBeEnabled());
    await user.click(updateButton());
    expect(await screen.findByText(labels.alreadyLatest)).toBeInTheDocument();
    expect(screen.getByText(labels.versionLine("2.1.332", "2.1.340"))).toBeInTheDocument();
  });

  it("shows the failure reason, keeps the version and does not retry", async () => {
    const user = userEvent.setup();
    const { client } = renderDialog({
      updateClaudeCode: vi.fn(async () => ({ kind: "failed" as const, reason: "không kết nối được máy chủ tải về" })),
    });
    await waitFor(() => expect(updateButton()).toBeEnabled());
    await user.click(updateButton());
    expect(await screen.findByText(labels.updateFailed("không kết nối được máy chủ tải về"))).toBeInTheDocument();
    expect(screen.getByText(labels.versionLine("2.1.332", "2.1.340"))).toBeInTheDocument();
    await new Promise((r) => setTimeout(r, 20));
    expect(client.updateClaudeCode).toHaveBeenCalledTimes(1);
    expect(updateButton()).toBeEnabled();
  });

  it("stays locked after the dialog is closed and opened again, then shows the result", async () => {
    const user = userEvent.setup();
    const pending = deferred<UpdateResult>();
    const client = fakeSessions({ claudeVersionInfo: vi.fn(async () => info()), updateClaudeCode: vi.fn(() => pending.promise) });
    const first = render(<SettingsDialog client={client} onClose={vi.fn()} />);
    await waitFor(() => expect(updateButton()).toBeEnabled());
    await user.click(updateButton());
    first.unmount();
    render(<SettingsDialog client={client} onClose={vi.fn()} />);
    await screen.findByText(labels.updateRunning);
    expect(updateButton()).toBeDisabled();
    pending.resolve({ kind: "updated", version: "2.1.340" });
    expect(await screen.findByText(labels.updatedTo("2.1.340"))).toBeInTheDocument();
    expect(screen.getByText(labels.versionLine("2.1.340", "2.1.340"))).toBeInTheDocument();
    expect(client.updateClaudeCode).toHaveBeenCalledTimes(1);
  });

  it("shows a result that came while closed once, then the fresh version", async () => {
    const user = userEvent.setup();
    const pending = deferred<UpdateResult>();
    const read = vi
      .fn()
      .mockResolvedValueOnce(info())
      .mockResolvedValueOnce(info())
      .mockResolvedValue(info({ installed: "2.1.400", latest: "2.1.400" }));
    const client = fakeSessions({ claudeVersionInfo: read, updateClaudeCode: vi.fn(() => pending.promise) });
    const first = render(<SettingsDialog client={client} onClose={vi.fn()} />);
    await waitFor(() => expect(updateButton()).toBeEnabled());
    await user.click(updateButton());
    first.unmount();
    pending.resolve({ kind: "updated", version: "2.1.340" });
    await pending.promise;

    const second = render(<SettingsDialog client={client} onClose={vi.fn()} />);
    expect(await screen.findByText(labels.updatedTo("2.1.340"))).toBeInTheDocument();
    second.unmount();

    render(<SettingsDialog client={client} onClose={vi.fn()} />);
    expect(await screen.findByText(labels.versionLine("2.1.400", "2.1.400"))).toBeInTheDocument();
    expect(screen.queryByText(labels.updatedTo("2.1.340"))).toBeNull();
  });

  it("does not keep a result shown while open for the next opening", async () => {
    const user = userEvent.setup();
    const client = fakeSessions({
      claudeVersionInfo: vi.fn(async () => info()),
      updateClaudeCode: vi.fn(async () => ({ kind: "failed" as const, reason: "offline" })),
    });
    const first = render(<SettingsDialog client={client} onClose={vi.fn()} />);
    await waitFor(() => expect(updateButton()).toBeEnabled());
    await user.click(updateButton());
    expect(await screen.findByText(labels.updateFailed("offline"))).toBeInTheDocument();
    first.unmount();
    render(<SettingsDialog client={client} onClose={vi.fn()} />);
    await screen.findByText(labels.versionLine("2.1.332", "2.1.340"));
    expect(screen.queryByText(labels.updateFailed("offline"))).toBeNull();
  });

  it("shows a rejected call as a failure", async () => {
    const user = userEvent.setup();
    renderDialog({ updateClaudeCode: vi.fn(async () => Promise.reject("boom")) });
    await waitFor(() => expect(updateButton()).toBeEnabled());
    await user.click(updateButton());
    expect(await screen.findByText(labels.updateFailed("boom"))).toBeInTheDocument();
  });
});

describe("Clear Prompt Files (SRS-FR-179)", () => {
  it("disables Dọn when nothing qualifies", async () => {
    renderDialog();
    expect(await screen.findByText(labels.nothingToClear)).toBeInTheDocument();
    expect(clearButton()).toBeDisabled();
  });

  it("says when the files cannot be counted and keeps Dọn disabled", async () => {
    renderDialog({ promptFilesSummary: vi.fn(async () => Promise.reject("io")) });
    expect(await screen.findByRole("alert")).toHaveTextContent(labels.countFilesFailed);
    expect(screen.queryByText(labels.nothingToClear)).toBeNull();
    expect(clearButton()).toBeDisabled();
  });

  it("drops the old space freed when a later clear fails", async () => {
    const user = userEvent.setup();
    const clear = vi.fn().mockResolvedValueOnce(2048).mockRejectedValue("io");
    renderDialog({ promptFilesSummary: vi.fn(async () => ({ count: 3, bytes: 2048 })), clearPromptFiles: clear });
    await waitFor(() => expect(clearButton()).toBeEnabled());
    await user.click(clearButton());
    expect(await screen.findByText(labels.freed(formatSize(2048)))).toBeInTheDocument();
    await user.click(clearButton());
    expect(await screen.findByText(labels.clearFailed)).toBeInTheDocument();
    expect(screen.queryByText(labels.freed(formatSize(2048)))).toBeNull();
  });

  it("shows what qualifies, clears it and shows the space freed", async () => {
    const user = userEvent.setup();
    const bytes = 84 * 1024 * 1024;
    const summary = vi.fn().mockResolvedValueOnce({ count: 25, bytes }).mockResolvedValue({ count: 0, bytes: 0 });
    const { client } = renderDialog({ promptFilesSummary: summary, clearPromptFiles: vi.fn(async () => bytes) });
    expect(await screen.findByText(labels.filesToClear(25, formatSize(bytes)))).toBeInTheDocument();
    await user.click(clearButton());
    expect(client.clearPromptFiles).toHaveBeenCalledTimes(1);
    expect(await screen.findByText(labels.freed(formatSize(bytes)))).toBeInTheDocument();
    expect(clearButton()).toBeDisabled();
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
