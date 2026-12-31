# Speech Bee

**Biến phim và video tiếng Anh, tiếng Trung, tiếng Nhật thành bản tiếng Việt, có vietsub, có lồng tiếng, ngay trên máy tính của bạn.**

Kéo video vào, máy chép lời và dịch, rồi dừng lại để bạn duyệt từng câu. Bấm một nút là có video mới: phụ đề Việt trên hình, giọng Việt đọc theo lời thoại, nhạc nền và tiếng động vẫn còn nguyên. Video không rời khỏi máy của bạn.

**[Tải bản mới nhất](https://github.com/vuminhieu/speech-bee/releases/latest)** cho Windows 10/11 · [Hướng dẫn sử dụng](docs/user-guide.md) · [Có gì mới](docs/release-notes.md)

[![Video hướng dẫn nhanh, 26 giây](docs/images/huong-dan-nhanh.gif)](https://github.com/vuminhieu/speech-bee/raw/main/docs/huong-dan-nhanh.mp4)

Bấm vào hình để tải bản có tiếng (1 MB). Lời thuyết minh do chính Speech Bee đọc.

## Ba kiểu video để chọn

| Kiểu | Bạn nhận được | Hợp khi |
|---|---|---|
| **Vietsub** | Tiếng gốc giữ nguyên, thêm phụ đề Việt | Muốn nghe giọng diễn viên thật, và có video nhanh nhất |
| **Lồng tiếng** | Giọng Việt trên lời gốc nhỏ, không có phụ đề | Muốn nghe mà không phải đọc chữ |
| **Cả hai** | Giọng Việt trên lời gốc nhỏ, kèm phụ đề Việt | Muốn vừa nghe vừa đọc |

Máy cần bao lâu cho một tập 45 phút, chưa tính lúc bạn duyệt:

| | Vietsub | Cả hai |
|---|---|---|
| Phim tiếng Anh | khoảng 13 phút | khoảng 30 phút |
| Phim tiếng Trung | khoảng 25 phút | khoảng 40 phút |
| Phim tiếng Nhật | khoảng 13 phút | khoảng 30 phút |

Đây là ước tính với phụ đề in vào hình, trên máy có card NVIDIA 12 GB. Card 6 GB cần thêm khoảng 7 phút cho bước dịch; card AMD chưa được đo. Ứng dụng báo thời gian dự kiến cho từng video trước khi bạn bắt đầu.

## Điểm nổi bật

- **Bạn duyệt trước khi ra video.** Sửa câu dịch, đổi xưng hô cho cả nhân vật, dạy máy tên riêng.
- **Che phụ đề gốc in sẵn trên hình.** Máy tìm chỗ phụ đề cũ, làm mờ hoặc phủ đen, rồi đặt phụ đề Việt vào đó.
- **Làm cả phim nhiều tập.** Thả cả thư mục vào rồi để máy chạy qua đêm. Tên riêng và giọng đọc dùng chung cho cả phim.
- **Tận dụng phụ đề có sẵn.** Lấy lời từ tệp `.srt`, `.vtt`, hoặc từ phụ đề trong video.
- **33 giọng Việt, thêm giọng của riêng bạn.** Bạn chọn giọng cho từng nhân vật, và cho từng câu đọc **Vui**, **Buồn** hoặc **Giận**.
- **Tự kiểm video.** Ghi xong, máy so với bản gốc và chỉ ra mốc giờ có chỗ khác lạ.

Ngoài ra, Speech Bee còn [đọc văn bản thành tiếng](docs/user-guide.md#text-to-speech) và [chép lời từ tệp ghi âm](docs/user-guide.md#speech-to-text).

## Cài đặt

### Máy của bạn cần gì

| | Vietsub và lồng tiếng | Chỉ đọc văn bản, chép lời |
|---|---|---|
| Windows | 10 hoặc 11, bản 64-bit | 10 hoặc 11, bản 64-bit |
| Card đồ họa | NVIDIA hoặc AMD (thử nghiệm), từ 6 GB bộ nhớ | Không cần |
| RAM | 32 GB | Không yêu cầu riêng |
| Ổ đĩa trống | Thêm khoảng 18 GB | Khoảng 1 GB |

Máy yếu hơn vẫn cài được, nhưng làm video có thể rất chậm hoặc không chạy. Card NVIDIA cần trình điều khiển từ bản 610 trở lên để in phụ đề vào hình bằng card; card GTX 900 và GTX 10 sẽ nén bằng CPU nên chậm hơn. Hỗ trợ card AMD đang **thử nghiệm**: chưa được chạy thử trọn vẹn trên máy có card AMD rời.

### Các bước

1. Tải tệp `SpeechBee-<phiên bản>-setup.exe`, khoảng 700 MB, từ [trang phát hành](https://github.com/vuminhieu/speech-bee/releases/latest).
2. Chạy tệp đó, không cần quyền quản trị. Windows có thể cảnh báo vì bộ cài chưa ký số.
3. Mở **Speech Bee**, vào màn **VietSub và Thuyết Minh**, bấm **Tải và cài**. Phần này khoảng 14 GB và chỉ phải tải một lần. Mất mạng hay tắt máy giữa chừng thì lần sau bấm **Tải tiếp**.

Chỉ cần đọc văn bản hoặc chép lời thì bỏ qua bước 3. Cài đè lên bản đang có sẽ giữ nguyên công cụ, mô hình và thư mục cài cũ (muốn đổi thư mục thì gỡ rồi cài lại).

## Làm video đầu tiên

**1. Đưa video vào.** Kéo video vào cửa sổ, chọn **Tiếng Anh**, **Tiếng Trung** hoặc **Tiếng Nhật**, rồi chọn **Lấy lời từ đâu** (**Nghe từ video**, **Phụ đề trong video**, **Tệp tiếng gốc** hoặc **Tệp tiếng Việt**). Video sau tự điền sẵn lựa chọn của lần trước. Bấm **Bắt đầu lồng tiếng**.

![Kéo video vào, chọn tiếng gốc rồi bắt đầu](docs/images/long-tieng-bat-dau.gif)

**2. Duyệt bản dịch.** Dịch xong, máy dừng lại chờ bạn. Bấm vào câu nào chưa ưng để sửa, rồi bấm **Duyệt và tạo video**.

![Sửa một câu dịch rồi bấm Duyệt và tạo video](docs/images/long-tieng-duyet.gif)

**3. Xem kết quả.** Video mới nằm ngay cạnh video gốc. Video gốc luôn được giữ nguyên.

![Màn báo đã lồng tiếng xong](docs/images/long-tieng-xong.png)

## Bạn muốn làm gì tiếp?

| Việc | Hướng dẫn |
|---|---|
| Đổi kiểu phụ đề, che phụ đề gốc, dùng tệp `.srt` | [Chuẩn bị video](docs/user-guide.md#chuẩn-bị-video) |
| Sửa xưng hô, chọn giọng cho từng nhân vật | [Duyệt bản dịch](docs/user-guide.md#duyệt-bản-dịch) |
| Làm phim tiếng Trung cho đúng tên nhân vật | [Phim tiếng Trung](docs/user-guide.md#phim-tiếng-trung) |
| Làm anime và phim tiếng Nhật | [Phim tiếng Nhật](docs/user-guide.md#phim-tiếng-nhật) |
| Làm cả bộ phim | [Phim nhiều tập](docs/user-guide.md#phim-nhiều-tập) |
| Đổi giọng hay sửa lời sau khi đã có video | [Sửa video đã làm](docs/user-guide.md#sửa-video-đã-làm) |
| Tạo giọng đọc của riêng bạn | [Quản lý giọng](docs/user-guide.md#quản-lý-giọng) |
| Lấy lại chỗ trống trên ổ đĩa | [Dung lượng](docs/user-guide.md#dung-lượng) |
| Gặp lỗi | [Lỗi thường gặp](docs/user-guide.md#lỗi-thường-gặp) |

## Điều nên biết trước

- Máy nghe và dịch vẫn có thể sai, nhất là tên riêng, xưng hô và thuật ngữ. Hãy duyệt bản dịch trước khi tạo video.
- Máy chưa tự nhận ra ai đang nói. Muốn nhiều giọng thì bạn chọn giọng cho từng nhóm câu.
- Ứng dụng chỉ dùng mạng để kiểm tra và tải bản cập nhật, và để tải công cụ, mô hình. Video, văn bản và bản ghi âm không được gửi đi đâu.

Xem đủ ở [những điều Speech Bee chưa làm được](docs/user-guide.md#những-điều-speech-bee-chưa-làm-được).

## Dành cho người phát triển

Speech Bee dùng Tauri 2, Rust, React và TypeScript. Cần Windows 10/11 x64, Node.js 24, rustup và Visual Studio Build Tools có phần C++.

```bash
git clone https://github.com/vuminhieu/speech-bee.git
cd speech-bee
npm install
npm run download-ai        # bộ đọc và mô hình, khoảng 1 GB
npm run download-dubbing   # chỉ khi làm phần lồng tiếng, khoảng 14 GB
npm run tauri dev
```

Lệnh, kiến trúc, kiểm thử và cách phát hành nằm trong [hướng dẫn phát triển](docs/development-guide.md).

## Giấy phép và nguồn

Mã nguồn của Speech Bee chưa có giấy phép phát hành. Các thành phần chính của bên thứ ba:

| Thành phần | Giấy phép |
|---|---|
| [VieNeu-TTS-Rust](https://github.com/vuisme/VieNeu-TTS-Rust) | Apache-2.0 |
| [VieNeu-TTS v3 Turbo](https://huggingface.co/pnnbao-ump/VieNeu-TTS-v3-Turbo) | Apache-2.0 |
| [vietnote-asr](https://github.com/kaisye/vietnote-asr), nguồn của `src-tauri/src/vietnote_text/` | Apache-2.0 |
| [Mô hình VietNote 78M](https://huggingface.co/Kaisye/VietNote-Zipformer-78M-Streaming) | **CC BY-NC-SA 4.0, không dùng cho mục đích thương mại** |
| [viet-asr](https://huggingface.co/coflar-ai/viet-asr) | Apache-2.0 |
| [Hy-MT3-30B-A3B](https://huggingface.co/tencent/Hy-MT3-30B-A3B-GGUF), dịch lời | Apache-2.0 |
| [llama.cpp](https://github.com/ggml-org/llama.cpp) | MIT |
| [Parakeet TDT 0.6B v2](https://huggingface.co/nvidia/parakeet-tdt-0.6b-v2) của NVIDIA, chép lời tiếng Anh | CC BY 4.0 |
| [Qwen3-ASR 0.6B](https://huggingface.co/Qwen/Qwen3-ASR-0.6B), chép lời tiếng Trung | Apache-2.0 |
| [Haas-ja 1.5](https://huggingface.co/third-intelligence/Haas-ja-v1.5) của Third Intelligence, [bản chuyển đổi của cộng đồng](https://huggingface.co/mikasa0231/Haas-ja-v1.5-sherpa-onnx-int8-fast), chép lời tiếng Nhật | Apache-2.0 |
| [PP-OCRv6 small](https://huggingface.co/PaddlePaddle/PP-OCRv6_small_rec_onnx), đọc phụ đề in trong hình | Apache-2.0 |
| [forced-alignment-chinese](https://github.com/lars76/forced-alignment-chinese), mốc thời gian tiếng Trung | MIT |
| [Silero VAD](https://github.com/snakers4/silero-vad), tìm chỗ có tiếng nói | MIT |
| [ffmpeg](https://ffmpeg.org), chạy ở tiến trình riêng | GPL-3.0 |
| UVR-MDX-NET Inst HQ 3, tách lời | **Không rõ, chỉ dùng nội bộ** |

Bộ cài có kèm mô hình VietNote, nên cũng chỉ được chia sẻ cho mục đích phi thương mại.
