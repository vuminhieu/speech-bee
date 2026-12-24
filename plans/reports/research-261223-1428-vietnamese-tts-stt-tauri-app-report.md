---
type: research
date: 2026-12-23
topic: App desktop TTS + STT tiếng Việt, nhân bản giọng, Tauri + React + TypeScript
status: complete
---

# Báo cáo nghiên cứu: App TTS + STT tiếng Việt với Tauri

## Mục lục

1. [Tóm tắt](#1-tóm-tắt)
2. [Phạm vi và cách làm](#2-phạm-vi-và-cách-làm)
3. [TTS và nhân bản giọng](#3-tts-và-nhân-bản-giọng)
4. [STT](#4-stt)
5. [Kiến trúc đề xuất](#5-kiến-trúc-đề-xuất)
6. [Giao diện](#6-giao-diện)
7. [Đóng gói](#7-đóng-gói)
8. [Pháp lý và bảo mật](#8-pháp-lý-và-bảo-mật)
9. [Rủi ro](#9-rủi-ro)
10. [Các bước tiếp theo](#10-các-bước-tiếp-theo)
11. [Câu hỏi chưa giải quyết](#11-câu-hỏi-chưa-giải-quyết)
12. [Nguồn](#12-nguồn)

## 1. Tóm tắt

> **Cập nhật 23/12/2026 14:35, theo quyết định của người dùng:** app nội bộ, phi thương mại, license không còn là tiêu chí loại. Windows trước, macOS sau.
> Thay đổi chính: **STT ưu tiên VietNote** thay cho viet-asr; **OmniVoice** thành tùy chọn chất lượng cho máy có GPU; VieNeu vẫn là TTS mặc định.

**Làm được, chạy offline hoàn toàn, không cần GPU.** Tauri + React + TypeScript phù hợp. Các mô hình tốt nhất cho tiếng Việt đều có đường chạy không cần Python.

| Phần | Chọn | Dự phòng |
|---|---|---|
| Khung app | Tauri **2.13.1** (bản 3.0 còn alpha, tránh) | – |
| Giao diện | React 19 + TypeScript + Vite + Tailwind 4 + shadcn/ui | – |
| TTS + nhân bản giọng | **VieNeu-TTS v3 Turbo**, chạy qua `VieNeu-TTS-Rust` dạng tiến trình phụ (sidecar) | SDK Python chính thức `vieneu`, đóng gói thành sidecar |
| TTS tùy chọn, máy có GPU | **OmniVoice** qua `omnivoice.cpp` | – |
| STT | **VietNote-Zipformer-78M**, nạp bằng crate chính thức `sherpa-onnx` 2.0.4 | viet-asr (dễ tích hợp hơn), hynt Zipformer-150M |
| Bộ cài | NSIS `.exe`, tải mô hình ở lần mở đầu | Bộ cài offline kèm mô hình |

Điểm cần quyết thận trọng nhất là TTS. Mô hình gốc VieNeu ổn (Apache-2.0, ~4.000 sao). Bản port Rust thì repo **mới tạo ngày 18/12/2026, một người viết**. Vì vậy nên đặt nó ở tiến trình riêng, sau một interface để thay được.

Số tốc độ và độ chính xác bên dưới do tác giả từng dự án công bố. Số đo trên máy này: [kết quả chạy thử](technical-trial-261223-1437-vietnamese-tts-stt-local-run-report.md).

## 2. Phạm vi và cách làm

- 5 lượt tìm kiếm web, sau đó đối chiếu README, model card, API của GitHub, Hugging Face, crates.io, npm.
- Gemini CLI được bật trong cấu hình nhưng chưa cài trên máy, nên dùng WebSearch.
- Tiêu chí loại: không hỗ trợ tiếng Việt, không nhân bản giọng được (với TTS), không đóng gói được. License chỉ ghi để tham khảo.
- Máy hiện tại: Ryzen 5 7600X, RTX 3060 12 GB, Rust 1.100, Node 24. Đủ để phát triển. Người dùng cuối có thể yếu hơn, nên thiết kế ưu tiên CPU.

## 3. TTS và nhân bản giọng

### So sánh

| Mô hình | Nhân bản từ file người dùng | License trọng số | Kết luận |
|---|---|---|---|
| **VieNeu v3 Turbo** | Có, mẫu 3–8 giây, không cần gõ lời thoại mẫu | Apache-2.0 | **Chọn** |
| VieNeu v3 Nano | Có | Apache-2.0 | Tùy chọn cho máy yếu; 24 kHz, chất lượng thấp hơn |
| VieNeu v4 | Có, giống giọng hơn | Độc quyền, chỉ qua API | Không offline; có thể thêm sau dạng cloud |
| ZeroTTS | **Không**, bộ mã hóa giọng không được phát hành | MIT | Loại |
| **OmniVoice** | Có, cần lời thoại của file mẫu | CC-BY-NC (mã nguồn Apache) | **Tùy chọn cho máy có GPU** |
| ZipVoice-Vietnamese, F5-TTS ViVoice (hynt) | Có | CC-BY-NC-SA | Để dành; bản tiếng Việt là checkpoint PyTorch, phải tự chuyển đổi |
| viXTTS | Có | Coqui Public Model License | Loại: cũ (2024), lỗi đọc cao hơn OmniVoice nhiều |

Lưu ý: ZeroTTS quảng cáo "zero-shot voice cloning" ở đầu model card. Phần sau của chính trang đó ghi bản phát hành này không nhân bản giọng được.

### VieNeu v3 Turbo

- 48 kHz, 25 giọng có sẵn ở 3 miền, đọc được Việt lẫn Anh, có tag `[cười]`, `[thở dài]`.
- Tự khử nhiễu file mẫu. Lưu giọng một lần rồi dùng lại theo tên, đúng với luồng "tải giọng mẫu → chọn giọng → đọc".
- Model card cho phép dùng thương mại giọng có sẵn và audio tạo ra. Người dùng tự chịu trách nhiệm về giọng họ tải lên.
- Tốc độ theo tác giả (RTF = thời gian tạo ÷ thời lượng audio, dưới 1 là nhanh hơn thời gian thực):

| Cách chạy | RTF | Máy đo |
|---|---|---|
| Python, CPU fp32 | 0,55–0,62 | Core i5 đời 12 |
| Python, CPU int8 | 0,35–0,37 | Core i5 đời 12, cần VNNI |
| Python, GPU theo lô | 0,011–0,02 | RTX 3060 |
| Rust port, CPU `base` | 0,321 | Ryzen 7 7445HS |
| Rust port, CPU `q8` | 0,175 | Ryzen 7 7445HS |

**Bẫy:** bản ONNX int8 của Python có thể ra tiếng méo trên CPU không có VNNI. Khi dùng Python, mặc định để fp32 và chỉ bật int8 sau khi kiểm tra CPU.

### OmniVoice: vì sao chỉ là tùy chọn

- Bộ đo ZeroBench-TTS (do nhóm ZeroTTS làm): lỗi đọc tiếng Việt 0,50% so với 9,56% của viXTTS. Bộ đo này **không có VieNeu**, nên chưa thể nói bên nào giống giọng hơn.
- `omnivoice.cpp` (MIT) chạy CPU, CUDA, Vulkan, Metal và có server kiểu OpenAI. Hợp với kiến trúc sidecar và với macOS sau này.
- Bản Q8 khoảng 945 MB (656 + 289), Q4 khoảng 659 MB. Đầu ra 24 kHz, thấp hơn 48 kHz của VieNeu.
- Cần lời thoại của file mẫu. App có sẵn STT nên điền tự động rồi cho người dùng sửa.
- Chưa có số tốc độ cho CPU phổ thông. Có bản tinh chỉnh tiếng Việt `KhanhTTS-OmniVoice` đáng nghe thử.

### Hai cách chạy VieNeu trong app

| | A. `VieNeu-TTS-Rust` | B. SDK Python + PyInstaller |
|---|---|---|
| Kích thước | Gói Windows 12,9 MB, kèm ONNX Runtime CPU | Lớn hơn nhiều; `gradio`, `librosa` là dependency bắt buộc |
| RAM | ~0,45–0,7 GB | ~1,5 GB (theo phép đo của bản port) |
| Độ chín | 5 ngày tuổi, 1 người đóng góp, v0.2.6 | Dự án gốc, đang cập nhật |
| Tích hợp | Có sẵn HTTP API và chế độ JSON-lines | API HTTP nằm ở `apps/` trong repo, phải tự đóng gói |

Chọn A, ghim đúng một phiên bản và lưu bản sao mã nguồn (Apache-2.0 cho phép). Cả hai đều có `POST /v1/audio/speech` kiểu OpenAI, nên đổi sang B chủ yếu là viết lại phần quản lý giọng.

## 4. STT

### So sánh

| Mô hình | Kích thước int8 | License | Nhận xét |
|---|---|---|---|
| **VietNote 78M** | 88 MB offline, 83 MB streaming; thêm 206 MB nếu dùng bộ dấu câu | CC-BY-NC-SA | **Chọn**: chính xác, mạnh khi lẫn tiếng Anh, có bản streaming thật |
| viet-asr 86M | 82 MB | Apache-2.0 | **Dự phòng đơn giản nhất**: tự ra dấu câu, viết hoa, số |
| hynt Zipformer-150M | Chưa kiểm tra | CC-BY-NC-ND | Tốt nhất ở vài bộ thuần Việt; chỉ offline, không dấu câu |
| PhoWhisper-large | 1,55B tham số | BSD-3 | Nặng, không có lợi thế rõ trong các bảng dưới |
| Parakeet-CTC-0.6B-vi | 0,6B tham số | NVIDIA Open Model License | Dự phòng, nặng hơn |

### Tỷ lệ lỗi từ (WER %, thấp hơn là tốt)

Hai bảng do **hai nhóm cạnh tranh** công bố và cho kết quả ngược nhau về viet-asr.

Bảng A, nhóm VietNote đo:

| Mô hình | VietMed | GigaSpeech2 | FLEURS+VIVOS | Việt lẫn Anh | FLEURS, tính cả dấu câu và số |
|---|---|---|---|---|---|
| **VietNote** streaming | 13,87 | 10,65 | 6,88 | **9,62** | 13,55 (offline: **12,42**) |
| hynt 150M | **11,90** | 7,20 | **5,14** | 10,81 | – |
| hynt 30M | 12,93 | 7,40 | 6,06 | 11,01 | – |
| PhoWhisper-large | 16,74 | – | 6,03 | 16,31 | 20,57 |
| viet-asr int8 | 17,33 | 14,71 | 15,21 | 16,52 | 21,08 |

Bảng B, nhóm viet-asr đo, tính cả dấu câu, viết hoa, cách viết số:

| Mô hình | VIVOS | Bud500 | VLSP 2021 | VLSP 2023 |
|---|---|---|---|---|
| **viet-asr** | 20,92 | 18,81 | **18,20** | **27,90** |
| Parakeet-CTC-0.6B-vi | **15,54** | **17,30** | 22,09 | 30,07 |
| hynt 30M | 30,24 | 26,79 | 23,63 | 33,22 |
| PhoWhisper-large | 23,63 | 31,17 | 25,34 | 35,38 |

- Bảng A có lợi cho VietNote: mô hình đã học trên tập train của FLEURS và VIVOS, và bộ Việt lẫn Anh cùng nguồn với dữ liệu huấn luyện (nhóm này tự nêu).
- Bảng B không có VietNote. Nó phạt các mô hình không tự ra dấu câu.
- Vì vậy chọn VietNote là **tạm thời**, chốt sau khi đo trên audio thật của bạn.

### Cái giá của VietNote

Mô hình chỉ ra chữ thô. Dấu câu, viết hoa và số nằm ở mã Python đi kèm (`itn.py` khoảng 52 KB và mô hình dấu câu ONNX). Để dùng trong app Rust phải port phần này. Lộ trình gọn: dùng viet-asr cho bản chạy đầu tiên nếu nó đủ chính xác; chỉ port khi thử nghiệm xác nhận VietNote hơn rõ. Cả hai chạy qua sherpa-onnx nên đổi mô hình ít tốn công.

### Engine

- Dùng crate **`sherpa-onnx`** chính thức. **Không dùng `sherpa-rs`**: repo đã archive, bản cuối 10/2025, dù nhiều bài hướng dẫn vẫn nhắc tới.
- Mặc định liên kết tĩnh, tự tải thư viện khi build. Trên Windows cần bộ MSVC đủ mới.
- VietNote có bản streaming, hợp với phụ đề trực tiếp. viet-asr và hynt 150M thì không: ghi âm trực tiếp làm bằng cách cắt câu theo khoảng lặng (VAD). Repo sherpa-onnx có sẵn ví dụ Rust `zipformer_transducer_simulate_streaming_microphone.rs`.
- viet-asr cũng có binding Rust riêng, nhưng chưa lên crates.io. Dùng sherpa-onnx để bớt phụ thuộc.

## 5. Kiến trúc đề xuất

```mermaid
flowchart LR
  UI["React + TypeScript"] -->|"invoke / Channel"| CORE["Tauri core (Rust)"]
  CORE --> STT["sherpa-onnx, trong tiến trình"]
  STT --> M1[("VietNote hoặc viet-asr")]
  CORE -->|"HTTP 127.0.0.1"| TTS["Sidecar TTS: vieneu, sau này omnivoice"]
  TTS --> M2[("VieNeu v3 Turbo")]
  CORE --> DB[("SQLite: lịch sử, giọng")]
  CORE --> DL["Trình tải mô hình + SHA-256"]
```

**Vì sao STT chạy trong app, TTS chạy riêng?**

- TTS còn mới. Nếu crash thì app vẫn sống và khởi động lại được.
- `sherpa-onnx` nhúng ONNX Runtime tĩnh, bản port TTS nạp ONNX Runtime động. Tách tiến trình tránh nguy cơ xung đột phiên bản.
- Đổi engine TTS không phải build lại toàn app.

**Luồng nhân bản giọng**

1. Người dùng thả file hoặc thu trực tiếp. App kiểm tra định dạng, độ dài, cho cắt đoạn 3–8 giây.
2. Tích xác nhận "tôi có quyền dùng giọng này".
3. `POST /v1/voices/clone` tạo hồ sơ giọng, trả điểm giống giọng. Tác giả gợi ý từ 0,70 là tốt, dưới 0,65 nên đổi mẫu.
4. Nghe thử, đặt tên, lưu. Giọng mới nằm cùng danh sách với giọng có sẵn.

**Phụ thuộc Rust chính**

```toml
[dependencies]
tauri = "2.13"
sherpa-onnx = "2.0.4"   # liên kết tĩnh theo mặc định
cpal = "0.18"           # thu âm từ micro
```

Cần thêm: thư viện giải mã MP3/M4A (ví dụ `symphonia`), HTTP client, SQLite. Chưa so sánh các phần này trong nghiên cứu.

**Thử engine TTS trước khi viết app** (lệnh từ README bản port, chưa chạy thử):

```powershell
.\vieneu.exe download --model base --with-clone
.\vieneu.exe clone --ref mau.wav --id giong_toi --name "Giọng của tôi" -t "Thử giọng." -o clone.wav
.\vieneu.exe serve --host 127.0.0.1 --port 8080 --api-key "<ngẫu nhiên>"
```

## 6. Giao diện

| Nhu cầu | Thư viện | Bản | License |
|---|---|---|---|
| Component, dễ custom | shadcn/ui: mã nằm trong dự án của bạn | CLI 4.24 | MIT |
| Style, theme sáng/tối | Tailwind CSS, đổi màu qua biến CSS | 4.3 | MIT |
| Sóng âm, chọn đoạn cắt | wavesurfer.js | 8.1 | BSD-3 |
| Chuyển động | motion | 15.0 | MIT |
| Trạng thái | zustand | 5.1 | MIT |

shadcn/ui hợp yêu cầu "đẹp và dễ custom" nhất: sửa trực tiếp mã component, không phải ghi đè style của thư viện. Bắt đầu không cần TanStack Query.

Màn hình cho bản đầu: **Đọc văn bản**, **Chuyển giọng nói**, **Thư viện giọng**, **Cài đặt**. Chọn font có đủ dấu tiếng Việt và nhúng vào app để chạy offline.

## 7. Đóng gói

- Dùng **NSIS**: mặc định cài theo người dùng, không cần quyền admin. MSI chỉ cần khi triển khai cho doanh nghiệp.
- Windows 11 và Windows 10 từ 4/2018 có sẵn WebView2, giữ chế độ `downloadBootstrapper` mặc định.
- Bản port cần `vieneu.exe` cùng thư mục `assets/` và `runtime/`. Nên đóng cả thư mục bằng `bundle.resources` và khởi chạy từ Rust. `externalBin` của Tauri hợp hơn với file đơn, và phải đặt tên kèm target triple.
- **Không nhét mô hình vào bộ cài.** Tải ở lần đầu, có tiến độ, tải tiếp, kiểm SHA-256. Lưu ở thư mục dữ liệu app để cập nhật không xóa mất.

| Tải lần đầu | Dung lượng |
|---|---|
| STT: viet-asr, hoặc VietNote kèm bộ dấu câu | ~82 MB, hoặc ~294 MB |
| VieNeu `base` hoặc `q8` | ~343 MB hoặc ~186 MB |
| Tài nguyên nhân bản giọng | Thêm; README bản port không nêu tổng |

- App nội bộ chưa cần ký số. Windows SmartScreen có thể cảnh báo ở lần cài đầu.
- Cập nhật tự động: `@tauri-apps/plugin-updater`.
- Đích đầu tiên: Windows x64.

**Chuẩn bị sẵn cho macOS**

- Mọi thành phần đã chọn đều có đường chạy macOS: Tauri, sherpa-onnx, `vieneu` (gói arm64 và x86_64), `omnivoice.cpp` (Metal).
- Từ đầu: lấy đường dẫn qua API của Tauri, không viết cứng `.exe` hay `C:\`; gom mã riêng từng hệ điều hành vào một module quản lý sidecar.
- Khi làm: cần máy Mac hoặc CI macOS để build, khai báo quyền micro, ký số cả sidecar. Giao diện chạy trên WebKit thay vì Chromium nên phải kiểm tra lại.

## 8. Pháp lý và bảo mật

Đọc từ báo và blog, **chưa đối chiếu văn bản gốc, không phải tư vấn pháp lý**.

- Luật Trí tuệ nhân tạo 134/2025/QH15 có hiệu lực từ 01/3/2026; Nghị định 142/2026/NĐ-CP từ 01/5/2026.
- Điều 18 NĐ 142: nội dung mô phỏng giọng **người thật** phải gắn nhãn dễ nhận biết. Nhãn có thể ở tiêu đề, mô tả hoặc bằng âm thanh.
- Điều 11 của Luật: nhà cung cấp công cụ phải đánh dấu audio AI ở định dạng máy đọc được. Nếu phát hành app, bạn có thể thuộc nhóm này.
- Theo nguồn thứ cấp, dùng cá nhân phi thương mại không thuộc "bên triển khai".

Với app nội bộ, phi thương mại, rủi ro thấp hơn nhiều. Hai điều vẫn còn: xin phép người có giọng mẫu, và gắn nhãn AI nếu đăng audio giọng người thật ra công cộng. Nếu "nội bộ" là phục vụ công việc của công ty, điều khoản NC của Creative Commons vẫn có thể áp dụng. VieNeu và viet-asr (Apache-2.0) không vướng điểm này.

Nên có ở bản đầu (metadata là tùy chọn khi chỉ dùng nội bộ):

- Ghi metadata "AI-generated" vào mọi file xuất. Kiểm tra với luật sư xem metadata đã đủ chưa. Watermark của VieNeu cần PyTorch và chỉ có ở bản Python.
- Bước xác nhận quyền dùng giọng, tùy chọn chèn câu báo giọng AI.
- File giọng mẫu chỉ lưu trên máy; xóa giọng phải xóa cả file mẫu và hồ sơ.
- Sidecar chỉ nghe `127.0.0.1`, cổng và API key ngẫu nhiên mỗi phiên. Chỉ Rust gọi nó, giao diện không giữ key.
- Ghim commit và mã băm của mọi mô hình tải về.

## 9. Rủi ro

| Rủi ro | Mức | Cách giảm |
|---|---|---|
| Bản port Rust bị bỏ hoặc lỗi | Cao | Ghim bản, giữ mã nguồn, interface `TtsEngine`, đường lùi Python |
| Giọng nhân bản không đủ giống | Trung bình | Nghe thử với 5–10 giọng thật trước khi làm giao diện |
| Số đo STT giữa các nguồn trái ngược | Trung bình | Đo VietNote, viet-asr, hynt 150M trên audio của bạn |
| Port phần dấu câu và số của VietNote tốn công | Trung bình | Chỉ làm khi VietNote hơn rõ; nếu không dùng viet-asr |
| viet-asr còn mới (v0.1.0, 11/2026) | Trung bình | Chạy qua sherpa-onnx, đổi mô hình dễ |
| Sidecar còn chạy khi app chết | Thấp | Gắn vào Windows Job Object |
| Nguồn dữ liệu huấn luyện VieNeu không công bố | Thấp–trung bình | Cân nhắc trước khi bán ra thị trường |

## 10. Các bước tiếp theo

1. **Thử nghiệm kỹ thuật**: nghe so sánh VieNeu và OmniVoice với 5–10 giọng mẫu; đo VietNote, viet-asr, hynt 150M trên 20–30 file thật. Ghi RTF, RAM, WER và điểm nghe.
2. **Quyết định**: TTS đạt thì giữ bản port Rust, không đạt thì chuyển sidecar Python. STT: chọn viet-asr nếu gần bằng VietNote, ngược lại port phần dấu câu của VietNote.
3. **Khung app**: Tauri + React + shadcn/ui, trình tải mô hình, quản lý sidecar.
4. **Bản đầu**: đọc văn bản với giọng có sẵn → nhân bản giọng → chuyển file thành văn bản/SRT → ghi âm trực tiếp.
5. **Phát hành nội bộ**: NSIS, thử trên máy Windows sạch không có công cụ lập trình. Sau đó mới làm macOS.

Đừng bắt đầu bước 3 khi chưa xong bước 1. Chất lượng giọng quyết định giá trị của app.

## 11. Câu hỏi chưa giải quyết

Đã chốt: nội bộ, phi thương mại; Windows trước, macOS sau.

1. Máy yếu nhất cần hỗ trợ là gì, có GPU NVIDIA không?
2. STT chủ yếu cho file có sẵn hay ghi âm trực tiếp? Có cần tách người nói không?
3. Nội dung có lẫn nhiều tiếng Anh không? Đây là điểm mạnh nhất của VietNote.
4. Có 5–10 giọng mẫu và 20–30 file audio thật để thử nghiệm không?

## 12. Nguồn

**TTS**
- [VieNeu-TTS](https://github.com/pnnbao97/VieNeu-TTS), [model card v3 Turbo](https://huggingface.co/pnnbao-ump/VieNeu-TTS-v3-Turbo), [VieNeu-TTS-Rust](https://github.com/vuisme/VieNeu-TTS-Rust)
- [ZeroTTS](https://huggingface.co/zeroweight-ai/ZeroTTS), [OmniVoice](https://github.com/k2-fsa/OmniVoice), [omnivoice.cpp](https://github.com/ServeurpersoCom/omnivoice.cpp), [OmniVoice GGUF](https://huggingface.co/Serveurperso/OmniVoice-GGUF), [KhanhTTS-OmniVoice](https://huggingface.co/kjanh/KhanhTTS-OmniVoice), [ZeroBench-TTS](https://huggingface.co/datasets/zeroweight-ai/ZeroBench-TTS), [ZipVoice-Vietnamese](https://huggingface.co/hynt/ZipVoice-Vietnamese-2500h), [F5-TTS ViVoice](https://huggingface.co/hynt/F5-TTS-Vietnamese-ViVoice), [viXTTS](https://huggingface.co/capleaf/viXTTS)

**STT**
- [VietNote 78M](https://huggingface.co/Kaisye/VietNote-Zipformer-78M-Streaming), [mã nguồn VietNote](https://github.com/kaisye/vietnote-asr), [hynt Zipformer-150M](https://huggingface.co/hynt/ZipFormer-150M-CR-CTC-RNNT-6000h)
- [viet-asr](https://huggingface.co/coflar-ai/viet-asr), [mã nguồn viet-asr](https://github.com/dangvansam/viet-asr), [PhoWhisper](https://arxiv.org/pdf/2406.02555), [Parakeet vi](https://huggingface.co/nvidia/parakeet-ctc-0.6b-Vietnamese)
- [sherpa-onnx](https://github.com/k2-fsa/sherpa-onnx), [crate sherpa-onnx](https://crates.io/crates/sherpa-onnx), [mô hình Zipformer tiếng Việt](https://k2-fsa.github.io/sherpa/onnx/pretrained_models/offline-transducer/zipformer-transducer-models.html), [Zipformer-30M hynt](https://huggingface.co/hynt/Zipformer-30M-RNNT-6000h), [sherpa-rs (đã archive)](https://github.com/thewh1teagle/sherpa-rs)

**Đóng gói**
- [Tauri sidecar](https://v2.tauri.app/develop/sidecar/), [Tauri Windows installer](https://v2.tauri.app/distribute/windows-installer/)
- App tham khảo: [agent-voice-app](https://github.com/abhi-singhs/agent-voice-app) (Tauri v2 + React + sherpa-onnx)

**Pháp lý**
- [LuatVietnam: NĐ 142/2026](https://luatvietnam.vn/tin-van-ban-moi/tu-01-5-2026-noi-dung-ai-gia-giong-noi-hinh-anh-nguoi-that-phai-gan-nhan-186-108844-article.html), [Noobclaw: gắn nhãn AI](https://noobclaw.com/vi/blog/quy-dinh-gan-nhan-ai-vi-2026/)
