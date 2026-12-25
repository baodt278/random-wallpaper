# Chuẩn code

Áp dụng cho mọi ngôn ngữ trong kho này. Quy tắc nào máy kiểm được thì `./check.sh` kiểm; phần còn lại xem khi đọc lại mã.

## Đặt tên

| Quy tắc | Đúng | Sai | Máy kiểm |
|---|---|---|---|
| Mọi tên đều là tiếng Anh: file, hàm, biến, bảng, cột, đường dẫn API | `findOrders` | `timDonHang` | có |
| Hàm bắt đầu bằng động từ, nói kết quả chứ không nói cách làm | `loadProfile` | `profile2`, `doStuff` | |
| Đúng sai thì đọc như câu hỏi | `isPaid`, `hasNext` | `flag`, `status1` | |
| Danh sách dùng số nhiều | `orders` | `orderList`, `data` | |
| Số đo kèm đơn vị | `timeoutSeconds` | `timeout` | |
| Một khái niệm một tên trong cả kho | luôn `customer` | lúc `client`, lúc `user` | |

Viết hoa theo thói quen của từng ngôn ngữ, công cụ định dạng lo phần còn lại:

| | Hàm, biến | Kiểu | File |
|---|---|---|---|
| TypeScript, React | `loadProfile` | `UserProfile` | `profile.ts`, thành phần `ProfileCard.tsx` |
| Java | `loadProfile` | `UserProfile` | `UserProfile.java` |
| Dart | `loadProfile` | `UserProfile` | `user_profile.dart` |
| Rust | `load_profile` | `UserProfile` | `user_profile.rs` |
| SQL | `created_at` | bảng số nhiều: `orders` | `V2__add_orders.sql` |

## Ghi chú trong mã

1. Viết bằng tiếng Anh. *(máy kiểm)*
2. Nói **vì sao**, không kể lại mã đang làm gì. Tên rõ thì khỏi cần ghi chú.
3. Đáng ghi: ràng buộc từ bên ngoài, cách đã thử mà hỏng, con số lấy từ đâu.
4. Không để lại mã bị chú thích, không ghi tên người hay ngày. Git đã nhớ.

```ts
// Good: GitHub lists the release before its files are uploaded, so no file means no update yet.
// Bad: check if asset is null
```

## Chữ cho người dùng

1. Luôn có đủ tiếng Anh và tiếng Việt, thêm cùng một lần. *(máy kiểm)*
2. Lần mở đầu theo ngôn ngữ của máy; máy dùng ngôn ngữ khác thì hiện tiếng Anh. Người dùng đổi được.
3. Không viết chữ thẳng trong mã. *(máy kiểm với chữ có dấu)*
4. Câu có số hay tên thì dùng chỗ điền `{name}`, không cộng chuỗi: thứ tự từ mỗi ngôn ngữ một khác.
5. Ngày giờ và số hiện theo ngôn ngữ đang chọn, lưu và truyền đi theo ISO 8601, giờ UTC.

## Hàm và file

- Một hàm làm một việc. Phải cuộn mới đọc hết thì tách.
- Thoát sớm khi gặp trường hợp sai, đừng lồng quá ba tầng.
- Phép tính tách khỏi giao diện, mạng và đĩa, để test được.
- Chép lần thứ hai còn được, lần thứ ba thì gom lại một chỗ.
- Không viết sẵn cho việc chưa ai cần.

## Lỗi

- Không nuốt lỗi. Bắt thì phải xử lý, hoặc báo cho người dùng, hoặc ghi lại.
- Lời báo lỗi nói chuyện gì xảy ra và làm gì tiếp. Chi tiết kỹ thuật chỉ vào nhật ký, không hiện ra ngoài.
- Không ghi mật khẩu, mã truy cập hay dữ liệu cá nhân vào nhật ký.

## Test

- Tên test nói điều phải đúng: `keepsTheOldFileWhenSavingFails`.
- Sửa lỗi thì viết test đỏ trước, sửa xong nó xanh.
- Test phải có so sánh kết quả, không chỉ chạy qua là xong.

## Ghi thay đổi (commit)

Dòng đầu dưới 72 chữ cái, nói người dùng hoặc người đọc mã được gì. Một commit một việc.

## Khi máy báo sai mà bạn đúng

`tools/check_code.py` đoán tên tiếng Việt không dấu bằng một danh sách từ ngắn nên vẫn sót, và đôi khi bắt nhầm. Bắt nhầm thì bỏ từ đó khỏi `WORDS`, nói lý do trong commit. Không tắt cả bộ kiểm.

Mã có dùng tiếng Việt làm **dữ liệu**, ví dụ danh sách từ để nhận ra tên chương, thì khai file đó, hoặc cả thư mục (tên kết thúc bằng `/`), kèm lý do trong `tools/allowed.json`.
