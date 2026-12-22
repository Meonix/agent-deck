import { describe, expect, it } from "vitest";
import { type Activity, activityParts, applyChat, initialChat, type ChatItem } from "./chatState";

const prompt = (key: string, text = key): ChatItem => ({ kind: "prompt", key, text });
const tool = (key: string, id: string): ChatItem => ({ kind: "tool", key, id, name: "Bash", arg: "ls" });
const result = (key: string, toolId: string, isError = false, images = 0): ChatItem => ({ kind: "result", key, toolId, text: "out", isError, images });

describe("applyChat (5.2)", () => {
  it("starts loading with nothing", () => {
    expect(initialChat).toEqual({ loading: true, unreadable: false, items: [], held: {} });
  });

  it("a reset ends loading and replaces all items", () => {
    const a = applyChat(initialChat, { reset: true, items: [prompt("a")] });
    expect(a.loading).toBe(false);
    const b = applyChat(a, { reset: true, items: [prompt("b")] });
    expect(b.items.map((i) => i.key)).toEqual(["b"]);
  });

  it("a reset clears unreadable", () => {
    const u = applyChat(initialChat, { unreadable: true });
    expect(applyChat(u, { reset: true, items: [] }).unreadable).toBe(false);
  });

  it("appends keep order", () => {
    const a = applyChat(initialChat, { reset: true, items: [prompt("a")] });
    const b = applyChat(a, { items: [prompt("b"), { kind: "reply", key: "c", text: "c" }] });
    expect(b.items.map((i) => i.key)).toEqual(["a", "b", "c"]);
  });

  it("keeps a tool's detail on its entry", () => {
    const detail = { question: { text: "zod hay yup?", multiSelect: false, count: 1, options: ["zod", "yup"] } };
    const item: ChatItem = { kind: "tool", key: "t", id: "id1", name: "AskUserQuestion", arg: null, detail };
    const s = applyChat(initialChat, { reset: true, items: [item] });
    expect(s.items[0]).toMatchObject({ kind: "tool", detail });
  });

  it("attaches a result to its tool", () => {
    const s = applyChat(initialChat, { reset: true, items: [tool("t", "id1"), result("r", "id1", true)] });
    expect(s.items).toEqual([{ kind: "tool", key: "t", id: "id1", name: "Bash", arg: "ls", result: { text: "out", isError: true, images: 0 } }]);
  });

  it("attaches a result that came before its tool", () => {
    const a = applyChat(initialChat, { reset: true, items: [result("r", "id1")] });
    expect(a.items).toEqual([]);
    const b = applyChat(a, { items: [tool("t", "id1")] });
    expect(b.items[0]).toMatchObject({ kind: "tool", result: { text: "out", isError: false } });
  });

  it("keeps an orphan result through unreadable", () => {
    const a = applyChat(initialChat, { reset: true, items: [result("r", "id1")] });
    const b = applyChat(a, { unreadable: true });
    const c = applyChat(b, { items: [tool("t", "id1")] });
    expect(c.items[0]).toMatchObject({ result: { text: "out" } });
  });

  it("a reset clears an orphan result", () => {
    const a = applyChat(initialChat, { items: [result("r", "id1")] });
    const b = applyChat(a, { reset: true, items: [] });
    expect(applyChat(b, { items: [tool("t", "id1")] }).items[0]).toMatchObject({ result: null });
  });

  it("holds an orphan across several appends", () => {
    let s = applyChat(initialChat, { items: [result("r", "id1")] });
    s = applyChat(s, { items: [prompt("a")] });
    s = applyChat(s, { items: [prompt("b")] });
    s = applyChat(s, { items: [tool("t", "id1")] });
    expect(s.items[2]).toMatchObject({ kind: "tool", result: { text: "out" } });
    expect(s.held).toEqual({});
  });

  it("a tool without a result has result null", () => {
    expect(applyChat(initialChat, { items: [tool("t", "id1")] }).items[0]).toMatchObject({ result: null });
  });

  it("drops duplicate keys", () => {
    const a = applyChat(initialChat, { items: [prompt("a"), prompt("a", "again")] });
    const b = applyChat(a, { items: [prompt("a", "third")] });
    expect(b.items).toHaveLength(1);
    expect(b.items[0]).toMatchObject({ text: "a" });
  });

  it("keeps the time of prompts, replies and tools (SRS-FR-218)", () => {
    const time = "2026-11-01T10:00:00.000Z";
    const s = applyChat(initialChat, {
      items: [
        { kind: "prompt", key: "p", text: "x", time },
        { kind: "reply", key: "r", text: "y", time },
        { kind: "tool", key: "t", id: "id1", name: "Bash", arg: "ls", time },
      ],
    });
    expect(s.items.map((i) => "time" in i && i.time)).toEqual([time, time, time]);
  });

  it("keeps thinking and turn ends in order (SRS-FR-149, SRS-FR-217)", () => {
    const s = applyChat(initialChat, {
      items: [prompt("p"), { kind: "thinking", key: "th", durationMs: 2400 }, { kind: "thinking", key: "th2" }, { kind: "turnEnd", key: "e", durationMs: 130000 }],
    });
    expect(s.items.slice(1)).toEqual([
      { kind: "thinking", key: "th", durationMs: 2400 },
      { kind: "thinking", key: "th2" },
      { kind: "turnEnd", key: "e", durationMs: 130000 },
    ]);
  });

  it("puts a result's image count on its tool, also when the result came first (SRS-FR-222)", () => {
    const a = applyChat(initialChat, { items: [tool("t", "id1"), result("r", "id1", false, 2)] });
    expect(a.items[0]).toMatchObject({ result: { text: "out", isError: false, images: 2 } });
    const b = applyChat(applyChat(initialChat, { items: [result("r", "id2", false, 1)] }), { items: [tool("t2", "id2")] });
    expect(b.items[0]).toMatchObject({ result: { images: 1 } });
  });

  it("unreadable sets the flag and ends loading", () => {
    expect(applyChat(initialChat, { unreadable: true })).toMatchObject({ loading: false, unreadable: true });
  });

  it("does not mutate its input", () => {
    const a = applyChat(initialChat, { items: [tool("t", "id1")] });
    const frozen = JSON.stringify(a);
    applyChat(a, { items: [result("r", "id1")] });
    expect(JSON.stringify(a)).toBe(frozen);
    expect(JSON.stringify(initialChat)).toBe('{"loading":true,"unreadable":false,"items":[],"held":{}}');
  });
});

describe("activityParts (SRS-FR-152, SRS-FR-189)", () => {
  const base: Activity = {
    tool: null, arg: null, toolStartedAt: null, toolsMore: 0, context: null,
    shells: 0, subagents: 0, agents: [], monitors: 0, workflows: 0,
  };

  it("lists shells, monitors and workflows while Running, never the context", () => {
    const a = { ...base, tool: "Bash", arg: "npm test", toolStartedAt: 1, toolsMore: 2, context: 42, shells: 1, subagents: 2, monitors: 1, workflows: 1 };
    expect(activityParts(a, false)).toEqual(["1 shell", "1 monitor", "1 workflow"]);
  });

  it("adds the subagent count after the shells only in Background", () => {
    expect(activityParts({ ...base, context: 42, shells: 1, subagents: 2, workflows: 3 }, true)).toEqual(["1 shell", "2 subagent", "3 workflow"]);
  });

  it("leaves out zero counts", () => {
    expect(activityParts({ ...base, tool: "Read" }, false)).toEqual([]);
    expect(activityParts(base, true)).toEqual([]);
  });
});
