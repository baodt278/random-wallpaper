# Yêu cầu

Mỗi yêu cầu có một mã cố định, dùng lại trong [kiểm thử](TESTING.md) và [nhật ký thay đổi](../CHANGELOG.md). Yêu cầu mới lấy số tiếp theo. Yêu cầu bỏ đi thì ghi "đã bỏ" ở đầu câu, không dùng lại số.

Một yêu cầu tốt nói người dùng làm được gì và thấy gì, không nói mã viết thế nào.

## Chức năng

| Mã | Yêu cầu | Từ bản |
|---|---|---|
| R01 | Mỗi lần đăng nhập có ảnh nền và ảnh khoá mới. Bật sẵn từ lần mở đầu. Tắt được; chọn được chỉ ảnh nền, chỉ ảnh khoá, hoặc chung một ảnh | 0.1.0 |
| R02 | Đổi ngay bằng một lần bấm hoặc Ctrl+R: cả hai, chỉ ảnh nền, hoặc chỉ ảnh khoá | 0.1.0 |
| R03 | Dùng ảnh trong thư mục của mình, tính cả thư mục con. Chưa thêm gì thì dùng ảnh có sẵn của hệ điều hành | 0.1.0 |
| R04 | Mỗi ảnh được dùng một lần rồi mới lặp lại. Ảnh hỏng bị bỏ qua | 0.1.0 |
| R05 | Xem mọi ảnh trong Thư viện, tìm theo tên, bấm để đặt làm ảnh nền hay ảnh khoá, hoặc không bao giờ chọn ảnh đó | 0.1.0 |
| R06 | Trên Ubuntu, cài và gỡ được tiện ích GNOME để màn hình khoá có ảnh riêng, và biết khi nào cần đăng nhập lại | 0.1.0 |
| R07 | Lần đổi lúc đăng nhập bị lỗi thì lần mở cửa sổ sau thấy lời báo | 0.1.0 |
| R08 | Dùng được bằng tiếng Anh và tiếng Việt, đổi ngay không cần mở lại. Lần đầu là tiếng Anh (từ 0.3.0) | 0.1.0 |
| R09 | Chọn được bảy kiểu giao diện, sáng hoặc tối, độ đục, và thấy kết quả ngay khi chọn. Bấm Huỷ thì về như cũ | 0.1.0 |
| R10 | Bật được ảnh miễn phí từ mạng, không cần khoá API: Bing và Wallhaven (0.2.0), Windows Spotlight, Unsplash, Wikimedia Commons và NASA (0.4.0). Tất cả tắt sẵn. Ba nguồn cho gõ chủ đề | 0.2.0 |
| R11 | Chọn được bốc ảnh từ đâu: trộn cả hai với cơ hội ngang nhau, chỉ ảnh trên máy, hoặc chỉ ảnh từ mạng | 0.3.0 |
| R12 | Biết khi có bản mới và cài bằng một lần bấm. Không tự cài. Tắt việc hỏi được | 0.3.0 |
| R13 | Thêm và xoá được nguồn của riêng mình: RSS, API JSON, trang web có link ảnh, hoặc link mở ra ảnh | 0.4.0 |
| R14 | Chọn được khi nào tải ảnh mới: mỗi ngày, khi đăng nhập, hoặc chỉ khi bấm | 0.5.0 |
| R15 | Thấy phần trăm tải của từng nguồn | 0.5.0 |
| R16 | Chọn được mỗi nguồn trên mạng giữ nhiều nhất bao nhiêu ảnh (30 nếu chưa chọn), và thấy ảnh tải về đang chiếm bao nhiêu chỗ | 0.6.0 |
| R17 | Bật được việc xoá ảnh từ mạng sau khi dùng. Ảnh đã xoá không hiện lại, không bị tải lại; mỗi nguồn chỉ tải bù cho đủ số ảnh ở R16. Hết ảnh mới thì dùng ảnh trên máy. Tắt sẵn | 0.6.0 |

## Ràng buộc

| Mã | Ràng buộc |
|---|---|
| C01 | Cập nhật không được làm mất thiết lập, danh sách thư mục hay ảnh đã tải. Thiết lập ghi từ bản 0.2 và 0.3 vẫn đọc được |
| C02 | Khoá, mật khẩu và mã truy cập không bao giờ nằm trong kho mã |
| C03 | Ứng dụng chỉ kết nối tới những nơi trong bảng dưới, và ngoài địa chỉ cần hỏi chỉ gửi đi chủ đề người dùng gõ |
| C04 | Không chạy ngầm. Bộ hẹn giờ của hệ điều hành gọi ứng dụng, làm xong là thoát |
| C05 | Trang web không chọn được nơi ghi file. Chỉ giữ file mở được, nằm ngang, rộng từ 1280 điểm ảnh, dưới 60 MB |
| C06 | Không bao giờ xoá ảnh trong thư mục của người dùng, và không xoá ảnh tải về đang làm ảnh nền hay ảnh khoá |

## Nơi ứng dụng kết nối tới (C03)

| Khi nào | Tên miền |
|---|---|
| Tìm bản mới, mỗi ngày một lần nếu chưa tắt, hoặc khi bấm | `api.github.com` |
| Tải bản mới, chỉ khi bấm Cập nhật | `github.com`, rồi GitHub tự chuyển tới máy chủ file của họ |
| Bật Bing | `www.bing.com` |
| Bật Windows Spotlight | `fd.api.iris.microsoft.com`, `res.public.onecdn.static.microsoft` |
| Bật Unsplash | `picsum.photos`, rồi Picsum tự chuyển tới máy chủ ảnh của họ |
| Bật Wikimedia Commons | `commons.wikimedia.org`, `upload.wikimedia.org`, `thumb.wikimedia.org` |
| Bật Wallhaven | `wallhaven.cc`, `w.wallhaven.cc` |
| Bật NASA | `images-api.nasa.gov`, `images-assets.nasa.gov` |
| Nguồn người dùng tự thêm | Địa chỉ họ dán vào, **và mọi máy chủ có link ảnh trong nội dung địa chỉ đó trả về**. Có thể là `http://` |

Nút "Có gì mới" mở trang phát hành trên GitHub bằng trình duyệt của máy.

## Giới hạn đã biết

- Gói cho Windows chưa ký số nên Windows sẽ cảnh báo ở lần cài đầu.
- Ảnh đổi lúc đăng nhập, không đổi khi máy ngủ rồi thức dậy.
- Ubuntu: màn hình nhập mật khẩu ngay sau khi bật máy là của hệ thống (GDM), ứng dụng không đổi ảnh ở đó.
- Tiện ích màn hình khoá chỉ khai báo cho GNOME 50.
- Đọc được JPG, PNG, thêm WebP trên Ubuntu và BMP trên Windows. Chưa có ảnh động.
