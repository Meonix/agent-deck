import { describe, expect, it } from "vitest";
import { nextSteps } from "./nextSteps";

const texts = (answer: string) => nextSteps(answer).map((step) => step.text);

describe("nextSteps (SRS-FR-209)", () => {
  it("the SRS example: a ★ step under Recommend", () => {
    expect(nextSteps("Recommend   ★ /dev-update add-chat-view\n            ○ /commit")).toEqual([
      { text: "/dev-update add-chat-view", best: true },
      { text: "/commit", best: false },
    ]);
  });

  it("Steps in a code block: each line with its marker told apart", () => {
    const answer = ["Xong.", "", "```", "Đã làm      build", "Recommend   ★ Mở trang trên PC", "            ○ Quay lui — commit lại tag prod-488", "            ○ Push d675997", "```"].join("\n");
    expect(nextSteps(answer)).toEqual([
      { text: "Mở trang trên PC", best: true },
      { text: "Quay lui — commit lại tag prod-488", best: false },
      { text: "Push d675997", best: false },
    ]);
  });

  it("Steps in text", () => {
    expect(texts("Đã làm      sửa bảng\nRecommend   ★ viết test")).toEqual(["viết test"]);
  });

  it("Wrapped step: joined with one space", () => {
    expect(texts("Tiếp theo   ★ làm nút từ dòng gợi ý,\n            chỉ web")).toEqual(["làm nút từ dòng gợi ý, chỉ web"]);
  });

  it("Marker without the label, and a label without a marker, are no steps", () => {
    expect(texts("★ xong rồi")).toEqual([]);
    expect(texts("Lưu ý       ★ chạy lại")).toEqual([]);
    expect(texts("Tiếp theo   viết test\n            rồi push")).toEqual([]);
    expect(texts("Recommend ★ một khoảng trắng")).toEqual([]);
  });

  it("a line that is blank or not indented ends the label", () => {
    expect(texts("Recommend   ★ A\n\n            ○ B")).toEqual(["A"]);
    expect(texts("Recommend   ★ A\nCần bạn     chọn giúp\n            ○ B")).toEqual(["A"]);
  });

  it("Two labels with steps: only the last counts, and one without steps does not hide them", () => {
    expect(texts("```\nTiếp theo   ★ A\n```\n\nRecommend   ★ B")).toEqual(["B"]);
    expect(texts("Recommend   ★ B\nTiếp theo   chờ bạn")).toEqual(["B"]);
  });

  it("Flow finished: the stop line is left out, the rest stays", () => {
    expect(texts("Tiếp theo   ★ Dừng — luồng dev-bug xong\n            ○ [ngoài luồng] /repo-audit")).toEqual(["[ngoài luồng] /repo-audit"]);
  });

  it("Bold label", () => {
    expect(texts("**Tiếp theo**  ★ deploy lên .26\n            ○ để sau")).toEqual(["deploy lên .26", "để sau"]);
    expect(texts("**Recommend  ★ chưa đóng")).toEqual([]);
  });

  it("Stop line with a comma is left out, work that starts with the same word stays", () => {
    expect(texts("Tiếp theo   ★ Dừng, luồng dev-feature đã xong")).toEqual([]);
    expect(texts("Tiếp theo   ★ Dừng server cũ rồi deploy")).toEqual(["Dừng server cũ rồi deploy"]);
  });

  it("reads lines with a carriage return and an indented code block", () => {
    expect(texts("  Recommend   ★ A\r\n              ○ B\r\n")).toEqual(["A", "B"]);
  });
});
