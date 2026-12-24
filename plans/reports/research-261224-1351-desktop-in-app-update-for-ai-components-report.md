---
type: research
date: 2026-12-24
topic: Người dùng tự kiểm tra và cập nhật thành phần AI trong Speech Bee
status: complete, chưa sửa mã
---

# Cập nhật thành phần AI ngay trong ứng dụng

Tiếp nối [báo cáo kiểm tra phiên bản](research-261224-1343-ai-engine-model-version-check-update-report.md). Báo cáo này thay phần "Bước 2" ở đó.

## 1. Kết luận

- **Cơ chế:** dùng Tauri updater, plugin chính thức của khung app đang dùng.
- **Nơi đặt tệp:** GitHub Releases ở một repo công khai riêng, chỉ chứa bản phát hành. Mã nguồn vẫn ở repo hiện tại.
- **Cập nhật AI:** mỗi phiên bản app mang sẵn danh sách engine và mô hình đã thử cùng nó. Sau khi app lên bản mới, app so danh sách với máy rồi chỉ tải phần thay đổi.
- **Dung lượng:** đổi engine như v0.2.6 → v0.2.7 tải khoảng 13 MB, cộng bộ cài app loại nhỏ. Bộ cài hiện nay nặng 695 MB.

## 2. Vì sao gộp vào phiên bản app

Có thể làm hai kênh riêng, một cho app và một cho AI. Không nên, vì:

- sherpa-onnx liên kết tĩnh trong app, nên đổi nó luôn phải ra bản app mới.
- Mô hình đi kèm mã xử lý trong app. Ví dụ VietNote cần phần chữ số và dấu câu viết bằng Rust.
- Hai kênh sinh ra nhiều tổ hợp app và engine chưa ai thử.
- Danh sách nằm trong app nên được chữ ký của bộ cài bảo vệ luôn, không cần cơ chế ký thứ hai.

Đổi lại, mỗi lần nâng mô hình phải phát hành một bản app. Việc này chấp nhận được vì nhóm vẫn phải thử trước khi phát hành.

## 3. Luồng hoạt động

```mermaid
flowchart TD
  A[Mở app hoặc bấm Kiểm tra cập nhật] --> B{Có bản app mới?}
  B -->|Có, người dùng đồng ý| C[Tải bộ cài nhỏ, kiểm chữ ký]
  C --> D[Cài và mở lại app]
  B -->|Không| E{Engine, mô hình khớp danh sách trong app?}
  D --> E
  E -->|Khớp| F[Dùng bình thường]
  E -->|Lệch, người dùng đồng ý| G[Tải phần thiếu, kiểm SHA-256]
  G --> H[Dừng engine, thay, chạy thử]
  H -->|Đạt| F
  H -->|Lỗi| I[Trả lại bản cũ]
```

Người dùng thấy:

- Mục **Cập nhật** ở thanh bên, có dấu báo khi có bản mới.
- Phiên bản app, bộ đọc và từng mô hình chép lời.
- Nút **Kiểm tra cập nhật**, nội dung thay đổi, dung lượng cần tải, tiến độ.
- Tự kiểm tra tối đa một lần mỗi ngày và tắt được. Không tự cài khi chưa đồng ý.

## 4. Nơi đặt tệp

| Lựa chọn | Chi phí, giới hạn | Nhận xét |
|---|---|---|
| **GitHub Releases, repo công khai riêng** | Mỗi tệp dưới 2 GiB, không giới hạn tổng dung lượng và băng thông | **Chọn.** Nhóm đang dùng GitHub, Tauri hỗ trợ sẵn |
| GitHub Releases, repo riêng tư | Phải có token | Loại. Token nhúng trong app sẽ bị lấy ra |
| Cloudflare R2 | Miễn phí 10 GB, không tính phí tải xuống | Dự phòng, khi không muốn GitHub công khai |
| Máy chủ riêng | Tự vận hành | Không cần |

**Engine và mô hình tải thẳng từ GitHub và Hugging Face của tác giả**, theo đúng commit hoặc phiên bản và SHA-256 đã ghim. Đã thử: cả hai nguồn cho tải không cần đăng nhập và hỗ trợ tải tiếp khi đứt mạng.

- Lợi: không phải lưu và phân phối lại mô hình VietNote, vốn có giấy phép phi thương mại.
- Rủi ro: tác giả xóa tệp. Khi đó máy đang chạy không ảnh hưởng, chỉ máy cập nhật mới bị. Có thể thêm địa chỉ dự phòng sau.

## 5. Phù hợp với công nghệ hiện tại

| Phần | Đang có | Cần thêm |
|---|---|---|
| Rust | Tauri 2.13, Rust từ 1.94 | `tauri-plugin-updater` 2.14.1, cần Rust 1.90 |
| HTTP | `reqwest` 0.13, đang tắt TLS | Bật TLS qua `rustls` và tính năng `stream` |
| Kiểm hash, giải nén | `zip`; `sha2` có sẵn trong cây phụ thuộc | Khai báo `sha2` trực tiếp |
| Giao diện | React, shadcn/ui, `Channel` báo tiến độ | Một màn hình và một hook |
| Bộ cài | NSIS cho riêng người dùng | Thêm loại bộ cài nhỏ và khóa ký |

Thư mục cài thuộc về người dùng nên app thay được engine mà không cần quyền quản trị.

### Hai bộ cài từ cùng mã nguồn

| Bộ cài | Nội dung | Dùng khi |
|---|---|---|
| Đầy đủ, khoảng 695 MB | App, engine, mô hình | Cài lần đầu, máy không có mạng |
| Nhỏ, chưa đo dung lượng | App và thư viện Visual C++ | Kênh cập nhật |

Mẫu cài NSIS của Tauri chỉ ghi đè tệp nó mang theo, không xóa engine và mô hình đã có. Đã đọc mã phần cài đặt; chưa thử với bộ cài thật.

## 6. Điểm phải xử lý

1. **Khóa ký.** Tauri bắt buộc ký bản cập nhật. **Mất khóa riêng là không cập nhật được các máy đã cài**, nên cần lưu ít nhất hai nơi an toàn, không đưa lên Git.
2. **Tắt engine trước khi cài.** Tauri thoát app ngay bằng `exit(0)`. Gọi `TtsEngine::shutdown()` trong `on_before_exit`; `shutdown()` hiện dùng `try_lock` nên có thể bỏ qua khi engine đang bận.
3. **Không cập nhật khi đang đọc, tạo giọng hoặc chép lời.**
4. **Thay engine an toàn.** Chỉ thay `vieneu.exe`, `assets/`, `runtime/`. Giữ `voices/`. Bản cũ để lại đến khi bản mới chạy được `/health` và đọc thử một câu.
5. **Khóa ONNX Runtime.** Nếu đã chép lời bằng VietNote, app đang giữ `onnxruntime.dll`. Việc thay phải làm lúc mở app, trước khi nạp thư viện.
6. **Gỡ cài đặt.** Trình gỡ của bộ cài nhỏ không biết các mô hình đã tải, có thể để lại khoảng 900 MB. Cần thêm hook NSIS để dọn, nhưng vẫn giữ giọng đã tạo.
7. **Người đang dùng 0.1.0** phải tự cài bản kế tiếp một lần, vì bản này chưa có chức năng cập nhật.
8. **SmartScreen.** Chữ ký của Tauri không thay cho chứng thư ký mã Windows. Cảnh báo khi cài lần đầu vẫn còn.
9. **Quyền riêng tư.** App sẽ gọi GitHub và Hugging Face, các bên này thấy địa chỉ IP. Văn bản và âm thanh vẫn ở trên máy. Cần sửa README cho đúng.

## 7. Phương án đã loại

- **App cài thẳng bản mới nhất của tác giả:** bản lỗi hoặc không tương thích sẽ tới người dùng trước khi nhóm kịp thử.
- **Chỉ dùng Tauri updater với bộ cài đầy đủ:** mỗi lần sửa nhỏ phải tải 695 MB.
- **Cập nhật dạng vá (`tauri-plugin-updater-delta`):** còn ở v0.2, do cộng đồng làm. Tách mô hình ra đã đủ nhẹ.

## 8. Thứ tự thực hiện

1. Tệp phiên bản dùng chung, `npm run check-updates` cho nhóm phát triển, sửa script tải.
2. Nâng engine lên v0.2.7 và thử lại đọc, tạo giọng, chép lời.
3. Phần Rust: so phiên bản, tải, kiểm hash, thay, quay lui.
4. Tauri updater, khóa ký, bộ cài nhỏ, hook gỡ cài đặt.
5. Màn hình **Cập nhật**.
6. Thử thật: cài bản A → phát hành bản B → cập nhật. Thử cả mất mạng giữa chừng, tệp sai hash, engine mới không chạy.

Bước 1 giúp nhóm biết có bản mới. Người dùng chỉ thấy bản đã qua bước thử và phát hành.

## 9. Nguồn

- [Tauri updater](https://v2.tauri.app/plugin/updater/), [mã nguồn updater](https://github.com/tauri-apps/plugins-workspace/blob/v2/plugins/updater/src/updater.rs)
- [Mẫu cài NSIS của Tauri](https://github.com/tauri-apps/tauri/blob/dev/crates/tauri-bundler/src/bundle/windows/nsis/installer.nsi)
- [Giới hạn GitHub Releases](https://docs.github.com/en/repositories/releasing-projects-on-github/about-releases), [giá Cloudflare R2](https://developers.cloudflare.com/r2/pricing/)
- [rizzo-pii](https://github.com/Rizzo-AI-Academy/rizzo-pii/blob/main/docs/BUILD.md): app Tauri tách mô hình khỏi bộ cài
- [tauri-updater delta](https://github.com/Chahdane/tauri-updater)

## 10. Câu hỏi chưa giải quyết

1. Có được đặt bộ cài app ở repo công khai không? Nếu không, dùng Cloudflare R2; địa chỉ tải vẫn mở với ai biết đường dẫn.
2. Ai giữ khóa ký và bản sao lưu?
