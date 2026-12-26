---
req-doc: brd
slug: agent-deck
scope: product
status: Approved v8.1 (2026-12-26)
---
# BRD — agent-deck

<!-- Write in Vietnamese. No technical solution. Unconfirmed → A-xx, unknown → Q-xx. -->

## 1. Tóm tắt

agent-deck là ứng dụng desktop dùng cá nhân, cài và chạy trên máy (macOS trước, Windows sau).
Nó gom việc làm với Claude Code về một chỗ: các folder hay làm việc, lịch sử phiên của từng folder,
nhiều phiên Claude Code tương tác cùng lúc trong một cửa sổ, và dấu báo trạng thái ở cột trái cho
biết phiên nào đang chạy, phiên nào đang chờ mình duyệt, phiên nào đang lỗi. Mỗi ô hiện việc chính của phiên bằng chữ đỏ, người dùng tự đối chiếu để phiên chỉ làm đúng việc đó. Với phiên người dùng bật theo dõi, ô hiện danh sách các việc lớn phiên đã làm và đang làm, để quay lại phiên dài là nắm ngay tiến độ.
Từ CR-016, chức năng theo agent-deck-remote: cột trái là cây folder với các phiên đang mở lồng bên dưới; mỗi ô chuyển được giữa hội thoại (Chat), terminal phiên (Term), terminal thường (Shell) và kế hoạch (Plan); gửi prompt từ ô nhập riêng, duyệt quyền và trả lời câu hỏi của Claude Code bằng nút; nhãn tiếng Việt. Từ CR-020, hình dáng theo One UI: thẻ nổi bo góc trên nền canvas, hộp thoại giữa màn hình. Từ CR-027, các tính năng đã có làm lại đúng như agent-deck-remote và thêm các tính năng còn thiếu của remote chạy được trên máy local (sổ phiên, trạng thái, Chat theo lượt, duyệt qua hook, lệnh nhanh, profile Claude, usage); bỏ Plan, xem file và tóm tắt phiên.

## 2. Vấn đề và lý do

PO chọn "không sót phiên chờ" làm mục tiêu chính (Q-01), xác nhận vấn đề gốc là phiên chờ duyệt bị bỏ quên.

- Khi chạy nhiều phiên Claude Code ở nhiều folder, mỗi phiên nằm trong một cửa sổ terminal riêng.
- Phiên đang chờ duyệt thì đứng im cho tới khi người dùng tình cờ quay lại cửa sổ đó.
- Lịch sử phiên của từng folder nằm rải rác trên máy, không có chỗ xem lại và mở lại nhanh.
- Một phiên Claude Code dễ bị kéo sang việc thứ hai, thứ ba; ngữ cảnh lẫn lộn và việc chính không xong gọn.
- Phiên chạy dài, quay lại sau vài giờ thì không nhớ phiên đã làm những gì và đang dừng ở đâu; đọc lại log tool thì quá dài.
- Làm việc với phiên chỉ qua terminal: duyệt quyền phải nhớ phím, không đọc lại hội thoại ở dạng dễ đọc, không thấy kế hoạch và file đã đổi; agent-deck-remote đã có cách làm dễ dùng hơn mà người dùng quen hằng ngày.
- Các tính năng làm theo CR-016 vẫn chưa đúng ý như agent-deck-remote mà người dùng quen hằng ngày; nhiều tính năng của remote chạy được trên máy local chưa có (CR-027).

## 3. Stakeholder

| Ai | Vai trò | Cần gì |
| --- | --- | --- |
| Người dùng (PO) | Vừa là chủ sản phẩm, vừa là người dùng duy nhất | Làm song song nhiều phiên Claude Code mà không bỏ sót phiên cần mình |

## 4. Mục tiêu kinh doanh (BO)

| ID | Mục tiêu | Chỉ số | Ngưỡng | Thời hạn |
| --- | --- | --- | --- | --- |
| BO-01 | Không bỏ sót phiên Claude Code đang chờ duyệt hoặc đang lỗi | Thời gian từ lúc một phiên mở trong agent-deck bắt đầu chờ duyệt hoặc gặp lỗi đến lúc phiên đó hiện dấu báo trạng thái trong app (dòng phiên, dòng folder, hoặc badge của ô phóng to) | ≤ 3 giây | Đạt trong 2 tuần dùng thử ngay sau khi có MVP |
| BO-02 | Quay lại làm tiếp một phiên cũ thật nhanh | Số thao tác từ lúc mở app đến lúc gõ tiếp được vào một phiên cũ bất kỳ | ≤ 3 thao tác | Đạt trong 2 tuần dùng thử ngay sau khi có MVP |
| BO-03 | Deleted (CR-015) | Deleted (CR-015) | Deleted (CR-015) | Deleted (CR-015) |
| BO-04 | Deleted (CR-015) | Deleted (CR-015) | Deleted (CR-015) | Deleted (CR-015) |
| BO-05 | Làm việc với phiên mà không phải gõ trong terminal | Số việc trong BR-11, BR-12, BR-13 và BR-16 làm được mà không mở tab Term, kiểm trên cả macOS và Windows | 4/4 việc | Đạt trong 2 tuần dùng thử sau khi xong các mục backlog của CR-016 |
| BO-06 | Dùng agent-deck local như agent-deck-remote | Số mục backlog của CR-027 dùng được trên cả macOS và Windows mà không có lỗi chặn việc | 100% số mục | 2 tuần dùng thử sau khi xong các mục backlog của CR-027 |

## 5. Phạm vi

### Trong phạm vi

- Quản lý danh sách folder hay làm việc với AI agent.
- Xem và mở lại phiên Claude Code đã có trên máy, theo từng folder; để dành phiên đang dở vào danh sách riêng để mở lại sau.
- Chạy nhiều phiên Claude Code tương tác cùng lúc, chia ô trong một cửa sổ bằng kéo thả, tự mở lại các ô khi mở lại app.
- Theo dõi trạng thái từng phiên: đang chạy, cần duyệt, lỗi.
- Xoá một hoặc nhiều phiên cũ vào Thùng rác.
- Một terminal thường (không chạy Claude Code) dưới mỗi phiên, ẩn đi được mà vẫn chạy.
- Phóng to, thu nhỏ cỡ chữ của cả cửa sổ bằng phím tắt.
- Ẩn/hiện cột trái bằng nút hoặc phím tắt; viền nổi bật cho ô đang focus.
- Hiện việc chính của mỗi phiên trên ô, sửa trực tiếp được.
- Theo dõi tiến độ từng phiên bằng danh sách việc lớn đã làm và đang làm, bật hay tắt theo phiên.
- Xem phiên dạng hội thoại; gửi prompt từ ô nhập riêng có gợi ý lệnh, gợi ý file và đính kèm file; duyệt quyền và trả lời câu hỏi bằng nút; trang Cài đặt; lệnh nhanh, nháp prompt, nút bước tiếp theo.
- Sổ phiên có tên phiên, thẻ phiên bị ngắt để mở lại.
- Một terminal ở thư mục nhà, mở ở panel đáy cửa sổ.
- Nhiều profile Claude chuyển tay; usage 5 giờ và tuần.
- Thẻ máy đang chạy (CPU, RAM, ổ đĩa, nhiệt độ).

### Ngoài phạm vi

- AI agent khác ngoài Claude Code (opencode, Codex CLI, Gemini CLI) — để sau bản đầu.
- Bộ cài đặt, ký số, tự cập nhật, phát hành cho người khác dùng.
- Linux.
- Theo dõi trạng thái phiên Claude Code mở ngoài agent-deck (Terminal, VS Code…). Các phiên này vẫn hiện trong lịch sử (BR-02) nhưng không có trạng thái.
- Nhắc hay ràng buộc Claude Code theo việc chính; phân loại prompt bằng dịch vụ AI riêng; chặn cứng prompt lạc đề; nút kết thúc việc để sang phiên mới.
- Các tính năng của agent-deck-remote cần một máy chủ luôn bật hoặc mở app ra mạng: xem trình duyệt từ xa, chiếu màn hình điện thoại, thông báo đẩy, đăng nhập và quản lý thiết bị, cài như web app.
- Kế hoạch (Plan), xem file và nội dung file, xem thay đổi code, giao việc theo worktree, phiên chỉ hỏi, kế hoạch làm chung, tóm tắt phiên của agent-deck-remote (CR-027).
- Hẹn phiên dừng vì hết hạn mức tự làm tiếp sau giờ reset, như agent-deck-remote (CR-031).

## 6. Yêu cầu nghiệp vụ (BR)

| ID | Yêu cầu | BO | MoSCoW |
| --- | --- | --- | --- |
| BR-01 | Người dùng thêm, bỏ, chọn và tạo mới folder làm việc; danh sách được giữ lại giữa các lần mở app | BO-02 | Must |
| BR-02 | Người dùng xem danh sách phiên Claude Code đã có trên máy của folder đang chọn, mỗi phiên có tiêu đề và thời điểm hoạt động gần nhất | BO-02 | Must |
| BR-03 | Người dùng mở lại một phiên cũ để làm tiếp; các phiên đang mở trong ô lúc thoát app tự mở lại đúng chỗ khi mở app; người dùng để dành một phiên đang dở (đóng ô của nó) vào một danh sách riêng và mở lại từ danh sách đó; phiên bị ngắt hiện thẻ để mở lại hoặc bỏ | BO-02 | Must |
| BR-04 | Người dùng bắt đầu một phiên Claude Code mới, có tên do mình đặt, trong folder đang chọn | BO-02 | Must |
| BR-05 | Người dùng làm việc với nhiều phiên cùng lúc trong một cửa sổ, kéo thả ô để đặt nó sang trái, phải, trên hoặc dưới một ô khác, ô tự đóng khi phiên thoát bình thường, phóng to một ô ra cả cửa sổ, chuyển mỗi ô giữa hội thoại, terminal phiên và terminal thường, các phần không đang xem vẫn chạy, phóng to hoặc thu nhỏ cỡ chữ của cả cửa sổ bằng phím tắt, thấy rõ ô đang focus, ẩn cột trái để nhường chỗ cho các ô, thao tác đầy đủ như trong terminal thường; mở một terminal ở thư mục nhà ở đáy cửa sổ | BO-01 | Must |
| BR-06 | Người dùng thấy ngay trên cây folder phiên nào đang chạy, chạy nền, cần duyệt, lỗi, xong lượt, sẵn sàng, bị ngắt hay đã kết thúc, cùng số phiên của từng trạng thái cần chú ý | BO-01 | Must |
| BR-07 | Từ dấu báo trạng thái, người dùng chuyển thẳng tới ô của phiên đó | BO-01 | Should |
| BR-08 | Người dùng xoá một hoặc nhiều phiên cũ của folder cùng lúc, hoặc xoá phiên ngay lúc đóng ô của nó, bằng cách chuyển chúng vào Thùng rác | BO-02 | Should |
| BR-09 | Deleted (CR-015) | BO-03 | Should |
| BR-10 | Deleted (CR-015) | BO-04 | Should |
| BR-11 | Người dùng xem phiên dạng hội thoại gồm prompt, trả lời, việc Claude Code làm bằng công cụ và kết quả, cùng công cụ đang chạy và phần context đã dùng, các bước của một lượt gộp gọn và ảnh trong kết quả công cụ | BO-05 | Must |
| BR-12 | Người dùng gửi prompt từ ô nhập riêng của ô, có gợi ý lệnh khi gõ "/", gợi ý file khi gõ "@", đính kèm file bằng dán hoặc kéo thả; prompt không bao giờ được gửi khi Claude Code đang không chờ prompt, trừ /btw và /usage — hai lệnh Claude Code nhận cả khi đang chạy lượt; nháp chưa gửi được giữ lại; chèn lệnh nhanh và bước tiếp theo Claude Code đề xuất mà không tự gửi | BO-05 | Must |
| BR-13 | Người dùng duyệt hoặc từ chối đúng yêu cầu quyền đang hiện, trả lời một hay nhiều câu hỏi chọn phương án và duyệt kế hoạch của Claude Code bằng nút, sau khi thấy rõ công cụ và lệnh đang xin | BO-05 | Must |
| BR-14 | Deleted (CR-027) | BO-05 | Should |
| BR-15 | Deleted (CR-027) | BO-05 | Could |
| BR-16 | Người dùng chọn chế độ quyền mặc định và bật/tắt Code Mode cho phiên, xem phiên bản Claude Code đang dùng (app chạy bản đã kiểm, không tự cập nhật), sửa lệnh nhanh, dọn bộ nhớ tạm của app và của Claude Code | BO-05 | Should |
| BR-17 | Người dùng thêm nhiều profile Claude và chọn profile dùng cho phiên mới; app không đọc hay lưu thông tin đăng nhập | BO-06 | Should |
| BR-18 | Người dùng xem phần đã dùng của hạn mức 5 giờ và theo tuần của profile đang dùng, được báo khi chạm 80% | BO-06 | Should |
| BR-19 | Deleted (CR-031) | BO-06 | Should |
| BR-20 | Người dùng xem tải CPU, RAM, ổ đĩa và nhiệt độ của máy đang chạy app | BO-06 | Could |

## 7. Quy trình và luật nghiệp vụ

Quy trình chính:

1. Người dùng chọn một folder trong danh sách.
2. App hiện các phiên đã có của folder đó.
3. Người dùng mở lại một phiên cũ, hoặc bắt đầu phiên mới; phiên mở ra trong một ô, ở chế độ hội thoại.
4. Người dùng mở thêm ô, ở cùng folder hoặc folder khác.
5. Khi một phiên cần duyệt hoặc gặp lỗi, dòng của nó trong danh sách phiên đang mở và dòng folder của nó ở cột trái đổi màu và hiện badge.
6. Người dùng bấm vào dòng đó để tới đúng ô, duyệt bằng nút hoặc trả lời trong ô.

Luật nghiệp vụ:

- Một phiên ở đúng một trạng thái tại một thời điểm: đang chạy, chạy nền, cần duyệt, lỗi, xong lượt, sẵn sàng, bị ngắt, hoặc đã kết thúc.
- Một yêu cầu quyền chỉ được trả lời cho đúng yêu cầu đang hiện; câu trả lời đi qua kết nối của chính phiên đó.
- Phiên thuộc về folder mà nó được bắt đầu trong đó.
- Prompt từ ô nhập chỉ được gửi khi chắc chắn Claude Code đang chờ prompt; không chắc thì ô nhập khoá, người dùng gõ trong terminal phiên.

## 8. Ràng buộc

- Dùng cá nhân, một người dùng.
- App cài và chạy trên máy như ứng dụng desktop, không phải trang web.
- Bản đầu dùng hằng ngày trên macOS; phải build ra được bản chạy trên Windows.
- Không sửa dữ liệu phiên của Claude Code trên máy; chỉ được chuyển cả một phiên vào Thùng rác khi người dùng chọn xoá phiên đó (BR-08).
- Không thay đổi cấu hình Claude Code dùng chung toàn máy của người dùng.
- File đính kèm prompt do app giữ trong thư mục dữ liệu của app, ngoài mọi repo, tự xoá sau 7 ngày. Dọn bộ nhớ chỉ xoá các nhóm người dùng chọn sau khi xem dung lượng; trên Windows không có nhóm Thùng rác.
- App không đọc, lưu hay gửi token đăng nhập Claude.

## 9. Giả định (A)

| ID | Giả định | Ai cần xác nhận |
| --- | --- | --- |
| A-01 | Máy đã cài sẵn Claude Code và đã đăng nhập | PO |
| A-02 | Giao diện tiếng Việt như agent-deck-remote | PO |
| A-03 | Ô mở ở chế độ hội thoại | PO |

## 10. Rủi ro

| Rủi ro | Ảnh hưởng | Cách giảm |
| --- | --- | --- |
| Claude Code đổi cách lưu phiên giữa các phiên bản (nhà phát triển ghi rõ là định dạng nội bộ) | Danh sách phiên hiển thị sai hoặc trống | Kiểm lại mỗi khi Claude Code lên phiên bản; báo rõ khi không đọc được thay vì im lặng |
| Hành vi trên Windows khác macOS | Bản Windows chạy lỗi dù macOS ổn | Chạy thử trên Windows ngay từ mốc đầu, không để cuối |
| Đã có sản phẩm làm gần giống (Nimbalyst, Superset, cmux) | Công sức bỏ ra không cần thiết | Dùng thử Nimbalyst trước khi bắt đầu xây |
| Claude Code đổi giao diện màn hình giữa các phiên bản | Ô nhập không nhận ra lúc Claude Code chờ prompt | Khoá ô nhập khi không khớp mẫu, người dùng gõ ở Term; kiểm lại mẫu mỗi khi Claude Code lên phiên bản |
| App đọc câu trả lời của hook để duyệt quyền (CR-027) | Tiến trình khác chiếm cổng hook khi app tắt có thể cho phép công cụ | Hook chỉ nhận câu trả lời kèm token của đúng ô; app tắt thì hook hết hạn và Claude Code hỏi lại ở terminal |
| Chép code từ agent-deck-remote mang theo lỗi chưa sửa | Tính năng không dùng được (trái BO-06) | Chép bản mới nhất kèm mọi fix đã merge; đo lại mẫu màn hình trên ConPTY Windows và macOS trước mỗi mục đọc màn hình |

## 11. Chỉ số thành công

- BO-01: trong 2 tuần dùng thử sau khi có MVP, mọi phiên mở trong agent-deck mà chờ duyệt hoặc lỗi hiện dấu báo trạng thái trong ≤ 3 giây. PO tự kiểm trong lúc dùng; app không ghi độ trễ (CR-015).
- BO-02: trong 2 tuần dùng thử sau khi có MVP, mở lại bất kỳ phiên cũ nào trong ≤ 3 thao tác (chọn folder, chọn phiên, mở).
- BO-03: Deleted (CR-015)
- BO-04: Deleted (CR-015)
- BO-05: trong 2 tuần dùng thử sau khi xong CR-016, PO làm đủ 4 việc của BR-11, BR-12, BR-13, BR-16 mà không mở tab Term, trên cả macOS và Windows; baseline 0/4 (sửa ở CR-027).
- BO-06: trong 2 tuần dùng thử sau khi xong các mục backlog của CR-027, mọi mục đó dùng được trên cả macOS và Windows mà không có lỗi chặn việc; PO tự kiểm khi dùng; baseline 0 mục.

## 12. Câu hỏi mở (Q)

| ID | Câu hỏi | Người trả lời | Trạng thái | Chặn gate |
| --- | --- | --- | --- | --- |
| Q-01 | Vấn đề gốc là gì, và mục tiêu đo bằng chỉ số nào, ngưỡng bao nhiêu, đến khi nào? | PO | Đã trả lời 2026-10-15 | Có |

## 13. Log phỏng vấn

| Ngày | Q | A |
| --- | --- | --- |
| 2026-10-15 | Bản đầu coi là xong khi nào? | MVP dùng cá nhân: chạy trên máy PO (macOS trước), đủ 4 chức năng ở mức cơ bản, chưa cần bộ cài hay ký số |
| 2026-10-15 | Bản đầu hỗ trợ agent nào? | Chỉ Claude Code |
| 2026-10-15 | Đặt tài liệu ở đâu? | `product/agent-deck/` |
| 2026-10-15 | Q-01: BO-01 đo bằng gì? | Không sót phiên chờ: phiên chờ duyệt hoặc lỗi hiện trên bảng ≤ 3 giây, đạt trong 2 tuần dùng thử sau MVP |
| 2026-10-15 | Có thêm BO cho folder, lịch sử phiên, chia ô không? | Có, BO-02: mở lại phiên cũ ≤ 3 thao tác, đạt trong 2 tuần dùng thử sau MVP |
| 2026-10-15 | Phiên mở ngoài app có hiện trạng thái không? | Không. BO-01 chỉ tính phiên mở trong agent-deck; phiên ngoài chỉ hiện trong lịch sử; không sửa cấu hình Claude Code toàn máy |
| 2026-10-17 | CR-001: xoá phiên nghĩa là gì? | Chuyển phiên vào Thùng rác, từng phiên một, có xác nhận; phiên đang mở thì đóng ô rồi xoá |
| 2026-10-17 | CR-001: bảng trạng thái chiếm chỗ | Gộp vào cột trái: dòng phiên và dòng folder đổi màu nền + badge; ô phóng to có badge đếm phiên khác cần duyệt/lỗi |
| 2026-10-17 | CR-003: terminal phụ chạy ngầm có trái với "không để phiên chạy ngầm không ai thấy" không? | Không, nếu gắn với ô: ẩn thì nút Shell có chấm báo đang chạy; đóng ô thì kết thúc shell, hỏi xác nhận nếu shell đang chạy lệnh |
| 2026-10-18 | CR-004: nhấp đúp, cỡ chữ, xoá nhiều phiên làm thế nào? | Nhấp đúp tiêu đề ô để phóng to / thu về; Cmd (macOS) / Ctrl (Windows) + − 0 đổi cỡ chữ cả cửa sổ, bước 10%, 50–200%, nhớ giữa các lần mở app; tick nhiều dòng history rồi xoá cùng lúc với một hộp xác nhận |
| 2026-10-19 | CR-005: mở lại ô, kéo thả ô, `/exit` làm thế nào? | Mở lại app thì resume đúng các phiên đang có ô lúc thoát, đúng vị trí và tỉ lệ, không phóng to, không Pane Shell; kéo tiêu đề ô lên ô khác, thả vào 1 trong 4 vùng trái/phải/trên/dưới, bỏ nút Split; thoát bình thường thì ô đóng, thoát bất thường thì giữ "Session ended" |
| 2026-10-20 | CR-006: thấy ô đang focus và ẩn cột trái thế nào? | Ô đang focus có vòng iris 2px bên ngoài viền, viền trạng thái giữ bên trong; nút ẩn/hiện cột trái ở giữa theo chiều dọc, phím tắt Cmd+B (macOS) / Ctrl+B (Windows), không dùng Ctrl+H vì trùng ^H của terminal; mở app thì cột trái luôn hiện |
| 2026-10-21 | CR-007: giữ mỗi phiên trong một việc thế nào? | Prompt đầu là việc chính, hiện ở dòng riêng dưới tiêu đề ô, sửa bằng nút bút chì; mỗi prompt app nhắc Claude Code việc chính và luật ranh giới; lạc đề thì Claude Code không làm, đề nghị mở phiên mới, trừ khi bảo cứ làm; không chặn cứng, không gọi API riêng |
| 2026-10-21 | CR-007: BO-03 đo bằng gì? | ≥ 9/10 prompt lạc đề được nhắc ngay, ≤ 1/10 prompt trong phạm vi bị nhắc nhầm, kiểm bằng bộ prompt mẫu, trong 2 tuần dùng thử sau khi có tính năng |
| 2026-10-22 | CR-010: việc chính hiện và giữ phiên trong một việc thế nào? | Bỏ nhắc lạc đề, app không ràng buộc Claude Code; việc chính là ô chữ đỏ dưới tiêu đề ô, tối đa 3 dòng rồi cuộn, trống tới prompt đầu, sửa trực tiếp; PO tự đối chiếu |
| 2026-10-22 | CR-010: BO-03 đo bằng gì khi bỏ nhắc? | Đổi BO-03 thành luôn thấy việc chính của mỗi phiên đang mở, số thao tác để thấy = 0 |
| 2026-10-22 | CR-011: để dành phiên đang dở thế nào? | Nút Stash trên tiêu đề ô, bên trái nút phóng to; bấm thì đóng ô, phiên vào Stashed Sessions ở cột trái; ô bận thì hỏi; bấm dòng để mở lại và dòng rời stash; × để gỡ; giữ giữa các lần mở app |
| 2026-10-25 | CR-012: theo dõi tiến độ phiên thế nào? | Hỏi bật khi mở phiên mới, nút trên tiêu đề ô để bật lại giữa chừng; dải Tiến độ chỉ đọc dưới Target Box, ✓ xanh xong, ● vàng đang làm, thu gọn được; việc lặt vặt gộp vào việc đang làm; Claude Haiku tóm tắt qua login Claude Code sau mỗi lượt; không đụng phiên chính |
| 2026-10-25 | CR-012: BO-04 đo bằng gì? | PO kiểm 10 phiên đã bật theo dõi, ≥ 8 phiên có danh sách không thiếu việc lớn và không tách thừa, trong 2 tuần dùng thử sau khi có tính năng |
| 2026-11-20 | CR-013: phần tóm tắt trạng thái ở đầu cửa sổ dùng chữ gì? | "N need you" khi có phiên cần duyệt hoặc lỗi; "All clear" khi không phiên nào cần mình; "Agent Deck" + "No sessions running" khi chưa mở phiên nào; khung lịch sử rỗng giữ "No sessions yet" |
| 2026-11-22 | CR-014: bỏ phần tóm tắt ở đầu cửa sổ thì đo BO-01 ở đâu? | Bỏ cả phần tóm tắt và nút Status Latency; vẫn ghi độ trễ, PO đọc thẳng file bản ghi |
| 2026-11-23 | CR-015: bỏ ghi độ trễ thì đo BO-01 bằng gì? | Giữ BO-01 và ngưỡng 3 giây, PO tự kiểm khi dùng; Target Box và Progress Tracking bỏ hẳn cùng BO-03, BO-04 |
| 2026-11-24 | CR-016: làm lại giao diện theo gì, tính năng nào thêm, đo bằng gì? | Theo agent-deck-remote; giữ chia nhiều ô; thêm các tính năng của remote chạy được trên máy local, bỏ các tính năng cần máy .26; ô nhập khoá khi màn hình không khớp mẫu; nghiệm thu trên Mac và Windows; thêm BO-05 |
| 2026-12-10 | CR-027: làm lại theo gì, bỏ gì, đo bằng gì? | Theo agent-deck-remote bản mới nhất, thay cả tính năng đã có; bỏ plan, browser, mobile, file và git (gồm giao việc, phiên chỉ hỏi), tóm tắt phiên; giữ chia ô, Để dành và các phần chỉ local có; đóng ô vẫn kết thúc phiên; thêm BO-06 |

## 14. Duyệt

| Version | Ngày | Người duyệt | Ghi chú |
| --- | --- | --- | --- |
| v1.0 | 2026-10-15 | PO | Duyệt, chuyển sang viết SRS |
| v2.0 | 2026-10-17 | PO | CR-001: chỉ số BO-01 đổi sang dấu báo trạng thái; BR-05, BR-06, BR-07 sửa; thêm BR-08; nới ràng buộc chỉ-đọc cho xoá vào Thùng rác |
| v2.1 | 2026-10-17 | PO | CR-002: BR-06 "danh sách phiên" → "danh sách phiên đang mở" (Active Sessions); lịch sử phiên sang khung riêng |
| v2.2 | 2026-10-17 | PO | CR-003: BR-05 thêm terminal thường dưới phiên trong cùng ô, ẩn đi mà vẫn chạy |
| v2.3 | 2026-10-18 | PO | CR-004: BR-05 thêm phóng/thu cỡ chữ cả cửa sổ; BR-08 xoá một hoặc nhiều phiên cùng lúc |
| v2.4 | 2026-10-19 | PO | CR-005: BR-03 tự mở lại các ô khi mở app; BR-05 kéo thả ô thay nút chia, ô tự đóng khi phiên thoát bình thường |
| v2.5 | 2026-10-20 | PO | CR-006: BR-05 thêm thấy rõ ô đang focus, ẩn cột trái để nhường chỗ cho các ô |
| v3.0 | 2026-10-21 | PO | CR-007: thêm BO-03 (mỗi phiên chỉ làm một việc) và BR-09 (ghim việc chính, Claude Code nhắc khi lạc đề) |
| v3.1 | 2026-10-21 | PO | CR-009: BR-08 thêm xoá phiên ngay lúc đóng ô |
| v4.0 | 2026-10-22 | PO | CR-010: BO-03 đổi thành luôn thấy việc chính của mỗi phiên; BR-09 bỏ Claude Code nhắc khi lạc đề |
| v4.1 | 2026-10-22 | PO | CR-011: BR-03 thêm để dành phiên đang dở vào danh sách riêng và mở lại từ đó |
| v5.0 | 2026-10-25 | PO | CR-012: thêm BO-04 (nắm lại tiến độ phiên dài) và BR-10 (theo dõi tiến độ theo phiên); ràng buộc tóm tắt qua login Claude Code |
| v5.1 | 2026-11-20 | PO | CR-013: BR-06 thêm phần tóm tắt trạng thái ở đầu cửa sổ |
| v5.2 | 2026-11-22 | PO | CR-014: BR-06 bỏ phần tóm tắt trạng thái ở đầu cửa sổ; BO-01 đọc số từ file bản ghi độ trễ |
| v6.0 | 2026-11-23 | PO | CR-015: xoá BO-03, BO-04, BR-09, BR-10; BO-01 PO tự kiểm, app không ghi độ trễ; bỏ ràng buộc tóm tắt qua login Claude Code |
| v7.0 | 2026-11-24 | PO | CR-016: thêm BO-05 và BR-11 đến BR-16; BR-05 terminal thường thành một chế độ của ô; giao diện theo agent-deck-remote, tiếng Việt |
| v7.1 | 2026-11-27 | PO | CR-020: hình dáng giao diện theo One UI, chức năng giữ theo agent-deck-remote |
| v7.2 | 2026-11-30 | PO | CR-024: BR-16 thêm bật/tắt Code Mode và cập nhật Claude Code bằng nút |
| v7.3 | 2026-11-30 | PO | CR-025: BR-12 cho gửi /btw và /usage khi Claude Code đang chạy lượt |
| v8.0 | 2026-12-10 | PO | CR-027: BO-05 còn 4 việc; thêm BO-06, BR-17 đến BR-20; xoá BR-14, BR-15; sửa BR-01, BR-03, BR-04, BR-05, BR-06, BR-11, BR-12, BR-13, BR-16; bỏ dòng "ghim Claude Code" khỏi Ngoài phạm vi |
| v8.1 | 2026-12-26 | PO | CR-031: xoá BR-19 (hẹn làm tiếp sau hạn mức); thêm dòng Ngoài phạm vi |
