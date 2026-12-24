# Thiết kế lại form Đọc văn bản, mở tệp docx/txt

Ngày 24/12/2026. Trạng thái: đã chọn hướng, chưa viết code.

## Vấn đề

- Ô nhập không khung, không có công cụ; chỉ gõ hoặc dán được.
- Người dùng có văn bản sẵn trong Word/txt, phải mở tệp rồi tự sao chép.
- Mở được tệp nghĩa là văn bản dài. Hiện app chỉ có vòng xoay, không tiến độ, không hủy.

## Số đo (vieneu 0.2.6, CPU máy này, 1 giọng, mỗi cỡ chạy 1 lần)

| Ký tự | Chờ | Âm thanh | WAV |
|---|---|---|---|
| 130 | 1,8 giây | 7,1 giây | 0,7 MB |
| 520 | 6,8 giây | 29,8 giây | 2,9 MB |
| 2.000 | 26,3 giây | 115,9 giây | 11,1 MB |
| 25.000 (ước tính, ~10 trang) | 5–6 phút | ~24 phút | ~140 MB |

- Quy đổi: ~17 ký tự/giây âm thanh ở 1×; ~76 ký tự/giây xử lý.
- Bỏ ngang yêu cầu 200.000 ký tự sau 6 giây, câu 130 ký tự gửi sau đó chờ 40 giây chưa xong. Đóng kết nối không đủ để hủy.
- `vieneu --help`: engine tự cắt mỗi đoạn tối đa 180 ký tự.

## Quyết định của người dùng

| Mục | Chọn | Phương án bị loại |
|---|---|---|
| Bố cục | A. Trang giấy, bản đọc ở dưới | B. Bản đọc sang tab cột phải: phải đổi tab khi so sánh giọng |
| Văn bản dài | Chia phần, tiến độ thật, Hủy | Chỉ báo thời gian: không hủy được |
| Mở tệp khi ô có chữ | Thay, kèm Hoàn tác | Chèn vào cuối: dễ đọc nhầm phần cũ |

## Giao diện

```text
Đọc văn bản
+------------------------------------------+
| Mở tệp   Dán   Xóa             Mở rộng   |
|------------------------------------------|
| bao-cao.docx                             |
| Nội dung...                              |
|------------------------------------------|
| 2.000 ký tự, nghe khoảng 2 phút          |
| Tốc độ --o-- 1×                  [ Đọc ] |
+------------------------------------------+
Các bản đã đọc (3)
```

- Giữ màu, phông, tổ ong, danh sách và trình phát hiện có. Loại bảng màu xanh + EB Garamond do `ui-ux-pro-max` sinh ra: lệch thương hiệu.
- Tờ giấy: nền sáng hơn nền màn, viền `--input`, viền `--ring` khi focus. Dòng chữ tối đa ~70 ký tự.
- Ô trống: gợi ý gõ, dán, hoặc thả tệp Word/txt.
- Kéo tệp vào: cả tờ giấy đổi màu, hiện "Thả tệp vào đây". Tệp sai loại: lỗi ngay trong tờ giấy, nêu loại nhận được.
- Tên tệp là nhãn nguồn; mất khi xóa hoặc thay chữ.
- Xóa có Hoàn tác. Mở rộng ẩn danh sách bản đọc, bấm lại để hiện.
- Điểm nhấn duy nhất: khi đọc văn bản nhiều phần, hàng dưới thành dãy ô tổ ong đầy dần, kèm "Phần 12/63, còn khoảng 4 phút" và nút Hủy. Tối đa ~24 ô, tệp dài thì mỗi ô gồm nhiều phần. Có `role="progressbar"`, tôn trọng reduced-motion.
- Văn bản ngắn một phần: giữ vòng xoay như cũ.
- Đang đọc vẫn sửa chữ được; bản đọc dùng văn bản lúc bấm Đọc.

## Lấy chữ từ tệp

- Làm trong Rust, lệnh `read_document(path)`: kéo thả trả về đường dẫn, webview không có quyền đọc tệp. Không cần nới quyền.
- docx: đọc `word/document.xml` bằng `zip` + `quick-xml` (đã có trong Cargo.lock qua thư viện khác, sẽ thành phụ thuộc trực tiếp).
- Lấy đoạn văn, danh sách, chữ trong bảng, tab, xuống dòng. Bỏ ảnh, header/footer, chú thích, bình luận, chữ đã xóa ở chế độ theo dõi thay đổi.
- Số thứ tự tự động của Word không nằm trong chữ nên không được đọc.
- txt: UTF-8, UTF-16 có BOM, còn lại thử Windows-1258. Đưa về Unicode dựng sẵn (NFC).
- Phông `.Vn*` hoặc `VNI-*`: cảnh báo chữ có thể sai, vẫn cho mở.
- Giới hạn tệp 20 MB và 50 MB sau giải nén, chặn tệp nén bất thường. Tệp không có chữ hoặc có mật khẩu: báo rõ lý do.

## Đọc văn bản dài

- Rust cắt theo đoạn văn, rồi cuối câu, tối đa ~400 ký tự (~5 giây mỗi phần). Câu quá dài cắt ở dấu phẩy hoặc khoảng trắng.
- Gửi tuần tự, báo tiến độ qua `Channel` như `transcribe`. Hủy có hiệu lực khi phần đang chạy xong, tối đa ~5 giây.
- Ghi nối thẳng ra WAV trên đĩa, không giữ cả bản trong bộ nhớ. Kết quả vẫn là một bản đọc.
- Một phần lỗi: thử lại một lần, vẫn lỗi thì dừng và báo. Hủy thì bỏ phần đã tạo.
- Trình phát hiện tải và giải mã cả tệp để vẽ sóng. Rust cần gửi sẵn biên độ (peaks) để bản dài phát trực tiếp từ đĩa.

## Phạm vi

Chưa làm: `.doc`, PDF, nhiều tệp, đọc theo chương, nghe khi đang tạo, xuất MP3, tự chuyển mã TCVN3/VNI.

## Tệp chạm tới

- Rust: `commands.rs`, `tts.rs`, `lib.rs`, `Cargo.toml`; mới `document.rs`, `text_chunks.rs`.
- UI: `speak-screen.tsx` (tách tờ giấy và thanh điều khiển), `audio-file-picker.tsx` (tách hook kéo thả dùng chung), `waveform.tsx`, `takes-panel.tsx`, `api.ts`; `docs/development-guide.md`.

## Rủi ro

| Rủi ro | Xử lý |
|---|---|
| Ngữ điệu hoặc khoảng lặng gượng ở chỗ nối | Nghe thử bản cắt và không cắt trước khi làm UI |
| Bản WAV dài quá lớn | Hiện thời lượng ước tính; MP3 để sau |
| Đổi `synthesize` làm hỏng luồng câu ngắn | Test cắt đoạn; văn bản một phần đi đúng đường cũ |

## Tiêu chí hoàn thành

- Mở hoặc thả docx/txt tiếng Việt: chữ đúng dấu, đúng thứ tự, gồm cả bảng.
- Văn bản 2.000 ký tự: tiến độ tăng theo phần, ra một bản, không mất chữ.
- Hủy xong trong ~5 giây, câu ngắn kế tiếp đọc bình thường.
- Bản 20 phút phát và tua được, app không đứng.
- Dùng được bằng bàn phím, cả hai giao diện sáng tối, cửa sổ 1080×620.

## Thứ tự

1. Rust: cắt đoạn, ghép, hủy; nghe thử chỗ nối.
2. Rust: đọc docx/txt kèm test.
3. UI: tờ giấy, mở tệp, kéo thả, tiến độ.
4. Peaks cho bản dài, kiểm tra với tệp thật.

## Câu hỏi mở

- Có vài tệp docx thật để thử không, nhất là tệp cũ dùng phông TCVN3/VNI?
