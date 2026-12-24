---
title: Khung app Speech Bee
status: completed
created: 2026-12-23
---

# Khung app Speech Bee

Cơ sở: [nghiên cứu](../reports/research-261223-1428-vietnamese-tts-stt-tauri-app-report.md), [kết quả chạy thử](../reports/technical-trial-261223-1437-vietnamese-tts-stt-local-run-report.md).

## Phạm vi

| Hạng mục | Trạng thái |
|---|---|
| Khung Tauri 2 + React + TypeScript + Tailwind + shadcn/ui, sáng/tối | xong |
| Đọc văn bản: chọn giọng, tốc độ, nghe, lưu WAV | xong |
| Thư viện giọng: tải mẫu, chọn đoạn, nhân bản, xóa | xong |
| File âm thanh thành văn bản, chọn VietNote hoặc viet-asr | xong |
| Dấu câu, viết hoa, chữ số cho VietNote | xong |
| Bộ cài Windows offline (NSIS) | xong |

## Để sau

- Ghi âm trực tiếp, xuất SRT, lịch sử
- macOS

## Chưa kiểm tra

- Bấm qua hộp thoại chọn file và lưu file của Windows (đã thử kéo thả)
- Giọng người thật, file ghi âm dài
- Bộ cài trên một máy Windows khác; macOS

## Tiêu chí xong

- App mở được, engine TTS tự chạy và tự tắt theo app
- Ba luồng trên chạy với mô hình thật; test Rust, typecheck, build đều qua
