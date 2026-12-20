import { describe, expect, it } from "vitest";
import { canSend } from "./inputReady";

describe("canSend (SRS-FR-154, SRS-FR-155, SRS-FR-188)", () => {
  const running = (sideCommands: boolean) => ({ ready: false, reason: "running", sideCommands }) as const;

  it("sends any text when ready", () => {
    expect(canSend({ ready: true }, "chạy lại test")).toBe(true);
  });

  it.each(["/btw 2+2 bằng mấy", "/usage", " /usage ", "/btw  hỏi\nthêm"])("sends %j while a turn runs on an empty box", (text) => {
    expect(canSend(running(true), text)).toBe(true);
  });

  it.each(["/btw", "/btw   ", "/btwx 2", "/usagex", "/usage now", "/compact", "chạy lại test"])("keeps %j while a turn runs", (text) => {
    expect(canSend(running(true), text)).toBe(false);
  });

  it("keeps a side command when the box is not empty, or on any other lock", () => {
    expect(canSend(running(false), "/usage")).toBe(false);
    expect(canSend({ ready: false, reason: "approval" }, "/usage")).toBe(false);
    expect(canSend({ ready: false, reason: "ended" }, "/usage")).toBe(false);
  });
});
