# Hướng dẫn phát triển Speech Bee

App desktop chạy offline: đọc văn bản tiếng Việt, nhân bản giọng từ file mẫu, chép lời từ file âm thanh.

## Cần có

- Windows 10/11 x64, Node.js 24, Rust stable từ 1.94, Visual Studio Build Tools (C++)
- Git Bash để chạy script tải mô hình

## Chạy lần đầu

```bash
npm install
bash scripts/download-test-assets.sh   # tải engine và mô hình, khoảng 1 GB
npm run tauri dev
```

Lần build Rust đầu tiên mất vài phút. Sau đó sửa giao diện là thấy ngay.

## Lệnh thường dùng

| Lệnh | Việc |
|---|---|
| `npm run tauri dev` | Chạy app khi phát triển |
| `npm run build` | Kiểm tra kiểu và build giao diện |
| `cargo test --manifest-path src-tauri/Cargo.toml` | Test phần Rust |
| `cargo test --manifest-path src-tauri/Cargo.toml -- --include-ignored --skip real_documents` | Thêm test cần mô hình đã tải |
| `SPEECH_BEE_DOCUMENTS=<thư mục> cargo test --manifest-path src-tauri/Cargo.toml --lib -- --ignored --nocapture real_documents` | In ra chữ lấy được từ các tệp Word có thật |
| `npm run package` | Tạo bộ cài Windows trong `release/` |

## Cấu trúc

```text
src/                    Giao diện React
├── styles/theme.css    Màu, font, bo góc: đổi giao diện ở đây
├── screens/            Ba màn hình: speak, transcribe, voices
├── components/         Trang giấy nhập văn bản, bảng tổ ong, sóng âm, các bản đã đọc, form tạo giọng
├── components/ui/      Component shadcn/ui, sửa trực tiếp được
├── hooks/              Danh sách giọng, đọc và hủy, bản nháp, kéo thả tệp, nghe thử, sáng/tối
├── lib/playback.ts     Mỗi lúc chỉ phát một âm thanh
└── lib/api.ts          Mọi lời gọi sang Rust, có kiểu
src-tauri/src/          Phần Rust
├── commands.rs         Các lệnh giao diện gọi được
├── tts.rs              Mở, gọi và tắt engine VieNeu
├── text_chunks.rs      Cắt văn bản dài thành từng phần
├── speech.rs           Đọc từng phần, ghép thành một WAV, báo tiến độ, hủy
├── document/           Lấy chữ từ .docx, .doc, .txt; đổi phông TCVN3 sang Unicode
├── stt.rs              Nhận dạng bằng sherpa-onnx
├── vietnote_text/      Dấu câu, viết hoa, chữ số cho VietNote
├── audio.rs            Đọc MP3/M4A/WAV..., ghi WAV, cắt file dài
└── paths.rs            Tìm thư mục engine và mô hình
```

## Cách hoạt động

- **TTS** là tiến trình riêng `vieneu.exe`, chỉ nghe `127.0.0.1` với cổng và khóa ngẫu nhiên. App tự mở lại nếu nó chết, và nó tự tắt khi app đóng hoặc crash.
- **Văn bản dài** được đọc từng phần tối đa 400 ký tự rồi ghép lại. Hủy có hiệu lực khi phần đang đọc xong, vì engine không dừng giữa chừng được. Mỗi lần đọc tối đa 200.000 ký tự: `MAX_SPEECH_CHARS` có ở `commands.rs` và `src/lib/speech-estimate.ts`, phải sửa cả hai.
- **Mở tệp** nhận tối đa 20 MB và 1 triệu ký tự. Loại tệp Word được nhận theo nội dung, không theo đuôi. Phông `.Vn*` (TCVN3) được đổi sang Unicode; phông VNI chỉ được cảnh báo.
- **Bản nháp** đang nhập nằm trong `localStorage` của app, bấm Xóa thì mất theo.
- **STT** chạy trong app. File dài được cắt thành đoạn tối đa 20 giây tại chỗ im lặng nhất.
- **Văn bản của VietNote** qua hai bước: đổi chữ thành số ("hai không hai lăm" → "2025"), rồi mô hình dấu câu thêm `, . ?` và viết hoa. Dấu câu tính trên cả bản ghi nên câu nằm vắt qua hai đoạn vẫn liền. Bước này dùng `onnxruntime.dll` trong `engines/vieneu/runtime/`.
- **Âm thanh tạm** nằm trong thư mục cache của app và bị xóa ở lần mở sau. Người dùng bấm lưu để giữ.
- **Giọng nhân bản** lưu ở `engines/vieneu/voices/`.
- App tìm `engines/` và `models/` theo thứ tự: biến `SPEECH_BEE_HOME`, các thư mục phía trên file `.exe`, rồi thư mục dữ liệu của người dùng.

## Bộ cài Windows

`npm run package` tạo `release/SpeechBee-<phiên bản>-setup.exe`, khoảng 700 MB, mất chừng 2 phút. Bộ cài chứa sẵn engine và mô hình nên máy đích không cần mạng. Sau khi cài chiếm khoảng 940 MB.

- Cài cho riêng người dùng, không cần quyền quản trị.
- Kèm 4 thư viện Visual C++ lấy từ Visual Studio Build Tools của máy đóng gói.
- Máy đích cần WebView2. Windows 11 và Windows 10 cập nhật đã có; nếu thiếu, bộ cài tải từ mạng.
- Ra bản mới: tăng `version` trong `src-tauri/tauri.conf.json`, đóng gói, rồi cài đè. Giọng đã tạo được giữ lại.
- Gỡ app vẫn để lại thư mục `engines/vieneu/voices` nếu có giọng đã tạo.
- Danh sách file đi kèm nằm ở `src-tauri/tauri.package.conf.json`, tách riêng để `tauri dev` không phải chép gần 1 GB.

## Đổi giao diện

Sửa các biến trong `src/styles/theme.css`: `:root` là nền sáng, `.dark` là nền tối. Ví dụ đổi màu chủ đạo bằng `--primary` và `--primary-foreground`. Thêm component: `npx shadcn@latest add <tên>`.

## Mã lấy từ VietNote

`src-tauri/src/vietnote_text/` chuyển từ [vietnote-asr](https://github.com/kaisye/vietnote-asr) (Apache-2.0, commit `aacfa6c`). `tests/fixtures/` chứa kết quả của bản gốc để đảm bảo bản Rust không lệch. Khi sửa quy tắc có chủ ý, sửa cả dòng tương ứng trong fixture.

## Giới hạn hiện tại

- Dấu câu của VietNote đôi khi đặt sai, nhất là dấu phẩy. Số bị cắt đôi giữa hai đoạn 20 giây sẽ không được ghép lại.
- Cả file âm thanh được nạp vào RAM: khoảng 700 MB cho mỗi giờ ở 48 kHz.
- Chưa hủy được khi đang tạo giọng hoặc chép lời.
- Tệp Word: không đọc số thứ tự tự động, header, footer, chú thích. Chữ đã xóa khi theo dõi thay đổi có thể còn sót trong `.doc`. Chưa mở được tệp có mật khẩu và Word 95 trở về trước.
- Bộ cài chưa ký số nên Windows SmartScreen có thể cảnh báo.
- Chưa kiểm tra trên macOS.

## Lỗi thường gặp

- **Tauri báo chưa cài Rust dù đã cài:** một mục trong PATH của Windows thừa dấu `"`. `npm run tauri` tự bỏ qua lỗi này; nên sửa luôn trong Environment Variables.
