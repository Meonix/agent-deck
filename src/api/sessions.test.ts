import { beforeEach, describe, expect, it, vi } from "vitest";

const tauri = vi.hoisted(() => {
  class FakeChannel<T> {
    static last: FakeChannel<unknown> | null = null;
    onmessage: (m: T) => void;
    constructor(onmessage?: (m: T) => void) {
      this.onmessage = onmessage ?? (() => {});
      FakeChannel.last = this as FakeChannel<unknown>;
    }
  }
  return { FakeChannel, invoke: vi.fn() };
});

vi.mock("@tauri-apps/api/core", () => ({ Channel: tauri.FakeChannel, invoke: tauri.invoke }));
const dialog = vi.hoisted(() => ({ open: vi.fn() }));
vi.mock("@tauri-apps/plugin-dialog", () => dialog);

import { tauriSessionsClient } from "./sessions";

const opened = { paneId: "p1", sessionId: "s1", started: true, name: "Sửa login", refused: null };
const send = (m: unknown) => tauri.FakeChannel.last!.onmessage(m);
const bytes = (s: string) => new TextEncoder().encode(s);
const text = (b: Uint8Array) => new TextDecoder().decode(b);

beforeEach(() => {
  tauri.invoke.mockReset();
  tauri.FakeChannel.last = null;
});

describe("tauriSessionsClient (5.1)", () => {
  it("opens with the channel created before the invoke", async () => {
    tauri.invoke.mockImplementation(async (_cmd: string, args: { output: unknown }) => {
      expect(args.output).toBe(tauri.FakeChannel.last);
      return opened;
    });
    const { pane } = await tauriSessionsClient.open("w1", "Sửa login", 120, 40);
    expect(pane).toEqual(opened);
    expect(tauri.invoke).toHaveBeenCalledWith("open_pane", {
      workspaceId: "w1",
      name: "Sửa login",
      cols: 120,
      rows: 40,
      resumeSessionId: null,
      output: tauri.FakeChannel.last,
    });
  });

  it("buffers output sent before the open resolves and before a listener exists", async () => {
    tauri.invoke.mockImplementation(async () => {
      send(bytes("he").buffer);
      send(bytes("llo"));
      return opened;
    });
    const { stream } = await tauriSessionsClient.open("w1", "Sửa login", 80, 24);
    const seen: string[] = [];
    stream.onOutput((b) => seen.push(text(b)));
    send(bytes("!").buffer);
    expect(seen).toEqual(["he", "llo", "!"]);
  });

  it("reports the exit message after the output, also when it came early", async () => {
    tauri.invoke.mockImplementation(async () => {
      send(bytes("bye").buffer);
      send({ exited: 3 });
      return opened;
    });
    const { stream } = await tauriSessionsClient.open("w1", "Sửa login", 80, 24);
    const events: string[] = [];
    stream.onOutput((b) => events.push(text(b)));
    stream.onExit((code) => events.push(`exit ${code}`));
    expect(events).toEqual(["bye", "exit 3"]);
  });

  it("queues a status sent before onStatus and delivers it, then later ones live", async () => {
    const status = { state: "Needs Approval", since: 1760000000000, reason: "Edit src/main.rs", tracked: true };
    tauri.invoke.mockImplementation(async () => {
      send({ status });
      return opened;
    });
    const { stream } = await tauriSessionsClient.open("w1", "Sửa login", 80, 24);
    const seen: unknown[] = [];
    stream.onStatus((s) => seen.push(s));
    expect(seen).toEqual([status]);
    send(JSON.stringify({ status: { ...status, state: "Running", reason: null } }));
    expect(seen).toHaveLength(2);
    expect(seen[1]).toMatchObject({ state: "Running", reason: null });
  });

  it("delivers a status queued before the exit ahead of the exit", async () => {
    tauri.invoke.mockImplementation(async () => {
      send({ status: { state: "Ended", since: 1, reason: null, tracked: true } });
      send({ exited: 0 });
      return opened;
    });
    const { stream } = await tauriSessionsClient.open("w1", "Sửa login", 80, 24);
    const events: string[] = [];
    stream.onStatus((s) => events.push(`status ${s.state}`));
    stream.onExit((code) => events.push(`exit ${code}`));
    expect(events).toEqual(["status Ended", "exit 0"]);
  });

  it("passes every state on", async () => {
    tauri.invoke.mockResolvedValue(opened);
    const { stream } = await tauriSessionsClient.open("w1", "Sửa login", 80, 24);
    const seen: string[] = [];
    stream.onStatus((s) => seen.push(s.state));
    const states = ["Ready", "Running", "Needs Approval", "Background", "Done", "Error", "Interrupted", "Ended"];
    for (const state of states) send({ status: { state, since: 1, reason: null, tracked: true } });
    expect(seen).toEqual(states);
  });

  it("ignores a status with an unknown state or wrong field types", async () => {
    tauri.invoke.mockResolvedValue(opened);
    const { stream } = await tauriSessionsClient.open("w1", "Sửa login", 80, 24);
    const seen: unknown[] = [];
    stream.onStatus((s) => seen.push(s));
    send({ status: { state: "Sleeping", since: 1, reason: null, tracked: true } });
    send({ status: { state: "Done", since: "1", reason: null, tracked: true } });
    send({ status: { state: "Done", since: 1, reason: null, tracked: "yes" } });
    send({ status: { state: "Done", since: 1, reason: 5, tracked: true } });
    expect(seen).toEqual([]);
  });

  it("delivers the exit when no status listener was registered", async () => {
    tauri.invoke.mockImplementation(async () => {
      send({ status: { state: "Ended", since: 1, reason: null, tracked: true } });
      send({ exited: 0 });
      return opened;
    });
    const { stream } = await tauriSessionsClient.open("w1", "Sửa login", 80, 24);
    const onExit = vi.fn();
    stream.onExit(onExit);
    expect(onExit).toHaveBeenCalledWith(0);
  });

  it("passes a null exit code through", async () => {
    tauri.invoke.mockResolvedValue(opened);
    const { stream } = await tauriSessionsClient.open("w1", "Sửa login", 80, 24);
    const onExit = vi.fn();
    stream.onExit(onExit);
    send({ exited: null });
    expect(onExit).toHaveBeenCalledWith(null);
  });

  it("stops delivering after dispose", async () => {
    tauri.invoke.mockResolvedValue(opened);
    const { stream } = await tauriSessionsClient.open("w1", "Sửa login", 80, 24);
    const onOutput = vi.fn();
    stream.onOutput(onOutput);
    stream.dispose();
    send(bytes("late").buffer);
    expect(onOutput).not.toHaveBeenCalled();
  });

  it("rejects with the backend reason", async () => {
    tauri.invoke.mockRejectedValue("folder_missing");
    await expect(tauriSessionsClient.open("w1", "Sửa login", 80, 24)).rejects.toBe("folder_missing");
  });

  it("reopens a pane with a stream of its own, and drops it when that fails", async () => {
    tauri.invoke.mockImplementationOnce(async () => {
      send(bytes("early").buffer);
      return opened;
    });
    const { pane, stream } = await tauriSessionsClient.reopenPane("p1", 120, 40);
    expect(pane).toEqual(opened);
    expect(tauri.invoke).toHaveBeenCalledWith("reopen_pane", { paneId: "p1", cols: 120, rows: 40, output: tauri.FakeChannel.last });
    const seen: string[] = [];
    stream.onOutput((b) => seen.push(text(b)));
    expect(seen).toEqual(["early"]);

    tauri.invoke.mockRejectedValueOnce("folder_missing");
    await expect(tauriSessionsClient.reopenPane("p1", 80, 24)).rejects.toBe("folder_missing");
  });

  it("maps the Session Book calls to their commands", async () => {
    const old = [{ workspaceId: "w1", sessionId: "s1", title: "Fix login" }];
    await tauriSessionsClient.sessionBook();
    await tauriSessionsClient.importSessions(old);
    await tauriSessionsClient.holdPane("p1");
    expect(tauri.invoke.mock.calls).toEqual([["session_book"], ["import_sessions", { panes: old }], ["hold_pane", { paneId: "p1" }]]);
  });

  it("maps write, resize and close to their commands", async () => {
    tauri.invoke.mockResolvedValue(null);
    await tauriSessionsClient.write("p1", "ls\r");
    await tauriSessionsClient.resize("p1", 100, 30);
    await tauriSessionsClient.close("p1");
    expect(tauri.invoke.mock.calls).toEqual([
      ["pane_write", { paneId: "p1", data: "ls\r" }],
      ["pane_resize", { paneId: "p1", cols: 100, rows: 30 }],
      ["close_pane", { paneId: "p1" }],
    ]);
  });

  it("maps listCommands and listFiles to their commands", async () => {
    tauri.invoke.mockResolvedValue([]);
    await tauriSessionsClient.listCommands("p1");
    await tauriSessionsClient.listFiles("p1");
    expect(tauri.invoke.mock.calls).toEqual([
      ["list_commands", { paneId: "p1" }],
      ["list_files", { paneId: "p1" }],
    ]);
  });

  it("stores pasted bytes in steps under the window's id (SRS-FR-214)", async () => {
    const saved = { path: "/s/1-0/a.png", name: "a.png", size: 3 };
    tauri.invoke.mockResolvedValue(saved);
    const data = new Uint8Array([1, 2, 3]);
    await tauriSessionsClient.beginPromptFile("u 1", "ảnh chụp.png", 3, "p1");
    await tauriSessionsClient.appendPromptFile("u 1", data);
    await expect(tauriSessionsClient.finishPromptFile("u 1")).resolves.toEqual(saved);
    await tauriSessionsClient.cancelPromptFile("u 1");
    expect(tauri.invoke.mock.calls).toEqual([
      ["begin_prompt_file", { id: "u 1", name: "ảnh chụp.png", size: 3, paneId: "p1" }],
      ["append_prompt_file", data, { headers: { "x-upload-id": "u%201" } }],
      ["finish_prompt_file", { id: "u 1" }],
      ["cancel_prompt_file", { id: "u 1" }],
    ]);
  });

  it("scans and clears Dọn bộ nhớ by group name (SRS-FR-179, SRS-FR-180)", async () => {
    tauri.invoke.mockResolvedValue([]);
    await tauriSessionsClient.cacheScan();
    await tauriSessionsClient.cacheClear(["prompt_files", "claude_tmp"]);
    expect(tauri.invoke.mock.calls).toEqual([["cache_scan"], ["cache_clear", { groups: ["prompt_files", "claude_tmp"] }]]);
  });

  it("reads the machine for the Máy này card (SRS-FR-250)", async () => {
    tauri.invoke.mockResolvedValue({ host: null, drive: null, cpu: { percent: null, tempC: null, hot: false }, memory: null, disk: null, ssdTempC: null });
    await tauriSessionsClient.machineReading();
    expect(tauri.invoke.mock.calls).toEqual([["machine_reading"]]);
  });

  it("copies a path with its progress on a channel (SRS-FR-214)", async () => {
    const seen: [number, number][] = [];
    tauri.invoke.mockImplementation(async (_cmd: string, args: { onProgress: unknown }) => {
      expect(args.onProgress).toBe(tauri.FakeChannel.last);
      send({ done: 4, total: 10 });
      return { path: "/s/1-0/a.png", name: "a.png", size: 10 };
    });
    await tauriSessionsClient.copyPromptFile("c1", "/Users/me/a.png", "p1", (done, total) => seen.push([done, total]));
    expect(tauri.invoke).toHaveBeenCalledWith("copy_prompt_file", { id: "c1", path: "/Users/me/a.png", paneId: "p1", onProgress: tauri.FakeChannel.last });
    expect(seen).toEqual([[4, 10]]);
  });

  it("picks files through the system dialog, none when it is closed (SRS-FR-161)", async () => {
    dialog.open.mockResolvedValueOnce(["/a.txt", "/b.png"]).mockResolvedValueOnce(null);
    await expect(tauriSessionsClient.pickFiles()).resolves.toEqual(["/a.txt", "/b.png"]);
    await expect(tauriSessionsClient.pickFiles()).resolves.toEqual([]);
    expect(dialog.open).toHaveBeenCalledWith({ multiple: true, directory: false });
  });

  it("maps the settings and Claude Code version calls to their commands", async () => {
    tauri.invoke.mockResolvedValue(undefined);
    await tauriSessionsClient.getSettings();
    await tauriSessionsClient.setPermissionMode("acceptEdits");
    await tauriSessionsClient.setCodeMode(false);
    await tauriSessionsClient.claudeVersionInfo();
    expect(tauri.invoke.mock.calls).toEqual([
      ["get_settings"],
      ["set_permission_mode", { mode: "acceptEdits" }],
      ["set_code_mode", { on: false }],
      ["claude_version_info"],
    ]);
  });
});

describe("session messages (SRS-FR-084)", () => {
  it("queues a session move sent before onSession, then delivers later ones live", async () => {
    tauri.invoke.mockImplementation(async () => {
      send(JSON.stringify({ session: "s2" }));
      return opened;
    });
    const { stream } = await tauriSessionsClient.open("w1", "Sửa login", 80, 24);
    const seen: string[] = [];
    stream.onSession((id) => seen.push(id));
    expect(seen).toEqual(["s2"]);
    send({ session: "s3" });
    send({ session: 7 });
    expect(seen).toEqual(["s2", "s3"]);
  });
});

describe("input messages (SRS-FR-203)", () => {
  it("queues the readiness sent before onInput, then delivers later ones live", async () => {
    tauri.invoke.mockImplementation(async () => {
      send(JSON.stringify({ input: { ready: true } }));
      return opened;
    });
    const { stream } = await tauriSessionsClient.open("w1", "Sửa login", 80, 24);
    const seen: unknown[] = [];
    stream.onInput((r) => seen.push(r));
    send({ input: { ready: false, reason: "running", sideCommands: true } });
    send({ input: { ready: false, reason: "approval", sideCommands: false } });
    send({ input: { ready: false, reason: "later", sideCommands: false } });
    send({ input: { ready: "yes" } });
    expect(seen).toEqual([{ ready: true }, { ready: false, reason: "running", sideCommands: true }, { ready: false, reason: "approval" }]);
  });

  it("maps sendPrompt and interrupt to their commands and passes the refusal on", async () => {
    tauri.invoke.mockResolvedValueOnce(null).mockResolvedValueOnce("hi").mockRejectedValueOnce("too_long");
    await tauriSessionsClient.sendPrompt("p1", "hi");
    expect(await tauriSessionsClient.interrupt("p1")).toBe("hi");
    await expect(tauriSessionsClient.sendPrompt("p1", "x")).rejects.toBe("too_long");
    expect(tauri.invoke.mock.calls).toEqual([
      ["pane_send_prompt", { paneId: "p1", text: "hi" }],
      ["pane_interrupt", { paneId: "p1" }],
      ["pane_send_prompt", { paneId: "p1", text: "x" }],
    ]);
  });

  it("has no turnStopped: the backend ends a stopped turn itself", () => {
    expect("turnStopped" in tauriSessionsClient).toBe(false);
  });
});

describe("no goal API (CR-015)", () => {
  it("has no setGoal and no onGoal", async () => {
    expect("setGoal" in tauriSessionsClient).toBe(false);
    tauri.invoke.mockResolvedValue(opened);
    const { stream } = await tauriSessionsClient.open("w1", "Sửa login", 80, 24);
    expect("onGoal" in stream).toBe(false);
  });

  it("passes a goal message to no callback", async () => {
    tauri.invoke.mockResolvedValue(opened);
    const { stream } = await tauriSessionsClient.open("w1", "Sửa login", 80, 24);
    const seen = vi.fn();
    stream.onOutput(seen);
    stream.onExit(seen);
    stream.onStatus(seen);
    stream.onSession(seen);
    send({ goal: "Fix resume" });
    send(JSON.stringify({ goal: null }));
    expect(seen).not.toHaveBeenCalled();
  });
});

describe("no progress API (CR-015)", () => {
  it("has no progress commands and no onProgress", async () => {
    expect("setProgressTracking" in tauriSessionsClient).toBe(false);
    expect("setProgressCollapsed" in tauriSessionsClient).toBe(false);
    tauri.invoke.mockResolvedValue(opened);
    const { stream } = await tauriSessionsClient.open("w1", "Sửa login", 80, 24);
    expect("onProgress" in stream).toBe(false);
  });

  it("passes a progress message to no callback", async () => {
    tauri.invoke.mockResolvedValue(opened);
    const { stream } = await tauriSessionsClient.open("w1", "Sửa login", 80, 24);
    const seen = vi.fn();
    stream.onOutput(seen);
    stream.onExit(seen);
    stream.onStatus(seen);
    stream.onSession(seen);
    send({ progress: { tracking: "on", checkpoints: [], collapsed: false, updating: false, failed: false } });
    expect(seen).not.toHaveBeenCalled();
  });
});

describe("no status latency recording (CR-015)", () => {
  it("has no recordStatusShown", () => {
    expect("recordStatusShown" in tauriSessionsClient).toBe(false);
  });

  it("parses a status without reportedAt, even when the message carries one", async () => {
    tauri.invoke.mockResolvedValue(opened);
    const { stream } = await tauriSessionsClient.open("w1", "Sửa login", 80, 24);
    const seen: object[] = [];
    stream.onStatus((s) => seen.push(s));
    send({ status: { state: "Running", since: 5, reason: null, tracked: true, reportedAt: 5 } });
    expect(seen).toEqual([{ state: "Running", since: 5, reason: null, tracked: true }]);
  });
});

describe("chat and activity messages (5.1)", () => {
  const items = [{ kind: "prompt", key: "k1", text: "hi" }];
  const activity = {
    tool: "Bash",
    arg: "npm test",
    toolStartedAt: 1760000000000,
    toolsMore: 2,
    context: 42,
    shells: 1,
    subagents: 2,
    agents: [
      { id: "a1", type: "Explore", description: "Tìm chỗ gọi login", startedAt: 1760000000000 },
      { id: "a2", type: "subagent", description: null, startedAt: null },
    ],
    monitors: 0,
    workflows: 0,
  };

  it("queues chat and activity sent before a listener exists, then delivers later ones live", async () => {
    tauri.invoke.mockImplementation(async () => {
      send({ chat: { reset: true, items } });
      send(JSON.stringify({ activity }));
      return opened;
    });
    const { stream } = await tauriSessionsClient.open("w1", "Sửa login", 80, 24);
    const chats: unknown[] = [];
    const acts: unknown[] = [];
    stream.onChat((c) => chats.push(c));
    stream.onActivity((a) => acts.push(a));
    expect(chats).toEqual([{ reset: true, items }]);
    expect(acts).toEqual([activity]);
    send({ chat: { items } });
    send({ chat: { unreadable: true } });
    send({ activity: { ...activity, tool: null } });
    expect(chats).toEqual([{ reset: true, items }, { items }, { unreadable: true }]);
    expect(acts).toHaveLength(2);
  });

  it("does not disturb output, status, session and exit delivery", async () => {
    tauri.invoke.mockResolvedValue(opened);
    const { stream } = await tauriSessionsClient.open("w1", "Sửa login", 80, 24);
    const events: string[] = [];
    stream.onOutput((b) => events.push(`out ${text(b)}`));
    stream.onStatus((s) => events.push(`status ${s.state}`));
    stream.onSession((id) => events.push(`session ${id}`));
    stream.onExit((c) => events.push(`exit ${c}`));
    stream.onChat(() => events.push("chat"));
    stream.onActivity(() => events.push("activity"));
    send(bytes("a"));
    send({ chat: { items } });
    send({ status: { state: "Done", since: 1, reason: null, tracked: true } });
    send({ activity });
    send({ session: "s2" });
    send({ exited: 0 });
    expect(events).toEqual(["out a", "chat", "status Done", "activity", "session s2", "exit 0"]);
  });

  it("ignores a chat or activity message of the wrong shape", async () => {
    tauri.invoke.mockResolvedValue(opened);
    const { stream } = await tauriSessionsClient.open("w1", "Sửa login", 80, 24);
    const seen = vi.fn();
    stream.onChat(seen);
    stream.onActivity(seen);
    send({ chat: "x" });
    send({ chat: null });
    send({ activity: { ...activity, tool: 1 } });
    send({ activity: { ...activity, shells: "0" } });
    send({ activity: { tool: null, arg: null, context: null, shells: 0, subagents: 0 } });
    send({ activity: { ...activity, workflows: "1" } });
    send({ activity: { ...activity, toolStartedAt: "1" } });
    send({ activity: { ...activity, toolsMore: null } });
    send({ activity: { ...activity, agents: null } });
    send({ activity: { ...activity, agents: [{ id: "a1", type: "Explore", description: 3, startedAt: null }] } });
    send({ activity: { ...activity, agents: [{ id: "a1", type: null, description: null, startedAt: null }] } });
    send({ activity: { ...activity, agents: [{ id: "a1", type: "Explore", description: null, startedAt: "now" }] } });
    send({ activity: { tool: null, arg: null, context: null, shells: 0, subagents: 0, monitors: 0, workflows: 0 } });
    expect(seen).not.toHaveBeenCalled();
  });
});

describe("chatImage (SRS-FR-222)", () => {
  beforeEach(() => {
    tauri.invoke.mockReset();
  });

  it("asks chat_image for one image of a call's result and gives its data URL", async () => {
    tauri.invoke.mockResolvedValueOnce("data:image/png;base64,AAAA");
    await expect(tauriSessionsClient.chatImage("p1", "toolu_1", 0)).resolves.toEqual({ ok: true, url: "data:image/png;base64,AAAA" });
    expect(tauri.invoke).toHaveBeenCalledWith("chat_image", { paneId: "p1", toolUseId: "toolu_1", index: 0 });
  });

  it("names too_large and not_found, and anything else as failed", async () => {
    tauri.invoke.mockRejectedValueOnce("too_large").mockRejectedValueOnce("not_found").mockRejectedValueOnce("io error: denied");
    await expect(tauriSessionsClient.chatImage("p1", "t", 1)).resolves.toEqual({ ok: false, reason: "too_large" });
    await expect(tauriSessionsClient.chatImage("p1", "t", 1)).resolves.toEqual({ ok: false, reason: "not_found" });
    await expect(tauriSessionsClient.chatImage("p1", "t", 1)).resolves.toEqual({ ok: false, reason: "failed" });
  });
});

describe("request messages (SRS-FR-163, SRS-FR-165)", () => {
  const permission = { n: 3, kind: "permission", tool: "Bash", detail: "rm -rf dist" };
  const question = {
    n: 4,
    kind: "question",
    tool: "AskUserQuestion",
    detail: null,
    questions: [
      { question: "Dùng thư viện nào?", header: "Lib", multiSelect: false, options: [{ label: "zod", description: "schema" }] },
    ],
  };
  const plan = { n: 5, kind: "plan", tool: "ExitPlanMode", detail: null, plan: "# Plan\n1. a" };

  it("queues the waiting request sent before a listener exists, then delivers later ones and null live", async () => {
    tauri.invoke.mockImplementation(async () => {
      send(JSON.stringify({ request: permission }));
      return opened;
    });
    const { stream } = await tauriSessionsClient.open("w1", "Sửa login", 80, 24);
    const seen: unknown[] = [];
    stream.onRequest((r) => seen.push(r));
    expect(seen).toEqual([permission]);
    send({ request: question });
    send({ request: plan });
    send({ request: null });
    expect(seen).toEqual([permission, question, plan, null]);
  });

  it("ignores a request of the wrong shape", async () => {
    tauri.invoke.mockResolvedValue(opened);
    const { stream } = await tauriSessionsClient.open("w1", "Sửa login", 80, 24);
    const seen = vi.fn();
    stream.onRequest(seen);
    send({ request: "x" });
    send({ request: { ...permission, n: "3" } });
    send({ request: { ...permission, n: 0 } });
    send({ request: { ...permission, n: 1.5 } });
    send({ request: { ...permission, kind: "trust" } });
    send({ request: { ...permission, tool: null } });
    send({ request: { ...permission, detail: 1 } });
    send({ request: { ...question, questions: undefined } });
    send({ request: { ...question, questions: [] } });
    send({ request: { ...question, questions: [{ ...question.questions[0], multiSelect: "no" }] } });
    send({ request: { ...question, questions: [{ ...question.questions[0], header: null }] } });
    send({ request: { ...question, questions: [{ ...question.questions[0], options: [{ label: "zod" }] }] } });
    send({ request: { ...plan, plan: null } });
    expect(seen).not.toHaveBeenCalled();
  });

  it("stops delivering once disposed", async () => {
    tauri.invoke.mockResolvedValue(opened);
    const { stream } = await tauriSessionsClient.open("w1", "Sửa login", 80, 24);
    const seen = vi.fn();
    stream.onRequest(seen);
    stream.dispose();
    send({ request: permission });
    expect(seen).not.toHaveBeenCalled();
  });
});

describe("answerRequest (SRS-FR-164, SRS-FR-165)", () => {
  it("answers request n of the pane", async () => {
    tauri.invoke.mockResolvedValue(null);
    await expect(tauriSessionsClient.answerRequest("p1", 3, { decision: "allow" })).resolves.toBe("ok");
    expect(tauri.invoke).toHaveBeenCalledWith("answer_request", { paneId: "p1", n: 3, answer: { decision: "allow" } });
  });

  it("keeps the backend's three refusals and calls anything else failed", async () => {
    for (const code of ["request_changed", "bad_answer", "not_found"]) {
      tauri.invoke.mockRejectedValueOnce(code);
      await expect(tauriSessionsClient.answerRequest("p1", 3, { decision: "deny" })).resolves.toBe(code);
    }
    tauri.invoke.mockRejectedValueOnce("io: broken pipe");
    await expect(tauriSessionsClient.answerRequest("p1", 3, { skip: true })).resolves.toBe("failed");
    tauri.invoke.mockRejectedValueOnce(new Error("x"));
    await expect(tauriSessionsClient.answerRequest("p1", 3, { plan: "auto" })).resolves.toBe("failed");
  });
});

describe("panel messages (SRS-FR-221)", () => {
  const model = { text: "Select model\n❯ 1. Default\n  2. Opus\nEnter to confirm · Esc to exit", keys: ["up", "down", "enter", "close"] };
  const btw = { text: "/btw 2+2\n  Four\nEsc to close", keys: ["close"] };

  it("queues the panel sent before a listener exists, then delivers later ones and null live", async () => {
    tauri.invoke.mockImplementation(async () => {
      send(JSON.stringify({ panel: model }));
      return opened;
    });
    const { stream } = await tauriSessionsClient.open("w1", "Sửa login", 80, 24);
    const seen: unknown[] = [];
    stream.onPanel((p) => seen.push(p));
    expect(seen).toEqual([model]);
    send({ panel: btw });
    send({ panel: null });
    expect(seen).toEqual([model, btw, null]);
  });

  it("ignores a panel of the wrong shape", async () => {
    tauri.invoke.mockResolvedValue(opened);
    const { stream } = await tauriSessionsClient.open("w1", "Sửa login", 80, 24);
    const seen = vi.fn();
    stream.onPanel(seen);
    send({ panel: "x" });
    send({ panel: { ...model, text: 1 } });
    send({ panel: { ...model, keys: "close" } });
    send({ panel: { ...model, keys: ["close", "tab"] } });
    expect(seen).not.toHaveBeenCalled();
  });

  it("stops delivering once disposed", async () => {
    tauri.invoke.mockResolvedValue(opened);
    const { stream } = await tauriSessionsClient.open("w1", "Sửa login", 80, 24);
    const seen = vi.fn();
    stream.onPanel(seen);
    stream.dispose();
    send({ panel: model });
    expect(seen).not.toHaveBeenCalled();
  });
});

describe("onSuggestion (SRS-FR-210)", () => {
  it("queues the suggestion sent before a listener exists, then delivers later ones and null", async () => {
    tauri.invoke.mockImplementation(async () => {
      send(JSON.stringify({ suggestion: "run the tests" }));
      return opened;
    });
    const { stream } = await tauriSessionsClient.open("w1", "Sửa login", 80, 24);
    const seen: unknown[] = [];
    stream.onSuggestion((s) => seen.push(s));
    send({ suggestion: null });
    send({ suggestion: 3 });
    expect(seen).toEqual(["run the tests", null]);
  });
});

describe("pressPanel (SRS-FR-221)", () => {
  it("sends the panel text seen with every key", async () => {
    tauri.invoke.mockResolvedValue(null);
    await expect(tauriSessionsClient.pressPanel("p1", "enter", "Select model")).resolves.toBe("taken");
    await tauriSessionsClient.pressPanel("p1", "space", "Select model");
    await tauriSessionsClient.pressPanel("p1", "down", "Select model");
    await tauriSessionsClient.pressPanel("p1", "close", "Select model");
    expect(tauri.invoke.mock.calls).toEqual([
      ["press_panel", { paneId: "p1", key: "enter", seen: "Select model" }],
      ["press_panel", { paneId: "p1", key: "space", seen: "Select model" }],
      ["press_panel", { paneId: "p1", key: "down", seen: "Select model" }],
      ["press_panel", { paneId: "p1", key: "close", seen: "Select model" }],
    ]);
  });

  it("reads no_panel as gone, panel_changed as changed, and anything else as failed", async () => {
    tauri.invoke.mockRejectedValueOnce("no_panel").mockRejectedValueOnce("panel_changed");
    await expect(tauriSessionsClient.pressPanel("p1", "close", "x")).resolves.toBe("gone");
    await expect(tauriSessionsClient.pressPanel("p1", "enter", "x")).resolves.toBe("changed");
    for (const code of ["failed", "not_found", "bad_key", new Error("x")]) {
      tauri.invoke.mockRejectedValueOnce(code);
      await expect(tauriSessionsClient.pressPanel("p1", "up", "x")).resolves.toBe("failed");
    }
  });
});
