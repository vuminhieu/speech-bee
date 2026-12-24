# Mở tệp .doc và nhập văn bản dài

Ngày 24/12/2026. Trạng thái: đã chọn hướng, đã làm theo kế hoạch 261224-1003.
Bổ sung cho [thiết kế form trang giấy](./brainstorm-261224-1003-speak-form-redesign-document-import-report.md). Chỗ nào khác nhau thì theo báo cáo này.

## Vấn đề

- Tệp Word đời cũ (`.doc`) chưa mở được, và nhiều tệp loại này dùng phông trước Unicode.
- Ô nhập chỉ cao khoảng 150 px (~5 dòng) ở cửa sổ mặc định. 25.000 ký tự phải cuộn khoảng 110 màn.
- Sửa một câu phải đọc lại cả bài (~10 trang mất 5-6 phút).
- Đóng app là mất văn bản đang nhập.

## Số đo

Chrome headless, backend giả lập, gõ 15 ký tự ở giữa văn bản:

| Ký tự | Trung vị | Lớn nhất | Số màn cuộn |
|---|---|---|---|
| 2.000 | 31 ms | 32 ms | 9 |
| 25.000 | 31 ms | 32 ms | 110 |
| 100.000 | 31 ms | 32 ms | 439 |
| 300.000 | 31 ms | 32 ms | 1.316 |

Độ trễ không tăng theo độ dài: giữ `textarea`, không cần trình soạn thảo hay ảo hóa.

## Quyết định của người dùng

| Mục | Chọn | Loại |
|---|---|---|
| Văn bản dài | A. Tờ giấy tự mở rộng, đọc vùng chọn | B. Thêm mục lục; C. Khối đoạn văn |
| Phông cũ | Tự chuyển TCVN3, VNI chỉ cảnh báo | Chuyển cả VNI; chỉ cảnh báo |
| Chỗ nối khi đọc theo phần | Nghe ổn | |

## Thiết kế: văn bản dài

- **Tự mở rộng:** khi mở tệp, dán, hoặc khôi phục nháp từ ~1.500 ký tự. Không tự đổi bố cục khi đang gõ. Người dùng tự thu lại thì giữ nguyên cho tới khi thay văn bản.
- **Khi mở rộng:** ẩn danh sách bản đọc, còn một hàng "Các bản đã đọc (3)" để mở lại. Trình phát vẫn hiện, nên có bản mới là nghe được ngay. Thay cho hành vi cũ là tự thu lại và dừng âm thanh.
- **Đọc phần chọn:** có vùng chọn chứa chữ thì nút Đọc đổi nhãn, số ký tự và thời lượng tính theo vùng chọn. Ctrl+Enter theo đúng nhãn nút.
- **Đọc từ con trỏ:** mục phụ cạnh nút Đọc, bắt đầu từ đầu câu chứa con trỏ.
- Bản đọc lưu đúng phần chữ đã đọc, không phải cả văn bản.
- **Giới hạn mỗi lần đọc: 200.000 ký tự** (ước tính ~45 phút xử lý, ~3,3 giờ âm thanh, ~1,1 GB). Kiểm tra ở cả UI và Rust. Văn bản dài hơn vẫn mở và sửa được, UI hướng dẫn chọn phần cần đọc.
- **Nháp:** lưu vào `localStorage` sau khi ngừng gõ ~0,5 giây, tối đa 1 triệu ký tự; lỗi ghi thì bỏ qua và báo một lần. Xóa văn bản thì xóa nháp.

## Thiết kế: tệp .doc

- Thêm `.doc` vào `read_document`. Nhận loại theo nội dung, không tin đuôi: OLE, ZIP, hay chữ thường.
- Mở OLE bằng `cfb` (đã có trong `Cargo.lock`). Đọc FIB, chọn `0Table`/`1Table`, lấy bảng mảnh qua `fcClx`/`lcbClx`, ghép chữ theo thứ tự mảnh.
- Mảnh nén: 1 byte mỗi ký tự ở `fc/2`; không nén: UTF-16LE ở `fc`. Có bảng ký tự đặc biệt trong đặc tả.
- Chỉ lấy phần thân (`ccpText`), nên không lẫn header, footer, chú thích.
- Xử lý ký tự điều khiển: hết đoạn, hết ô bảng, ngắt trang, mã trường (bỏ mã, giữ kết quả), ảnh.
- Kiểm tra mọi vị trí và độ dài trước khi đọc; tệp hỏng báo lỗi, không panic.

Phương án khác: thư viện `rwml` 0.1.5 (MIT). Chưa chọn vì còn mới, README không nói rõ cách xử lý chú thích và chữ đã xóa. Dùng lại nếu bộ đọc tự viết sai với tệp thật.

| Trường hợp | Thông báo |
|---|---|
| Có mật khẩu | Tệp có mật khẩu. Hãy bỏ mật khẩu trong Word rồi mở lại. |
| Word 95 trở về trước | Tệp Word quá cũ. Hãy lưu lại thành .docx. |
| RTF hoặc HTML mang đuôi .doc | Tệp không phải Word thật. Hãy lưu lại thành .docx. |

## Thiết kế: phông TCVN3

- Điều kiện: có phông `.Vn*` và chữ không có ký tự nào trong U+1EA0-U+1EF9. Áp dụng cho `.doc` và `.docx`.
- Đổi cả văn bản bằng bảng mã TCVN3. Toast "Đã chuyển phông cũ sang Unicode", Hoàn tác trả về chữ gốc.
- Chữ `ư` của TCVN3 là byte 0xAD (gạch nối mềm): không được lọc bỏ trước khi chuyển.
- Phông chữ hoa `.Vn*H` lưu mã chữ thường: ra chữ thường, không ảnh hưởng giọng đọc.
- VNI: giữ cảnh báo.

## Rủi ro

| Rủi ro | Xử lý |
|---|---|
| Chữ đã xóa (theo dõi thay đổi) còn sót trong `.doc` | Ghi vào tài liệu; chữ hiện trong ô trước khi đọc nên sửa được |
| Văn bản trộn Unicode và TCVN3 | Có Hoàn tác; điều kiện nhận biết thận trọng |
| Không có Word/LibreOffice trên máy để tạo `.doc` thử | Cần tệp thật từ người dùng; test dựng sẵn chỉ kiểm tra cấu trúc |
| Bôi đen nhầm rồi bấm Đọc | Nhãn nút và số ký tự đổi theo vùng chọn |

## Phạm vi

Chưa làm: PDF, RTF, mục lục, khối đoạn văn, chuyển VNI, tệp txt mã TCVN3, nhiều tệp, MP3.

## Tệp chạm tới

- Rust: `document/` (docx, doc, txt, TCVN3), `commands.rs`, `lib.rs`, `Cargo.toml`.
- UI: `text-sheet.tsx`, `speech-controls.tsx`, `takes-panel.tsx`, `speak-screen.tsx`, hook lưu nháp, `api.ts`.

## Tiêu chí hoàn thành

- `.doc` thật (Unicode và TCVN3) ra đúng dấu, đúng thứ tự, gồm chữ trong bảng.
- Tệp có mật khẩu, quá cũ, hỏng: báo đúng nguyên nhân, app không dừng.
- Mở tệp 10 trang ở 1180×780: ô nhập chiếm phần lớn chiều cao, nút Đọc và trình phát luôn thấy.
- Bôi đen một đoạn rồi đọc: chỉ đoạn đó thành bản đọc.
- Đóng và mở lại app: văn bản còn nguyên.
- Vượt 200.000 ký tự: không chạy, có hướng dẫn chọn phần.

## Bước tiếp

Cập nhật kế hoạch `261224-1003-speak-form-document-import`: đóng giai đoạn 1, mở rộng giai đoạn 2 và 3. Không tạo kế hoạch thứ hai.

## Câu hỏi mở

- Có 2-3 tệp `.doc` thật để thử không, trong đó một tệp phông `.VnTime`?

## Nguồn

- [MS-DOC: Retrieving Text](https://learn.microsoft.com/en-us/openspecs/office_file_formats/ms-doc/01d5d8c4-cf9c-4ef9-80fd-439e763cfe01)
- [rwml README](https://docs.rs/crate/rwml/latest/source/README.md)
