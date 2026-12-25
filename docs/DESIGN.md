# Ngôn ngữ thiết kế

Mọi màn hình ghép từ cùng một bộ mảnh. Cần phần mới thì dùng lại mảnh có sẵn, đừng vẽ kiểu riêng.

## Nguyên tắc

1. **Cho thấy, đừng chỉ gọi tên.** Một lựa chọn phải cho người dùng thấy nó làm gì: hình vẽ, ví dụ thật hoặc chạy thử tại chỗ.
2. **Kết quả ở trên, cách chỉnh ở dưới.** Giá trị hiện tại luôn đọc được trên đầu thẻ, không phải mở thêm gì.
3. **Một thao tác là xong.** Có nút chọn nhanh cho các giá trị hay dùng; thước kéo chỉ để chỉnh lẻ.
4. **Màu nhấn chỉ dùng cho thứ đang chọn hoặc việc chính.** Mỗi màn có nhiều nhất một nút màu nhấn lớn.
5. **Giải thích một câu, bằng từ thường ngày.** Nói điều người dùng nhận được, không nói cách máy làm.
6. **Chạm phải có phản hồi.** Nút đổi màu khi rê chuột, việc đang chạy thì nút mờ đi hoặc có thanh phần trăm.

## Chọn mảnh nào

| Cần | Dùng | Ở đâu |
|---|---|---|
| Việc hay làm nhất | Nút có biểu tượng trên thanh công cụ | `big` trong `src/main.ts` |
| Chuyển giữa các trang | Tab | `tab` trong `src/main.ts` |
| Danh sách để lọc | Dòng ở thanh bên: biểu tượng, tên, số đếm | `node` trong `src/main.ts` |
| Hỏi một việc rồi đóng lại | Hộp thoại | `modal` |
| Xác nhận việc không lấy lại được | Hộp thoại nút đỏ, con trỏ đặt sẵn ở Huỷ | `confirmBox` |
| Một dòng có tên và ô nhập | Dòng trong hộp thoại | `field` |
| Bật hoặc tắt | Ô đánh dấu | `check` |
| Chọn một trong vài thứ ngắn | Dãy nút liền nhau, nút đang chọn có viền màu nhấn | `.segments` |
| Chọn một kiểu nhìn thấy được | Ô có hình mẫu | `.look`, `.swatch` |
| Việc với một ảnh hay thư mục | Menu chuột phải | `menu` |
| Ảnh trong Thư viện | Ô ảnh có tên và dấu | `.shot` |
| Xem trước màn hình | Khung 16:9 | `.screen` |
| Điều người dùng nên làm | Lời nhắc trên đầu trang, kèm nút | `.notice` |
| Việc vừa xong hoặc vừa lỗi | Thông báo ở góc, tự biến mất | `toast`, `attempt` |
| Việc chạy lâu | Thanh phần trăm và số đếm | `progressBar` trong `src/sources.ts` |

Mảnh không ghi file thì nằm ở `src/ui.ts`; tên bắt đầu bằng dấu chấm là lớp trong `src/style.css` và `src/looks.css`. Biểu tượng vẽ sẵn ở `src/dom.ts`.

## Kiểu giao diện

Bảy kiểu, mỗi kiểu có sáng và tối, để cửa sổ hợp với hệ điều hành và ý thích. Mỗi kiểu là một bộ biến ở `src/looks.css`, cộng vài khác biệt về hình khối. Phần mới chỉ gọi biến, không viết mã màu riêng, thì tự hợp với cả bảy.

| Vai trò | Biến |
|---|---|
| Nền cửa sổ, khối nội dung, thanh trên | `--bg`, `--panel`, `--bar` |
| Đường kẻ | `--line` |
| Chữ, chữ phụ | `--text`, `--muted` |
| Rê chuột, đang chọn | `--hover`, `--select` |
| Việc chính, thứ đang bật | `--accent` |
| Xoá, lỗi | `--danger` |
| Bo góc của nút, của khối | `--r`, `--R` |

`--bg`, `--panel`, `--bar` đã trộn độ đục. Hộp thoại, menu và thông báo thì luôn đặc để dễ đọc.

## Số đo

- Chữ 13, tiêu đề nhóm 14, ghi chú trong lưới 12.
- Lề trang 18 và 22, khoảng cách giữa hai khối 18, giữa các ô ảnh 10. Nội dung rộng tối đa 1100.
- Biểu tượng 26 trên thanh công cụ (19 ở kiểu gọn), 17 ở chỗ khác.

## Lời viết

- Nút là một động từ: "Lưu", "Mở thử". Không dùng "OK".
- Hỏi thì trả lời được bằng nút ngay dưới.
- Báo lỗi nói chuyện gì xảy ra và làm gì tiếp: "Không kết nối được tới wallhaven.cc. Kiểm tra địa chỉ và mạng."
- Không đổ lỗi cho người dùng, không dùng thuật ngữ.

## Trước khi xong

- [ ] Xem ở một kiểu sáng và một kiểu tối, thêm Glass, bằng mọi ngôn ngữ phải có đủ.
- [ ] Tên dài không bị tràn; danh sách dài cuộn được mà nút vẫn thấy.
- [ ] Dùng được bằng bàn phím: thấy đang ở nút nào, Enter và Esc làm đúng việc.
- [ ] Cửa sổ nhỏ nhất (760 × 520) không mất nút nào.
- [ ] Trình đọc màn hình gọi đúng tên và giá trị của từng thứ bấm được.
