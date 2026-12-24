---
type: research
date: 2026-12-24
topic: Kiểm tra và cập nhật phiên bản engine, mô hình AI
status: complete, chưa sửa mã
---

# Kiểm tra và cập nhật phiên bản engine, mô hình AI

Thời điểm tra cứu: 24/12/2026, khoảng 13:45 (giờ Bangkok).

## 1. Kết luận

- **Làm được.** GitHub, Hugging Face và crates.io đều có API công khai, không cần tài khoản.
- **Hiện có một bản mới:** engine đọc VieNeu-TTS-Rust v0.2.7, ra 13:20 hôm nay. App đang ghim v0.2.6. Các mô hình đang dùng chưa có bản mới.
- **Nên tự động kiểm tra, không nên tự động cài thẳng từ nguồn gốc.** Bản mới có thể đổi API, đổi giấy phép hoặc cho kết quả kém hơn.
- **Đề xuất:** làm script kiểm tra cho người phát triển trước. Nút cập nhật trong app để sau, và chỉ nhận các bản nhóm đã thử.

## 2. Hiện trạng

| Thành phần | Đang dùng | Mới nhất | Trạng thái |
|---|---|---|---|
| VieNeu-TTS-Rust (engine đọc) | v0.2.6 | **v0.2.7**, 24/12/2026 | **Có bản mới** |
| VieNeu-TTS v3 Turbo (mô hình đọc) | `model.safetensors` `119003a9…` | Cùng hash | Mới nhất |
| Bộ mã hóa giọng, khử nhiễu | `a6ac6a63…`, `b7621953…` | Cùng hash | Mới nhất |
| MOSS Audio Tokenizer Nano | `34d9880d…` | Cùng hash | Mới nhất |
| VietNote 78M | commit `250d1d71` | Cùng commit | Mới nhất |
| viet-asr | commit `49150f8a` | Cùng commit | Mới nhất |
| sherpa-onnx (crate) | 2.0.4 | 2.0.4, 09/12/2026 | Mới nhất |
| vietnote-asr (mã đã chuyển sang Rust) | commit `aacfa6c` | Release v1.0.0; chưa so commit | Chưa rõ |
| `sea_g2p.bin` (phiên âm) | `4346e690…` | Engine không ghi nguồn trong manifest | Chưa rõ |

### v0.2.7 có gì

Theo changelog của tác giả, chưa chạy thử:

- Sửa lỗi chấm điểm giọng bị lẫn giữa các giọng nhân bản. Có liên quan tới tính năng **Giọng của tôi**.
- Thêm `--clone-candidates 1–4`, mặc định 4. Đặt 1 nhanh hơn khoảng 6 lần trên CPU, đổi lại bỏ bước chọn bản giống giọng nhất.
- Giữ nguyên `models/` và `voices/`, đọc được tệp giọng cũ.

Nên lên bản này, sau khi thử lại đọc, tạo giọng và chép lời.

## 3. Cách kiểm tra từng nguồn

| Nguồn | API | So sánh bằng |
|---|---|---|
| Engine VieNeu | `api.github.com/repos/vuisme/VieNeu-TTS-Rust/releases/latest` | `tag_name`; `assets[].digest` cho sẵn SHA-256 |
| Tệp mô hình | `huggingface.co/api/models/<repo>/paths-info/main` | `lfs.oid`, chính là SHA-256 của tệp |
| Mô hình thế hệ mới | `huggingface.co/api/models?author=<tác giả>&sort=createdAt&direction=-1` | Repo chưa có trong danh sách đã biết |
| sherpa-onnx | `crates.io/api/v1/crates/sherpa-onnx` | Phiên bản ổn định mới nhất |

Phiên bản engine đã cài: `vieneu.exe --version` in ra `VieNeu-TTS-Rust v0.2.6`.

Giới hạn khi không đăng nhập: GitHub 60 lượt/giờ, Hugging Face 500 lượt/5 phút, tính theo IP. Kiểm tra mỗi ngày một lần là thừa đủ.

### Bốn chỗ dễ sai

1. **Commit mới không có nghĩa là mô hình mới.** Ba commit gần nhất của viet-asr chỉ sửa phần giới thiệu. Phải so hash của tệp đang dùng.
2. **Mô hình mới thường nằm ở repo khác.** VieNeu v2, v3 Turbo và v3 Nano là ba repo riêng. Chỉ theo dõi repo hiện tại sẽ bỏ lỡ, nên cần theo dõi cả tác giả. Tác giả khác thì vẫn phải tìm thủ công.
3. **Không lấy release đầu danh sách của sherpa-onnx.** Đầu danh sách đang là `nightly` và `mt-models`, không phải bản ổn định. Dùng crates.io.
4. **Mới hơn không chắc tốt hơn.** Tháng 9/2026, trọng số VieNeu v3 Turbo từng bị quay về bản cũ rồi khôi phục lại ngay trong ngày.

## 4. Vướng mắc trong mã hiện tại

1. **Đổi số phiên bản trong script tải chưa đủ để nâng engine.** `scripts/download-test-assets.sh` chỉ giải nén khi chưa có `vieneu.exe`, nên máy đã cài sẽ giữ bản cũ mà không báo gì.
2. **Mô hình đọc không được ghim.** Engine tải theo nhánh `main`. Hai máy cài khác ngày có thể nhận hai mô hình khác nhau.
3. **Nâng engine có thể ảnh hưởng tới chép lời.** Phần dấu câu của VietNote dùng `onnxruntime.dll` trong thư mục engine, nên phải thử cả hai.
4. **sherpa-onnx không cập nhật riêng được.** Nó liên kết tĩnh vào app, muốn đổi phải build và phát hành lại.
5. **App không biết phiên bản nào đang cài.** Hiện chỉ kiểm tra tệp có tồn tại hay không.
6. **App đã cài không đọc được GitHub của dự án.** API trả 404 khi không đăng nhập, nhiều khả năng do repo riêng tư. Không nhúng token GitHub vào app; cần một nơi khác để đặt danh sách cập nhật.

## 5. So sánh phương án

| Phương án | Ưu | Nhược | Đánh giá |
|---|---|---|---|
| A. Script kiểm tra cho người phát triển | Nhỏ, không đụng tới app, luôn thử trước khi phát hành | Người dùng nhận qua bộ cài mới, khoảng 700 MB | **Làm trước** |
| B. App cập nhật theo danh sách nhóm đã duyệt | Người dùng bấm một nút, chỉ tải phần đổi | Cần nơi lưu, ký danh sách, quay lui khi lỗi | Làm khi có nhiều người dùng hoặc cập nhật thường xuyên |
| C. App cài thẳng bản mới nhất từ nguồn gốc | Nhanh nhất | Chưa ai thử; bản lỗi tới mọi máy; chạy `.exe` lạ không qua kiểm duyệt | **Không làm** |
| D. Tauri updater | Có sẵn, bắt buộc ký | Trên Windows tải lại cả bộ cài, tức khoảng 700 MB mỗi lần | Chỉ hợp khi tách mô hình khỏi bộ cài |

## 6. Đề xuất

### Bước 1: script cho người phát triển

Chuyển mọi phiên bản đang ghim vào một tệp, dùng chung cho script tải và script kiểm tra:

```json
{
  "vieneu-engine": {
    "source": "github-release",
    "repo": "vuisme/VieNeu-TTS-Rust",
    "version": "v0.2.6",
    "asset": "vieneu-windows-x86_64.zip",
    "sha256": "0a4640c7d27994735e3fa334f996b7d70d1869ef818833ab815079a1dc529fbd"
  },
  "vieneu-model": {
    "source": "huggingface",
    "repo": "pnnbao-ump/VieNeu-TTS-v3-Turbo",
    "revision": "b5daee790bf7f94da74232259b4d8388dd2b80a7",
    "files": {
      "update/model.safetensors": "119003a9e121760d1c3b9b50bd675bfde8d5f3de2b12641cf97a17d3883a5da7"
    }
  }
}
```

Việc cần làm:

1. `npm run check-updates` in bảng: đang dùng, mới nhất, link thay đổi, giấy phép có đổi không, repo mới của tác giả.
2. Sửa script tải để so phiên bản engine rồi thay `vieneu.exe`, `assets/`, `runtime/`. **Không đụng tới `voices/` và `models/`.**
3. Kiểm hash mô hình đọc sau khi engine tải xong. Lệch với bản ghim thì báo lỗi.
4. Có thể chạy hằng tuần bằng GitHub Actions và tự mở issue khi có bản mới.

Quy trình nâng cấp: kiểm tra → đọc thay đổi và giấy phép → đổi bản ghim → chạy `cargo test … --include-ignored` → so chất lượng → đóng gói.

So chất lượng chép lời đã có `tools/stt-bench`, nhưng cần thêm bản ghi giọng người thật. Chất lượng giọng đọc phải nghe trực tiếp.

### Bước 2: cập nhật trong app, chỉ khi cần

```text
Mở app → đọc danh sách đã duyệt, tối đa 1 lần/ngày
       → báo "Có bản mới" → người dùng bấm Cập nhật
       → tải vào thư mục tạm → kiểm chữ ký và SHA-256
       → dừng engine → đổi thư mục → chạy thử /health và đọc một câu
       → lỗi: trả lại bản cũ
```

- Mất mạng thì bỏ qua, app vẫn chạy bình thường.
- Có chỗ tắt việc kiểm tra, vì app đang cam kết xử lý ngay trên máy.
- Danh sách ghi rõ phiên bản app tối thiểu, tránh engine mới chạy với app cũ.
- Danh sách phải được ký. Chỉ kiểm hash thì không đủ nếu nơi lưu danh sách bị chiếm.
- `reqwest` trong app đang tắt TLS, phải bật để tải qua HTTPS.

## 7. Mô hình nên theo dõi

| Mô hình | Ghi chú |
|---|---|
| `blaze-voice-ai/vienue-v3-turbo-enhanced` | Engine hỗ trợ sẵn qua `--model enhanced`. Apache-2.0, cập nhật 23/11/2026. Phải đăng nhập Hugging Face và chấp nhận điều kiện để tải. Chưa nghe thử |
| `pnnbao-ump/VieNeu-TTS-v3-Nano` | Nhẹ hơn nhưng chỉ 24 kHz, so với 48 kHz của Turbo. Không phải bản thay thế tốt hơn |

VietNote từng đổi giấy phép trọng số sang CC BY-NC-SA 4.0 ngày 25/11/2026. Vì vậy script cần báo cả thay đổi giấy phép.

## 8. Phương pháp và nguồn

Gọi trực tiếp API của các nguồn, băm tệp trên máy, đọc mã dự án và tài liệu chính thức. Chưa cài hay chạy v0.2.7.

- [VieNeu-TTS-Rust v0.2.7](https://github.com/vuisme/VieNeu-TTS-Rust/releases/tag/v0.2.7), [changelog](https://github.com/vuisme/VieNeu-TTS-Rust/blob/v0.2.7/CHANGELOG.md), [hướng dẫn nâng cấp](https://github.com/vuisme/VieNeu-TTS-Rust/blob/v0.2.7/docs/UPGRADE.md)
- [VieNeu-TTS v3 Turbo](https://huggingface.co/pnnbao-ump/VieNeu-TTS-v3-Turbo/commits/main), [VietNote](https://huggingface.co/Kaisye/VietNote-Zipformer-78M-Streaming/commits/main), [viet-asr](https://huggingface.co/coflar-ai/viet-asr/commits/main)
- [sherpa-onnx trên crates.io](https://crates.io/crates/sherpa-onnx)
- [Giới hạn API Hugging Face](https://huggingface.co/docs/hub/rate-limits)
- [Tauri updater](https://v2.tauri.app/plugin/updater/)

## 9. Câu hỏi chưa giải quyết

1. Ai cần cập nhật: chỉ người phát triển, hay cả người dùng đã cài app?
2. Nếu cần cập nhật trong app, danh sách và tệp đặt ở đâu?
3. `--hf-rev` của engine có ghim được mô hình `base` không? Phần trợ giúp chỉ nhắc tới nó cùng `--hf-repo`.
