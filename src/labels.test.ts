import { describe, expect, it } from "vitest";
import { labels } from "./labels";

describe("labels.reason", () => {
  it("translates the reasons the app itself makes up", () => {
    expect(labels.reason("Waiting for you")).toBe("Đang chờ bạn");
    expect(labels.reason("Question")).toBe("Câu hỏi");
    expect(labels.reason("Plan")).toBe("Kế hoạch");
    expect(labels.reason("unknown")).toBe("không rõ");
  });

  it("keeps tool names, paths and Claude Code's own text as they are", () => {
    expect(labels.reason("Edit src/main.rs")).toBe("Edit src/main.rs");
    expect(labels.reason("Bash npm install")).toBe("Bash npm install");
    expect(labels.reason("rate_limit")).toBe("rate_limit");
  });
});

describe("labels.state (SRS-FR-032)", () => {
  it("names the eight states", () => {
    expect(labels.state).toEqual({
      Running: "Đang chạy",
      Background: "Chạy nền",
      "Needs Approval": "Cần duyệt",
      Error: "Lỗi",
      Done: "Xong lượt",
      Ready: "Sẵn sàng",
      Interrupted: "Bị ngắt",
      Ended: "Đã kết thúc",
    });
  });
});

describe("Folder Tree labels (CR-016)", () => {
  it("names the tree groups, the Folder Menu and the chevron in Vietnamese", () => {
    expect(labels.otherFolders(2)).toBe("Folder khác (2)");
    expect(labels.stashedCount(1)).toBe("Để dành (1)");
    expect(labels.copyPath).toBe("Chép đường dẫn");
    expect(labels.showMore(8)).toBe("Xem thêm 8 phiên");
    expect(labels.closeSession("Sửa login")).toBe("Đóng phiên Sửa login");
    expect(labels.copyPathFailed).toBe("Không chép được đường dẫn");
    expect(labels.removeFolder).toBe("Bỏ folder");
    expect(labels.addFolder).toBe("Thêm folder");
    expect(labels.folderMenu("mokairo")).toBe("Tuỳ chọn folder mokairo");
    expect(labels.collapse("mokairo")).toBe("Thu gọn mokairo");
    expect(labels.expand("mokairo")).toBe("Mở mokairo");
    expect(labels.folderCount(2, "Error")).toBe("2 phiên lỗi");
    expect(labels.folderCount(2, "Needs Approval")).toBe("2 phiên cần duyệt");
    expect(labels.folderCount(3, "grey")).toBe("3 phiên đang mở");
  });
});

describe("Session Chooser labels (CR-016)", () => {
  it("names the chooser parts and the + and trash icons in Vietnamese", () => {
    expect(labels.oldSessions).toBe("Mở lại phiên cũ");
    expect(labels.openChooser("agent-deck")).toBe("Mở phiên của agent-deck");
    expect(labels.deleteSession("Scaffold Tauri app")).toBe("Xoá Scaffold Tauri app");
    expect(labels.noPanesHint).toBe("Bấm + trên dòng folder để mở phiên mới hoặc mở lại phiên cũ.");
  });
});

describe("View Switch labels (CR-016)", () => {
  it("names the View Switch, its items and a hidden busy shell", () => {
    expect(labels.viewSwitch).toBe("Chế độ của ô");
    expect(labels.views).toEqual({ chat: "Chat", term: "Term", shell: "Shell" });
    expect(labels.shellRunning("npm run dev")).toEqual(["Shell ·", "npm run dev"]);
  });
});

describe("Chat view labels (CR-016)", () => {
  it("names the Chat log and its messages in Vietnamese", () => {
    expect(labels.chatUnreadable).toBe("Không đọc được hội thoại, xem ở Term");
    expect(labels.chatLog).toBe("Hội thoại");
    expect(labels.toolRunning).toBe("đang chạy…");
  });
});

describe("Activity Bar labels (SRS-FR-152)", () => {
  it("words the shell, subagent, monitor and workflow counts and no context", () => {
    expect("context" in labels.activity).toBe(false);
    expect(labels.activity.shells(1)).toBe("1 shell");
    expect(labels.activity.subagents(2)).toBe("2 subagent");
    expect(labels.activity.monitors(1)).toBe("1 monitor");
    expect(labels.activity.workflows(1)).toBe("1 workflow");
  });
});

describe("Chat turn labels (CR-027)", () => {
  it("words the group kinds, errors, fold line and thinking (SRS-FR-149, SRS-FR-216, SRS-FR-217)", () => {
    expect(labels.chat.groupKinds.command(3)).toBe("chạy 3 lệnh");
    expect(labels.chat.groupKinds.read(2)).toBe("đọc 2 file");
    expect(labels.chat.groupKinds.edit(1)).toBe("sửa 1 file");
    expect(labels.chat.groupKinds.search(2)).toBe("tìm 2 lần");
    expect(labels.chat.groupKinds.web(2)).toBe("tra web 2 lần");
    expect(labels.chat.groupKinds.agent(1)).toBe("gọi 1 agent");
    expect(labels.chat.groupKinds.other(4)).toBe("dùng 4 công cụ");
    expect(labels.chat.errors(1)).toBe("1 lỗi");
    expect(labels.chat.workedFor("2m 10s")).toBe("Làm trong 2m 10s");
    expect(labels.chat.thought(2)).toBe("Đã nghĩ 2 giây");
    expect(labels.chat.thought()).toBe("Đã nghĩ");
    expect(labels.chat.emptyResult).toBe("Không có chữ nào");
    expect(labels.chat.markdownImage("sơ đồ")).toBe("[ảnh: sơ đồ]");
  });

  it("names the copy and scroll buttons (SRS-FR-149, SRS-FR-218, SRS-FR-219)", () => {
    expect(labels.chat.copyCode).toBe("Copy");
    expect(labels.chat.copyAnswer).toBe("Chép câu trả lời");
    expect(labels.chat.copied).toBe("Đã chép");
    expect(labels.chat.copyFailed).toBe("Không chép được");
    expect(labels.chat.toTurnStart).toBe("Về đầu lượt");
    expect(labels.chat.toNewest).toBe("Về tin mới nhất");
  });

  it("words the session images and their viewer (SRS-FR-222)", () => {
    expect(labels.chat.imageLoading).toBe("Đang tải ảnh");
    expect(labels.chat.viewImage("shot.png")).toBe("Xem ảnh shot.png");
    expect(labels.chat.imageTooLarge).toBe("Ảnh quá 10 MB");
    expect(labels.chat.imageGone).toBe("Không còn ảnh này");
    expect(labels.chat.imageFailed).toBe("Không mở được ảnh");
    expect(labels.chat.viewerClose).toBe("Đóng");
    expect(labels.chat.zoomOut).toBe("Thu nhỏ");
    expect(labels.chat.zoomIn).toBe("Phóng to");
  });
});

describe("Composer labels (CR-016)", () => {
  it("names the Composer, its buttons and its lock reasons in Vietnamese", () => {
    expect(labels.composerLabel).toBe("Nhắn cho Claude");
    expect(labels.composerPlaceholder).toBe("Nhắn cho Claude…");
    expect(labels.composerLockApproval).toBe("Claude Code đang chờ duyệt");
    expect(labels.composerLockUnrecognized).toBe("Không nhận ra màn hình Claude Code — gõ ở Term");
    expect(labels.composerLockEnded).toBe("Phiên đã kết thúc");
    expect(labels.composerTooLong).toBe("Prompt quá 64 KB");
    expect(labels.composerControlCharacter).toBe("Prompt có ký tự điều khiển — xoá đi rồi gửi lại");
    expect(labels.send).toBe("Gửi");
    expect(labels.stop).toBe("Dừng");
  });
});

describe("Approval labels (CR-016)", () => {
  it("names the Approval Strip, the Question Card and the plan card in Vietnamese", () => {
    expect(labels.allow).toBe("Cho phép");
    expect(labels.deny).toBe("Từ chối");
    expect(labels.requestChanged).toBe("Yêu cầu đã đổi");
    expect(labels.needsApproval(3, "Bash")).toBe("Cần duyệt #3 · Bash");
    expect(labels.questionNumber(4)).toBe("Câu hỏi #4");
    expect(labels.skip).toBe("Bỏ qua");
    expect(labels.approveAuto).toBe("Duyệt · tự động");
    expect(labels.approveManual).toBe("Duyệt · hỏi từng lần");
    expect(labels.feedback).toBe("Góp ý");
    expect(labels.answerFailed).toBe("Không gửi được câu trả lời, thử lại.");
    expect(labels.other).toBe("Khác…");
    expect(labels.permissionGroup).toBe("Yêu cầu quyền");
    expect(labels.planFeedback).toBe("Góp ý cho kế hoạch");
    expect(labels.planInTerm).toBe("Xem kế hoạch ở Term");
    expect(labels.questionHeading).toBe("Claude Code hỏi");
    expect(labels.planHeading).toBe("Kế hoạch chờ duyệt");
  });
});

describe("Command panel labels (SRS-FR-221)", () => {
  it("names the panel keys and says why a key did not go", () => {
    expect(labels.panelGroup).toBe("Bảng của Claude Code");
    expect(labels.panelKeys).toEqual({
      up: "Cuộn lên",
      down: "Cuộn xuống",
      left: "Sang trái",
      right: "Sang phải",
      space: "Space",
      enter: "Enter",
      close: "Đóng",
    });
    expect(labels.panelChanged).toBe("Bảng vừa đổi, bấm lại.");
    expect(labels.panelFailed).toBe("Không gửi được phím.");
  });
});

describe("Settings Page labels (CR-024)", () => {
  it("uses the SRS wording", () => {
    expect(labels.settings).toBe("Cài đặt");
    expect(labels.permissionModes).toEqual({ default: "Thủ công", acceptEdits: "Tự sửa file", auto: "Auto" });
    expect(labels.permissionHints.default).toMatch(/· mặc định$/);
    expect(labels.permissionHints.auto).not.toMatch(/mặc định/);
    expect(labels.claudeVersion("2.1.332", true)).toBe("Claude Code 2.1.332 (đã ghim)");
    expect(labels.claudeVersion("2.1.340", false)).toBe("Claude Code 2.1.340 (chưa test)");
    expect(labels.untestedVersion("2.1.340")).toBe("Claude Code 2.1.340 chưa test");
    expect(labels.freed("4 MB")).toBe("Đã giải phóng 4 MB");
    expect(labels.cacheHeading).toBe("Dọn bộ nhớ");
    expect(labels.deleteForever).toBe("Xoá vĩnh viễn");
    expect(labels.cacheGroups.prompt_files).toBe("File đính kèm");
    expect(labels.cacheGroups.claude_tmp).toBe("Thư mục tạm");
    expect(labels.cacheGroups.trash).toBe("Thùng rác");
    expect(labels.notCleared(1)).toBe("Không xoá được 1 mục");
  });
});
