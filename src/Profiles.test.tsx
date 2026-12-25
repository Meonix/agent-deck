import { act, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { ProfileListing } from "./api/sessions";
import type { WorkspacesClient } from "./api/workspaces";
import App from "./App";
import { HOME_SHELL_ID } from "./api/sessions";
import { startSession } from "./test/chooser";
import { fakeAdapter, fakeSessions, type FakeSessions } from "./test/fakes";
import { labels, profileRefusal } from "./labels";

function workspacesClient(): WorkspacesClient {
  return {
    list: vi.fn(async () => [{ id: "a", name: "agent-deck", path: "/p/agent-deck", missing: false }]),
    pickFolder: vi.fn(async () => null),
    add: vi.fn(async () => ({ outcome: "added" as const, id: "x" })),
    remove: vi.fn(async () => ({ ok: true as const })),
    createFolder: vi.fn(async () => ({ ok: true as const, id: "x" })),
  };
}

const ONLY_DEFAULT: ProfileListing = { active: "default", profiles: [{ id: "default", ready: true }] };
const WITH_P2 = (ready: boolean, active = "default"): ProfileListing => ({
  active,
  profiles: [
    { id: "default", ready: true },
    { id: "p2", ready },
  ],
});

function setup(sessions: FakeSessions = fakeSessions(), fakeTimers = false) {
  render(<App workspaces={workspacesClient()} sessions={sessions} createTerminal={() => fakeAdapter()} />);
  return { user: userEvent.setup(fakeTimers ? { advanceTimers: vi.advanceTimersByTime } : {}), sessions };
}

const sidebar = () => within(screen.getByRole("complementary", { name: labels.sidebar }));
const card = () => sidebar().findByRole("button", { name: labels.accountCard });
const dialog = () => screen.getByRole("dialog", { name: labels.accountTitle });
const rowOf = (name: string) => within(dialog()).getByRole("listitem", { name });

async function openDialog(user: ReturnType<typeof userEvent.setup>) {
  await user.click(await card());
  await within(dialog()).findAllByRole("listitem");
}

afterEach(() => vi.useRealTimers());

describe("Profile list (SRS-FR-234)", () => {
  it("shows Mặc định on the Account Card and as the only, active profile", async () => {
    const { user } = setup();
    expect(await card()).toHaveTextContent("Mặc định · sẵn sàng");
    await openDialog(user);
    const row = rowOf("Mặc định");
    expect(row).toHaveTextContent("Mặc định · sẵn sàng");
    expect(within(row).getByText(labels.activeProfile)).toBeInTheDocument();
    expect(within(row).queryByRole("button", { name: labels.useProfile("Mặc định") })).toBeNull();
  });

  it("lists an added profile that is not logged in, without Dùng", async () => {
    const sessions = fakeSessions({ listProfiles: vi.fn(async () => WITH_P2(false)) });
    const { user } = setup(sessions);
    await openDialog(user);
    const row = rowOf("p2");
    expect(row).toHaveTextContent("p2 · chưa đăng nhập");
    expect(within(row).queryByRole("button", { name: labels.useProfile("p2") })).toBeNull();
    expect(within(row).getByRole("button", { name: labels.loginProfile("p2") })).toBeInTheDocument();
  });
});

describe("Add a profile (SRS-FR-235)", () => {
  it("adds p2 and runs its login line in the Home Terminal", async () => {
    const listProfiles = vi.fn(async () => ONLY_DEFAULT);
    const sessions = fakeSessions({ listProfiles });
    const { user } = setup(sessions);
    await openDialog(user);
    listProfiles.mockResolvedValue(WITH_P2(false));

    await user.click(within(dialog()).getByRole("button", { name: labels.addProfile }));

    expect(sessions.addProfile).toHaveBeenCalledTimes(1);
    await vi.waitFor(() => expect(sessions.shellWrite).toHaveBeenCalledWith(HOME_SHELL_ID, "login p2\r"));
    expect(sessions.openHomeShell).toHaveBeenCalledTimes(1);
    expect(screen.queryByRole("dialog", { name: labels.accountTitle })).toBeNull();
    await openDialog(user);
    expect(rowOf("p2")).toHaveTextContent("p2 · chưa đăng nhập");
  });

  it("writes into a Home Terminal that is already open without a second shell", async () => {
    const sessions = fakeSessions({ listProfiles: vi.fn(async () => WITH_P2(false)) });
    const { user } = setup(sessions);
    await user.click(sidebar().getByRole("button", { name: labels.terminal }));
    await vi.waitFor(() => expect(sessions.openHomeShell).toHaveBeenCalledTimes(1));
    await openDialog(user);

    await user.click(within(rowOf("p2")).getByRole("button", { name: labels.loginProfile("p2") }));

    expect(sessions.profileLoginCommand).toHaveBeenCalledWith("p2");
    await vi.waitFor(() => expect(sessions.shellWrite).toHaveBeenCalledWith(HOME_SHELL_ID, "login p2\r"));
    expect(sessions.openHomeShell).toHaveBeenCalledTimes(1);
  });

  it("does not type the login line into a program the Home Terminal is running", async () => {
    const sessions = fakeSessions({
      listProfiles: vi.fn(async () => WITH_P2(false)),
      shellActivity: vi.fn(async () => ({ busy: true, command: "claude" })),
    });
    const { user } = setup(sessions);
    await user.click(sidebar().getByRole("button", { name: labels.terminal }));
    await vi.waitFor(() => expect(sessions.openHomeShell).toHaveBeenCalledTimes(1));
    await openDialog(user);

    await user.click(within(rowOf("p2")).getByRole("button", { name: labels.loginProfile("p2") }));

    expect(await within(dialog()).findByRole("alert")).toHaveTextContent("Không mở được đăng nhập: Terminal đang chạy claude, thoát ra rồi bấm lại");
    expect(sessions.shellWrite).not.toHaveBeenCalled();
  });

  it("says Claude Code is missing when there is no login line", async () => {
    const sessions = fakeSessions({
      addProfile: vi.fn(async () => ({ id: "p2", loginCommand: null })),
      profileLoginCommand: vi.fn(async () => Promise.reject("claude_missing")),
    });
    const { user } = setup(sessions);
    await openDialog(user);
    await user.click(within(dialog()).getByRole("button", { name: labels.addProfile }));
    expect(await within(dialog()).findByRole("alert")).toHaveTextContent(`Không mở được đăng nhập: ${labels.startFailedHint}`);
    vi.mocked(sessions.listProfiles).mockResolvedValue(WITH_P2(false));
    await user.click(within(dialog()).getByRole("button", { name: labels.addProfile }));
    await user.click(await within(dialog()).findByRole("button", { name: labels.loginProfile("p2") }));
    await vi.waitFor(() =>
      expect(within(dialog()).getByRole("alert")).toHaveTextContent(`Không mở được đăng nhập: ${labels.startFailedHint}`),
    );
    expect(sessions.shellWrite).not.toHaveBeenCalled();
  });

  it("tells why a profile could not be made", async () => {
    const sessions = fakeSessions({ addProfile: vi.fn(async () => Promise.reject("save_failed:disk full")) });
    const { user } = setup(sessions);
    await openDialog(user);
    await user.click(within(dialog()).getByRole("button", { name: labels.addProfile }));
    expect(await within(dialog()).findByRole("alert")).toHaveTextContent("Không tạo được profile: disk full");
    expect(sessions.shellWrite).not.toHaveBeenCalled();
  });
});

describe("Profile readiness (SRS-FR-236)", () => {
  it("does not start a new read while the last one has not answered", async () => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
    const listProfiles = vi.fn(async () => WITH_P2(false));
    const { user } = setup(fakeSessions({ listProfiles }), true);
    await openDialog(user);
    listProfiles.mockImplementation(() => new Promise(() => {}));
    const before = listProfiles.mock.calls.length;

    await act(async () => void vi.advanceTimersByTime(16_000));

    expect(listProfiles.mock.calls.length).toBe(before + 1);
  });

  it("does not claim Mặc định on the Account Card before the profiles are read", async () => {
    setup(fakeSessions({ listProfiles: vi.fn(() => new Promise<ProfileListing>(() => {})) }));
    expect(await card()).toHaveTextContent(labels.accountTitle);
    expect(await card()).not.toHaveTextContent("Mặc định");
  });

  it("reads the list again every 5 seconds while a profile is not ready", async () => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
    const listProfiles = vi.fn(async () => WITH_P2(false));
    const { user } = setup(fakeSessions({ listProfiles }), true);
    await openDialog(user);
    const before = listProfiles.mock.calls.length;
    listProfiles.mockResolvedValue(WITH_P2(true));

    await act(async () => void vi.advanceTimersByTime(5_000));

    await vi.waitFor(() => expect(listProfiles.mock.calls.length).toBeGreaterThan(before));
    expect(await within(dialog()).findByText("p2 · sẵn sàng")).toBeInTheDocument();
  });
});

describe("Active profile (SRS-FR-237)", () => {
  it("makes a ready profile active on Dùng", async () => {
    const listProfiles = vi.fn(async () => WITH_P2(true));
    const sessions = fakeSessions({ listProfiles });
    const { user } = setup(sessions);
    await openDialog(user);
    listProfiles.mockResolvedValue(WITH_P2(true, "p2"));

    await user.click(within(rowOf("p2")).getByRole("button", { name: labels.useProfile("p2") }));

    expect(sessions.chooseProfile).toHaveBeenCalledWith("p2");
    await vi.waitFor(() => expect(within(rowOf("p2")).getByText(labels.activeProfile)).toBeInTheDocument());
    expect(await card()).toHaveTextContent("p2 · sẵn sàng");
  });
});

describe("Profile refusals on open (SRS-FR-239, SRS-FR-240)", () => {
  it("names the profile and the reason", () => {
    expect(profileRefusal("copy_exists:p2")).toBe("Không mở được: p2 đã có một bản khác của hội thoại này");
    expect(profileRefusal("profile_share_failed:p2:cannot link")).toBe("Không mở được phiên trên p2: chưa link được cấu hình (cannot link)");
    expect(profileRefusal("copy_failed:p3:denied")).toBe("Không chép được hội thoại sang p3: denied");
    expect(profileRefusal("start_failed")).toBeNull();
    expect(profileRefusal("copy_exists:p2", "reopen")).toBe("p2 đã có một bản khác của hội thoại này");
    expect(profileRefusal("profile_share_failed:p2:cannot link", "reopen")).toBe("chưa link được cấu hình trên p2 (cannot link)");
    expect(profileRefusal("copy_failed:p3:denied", "reopen")).toBe("Không chép được hội thoại sang p3: denied");
  });

  it("shows the refusal when a resume is refused", async () => {
    const sessions = fakeSessions({ open: vi.fn(async () => Promise.reject("copy_exists:p2")) });
    const { user } = setup(sessions);
    const other = await sidebar().findByRole("button", { name: labels.otherFolders(1) });
    if (other.getAttribute("aria-expanded") === "false") await user.click(other);
    await user.click(sidebar().getByRole("button", { name: labels.openChooser("agent-deck") }));
    startSession(screen.getByRole("dialog", { name: "agent-deck" }));
    expect(await screen.findByText("Không mở được: p2 đã có một bản khác của hội thoại này")).toBeInTheDocument();
  });
});
