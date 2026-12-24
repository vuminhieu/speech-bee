# Nghiên cứu cải thiện UI/UX Speech Bee

Ngày 2026-12-23. Chưa sửa mã nguồn.

**Cách làm:** đọc toàn bộ `src/`, các lệnh Rust; chụp 3 màn hình ở 1180×780 và 1080×620 (Chrome, backend giả lập, giọng giả); tính độ tương phản từ `theme.css`.
**Chưa kiểm tra:** app Tauri thật, trình đọc màn hình, người dùng thật. Sóng âm không hiện trong ảnh chụp giả lập nên phần sóng âm chỉ dựa vào mã và màu.

## Giữ nguyên

Màu vàng ong, lưới tổ ong, Be Vietnam Pro + Bricolage Grotesque, bố cục 3 mục, sáng/tối, hỗ trợ giảm chuyển động. Bộ gợi ý của skill đề xuất xanh dương + EB Garamond: không dùng, vì làm mất nhận diện và không hợp app công cụ.

## Ưu tiên 1: luồng chính

| # | Vấn đề | Bằng chứng | Đề xuất | Phạm vi |
|---|---|---|---|---|
| 1 | Không nghe thử được giọng có sẵn, phải nhập văn bản rồi bấm Đọc | `honeycomb-voice-picker.tsx:42` chỉ hiện tên, mô tả | Nút nghe thử cạnh tên giọng đang chọn; nhớ clip đã tạo để lần sau phát ngay | Giao diện |
| 2 | Đọc lần mới thì mất bản cũ, không so sánh được giọng | `speak-screen.tsx:26` | Danh sách bản đọc trong phiên: giọng, tốc độ, đoạn đầu văn bản, phát, lưu | Giao diện |
| 3 | Đổi giọng/văn bản/tốc độ xong, kết quả cũ vẫn hiện như mới | `speak-screen.tsx:61` | Lưu cấu hình theo từng bản đọc; ghi rõ khi khác cấu hình hiện tại | Giao diện |
| 4 | Lời chép không nghe đối chiếu được | `transcribe-screen.tsx:124` | Trình phát cố định; bấm mốc giờ để nghe; tô câu đang phát | Giao diện + Rust |
| 5 | Lời chép không sửa được, chỉ xuất TXT | `transcribe-screen.tsx:129`, `:48` | Sửa tại chỗ; xuất SRT (đã có start/end) | SRT cần Rust |
| 6 | Chọn tệp là chạy ngay; đổi mô hình phải chọn lại tệp | `transcribe-screen.tsx:65` | Giữ tệp đã chọn; nút "Chép lại bằng mô hình khác" | Giao diện |
| 7 | Chép tệp mới lỗi thì mất luôn lời chép cũ | `transcribe-screen.tsx:29` xóa trước khi chạy | Chỉ thay khi có kết quả mới | Giao diện |

## Ưu tiên 2: phản hồi và lỗi

| # | Vấn đề | Bằng chứng | Đề xuất | Phạm vi |
|---|---|---|---|---|
| 8 | Không hủy được khi đọc hoặc chép | không có lệnh hủy trong `commands.rs` | Nút Hủy | Rust |
| 9 | Văn bản dài chỉ có vòng xoay. RTF 0,22–0,24: 10 phút âm thanh chờ khoảng 2,2–2,4 phút | `speak-screen.tsx:91` | Trước mắt hiện thời lượng ước tính; sau đó chia đoạn để có tiến độ | Rust cho tiến độ thật |
| 10 | Kéo thả tệp không hỗ trợ: không báo gì | `audio-file-picker.tsx:28` | Báo tên tệp và định dạng nhận được | Giao diện |
| 11 | Âm thanh có thể chồng nhau; nghe thử giọng riêng không dừng được; chuyển mục vẫn phát | `voices-screen.tsx:36`, `app.tsx:31` | Một trình phát dùng chung, mỗi lúc một nguồn | Giao diện |
| 12 | Lỗi chỉ hiện dạng toast rồi mất | cả 3 màn hình | Lỗi tác vụ hiện tại chỗ, có Thử lại; toast chỉ báo thành công | Giao diện |
| 13 | Khởi động lại mất giọng, tốc độ, mô hình đã chọn | chỉ dùng `useState`; chỉ theme được lưu | Lưu `localStorage` | Giao diện |
| 14 | Nút mờ không nói lý do | `speak-screen.tsx:90`, `clone-voice-form.tsx:104` | Dòng nhắc ngắn: "Đang mở bộ đọc", "Cần xác nhận đồng ý" | Giao diện |
| 15 | Tên tệp mặc định luôn là tên giọng, dễ ghi đè | `speak-screen.tsx:68` | Tên giọng + vài từ đầu + giờ | Giao diện |

## Ưu tiên 3: hình thức và khả năng tiếp cận

Mốc WCAG: chữ 4,5:1, thành phần giao diện và đồ họa cần thiết 3:1.

| Cặp màu | Sáng | Tối | Đánh giá |
|---|---|---|---|
| Chữ phụ / nền thẻ | 6,08 | 6,54 | Đạt |
| Chữ nút vàng | 8,56 | - | Đạt |
| Sóng đã phát / chưa phát | 1,52 | 1,66 | Chưa đạt |
| Sóng chưa phát / nền | 2,58 | 6,06 | Sáng chưa đạt |
| Viền ô nhập, ô đánh dấu / nền thẻ | 1,78 | 2,05 | Chưa đạt |
| Phần đã kéo của thanh tốc độ / nền thẻ | 1,87 | - | Yếu, nhưng có núm viền đậm và số |
| Ô miền Bắc / Trung | 1,02 | - | Chỉ khác sắc độ |

- **Màu:** `--input` đậm hơn ở cả hai nền; màu sóng lấy từ token riêng cho từng nền thay vì `#8b9b95` cố định.
- **Chọn giọng:** thêm lọc nam/nữ; giới tính và miền của từng ô hiện chỉ nằm trong tooltip. Giọng đang chọn thêm dấu tích, không chỉ dựa vào màu.
- **Lưới tổ ong:** đang tải thì để trống, nên có ô khung chờ.
- **Tốc độ:** thêm mốc 0,75 / 1 / 1,25 / 1,5 và nút về 1×.
- **Tên mô hình:** "VietNote", "viet-asr" là tên kỹ thuật; đổi thành "Chính xác" và "Nhẹ", tên mô hình để dòng phụ.
- **Sau khi tạo giọng:** thêm "Đọc bằng giọng này", vì hiện người dùng phải tự quay lại mục Đọc.
- **Phím tắt:** Ctrl+Enter chỉ có trong tooltip; hiện cạnh nút Đọc.

## Bố cục đề xuất

```
ĐỌC VĂN BẢN                                CHÉP LỜI
+---------------------+-----------------+  +-----------------------------------+
| Văn bản             | Minh Đức  [Nghe]|  | phong-van.mp3  [Đổi tệp] [Chép lại]|
|                     | Nam, miền Bắc   |  | [Phát] ~~~~~sóng âm~~~~~ 0:14/1:38 |
|                     | Miền / Nam, nữ  |  +-----------------------------------+
|                     |                 |  | 0:07  câu...                      |
| [Tốc độ]     [Đọc]  |  lưới tổ ong    |  | 0:14  câu đang phát (tô nền)      |
+---------------------+                 |  | 0:21  câu... (bấm để sửa)         |
| Bản đọc trong phiên |                 |  +-----------------------------------+
| > Minh Đức 1x  0:06 |                 |  | [Sao chép]   [Lưu TXT | SRT]      |
+---------------------+-----------------+  +-----------------------------------+
```

## Thứ tự làm

1. **Đợt 1, chỉ giao diện:** 1, 2, 3, 6, 7, 10–15 và phần màu.
2. **Đợt 2, chép lời:** 4, 5. Cần lệnh Rust đưa âm thanh vào cache, vì `assetProtocol` chỉ cho đọc `$APPCACHE/audio`.
3. **Đợt 3, tác vụ dài:** 8, 9. Rủi ro nhất: chia đoạn có thể làm ngữ điệu đứt ở chỗ nối, cần nghe thử trước.

## Câu hỏi còn mở

- Văn bản thường dài bao nhiêu? Nếu chủ yếu là vài câu thì đợt 3 có thể để sau.
- Danh sách bản đọc chỉ cần trong phiên hay phải còn sau khi đóng app? Báo cáo giả định trong phiên.
