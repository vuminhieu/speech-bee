---
title: "Form Đọc văn bản mới, mở tệp docx/doc/txt"
description: "Trang giấy có công cụ, lấy chữ từ docx/doc/txt, nhập văn bản dài, đọc văn bản dài theo phần có tiến độ và Hủy"
status: in-progress
priority: P1
tags: [ui, tts, documents]
blockedBy: []
blocks: []
created: 2026-12-24
---

# Form Đọc văn bản mới, mở tệp docx/doc/txt

Cơ sở: [báo cáo thiết kế](../reports/brainstorm-261224-1003-speak-form-redesign-document-import-report.md). Đọc trước khi làm: nó chứa bố cục, phạm vi và số đo.
Bổ sung, ưu tiên khi khác nhau: [mở .doc và nhập văn bản dài](../reports/brainstorm-261224-1058-doc-import-long-text-editing-report.md).

## Các giai đoạn

| Giai đoạn | Tên | Trạng thái | Cần trước |
|---|---|---|---|
| 1 | [Đọc văn bản dài theo phần](./phase-01-long-text-speech.md) | completed | |
| 2 | [Lấy chữ từ docx, doc và txt](./phase-02-document-reader.md) | chờ tệp thật | |
| 3 | [Giao diện trang giấy](./phase-03-speak-form-ui.md) | completed | 1, 2 |
| 4 | [Kiểm tra trên app thật và tài liệu](./phase-04-real-app-verification.md) | in-progress | 3 |

Giai đoạn 1 và 2 độc lập về logic nhưng cùng sửa `commands.rs`, `Cargo.toml`, `api.ts`, nên làm lần lượt.

## Điểm dừng

Chỗ nối cuối giai đoạn 1: người dùng đã nghe và chấp nhận ngày 24/12/2026.

## Tiêu chí hoàn thành

- Mở hoặc thả docx/doc/txt tiếng Việt: chữ đúng dấu, đúng thứ tự, gồm cả bảng; phông TCVN3 được chuyển sang Unicode.
- Văn bản dài: ô nhập tự mở rộng; đọc được phần chọn và từ con trỏ; đóng mở app còn bản nháp; quá 200.000 ký tự thì không đọc và có hướng dẫn.
- 2.000 ký tự: tiến độ tăng theo phần, ra một bản đọc, không mất chữ.
- Hủy xong trong khoảng 5 giây; câu ngắn kế tiếp đọc bình thường.
- Bản 20 phút phát và tua được, app không đứng.
- Dùng được bằng bàn phím; đúng ở sáng, tối và cửa sổ 1080×620.
- Câu ngắn hoạt động và nhanh như trước.

## Ngoài phạm vi

PDF, RTF, mục lục, chuyển mã VNI, txt mã TCVN3, nhiều tệp, nghe khi đang tạo, MP3, hủy khi chép lời.

## Ràng buộc

- Không phải kho git, không hoàn tác được: sửa từng phần nhỏ, không ghi đè tệp chưa đọc.
- Giữ màu, phông, tổ ong, danh sách bản đọc và trình phát.
- Không ghi mã giai đoạn của kế hoạch vào code.
