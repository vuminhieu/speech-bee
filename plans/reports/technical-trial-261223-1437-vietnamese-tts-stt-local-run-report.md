---
type: technical-trial
date: 2026-12-23
topic: Chạy thử TTS, nhân bản giọng, STT tiếng Việt trên máy phát triển
status: complete, thiếu giọng người thật
---

# Kết quả chạy thử TTS và STT tiếng Việt

Bối cảnh: [báo cáo nghiên cứu](research-261223-1428-vietnamese-tts-stt-tauri-app-report.md).

## 1. Tóm tắt

- Chuỗi kỹ thuật chạy được trên Windows, chỉ CPU: TTS, nhân bản giọng, HTTP API nội bộ, STT bằng Rust.
- **VietNote nhỉnh hơn viet-asr**, rõ nhất ở câu lẫn tiếng Anh.
- **Chưa kết luận được về chất lượng thật.** Audio thử đều do TTS tạo ra: sạch, dễ nhận dạng hơn giọng người. Chưa ai nghe đánh giá.

Máy thử: Ryzen 5 7600X, 32 GB RAM, Windows 11. Không dùng GPU.

## 2. TTS (VieNeu v3 Turbo `base`, bản Rust v0.2.6)

| Phép thử | Kết quả |
|---|---|
| Tốc độ, 5 câu, 4 giọng Bắc/Trung/Nam | RTF 0,22–0,24, nhanh hơn thời gian thực khoảng 4 lần |
| Nạp mô hình | ~0,17 giây |
| Từ lúc gọi lệnh đến lúc có file, câu 4–9 giây | 1,3–2,5 giây |
| RAM đỉnh của server, có nhân bản giọng | 1.043 MB |
| Ngày, số tiền, phần trăm | STT nghe lại đúng `23/12/2026`, `1.250.000`, `15,5%` |

## 3. Nhân bản giọng

| Phép thử | Kết quả |
|---|---|
| Tạo giọng từ mẫu 5 giây | ~4,2 giây, làm một lần rồi lưu |
| Điểm giống giọng (engine tự chấm) | 0,879 (tác giả: từ 0,80 là rất giống) |
| HTTP: tạo giọng → đọc → xóa | 201 → 200 → 200 |
| Gọi không có API key | 401, đúng mong đợi |

Mẫu là giọng tổng hợp của chính engine, nên điểm 0,879 **không đại diện** cho giọng người thật thu bằng điện thoại.

## 4. STT (`sherpa-onnx` 2.0.4 cho Rust, int8, 4 luồng)

| Mô hình | RTF | Lỗi từ, 6 câu, 136 từ |
|---|---|---|
| VietNote streaming | 0,034 | 1 (0,7%) |
| VietNote offline | 0,015 | 2 (1,5%) |
| viet-asr | 0,016 | 8 (5,9%), trong đó 1 lỗi do viết "3" thay cho "ba" |

Mẫu quá nhỏ để xếp hạng hai bản VietNote.

Câu lẫn tiếng Anh, không tính vào WER, gốc "team marketing đã review xong campaign":

- VietNote (cả hai bản): `team marketing đã review xong campaign`
- viet-asr: `tim đã vi xong cam kết`

Đổi lại, viet-asr tự ra dấu câu, viết hoa và số. VietNote ra chữ thường, số viết bằng chữ. Phần hậu xử lý của VietNote chưa được thử; mô hình dấu câu đã tải sẵn.

## 5. Đóng gói

- Crate `sherpa-onnx` build được bằng MSVC có sẵn, liên kết tĩnh, ~46 giây lần đầu. Có một cảnh báo linker `LNK4098`, chưa ảnh hưởng khi chạy.
- `vieneu.exe` không có chữ ký số. Defender không phát hiện mối đe dọa.
- Engine không thấy ffmpeg, chỉ đọc WAV trực tiếp. App nên tự đổi MP3/M4A sang WAV trước khi gửi.

## 6. Thư mục

```text
speech_bee/
├── engines/
│   ├── downloads/          file zip gốc
│   └── vieneu/             engine TTS, kèm models/ và voices/ riêng (481 MB)
├── models/stt/
│   ├── vietnote-78m/       offline/, streaming/, punct/
│   └── viet-asr-86m/
├── samples/
│   ├── voices/             đặt giọng mẫu thật ở đây
│   ├── recordings/         đặt file ghi âm thật ở đây
│   └── texts/              câu dùng để thử
├── outputs/tts, outputs/stt   kết quả lần chạy này
├── scripts/download-test-assets.sh
├── tools/stt-bench/        chương trình Rust đo STT
└── plans/reports/
```

Mô hình VieNeu nằm trong `engines/vieneu/models` vì engine tự quản lý thư mục đó. Script ghim phiên bản và mã băm cho engine và mô hình STT; riêng mô hình VieNeu theo nhánh `main`, chưa ghim.

## 7. Bước tiếp theo

1. Nghe các file trong `outputs/tts`.
2. Chép 5–10 giọng mẫu (WAV, 4–8 giây, một người nói) vào `samples/voices`; chép file ghi âm thật vào `samples/recordings`, kèm `.txt` cùng tên nếu có lời đúng.
3. Chạy lại phép thử với dữ liệu thật, rồi chốt mô hình.
4. Dựng khung Tauri + React.

## 8. Câu hỏi chưa giải quyết

1. Chất lượng giọng nghe có đạt không?
2. Nội dung thật có lẫn nhiều tiếng Anh không?
