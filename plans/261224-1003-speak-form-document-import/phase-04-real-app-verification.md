---
phase: 4
title: "Kiểm tra trên app thật và tài liệu"
status: in-progress
priority: P2
dependencies: [3]
---

# Giai đoạn 4: Kiểm tra trên app thật và tài liệu

## Mục tiêu

Xác nhận những gì backend giả lập không kiểm được, rồi cập nhật tài liệu.

## Các bước

1. Chạy `npm run tauri dev`. Báo người dùng trước nếu app của họ đang mở: mở lại app sẽ xóa các bản đọc chưa lưu.
2. Mở và thả docx, txt thật; thử `.doc`, PDF, docx có mật khẩu.
3. Đọc ~2.000 ký tự: tiến độ, một bản đọc, nghe chỗ nối, lưu WAV.
4. Hủy giữa chừng, đo thời gian, rồi đọc ngay một câu ngắn.
5. Tạo một bản ~20 phút, chạy nền trong lúc làm việc khác: đo RAM, phát, tua.
6. Bấm Dán: không có hộp hỏi quyền.
7. Đi hết form chỉ bằng bàn phím.
8. Cập nhật `docs/development-guide.md`: cấu trúc tệp, cách cắt phần, định dạng nhận được, giới hạn (bỏ dòng "chưa hủy được khi đang tạo giọng", thêm số thứ tự tự động và phông cũ).
9. Hỏi người dùng trước khi chạy `npm run package` để làm mới bộ cài.

## Hoàn thành khi

- [ ] Mọi tiêu chí trong [plan.md](./plan.md) được kiểm tra trên app thật
- [x] Tài liệu khớp hành vi
- [x] Báo rõ mục nào chưa kiểm được: kéo thả bằng chuột và hộp chọn tệp trên app thật, bản ~20 phút từ engine thật, đi hết form bằng bàn phím

## Rủi ro

- Thiếu docx thật, nhất là tệp phông cũ: nếu người dùng không có, chỉ kiểm được bằng tệp tự tạo và phải nói rõ.
