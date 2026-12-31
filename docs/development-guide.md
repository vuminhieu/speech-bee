# Hướng dẫn phát triển Speech Bee

Ứng dụng Windows làm vietsub và lồng tiếng cho video tiếng Anh, tiếng Trung, tiếng Nhật, kèm đọc văn bản, tạo giọng và chép lời. Mọi xử lý chạy trên máy người dùng.

Cách dùng ứng dụng nằm trong [hướng dẫn sử dụng](user-guide.md). Trang này dành cho người sửa mã.

- [Chạy lần đầu](#chạy-lần-đầu)
- [Lệnh thường dùng](#lệnh-thường-dùng)
- [Kiến trúc](#kiến-trúc)
- [Cấu trúc](#cấu-trúc)
- [Cách hoạt động](#cách-hoạt-động)
- [Cấu hình và dữ liệu](#cấu-hình-và-dữ-liệu)
- [Nâng engine và mô hình](#nâng-engine-và-mô-hình)
- [Bộ cài Windows](#bộ-cài-windows)
- [Phát hành và khóa ký](#phát-hành-và-khóa-ký)
- [Đổi giao diện](#đổi-giao-diện)
- [Mã lấy từ VietNote](#mã-lấy-từ-vietnote)
- [Giới hạn hiện tại](#giới-hạn-hiện-tại)
- [Lỗi thường gặp](#lỗi-thường-gặp)

## Cần có

- Windows 10/11 x64, Node.js 24, rustup (tự tải bản Rust ghi trong `rust-toolchain.toml`), Visual Studio Build Tools (C++)

## Chạy lần đầu

```bash
npm install
npm run download-ai   # tải engine và mô hình, khoảng 1 GB
npm run tauri dev
```

Làm phần lồng tiếng thì chạy thêm `npm run download-dubbing`, khoảng 14 GB. Hai script tải bỏ qua những tệp đã có, nên chạy lại được nếu đứt mạng.

Đổi bản ghim ffmpeg trong `dubbing-components.json` xong phải chạy lại `npm run download-dubbing`. App chỉ nhận đúng bản đã ghim (`check_ffmpeg`), nên còn bản cũ thì màn VietSub và Thuyết Minh cùng các test `studio` cần ffmpeg từ chối chạy.

Lần build Rust đầu tiên mất vài phút. Sau đó sửa giao diện là thấy ngay.

## Lệnh thường dùng

| Lệnh | Việc |
|---|---|
| `npm run tauri dev` | Chạy app khi phát triển |
| `npm run typecheck` | Kiểm tra kiểu TypeScript |
| `npm run build` | Kiểm tra kiểu và build giao diện |
| `cargo test --manifest-path src-tauri/Cargo.toml` | Test phần Rust |
| `cargo test --manifest-path src-tauri/Cargo.toml -- --include-ignored --skip real_ --skip every_step` | Thêm test cần mô hình và công cụ đã tải, của `download-ai` và `download-dubbing` |
| `SPEECH_BEE_VIDEO=<tệp> cargo test --manifest-path src-tauri/Cargo.toml --lib -- --ignored --nocapture real_video` | Lồng tiếng một video có thật. Chạy `cargo build` trước |
| `SPEECH_BEE_VIDEO=<tệp tiếng Trung> cargo test --manifest-path src-tauri/Cargo.toml --lib -- --ignored --nocapture every_step` | Hủy ở từng bước lồng tiếng rồi làm tiếp. Chạy `cargo build` trước |
| `SPEECH_BEE_VIDEO=<tệp> SPEECH_BEE_SECONDS=<độ dài> cargo test --manifest-path src-tauri/Cargo.toml --lib -- --ignored --nocapture a_real_video_is_read` | In phụ đề Trung đọc được trong hình; thêm `SPEECH_BEE_LANGUAGE=english` hoặc `japanese` cho tiếng khác. Lưu lại thành tệp cho `SPEECH_BEE_SHOWN` thì `a_real_video_is_corrected` in lời nghe đã sửa |
| `SPEECH_BEE_VIDEO=<tệp tiếng Trung> cargo test --manifest-path src-tauri/Cargo.toml --lib -- --ignored --nocapture real_reading_ahead` | Đo thời gian đọc sẵn và phần còn lại sau khi duyệt. Chạy `cargo build` trước |
| `SPEECH_BEE_WAV=<tệp WAV 16 kHz, một kênh> SPEECH_BEE_LANGUAGE=japanese cargo test --manifest-path src-tauri/Cargo.toml --lib -- --ignored --nocapture real_recording_with_times` | In từng câu máy nghe được và giờ của câu; bỏ `SPEECH_BEE_LANGUAGE` thì là tiếng Anh |
| `SPEECH_BEE_DOCUMENTS=<thư mục> cargo test --manifest-path src-tauri/Cargo.toml --lib -- --ignored --nocapture real_documents` | In ra chữ lấy được từ các tệp Word có thật |
| `npm run download-ai` | Tải hoặc nâng engine và mô hình theo `ai-components.json` |
| `npm run download-dubbing` | Tải công cụ và mô hình lồng tiếng theo `dubbing-components.json`, khoảng 14 GB. Thêm `-- --chinese` để tải cả `dubbing-chinese-components.json`, khoảng 1 GB, và `--japanese` cho `dubbing-japanese-components.json`, khoảng 0,7 GB |
| `npm test` | Test script tải và `src/lib/` |
| `npm run check-updates` | Xem engine, mô hình có bản mới không |
| `npm run create-signing-key` | Tạo khóa ký bản cập nhật, chỉ chạy một lần |
| `npm run package` | Tạo bộ cài Windows trong `release/`. Thêm `-- --unsigned` để đóng gói thử không cần khóa ký |
| `npm run release` | Kiểm tra, đóng gói và đăng phiên bản trên `main` lên GitHub Releases. Thêm `-- --check` để chỉ kiểm tra |

Giao diện chưa có test tự động, trừ phần tính toán trong `src/lib/`. Khi sửa giao diện, chạy `npm run typecheck` rồi thử trong ứng dụng.

GitHub Actions (`.github/workflows/test.yml`) chạy các test không cần mô hình và card đồ họa ở mỗi pull request và mỗi lần đẩy lên `main`. Các test còn lại phải chạy tay trước khi phát hành.

`.github/workflows/installer.yml` đóng gói trên máy sạch, không dùng khóa ký, rồi chạy `scripts/test-installer.mjs`:

- Cài mới bộ cài đầy đủ, mở app, đọc một câu, gỡ app.
- Cài bản đang phát hành, tạo dữ liệu, nâng lên bản mới, xem dữ liệu còn đủ và app vẫn đọc được.
- Bấm qua các trang của bộ cài đầy đủ trên máy đã có app (`scripts/drive-installer.ps1`), xem công cụ và mô hình đã tải còn đủ. Cài khi app đang mở thì bộ cài phải chờ người dùng đóng app.

Workflow này chạy ở mỗi lần đẩy lên `main` và ở pull request có sửa phần đóng gói hoặc kho dữ liệu. Nó không thử nút cập nhật trong app, chép lời và lồng tiếng.

## Kiến trúc

```mermaid
flowchart LR
  UI["Giao diện<br/>React + TypeScript"] -->|Lệnh Tauri| Core["Phần lõi<br/>Rust"]
  Core -->|HTTP trên 127.0.0.1| TTS["vieneu.exe<br/>đọc và nhân bản giọng"]
  Core --> STT["sherpa-onnx<br/>VietNote hoặc viet-asr"]
  STT --> Text["Chữ số, dấu câu, viết hoa<br/>cho VietNote"]
  Core --> Doc["Lấy chữ từ<br/>.docx, .doc, .txt"]
  Core --> Dub["VietSub và Thuyết Minh"]
  Dub --> Tools["ffmpeg, llama-server<br/>tiến trình riêng"]
```

| Phần | Công nghệ |
|---|---|
| Khung ứng dụng | Tauri 2 |
| Giao diện | React 19, TypeScript, Vite, Tailwind CSS 4, shadcn/ui |
| Sóng âm | wavesurfer.js |
| Giọng nói | VieNeu-TTS v3 Turbo qua VieNeu-TTS-Rust 0.2.7 |
| Nhận dạng | sherpa-onnx 2.0.4 |
| Dấu câu | ONNX Runtime |

## Cấu trúc

```text
ai-components.json                Phiên bản engine và mô hình đang dùng
dubbing-components.json           Công cụ và mô hình lồng tiếng
dubbing-chinese-components.json   Phần chỉ video tiếng Trung cần
dubbing-japanese-components.json  Phần chỉ video tiếng Nhật cần
scripts/                          Tải mô hình, kiểm tra bản mới, tạo khóa ký, đóng gói, phát hành
samples/texts/                    Văn bản mẫu
tools/stt-bench/                  Công cụ so tốc độ và độ chính xác khi chép lời
docs/                             Hướng dẫn sử dụng, tài liệu này, nội dung phát hành, hình và video
```

Các thư mục sau chỉ có trên máy, không đưa lên Git: `engines/`, `models/`, `outputs/`, `release/`, `samples/voices/`, `samples/recordings/`.

```text
src/                    Giao diện React
├── styles/theme.css    Màu, font, bo góc: đổi giao diện ở đây
├── screens/            Sáu màn hình: dub, speak, transcribe, voices, storage, settings
├── components/         Thành phần của các màn. Phần lồng tiếng bắt đầu bằng `dub-` (`dub-subtitle-overlay.tsx`, `dub-words-source.tsx`, `close-dialog.tsx`, …)
├── components/ui/      Component shadcn/ui, sửa trực tiếp được
├── hooks/              Trạng thái dùng chung: lồng tiếng, hàng đợi, phim, giọng, bản đọc, kéo thả tệp, cài đặt, chặn đóng cửa sổ (`use-close-guard.ts`)
├── components/split-view.tsx  Hai khung với vạch kéo được, dùng ở mọi màn trừ phần Giao diện và Cập nhật
├── lib/pane-width.ts   Giới hạn và cách đổi bề rộng khung; có test
├── lib/playback.ts     Mỗi lúc chỉ phát một âm thanh
├── lib/dub-check.ts    Câu chữ cho kết quả tự kiểm video; có test
├── lib/dub-state.ts    Chữ và nút theo trạng thái bản lồng tiếng; có test
├── lib/dub-result.ts   Ba loại video, bước cần làm và thời gian dự kiến; có test
├── lib/dub-summary.ts  Tóm tắt các lựa chọn, hiện ở mục đang đóng; có test
├── lib/dub-start.ts    Điền sẵn tiếng gốc/nguồn lời, kiểm tra nhãn track và ánh xạ nguồn lời; có test
├── lib/dub-cues.ts     Tìm lượt phụ đề theo mốc thời gian cho khung xem trước; có test
├── lib/unsaved-text.ts Theo dõi ô câu chưa lưu, lưu trước khi đóng hoặc cập nhật app; có test
├── lib/storage-items.ts  Lọc, sắp, chọn trên màn Dung lượng; có test
├── lib/settings.ts     Lựa chọn lúc mở app, chuyển lựa chọn của bản cũ; có test
├── lib/word-list.ts    Tìm trong bảng cách đọc; có test
├── lib/video-names.ts  Tên tệp và tên tập; cùng quy tắc với `video_names.rs`, chung ca kiểm `video-names.json`
├── lib/episode-numbers.ts  Đọc số tập và tên phim từ tên tệp; có test
├── lib/new-film.ts     Đặt tên và số tập khi thêm video; có test
├── lib/films.ts        Các tập của một phim, trạng thái và việc làm được; có test
├── lib/dub-lines.ts    Câu cần xem, tìm và thay; có test
├── lib/dub-line-edit.ts  Tách câu, sửa mốc giờ, tìm đúng câu cần xóa; có test
├── lib/dub-emotions.ts  Các cảm xúc của câu; có test
├── lib/dub-drop.ts     Nhận ra video và tệp phụ đề được thả vào; có test
├── lib/dub-queue.ts    Chữ và thứ tự của hàng đợi; có test
├── lib/dub-address.ts  Đổi xưng hô trong các câu đã chọn; có test
├── lib/address-note.ts Câu dặn máy dịch về xưng hô; có test
└── lib/api.ts          Lời gọi sang Rust, có kiểu; phần lồng tiếng ở dubbing-api.ts, hàng đợi ở dub-queue-api.ts, phim ở film-api.ts, dữ liệu đã lưu ở saved-api.ts, dung lượng ở storage-api.ts, cài đặt ở settings-api.ts
src-tauri/src/          Phần Rust
├── commands.rs         Các lệnh giao diện gọi được
├── closing.rs          Chặn đóng cửa sổ để giao diện kịp lưu câu đang sửa, có hạn 3 giây phòng treo
├── tts.rs              Mở, gọi và tắt engine VieNeu
├── text_chunks.rs      Cắt văn bản dài thành từng phần
├── speech.rs           Đọc từng phần, ghép thành một WAV, báo tiến độ, hủy
├── document/           Lấy chữ từ .docx, .doc, .txt; đổi phông TCVN3 sang Unicode
├── stt.rs              Nhận dạng bằng sherpa-onnx
├── vietnote_text/      Dấu câu, viết hoa, chữ số cho VietNote
├── pronunciation/      Bảng cách đọc: từ có sẵn, ghép với từ của người dùng, đổi chữ
├── saved/              Bản đọc, bản chép lời, cách đọc, bộ tên, phim, bản giữ thêm của giọng tự tạo, lựa chọn về giọng và cài đặt trong SQLite; xóa, hoàn tác, sửa kho hỏng
├── storage.rs          Mỗi thứ chiếm bao nhiêu, cho màn Dung lượng
├── updates.rs          Các lệnh của phần Cập nhật
├── ai_components/      So, tải, thay engine và mô hình; trả lại bản cũ khi lỗi
├── sidecar.rs          Mở, chờ và tắt chương trình chạy kèm; chúng tự tắt theo app
├── ffmpeg.rs           Xem video, lấy tiếng, đổi tốc độ
├── dubbing/            VietSub và Thuyết Minh: lồng tiếng, phụ đề video
│   ├── commands.rs     Các lệnh của màn VietSub và Thuyết Minh
│   ├── sound_language.rs  Đọc nhãn ngôn ngữ luồng tiếng của video (`sound_languages`)
│   ├── library.rs      Danh sách bản lồng tiếng; mỗi lúc chỉ một việc chạy
│   ├── project.rs, edit.rs   Hồ sơ trên đĩa; sửa gì thì phải làm lại bước nào
│   ├── film.rs, film_commands.rs   Phim nhiều tập: tên, số tập, nơi lưu, dựng lại khi mất kho
│   ├── video_names.rs, remake.rs, export_place.rs   Tên, chỗ lưu và kiểm tra an toàn khi xuất hoặc ghi đè video
│   ├── exports.rs      Video nào do app ghi và được phép vào Thùng rác
│   ├── tools.rs, computer.rs   Tải phần lồng tiếng từ trong app; xem máy có đủ mạnh không
│   ├── run.rs, job.rs  Chạy một hồ sơ và báo tiến độ; hủy từ luồng khác
│   ├── queue.rs, queue_worker.rs, queue_commands.rs   Hàng đợi
│   ├── studio.rs       Chạy lần lượt các bước, làm tiếp từ chỗ dừng
│   ├── transcribe.rs, sentences.rs   Chép lời tiếng Anh và tiếng Nhật, gom thành câu
│   ├── transcribe_japanese.rs, japanese.rs   Ghép mảnh chữ Nhật và mốc giờ; câu chào, tiếng kêu, dọn bản dịch
│   ├── transcribe_chinese.rs, timing.rs, han.rs   Chép lời tiếng Trung, mốc của từng chữ, đếm và ghép chữ Hán, chữ Nhật
│   ├── names.rs        Sửa tên riêng máy nghe sai, trước khi dịch
│   ├── translate.rs, translate_prompt.rs, llama_server.rs   Dịch
│   ├── read_lines.rs, fit.rs   Đọc và khớp thời gian
│   ├── remove_voice.rs, stft.rs   Tách lời, ở tiến trình riêng
│   ├── screen_text.rs, screen_reader.rs, screen_rows.rs   Đọc phụ đề in trong hình, ở tiến trình riêng: gọi, mô hình, tìm dải và bầu chữ
│   ├── screen_logos.rs    Bỏ logo và tên kênh TikTok khỏi chữ đọc được
│   ├── cover_times.rs, cover_commands.rs   Chỗ và giờ của phụ đề gốc, để chỉ che khi nó hiện ra
│   ├── video_subtitles.rs   Lấy lời từ phụ đề của video thay cho nghe
│   ├── screen_correct.rs   Sửa lời nghe được theo phụ đề đó
│   ├── mix.rs, sound.rs, subtitles.rs, write_video.rs   Trộn, phụ đề, ghi tệp
│   └── check_video.rs, compare.rs   Mở lại video đã ghi, so với bản gốc và tiếng đã trộn
├── pinned_tools.rs     Tải, giải nén công cụ và mô hình lồng tiếng; cùng danh sách và dấu với scripts/fetch-pinned-files.mjs
├── stay_awake.rs       Giữ máy không tự ngủ khi đang làm việc dài
├── app_log.rs          Nhật ký lỗi
├── activity.rs         Không cho thay engine khi đang đọc, tạo giọng, chép lời
├── audio.rs            Đọc MP3/M4A/WAV..., ghi WAV, cắt file dài
└── paths.rs            Tìm thư mục engine và mô hình
```

## Cách hoạt động

- **TTS** là tiến trình riêng `vieneu.exe`, chỉ nghe `127.0.0.1` với cổng và khóa ngẫu nhiên. App tự mở lại nếu nó chết, và nó tự tắt khi app đóng hoặc crash.
- **Văn bản dài** được đọc từng phần tối đa 400 ký tự rồi ghép lại. Hủy có hiệu lực khi phần đang đọc xong, vì engine không dừng giữa chừng được. Mỗi lần đọc tối đa 200.000 ký tự: `MAX_SPEECH_CHARS` có ở `commands.rs` và `src/lib/speech-estimate.ts`, phải sửa cả hai.
- **Mở tệp** nhận tối đa 20 MB và 1 triệu ký tự. Loại tệp Word được nhận theo nội dung, không theo đuôi. Phông `.Vn*` (TCVN3) được đổi sang Unicode; phông VNI chỉ được cảnh báo.
- **Bản nháp** đang nhập nằm trong `localStorage` của app, bấm Xóa thì mất theo.
- **STT** chạy trong app. File dài được cắt thành đoạn tối đa 20 giây tại chỗ im lặng nhất.
- **Văn bản của VietNote** qua hai bước: đổi chữ thành số ("hai không hai lăm" → "2025"), rồi mô hình dấu câu thêm `, . ?` và viết hoa. Dấu câu tính trên cả bản ghi nên câu nằm vắt qua hai đoạn vẫn liền. Bước này dùng `onnxruntime.dll` trong `engines/vieneu/runtime/`. Mỗi tiến trình chỉ tạo được một `Environment`, nên app giữ nó lại cho những lần nạp mô hình sau.
- **Âm thanh tạm** nằm trong thư mục cache của app và bị xóa ở lần mở sau. Bản đọc xong được chuyển ngay sang `readings/`; nghe thử giọng thì không.
- **Một app một lúc:** `tauri-plugin-single-instance` phải được đăng ký đầu tiên. App thứ hai mà chạy tới `setup` sẽ xóa âm thanh của app thứ nhất.
- **Nhật ký lỗi** ở `logs/app.log`, mã ở `app_log.rs`: lúc mở và đóng, panic của Rust, lỗi không ai xử lý của giao diện. Dòng `cut-off` nghĩa là lần chạy trước không đóng bình thường, ví dụ thư viện gốc bị sập.
- **Dữ liệu đã lưu** nằm trong `speech-bee.db`, mã ở `saved/`.
  - Đổi bảng thì thêm một bước vào cuối `STEPS`, không sửa bước đã phát hành. Phiên bản là `PRAGMA user_version`; kho của bản mới hơn thì không đụng tới.
  - Trước khi đổi bảng, app chép kho cũ ra `speech-bee.version-<số>.db` ở cùng thư mục. Không chép được thì không đổi. Chỉ giữ bản sao gần nhất.
  - Kho hỏng được đổi tên thành `speech-bee.damaged-…` rồi tạo kho mới. Không mở được vì lý do khác thì app vẫn chạy, chỉ không lưu.
  - Xóa là ghi `deleted_at`. Tệp chỉ mất khi thông báo Hoàn tác đóng hoặc ở lần mở sau, và chỉ với dòng còn dấu đó.
  - Đừng viết mã dọn "WAV không có dòng": sau khi thay kho hỏng, đó là toàn bộ âm thanh của người dùng.
- **Cách đọc từng từ** nằm ở `pronunciation/`, dùng cho cả Text to Speech lẫn VietSub và Thuyết Minh.
  - Từ có sẵn ở `built_in.json`; SQLite chỉ giữ từ người dùng thêm và chỗ họ sửa hoặc tắt, theo `id` của từ có sẵn. Đừng đổi `id` đã phát hành.
  - Trước khi thêm từ, xem phiên âm bằng `vieneu.exe g2p -t "…"`, thử cả trong câu: "AI" đứng riêng đọc khác khi ở trong câu.
  - Chỉ đổi chữ gửi cho engine. Đổi sau khi cắt văn bản, vì `text_chunks` cắt ở khoảng trắng và có thể cắt đôi `<en>…</en>`.
  - Tên tệp trong `readings/` của bản lồng tiếng tính theo chữ đã đổi. `voice-readings.txt` ghi những tệp thật sự nằm trong `voice.wav`; `reads_other_words` so với nó để biết giọng còn theo cách cũ. Chỉ xem tệp có trên đĩa thì không đủ: đổi rồi đổi về như cũ, tệp cũ vẫn còn đó.
- **Cài đặt** được đưa vào trang bằng `initialization_script` trước khi vẽ, để không nháy sai nền hay sai cỡ chữ.
- **Bố cục** theo chỗ mà màn có, không theo cửa sổ, vì thanh bên thu gọn được. `<main>` là container `screen`; từ `62rem` trở lên (`@min-[62rem]/screen:`) thì hai khung nằm cạnh nhau. Đừng dùng `xl:` hay `max-w-…` để giới hạn cả một màn.
  - `narrow` của `SplitView` cho biết khung phải đi đâu khi hẹp. Chỉ có một cây DOM cho mọi bề rộng, nên trạng thái và tiêu điểm không mất.
  - Cỡ chữ đổi cỡ của phần tử gốc, nên kích thước phải viết bằng `rem`. Khi thêm màn, thử cả cỡ chữ lớn ở cửa sổ 1080×620.
  - Bề rộng khung và thanh bên nằm trong `localStorage`; cỡ chữ nằm trong SQLite cùng các cài đặt khác.
- **Giọng nhân bản** lưu ở `engines/vieneu/voices/`. Engine không có lệnh đổi tên, nên app sửa trường `name` trong tệp JSON và chép nguyên văn phần còn lại; engine đọc lại tệp mỗi lần liệt kê.
- **Lựa chọn về giọng** (yêu thích, ẩn, tên mới của giọng có sẵn) nằm ở bảng `voices` trong SQLite, theo `id` của engine. `with_voice_choices` ghép chúng vào danh sách; kho hỏng thì vẫn đủ giọng với tên gốc. Luật giọng nào hiện ở đâu nằm trong `src/lib/voice-list.ts`.
- **Chặn đóng cửa sổ và tự lưu câu đang sửa** (`src-tauri/src/closing.rs`, `src/lib/unsaved-text.ts`, `src/hooks/use-close-guard.ts`, `src/components/close-dialog.tsx`):
  - `closing::on_window_event` chặn `CloseRequested` ở Rust và phát sự kiện `close-asked` sang giao diện; giao diện gọi `close_guard_ready` khi sẵn sàng, `close_heard` để báo đã nhận và `close_app` khi lưu xong hoặc người dùng chọn vẫn đóng. Rust đặt hạn 3 giây phòng giao diện bị treo (tự đóng và ghi log).
  - Các ô sửa câu (`useSavedText`) đăng ký vào `unsaved-text.ts` khi có chữ khác bản đã lưu; `useDubbing` đăng ký `saveAll()` qua `onBeforeClose`. Khi đóng hoặc trước khi khởi động lại cập nhật (`confirmBeforeUpdate` trong `use-updates.ts`), ứng dụng chờ lưu tối đa 5 giây; lưu lỗi thì hiện `CloseDialog` với nút **Thử lại** / **Ở lại** và **Vẫn đóng** / **Vẫn cập nhật**.
- **Lồng tiếng** chạy sáu bước: chép lời, dịch, đọc, tách lời, trộn tiếng, ghi video. Tiếng đã trộn (`dubbed.wav`) là tiếng nghe thử trong app và cũng là tiếng được ghi vào video. Bước đã xong được ghi trong `project.json`, nên tắt app rồi vẫn làm tiếp.
  - **Loại video** là `adds` trong `project.json`: `both`, `subtitles`, `voice`; thiếu trường này là `both`. `Project::needs` cho biết bước nào cần. Bước không cần vẫn giữ dấu đã xong, nên đổi qua lại không phải đọc lại; đổi loại chỉ bỏ bước ghi video.
  - **Xem trước phụ đề trong trình phát:** Rust tính sẵn danh sách lượt `Dubbing.cues` bằng `cues_for_preview` trong `src-tauri/src/dubbing/subtitles.rs` (dùng chung `cues_for_original` cho Vietsub và `split` cho câu đã đọc). Giao diện tìm lượt theo mốc thời gian bằng `cueAt` (`src/lib/dub-cues.ts`) gắn với `requestVideoFrameCallback` trong `dub-player.tsx`, tính kích thước/vị trí chữ và vùng che bằng `previewTextMetrics`/`previewCoverMetrics` (`src/lib/dub-look.ts`), và vẽ bằng `DubSubtitleOverlay` (CSS container queries co đúng khung hình video, bỏ viền đen letterbox). Trạng thái tạm ẩn vùng che (`coverHidden`) chỉ nằm cục bộ trong `DubPlayer`, không gửi về Rust.
  - MP4 và MOV không tắt được phụ đề: không luồng nào là mặc định thì ffmpeg tự bật luồng đầu. Vì vậy khi không được hiện phụ đề, `write_video` bỏ hẳn các luồng đó, chỉ MKV giữ lại.
  - `run_dubbing` với `write: true` (lần đầu và "Làm tiếp") chạy tới khi có tệp cạnh video gốc, chọn tên còn trống; nơi người dùng đã chọn mà chưa ghi được thì vẫn giữ. Sau khi sửa lời, "Cập nhật giọng" dùng `write: false` nên chỉ làm tiếng; người dùng tự xuất lại.
  - **Xuất video** (`export_plan`, `export_dubbing`, `export_place.rs`) gộp đường xuất tệp mới và ghi đè bản cũ. Tệp mới dùng `MoveFileExW` không thay thế nên không bao giờ đè tệp có sẵn; **Đổi chỗ lưu…** giới hạn đường dẫn tối đa 240 ký tự, còn `play_dubbed_video` ("Xem video") chỉ mở MP4, MOV, MKV. Ghi đè chỉ mở khi đúng bản xuất gần nhất của app, cùng kiểu (`Export.adds`), chưa ai sửa, không chỉ đọc, không đang mở và không là video gốc của bản nào (kể cả gốc đã dời); ứng dụng kiểm lại trước khi ghi và lần cuối ngay trước khi đổi tên. Dừng trước mốc đổi tên thì cấu hình trả về như cũ và chỉ báo "bản cũ còn nguyên" khi Rust vừa so dấu khớp trên đĩa; dừng sau mốc thì báo rõ video mới đã được lưu. Mọi lần ghi video (lần tạo đầu, hàng đợi, phim, Xuất video, Làm tiếp và chạy từ Tùy chọn) ghi tệp tạm theo mẫu ngắn `speech-bee-<8hex>.part` vào `stale_parts` để lần mở app sau dọn ở luồng nền (chỉ xóa đúng mẫu đó; tệp tạm nội bộ trong thư mục project dùng `<tên>.part` cố định). Khi app tắt giữa lúc xuất từ hộp thoại Xuất video, `pending_export` trả cấu hình cũ và hiện thông báo **Làm tiếp** (luôn ở chế độ tệp mới, không lưu quyền ghi đè; không khẳng định bản cũ còn nguyên).
  - **Duyệt bản dịch:** `approved` trong `project.json` là `false` thì `last_allowed` không cho việc nào qua bước dịch, dù màn hình yêu cầu gì. Thiếu trường này nghĩa là đã duyệt, nên bản cũ không bị hỏi. Đừng thêm "Duyệt" thành một `Step`: bản đã xong sẽ thành chưa xong.
  - **Tiếng gốc** là `language` trong `project.json`; thiếu là tiếng Anh. Lời gốc luôn nằm ở trường `en`, kể cả tiếng Trung: đổi tên trường sẽ làm hỏng hồ sơ cũ. Mô hình tiếng Trung ở danh sách tải riêng để người chỉ làm tiếng Anh không bị chặn.
  - **Chép lời tiếng Trung:** Silero VAD cắt theo khoảng lặng, Qwen3-ASR chép, rồi bộ căn tìm mốc từng chữ. Đừng bỏ bước cắt: qua khoảng lặng dài, bộ căn đặt chữ lệch tới 3,4 giây. Bảng tên được đưa làm gợi ý; với tiếng động ngắn, mô hình có khi chép lại cả bảng hoặc lặp mãi, nên `repeats_hints` và `is_too_much` bắt nghe lại rồi bỏ.
  - **Chép lời tiếng Nhật** dùng chung vòng lặp với tiếng Anh (`transcribe.rs`), chỉ khác mô hình Haas-ja và cách đổi mảnh chữ thành `Word`. Đừng đổi sang cắt theo khoảng lặng như tiếng Trung: khi nhạc to ngang lời, cách đó làm sai 16 đến 26% số chữ, còn đoạn 30 giây chỉ 5 đến 9%.
  - Haas-ja ghi giờ trễ, nên `LATE` trừ 0,25 giây. Đã thử kéo đầu câu tới chỗ âm lượng tăng: không tốt hơn. Chữ hiếm tới từng byte (`<0xE9>`), `transcribe_japanese.rs` ghép lại và bỏ phần hỏng.
  - Tệp mô hình Haas-ja mang sẵn dấu để sherpa-onnx đọc theo kiểu TDT. Nâng sherpa-onnx thì phải chạy lại `recordings_of_any_length_are_read` và `real_recording_with_times`, vì bản sau có thể không nhận dấu này nữa.
  - **Dịch tiếng Nhật:** câu lệnh cố ý ngắn, bản dài hơn đã thử và kém hơn. Câu chào cố định nằm ở `PHRASES` trong `japanese.rs`, chỉ được thêm vào nhóm có câu đó, và bảng tên của người dùng thắng. `tidy` bỏ "ō" và "-kun"; `is_only_sounds` giữ tiếng gốc cho tiếng ho, tiếng kêu.
  - **Phụ đề Trung in trong hình** (`screen_*.rs`) chỉ để sửa lời nghe được, không thay hẳn: giờ, dấu câu và chỗ ngắt vẫn theo tiếng nói. Dải phụ đề là chỗ có nhiều dòng khác nhau ở cùng độ cao; biển hiệu thì đứng yên một chữ. Mỗi dòng được đọc ở nhiều khung rồi bầu, vì lúc chữ đang hiện dần hay bị đọc sai.
  - Phải khớp cả phim một lượt trong `explain`, đừng khớp từng dòng: hai dòng sát nhau sẽ tranh chữ, và lời người sau lọt vào câu trước. Hai chữ nghe giống nhau được coi là gần khớp, theo `lexicon.txt` của bộ căn.
  - Phụ đề khác hẳn lời nghe thì thay luôn những chữ được nói trong lúc nó hiện: trên cả hai phim đã thử, phụ đề đều đúng hơn. Chỉ khi lời nghe dài hơn gấp đôi, thường là chữ chú thích địa điểm, mới giữ lời nghe và ghi vào `Line.on_screen` cho **Cần xem**.
  - Đọc hình lỗi thì ghi nhật ký với loại `screen` rồi dùng lời nghe. `Line.heard` là lời nghe trước khi sửa, khác với `recognised` của phần sửa tên riêng.
  - Tiếng Trung, tiếng Nhật không có dấu cách: đếm độ dài bằng `han::units`, đừng dùng `split_whitespace`. Bản dịch còn chữ Hán hay kana bị từ chối và hỏi lại.
  - **Từ vô nghĩa** (`syllables.rs`): từ có dấu tiếng Việt nhưng không phải âm tiết hợp lệ thì hỏi lại riêng câu đó. Vẫn sai thì giữ bản dịch và ghi từ ấy vào `oddWord`; `lineProblem` trong `dub-lines.ts` chỉ báo khi từ còn trong câu, nên không phải xóa trường này. Báo nhầm thì thêm từ vào `USUAL`.
  - **Rút gọn câu** (`shorter` trong `translate_prompt.rs`): máy chỉ được bỏ bớt chữ, không được viết lại, vì viết lại hay sai nghĩa. `same_meaning.rs` từ chối câu mất phủ định, mất dấu hỏi, mất số, hoặc mất chữ nối như "cho", "với". Câu bị từ chối hai lần thì giữ nguyên và đọc nhanh hơn. Hỏi lại máy "nghĩa có giữ nguyên không" không dùng được: nó trả lời "không" cho gần như mọi câu.
  - **Xưng hô:** đã đo, mô hình dịch chỉ giữ được một chiều dù dặn thế nào, kể cả khi biết ai nói từng câu; hỏi lại từng câu để sửa xưng hô thì hỏng lời dịch. Với tiếng Anh, câu dặn còn làm sai thêm, nên `DubAddressNote` chỉ hiện cho phim tiếng Trung. Vì vậy phần đổi khi duyệt dùng luật thay chữ, không hỏi mô hình.
  - Đổi tiếng gốc xóa mọi câu và các tệp âm thanh, vì mỗi tiếng có thể là một luồng khác.
  - **Tùy chọn** của video đã làm (`dub-options.tsx`) gọi `redo_dubbing` (`redo.rs`): áp dụng lựa chọn mới rồi quên từ bước ghi, bước dịch hoặc từ đầu; `export_dubbing` (luôn lưu tệp mới) hay `run_dubbing` làm phần còn lại. Mọi thứ có thể khiến video không làm được (tệp phụ đề hỏng, thiếu chỗ) được thử trên bản sao trước khi bỏ lời cũ. `dub-redo.ts` tính các bước và thời gian để hiện ra, nên đổi luật ở `edit.rs` thì sửa cả ở đó.
  - Sửa câu gốc khi chờ duyệt chỉ xóa bản dịch của câu đó, trừ câu người dùng tự viết hoặc giữ tiếng gốc. Dịch lại theo lô, vì nạp mô hình mất khoảng 10 giây và nó không ở chung card với bộ đọc được. Trong lúc đó bước dịch vẫn tính là xong; `translate_missing` mở lại nó khi chạy.
  - Hình chỉ được chép (`-c:v copy`), trừ khi in phụ đề vào hình. Vietsub chép cả tiếng gốc. Các test trong `write_video_tests.rs` so mã băm và mốc thời gian từng khung; đừng nới chúng.
  - **Tự kiểm video** (`check_video.rs`, phép so ở `compare.rs`) chạy cuối bước ghi. Kết quả nằm trong `problems` của `Export`; `None` là chưa kiểm. Kiểm lỗi hay bị hủy thì video vẫn tính là đã ghi.
    - Luôn so với bản gốc hoặc `dubbed.wav`, đừng tìm "đoạn đen" hay "đoạn lặng": phim nào cũng có.
    - Đừng đếm khung hình. Video in phụ đề không có các khung trước mốc 0 mà bản gốc vẫn giữ (3.597 so với 3.810 ở một mẫu), dù trình phát hiện như nhau. Vì vậy chỉ so mốc của khung cuối.
    - Khung mẫu lấy ở lúc không có phụ đề và bỏ vùng che, rồi so hình dạng chứ không so độ sáng, vì video HDR được đổi màu. Đã đo hệ số giống: cùng cảnh từ 0,86, khác cảnh tối đa 0,25; ngưỡng 0,5. Nghi thì xem thêm một khung gần đó, vì ở chỗ chuyển cảnh hai video có thể lệch một khung.
    - Câu đọc được tìm quanh đúng mốc 5 mili giây. Đã đo: có mặt từ 0,62, sai chỗ tối đa 0,24; ngưỡng 0,3. Nhạc to làm hệ số này giảm, nên câu chỉ bị coi là thiếu khi độ to của nó cũng thấp hẳn so với các câu khác.
    - Bản phát hành kiểm phim 113 phút trong khoảng 20 giây; app dùng tối đa 28 MB, các tiến trình ffmpeg cộng lại khoảng 575 MB trong chốc lát. Mười phút phim thật có 148 câu đọc không bị báo nhầm chỗ nào, câu khớp yếu nhất 0,72. Đo lại bằng `SPEECH_BEE_VIDEO=<tệp> cargo test … real_video_check`.
  - **Khóa theo video** (`library.rs`): mỗi lúc chỉ một việc chạy, nhưng chỉ video đang chạy là không sửa, xóa được. Chỉ việc đang chạy của đúng video đó và `Library::change` được lưu `project.json`.
  - **Hàng đợi** (`queue.rs`, `queue_worker.rs`, `queue_commands.rs`): một luồng riêng làm từng **bước** một, rồi chọn lại: tập đã duyệt trước, tập mới sau, đọc sẵn cuối cùng. SQLite chỉ giữ thứ tự và lỗi; tập đang ở đâu luôn lấy từ `project.json`.
    - Mở app thì hàng đứng yên tới khi người dùng cho chạy.
    - Việc người dùng bấm chờ hết bước hàng đang làm (`Library::begin`). Nút hủy thường không đụng tới hàng.
    - Lỗi của một tập thì bỏ qua tập đó. Thiếu mô hình, hết chỗ, hoặc hai tập liền nhau lỗi y hệt thì dừng cả hàng.
    - Giao diện nghe hai sự kiện `dubbing-queue` (cả hàng) và `dubbing-queue-progress`.
  - **Phim** (`film.rs`, bảng `films`): tên phim nằm trong SQLite, mỗi `project.json` giữ bản sao ở `film`. Đổi tên thì sửa SQLite trước, rồi tới bản sao. Tập đang chạy không sửa được, nên `run::work` lấy lại bản sao lúc bắt đầu, ngay trước bước ghi và lúc xong; `match_films` làm nốt khi mở app, và dựng lại phim nếu kho mất.
    - Mọi thay đổi về tên đi qua `Project::call_anew`. Hàm này quên nơi ghi chọn theo tên cũ, và không được chỉ về video đã có: bước ghi sẽ đè lên nó.
    - `renamed` nghĩa là tệp mới nhất còn mang tên cũ, nên tệp mới sau sẽ lấy tên mới. Tên người dùng chọn trong hộp thoại lưu thì giữ.
    - Phim không còn tập nào vẫn được giữ, vì tùy chọn của nó dùng cho tập sau.
  - `StayAwake` giữ máy không tự ngủ khi `run::work` hoặc đọc sẵn của hàng đang chạy. Nó thuộc về luồng tạo ra nó.
  - **Đọc sẵn** (`Studio::read_ahead`) chạy bước đọc trên một bản sao khi bản dịch chờ duyệt. Nó chỉ để lại tệp đặt tên theo nội dung: giọng trong `readings/`, câu viết gọn trong `answers/`, và `background.wav`. Không được ghi `project.json` hay `voice.wav`. Mọi việc khác dừng được nó; việc nào xóa tệp của video thì dùng `change_files`.
  - Đổi mô hình dịch hoặc thông số của nó thì tăng `ANSWER_VERSION` trong `remembered_answers.rs`, nếu không câu viết gọn cũ vẫn được dùng.
  - In phụ đề dùng NVENC, không có thì `libx264` trên CPU (`video_encoder.rs`). NVENC của ffmpeg 9.1 cần driver NVIDIA từ 610.00; card không có driver này, như GTX 900 và GTX 10, thì nén bằng CPU. `check_drawing` nén thử một khung khi tạo bản lồng tiếng và trước mỗi lần chạy, để máy không nén được bị báo sớm. Video HDR vẫn cần Vulkan cho `libplacebo`.
  - **Kiểu phụ đề** (`look.rs`, `src/lib/dub-look.ts`): cỡ và độ cao tính theo 1/288 chiều cao hình, như ffmpeg làm với SRT. Kiểu mặc định phải cho đúng bộ lọc cũ. `draw_sample` dùng chung bộ lọc với bước ghi video, nên hình xem trước luôn đúng. `LookPreview` là hình, `LookChoices` là các lựa chọn; màn chuẩn bị (`dub-setup.tsx`) và cửa sổ Tùy chọn dùng chung.
  - **Logo TikTok** (`screen_logos.rs`) đổi chỗ vài giây một lần nên `fixed` không bắt được. Nó được đọc thành hai khối riêng, cách khối phụ đề, nên bỏ theo từng khối trong một hình: `@tên` luôn bỏ; “TikTok” bỏ khi nằm lệch một bên hoặc cùng hình có `@tên`, còn đứng một mình ở giữa thì có thể là lời nói. Đo trên một video; logo của nền tảng khác chưa làm. `screen-text.json` cũ chỉ được đọc lại khi trong đó có thể có logo.
  - **Che khi có chữ** (`cover_times.rs`, `dub-cover.tsx`): `screen-text.json` trong thư mục dự án giữ chỗ và giờ có chữ. Bước nghe tạo tệp này khi đọc hình; chưa có thì bước ghi video tự đọc. Giờ che dài thêm 0,5 giây mỗi đầu, đưa cho ffmpeg qua tệp của bộ lọc `sendcmd` vì ghi thẳng vào lệnh thì quá dài cho Windows. Không rõ giờ thì che suốt và ghi `alwaysCovered`. Chữ đứng yên chỉ được bỏ qua khi giống hệt nhau, không xét theo chỗ: các câu hát dài bằng nhau từng bị nhầm thành logo.
  - **Nguồn lời và điền sẵn khi tạo mới** (`dubbing/sound_language.rs`, `dubbing/project.rs`, `saved/settings.rs`, `src/lib/dub-start.ts`, `src/components/dub-words-source.tsx`):
    - Lệnh `sound_languages` đọc nhãn ngôn ngữ của các luồng tiếng trong danh sách video (`SoundLanguage`, dùng chung với `ffmpeg.rs`, giới hạn thời gian 15 giây). `subtitles_beside` nhận danh sách đường dẫn video (`Vec<PathBuf>`) và trả về `Vec<Option<PathBuf>>` để tìm tệp phụ đề cạnh video cho cả lô nhiều tập; tệp phụ đề tự chọn giới hạn tối đa 20 MB (`subtitle_file.rs`).
    - Lựa chọn tiếng gốc và nguồn lời của lần bắt đầu gần nhất lưu dưới khóa `dubbingStart` trong SQLite settings (`saved/settings.rs`). Mỗi `project.json` lưu `asked_words` (`AskedWords`: `listen`, `video`, `sourceFile`, `vietnameseFile`); `Summary.asked_words` lấy từ `Project::effective_asked_words()` để điền sẵn theo tập gần nhất của phim.
    - **Phụ đề có sẵn trong video** (`video_subtitles.rs`, `Project.words_from`): thử lớp phụ đề trong tệp trước, rồi mới đọc hình, đều ở bước `Listen`. Không thấy thì nghe như thường và ghi `notInVideo`, vì hàng đợi chạy đêm không có ai chọn lại. Phụ đề Trung thường không có dấu câu, nên mỗi dòng phụ đề là một câu (`original_lines`), kể cả từ tệp `.srt`.
  - Dải đọc luôn chừa thêm một dòng ở trên và dưới: phụ đề hai dòng có khi quá hiếm để lọt vào khung lấy mẫu, mà sót dòng là mất lời.
  - Tiếng Việt đọc ra mất dấu nên trông giống tiếng Anh. `is_spoken` phân biệt bằng những từ tiếng Anh nào cũng cần.
  - **Tệp phụ đề có sẵn** (`subtitle_file.rs`): tệp tiếng Việt cho những câu có `en` rỗng. Câu như vậy không bao giờ được dịch lại.
  - **Tách, gộp, dời câu** (`line_edit.rs`) đổi số thứ tự của mọi câu sau nó, nên giao diện bỏ các câu đang đánh dấu. Giọng riêng nằm ở `Line::voice`; luôn hỏi `Project::voice_of`, đừng dùng thẳng `project.voice`. Cảm xúc nằm ở `Line::emotion` và trong tên tệp của `readings/`; `Usual` giữ tên cũ và không gửi gì cho bộ đọc, nên câu thường nghe y như trước.
  - **Xóa câu** (`line_edit.rs`) chuyển câu sang `Project::removed`; không bước nào đọc danh sách đó, nên chỗ ấy phát tiếng gốc như chỗ không có lời. Hai câu được đọc cách nhau dưới 0,6 giây (`JOIN` trong `mix.rs`) thì khoảng giữa vẫn bị tách lời, khác với câu giữ tiếng gốc. Số trên màn hình có thể đã cũ khi yêu cầu tới lượt chạy, nên giao diện đối chiếu cả danh sách đang hiện với bản mới nhất (`placesOf`) trước khi xóa hay sửa; tìm riêng một câu thì hai câu cùng mốc giờ dễ bị nhầm nhau. `Removed::before` giữ thứ tự của những câu như vậy khi lấy lại. Dịch lại không đụng tới câu đã xóa, lấy lại lời từ đầu thì bỏ hết.
  - Video HDR (`smpte2084`, `arib-std-b67`) được `libplacebo` đổi về BT.709 trước khi in phụ đề. Đừng bỏ `gamut_mode` và `tonemapping`: để mặc định thì màu đỏ ngả cam. Cũng đừng bỏ `peak_detect` và `tonemapping_param`: từ ffmpeg 9.1, thiếu chúng thì hình tối hẳn. Chưa thử Dolby Vision.
  - Câu không vừa giờ được đọc sớm tối đa 0,3 giây khi trước nó không có ai nói, viết gọn lại (trừ câu từ 5 chữ trở xuống), tăng tốc tối đa 1,35 lần, rồi lấn sang khoảng lặng. Không bao giờ làm chậm hình.
  - Bản đọc được giữ theo nội dung câu nên sửa một câu chỉ đọc lại câu đó. Đổi thông số giọng trong `read_steadily` thì tăng `READING_VERSION`.
  - Tách lời chạy bằng chính tệp `.exe` của app với tham số `remove-voice`. Nó cần ONNX Runtime DirectML 1.24.4, mà bản này làm đổi dấu câu của VietNote, và một tiến trình chỉ nạp được một bản. Card lỗi khi nạp hoặc chạy mô hình thì làm lại một lần bằng CPU, với tham số thứ năm `processor`; lỗi đọc ghi tệp thì báo ngay. Tiến trình phụ cho biết loại lỗi qua `failed model` hoặc `failed io` ở đầu ra chuẩn.
  - `llama-server` cần `--load-mode none`, thiếu thì mô hình nằm thêm một bản trong RAM; và `--cache-ram 0`, thiếu thì nó giữ lời nhắc cũ, tới 8 GB. Nó chiếm khoảng 10,5 GB bộ nhớ card nên được tắt trước khi tách lời. Card nhỏ hơn thì llama.cpp tự chuyển bớt sang RAM: cỡ 6 GB cần khoảng 9 GB RAM và dịch chậm khoảng 2 lần. Đừng đặt `-ngl`, vì sẽ mất cách chia này. Giả lập card 6 GB bằng biến môi trường `LLAMA_ARG_FIT_TARGET`, là số MiB phải để trống: lấy số đang trống trừ 4.400.
  - Tiến trình `llama-server` tắt khi khởi động hoặc khi đang trả lời thì câu đó được hỏi lại một lần bằng CPU (`-dev none`, nhật ký `translator-cpu.log`), và giữ CPU tới khi `stop()`. Cần 14 GB RAM trống. Hết giờ chờ hoặc người dùng hủy thì không chuyển.
  - **Xóa video đã xuất** chỉ dựa vào `exports` trong `project.json`, ghi sau khi video đã ghi xong. Đừng dùng `output`: nó có thể là tệp người dùng chọn ghi đè rồi hủy. Video đã đổi, hoặc là video gốc của bất kỳ bản nào, được giữ lại. Chỉ chuyển vào Thùng rác, không bao giờ thay bằng xóa hẳn.
  - **Dọn tệp nặng** xóa `original.wav`, `background.wav`, `dubbed.wav`. `undo_missing` cho chạy lại đúng bước còn thiếu; dấu "đã xuất" được giữ vì video không đổi. Giữ `voice.wav`, vì ghép lại nó cần đúng giọng và đúng `READING_VERSION` cũ.
- **Cập nhật** có hai phần. Mỗi lần mở, app tự hỏi GitHub có bản mới của chính nó không (tắt được trong Cài đặt) và báo ở góc dưới trái. Tauri updater tải bộ cài nhỏ của app từ GitHub Releases và kiểm chữ ký. Sau đó app so `ai-components.json` được biên dịch sẵn bên trong với tệp trên máy, rồi tải phần khác từ GitHub và Hugging Face của tác giả.
- **Thay engine và mô hình** diễn ra trong thư mục `.update/`: tệp cũ được giữ tới khi engine mới đọc được một câu. App bị tắt giữa chừng thì lần mở sau trả lại tệp cũ.

## Cấu hình và dữ liệu

Ứng dụng chạy được ngay, không cần tệp `.env`.

| Biến môi trường | Tác dụng |
|---|---|
| `SPEECH_BEE_HOME` | Thư mục chứa `engines/` và `models/`. Nếu không đặt, ứng dụng tìm ở các thư mục phía trên tệp `.exe`, rồi tới thư mục dữ liệu của người dùng |
| `SPEECH_BEE_DOCUMENTS` | Chỉ dùng khi test: thư mục chứa tệp Word thật |

| Dữ liệu | Nơi lưu |
|---|---|
| Giọng đã tạo | `engines/vieneu/voices/`, thêm một bản trong `speech-bee.db` |
| Bản đọc | `%LOCALAPPDATA%\vn.speechbee.desktop\`: chữ trong `speech-bee.db`, âm thanh trong `readings\` |
| Bản chép lời | `speech-bee.db` ở cùng thư mục |
| Phim và tùy chọn chung của phim, cài đặt, bảng cách đọc, bộ tên, giọng yêu thích, giọng ẩn, tên mới của giọng có sẵn | `speech-bee.db` ở cùng thư mục |
| Bản lồng tiếng | `%LOCALAPPDATA%\vn.speechbee.desktop\dubbing\`, khoảng 4 GB cho phim 100 phút. Xóa hoặc dọn trong màn **VietSub và Thuyết Minh** hay **Dung lượng** |
| Nhật ký lỗi | `%LOCALAPPDATA%\vn.speechbee.desktop\logs\app.log`. Chỉ nằm trên máy, có thể chứa đường dẫn tệp |
| Bản nháp đang nhập | Bộ nhớ cục bộ của ứng dụng |
| Âm thanh nghe thử | Thư mục cache, bị xóa ở lần mở sau |

> Khi gỡ cài đặt, ô xóa dữ liệu ứng dụng sẽ xóa cả thư mục `vn.speechbee.desktop`, gồm bản đọc, bản chép lời, bản lồng tiếng, bảng cách đọc, bộ tên và bản giữ thêm của các giọng đã tạo. Đừng chọn ô đó nếu còn cần chúng.

## Nâng engine và mô hình

`ai-components.json` ghim phiên bản và SHA-256 của mọi tệp AI. sherpa-onnx được ghim trong `src-tauri/Cargo.toml`.

1. Chạy `npm run check-updates`. Lệnh này báo bản mới, tệp mô hình đã đổi, mô hình khác của cùng tác giả và giấy phép thay đổi.
2. Đọc phần thay đổi và giấy phép ở link được in ra.
3. Sửa `version` và `sha256` trong `ai-components.json`. Với engine, sửa cả tên tệp ở `to`.
4. Đóng Speech Bee rồi chạy `npm run download-ai`. Giọng đã tạo được giữ nguyên.
5. Chạy test có `--include-ignored`, rồi nghe thử giọng đọc và giọng nhân bản.

- Mô hình không dùng thì tăng ngày `authorModelsSeenUntil` để lệnh kiểm tra không nhắc lại.
- Muốn quay về bản cũ: trả lại `ai-components.json` cũ rồi chạy lại `npm run download-ai`.
- GitHub cho 60 lượt gọi mỗi giờ khi không đăng nhập; mỗi lần kiểm tra dùng 4 lượt.

## Bộ cài Windows

`npm run package` tạo `release/SpeechBee-<phiên bản>-setup.exe`, khoảng 700 MB. Bộ cài này chứa sẵn engine và mô hình nên máy đích không cần mạng. Sau khi cài chiếm khoảng 940 MB.

- Cài cho riêng người dùng, không cần quyền quản trị.
- Kèm 4 thư viện Visual C++ lấy từ Visual Studio Build Tools của máy đóng gói.
- Trước khi đóng gói, `scripts/windows-libraries.mjs` soi app, bộ đọc và các công cụ lồng tiếng đã tải. Cần một DLL không được kèm theo thì việc đóng gói dừng lại và nêu tên. DLL có sẵn trong mọi Windows 10 và 11 thì thêm vào danh sách `WINDOWS` ở tệp đó. Phần này không thấy được DLL mà chương trình tự nạp lúc đang chạy.
- Máy đích cần WebView2. Windows 11 và Windows 10 cập nhật đã có; nếu thiếu, bộ cài tải từ mạng.
- Cài đè lên bản đang có thì thay app và giữ mọi thứ khác. Bộ cài bỏ qua trang hỏi gỡ bản cũ và trang chọn thư mục của Tauri; cách làm nằm ở `src-tauri/installer-hooks.nsh`. Muốn đổi thư mục thì phải gỡ rồi cài lại, và công cụ lồng tiếng phải tải lại.
- App đang mở thì bộ cài yêu cầu người dùng tự đóng, để chữ đang sửa được lưu. Bộ cài mà tự tắt app thì app không kịp lưu.
- **Khi nâng `@tauri-apps/cli`:** phần bỏ qua hai trang dựa vào biến `$UpdateMode`, `$PassiveMode` và hook `NSIS_HOOK_PREFINISHPAGE` của mẫu bộ cài. Mẫu bỏ hoặc đổi tên chúng thì đóng gói báo lỗi; đổi cách dùng thì workflow `installer.yml` không đạt.
- Gỡ app vẫn để lại thư mục `engines/vieneu/voices` nếu có giọng đã tạo.
- Engine và mô hình đi kèm được liệt kê ở `src-tauri/tauri.models.conf.json`; phần chung của hai bộ cài ở `src-tauri/tauri.package.conf.json`.

## Phát hành và khóa ký

Khi đã có khóa ký, `npm run package` tạo thêm `SpeechBee-<phiên bản>-update.exe`, bộ cài nhỏ không kèm engine và mô hình, cùng `latest.json`. App đã cài đọc `latest.json` để biết có bản mới.

Làm một lần:

1. Chạy `npm run create-signing-key` và đặt mật khẩu.
2. Sao lưu `~/.tauri/speech-bee.key` và mật khẩu ở hai nơi an toàn. **Mất một trong hai thì các máy đã cài không cập nhật được nữa.**
3. Commit `src-tauri/tauri.conf.json`, giờ đã có khóa công khai.

Mỗi lần phát hành:

1. Tăng `version` trong `package.json`, `package-lock.json`, `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml` và `src-tauri/Cargo.lock`, rồi thêm mục cùng tên vào `docs/release-notes.md`.
2. Chạy `npm run package` và cài thử bộ cài đầy đủ.
3. Mở pull request, chờ test đạt rồi gộp vào `main`. Nhánh `main` không nhận commit đẩy thẳng.
4. Trên `main`, chạy `npm run release`, nhập mật khẩu khóa khi được hỏi. Muốn khỏi nhập mỗi lần, ghi mật khẩu vào `~/.tauri/speech-bee-password.txt`. Tệp này là chữ thường, nằm ngoài kho mã: ai đọc được nó và khóa thì ký được bản cập nhật giả, nên đừng chép hay đồng bộ nó đi đâu.

`npm run release` dừng lại khi còn thay đổi chưa commit, `main` khác trên GitHub, số phiên bản không khớp, bản đó đã phát hành, hoặc một trong hai workflow trên GitHub chưa đạt. Workflow đang chạy thì lệnh chờ. Sau đó lệnh đóng gói lại, kiểm chữ ký, tải lên bản nháp, so SHA-256 từng tệp rồi mới phát hành. Hỏng giữa chừng thì chạy lại: bản nháp được dùng tiếp.

### Khi bản mới bị lỗi

1. Ngừng phát bản lỗi: `gh release edit v<bản tốt trước đó> --latest`. Máy chưa cập nhật sẽ không thấy bản lỗi nữa.
2. Máy đã cập nhật không tự lùi được. Sửa lỗi rồi phát hành số phiên bản cao hơn.
3. Máy nào phải quay về bản cũ ngay: đóng app, chuyển `speech-bee.db` cùng tệp `-wal` và `-shm` (nếu có) trong `%LOCALAPPDATA%\vn.speechbee.desktop\` sang chỗ khác. Đổi tên `speech-bee.version-<số>.db` thành `speech-bee.db`, rồi cài bộ cài đầy đủ của bản cũ. **Bộ cài 0.17.0 trở về trước hỏi gỡ bản đang có: phải chọn "Không gỡ cài đặt".** Lựa chọn chọn sẵn xóa hết công cụ và mô hình đã tải, phải tải lại khoảng 14 GB. Từ 0.17.1 bộ cài không hỏi nữa và cũng không báo máy đang có bản mới hơn. Những gì lưu sau lần nâng cấp không có trong bản sao này. Bản sao chỉ có khi bản mới đã đổi kho dữ liệu; không có thì bỏ qua bước chuyển tệp.

Mô hình VietNote trong bộ cài đầy đủ có giấy phép CC BY-NC-SA 4.0: chỉ chia sẻ phi thương mại và phải ghi nguồn.

## Đổi giao diện

Sửa các biến trong `src/styles/theme.css`: `:root` là nền sáng, `.dark` là nền tối. Ví dụ đổi màu chủ đạo bằng `--primary` và `--primary-foreground`. Thêm component: `npx shadcn@latest add <tên>`.

## Mã lấy từ VietNote

`src-tauri/src/vietnote_text/` chuyển từ [vietnote-asr](https://github.com/kaisye/vietnote-asr) (Apache-2.0, commit `aacfa6c`). `tests/fixtures/` chứa kết quả của bản gốc để đảm bảo bản Rust không lệch. Khi sửa quy tắc có chủ ý, sửa cả dòng tương ứng trong fixture.

## Giới hạn hiện tại

Những gì người dùng gặp nằm ở [hướng dẫn sử dụng](user-guide.md#những-điều-speech-bee-chưa-làm-được). Khi sửa mã, cần biết thêm:

- Số bị cắt đôi giữa hai đoạn chép lời 20 giây sẽ không được ghép lại.
- Chỉ nhận MP4, MOV, MKV, WebM, vì ffmpeg làm lệch tiếng ở TS, MPG. Ảnh bìa trong MKV không được giữ.
- Chưa kiểm tra trên macOS.

## Lỗi thường gặp

- **Tauri báo chưa cài Rust dù đã cài:** một mục trong PATH của Windows thừa dấu `"`. `npm run tauri` tự bỏ qua lỗi này; nên sửa luôn trong Environment Variables.
- **Màn chép lời báo "Chưa tải mô hình này":** chạy lại `npm run download-ai`, hoặc kiểm tra `SPEECH_BEE_HOME`.
- **Khi đóng gói báo `Engine không phải ...` hoặc `Thiếu hoặc sai phiên bản`:** chạy lại `npm run download-ai`.
- **Khi đóng gói báo thiếu thư viện Visual C++:** cài Visual Studio Build Tools với phần C++.
- **Khi đóng gói báo `Máy mới cài sẽ thiếu thư viện`:** xem [Bộ cài Windows](#bộ-cài-windows).
