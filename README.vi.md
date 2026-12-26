# Random Wallpaper

Tiếng Việt · [English](README.md)

Mỗi lần mở máy là một ảnh nền và một ảnh khoá mới, bốc ngẫu nhiên từ các thư mục ảnh của bạn. Chạy trên Ubuntu 26.04 (GNOME 50) và Windows 11. Viết bằng Rust và Tauri 2, giao diện theo ngôn ngữ thiết kế của UnixTerm.

![Kiểu Glass](docs/glass.png)

## Cài đặt

Tải gói mới nhất ở trang [Releases](https://github.com/baodt278/random-wallpaper/releases/latest).

**Ubuntu**

```bash
sudo apt install ./Random.Wallpaper_*_amd64.deb
```

Mở **Random Wallpaper**, bấm **Install** ở tab In use, rồi đăng xuất và đăng nhập lại một lần. GNOME 50 không cho đặt ảnh khoá riêng, nó luôn lấy ảnh nền làm mờ; tiện ích nhỏ đi kèm sửa đúng chỗ đó.

Đổi sang tiếng Việt ở **Settings → Language**.

**Windows 11**: chạy file `.exe`. File chưa ký số nên SmartScreen có thể cảnh báo, chọn **More info → Run anyway**. Nếu màn hình khoá vẫn hiện Windows Spotlight, vào **Settings → Personalization → Lock screen** và chọn **Picture**.

## Cách dùng

- Bật/tắt **Tự đổi ảnh mỗi khi mở máy**, chọn đổi ảnh nền, ảnh khoá, hay dùng chung một ảnh.
- **Thêm thư mục** để dùng ảnh của bạn, tính cả thư mục con. Lúc đầu app dùng bộ ảnh có sẵn của hệ điều hành.
- Mỗi ảnh được dùng một lần rồi mới lặp lại.
- **Ảnh miễn phí trên mạng** (tắt sẵn, không cần khoá API): Bing, Windows Spotlight, Unsplash (qua Picsum), Wikimedia Commons, Wallhaven và NASA. Ba nguồn cuối cho gõ chủ đề bằng tiếng Anh. Ảnh được tải sẵn về máy, có thanh phần trăm cho từng nguồn. Mỗi lần lấy tối đa 8 ảnh mới cho mỗi nguồn. Ảnh thuộc bản quyền của tác giả, chỉ nên dùng làm hình nền cá nhân.
- **Mỗi nguồn giữ** 10 tới 100 ảnh, ban đầu là 30. Bật thêm **Xoá ảnh từ mạng sau khi dùng** thì ảnh dùng rồi bị xoá, không hiện lại và không bị tải lại. Ảnh trong thư mục của bạn không bao giờ bị xoá.
- **Nguồn của riêng bạn**: dán địa chỉ RSS, API JSON, trang web có link ảnh lớn, hoặc link mở ra ảnh luôn.
- **Tải ảnh mới** mỗi ngày (nhờ bộ hẹn giờ của hệ điều hành, app không chạy ngầm), chỉ khi mở máy, hoặc chỉ khi bạn bấm **Tải ngay**.
- Khi đã bật nguồn trên mạng, chọn **Bốc ảnh từ**: trộn cả hai (hai bên cơ hội ngang nhau), chỉ ảnh trên máy, hoặc chỉ ảnh từ mạng.
- Bấm vào ảnh trong **Thư viện** để đặt làm ảnh nền, ảnh khoá, hoặc không bao giờ chọn ảnh đó.
- **Cập nhật**: mỗi ngày hỏi GitHub một lần, chỉ cài khi bạn bấm, và đối chiếu mã SHA-256 của GitHub. Tắt được trong Cài đặt.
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
| Tải mỗi ngày | `~/.config/systemd/user/random-wallpaper-download.timer` | Task Scheduler: Random Wallpaper Download |

App chỉ kết nối mạng để kiểm tra bản mới trên GitHub (tắt được) và tải ảnh từ những nguồn bạn bật. Thứ duy nhất gửi đi là chủ đề bạn gõ.

## Phát triển

```bash
npm install
npm run tauri dev                       # chạy thử
./check.sh                              # mọi kiểm tra, GitHub chạy đúng lệnh này
npm run tauri build -- --bundles deb    # đóng gói cho Ubuntu
```

`random-wallpaper --shuffle` đổi ảnh rồi thoát, không mở cửa sổ; đây là lệnh chạy lúc đăng nhập. `--download` chỉ tải ảnh mới khi đã tới lượt.

Tài liệu: [ứng dụng phải làm được gì](docs/REQUIREMENTS.md), [mã nào nằm ở đâu](docs/ARCHITECTURE.md), [chuẩn code](docs/CODE_STYLE.md), [kiểm thử](docs/TESTING.md), [phát hành](docs/RELEASING.md), [các bản đã ra](CHANGELOG.md). Gói cho Ubuntu và Windows do GitHub đóng khi đẩy tag.
