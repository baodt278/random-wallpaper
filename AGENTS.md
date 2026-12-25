# Random Wallpaper

Ứng dụng máy tính cho Ubuntu và Windows 11, đổi ảnh nền và ảnh khoá mỗi lần đăng nhập: Tauri 2, Rust và TypeScript không khung. Hướng dẫn cho AI làm việc trong kho này; chỉ ghi điều máy không tự kiểm được, giữ dưới 60 dòng.

## Lệnh

- Mọi kiểm tra: `./check.sh`. GitHub chạy đúng lệnh này. Tìm lỗ hổng thư viện: `./check.sh --audit`
- Chạy thử: `npm run tauri dev`. Đóng gói: `npm run tauri build -- --bundles deb`
- Đổi ảnh rồi thoát: `random-wallpaper --shuffle`. Tải ảnh nếu tới lượt rồi thoát: `random-wallpaper --download`
- Đổi số phiên bản: `python3 tools/set_version.py 0.6.0`

## Đọc trước khi làm

- `docs/REQUIREMENTS.md`: ứng dụng phải làm được gì
- `docs/ARCHITECTURE.md`: mã nào nằm ở đâu
- `docs/CODE_STYLE.md`: đặt tên, ghi chú, chữ hai ngôn ngữ
- `docs/DESIGN.md`: nguyên tắc giao diện và các mảnh có sẵn
- `docs/LESSONS.md`: lỗi đã gặp, đừng lặp lại

## Cách làm

1. Yêu cầu mới: thêm dòng `R…` trước, rồi mới viết mã. Chỗ nào người dùng chưa nói mà có nhiều cách hiểu thì hỏi.
2. Mỗi thay đổi một nhánh tách từ `main`. Phép tính đặt ở `src/core.ts` hoặc hàm Rust thuần, có test.
3. Chữ cho người dùng luôn viết cả hai: `tr("English", "Tiếng Việt")`. Chữ dựng một lần rồi nằm mãi thì dùng `live`.
4. Phần tử dựng bằng `h()`. Không ghép HTML từ chuỗi.
5. Dữ liệu từ trang web là của người lạ: không để nó chọn nơi ghi file, và chỉ tải từ đúng máy chủ của nguồn đó.
6. Đừng sửa `src-tauri/extension/` cho đẹp: đổi một chữ là mọi người dùng Ubuntu bị báo phải cài lại tiện ích.
7. Sửa lỗi: tìm ra nguyên nhân, viết test đỏ làm lỗi hiện lại, rồi mới sửa.
8. Kiểm tra báo lỗi thì sửa mã, không tắt kiểm tra, không nới `csp` cho qua.
9. Đổi giao diện thì xem tận mắt ở một kiểu sáng và một kiểu tối, cả hai thứ tiếng.
10. Báo xong thì nói kết quả thật, kể cả phần chưa thử (thường là Windows). Cập nhật `CHANGELOG.md`, `docs/TESTING.md` cùng lúc với mã.

Chạy thử trên máy đang dùng sẽ đổi ảnh nền, ảnh khoá và mục tự chạy thật của máy đó. Nói trước với chủ máy.

## Phải hỏi trước

Phát hành, đẩy lên nơi công khai, xoá thứ mình không tạo ra, thêm quyền trong `src-tauri/capabilities/`, thêm nguồn ảnh hay nơi kết nối mới, bỏ một yêu cầu.

## Nói chuyện với người dùng

Ngắn, từ thường ngày, kết quả trước. Tên file và thuật ngữ chỉ nói khi cần.
