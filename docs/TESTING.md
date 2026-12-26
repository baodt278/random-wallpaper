# Kiểm thử

## Tự động

`./check.sh` chạy tất cả. GitHub chạy lại mỗi lần đẩy mã lên.

| Test | Yêu cầu |
|---|---|
| `check_docs.py` | tài liệu khớp với nhau và với mã |
| `check_code.py` | R08: tên và ghi chú tiếng Anh, chữ đủ hai ngôn ngữ |
| `check_files.py` | C02: không có khoá, mật khẩu, gói nén hay file quá lớn |
| `check_app.py` | C03, số phiên bản, `csp`, lệnh khớp hai bên |
| `core.test.ts` | R12: lịch tìm bản mới. R05: tên file, kích thước, giờ hiện ra |
| `i18n.test.ts` | R08: chữ trên màn hình đổi theo ngôn ngữ |
| Test trong `config.rs` | C01: file thiết lập hỏng thì giữ lại, thiết lập của bản cũ vẫn đọc được và không làm mất ảnh |
| Test trong `library.rs` | R03, R04: quét thư mục con, dùng hết ảnh rồi mới lặp |
| Test trong `shuffle.rs` | R04, R11: bỏ ảnh hỏng, trộn hai bên ngang nhau. R17: ảnh đã dùng chỉ hiện lại khi không còn ảnh nào khác |
| Test trong `thumbs.rs` | R05: ảnh thu nhỏ đúng cỡ, không đọc file không phải ảnh |
| Test trong `online/sources.rs` | R10, R13, C03, C05: đọc câu trả lời của từng trang, bỏ địa chỉ và tên file lạ |
| Test trong `online/mod.rs` | R15, C05, C06: phần trăm chỉ tăng, giữ ảnh đang dùng, chỉ nhận ảnh vừa màn hình. R16, R17: tải vừa đủ giới hạn, chỉ xoá ảnh do ứng dụng tải |
| Test trong `platform/linux.rs` | R01, R06, R14: file tự chạy, danh sách tiện ích và bộ hẹn giờ viết đúng |
| Test trong `platform/windows.rs` | R01: lệnh tự chạy có đường dẫn Windows nhận. R14: đăng ký rồi gỡ lịch thật trong Task Scheduler. Chỉ chạy trên máy Windows của GitHub |
| Test trong `update.rs` | R12: chỉ nhận bản mới hơn, đúng kho, có mã kiểm |

Test không gọi mạng thật. Một trang ảnh đổi cách trả lời thì chỉ bước T07 mới phát hiện ra.

## Thử tận tay

Trước mỗi bản phát hành, đi hết bảng này trên cả Ubuntu và Windows.

| Mã | Các bước | Kết quả đúng | Yêu cầu |
|---|---|---|---|
| T01 | Bật "Tự đổi ảnh mỗi khi mở máy", đăng xuất rồi đăng nhập lại. Làm lại với từng lựa chọn bên dưới | Ảnh đổi đúng phần được bật; mở cửa sổ thấy giờ đổi mới nhất | R01 |
| T02 | Bấm Đổi ngay, Ảnh nền, Ảnh khoá; nhấn Ctrl+R | Đổi đúng phần đó, xem cả trên màn hình lẫn khi khoá máy | R02 |
| T03 | Thêm thư mục có thư mục con, đổi vài lần, rồi bỏ thư mục | Đếm đủ ảnh; bỏ xong file vẫn còn trên máy | R03, C06 |
| T04 | Trong Thư viện: tìm theo tên, bấm một ảnh để đặt, chọn "Không bao giờ chọn" một ảnh khác | Ảnh được đặt có dấu; ảnh bị bỏ mờ đi và nằm trong mục Không chọn | R05 |
| T05 | Chỉ Ubuntu: cài tiện ích, đăng nhập lại, khoá máy; rồi gỡ | Lời nhắc đổi theo từng bước; màn hình khoá có ảnh riêng; gỡ xong về ảnh nền mờ | R06 |
| T06 | Để danh sách chỉ còn một thư mục trống và không bật nguồn nào, chạy `random-wallpaper --shuffle`, mở cửa sổ | Thấy lời báo lỗi trên tab Đang dùng, ảnh nền giữ nguyên | R07 |
| T07 | Bật từng nguồn có sẵn, gõ chủ đề, đổi "Bốc ảnh từ" | Phần trăm chạy tới 100, có ảnh mới đúng chủ đề, ảnh bốc đúng bên đã chọn | R10, R11, R15 |
| T08 | Thêm một RSS và một link ảnh, tải, rồi xoá nguồn | Có ảnh; xoá xong thư mục của nguồn biến mất, trừ ảnh đang dùng | R13, C06 |
| T09 | Chọn "Mỗi ngày", rồi "Chỉ khi tôi bấm". Xem `systemctl --user list-timers` hoặc Task Scheduler | Lịch xuất hiện rồi biến mất; không có tiến trình nào ở lại | R14, C04 |
| T10 | Mở Cài đặt, đổi ngôn ngữ, xem mọi trang | Chữ đổi hết, không lẫn, không bị cắt | R08 |
| T11 | Chọn từng kiểu ở sáng và tối, bấm Huỷ rồi làm lại và bấm Lưu | Thấy ngay khi chọn; Huỷ thì về như cũ; Lưu thì mở lại vẫn còn | R09 |
| T12 | Cài bản trước, đổi vài thiết lập và tải ít ảnh, bấm Cập nhật khi thanh báo hiện | Lên bản mới, thiết lập và ảnh còn nguyên | R12, C01 |
| T13 | Kéo cửa sổ, nhấp đúp thanh trên, thu nhỏ, đóng | Như mọi ứng dụng khác của hệ điều hành | R09 |
| T14 | Ở tab Nguồn ảnh, chọn mỗi nguồn giữ 10 ảnh rồi bấm Tải ngay | Mỗi nguồn còn nhiều nhất 10 ảnh, ảnh đang dùng vẫn còn; tổng số ảnh và dung lượng đổi theo | R16, C06 |
| T15 | Bật xoá ảnh sau khi dùng, chọn bốc ảnh từ mạng, bấm Đổi ngay hai lần, rồi Tải ngay | Ảnh của lần trước biến mất khỏi Thư viện và ổ đĩa, không bị tải lại; ảnh trong thư mục của mình còn nguyên | R17, C06 |

## Chưa thử được

- Phần riêng cho Windows (`platform/windows.rs`, chạy bộ cài mới) chưa chạy thật. Đợt đưa kho theo khuôn chung chỉ đổi ghi chú và định dạng ở đó. Trên máy viết mã mới kiểm được kiểu dữ liệu và clippy cho Windows; máy Windows của GitHub sẽ chạy test sau khi đẩy lên.
- Bảng "Thử tận tay" chưa đi lại lần nào sau đợt đó: chưa mở cửa sổ, chưa đổi ảnh thật, chưa thử cập nhật từ 0.5.0 lên bản sau.
- Workflow mới trên GitHub chưa chạy lần nào, kể cả phần tạo bản phát hành khi đẩy tag.
