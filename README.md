# Speech Bee

Ứng dụng desktop cho tiếng Việt: đọc văn bản thành giọng nói, tạo giọng riêng từ bản ghi âm và chép lời từ tệp âm thanh. Mọi xử lý diễn ra ngay trên máy của bạn.

Phiên bản 0.1.0, chạy trên Windows 10/11 x64. Dự án nội bộ, phi thương mại.

## Mục lục

- [Tính năng](#tính-năng)
- [Cài đặt để sử dụng](#cài-đặt-để-sử-dụng)
- [Bắt đầu phát triển](#bắt-đầu-phát-triển)
- [Các lệnh](#các-lệnh)
- [Kiến trúc](#kiến-trúc)
- [Cấu trúc thư mục](#cấu-trúc-thư-mục)
- [Cấu hình và dữ liệu](#cấu-hình-và-dữ-liệu)
- [Kiểm thử](#kiểm-thử)
- [Đóng gói và ra bản mới](#đóng-gói-và-ra-bản-mới)
- [Giới hạn](#giới-hạn)
- [Lỗi thường gặp](#lỗi-thường-gặp)
- [Giấy phép và nguồn](#giấy-phép-và-nguồn)

## Tính năng

### Đọc văn bản

- Nhập, dán, hoặc mở tệp `.docx`, `.doc`, `.txt` bằng nút **Mở tệp** hay kéo thả.
- Tự đổi phông cũ `.VnTime` (TCVN3) sang Unicode. Phông VNI chỉ được cảnh báo.
- Đọc cả bài, đọc phần bôi đen, hoặc đọc từ con trỏ. Mỗi lần tối đa 200.000 ký tự.
- Chỉnh tốc độ từ 0,5× đến 2×, theo dõi tiến độ và hủy giữa chừng.
- Tự lưu bản nháp. Lưu bản đọc thành tệp WAV.

### Giọng của tôi

- Tạo giọng từ một đoạn mẫu dài 3 đến 8 giây, chọn ngay trên sóng âm.
- Nhận WAV, MP3, M4A, MP4, AAC, FLAC, OGG.

> Chỉ tạo giọng khi người có giọng nói đó đã đồng ý. Ứng dụng yêu cầu xác nhận điều này trước khi tạo.

### Chép lời từ tệp

- Nhận cùng các định dạng âm thanh như trên và chia lời chép theo mốc thời gian.
- Có hai bộ nhận dạng: **VietNote** chính xác hơn, nhất là khi lẫn tiếng Anh; **viet-asr** nhẹ hơn.
- Tự thêm dấu câu, viết hoa và đổi số đọc thành chữ số ("hai không hai lăm" → "2025").
- Sao chép hoặc lưu thành tệp TXT.

## Cài đặt để sử dụng

1. Lấy tệp `SpeechBee-<phiên bản>-setup.exe` từ người phụ trách dự án, hoặc [tự đóng gói](#đóng-gói-và-ra-bản-mới). Bộ cài không nằm trong repo vì nặng khoảng 700 MB.
2. Chạy bộ cài. Không cần quyền quản trị.
3. Mở **Speech Bee**. Engine và mô hình đã có sẵn, không phải tải thêm.

Sau khi cài, ứng dụng chiếm khoảng 940 MB. Bộ cài chưa ký số nên Windows SmartScreen có thể cảnh báo. Máy thiếu WebView2 cần có mạng khi cài.

## Bắt đầu phát triển

### Cần có

| Công cụ | Ghi chú |
|---|---|
| Windows 10/11 x64 | Chưa kiểm tra trên macOS |
| Node.js 24 | Kèm npm |
| Rust stable | Từ 1.94 |
| Visual Studio Build Tools | Chọn phần phát triển C++ |
| Git Bash | Để chạy script tải mô hình |

### Các bước

```bash
git clone https://github.com/vuminhieu/speech-bee.git
cd speech-bee
npm install
bash scripts/download-test-assets.sh   # engine và mô hình, khoảng 1 GB
npm run tauri dev
```

Lần biên dịch Rust đầu tiên mất vài phút. Script tải bỏ qua những tệp đã có, nên chạy lại được nếu đứt mạng.

## Các lệnh

| Lệnh | Việc |
|---|---|
| `npm run tauri dev` | Chạy ứng dụng khi phát triển |
| `npm run typecheck` | Kiểm tra kiểu TypeScript |
| `npm run build` | Kiểm tra kiểu và build giao diện |
| `npm run package` | Tạo bộ cài Windows trong `release/` |
| `cargo test --manifest-path src-tauri/Cargo.toml` | Chạy test Rust |

## Kiến trúc

```mermaid
flowchart LR
  UI["Giao diện<br/>React + TypeScript"] -->|Lệnh Tauri| Core["Phần lõi<br/>Rust"]
  Core -->|HTTP trên 127.0.0.1| TTS["vieneu.exe<br/>đọc và nhân bản giọng"]
  Core --> STT["sherpa-onnx<br/>VietNote hoặc viet-asr"]
  STT --> Text["Chữ số, dấu câu, viết hoa<br/>cho VietNote"]
  Core --> Doc["Lấy chữ từ<br/>.docx, .doc, .txt"]
```

- **Đọc văn bản** chạy trong tiến trình riêng, chỉ nghe trên `127.0.0.1` với cổng và khóa ngẫu nhiên. Văn bản dài được đọc từng phần rồi ghép thành một tệp WAV.
- **Chép lời** chạy trong chính ứng dụng. Tệp dài được cắt ở chỗ im lặng nhất, mỗi đoạn tối đa 20 giây.

| Phần | Công nghệ |
|---|---|
| Khung ứng dụng | Tauri 2 |
| Giao diện | React 19, TypeScript, Vite, Tailwind CSS 4, shadcn/ui |
| Sóng âm | wavesurfer.js |
| Giọng nói | VieNeu-TTS v3 Turbo qua VieNeu-TTS-Rust 0.2.6 |
| Nhận dạng | sherpa-onnx 2.0.4 |
| Dấu câu | ONNX Runtime |

Chi tiết nằm trong [hướng dẫn phát triển](docs/development-guide.md).

## Cấu trúc thư mục

```text
├── src/                 Giao diện React
│   ├── screens/         Ba màn hình: đọc, chép lời, giọng
│   ├── components/      Thành phần giao diện
│   ├── hooks/           Trạng thái và hành vi dùng chung
│   ├── lib/api.ts       Mọi lời gọi sang Rust
│   └── styles/theme.css Màu, font, nền sáng và tối
├── src-tauri/           Phần Rust, cấu hình Tauri và test
├── scripts/             Tải mô hình, chạy Tauri, đóng gói
├── samples/texts/       Văn bản mẫu
├── tools/stt-bench/     Công cụ so tốc độ và độ chính xác khi chép lời
├── docs/                Tài liệu phát triển
└── plans/               Kế hoạch và báo cáo nghiên cứu
```

Các thư mục sau chỉ có trên máy, không đưa lên Git: `engines/`, `models/`, `outputs/`, `release/`, `samples/voices/`, `samples/recordings/`.

## Cấu hình và dữ liệu

Ứng dụng chạy được ngay, không cần tệp `.env`.

| Biến môi trường | Tác dụng |
|---|---|
| `SPEECH_BEE_HOME` | Thư mục chứa `engines/` và `models/`. Nếu không đặt, ứng dụng tìm ở các thư mục phía trên tệp `.exe`, rồi tới thư mục dữ liệu của người dùng |
| `SPEECH_BEE_DOCUMENTS` | Chỉ dùng khi test: thư mục chứa tệp Word thật |

| Dữ liệu | Nơi lưu |
|---|---|
| Giọng đã tạo | `engines/vieneu/voices/` |
| Bản nháp đang nhập | Bộ nhớ cục bộ của ứng dụng |
| Âm thanh vừa tạo | Thư mục cache, **bị xóa ở lần mở sau** nếu chưa lưu |

## Kiểm thử

```bash
# Test nhanh, không cần mô hình
cargo test --manifest-path src-tauri/Cargo.toml

# Thêm test dùng engine và mô hình đã tải
cargo test --manifest-path src-tauri/Cargo.toml -- --include-ignored --skip real_documents

# In ra chữ lấy được từ các tệp Word thật
SPEECH_BEE_DOCUMENTS=/duong/dan/thu-muc cargo test --manifest-path src-tauri/Cargo.toml --lib -- --ignored --nocapture real_documents
```

Giao diện chưa có test tự động. Khi sửa giao diện, chạy `npm run typecheck` rồi thử trong ứng dụng.

## Đóng gói và ra bản mới

1. Tăng `version` trong `src-tauri/tauri.conf.json`.
2. Chạy `npm run package`.
3. Lấy bộ cài `release/SpeechBee-<phiên bản>-setup.exe`.

Cài đè lên bản cũ vẫn giữ các giọng đã tạo.

## Giới hạn

- Tệp Word: không đọc số thứ tự tự động, đầu trang, chân trang và chú thích. Không mở được tệp có mật khẩu hoặc từ Word 95 trở về trước.
- Chữ đã xóa khi theo dõi thay đổi có thể còn sót lại khi đọc tệp `.doc`.
- Chưa hủy được khi đang tạo giọng hoặc chép lời.
- Chép lời nạp cả tệp âm thanh vào RAM, khoảng 700 MB cho mỗi giờ ở 48 kHz.
- Dấu câu do VietNote thêm đôi khi sai, nhất là dấu phẩy.

## Lỗi thường gặp

| Hiện tượng | Cách xử lý |
|---|---|
| Tauri báo chưa cài Rust dù đã cài | Dùng `npm run tauri dev` thay vì gọi Tauri trực tiếp. Nguyên nhân thường là một mục trong PATH thừa dấu `"` |
| Khi đóng gói báo `Thiếu engines/...` hoặc `Thiếu models/...` | Chạy lại `bash scripts/download-test-assets.sh` |
| Khi đóng gói báo thiếu thư viện Visual C++ | Cài Visual Studio Build Tools với phần C++ |
| Màn chép lời báo "Chưa tải mô hình này" | Chạy lại script tải, hoặc kiểm tra `SPEECH_BEE_HOME` |

## Giấy phép và nguồn

Mã nguồn của Speech Bee chưa có giấy phép phát hành. Các thành phần chính của bên thứ ba:

| Thành phần | Giấy phép |
|---|---|
| [VieNeu-TTS-Rust](https://github.com/vuisme/VieNeu-TTS-Rust) | Apache-2.0 |
| [VieNeu-TTS v3 Turbo](https://huggingface.co/pnnbao-ump/VieNeu-TTS-v3-Turbo) | Apache-2.0 |
| [vietnote-asr](https://github.com/kaisye/vietnote-asr), nguồn của `src-tauri/src/vietnote_text/` | Apache-2.0 |
| [Mô hình VietNote 78M](https://huggingface.co/Kaisye/VietNote-Zipformer-78M-Streaming) | **CC BY-NC-SA 4.0, không dùng cho mục đích thương mại** |
| [viet-asr](https://huggingface.co/coflar-ai/viet-asr) | Apache-2.0 |

Bộ cài có kèm mô hình VietNote, nên cũng chỉ được chia sẻ cho mục đích phi thương mại.
