---
phase: 2
title: "Lấy chữ từ docx, doc và txt"
status: in-progress  # chờ tệp Word tiếng Việt thật
priority: P1
dependencies: []
---

# Giai đoạn 2: Lấy chữ từ docx, doc và txt

Thiết kế `.doc` và TCVN3: [báo cáo bổ sung](../reports/brainstorm-261224-1058-doc-import-long-text-editing-report.md).

## Mục tiêu

Lệnh `read_document(path)` trả `{ name, text, originalText, legacyFont }`: `originalText` có giá trị khi đã chuyển từ TCVN3; `legacyFont` là phông cũ chưa chuyển được (VNI).

## Thiết kế

- Làm trong Rust vì kéo thả trả về đường dẫn và webview không có quyền đọc tệp. Không nới `capabilities`.
- Nhận đuôi `.docx`, `.doc`, `.txt`, xác định loại Word theo nội dung (ZIP hoặc OLE); tệp tối đa 20 MB, XML sau giải nén tối đa 50 MB (đọc qua `take`, không tin kích thước ghi trong zip).

**docx**
- Tìm phần chính qua `_rels/.rels` (Word trên web có thể dùng `document2.xml`), không có thì `word/document.xml`.
- Chỉ xét phần tử thuộc namespace WordprocessingML (cả bản transitional và strict), để không lẫn `m:t` của công thức.
- `w:t` là chữ, `w:tab` là khoảng trắng, `w:br`/`w:cr` xuống dòng, hết `w:p` xuống dòng. Ô bảng: mỗi đoạn một dòng.
- Bỏ `mc:Fallback` (lặp chữ của khung văn bản), `w:moveFrom`, `w:delText`, `w:instrText`.
- quick-xml 0.42 tách `&amp;` và `&#...;` thành `Event::GeneralRef`: phải xử lý, nếu không mất ký tự.

**doc**
- `cfb`: FIB, `0Table`/`1Table`, bảng mảnh qua `fcClx`/`lcbClx`, chỉ lấy `ccpText`; bỏ mã trường, giữ kết quả. Mọi vị trí đều kiểm tra biên.

**txt**
- BOM UTF-8/UTF-16, rồi UTF-8 hợp lệ, còn lại Windows-1258.

**Chung**
- Đưa về NFC, CRLF thành LF, gộp từ ba dòng trống trở lên thành một dòng trống, cắt khoảng trắng hai đầu.
- `legacyFont`: docx có phông `.Vn*` hoặc `VNI*` **và** chữ không có ký tự nào trong U+1EA0–U+1EF9. Điều kiện thứ hai tránh báo nhầm tệp Unicode còn sót tên phông cũ.

**Thông báo lỗi** nêu nguyên nhân và cách sửa:

| Trường hợp | Thông báo |
|---|---|
| PDF, loại khác | Chưa đọc được loại tệp này. Hãy lưu lại thành .docx hoặc .txt. |
| Có mật khẩu | Tệp có mật khẩu. Hãy bỏ mật khẩu trong Word rồi mở lại. |
| Word 95 trở về trước | Tệp Word quá cũ. Hãy lưu lại thành .docx. |
| RTF/HTML mang đuôi .doc | Tệp không phải Word thật. Hãy lưu lại thành .docx. |
| Không có chữ | Không tìm thấy chữ trong tệp. Tệp chỉ có ảnh thì chưa đọc được. |
| Quá lớn | Tệp quá lớn, tối đa 20 MB. |
| Zip hoặc XML hỏng | Tệp bị hỏng, không mở được. |

## Tệp

- Tạo: `src-tauri/src/document.rs` (nếu quá 200 dòng thì tách `document/docx.rs`, `document/plain_text.rs`)
- Sửa: `commands.rs`, `lib.rs`, `Cargo.toml`, `src/lib/api.ts`
- Phụ thuộc trực tiếp: `zip` (chỉ giải nén deflate), `quick-xml`, `encoding_rs` (ba thư viện này đã có trong `Cargo.lock`), `unicode-normalization` (mới)

## Test

Tạo docx nhỏ ngay trong test bằng `zip`, không thêm tệp nhị phân.

- Đoạn, bảng, tab, xuống dòng, `&amp;`, chữ bị tách thành nhiều `w:r`.
- Chữ đã xóa, khung văn bản, công thức, mã trường không lọt vào hoặc không lặp.
- Tiếng Việt dạng tổ hợp thành dựng sẵn; txt UTF-8 có và không BOM, UTF-16 LE, Windows-1258.
- `.doc` tự dựng: mảnh nén, không nén, trường, bảng, có mật khẩu, quá cũ, vị trí sai.
- TCVN3 đủ bảng chữ, gồm `ư` (0xAD).
- Tệp phông cũ báo đúng; tệp Unicode có tên phông cũ không báo.
- Mỗi lỗi trong bảng trên; XML phình quá 50 MB bị chặn.

## Hoàn thành khi

- [x] `cargo test` đạt
- [ ] Vài tệp `.doc` và `.docx` thật cho ra chữ đúng, đối chiếu với Word (đã đọc được 11 tệp mẫu công khai của Apache POI; còn thiếu tệp tiếng Việt và tệp phông cũ)

## Rủi ro

- Số thứ tự tự động của Word không nằm trong chữ nên không được đọc: ghi vào tài liệu.
- Windows-1258 là phỏng đoán cuối: người dùng thấy chữ trong ô trước khi đọc nên sửa được.
