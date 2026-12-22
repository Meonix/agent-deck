import { describe, expect, it } from "vitest";
import type { ChatEntry } from "./chatState";
import { buildTurns, contextTone, failedCount, foldable, formatElapsed, groupSentence, thinkingLabel, toolLine, type Block, type Call } from "./chatTurns";

const T0 = "2026-11-01T10:00:00.000Z";
const at = (seconds: number) => new Date(Date.parse(T0) + seconds * 1000).toISOString();

const prompt = (key: string, text = key, time?: string): ChatEntry => ({ kind: "prompt", key, text, ...(time ? { time } : {}) });
const reply = (key: string, text = key, time?: string): ChatEntry => ({ kind: "reply", key, text, ...(time ? { time } : {}) });
const thinking = (key: string, durationMs?: number): ChatEntry => ({ kind: "thinking", key, ...(durationMs === undefined ? {} : { durationMs }) });
const call = (id: string, name = "Bash", arg: string | null = id, isError?: boolean): Call => ({
  kind: "tool",
  key: `k-${id}`,
  id,
  name,
  arg,
  result: isError === undefined ? null : { text: "out", isError, images: 0 },
});
const end = (key: string, durationMs = 1000): ChatEntry => ({ kind: "turnEnd", key, durationMs });

const shape = (blocks: Block[]) => blocks.map((b) => (b.kind === "text" ? b.reply.text : b.steps.map((s) => (s.kind === "tool" ? s.id : "thinking"))));

describe("buildTurns (SRS-FR-216, SRS-FR-217)", () => {
  it("splits a finished turn into its steps and its answer", () => {
    const [turn, ...rest] = buildTurns([prompt("u", "gộp đi"), reply("a", "Commit trước"), call("c1"), reply("b", "Đã merge."), end("e", 125000)]);
    expect(rest).toEqual([]);
    expect(turn.prompt?.key).toBe("u");
    expect(turn.finished).toBe(true);
    expect(turn.durationMs).toBe(125000);
    expect(shape(turn.before)).toEqual(["Commit trước", ["c1"]]);
    expect(shape(turn.answer)).toEqual(["Đã merge."]);
  });

  it("puts calls and thinking between two texts in one steps block, skipping blank texts", () => {
    const [turn] = buildTurns([call("c1"), thinking("th"), reply("blank", "  "), call("c2"), call("c3"), reply("x", "xong"), call("c4")]);
    expect(shape(turn.blocks)).toEqual([["c1", "thinking", "c2", "c3"], "xong", ["c4"]]);
  });

  it("starts a turn with no prompt for output before any prompt", () => {
    const [turn] = buildTurns([reply("a", "chào")]);
    expect(turn.prompt).toBeNull();
    expect(turn.key).toBe("turn:a");
  });

  it("does not finish the newest turn without a turn end", () => {
    const [turn] = buildTurns([prompt("u"), call("c1"), reply("a", "đang")]);
    expect(turn.finished).toBe(false);
  });

  it("finishes a turn at the next prompt", () => {
    const turns = buildTurns([prompt("u1"), call("c1"), reply("a", "xong"), prompt("u2")]);
    expect(turns.map((t) => [t.prompt?.key, t.finished])).toEqual([["u1", true], ["u2", false]]);
  });

  it("has no answer when the turn stops at a call", () => {
    const [turn] = buildTurns([prompt("u1"), reply("a", "Để tôi xem"), call("c1"), prompt("u2")]);
    expect(turn.answer).toEqual([]);
  });

  it("starts a turn with no prompt after a turn end", () => {
    const turns = buildTurns([prompt("u"), call("c1"), reply("a", "một"), end("e1"), call("c2"), reply("b", "hai"), end("e2")]);
    expect(turns.map((t) => [t.prompt?.key, shape(t.answer), t.finished])).toEqual([["u", ["một"], true], [undefined, ["hai"], true]]);
  });

  it("makes no turn of a lone turn end or of a blank prompt", () => {
    expect(buildTurns([end("e"), prompt("u", " ")])).toEqual([]);
  });

  it("keeps the key of a steps block while it grows", () => {
    const key = (...entries: ChatEntry[]) => buildTurns(entries)[0].blocks[0].key;
    expect(key(call("c1"), call("c2"))).toBe(key(call("c1")));
  });

  it("takes the recorded duration, else prompt to last answer time, else null", () => {
    const timed = [prompt("u", "x", at(0)), call("c1"), reply("a", "một", at(30)), reply("b", "hai", at(130))];
    expect(buildTurns([...timed, end("e", 5000)])[0].durationMs).toBe(5000);
    expect(buildTurns([...timed, prompt("u2")])[0].durationMs).toBe(130000);
    expect(buildTurns([prompt("u"), call("c1"), reply("a", "một", at(30)), prompt("u2")])[0].durationMs).toBeNull();
    expect(buildTurns([prompt("u", "x", at(0)), call("c1"), prompt("u2")])[0].durationMs).toBeNull();
  });

  it("folds only a finished turn with calls and an answer", () => {
    const fold = (...entries: ChatEntry[]) => foldable(buildTurns(entries)[0]);
    expect(fold(prompt("u"), call("c1"), reply("a"), end("e"))).toBe(true);
    expect(fold(prompt("u"), call("c1"), reply("a"))).toBe(false);
    expect(fold(prompt("u"), reply("a"), end("e"))).toBe(false);
    expect(fold(prompt("u"), thinking("t", 2000), reply("a"), end("e"))).toBe(false);
    expect(fold(prompt("u"), reply("a"), call("c1"), end("e"))).toBe(false);
  });

  it("does not fold a finished turn whose time is not known", () => {
    const [turn] = buildTurns([prompt("u"), call("c1"), reply("a"), prompt("v")]);
    expect(turn.finished).toBe(true);
    expect(turn.durationMs).toBeNull();
    expect(foldable(turn)).toBe(false);
  });
});

describe("groupSentence (SRS-FR-216)", () => {
  it("counts by kind in order of first use and each file once", () => {
    const calls = [call("1", "Bash", "a"), call("2", "Bash", "b"), call("3", "Read", "a.ts"), call("4", "Bash", "c"), call("5", "Read", "b.ts"), call("6", "Read", "a.ts")];
    expect(groupSentence(calls)).toBe("Chạy 3 lệnh, đọc 2 file");
  });

  it("names every kind", () => {
    const calls = [
      call("1", "Edit", "a"),
      call("2", "Write", "b"),
      call("3", "MultiEdit", "a"),
      call("4", "NotebookEdit", "n.ipynb"),
      call("5", "Grep", null),
      call("6", "Glob", null),
      call("7", "WebSearch", null),
      call("8", "WebFetch", null),
      call("9", "Task", null),
      call("10", "Agent", null),
      call("11", "mcp__x__y", null),
    ];
    expect(groupSentence(calls)).toBe("Sửa 3 file, tìm 2 lần, tra web 2 lần, gọi 2 agent, dùng 1 công cụ");
  });

  it("counts a file call without an argument by its call", () => {
    expect(groupSentence([call("1", "Read", null), call("2", "Read", null)])).toBe("Đọc 2 file");
  });

  it("calls an unknown tool a công cụ", () => {
    expect(groupSentence([call("1", "Skill"), call("2", "Skill")])).toBe("Dùng 2 công cụ");
  });

  it("counts the failed calls", () => {
    expect(failedCount([call("1", "Bash", "a", true), call("2", "Bash", "b", false), call("3")])).toBe(1);
  });

  it("writes a single call's own line", () => {
    expect(toolLine(call("1", "Read", "src/login.ts"))).toBe("Read src/login.ts");
    expect(toolLine(call("2", "Grep", null))).toBe("Grep");
  });
});

describe("formatElapsed (SRS-FR-217)", () => {
  it("reads seconds under a minute and minutes with seconds from a minute on", () => {
    expect(formatElapsed(45000)).toBe("45s");
    expect(formatElapsed(45999)).toBe("45s");
    expect(formatElapsed(60000)).toBe("1m 0s");
    expect(formatElapsed(65000)).toBe("1m 5s");
    expect(formatElapsed(130000)).toBe("2m 10s");
  });
});

describe("contextTone (SRS-FR-220)", () => {
  it("is ok under 50, warn from 50 and full from 80", () => {
    expect([0, 42, 49, 50, 79, 80, 85, 100].map(contextTone)).toEqual(["ok", "ok", "ok", "warn", "warn", "full", "full", "full"]);
  });
});

describe("thinkingLabel (SRS-FR-149)", () => {
  it("says how long, rounded and at least one second, or nothing more without a duration", () => {
    expect(thinkingLabel(2400)).toBe("Đã nghĩ 2 giây");
    expect(thinkingLabel(2600)).toBe("Đã nghĩ 3 giây");
    expect(thinkingLabel(200)).toBe("Đã nghĩ 1 giây");
    expect(thinkingLabel(undefined)).toBe("Đã nghĩ");
  });
});
