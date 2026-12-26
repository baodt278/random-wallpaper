# Kiến trúc

Cửa sổ là một trang web viết bằng TypeScript. Việc cần tới máy tính (file, mạng, ảnh nền) nằm ở phần Rust. Hai bên chỉ nói chuyện qua các lệnh trong `src/api.ts`.

Cùng một chương trình chạy theo ba cách: mở cửa sổ, `--shuffle` (hệ điều hành gọi lúc đăng nhập) và `--download` (bộ hẹn giờ gọi mỗi 3 giờ). Hai cách sau làm xong là thoát, không mở cửa sổ.

## Cửa sổ

| File | Việc |
|---|---|
| `src/core.ts` | Phép tính thuần, có test |
| `src/api.ts` | Nơi duy nhất gọi sang Rust |
| `src/store.ts` | Thiết lập, nguồn ảnh và danh sách ảnh; báo cho giao diện vẽ lại, gộp các lần ghi đĩa |
| `src/actions.ts` | Việc người dùng bấm: đổi ảnh, thêm thư mục, bật nguồn, tải ảnh |
| `src/i18n.ts` | Hai ngôn ngữ, đổi được ngay khi đang chạy |
| `src/dom.ts`, `src/ui.ts` | Dựng phần tử, hộp thoại, menu, thông báo |
| `src/appearance.ts`, `src/looks.css` | Bảy kiểu giao diện, sáng và tối |
| `src/window.ts` | Nút cửa sổ và kéo cửa sổ |
| `src/main.ts` | Khung chính, thanh bên, phím tắt, Cài đặt, Trợ giúp |
| `src/home.ts`, `src/library.ts`, `src/sources.ts` | Ba trang: Đang dùng, Thư viện, Nguồn ảnh |
| `src/updates.ts` | Thanh báo bản mới |

## Phần Rust (`src-tauri/src`)

| File | Việc |
|---|---|
| `main.rs` | Các lệnh cho cửa sổ, và hai cách chạy không có cửa sổ |
| `app.rs` | Tên, tên thư mục cấu hình và kho GitHub của ứng dụng |
| `config.rs` | Đọc và ghi an toàn ba file: `config.json` (cửa sổ ghi), `state.json` (phần đổi ảnh ghi), `online.json` (phần tải ảnh ghi) |
| `library.rs`, `shuffle.rs` | Quét thư mục, bốc ảnh, đổi ảnh |
| `online/mod.rs` | Tải ảnh, giữ số ảnh mỗi nguồn theo thiết lập, xoá ảnh đã dùng, khoá để hai tiến trình không tải trùng |
| `online/sources.rs` | Hỏi từng trang xem có ảnh nào |
| `platform/` | Phần riêng của Ubuntu và Windows: đặt ảnh, tự chạy, hẹn giờ. Hai file có cùng bộ hàm |
| `thumbs.rs` | Ảnh thu nhỏ, cửa sổ lấy qua địa chỉ `thumb:` |
| `update.rs` | Tìm, tải, kiểm và cài bản mới |
| `lang.rs` | Ngôn ngữ của thông báo từ phần Rust |

`src-tauri/extension/` là tiện ích GNOME, được nhúng vào chương trình và chép ra máy khi người dùng bấm Cài.

## Quy tắc

1. **Những tên này đang nằm trên máy người dùng, không đổi:** `app::ID`, tên khoá trong `store.ts` và `config.rs`, `id` của các nguồn (cũng là tên thư mục ảnh), tên hai file systemd, tên lịch trong Task Scheduler, tên trong khoá `Run` của Windows, `uuid` của tiện ích.
2. **`src-tauri/extension/` được so từng byte với bản đã cài.** Sửa cả ghi chú trong đó cũng khiến màn hình khoá bị báo "cần cài tiện ích" cho tới khi người dùng cài lại. Chỉ sửa khi tiện ích thật sự cần đổi, và ghi vào `CHANGELOG.md`.
3. **Nội dung hai file systemd trong `platform/linux.rs` cũng được so như vậy**, nhưng ứng dụng tự ghi lại khi mở, người dùng không thấy gì.
4. **Lệnh Rust nào cũng coi dữ liệu nhận vào là của người lạ.** Tên file từ trang web đi qua `title` hoặc `plain`, địa chỉ đi qua `on_host`.
5. **Mở thêm nơi kết nối thì ghi vào `docs/REQUIREMENTS.md`** (C03). `tools/check_app.py` so mã với tài liệu.
6. **Lệnh chạy lâu ghi `#[tauri::command(async)]`**, nếu không cửa sổ sẽ đứng.
7. **Cửa sổ gọi `flush()` trước mỗi lệnh Rust cần đọc thiết lập**, vì Rust đọc từ đĩa.

## Thêm một phần

- **Một nguồn ảnh:** một dòng trong `builtins` ở `src/sources.ts`, một nhánh trong `find` và một hàm đọc câu trả lời ở `online/sources.rs` kèm test, tên miền trong C03.
- **Một thiết lập:** một dòng trong `defaults` ở `src/store.ts`; Rust cũng cần đọc thì thêm vào `Settings` ở `config.rs` với cùng giá trị mặc định.
- **Một lệnh:** hàm trong Rust, tên trong `generate_handler!`, một dòng trong `src/api.ts`.
