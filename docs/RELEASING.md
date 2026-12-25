# Phát hành

Chỉ phát hành khi chủ dự án nói.

1. `python3 tools/set_version.py X.Y.Z`. Viết bản đó lên đầu [CHANGELOG.md](../CHANGELOG.md).
2. `./check.sh` và `./check.sh --audit` chạy qua hết.
3. Đi hết bảng "Thử tận tay" trong [TESTING.md](TESTING.md).
4. Có sửa `src-tauri/extension/` thì ghi rõ trong nhật ký thay đổi: người dùng Ubuntu phải cài lại tiện ích và đăng nhập lại.
5. Gộp nhiều thay đổi nhỏ vào một bản. Bản thứ hai trong cùng một ngày chỉ để sửa lỗi nặng, vì mỗi bản là một lần làm phiền người dùng.
6. Gộp vào `main`, đẩy lên, chờ GitHub báo xanh.
7. Đẩy tag `vX.Y.Z`. GitHub kiểm lại, đóng gói cho cả hai hệ rồi mới tạo bản phát hành, nên không có lúc nào bản phát hành thiếu gói.
8. Tải gói công khai về, cài thử.

## Đừng đổi

- **Đuôi tên file** `_amd64.deb` và `_x64-setup.exe`. Bản đang nằm trên máy người dùng tìm gói mới theo đuôi này trong bản phát hành mới nhất; đổi đi thì họ không bao giờ thấy bản mới nữa.
- **Tên và chủ của kho GitHub.** Bản đã cài chỉ nhận gói từ đúng kho này. Kho phải công khai.
