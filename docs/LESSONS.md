# Bài học

Lỗi nào mất công tìm thì ghi một dòng. Lặp lại lần hai thì viết thành kiểm tra tự động rồi ghi ở cột cuối.

| Chuyện gì xảy ra | Vì sao | Lần sau | Máy kiểm bằng |
|---|---|---|---|
| Nâng cấp lúc ứng dụng đang mở thì mục tự chạy bị ghi sai đường dẫn | Linux báo file đang chạy là "… (deleted)" | Lấy đường dẫn bằng `tauri::utils::platform::current_exe`, nó nhớ từ lúc khởi động | |
| Windows bỏ qua mục tự chạy, không báo lỗi | `current_exe` của Tauri trả đường dẫn dạng `\\?\C:\…`, hàm đọc lệnh của Windows từ chối dạng này | Đưa qua `dunce::simplified` trước khi giao đường dẫn cho Windows. Xem mục có chạy không trong nhật ký Shell-Core/Operational, sự kiện 9707 | test trong `platform/windows.rs` |
| GNOME 50 không hiện ảnh khoá đã đặt | Nó luôn lấy ảnh nền làm mờ, bỏ qua `org.gnome.desktop.screensaver` | Cần tiện ích đi kèm. Lên bản GNOME mới thì thử lại tiện ích | |
| `gnome-extensions enable` từ chối tiện ích vừa chép vào | GNOME chỉ quét tiện ích lúc đăng nhập | Ghi thẳng vào danh sách bằng gsettings rồi nhắc đăng nhập lại | |
| Đặt ảnh nền rồi mà màn hình vẫn một màu | `picture-options` đang là "none" | Đổi nó sang "zoom" khi đặt ảnh | |
| Lần tải mỗi ngày trôi muộn dần | Hẹn giờ mỗi 3 giờ mà đòi đủ 24 giờ | Coi 20 giờ là tới lượt | |
| Tải ảnh lúc đăng nhập hay lỗi mạng | Mạng chưa kịp sẵn sàng | Chờ rồi thử lại vài lần, chỉ với nguồn bị lỗi | |
| Unsplash có lần chỉ được một hai ảnh | Trang kết quả nhỏ, ít ảnh đủ lớn | Lấy trang 100 ảnh, chỉ trong 10 trang đầu | |
| 60 ảnh trên máy lấn át 3 ảnh từ mạng | Bốc đều trên mọi ảnh | Chọn bên trước, rồi mới chọn ảnh | test trong `shuffle.rs` |
| Lịch trên Windows không chạy khi dùng pin | `schtasks` không tắt được luật đó bằng dòng lệnh | Tạo lịch bằng XML, mã UTF-16 có dấu thứ tự byte, đóng file trước khi gọi | test trong `platform/windows.rs` |
| Nhấp đúp thanh trên không phóng to trên Linux | `data-tauri-drag-region` giao chuột cho hệ thống từ lần nhấn đầu | Chỉ bắt đầu kéo khi chuột đã nhích đi, xem `src/window.ts` | |
| Chữ đậm lên khi danh sách dài ra | WebKit khử răng cưa khác ở vùng có thanh cuộn | Ép một kiểu cho cả ứng dụng ở đầu `src/style.css` | |
| `apt` không đọc được gói vừa tải để cập nhật | Nó đọc bằng tài khoản `_apt` | Mở quyền đọc cho thư mục tạm và file | |
| Suýt bắt mọi người dùng Ubuntu cài lại tiện ích chỉ vì dịch ghi chú | Ứng dụng so tiện ích đã cài với bản nhúng từng byte | Để dành tới lần tiện ích thật sự cần đổi | |
