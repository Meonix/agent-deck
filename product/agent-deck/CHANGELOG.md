---
req-doc: changelog
slug: agent-deck
---
# CHANGELOG — agent-deck

## CR-001 — Xoá phiên, phóng to ô, gộp Status Board vào cột Sessions
Ngày: 2026-10-17
Yêu cầu: "1. thêm giúp tôi nút xóa session chat đối với một folder cụ thể 2. trong cửa sổ chat của một session cụ thể, cho tôi một button dùng để phóng to cửa sổ đó thành fullsize, lắp đầy space của cả cửa sổ ứng dụng. 3. tôi nghĩ nên ghép Status board vào cột Sessions bên trái và cho nó theo dạng thông báo kiểu đổi màu background item + badget cho đỡ chiếm diện tích."
Status: Approved (2026-10-17)
Ảnh hưởng:
- Xoá phiên: đụng ràng buộc BRD mục 8 "Chỉ đọc dữ liệu phiên của Claude Code trên máy, không sửa dữ liệu đó" và SRS-NFR-005 (archived: add-session-history → /dev-update); SRS-FR-004 (archived: add-workspace-list) giữ nguyên nghĩa; chưa có BR cho xoá phiên.
- Phóng to ô: thêm FR mới dưới BR-05 (mục 2.5); liên quan SRS-FR-021, SRS-FR-023, SRS-FR-024 (archived: add-session-pane, add-pane-split-layout).
- Gộp Status Board: SRS-FR-031, SRS-FR-032, SRS-FR-033, SRS-FR-034 (archived: add-status-board → /dev-update), SRS-FR-037 (archived: add-status-card-jump), SRS-FR-038, SRS-FR-039 (archived: add-status-latency-report, mốc "hiện trên bảng"); BR-06, BR-07 ("một bảng", "từ bảng trạng thái"); BO-01 (chỉ số "hiện trên bảng trạng thái"); SRS mục 1 Thuật ngữ, mục 3 Status Change Record, mục 7 Màn hình.
- Spec/code: openspec/specs/status-board, status-latency, session-history, workspace-list; src/App.tsx, src/components/BoardColumn.tsx, statusBoard.ts, WorkspaceSidebar.tsx, useSessionPanes.ts, src-tauri/src/hooks.rs, pane_status.rs, status_latency.rs.
- Thiết kế: design/agent-deck/brief.md, stories/Wireframe.stories.js, stories/render.js → /ux-design-ui.
Trả lời của PO (2026-10-17):
- Xoá phiên = chuyển phiên vào Thùng rác của hệ điều hành (khôi phục được), không xoá vĩnh viễn.
- Xoá từng phiên một, nút trên mỗi dòng của Session List, hỏi xác nhận trước.
- Phiên đang mở trong ô: hỏi xác nhận, kết thúc phiên, đóng ô, rồi mới chuyển vào Thùng rác.
- Phóng to: ô che cả cột trái và các ô khác; các ô khác vẫn chạy; tiêu đề ô phóng to có badge đếm phiên khác đang `Needs Approval` / `Error`, bấm badge thì thu nhỏ và tới phiên đó.
- Phiên ở folder khác: dòng folder đổi màu nền theo trạng thái gấp nhất + badge đếm.
- Dòng phiên: tiêu đề + badge trạng thái; khi `Needs Approval` / `Error` thêm dòng phụ "giờ · lý do".

Diff đề xuất:

Phiên bản: BRD v1.0 → v2.0 (đổi chỉ số BO-01: "hiện trên bảng trạng thái" → "hiện dấu báo trạng thái"; ngưỡng ≤ 3 giây giữ nguyên). SRS v1.0 → v1.1.
SRS-ID dưới BO-01 (qua BR-05, BR-06, BR-07): SRS-FR-021, SRS-FR-022, SRS-FR-023, SRS-FR-024, SRS-FR-025, SRS-FR-026, SRS-FR-027, SRS-FR-028, SRS-FR-029, SRS-FR-030, SRS-FR-031, SRS-FR-032, SRS-FR-033, SRS-FR-034, SRS-FR-035, SRS-FR-036, SRS-FR-037, SRS-FR-038, SRS-FR-039, SRS-NFR-001, SRS-NFR-002, SRS-NFR-008. Trong đó chỉ SRS-FR-031, SRS-FR-032, SRS-FR-033, SRS-FR-034, SRS-FR-037, SRS-FR-038, SRS-FR-039 đổi chữ; còn lại giữ nguyên.

BRD:
- BO-01 chỉ số. Trước: "…đến lúc phiên đó hiện trên bảng trạng thái". Sau: "…đến lúc phiên đó hiện dấu báo trạng thái trong app (dòng phiên, dòng folder, hoặc badge của ô phóng to)".
- BR-05. Trước: "…chia ô ngang và dọc, thao tác đầy đủ như trong terminal thường". Sau: "…chia ô ngang và dọc, phóng to một ô ra cả cửa sổ, thao tác đầy đủ như trong terminal thường".
- BR-06. Trước: "Người dùng thấy trên một bảng phiên nào đang chạy, phiên nào cần duyệt, phiên nào lỗi". Sau: "Người dùng thấy ngay trên danh sách folder và danh sách phiên phiên nào đang chạy, phiên nào cần duyệt, phiên nào lỗi".
- BR-07. Trước: "Từ bảng trạng thái, người dùng chuyển thẳng tới ô của phiên đó". Sau: "Từ dấu báo trạng thái, người dùng chuyển thẳng tới ô của phiên đó".
- BR-08 mới: "Người dùng xoá một phiên cũ của folder bằng cách chuyển nó vào Thùng rác" · BO-02 · Should.
- Mục 8 ràng buộc. Trước: "Chỉ đọc dữ liệu phiên của Claude Code trên máy, không sửa dữ liệu đó." Sau: "Không sửa dữ liệu phiên của Claude Code trên máy; chỉ được chuyển cả một phiên vào Thùng rác khi người dùng chọn xoá phiên đó (BR-08)."
- Mục 1, mục 5, mục 7 bước 5–6, mục 11: "bảng trạng thái" → "dấu báo trạng thái ở cột trái".

SRS — đổi:
- Thuật ngữ: bỏ "Status Board"; thêm "Status Highlight — màu nền + badge trạng thái trên dòng phiên, dòng folder, và badge trên tiêu đề ô phóng to"; thêm "Maximized Pane — ô đang phóng to ra cả cửa sổ".
- SRS-FR-031 — Deleted (CR-001). Không còn bảng ba cột.
- SRS-FR-032. Trước: "…shall show a card for that session in the column of that state." Sau: "While a session open in a pane is in the state `Running`, `Needs Approval` or `Error`, the system shall show the Status Highlight of that state on the row of that session in the session list." Ví dụ: ô 1 `Running`, ô 2 `Needs Approval`, ô 3 `Idle`, cùng folder đang chọn → dòng 1 nền Running + badge "Running", dòng 2 nền Needs Approval + badge "Needs Approval", dòng 3 không tô. Ví dụ âm: `npm test` fail rồi Claude Code tự sửa tiếp → dòng vẫn Running (RULE-06).
- SRS-FR-033. Trước: "…show on each card the workspace name, the session title, the time the session entered its current state, and the reason of that state." Sau: "While a session row shows the Status Highlight of `Needs Approval` or `Error`, the system shall show below the session title the time the session entered that state and the reason of that state." Ví dụ: dòng "Scaffold Tauri app" badge "Needs Approval", dòng phụ "14:02 · Edit src/main.rs". Ví dụ âm: dòng `Running` → không có dòng phụ.
- SRS-FR-034. Trước: "…shall update the Status Board within 3 seconds." Sau: "When a session open in a pane changes state, the system shall update every Status Highlight of that session within 3 seconds."
- SRS-FR-037. Trước: "When the user clicks a card on the Status Board, …" Sau: "When the user clicks a session row that shows a Status Highlight, the system shall move keyboard focus to the pane of that session."
- SRS-FR-038. Trước: "…and the time the Status Board showed it." Sau: "…and the time the Status Highlight showed it."
- SRS-FR-039. Trước: "…that appeared on the Status Board within 3 seconds." Sau: "…whose Status Highlight appeared within 3 seconds."
- SRS-NFR-005. Trước: "The system shall not modify any Claude Code session history on the machine." Sau: "The system shall not modify any Claude Code session history on the machine other than moving a session the user deletes to the operating system's trash." Ví dụ âm: bỏ workspace, resume, đóng ô → không file nào bị sửa hay xoá.
- Mục 2.6, 2.7: viết lại luồng theo Status Highlight. Mục 3: Session "(chỉ đọc …)" → "(chỉ đọc, trừ xoá vào Thùng rác theo SRS-FR-047)"; Status Change Record "Lúc hiện trên bảng" → "Lúc hiện Status Highlight". Mục 7: bỏ dòng "Status Board"; Workspace List thêm SRS-FR-040; Session List thêm SRS-FR-032, SRS-FR-033, SRS-FR-037, SRS-FR-047, SRS-FR-048, SRS-FR-049, SRS-FR-050; Pane Grid thêm SRS-FR-041, SRS-FR-042, SRS-FR-043, SRS-FR-044, SRS-FR-045, SRS-FR-046. Mục 12 dựng lại bằng grep.

SRS — mới:
- SRS-FR-040 — Workspace status (BR-06, Test): "While at least one session of a workspace open in a pane is `Running`, `Needs Approval` or `Error`, the system shall show on that workspace's row the Status Highlight of its most urgent state and the number of its sessions in that state." Thứ tự gấp: `Error` > `Needs Approval` > `Running`. Ví dụ: `mokairo` có 1 phiên `Error`, 2 phiên `Running` → dòng `mokairo` nền Error, badge "1". Ví dụ âm: mọi phiên `Idle` → dòng không tô.
- SRS-FR-041 — Maximize pane (BR-05, Demo): "When the user chooses Maximize on a pane, the system shall show that pane over the whole application window below the title bar, covering the Workspace List, the session list and the other panes." Giải thích: các ô khác vẫn chạy, không kết thúc phiên nào. Ví dụ: 3 ô, phóng to ô 2 → chỉ thấy ô 2; ô 1 và ô 3 vẫn `Running`.
- SRS-FR-042 — Restore pane (BR-05, Demo): "When the user chooses Restore on the Maximized Pane, the system shall show the previous layout with the same pane sizes." Ví dụ: chia 30/70, phóng to rồi Restore → vẫn 30/70.
- SRS-FR-043 — Reflow on maximize (BR-05, Demo): "When a pane is maximized or restored, the system shall fit the session's terminal content to the new pane size." (theo SRS-FR-024)
- SRS-FR-044 — Maximized pane status badge (BR-06, Test): "While a pane is maximized and at least one other session open in a pane is `Needs Approval` or `Error`, the system shall show in the header of the Maximized Pane a badge with the number of those sessions." Badge màu `Error` nếu có ít nhất một phiên `Error`, còn lại màu `Needs Approval`. Ví dụ: phóng to ô 1, ô 3 sang `Needs Approval` lúc 14:02:00 → tiêu đề ô 1 có badge "1" trước 14:02:03. Ví dụ âm: các ô khác chỉ `Running` → không badge.
- SRS-FR-045 — Jump from the maximized badge (BR-07, Demo): "When the user clicks the status badge of the Maximized Pane, the system shall restore the layout and move keyboard focus to the pane of the most urgent other session." Gấp nhất: `Error` trước `Needs Approval`; cùng trạng thái thì phiên vào trạng thái sớm nhất.
- SRS-FR-046 — Restore before a new pane (BR-05, Test): "If a new pane opens while a pane is maximized, then the system shall restore the layout before placing the new pane." Ví dụ: đang phóng to ô 1, bấm Split Right trên ô 1 → bố cục cũ hiện lại, ô mới nằm bên phải ô 1.
- SRS-FR-047 — Delete a session (BR-08, Test): "When the user confirms deleting a session, the system shall move that session's history to the operating system's trash and remove the session from the session list." Ví dụ: xoá "Scaffold Tauri app" → dòng biến mất; khôi phục từ Trash rồi chọn lại folder → thấy lại phiên.
- SRS-FR-048 — Confirm deleting a session (BR-08, Test): "When the user chooses Delete on a session row, the system shall ask "Move "<title>" to Trash?" before deleting." Ví dụ âm: chọn Cancel → phiên vẫn còn, không file nào bị chuyển.
- SRS-FR-049 — Delete an open session (BR-08, Test): "If the user confirms deleting a session that is open in a pane, then the system shall end that session and close its pane before moving its history to the trash." Giải thích: câu xác nhận đổi thành "Close "<title>" and move it to Trash?". Ví dụ: phiên `Running` ở ô 2, xoá + đồng ý → ô 2 đóng, phiên kết thúc, rồi vào Thùng rác.
- SRS-FR-050 — Report delete failure (BR-08, Test): "If a session's history cannot be moved to the trash, then the system shall keep that session in the session list and show the message "Session could not be deleted"." Ví dụ âm: file bị khoá quyền ghi → phiên vẫn còn, hiện thông báo.

Backlog — thêm (áp sau GATE CR):
- 9 · Báo trạng thái ở cột trái thay Status Board · update-status-highlight · SRS-FR-031, SRS-FR-032, SRS-FR-033, SRS-FR-034, SRS-FR-037, SRS-FR-038, SRS-FR-039, SRS-FR-040 · phụ thuộc 3, 4, 8 · Must; đổi hành vi đã archived → /dev-update.
- 10 · Phóng to một ô · add-pane-maximize · SRS-FR-041, SRS-FR-042, SRS-FR-043, SRS-FR-044, SRS-FR-045, SRS-FR-046 · phụ thuộc 7, 9 · Should; badge dùng Status Highlight của mục 9.
- 11 · Xoá phiên vào Thùng rác · add-session-delete · SRS-FR-047, SRS-FR-048, SRS-FR-049, SRS-FR-050, SRS-NFR-005 · phụ thuộc 5 · Should.

Thiết kế: design/agent-deck/ (brief.md, Wireframe.stories.js, render.js) còn vẽ Status Board 3 cột → /ux-design-ui cập nhật wireframe trước khi code mục 9 và 10. Không sửa ở CR này.

Việc tiếp theo: /ux-design-ui (cột trái có Status Highlight, ô phóng to) → /dev-update add-status-board (mục 9) → /dev-feature add-pane-maximize (mục 10) → /dev-feature add-session-delete (mục 11).

## CR-002 — Tách "Active Sessions" ở cột trái, lịch sử phiên sang khung phải
Ngày: 2026-10-17
Yêu cầu: "1. update tính năng hiển thị "Sessions" sang tên là "Active Sessions" nghĩa là các Session đang chạy còn history thì sẽ hiển thị bên phải khi mà user chọn/click vào folder. 2. màu của section tôi nghĩ nên thêm màu hoặc border color để phân biệt 2 section khác nhau. 2 màu này tuyệt đối không dùng màu hight contrast"
Status: Approved (2026-10-17)
Ảnh hưởng:
- Lịch sử phiên: SRS-FR-007, SRS-FR-008, SRS-FR-009, SRS-FR-010, SRS-FR-011, SRS-FR-012, SRS-NFR-003 (archived: add-session-history → /dev-update); "session list" đổi chỗ hiện.
- Dùng "session list": SRS-FR-013 (archived: add-session-resume), SRS-FR-019 (archived: add-session-pane), SRS-FR-032, SRS-FR-033, SRS-FR-037 (archived: update-status-highlight), SRS-FR-047, SRS-FR-048, SRS-FR-049, SRS-FR-050 (archived: add-session-delete).
- Phóng to: SRS-FR-041 "covering the Workspace List, the session list and the other panes" (archived: add-pane-maximize). Ghi chú: lần trước nói nhầm SRS-FR-043; SRS-FR-043 là reflow, không đổi.
- SRS mục 1 Thuật ngữ (Session History), mục 2.1 luồng chính bước 3, mục 2.2, mục 7 Màn hình. BRD: BR-06 ("danh sách phiên") → sửa chữ; BR-02 không nói vị trí → không đổi.
- Spec/code: openspec/specs/session-history, session-resume, pane-layout, status-board; src/App.tsx, src/components/WorkspaceSidebar.tsx, useSessionList.ts, sessionList.ts.
- Thiết kế: design/agent-deck/brief.md mục Cửa sổ chính, stories/WireframeCr001 → /ux-design-ui (màu hai section).
Trả lời của PO (2026-10-17):
- Active Sessions liệt kê phiên đang mở trong ô của mọi folder, mỗi dòng ghi tên folder.
- Lịch sử phiên hiện ở một cột riêng giữa cột trái và các ô (các ô hẹp lại, terminal fit lại); đóng bằng nút × hoặc bấm lại folder đang chọn.
- Active Sessions giữ trạng thái: Status Highlight, dòng phụ "giờ · lý do", bấm dòng bất kỳ để tới ô. Khung lịch sử giữ quản lý: New Session, Resume, Delete, nhãn `Live`, không tô trạng thái.
- Active Sessions xếp gấp trước (`Error` > `Needs Approval` > `Running` > `Idle` > `Ended`), cùng trạng thái thì phiên vào trạng thái sớm nhất ở trên; rỗng → "No active sessions".
- Hai section có màu là Folders và Active Sessions ở cột trái. Ngưỡng: nền mỗi section so với nền cột trái ≤ 1.25:1, chữ trên nền đó ≥ 4.5:1, cả light và dark.

Diff đề xuất:

Phiên bản: BRD v2.0 → v2.1 (sửa BR-06; không đụng BO). SRS v1.1 → v1.2.

BRD:
- BR-06. Trước: "Người dùng thấy ngay trên danh sách folder và danh sách phiên phiên nào đang chạy, phiên nào cần duyệt, phiên nào lỗi". Sau: "Người dùng thấy ngay trên danh sách folder và danh sách phiên đang mở phiên nào đang chạy, phiên nào cần duyệt, phiên nào lỗi".

SRS — đổi:
- Thuật ngữ: thêm "Active Sessions — section ở cột trái, liệt kê mọi phiên đang mở trong ô của mọi workspace"; thêm "Session History Panel — cột nằm giữa cột trái và các ô, hiện Session History của workspace đang chọn"; Status Highlight "trên dòng phiên…" → "trên dòng của Active Sessions…".
- Mục 2.1 luồng chính bước 3. Trước: "lịch sử phiên của nó hiện ra (2.2)". Sau: "Session History Panel mở ra với lịch sử phiên của nó (2.2)".
- Mục 2.2 luồng: bước 2 "liệt kê trong Session History Panel"; thêm A3 người dùng đóng khung → SRS-FR-054.
- SRS-FR-007. Trước: "When the user selects a workspace, the system shall list every Claude Code session that belongs to that workspace per RULE-02." Sau: "When the user selects a workspace, the system shall open the Session History Panel listing every Claude Code session that belongs to that workspace per RULE-02." Ví dụ: chọn `agent-deck` có 3 phiên → khung bên phải cột trái mở, 3 dòng; các ô hẹp lại, terminal fit theo SRS-FR-024.
- SRS-FR-008, SRS-FR-009, SRS-FR-010, SRS-FR-011, SRS-FR-012, SRS-FR-013, SRS-FR-019, SRS-FR-047, SRS-FR-050, SRS-NFR-003: "the session list" → "the Session History Panel"; nghĩa khác giữ nguyên.
- SRS-FR-012 thêm Ví dụ âm: dòng `Live` trong Session History Panel không có Status Highlight.
- SRS-FR-048. Trước: "When the user chooses Delete on a session row, …". Sau: "When the user chooses Delete on a row of the Session History Panel, …".
- SRS-FR-032. Trước: "…on the row of that session in the session list." Sau: "…on the row of that session in Active Sessions." Ví dụ: `agent-deck` ô 1 `Running`, `mokairo` ô 2 `Needs Approval`, ô 3 `Idle` → dòng ô 2 nền Needs Approval, dòng ô 1 nền Running, dòng ô 3 không tô, bất kể folder nào đang chọn.
- SRS-FR-037. Trước: "When the user clicks a session row that shows a Status Highlight, …". Sau: "When the user clicks a row in Active Sessions, the system shall move keyboard focus to the pane of that session." Tên: "Jump to pane from Active Sessions". Ví dụ âm mới: bấm dòng `Idle` → vẫn tới ô đó.
- SRS-FR-041. Trước: "…covering the Workspace List, the session list and the other panes." Sau: "…covering the Workspace List, Active Sessions, the Session History Panel and the other panes."
- Mục 2.6 bước 3, mục 2.7 bước 1, mục 2.9 bước 1: theo tên mới. Mục 7: "Session List" tách thành "Active Sessions" (SRS-FR-032, SRS-FR-033, SRS-FR-034, SRS-FR-037, SRS-FR-038, SRS-FR-051, SRS-FR-052, SRS-FR-053, SRS-NFR-009) và "Session History Panel" (SRS-FR-007 … SRS-FR-013, SRS-FR-016, SRS-FR-018, SRS-FR-019, SRS-FR-020, SRS-FR-047 … SRS-FR-050, SRS-FR-054, SRS-NFR-003); Workspace List thêm SRS-NFR-009. Mục 11: SRS-FR-001 đến SRS-FR-054, SRS-NFR-001 đến SRS-NFR-009. Mục 12 dựng lại bằng grep.
- SRS-FR-033, SRS-FR-040, SRS-FR-043, SRS-FR-044: không đổi.

SRS — mới:
- SRS-FR-051 — List active sessions (BR-06, Test): "The system shall list in Active Sessions every session open in a pane across all workspaces, with its title and its workspace name." Ví dụ: `agent-deck` có 1 ô, `mokairo` có 1 ô → Active Sessions 2 dòng "Scaffold Tauri app · agent-deck", "Fix login bug · mokairo". Ví dụ âm: phiên cũ không mở trong ô → không có trong Active Sessions.
- SRS-FR-052 — Order active sessions (BR-06, Test): "The system shall order Active Sessions by state urgency, `Error`, `Needs Approval`, `Running`, `Idle`, `Ended`, and within one state by the time the session entered that state, earliest first." Ví dụ: ô 1 `Running` từ 14:00, ô 2 `Error` từ 14:05, ô 3 `Needs Approval` từ 14:03 → thứ tự ô 2, ô 3, ô 1.
- SRS-FR-053 — Empty active sessions (BR-06, Test): "While no session is open in a pane, the system shall show the message "No active sessions" in Active Sessions." Ví dụ âm: mở app, chưa mở ô nào → hiện "No active sessions".
- SRS-FR-054 — Close the Session History Panel (BR-02, Test): "When the user chooses Close on the Session History Panel or clicks the selected workspace again, the system shall hide the Session History Panel." Giải thích: các ô rộng ra, terminal fit lại (SRS-FR-024); bấm folder lần nữa thì mở lại (SRS-FR-007). Ví dụ: khung `agent-deck` đang mở, bấm lại `agent-deck` → khung đóng.
- SRS-NFR-009 — Sidebar section tints (BR-06, Analysis): "The system shall give the Workspace List section and the Active Sessions section two different background tints, each with a contrast ratio of at most 1.25:1 against the sidebar background and a text contrast of at least 4.5:1, in both light and dark themes." Ví dụ âm: nền section 1.6:1 so với nền cột trái → không đạt.

Backlog — thêm (áp sau GATE CR):
- 12 · Tách Active Sessions ở cột trái, lịch sử phiên sang khung phải · update-active-sessions · SRS-FR-007, SRS-FR-008, SRS-FR-009, SRS-FR-010, SRS-FR-011, SRS-FR-012, SRS-FR-013, SRS-FR-019, SRS-FR-032, SRS-FR-037, SRS-FR-041, SRS-FR-047, SRS-FR-048, SRS-FR-050, SRS-FR-051, SRS-FR-052, SRS-FR-053, SRS-FR-054, SRS-NFR-003, SRS-NFR-009 · phụ thuộc 5, 6, 9, 10, 11 · Should; CR-002, đổi hành vi đã archived của mục 5, 6, 9, 10, 11 → /dev-update.

Thiết kế: design/agent-deck/brief.md, stories (wireframe cột trái + Session History Panel, hai tint) → /ux-design-ui. Không sửa ở CR này.

Việc tiếp theo: /ux-design-ui (Active Sessions, Session History Panel, hai tint) → /dev-update add-session-history (mục 12).

## CR-003 — Terminal phụ dưới mỗi ô phiên
Ngày: 2026-10-17
Yêu cầu: "thêm một nút trên các session window mục đích dùng để mở thêm một cửa sổ chạy terminal (không chạy claude) bên dưới, cửa sổ này có thể ẩn đi để chạy ngầm."
Status: Approved (2026-10-17)
Ảnh hưởng:
- BR-05 (chưa có terminal không chạy Claude Code); SRS mục 1 Thuật ngữ "Pane — chạy đúng một phiên", mục 2.5, mục 3 Pane, mục 7 Pane Grid, mục 10 "Claude Code là agent duy nhất" (shell không phải agent, giữ nguyên).
- SRS-FR-029 "Close pane ends its session", giải thích "không để phiên chạy ngầm không ai thấy" (archived: add-session-pane → /dev-update nếu đổi nghĩa); SRS-FR-027 xác nhận đóng ô bận; SRS-FR-030 tiêu đề ô; SRS-FR-024, SRS-FR-041, SRS-FR-043 (fit lại khi ô đổi khổ / phóng to); SRS-NFR-001 số ô chạy cùng lúc.
- Spec/code: openspec/specs/session-pane, pane-layout; src/components/TerminalPane.tsx, PaneGrid.tsx, useSessionPanes.ts, paneTree.ts; src-tauri/src/pty/, panes.rs, pane_commands.rs, launcher.rs.
- Thiết kế: design/agent-deck/design.html, brief.md (tiêu đề ô, khu terminal phụ) → /ux-design-ui.
Trả lời của PO (2026-10-17):
- Terminal phụ gắn với ô: ẩn thì nút Shell trên tiêu đề ô có chấm báo đang chạy; đóng ô thì kết thúc luôn shell, hỏi xác nhận nếu shell đang chạy một lệnh. SRS-FR-029 giữ nguyên nghĩa, thêm FR mới cho shell.
- Mỗi ô tối đa 1 terminal phụ, nằm dưới phiên Claude Code trong cùng ô, mặc định cao 30% ô, có vách kéo đổi chiều cao; bấm nút lần nữa thì ẩn/hiện.
- Shell mặc định của máy (macOS: shell đăng nhập của người dùng; Windows: PowerShell), mở ở folder của workspace. Phiên Claude Code kết thúc thì shell vẫn chạy tới khi đóng ô. Shell tự thoát thì khu terminal phụ đóng; bấm nút lại thì mở shell mới.

Diff đề xuất:

Phiên bản: BRD v2.1 → v2.2 (sửa BR-05; không đụng BO). SRS v1.2 → v1.3.

BRD:
- BR-05. Trước: "…chia ô ngang và dọc, phóng to một ô ra cả cửa sổ, thao tác đầy đủ như trong terminal thường". Sau: "…chia ô ngang và dọc, phóng to một ô ra cả cửa sổ, mở một terminal thường dưới phiên trong cùng ô và ẩn nó đi mà vẫn chạy, thao tác đầy đủ như trong terminal thường".
- Mục 5 Trong phạm vi: thêm "Một terminal thường (không chạy Claude Code) dưới mỗi phiên, ẩn đi được mà vẫn chạy."
- Mục 13 log phỏng vấn: thêm dòng CR-003.

SRS — đổi:
- Thuật ngữ. Pane trước: "Một ô trong cửa sổ, chạy đúng một phiên". Sau: "Một ô trong cửa sổ, chạy đúng một phiên, kèm tối đa một Pane Shell". Thêm "Pane Shell — terminal chạy shell mặc định của hệ điều hành (không chạy Claude Code), nằm dưới phiên trong cùng ô; không có trạng thái, không có trong Active Sessions".
- Mục 2.10 mới "Terminal phụ trong ô": luồng chính 1. bấm Shell trên tiêu đề ô → SRS-FR-055; 2. gõ lệnh; 3. bấm Shell để ẩn → SRS-FR-056, SRS-FR-058; 4. bấm lại để hiện → SRS-FR-057. A1 kéo vách → SRS-FR-059, SRS-FR-060; A2 gõ `exit` → SRS-FR-061; A3 phiên Claude Code kết thúc → SRS-FR-064; E1 đóng ô khi shell đang chạy lệnh → SRS-FR-063; E2 shell không khởi động được → SRS-FR-065.
- Mục 3 Pane: thêm trường "Pane Shell · có/không, ẩn/hiện, chiều cao · Không bắt buộc · Tối đa một mỗi ô (SRS-FR-055); không giữ lại giữa các lần mở app".
- Mục 6: thêm dòng "Shell mặc định của hệ điều hành · Nhận phím, trả nội dung hiển thị · Khi mở Pane Shell (SRS-FR-055) · Không khởi động được → SRS-FR-065".
- Mục 7 Pane Grid: thêm SRS-FR-055, SRS-FR-056, SRS-FR-057, SRS-FR-058, SRS-FR-059, SRS-FR-060, SRS-FR-061, SRS-FR-062, SRS-FR-063, SRS-FR-064, SRS-FR-065. Mục 11: SRS-FR-001 đến SRS-FR-065. Mục 12 dựng lại bằng grep.
- SRS-FR-027, SRS-FR-029, SRS-FR-030, SRS-FR-041, SRS-NFR-001: không đổi chữ (SRS-FR-029 vẫn chỉ nói phiên Claude Code; shell có FR riêng SRS-FR-062).

SRS — mới (mọi FR Nguồn: BR-05, Ưu tiên: Should):
- SRS-FR-055 — Open the pane shell (Demo): "When the user chooses Shell on a pane that has no Pane Shell, the system shall open a Pane Shell below the session in that pane, running the operating system's default shell in the workspace folder." Giải thích: mặc định cao 30% ô; phiên Claude Code chiếm phần còn lại. Ví dụ: ô "agent-deck · Scaffold Tauri app", bấm Shell → khu dưới hiện prompt ở folder `agent-deck`, gõ `pwd` ra đường dẫn folder đó.
- SRS-FR-056 — Hide the pane shell (Test): "When the user chooses Shell on a pane whose Pane Shell is visible, the system shall hide the Pane Shell and keep its process running." Ví dụ: shell đang chạy `npm run dev`, bấm Shell → khu dưới biến mất, phiên Claude Code chiếm cả ô, server vẫn trả lời ở `localhost:1420`.
- SRS-FR-057 — Show the pane shell again (Demo): "When the user chooses Shell on a pane whose Pane Shell is hidden, the system shall show the Pane Shell with its previous output and height." Ví dụ: ẩn lúc cao 40% ô, bấm lại → hiện cao 40%, thấy log `npm run dev` in ra trong lúc ẩn.
- SRS-FR-058 — Hidden shell marker (Test): "While a pane's Pane Shell is hidden, the system shall show a running marker on that pane's Shell button." Giải thích: thay cho lời giải thích của SRS-FR-029, shell ẩn vẫn có người thấy. Ví dụ âm: ô chưa mở shell, hoặc shell đang hiện → nút Shell không có chấm.
- SRS-FR-059 — Resize the pane shell (Demo): "When the user drags the divider between the session and the Pane Shell, the system shall resize both to follow the divider." Ví dụ: kéo vách lên 100 px → shell cao thêm, phần Claude Code thấp đi tương ứng.
- SRS-FR-060 — Reflow the pane shell (Demo): "When the Pane Shell changes size, the system shall fit the Pane Shell's content to its new size." Giải thích: gồm kéo vách, đổi khổ ô (SRS-FR-023), phóng to/thu về (SRS-FR-041, SRS-FR-042); phần phiên Claude Code vẫn theo SRS-FR-024. Ví dụ: phóng to ô đang hiện shell chạy `htop` → `htop` vẽ lại vừa khổ mới.
- SRS-FR-061 — Shell exits (Test): "When the Pane Shell's process exits, the system shall close the Pane Shell." Ví dụ: gõ `exit` → khu dưới đóng, phiên Claude Code chiếm cả ô, nút Shell không chấm; bấm Shell lại → shell mới, không còn nội dung cũ.
- SRS-FR-062 — Close pane ends its shell (Test): "When the user closes a pane, the system shall end the Pane Shell process of that pane." Giải thích: đúng cả khi shell đang ẩn; cũng áp khi ô đóng vì xoá phiên (SRS-FR-049). Ví dụ: shell ẩn chạy `npm run dev`, đóng ô và xác nhận → `localhost:1420` ngừng trả lời.
- SRS-FR-063 — Confirm closing a pane with a busy shell (Test): "If the user closes a pane whose Pane Shell is running a command, then the system shall ask for confirmation before closing that pane." Giải thích: "đang chạy một lệnh" = shell không đứng ở dấu nhắc chờ lệnh. Ô vừa bận theo SRS-FR-027 vừa có shell bận → chỉ một hộp xác nhận. Ví dụ: phiên `Idle`, shell ẩn chạy `npm run dev`, bấm đóng → hộp "A command is still running in the shell. Close anyway?"; chọn Cancel → ô và shell vẫn chạy. Ví dụ âm: shell đứng ở dấu nhắc, phiên `Idle` → đóng không hỏi.
- SRS-FR-064 — Shell outlives the session (Test): "While the session in a pane has ended, the system shall keep that pane's Pane Shell running." Ví dụ: gõ `/exit` trong Claude Code → phần trên hiện "Session ended" (SRS-FR-028), shell vẫn chạy `npm run dev`.
- SRS-FR-065 — Report shell start failure (Test): "If the Pane Shell cannot start, then the system shall show the message "Shell could not start" in that pane and keep the session running." Ví dụ âm: shell mặc định không chạy được → ô hiện thông báo, phiên Claude Code vẫn `Running`, nút Shell không chấm.

Ngoài phạm vi CR này: nhiều shell / tab shell trong một ô; giữ shell hay nội dung shell qua lần mở app; trạng thái hay Status Highlight cho shell; chọn shell khác shell mặc định.

Backlog — thêm (áp sau GATE CR):
- 13 · Terminal phụ dưới mỗi ô · add-pane-shell · SRS-FR-055, SRS-FR-056, SRS-FR-057, SRS-FR-058, SRS-FR-059, SRS-FR-060, SRS-FR-061, SRS-FR-062, SRS-FR-063, SRS-FR-064, SRS-FR-065 · phụ thuộc 7, 10 · Should; CR-003; chỉ thêm FR mới, không đổi hành vi đã archived → /dev-feature.

Thiết kế: design/agent-deck/design.html chưa có nút Shell và khu shell trong ô → /ux-design-ui bổ sung trước khi code mục 13. Không sửa ở CR này.

Việc tiếp theo: /ux-design-ui (nút Shell + chấm, khu shell + vách kéo) → /dev-feature add-pane-shell (mục 13).

## CR-004 — Nhấp đúp phóng to ô, phóng/thu cỡ chữ, xoá nhiều phiên cùng lúc
Ngày: 2026-10-18
Yêu cầu: "1. khi double click vào sesions chat thì nó sẽ tự mở rộng cửa sổ ra full màng hình, tương tự như nút phóng to hiện tại 2. với phần text size của tất cả các text trong màng hình tôi cũng muốn có thể cho phép phóng to hay thu nhỏ bằng tổ hợp phím tắt "Crtl +" và "Crtl -" 3. cho phép user tick chọn nhiều sesion cũ trong history để chọn cho mục đích xóa (chức năng xóa history session hàng loạt)." — gộp cả 3 vào một CR.
Status: Approved (2026-10-18)
Ảnh hưởng:
- Nhấp đúp phóng to: BR-05 đã có "phóng to một ô ra cả cửa sổ", không đổi chữ; SRS-FR-041, SRS-FR-042, SRS-FR-043 (archived: add-pane-maximize) giữ nguyên nghĩa, FR mới gọi lại chúng; SRS-FR-025 (nhấp đúp trong terminal để bôi đen một từ) phải giữ nguyên; SRS-FR-030 tiêu đề ô.
- Cỡ chữ: chưa có BR, BR-05 gần nhất (làm việc trong một cửa sổ, thao tác như terminal thường); SRS-FR-024 fit terminal theo khổ ô (trigger khác, cần FR riêng); SRS-NFR-009 tương phản không đổi; SRS mục 3 chưa có dữ liệu cài đặt app.
- Xoá nhiều phiên: BR-08 "xoá một phiên cũ", log phỏng vấn BRD 2026-10-17 "từng phiên một"; SRS-FR-047, SRS-FR-048, SRS-FR-049, SRS-FR-050 (archived: add-session-delete, update-active-sessions) giữ nguyên nghĩa; SRS-NFR-005 giữ nguyên chữ.
- Spec/code: openspec/specs/pane-layout, session-history, app-shell; src/components/PaneGrid.tsx, TerminalPane.tsx, PaneShell.tsx, xtermAdapter.ts, SessionHistoryPanel.tsx, App.tsx, src/index.css; src/api/sessions.ts; src-tauri/src/session_trash.rs.
- Thiết kế: design/agent-deck/design.html chưa có checkbox trên dòng history và thanh "Delete selected" → /ux-design-ui. Nhấp đúp và cỡ chữ không cần thiết kế mới.
Trả lời của PO (2026-10-18):
- Nhấp đúp chỉ trên tiêu đề ô, bật/tắt: ô thường → phóng to; ô đang phóng to → thu về. Vùng terminal vẫn nhấp đúp để bôi đen một từ.
- Phím tắt: macOS Cmd, Windows Ctrl (Cmd/Ctrl + to, − nhỏ, 0 về 100%). Ctrl trên macOS vẫn tới terminal.
- Cỡ chữ: mỗi lần ±10%, từ 50% tới 200%, mặc định 100%; giữ lại giữa các lần mở app; áp cho mọi chữ trong cửa sổ (cột trái, Session History Panel, tiêu đề ô, terminal phiên, Pane Shell).
- Xoá nhiều: checkbox trên mỗi dòng history; tick ≥ 1 thì hiện "Delete selected (n)" và "Select all"; một hộp xác nhận cho cả nhóm; phiên đang mở thì đóng ô trước; phiên nào không chuyển được thì giữ lại và báo "k of n sessions deleted"; đổi folder hoặc đóng khung thì bỏ chọn. Nút Delete trên từng dòng giữ nguyên.

Diff đề xuất:

Phiên bản: BRD v2.2 → v2.3 (sửa BR-05, BR-08; không đụng BO). SRS v1.3 → v1.4.

BRD:
- BR-05. Trước: "…mở một terminal thường dưới phiên trong cùng ô và ẩn nó đi mà vẫn chạy, thao tác đầy đủ như trong terminal thường". Sau: "…mở một terminal thường dưới phiên trong cùng ô và ẩn nó đi mà vẫn chạy, phóng to hoặc thu nhỏ cỡ chữ của cả cửa sổ bằng phím tắt, thao tác đầy đủ như trong terminal thường".
- BR-08. Trước: "Người dùng xoá một phiên cũ của folder bằng cách chuyển nó vào Thùng rác". Sau: "Người dùng xoá một hoặc nhiều phiên cũ của folder cùng lúc bằng cách chuyển chúng vào Thùng rác".
- Mục 5 Trong phạm vi: "Xoá phiên cũ vào Thùng rác." → "Xoá một hoặc nhiều phiên cũ vào Thùng rác."; thêm "Phóng to, thu nhỏ cỡ chữ của cả cửa sổ bằng phím tắt."
- Mục 13 log phỏng vấn: thêm dòng CR-004 (dòng 2026-10-17 "từng phiên một" giữ nguyên, là lịch sử).

SRS — đổi:
- Thuật ngữ thêm: "Text Size — tỉ lệ cỡ của mọi chữ trong cửa sổ so với mặc định, từ 50% đến 200%, mặc định 100%". "Zoom shortcut — macOS: Cmd + (hoặc Cmd =) để to, Cmd − để nhỏ, Cmd 0 về 100%; Windows: Ctrl thay cho Cmd". "Session Selection — các phiên đang được tick trong Session History Panel".
- Mục 2.5: thêm A5 nhấp đúp tiêu đề ô để phóng to / thu về → SRS-FR-066, SRS-FR-067.
- Mục 2.9: thêm A3 tick nhiều dòng rồi chọn "Delete selected" → SRS-FR-073 … SRS-FR-079; luồng chính một phiên giữ nguyên.
- Mục 2.11 mới "Cỡ chữ": luồng chính 1. người dùng bấm Zoom shortcut to/nhỏ → SRS-FR-068, SRS-FR-069; 2. mọi chữ đổi cỡ, terminal fit lại → SRS-FR-072; 3. mở lại app vẫn cỡ đó → SRS-FR-071. A1 về 100% → SRS-FR-070. E1 đã tới 200% hoặc 50% → giữ nguyên (Ví dụ âm của SRS-FR-068, SRS-FR-069).
- Mục 3: thêm thực thể "App settings": trường "Text Size · Có · 50%–200%, bước 10%; giữ lại giữa các lần mở app (SRS-FR-071)". Session History Panel: Session Selection không giữ khi đổi workspace, đóng khung (SRS-FR-076) hay mở lại app.
- Mục 7: Pane Grid thêm SRS-FR-066, SRS-FR-067, SRS-FR-072; Session History Panel thêm SRS-FR-073, SRS-FR-074, SRS-FR-075, SRS-FR-076, SRS-FR-077, SRS-FR-078, SRS-FR-079; thêm dòng "Cửa sổ chính · toàn cửa sổ | Phóng to, thu nhỏ, về mặc định cỡ chữ | SRS-FR-068, SRS-FR-069, SRS-FR-070, SRS-FR-071". Mục 11: SRS-FR-001 đến SRS-FR-079. Mục 12 dựng lại bằng grep. Mục 1 Mục đích: BRD v2.3.
- SRS-FR-025, SRS-FR-041, SRS-FR-042, SRS-FR-047, SRS-FR-048, SRS-FR-049, SRS-FR-050, SRS-NFR-005: không đổi chữ.

SRS — mới:
- SRS-FR-066 — Maximize on header double-click (BR-05, Should, Test): "When the user double-clicks the header of a pane that is not maximized, the system shall maximize that pane as in SRS-FR-041." Ví dụ: 3 ô, nhấp đúp tiêu đề ô 2 → chỉ thấy ô 2, giống bấm Maximize. Ví dụ âm: nhấp đúp lên một từ trong vùng terminal → từ đó được bôi đen, ô không phóng to (SRS-FR-025); nhấp đúp lên nút trên tiêu đề (Shell, đóng) → chỉ làm việc của nút đó.
- SRS-FR-067 — Restore on header double-click (BR-05, Should, Test): "When the user double-clicks the header of the Maximized Pane, the system shall restore the previous layout as in SRS-FR-042." Ví dụ: hai ô 30/70, nhấp đúp tiêu đề ô 1 → phóng to; nhấp đúp lần nữa → lại 30/70.
- SRS-FR-068 — Increase text size (BR-05, Should, Test): "When the user presses the Zoom shortcut to enlarge, the system shall increase the Text Size by 10 percentage points, up to 200%." Giải thích: áp cho mọi chữ trong cửa sổ: Workspace List, Active Sessions, Session History Panel, tiêu đề ô, terminal phiên, Pane Shell, hộp thoại; phím tắt chạy cả khi focus đang ở ô, ô không nhận phím đó. Ví dụ: Text Size 100%, Cmd + hai lần → 120%, chữ cột trái và chữ trong ô cùng to ra. Ví dụ âm: Text Size 200%, Cmd + → vẫn 200%. Ví dụ âm: macOS, Ctrl − trong ô → Claude Code nhận phím, Text Size không đổi.
- SRS-FR-069 — Decrease text size (BR-05, Should, Test): "When the user presses the Zoom shortcut to shrink, the system shall decrease the Text Size by 10 percentage points, down to 50%." Ví dụ: 100%, Cmd − → 90%. Ví dụ âm: 50%, Cmd − → vẫn 50%.
- SRS-FR-070 — Reset text size (BR-05, Should, Test): "When the user presses the Zoom shortcut to reset, the system shall set the Text Size to 100%." Ví dụ: 150%, Cmd 0 → 100%.
- SRS-FR-071 — Persist text size (BR-05, Should, Test): "The system shall keep the Text Size between application launches." Ví dụ: đặt 130%, thoát app, mở lại → 130%.
- SRS-FR-072 — Reflow on text size change (BR-05, Should, Demo): "When the Text Size changes, the system shall fit the content of every session terminal and Pane Shell to its pane at the new Text Size." Giải thích: như SRS-FR-024, khổ ô không đổi nhưng số cột/dòng đổi. Ví dụ: 2 ô, Cmd + → khung nhập của Claude Code ở cả 2 ô vẽ lại vừa ô, không vỡ dòng.
- SRS-FR-073 — Select a session (BR-08, Should, Test): "When the user ticks the checkbox of a row in the Session History Panel, the system shall add that session to the Session Selection." Giải thích: bỏ tick thì bỏ khỏi Session Selection; tick không mở phiên. Ví dụ: tick "Scaffold Tauri app" và "Fix login bug" → Session Selection có 2 phiên. Ví dụ âm: tick một dòng → không mở ô nào.
- SRS-FR-074 — Delete selected action (BR-08, Should, Test): "While the Session Selection is not empty, the system shall show the action "Delete selected (<n>)" and the action "Select all" in the Session History Panel, where <n> is the number of selected sessions." Ví dụ: tick 2 dòng → "Delete selected (2)". Ví dụ âm: bỏ tick hết → hai nút ẩn.
- SRS-FR-075 — Select all sessions (BR-08, Should, Test): "When the user chooses Select all, the system shall add every session listed in the Session History Panel to the Session Selection." Ví dụ: folder 5 phiên, đã tick 1, chọn Select all → "Delete selected (5)".
- SRS-FR-076 — Clear the selection (BR-08, Should, Test): "When the Session History Panel switches to another workspace or closes, the system shall empty the Session Selection." Ví dụ: tick 2 phiên ở `agent-deck`, chọn `mokairo` rồi quay lại `agent-deck` → không dòng nào được tick.
- SRS-FR-077 — Confirm deleting selected sessions (BR-08, Should, Test): "When the user chooses Delete selected, the system shall ask "Move <n> sessions to Trash?" before deleting." Giải thích: có <k> phiên đang mở trong ô thì câu là "Close <k> open sessions and move <n> sessions to Trash?". Ví dụ: 3 phiên, 1 đang mở → "Close 1 open sessions and move 3 sessions to Trash?". Ví dụ âm: chọn Cancel → không phiên nào bị chuyển, Session Selection giữ nguyên.
- SRS-FR-078 — Delete selected sessions (BR-08, Should, Test): "When the user confirms deleting the selected sessions, the system shall delete each selected session as in SRS-FR-047 and SRS-FR-049." Ví dụ: 3 phiên, 1 đang `Running` ở ô 2 → ô 2 đóng, cả 3 vào Thùng rác, 3 dòng biến mất, Session Selection rỗng.
- SRS-FR-079 — Report partial delete failure (BR-08, Should, Test): "If some selected sessions cannot be moved to the trash, then the system shall keep those sessions in the Session History Panel and in the Session Selection and show the message "<k> of <n> sessions deleted"." Giải thích: thay cho thông báo của SRS-FR-050 khi xoá nhiều. Ví dụ âm: 3 phiên, 1 file bị khoá quyền ghi → 2 dòng biến mất, dòng còn lại vẫn được tick, hiện "2 of 3 sessions deleted".

Ngoài phạm vi CR này: Shift-click chọn một dải dòng; chọn phiên ở nhiều folder cùng lúc; khôi phục từ Thùng rác trong app; cỡ chữ riêng cho từng ô; chỉnh cỡ chữ qua menu hay thanh trượt; nhấp đúp ở chỗ khác ngoài tiêu đề ô.

Backlog — thêm (áp sau GATE CR):
- 14 · Nhấp đúp tiêu đề ô để phóng to / thu về · add-pane-header-double-click · SRS-FR-066, SRS-FR-067 · phụ thuộc 10 · Should; CR-004; chỉ thêm FR mới → /dev-feature.
- 15 · Phóng to, thu nhỏ cỡ chữ cả cửa sổ bằng phím tắt · add-text-zoom · SRS-FR-068, SRS-FR-069, SRS-FR-070, SRS-FR-071, SRS-FR-072 · phụ thuộc 2, 13 · Should; CR-004; chỉ thêm FR mới → /dev-feature.
- 16 · Tick chọn và xoá nhiều phiên cùng lúc · add-bulk-session-delete · SRS-FR-073, SRS-FR-074, SRS-FR-075, SRS-FR-076, SRS-FR-077, SRS-FR-078, SRS-FR-079 · phụ thuộc 11, 12 · Should; CR-004; chỉ thêm FR mới → /dev-feature; checkbox và thanh "Delete selected" theo /ux-design-ui.

Thiết kế: design/agent-deck/design.html chưa có checkbox dòng history và thanh "Delete selected" → /ux-design-ui bổ sung trước khi code mục 16. Không sửa ở CR này.

Việc tiếp theo: /dev-feature add-pane-header-double-click (mục 14) → /dev-feature add-text-zoom (mục 15) → /ux-design-ui (checkbox + Delete selected) → /dev-feature add-bulk-session-delete (mục 16).

## CR-005 — Mở lại các ô khi mở app, kéo thả ô để đặt vị trí, `/exit` thì đóng ô
Ngày: 2026-10-19
Yêu cầu: "1. khi tắt app thì lưu các session đang mở, khi mở lại app thì tự mở lại các session đó thay vì bỏ trống như hiện tại. 2. các icon mở thêm tab mới bên phải, bên dưới rất khó dùng hiện tại, tôi muốn sửa lại theo kiểu drag and drop để khi nắm cửa sổ session kéo thì sẽ cho chọn vị trí để cố định khung chat. 3. khi gõ /exit của claude trong cửa sổ session chat thì cửa sổ chat cũng sẽ biến mất theo luôn, mở rộng các cửa sổ còn lại." — gộp cả 3 vào một CR.
Status: Approved (2026-10-19)
Ảnh hưởng:
- Mở lại ô khi mở app: BR-03 chỉ có "mở lại một phiên cũ để làm tiếp", chưa có tự mở khi khởi động; SRS-FR-013 (archived: add-session-resume) dùng lại để resume, không đổi chữ; SRS mục 3 Pane ghi Pane Shell "không giữ lại giữa các lần mở app" — giữ nguyên; App settings chưa có dữ liệu ô. Phiên mới mở bằng `--session-id` (src-tauri/src/pane_commands.rs) nên phiên chưa gửi yêu cầu nào thì chưa có trên máy, không resume được.
- Kéo thả ô: SRS-FR-022 Split down (archived: add-pane-split-layout, openspec/specs/pane-layout) bị bỏ; SRS-FR-021 (archived: add-session-pane) giữ chữ — phiên mới vẫn mở bên phải ô đang focus; SRS-FR-046 Ví dụ nhắc "bấm Split Right" (archived: add-pane-maximize) phải đổi; SRS-FR-023, SRS-FR-024 giữ nguyên; mục 2.5 luồng A1.
- `/exit` đóng ô: SRS-FR-028 (archived: add-session-pane, openspec/specs/session-pane) ngược hẳn — Ví dụ đang là "/exit → Session ended"; SRS-FR-064 (archived: add-pane-shell, openspec/specs/pane-shell) Ví dụ "/exit → shell vẫn chạy" ngược; SRS-FR-027, SRS-FR-063 (hỏi xác nhận khi đóng ô) không áp cho ô tự đóng; RULE-07 `Ended` giữ nguyên.
- Spec/code: openspec/specs/session-pane, pane-layout, pane-shell; src/components/TerminalPane.tsx (nút Split right/Split down), paneTree.ts, useSessionPanes.ts (onExit → ended), PaneGrid.tsx, App.tsx; src-tauri/src/pane_commands.rs; lưu bố cục cần chỗ lưu cài đặt app (như Text Size).
- Thiết kế: design/agent-deck/design.html không có nút Split nên không phải gỡ; chưa có vùng thả khi kéo ô → /ux-design-ui.
Trả lời của PO (2026-10-19):
- Kéo thả: nắm tiêu đề ô kéo lên một ô khác, ô đó hiện 4 vùng thả trái/phải/trên/dưới; thả vào vùng nào thì ô kéo chuyển tới cạnh đó, chia đôi ô đích. Bỏ hẳn nút Split right/Split down. Phiên mới vẫn mở bên phải ô đang focus.
- Mở lại: đúng các phiên đang có ô lúc thoát app, đúng vị trí và tỉ lệ ô. Không khôi phục trạng thái phóng to, Pane Shell, ô đã "Session ended". Phiên không mở lại được (folder `Missing`, phiên đã xoá) thì bỏ ô đó, ô khác nở ra, báo "<k> sessions could not be reopened".
- `/exit`: thoát bình thường (mã thoát 0: `/exit`, Ctrl+D) → ô đóng ngay, ô còn lại nở ra, Pane Shell của ô cũng kết thúc. Thoát bất thường → giữ ô, hiện "Session ended" như cũ để đọc lỗi.

Diff đề xuất:

Phiên bản: BRD v2.3 → v2.4 (sửa BR-03, BR-05; không đụng BO). SRS v1.4 → v1.5.

BRD:
- BR-03. Trước: "Người dùng mở lại một phiên cũ để làm tiếp". Sau: "Người dùng mở lại một phiên cũ để làm tiếp; các phiên đang mở trong ô lúc thoát app tự mở lại đúng chỗ khi mở app".
- BR-05. Trước: "…trong một cửa sổ, chia ô ngang và dọc, phóng to…". Sau: "…trong một cửa sổ, kéo thả ô để đặt nó sang trái, phải, trên hoặc dưới một ô khác, ô tự đóng khi phiên thoát bình thường, phóng to…".
- Mục 5 Trong phạm vi: "Chạy nhiều phiên Claude Code tương tác cùng lúc, chia ô trong một cửa sổ." → "…chia ô trong một cửa sổ bằng kéo thả, tự mở lại các ô khi mở lại app."
- Mục 13 log phỏng vấn: thêm dòng CR-005. Mục 14: dòng v2.4.

SRS — đổi:
- Mục 1 Mục đích: BRD v2.4. Thuật ngữ thêm: "Drop Zone — một trong bốn vùng trái, phải, trên, dưới hiện trên một ô khi người dùng kéo tiêu đề một ô khác lên nó". "Thoát bình thường — phiên Claude Code kết thúc với mã thoát 0 (`/exit`, Ctrl+D); mọi kiểu kết thúc khác là thoát bất thường".
- Mục 2.5 Luồng chính bước 1: "mỗi phiên mở ra bằng cách chia đôi ô đang focus" giữ; A1 "người dùng chọn chia xuống dưới" → "người dùng kéo tiêu đề ô thả lên Drop Zone của ô khác → SRS-FR-080, SRS-FR-081, SRS-FR-082"; A2 → "phiên thoát bình thường → ô đóng → SRS-FR-083; thoát bất thường → ô báo "Session ended" → SRS-FR-028".
- SRS-FR-022 — Split down on request: Deleted (CR-005), thay bằng SRS-FR-080, SRS-FR-081.
- SRS-FR-028. Trước: "When the session in a pane exits, the system shall show the message "Session ended" in that pane." Ví dụ "gõ `/exit` …". Sau: "When the session in a pane exits abnormally, the system shall show the message "Session ended" in that pane." Ví dụ: Claude Code bị kill → ô hiện "Session ended", vẫn xem lại được nội dung cũ. Ví dụ âm: gõ `/exit` → ô đóng (SRS-FR-083), không hiện "Session ended".
- SRS-FR-046 Ví dụ. Trước: "bấm Split Right trên ô 1". Sau: "đang phóng to ô 1, bấm New Session → bố cục cũ hiện lại, ô mới nằm bên phải ô 1". Câu SHALL giữ nguyên.
- SRS-FR-064. Trước: "While the session in a pane has ended, …". Sau: "While the session in a pane has exited abnormally, the system shall keep that pane's Pane Shell running." Ví dụ: Claude Code bị kill → phần trên hiện "Session ended", shell vẫn chạy `npm run dev`. Ví dụ âm: gõ `/exit` → ô đóng, shell kết thúc theo (SRS-FR-083). Mục 2.10 A3 sửa theo.
- Mục 2.12 mới "Mở lại các ô khi mở app": luồng chính 1. người dùng thoát app khi đang có ô → SRS-FR-084; 2. mở lại app → các ô hiện lại đúng chỗ, phiên tiếp tục → SRS-FR-085. E1 có phiên không mở lại được → SRS-FR-086.
- Mục 3 App settings thêm trường "Open Panes · Không · phiên của từng ô và bố cục (vị trí, tỉ lệ); giữ lại giữa các lần mở app (SRS-FR-084); không gồm phóng to, Pane Shell". Pane: dòng Pane Shell "không giữ lại giữa các lần mở app" giữ nguyên.
- Mục 7 Pane Grid: bỏ SRS-FR-022; thêm SRS-FR-080 đến SRS-FR-086; "chia ô" → "kéo thả ô". Mục 11: SRS-FR-001 đến SRS-FR-086 (trừ SRS-FR-022, SRS-FR-031 đã xoá). Mục 12 dựng lại bằng grep. Mục 14 dòng v1.5.
- SRS-FR-013, SRS-FR-021, SRS-FR-023, SRS-FR-024, SRS-FR-027, SRS-FR-063, RULE-07: không đổi chữ.

SRS — mới:
- SRS-FR-080 — Show drop zones (BR-05, Should, Test): "While the user drags the header of a pane over another pane, the system shall show the Drop Zones of that other pane." Ví dụ: 2 ô, kéo tiêu đề ô 1 lên ô 2 → ô 2 hiện 4 vùng trái/phải/trên/dưới, vùng dưới con trỏ sáng lên. Ví dụ âm: chỉ có 1 ô → kéo tiêu đề không hiện vùng thả nào. Ví dụ âm: kéo từ nút trên tiêu đề (Shell, Maximize, đóng) → không bắt đầu kéo.
- SRS-FR-081 — Move a pane by drop (BR-05, Should, Test): "When the user drops a pane on a Drop Zone of another pane, the system shall move the dropped pane to that side of the other pane, splitting the other pane in half." Giải thích: chỗ cũ của ô được kéo trả cho các ô còn lại; phiên và Pane Shell vẫn chạy, nội dung giữ nguyên, terminal fit lại theo SRS-FR-024. Ví dụ: ô 1 | ô 2 cạnh nhau, thả ô 1 vào vùng dưới của ô 2 → ô 2 trên, ô 1 dưới, mỗi ô cao nửa cửa sổ, ô 1 vẫn `Running`.
- SRS-FR-082 — Cancel a drag (BR-05, Should, Test): "If the user releases a dragged pane outside any Drop Zone or presses Esc while dragging, then the system shall keep the layout unchanged." Ví dụ âm: kéo ô 1 rồi thả lên chính ô 1 → bố cục không đổi.
- SRS-FR-083 — Close pane on normal exit (BR-05, Should, Test): "When the session in a pane exits normally, the system shall close that pane and give its space to the remaining panes." Giải thích: không hỏi xác nhận (SRS-FR-027, SRS-FR-063 chỉ áp cho người dùng đóng ô); Pane Shell của ô kết thúc theo; dòng của phiên rời Active Sessions; ô đang phóng to thì bố cục còn lại hiện lại. Ví dụ: 3 ô ngang, gõ `/exit` ở ô 2 → ô 2 biến mất, ô 1 và ô 3 chia nhau chỗ trống. Ví dụ: ô duy nhất gõ `/exit` → vùng ô trống như lúc chưa mở phiên nào.
- SRS-FR-084 — Remember open panes (BR-03, Should, Test): "The system shall keep the session of every open pane and the pane layout between application launches." Giải thích: ô đã "Session ended" và ô của phiên mới chưa gửi yêu cầu nào không được nhớ (phiên đó chưa có trên máy, không resume được). Ví dụ: 3 ô, ô 3 đang "Session ended", thoát app → nhớ ô 1, ô 2 và vị trí, tỉ lệ của chúng.
- SRS-FR-085 — Reopen panes at launch (BR-03, Should, Demo): "When the application starts, the system shall resume each remembered session in a pane at its remembered position and size." Giải thích: resume như SRS-FR-013; không phóng to, không mở Pane Shell. Ví dụ: thoát app khi có ô 1 | ô 2 chia 30/70, mở lại → 2 ô 30/70, cả hai phiên gõ tiếp được, 0 thao tác.
- SRS-FR-086 — Report panes not reopened (BR-03, Should, Test): "If a remembered session cannot be resumed at launch, then the system shall leave out its pane, give its space to the other panes and show the message "<k> sessions could not be reopened"." Ví dụ âm: 3 ô, folder của ô 2 đã `Missing` → mở ô 1 và ô 3 chia nhau chỗ, hiện "1 sessions could not be reopened". Ví dụ âm: phiên của ô 1 đã bị xoá vào Thùng rác ở ngoài app → tương tự.

Ngoài phạm vi CR này: kéo ô sang cửa sổ khác hoặc ra ngoài app; vùng thả giữa để đổi chỗ hai ô; khôi phục Pane Shell, trạng thái phóng to, nội dung cuộn cũ của terminal; nhớ ô khi app bị kill hay mất điện (chỉ đảm bảo khi thoát app bình thường).

Backlog — thêm (áp sau GATE CR):
- 17 · Phiên thoát bình thường thì đóng ô · update-pane-exit-close · SRS-FR-028, SRS-FR-064, SRS-FR-083 · phụ thuộc 2, 13 · Should; CR-005; đổi hành vi đã archived của mục 2, 13 → /dev-update.
- 18 · Kéo thả ô để đặt vị trí, bỏ nút Split · update-pane-drag-drop · SRS-FR-022, SRS-FR-046, SRS-FR-080, SRS-FR-081, SRS-FR-082 · phụ thuộc 7, 10 · Should; CR-005; bỏ hành vi đã archived của mục 7 → /dev-update; Drop Zone theo /ux-design-ui.
- 19 · Mở lại các ô khi mở app · add-pane-restore · SRS-FR-084, SRS-FR-085, SRS-FR-086 · phụ thuộc 6, 17, 18 · Should; CR-005; chỉ thêm FR mới → /dev-feature; làm sau 17, 18 để lưu đúng bố cục đã đổi.

Thiết kế: design/agent-deck/design.html chưa có Drop Zone → /ux-design-ui trước khi code mục 18. Không sửa ở CR này.

Việc tiếp theo: /dev-update add-session-pane, add-pane-shell (mục 17) → /ux-design-ui (Drop Zone) → /dev-update add-pane-split-layout (mục 18) → /dev-feature add-pane-restore (mục 19).

## CR-006 — Viền nổi bật cho ô đang focus, ẩn/hiện cột trái
Ngày: 2026-10-20
Yêu cầu: "1. khi focus vào session window của active session nào thì hiển thị background có màu nổi bật lên theo kiểu đang select nó. 2. phần side bar bên trái tôi muốn nó thò thụt để chừa phần diện tích cho phần bên phải, ý tưởng của tôi là sẽ có button để người dùng chủ động show/hide side bar." — PO chốt thêm: "1. viền ô. 2. nút đặt ở vertical center, phím tắt là Ctrl + H để đổi state, auto show khi mở lại app".
Status: Approved (2026-10-20)
Ảnh hưởng:
- Viền focus: SRS-FR-014, SRS-FR-015, SRS-FR-037 (archived) chỉ nói chuyển focus, không nói cách hiện — giữ chữ. Code src/components/TerminalPane.tsx:166 hiện viền `border-ring` chỉ khi ô rảnh; ô Running / Needs Approval / Error dùng viền màu trạng thái (statusTone.tsx) nên ô đang focus không phân biệt được. Viền trạng thái chưa có FR riêng — giữ nguyên.
- Ẩn/hiện cột trái: chưa có FR nào. Cột trái chứa Workspace List và Active Sessions (SRS-FR-032, SRS-FR-034, SRS-FR-037, SRS-NFR-009) — ẩn đi thì chỉ còn trạng thái trên tiêu đề và viền ô. Các ô nở ra phải fit lại theo SRS-FR-024 (giữ chữ). Phím tắt chạy cả khi focus ở ô, giống Zoom shortcut (SRS-FR-068).
- Spec/code: openspec/specs/app-shell, pane-shell (viền ô); src/App.tsx, src/components/WorkspaceSidebar.tsx, src/components/TerminalPane.tsx, src/components/useTextZoom.ts (chỗ bắt phím tắt toàn cửa sổ).
- Thiết kế: design/agent-deck/design.html chưa có nút ẩn/hiện cột trái và vòng focus. Vị trí nút PO đã chốt nên không cần /ux-design-ui.
Trả lời của PO (2026-10-20):
- Ô đang focus có thêm một vòng màu iris dày 2px bên ngoài viền. Viền trạng thái giữ nguyên bên trong, nên cùng lúc thấy được cả focus lẫn trạng thái.
- Nút ẩn/hiện nằm ở giữa theo chiều dọc, sát mép phải cột trái; cột ẩn thì nút nằm sát mép trái cửa sổ. Phím tắt: Cmd+B (macOS), Ctrl+B (Windows), không dùng Ctrl+H vì đó là ^H xoá lùi của terminal. Mở lại app thì cột trái luôn hiện, không nhớ trạng thái ẩn.

Diff đề xuất:

Phiên bản: BRD v2.4 → v2.5 (sửa BR-05; không đụng BO). SRS v1.5 → v1.6.

BRD:
- BR-05. Trước: "…phóng to hoặc thu nhỏ cỡ chữ của cả cửa sổ bằng phím tắt, thao tác đầy đủ như trong terminal thường". Sau: "…phóng to hoặc thu nhỏ cỡ chữ của cả cửa sổ bằng phím tắt, thấy rõ ô đang focus, ẩn cột trái để nhường chỗ cho các ô, thao tác đầy đủ như trong terminal thường".
- Mục 5 Trong phạm vi: thêm "Ẩn/hiện cột trái bằng nút hoặc phím tắt; viền nổi bật cho ô đang focus."
- Mục 13 log phỏng vấn: thêm dòng CR-006. Mục 14: dòng v2.5.

SRS — đổi:
- Mục 1 Thuật ngữ thêm: "Focus Outline — vòng màu iris dày 2px bên ngoài viền của ô đang focus". "Sidebar — cột trái chứa Workspace List và Active Sessions". "Sidebar Toggle — nút ở giữa theo chiều dọc, sát mép phải Sidebar (Sidebar ẩn: sát mép trái cửa sổ), bấm để ẩn/hiện Sidebar". "Sidebar shortcut — Cmd+B trên macOS, Ctrl+B trên Windows".
- Mục 2.5: thêm SRS-FR-087.
- Mục 2.13 mới "Ẩn/hiện cột trái": luồng chính 1. người dùng bấm Sidebar Toggle hoặc Sidebar shortcut → Sidebar ẩn, các ô nở ra → SRS-FR-088, SRS-FR-089. 2. Bấm lại → Sidebar hiện → SRS-FR-088, SRS-FR-089. A1 mở lại app → Sidebar hiện → SRS-FR-090.
- Mục 3 App settings: thêm câu "Trạng thái ẩn của Sidebar không được lưu: mở app thì Sidebar luôn hiện (SRS-FR-090)."
- Mục 7: Pane Grid thêm SRS-FR-087; dòng "toàn cửa sổ" thêm "ẩn/hiện Sidebar" và SRS-FR-088, SRS-FR-089, SRS-FR-090. Mục 11: SRS-FR-001 đến SRS-FR-090. Mục 12 dựng lại bằng grep. Mục 14 dòng v1.6.
- SRS-FR-014, SRS-FR-015, SRS-FR-024, SRS-FR-037, SRS-FR-068: không đổi chữ.

SRS — mới:
- SRS-FR-087 — Focused pane outline (BR-05, Should, Test): "While a pane has keyboard focus, the system shall show the Focus Outline around that pane." Giải thích: chỉ một ô có Focus Outline tại một thời điểm; viền màu trạng thái (Running, Needs Approval, Error) vẫn hiện bên trong, không bị thay; áp cả cho ô đang phóng to. Ví dụ: 3 ô, bấm vào ô 2 → ô 2 có Focus Outline, ô 1 và ô 3 không. Ví dụ: ô 2 đang `Needs Approval` và được focus → ô 2 vừa có viền vàng 2px vừa có Focus Outline iris bên ngoài. Ví dụ: bấm dòng một phiên ở Active Sessions → Focus Outline chuyển sang ô của phiên đó.
- SRS-FR-088 — Toggle sidebar by button (BR-05, Should, Test): "When the user clicks the Sidebar Toggle, the system shall hide the Sidebar if it is shown and show it if it is hidden." Giải thích: Sidebar ẩn hẳn, không còn dải icon; vùng ô nở ra chiếm chỗ đó, terminal fit lại theo SRS-FR-024; Session History Panel đang mở vẫn mở; phiên, ô, Pane Shell không đổi. Ví dụ: Sidebar đang hiện, bấm Sidebar Toggle → Sidebar ẩn, 2 ô cạnh nhau rộng thêm, nút nằm ở mép trái cửa sổ. Ví dụ: bấm lần nữa → Sidebar hiện lại như cũ, folder đang chọn giữ nguyên.
- SRS-FR-089 — Toggle sidebar by shortcut (BR-05, Should, Test): "When the user presses the Sidebar shortcut, the system shall hide the Sidebar if it is shown and show it if it is hidden." Giải thích: chạy cả khi focus đang ở ô; ô không nhận phím đó; focus vẫn ở ô cũ. Ví dụ: đang gõ trong ô 1 trên macOS, bấm Cmd+B → Sidebar ẩn, gõ tiếp vẫn vào ô 1. Ví dụ âm: trên macOS, bấm Ctrl+B trong ô → Claude Code nhận phím đó, Sidebar không đổi. Ví dụ âm: bấm Ctrl+H trong ô → ô nhận ^H, Sidebar không đổi.
- SRS-FR-090 — Sidebar shown at launch (BR-05, Should, Test): "When the application starts, the system shall show the Sidebar." Ví dụ: ẩn Sidebar, thoát app, mở lại → Sidebar hiện.

Ngoài phạm vi CR này: dải icon hẹp khi Sidebar ẩn; báo trạng thái trên Sidebar Toggle khi Sidebar ẩn; kéo để đổi độ rộng Sidebar; hiệu ứng trượt; cho người dùng đổi phím tắt.

Backlog — thêm (áp sau GATE CR):
- 20 · Viền nổi bật cho ô đang focus · add-pane-focus-outline · SRS-FR-087 · phụ thuộc 2, 9 · Should; CR-006; chỉ thêm FR mới → /dev-feature.
- 21 · Ẩn/hiện cột trái bằng nút và phím tắt · add-sidebar-toggle · SRS-FR-088, SRS-FR-089, SRS-FR-090 · phụ thuộc 1, 12 · Should; CR-006; chỉ thêm FR mới → /dev-feature.

Việc tiếp theo: /dev-feature add-pane-focus-outline (mục 20) → /dev-feature add-sidebar-toggle (mục 21).

## CR-007 — Ghim việc chính của mỗi phiên, Claude tự nhắc khi lạc đề
Ngày: 2026-10-21
Yêu cầu: "trên ứng dụng này có cách nào detect được yêu cầu chính của user khi chat với claude không? mục tiêu của tôi là mỗi phiên chat của claude chỉ focus và làm xong một việc sau đó phải qua phiên mới làm việc khác." — PO chốt hướng: "Ghim mục tiêu + để Claude tự phát hiện lạc đề qua ngữ cảnh do hook chèn: tận dụng hook sẵn có, không tốn API", và duyệt mô tả: prompt đầu tiên của phiên là việc chính, hiện một dòng (≤ 80 ký tự) trên tiêu đề ô, sửa bằng nút bút chì; mỗi prompt gửi đi, app chèn cho Claude Code việc chính (≤ ~500 ký tự) và luật ranh giới; việc phục vụ việc chính (sửa bug chặn nó, chạy test, commit, hỏi về code vừa viết) là trong phạm vi, việc tạo ra thay đổi riêng đứng độc lập là lạc đề; lạc đề thì Claude không làm, nói rõ và đề nghị mở phiên mới, PO nói "cứ làm" thì làm tiếp; app không chặn cứng; chỉ phiên mở trong agent-deck; phiên mở lại lấy prompt đầu từ dữ liệu phiên; sau /clear ghim lại theo prompt kế tiếp. Ngoài phạm vi: gọi API phân loại prompt, chặn cứng, nút "Xong → phiên mới".
Status: Approved (2026-10-21)
Ảnh hưởng:
- BO: không khớp BO-01 (không sót phiên chờ) hay BO-02 (mở lại phiên nhanh) → thêm BO-03, BRD lên major. SRS-ID dưới BO-03: SRS-FR-091, SRS-FR-092, SRS-FR-093, SRS-FR-094, SRS-FR-095, SRS-FR-096, SRS-FR-097, SRS-FR-098 (đều mới).
- SRS-FR-030 (Pane header, archived: session-pane) giữ chữ: Goal Line là dòng riêng dưới tiêu đề, không đổi tiêu đề.
- SRS-FR-066, SRS-FR-067 (nhấp đúp tiêu đề để phóng to, archived), SRS-FR-080 (kéo tiêu đề, archived) giữ chữ: Goal Line không thuộc tiêu đề ô, nút Edit Goal là một nút nên không kích hoạt phóng to.
- SRS-NFR-005 (lịch sử phiên chỉ đọc) giữ: Session Goal do app lưu riêng, không ghi vào dữ liệu phiên của Claude Code.
- SRS-NFR-006 (không sửa cấu hình Claude Code toàn máy) giữ: Focus Reminder đi qua cấu hình hook gắn riêng cho phiên app mở, như tín hiệu trạng thái hiện nay.
- SRS-NFR-007 / A-07 (dữ liệu ở trên máy): Focus Reminder là chính prompt của người dùng, đi qua Claude Code như phần còn lại của cuộc chat → ghi A-10 để PO xác nhận.
- Code (cho /dev-feature): src-tauri/src/hooks.rs (`response()` hiện luôn trả body rỗng; test `every_response_is_empty_and_closes`), src-tauri/src/session_title.rs và session_list.rs (đọc prompt đầu từ dữ liệu phiên), src/components/TerminalPane.tsx (tiêu đề ô dòng 178–235), nơi lưu Open Panes (SRS-FR-084).
- Spec: openspec/specs/session-pane, status-board (hook server), pane-restore, session-resume — chỉ thêm requirement, không sửa requirement cũ → /dev-feature.
- Thiết kế: design/agent-deck/design.html chưa có Goal Line; PO đã chọn bố cục (dòng riêng dưới tiêu đề, bút chì bên phải) nên không cần /ux-design-ui.
Trả lời của PO (2026-10-21):
- BO-03 đo bằng tỉ lệ nhắc lạc đề: ≥ 9/10 prompt lạc đề được Claude nhắc ngay ở lượt trả lời đó, ≤ 1/10 prompt trong phạm vi bị nhắc nhầm, kiểm bằng bộ prompt mẫu, trong 2 tuần dùng thử sau khi có tính năng.
- Việc chính hiện ở dòng riêng ngay dưới tiêu đề ô, tiêu đề ô giữ nguyên.

Diff đề xuất:

Phiên bản: BRD v2.5 → v3.0 (thêm BO-03, BR-09). SRS v1.6 → v1.7.

BRD:
- Mục 1 Tóm tắt thêm câu: "Mỗi ô ghim việc chính của phiên, và Claude Code được nhắc để phiên chỉ làm đúng việc đó."
- Mục 2 thêm gạch: "Một phiên Claude Code dễ bị kéo sang việc thứ hai, thứ ba; ngữ cảnh lẫn lộn và việc chính không xong gọn."
- Mục 4 thêm BO-03 | Mỗi phiên Claude Code chỉ làm một việc | Tỉ lệ prompt lạc đề được Claude Code nhắc ngay ở lượt trả lời đó; tỉ lệ prompt trong phạm vi bị nhắc nhầm | ≥ 9/10; ≤ 1/10 | Đạt trong 2 tuần dùng thử ngay sau khi có tính năng.
- Mục 5 Trong phạm vi thêm: "Ghim việc chính của mỗi phiên trên ô, sửa được; nhắc Claude Code giữ phiên trong việc chính." Ngoài phạm vi thêm: "Phân loại prompt bằng dịch vụ AI riêng; chặn cứng prompt lạc đề; nút kết thúc việc để sang phiên mới."
- Mục 6 thêm BR-09 | Người dùng thấy và sửa được việc chính của mỗi phiên đang mở; khi người dùng gửi một yêu cầu khác việc chính, Claude Code nhắc và đề nghị mở phiên mới thay vì làm luôn, trừ khi người dùng bảo cứ làm | BO-03 | Should.
- Mục 11 thêm: "BO-03: trong 2 tuần dùng thử sau khi có tính năng, ≥ 9/10 prompt lạc đề được nhắc ngay, ≤ 1/10 prompt trong phạm vi bị nhắc nhầm."
- Mục 13 log thêm dòng CR-007 (hai câu trả lời ở trên). Mục 14: dòng v3.0.

SRS — đổi:
- Giả định thêm: A-10 | Focus Reminder gửi qua Claude Code cùng prompt không tính là app gửi dữ liệu phiên ra khỏi máy (A-07, SRS-NFR-007) | PO. A-11 | BO-03 kiểm bằng bộ 10 prompt lạc đề + 10 prompt trong phạm vi gửi vào các phiên có Session Goal khác nhau, đếm số lượt Claude Code nhắc | PO.
- Thuật ngữ thêm: "Session Goal — việc chính của một phiên: prompt đầu tiên người dùng gửi trong phiên, hoặc câu người dùng sửa lại". "Goal Line — dòng ngay dưới tiêu đề ô, hiện Session Goal rút gọn một dòng ≤ 80 ký tự, có nút Edit Goal (bút chì) ở bên phải". "Focus Reminder — ngữ cảnh app gửi cho Claude Code cùng mỗi prompt: Session Goal (≤ 500 ký tự), RULE-09 và cách xử lý prompt lạc đề". "Off-goal prompt — prompt không thuộc Session Goal theo RULE-09".
- Mục 2.14 mới "Giữ phiên trong một việc": luồng chính 1. người dùng gửi prompt đầu trong ô → Session Goal, Goal Line hiện → SRS-FR-091, SRS-FR-092. 2. mỗi prompt sau → Claude Code nhận Focus Reminder → SRS-FR-094, SRS-FR-095. A1 người dùng bấm Edit Goal → SRS-FR-093. A2 mở lại app hoặc resume → SRS-FR-096, SRS-FR-097. E1 không gửi được Focus Reminder → SRS-FR-098.
- Mục 3: App settings thêm dòng "Session Goals | Session Goal của từng phiên theo mã phiên | Không | Giữ lại giữa các lần mở app (SRS-FR-096); không ghi vào dữ liệu phiên của Claude Code (SRS-NFR-005)".
- Mục 4 thêm RULE-09 | Một prompt thuộc Session Goal khi nó phục vụ việc chính: sửa lỗi đang chặn việc chính, chạy test, commit, hỏi về phần vừa làm cho việc chính; prompt tạo ra một thay đổi riêng đứng độc lập được là Off-goal prompt. | BR-09.
- Mục 6 thêm dòng: Claude Code (prompt gửi đi) | Nhận Focus Reminder cùng prompt | Mỗi lần người dùng gửi prompt trong ô (SRS-FR-094) | Không nhận được → SRS-FR-098.
- Mục 7 Pane Grid thêm "Goal Line, sửa Session Goal" và SRS-FR-091 đến SRS-FR-098 (liệt kê đủ). Mục 11: SRS-FR-001 đến SRS-FR-098. Mục 12 dựng lại bằng grep. Mục 14 dòng v1.7.
- SRS-FR-030, SRS-FR-066, SRS-FR-067, SRS-FR-080, SRS-FR-084, SRS-NFR-005, SRS-NFR-006, SRS-NFR-007: không đổi chữ.

SRS — mới (BR-09, Should):
- SRS-FR-091 — Pin first prompt as session goal (Test): "When the user sends a prompt in a pane whose session has no Session Goal, the system shall set that prompt as the Session Goal." Giải thích: áp cho phiên mới và cho phiên mới Claude Code tạo sau `/clear`; prompt là lệnh skill (`/dev-bug lỗi X`) thì lấy nguyên câu. Ví dụ: ô mới, gửi "Sửa lỗi resume mất scrollback" → Session Goal là câu đó. Ví dụ âm: gửi tiếp "chạy test" → Session Goal không đổi.
- SRS-FR-092 — Goal Line (Demo): "While the session in a pane has a Session Goal, the system shall show the Goal Line below the pane header." Giải thích: dài hơn 80 ký tự thì cắt và thêm "…"; di chuột lên thì hiện đủ câu; chưa có Session Goal thì không có Goal Line; nhấp đúp hay kéo Goal Line không phóng to, không kéo ô. Ví dụ: Session Goal 120 ký tự → Goal Line hiện 79 ký tự đầu + "…" và nút bút chì.
- SRS-FR-093 — Edit session goal (Test): "When the user confirms a new text in Edit Goal, the system shall replace the Session Goal with that text." Giải thích: bấm bút chì → Goal Line thành ô sửa; Enter lưu, Esc huỷ; câu rỗng thì giữ câu cũ; prompt sau dùng câu mới. Ví dụ: sửa thành "Sửa resume mất scrollback trên Windows", Enter → Goal Line hiện câu mới, prompt kế tiếp có Focus Reminder với câu mới. Ví dụ âm: xoá hết chữ rồi Enter → Session Goal giữ câu cũ.
- SRS-FR-094 — Focus Reminder with each prompt (Test): "When the user sends a prompt in a pane whose session has a Session Goal, the system shall give Claude Code the Focus Reminder with that prompt." Giải thích: Session Goal dài hơn 500 ký tự thì cắt; chỉ cho phiên mở trong ô của agent-deck. Ví dụ: Session Goal "Sửa lỗi resume mất scrollback", gửi "thêm nút export CSV" → Claude Code nhận prompt đó kèm Focus Reminder có câu Session Goal.
- SRS-FR-095 — Off-goal instruction (Inspection): "The system shall word the Focus Reminder so that Claude Code, for an Off-goal prompt, does not carry it out, says it is a different task and suggests a new session, unless the user tells it to go ahead." Giải thích: app không tự chặn prompt nào; Claude Code tự xét theo RULE-09; hiệu quả đo ở BO-03 (A-11). Ví dụ: Session Goal "Sửa lỗi resume", gửi "thêm nút export CSV" → Claude Code trả lời đây là việc khác và đề nghị mở phiên mới. Ví dụ: gửi tiếp "cứ làm" → Claude Code làm. Ví dụ âm: gửi "commit giúp" → Claude Code commit, không nhắc.
- SRS-FR-096 — Keep session goal across launches (Test): "The system shall keep the Session Goal of each session between application launches." Ví dụ: sửa Session Goal, thoát app, mở lại → ô mở lại có Goal Line với câu đã sửa. Ví dụ: đóng ô, sau đó Resume phiên đó → Goal Line như trước khi đóng.
- SRS-FR-097 — Goal of a resumed session without a stored goal (Test): "When the user resumes a session that has no stored Session Goal, the system shall set the first prompt the user sent in that session as its Session Goal." Giải thích: đọc từ lịch sử phiên của Claude Code, không sửa nó (SRS-NFR-005); phiên chưa có prompt nào thì chưa có Session Goal, SRS-FR-091 áp khi gửi prompt. Ví dụ: Resume phiên cũ có prompt đầu "Scaffold Tauri app" → Goal Line "Scaffold Tauri app".
- SRS-FR-098 — Prompt goes through without reminder (Test): "If the system cannot give Claude Code the Focus Reminder for a prompt, then the system shall let that prompt reach Claude Code unchanged." Ví dụ: hook không trả được Focus Reminder → Claude Code vẫn nhận và làm prompt như khi chưa có tính năng; ô không báo lỗi.

Ngoài phạm vi CR này: phân loại prompt bằng dịch vụ AI riêng; chặn cứng prompt lạc đề; nút "Xong → phiên mới" khi Claude Code xong lượt; nhắc cho phiên mở ngoài agent-deck; hiện Session Goal ở Active Sessions hay Session History Panel.

Backlog — thêm (áp sau GATE CR):
- 22 · Ghim việc chính của phiên, Claude Code nhắc khi lạc đề · add-session-goal · SRS-FR-091, SRS-FR-092, SRS-FR-093, SRS-FR-094, SRS-FR-095, SRS-FR-096, SRS-FR-097, SRS-FR-098 · phụ thuộc 2, 3, 6, 19 · Should; CR-007; chỉ thêm FR mới → /dev-feature.

Việc tiếp theo: /dev-feature add-session-goal (mục 22).

## CR-008 — Dấu focus trên dòng Active Sessions của ô đang focus
Ngày: 2026-10-21
Yêu cầu: "thêm vào SRS dấu focus trên dòng Active Sessions của ô đang focus (ring iris, giống Focus Outline của ô). Dấu này hiện ở mọi trạng thái kể cả Idle, và nằm chồng lên màu trạng thái chứ không thay nó. Sau đó sửa ActiveRow để nhận focusedId." — bối cảnh: "nó chỉ hiển thị màu khi agent đang chạy thôi, còn đang idle thì nó không hiện màu".
Status: Approved (2026-10-21)
Ảnh hưởng:
- SRS-FR-087 (archived: add-pane-focus-outline; openspec/specs/pane-layout) chỉ quy định Focus Outline trên ô — giữ chữ.
- SRS-FR-032 (Status Highlight chỉ tô Running / Needs Approval / Error; Idle, Ended không tô) — giữ chữ; dấu focus nằm chồng lên, không thay màu trạng thái.
- SRS-FR-037, SRS-FR-051, SRS-NFR-009 — giữ chữ.
- BR-05 đã có "thấy rõ ô đang focus" → không đổi BRD.
- Code: src/components/WorkspaceSidebar.tsx (ActiveRow không nhận focusedId), src/App.tsx (truyền panes.focusedId).
- Thiết kế: design/agent-deck/design.html chưa có dấu focus trên dòng; kiểu dấu đã chốt (ring iris như Focus Outline) nên không cần /ux-design-ui.

Diff đề xuất:

Phiên bản: BRD giữ v3.0. SRS v1.7 → v1.8.

SRS — đổi:
- Mục 1 Thuật ngữ thêm: "Row Focus Mark — vòng màu iris dày 2px quanh dòng của phiên trong Active Sessions khi ô của phiên đó có Focus Outline".
- Mục 2.5: thêm SRS-FR-099 ngay sau SRS-FR-087.
- Mục 7: dòng Active Sessions thêm "Row Focus Mark của ô đang focus" và SRS-FR-099. Mục 11: SRS-FR-001 đến SRS-FR-099. Mục 12 dựng lại bằng grep. Mục 14 dòng v1.8.
- SRS-FR-032, SRS-FR-037, SRS-FR-051, SRS-FR-087, SRS-NFR-009: không đổi chữ.

SRS — mới (BR-05, Should):
- SRS-FR-099 — Focused session row mark (Test): "While a pane has the Focus Outline, the system shall show the Row Focus Mark on the row of that pane's session in Active Sessions." Giải thích: chỉ một dòng có Row Focus Mark tại một thời điểm; hiện ở mọi trạng thái kể cả `Idle` và `Ended`; Status Highlight của dòng vẫn hiện bên trong, không bị thay. Ví dụ: 2 ô đều `Idle`, bấm vào ô 2 → dòng của phiên ô 2 có vòng iris, dòng ô 1 không. Ví dụ: ô 1 đang `Running` và được focus → dòng ô 1 vừa tô nền Running vừa có vòng iris. Ví dụ: bấm dòng ô 1 ở Active Sessions → Row Focus Mark chuyển sang dòng ô 1. Ví dụ âm: chưa ô nào được focus → không dòng nào có Row Focus Mark.

Backlog — thêm (áp sau GATE CR):
- 23 · Dấu focus trên dòng Active Sessions · add-active-row-focus-mark · SRS-FR-099 · phụ thuộc 12, 20 · Should; CR-008; chỉ thêm FR mới → /dev-feature.

Việc tiếp theo: /dev-feature add-active-row-focus-mark (mục 23).

## CR-009 — Đóng ô bằng nút × thì hỏi có xoá luôn phiên không
Ngày: 2026-10-21
Yêu cầu: "khi user chủ động click vào "x" button ở góc phải, app sẽ hiển thị popup hỏi user có muốn xóa luôn cả session chat trong history không, nếu có thì xóa giúp user, nếu không thì thôi. nếu user chủ động "/exit" thì cứ giữ behavior như hiện tại"
Status: Approved (2026-10-21)
Đã chốt khi hỏi: (1) một hộp duy nhất cho mọi lần bấm ×, ba nút Cancel · Close · Close and move to Trash; ô bận thì hộp đó thêm dòng cảnh báo, không bao giờ hai hộp liên tiếp; (2) xoá = chuyển vào Thùng rác như Delete hiện có (SRS-FR-047), không xoá hẳn.
Ảnh hưởng:
- SRS-FR-027 (archived: add-status-board; openspec/specs/session-pane) — hộp "Session is still running. Close anyway?" thành dòng cảnh báo trong Close Dialog → /dev-update.
- SRS-FR-063 (archived: add-pane-shell; openspec/specs/pane-shell) — hộp "A command is still running in the shell. Close anyway?" thành dòng cảnh báo; Ví dụ âm "shell ở dấu nhắc, phiên Idle → đóng không hỏi" không còn đúng → /dev-update.
- SRS-FR-029 (archived: add-session-pane; openspec/specs/session-pane) — giữ chữ; Ví dụ thêm bước chọn Close.
- SRS-FR-062 — giữ chữ; Ví dụ "đóng ô và xác nhận" vẫn đúng.
- SRS-FR-047, SRS-FR-050 (archived: add-session-delete; openspec/specs/session-history) — giữ chữ; FR mới dùng lại hành vi chuyển vào Thùng rác và báo lỗi.
- SRS-FR-048, SRS-FR-049 — giữ chữ: chỉ áp cho Delete trên Session History Panel.
- SRS-FR-083 — giữ nguyên: `/exit` đóng ô, không hỏi, không xoá (theo yêu cầu).
- A-05 — giữ chữ.
- BR-08 "xoá một hoặc nhiều phiên cũ của folder" chưa có lối xoá lúc đóng ô → sửa BR-08.
- Code: src/App.tsx (requestClose, hai ConfirmDialog đóng ô, deleteOne), src/components/ConfirmDialog (hiện chỉ một nút hành động), src/App.test.tsx, src/PaneShell.test.tsx.
- Thiết kế: design/agent-deck/design.html và brief.md còn vẽ hộp "…Close anyway?"; bố cục hộp mới đã chốt khi hỏi (một hộp ba nút, dòng cảnh báo khi bận) nên không cần /ux-design-ui.

Diff đề xuất:

Phiên bản: BRD v3.0 → v3.1 (sửa BR-08, không đụng BO). SRS v1.8 → v1.9.

BRD — đổi:
- BR-08. Trước: "Người dùng xoá một hoặc nhiều phiên cũ của folder cùng lúc bằng cách chuyển chúng vào Thùng rác". Sau: "Người dùng xoá một hoặc nhiều phiên cũ của folder cùng lúc, hoặc xoá phiên ngay lúc đóng ô của nó, bằng cách chuyển chúng vào Thùng rác".
- Mục 8 ràng buộc chỉ-đọc: giữ chữ (vẫn là "khi người dùng chọn xoá phiên đó (BR-08)").
- Lịch sử: dòng v3.1 "CR-009: BR-08 thêm xoá phiên lúc đóng ô".

SRS — đổi:
- Mục 1 Thuật ngữ thêm: "Close Dialog — hộp hiện khi người dùng bấm × trên tiêu đề ô, tiêu đề "Close "<title>"?", ba nút Cancel · Close · Close and move to Trash, cùng các dòng cảnh báo khi ô đang bận".
- SRS-FR-027. Trước: "If the user closes a pane whose session is `Running` or `Needs Approval`, then the system shall ask for confirmation before closing that pane." Sau: "If the user chooses × on a pane whose session is `Running` or `Needs Approval`, then the system shall show the warning "Session is still running." in the Close Dialog." Ví dụ âm mới: ô `Running`, bấm × → Close Dialog có dòng "Session is still running."; chọn Cancel → ô vẫn chạy. Ví dụ âm: ô `Idle` → Close Dialog không có dòng này.
- SRS-FR-063. Trước: "If the user closes a pane whose Pane Shell is running a command, then the system shall ask for confirmation before closing that pane." Sau: "If the user chooses × on a pane whose Pane Shell is running a command, then the system shall show the warning "A command is still running in the shell." in the Close Dialog." Giải thích: ô vừa bận theo SRS-FR-027 vừa có shell bận → một Close Dialog có cả hai dòng. Ví dụ: phiên `Idle`, shell ẩn chạy `npm run dev`, bấm × → Close Dialog có dòng "A command is still running in the shell."; Cancel → ô và shell vẫn chạy. Ví dụ âm: shell đứng ở dấu nhắc → Close Dialog không có dòng này.
- SRS-FR-029. Chữ giữ. Ví dụ: "đóng ô có phiên `Idle`" → "bấm × trên ô có phiên `Idle`, chọn Close"; thêm Ví dụ âm: chọn Close → phiên vẫn còn trong Session History Panel.
- Mục 2.5: bước 4 "Người dùng bấm × trên ô, chọn trong Close Dialog → SRS-FR-100"; E1 → "ô đang `Running` hoặc `Needs Approval` → Close Dialog thêm cảnh báo → SRS-FR-027"; thêm A5 "người dùng chọn Close and move to Trash → SRS-FR-101; không chuyển được → SRS-FR-102".
- Mục 2.9: thêm A4 "người dùng bấm × trên ô và chọn Close and move to Trash → SRS-FR-101".
- Mục 2.10 E1: "đóng ô khi Pane Shell đang chạy một lệnh → Close Dialog thêm cảnh báo → SRS-FR-063, SRS-FR-062".
- Mục 7 dòng Pane Grid: thêm "Close Dialog" và SRS-FR-100, SRS-FR-101, SRS-FR-102. Mục 11: SRS-FR-001 đến SRS-FR-102. Mục 12 dựng lại bằng grep. Mục 14 dòng v1.9.
- SRS-FR-047, SRS-FR-048, SRS-FR-049, SRS-FR-050, SRS-FR-062, SRS-FR-083: không đổi chữ.

SRS — mới:
- SRS-FR-100 — Close Dialog on pane close (BR-05, Should, Test): "When the user chooses × on a pane header, the system shall show the Close Dialog for that pane before closing it." Giải thích: hiện ở mọi trạng thái; Cancel → không đổi gì; Close → đóng ô như SRS-FR-029, phiên còn trong lịch sử; ô chưa có lịch sử phiên trên đĩa (mở phiên mới mà chưa gõ gì) → Close Dialog không có nút Close and move to Trash. Ví dụ: ô "Fix login bug" `Idle`, bấm × → hộp "Close "Fix login bug"?" ba nút. Ví dụ: chọn Cancel → ô vẫn mở. Ví dụ âm: gõ `/exit` → ô đóng ngay, không có Close Dialog (SRS-FR-083), phiên vẫn còn trong lịch sử.
- SRS-FR-101 — Close and move to Trash (BR-08, Should, Test): "When the user chooses Close and move to Trash in the Close Dialog, the system shall close that pane and then move that session's history to the operating system's trash." Giải thích: kết thúc phiên và Pane Shell như SRS-FR-029, SRS-FR-062 trước khi chuyển; phiên biến khỏi Session History Panel như SRS-FR-047; không hỏi thêm hộp "Move … to Trash?" (SRS-FR-048 chỉ áp cho Delete trên Session History Panel). Ví dụ: ô "Fix login bug" `Idle`, bấm × → Close and move to Trash → ô biến mất, dòng "Fix login bug" biến khỏi Session History Panel, file phiên nằm trong Thùng rác. Ví dụ: ô `Running` → hộp có dòng "Session is still running."; Close and move to Trash → phiên kết thúc, ô đóng, phiên vào Thùng rác.
- SRS-FR-102 — Report delete failure after close (BR-08, Should, Test): "If the history of a session closed with Close and move to Trash cannot be moved to the trash, then the system shall keep that session in the Session History Panel and show the message "Session could not be deleted"." Ví dụ âm: file phiên bị khoá quyền ghi → ô vẫn đóng, phiên còn trong Session History Panel, hiện "Session could not be deleted".

Backlog — thêm (áp sau GATE CR):
- 24 · Đóng ô hỏi có chuyển phiên vào Thùng rác · update-pane-close-dialog · SRS-FR-027, SRS-FR-029, SRS-FR-063, SRS-FR-100, SRS-FR-101, SRS-FR-102 · phụ thuộc 2, 11, 13, 17 · Should; CR-009; đổi hành vi đã archived (SRS-FR-027, SRS-FR-063) → /dev-update.

Việc tiếp theo: /dev-update update-pane-close-dialog (mục 24).

## CR-010 — Bỏ nhắc lạc đề, việc chính thành ô chữ đỏ sửa trực tiếp
Ngày: 2026-10-22
Yêu cầu: "hiện tại tính năng pin target của session tôi thấy đang hoạt động không hợp lý, điều chỉnh giúp tôi. 1. xóa hết tất cả những tính năng tự đoán target của session mà trước đó đã làm trên repo này. 2. thay vào đó tôi muốn có một hộp text có thể edit Text được. edit text này sẽ lấy nội dung chính prompt đầu tiên của tôi điền vào, sau đó tôi có thể tùy ý chỉnh sửa. 3. edit text sẽ có màu đỏ. nói chung là chỉ hiển thị target thôi chứ không ràng buộc agent phải follow theo target của session như trước. toi sẽ tự xem xét target và align." — trước prompt đầu: "bỏ trống cho đến khi user prompt"; chọn kiểu B trên mockup (nhiều dòng, tối đa 3 dòng rồi cuộn); PO duyệt mô tả: "ổn". Mô tả đã duyệt: bỏ Focus Reminder và luật lạc đề, app không chèn gì vào prompt; bỏ Goal Line một dòng và nút bút chì; thay bằng ô target dưới tiêu đề mọi ô, chữ đỏ, tối đa 3 dòng rồi cuộn, trống kèm chữ gợi ý tới khi có prompt đầu, prompt đầu điền nguyên văn (giữ xuống dòng), prompt sau không đổi; bấm vào sửa ngay, Enter xuống dòng, rời ô thì lưu, Esc bỏ phần vừa gõ; gõ target trước prompt đầu thì giữ chữ người dùng; xoá trống thì giữ trống, không tự điền lại; giữ lưu theo mã phiên, /clear thì phiên mới trống, Resume phiên cũ lấy prompt đầu trong lịch sử.
Status: Approved (2026-10-22)
Ảnh hưởng:
- BO: BO-03 đo bằng tỉ lệ Claude Code nhắc lạc đề; bỏ nhắc thì không đo được → đổi BO-03, BRD lên major. SRS-ID dưới BO-03: SRS-FR-091, SRS-FR-092, SRS-FR-093, SRS-FR-094, SRS-FR-095, SRS-FR-096, SRS-FR-097, SRS-FR-098.
- BR-09 bỏ vế "Claude Code nhắc và đề nghị mở phiên mới".
- SRS-FR-094, SRS-FR-095, SRS-FR-098 (archived: add-session-goal) → xoá. RULE-09, A-10, A-11, thuật ngữ "Focus Reminder", "Off-goal prompt", dòng giao diện ngoài "Claude Code (prompt gửi đi)" → xoá.
- SRS-FR-091, SRS-FR-092, SRS-FR-093, SRS-FR-096, SRS-FR-097 (archived: add-session-goal) → sửa: Goal Line thành Target Box.
- SRS-FR-030, SRS-FR-066, SRS-FR-067, SRS-FR-080 (tiêu đề ô, nhấp đúp, kéo) giữ chữ: Target Box nằm ngoài tiêu đề ô như Goal Line trước đây.
- SRS-NFR-005 giữ: Session Goal vẫn lưu riêng, không ghi vào dữ liệu phiên của Claude Code. SRS-NFR-006, SRS-NFR-007 giữ: app không còn gửi gì thêm cho Claude Code.
- Code (cho /dev-update): src-tauri/src/session_goal.rs (`focus_reminder`, `reminder_body`, `GoalKeeper::hook` trả body), src-tauri/src/pane_commands.rs, panes.rs, pty/session.rs, commands.rs, lib.rs; src/components/TerminalPane.tsx (`GoalLine`), useSessionPanes.ts, src/api/sessions.ts cùng các test đi kèm.
- Spec: openspec/specs/session-goal (SRS-FR-091 đến SRS-FR-098) → /dev-update add-session-goal.
- Thiết kế: PO đã chọn kiểu B trên mockup (nhiều dòng, tối đa 3 dòng rồi cuộn, chữ đỏ) nên không cần /ux-design-ui.
Trả lời của PO (2026-10-22):
- BO-03 đổi thành "luôn thấy việc chính của mỗi phiên đang mở", đo bằng số thao tác để thấy việc chính = 0.

Diff đề xuất:

Phiên bản: BRD v3.1 → v4.0 (đổi BO-03, BR-09). SRS v1.9 → v1.10.

BRD:
- Mục 1 Tóm tắt: "Mỗi ô ghim việc chính của phiên, và Claude Code được nhắc để phiên chỉ làm đúng việc đó." → "Mỗi ô hiện việc chính của phiên bằng chữ đỏ, người dùng tự đối chiếu để phiên chỉ làm đúng việc đó."
- Mục 2 giữ gạch "Một phiên Claude Code dễ bị kéo sang việc thứ hai…".
- Mục 4 BO-03: "Mỗi phiên Claude Code chỉ làm một việc | Tỉ lệ prompt lạc đề được Claude Code nhắc…; tỉ lệ… nhắc nhầm | ≥ 9/10; ≤ 1/10 | …" → "Luôn thấy việc chính của mỗi phiên đang mở | Số thao tác để thấy việc chính của một ô đang mở đã có prompt | 0 thao tác | Đạt trong 2 tuần dùng thử ngay sau khi có tính năng".
- Mục 5 Trong phạm vi: "Ghim việc chính của mỗi phiên trên ô, sửa được; nhắc Claude Code giữ phiên trong việc chính." → "Hiện việc chính của mỗi phiên trên ô, sửa trực tiếp được." Ngoài phạm vi: thêm "nhắc hay ràng buộc Claude Code theo việc chính" vào đầu dòng hiện có.
- Mục 6 BR-09: "…; khi người dùng gửi một yêu cầu khác việc chính, Claude Code nhắc và đề nghị mở phiên mới thay vì làm luôn, trừ khi người dùng bảo cứ làm" → "Người dùng thấy và sửa được việc chính của mỗi phiên đang mở ngay trên ô; app không ràng buộc Claude Code theo việc chính" | BO-03 | Should.
- Mục 11 BO-03: → "trong 2 tuần dùng thử sau khi có tính năng, mọi ô đã có prompt đều hiện việc chính mà không cần thao tác nào."
- Mục 13 log thêm dòng CR-010 (bỏ nhắc lạc đề, ô target chữ đỏ; BO-03 đo bằng số thao tác = 0). Mục 14: dòng v4.0.

SRS:
- Mục giả định: A-10, A-11 → "Deleted (CR-010)".
- Thuật ngữ: "Session Goal" giữ, thêm "câu rỗng người dùng để lại cũng là Session Goal". "Goal Line" → "Target Box — ô chữ đỏ ngay dưới tiêu đề ô, hiện và sửa trực tiếp Session Goal, cao tối đa 3 dòng rồi cuộn". Bỏ "Focus Reminder", "Off-goal prompt".
- Mục 2.14 đổi tên "Hiện việc chính của phiên": luồng chính 1. gửi prompt đầu → Session Goal, Target Box hiện câu đó → SRS-FR-091, SRS-FR-092. Luồng thay thế A1 sửa trong Target Box → SRS-FR-093; A2 mở lại app hoặc Resume → SRS-FR-096, SRS-FR-097. Bỏ luồng 2 và E1.
- SRS-FR-091: "When the user sends a prompt in a pane whose session has no Session Goal, …" → "When the user sends a prompt in a pane whose session has no stored Session Goal, the system shall set that prompt as the Session Goal." Giải thích thêm: lấy nguyên văn, giữ xuống dòng; người dùng đã gõ vào Target Box trước prompt đầu, hay đã xoá trống nó, thì phiên đã có Session Goal nên prompt không ghi đè. Ví dụ âm mới: gõ "Sửa resume" vào Target Box rồi gửi "chạy test" → Session Goal vẫn "Sửa resume".
- SRS-FR-092 "Goal Line" → "Target Box": "The system shall show the Target Box below the header of every pane." Giải thích: chữ đỏ; cao theo nội dung tối đa 3 dòng, dài hơn thì cuộn trong ô; chưa có Session Goal thì ô trống kèm chữ gợi ý mờ; nhấp đúp hay kéo trong Target Box không phóng to, không kéo ô. Ví dụ: prompt đầu 5 dòng → Target Box hiện 3 dòng đầu, cuộn xem phần còn lại. Ví dụ: ô mới chưa gửi prompt → Target Box trống, có chữ gợi ý. Kiểm chứng: Demo.
- SRS-FR-093 "Edit session goal": "When the user confirms a new text in Edit Goal, …" → "When the Target Box loses focus after the user changed its text, the system shall replace the Session Goal with that text." Giải thích: bấm vào Target Box là sửa ngay, không có nút bút chì; Enter xuống dòng; Esc bỏ phần vừa gõ và trả câu cũ; câu rỗng được lưu, ô giữ trống và không tự điền lại. Ví dụ: sửa thành "Sửa resume trên Windows", bấm ra ngoài → thoát app mở lại vẫn thấy câu mới. Ví dụ âm: gõ "abc" rồi Esc → ô hiện câu cũ. Kiểm chứng: Test.
- SRS-FR-094, SRS-FR-095, SRS-FR-098 → "Deleted (CR-010)", giữ ID, bỏ nội dung.
- SRS-FR-096, SRS-FR-097: giữ câu EARS; ví dụ đổi "Goal Line" → "Target Box". SRS-FR-097 ví dụ âm: phiên chưa có prompt → Target Box trống.
- Mục 3 dòng "Session Goals" giữ.
- RULE-09 → "Deleted (CR-010)".
- Giao diện ngoài: bỏ dòng "Claude Code (prompt gửi đi) | Nhận Focus Reminder cùng prompt…".
- Màn hình Pane Grid: "Goal Line và sửa Session Goal" → "Target Box hiện và sửa Session Goal"; bỏ SRS-FR-094, SRS-FR-095, SRS-FR-098 khỏi danh sách.
- Bảng truy vết: SRS-FR-094, SRS-FR-095, SRS-FR-098 trạng thái "Deleted (CR-010)"; SRS-FR-091, SRS-FR-092, SRS-FR-093, SRS-FR-096, SRS-FR-097 "Baselined" (đổi theo CR-010).
- Lịch sử: dòng v1.10 "CR-010: bỏ Focus Reminder và luật lạc đề (xoá SRS-FR-094, SRS-FR-095, SRS-FR-098, RULE-09, A-10, A-11); Goal Line thành Target Box chữ đỏ sửa trực tiếp; theo BRD v4.0".

Backlog — thêm (áp sau GATE CR):
- 25 · Bỏ nhắc lạc đề, việc chính thành Target Box chữ đỏ · update-session-target-box · SRS-FR-091, SRS-FR-092, SRS-FR-093, SRS-FR-094, SRS-FR-095, SRS-FR-096, SRS-FR-097, SRS-FR-098 · phụ thuộc 22 · Should; CR-010; đổi hành vi đã archived (add-session-goal) → /dev-update.

Việc tiếp theo: /dev-update add-session-goal (mục 25).

## CR-011 — Stash phiên đang dở để mở lại sau
Ngày: 2026-10-22
Yêu cầu: "hiện tại tôi cần tạo một section bên side bar bên trái. section đó tên là "Stashed Sesion" bạn có thể đặt lại tên cho đúng chính tả hoặc nghe hay hơn. Mục đích của session này là dùng để đánh dấu các session chat có thể được mở lại trong tương lai do hiện tại công việc vẫn con dở và chưa thể xử lý được ngay. tôi muốn có nút stash lại ngay trên window session chat kế bên trái nút phóng to. khi bấm vào thì nó sẽ tự close session và lưu vào stash. nếu user sau đó click vào thì mở lại phiên đó." — tên section chốt: "Stashed Sessions".
Status: Approved (2026-10-22)
Trả lời của PO (2026-10-22):
- Mở lại từ Stashed Sessions → mục rời khỏi stash.
- Bấm Stash không hỏi, trừ khi ô đang bận (phiên `Running`/`Needs Approval` hoặc Pane Shell đang chạy lệnh) thì hỏi xác nhận.
- Stashed Sessions giữ lại giữa các lần mở app.
- Mỗi dòng có nút × để gỡ khỏi stash mà không mở lại, phiên vẫn còn trong lịch sử.
Ảnh hưởng:
- BO: không đổi. Stash phục vụ BO-02 (quay lại phiên cũ nhanh: bấm một dòng = 1 thao tác).
- BR-03 thêm vế để dành phiên đang dở → BRD minor.
- Chỉ thêm FR/NFR mới, không sửa câu EARS nào đã archived:
  - SRS-NFR-009 (archived: update-active-sessions, spec status-board) chỉ nói hai section → giữ nguyên, tint section thứ ba đặt ở NFR mới SRS-NFR-010.
  - SRS-FR-041 (archived: add-pane-maximize) liệt kê vùng bị che; Stashed Sessions nằm trong Sidebar nên vẫn bị che → giữ nguyên câu.
  - SRS-FR-015, SRS-FR-016, SRS-FR-017, SRS-FR-029, SRS-FR-062, SRS-FR-084 dùng lại, không sửa.
- Thuật ngữ "Sidebar" (chỉ tài liệu) thêm Stashed Sessions.
- Code (cho /dev-feature): src/components/WorkspaceSidebar.tsx (section mới), src/components/TerminalPane.tsx (nút Stash cạnh Maximize), useSessionPanes.ts, App.tsx; src-tauri lưu danh sách stash cạnh Open Panes / Session Goals.
- Thiết kế: dùng tokens có sẵn trong design/agent-deck/tokens.css; không có màn mới.

Diff đề xuất:

Phiên bản: BRD v4.0 → v4.1 (sửa BR-03). SRS v1.10 → v1.11.

BRD:
- Mục 5 Trong phạm vi: dòng "Xem và mở lại phiên Claude Code đã có trên máy, theo từng folder." → thêm "; để dành phiên đang dở vào danh sách riêng để mở lại sau."
- Mục 6 BR-03: "Người dùng mở lại một phiên cũ để làm tiếp; các phiên đang mở trong ô lúc thoát app tự mở lại đúng chỗ khi mở app" → thêm "; người dùng để dành một phiên đang dở (đóng ô của nó) vào một danh sách riêng và mở lại từ danh sách đó" | BO-02 | Must (giữ).
- Mục 13 log thêm dòng CR-011. Mục 14: dòng v4.1.

SRS:
- Thuật ngữ: "Sidebar" → "Cột trái chứa Workspace List, Active Sessions và Stashed Sessions". Thêm "Stashed Sessions — section trong Sidebar, dưới Active Sessions, liệt kê các phiên người dùng đã để dành". Thêm "Stash Dialog — hộp hiện khi bấm Stash trên ô đang bận, tiêu đề "Stash "<title>"?", hai nút Cancel · Stash, cùng các dòng cảnh báo như Close Dialog".
- Mục mới 2.15 "Để dành phiên đang dở": luồng chính 1. bấm Stash trên tiêu đề ô → ô đóng, phiên vào Stashed Sessions → SRS-FR-103, SRS-FR-104. 2. bấm dòng trong Stashed Sessions → phiên mở trong ô mới, rời stash → SRS-FR-108, SRS-FR-109. Thay thế: A1 ô đang bận → Stash Dialog → SRS-FR-105; A2 gỡ dòng bằng × → SRS-FR-110; A3 mở lại app → danh sách còn nguyên → SRS-FR-111. Ngoại lệ: E1 workspace `Missing` → SRS-FR-016, dòng ở lại; E2 lịch sử phiên không còn → SRS-FR-112.
- SRS-FR-103 — Stash button (BR-03, Should, Demo): "The system shall show a Stash button in the header of every pane immediately to the left of the Maximize button." Giải thích: ô chưa có lịch sử phiên trên đĩa (phiên mới chưa gõ gì) → nút bị tắt, vì không có gì để mở lại; Maximized Pane cũng có nút, bên trái nút Restore. Ví dụ: tiêu đề ô "agent-deck · Fix login bug" → thứ tự nút … Stash · Maximize · ×. Ví dụ âm: ô New Session chưa gửi prompt → nút Stash mờ, bấm không có gì xảy ra.
- SRS-FR-104 — Stash a pane (BR-03, Should, Test): "When the user chooses Stash on a pane that is not busy, the system shall close that pane and add its session to Stashed Sessions." Giải thích: "không bận" = phiên không `Running`/`Needs Approval` và Pane Shell không chạy lệnh; đóng như SRS-FR-029, SRS-FR-062 (kết thúc phiên và shell); không hiện Close Dialog; phiên vẫn còn trong Session History Panel; ô đã đóng không được nhớ theo SRS-FR-084. Ví dụ: ô "Fix login bug" `Idle`, bấm Stash → ô biến mất, Stashed Sessions có dòng "Fix login bug · mokairo". Ví dụ âm: bấm Stash → phiên không bị xoá, vẫn còn trong lịch sử.
- SRS-FR-105 — Confirm stashing a busy pane (BR-03, Should, Test): "If the user chooses Stash on a pane whose session is `Running` or `Needs Approval` or whose Pane Shell is running a command, then the system shall show the Stash Dialog for that pane before stashing it." Giải thích: dòng cảnh báo giống SRS-FR-027, SRS-FR-063; Cancel → không đổi gì; Stash → như SRS-FR-104. Ví dụ: ô `Running`, bấm Stash → hộp "Stash "Fix login bug"?" có dòng "Session is still running."; chọn Stash → phiên kết thúc, ô đóng, phiên vào Stashed Sessions. Ví dụ âm: chọn Cancel → ô vẫn chạy, Stashed Sessions không đổi.
- SRS-FR-106 — List stashed sessions (BR-03, Should, Test): "The system shall list in Stashed Sessions every stashed session across all workspaces, with its title and its workspace name, most recently stashed first." Ví dụ: stash "Fix login bug" (mokairo) lúc 14:00 rồi "Scaffold Tauri app" (agent-deck) lúc 14:10 → dòng đầu "Scaffold Tauri app · agent-deck". Ví dụ âm: phiên chưa từng stash → không có trong Stashed Sessions.
- SRS-FR-107 — Empty stashed sessions (BR-03, Should, Test): "While no session is stashed, the system shall show the message "No stashed sessions" in Stashed Sessions."
- SRS-FR-108 — Reopen a stashed session (BR-03, Should, Test): "When the user chooses a row in Stashed Sessions, the system shall resume that session in a new pane." Giải thích: resume như SRS-FR-013, đặt ô như SRS-FR-046; workspace `Missing` → từ chối như SRS-FR-016, dòng ở lại; Claude Code không khởi động được → SRS-FR-017. Ví dụ: bấm "Fix login bug · mokairo" → ô mới tiếp tục hội thoại cũ, gõ được ngay (1 thao tác, BO-02). Ví dụ âm: `mokairo` `Missing` → không mở ô, hiện "Folder not found", dòng vẫn ở Stashed Sessions.
- SRS-FR-109 — Unstash on open (BR-03, Should, Test): "When a stashed session opens in a pane, the system shall remove that session from Stashed Sessions." Giải thích: mở bằng bất kỳ đường nào (dòng stash, Resume trong Session History Panel). Ví dụ: Resume "Fix login bug" từ Session History Panel khi nó đang trong stash → ô mở, dòng biến khỏi Stashed Sessions.
- SRS-FR-110 — Remove from stash (BR-03, Should, Test): "When the user chooses × on a row in Stashed Sessions, the system shall remove that session from Stashed Sessions without changing its history." Giải thích: × hiện khi rê chuột lên dòng; không hỏi xác nhận; không mở ô. Ví dụ: bấm × trên "Fix login bug" → dòng biến mất, phiên vẫn còn trong Session History Panel. Ví dụ âm: bấm × → không có ô nào mở.
- SRS-FR-111 — Keep stash across launches (BR-03, Should, Test): "The system shall keep Stashed Sessions and their order between application launches." Ví dụ: stash 2 phiên, thoát app, mở lại → Stashed Sessions vẫn 2 dòng cùng thứ tự.
- SRS-FR-112 — Drop stashed sessions without history (BR-03, Should, Test): "If the history of a stashed session no longer exists, then the system shall remove that session from Stashed Sessions." Giải thích: phiên bị xoá vào Thùng rác trong app (SRS-FR-047, SRS-FR-073) hay ngoài app. Ví dụ âm: xoá "Fix login bug" trong Session History Panel → dòng biến khỏi Stashed Sessions.
- SRS-NFR-010 — Stashed Sessions tint (BR-03, Should, Analysis): "The system shall give the Stashed Sessions section a background tint different from the Workspace List and Active Sessions tints, with a contrast ratio of at most 1.25:1 against the sidebar background and a text contrast of at least 4.5:1, in both light and dark themes." Ví dụ: nền 1.10:1, chữ 12:1 → đạt.
- Mục 3 App settings: thêm dòng "Stashed Sessions | Mã phiên, workspace, thời điểm stash của từng phiên để dành | Không | Giữ lại giữa các lần mở app (SRS-FR-111); không ghi vào dữ liệu phiên của Claude Code (SRS-NFR-005)".
- Mục 7 Màn hình: thêm dòng "Cửa sổ chính · Stashed Sessions | Phiên để dành của mọi folder, bấm dòng để mở lại, × để gỡ; tint riêng của section | SRS-FR-106, SRS-FR-107, SRS-FR-108, SRS-FR-109, SRS-FR-110, SRS-FR-111, SRS-FR-112, SRS-NFR-010". Dòng Pane Grid thêm "nút Stash, Stash Dialog" và SRS-FR-103, SRS-FR-104, SRS-FR-105.
- Bảng truy vết: thêm SRS-FR-103 đến SRS-FR-112, SRS-NFR-010, BR-03, "Baselined".
- Lịch sử: dòng v1.11 "CR-011: Stashed Sessions trong Sidebar, nút Stash trên tiêu đề ô bên trái Maximize, hỏi khi ô bận, mở lại thì rời stash, × để gỡ, giữ giữa các lần mở app; thêm SRS-FR-103 đến SRS-FR-112, SRS-NFR-010; theo BRD v4.1".

Backlog — thêm (áp sau GATE CR):
- 26 · Để dành phiên đang dở vào Stashed Sessions · add-session-stash · SRS-FR-103, SRS-FR-104, SRS-FR-105, SRS-FR-106, SRS-FR-107, SRS-FR-108, SRS-FR-109, SRS-FR-110, SRS-FR-111, SRS-FR-112, SRS-NFR-010 · phụ thuộc 6, 10, 12, 24 · Should; CR-011; chỉ thêm FR mới → /dev-feature.

Việc tiếp theo: /dev-feature add-session-stash (mục 26).

## CR-012 — Theo dõi tiến độ phiên bằng check point
Ngày: 2026-10-25
Yêu cầu: "hiện tại tôi muốn làm thêm tính năng là theo dõi việc làm của AI agent trên một phiên làm việc. nghĩa là khi user làm việc, thao tác với AI agent trên phiên chat thì sẽ có một view để hiển thị brief lại step agent đang làm (theo kiểu thân thiện với con người, đọc vào là hiểu ngay nó đã và đang làm gì) hiển thị theo dạng một cái check point xong có tick xanh là đã làm hoạc tick vàng là đang làm gì" — brainstorm 2026-10-25 đã chốt (bản mô tả PO duyệt trong chat):
- Mục đích: chạy nhiều phiên dài, quay lại phiên nào cũng đọc lướt là biết phiên đã làm những việc lớn nào, đang dừng ở đâu.
- Mức check point: việc lặt vặt gộp vào check point đang chạy; chỉ mở dòng mới khi agent sang một việc lớn khác hẳn; mọi check point phục vụ Session Goal.
- Bật theo phiên: mở phiên mới thì hỏi "Theo dõi tiến độ phiên này?" (không chặn gõ prompt); Không → phiên không có view, không tốn gì; nút trên tiêu đề ô để bật lại giữa chừng (dựng lại từ lịch sử phiên) hoặc tắt; lựa chọn nhớ theo phiên; phiên có từ trước tính năng này mặc định tắt.
- View: dải Tiến độ ngay dưới Target Box, chỉ đọc; mỗi dòng ✓ xanh (xong) / ● vàng (đang làm), câu ngắn, dòng kết quả phụ, giờ; đầu dải "Tiến độ · 3/4", thu gọn về một dòng; cao tối đa ~4 dòng rồi cuộn, tự cuộn tới dòng đang làm.
- Nguồn: Claude Haiku gọi qua Claude Code bằng login sẵn có của PO (chấp nhận tốn thêm token model rẻ); không thêm tool hay luật vào phiên chính; không theo dõi Pane Shell; không đổi cấu hình Claude Code toàn máy; không tạo phiên mới trong lịch sử.
Status: Approved (2026-10-25)
Trả lời của PO (2026-10-25):
- BO mới BO-04 đo độ đúng: PO kiểm 10 phiên đã bật theo dõi, ≥ 8 phiên có danh sách check point không thiếu việc lớn và không tách thừa, trong 2 tuần dùng thử sau khi có tính năng.
- Chỉ cập nhật sau mỗi lượt làm việc của Claude Code (≤ 30 giây), không cập nhật theo nhịp trong lúc lượt đang chạy.
Ảnh hưởng:
- BO-04 mới → BRD major (v5.0). SRS-ID dưới BO-04 (qua BR-10): SRS-FR-113 đến SRS-FR-131, SRS-NFR-011, SRS-NFR-012, SRS-NFR-013.
- BRD mục 5 Ngoài phạm vi có "phân loại prompt bằng dịch vụ AI riêng" (CR-010): tóm tắt tiến độ không phân loại hay chặn prompt, đi qua Claude Code bằng login sẵn có → giữ dòng đó, thêm dòng Trong phạm vi và ràng buộc mục 8 để khỏi hiểu nhầm.
- SRS-NFR-007 (archived: add-session-history, spec session-history "Data stays on the machine") và A-07: "không gửi nội dung phiên ra mạng" — tóm tắt tiến độ đưa nội dung phiên cho Claude Code gửi lên máy chủ của nó → câu EARS phải thêm ngoại lệ → /dev-update add-session-history (chỉ spec, không đổi code).
- Chỉ dùng lại, không sửa: SRS-FR-091, SRS-FR-092, SRS-FR-096 (Target Box nằm trên dải Tiến độ), SRS-FR-103 (nút Stash: nút Tracking đứng bên trái nó), SRS-NFR-005 (lần gọi tóm tắt không ghi lịch sử phiên), SRS-NFR-006 (không đổi cấu hình toàn máy), SRS-NFR-008 (nhãn app tiếng Anh; nội dung check point theo ngôn ngữ của phiên), SRS-FR-047/SRS-FR-073 (phiên vào Thùng rác thì bỏ bản ghi tiến độ).
- Code (cho /dev-feature): src-tauri/src/hooks.rs (đã có `Stop`), module mới lưu Progress Record cạnh session_goal.rs, launcher gọi `claude -p --model haiku --safe-mode --no-session-persistence` (chưa chạy thử trên Claude Code 2.1.310), src/components/TerminalPane.tsx (nút Tracking, Tracking Prompt, Progress Strip), useSessionPanes.ts.
- Thiết kế: mockup phương án A trong brainstorm; dùng tokens có sẵn (--running cho ✓, --approval cho ●); không có màn mới.

Diff đề xuất:

Phiên bản: BRD v4.1 → v5.0 (thêm BO-04). SRS v1.11 → v1.12.

BRD:
- Mục 1 Tóm tắt: thêm câu "Với phiên người dùng bật theo dõi, ô hiện danh sách các việc lớn phiên đã làm và đang làm, để quay lại phiên dài là nắm ngay tiến độ."
- Mục 2: thêm gạch "Phiên chạy dài, quay lại sau vài giờ thì không nhớ phiên đã làm những gì và đang dừng ở đâu; đọc lại log tool thì quá dài."
- Mục 4: BO-04 | Nắm lại tiến độ một phiên dài mà không phải đọc log | Số phiên đã bật theo dõi có danh sách check point không thiếu việc lớn nào và không tách thừa, trên 10 phiên PO kiểm | ≥ 8/10 | Đạt trong 2 tuần dùng thử ngay sau khi có tính năng.
- Mục 5 Trong phạm vi: thêm "Theo dõi tiến độ từng phiên bằng danh sách việc lớn đã làm và đang làm, bật hay tắt theo phiên."
- Mục 6: BR-10 | Người dùng chọn theo dõi tiến độ cho từng phiên; khi bật, ô hiện danh sách các việc lớn phiên đã làm và đang làm, tự cập nhật sau mỗi lượt làm việc của Claude Code, chỉ để đọc; app không thêm gì vào phiên Claude Code | BO-04 | Should.
- Mục 8 Ràng buộc: thêm "Tóm tắt tiến độ dùng model rẻ của Claude qua login Claude Code sẵn có trên máy, không cần khoá API riêng; chỉ chạy cho phiên người dùng đã bật theo dõi."
- Mục 11: thêm "BO-04: trong 2 tuần dùng thử sau khi có tính năng, PO kiểm 10 phiên đã bật theo dõi, ≥ 8 phiên có danh sách check point không thiếu việc lớn và không tách thừa."
- Mục 13 log thêm dòng CR-012. Mục 14: dòng v5.0.

SRS:
- Mục đích: thêm BO-03, BO-04; "của BRD v2.5" → "của BRD v5.0". Phạm vi: "BR-01 đến BR-08" → "BR-01 đến BR-10".
- A-07 → "Ứng dụng không gửi dữ liệu phiên ra khỏi máy, trừ phần lịch sử phiên đưa cho Claude Code tóm tắt khi người dùng đã bật Progress Tracking cho phiên đó (CR-012)".
- A-12 mới: "BO-04 kiểm bằng cách PO chấm 10 phiên đã bật Progress Tracking trong 2 tuần dùng thử: so Checkpoint List với lịch sử phiên, đếm phiên không thiếu việc lớn và không tách thừa" | PO.
- Thuật ngữ thêm: Progress Tracking — việc app theo dõi tiến độ của một phiên, bật/tắt theo phiên · Checkpoint — một việc lớn của phiên theo RULE-10, có trạng thái `Done` hoặc `In progress`, câu tóm tắt, dòng kết quả (có thể trống), giờ bắt đầu · Checkpoint List — các Checkpoint của một phiên theo thứ tự bắt đầu · Progress Strip — dải ngay dưới Target Box hiện Checkpoint List, đầu dải "Progress · <số Done>/<tổng>" · Tracking Prompt — thanh dưới Target Box của phiên mới "Track progress for this session?", hai nút Track · No · Tracking button — nút trên tiêu đề ô bật/tắt Progress Tracking · Progress Record — lựa chọn Progress Tracking, Checkpoint List và trạng thái thu gọn của một phiên.
- Mục mới 2.16 "Theo dõi tiến độ phiên": luồng chính 1. phiên mới → Tracking Prompt → Track → SRS-FR-113, SRS-FR-114. 2. Claude Code xong lượt → Checkpoint List cập nhật, Progress Strip hiện → SRS-FR-124, SRS-FR-118, SRS-FR-119. Thay thế: A1 No → SRS-FR-115; A2 bật giữa chừng bằng Tracking button → SRS-FR-116, SRS-FR-117; A3 tắt → SRS-FR-116, SRS-FR-125; A4 thu gọn/mở → SRS-FR-122, SRS-FR-123; A5 mở lại app hoặc Resume → SRS-FR-129, SRS-FR-130; A6 `/clear` → SRS-FR-131. Ngoại lệ: E1 cập nhật lỗi → SRS-FR-128.
- SRS-FR-113 — Tracking Prompt (BR-10, Should, Demo): "When a pane starts a new session, the system shall show the Tracking Prompt below the Target Box of that pane." Giải thích: không chặn gõ prompt; chưa chọn thì Progress Tracking tắt; Resume không hiện Tracking Prompt (SRS-FR-130). Ví dụ: New Session → dưới Target Box hiện "Track progress for this session?  Track · No", gõ prompt được ngay. Ví dụ âm: Resume phiên cũ → không có Tracking Prompt.
- SRS-FR-114 — Turn tracking on from the prompt (BR-10, Should, Test): "When the user chooses Track in the Tracking Prompt, the system shall turn Progress Tracking on for that session and hide the Tracking Prompt." Ví dụ: bấm Track → thanh biến mất; xong lượt đầu thì Progress Strip hiện.
- SRS-FR-115 — Decline tracking (BR-10, Should, Test): "When the user chooses No in the Tracking Prompt, the system shall hide the Tracking Prompt and keep Progress Tracking off for that session." Giải thích: tắt thì không có Progress Strip và không gọi tóm tắt. Ví dụ âm: bấm No, chạy 5 lượt → không có Progress Strip, không có lần gọi tóm tắt nào.
- SRS-FR-116 — Tracking button (BR-10, Should, Demo): "The system shall show a Tracking button in the header of every pane immediately to the left of the Stash button." Giải thích: bấm để bật hoặc tắt Progress Tracking của phiên trong ô; khi bật nút có dạng đang chọn; Pane Shell không có Progress Tracking. Ví dụ: thứ tự nút … Tracking · Stash · Maximize · ×.
- SRS-FR-117 — Track an ongoing session (BR-10, Should, Test): "When the user turns Progress Tracking on for a session that already has turns, the system shall build its Checkpoint List from the whole session history." Giải thích: đọc lịch sử phiên, không sửa (SRS-NFR-005); Checkpoint List đã có từ lần bật trước thì cập nhật tiếp từ chỗ dừng. Ví dụ: phiên 12 lượt chọn No, bấm Tracking → trong 30 giây Progress Strip hiện các việc lớn của 12 lượt đó.
- SRS-FR-118 — Progress Strip (BR-10, Should, Demo): "While Progress Tracking is on for a session whose Checkpoint List is not empty, the system shall show the Progress Strip below the Target Box of its pane." Ví dụ: 3 Done, 1 In progress → đầu dải "Progress · 3/4". Ví dụ âm: vừa bật, chưa xong lượt nào → không có Progress Strip.
- SRS-FR-119 — Checkpoint row (BR-10, Should, Demo): "The system shall show each Checkpoint in the Progress Strip with its state mark, its summary, its result line when it has one, and its start time." Giải thích: `Done` dấu ✓ xanh, `In progress` dấu ● vàng; câu tóm tắt và dòng kết quả viết theo ngôn ngữ người dùng dùng trong phiên (không phải nhãn của app, SRS-NFR-008); không sửa được. Ví dụ: "✓ Viết spec add-session-stash · 11 yêu cầu, đã duyệt · 14:20".
- SRS-FR-120 — Progress Strip height (BR-10, Should, Demo): "While the Progress Strip is expanded, the system shall show at most 4 Checkpoint rows and let the rest scroll inside the strip." Ví dụ: 10 Checkpoint → thấy 4 dòng, cuộn trong dải để xem phần còn lại.
- SRS-FR-121 — Scroll to the work in progress (BR-10, Should, Test): "When the Checkpoint List of a session changes, the system shall scroll its Progress Strip to the latest Checkpoint in progress." Ví dụ: 10 Checkpoint, dòng 10 `In progress` → dải cuộn để thấy dòng 10.
- SRS-FR-122 — Collapse the Progress Strip (BR-10, Should, Test): "When the user collapses the Progress Strip, the system shall show it as one line with the number of Done Checkpoints, the total, and the summary of the latest Checkpoint in progress." Ví dụ: thu gọn → "Progress · 3/4 · Dựng section Stashed Sessions ở cột trái".
- SRS-FR-123 — Expand the Progress Strip (BR-10, Should, Test): "When the user expands a collapsed Progress Strip, the system shall show its Checkpoint rows again." 
- SRS-FR-124 — Update after each turn (BR-10, Should, Test): "When Claude Code finishes a turn in a session whose Progress Tracking is on, the system shall update its Checkpoint List within 30 seconds." Giải thích: chỉ cập nhật sau lượt, không cập nhật giữa lượt (PO chốt 2026-10-25); lượt không có gì mới thì không gọi tóm tắt. Ví dụ: lượt xong lúc 15:00:00 → Progress Strip đổi trước 15:00:30. Ví dụ âm: lượt đang chạy 20 phút → Checkpoint List không đổi tới khi lượt xong.
- SRS-FR-125 — Turn tracking off (BR-10, Should, Test): "When the user turns Progress Tracking off for a session, the system shall hide its Progress Strip and stop updating its Checkpoint List." Giải thích: Checkpoint List được giữ; bật lại thì hiện lại và cập nhật tiếp (SRS-FR-117). Ví dụ âm: tắt rồi chạy 3 lượt → không có lần gọi tóm tắt nào.
- SRS-FR-126 — New Checkpoint only for new major work (BR-10, Should, Analysis): "When the system updates a Checkpoint List, the system shall add a new Checkpoint only for work that RULE-10 counts as a new Checkpoint." Ví dụ: đang "Thêm nút Stash", agent đọc 3 file, chạy test, sửa lỗi gõ nhầm → vẫn một Checkpoint. Ví dụ: agent chuyển sang "Viết migration lưu stash" → thêm Checkpoint mới. Kiểm chứng theo A-12.
- SRS-FR-127 — Done only on evidence (BR-10, Should, Analysis): "The system shall mark a Checkpoint `Done` only when the session history shows that its work finished per RULE-11." Ví dụ âm: agent sang việc khác khi việc cũ còn test đỏ → việc cũ vẫn `In progress`.
- SRS-FR-128 — Report update failure (BR-10, Should, Test): "If an update of a Checkpoint List fails, then the system shall keep the current Checkpoint List and show "Couldn't update" in the header of its Progress Strip." Giải thích: chữ biến mất ở lần cập nhật thành công sau; không bao giờ xoá Checkpoint List vì lỗi; ghi vào diagnostic log. Ví dụ: mất mạng sau lượt → danh sách cũ còn nguyên, đầu dải có "Couldn't update".
- SRS-FR-129 — Keep progress across launches (BR-10, Should, Test): "The system shall keep the Progress Record of each session between application launches." Giải thích: lịch sử phiên không còn (Thùng rác, xoá ngoài app) thì bỏ Progress Record. Ví dụ: bật theo dõi, có 4 Checkpoint, thoát app, mở lại → ô mở lại hiện đúng 4 Checkpoint và trạng thái thu gọn.
- SRS-FR-130 — Resume a session without a Progress Record (BR-10, Should, Test): "When the user resumes a session that has no Progress Record, the system shall keep Progress Tracking off for that session." Giải thích: không hiện Tracking Prompt; muốn bật thì dùng Tracking button. Ví dụ âm: Resume phiên từ trước CR-012 → không Tracking Prompt, không Progress Strip.
- SRS-FR-131 — Tracking after /clear (BR-10, Should, Test): "When Claude Code starts a new session in a pane after `/clear`, the system shall apply the Progress Tracking choice of the previous session in that pane to the new session." Giải thích: phiên mới có Checkpoint List rỗng, như Session Goal mới (SRS-FR-091). Ví dụ: phiên đang bật, `/clear` → phiên mới bật, Progress Strip ẩn tới khi xong lượt đầu.
- SRS-NFR-011 — Pane session untouched (BR-10, Should, Inspection): "The system shall not add any instruction, tool or text to the Claude Code session running in a pane for Progress Tracking." Ví dụ âm: so lịch sử phiên bật và tắt theo dõi → không có dòng nào do app thêm.
- SRS-NFR-012 — No history from summaries (BR-10, Should, Test): "The system shall not create any Claude Code session history when it updates a Checkpoint List." Ví dụ âm: 20 lần cập nhật → Session History Panel không có phiên mới, folder `~/.claude/projects` không thêm file.
- SRS-NFR-013 — Summary model and login (BRD mục 8, Should, Inspection): "The system shall update Checkpoint Lists with the Claude Haiku model through the user's existing Claude Code login." Giải thích: không cần khoá API; không chạy CLAUDE.md, hook, MCP của người dùng cho lần gọi đó. Ví dụ âm: máy không có `ANTHROPIC_API_KEY` → cập nhật vẫn chạy.
- SRS-NFR-007 (sửa): "The system shall not send session content or session history to any network destination except through Claude Code for a session whose Progress Tracking is on." Giải thích thêm: ngoại lệ là lần gọi tóm tắt (SRS-NFR-013); phiên tắt Progress Tracking vẫn không có dữ liệu nào ra khỏi máy do app. Sửa ở CR-012: trước không có ngoại lệ.
- Mục 3 Dữ liệu: bảng mới "Progress Record" (Phiên · Progress Tracking bật/tắt/chưa chọn · Checkpoint List · Thu gọn · Vị trí đã tóm tắt tới trong lịch sử phiên); App settings thêm dòng "Progress Records | Progress Record theo mã phiên | Không | Giữ lại giữa các lần mở app (SRS-FR-129); không ghi vào dữ liệu phiên của Claude Code (SRS-NFR-005)".
- Mục 4: RULE-10 "Một Checkpoint là một việc lớn phục vụ Session Goal; thao tác nhỏ cho việc đang làm (đọc file, chạy lệnh, test, sửa lỗi vặt của chính việc đó) thuộc Checkpoint đang làm; việc lớn khác hẳn việc đang làm là Checkpoint mới." | BR-10. RULE-11 "Checkpoint xong khi lịch sử phiên cho thấy việc đó đã kết thúc: Claude Code báo đã xong, đã commit, hoặc kiểm chứng của việc đó đạt; sang việc khác mà không có dấu hiệu xong thì việc cũ vẫn `In progress`." | BR-10.
- Mục 6 Giao diện ngoài: thêm "Claude Code (tóm tắt tiến độ) | Gửi Session Goal, Checkpoint List và phần lịch sử phiên mới; nhận Checkpoint List mới | Sau mỗi lượt của phiên bật Progress Tracking (SRS-FR-124) | Lỗi → SRS-FR-128".
- Mục 7 Màn hình: dòng Pane Grid thêm "Tracking button, Tracking Prompt, Progress Strip" và SRS-FR-113 đến SRS-FR-131.
- Mục 8 Báo cáo: thêm "BO-04 không có báo cáo trong app: kiểm theo A-12."
- Mục 11: "SRS-FR-001 đến SRS-FR-112" → "SRS-FR-001 đến SRS-FR-131"; "SRS-NFR-001 đến SRS-NFR-010" → "SRS-NFR-001 đến SRS-NFR-013".
- Bảng truy vết: thêm SRS-FR-113 đến SRS-FR-131, SRS-NFR-011 đến SRS-NFR-013, BR-10 (SRS-NFR-013: BRD mục 8), "Baselined".
- Lịch sử: dòng v1.12 "CR-012: Progress Tracking bật theo phiên (Tracking Prompt, Tracking button), Progress Strip dưới Target Box chỉ đọc, Checkpoint cập nhật sau mỗi lượt ≤ 30 giây bằng Claude Haiku qua login Claude Code, giữ giữa các lần mở app; sửa SRS-NFR-007, A-07; thêm SRS-FR-113 đến SRS-FR-131, SRS-NFR-011 đến SRS-NFR-013, RULE-10, RULE-11, A-12; theo BRD v5.0".

Backlog — thêm (áp sau GATE CR):
- 27 · Cho phép tóm tắt tiến độ đi qua Claude Code · update-session-data-boundary · SRS-NFR-007 · phụ thuộc 5 · Should; CR-012; đổi câu SRS-NFR-007 đã archived → /dev-update; chỉ spec.
- 28 · Theo dõi tiến độ phiên bằng check point · add-session-progress · SRS-FR-113, SRS-FR-114, SRS-FR-115, SRS-FR-116, SRS-FR-117, SRS-FR-118, SRS-FR-119, SRS-FR-120, SRS-FR-121, SRS-FR-122, SRS-FR-123, SRS-FR-124, SRS-FR-125, SRS-FR-126, SRS-FR-127, SRS-FR-128, SRS-FR-129, SRS-FR-130, SRS-FR-131, SRS-NFR-011, SRS-NFR-012, SRS-NFR-013 · phụ thuộc 3, 19, 25, 26, 27 · Should; CR-012; phục vụ BO-04; chỉ thêm FR mới → /dev-feature.

Việc tiếp theo: /dev-update (mục 27, SRS-NFR-007) rồi /dev-feature add-session-progress (mục 28).

## CR-013 — Vùng tóm tắt trạng thái ở đầu cửa sổ (One UI)
Ngày: 2026-11-20
Yêu cầu: "thêm CR-013 cho vùng đỉnh One UI và 3 chuỗi chữ (PO xác nhận chữ ngay trong bước này)" — từ thiết kế One UI đã duyệt (`design/agent-deck/oneui/design.html`, `design/agent-deck/brief.md` mục "Đã chốt cho One UI", 2026-11-20).
Status: Approved (2026-11-20)
Ảnh hưởng:
- BR-06 (thấy phiên nào cần mình "trên danh sách folder và danh sách phiên đang mở") → thêm nơi thứ ba: đầu cửa sổ. BR-07 (từ dấu báo trạng thái chuyển thẳng tới ô) → dùng lại, nút "Go to" trên vùng tóm tắt là một dấu báo trạng thái. BO-01 không đổi: chỉ số vẫn đo trên dòng phiên, dòng folder, badge ô phóng to.
- Dùng lại, không sửa: SRS-FR-034 (≤ 3 giây — vùng tóm tắt có FR riêng), SRS-FR-044 (badge ô phóng to thay vùng tóm tắt khi phóng to), SRS-FR-045 (luật "gấp nhất" cho nút Go to), SRS-FR-052 (thứ tự gấp), SRS-FR-036 (`Status unavailable` không đếm), SRS-FR-010 ("No sessions yet").
- Code (cho /dev-feature): App.tsx (vùng mới trên PaneGrid), useSessionPanes.ts / sessionList.ts (đếm theo trạng thái, phiên gấp nhất — đã có cho SRS-FR-045), TerminalPane.tsx (badge "need you" hiện có), index.css / tokens.css (lớp `--oneui-*`).
- Thiết kế: `design/agent-deck/oneui/design.html`. Lệch cần sửa ở bản thiết kế: Active Sessions rỗng phải là "No active sessions" (SRS-FR-053), bản vẽ ghi "No open sessions"; nút Go to trong bản vẽ trỏ phiên Needs Approval trong khi có phiên Error — theo SRS-FR-045 phải trỏ phiên Error.
- Ngoài SRS, không cần CR: bo góc, thẻ, icon tròn, hộp thoại kiểu One UI (chỉ là hình, như Signal Deck / Sidebar Refresh).
Trả lời của PO (2026-11-20):
- Chữ: "All clear" khi có phiên đang mở mà không phiên nào `Needs Approval` / `Error`; tiêu đề "Agent Deck" + dòng phụ "No sessions running" khi chưa mở phiên nào; Session History Panel rỗng giữ "No sessions yet" (SRS-FR-010), không thêm chữ mới.

Diff đề xuất:

Phiên bản: BRD v5.0 → v5.1 (sửa BR-06, không đổi BO). SRS v1.12 → v1.13.

BRD:
- BR-06: "Người dùng thấy ngay trên danh sách folder và danh sách phiên đang mở phiên nào đang chạy, phiên nào cần duyệt, phiên nào lỗi" → "Người dùng thấy ngay trên danh sách folder, danh sách phiên đang mở và phần tóm tắt ở đầu cửa sổ phiên nào đang chạy, phiên nào cần duyệt, phiên nào lỗi".
- Mục 13 log thêm dòng CR-013. Mục 14: dòng v5.1 "CR-013: BR-06 thêm phần tóm tắt trạng thái ở đầu cửa sổ".

SRS:
- Thuật ngữ thêm: Status Summary — vùng đầu cửa sổ, trên cột trái và Pane Grid, tóm tắt trạng thái các phiên đang mở trong ô; có dạng mở rộng (chữ lớn + số đếm) và dạng thu gọn (một dòng) · Go-to button — nút "Go to <tiêu đề phiên>" trong Status Summary.
- Mục mới 2.17 "Tóm tắt trạng thái đầu cửa sổ": luồng chính 1. phiên trong ô đổi trạng thái → Status Summary cập nhật ≤ 3 giây → SRS-FR-132, SRS-FR-133, SRS-FR-140. 2. người dùng bấm Go-to button → tới ô gấp nhất → SRS-FR-136. Thay thế: A1 không phiên nào cần mình → SRS-FR-134; A2 chưa mở phiên nào → SRS-FR-135; A3 focus vào ô hoặc cửa sổ hẹp → thu gọn → SRS-FR-137, SRS-FR-138; A4 có Maximized Pane → ẩn, badge SRS-FR-044 thay → SRS-FR-139.
- SRS-FR-132 — Status Summary headline (BR-06, Should, Test): "While at least one session open in a pane is `Needs Approval` or `Error`, the system shall show in the Status Summary the number of those sessions followed by "need you"." Ví dụ: 2 phiên `Needs Approval`, 1 phiên `Error` → "3 need you". Ví dụ âm: phiên `Status unavailable` (SRS-FR-036) không được đếm.
- SRS-FR-133 — Status Summary counts (BR-06, Should, Test): "While at least one session is open in a pane, the system shall show in the Status Summary the number of sessions open in a pane in each of the states `Needs Approval`, `Error` and `Running`." Giải thích: trạng thái có 0 phiên thì không hiện số của nó; mỗi số có dấu trạng thái của mình. Ví dụ: 2 `Needs Approval`, 1 `Error`, 5 `Running` → "2 need approval · 1 error · 5 running". Ví dụ âm: 0 `Error` → không có mục error.
- SRS-FR-134 — All clear (BR-06, Should, Test): "While at least one session is open in a pane and none of them is `Needs Approval` or `Error`, the system shall show "All clear" as the headline of the Status Summary." Ví dụ: 3 phiên `Running` → "All clear", "3 running".
- SRS-FR-135 — No session open (BR-06, Should, Test): "While no session is open in a pane, the system shall show "Agent Deck" as the headline of the Status Summary and "No sessions running" below it." Ví dụ: mở app lần đầu → "Agent Deck" / "No sessions running".
- SRS-FR-136 — Jump from the Status Summary (BR-07, Should, Demo): "When the user clicks the Go-to button of the Status Summary, the system shall move keyboard focus to the pane of the most urgent session." Giải thích: gấp nhất theo SRS-FR-045 (`Error` trước `Needs Approval`, cùng trạng thái thì vào trạng thái sớm nhất); nút chỉ hiện khi SRS-FR-132 đang hiện; nhãn "Go to <tiêu đề phiên đó>". Ví dụ: ô 2 `Needs Approval` từ 14:00, ô 3 `Error` từ 14:05 → nút "Go to <tiêu đề ô 3>", bấm → ô 3 được focus.
- SRS-FR-137 — Collapse while working in a pane (BR-06, Should, Test): "While keyboard focus is in a pane, the system shall show the Status Summary collapsed to one line." Giải thích: một dòng vẫn có headline, các số đếm và Go-to button; focus ra cột trái hoặc Session History Panel thì mở rộng lại. Ví dụ: bấm vào ô 1 → Status Summary còn một dòng cao ≤ 48 px.
- SRS-FR-138 — Collapse in a narrow window (BR-06, Should, Test): "While the window is narrower than 1100 px, the system shall show the Status Summary collapsed to one line." Ví dụ: kéo cửa sổ còn 960 px, focus ở cột trái → vẫn một dòng.
- SRS-FR-139 — Hide while maximized (BR-06, Should, Test): "While a pane is maximized, the system shall hide the Status Summary." Giải thích: badge của Maximized Pane (SRS-FR-044) giữ BO-01. Ví dụ: phóng to ô 1 → không còn Status Summary, ô che hết cửa sổ dưới thanh tiêu đề.
- SRS-FR-140 — Status Summary update latency (BR-06, Should, Test): "When a session open in a pane changes state, the system shall update the Status Summary within 3 seconds." Ví dụ: ô 3 sang `Needs Approval` lúc 14:02:00 → "1 need you" trước 14:02:03.
- Mục 7 Màn hình: thêm dòng "Cửa sổ chính · Status Summary | Tóm tắt số phiên cần mình và số phiên theo trạng thái, Go-to button, thu gọn khi focus ở ô hoặc cửa sổ hẹp, ẩn khi phóng to | SRS-FR-132, SRS-FR-133, SRS-FR-134, SRS-FR-135, SRS-FR-136, SRS-FR-137, SRS-FR-138, SRS-FR-139, SRS-FR-140".
- Mục 11: "SRS-FR-001 đến SRS-FR-131" → "SRS-FR-001 đến SRS-FR-140".
- Bảng truy vết: thêm SRS-FR-132 đến SRS-FR-140 (BR-06; SRS-FR-136: BR-07), "Baselined".
- Lịch sử: dòng v1.13 "CR-013: Status Summary ở đầu cửa sổ (headline "N need you" / "All clear" / "Agent Deck · No sessions running", số đếm theo trạng thái, Go-to button, thu gọn khi focus ở ô hoặc cửa sổ < 1100 px, ẩn khi phóng to); thêm SRS-FR-132 đến SRS-FR-140; theo BRD v5.1".

Backlog — thêm (áp sau GATE CR):
- 29 · Tóm tắt trạng thái ở đầu cửa sổ và giao diện One UI · add-status-summary · SRS-FR-132, SRS-FR-133, SRS-FR-134, SRS-FR-135, SRS-FR-136, SRS-FR-137, SRS-FR-138, SRS-FR-139, SRS-FR-140 · phụ thuộc 9, 10, 12 · Should; CR-013; phục vụ BO-01; chỉ thêm FR mới → /dev-feature; hình One UI theo `design/agent-deck/oneui/` đi cùng mục này.

Việc tiếp theo: sửa 2 chỗ lệch trong `design/agent-deck/oneui/design.html` (No active sessions; Go to trỏ phiên Error), rồi /dev-feature add-status-summary (mục 29).

## CR-014 — Bỏ vùng tóm tắt trạng thái và nút Status Latency ở đầu cửa sổ
Ngày: 2026-11-22
Yêu cầu: "bỏ phần view "All clear" phía trên cửa sổ ứng dụng này đi" → "mở CR bỏ Status Summary và status latency".
Status: Approved (2026-11-22)
Trả lời của PO (2026-11-22):
- Status Latency: bỏ nút và báo cáo trong app (SRS-FR-039); vẫn ghi độ trễ (SRS-FR-038); BO-01 đọc số thẳng từ file bản ghi.
Ảnh hưởng:
- SRS-FR-132, SRS-FR-133, SRS-FR-134, SRS-FR-135, SRS-FR-136, SRS-FR-137, SRS-FR-138, SRS-FR-139, SRS-FR-140 (archived: add-status-summary, `openspec/specs/status-summary/` → /dev-update).
- SRS-FR-039 (archived: add-status-latency-report, update-status-highlight; `openspec/specs/status-latency/` → /dev-update).
- Giữ, không sửa: SRS-FR-038 (ghi độ trễ), SRS-FR-044 (badge ô phóng to), SRS-FR-045 (luật gấp nhất, Active Sessions còn dùng), SRS-FR-034.
- BR-06: bỏ "phần tóm tắt ở đầu cửa sổ". BR-07 không đổi (Go-to button chỉ là một trong các dấu báo). BO-01 không đổi chỉ số; chỗ đọc số đổi từ báo cáo trong app sang file bản ghi.
- Q-01 (SRS mục 13): câu trả lời "BO-01 báo cáo Status Latency trong app" hết đúng.
- Code (cho /dev-update): src/components/StatusSummary.tsx (StatusSummary, LatencyBar, LatencyButton), src/components/StatusLatencyReport.tsx, src/App.tsx (vùng trên PaneGrid, reportOpen), src/api/sessions.ts + src-tauri/src/latency_commands.rs (lệnh đọc báo cáo), test trong src/App.test.tsx. Giữ src-tauri/src/status_latency.rs, latencyLog.ts (ghi `status-latency.jsonl`).
- Thiết kế (không sửa ở đây → /design-ui): `design/agent-deck/oneui/design.html` và `design/agent-deck/brief.md` vẫn vẽ vùng "All clear". Hình One UI (bo góc, thẻ, token `--oneui-*`) ngoài SRS, giữ nguyên.

Diff đề xuất:

Phiên bản: BRD v5.1 → v5.2 (sửa BR-06, không đổi BO). SRS v1.13 → v1.14.

BRD:
- BR-06: "Người dùng thấy ngay trên danh sách folder, danh sách phiên đang mở và phần tóm tắt ở đầu cửa sổ phiên nào đang chạy, phiên nào cần duyệt, phiên nào lỗi" → "Người dùng thấy ngay trên danh sách folder và danh sách phiên đang mở phiên nào đang chạy, phiên nào cần duyệt, phiên nào lỗi".
- Mục 13 log thêm dòng CR-014. Mục 14: dòng v5.2 "CR-014: BR-06 bỏ phần tóm tắt trạng thái ở đầu cửa sổ; BO-01 đọc số từ file bản ghi độ trễ".

SRS:
- Thuật ngữ: Status Summary, Go-to button → giữ dòng, thêm "Deleted (CR-014)".
- Mục 2.17: luồng chính/thay thế thay bằng "Deleted (CR-014)"; SRS-FR-132, SRS-FR-133, SRS-FR-134, SRS-FR-135, SRS-FR-136, SRS-FR-137, SRS-FR-138, SRS-FR-139, SRS-FR-140 giữ tiêu đề, thân thành "Deleted (CR-014)".
- Mục 2.8: luồng chính bỏ bước 2, 3 (mở báo cáo); bỏ A1. SRS-FR-039 → "Deleted (CR-014)". SRS-FR-038 Giải thích: "dữ liệu để đo BO-01 (Q-01); PO đọc thẳng file `status-latency.jsonl`".
- Mục 3 (Status Change Record): "giữ đủ 14 ngày gần nhất cho SRS-FR-039" → "giữ đủ 14 ngày gần nhất để đo BO-01".
- Mục 7 Màn hình: xoá dòng "Cửa sổ chính · Status Summary" và dòng "Status Latency".
- Mục 8 Báo cáo: dòng Status Latency → Tần suất "Khi PO đo", FR "SRS-FR-038", thêm ghi chú "không có màn hình trong app (CR-014); PO tính tỉ lệ từ file bản ghi".
- Mục 11: "trừ SRS-FR-022, SRS-FR-031, SRS-FR-094, SRS-FR-095, SRS-FR-098 đã xoá" → thêm SRS-FR-039, SRS-FR-132 đến SRS-FR-140.
- Mục 13 Q-01: "BO-01 báo cáo Status Latency trong app" → "BO-01 đọc file bản ghi độ trễ (CR-014)".
- Bảng truy vết: SRS-FR-039, SRS-FR-132, SRS-FR-133, SRS-FR-134, SRS-FR-135, SRS-FR-136, SRS-FR-137, SRS-FR-138, SRS-FR-139, SRS-FR-140 → "Deleted (CR-014)".
- Lịch sử: dòng v1.14 "CR-014: bỏ Status Summary và báo cáo Status Latency trong app (xoá SRS-FR-039, SRS-FR-132 đến SRS-FR-140); vẫn ghi độ trễ (SRS-FR-038); theo BRD v5.2".

Backlog — thêm (áp sau GATE CR):
- 30 · Bỏ Status Summary và nút Status Latency · remove-status-summary · SRS-FR-039, SRS-FR-132, SRS-FR-133, SRS-FR-134, SRS-FR-135, SRS-FR-136, SRS-FR-137, SRS-FR-138, SRS-FR-139, SRS-FR-140 · phụ thuộc 4, 29 · Should; CR-014; đổi hành vi đã archived của mục 4, 29 → /dev-update.

Việc tiếp theo: /dev-update remove-status-summary (mục 30); /design-ui sửa bản One UI bỏ vùng "All clear".

## CR-015 — Bỏ Target Box, theo dõi tiến độ phiên và đo độ trễ trạng thái
Ngày: 2026-11-23
Yêu cầu: "1. gỡ bỏ target (màu đỏ) ra khỏi view của ứng dụng. 2. gỡ bỏ tính năng "track progress for this session" 3. gỡ bỏ luôn tính năng status latency." → "gộp cả 3 yêu cầu vào một CR".
Status: Approved (2026-11-23)
Trả lời của PO (2026-11-23):
- Target Box: gỡ cả tính năng (ghim, lưu, sửa Session Goal), không chỉ ẩn khỏi giao diện; BO-03 và BR-09 bỏ.
- Status Latency: gỡ cả phần ghi độ trễ (SRS-FR-038, file `status-latency.jsonl`); giữ BO-01 và ngưỡng 3 giây, PO tự kiểm bằng quan sát trong lúc dùng; SRS-FR-034 (Status Highlight ≤ 3 giây, Kiểm chứng Test) vẫn giữ.
- Progress Tracking: gỡ cả tính năng; BO-04 và BR-10 bỏ.
Ảnh hưởng:
- SRS-FR-091, SRS-FR-092, SRS-FR-093, SRS-FR-096, SRS-FR-097 (archived: add-session-goal, update-session-target-box; `openspec/specs/session-goal/` → /dev-update).
- SRS-FR-113, SRS-FR-114, SRS-FR-115, SRS-FR-116, SRS-FR-117, SRS-FR-118, SRS-FR-119, SRS-FR-120, SRS-FR-121, SRS-FR-122, SRS-FR-123, SRS-FR-124, SRS-FR-125, SRS-FR-126, SRS-FR-127, SRS-FR-128, SRS-FR-129, SRS-FR-130, SRS-FR-131, SRS-NFR-011, SRS-NFR-012, SRS-NFR-013, RULE-10, RULE-11, A-12 (archived: add-session-progress; `openspec/specs/session-progress/` → /dev-update).
- SRS-NFR-007, A-07 (archived: update-session-data-boundary; `openspec/specs/session-history/` → /dev-update): ngoại lệ "tóm tắt qua Claude Code" hết lý do tồn tại, trả về câu trước CR-012.
- SRS-FR-038 (archived: add-status-latency-report, update-status-highlight; `openspec/specs/status-latency/` → /dev-update). Mục 2.8 rỗng.
- BRD: BO-03, BO-04, BR-09, BR-10 bỏ; BO-01 đổi chỗ đọc số; ràng buộc "Tóm tắt tiến độ dùng model rẻ…" ở mục 8 bỏ.
- Giữ, không sửa: SRS-FR-034 (độ trễ Status Highlight), SRS-FR-032, SRS-FR-033, SRS-FR-044, SRS-FR-103 đến SRS-FR-112 (Stash), SRS-FR-084 đến SRS-FR-086 (mở lại ô).
- Code (cho /dev-update): src/components/PaneProgress.tsx, src/components/TerminalPane.tsx (Target Box, Tracking Prompt, Tracking button, Progress Strip), src/components/latencyLog.ts + test, src/components/useSessionPanes.ts, src/api/sessions.ts + test, src/App.tsx, src/App.test.tsx, src/test/fakes.ts; src-tauri/src/session_goal.rs, session_progress.rs, progress_keeper.rs, summarizer.rs, status_latency.rs, latency_commands.rs, và chỗ gọi trong lib.rs, commands.rs, panes.rs, pane_commands.rs, pty/session.rs, session_commands.rs, session_trash.rs.
- Dữ liệu cũ trên máy (Session Goals, Progress Records, `status-latency.jsonl`): app thôi đọc và ghi; có xoá file cũ hay không do /dev-update quyết ở design.md.
- Thiết kế (không sửa ở đây → /design-ui): `design/agent-deck/brief.md`, `design/agent-deck/design.html`, `design/agent-deck/references.md` còn vẽ hoặc nhắc Target Box, Progress Strip hay Status Latency.

Diff đề xuất:

Phiên bản: BRD v5.2 → v6.0 (xoá BO-03, BO-04; đổi cách đo BO-01). SRS v1.14 → v1.15.

BRD:
- Mục 4: BO-03, BO-04 giữ dòng, các cột thành "Deleted (CR-015)". BO-01 không đổi chỉ số, ngưỡng, hạn.
- Mục 6: BR-09, BR-10 giữ dòng, thân thành "Deleted (CR-015)".
- Mục 8: xoá dòng "Tóm tắt tiến độ dùng model rẻ của Claude qua login Claude Code…".
- Mục 11: BO-03, BO-04 → "Deleted (CR-015)". BO-01 thêm "PO quan sát trong lúc dùng; app không còn ghi độ trễ (CR-015)".
- Mục 13 log thêm dòng 2026-11-23 "CR-015: bỏ ghi độ trễ thì đo BO-01 bằng gì? | Giữ BO-01, PO tự kiểm khi dùng; Target Box và Progress Tracking bỏ hẳn cùng BO-03, BO-04".
- Mục 14: dòng v6.0 "CR-015: xoá BO-03, BO-04, BR-09, BR-10; BO-01 PO tự kiểm, app không ghi độ trễ; bỏ ràng buộc tóm tắt qua login Claude Code".

SRS:
- Mục đích: "phục vụ BO-01 … BO-03 … BO-04 của BRD v5.1" → "phục vụ BO-01 (không sót phiên chờ duyệt hoặc lỗi) và BO-02 (mở lại phiên cũ ≤ 3 thao tác) của BRD v6.0".
- Phạm vi: "BR-01 đến BR-10" → "BR-01 đến BR-08".
- A-07 → "Ứng dụng không gửi dữ liệu phiên ra khỏi máy" (bỏ ngoại lệ CR-012). A-12 → "Deleted (CR-015)".
- Thuật ngữ: Session Goal, Target Box, Progress Tracking, Checkpoint, Checkpoint List, Progress Strip, Tracking Prompt, Tracking button, Progress Record → giữ dòng, nghĩa thành "Deleted (CR-015)".
- Mục 2.8: luồng chính thành "Deleted (CR-015)"; SRS-FR-038 → "Deleted (CR-015)", thân: "App không ghi độ trễ trạng thái; BO-01 do PO tự kiểm, SRS-FR-034 vẫn kiểm bằng Test".
- Mục 2.14: luồng thành "Deleted (CR-015)"; SRS-FR-091, SRS-FR-092, SRS-FR-093, SRS-FR-096, SRS-FR-097 giữ tiêu đề, thân thành "Deleted (CR-015)".
- Mục 2.16: luồng thành "Deleted (CR-015)"; SRS-FR-113, SRS-FR-114, SRS-FR-115, SRS-FR-116, SRS-FR-117, SRS-FR-118, SRS-FR-119, SRS-FR-120, SRS-FR-121, SRS-FR-122, SRS-FR-123, SRS-FR-124, SRS-FR-125, SRS-FR-126, SRS-FR-127, SRS-FR-128, SRS-FR-129, SRS-FR-130, SRS-FR-131 giữ tiêu đề, thân thành "Deleted (CR-015)".
- Mục 3 Dữ liệu: bảng Status Change Record, Progress Record → "Deleted (CR-015)"; dòng Session Goals, Progress Records trong bảng lưu trên máy → xoá.
- Mục 4: RULE-10, RULE-11 → "Deleted (CR-015)".
- Mục 6: dòng "Claude Code (tóm tắt tiến độ)" → xoá.
- Mục 7: dòng Pane Grid bỏ phần Target Box / Progress Strip / Tracking button (sửa theo nội dung dòng lúc áp).
- Mục 8: dòng Status Latency và câu "Status Latency không có màn hình trong app (CR-014)…" → "Deleted (CR-015): BO-01 PO tự kiểm"; câu "BO-04 không có báo cáo trong app…" → xoá.
- SRS-NFR-007: "…to any network destination except through Claude Code for a session whose Progress Tracking is on." → "The system shall not send session content or session history to any network destination."; Giải thích ghi "Sửa ở CR-015: bỏ ngoại lệ tóm tắt của CR-012".
- SRS-NFR-011, SRS-NFR-012, SRS-NFR-013 → "Deleted (CR-015)".
- Mục 11: danh sách "đã xoá" thêm SRS-FR-038, SRS-FR-091, SRS-FR-092, SRS-FR-093, SRS-FR-096, SRS-FR-097, SRS-FR-113 đến SRS-FR-131; dòng NFR ghi "trừ SRS-NFR-011, SRS-NFR-012, SRS-NFR-013 đã xoá".
- Mục 13 Q-01: "…từ CR-014 đọc file bản ghi độ trễ" → "…từ CR-015 PO tự kiểm khi dùng, app không ghi độ trễ".
- Bảng truy vết: SRS-FR-038, SRS-FR-091, SRS-FR-092, SRS-FR-093, SRS-FR-096, SRS-FR-097, SRS-FR-113 đến SRS-FR-131, SRS-NFR-011, SRS-NFR-012, SRS-NFR-013 → "Deleted (CR-015)"; SRS-NFR-007 giữ.
- Lịch sử: dòng v1.15 "CR-015: bỏ Target Box và Session Goal, Progress Tracking, ghi độ trễ trạng thái (xoá SRS-FR-038, SRS-FR-091, SRS-FR-092, SRS-FR-093, SRS-FR-096, SRS-FR-097, SRS-FR-113 đến SRS-FR-131, SRS-NFR-011 đến SRS-NFR-013, RULE-10, RULE-11, A-12); SRS-NFR-007, A-07 về lại không có ngoại lệ; theo BRD v6.0".

Backlog — thêm (áp sau GATE CR), theo thứ tự này vì Progress Tracking đọc Session Goal:
- 31 · Bỏ theo dõi tiến độ phiên · remove-session-progress · SRS-FR-113, SRS-FR-114, SRS-FR-115, SRS-FR-116, SRS-FR-117, SRS-FR-118, SRS-FR-119, SRS-FR-120, SRS-FR-121, SRS-FR-122, SRS-FR-123, SRS-FR-124, SRS-FR-125, SRS-FR-126, SRS-FR-127, SRS-FR-128, SRS-FR-129, SRS-FR-130, SRS-FR-131, SRS-NFR-007, SRS-NFR-011, SRS-NFR-012, SRS-NFR-013 · phụ thuộc 27, 28 · Should; CR-015; đổi hành vi đã archived → /dev-update.
- 32 · Bỏ Target Box và Session Goal · remove-session-goal · SRS-FR-091, SRS-FR-092, SRS-FR-093, SRS-FR-096, SRS-FR-097 · phụ thuộc 25, 31 · Should; CR-015; đổi hành vi đã archived → /dev-update.
- 33 · Bỏ ghi độ trễ trạng thái · remove-status-latency · SRS-FR-038 · phụ thuộc 4, 30 · Should; CR-015; đổi hành vi đã archived → /dev-update.

Việc tiếp theo: /dev-update remove-session-progress (mục 31) → remove-session-goal (mục 32) → remove-status-latency (mục 33); /design-ui gỡ Target Box, Progress Strip khỏi bản thiết kế.

## CR-016 — Làm lại UI/UX theo agent-deck-remote, thêm các tính năng chạy local của remote
Ngày: 2026-11-24
Yêu cầu: "hiện tại tôi muốn update ứng dụng này lại sao cho có UI UX thân thiện với user hơn, dựa trên chức năng hiện tại hãy update lại giao diện và chức năng lấy ứng dụng D:\Project\personal\tool\agent-deck-remote làm chuẩn giúp tôi. những tính năng nào đã có thì hãy làm lại UI cho giống trước, những tính năng nào chưa có, có thể làm được để chạy trên nhiều máy khác nhau mà không phụ thuộc máy .26 thì đề xuất làm, còn không thi có thể bỏ qua" — đã chốt qua brainstorm v2 ngày 2026-11-24 (25 mục; thành công: "thấy giao diện dễ dùng và chức năng đầy đủ tiện lợi giống agent deck remote"; không chấp nhận: "thiếu tính năng hoặc UI UX vẫn chưa được cải thiện"; ô nhập bị khoá khi màn hình Claude Code không khớp mẫu; nghiệm thu trên cả Mac và Windows; dọn cache chỉ xoá file đính kèm do app tạo).
Status: Approved (2026-11-24)
Ảnh hưởng:
- Cột trái thành cây folder (phiên lồng dưới folder, chấm + chữ trạng thái, folder có phiên cần duyệt lên đầu, "Folder khác (N)", nút + và ⋯ trên dòng folder, nhóm "Để dành (N)" cuối cây): SRS-FR-001, SRS-FR-004, SRS-FR-032, SRS-FR-033, SRS-FR-037, SRS-FR-040, SRS-FR-051, SRS-FR-052, SRS-FR-053, SRS-FR-099, SRS-FR-106, SRS-FR-107, SRS-FR-110, SRS-NFR-009, SRS-NFR-010; thuật ngữ Active Sessions, Sidebar, Stashed Sessions, Status Highlight, Row Focus Mark. Archived: add-workspace-list, update-status-highlight, update-active-sessions, add-active-row-focus-mark, add-session-stash → /dev-update.
- Bỏ Session History Panel, lịch sử phiên chuyển vào hộp "Phiên mới / Mở lại phiên cũ" mở từ nút + của folder: SRS-FR-007, SRS-FR-008, SRS-FR-009, SRS-FR-010, SRS-FR-011, SRS-FR-012, SRS-FR-013, SRS-FR-018, SRS-FR-019, SRS-FR-041, SRS-FR-047, SRS-FR-048, SRS-FR-050, SRS-FR-054, SRS-FR-073, SRS-FR-074, SRS-FR-075, SRS-FR-076, SRS-FR-077, SRS-FR-078, SRS-FR-079, SRS-FR-088, SRS-FR-102, SRS-FR-109, SRS-NFR-003; thuật ngữ Session History Panel, Session Selection. Archived: add-session-history, add-session-resume, add-session-pane, add-session-delete, add-bulk-session-delete, update-active-sessions, add-sidebar-toggle → /dev-update.
- Tiêu đề ô có nút chuyển Chat · Term · Shell · Plan; Pane Shell thành tab Shell thay chip và khu dưới: SRS-FR-030, SRS-FR-055, SRS-FR-056, SRS-FR-057, SRS-FR-058, SRS-FR-059, SRS-FR-060, SRS-FR-061, SRS-FR-064, SRS-FR-066, SRS-FR-080, SRS-FR-103; thuật ngữ Pane, Pane Shell. Archived: add-pane-shell, add-pane-header-double-click, update-pane-drag-drop, add-session-stash → /dev-update.
- Ngôn ngữ giao diện tiếng Việt: SRS-NFR-008, Q-05 và mọi chuỗi thông báo trích trong FR (SRS-FR-006, SRS-FR-010, SRS-FR-011, SRS-FR-016, SRS-FR-017, SRS-FR-020, SRS-FR-027, SRS-FR-028, SRS-FR-036, SRS-FR-048, SRS-FR-049, SRS-FR-050, SRS-FR-053, SRS-FR-063, SRS-FR-065, SRS-FR-074, SRS-FR-077, SRS-FR-079, SRS-FR-086, SRS-FR-100, SRS-FR-102, SRS-FR-105, SRS-FR-107). Archived: nhiều change → /dev-update theo từng mục backlog.
- Hình dáng và màu (bỏ lớp One UI, token của agent-deck-remote, đang chạy màu xanh dương, hộp thoại giữa màn hình): không có SRS-ID; spec `openspec/specs/app-theme` (archived) → /dev-update; `design/agent-deck/` → /design-ui.
- Tính năng mới (Chat, ô nhập prompt, thanh duyệt quyền, thẻ câu hỏi, gợi ý `/` và `@`, đính kèm file, tab Plan, thanh hoạt động, xem file trong folder, trang Cài đặt): chưa có BR; cần BR mới và SRS-FR mới. Đụng BRD mục 1, mục 5 (phạm vi), mục 8 "Không sửa dữ liệu phiên của Claude Code" (chỉ đọc transcript, không ghi), SRS-NFR-005, SRS-NFR-006 (hook và status line chỉ truyền qua tham số khi chạy phiên, không sửa cấu hình chung), SRS-NFR-007, mục 6 Giao diện ngoài.
- Code: `src/` (App.tsx, components/*), `src-tauri/src` (hooks.rs, pane_commands.rs, session_list.rs), `src/index.css`, `design/agent-deck/tokens.css`, `design/agent-deck/oneui/tokens-oneui.css`.

Diff đề xuất:

Phiên bản: BRD v6.0 → v7.0 (thêm BO-05). SRS v1.15 → v1.16.

BRD:
- Mục 1 Tóm tắt: thêm câu "Từ CR-016, giao diện theo agent-deck-remote: cột trái là cây folder với các phiên đang mở lồng bên dưới; mỗi ô chuyển được giữa hội thoại (Chat), terminal phiên (Term), terminal thường (Shell) và kế hoạch (Plan); gửi prompt từ ô nhập riêng, duyệt quyền và trả lời câu hỏi của Claude Code bằng nút; nhãn tiếng Việt."
- Mục 2: thêm gạch đầu dòng "Làm việc với phiên chỉ qua terminal: duyệt quyền phải nhớ phím, không đọc lại hội thoại ở dạng dễ đọc, không thấy kế hoạch và file đã đổi; agent-deck-remote đã có cách làm dễ dùng hơn mà người dùng quen hằng ngày."
- Mục 4: thêm BO-05 · Làm việc với phiên mà không phải gõ trong terminal · Số việc trong BR-11 đến BR-16 làm được mà không mở tab Term, kiểm trên cả macOS và Windows · 6/6 việc · 2 tuần dùng thử sau khi xong các mục backlog của CR-016.
- Mục 5 Trong phạm vi: thêm "Xem phiên dạng hội thoại; gửi prompt từ ô nhập riêng có gợi ý lệnh, gợi ý file và đính kèm file; duyệt quyền và trả lời câu hỏi bằng nút; xem kế hoạch và file đã đổi của phiên; xem file trong folder; trang Cài đặt."
- Mục 5 Ngoài phạm vi: thêm "Các tính năng của agent-deck-remote cần một máy chủ luôn bật hoặc mở app ra mạng: xem trình duyệt từ xa, chiếu màn hình điện thoại, thông báo đẩy, đăng nhập và quản lý thiết bị, cài như web app." và "Ghim hay tắt cập nhật phiên bản Claude Code."
- Mục 6: BR-05 "… mở một terminal thường dưới phiên trong cùng ô và ẩn nó đi mà vẫn chạy …" → "… chuyển mỗi ô giữa hội thoại, terminal phiên, terminal thường và kế hoạch, các phần không đang xem vẫn chạy …" (phần còn lại giữ nguyên).
- Mục 6: thêm
  - BR-11 · Người dùng xem phiên dạng hội thoại gồm prompt, trả lời, việc Claude Code làm bằng công cụ và kết quả, cùng công cụ đang chạy và phần context đã dùng · BO-05 · Must
  - BR-12 · Người dùng gửi prompt từ ô nhập riêng của ô, có gợi ý lệnh khi gõ "/", gợi ý file khi gõ "@", đính kèm file bằng dán hoặc kéo thả; prompt không bao giờ được gửi khi Claude Code đang không chờ prompt · BO-05 · Must
  - BR-13 · Người dùng duyệt hoặc từ chối một yêu cầu quyền và trả lời câu hỏi chọn phương án của Claude Code bằng nút, sau khi thấy rõ công cụ và lệnh đang xin · BO-05 · Must
  - BR-14 · Người dùng xem kế hoạch của phiên: các bước, bước đang làm, file đã đổi và phần thay đổi của từng file · BO-05 · Should
  - BR-15 · Người dùng xem folder con và file trong một folder làm việc và chép được đường dẫn; chỉ xem · BO-05 · Could
  - BR-16 · Người dùng chọn chế độ quyền mặc định cho phiên, xem phiên bản Claude Code đang dùng và xoá file đính kèm prompt do app giữ · BO-05 · Should
- Mục 7 Quy trình chính: bước 3 thêm "ô mở ở chế độ hội thoại"; bước 6 "bấm vào dòng đó để tới đúng ô và xử lý" → "bấm vào dòng đó để tới đúng ô, duyệt bằng nút hoặc trả lời trong ô". Luật thêm: "Prompt từ ô nhập chỉ được gửi khi chắc chắn Claude Code đang chờ prompt; không chắc thì ô nhập khoá, người dùng gõ trong terminal phiên."
- Mục 8: thêm "File đính kèm prompt do app giữ trong thư mục dữ liệu của app, ngoài mọi repo; dọn file chỉ xoá các file đó, không làm rỗng Thùng rác."
- Mục 9: thêm A-02 · Giao diện tiếng Việt như agent-deck-remote · PO; A-03 · Ô mở ở chế độ hội thoại · PO.
- Mục 10: thêm rủi ro "Claude Code đổi giao diện màn hình giữa các phiên bản · ô nhập không nhận ra lúc Claude Code chờ prompt · khoá ô nhập khi không khớp mẫu, người dùng gõ ở Term; kiểm lại mẫu mỗi khi Claude Code lên phiên bản".
- Mục 11: thêm "BO-05: trong 2 tuần dùng thử sau khi xong CR-016, PO làm đủ 6 việc của BR-11 đến BR-16 mà không mở tab Term, trên cả macOS và Windows; baseline 0/6."
- Mục 13: thêm 2026-11-24 · CR-016: làm lại giao diện theo gì, tính năng nào thêm, đo bằng gì? · Theo agent-deck-remote; giữ chia nhiều ô; thêm các tính năng của remote chạy được trên máy local, bỏ các tính năng cần máy .26; ô nhập khoá khi màn hình không khớp mẫu; nghiệm thu trên Mac và Windows; thêm BO-05.
- Mục 14: v7.0 · 2026-11-24 · PO · CR-016: thêm BO-05 và BR-11 đến BR-16; BR-05 terminal thường thành một chế độ của ô; giao diện theo agent-deck-remote, tiếng Việt.

SRS:
- Mục đích: thêm BO-05 (làm việc với phiên không cần gõ trong terminal), "của BRD v7.0". Phạm vi: "BR-01 đến BR-08" → "BR-01 đến BR-08, BR-11 đến BR-16".
- Giả định: A-09 → "mở app → bấm + trên dòng folder → bấm dòng phiên trong Session Chooser"; thêm A-13 · Ô mở ở Chat · PO; A-14 · Mẫu nhận ra Input Ready lấy theo bản Claude Code đang cài lúc làm, kiểm lại mỗi khi lên phiên bản · PO; A-15 · Dọn file đính kèm chỉ xoá file cũ hơn 1 giờ mà không ô nào đang dùng · PO.
- Thuật ngữ:
  - Session History Panel, Active Sessions → "Deleted (CR-016)".
  - Thêm: Folder Tree (cây ở Sidebar: mỗi workspace một dòng, phiên đang mở trong ô của workspace lồng bên dưới) · Session Row (dòng phiên trong Folder Tree: chấm trạng thái 8px, tiêu đề, chữ trạng thái) · Other Folders ("Folder khác (N)", nhóm thu gọn chứa workspace không có phiên đang mở) · Folder Menu (menu ⋯ trên dòng workspace: Xem file, Bỏ folder, Chép đường dẫn) · Session Chooser (hộp mở từ nút + trên dòng workspace: nút Phiên mới và danh sách phiên cũ của workspace đó) · View Switch (nút chuyển Chat · Term · Shell · Plan trên tiêu đề ô) · Chat, Term, Shell, Plan (bốn chế độ của ô) · Composer (ô nhập prompt dưới ô ở Chat và Plan) · Input Ready (theo RULE-12) · Approval Strip (dải duyệt quyền trên Composer) · Question Card (thẻ trả lời câu hỏi chọn phương án) · Activity Bar (dải trên Composer: công cụ đang chạy, phần context đã dùng, số shell và subagent nền) · Prompt File (bản sao file đính kèm trong thư mục dữ liệu của app) · Files View (màn xem folder con và file của một workspace) · Settings Page (trang Cài đặt) · Bảng nhãn (mục 7, chữ tiếng Việt của từng nhãn gốc).
  - Sửa: Sidebar → "Cột trái: tiêu đề Agent Deck, Folder Tree, Thêm folder, nút Cài đặt ở chân"; Status Highlight → "chấm và chữ trạng thái trên Session Row, nền tô cả dòng khi `Needs Approval` hoặc `Error`, số đếm trên dòng workspace, badge trên tiêu đề Maximized Pane"; Pane Shell → "terminal shell mặc định, xem ở chế độ Shell của ô"; Stashed Sessions → "nhóm "Để dành (N)" cuối Folder Tree"; Row Focus Mark → "dải iris 3px ở mép trái Session Row của ô có Focus Outline"; Session Selection → "các phiên đang được tick trong Session Chooser"; Close Dialog, Stash Dialog → chữ theo Bảng nhãn.
- 2.1: luồng chính bước 3 → "Người dùng bấm + trên dòng folder; Session Chooser mở (2.2)"; luồng bỏ folder "chọn "Remove"" → "chọn Bỏ folder trong Folder Menu". SRS-FR-004 "When the user removes a workspace" → "When the user chooses Bỏ folder in the Folder Menu of a workspace".
- 2.2: luồng chính → "Người dùng bấm + trên dòng workspace; Session Chooser mở, liệt kê …"; A3 → "Người dùng bấm Đóng, bấm ra ngoài hoặc Esc → hộp đóng".
  - SRS-FR-007 → "When the user chooses + on a workspace row, the system shall open the Session Chooser listing every Claude Code session that belongs to that workspace per RULE-02."
  - SRS-FR-008, SRS-FR-009, SRS-FR-010, SRS-FR-011, SRS-FR-012: "Session History Panel" → "Session Chooser".
  - SRS-FR-054 → "When the user chooses Close on the Session Chooser, clicks outside it or presses Esc, the system shall close the Session Chooser." Giải thích: mở phiên (SRS-FR-013, SRS-FR-018) cũng đóng hộp.
- 2.3: SRS-FR-013 → "When the user chooses a session row in the Session Chooser, the system shall close the Session Chooser and open a new pane that continues that session in its workspace folder." SRS-FR-014 Giải thích thêm: ô mở ở Chat thì con trỏ ở Composer.
- 2.4: SRS-FR-018 → "When the user chooses Phiên mới in the Session Chooser, the system shall close the Session Chooser and open a new pane that runs a new Claude Code session in that workspace folder." SRS-FR-019 "Session History Panel" → "Session Chooser".
- 2.5: SRS-FR-025, SRS-FR-026 thêm Giải thích "trong chế độ Term; SRS-FR-026 áp cả cho Composer". SRS-FR-030 → "The system shall show the workspace name, the session title and the View Switch in the header of each pane." SRS-FR-041 "covering the Workspace List, Active Sessions, the Session History Panel and the other panes" → "covering the Sidebar and the other panes". SRS-FR-066, SRS-FR-080 Ví dụ âm "(Shell, Maximize, đóng)" → "(View Switch, Để dành, Phóng to, đóng)".
- 2.6:
  - SRS-FR-032 → "While a session is open in a pane, the system shall show on its Session Row the status dot and status word of its state and, when the state is `Needs Approval` or `Error`, tint the whole row with that state's colour." Ví dụ: `Running` chấm xanh dương "Đang chạy"; `Needs Approval` chấm vàng có vòng + nền vàng nhạt "Cần duyệt"; `Idle` chấm xanh lá "Xong lượt"; `Error` chấm đỏ + nền đỏ nhạt "Lỗi"; `Ended` chấm rỗng "Đã kết thúc".
  - SRS-FR-033: "session row" → "Session Row".
  - SRS-FR-040 → "The system shall show on each workspace row the number of its sessions in `Needs Approval` or `Error`, in the colour of the most urgent of them, or else the number of its open sessions in grey."
  - SRS-FR-051 → "The system shall list every session open in a pane as a Session Row under the row of its workspace in the Folder Tree."
  - SRS-FR-052 → "The system shall order the Folder Tree with workspaces that have a session in `Needs Approval` or `Error` first, then the other workspaces with an open session in Workspace List order, and order the Session Rows of a workspace by state urgency `Error`, `Needs Approval`, `Running`, `Idle`, `Ended`, then by the time the session entered that state, earliest first."
  - SRS-FR-053 → "Deleted (CR-016)": không còn section Active Sessions; workspace không có phiên mở vào Other Folders (SRS-FR-141).
- 2.7: SRS-FR-037 "a row in Active Sessions" → "a Session Row in the Folder Tree". SRS-FR-099 "in Active Sessions" → "in the Folder Tree".
- 2.9: SRS-FR-047, SRS-FR-048, SRS-FR-050, SRS-FR-073, SRS-FR-074, SRS-FR-075, SRS-FR-076, SRS-FR-077, SRS-FR-078, SRS-FR-079, SRS-FR-102, SRS-FR-109: "Session History Panel" → "Session Chooser". SRS-FR-076 "switches to another workspace or closes" → "closes". SRS-FR-088 Giải thích bỏ "Session History Panel đang mở vẫn mở".
- 2.10: luồng chính → "1. Người dùng chọn Shell trên View Switch → SRS-FR-055. 2. Gõ lệnh. 3. Chuyển sang chế độ khác, lệnh vẫn chạy → SRS-FR-056, SRS-FR-058. 4. Chọn lại Shell → SRS-FR-057"; bỏ A1.
  - SRS-FR-055 → "When the user chooses Shell in the View Switch of a pane that has no Pane Shell, the system shall start a Pane Shell running the operating system's default shell in the workspace folder and show it over the whole pane body."
  - SRS-FR-056 → "When the user switches a pane from Shell to another view, the system shall hide the Pane Shell and keep its process running."
  - SRS-FR-057 → "When the user chooses Shell in the View Switch of a pane whose Pane Shell is hidden, the system shall show the Pane Shell with its previous output."
  - SRS-FR-058 → "While a pane's Pane Shell is hidden and running a command, the system shall show the name of that command on the Shell item of the View Switch."
  - SRS-FR-059 → "Deleted (CR-016)": Pane Shell chiếm cả thân ô, không còn vách ngăn.
  - SRS-FR-060 Giải thích bỏ "kéo vách (SRS-FR-059)". SRS-FR-061 Ví dụ "khu dưới đóng, phiên Claude Code chiếm cả ô, nút Shell không chấm" → "ô về chế độ trước đó, mục Shell không còn tên lệnh".
- 2.15: SRS-FR-106 → "The system shall list every stashed session in the group "Để dành (<n>)" at the end of the Folder Tree, with its title and its workspace name, most recently stashed first." SRS-FR-107 → "While no session is stashed, the system shall hide the "Để dành" group."
- Thêm 2.17 Cây folder (BR-01, BR-06):
  - SRS-FR-141 · Other Folders · While a workspace has no session open in a pane, the system shall list it in the group "Folder khác (<n>)" at the end of the Folder Tree, collapsed by default. · Test · Should · BR-01
  - SRS-FR-142 · Collapse a workspace · When the user chooses the chevron of a workspace row, the system shall hide or show the Session Rows under it. · Test · Should · BR-06
  - SRS-FR-143 · Folder Menu · When the user chooses ⋯ on a workspace row, the system shall show the Folder Menu with Xem file, Bỏ folder and Chép đường dẫn. · Test · Should · BR-01
  - SRS-FR-144 · Copy workspace path · When the user chooses Chép đường dẫn in the Folder Menu, the system shall copy the absolute path of that workspace folder to the clipboard. · Test · Could · BR-01
  - SRS-FR-145 · Settings button · The system shall show a Settings button at the bottom of the Sidebar that opens the Settings Page. · Demo · Should · BR-16
- Thêm 2.18 Chế độ của ô (BR-05):
  - SRS-FR-146 · View Switch · When the user chooses Chat, Term, Shell or Plan in the View Switch of a pane, the system shall show that view in the pane body. · Test · Must · BR-05
  - SRS-FR-147 · Default view · When a pane opens, the system shall show it in Chat. · Test · Should · BR-05
  - SRS-FR-148 · Hidden views keep running · While a view of a pane is hidden, the system shall keep its session and Pane Shell running and keep their output. · Test · Must · BR-05
- Thêm 2.19 Hội thoại (BR-11):
  - SRS-FR-149 · Chat messages · While a pane shows Chat, the system shall show the conversation of its session as messages: user prompts, Claude Code replies, and each tool call with its result. · Demo · Must · BR-11
  - SRS-FR-150 · Chat update latency · When the session writes a new conversation entry, the system shall show it in Chat within 1 second. · Test · Must · BR-11
  - SRS-FR-151 · Follow a cleared conversation · When the session of a pane moves to a new conversation, the system shall show the new conversation in Chat. · Test · Should · BR-11
  - SRS-FR-152 · Activity Bar · While a session is `Running`, the system shall show in the Activity Bar the tool currently running, the share of context used and the number of background shells and subagents. · Test · Should · BR-11
  - SRS-FR-153 · Unreadable conversation · If the conversation of a session cannot be read, then the system shall show "Không đọc được hội thoại, xem ở Term" in Chat. · Test · Must · BR-11
- Thêm 2.20 Ô nhập prompt (BR-12):
  - SRS-FR-154 · Send a prompt · When the user sends a prompt from the Composer while the session is Input Ready, the system shall deliver that prompt to the session as if it were typed and submitted in Term. · Test · Must · BR-12
  - SRS-FR-155 · Lock the Composer · While the session of a pane is not Input Ready, the system shall disable sending from the Composer and show why. · Ví dụ: đang chờ duyệt → "Claude Code đang chờ duyệt"; màn hình không khớp mẫu → "Không nhận ra màn hình Claude Code — gõ ở Term". · Test · Must · BR-12
  - SRS-FR-156 · Never answer a dialog · If a Claude Code dialog is showing when a prompt is about to be delivered, then the system shall keep the prompt in the Composer and not deliver it. · Test · Must · BR-12
  - SRS-FR-157 · Stop a turn · While the session is `Running`, the system shall show a Stop button in the Composer that interrupts the current turn as Esc does in Term. · Test · Should · BR-12
  - SRS-FR-158 · Prompt history · When the user presses ↑ in an empty Composer, the system shall fill it with the previous prompt sent from that pane. · Test · Could · BR-12
  - SRS-FR-159 · Command suggestions · When the user types "/" at the start of the Composer, the system shall suggest the built-in commands, the user's and the workspace's commands and skills, and the commands of enabled plugins, filtered by the text typed after "/". · Test · Should · BR-12
  - SRS-FR-160 · File suggestions · When the user types "@" in the Composer, the system shall suggest up to 8 files and folders of the session's workspace folder, excluding hidden and git-ignored files, filtered by the text typed after "@". · Test · Should · BR-12
  - SRS-FR-161 · Attach files · When the user pastes or drops files into the Composer, the system shall store each file as a Prompt File and insert its absolute path into the prompt. · Test · Should · BR-12
  - SRS-FR-162 · Attachment size limit · If an attached file is larger than 50 MB, then the system shall reject that file and show "File lớn hơn 50 MB". · Test · Should · BR-12
- Thêm 2.21 Duyệt và trả lời bằng nút (BR-13):
  - SRS-FR-163 · Approval Strip · While a session is `Needs Approval` for a tool permission, the system shall show in the Approval Strip of its pane the tool name, its command or file, and the buttons Cho phép and Từ chối. · Test · Must · BR-13
  - SRS-FR-164 · Answer a permission · When the user chooses Cho phép or Từ chối in the Approval Strip, the system shall answer that permission request with that choice. · Test · Must · BR-13
  - SRS-FR-165 · Stale answer · If the request shown has already been answered or replaced when the user chooses, then the system shall discard the choice and show "Yêu cầu đã thay đổi". · Test · Must · BR-13
  - SRS-FR-166 · Question Card · While a session asks the user to choose among options, the system shall show a Question Card with the question, each option, a "Khác…" field and the button Gửi. · Test · Must · BR-13
  - SRS-FR-167 · Plan approval · While a session asks to leave plan mode, the system shall show its plan with the buttons Duyệt kế hoạch and Tiếp tục lên kế hoạch, the latter with a feedback field. · Test · Should · BR-13
  - SRS-FR-168 · Answer in Term still works · While a request is shown in the Approval Strip or a Question Card, the system shall let the user answer it in Term instead, and remove the strip or card once answered. · Test · Must · BR-13
- Thêm 2.22 Kế hoạch (BR-14):
  - SRS-FR-169 · Plan steps · While a pane shows Plan, the system shall show the steps of the session's task list, marking each done, in progress or pending. · Test · Should · BR-14
  - SRS-FR-170 · Step count on the View Switch · While a session has a task list, the system shall show "<done>/<total>" on the Plan item of the View Switch. · Test · Should · BR-14
  - SRS-FR-171 · Changed files · While a pane shows Plan, the system shall list the files the session has edited or written, each with its added and removed line counts. · Test · Should · BR-14
  - SRS-FR-172 · File diff · When the user chooses a changed file in Plan, the system shall show the changes the session made to that file. · Demo · Should · BR-14
  - SRS-FR-173 · Approved plan · While the session has an approved plan, the system shall show it in Plan. · Demo · Could · BR-14
- Thêm 2.23 Xem file (BR-15):
  - SRS-FR-174 · Files View · When the user chooses Xem file in the Folder Menu, the system shall open the Files View of that workspace listing its subfolders first, then its files, each subfolder with its number of files and folders. · Test · Could · BR-15
  - SRS-FR-175 · Open a subfolder · When the user chooses a subfolder in the Files View, the system shall show the content of that subfolder and its path from the workspace root. · Test · Could · BR-15
  - SRS-FR-176 · Copy a path · When the user chooses Chép đường dẫn on the Files View or on a file, the system shall copy the absolute path of that folder or file to the clipboard. · Test · Could · BR-15
- Thêm 2.24 Cài đặt (BR-16):
  - SRS-FR-177 · Default permission mode · When the user chooses default, auto or acceptEdits as the default permission mode, the system shall start every later new or resumed session with that mode and keep the choice across launches. · Test · Should · BR-16
  - SRS-FR-178 · Claude Code version · The system shall show the version of Claude Code in use on the Settings Page. · Test · Should · BR-16
  - SRS-FR-179 · Clear Prompt Files · When the user chooses Dọn file đính kèm, the system shall delete every Prompt File older than 1 hour that no open pane uses and show the size freed. · Test · Should · BR-16
  - SRS-FR-180 · Clear never touches other data · The system shall not delete anything other than Prompt Files when clearing. · Ví dụ âm: Thùng rác, lịch sử phiên, `~/.claude` giữ nguyên. · Inspection · Must · BR-16
- Mục 3 Dữ liệu: Pane thêm trường "Chế độ đang xem (Chat · Term · Shell · Plan), không giữ giữa các lần mở app"; App settings thêm "Default permission mode (default · auto · acceptEdits, mặc định default, giữ giữa các lần mở app)"; thêm bảng Prompt File (tên, đường dẫn trong thư mục dữ liệu của app, thời điểm lưu; ngoài mọi repo; xoá theo SRS-FR-179). Câu "Session Selection không được lưu: bỏ khi đổi workspace hay đóng Session History Panel" → "… bỏ khi đóng Session Chooser".
- Mục 4: thêm RULE-12 · Phiên Input Ready khi Claude Code đang hiện ô nhập của nó, không có hộp thoại nào, và màn hình khớp một mẫu đã biết; không chắc thì không Input Ready. · BR-12
- Mục 6 Giao diện ngoài: thêm Claude Code (hội thoại của phiên, chỉ đọc) · nội dung hội thoại · liên tục khi ô mở · không đọc được → SRS-FR-153; Claude Code (yêu cầu quyền và câu hỏi) · nhận lựa chọn của người dùng · khi phiên `Needs Approval` · yêu cầu đã đổi → SRS-FR-165; git của workspace · danh sách file không bị bỏ qua · khi gõ "@" · không có git → duyệt folder, bỏ file ẩn; Clipboard của hệ điều hành · đường dẫn · khi Chép đường dẫn.
- Mục 7 Màn hình: viết lại các dòng
  - Cửa sổ chính · Sidebar: tiêu đề Agent Deck, Folder Tree (workspace, Session Row, Other Folders, nhóm Để dành), Folder Menu, Thêm folder, nút Cài đặt · SRS-FR-001 đến SRS-FR-006, SRS-FR-032, SRS-FR-033, SRS-FR-034, SRS-FR-035, SRS-FR-037, SRS-FR-040, SRS-FR-051, SRS-FR-052, SRS-FR-099, SRS-FR-106 đến SRS-FR-112, SRS-FR-141 đến SRS-FR-145, SRS-NFR-014
  - Session Chooser: Phiên mới, phiên cũ của workspace, nhãn Đang mở, xoá một hoặc nhiều phiên · SRS-FR-007 đến SRS-FR-013, SRS-FR-016, SRS-FR-018, SRS-FR-019, SRS-FR-020, SRS-FR-047 đến SRS-FR-050, SRS-FR-054, SRS-FR-073 đến SRS-FR-079, SRS-NFR-003
  - Pane Grid: dòng cũ, thay "Pane Shell dưới phiên" bằng "View Switch, Chat, Composer, Approval Strip, Question Card, Activity Bar, Plan, Shell"; thêm SRS-FR-146 đến SRS-FR-173
  - Files View · SRS-FR-174, SRS-FR-175, SRS-FR-176
  - Settings Page · SRS-FR-145, SRS-FR-177 đến SRS-FR-180
  - Dòng Workspace List, Active Sessions, Stashed Sessions, Session History Panel → bỏ (gộp vào các dòng trên).
  - Thêm Bảng nhãn (nhãn gốc → chữ hiện): Add Folder → Thêm folder · Remove → Bỏ folder · New Session → Phiên mới · Resume → Mở lại · Delete → Xoá · Stash → Để dành · Maximize → Phóng to · Restore → Thu về · Cancel → Huỷ · Close → Đóng · Close and move to Trash → Đóng và chuyển vào Thùng rác · `Missing` → Không còn · `Live` → Đang mở · `Running` → Đang chạy · `Needs Approval` → Cần duyệt · `Idle` → Xong lượt · `Error` → Lỗi · `Ended` → Đã kết thúc · `Status unavailable` → Không theo dõi được trạng thái · (untitled) → (chưa có tên) · "Close the open sessions of this folder first" → "Đóng các phiên đang mở của folder này trước" · "No sessions yet" → "Chưa có phiên nào" · "<N> sessions could not be read" → "<N> phiên không đọc được" · "Folder not found" → "Không tìm thấy folder" · "Claude Code could not be started" → "Không khởi động được Claude Code" · "Session is still running." → "Phiên vẫn đang chạy." · "Session ended" → "Phiên đã kết thúc" · "Move "<title>" to Trash?" → "Chuyển "<title>" vào Thùng rác?" · "Close "<title>" and move it to Trash?" → "Đóng "<title>" và chuyển vào Thùng rác?" · "Session could not be deleted" → "Không xoá được phiên" · "A command is still running in the shell." → "Shell vẫn đang chạy một lệnh." · "Shell could not start" → "Không khởi động được shell" · "Delete selected (<n>)" → "Xoá đã chọn (<n>)" · "Select all" → "Chọn tất cả" · "Move <n> sessions to Trash?" → "Chuyển <n> phiên vào Thùng rác?" · "Close <k> open sessions and move <n> sessions to Trash?" → "Đóng <k> phiên đang mở và chuyển <n> phiên vào Thùng rác?" · "<k> of <n> sessions deleted" → "Đã xoá <k>/<n> phiên" · "<k> sessions could not be reopened" → "<k> phiên không mở lại được" · "Close "<title>"?" → "Đóng "<title>"?" · "Stash "<title>"?" → "Để dành "<title>"?". Chuỗi trong ngoặc kép ở FR là nhãn gốc; chữ hiện ra theo bảng này.
- Mục 8: thêm "BO-05 không có báo cáo trong app: PO kiểm 6 việc của BR-11 đến BR-16 trên macOS và Windows."
- SRS-NFR-008 → "The system shall display its own labels and messages in Vietnamese, as listed in the Bảng nhãn of section 7." Ví dụ: nút "Mở lại", thông báo "Không tìm thấy folder". Giải thích: sửa ở CR-016, trước là tiếng Anh (Q-05).
- SRS-NFR-009, SRS-NFR-010 → "Deleted (CR-016)": Sidebar không còn chia section có tint riêng.
- Thêm SRS-NFR-014 · Status word contrast · The system shall show every status word and status-tinted row with a text contrast of at least 4.5:1 in both light and dark themes. · Analysis · Should · BR-06
- SRS-NFR-005 Giải thích thêm: "Chat, Plan chỉ đọc hội thoại của phiên, không ghi (CR-016)." SRS-NFR-006 Giải thích thêm: "hook và status line dùng cho Chat, Approval Strip, Activity Bar chỉ truyền khi chạy phiên, không ghi vào cấu hình chung (CR-016)." SRS-NFR-004 Ví dụ thêm: "mọi FR của CR-016 kiểm trên cả macOS và Windows 11".
- Mục 11: "SRS-FR-001 đến SRS-FR-140 (trừ …)" → "SRS-FR-001 đến SRS-FR-180 (trừ …, SRS-FR-053, SRS-FR-059 đã xoá)"; NFR → "SRS-NFR-001 đến SRS-NFR-014 (trừ SRS-NFR-009, SRS-NFR-010, SRS-NFR-011, SRS-NFR-012, SRS-NFR-013 đã xoá)"; thêm dòng SRS-FR-150 · Test · 20 lần ghi hội thoại liên tiếp, mọi lần hiện trong Chat ≤ 1 giây.
- Mục 12 Bảng truy vết: dựng lại bằng grep; SRS-FR-053, SRS-FR-059, SRS-NFR-009, SRS-NFR-010 → "Deleted (CR-016)"; thêm SRS-FR-141 đến SRS-FR-180, SRS-NFR-014.
- Mục 13: Q-05 → "Đã trả lời 2026-10-15: tiếng Anh; đổi 2026-11-24 (CR-016): tiếng Việt".
- Mục 14: v1.16 · 2026-11-24 · PO · CR-016: giao diện theo agent-deck-remote; Folder Tree thay Workspace List, Active Sessions; Session Chooser thay Session History Panel; View Switch Chat · Term · Shell · Plan, Pane Shell thành chế độ Shell; nhãn tiếng Việt; thêm SRS-FR-141 đến SRS-FR-180, SRS-NFR-014, RULE-12, A-13, A-14, A-15; xoá SRS-FR-053, SRS-FR-059, SRS-NFR-009, SRS-NFR-010; theo BRD v7.0.

Backlog — thêm (áp sau GATE CR):
- 34 · Bộ màu, hình khối và nhãn tiếng Việt theo agent-deck-remote · update-ui-foundation · SRS-NFR-008, SRS-NFR-009, SRS-NFR-010, SRS-NFR-014 · phụ thuộc 1, 2 · Must; CR-016; đổi hành vi đã archived (app-theme, app-shell) → /dev-update; làm trước vì mọi mục sau dùng token và nhãn mới.
- 35 · Cột trái thành cây folder · update-folder-tree · SRS-FR-001, SRS-FR-004, SRS-FR-032, SRS-FR-033, SRS-FR-037, SRS-FR-040, SRS-FR-051, SRS-FR-052, SRS-FR-053, SRS-FR-099, SRS-FR-106, SRS-FR-107, SRS-FR-110, SRS-FR-141, SRS-FR-142, SRS-FR-143, SRS-FR-144 · phụ thuộc 34 · Must; CR-016; → /dev-update.
- 36 · Session Chooser thay khung lịch sử phiên · update-session-chooser · SRS-FR-007, SRS-FR-008, SRS-FR-009, SRS-FR-010, SRS-FR-011, SRS-FR-012, SRS-FR-013, SRS-FR-018, SRS-FR-019, SRS-FR-041, SRS-FR-047, SRS-FR-048, SRS-FR-050, SRS-FR-054, SRS-FR-073, SRS-FR-074, SRS-FR-075, SRS-FR-076, SRS-FR-077, SRS-FR-078, SRS-FR-079, SRS-FR-088, SRS-FR-102, SRS-FR-109, SRS-NFR-003 · phụ thuộc 35 · Must; CR-016; → /dev-update.
- 37 · View Switch và chế độ Shell · update-pane-views · SRS-FR-014, SRS-FR-025, SRS-FR-026, SRS-FR-030, SRS-FR-055, SRS-FR-056, SRS-FR-057, SRS-FR-058, SRS-FR-059, SRS-FR-060, SRS-FR-061, SRS-FR-066, SRS-FR-080, SRS-FR-146, SRS-FR-147, SRS-FR-148 · phụ thuộc 34 · Must; CR-016; → /dev-update.
- 38 · Chat và Activity Bar · add-chat-view · SRS-FR-149, SRS-FR-150, SRS-FR-151, SRS-FR-152, SRS-FR-153 · phụ thuộc 37 · Must; CR-016; → /dev-feature.
- 39 · Composer gửi prompt an toàn · add-composer · SRS-FR-154, SRS-FR-155, SRS-FR-156, SRS-FR-157, SRS-FR-158 · phụ thuộc 37 · Must; CR-016; → /dev-feature; bước đầu là chạy thử nhận ra Input Ready trên ConPTY Windows và macOS.
- 40 · Approval Strip và Question Card · add-chat-approval · SRS-FR-163, SRS-FR-164, SRS-FR-165, SRS-FR-166, SRS-FR-167, SRS-FR-168 · phụ thuộc 39 · Must; CR-016; → /dev-feature.
- 41 · Gợi ý "/" và "@" · add-composer-suggestions · SRS-FR-159, SRS-FR-160 · phụ thuộc 39 · Should; CR-016; → /dev-feature.
- 42 · Đính kèm file vào prompt · add-prompt-files · SRS-FR-161, SRS-FR-162 · phụ thuộc 39 · Should; CR-016; → /dev-feature.
- 43 · Chế độ Plan · add-plan-view · SRS-FR-169, SRS-FR-170, SRS-FR-171, SRS-FR-172, SRS-FR-173 · phụ thuộc 38 · Should; CR-016; → /dev-feature.
- 44 · Files View · add-files-view · SRS-FR-174, SRS-FR-175, SRS-FR-176 · phụ thuộc 35 · Could; CR-016; → /dev-feature.
- 45 · Trang Cài đặt · add-settings-page · SRS-FR-145, SRS-FR-177, SRS-FR-178, SRS-FR-179, SRS-FR-180 · phụ thuộc 42 · Should; CR-016; → /dev-feature.

Việc tiếp theo: /design-ui cập nhật `design/agent-deck/` theo thiết kế của agent-deck-remote (bỏ One UI) → /dev-update update-ui-foundation (mục 34) → 35, 36, 37 (/dev-update) → 38 đến 45 (/dev-feature).

## CR-017 — "Folder khác" tự mở khi không folder nào đang mở phiên
Ngày: 2026-11-24
Yêu cầu: "Cho "Folder khác" tự mở khi cây không có folder nào đang mở phiên" — PO chọn ở GATE 3 của update-folder-tree, sau khi chạy thử app thật thấy màn trống bảo "Chọn một folder" mà mọi folder đều nằm trong nhóm đang thu gọn.
Status: Approved (2026-11-25)
Ảnh hưởng:
- SRS-FR-141 (backlog mục 35, change `update-folder-tree` đang mở → sửa trực tiếp trong change đó, làm tay vì không có /opsx:update).
- Không đụng BO, BR. Code: `src/components/WorkspaceSidebar.tsx`, `src/components/statusHighlight.ts`.
Diff đề xuất:
Phiên bản: SRS v1.16 → v1.17. BRD không đổi.
- SRS-FR-141 câu SHALL: "While a workspace has no session open in a pane, the system shall list it in the group "Folder khác (<n>)" at the end of the Folder Tree, collapsed by default." → "While a workspace has no session open in a pane, the system shall list it in the group "Folder khác (<n>)" at the end of the Folder Tree, collapsed by default unless no workspace has a session open in a pane."
- SRS-FR-141 Giải thích thêm: "Sửa ở CR-017: khi cây không còn folder nào có phiên mở, nhóm mở sẵn để người dùng thấy folder mà chọn; người dùng thu gọn lại thì giữ thu gọn tới khi có phiên mở rồi đóng hết."
- SRS-FR-141 thêm Ví dụ: "Mở app, chưa ô nào mở, Workspace List có 3 folder → nhóm "Folder khác (3)" mở sẵn, thấy cả 3 folder."
- Mục 14: v1.17 · 2026-11-24 · PO · CR-017: SRS-FR-141 nhóm Folder khác mở sẵn khi không folder nào có phiên mở.
Việc tiếp theo: sửa delta spec FR-141 trong `update-folder-tree` → code → archive cùng change đó.

## CR-018 — Chuyển SRS-FR-147 (ô mở mặc định ở Chat) từ mục 37 sang mục 38
Ngày: 2026-11-26
Yêu cầu: "Tạo CR-018 để chuyển FR-147 (ô mở mặc định ở Chat) từ mục 37 sang mục 38." — ghi chú bàn giao sau khi archive `update-pane-views`; design của change đó ghi SRS-FR-147 không làm được khi Chat còn tắt, dời sang `add-chat-view`.
Status: Approved (2026-11-26)
Ảnh hưởng:
- Backlog mục 37 (`update-pane-views`, archived): đang liệt kê SRS-FR-147 nhưng change không làm requirement này (`openspec/changes/archive/2026-11-25-update-pane-views/design.md`, `proposal.md`). Chỉ sửa tài liệu, không có code cần `/dev-update`.
- Backlog mục 38 (`add-chat-view`, todo): thêm SRS-FR-147 → làm trong `/dev-feature add-chat-view`.
- `openspec/specs/session-pane/spec.md:40` đang ghi "While Chat is disabled … a pane opens in Term" và hẹn SRS-FR-147 cho mục 38 → delta MODIFIED nằm trong `add-chat-view`, không sửa ở đây.
- SRS-FR-147 câu SHALL, Ví dụ, Kiểm chứng giữ nguyên. Không đụng BO, BR, SRS.
Diff đề xuất:
Phiên bản: BRD v7.0, SRS v1.17 giữ nguyên (chỉ sửa backlog).
- Backlog mục 37 cột SRS-ID: bỏ SRS-FR-147 → "SRS-FR-014, SRS-FR-025, SRS-FR-026, SRS-FR-030, SRS-FR-055, SRS-FR-056, SRS-FR-057, SRS-FR-058, SRS-FR-059, SRS-FR-060, SRS-FR-061, SRS-FR-066, SRS-FR-080, SRS-FR-146, SRS-FR-148".
- Backlog mục 38 cột SRS-ID: "SRS-FR-147, SRS-FR-149, SRS-FR-150, SRS-FR-151, SRS-FR-152, SRS-FR-153"; cột Lý do: "Must; CR-016; CR-018 thêm SRS-FR-147 (Should) từ mục 37; → /dev-feature, sửa requirement mở ô ở Term trong spec `session-pane`".
- Backlog dòng Nguồn: thêm "CR-018 chuyển SRS-FR-147 từ mục 37 sang mục 38".
Việc tiếp theo: /dev-feature add-chat-view

## CR-019 — Chuyển SRS-FR-147 (ô mở mặc định ở Chat) từ mục 38 sang mục 39
Ngày: 2026-11-26
Yêu cầu: "Mở CR-019 bằng /ba-change để chuyển SRS-FR-147 sang mục 39 add-composer. Ô chỉ mở ở Chat khi đã gõ được ở Composer. Mục 38 vẫn bật Chat trên View Switch, còn ô mới tạm mở ở Term" — PO chốt khi `/dev-feature add-chat-view` dừng ở bước 2: ví dụ của SRS-FR-147 cần con trỏ ở Composer, mà Composer thuộc mục 39; làm ở mục 38 thì ô mới mở vào Chat chỉ đọc, phá SRS-FR-014 ("gõ ngay sau khi mở") và thêm một thao tác so với BO-02.
Status: Approved (2026-11-26)
Ảnh hưởng:
- Backlog mục 38 (`add-chat-view`, todo, chưa có change): bỏ SRS-FR-147 (CR-018 vừa thêm). Change sẽ bật Chat trên View Switch; ô mới vẫn mở ở Term, con trỏ ở terminal phiên (giữ requirement SRS-FR-014 hiện có trong `openspec/specs/session-pane/spec.md:40`).
- Backlog mục 39 (`add-composer`, todo): thêm SRS-FR-147, phụ thuộc thêm mục 38 (ô mở ở Chat cần Chat có sẵn).
- `openspec/specs/session-pane/spec.md:40` hẹn SRS-FR-147 cho mục 38 → sửa thành mục 39 trong delta của `add-chat-view` (không sửa tay `openspec/specs/`).
- SRS-FR-147 câu SHALL, Ví dụ, Kiểm chứng giữ nguyên. Không đụng BO, BR, SRS. Không có code nào cần `/dev-update`.
Diff đề xuất:
Phiên bản: BRD v7.0, SRS v1.17 giữ nguyên (chỉ sửa backlog).
- Backlog mục 38 cột SRS-ID: "SRS-FR-149, SRS-FR-150, SRS-FR-151, SRS-FR-152, SRS-FR-153"; cột Lý do: "Must; CR-016; CR-019: bật Chat trên View Switch, ô mới vẫn mở ở Term tới mục 39; → /dev-feature".
- Backlog mục 39 cột SRS-ID: "SRS-FR-147, SRS-FR-154, SRS-FR-155, SRS-FR-156, SRS-FR-157, SRS-FR-158"; cột Phụ thuộc: "37, 38"; cột Lý do: "Must; CR-016; CR-019 thêm SRS-FR-147 (Should): ô mở ở Chat, con trỏ ở Composer; → /dev-feature, sửa requirement mở ô ở Term trong spec `session-pane`; bước đầu là chạy thử nhận ra Input Ready trên ConPTY Windows và macOS".
- Backlog dòng Nguồn: thêm "CR-019 chuyển SRS-FR-147 từ mục 38 sang mục 39".
Việc tiếp theo: /dev-feature add-chat-view

## CR-020 — Đưa giao diện về One UI, giữ nguyên chức năng
Ngày: 2026-11-27
Yêu cầu: "đưa giao diện về One UI, giữ nguyên chức năng" — PO, sau khi đã xong mục 34 đến 42 của CR-016 (giao diện theo agent-deck-remote).
Status: Approved (2026-11-27)
Ảnh hưởng:
- Hình dáng và màu (nền canvas xám, thẻ nổi bo lớn có khoảng hở, icon tròn, hộp thoại kiểu One UI): không có SRS-ID, như CR-013 và CR-016 đã ghi. Spec `openspec/specs/app-theme` (archived, của `update-ui-foundation` mục 34; scenario "no inner glow") → /dev-update. Spec `openspec/specs/session-history/spec.md:11` ghi Session Chooser là hộp 440px giữa màn hình trên scrim 45% → /dev-update nếu đổi vị trí hộp thoại.
- Chức năng giữ nguyên: Folder Tree, Session Chooser, View Switch Chat · Term · Shell · Plan, Chat, Composer, Approval Strip, Question Card, gợi ý "/" "@", đính kèm file; nhãn tiếng Việt (SRS-NFR-008); SRS-NFR-014 (chữ trạng thái ≥ 4.5:1) phải đo lại trên nền One UI. Không đem lại vùng tóm tắt trạng thái ở đỉnh (đã bỏ ở CR-014) và tint section (SRS-NFR-009, SRS-NFR-010 đã xoá ở CR-016).
- SRS-FR-007 Ví dụ ghi "Session Chooser mở giữa màn hình": giữ nguyên — PO chốt 2026-11-27 hộp thoại vẫn ở giữa màn hình, chỉ đổi sang hình One UI (bo lớn, blur, nút chữ chia vạch dọc). Spec `session-history` giữ vị trí, chỉ đổi hình.
- BRD mục 1 Tóm tắt: "Từ CR-016, giao diện theo agent-deck-remote: …" → phần hình dáng không còn theo remote. A-02 "Giao diện tiếng Việt như agent-deck-remote" giữ nguyên (chỉ nói ngôn ngữ). Không đụng BO, BR.
- Thiết kế: `design/agent-deck/oneui/` đã xoá ở commit a0ca306; bản cũ còn trong git ở commit 4d7630a, nhưng vẽ bố cục trước CR-016 (Active Sessions, Session History Panel, vùng đỉnh, nhãn tiếng Anh) → /design-ui vẽ lại One UI trên bố cục hiện tại. `design/agent-deck/` (tokens.css, design.html) đang là bản remote.
- Backlog: mục 34 đến 42 archived (giữ nguyên, không mở lại); mục 43 add-plan-view, 44 add-files-view, 45 add-settings-page còn todo, sẽ vẽ trên nền mới nếu làm sau mục mới.
- Code: `src/index.css` (lớp `.side`, `.bar`, `.dlg`, `.scrim`, `.toast`… của remote), `src/components/*` (class hình khối), `design/agent-deck/tokens.css`.
Đã chốt: hộp thoại giữa màn hình (PO, 2026-11-27).
Diff đề xuất:

Phiên bản: BRD v7.0 → v7.1 (sửa mục 1, không đụng BO, BR). SRS v1.17 giữ nguyên (không SRS-ID nào đổi).

BRD:
- Mục 1 Tóm tắt: "Từ CR-016, giao diện theo agent-deck-remote: cột trái là cây folder …; nhãn tiếng Việt." → "Từ CR-016, chức năng theo agent-deck-remote: cột trái là cây folder …; nhãn tiếng Việt. Từ CR-020, hình dáng theo One UI: thẻ nổi bo góc trên nền canvas, hộp thoại giữa màn hình." (phần giữa giữ nguyên).
- Lịch sử: v7.1 · 2026-11-27 · PO · CR-020: hình dáng giao diện theo One UI, chức năng giữ theo agent-deck-remote.

Backlog — thêm (áp sau GATE CR):
- 46 · Giao diện One UI, giữ chức năng · update-oneui-theme · (không SRS-ID; spec app-theme, session-history) · phụ thuộc 34 · Should; CR-020; đổi hình đã archived → /dev-update; làm trước 43, 44, 45 để các màn mới dựng thẳng trên One UI; trước đó /design-ui vẽ lại One UI trên bố cục hiện tại.
- Dòng Nguồn: thêm "CR-020 thêm mục 46".

Việc tiếp theo: /design-ui vẽ One UI trên bố cục CR-016 (dựa bản 4d7630a) → /dev-update update-oneui-theme (mục 46).

## CR-021 — Session Row dùng icon tròn 28px thay chấm 8px
Ngày: 2026-11-27
Yêu cầu: "duyệt, làm theo đề xuất" — PO chốt ở GATE 1 của /dev-update update-oneui-theme (mục 46): thiết kế One UI đã duyệt (`design/agent-deck/oneui/design.html`, bản v3) vẽ chấm trạng thái thành icon tròn 28px màu trạng thái; SRS mục 2 định nghĩa Session Row có "chấm trạng thái 8px". Row Focus Mark giữ dải iris 3px theo SRS, không đổi.
Status: Approved (2026-11-27)
Ảnh hưởng:
- SRS mục 2 Thuật ngữ, dòng Session Row. Câu SHALL của SRS-FR-032 ("status dot and status word") giữ nguyên: icon tròn là chấm trạng thái. Không đụng BO, BR.
- Spec `openspec/specs/status-board` (SRS-FR-032, archived `update-folder-tree`): scenario "blue dot / yellow ringed dot / hollow dot" → sửa trong change `update-oneui-theme` (mục 46, /dev-update đang chạy).
- Code: `src/components/statusTone.tsx` (RoundMark), `WorkspaceSidebar.tsx` — làm trong `update-oneui-theme`.
Diff đề xuất:
Phiên bản: SRS v1.17 → v1.18. BRD v7.1 giữ nguyên.
- SRS mục 2, Session Row: "Dòng phiên trong Folder Tree: chấm trạng thái 8px, tiêu đề, chữ trạng thái" → "Dòng phiên trong Folder Tree: chấm trạng thái (icon tròn 28px màu trạng thái), tiêu đề, chữ trạng thái".
- SRS mục 14: v1.18 · 2026-11-27 · PO · CR-021: chấm trạng thái của Session Row thành icon tròn 28px (One UI, CR-020).
- Backlog: dòng Nguồn thêm "CR-021 sửa thuật ngữ Session Row (SRS v1.18)"; mục 46 cột Lý do thêm "CR-021".
Việc tiếp theo: tiếp /dev-update update-oneui-theme (mục 46).

## CR-022 — Plan lấy file đã đổi bằng git, tính từ lúc ô mở
Ngày: 2026-11-28
Yêu cầu: "Lấy file đã đổi bằng git diff so với lúc phiên bắt đầu; bước việc và kế hoạch vẫn đọc từ transcript. Đây là cách duy nhất có dữ liệu thật với Code Mode. Đổi lại phải sửa SRS-FR-171 qua /ba-change trước, vì git diff gồm cả thay đổi không do phiên làm." — PO chốt ở bước hỏi của /dev-feature add-plan-view (mục 43). Lý do đo được 2026-11-28: transcript trên máy dev không có Edit/Write của phiên Code Mode (Code Mode sửa file bên trong REPL), nên "file phiên đã sửa" đọc từ transcript gần như trống.
Status: Approved (2026-11-28)
Ảnh hưởng:
- SRS-FR-171 (Changed files), SRS-FR-172 (File diff): đổi nguồn và mốc. SRS-FR-169, SRS-FR-170, SRS-FR-173 giữ nguyên (đọc từ transcript).
- SRS mục 6 Giao diện ngoài: thêm dòng git cho Plan. SRS mục 7 Bảng nhãn: thêm nhãn mới.
- BR-14 ("file đã đổi và phần thay đổi của từng file") đủ rộng, không đổi; BO-05 không đổi.
- Backlog mục 43 `todo`, chưa có change, spec hay code → chỉ sửa tài liệu ở bước áp.
Diff đề xuất:
Phiên bản: SRS v1.18 → v1.19. BRD v7.1 giữ nguyên.
- SRS-FR-171 trước: "While a pane shows Plan, the system shall list the files the session has edited or written, each with its added and removed line counts."
  SRS-FR-171 sau: "While a pane shows Plan, the system shall list the files that changed in the pane's workspace folder since the pane opened, each with its added and removed line counts."
  - Giải thích: so bằng git với trạng thái folder lúc ô mở (phiên mới hoặc mở lại); gồm cả thay đổi không do phiên làm (sửa tay, ô khác cùng folder); file mới chưa track tính là thêm toàn bộ dòng; file git bỏ qua không tính.
  - Ví dụ: ô mở lúc 9:00; tới 9:30 `src/App.tsx` thêm 12 dòng bớt 3 dòng, có file mới `src/chat.ts` 40 dòng → Plan liệt kê "src/App.tsx +12 −3" và "src/chat.ts +40 −0".
  - Ví dụ: người dùng tự sửa `README.md` trong editor khi ô đang mở → `README.md` cũng có trong danh sách.
  - Ví dụ âm: file chỉ đọc, hoặc đã sửa từ trước khi ô mở và không đổi thêm → không có trong danh sách.
  - Ví dụ âm: folder không dùng git → Plan không có danh sách file, hiện "Folder is not a git repository".
- SRS-FR-172 trước: "When the user chooses a changed file in Plan, the system shall show the changes the session made to that file."
  SRS-FR-172 sau: "When the user chooses a changed file in Plan, the system shall show the changes made to that file since the pane opened."
  - Ví dụ: bấm `src/App.tsx` → hiện 12 dòng thêm và 3 dòng bớt so với lúc ô mở.
- SRS mục 6, thêm dòng: git của workspace · Thay đổi của file so với lúc ô mở · Khi ô ở Plan (SRS-FR-171, SRS-FR-172) · Không có git → không có danh sách file.
- SRS mục 7 Bảng nhãn, thêm: "Folder is not a git repository" → "Folder không dùng git".
- SRS mục 14: v1.19 · 2026-11-28 · PO · CR-022: Plan lấy file đã đổi bằng git, tính từ lúc ô mở.
- Backlog: dòng Nguồn thêm "CR-022 sửa SRS-FR-171, SRS-FR-172 (SRS v1.19)"; mục 43 cột Lý do thêm "CR-022".
Việc tiếp theo: tiếp /dev-feature add-plan-view (mục 43), bước hỏi.

## CR-023 — Trần Text Size 200% → 150%
Ngày: 2026-11-29
Yêu cầu: "SRS-FR-068: trần Text Size từ 200% xuống 150% (mức cao nhất đo được mà layout còn nguyên), giữ sàn 50%" — PO, sau /dev-bug "zoom to quá thì bị mất". Đo 2026-11-29 trên bản dev, cửa sổ 1280×704, 2 ô, Chat đang hiện thẻ /usage: 150% đủ mọi phần; 160% Composer bị cắt ở đáy; từ 170% Composer bị đẩy ra ngoài ô; 200% tab Plan mất khỏi tiêu đề ô, thẻ /usage mất phần đầu. 50% chữ nhỏ nhưng mọi phần chạy.
Status: Approved (2026-11-29)
Ảnh hưởng:
- SRS-FR-068 (Increase text size): đổi trần 200% → 150%. SRS-FR-069 (sàn 50%), SRS-FR-070, SRS-FR-071, SRS-FR-072 giữ nguyên.
- SRS mục 2 Thuật ngữ, dòng Text Size: "từ 50% đến 200%" → "từ 50% đến 150%".
- SRS mục 2.11 Cỡ chữ, luồng ngoại lệ E1: "200% hoặc 50%" → "150% hoặc 50%".
- SRS mục cài đặt lưu, dòng Text Size: "50%–200%" → "50%–150%".
- BR-05 chỉ nói "phóng to hoặc thu nhỏ cỡ chữ", không có số → BRD v7.1 giữ nguyên; BO-01 không đổi.
- Backlog mục 15 add-text-zoom `archived` → code và spec đi qua /dev-update add-text-zoom: `openspec/specs/text-zoom/spec.md` (SHALL "up to 200%", scenario 200%), `src/components/textZoom.ts` (MAX = 2), `src/components/textZoom.test.ts` (2 test "200%").
- Cỡ đã lưu từ trước lớn hơn 150% (160%–200%) không còn hợp lệ theo SRS-FR-071 → mở app về 100% (hành vi hiện có của storedTextSize với giá trị ngoài dải).
Diff đề xuất:
Phiên bản: SRS v1.19 → v1.20. BRD v7.1 giữ nguyên.
- SRS-FR-068 trước: "When the user presses the Zoom shortcut to enlarge, the system shall increase the Text Size by 10 percentage points, up to 200%."
  SRS-FR-068 sau: "When the user presses the Zoom shortcut to enlarge, the system shall increase the Text Size by 10 percentage points, up to 150%."
  - Giải thích thêm: 150% là mức cao nhất đo được mà Composer, thẻ trên Composer và tiêu đề ô vẫn nằm trọn trong ô (cửa sổ 1280×704, 2 ô).
  - Ví dụ: Text Size 140%, bấm Cmd + → 150%.
  - Ví dụ âm (thay "200% → vẫn 200%"): Text Size 150%, bấm Cmd + → vẫn 150%.
- SRS mục 2 dòng Text Size, mục 2.11 E1, dòng cài đặt Text Size: 200% → 150% như trên.
- SRS mục 14: v1.20 · 2026-11-29 · PO · CR-023: trần Text Size 200% → 150% (SRS-FR-068).
- Backlog: dòng Nguồn thêm "CR-023 sửa SRS-FR-068 (SRS v1.20)"; mục 15 cột Lý do thêm "CR-023".
Việc tiếp theo: /dev-update add-text-zoom

## CR-024 — Cài đặt: chế độ quyền mặc định Auto, bật/tắt Code Mode, nút Update ngay cho Claude Code
Ngày: 2026-11-29
Yêu cầu: "Trang Cài đặt gồm: dọn file đính kèm, bật/tắt Code Mode, chọn chế độ quyền (thủ công / acceptEdits / auto, mặc định Auto), nút Update ngay cho Claude Code (không tự động update); không sửa ~/.claude/settings.json." — PO chốt ở /brainstorm v2 (2026-11-29). Lý do: PO đang phải sửa tay `~/.claude/settings.json` để đổi chế độ quyền và Code Mode, và tự chạy lệnh update Claude Code. Thành công: phiên mới mở ra chạy đúng chế độ đã chọn. Không làm: sửa `~/.claude/settings.json`. Tự động update bị bỏ vì lên bản mới có thể làm hỏng mẫu đọc màn hình đo trên 2.1.332 (A-14).
Status: Approved (2026-11-30)
Ảnh hưởng:
- BR-16: thêm bật/tắt Code Mode và cập nhật Claude Code bằng nút. Mở rộng BR-16 thay vì thêm BR mới để BO-05 ("6/6 việc của BR-11 đến BR-16") giữ nguyên số. BO-05 không đổi.
- BRD mục 5 Ngoài phạm vi "Ghim hay tắt cập nhật phiên bản Claude Code": giữ nguyên; app chỉ cập nhật khi người dùng bấm, không ghim, không tắt bộ tự cập nhật của Claude Code.
- SRS-FR-177 (Default permission mode): mặc định default → auto; thêm nhãn Thủ công cho default.
- SRS mục 3 App settings: dòng Default permission mode đổi mặc định; thêm dòng Code Mode, Code Mode Sessions.
- SRS mục 2.25 Cài đặt: luồng chính thêm bước Code Mode và Update ngay; thêm SRS-FR-181 đến SRS-FR-187.
- SRS-FR-179 (Clear Prompt Files): thêm Giải thích cho file lưu trước khi app ghi được ô nào dùng; câu EARS giữ nguyên. SRS-FR-178, SRS-FR-180, SRS-FR-145 giữ nguyên.
- SRS mục 1 Giả định: thêm A-16 (Code Mode là tính năng thử nghiệm của Claude Code).
- SRS mục 2 Thuật ngữ, mục 6 Giao diện ngoài, mục 7 Màn hình và Bảng nhãn, mục 12 Bảng truy vết, mục 14 Duyệt.
- SRS-NFR-006 (không đổi cấu hình chung của Claude Code): giữ nguyên, là ràng buộc cho SRS-FR-177 và SRS-FR-181 — chế độ quyền và Code Mode chỉ truyền khi chạy phiên.
- Backlog mục 45 add-settings-page `todo`, chưa có change, spec hay code → chỉ sửa tài liệu ở bước áp. `openspec/changes/archive/2026-11-27-add-prompt-files/proposal.md:15` chỉ nhắc SRS-FR-179, không phải requirement → không đổi.
Diff đề xuất:
Phiên bản: BRD v7.1 → v7.2; SRS v1.20 → v1.21.
- BR-16 trước: "Người dùng chọn chế độ quyền mặc định cho phiên, xem phiên bản Claude Code đang dùng và xoá file đính kèm prompt do app giữ"
  BR-16 sau: "Người dùng chọn chế độ quyền mặc định và bật/tắt Code Mode cho phiên, xem phiên bản Claude Code đang dùng và cập nhật Claude Code bằng nút, xoá file đính kèm prompt do app giữ"
- BRD mục 14: v7.2 · 2026-11-30 · PO · CR-024: BR-16 thêm bật/tắt Code Mode và cập nhật Claude Code bằng nút.
- SRS-FR-177 câu EARS giữ nguyên. Giải thích trước: "mặc định là default (mục 3); …" → sau: "mặc định là auto (mục 3); default hiện là Thủ công, acceptEdits là Tự sửa file, auto là Auto; chế độ chỉ truyền khi chạy phiên, không sửa cấu hình chung (SRS-NFR-006); auto không dùng được với tài khoản hay model thì Claude Code tự chạy phiên ở default."
  - Thêm Ví dụ: mở app lần đầu, chưa chọn gì, bấm Phiên mới → phiên chạy ở chế độ auto dù `~/.claude/settings.json` ghi gì.
- SRS mục 3 App settings, Default permission mode: "mặc định default" → "mặc định auto".
- SRS mục 3 App settings, thêm: Code Mode · Code Mode của phiên mới hoặc mở lại · Có · Bật · Tắt, mặc định Bật; giữ lại giữa các lần mở app (SRS-FR-181).
- SRS mục 3 App settings, thêm: Code Mode Sessions · Mã các phiên app đã chạy với Code Mode bật · Không · Dùng cho SRS-FR-182; không ghi vào dữ liệu phiên của Claude Code (SRS-NFR-005).
- SRS-FR-181 — Code Mode setting (mới): "When the user turns Code Mode on or off, the system shall start every later new or resumed session with Code Mode in that state and keep the choice across launches."
  - Giải thích: mặc định Bật (mục 3); chỉ truyền khi chạy phiên, không sửa cấu hình chung (SRS-NFR-006); Tắt thắng cả khi cấu hình chung của Claude Code bật Code Mode.
  - Ví dụ: tắt Code Mode, thoát app, mở lại, bấm Phiên mới → phiên chạy không có Code Mode, `~/.claude/settings.json` giữ nguyên.
  - Ví dụ âm: ô đã mở trước khi đổi → giữ trạng thái Code Mode cũ.
  - Kiểm chứng: Test · Ưu tiên: Should · Nguồn: BR-16
- SRS-FR-182 — Resume a Code Mode session with Code Mode off (mới): "If the user resumes a session that the system last ran with Code Mode on while Code Mode is off, then the system shall show "Bật Code Mode để mở lại" in the pane instead of starting the session."
  - Giải thích: Claude Code từ chối mở lại phiên Code Mode khi Code Mode tắt; app báo trước thay vì để phiên lỗi. Chỉ biết các phiên app đã chạy (Code Mode Sessions); phiên chạy ngoài app → để Claude Code tự báo (SRS-FR-017).
  - Ví dụ: phiên "Sửa Composer" chạy với Code Mode bật; tắt Code Mode; mở lại phiên đó → ô hiện "Bật Code Mode để mở lại", phiên không chạy.
  - Ví dụ âm: phiên chạy với Code Mode tắt → mở lại bình thường.
  - Kiểm chứng: Test · Ưu tiên: Should · Nguồn: BR-16
- SRS-FR-183 — Latest Claude Code version (mới): "The system shall show the latest released version of Claude Code next to the version in use on the Settings Page."
  - Giải thích: kênh latest của bản phát hành Claude Code; không lấy được → hiện "Không lấy được bản mới nhất".
  - Ví dụ: đang dùng 2.1.332, bản mới nhất 2.1.340 → "Đang dùng 2.1.332 · Mới nhất 2.1.340".
  - Kiểm chứng: Test · Ưu tiên: Should · Nguồn: BR-16
- SRS-FR-184 — Update Claude Code (mới): "When the user chooses Update ngay, the system shall update Claude Code to the latest released version and show the version in use afterwards."
  - Giải thích: ô đang mở chạy tiếp bản cũ; phiên mở sau đó dùng bản mới.
  - Ví dụ: đang dùng 2.1.332, mới nhất 2.1.340, bấm Update ngay → xong hiện "Đang dùng 2.1.340".
  - Ví dụ âm: đã là bản mới nhất → hiện "Đã là bản mới nhất", không đổi gì.
  - Kiểm chứng: Test · Ưu tiên: Should · Nguồn: BR-16
- SRS-FR-185 — Update failure (mới): "If updating Claude Code fails, then the system shall show the reason on the Settings Page and leave the version in use unchanged."
  - Giải thích: không tự thử lại; người dùng bấm Update ngay lần nữa nếu muốn.
  - Ví dụ: mất mạng, bấm Update ngay → hiện lý do lỗi, "Đang dùng 2.1.332" giữ nguyên.
  - Kiểm chứng: Test · Ưu tiên: Should · Nguồn: BR-16
- SRS-FR-186 — No automatic update by the app (mới): "The system shall not update Claude Code unless the user chooses Update ngay."
  - Giải thích: bộ tự cập nhật riêng của Claude Code không do app quản; tắt nó cần sửa cấu hình chung, trái SRS-NFR-006.
  - Ví dụ âm: mở app khi có bản mới → app không cập nhật, chỉ hiện "Mới nhất <bản>".
  - Kiểm chứng: Inspection · Ưu tiên: Must · Nguồn: BR-16
- SRS-FR-187 — Version differs from the checked version (mới): "While the Claude Code version in use differs from the version the screen patterns were checked on, the system shall show "Khác bản đã kiểm <version>" on the Settings Page."
  - Giải thích: theo A-14; hiện tại bản đã kiểm là 2.1.332; chỉ để báo, không chặn mở phiên hay Update ngay.
  - Ví dụ: đang dùng 2.1.340 → hiện "Khác bản đã kiểm 2.1.332".
  - Ví dụ âm: đang dùng 2.1.332 → không hiện.
  - Kiểm chứng: Test · Ưu tiên: Should · Nguồn: BR-16
- SRS-FR-179, thêm Giải thích: "app ghi ô nào dùng mỗi Prompt File lúc dán hoặc kéo vào; file lưu trước khi có ghi nhận này coi như không ô nào dùng."
- SRS mục 2.25 luồng chính sau: "1. Người dùng bấm nút Cài đặt ở chân Sidebar → Settings Page (SRS-FR-145). 2. Chọn chế độ quyền mặc định → SRS-FR-177. 3. Bật/tắt Code Mode → SRS-FR-181, SRS-FR-182. 4. Xem phiên bản Claude Code đang dùng và mới nhất → SRS-FR-178, SRS-FR-183, SRS-FR-187. 5. Bấm Update ngay → SRS-FR-184, SRS-FR-185, SRS-FR-186. 6. Bấm Dọn file đính kèm → SRS-FR-179, SRS-FR-180."
- SRS mục 1 Giả định, thêm: A-16 · Code Mode là tính năng thử nghiệm của Claude Code, bật bằng biến môi trường `CLAUDE_CODE_EXPERIMENTAL_CODE_MODE`, có thể đổi hay bị gỡ ở bản sau · PO.
- SRS mục 2 Thuật ngữ, thêm: Code Mode · Chế độ thử nghiệm của Claude Code: Claude chạy nhiều công cụ trong một bước JavaScript (A-16).
- SRS mục 6, thêm: Claude Code (bản cài trên máy) · Phiên bản đang dùng; cập nhật · Khi mở Settings Page (SRS-FR-178), khi bấm Update ngay (SRS-FR-184) · Cập nhật lỗi → SRS-FR-185.
- SRS mục 6, thêm: Bản phát hành Claude Code · Phiên bản mới nhất · Khi mở Settings Page (SRS-FR-183) · Không lấy được → "Không lấy được bản mới nhất".
- SRS mục 7, Settings Page sau: "Chế độ quyền mặc định, Code Mode, phiên bản Claude Code đang dùng và mới nhất, Update ngay, Dọn file đính kèm" · SRS-FR-145, SRS-FR-177 đến SRS-FR-181, SRS-FR-183 đến SRS-FR-187.
- SRS mục 7, Pane Grid: thêm SRS-FR-182.
- SRS mục 7 Bảng nhãn, thêm: "Manual" → "Thủ công"; "Accept edits" → "Tự sửa file"; "Turn on Code Mode to reopen" → "Bật Code Mode để mở lại"; "Update now" → "Update ngay"; "Already the latest version" → "Đã là bản mới nhất"; "Could not check the latest version" → "Không lấy được bản mới nhất"; "In use <v> · Latest <v>" → "Đang dùng <v> · Mới nhất <v>"; "Differs from checked version <v>" → "Khác bản đã kiểm <v>".
- SRS mục 12, thêm dòng: SRS-FR-181 đến SRS-FR-187 · BR-16 · · (Test, Test, Test, Test, Test, Inspection, Test) · Baselined.
- SRS mục 14: v1.21 · 2026-11-30 · PO · CR-024: chế độ quyền mặc định auto (SRS-FR-177); thêm Code Mode, cảnh báo mở lại phiên Code Mode, bản mới nhất, Update ngay, lỗi cập nhật, không tự cập nhật, chip lệch bản đã kiểm (SRS-FR-181 đến SRS-FR-187), A-16; theo BRD v7.2.
- Backlog: dòng Nguồn thêm "CR-024 sửa SRS-FR-177, thêm SRS-FR-181 đến SRS-FR-187 vào mục 45 (SRS v1.21)"; mục 45 cột SRS-ID thêm SRS-FR-181, SRS-FR-182, SRS-FR-183, SRS-FR-184, SRS-FR-185, SRS-FR-186, SRS-FR-187; cột Lý do thêm "CR-024".
Việc tiếp theo: /dev-feature add-settings-page (mục 45).

## CR-025 — Composer gửi được /btw và /usage khi phiên đang chạy
Ngày: 2026-11-30
Yêu cầu: "SRS-FR-155: cho gửi /btw và /usage khi phiên `Running` (vẫn chặn khi đang có hộp thoại), rồi sửa inputReady.ts theo SRS mới, có test đi kèm" — PO, sau /dev-bug (2026-11-30). Lý do: Claude Code nhận /btw (hỏi phụ, không cắt lượt) và /usage cả khi đang chạy lượt, nhưng Composer khoá mọi thứ lúc `Running` nên người dùng phải chuyển sang Term.
Status: Approved (2026-11-30)
Ảnh hưởng:
- BR-12: "prompt không bao giờ được gửi khi Claude Code đang không chờ prompt" — thêm ngoại lệ cho /btw và /usage. BO-05 không đổi.
- SRS-FR-155 (Lock the Composer): câu EARS giữ nguyên; Giải thích thêm ngoại lệ trỏ sang SRS-FR-188.
- SRS-FR-188 (mới): gửi /btw, /usage khi `Running`.
- SRS mục 2.x Composer: luồng ngoại lệ E1 trỏ thêm SRS-FR-188. SRS mục 7 Pane Grid, mục 12 Bảng truy vết, mục 14 Duyệt.
- SRS-FR-154, SRS-FR-156, SRS-FR-157, RULE-12: giữ nguyên. SRS-FR-156 vẫn chặn khi có hộp thoại.
- Backlog mục 39 add-composer `archived`; `openspec/specs/composer/spec.md` (SRS-FR-155); code `src/components/inputReady.ts`, `src/components/useComposer.ts`, `src/components/Composer.tsx` → /dev-update add-composer.
Diff đề xuất:
Phiên bản: BRD v7.2 → v7.3; SRS v1.21 → v1.22.
- BR-12 trước: "…; prompt không bao giờ được gửi khi Claude Code đang không chờ prompt"
  BR-12 sau: "…; prompt không bao giờ được gửi khi Claude Code đang không chờ prompt, trừ /btw và /usage — hai lệnh Claude Code nhận cả khi đang chạy lượt"
- BRD mục 14: v7.3 · 2026-11-30 · PO · CR-025: BR-12 cho gửi /btw và /usage khi Claude Code đang chạy lượt.
- SRS-FR-155, thêm Giải thích: "ngoại lệ: /btw và /usage lúc phiên `Running` → SRS-FR-188."
- SRS-FR-188 — Side commands while Running (mới): "While the session of a pane is `Running`, shows no Claude Code dialog and its input box is empty, the system shall let the user send a `/btw` or `/usage` command from the Composer."
  - Giải thích: Enter gửi như SRS-FR-154; nút Stop vẫn ở chỗ nút Gửi (SRS-FR-157). /btw phải có câu hỏi phía sau. Mọi prompt khác lúc `Running` vẫn khoá theo SRS-FR-155. Có hộp thoại → giữ lệnh trong Composer (SRS-FR-156). Ô nhập của Claude Code đang có chữ gõ ở Term → khoá, như RULE-12.
  - Ví dụ: phiên đang chạy `npm test`, gõ "/btw 2+2 bằng mấy" rồi Enter → Term nhận đúng chuỗi đó, panel /btw hiện, lượt vẫn chạy, Composer trống.
  - Ví dụ: phiên đang chạy, gõ "/usage" rồi Enter → panel /usage hiện.
  - Ví dụ âm: phiên đang chạy, gõ "chạy lại test" hoặc "/compact" rồi Enter → không có gì tới phiên, chữ còn trong Composer.
  - Ví dụ âm: phiên đang chạy và Claude Code hiện hộp xin phép, gõ "/usage" rồi Enter → không phím nào tới phiên.
  - Kiểm chứng: Test · Ưu tiên: Should · Nguồn: BR-12
- SRS mục Composer, luồng ngoại lệ thêm: "E4 phiên `Running`, lệnh là /btw hoặc /usage → gửi được → SRS-FR-188."
- SRS mục 7, Pane Grid: thêm SRS-FR-188.
- SRS mục 12, thêm dòng: SRS-FR-188 · BR-12 · · Test · Baselined.
- SRS mục 14: v1.22 · 2026-11-30 · PO · CR-025: thêm SRS-FR-188 (gửi /btw, /usage khi `Running`), Giải thích SRS-FR-155; theo BRD v7.3.
- Backlog: dòng Nguồn thêm "CR-025 thêm SRS-FR-188 vào mục 39 (SRS v1.22)"; mục 39 cột SRS-ID thêm SRS-FR-188; cột Lý do thêm "CR-025 thêm SRS-FR-188 → /dev-update add-composer".
Việc tiếp theo: /dev-update add-composer — sửa openspec/specs/composer, inputReady.ts (+ test).

## CR-026 — Activity Bar hiện cả khi Idle nếu còn tác vụ nền; đếm thêm Monitor, workflow
Ngày: 2026-11-30
Yêu cầu: "SRS-FR-152: hiện Activity Bar cả khi Idle nếu còn shell hoặc subagent nền, và đếm thêm Monitor, workflow" — PO, sau /dev-bug Activity Bar (2026-11-30, commit 3dabcbf). Lý do: lượt kết thúc thì phiên sang `Idle`, Activity Bar ẩn dù shell nền, subagent nền, Monitor hay workflow vẫn chạy; người dùng không biết còn việc đang chạy.
Status: Approved (2026-11-30)
Ảnh hưởng:
- SRS-FR-152 (Activity Bar): câu EARS thêm số Monitor và workflow nền; Ví dụ cập nhật.
- SRS-FR-189 (mới): Activity Bar khi `Idle` còn tác vụ nền.
- SRS mục 2 Thuật ngữ, Activity Bar: thêm Monitor, workflow nền.
- SRS mục Chat, luồng chính bước 3: thêm `Idle` còn tác vụ nền → SRS-FR-189.
- SRS mục 1 Giả định: thêm A-17 (cách Claude Code báo tác vụ nền qua hook).
- SRS mục 7 Pane Grid, Bảng nhãn; mục 12 Bảng truy vết; mục 14 Duyệt.
- BR-11 ("…cùng công cụ đang chạy và phần context đã dùng"): giữ nguyên, tác vụ nền là việc Claude Code đang chạy. BRD, BO-05 không đổi.
- Backlog mục 38 add-chat-view `archived`; `openspec/specs/chat-view/spec.md` (SRS-FR-152); code `src-tauri/src/activity.rs`, `src/components/ActivityBar.tsx`, `src/components/chatState.ts`, `src/labels.ts` → /dev-update add-chat-view.
Diff đề xuất:
Phiên bản: SRS v1.22 → v1.23; BRD giữ v7.3.
- SRS-FR-152 trước: "While a session is `Running`, the system shall show in the Activity Bar the tool currently running, the share of context used and the number of background shells and subagents."
  SRS-FR-152 sau: "While a session is `Running`, the system shall show in the Activity Bar the tool currently running, the share of context used and the number of background shells, subagents, monitors and workflows."
  - Ví dụ sau: Claude Code đang chạy `npm test`, đã dùng 42% context, có 1 shell nền, 2 subagent, 1 Monitor và 1 workflow → "Bash npm test · 42% context · 1 shell · 2 subagent · 1 monitor · 1 workflow".
  - Thêm Giải thích: loại nào bằng 0 thì không hiện.
- SRS-FR-189 — Activity Bar while Idle (mới): "While a session is `Idle` and at least one background shell, subagent, monitor or workflow is still running, the system shall show the Activity Bar with the share of context used and those counts."
  - Giải thích: không có công cụ đang chạy nên không hiện tên công cụ; chấm trạng thái theo `Idle`, không phải chấm đang chạy. Số đếm cập nhật theo A-17. Không còn tác vụ nền → Activity Bar ẩn như trước.
  - Ví dụ: lượt kết thúc, `npm run dev` vẫn chạy nền → phiên `Idle`, Activity Bar "42% context · 1 shell".
  - Ví dụ âm: phiên `Idle`, không còn tác vụ nền → không có Activity Bar.
  - Ví dụ âm: phiên `Needs Approval` hoặc đã kết thúc → không có Activity Bar.
  - Kiểm chứng: Test · Ưu tiên: Should · Nguồn: BR-11
- SRS mục 2 Thuật ngữ, Activity Bar sau: "Dải trên Composer: công cụ đang chạy, phần context đã dùng, số shell, subagent, Monitor và workflow nền".
- SRS mục Chat, luồng chính bước 3 sau: "Khi phiên `Running`, Activity Bar hiện việc đang làm → SRS-FR-152; khi phiên `Idle` mà còn tác vụ nền → SRS-FR-189."
- SRS mục 1 Giả định, thêm: A-17 · Claude Code báo tác vụ nền đang chạy qua hook `Stop` và `SubagentStop` (`background_tasks`, đo trên 2.1.332: shell là `"shell"`, subagent là `"subagent"`; tên loại của Monitor và workflow đo khi làm). Tác vụ nền tự xong lúc `Idle` không có hook riêng, nên số đếm cập nhật ở lượt kế tiếp Claude Code chạy (lượt Claude Code tự mở khi nhận thông báo tác vụ xong) · PO.
- SRS mục 7 Bảng nhãn, thêm: "<n> monitor" → "<n> monitor"; "<n> workflow" → "<n> workflow".
- SRS mục 7, Pane Grid: thêm SRS-FR-189.
- SRS mục 12, thêm dòng: SRS-FR-189 · BR-11 · · Test · Baselined.
- SRS mục 14: v1.23 · 2026-11-30 · PO · CR-026: SRS-FR-152 đếm thêm Monitor và workflow; thêm SRS-FR-189 (Activity Bar khi `Idle` còn tác vụ nền), A-17; theo BRD v7.3.
- Backlog: dòng Nguồn thêm "CR-026 sửa SRS-FR-152, thêm SRS-FR-189 vào mục 38 (SRS v1.23)"; mục 38 cột SRS-ID thêm SRS-FR-189; cột Lý do thêm "CR-026 → /dev-update add-chat-view".
Việc tiếp theo: /dev-update add-chat-view — sửa openspec/specs/chat-view, activity.rs, ActivityBar.tsx (+ test).

## CR-027 — Làm lại agent-deck theo agent-deck-remote, chạy local; bỏ Plan và Files View
Ngày: 2026-12-10
Yêu cầu: "kiểm tra ứng dụng D:\Project\mionix-desk\personal\tool\agent-deck-remote và so sánh chức năng với agent-deck hiện tại. sau đó làm lại toàn bộ các chức năng của agent-deck chạy local này sao cho phù hợp. hãy xem xét kĩ và đề xuất danh sách các tính năng có thể làm lại và làm mới cho ứng dụng agent-deck này." — chốt qua brainstorm v3 ngày 2026-12-10. PO bổ sung: "các tính năng đã có tôi thấy vẫn chưa được đúng ý như agent-deck-remote nên cần replace làm theo hướng đó luôn chỉ khác là chỉ hoạt động local ở máy Window hoặc Macbook"; thành công: "làm hết tất cả các feature trừ những feature đặc thù (plan mod, browser, mobile) ra thì coi như là xong, phần còn lại ổn thì cứ giữ nguyên"; không chấp nhận: "các tính năng không xài được hoặc bị lỗi nhiều"; bỏ thêm: "bỏ file và git và các chức năng xoay quanh". Chốt ở brainstorm: đóng ô vẫn kết thúc phiên như hiện nay; giữ gợi ý "@" và đính kèm file; giữ chia ô, phóng to ô, Để dành, Text Size, ẩn cột trái, tự mở lại ô, Code Mode, xoá nhiều phiên; chép từ remote bản mới nhất kèm mọi fix. Sau bản đầu của CR, PO bỏ thêm: "bỏ tính năng tóm tắt phiên đi" (2026-12-10).
Status: Approved (2026-12-10)
Ảnh hưởng:
- Bỏ Plan và Files View (PO: "plan", "file và git"): BR-14, BR-15; SRS-FR-169, SRS-FR-170, SRS-FR-171, SRS-FR-172, SRS-FR-173 (mục 2.23), SRS-FR-174, SRS-FR-175, SRS-FR-176 (mục 2.24); SRS-FR-143 (mục Xem file trong Folder Menu), SRS-FR-146 (Plan trong View Switch). Backlog mục 43 add-plan-view và 44 add-files-view đều `todo` → chỉ sửa tài liệu; code còn nút Plan và mục Xem file đang tắt (`src/components/FolderMenu.tsx:111`) → /dev-update qua mục 50. Remote đã gỡ Plan tab từ 2026-11-24 (remote 1a858dd, 811985b).
- BO-05 ("6/6 việc của BR-11 đến BR-16") đổi vì xoá BR-14, BR-15 → BRD major. SRS-ID dưới BO-05: SRS-FR-145, SRS-FR-149, SRS-FR-150, SRS-FR-151, SRS-FR-152, SRS-FR-153, SRS-FR-154, SRS-FR-155, SRS-FR-156, SRS-FR-157, SRS-FR-158, SRS-FR-159, SRS-FR-160, SRS-FR-161, SRS-FR-162, SRS-FR-163, SRS-FR-164, SRS-FR-165, SRS-FR-166, SRS-FR-167, SRS-FR-168, SRS-FR-169, SRS-FR-170, SRS-FR-171, SRS-FR-172, SRS-FR-173, SRS-FR-174, SRS-FR-175, SRS-FR-176, SRS-FR-177, SRS-FR-178, SRS-FR-179, SRS-FR-180, SRS-FR-181, SRS-FR-182, SRS-FR-183, SRS-FR-184, SRS-FR-185, SRS-FR-186, SRS-FR-187, SRS-FR-188, SRS-FR-189. Bị xoá: SRS-FR-169 đến SRS-FR-176, SRS-FR-183, SRS-FR-184, SRS-FR-185. Bị sửa: SRS-FR-146, SRS-FR-149, SRS-FR-152, SRS-FR-157, SRS-FR-158, SRS-FR-159, SRS-FR-160, SRS-FR-161, SRS-FR-163, SRS-FR-164, SRS-FR-165, SRS-FR-166, SRS-FR-167, SRS-FR-168, SRS-FR-177, SRS-FR-178, SRS-FR-179, SRS-FR-180, SRS-FR-186, SRS-FR-187, SRS-FR-189. Còn lại giữ nguyên.
- Sổ phiên, tên phiên, thẻ phiên dừng, tự nhận hộp trust, tối đa 10 phiên (remote session-management): BR-03, BR-04; SRS-FR-007, SRS-FR-018, SRS-FR-028, SRS-FR-086; SRS mục 3 Dữ liệu. Archived: add-session-pane, update-pane-exit-close, add-pane-restore, update-session-chooser → /dev-update.
- Trạng thái theo remote (8 trạng thái, cần duyệt = hook + màn hình, pill đếm, thứ tự dòng cố định): BR-06, BRD mục 7 luật trạng thái; SRS-FR-032, SRS-FR-052, SRS-FR-189; SRS mục 5 Trạng thái. Archived: update-status-highlight, update-folder-tree, restyle-status-icons, show-background-tasks-in-activity-bar → /dev-update.
- Cổng prompt chuyển xuống Rust (remote guarded-session): BR-12; SRS-FR-157; RULE-12, SRS-FR-155 giữ nguyên chữ. Archived: add-composer, allow-side-commands-while-running → /dev-update. Code: `src/components/inputReady.ts`, `turnStop.ts`, `useComposer.ts`, `src-tauri/src/pane_commands.rs`.
- Cột trái và Session Chooser theo remote: SRS-FR-007, SRS-FR-052, SRS-FR-143, SRS-FR-146. Archived: update-session-chooser, update-folder-tree, update-pane-views → /dev-update.
- Terminal thường kết thúc cả cây process trên Windows: SRS-FR-062. Archived: add-pane-shell → /dev-update. Code `src-tauri/src/shell.rs`.
- Home Terminal, tạo folder: FR mới dưới BR-05, BR-01 → /dev-feature.
- Chat theo remote (nhóm bước, gập lượt, markdown, ảnh, vòng context, panel lệnh): BR-11; SRS-FR-149, SRS-FR-152, SRS-FR-189. Archived: add-chat-view → /dev-update. Test hiện khẳng định "renders no markdown" (`src/components/ChatView.test.tsx:54`) → đổi theo.
- Duyệt quyền và câu hỏi qua hook giữ kết nối, trả lời bằng JSON thay gõ phím (remote chat-approval, chat-questions): BR-13; SRS-FR-163, SRS-FR-164, SRS-FR-165, SRS-FR-166, SRS-FR-167, SRS-FR-168. Đảo quyết định an toàn hiện tại "No answer is read" (`src-tauri/src/hooks.rs:333-337`) → thêm RULE-13 và một rủi ro ở BRD mục 10. Code Mode: chưa đo hook PermissionRequest có chạy cho công cụ trong script Code Mode không (A-18) → bước đầu của mục 55 là spike trên Windows và macOS; chưa chắc thì giữ đọc màn hình làm đường dự phòng. Archived: add-chat-approval → /dev-update.
- Composer theo remote (gợi ý "/" khớp chứa, quote đường dẫn "@", nút đính kèm, tiến độ, tự xoá sau 7 ngày, nháp, lệnh nhanh, nút bước tiếp theo, Tab, trích đoạn): BR-12; SRS-FR-158, SRS-FR-159, SRS-FR-160, SRS-FR-161. Archived: add-composer, add-composer-suggestions, add-prompt-files → /dev-update.
- Ghim Claude Code đã test, tắt tự cập nhật theo từng process, bỏ nút Update ngay (remote claude-version): BRD mục 5 Ngoài phạm vi "Ghim hay tắt cập nhật phiên bản Claude Code" → bỏ dòng; BR-16; SRS-FR-178, SRS-FR-183, SRS-FR-184, SRS-FR-185, SRS-FR-186, SRS-FR-187. SRS-NFR-006 giữ nguyên: biến môi trường chỉ đặt cho process của phiên. Archived: add-settings-page → /dev-update. Code `src-tauri/src/claude_version.rs`, `src/components/SettingsDialog.tsx`.
- Cài đặt: chế độ quyền mặc định `default` như remote thay `auto` (SRS-FR-177, đảo CR-024); sửa lệnh nhanh. Archived: add-settings-page → /dev-update.
- Dọn bộ nhớ 6 nhóm (remote cache-cleanup): BR-16; SRS-FR-179, SRS-FR-180; A-15; BRD mục 8 "dọn file chỉ xoá các file đó, không làm rỗng Thùng rác" → sửa. Archived: add-settings-page, add-prompt-files → /dev-update.
- Profile Claude, usage, thẻ tài khoản, hẹn làm tiếp, thẻ Máy này: chưa có BR → thêm BR-17 đến BR-20 dưới BO-06 mới; BRD mục 8 thêm ràng buộc không đọc token → /dev-feature.
- Tóm tắt phiên của remote (session-summary): PO bỏ; giữ đúng quyết định của CR-015, SRS-NFR-007 không đổi.
- SRS Thuật ngữ, mục 3, mục 5, mục 6 Giao diện ngoài (hook giữ kết nối, `claude -p`, `claude auth status`, `rate_limits` trong status line), mục 7 Màn hình và Bảng nhãn, mục 12, mục 14. `design/agent-deck/` chưa có Stopped Card, Status Pill, Home Terminal, Account Card, Limit Card, thẻ Máy này → /design-ui trước các mục đó.
- Backlog mục 46 update-oneui-theme ghi `proposed` nhưng change đã archive (`openspec/changes/archive/2026-11-28-update-oneui-theme`) → sửa thành `archived` khi áp.
Diff đề xuất:

Phiên bản: BRD v7.3 → v8.0 (đổi BO-05, thêm BO-06). SRS v1.23 → v1.24.

BRD:
- Mục 1: thêm câu "Từ CR-027, các tính năng đã có làm lại đúng như agent-deck-remote và thêm các tính năng còn thiếu của remote chạy được trên máy local (sổ phiên, trạng thái, Chat theo lượt, duyệt qua hook, lệnh nhanh, profile Claude, usage, hẹn làm tiếp sau hạn mức); bỏ Plan, xem file và tóm tắt phiên."
- Mục 2: thêm "Các tính năng làm theo CR-016 vẫn chưa đúng ý như agent-deck-remote mà người dùng quen hằng ngày; nhiều tính năng của remote chạy được trên máy local chưa có (CR-027)."
- Mục 4 BO-05 trước: "Số việc trong BR-11 đến BR-16 làm được mà không mở tab Term, kiểm trên cả macOS và Windows · 6/6 việc". Sau: "Số việc trong BR-11, BR-12, BR-13 và BR-16 làm được mà không mở tab Term, kiểm trên cả macOS và Windows · 4/4 việc"; thời hạn giữ nguyên.
- Mục 4 thêm BO-06 (tôi chọn, theo lời PO ở brainstorm) · Dùng agent-deck local như agent-deck-remote · Số mục backlog của CR-027 dùng được trên cả macOS và Windows mà không có lỗi chặn việc · 100% số mục · 2 tuần dùng thử sau khi xong các mục backlog của CR-027.
- Mục 5 Trong phạm vi: dòng cuối trước "…; xem kế hoạch và file đã đổi của phiên; xem file trong folder; trang Cài đặt." Sau "…; trang Cài đặt; lệnh nhanh, nháp prompt, nút bước tiếp theo." Thêm: "Sổ phiên có tên phiên, thẻ phiên bị ngắt để mở lại." · "Một terminal ở thư mục nhà, mở ở panel đáy cửa sổ." · "Nhiều profile Claude chuyển tay; usage 5 giờ và tuần; hẹn làm tiếp sau giờ reset hạn mức." · "Thẻ máy đang chạy (CPU, RAM, ổ đĩa, nhiệt độ)."
- Mục 5 Ngoài phạm vi: bỏ dòng "Ghim hay tắt cập nhật phiên bản Claude Code."; thêm "Kế hoạch (Plan), xem file và nội dung file, xem thay đổi code, giao việc theo worktree, phiên chỉ hỏi, kế hoạch làm chung, tóm tắt phiên của agent-deck-remote (CR-027)."
- Mục 6:
  - BR-01 sau: "Người dùng thêm, bỏ, chọn và tạo mới folder làm việc; danh sách được giữ lại giữa các lần mở app".
  - BR-03 thêm cuối: "; phiên bị ngắt hiện thẻ để mở lại hoặc bỏ".
  - BR-04 sau: "Người dùng bắt đầu một phiên Claude Code mới, có tên do mình đặt, trong folder đang chọn".
  - BR-05: "chuyển mỗi ô giữa hội thoại, terminal phiên, terminal thường và kế hoạch" → "chuyển mỗi ô giữa hội thoại, terminal phiên và terminal thường"; thêm "; mở một terminal ở thư mục nhà ở đáy cửa sổ".
  - BR-06 sau: "Người dùng thấy ngay trên cây folder phiên nào đang chạy, chạy nền, cần duyệt, lỗi, xong lượt, sẵn sàng, bị ngắt hay đã kết thúc, cùng số phiên của từng trạng thái cần chú ý".
  - BR-11 thêm cuối: ", các bước của một lượt gộp gọn và ảnh trong kết quả công cụ".
  - BR-12 thêm cuối: "; nháp chưa gửi được giữ lại; chèn lệnh nhanh và bước tiếp theo Claude Code đề xuất mà không tự gửi".
  - BR-13 sau: "Người dùng duyệt hoặc từ chối đúng yêu cầu quyền đang hiện, trả lời một hay nhiều câu hỏi chọn phương án và duyệt kế hoạch của Claude Code bằng nút, sau khi thấy rõ công cụ và lệnh đang xin".
  - BR-14: Deleted (CR-027). BR-15: Deleted (CR-027).
  - BR-16 sau: "Người dùng chọn chế độ quyền mặc định và bật/tắt Code Mode cho phiên, xem phiên bản Claude Code đang dùng (app chạy bản đã kiểm, không tự cập nhật), sửa lệnh nhanh, dọn bộ nhớ tạm của app và của Claude Code".
  - Thêm BR-17 · Người dùng thêm nhiều profile Claude và chọn profile dùng cho phiên mới; app không đọc hay lưu thông tin đăng nhập · BO-06 · Should.
  - Thêm BR-18 · Người dùng xem phần đã dùng của hạn mức 5 giờ và theo tuần của profile đang dùng, được báo khi chạm 80% · BO-06 · Should.
  - Thêm BR-19 · Người dùng hẹn một phiên dừng vì hết hạn mức tự làm tiếp sau giờ reset, huỷ được · BO-06 · Should.
  - Thêm BR-20 · Người dùng xem tải CPU, RAM, ổ đĩa và nhiệt độ của máy đang chạy app · BO-06 · Could.
- Mục 7 luật trạng thái trước: "Một phiên ở đúng một trạng thái tại một thời điểm: đang chạy, cần duyệt, rảnh, lỗi, hoặc đã kết thúc." Sau: "Một phiên ở đúng một trạng thái tại một thời điểm: đang chạy, chạy nền, cần duyệt, lỗi, xong lượt, sẵn sàng, bị ngắt, hoặc đã kết thúc." Thêm luật: "Một yêu cầu quyền chỉ được trả lời cho đúng yêu cầu đang hiện; câu trả lời đi qua kết nối của chính phiên đó."
- Mục 8: dòng "File đính kèm prompt … dọn file chỉ xoá các file đó, không làm rỗng Thùng rác." → "File đính kèm prompt do app giữ trong thư mục dữ liệu của app, ngoài mọi repo, tự xoá sau 7 ngày. Dọn bộ nhớ chỉ xoá các nhóm người dùng chọn sau khi xem dung lượng; trên Windows không có nhóm Thùng rác." Thêm: "App không đọc, lưu hay gửi token đăng nhập Claude."
- Mục 10 thêm: "App đọc câu trả lời của hook để duyệt quyền · Tiến trình khác chiếm cổng hook khi app tắt có thể cho phép công cụ · Hook chỉ nhận câu trả lời kèm token của đúng ô; app tắt thì hook hết hạn và Claude Code hỏi lại ở terminal." Thêm: "Chép code từ agent-deck-remote mang theo lỗi chưa sửa · Tính năng không dùng được (trái BO-06) · Chép bản mới nhất kèm mọi fix đã merge; đo lại mẫu màn hình trên ConPTY Windows và macOS trước mỗi mục đọc màn hình."
- Mục 11 BO-05 sau: "…PO làm đủ 4 việc của BR-11, BR-12, BR-13, BR-16…; baseline 0/4." Thêm BO-06: "Trong 2 tuần dùng thử sau khi xong các mục backlog của CR-027, mọi mục đó dùng được trên cả macOS và Windows mà không có lỗi chặn việc; PO tự kiểm khi dùng; baseline 0 mục."
- Mục 13 thêm: 2026-12-10 · CR-027: làm lại theo gì, bỏ gì, đo bằng gì? · Theo agent-deck-remote bản mới nhất, thay cả tính năng đã có; bỏ plan, browser, mobile, file và git (gồm giao việc, phiên chỉ hỏi), tóm tắt phiên; giữ chia ô, Để dành và các phần chỉ local có; đóng ô vẫn kết thúc phiên; thêm BO-06.
- Mục 14 thêm: v8.0 · 2026-12-10 · PO · CR-027: BO-05 còn 4 việc; thêm BO-06, BR-17 đến BR-20; xoá BR-14, BR-15; sửa BR-01, BR-03, BR-04, BR-05, BR-06, BR-11, BR-12, BR-13, BR-16; bỏ dòng "ghim Claude Code" khỏi Ngoài phạm vi.

SRS — sửa:
- SRS-FR-007 Giải thích thêm: hộp có ô Tên phiên (SRS-FR-190) và 4 phiên gần nhất (SRS-FR-230).
- SRS-FR-018 sau: "When the user enters a session name and chooses Mở in the Session Chooser, the system shall close the Session Chooser and open a new pane that runs a new Claude Code session in that workspace folder."
- SRS-FR-028 tên → "Stopped Card"; sau: "When the session in a pane exits abnormally, the system shall show in that pane a Stopped Card with the session name, the reason and the actions Mở lại and Bỏ." (Mở lại → SRS-FR-194, Bỏ → SRS-FR-195).
- SRS-FR-032 Ví dụ sau: chữ trạng thái theo remote "Đang chạy", "Chạy nền", "Cần duyệt", "Lỗi", "Xong lượt", "Sẵn sàng", "Bị ngắt", "Đã kết thúc".
- SRS-FR-052 sau: "The system shall order the Folder Tree with workspaces that have a session in `Needs Approval` first, then the other workspaces with an open session, each group by workspace name, and keep the Session Rows of a workspace in the order the sessions were opened."
- SRS-FR-062 sau: "When the user closes a pane, the system shall end the Pane Shell process of that pane and every process it started." Giải thích: trên Windows kết thúc cả cây process.
- SRS-FR-086 sau: "If a remembered session cannot be resumed at launch, then the system shall open its pane with a Stopped Card that gives the reason."
- SRS-FR-143 sau: "When the user chooses ⋯ on a workspace row, the system shall show the Folder Menu with Tạo folder con, Bỏ folder and Chép đường dẫn."
- SRS-FR-146 sau: "When the user chooses Chat, Term or Shell in the View Switch of a pane, the system shall show that view in the pane body."
- SRS-FR-149 sau: "While a pane shows Chat, the system shall show the conversation of its session as messages: user prompts, Claude Code replies rendered as GitHub-flavoured markdown, thinking with its duration, and tool calls grouped per SRS-FR-216." Ví dụ: bảng markdown hiện thành bảng, khối code có nút copy, prompt "/review" hiện chip lệnh.
- SRS-FR-152 sau: "While a session is `Running`, the system shall show in the Activity Bar the oldest running tool with its elapsed seconds and the number of other running tools, one row per running subagent, and the number of background shells, monitors and workflows." Ví dụ: "Bash npm test · 12s · +2". Phần context chuyển sang vòng ở Composer (SRS-FR-220).
- SRS-FR-189 sau: "While a session is `Background`, the system shall show the Activity Bar with the counts of background shells, subagents, monitors and workflows."
- SRS-FR-157 Giải thích thêm: một lần ngắt một lúc (SRS-FR-205); prompt Claude Code trả lại ô nhập sau khi ngắt được đưa vào Composer.
- SRS-FR-158 sau: "When the user presses ↑ or ↓ in an empty Composer, the system shall step through the prompts of the session's conversation, newest first."
- SRS-FR-159 sau: "When the user types "/" at the start of the Composer, the system shall suggest up to 8 commands whose name contains the typed text, names starting with it first, each with its description." Nguồn lệnh giữ nguyên.
- SRS-FR-160 Giải thích thêm: đường dẫn có dấu cách chèn thành `@"đường dẫn"`.
- SRS-FR-161 sau: "When the user chooses Đính kèm file, pastes or drops files into the Composer, the system shall store each file as a Prompt File and insert its absolute path into the prompt."
- SRS-FR-163 sau: "While a session is waiting on a permission hook, the system shall show in the Approval Strip of its pane "Cần duyệt #<n> · <tool>", its command or file in monospace and the buttons Cho phép and Từ chối." Giải thích: yêu cầu lấy từ hook PermissionRequest đang giữ kết nối (RULE-13); Code Mode chưa có hook thì đọc màn hình như cũ (A-18).
- SRS-FR-164 sau: "When the user chooses Cho phép or Từ chối in the Approval Strip, the system shall send that decision as the reply of the waiting hook of request #<n>." Ví dụ âm: không phím nào được gõ vào terminal.
- SRS-FR-165 sau: "If request #<n> has already been answered, withdrawn or replaced when the user chooses, then the system shall discard the choice and show "Yêu cầu đã đổi"."
- SRS-FR-166 sau: "While a session asks the user to choose among options, the system shall show a Question Card "Câu hỏi #<n>" with every question, its header, each option with its description, single or multiple choice as asked, a "Khác…" field per question and the buttons Bỏ qua and Gửi." Giữ: phím ↓ từ Composer vào các lựa chọn; Code Mode đọc màn hình.
- SRS-FR-167 sau: "While a session asks to leave plan mode, the system shall show its plan as markdown with the buttons Duyệt · tự động, Duyệt · hỏi từng lần and Góp ý, the last with a feedback field."
- SRS-FR-168 giữ câu; Giải thích thêm: trả lời ở Term thì yêu cầu đang chờ bị rút (SRS-FR-223).
- SRS-FR-177: mặc định `auto` → `default` (nhãn "Thủ công"), như remote; câu EARS giữ.
- SRS-FR-178 sau: "The system shall show on the Settings Page the version of Claude Code in use, marked "đã ghim" when it is the tested version or "chưa test" otherwise."
- SRS-FR-179 tên → "Show cleanup groups"; sau: "When the user chooses Dọn bộ nhớ, the system shall show the size of each cleanup group before deleting anything." Nhóm: Prompt File, thư mục tạm của Claude Code, shell snapshot, todo, file history, Thùng rác (chỉ macOS, SRS-FR-233).
- SRS-FR-180 tên → "Delete chosen groups"; sau: "When the user confirms Xoá vĩnh viễn, the system shall delete the chosen cleanup groups except files a session in the Session Book may still use, and show the space freed." Giải thích: giữ Prompt File mới hơn 1 giờ và dữ liệu tạm của Claude Code mới hơn 24 giờ, không đi theo link, gồm thư mục cấu hình của mọi profile sẵn sàng.
- SRS-FR-183, SRS-FR-184, SRS-FR-185: Deleted (CR-027) — bỏ nút Update ngay, app chạy bản đã kiểm.
- SRS-FR-186 sau: "The system shall start every Claude Code process with its automatic update turned off." Giải thích: đặt `DISABLE_AUTOUPDATER=1` cho process của phiên, không sửa cấu hình chung (SRS-NFR-006).
- SRS-FR-187 sau: "While the Claude Code version in use differs from the tested version, the system shall show a warning with that version in the main window."
- SRS-FR-169, SRS-FR-170, SRS-FR-171, SRS-FR-172, SRS-FR-173 (mục 2.23 Kế hoạch), SRS-FR-174, SRS-FR-175, SRS-FR-176 (mục 2.24 Xem file): Deleted (CR-027).
- Thêm SRS-NFR-015 · No login token access · "The system shall not read, store or send any Claude login token." · Inspection · Must · BRD mục 8.
- Thêm RULE-13 · Một yêu cầu quyền được đánh số #<n> theo phiên; chỉ câu trả lời cho đúng #<n> đang chờ, đi qua kết nối hook của chính ô đó và kèm token của ô, mới được dùng; yêu cầu mới thay yêu cầu cũ · BR-13.
- Thêm A-18 · Hook PermissionRequest chạy cho cả công cụ gọi từ script Code Mode; chưa đo, spike ở đầu mục 55 · PO. A-19 · Claude Code cài theo bản ở ~/.local/share/claude/versions/<v> trên macOS và %USERPROFILE%\.local\share\claude\versions\<v> trên Windows; Windows chưa đo · PO. A-20 · Nhiệt độ CPU và SSD thường không đọc được trên Windows khi không có quyền admin, SSD trên macOS cũng vậy · PO.
- A-15 sau: "Dọn bộ nhớ giữ Prompt File mới hơn 1 giờ và dữ liệu tạm của Claude Code mới hơn 24 giờ; Prompt File tự xoá sau 7 ngày".
- Mục 3 Dữ liệu thêm: Session Book (tên phiên, workspace, conversation id, profile, đã thoát chưa) · Draft · Quick Prompt · Profile · Usage Window · Scheduled Resume. App settings thêm: profile đang dùng.
- Mục 5 Trạng thái: thay `Idle` bằng `Ready` và `Done`; thêm `Background`, `Interrupted`; viết lại bảng chuyển trạng thái.
- Thuật ngữ thêm: Session Book, Session Name, Stopped Card, Status Pill, Home Terminal, Quick Prompt, Draft, Next-Step Button, Context Ring, Command Panel, Profile, Usage Window, Account Card, Limit Card, Machine Card, Cleanup Group. Bỏ: Plan, Files View.

SRS — mới (SRS-FR-190 đến SRS-FR-253; dạng: ID · tên · câu EARS · Kiểm chứng · Ưu tiên · Nguồn):
- 2.26 Sổ phiên:
  - SRS-FR-190 · Session name required · When the user starts a new session, the system shall require a session name of 1 to 60 characters before starting it. · Test · Must · BR-04
    - Ví dụ: ô Tên phiên trống → nút Mở tắt; gõ "Sửa login" → phiên mở, dòng phiên hiện "Sửa login". Ví dụ âm: 61 ký tự → không mở, báo "Tên tối đa 60 ký tự".
  - SRS-FR-191 · Name a resumed session · When the user resumes a session from the Session Chooser, the system shall name it by its conversation title cut to 60 characters. · Test · Should · BR-03
    - Giải thích: phiên cũ chưa có tên trong Session Book lấy tiêu đề hội thoại (tôi chọn ở brainstorm). Ví dụ: mở lại "Scaffold Tauri app" → tên phiên "Scaffold Tauri app".
  - SRS-FR-192 · Session limit · If the user starts or resumes a session while 10 sessions are in the Session Book, then the system shall refuse it and show "Đã đủ 10 phiên". · Test · Should · BR-04
    - Giải thích: phiên Để dành không tính vào giới hạn. Ví dụ: 10 phiên trong sổ, bấm Mở → từ chối; đóng một ô → mở được.
  - SRS-FR-193 · Keep the Session Book · The system shall keep the Session Book (session name, workspace, conversation id, whether the process had exited) in the app data folder across launches. · Test · Must · BR-03
    - Giải thích: sổ không đọc được → đổi tên thành `sessions.json.bad`, ghi một cảnh báo, bắt đầu sổ rỗng. Ví dụ: đặt tên "Sửa login", thoát app, mở lại → ô mở lại vẫn tên "Sửa login".
  - SRS-FR-194 · Reopen a stopped session · When the user chooses Mở lại on a Stopped Card, the system shall resume the same conversation in the same pane with the same session name. · Test · Must · BR-03
    - Ví dụ: Claude Code chết giữa lượt → thẻ "Bị ngắt" → Mở lại → ô chạy tiếp đúng hội thoại.
  - SRS-FR-195 · Drop a stopped session · When the user chooses Bỏ on a Stopped Card, the system shall remove the session from the Session Book and close its pane. · Test · Should · BR-03
    - Giải thích: lịch sử hội thoại giữ nguyên, vẫn hiện trong Session Chooser. Ví dụ âm: Bỏ → không file nào bị xoá.
  - SRS-FR-196 · Stopped session that cannot reopen · If a stopped session cannot be resumed because its workspace or its conversation history is missing, then the system shall show the reason on the Stopped Card and offer only Bỏ. · Test · Should · BR-03
    - Ví dụ: folder đã bị xoá → thẻ "Không còn folder" chỉ có nút Bỏ.
  - SRS-FR-197 · Accept folder trust · When Claude Code shows its folder trust prompt within 10 seconds after a session starts, the system shall accept it once. · Test · Should · BR-04
    - Giải thích: mẫu câu trust đo lại trên ConPTY Windows và macOS (A-18). Ví dụ âm: hộp trust hiện sau 10 giây → không tự trả lời, Approval Strip hiện như yêu cầu quyền.
- 2.6 Trạng thái phiên (thêm):
  - SRS-FR-198 · Background status · While a session is not running a turn and at least one background shell or subagent is still running, the system shall show the session as `Background`. · Test · Should · BR-06
    - Ví dụ: lượt xong, `npm run dev` còn chạy nền → "Chạy nền". Ví dụ âm: không còn tác vụ nền → "Xong lượt".
  - SRS-FR-199 · Ready and Done · The system shall show a session that has not finished any turn as `Ready` and a session whose last turn finished as `Done`. · Test · Should · BR-06
    - Giải thích: thay trạng thái `Idle`. Ví dụ: phiên mới chưa gửi prompt → "Sẵn sàng"; xong lượt đầu → "Xong lượt".
  - SRS-FR-200 · Interrupted status · While a session is shown on a Stopped Card because its process ended abnormally or its pane could not be reopened, the system shall show the session as `Interrupted`. · Test · Should · BR-06
    - Ví dụ: Claude Code crash → dòng phiên "Bị ngắt".
  - SRS-FR-201 · Approval needs the screen · When a hook reports a request that may open a dialog, the system shall show the session as `Needs Approval` only after the screen shows that dialog within 10 seconds. · Test · Must · BR-06
    - Giải thích: hook PermissionRequest, Notification, PreToolUse của AskUserQuestion hoặc ExitPlanMode; dấu màn hình "Esc to cancel" hoặc "Would you like to proceed?". Hook không được màn hình xác nhận trong 10 giây thì bỏ. Ví dụ âm: hook Notification "idle" không có hộp thoại → vẫn "Xong lượt".
  - SRS-FR-202 · Status pills · While at least one open session is `Needs Approval`, `Error` or `Running`, the system shall show at the top of the Sidebar one pill per such state with its count. · Test · Should · BR-06
    - Ví dụ: 2 phiên cần duyệt, 1 phiên chạy → "2 cần duyệt" "1 đang chạy". Ví dụ âm: mọi phiên "Xong lượt" → không có pill.
- 2.21 Ô nhập prompt (thêm):
  - SRS-FR-203 · Backend prompt gate · If a prompt reaches a session that is not Input Ready, then the system shall refuse it without writing it to the session. · Test · Must · BR-12
    - Giải thích: kiểm ở tiến trình Rust, không chỉ ở giao diện; ngoại lệ /btw, /usage theo SRS-FR-188. Ví dụ âm: gửi lúc hộp thoại đang mở → không ký tự nào vào terminal, Composer giữ chữ.
  - SRS-FR-204 · Prompt size and characters · If a prompt is longer than 65536 bytes or contains control characters other than line breaks and tabs, then the system shall refuse it and say why. · Test · Should · BR-12
    - Ví dụ: dán 70 KB → "Prompt quá 64 KB". Ví dụ âm: prompt 3 dòng có tab → gửi bình thường.
  - SRS-FR-205 · One interrupt at a time · While an interrupt of a session is in progress, the system shall refuse another interrupt of that session. · Test · Should · BR-12
    - Ví dụ: bấm Stop hai lần nhanh → chỉ một Esc được gửi.
  - SRS-FR-206 · Keep drafts · The system shall keep the unsent Composer text of each session across closing its pane and relaunching the app, until it is sent or emptied. · Test · Should · BR-12
    - Giải thích: khoá theo conversation id; prompt bị từ chối giữ nguyên nháp; nháp của phiên không còn trong Session Book và lịch sử thì xoá. Ví dụ: gõ dở, thoát app, mở lại ô → chữ còn nguyên.
  - SRS-FR-207 · Quick Prompt chips · While a pane shows Chat, the system shall show the Quick Prompts as chips above the Composer that fill the Composer without sending when chosen. · Test · Should · BR-12
    - Ví dụ: bấm chip "Chạy test" → Composer có "Chạy test", chưa gửi.
  - SRS-FR-208 · Edit Quick Prompts · When the user saves Quick Prompts in Settings, the system shall keep up to 20 of them across launches. · Test · Should · BR-12
    - Ví dụ âm: thêm cái thứ 21 → nút Thêm tắt.
  - SRS-FR-209 · Next-step buttons · When the final answer of the last finished turn lists steps marked ★ or ○ under a "Recommend" or "Tiếp theo" label and no request is open, the system shall show one button per step under that turn. · Test · Should · BR-12
    - Giải thích: bấm nút thì thêm bước vào Composer trên một dòng mới, không gửi; bỏ dòng bắt đầu bằng "Dừng —". Ví dụ: "★ /dev-update add-chat-view" → nút "/dev-update add-chat-view".
  - SRS-FR-210 · Take Claude's suggestion · When the user presses Tab in an empty Composer while Claude Code shows a prompt suggestion, the system shall put that suggestion in the Composer. · Test · Could · BR-12
    - Ví dụ: Claude Code gợi ý "run the tests" → Tab → Composer có "run the tests".
  - SRS-FR-211 · Quote a selection · When the user selects text in a Chat answer and chooses Trích, the system shall add the selection as a quote to the Composer without sending. · Test · Should · BR-12
    - Ví dụ: bôi "dùng junction" → Trích → Composer có "> dùng junction".
  - SRS-FR-212 · Clear the Composer · When the user chooses Xoá prompt, the system shall empty the Composer and drop its attached files. · Test · Could · BR-12
    - Ví dụ âm: Composer trống → nút ẩn.
  - SRS-FR-213 · Highlight a known command · While the Composer text starts with a known /command, the system shall highlight that command. · Test · Could · BR-12
    - Ví dụ: "/review abc" → "/review" tô màu. Ví dụ âm: "/khongco" → không tô.
  - SRS-FR-214 · Attach progress · While a file is being attached, the system shall show its progress with Huỷ that stops it. · Test · Should · BR-12
    - Ví dụ: kéo file 40 MB → chip hiện %, bấm Huỷ → chip mất, không còn bản sao.
  - SRS-FR-215 · Image names by content · When the user attaches an image, the system shall store it under a generated name with the extension of its actual image type. · Test · Could · BR-12
    - Ví dụ: ảnh PNG tên "a.jpg" → lưu thành "<id>.png".
- 2.20 Hội thoại (thêm):
  - SRS-FR-216 · Group the steps of a reply · The system shall show the consecutive tool calls, results and thinking between two texts of Claude as one closed group that counts the calls by kind. · Test · Must · BR-11
    - Ví dụ: 3 lần Bash rồi đọc a.ts, b.ts, a.ts → "chạy 3 lệnh, đọc 2 file". Mở nhóm → thấy từng lệnh.
  - SRS-FR-217 · Fold a finished turn · When a turn finishes, the system shall fold its steps into one line "Làm trong <thời gian>" above its final answer. · Test · Should · BR-11
    - Ví dụ: lượt 2 phút 10 giây → "Làm trong 2m 10s" rồi câu trả lời.
  - SRS-FR-218 · Answer tools · The system shall show on each final answer a copy button, its time and a button that scrolls to the start of that turn. · Test · Should · BR-11
    - Ví dụ: bấm copy → clipboard có cả câu trả lời dạng markdown.
  - SRS-FR-219 · Back to the newest message · While the Chat list is not scrolled to its end, the system shall show a button that scrolls to the newest message. · Test · Should · BR-11
    - Ví dụ âm: đang ở cuối → không có nút.
  - SRS-FR-220 · Context ring · The system shall show the share of context used as a ring with its percentage in the Composer. · Test · Should · BR-11
    - Ví dụ: 42% → vòng 42% cạnh nút Gửi.
  - SRS-FR-221 · Command panels in Chat · While Claude Code shows a command panel with an "Esc to …" hint, the system shall show that panel in Chat with the keys ↑ ↓ ← → Space Enter and Đóng. · Test · Should · BR-12
    - Giải thích: mỗi phím được kiểm với màn hình trước khi gửi; panel hiện cả khi lượt đang chạy (vd /btw, /model, /permissions). Ví dụ: gõ /model → Chat hiện danh sách model, Enter chọn.
  - SRS-FR-222 · Session images · When the user opens a tool call whose result has images, the system shall show those images from the transcript with full-screen zoom. · Test · Should · BR-11
    - Giải thích: ảnh trên 10 MB không hiện, báo "Ảnh quá 10 MB". Ví dụ: Read một file PNG → mở dòng Read thấy ảnh.
- 2.22 Duyệt và trả lời bằng nút (thêm):
  - SRS-FR-223 · Withdraw a stale request · When a later tool, Stop or SessionEnd hook arrives for a session, the system shall withdraw that session's waiting request. · Test · Must · BR-13
    - Ví dụ: duyệt ở Term trước → Approval Strip biến mất.
  - SRS-FR-224 · Ignore taps on a new request · When a new request number appears on the Approval Strip, the system shall ignore clicks on its buttons for 500 ms. · Test · Must · BR-13
    - Ví dụ âm: bấm Cho phép 200 ms sau khi #3 thay #2 → không trả lời gì.
- 2.27 Home Terminal:
  - SRS-FR-225 · Home Terminal panel · When the user chooses Terminal in the Sidebar, the system shall show or hide a bottom panel running one shell in the user's home folder. · Test · Should · BR-05
    - Giải thích: PowerShell ở %USERPROFILE% trên Windows, $SHELL -l ở ~ trên macOS. Ví dụ: bấm Terminal → panel hiện, gõ `ls` thấy thư mục nhà.
  - SRS-FR-226 · Resize the Home Terminal · When the user drags the panel edge or presses ArrowUp, ArrowDown, Home or End on it, the system shall set the panel height between 20% and 80% of the window and keep it across launches. · Test · Should · BR-05
    - Ví dụ: ArrowUp → cao thêm 5%; End → 80%.
  - SRS-FR-227 · Home Terminal keeps running · While the Home Terminal is hidden, the system shall keep its shell running. · Test · Should · BR-05
    - Ví dụ: chạy `ping` rồi ẩn panel, hiện lại → ping vẫn chạy.
- 2.1 Folder (thêm):
  - SRS-FR-228 · Create a folder · When the user chooses Tạo folder and enters a valid name, the system shall create that folder in the chosen parent folder and add it as a workspace. · Test · Should · BR-01
    - Ví dụ: chọn D:\Project, gõ "demo" → có D:\Project\demo trong cây folder.
  - SRS-FR-229 · Reject a bad folder name · If a new folder name is empty, already exists, contains / \ : * ? " < > |, ends with a dot or a space, or is a reserved Windows name, then the system shall refuse it and say why. · Test · Should · BR-01
    - Ví dụ âm: "CON", "a:b", "x." → từ chối kèm lý do.
- 2.2 Session Chooser (thêm):
  - SRS-FR-230 · Show more sessions · The system shall show the 4 most recent sessions of the workspace in the Session Chooser and a "Xem thêm <n> phiên" button that shows the rest. · Test · Should · BR-02
    - Ví dụ: 12 phiên → 4 dòng + "Xem thêm 8 phiên".
  - SRS-FR-231 · Close a session from its row · When the user chooses × on a Session Row and confirms, the system shall end that session and close its pane. · Test · Should · BR-05
    - Giải thích: xác nhận theo Close Dialog (SRS-FR-100). Ví dụ: × trên "Sửa login" → hỏi, đồng ý → ô đóng.
- 2.25 Cài đặt (thêm):
  - SRS-FR-232 · Use the tested Claude Code · When the app starts, the system shall run sessions with the installed Claude Code build of the tested version if it exists, else with the claude command on PATH. · Test · Should · BR-16
    - Giải thích: bản đã test ghi trong app (hiện 2.1.332); đường cài bản trên Windows đo khi làm (A-19). Ví dụ: có ~/.local/share/claude/versions/2.1.332 → dùng bản này dù PATH trỏ bản mới hơn.
  - SRS-FR-233 · No Trash group on Windows · Where the app runs on Windows, the system shall not offer the Thùng rác group in Dọn bộ nhớ. · Inspection · Should · BR-16
    - Giải thích: Windows chỉ cho làm rỗng cả Thùng rác của một ổ, không xoá từng mục được.
- 2.28 Profile Claude:
  - SRS-FR-234 · Profile list · The system shall list the built-in profile Mặc định and each added profile with whether it is ready. · Test · Should · BR-17
    - Giải thích: Mặc định dùng ~/.claude; profile thêm dùng ~/.claude-profiles/<id>. Ví dụ: "Mặc định · sẵn sàng", "p2 · chưa đăng nhập".
  - SRS-FR-235 · Add a profile · When the user adds a profile, the system shall create its config folder and open a terminal with that profile selected for the user to log in. · Demo · Should · BR-17
    - Ví dụ: Thêm profile → terminal chạy với CLAUDE_CONFIG_DIR của p2, gõ /login.
  - SRS-FR-236 · Profile readiness · The system shall mark a profile ready only when Claude Code reports it logged in and onboarded. · Test · Must · BR-17
    - Giải thích: dùng `claude auth status` với CLAUDE_CONFIG_DIR của profile; không đọc file đăng nhập (SRS-NFR-015). Ví dụ âm: đã tạo folder nhưng chưa login → "chưa đăng nhập".
  - SRS-FR-237 · Active profile · When the user chooses a ready profile, the system shall start every new session and every background claude run with that profile. · Test · Should · BR-17
    - Giải thích: đặt CLAUDE_CONFIG_DIR và gỡ ANTHROPIC_API_KEY, ANTHROPIC_AUTH_TOKEN, CLAUDE_CODE_OAUTH_TOKEN khỏi môi trường của process. Không tự chuyển, không gợi ý chuyển.
  - SRS-FR-238 · Session stays on its profile · The system shall keep a running session on the profile it started with until it ends. · Test · Should · BR-17
    - Ví dụ: đổi sang p2 → phiên đang chạy vẫn dùng Mặc định.
  - SRS-FR-239 · Share the owner setup · Before starting a session on an added profile, the system shall link the skills, settings.json and plugin lists of ~/.claude into that profile's folder. · Test · Should · BR-17
    - Giải thích: macOS dùng symlink; Windows dùng junction cho folder và bản sao cho file json. Không đụng file đăng nhập.
  - SRS-FR-240 · Reopen a session of another profile · When the user resumes a session that belongs to a profile other than the active one, the system shall copy its conversation into the active profile before resuming. · Test · Should · BR-17
    - Ví dụ âm: bản sao sẽ ghi đè hội thoại khác → từ chối, báo lý do.
- 2.29 Usage:
  - SRS-FR-241 · Usage windows · The system shall show for the active profile the used share and reset time of the 5-hour and the weekly usage window, from the newest status line report. · Test · Should · BR-18
    - Giải thích: đọc `rate_limits` trong dữ liệu status line; trong cùng một kỳ không bao giờ giảm số. Ví dụ: "5 giờ 34%", "Tuần 61%"; bấm vào → giờ reset.
  - SRS-FR-242 · No usage data · If no usage report has arrived for the active profile, the system shall show "Chưa có số liệu" instead of a number. · Test · Should · BR-18
    - Ví dụ âm: không đoán số từ lần trước của profile khác.
  - SRS-FR-243 · Usage warning · When a usage window of the active profile reaches 80%, the system shall show one in-app warning for that window. · Test · Should · BR-18
    - Giải thích: mỗi kỳ, mỗi profile báo một lần; nhớ qua lần mở app. Thay thông báo đẩy của remote.
  - SRS-FR-244 · Account Card · The system shall show at the bottom of the Sidebar an Account Card with the active profile and one bar per usage window, in the warning colour from 80%. · Test · Should · BR-18
    - Giải thích: bấm dòng tài khoản mở danh sách profile (SRS-FR-234).
- 2.30 Hẹn làm tiếp sau hạn mức:
  - SRS-FR-245 · Limit Card · When a turn stops because the usage limit is reached, the system shall show in Chat and Term "Hết hạn mức · đặt lại lúc <HH:mm DD/MM>" with Hẹn làm tiếp. · Test · Should · BR-19
    - Giải thích: nhận ra qua StopFailure và lỗi API mới nhất trong transcript (rate_limit, resetsAt ở tương lai).
  - SRS-FR-246 · Scheduled resume · When the reset time of a scheduled session has passed by one minute, the system shall send "Tiếp tục việc đang dở." once if the session is still idle and stopped at the limit. · Test · Should · BR-19
    - Giải thích: đi qua cổng prompt (SRS-FR-203). App tắt lúc tới giờ → gửi khi app mở lại nếu điều kiện còn đúng.
  - SRS-FR-247 · Cancel a scheduled resume · When the user chooses Huỷ hẹn, the system shall cancel the scheduled resume of that session. · Test · Should · BR-19
  - SRS-FR-248 · Keep scheduled resumes · The system shall keep scheduled resumes across launches. · Test · Should · BR-19
  - SRS-FR-249 · Scheduled resume failed · If a scheduled resume cannot be sent, then the system shall show that on the session's Limit Card. · Test · Could · BR-19
    - Ví dụ: hộp thoại đang mở lúc tới giờ → thẻ "Chưa gửi được, mở phiên để làm tiếp".
- 2.31 Máy này:
  - SRS-FR-250 · Machine Card · While the Sidebar is shown, the system shall show a "Máy này" card with CPU load, memory use, system disk use and CPU and SSD temperatures, refreshed every 15 seconds. · Test · Could · BR-20
  - SRS-FR-251 · Missing machine value · If a machine value cannot be read without administrator rights, then the system shall show "chưa có" for it. · Test · Could · BR-20
    - Giải thích: nhiệt độ thường không đọc được trên Windows (A-20).
  - SRS-FR-252 · Machine warning colour · When CPU temperature reaches 85 °C or memory or disk use reaches 90%, the system shall show that bar in the warning colour. · Test · Could · BR-20
- 2.21 Ô nhập prompt (thêm, tiếp):
  - SRS-FR-253 · Expire Prompt Files · The system shall delete a Prompt File 7 days after it was saved unless an open pane still uses it. · Test · Should · BR-12
    - Ví dụ: file đính kèm từ 8 ngày trước, không ô nào dùng → mất ở lần mở app kế tiếp. Ví dụ âm: ô đang mở vẫn dùng → giữ.

SRS mục 7 Màn hình và Bảng nhãn cập nhật theo các FR trên; mục 12 Bảng truy vết dựng lại bằng grep ID; mục 14 thêm v1.24 · 2026-12-10 · PO · CR-027.

Backlog — đổi:
- Mục 43 add-plan-view, mục 44 add-files-view: trạng thái → "Deleted (CR-027)".
- Mục 46 update-oneui-theme: `proposed` → `archived`.

Backlog — thêm (áp sau GATE CR):
- 47 · Sổ phiên, tên phiên, thẻ phiên dừng, tự nhận hộp trust · update-session-book · SRS-FR-018, SRS-FR-028, SRS-FR-086, SRS-FR-190, SRS-FR-191, SRS-FR-192, SRS-FR-193, SRS-FR-194, SRS-FR-195, SRS-FR-196, SRS-FR-197 · phụ thuộc 36 · Must; CR-027; đổi hành vi đã archived → /dev-update; trước đó đo mẫu hộp trust trên ConPTY Windows và macOS.
- 48 · Trạng thái phiên theo remote · update-session-status · SRS-FR-032, SRS-FR-052, SRS-FR-189, SRS-FR-198, SRS-FR-199, SRS-FR-200, SRS-FR-201, SRS-FR-202 · phụ thuộc 47 · Must; CR-027; → /dev-update.
- 49 · Cổng prompt ở Rust · update-prompt-guard · SRS-FR-157, SRS-FR-203, SRS-FR-204, SRS-FR-205 · phụ thuộc 39 · Must; CR-027; → /dev-update; mang theo các fix guard mới nhất của remote.
- 50 · Session Chooser và cột trái theo remote, bỏ Plan và Xem file · update-sidebar-chooser · SRS-FR-007, SRS-FR-143, SRS-FR-146, SRS-FR-230, SRS-FR-231 · phụ thuộc 47 · Should; CR-027; → /dev-update.
- 51 · Tạo folder · add-create-folder · SRS-FR-228, SRS-FR-229 · phụ thuộc 50 · Should; CR-027; → /dev-feature.
- 52 · Terminal thường đóng cả cây process · update-pane-shell-tree · SRS-FR-062 · phụ thuộc 37 · Should; CR-027; → /dev-update.
- 53 · Home Terminal · add-home-terminal · SRS-FR-225, SRS-FR-226, SRS-FR-227 · phụ thuộc 52 · Should; CR-027; → /dev-feature.
- 54 · Chat theo lượt · update-chat-turns · SRS-FR-149, SRS-FR-152, SRS-FR-216, SRS-FR-217, SRS-FR-218, SRS-FR-219, SRS-FR-220, SRS-FR-222 · phụ thuộc 48 · Must; CR-027; → /dev-update.
- 55 · Duyệt quyền và câu hỏi qua hook · update-chat-approval · SRS-FR-163, SRS-FR-164, SRS-FR-165, SRS-FR-166, SRS-FR-167, SRS-FR-168, SRS-FR-223, SRS-FR-224 · phụ thuộc 54 · Must; CR-027; → /dev-update; bước đầu là spike A-18 trên Windows và macOS.
- 56 · Panel lệnh trong Chat · add-command-panels · SRS-FR-221 · phụ thuộc 54 · Should; CR-027; → /dev-feature.
- 57 · Composer: gợi ý, đính kèm, Tab, trích đoạn · update-composer-tools · SRS-FR-158, SRS-FR-159, SRS-FR-160, SRS-FR-161, SRS-FR-210, SRS-FR-211, SRS-FR-212, SRS-FR-213, SRS-FR-214, SRS-FR-215, SRS-FR-253 · phụ thuộc 54 · Should; CR-027; → /dev-update.
- 58 · Nháp, lệnh nhanh, nút bước tiếp theo · add-prompt-helpers · SRS-FR-206, SRS-FR-207, SRS-FR-208, SRS-FR-209 · phụ thuộc 54 · Should; CR-027; → /dev-feature.
- 59 · Ghim Claude Code và Cài đặt theo remote · update-settings · SRS-FR-177, SRS-FR-178, SRS-FR-183, SRS-FR-184, SRS-FR-185, SRS-FR-186, SRS-FR-187, SRS-FR-232 · phụ thuộc 45 · Should; CR-027; → /dev-update.
- 60 · Profile Claude · add-claude-profiles · SRS-FR-234, SRS-FR-235, SRS-FR-236, SRS-FR-237, SRS-FR-238, SRS-FR-239, SRS-FR-240, SRS-NFR-015 · phụ thuộc 59 · Should; CR-027; → /dev-feature.
- 61 · Usage và thẻ tài khoản · add-week-usage · SRS-FR-241, SRS-FR-242, SRS-FR-243, SRS-FR-244 · phụ thuộc 60 · Should; CR-027; → /dev-feature.
- 62 · Hẹn làm tiếp sau hạn mức · add-limit-resume · SRS-FR-245, SRS-FR-246, SRS-FR-247, SRS-FR-248, SRS-FR-249 · phụ thuộc 49, 61 · Should; CR-027; → /dev-feature.
- 63 · Dọn bộ nhớ · update-cache-cleanup · SRS-FR-179, SRS-FR-180, SRS-FR-233 · phụ thuộc 60 · Should; CR-027; → /dev-update.
- 64 · Thẻ Máy này · add-machine-metrics · SRS-FR-250, SRS-FR-251, SRS-FR-252 · phụ thuộc 50 · Could; CR-027; → /dev-feature.

Việc tiếp theo: /design-ui cho Stopped Card, Status Pill, Home Terminal, Account Card, Limit Card, thẻ Máy này → /dev-update update-session-book (mục 47), rồi lần lượt mục 48 đến 64.

## CR-028 — Ô đã dừng được nhớ qua lần mở app; tên phiên thay tiêu đề; tách tự nhận hộp trust
Ngày: 2026-12-15
Yêu cầu: PO "duyệt" ở GATE 1 của mục 47, cho đề xuất: tách tự nhận hộp trust thành một dòng backlog riêng; sửa SRS-FR-084 để ô đã dừng được nhớ qua lần mở app sau; rồi viết spec cho update-session-book.
Status: Approved (2026-12-15)
Ảnh hưởng:
- SRS-FR-084 còn viết theo "Session ended" đã bỏ ở CR-027 và không nhớ ô đã dừng, trái SRS-FR-193 (sổ giữ cả phiên đã thoát). SRS-FR-085 viết mọi phiên được nhớ đều chạy tiếp, cũng trái khi phiên đã dừng. Archived: add-pane-restore → /dev-update update-session-book. Code: `src/components/paneSnapshot.ts`, `src/components/useSessionPanes.ts`; test `src/App.test.tsx:1811`, `src/components/paneSnapshot.test.ts:37`.
- Tên phiên (SRS-FR-190, SRS-FR-191) chưa nói hiện ở đâu: SRS-FR-030 và RULE-01 vẫn ghi tiêu đề phiên. Archived: add-session-pane, update-folder-tree, update-session-chooser → /dev-update update-session-book. Code: `src/components/TerminalPane.tsx`, `src/App.tsx`, `src/components/statusHighlight.ts`, `src/components/sessionList.ts`.
- Để dành (SRS-FR-104, SRS-FR-108) chưa giữ tên phiên. Code: `src/components/stash.ts`.
- SRS-FR-195 chưa nói Bỏ khi Pane Shell của ô còn chạy lệnh (SRS-FR-064 giữ shell sống sau khi phiên chết).
- SRS-FR-197: backlog mục 47 `todo` → chuyển sang mục mới, chữ của SRS-FR-197 giữ nguyên. Đã đo trên Windows 11, Claude Code 2.1.347 ngày 2026-12-15; macOS chưa đo.
- Chữ "Session ended" còn ở SRS 2.5 (A2), SRS-FR-064, Bảng nhãn. Design `design/agent-deck/cr027/` đã có Stopped Card, không đổi.
Diff đề xuất:

Phiên bản: SRS v1.24 → v1.25; BRD giữ v8.0.

SRS:
- SRS-FR-084 câu EARS giữ nguyên. Giải thích trước: "ô đã "Session ended" và ô của phiên mới chưa gửi yêu cầu nào không được nhớ (phiên đó chưa có trên máy, không resume được); không nhớ trạng thái phóng to và Pane Shell."
  Sau: "sửa ở CR-028: ô đang hiện Stopped Card cũng được nhớ (SRS-FR-254); trước thì không. Ô của phiên mới chưa gửi yêu cầu nào không được nhớ và phiên đó rời Session Book (chưa có trên máy, không resume được); không nhớ trạng thái phóng to và Pane Shell."
  - Ví dụ trước: "3 ô, ô 3 đang "Session ended", thoát app → nhớ ô 1, ô 2 cùng vị trí và tỉ lệ của chúng." Sau: "3 ô, ô 3 đang hiện Stopped Card, thoát app → nhớ cả 3 ô cùng vị trí và tỉ lệ của chúng."
  - Thêm ví dụ âm: "ô của phiên mới chưa gửi yêu cầu nào, thoát app → ô đó không được nhớ, chỗ của nó chia cho ô bên cạnh."
- SRS-FR-085 trước: "When the application starts, the system shall resume each remembered session in a pane at its remembered position and size."
  Sau: "When the application starts, the system shall resume each remembered session that had not exited in a pane at its remembered position and size."
  - Giải thích thêm: "phiên đã dừng từ trước → SRS-FR-254 (CR-028). Sổ đang có hơn 10 phiên từ bản cũ → vẫn mở lại hết, chỉ từ chối phiên mở thêm (SRS-FR-192)."
- SRS-FR-254 — Keep a stopped pane across launches (mới, mục 2.12): "When the application starts, the system shall show each remembered session that had exited on a Stopped Card at its remembered position and size."
  - Giải thích: không tự resume phiên đã dừng; Mở lại → SRS-FR-194, Bỏ → SRS-FR-195, không mở lại được → SRS-FR-196.
  - Ví dụ: phiên "Sửa login" bị ngắt, thoát app, mở lại → ô vẫn ở chỗ cũ với thẻ "Sửa login · Bị ngắt", Mở lại và Bỏ.
  - Ví dụ âm: mở app → Claude Code không tự chạy cho phiên "Sửa login".
  - Kiểm chứng: Test · Ưu tiên: Should · Nguồn: BR-03
- SRS 2.12 Luồng chính thêm: "3. Ô đã dừng từ trước hiện lại Stopped Card → SRS-FR-254."
- SRS-FR-030 trước: "The system shall show the workspace name, the session title and the View Switch in the header of each pane."
  Sau: "The system shall show the workspace name, the session name and the View Switch in the header of each pane."
  - Ví dụ sau: ô của phiên tên "Sửa login" trong `agent-deck` → tiêu đề ô "agent-deck · Sửa login" kèm View Switch Chat · Term · Shell.
- RULE-01 thêm cuối: "Phiên đang trong Session Book hoặc đang Để dành hiện Session Name thay cho tiêu đề này ở mọi chỗ trong app; tên không đổi khi Claude Code đổi tiêu đề (CR-028)."
- SRS-FR-104 Giải thích thêm: "phiên rời Session Book; dòng để dành giữ tên phiên (CR-028)."
- SRS-FR-191 Giải thích thêm: "mở lại từ Để dành (SRS-FR-108) → giữ tên đã để dành (CR-028)."
- SRS-FR-193 Giải thích thêm: "đóng ô bằng ×, phiên thoát bình thường, Để dành hoặc Bỏ → phiên rời sổ. Lần đầu mở bản có sổ: các ô đang được nhớ vào sổ, tên lấy từ tiêu đề cắt còn 60 ký tự (CR-028)."
- SRS-FR-195 Giải thích thêm: "Pane Shell của ô đang chạy lệnh → hỏi trước như SRS-FR-063 (CR-028)."
- SRS 2.5 luồng A2: "thoát bất thường → ô báo "Session ended" → SRS-FR-028" → "thoát bất thường → Stopped Card → SRS-FR-028".
- SRS-FR-064 ví dụ: "Claude Code bị kill → Term hiện "Session ended" (SRS-FR-028), Shell vẫn chạy `npm run dev`." → "Claude Code bị kill → ô hiện Stopped Card (SRS-FR-028), chọn Shell → `npm run dev` vẫn chạy."
- Mục 3 Dữ liệu: Open Panes thêm "gồm ô đang hiện Stopped Card"; Stashed Sessions: "Mã phiên, tên phiên, workspace, thời điểm stash của từng phiên để dành".
- Mục 7 Bảng nhãn: "New Session" → "Phiên mới" thành "Session name" → "Tên phiên" và "Open" → "Mở"; bỏ "Session ended" và "<k> sessions could not be reopened". Thêm chữ của Stopped Card (theo design CR-027, chờ PO duyệt ở đây): "Phiên này bị ngắt" · "Đang mở lại…" · "Không mở lại được" · "Thử lại" · "Bỏ" · "Không còn folder" · "Không còn hội thoại"; và "Tên tối đa 60 ký tự" · "Đã đủ 10 phiên".
- Mục 7 Màn hình, Pane Grid: thêm SRS-FR-254. Mục 12: thêm SRS-FR-254 · BR-03 · · Test · Baselined; dòng gộp "SRS-FR-001 đến SRS-FR-253" → "… SRS-FR-254".
- Mục 14: v1.25 · 2026-12-15 · PO · CR-028: ô đã dừng được nhớ qua lần mở app; sửa SRS-FR-030, SRS-FR-084, SRS-FR-085, RULE-01, Giải thích SRS-FR-104, SRS-FR-191, SRS-FR-193, SRS-FR-195, ví dụ SRS-FR-064; thêm SRS-FR-254; theo BRD v8.0.

Backlog (áp sau GATE CR):
- Mục 47 · Sổ phiên, tên phiên, thẻ phiên dừng · update-session-book · bỏ SRS-FR-197, thêm SRS-FR-030, SRS-FR-084, SRS-FR-085, SRS-FR-254; Lý do bỏ "trước đó đo mẫu hộp trust…", thêm CR-028.
- Thêm mục 65 · Tự nhận hộp trust · add-trust-accept · SRS-FR-197 · phụ thuộc 47 · Should; CR-028 tách từ mục 47; đã đo trên Windows (2.1.347), còn đo macOS; trước khi viết spec hỏi PO có tự nhận khi folder có sẵn hook hoặc quyền không · todo.
- Dòng Nguồn: SRS v1.25; "CR-028 tách mục 65 khỏi mục 47".

Việc tiếp theo: /dev-update update-session-book.

## CR-029 — Trạng thái phiên khớp Claude Code 2.1.349: dấu hộp thoại, subagent nền xin phép, Monitor và workflow nền
Ngày: 2026-12-17
Yêu cầu: PO "duyệt" ở GATE 1 của mục 48, cho đề xuất: sửa 4 chỗ trong SRS trước khi viết spec cho update-session-status.
Status: Approved (2026-12-17)
Căn cứ: đo ngày 2026-12-17 trên Windows 11, Claude Code 2.1.349, model giả trên máy (không gửi prompt nào bằng tài khoản thật). Chưa đo: hộp duyệt plan có nội dung, Monitor và workflow nền tự xong, tác vụ nền bị người dùng dừng, macOS.
Ảnh hưởng:
- SRS-FR-201: hộp xin phép, câu hỏi và thoát plan mode của 2.1.349 đều ghi "esc to cancel" chữ thường. Dò đúng chữ "Esc to cancel" đang ghi ở Giải thích thì hook nào cũng bị bỏ, phiên không bao giờ sang `Needs Approval`. Chưa có code; backlog mục 48 `todo`.
- Mục 5 Trạng thái, hàng `Background` và `Needs Approval`: đo được subagent nền xin phép sau khi lượt chính đã xong (hook `Stop`, rồi `PermissionRequest` có `agent_id`, màn hình có hộp thoại). Bảng đang giữ `Background`, trái RULE-04. Chiều ngược lại (subagent xin phép trước, lượt chính xong sau) bảng cũng làm mất `Needs Approval` khi hộp thoại còn mở; suy ra từ bảng, chưa đo.
- SRS-FR-198, mục 2 Thuật ngữ: `Background` chỉ tính shell và subagent, trong khi SRS-FR-189 đếm cả Monitor và workflow. Giữ nguyên thì lượt xong mà chỉ còn Monitor sẽ là `Done` và mất Activity Bar đang có (CR-026).
- A-17: shell và subagent nền tự xong thì Claude Code mở một lượt mới ngay, có hook `UserPromptSubmit` (nội dung `<task-notification>`) rồi `Stop` với `background_tasks` rỗng. Câu "không có hook riêng, số đếm cập nhật ở lượt kế tiếp" làm người đọc tưởng số đếm bị trễ.
- BR-06, BR-11 giữ nguyên nghĩa; BRD không đổi.
- `openspec/specs/status-board`, `openspec/specs/chat-view` (SRS-FR-189, dòng nhắc A-17) và code: làm trong /dev-update update-session-status.
- Ngoài CR này: Approval Strip và Question Card không nhận ra hộp thoại của 2.1.349 (`src/components/claudeScreenText.ts`) là lỗi code so với spec đang có → /dev-bug.
Diff đề xuất:

Phiên bản: SRS v1.25 → v1.26; BRD giữ v8.0.

SRS:
- SRS-FR-201 câu EARS giữ nguyên. Giải thích trước: "…dấu màn hình "Esc to cancel" hoặc "Would you like to proceed?". Hook không được màn hình xác nhận trong 10 giây thì bỏ."
  Sau: "…dấu màn hình "esc to cancel" hoặc "would you like to proceed?", không phân biệt hoa thường (sửa ở CR-029: 2.1.332 viết hoa, 2.1.349 viết thường). Hook của subagent nền cũng tính. Hook không được màn hình xác nhận trong 10 giây thì bỏ."
  - Ví dụ sau: hook PermissionRequest tới, 1 giây sau màn hình có "esc to cancel" → "Cần duyệt".
  - Thêm ví dụ: lượt đã xong, subagent nền xin chạy `curl` và hộp thoại hiện → "Chạy nền" sang "Cần duyệt"; trả lời xong, subagent chạy tiếp → "Chạy nền".
- SRS-FR-198 trước: "While a session is not running a turn and at least one background shell or subagent is still running, the system shall show the session as `Background`."
  Sau: "While a session is not running a turn and at least one background shell, subagent, monitor or workflow is still running, the system shall show the session as `Background`."
  - Thêm Giải thích: "sửa ở CR-029: tính cả Monitor và workflow, khớp SRS-FR-189. Phiên đang chờ duyệt → `Needs Approval` (SRS-FR-201)."
  - Thêm ví dụ: lượt xong, chỉ còn 1 Monitor chạy → "Chạy nền", Activity Bar "1 monitor".
- SRS mục 2 Thuật ngữ, `Background` sau: "Chạy nền: không có lượt đang chạy nhưng còn shell, subagent, Monitor hoặc workflow nền".
- Mục 5, câu Sự kiện: `Approval requested` thêm "kể cả do subagent nền"; `Background ended` sau: "không còn tác vụ nền (shell, subagent, Monitor, workflow)".
- Mục 5, bảng:
  - `Background` × Approval requested: "—" → `Needs Approval`.
  - `Needs Approval` × Approval answered: `Running` → "`Running` nếu lượt còn chạy, không thì `Background`".
  - `Needs Approval` × Turn finished: "`Background` hoặc `Done` như trên" → "giữ `Needs Approval` khi hộp thoại còn trên màn hình, không thì `Background` hoặc `Done` như trên".
- A-17 sau: "Claude Code báo tác vụ nền đang chạy qua hook `Stop` và `SubagentStop` (`background_tasks`; shell là `"shell"`, subagent là `"subagent"`; tên loại của Monitor và workflow đo khi làm). Shell hoặc subagent nền tự xong thì Claude Code mở ngay một lượt mới để nhận kết quả, nên phiên sang `Running` rồi `Done` và số đếm cập nhật ở cuối lượt đó (đo trên 2.1.349, CR-029). Chưa đo: Monitor và workflow tự xong, tác vụ nền bị người dùng dừng · PO".
- Mục 14: v1.26 · 2026-12-17 · PO · CR-029: sửa SRS-FR-198, Giải thích và ví dụ SRS-FR-201, thuật ngữ `Background`, mục 5 Trạng thái, A-17; theo BRD v8.0.

Backlog (áp sau GATE CR):
- Mục 48: cột Lý do "Must; CR-027; → /dev-update" → "Must; CR-027; CR-029 sửa SRS-FR-198, SRS-FR-201, mục 5; → /dev-update". Danh sách SRS-ID không đổi.
- Dòng Nguồn: SRS v1.26 (2026-12-17).

Việc tiếp theo: /dev-update update-session-status.

## CR-030 — Gợi ý lệnh "/" mở ở đầu mọi từ, không chỉ đầu Composer
Ngày: 2026-12-24
Yêu cầu: "SRS-FR-159 ngay — để SRS khớp code đã merge". PO đã chốt ngày 2026-12-24 ở GATE 1 của mục 57 ("giữ đi"): menu "/" mở trên mọi từ giữa câu như code và agent-deck-remote; câu chữ SRS-FR-159 sửa qua /ba-change.
Status: Approved (2026-12-24)
Ảnh hưởng:
- SRS-FR-159: câu EARS ghi "at the start of the Composer", trong khi code (`src/components/suggestions.ts` `trigger`) và agent-deck-remote mở menu trên "/" ở đầu bất kỳ từ nào (sau dấu cách hoặc xuống dòng), vì skill có thể gọi giữa prompt.
- `openspec/specs/composer/spec.md` › Command suggestions (SRS-FR-159): đã ghi "at the start of the Composer or of a word" từ lúc archive update-composer-tools (2026-12-24, mục 57 `archived`). Spec và code đã khớp câu mới, không cần /dev-update.
- BR-12 giữ nguyên nghĩa; BRD giữ v8.0.
- SRS mục 2.x luồng chính Composer ("gõ "/" hoặc "@" để chọn gợi ý"): không đổi.
Diff đề xuất:

Phiên bản: SRS v1.26 → v1.27; BRD giữ v8.0.

SRS:
- SRS-FR-159 trước: "When the user types "/" at the start of the Composer, the system shall suggest up to 8 commands whose name contains the typed text, names starting with it first, each with its description."
  Sau: "When the user types "/" at the start of the Composer or of a word in it, the system shall suggest up to 8 commands whose name contains the typed text, names starting with it first, each with its description."
  - Thêm Giải thích: "sửa ở CR-030: menu mở trên "/" ở đầu prompt hoặc ngay sau dấu cách, xuống dòng, và đóng khi sau lệnh có dấu cách hoặc xuống dòng; skill gọi được giữa prompt như agent-deck-remote."
  - Thêm ví dụ: Composer có "xem lại rồi /rev" → menu hiện "/review" đứng đầu.
  - Thêm ví dụ âm: gõ "a/rev" (dấu "/" giữa một từ) → không có gợi ý.
- Mục 14: v1.27 · 2026-12-24 · PO · CR-030: SRS-FR-159 mở gợi ý lệnh ở đầu mọi từ; theo BRD v8.0.

Backlog (áp sau GATE CR):
- Dòng Nguồn: SRS v1.27 (2026-12-24). Không đổi mục nào; mục 41 và 57 giữ `archived`.

Việc tiếp theo: không cần /dev-update (spec và code đã khớp); chỉ áp SRS và backlog.

## CR-031 — Bỏ hẹn làm tiếp sau hạn mức
Ngày: 2026-12-26
Yêu cầu: "bỏ tính năng lịch hẹn đi". Nói ở GATE 1 của mục 62 add-limit-resume, sau khi xem hai cách làm hẹn làm tiếp.
Status: Approved (2026-12-26)
Ảnh hưởng:
- BRD: BR-19 (dưới BO-06); mục 1 ("hẹn làm tiếp sau hạn mức" trong danh sách tính năng theo remote); mục 5 Trong phạm vi ("hẹn làm tiếp sau giờ reset hạn mức").
- SRS: mục 2.30 (luồng chính), SRS-FR-245 đến SRS-FR-249, bảng thuật ngữ dòng Limit Card, thực thể Scheduled Resume (mục 3), dòng Cửa sổ chính · Pane Grid ở bảng màn hình (Limit Card, SRS-FR-245 đến SRS-FR-249), bảng truy vết 5 dòng.
- Backlog: mục 62 add-limit-resume (`todo`, chưa có change, chưa có code).
- openspec/ và code: không có (grep "(SRS-FR-245)".."(SRS-FR-249)", "Hẹn làm tiếp", "limit-resume": không trúng).
- design/agent-deck/brief.md, design/agent-deck/cr027/design.html: có Limit Card và nhãn "Hẹn làm tiếp", "Huỷ hẹn", "Sẽ làm tiếp lúc …" → /design-ui, không sửa ở CR này.
Diff đề xuất:

Phiên bản: BRD v8.0 → v8.1 (xoá một BR, BO-06 giữ nguyên chữ); SRS v1.27 → v1.28.

BRD:
- BR-19 trước: "Người dùng hẹn một phiên dừng vì hết hạn mức tự làm tiếp sau giờ reset, huỷ được | BO-06 | Should". Sau: "Deleted (CR-031) | BO-06 | Should".
- Mục 1: bỏ ", hẹn làm tiếp sau hạn mức" khỏi danh sách "(sổ phiên, …, usage, hẹn làm tiếp sau hạn mức)".
- Mục 5 Trong phạm vi: "Nhiều profile Claude chuyển tay; usage 5 giờ và tuần; hẹn làm tiếp sau giờ reset hạn mức." → "Nhiều profile Claude chuyển tay; usage 5 giờ và tuần."
- Mục 5 Ngoài phạm vi, thêm: "Hẹn phiên dừng vì hết hạn mức tự làm tiếp sau giờ reset, như agent-deck-remote (CR-031)."
- Mục 14: v8.1 · 2026-12-26 · PO · CR-031: xoá BR-19 (hẹn làm tiếp sau hạn mức); thêm dòng Ngoài phạm vi.

SRS:
- Mục 2.30: heading "## 2.30 Hẹn làm tiếp sau hạn mức — Deleted (CR-031)"; bỏ dòng Luồng chính.
- SRS-FR-245 Limit Card, SRS-FR-246 Scheduled resume, SRS-FR-247 Cancel a scheduled resume, SRS-FR-248 Keep scheduled resumes, SRS-FR-249 Scheduled resume failed: heading thêm " — Deleted (CR-031)", bỏ thân.
- Thuật ngữ: "| Limit Card | Thẻ "Hết hạn mức · đặt lại lúc …" với nút Hẹn làm tiếp |" → "| Limit Card | Deleted (CR-031) |".
- Mục 3 thực thể: "### Scheduled Resume" → "### Scheduled Resume — Deleted (CR-031)", bỏ bảng.
- Bảng màn hình, dòng Cửa sổ chính · Pane Grid: bỏ "Limit Card, " ở cột thành phần và "SRS-FR-245 đến SRS-FR-249, " ở cột SRS-ID.
- Bảng truy vết: SRS-FR-245 đến SRS-FR-249 cột Trạng thái "Baselined" → "Deleted (CR-031)".
- Mục 14: v1.28 · 2026-12-26 · PO · CR-031: xoá SRS-FR-245 đến SRS-FR-249, thuật ngữ Limit Card, thực thể Scheduled Resume; theo BRD v8.1.

Backlog (áp sau GATE CR):
- Mục 62: Lý do "Should; CR-027; → /dev-feature" → "Should; CR-027; CR-031 bỏ hẹn làm tiếp"; Trạng thái "todo" → "Deleted (CR-031)". Không mục nào phụ thuộc mục 62.
- Dòng Nguồn: SRS v1.28 (2026-12-26), thêm "CR-031 xoá mục 62 (SRS v1.28)".

Việc tiếp theo: không cần /dev-update (mục 62 chưa có change, chưa có code); thiết kế cr027 còn Limit Card → /design-ui khi cần dọn.

## CR-032 — Không tự nhận hộp trust khi folder có hook, quyền hoặc MCP
Ngày: 2026-12-26
Yêu cầu: PO "ok đồng ý" ở GATE 1 của mục 65 add-trust-accept, cho đề xuất: folder có hook, quyền hoặc MCP thì không tự nhận hộp trust, để Approval Strip hiện cho người dùng tự bấm; folder khác vẫn tự nhận như SRS-FR-197.
Status: Approved (2026-12-26)
Ảnh hưởng:
- SRS: SRS-FR-197 (câu EARS, Giải thích, Ví dụ âm); bảng truy vết dòng SRS-FR-197 giữ nguyên (BR-04, Baselined). BR-04 và BO không đổi.
- Backlog: mục 65 add-trust-accept (`todo`, chưa có change, chưa có code) — chỉ sửa cột Lý do.
- openspec/ và code: không có (grep "(SRS-FR-197)": không trúng trong openspec/; code chưa tự nhận hộp trust, chỉ hiện Approval Strip).
- Design: không có.
Diff đề xuất:

Phiên bản: SRS v1.28 → v1.29; BRD giữ v8.1.

SRS:
- SRS-FR-197 câu EARS trước: "When Claude Code shows its folder trust prompt within 10 seconds after a session starts, the system shall accept it once."
  Sau: "When Claude Code shows its folder trust prompt within 10 seconds after a session starts and the session's folder declares no hooks, permissions or MCP servers, the system shall accept it once."
- Giải thích, thêm: "Folder khai hook, quyền hoặc MCP khi `.claude/settings.json` hoặc `.claude/settings.local.json` của folder có khoá `hooks` hoặc `permissions`, hoặc `.mcp.json` của folder có ít nhất một server. Không đọc được một trong các file đó thì coi như có khai. Hộp trust là chốt của Claude Code trước khi các lệnh đó được chạy, nên người dùng tự chọn."
- Ví dụ âm, thêm: "folder có `.claude/settings.json` khai `hooks` → không tự trả lời, Approval Strip \"Tin cậy folder này?\" hiện."
- Mục 14: v1.29 · 2026-12-26 · PO · CR-032: SRS-FR-197 không tự nhận hộp trust khi folder khai hook, quyền hoặc MCP; theo BRD v8.1.

Backlog (áp sau GATE CR):
- Mục 65: Lý do "…; trước khi viết spec hỏi PO có tự nhận khi folder có sẵn hook hoặc quyền không" → "…; CR-032 không tự nhận khi folder khai hook, quyền hoặc MCP". Trạng thái giữ `todo`.
- Dòng Nguồn: SRS v1.29 (2026-12-26), thêm "CR-032 sửa SRS-FR-197, không đổi mục (SRS v1.29)".

Việc tiếp theo: /dev-feature mục 65 add-trust-accept (đã chọn cách A ở GATE 1: Rust đọc màn hình ảo của ô, như trust_prompt.rs của remote).
