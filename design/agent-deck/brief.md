# Design brief — agent-deck

Nguồn: `product/agent-deck/BRD.md` (Approved v2.2), `product/agent-deck/SRS.md` (Baselined v1.3) mục 7. CR-001 (2026-10-17) bỏ Status Board, thêm phóng to ô và xoá phiên. CR-002 (2026-10-17) tách Active Sessions ở cột trái, lịch sử phiên sang Session History Panel. CR-003 (2026-10-17) thêm Pane Shell dưới phiên trong mỗi ô.

## Nền tảng

App desktop (Tauri 2), giao diện web React/TS, chạy macOS 14+ và Windows 11. Nhãn tiếng Anh (SRS-NFR-008).

## Người dùng

Một người dùng, cũng là PO. Lập trình viên quen terminal, chạy song song nhiều phiên Claude Code.

## Giá trị cốt lõi

1. Không sót phiên chờ duyệt hoặc lỗi — Status Highlight (màu nền + badge) trên dòng của Active Sessions (mọi folder, gấp nhất ở trên), dòng folder, và badge của ô phóng to phải nhìn thấy ngay (BO-01).
2. Mở lại phiên cũ ≤ 3 thao tác: chọn folder (mở Session History Panel) → chọn phiên → Resume (BO-02).
3. Ô terminal chiếm phần lớn màn hình, dùng như terminal thường, phóng to được ra cả cửa sổ (BR-05). Bỏ cột Status Board là để trả chỗ cho ô.

## Cảm giác

Hiện đại kiểu Linear / Raycast: thoáng, bo góc, thẻ nổi, chữ vừa. Đánh đổi đã biết: tốn chỗ hơn
cho terminal so với kiểu VS Code / Zed — bố cục phải bù bằng cách cho vùng ô chiếm tối đa.

## Màn hình (SRS mục 7)

| Màn hình | Vùng | SRS-FR |
| --- | --- | --- |
| Cửa sổ chính · cột trái | Workspace List (section Folders) — thêm, bỏ, chọn folder; nhãn `Missing`; dòng folder tô theo trạng thái gấp nhất + badge đếm; bấm lại folder đang chọn thì đóng Session History Panel; tint riêng | SRS-FR-001 … SRS-FR-006, SRS-FR-040, SRS-FR-054, SRS-NFR-009 |
| Cửa sổ chính · cột trái | Active Sessions — phiên mở trong ô của mọi folder, tiêu đề + tên folder, dòng tô + badge trạng thái, dòng phụ "giờ · lý do" khi Needs Approval / Error, xếp gấp trước, bấm dòng bất kỳ để tới ô, rỗng "No active sessions"; tint riêng | SRS-FR-032, SRS-FR-033, SRS-FR-037, SRS-FR-051 … SRS-FR-053, SRS-NFR-009 |
| Cửa sổ chính · Session History Panel | Cột giữa cột trái và các ô; tiêu đề tên folder + nút ×; New Session; phiên của folder, `Live` (không tô trạng thái), Resume, Delete từng dòng, hộp xác nhận | SRS-FR-007 … SRS-FR-020, SRS-FR-047 … SRS-FR-050, SRS-FR-054 |
| Cửa sổ chính | Pane Grid — các ô terminal, header ô, chia phải/xuống, đóng ô, nút Maximize / Restore | SRS-FR-014 … SRS-FR-030, SRS-FR-036, SRS-FR-041 … SRS-FR-043, SRS-FR-046 |
| Cửa sổ chính · ô phóng to | Một ô che cả cửa sổ dưới thanh tiêu đề; badge đếm phiên khác Needs Approval / Error trên header, bấm để thu về và tới phiên gấp nhất | SRS-FR-041, SRS-FR-044, SRS-FR-045 |
| ~~Status Board~~ | Bỏ theo CR-001 (SRS-FR-031 Deleted) | |
| Status Latency | Tỉ lệ đổi trạng thái hiện ≤ 3 giây trong 14 ngày | SRS-FR-039 |

## Trạng thái cần vẽ (bước 7)

Empty (chưa có folder · folder chưa có phiên), Loading danh sách phiên, Error (phiên không đọc được,
Folder not found, Claude Code could not be started, Status unavailable, Session could not be deleted),
Dense (4+ ô, nhiều phiên Live ở nhiều folder cùng lúc tô màu), hộp xác nhận xoá (phiên thường · phiên
đang mở), ô phóng to có badge / không badge, cửa sổ hẹp.

## Đã chốt cho CR-001 (2026-10-17)

- Bố cục: wireframe A · Tô cả dòng (`design.html#cr001`, ô phóng to: `#cr001-maximized-dark`). Delete nằm cạnh Resume trên dòng đang chọn.
- Màu: bản 1 · Soft fill trên nền P4 Dark attention (`design.html#cr001-v1-soft-fill`). Dòng phiên và dòng folder tô nền `--*-bg` (bậc 3), badge chip có ô vuông, dòng phụ "giờ · lý do" màu `--*-foreground`. Không thêm token.
- Ô phóng to: badge "N need you" trên header ô, màu Error nếu có phiên Error, còn lại màu Needs Approval.
- Trạng thái: `design.html#cr001-states`.

## Phạm vi CR-002 (2026-10-17)

- Cột trái: hai section Folders và Active Sessions, mỗi section một tint dịu. SRS-NFR-009: nền section so với nền cột trái ≤ 1.25:1, chữ trên nền đó ≥ 4.5:1, cả light và dark.
- Session History Panel: mở khi chọn folder, đóng bằng × hoặc bấm lại folder; các ô hẹp lại / rộng ra.
- Trạng thái cần vẽ thêm: Active Sessions rỗng, khung lịch sử đóng / mở, khung lịch sử rỗng / đang tải / phiên không đọc được, Dense (6+ phiên đang mở ở 3 folder), cửa sổ hẹp có khung lịch sử mở, ô phóng to che cả ba vùng.

## Đã chốt cho CR-002 (2026-10-17)

- Bố cục: wireframe C (`design.html#cr002`). Cột trái: Folders trên, Active Sessions dưới; dòng Active một dòng (ô vuông trạng thái · tiêu đề · chip tên folder), dòng phụ "giờ · lý do" chỉ khi Needs Approval / Error. Session History Panel là thẻ bo góc 280px có khoảng hở, header: tên folder · New Session · ✕.
- Màu: bản 1 · Tint phẳng, dark (`design.html#cr002-v1-flat`). Section Folders nền `--section-folders` (sky-3), Active Sessions nền `--section-active` (sand-3), phủ hết bề ngang, ngăn bằng viền 1px `--border`. Chip folder: viền `--border`, chữ `--muted-foreground`. Folder đang chọn: nền `--accent`; đang chọn mà có Status Highlight thì giữ nền trạng thái + `ring-1 ring-ring` (như folder đang chọn trong `design.html#cr001-v1-soft-fill`). Trạng thái giữ soft fill của CR-001.
- Token mới: `--section-folders`, `--section-active` (tokens.css, tailwind.preset.js `section.folders` / `section.active`).
- Trạng thái: `design.html#cr002-states`.

## Phạm vi CR-003 (2026-10-17)

Màn hình: Cửa sổ chính · Pane Grid (SRS mục 7), không thêm màn mới. SRS-FR-055 … SRS-FR-065.

- Nút Shell trên header ô, cạnh Maximize / Close. Ba trạng thái nhìn khác nhau: chưa mở shell · shell đang hiện · shell đang ẩn mà vẫn chạy (có chấm, SRS-FR-058).
- Pane Shell nằm dưới phần Claude Code trong cùng ô, mặc định cao 30% ô; vách kéo giữa hai phần (SRS-FR-059); không có trạng thái, không tô Status Highlight.
- Giá trị: shell ẩn không bị quên (giữ ý SRS-FR-029); terminal Claude Code vẫn chiếm phần lớn ô.
- Trạng thái cần vẽ: chưa mở · đang hiện · đang ẩn có chấm · hộp xác nhận đóng ô khi shell đang chạy lệnh ("A command is still running in the shell. Close anyway?") · "Shell could not start" · phiên đã "Session ended" mà shell vẫn chạy · ô phóng to có shell · Dense (4 ô, vài ô có shell, vài ô shell ẩn) · cửa sổ hẹp · light.
- Ngoài phạm vi: nhiều shell / tab trong một ô, chọn shell khác, giữ shell qua lần mở app.
- Token (bước 4): giữ nguyên tokens.css, không thêm token. Chấm báo shell ẩn dùng `--primary` (iris-9) vì xanh / vàng / đỏ đã dành cho Running / Needs Approval / Error. Đo trên `--card` (nền header ô): light 5.10:1, dark 3.28:1, đều ≥ 3:1 (ngưỡng WCAG cho thành phần không phải chữ). Nút Shell dùng `--muted-foreground` như các nút header khác (5.65 light, 8.45 dark trên `--card`); đang hiện shell thì nền `--accent` + chữ `--accent-foreground`.

## Đã chốt cho CR-003 (2026-10-17)

- Bố cục: wireframe C · Chip lệnh đang chạy (`design.html#cr003`). Chip `>_ Shell` nằm giữa ⇥ ⇣ và ⤢ ✕ trên header ô. Ẩn mà shell đang chạy lệnh → chip đổi thành chấm + tên lệnh (cắt bớt khi hẹp); ẩn ở dấu nhắc → chấm + "Shell". Khu shell dưới phần Claude Code, cao 30% ô, ngăn bằng viền 1px có tay nắm giữa, không có header riêng.
- Màu: bản 1 · Viền iris (`design.html#cr003-v1-iris`, light `#cr003-v1-iris-light`). Chưa mở: viền `--border`, chữ `--muted-foreground`. Đang hiện: nền `--accent`, viền `--ring`, chữ `--accent-foreground`. Ẩn đang chạy: viền + chấm `--primary`, chữ `--accent-foreground`. Khu shell nền `--card`, tay nắm `--border`. Không thêm token.
- Hộp xác nhận đóng ô khi shell bận: mẫu hộp xoá phiên CR-001, nút "Close" nền `--error`. "Shell could not start": dải `--error-*` ở đáy ô, có ✕.
- Trạng thái: `#cr003-states-not-opened`, `-hidden-at-prompt`, `-close-confirm`, `-shell-failed`, `-session-ended`, `-maximized`, `-dense-data`, `-narrow`. Không vẽ Loading (shell mở ngay, SRS không có trạng thái chờ) và No permission (app một người dùng).

## Phạm vi Visual Overhaul · Signal Deck (2026-10-27)

Nguồn: brainstorm v1 đã chốt (`brainstorm/visual-overhaul/index.html`, hướng B), không có CR — chỉ đổi visual, SRS không đổi. Màn hình: mọi vùng của Cửa sổ chính trong SRS mục 7 (Workspace List, Active Sessions, Stashed Sessions, Session History Panel, Pane Grid, ô phóng to, Pane Shell, Target Box, Progress Strip, Close/Stash/Delete Dialog, Toast) và Status Latency.

- Bố cục giữ nguyên, nên bỏ bước wireframe; đi thẳng token → bản màu → trạng thái.
- Cảm giác đổi: từ "thoáng, thẻ nổi kiểu Linear/Raycast" sang "terminal là trung tâm, tín hiệu sáng kiểu cmux/Ghostty". Thay mục Cảm giác ở trên cho mọi việc từ nay.
- Đặc điểm: nền gần đen; trạng thái theo cặp đặc + nền nhạt (Primer); Inter cho UI, JetBrains Mono cho header ô và tiêu đề section; bo 4px; ô sát nhau ngăn vạch mảnh; ô không focus mờ; quầng vàng trong ô Needs Approval; marker phát sáng; icon Lucide thay ký tự unicode; hover + transition mọi nút; bảng màu ANSI cho xterm.
- Ràng buộc SRS giữ nguyên: Focus Outline 2px iris; viền Needs Approval 2px vàng (FR-087), quầng chỉ thêm vào; Target Box chữ đỏ (FR-092); ✓ xanh · ● vàng (FR-119); 3 tint section khác nhau, ≤1.25:1 với nền cột trái, chữ ≥4.5:1 cả light/dark (NFR-009, NFR-010); thứ tự Stash · Maximize · × (FR-103); nhãn tiếng Anh (NFR-008).
- Số đo đầu vào (dev-enhance GATE 1): tint dark của demo 1.02–1.03 so với nền cột trái, gần như không phân biệt → tăng; ô mờ 62% hạ chữ terminal light còn 4.38, chữ muted ~2.6 → thử ~75% và đo lại.

## Đã chốt cho Visual Overhaul · Signal Deck (2026-10-27)

- Bố cục: giữ nguyên, không vẽ wireframe.
- Màu: bản v1 · Quầng sáng (`design.html#overhaul-final`, light `#overhaul-final-light`). Nền gray trung tính (bỏ slate), nhấn iris giữ nguyên. Tint section: Folders sky-3, Active Sessions plum-3 (thay sand-3), Stashed teal-3.
- Ô: dính nhau, ngăn vạch 1px `--border`, bo `--radius` 4px. Needs Approval: viền 2px `--approval` + `--approval-glow`. Error: viền 2px `--error`. Ô không focus, không Needs Approval/Error: `opacity: var(--pane-dim)` (dark 0.75, light 0.9). Focus Outline 2px `--ring`.
- Chữ: Inter (UI), JetBrains Mono (header ô, tiêu đề section dạng `// Folders`, chip, nút, Target Box, terminal). Font đóng gói vào app, không tải CDN.
- Icon: Lucide nét 1.75 thay mọi ký tự unicode (✕ ⤓ ⤢ ⤡ ☰ ▸ ▾ ‹ › >_ +). ✓ / ● của Progress Strip giữ ký tự theo FR-119.
- Màu cứng thay bằng token: Target Box `--goal`, chữ nút xoá `--error-solid-foreground`. Marker Needs Approval / Error có bóng sáng 8px.
- Nút: hover nền `--muted`, transition `--duration` 120ms. xterm đọc 16 màu `--ansi-*`.
- Giữ amber-9 cho viền vàng ở light dù chỉ 1.50:1 so với `--card` (đã có từ CR-001, user duyệt token 2026-10-27).
- Trạng thái: `#overhaul-empty-no-folders`, `-empty-no-sessions`, `-loading`, `-error`, `-close-confirm`, `-maximized`, `-dense-data`, `-narrow`. Không vẽ No permission (app một người dùng).
- Ngoài phạm vi (lỗi hành vi, đi /dev-bug): Toast luôn mang màu Error; terminal không đổi theme khi đổi sáng/tối.

## Phạm vi Sidebar Refresh (2026-11-01)

Không có CR — chỉ đổi visual và bố cục bên trong cột trái, SRS không đổi. Màn hình: Cửa sổ chính · cột trái (Workspace List, Active Sessions, Stashed Sessions — SRS mục 7).

- Người dùng: như trên — một lập trình viên, cũng là PO, chạy song song nhiều phiên Claude Code.
- Điều user thấy chưa đẹp: (1) ba tint sky / plum / teal lệch nhau, đọc như ba khối rời; (2) nút chữ thô — "+ Add Folder", "Remove" dạng chữ có viền, nặng và chiếm chỗ.
- Giá trị cốt lõi:
  1. Cột trái đọc như một khối liền mạch, ba section vẫn phân biệt được (giữ SRS-NFR-009/010: ba tint nền khác nhau, ≤ 1.25:1 so với nền cột trái, chữ ≥ 4.5:1, cả light/dark).
  2. Thao tác phụ (thêm / bỏ folder, gỡ stash) nhẹ đi — icon, hiện khi cần, không tranh chỗ với tên.
  3. Status Highlight vẫn nổi nhất cột (BO-01) — màu trang trí không được lấn màu trạng thái.
- Giữ nguyên: thứ tự Folders → Active → Stashed; Row Focus Mark (FR-099); nhãn `Missing`; Status Highlight + badge của folder và dòng Active; dòng phụ "giờ · lý do"; × gỡ stash đi được bằng bàn phím (FR-110); nhãn tiếng Anh (NFR-008); Signal Deck: Inter + JetBrains Mono, bo 4px, Lucide.
- Màn hình vẽ: chỉ cột trái (kèm mép vùng ô để thấy tổng thể).

## Đã chốt cho Sidebar Refresh (2026-11-02)

- Bố cục: wireframe A · Khối tint, header gọn. Giữ ba khối nền phủ hết bề ngang, ngăn bằng viền 1px `--border`. Header mỗi section: `// Label` mono 11px `--muted-foreground` + số đếm (opacity 60%). "+ Add Folder" thành nút icon Lucide `plus` 20×20 ở góc phải header Folders (title "Add Folder"). "Remove" folder và gỡ stash thành icon `x` 12px, chỉ hiện khi rê chuột hoặc focus bàn phím (FR-110).
- Màu: v1 · Cùng dải lạnh (`sidebar/design.html#final`). `--section-active` đổi plum-3 → indigo-3 (light `#edf2fe`, 1.06:1, chữ 14.53 · dark `#182449`, 1.16:1, chữ 13.05). Folders sky-3, Stashed teal-3 giữ nguyên. Đạt SRS-NFR-009/010.
- Token mới `--row-focus` cho Row Focus Mark (FR-099): light iris-9 `#5b5bd6`, dark iris-10 `#6e6ade` (≥ 3.35:1 trên ba tint và nền trạng thái; iris-9 dark chỉ 2.8). Focus Outline của ô giữ `--ring`.
- Chưa ghi vào `tokens.css` dùng chung (file này app import trực tiếp) — chép khi làm code.
- Trạng thái: `sidebar/design.html#empty-no-folders`, `#empty-no-sessions`, `#loading` (3 thanh xương, ẩn số đếm), `#error`, `#dense-data`, `#narrow`. Không vẽ No permission (app một người dùng).
- Chữ đề xuất ngoài SRS: "No folders" — cần PO xác nhận khi làm code ("No stashed sessions" đã có sẵn trong code).

## Sidebar Refresh vòng 2 · bố cục C (2026-11-02)

Bản A đã lên code (commit 60c9f40) nhưng user thấy "y như cũ" — chỉ đổi một tint và hai nút. Vòng 2 lấy wireframe C: dòng tràn hết bề ngang, folder đang chọn có vạch 2px mép trái, header in hoa giãn chữ, bỏ viền giữa section, "+ Add Folder" xuống thanh đáy cột.

Giới hạn SRS giữ nguyên trong C: Sidebar Toggle vẫn ở giữa mép phải (SRS định nghĩa vị trí, nên thanh đáy chỉ có Add Folder); Row Focus Mark vẫn là vòng iris 2px quanh dòng (định nghĩa SRS), không đổi thành vạch; dòng phụ giữ dạng "giờ · lý do"; tint ba section dark không lên được bậc 4 (1.36–1.41 > 1.25, NFR-009/010).

## Đã chốt cho Sidebar Refresh vòng 2 (2026-11-02)

- Bố cục: C (`sidebar/design.html#final`). Dòng tràn hết bề ngang (vạch trái 2px trong suốt giữ chỗ); header in hoa mono 10px giãn chữ 0.08em; không viền giữa section; chip folder không viền; "+ Add Folder" là thanh ghim đáy cột (tên trợ năng giữ "+ Add Folder"); Sidebar Toggle giữ chỗ.
- Màu: s1 Thép, từ palette "Сталь" user gửi. Token đổi/mới:
  - `--section-folders` dark #18212A (1.08:1) · light #E7EDF2 (1.12:1)
  - `--section-active` dark #1F2C38 (1.24:1) · light #DDE4EB (1.22:1)
  - `--section-stash` dark #10161C (1.04:1) · light #F0F3F6 (1.06:1)
  - mới `--section-label` dark #8199AE (≥ 4.81 trên ba nền) · light #33475A (≥ 7.48)
  - mới `--section-hover` dark #2A3B4C (chữ 9.90, chữ phụ 5.54) · light #FBFCFD (chữ phụ 5.76) — light sáng lên vì tối xuống thì chữ phụ < 4.5
  - Folder đang chọn: vạch 2px `--row-focus` + nền `--accent`; Row Focus Mark giữ vòng iris (≥ 3.24 trên #1F2C38).
- Không phải thang Radix: hex lấy từ palette user, độ sáng pha giữa hai bậc của palette để nằm dưới trần SRS 1.25.
- Trạng thái: `#empty-no-folders`, `#empty-no-sessions`, `#error`, `#dense-data`, `#narrow`. Không vẽ Loading, No permission.

## Phạm vi One UI (2026-11-20)

Thử nghiệm, không có CR — đổi visual và bố cục khung, SRS không đổi hành vi. Nguồn: yêu cầu user "design giao diện mới theo kiểu One UI" (Samsung).

- Người dùng: như trên — một lập trình viên, cũng là PO, chạy song song nhiều phiên Claude Code.
- Mức: One UI đầy đủ (user chọn) — vùng tiêu đề lớn ở đỉnh, cột trái thành danh sách thẻ to gom nhóm, ô terminal là thẻ nổi bo góc lớn tách nhau bằng khoảng hở. Đánh đổi đã biết: terminal mất chỗ so với Signal Deck.
- Vùng đỉnh: tóm tắt trạng thái chữ to ("2 need you" + "5 running · 1 error"), bấm tới phiên gấp nhất; thu thành thanh mảnh khi focus vào ô.
- Giá trị cốt lõi:
  1. Không sót phiên chờ duyệt / lỗi (BO-01) — vùng đỉnh nói thẳng số phiên cần mình.
  2. Mở lại phiên cũ ≤ 3 thao tác (BO-02) — giữ nguyên luồng folder → phiên → Resume.
  3. Terminal vẫn dùng được như terminal thường, phóng to ra cả cửa sổ (BR-05) — vùng đỉnh phải thu được.
- Màn hình: Cửa sổ chính (Workspace List, Active Sessions, Stashed Sessions, Session History Panel, Pane Grid, ô phóng to, Pane Shell, Target Box, Progress Strip, các hộp xác nhận, Toast) — SRS mục 7.
- Ràng buộc SRS giữ: Focus Outline 2px iris; viền Needs Approval 2px vàng (FR-087); Target Box chữ đỏ (FR-092); ✓ xanh · ● vàng (FR-119); 3 tint section ≤1.25:1, chữ ≥4.5:1 (NFR-009/010); thứ tự Stash · Maximize · × (FR-103); Sidebar Toggle giữa mép phải; nhãn tiếng Anh (NFR-008).

## Đã chốt cho One UI (2026-11-20)

Thử nghiệm, chưa có CR, chưa lên code. File: `oneui/design.html`, `oneui/tokens-oneui.css` (nạp sau `tokens.css`), reference #16–23 trong `references.md`.

- Bố cục: A · Đỉnh toàn cửa sổ. Vùng đỉnh 152px canh giữa ("2 need you" Inter 300 40px + 3 viên đếm Needs Approval / Error / Running), thu còn 48px khi focus vào ô hoặc cửa sổ < 1100px; ẩn hẳn khi ô phóng to. Dưới: thẻ cột trái 264px · thẻ Session History 260px · lưới ô thẻ bo 24px, hở 12px.
- Màu: v3 · Icon tròn màu. Mỗi dòng mở bằng vòng tròn 28px: folder nền `--accent`, folder Missing nền `--muted` + `folder-x`, phiên nền màu trạng thái đặc + icon Lucide đen (hand / triangle-alert / play), Status unavailable nền `--muted-foreground` + `circle-help`. Ba section là khối bo 18px trên tint `--section-*` (giữ NFR-009/010). Hộp thoại kiểu One UI: bo 26px nửa dưới, blur + dim một bậc, nút chữ chia vạch dọc.
- Token: không thêm màu, không đổi font. Lớp `--oneui-*` là alias + hình khối; thêm `--oneui-term` (nền terminal: light #fcfcfc vì trên #f0f0f0 ANSI tụt 4.05–4.18; dark #111111). Nền dark giữ #111111.
- Còn hở (từ trước, không do One UI): viền vàng light 1.38 trên canvas; ANSI bright-black dark 4.46. Progress Strip bị cắt ở ô hẹp.
- Chữ đề xuất ngoài SRS, cần PO xác nhận: "All clear", "No sessions running", "No sessions in this folder yet.".
- Trạng thái: `#final`, `#final-collapsed`, `#all-clear`, `#empty-no-folders`, `#empty-no-sessions`, `#loading`, `#error`, `#close-confirm`, `#maximized`, `#dense-data`, `#narrow`. Không vẽ No permission.

## Phạm vi CR-016 · theo agent-deck-remote (2026-11-24)

Nguồn: `product/agent-deck/BRD.md` Approved v7.0, `SRS.md` Baselined v1.16 mục 7, CR-016. Thay mục Cảm giác, Signal Deck và One UI ở trên cho mọi việc từ nay. Bỏ hẳn lớp One UI (`oneui/`).

- Nền tảng: như trên (Tauri 2, React/TS, macOS 14+ và Windows 11). Nhãn tiếng Việt theo Bảng nhãn SRS mục 7 (SRS-NFR-008 sửa ở CR-016).
- Người dùng: như trên — một lập trình viên, cũng là PO, chạy song song nhiều phiên Claude Code; dùng agent-deck-remote hằng ngày nên đã quen giao diện đó.
- Giá trị cốt lõi:
  1. Không sót phiên chờ duyệt / lỗi (BO-01) — chấm + chữ trạng thái trên Session Row, tô cả dòng khi Cần duyệt / Lỗi, folder có phiên cần mình lên đầu cây.
  2. Mở lại phiên cũ ≤ 3 thao tác (BO-02) — nút + trên dòng folder → Session Chooser → bấm dòng phiên.
  3. Làm việc với phiên không phải gõ trong terminal (BO-05) — Chat, Composer, Approval Strip, Question Card, Plan trong từng ô.
- Cảm giác: giống agent-deck-remote — phẳng, sát mép, ngăn bằng viền 1px, bo 4px, dòng dày h-9, Inter + JetBrains Mono, Lucide. Giữ chia nhiều ô kéo thả của agent-deck (khác remote chỉ một phiên).
- Màn hình (SRS mục 7 v1.16): Sidebar (tiêu đề Agent Deck, Folder Tree, Other Folders, nhóm Để dành, Folder Menu, Thêm folder, nút Cài đặt) · Session Chooser · Pane Grid (header ô có View Switch Chat · Term · Shell · Plan; Chat; Composer; Approval Strip; Question Card; Activity Bar; Plan; Shell; ô phóng to có badge) · Files View · Settings Page · Close/Stash/Delete Dialog · Toast.
- Thiết kế gốc đã chốt bên remote (dùng làm reference chính, đã mở): `agent-deck-remote/design/web-foundation`, `cot-trai`, `workspace`, `mo-lai-phien`, `tien-do`, `xem-file`.
- Token (bước 4, dự kiến): lấy `agent-deck-remote/web/src/tokens.css` (bộ hiện tại cộng `--busy`, `--busy-foreground`, `--ready-foreground`, `--ctx-ok`); giữ màu và font; bỏ `--goal` (Target Box đã xoá ở CR-015) và `oneui/tokens-oneui.css`.
- Ràng buộc SRS giữ: Focus Outline 2px iris (FR-087); Row Focus Mark thành dải iris 3px mép trái Session Row; thứ tự Để dành · Phóng to · × (FR-103); chữ trạng thái và dòng tô ≥ 4.5:1 cả light/dark (SRS-NFR-014).
- Trạng thái cần vẽ (bước 7): Empty (chưa có folder · chưa mở phiên nào · folder chưa có phiên trong Session Chooser), Loading (Session Chooser, Chat), Error (Không đọc được hội thoại · Không tìm thấy folder · Không khởi động được Claude Code · Không theo dõi được trạng thái · Composer khoá vì không nhận ra màn hình), Dense (4 ô, ô Cần duyệt có Approval Strip, ô có Question Card, nhiều folder), ô phóng to có badge, cửa sổ hẹp, light. Không vẽ No permission (app một người dùng).

## Đã chốt cho CR-016 (2026-11-24)

- Bố cục: wireframe A · Header một dòng (`cr016/design.html#final`). Cột trái 240px là cây folder: phiên lồng dưới folder, dòng h-8/h-9, chấm 8px + chữ trạng thái bên phải, × đóng phiên; "Folder khác (N)" và "Để dành (N)" là nhãn in hoa mono; "Thêm folder" cuối cây; nút Cài đặt ở chân cột. Tiêu đề ô `.bar` h-10: chấm · "folder · tiêu đề" · chip trạng thái · nút gộp Chat | Term | Shell | Plan (bo 22px) · Để dành · Phóng to · ×. Session Chooser là hộp 440px giữa màn hình, nền đen 45%.
- Màu: v1 · Bản remote — dùng đúng class của agent-deck-remote (`web/src/index.css`): `.side`, `.bar`, `.side-on` + dải 3px, `.row-app`/`.row-err` tô cả dòng, `.seg-on` nền `--accent`, `.bubble` nền `--primary`, `.strip` (= `.app` của remote) nền `--approval-bg` viền trên 2px, `.allow`/`.deny`, `.send`/`.stop`, `.dlg` bo 14px, `.menu` bo 10px, `.btn-danger`. Ô Cần duyệt: viền trong 2px `--approval`; ô Lỗi: 2px `--error`; Focus Outline 2px `--ring`.
- Token: `tokens.css` = bản của agent-deck-remote (thêm `--busy`, `--busy-foreground`, `--ready-foreground`, `--ctx-ok`); `tailwind.preset.js` không đổi. Bỏ lớp One UI: `oneui/tokens-oneui.css` gỡ khỏi `src/index.css` ở backlog mục 34, xoá thư mục `oneui/` sau khi code không còn import.
- Contrast: mọi cặp chữ/nền ≥ 4.61; chấm Đang chạy 3.10 light / 5.39 dark. Còn hở từ CR-001: viền vàng ô Cần duyệt ở light 1.50:1.
- Trạng thái: `#chooser`, `#views`, `#question`, `#composer-menus`, `#folder-menu`, `#dialogs`, `#files-view`, `#settings`, `#empty-no-folders`, `#empty-no-panes`, `#empty-chooser`, `#loading`, `#error`, `#dense-data`, `#maximized`, `#narrow`. Không vẽ No permission (app một người dùng).
- Chữ đề xuất ngoài Bảng nhãn SRS, cần PO xác nhận khi làm code: "Chưa có folder nào", "Chưa mở phiên nào", "Bấm + trên dòng folder để mở phiên mới hoặc mở lại phiên cũ.", "Mở lại phiên cũ", "Claude Code hỏi", "Kế hoạch chờ duyệt", "Bỏ qua", "Nhắn cho Claude… (/ lệnh, @ file)", "Claude Code đang chờ duyệt", "Áp cho phiên mở sau khi đổi", "Khác bản đã kiểm".
- Reference: `references.md` mục CR-016, ảnh ở `refs/cr016/`.

## Phạm vi CR-020 · One UI trên bố cục CR-016 (2026-11-27)

Nguồn: `product/agent-deck/BRD.md` Approved v7.1, `SRS.md` Baselined v1.17 mục 7, CR-020, backlog mục 46. Chức năng và bố cục giữ như "Đã chốt cho CR-016"; chỉ đổi hình dáng.

- Nền tảng, người dùng: như CR-016 (Tauri 2, React/TS, macOS 14+ và Windows 11; nhãn tiếng Việt).
- Mức: One UI đầy đủ như bản 2026-11-20 (PO chọn 2026-11-27) — canvas xám, cột trái và từng ô là thẻ nổi bo 24px hở 12px, icon tròn 28px màu trạng thái đầu mỗi dòng, Composer / Approval Strip / menu bo lớn, hộp thoại bo 26px có blur nhưng đặt giữa màn hình (CR-020). Không có vùng tóm tắt ở đỉnh (CR-014). Đánh đổi đã biết: terminal mất chỗ.
- Giá trị cốt lõi: giữ ba giá trị của CR-016 (BO-01 không sót phiên cần mình · BO-02 mở lại ≤ 3 thao tác · BO-05 làm việc không phải gõ trong terminal).
- Màn hình: như CR-016 — Sidebar (Folder Tree, Folder khác, Để dành, Folder Menu, Thêm folder, Cài đặt) · Session Chooser · Pane Grid (header ô + View Switch, Chat, Composer + menu "/" "@" + chip đính kèm, Approval Strip, Question Card, Activity Bar, Plan, Shell, ô phóng to có badge) · Files View · Settings Page · Close/Stash/Delete Dialog · Toast.
- Token: giữ màu và font của `tokens.css` hiện tại (bản remote); lớp hình khối One UI là alias, không thêm màu trừ nền canvas và nền terminal nếu contrast đòi.
- Ràng buộc SRS giữ: Focus Outline 2px iris (FR-087); viền 2px ô Cần duyệt / Lỗi; Row Focus Mark; thứ tự Để dành · Phóng to · × (FR-103); Session Chooser giữa màn hình (FR-007); chữ trạng thái và dòng tô ≥ 4.5:1 (SRS-NFR-014) — đo lại trên canvas xám.
- Trạng thái cần vẽ (bước 7): như danh sách CR-016.

## Đã chốt cho CR-020 (2026-11-27)

- Bố cục: wireframe A · thẻ Sidebar 264px + thẻ từng ô bo 24px, hở 12px trên canvas (`oneui/design.html#final`). Folder là nhóm dòng trong thẻ Sidebar; "Folder khác (N)", "Để dành (N)" là subheader xám 13px. Session Row hai tầng 52px. Ô hẹp (lưới 3 cột) dùng tiêu đề hai tầng, View Switch xuống tầng dưới.
- Màu: v3 · icon tròn đặc + nhấn iris. Icon phiên 28px nền màu trạng thái, glyph đen (≥5.37); folder icon nền --accent. Chip trạng thái nền -bg chữ -foreground. View Switch mục đang xem, bong bóng prompt, nút gửi, "Phiên mới" dùng --primary. Approval Strip nền --approval-bg; Question/Plan card nền --accent; nút chữ chia vạch dọc. Ô Cần duyệt / Lỗi viền trong 2px; Focus Outline 2px --ring ngoài.
- Token: `tokens.css` giữ nguyên; `tokens-oneui.css` là lớp hình khối (canvas = --muted light / --background dark, surface = --background / --card). Canvas dark giữ #111111 (PO duyệt 2026-11-27, thẻ tách 1.07:1 bằng bo góc + hở).
- Hộp thoại: giữa màn hình, bo 26px, dim + blur một bậc (CR-020).
- Row Focus Mark: giữ dải iris 3px mép trái theo SRS (PO chốt ở GATE 1 của update-oneui-theme); vòng 2px quanh dòng trong `design.html` chỉ là bản vẽ. Chấm trạng thái 28px được SRS chấp nhận ở CR-021.
- Trạng thái: `#final`, `#chooser`, `#dialogs`, `#question`, `#composer-menus`, `#folder-menu`, `#views`, `#empty-no-folders`, `#empty-no-panes`, `#empty-chooser`, `#loading`, `#error`, `#dense-data`, `#maximized`, `#narrow`. Không vẽ No permission. Files View, Settings Page vẽ khi làm mục 44, 45.
- Chữ đề xuất ngoài Bảng nhãn SRS, cần PO xác nhận khi làm code: "Thêm folder để bắt đầu", "2 phiên cần bạn", "Không nhận ra màn hình Claude Code — chuyển sang Term để gõ".


## Phạm vi CR-027 · 6 thành phần theo agent-deck-remote (2026-12-10)

Nguồn: `product/agent-deck/BRD.md` (BO-06), `SRS.md` Baselined v1.24, CR-027, backlog mục 53, 64 và các mục Stopped Card / Status Pill / Account Card / Limit Card. Hướng vẽ (PO chọn 2026-12-10): **theo remote** — lấy bố cục và hành vi của `agent-deck-remote/web/src` làm gốc, khoác hình dáng One UI đã chốt ở CR-020.

- Nền tảng, người dùng: như CR-020 (Tauri 2, React/TS, macOS 14+ và Windows 11; nhãn tiếng Việt; một lập trình viên kiêm PO, dùng remote hằng ngày).
- Giá trị cốt lõi:
  1. Không sót phiên cần mình (BO-01) — Status Pill đếm Cần duyệt / Lỗi / Đang chạy ở đầu Sidebar; phiên bị ngắt không biến mất mà hiện Stopped Card.
  2. Dùng agent-deck local như remote (BO-06) — 6 thành phần nhìn và làm như bản remote người dùng đã quen.
  3. Biết sớm khi sắp hết hạn mức / máy quá tải — thanh Usage và thẻ Máy này đổi màu cảnh báo từ ngưỡng; hết hạn mức thì hẹn làm tiếp được bằng một nút.

| Thành phần | Vị trí (SRS) | Gốc remote | SRS-FR | Khác remote |
| --- | --- | --- | --- | --- |
| Stopped Card | Trong ô của phiên bị ngắt, thay nội dung ô | `pages/StoppedCard.tsx` | 028, 086, 194–196, 200 | Bỏ nút "Xem thay đổi" (CR-027 bỏ xem thay đổi code); bỏ "máy .26"; chỉ còn Bỏ khi mất folder / hội thoại |
| Status Pill | Đầu Sidebar, chỉ khi có phiên Cần duyệt / Lỗi / Đang chạy | `pages/StatusPills.tsx` | 202 | Không có pill → không hiện gì (remote hiện "N phiên") |
| Home Terminal | Panel đáy cửa sổ, bật bằng nút Terminal ở Sidebar | `pages/TerminalPanel.tsx` | 225–227 | Đáy cả cửa sổ, dưới Pane Grid (remote: dưới cột nội dung); cao 20–80%, nhớ qua lần mở |
| Account Card | Chân Sidebar | `pages/AccountCard.tsx`, `Usage.tsx`, `UsageBar.tsx` | 234, 241–244 | "Chưa có số liệu" khi chưa có báo cáo (remote ẩn) |
| Limit Card | Trong ô, ở Chat và Term, trên Composer | `chat/LimitCard.tsx` | 245–249 | Thêm dòng "Chưa gửi được, mở phiên để làm tiếp" (FR-249) |
| Thẻ Máy này | Trong Sidebar | `pages/MachineCard.tsx` | 250–252 | "Máy chủ" → "Máy này"; nhãn "Ổ C"; nhiệt độ thường "chưa có" trên Windows |

- Ràng buộc SRS giữ: thứ tự Để dành · Phóng to · × (FR-103); Focus Outline 2px iris; viền 2px ô Cần duyệt / Lỗi; ngưỡng cảnh báo Usage 80%, RAM / ổ đĩa 90%, CPU 85 °C; chữ ≥ 4.5:1 cả light/dark (SRS-NFR-014).
- Câu hỏi bố cục để wireframe trả lời: thẻ Máy này đặt trên hay dưới Account Card ở chân Sidebar; Sidebar thấp thì hai thẻ thu gọn thế nào; nút Terminal nằm đâu trong Sidebar.
- Trạng thái cần vẽ (bước 7): Stopped Card (bị ngắt · đang mở lại · không mở lại được · mở lại lỗi); Status Pill (không pill · đủ 3 pill · số lớn); Account Card (chưa có số liệu · ≥ 80% · danh sách profile); Limit Card (chưa hẹn · đã hẹn · gửi không được); Máy này (đủ số · "chưa có" · cảnh báo); Home Terminal (mở · đang khởi động · "Không khởi động được shell" · cao tối đa); cửa sổ hẹp; light. Không vẽ No permission (app một người dùng).

- Token (bước 4, chờ GATE 2): đi tay (hand route) — Home Terminal và các thanh % cần thứ kit không có, và kit chưa có token cho brand agent-deck. Giữ nguyên `tokens.css` + `tokens-oneui.css`, không thêm màu. Lấy 3 class của remote (`web/src/index.css`): `.account-card` = --foreground 6% trên surface (light #efefef · dark #262626), `.usage-track` = --foreground 12% (light #d6d6d6 · dark #3e3e3e), `.ctx-warn` = --approval-foreground.
- Contrast đo bằng script TOKENS.md › 5 (light / dark): chữ trên Account Card --foreground 14.17 / 13.04 · --muted-foreground 5.15 / 7.30 · chữ cảnh báo 9.89 / 9.88; pill Cần duyệt 10.47 / 10.26 · Lỗi 10.84 / 7.75 · Đang chạy (chữ --busy-foreground trên --muted) 5.51 / 7.57; Stopped Card chữ phụ 5.77 / 8.48, nút Mở lại 5.37. Hở: thanh fill --primary trên track dark 1.99 (iris-10 cũng chỉ 2.43); chấm Đang chạy light 2.86 trên --muted. Cả hai luôn có chữ / số đi kèm.
- Màu nhấn (PO yêu cầu 2026-12-10, sau GATE 2): --primary đổi iris → #fa82cc ở cả light và dark, giữ hex gốc (gần pink-dark-11, xa pink-9). Đề xuất ở `cr027/tokens-pink.css`, chỉ trang design nạp; app chưa đổi. Chữ trên nút đổi sang tối: #202020 7.08 light / #111111 8.21 dark (trắng chỉ 2.30). #fa82cc làm chữ trên surface light chỉ 2.24, nên chữ/icon màu nhấn dùng --accent-foreground pink-11 (5.15 trên surface, 4.57 trên --accent pink-3) · dark pink-dark-11 (8.32 / 7.49). --ring / --row-focus pink-9 light (4.02 trên surface, 3.57 trên --accent) · #fa82cc dark (7.64 / 6.88). Thanh % dùng --ring: light 2.84, dark 4.65 trên track. Rủi ro: ở dark, #fa82cc gần chữ Lỗi --error-foreground #ff9592.

## Đã chốt cho CR-027 · 6 thành phần (2026-12-10)

- Bố cục: A · Xếp chồng ở chân (y remote). Status Pill dưới tiêu đề Sidebar; chân Sidebar: Account Card → Máy này → hàng nút Terminal · Cài đặt. Stopped Card giữa ô (cuộn được khi ô thấp), Limit Card trên Composer, Home Terminal là thẻ dưới lưới ô (không phủ Sidebar), mặc định 35%.
- Màu: bản 2 · Tín hiệu vàng. Dòng vượt ngưỡng (Usage ≥ 80%, RAM / ổ ≥ 90%, CPU ≥ 85 °C) tô cả dòng --approval-bg, chữ + fill --approval-foreground. Limit Card nền --approval-bg viền --approval-border, nút viền --approval-foreground. Stopped Card dải đầu --muted "Bị ngắt · HH:mm"; Bỏ nền --muted, Mở lại --primary. Pill Đang chạy nền --muted. Thanh % fill --ring. Account / Máy này nền --foreground 6%, track 12% (class remote).
- Màu nhấn: #fa82cc thay iris (PO 2026-12-10) — `cr027/tokens-pink.css`, chép vào `tokens.css` khi làm code (app đang import file dùng chung). Chữ trên nút tối (#202020 / #111111).
- Còn hở (ghi trên trang): cửa sổ 640px chỉ thấy 1 dòng phiên; Home Terminal 80% che thẻ trong ô; lưới 4 ô mất tên ô; thanh % light 2.84, chấm Đang chạy light 2.86; ở dark #fa82cc gần chữ Lỗi #ff9592. Tương phản đo theo cặp token, chưa lấy mẫu pixel.
- Chữ đề xuất ngoài SRS, cần PO xác nhận khi làm code: "Đang mở lại…", "Không mở lại được", "Thử lại", "Sẽ làm tiếp lúc …", "Huỷ hẹn", "Thêm profile", "Đang mở shell…", "Đã dùng 80% hạn mức 5 giờ · đặt lại lúc …".
- Trạng thái: `cr027/design.html#final`, `#components`, `#empty`, `#loading`, `#error`, `#dense-data`, `#narrow`. Không vẽ No permission (app một người dùng).
