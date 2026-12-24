# Random Wallpaper

Mỗi lần mở máy là một ảnh nền và một ảnh khoá mới, bốc ngẫu nhiên từ các thư mục ảnh của bạn. Chạy trên Ubuntu 26.04 (GNOME 50) và Windows 11. Viết bằng Rust và Tauri 2, giao diện theo ngôn ngữ thiết kế của UnixTerm.

![Kiểu Glass](docs/glass.png)

## Cài đặt

**Ubuntu**

```bash
sudo apt install "./Random Wallpaper_0.2.0_amd64.deb"
```

Mở **Random Wallpaper**, bấm **Cài tiện ích** ở tab Đang dùng, rồi đăng xuất và đăng nhập lại một lần. GNOME 50 không cho đặt ảnh khoá riêng, nó luôn lấy ảnh nền làm mờ; tiện ích nhỏ đi kèm sửa đúng chỗ đó.

**Windows 11**: chạy file `.exe`. File chưa ký số nên SmartScreen có thể cảnh báo, chọn **More info → Run anyway**. Nếu màn hình khoá vẫn hiện Windows Spotlight, vào **Settings → Personalization → Lock screen** và chọn **Picture**.

## Cách dùng

- Bật/tắt **Tự đổi ảnh mỗi khi mở máy**, chọn đổi ảnh nền, ảnh khoá, hay dùng chung một ảnh.
- **Thêm thư mục** để dùng ảnh của bạn, tính cả thư mục con. Lúc đầu app dùng bộ ảnh có sẵn của hệ điều hành.
- Mỗi ảnh được dùng một lần rồi mới lặp lại.
- **Ảnh miễn phí trên mạng** (tắt sẵn): Bing có ảnh phong cảnh mới mỗi ngày, Wallhaven có hình nền theo chủ đề bạn gõ (tiếng Anh). Ảnh được tải sẵn về máy, mỗi ngày một lần, giữ tối đa 40 ảnh mỗi nguồn. Ảnh thuộc bản quyền của tác giả, chỉ nên dùng làm hình nền cá nhân.
- Bấm vào ảnh trong **Thư viện** để đặt làm ảnh nền, ảnh khoá, hoặc không bao giờ chọn ảnh đó.
- Bảy kiểu giao diện: Classic, Modern, Flat, Claude, Glass, Windows, Ubuntu; mỗi kiểu có sáng và tối.

## Giới hạn

- Định dạng: JPG, PNG; thêm WebP trên Ubuntu, BMP trên Windows. Chưa có ảnh động.
- Đổi ảnh lúc đăng nhập. Máy chỉ ngủ rồi thức dậy thì ảnh giữ nguyên.
- Ubuntu: màn hình nhập mật khẩu ngay sau khi bật máy là của hệ thống (GDM), app không đổi ảnh ở đó.
- Tiện ích màn hình khoá chỉ khai báo cho GNOME 50. Lên bản GNOME mới cần kiểm tra lại `src-tauri/extension/`.

## Dữ liệu lưu ở đâu

| Thứ | Ubuntu | Windows |
| --- | --- | --- |
| Cài đặt, trạng thái | `~/.config/random-wallpaper/` | `%APPDATA%\random-wallpaper\` |
| Ảnh thu nhỏ | `~/.cache/random-wallpaper/` | `%LOCALAPPDATA%\random-wallpaper\` |
| Ảnh tải từ mạng | `~/.local/share/random-wallpaper/` | `%LOCALAPPDATA%\random-wallpaper\` |
| Chạy lúc đăng nhập | `~/.config/autostart/random-wallpaper.desktop` | `HKCU\...\CurrentVersion\Run` |

App chỉ kết nối mạng khi bạn bật Bing hoặc Wallhaven, và chỉ gửi đi chủ đề bạn gõ.

## Phát triển

```bash
npm install
npm run tauri dev
npm run tauri build -- --bundles deb
```

`random-wallpaper --shuffle` đổi ảnh rồi thoát, không mở cửa sổ; đây là lệnh chạy lúc đăng nhập. Gói Windows do `.github/workflows/build.yml` build.
