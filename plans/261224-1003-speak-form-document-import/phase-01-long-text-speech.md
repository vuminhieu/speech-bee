---
phase: 1
title: "Đọc văn bản dài theo phần"
status: completed
priority: P1
dependencies: []
---

# Giai đoạn 1: Đọc văn bản dài theo phần

## Mục tiêu

`synthesize` cắt văn bản, đọc từng phần, báo tiến độ, hủy được, ghép thành một WAV. Trình phát không phải nạp cả tệp.

## Số đo làm cơ sở

- Engine trả WAV 48 kHz, 16-bit, mono. Khoảng 76 ký tự/giây.
- Mỗi WAV có lặng đầu ~0,07 giây, lặng cuối ~0,25–0,33 giây. Bên trong, engine nghỉ ~0,5 giây giữa câu, ~0,8 giây giữa đoạn.
- Ghép thẳng chỉ nghỉ ~0,3 giây, nên chèn thêm **0,2 giây giữa câu** và **0,45 giây giữa đoạn**.
- Đóng kết nối không dừng engine: phần phải ngắn thì hủy mới nhanh.
- `***` vẫn sinh ra âm thanh, `- - -` ra im lặng: bỏ phần không có chữ hay số.

## Thiết kế

```rust
// text_chunks.rs, hàm thuần, không phụ thuộc Tauri
pub enum Gap { None, Sentence, Paragraph }
pub struct Chunk { pub text: String, pub gap_before: Gap }
pub fn split(text: &str) -> Vec<Chunk>   // MAX_CHARS = 400, đếm theo chars()

// commands.rs
struct SpeechProgress { done: usize, total: usize, done_share: f64 } // share tính theo ký tự
synthesize(text, voice, speed, on_progress: Channel<SpeechProgress>) -> Result<Option<Speech>, String> // None = đã hủy
cancel_speech()
struct Clip { path, seconds, peaks: Vec<f32> }  // tối đa 1.000 đỉnh, 0..=1
```

- Cắt: gom các câu liền nhau cho tới 400 ký tự, ưu tiên cắt ở ranh giới đoạn, rồi `. ! ? …` (kèm ngoặc đóng) theo sau là khoảng trắng, rồi `, ; :`, cuối cùng là khoảng trắng.
- Giữ xuống dòng bên trong một phần để engine tự nghỉ.
- Văn bản vừa một phần: gửi nguyên như hiện nay, không chèn lặng.
- Ghi thẳng ra một `hound::WavWriter`; từ chối phần có định dạng khác phần đầu.
- Lỗi một phần: thử lại đúng một lần rồi mới báo. Lỗi hoặc hủy: xóa tệp dở.
- Hủy: cờ `AtomicBool` trong state, đặt lại khi bắt đầu, kiểm tra giữa các phần.
- `peaks` tính khi ghi (gom nhỏ rồi rút xuống ≤1.000), dùng chung cho `prepare_reference`.

## Tệp

- Tạo: `src-tauri/src/text_chunks.rs`, `src-tauri/src/speech_file.rs` (ghép WAV, đỉnh sóng)
- Sửa: `src-tauri/src/commands.rs`, `src-tauri/src/lib.rs`, `src/lib/api.ts`, `src/components/waveform.tsx`, `src/screens/speak-screen.tsx` (chỉ cho khớp chữ ký mới)

## Các bước

1. Viết `text_chunks.rs` kèm test.
2. Viết `speech_file.rs` kèm test.
3. Nối vào `synthesize`, thêm `cancel_speech`, đăng ký trong `lib.rs`.
4. Cập nhật `api.ts`; `speak-screen` xử lý `null` khi hủy.
5. `waveform.tsx`: truyền `peaks: [clip.peaks]` và `duration`. Xác nhận trong tab Network rằng tệp không bị tải trọn, và vùng chọn của form tạo giọng vẫn chạy.
6. Test cần engine (`#[ignore]`): tạo bản ~2.000 ký tự theo cách cũ và mới vào `outputs/` để nghe so sánh.
7. Người dùng nghe và xác nhận chỗ nối.

## Test

- Bỏ khoảng trắng thì các phần ghép lại bằng văn bản gốc (trừ phần chỉ có ký hiệu); không phần nào quá 400 ký tự.
- Câu dài không dấu câu, từ dài hơn 400 ký tự, CRLF, `3.5`, `"Đi thôi!" anh nói`, văn bản rỗng.
- Tổng mẫu WAV bằng tổng các phần cộng khoảng lặng; phần khác định dạng bị từ chối.
- Hủy giữa chừng trả `None` và không để lại tệp.

## Hoàn thành khi

- [x] `cargo test` đạt, gồm cả `--include-ignored` nơi có mô hình
- [x] Chỗ nối được người dùng chấp nhận
- [x] Câu ngắn không chậm hơn trước
- [x] Bản 20 phút phát, tua được (Chrome, backend giả lập; app thật ở giai đoạn 4)

## Rủi ro

- Ngữ điệu đổi giữa các phần: engine vốn tự cắt 180 ký tự nên ít khả năng, vẫn phải nghe.
- Wavesurfer có thể vẫn tải tệp dù có `peaks`: nếu vậy truyền thẻ `<audio>` riêng qua tùy chọn `media`.
